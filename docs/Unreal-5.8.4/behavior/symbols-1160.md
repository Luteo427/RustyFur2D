# Записи 1159001–1160000

[По модулям](README.md) · [Предыдущий том](symbols-1159.md) · [Следующий том](symbols-1161.md)

<a id="sym-1159001"></a>

## UBlackboardComponent::DescribeKeyValue

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 588 · function

```
FString UBlackboardComponent::DescribeKeyValue(FBlackboard::FKey KeyID,EBlackboardDescription::Type Mode) const
```

AST · строки 588–617

```
590 Объявляет — FString Description;
592 Объявляет — const FBlackboardEntry* Key = BlackboardAsset ? BlackboardAsset->GetKey(KeyID) : NULL;
593 Если (Key)
595   Объявляет — const uint8* ValueData = GetKeyRawData(KeyID);
596   Объявляет — FString ValueDesc = Key->KeyType && ValueData ? *(Key->KeyType->WrappedDescribeValue(*this, ValueData)) : TEXT("empty");
598   Если (Mode == EBlackboardDescription::OnlyValue)
600     Записывает в Description значение ValueDesc
602   Иначе
602     Если (Mode == EBlackboardDescription::KeyWithValue)
604       Записывает в Description значение FString::Printf(TEXT("%s: %s"), *(Key->EntryName.ToString()), *ValueDesc)
606     Иначе
608       Объявляет — const FString CommonTypePrefix = UBlackboardKeyType::StaticClass()->GetName().AppendChar(TEXT('_'));
609       Объявляет — const FString FullKeyType = Key->KeyType ? GetNameSafe(Key->KeyType->GetClass()) : FString();
610       Объявляет — const FString DescKeyType = FullKeyType.StartsWith(CommonTypePrefix) ? FullKeyType.RightChop(CommonTypePrefix.Len()) : FullKeyType;
612       Записывает в Description значение FString::Printf(TEXT("%s [%s]: %s"), *(Key->EntryName.ToString()), *DescKeyType, *ValueDesc)
616 Возвращает Description
```

<a id="sym-1159002"></a>

## UBlackboardComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 621 · function

```
void UBlackboardComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 621–649

```
623 Объявляет — FVisualLogStatusCategory Category;
624 Записывает в Category.Category значение FString::Printf(TEXT("Blackboard (asset: %s)"), *GetNameSafe(BlackboardAsset))
627 Если (ValueMemory.Num())
629   Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
631     Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
633       Объявляет — const FBlackboardEntry& Key = It->Keys[KeyIndex];
635       Объявляет — const int32 OffsetKey = (int32)It->GetFirstKeyID() + KeyIndex;
636       Вызывает check(FBlackboard::FKey(OffsetKey) != FBlackboard::InvalidKey)
638       Объявляет — const uint8* ValueData = GetKeyRawData(FBlackboard::FKey(OffsetKey));
639       Объявляет — FString ValueDesc = Key.KeyType ? *(Key.KeyType->WrappedDescribeValue(*this, ValueData)) : TEXT("empty");
641       Вызывает Category.Add(Key.EntryName.ToString(), ValueDesc)
645   Вызывает Category.Data.Sort()
648 Вызывает Snapshot->Status.Add(Category)
```

<a id="sym-1159003"></a>

## UBlackboardComponent::GetValueAsObject

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 653 · function

```
UObject * UBlackboardComponent::GetValueAsObject(const FName & KeyName) const
```

AST · строки 653–656

```
655 Возвращает GetValue<UBlackboardKeyType_Object>(KeyName)
```

<a id="sym-1159004"></a>

## UBlackboardComponent::GetValueAsClass

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 658 · function

```
UClass * UBlackboardComponent::GetValueAsClass(const FName & KeyName) const
```

AST · строки 658–661

```
660 Возвращает GetValue<UBlackboardKeyType_Class>(KeyName)
```

<a id="sym-1159005"></a>

## UBlackboardComponent::GetValueAsEnum

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 663 · function

```
uint8 UBlackboardComponent::GetValueAsEnum(const FName & KeyName) const
```

AST · строки 663–666

```
665 Возвращает GetValue<UBlackboardKeyType_Enum>(KeyName)
```

<a id="sym-1159006"></a>

## UBlackboardComponent::GetValueAsInt

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 668 · function

```
int32 UBlackboardComponent::GetValueAsInt(const FName & KeyName) const
```

AST · строки 668–671

```
670 Возвращает GetValue<UBlackboardKeyType_Int>(KeyName)
```

<a id="sym-1159007"></a>

## UBlackboardComponent::GetValueAsFloat

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 673 · function

```
float UBlackboardComponent::GetValueAsFloat(const FName & KeyName) const
```

AST · строки 673–676

```
675 Возвращает GetValue<UBlackboardKeyType_Float>(KeyName)
```

<a id="sym-1159008"></a>

## UBlackboardComponent::GetValueAsBool

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 678 · function

```
bool UBlackboardComponent::GetValueAsBool(const FName & KeyName) const
```

AST · строки 678–681

```
680 Возвращает GetValue<UBlackboardKeyType_Bool>(KeyName)
```

<a id="sym-1159009"></a>

## UBlackboardComponent::GetValueAsString

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 683 · function

```
FString UBlackboardComponent::GetValueAsString(const FName & KeyName) const
```

AST · строки 683–686

```
685 Возвращает GetValue<UBlackboardKeyType_String>(KeyName)
```

<a id="sym-1159010"></a>

## UBlackboardComponent::GetValueAsName

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 688 · function

```
FName UBlackboardComponent::GetValueAsName(const FName & KeyName) const
```

AST · строки 688–691

```
690 Возвращает GetValue<UBlackboardKeyType_Name>(KeyName)
```

<a id="sym-1159011"></a>

## UBlackboardComponent::GetValueAsVector

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 693 · function

```
FVector UBlackboardComponent::GetValueAsVector(const FName & KeyName) const
```

AST · строки 693–696

```
695 Возвращает GetValue<UBlackboardKeyType_Vector>(KeyName)
```

<a id="sym-1159012"></a>

## UBlackboardComponent::GetValueAsRotator

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 698 · function

```
FRotator UBlackboardComponent::GetValueAsRotator(const FName & KeyName) const
```

AST · строки 698–701

```
700 Возвращает GetValue<UBlackboardKeyType_Rotator>(KeyName)
```

<a id="sym-1159013"></a>

## UBlackboardComponent::SetValueAsObject

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 703 · function

```
void UBlackboardComponent::SetValueAsObject(const FName & KeyName,UObject * ObjectValue)
```

AST · строки 703–707

```
705 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
706 Вызывает SetValue<UBlackboardKeyType_Object>(KeyID, ObjectValue)
```

<a id="sym-1159014"></a>

## UBlackboardComponent::SetValueAsClass

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 709 · function

```
void UBlackboardComponent::SetValueAsClass(const FName & KeyName,UClass * ClassValue)
```

AST · строки 709–713

```
711 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
712 Вызывает SetValue<UBlackboardKeyType_Class>(KeyID, ClassValue)
```

<a id="sym-1159015"></a>

## UBlackboardComponent::SetValueAsEnum

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 715 · function

```
void UBlackboardComponent::SetValueAsEnum(const FName & KeyName,uint8 EnumValue)
```

AST · строки 715–719

```
717 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
718 Вызывает SetValue<UBlackboardKeyType_Enum>(KeyID, EnumValue)
```

<a id="sym-1159016"></a>

## UBlackboardComponent::SetValueAsInt

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 721 · function

```
void UBlackboardComponent::SetValueAsInt(const FName & KeyName,int32 IntValue)
```

AST · строки 721–725

```
723 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
724 Вызывает SetValue<UBlackboardKeyType_Int>(KeyID, IntValue)
```

<a id="sym-1159017"></a>

## UBlackboardComponent::SetValueAsFloat

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 727 · function

```
void UBlackboardComponent::SetValueAsFloat(const FName & KeyName,float FloatValue)
```

AST · строки 727–731

```
729 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
730 Вызывает SetValue<UBlackboardKeyType_Float>(KeyID, FloatValue)
```

<a id="sym-1159018"></a>

## UBlackboardComponent::SetValueAsBool

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 733 · function

```
void UBlackboardComponent::SetValueAsBool(const FName & KeyName,bool BoolValue)
```

AST · строки 733–737

```
735 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
736 Вызывает SetValue<UBlackboardKeyType_Bool>(KeyID, BoolValue)
```

<a id="sym-1159019"></a>

## UBlackboardComponent::SetValueAsString

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 739 · function

```
void UBlackboardComponent::SetValueAsString(const FName & KeyName,FString StringValue)
```

AST · строки 739–743

```
741 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
742 Вызывает SetValue<UBlackboardKeyType_String>(KeyID, StringValue)
```

<a id="sym-1159020"></a>

## UBlackboardComponent::SetValueAsName

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 745 · function

```
void UBlackboardComponent::SetValueAsName(const FName & KeyName,FName NameValue)
```

AST · строки 745–749

```
747 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
748 Вызывает SetValue<UBlackboardKeyType_Name>(KeyID, NameValue)
```

<a id="sym-1159021"></a>

## UBlackboardComponent::SetValueAsVector

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 751 · function

```
void UBlackboardComponent::SetValueAsVector(const FName & KeyName,FVector VectorValue)
```

AST · строки 751–755

```
753 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
754 Вызывает SetValue<UBlackboardKeyType_Vector>(KeyID, VectorValue)
```

<a id="sym-1159022"></a>

## UBlackboardComponent::SetValueAsRotator

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 757 · function

```
void UBlackboardComponent::SetValueAsRotator(const FName & KeyName,FRotator RotatorValue)
```

AST · строки 757–761

```
759 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
760 Вызывает SetValue<UBlackboardKeyType_Rotator>(KeyID, RotatorValue)
```

<a id="sym-1159023"></a>

## UBlackboardComponent::IsVectorValueSet

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 763 · function

```
bool UBlackboardComponent::IsVectorValueSet(const FName & KeyName) const
```

AST · строки 763–767

```
765 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
766 Возвращает IsVectorValueSet(KeyID)
```

<a id="sym-1159024"></a>

## UBlackboardComponent::IsVectorValueSet

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 769 · function

```
bool UBlackboardComponent::IsVectorValueSet(FBlackboard::FKey KeyID) const
```

AST · строки 769–773

```
771 Объявляет — FVector VectorValue = GetValue<UBlackboardKeyType_Vector>(KeyID);
772 Возвращает (VectorValue != FAISystem::InvalidLocation)
```

<a id="sym-1159025"></a>

## UBlackboardComponent::ClearValue

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 775 · function

```
void UBlackboardComponent::ClearValue(const FName & KeyName)
```

AST · строки 775–779

```
777 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
778 Вызывает ClearValue(KeyID)
```

<a id="sym-1159026"></a>

## UBlackboardComponent::ClearValue

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 781 · function

```
void UBlackboardComponent::ClearValue(FBlackboard::FKey KeyID)
```

AST · строки 781–831

```
783 Если (!ensureAsRuntimeWarning(BlackboardAsset != nullptr))
785   Завершает вызов без значения
788 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset->GetKey(KeyID);
790 Объявляет — uint8* RawData = GetKeyRawData(KeyID);
791 Если (RawData)
793   Объявляет — const bool bHasData = (EntryInfo->KeyType->WrappedIsEmpty(*this, RawData) == false);
794   Если (bHasData)
796     Вызывает EntryInfo->KeyType->WrappedClear(*this, RawData)
797     Вызывает NotifyObservers(KeyID)
799     Если (BlackboardAsset->HasSynchronizedKeys() && IsKeyInstanceSynced(KeyID))
801       Объявляет — const bool bKeyHasInstance = EntryInfo->KeyType->HasInstance();
803       Объявляет — UBlackboardKeyType* KeyOb = bKeyHasInstance ? KeyInstances[KeyID] : EntryInfo->KeyType;
804       Объявляет — const uint16 DataOffset = bKeyHasInstance ? sizeof(FBlackboardInstancedKeyMemory) : 0;
805       Объявляет — uint8* InstancedRawData = RawData + DataOffset;
809       Объявляет — UAISystem* AISystem = UAISystem::GetCurrentSafe(GetWorld());
810       Цикл — for (auto Iter = AISystem->CreateBlackboardDataToComponentsIterator(*BlackboardAsset); Iter; ++Iter)
812         Объявляет — UBlackboardComponent* OtherBlackboard = Iter.Value();
813         Если (OtherBlackboard != nullptr && ShouldSyncWithBlackboard(*OtherBlackboard))
815           Объявляет — UBlackboardData* const OtherBlackboardAsset = OtherBlackboard->GetBlackboardAsset();
816           Объявляет — const FBlackboard::FKey OtherKeyID = OtherBlackboardAsset ? OtherBlackboardAsset->GetKeyID(EntryInfo->EntryName) : FBlackboard::InvalidKey;
817           Если (OtherKeyID != FBlackboard::InvalidKey)
819             Объявляет — const FBlackboardEntry* OtherEntryInfo = OtherBlackboard->BlackboardAsset->GetKey(OtherKeyID);
820             Объявляет — UBlackboardKeyType* OtherKeyOb = bKeyHasInstance ? OtherBlackboard->KeyInstances[OtherKeyID] : EntryInfo->KeyType;
821             Объявляет — uint8* OtherRawData = OtherBlackboard->GetKeyRawData(OtherKeyID) + DataOffset;
823             Вызывает OtherKeyOb->CopyValues(*OtherBlackboard, OtherRawData, KeyOb, InstancedRawData)
824             Вызывает OtherBlackboard->NotifyObservers(OtherKeyID)
```

<a id="sym-1159027"></a>

## UBlackboardComponent::CopyKeyValue

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 833 · function

```
bool UBlackboardComponent::CopyKeyValue(FBlackboard::FKey SourceKeyID,FBlackboard::FKey DestinationKeyID)
```

AST · строки 833–873

```
835 Объявляет — UBlackboardData* BBAsset = GetBlackboardAsset();
836 Если (BBAsset == nullptr)
838   Возвращает false
842 Если (ValueMemory.Num() == 0)
844   Возвращает false
847 Объявляет — const FBlackboardEntry* SourceValueEntryInfo = BBAsset->GetKey(SourceKeyID);
848 Объявляет — const FBlackboardEntry* DestinationValueEntryInfo = BBAsset->GetKey(DestinationKeyID);
850 Если (SourceValueEntryInfo == nullptr || DestinationValueEntryInfo == nullptr || SourceValueEntryInfo->KeyType == nullptr || DestinationValueEntryInfo->KeyType == nullptr)
852   Возвращает false
855 Если (SourceValueEntryInfo->KeyType->GetClass() != DestinationValueEntryInfo->KeyType->GetClass())
857   Возвращает false
860 Объявляет — const bool bKeyHasInstance = SourceValueEntryInfo->KeyType->HasInstance();
862 Объявляет — const uint16 MemDataOffset = bKeyHasInstance ? sizeof(FBlackboardInstancedKeyMemory) : 0;
864 Объявляет — const uint8* SourceValueMem = GetKeyRawData(SourceKeyID) + MemDataOffset;
865 Объявляет — uint8* DestinationValueMem = GetKeyRawData(DestinationKeyID) + MemDataOffset;
867 Объявляет — const UBlackboardKeyType* SourceKeyOb = bKeyHasInstance ? KeyInstances[SourceKeyID] : SourceValueEntryInfo->KeyType;
868 Объявляет — UBlackboardKeyType* DestKeyOb = bKeyHasInstance ? KeyInstances[DestinationKeyID] : DestinationValueEntryInfo->KeyType;
870 Вызывает DestKeyOb->CopyValues(*this, DestinationValueMem, SourceKeyOb, SourceValueMem)
872 Возвращает true
```

<a id="sym-1159028"></a>

## UBlackboardComponent::GetLocationFromEntry

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 875 · function

```
bool UBlackboardComponent::GetLocationFromEntry(const FName & KeyName,FVector & ResultLocation) const
```

AST · строки 875–879

```
877 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
878 Возвращает GetLocationFromEntry(KeyID, ResultLocation)
```

<a id="sym-1159029"></a>

## UBlackboardComponent::GetLocationFromEntry

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 881 · function

```
bool UBlackboardComponent::GetLocationFromEntry(FBlackboard::FKey KeyID,FVector & ResultLocation) const
```

AST · строки 881–894

```
883 Если (BlackboardAsset && ValueOffsets.IsValidIndex(KeyID))
885   Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset->GetKey(KeyID);
886   Если (EntryInfo && EntryInfo->KeyType)
888     Объявляет — const uint8* ValueData = ValueMemory.GetData() + ValueOffsets[KeyID];
889     Возвращает EntryInfo->KeyType->WrappedGetLocation(*this, ValueData, ResultLocation)
893 Возвращает false
```

<a id="sym-1159030"></a>

## UBlackboardComponent::GetRotationFromEntry

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 896 · function

```
bool UBlackboardComponent::GetRotationFromEntry(const FName & KeyName,FRotator & ResultRotation) const
```

AST · строки 896–900

```
898 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
899 Возвращает GetRotationFromEntry(KeyID, ResultRotation)
```

<a id="sym-1159031"></a>

## UBlackboardComponent::GetRotationFromEntry

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 902 · function

```
bool UBlackboardComponent::GetRotationFromEntry(FBlackboard::FKey KeyID,FRotator & ResultRotation) const
```

AST · строки 902–915

```
904 Если (BlackboardAsset && ValueOffsets.IsValidIndex(KeyID))
906   Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset->GetKey(KeyID);
907   Если (EntryInfo && EntryInfo->KeyType)
909     Объявляет — const uint8* ValueData = ValueMemory.GetData() + ValueOffsets[KeyID];
910     Возвращает EntryInfo->KeyType->WrappedGetRotation(*this, ValueData, ResultRotation)
914 Возвращает false
```

<a id="sym-1159032"></a>

## UpdatePersistentKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 23 · function

```
void UpdatePersistentKeys(UBlackboardData & Asset)
```

AST · строки 23–47

```
25 Если (GET_AI_CONFIG_VAR(bAddBlackboardSelfKey))
28   Объявляет — UBlackboardKeyType_Object* SelfKeyType = Asset.UpdatePersistentKey<UBlackboardKeyType_Object>(FBlackboard::KeySelf);
29   Если (SelfKeyType)
31     Записывает в SelfKeyType->BaseClass значение AActor::StaticClass()
32     Ветка препроцессора — #if WITH_EDITOR
34       Если (GEditor != nullptr && Asset.MarkPackageDirty() == false)
36         Объявляет — TWeakObjectPtr<UBlackboardData> WeakAsset = &Asset;
37         Вызывает AsyncTask(ENamedThreads::GameThread, [WeakAsset](){ if (UBlackboardData* AssetPtr = WeakAsset.Get()) { AssetPtr->MarkPackageDirty(); } })
```

<a id="sym-1159033"></a>

## UpdatePersistentKeys::__anondbd2c8a00102

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 37 · function

```
UpdatePersistentKeys::__anondbd2c8a00102()
```

Лямбда AST · строки 37–42

```
37 Захват лямбды — [WeakAsset]
38 Если (UBlackboardData* AssetPtr = WeakAsset.Get())
40   Вызывает AssetPtr->MarkPackageDirty()
```

<a id="sym-1159034"></a>

## FBlackboardEntry::operator ==

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 49 · function

```
bool FBlackboardEntry::operator ==(const FBlackboardEntry & Other) const
```

AST · строки 49–53

```
51 Возвращает (EntryName == Other.EntryName) && ((KeyType && Other.KeyType && KeyType->GetClass() == Other.KeyType->GetClass()) || (KeyType == NULL && Other.KeyType == NULL))
```

<a id="sym-1159035"></a>

## UBlackboardData::UBlackboardData

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 55 · function

```
UBlackboardData::UBlackboardData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–57

```
55 Инициализирует — : Super(ObjectInitializer), FirstKeyID(0)
56 Пустое тело функции.
```

<a id="sym-1159036"></a>

## UBlackboardData::GetKeyID

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 59 · function

```
FBlackboard::FKey UBlackboardData::GetKeyID(const FName & KeyName) const
```

Возвращает результат InternalGetKeyID с аргументами KeyName, CheckParentKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает InternalGetKeyID(KeyName, CheckParentKeys)
```

<a id="sym-1159037"></a>

## UBlackboardData::GetKeyName

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 64 · function

```
FName UBlackboardData::GetKeyName(FBlackboard::FKey KeyID) const
```

AST · строки 64–68

```
66 Объявляет — const FBlackboardEntry* KeyEntry = GetKey(KeyID);
67 Возвращает KeyEntry ? KeyEntry->EntryName : NAME_None
```

<a id="sym-1159038"></a>

## UBlackboardData::GetKeyType

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 70 · function

```
TSubclassOf<UBlackboardKeyType> UBlackboardData::GetKeyType(FBlackboard::FKey KeyID) const
```

AST · строки 70–74

```
72 Объявляет — const FBlackboardEntry* KeyEntry = GetKey(KeyID);
73 Возвращает KeyEntry && KeyEntry->KeyType ? KeyEntry->KeyType->GetClass() : NULL
```

<a id="sym-1159039"></a>

## UBlackboardData::IsKeyInstanceSynced

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 76 · function

```
bool UBlackboardData::IsKeyInstanceSynced(FBlackboard::FKey KeyID) const
```

AST · строки 76–80

```
78 Объявляет — const FBlackboardEntry* KeyEntry = GetKey(KeyID);
79 Возвращает KeyEntry ? KeyEntry->bInstanceSynced : false
```

<a id="sym-1159040"></a>

## UBlackboardData::GetKey

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 82 · function

```
const FBlackboardEntry * UBlackboardData::GetKey(FBlackboard::FKey KeyID) const
```

AST · строки 82–97

```
84 Если (KeyID != FBlackboard::InvalidKey)
86   Если ((int32)KeyID >= (int32)FirstKeyID)
88     Возвращает &Keys[(int32)KeyID - (int32)FirstKeyID]
90   Иначе
90     Если (Parent)
92       Возвращает Parent->GetKey(KeyID)
96 Возвращает NULL
```

<a id="sym-1159041"></a>

## UBlackboardData::GetNumKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 99 · function

```
int32 UBlackboardData::GetNumKeys() const
```

AST · строки 99–102

```
101 Возвращает (int32)FirstKeyID + Keys.Num()
```

<a id="sym-1159042"></a>

## UBlackboardData::InternalGetKeyID

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 104 · function

```
FBlackboard::FKey UBlackboardData::InternalGetKeyID(const FName & KeyName,EKeyLookupMode LookupMode) const
```

AST · строки 104–118

```
106 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); KeyIndex++)
108   Если (Keys[KeyIndex].EntryName == KeyName)
110     Объявляет — const int32 OffsetKey = KeyIndex + (int32)FirstKeyID;
111     Вызывает check(FBlackboard::FKey(OffsetKey) != FBlackboard::InvalidKey)
113     Возвращает FBlackboard::FKey(OffsetKey)
117 Возвращает Parent && (LookupMode == CheckParentKeys) ? Parent->InternalGetKeyID(KeyName, LookupMode) : FBlackboard::InvalidKey
```

<a id="sym-1159043"></a>

## UBlackboardData::IsValid

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 120 · function

```
bool UBlackboardData::IsValid() const
```

AST · строки 120–138

```
122 Если (Parent)
124   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); KeyIndex++)
126     Объявляет — const FBlackboard::FKey KeyID = Parent->InternalGetKeyID(Keys[KeyIndex].EntryName, CheckParentKeys);
127     Если (KeyID != FBlackboard::InvalidKey)
129       Вызывает UE_LOGF(LogBehaviorTree, Error, "Blackboard asset (%ls) has duplicated key (%ls) in parent chain!", *GetName(), *Keys[KeyIndex].EntryName.ToString())
132       Возвращает false
137 Возвращает true
```

<a id="sym-1159044"></a>

## UBlackboardData::UpdateIfHasSynchronizedKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 140 · function

```
void UBlackboardData::UpdateIfHasSynchronizedKeys()
```

AST · строки 140–147

```
142 Записывает в bHasSynchronizedKeys значение Parent != nullptr && Parent->bHasSynchronizedKeys
143 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num() && bHasSynchronizedKeys == false; ++KeyIndex)
145   Обновляет bHasSynchronizedKeys операцией |= с Keys[KeyIndex].bInstanceSynced
```

<a id="sym-1159045"></a>

## UBlackboardData::PostInitProperties

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 149 · function

```
void UBlackboardData::PostInitProperties()
```

AST · строки 149–156

```
151 Вызывает Super::PostInitProperties()
152 Если (HasAnyFlags(RF_NeedPostLoad | RF_ClassDefaultObject) == false)
154   Вызывает UpdatePersistentKeys(*this)
```

<a id="sym-1159046"></a>

## UBlackboardData::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 158 · function

```
void UBlackboardData::PostLoad()
```

AST · строки 158–174

```
160 Вызывает Super::PostLoad()
167 Если (Parent)
169   Вызывает Parent->ConditionalPostLoad()
172 Вызывает UpdateParentKeys()
173 Вызывает UpdateIfHasSynchronizedKeys()
```

<a id="sym-1159047"></a>

## UBlackboardData::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 177 · function

```
void UBlackboardData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 177–216

```
179 Объявляет — static const FName NAME_Parent = GET_MEMBER_NAME_CHECKED(UBlackboardData, Parent);
180 Объявляет — static const FName NAME_InstanceSynced = GET_MEMBER_NAME_CHECKED(FBlackboardEntry, bInstanceSynced);
181 Объявляет — static const FName NAME_Keys = GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys);
183 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
185 Если (PropertyChangedEvent.Property)
187   Если (PropertyChangedEvent.Property->GetFName() == NAME_Parent)
190     Если (Parent && Parent->IsChildOf(*this))
192       Вызывает UE_LOGF(LogBehaviorTree, Warning, "Blackboard asset (%ls) has (%ls) in parent chain! Clearing value to avoid cycle.", *GetNameSafe(Parent), *GetNameSafe(this))
195       Записывает в Parent значение NULL
198     Вызывает UpdateParentKeys()
201   Если (PropertyChangedEvent.Property->GetFName() == NAME_InstanceSynced || PropertyChangedEvent.Property->GetFName() == NAME_Parent)
203     Вызывает UpdateIfHasSynchronizedKeys()
206 Если (PropertyChangedEvent.MemberProperty)
208   Если (PropertyChangedEvent.MemberProperty->GetFName() == NAME_Keys)
211     Вызывает PropagateKeyChangesToDerivedBlackboardAssets()
215 Вызывает UBlackboardData::OnBlackboardDataChanged.Broadcast(this)
```

<a id="sym-1159048"></a>

## UBlackboardData::PropagateKeyChangesToDerivedBlackboardAssets

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 219 · function

```
void UBlackboardData::PropagateKeyChangesToDerivedBlackboardAssets()
```

AST · строки 219–230

```
221 Цикл — for (TObjectIterator<UBlackboardData> It; It; ++It)
223   Если (It->Parent == this)
225     Вызывает It->UpdateParentKeys()
226     Вызывает It->UpdateIfHasSynchronizedKeys()
227     Вызывает It->PropagateKeyChangesToDerivedBlackboardAssets()
```

<a id="sym-1159049"></a>

## ContainsKeyName

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 232 · function

```
bool ContainsKeyName(FName KeyName,const TArray<FBlackboardEntry> & Keys,const TArray<FBlackboardEntry> & ParentKeys)
```

AST · строки 232–251

```
234 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); KeyIndex++)
236   Если (Keys[KeyIndex].EntryName == KeyName)
238     Возвращает true
242 Цикл — for (int32 KeyIndex = 0; KeyIndex < ParentKeys.Num(); KeyIndex++)
244   Если (ParentKeys[KeyIndex].EntryName == KeyName)
246     Возвращает true
250 Возвращает false
```

<a id="sym-1159050"></a>

## UBlackboardData::UpdateParentKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 253 · function

```
void UBlackboardData::UpdateParentKeys()
```

AST · строки 253–282

```
255 Если (Parent == this)
257   Записывает в Parent значение NULL
260 Вызывает UpdateKeyIDs()
261 Вызывает UpdatePersistentKeys(*this)
263 Ветка препроцессора — #if WITH_EDITORONLY_DATA
266   Вызывает ParentKeys.Reset()
268   Цикл — for (UBlackboardData* It = Parent; It; It = It->Parent)
270     Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
272       Объявляет — const bool bAlreadyExist = ContainsKeyName(It->Keys[KeyIndex].EntryName, Keys, ParentKeys);
273       Если (!bAlreadyExist)
275         Вызывает ParentKeys.Add(It->Keys[KeyIndex])
281 Вызывает OnUpdateKeys.Broadcast(this)
```

<a id="sym-1159051"></a>

## UBlackboardData::UpdateKeyIDs

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 284 · function

```
void UBlackboardData::UpdateKeyIDs()
```

AST · строки 284–290

```
286 Объявляет — const int32 FirstKeyIDInt = Parent ? Parent->GetNumKeys() : 0;
287 Вызывает check(FBlackboard::FKey(FirstKeyIDInt) != FBlackboard::InvalidKey)
289 Записывает в FirstKeyID значение FBlackboard::FKey(FirstKeyIDInt)
```

<a id="sym-1159052"></a>

## UBlackboardData::UpdateDeprecatedKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 292 · function

```
void UBlackboardData::UpdateDeprecatedKeys()
```

AST · строки 292–306

```
294 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); KeyIndex++)
296   Объявляет — FBlackboardEntry& Entry = Keys[KeyIndex];
297   Если (Entry.KeyType)
299     Объявляет — UBlackboardKeyType* UpdatedKey = Entry.KeyType->UpdateDeprecatedKey();
300     Если (UpdatedKey)
302       Записывает в Entry.KeyType значение UpdatedKey
```

<a id="sym-1159053"></a>

## UBlackboardData::IsChildOf

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardData.cpp, строка 308 · function

```
bool UBlackboardData::IsChildOf(const UBlackboardData & OtherAsset) const
```

AST · строки 308–319

```
310 Объявляет — const UBlackboardData* TmpParent = Parent;
313 Цикл с условием — while (TmpParent != nullptr && TmpParent != &OtherAsset)
315   Записывает в TmpParent значение TmpParent->Parent
318 Возвращает (TmpParent == &OtherAsset)
```

<a id="sym-1159054"></a>

## BlueprintNodeHelpers::GetPropertiesMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 19 · function

```
uint16 BlueprintNodeHelpers::GetPropertiesMemorySize(const TArray<FProperty * > & PropertyData)
```

AST · строки 19–33

```
21 Объявляет — int32 TotalMem = 0;
22 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyData.Num(); PropertyIndex++)
24   Обновляет TotalMem операцией += с PropertyData[PropertyIndex]->GetSize()
27 Если (TotalMem > MAX_uint16)
29   Записывает в TotalMem значение 0
32 Возвращает IntCastChecked<uint16>(TotalMem)
```

<a id="sym-1159055"></a>

## BlueprintNodeHelpers::CanUsePropertyType

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 38 · function

```
bool BlueprintNodeHelpers::CanUsePropertyType(const FProperty * TestProperty)
```

AST · строки 38–61

```
40 Если (TestProperty->IsA(FNumericProperty::StaticClass()) || TestProperty->IsA(FBoolProperty::StaticClass()) || TestProperty->IsA(FNameProperty::StaticClass()) || TestProperty->IsA(FStrProperty::StaticClass()) || TestProperty->IsA(FTextProperty::StaticClass()) )
46   Возвращает true
49 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(TestProperty);
50 Если (StructProp)
52   Объявляет — FString CPPType = StructProp->GetCPPType(NULL, CPPF_None);
53   Если (CPPType.Contains(GET_STRUCT_NAME_CHECKED(FVector)) || CPPType.Contains(GET_STRUCT_NAME_CHECKED(FRotator)))
56     Возвращает true
60 Возвращает false
```

<a id="sym-1159056"></a>

## BlueprintNodeHelpers::CollectPropertyData

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 63 · function

```
void BlueprintNodeHelpers::CollectPropertyData(const UObject * Ob,const UClass * StopAtClass,TArray<FProperty * > & PropertyData)
```

AST · строки 63–90

```
65 Вызывает UE_LOGF(LogBehaviorTree, Verbose, "Looking for runtime properties of class: %ls", *GetNameSafe(Ob->GetClass()))
67 Вызывает PropertyData.Reset()
68 Цикл — for (FProperty* TestProperty = Ob->GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
71   Если (TestProperty->GetOwner<UObject>() == StopAtClass)
73     Выходит из ближайшего цикла или switch — break;
77   Если (TestProperty->HasAnyPropertyFlags(CPF_Transient) || TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance) == false)
80     Переходит к следующей итерации — continue;
84   Если (CanUsePropertyType(TestProperty))
86     Вызывает UE_LOGF(LogBehaviorTree, Verbose, "> name: '%ls'", *GetNameSafe(TestProperty))
87     Вызывает PropertyData.Add(TestProperty)
```

<a id="sym-1159057"></a>

## BlueprintNodeHelpers::DescribeProperty

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 92 · function

```
FString BlueprintNodeHelpers::DescribeProperty(const FProperty * Prop,const uint8 * PropertyAddr)
```

AST · строки 92–133

```
94 Объявляет — FString ExportedStringValue;
95 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Prop);
96 Объявляет — const FFloatProperty* FloatProp = CastField<const FFloatProperty>(Prop);
98 Если (StructProp && StructProp->GetCPPType(NULL, CPPF_None).Contains(GET_STRUCT_NAME_CHECKED(FBlackboardKeySelector)))
101   Объявляет — const FBlackboardKeySelector* PropertyValue = (const FBlackboardKeySelector*)PropertyAddr;
102   Записывает в ExportedStringValue значение PropertyValue->SelectedKeyName.ToString()
104 Иначе
104   Если (StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(TBaseStructure<FGameplayTag>::Get()))
106     Записывает в ExportedStringValue значение ((const FGameplayTag*)PropertyAddr)->ToString()
108     Ветка препроцессора — #if WITH_EDITOR
109       Объявляет — const FString CategoryLimit = StructProp->GetMetaData(TEXT("Categories"));
110       Если (!CategoryLimit.IsEmpty() && ExportedStringValue.StartsWith(CategoryLimit))
112         Вызывает ExportedStringValue.MidInline(CategoryLimit.Len(), MAX_int32, EAllowShrinking::No)
116   Иначе
116     Если (StructProp && StructProp->Struct->IsChildOf(FValueOrBlackboardKeyBase::StaticStruct()))
118       Записывает в ExportedStringValue значение reinterpret_cast<const FValueOrBlackboardKeyBase*>(PropertyAddr)->ToString()
120     Иначе
120       Если (FloatProp)
123         Объявляет — const float FloatValue = FloatProp->GetPropertyValue(PropertyAddr);
124         Записывает в ExportedStringValue значение FString::SanitizeFloat(FloatValue)
126       Иначе
128         Вызывает Prop->ExportTextItem_Direct(ExportedStringValue, PropertyAddr, nullptr, nullptr, PPF_PropertyWindow | PPF_SimpleObjectText, nullptr)
131 Объявляет — const bool bIsBool = Prop->IsA(FBoolProperty::StaticClass());
132 Возвращает FString::Printf(TEXT("%s: %s"), *FName::NameToDisplayString(Prop->GetName(), bIsBool), *ExportedStringValue)
```

<a id="sym-1159058"></a>

## BlueprintNodeHelpers::CollectBlackboardSelectors

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 135 · function

```
void BlueprintNodeHelpers::CollectBlackboardSelectors(const UObject * Ob,const UClass * StopAtClass,TArray<FName> & KeyNames)
```

AST · строки 135–159

```
137 Цикл — for (FProperty* TestProperty = Ob->GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
140   Если (TestProperty->GetOwner<UObject>() == StopAtClass)
142     Выходит из ближайшего цикла или switch — break;
146   Если (TestProperty->HasAnyPropertyFlags(CPF_Transient) || TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
149     Переходит к следующей итерации — continue;
152   Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(TestProperty);
153   Если (StructProp && StructProp->GetCPPType(NULL, CPPF_None).Contains(GET_STRUCT_NAME_CHECKED(FBlackboardKeySelector)))
155     Объявляет — const FBlackboardKeySelector* PropData = TestProperty->ContainerPtrToValuePtr<FBlackboardKeySelector>(Ob);
156     Вызывает KeyNames.AddUnique(PropData->SelectedKeyName)
```

<a id="sym-1159059"></a>

## BlueprintNodeHelpers::ResolveBlackboardSelectors

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 161 · function

```
void BlueprintNodeHelpers::ResolveBlackboardSelectors(UObject & Ob,const UClass & StopAtClass,const UBlackboardData & BlackboardAsset)
```

AST · строки 161–178

```
163 Цикл — for (FProperty* TestProperty = Ob.GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
166   Если (TestProperty->GetOwner<UObject>() == &StopAtClass)
168     Выходит из ближайшего цикла или switch — break;
171   Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(TestProperty);
172   Если (StructProp && StructProp->GetCPPType(NULL, CPPF_None).Contains(GET_STRUCT_NAME_CHECKED(FBlackboardKeySelector)))
174     Объявляет — FBlackboardKeySelector* PropData = const_cast<FBlackboardKeySelector*>(TestProperty->ContainerPtrToValuePtr<FBlackboardKeySelector>(&Ob));
175     Вызывает PropData->ResolveSelectedKey(BlackboardAsset)
```

<a id="sym-1159060"></a>

## BlueprintNodeHelpers::HasAnyBlackboardSelectors

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 180 · function

```
bool BlueprintNodeHelpers::HasAnyBlackboardSelectors(const UObject * Ob,const UClass * StopAtClass)
```

AST · строки 180–208

```
182 Объявляет — bool bResult = false;
184 Цикл — for (FProperty* TestProperty = Ob->GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
187   Если (TestProperty->GetOwner<UObject>() == StopAtClass)
189     Выходит из ближайшего цикла или switch — break;
193   Если (TestProperty->HasAnyPropertyFlags(CPF_Transient) || TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
196     Переходит к следующей итерации — continue;
199   Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(TestProperty);
200   Если (StructProp && StructProp->GetCPPType(NULL, CPPF_None).Contains(GET_STRUCT_NAME_CHECKED(FBlackboardKeySelector)))
202     Записывает в bResult значение true
203     Выходит из ближайшего цикла или switch — break;
207 Возвращает bResult
```

<a id="sym-1159061"></a>

## BlueprintNodeHelpers::CollectPropertyDescription

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 212 · function

```
FString BlueprintNodeHelpers::CollectPropertyDescription(const UObject * Ob,const UClass * StopAtClass,const TArray<FProperty * > & InPropertiesToSkip)
```

AST · строки 212–215

```
214 Возвращает CollectPropertyDescription(Ob, StopAtClass, [&InPropertiesToSkip](FProperty* InTestProperty){ return InPropertiesToSkip.Contains(InTestProperty); })
```

<a id="sym-1159062"></a>

## BlueprintNodeHelpers::CollectPropertyDescription::__anond79e910f0102

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 214 · function

```
BlueprintNodeHelpers::CollectPropertyDescription::__anond79e910f0102(FProperty* InTestProperty)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [&InPropertiesToSkip]
214 Возвращает InPropertiesToSkip.Contains(InTestProperty)
```

<a id="sym-1159063"></a>

## BlueprintNodeHelpers::CollectPropertyDescription

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 217 · function

```
FString BlueprintNodeHelpers::CollectPropertyDescription(const UObject * Ob,const UClass * StopAtClass,TFunctionRef<bool (FProperty *)> ShouldSkipProperty)
```

AST · строки 217–252

```
219 Объявляет — FString RetString;
220 Цикл — for (FProperty* TestProperty = Ob->GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
223   Если (TestProperty->GetOwner<UObject>() == StopAtClass)
225     Выходит из ближайшего цикла или switch — break;
229   Если (TestProperty->HasAnyPropertyFlags(CPF_Transient) || TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance) || ShouldSkipProperty(TestProperty))
233     Переходит к следующей итерации — continue;
236   Если (TestProperty->IsA(FSoftClassProperty::StaticClass()) || TestProperty->IsA(FClassProperty::StaticClass()) || TestProperty->IsA(FStructProperty::StaticClass()) || CanUsePropertyType(TestProperty))
241     Если (RetString.Len())
243       Вызывает RetString.AppendChar(TEXT('\n'))
246     Объявляет — const uint8* PropData = TestProperty->ContainerPtrToValuePtr<uint8>(Ob);
247     Обновляет RetString операцией += с DescribeProperty(TestProperty, PropData)
251 Возвращает RetString
```

<a id="sym-1159064"></a>

## BlueprintNodeHelpers::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 254 · function

```
void BlueprintNodeHelpers::DescribeRuntimeValues(const UObject * Ob,const TArray<FProperty * > & PropertyData,TArray<FString> & RuntimeValues)
```

AST · строки 254–263

```
256 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyData.Num(); PropertyIndex++)
258   Объявляет — FProperty* TestProperty = PropertyData[PropertyIndex];
259   Объявляет — const uint8* PropAddr = TestProperty->ContainerPtrToValuePtr<uint8>(Ob);
261   Вызывает RuntimeValues.Add(DescribeProperty(TestProperty, PropAddr))
```

<a id="sym-1159065"></a>

## BlueprintNodeHelpers::FindNodeOwner

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 265 · function

```
bool BlueprintNodeHelpers::FindNodeOwner(AActor * OwningActor,UBTNode * Node,UBehaviorTreeComponent * & OwningComp,int32 & OwningInstanceIdx)
```

AST · строки 265–294

```
267 Объявляет — bool bFound = false;
269 Объявляет — APawn* OwningPawn = Cast<APawn>(OwningActor);
270 Если (OwningPawn && OwningPawn->GetController())
272   Записывает в bFound значение FindNodeOwner(OwningPawn->GetController(), Node, OwningComp, OwningInstanceIdx)
275 Если (OwningActor && !bFound)
277   Перебор — for (UActorComponent* Component : OwningActor->GetComponents())
279     Если (UBehaviorTreeComponent* BTComp = Cast<UBehaviorTreeComponent>(Component))
281       Объявляет — const int32 InstanceIdx = BTComp->FindInstanceContainingNode(Node);
282       Если (InstanceIdx != INDEX_NONE)
284         Записывает в OwningComp значение BTComp
285         Записывает в OwningInstanceIdx значение InstanceIdx
286         Записывает в bFound значение true
287         Выходит из ближайшего цикла или switch — break;
293 Возвращает bFound
```

<a id="sym-1159066"></a>

## BlueprintNodeHelpers::AbortLatentActions

Source/Runtime/AIModule/Private/BehaviorTree/BlueprintNodeHelpers.cpp, строка 296 · function

```
void BlueprintNodeHelpers::AbortLatentActions(UActorComponent & OwnerOb,const UObject & Ob)
```

AST · строки 296–307

```
298 Если (!OwnerOb.HasAnyFlags(RF_BeginDestroyed) && OwnerOb.GetOwner())
300   Объявляет — UWorld* MyWorld = OwnerOb.GetOwner()->GetWorld();
301   Если (MyWorld)
303     Вызывает MyWorld->GetLatentActionManager().RemoveActionsForObject(MakeWeakObjectPtr(const_cast<UObject*>(&Ob)))
304     Вызывает MyWorld->GetTimerManager().ClearAllTimersForObject(&Ob)
```

<a id="sym-1159067"></a>

## UBTComposite_Selector::UBTComposite_Selector

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Selector.cpp, строка 7 · function

```
UBTComposite_Selector::UBTComposite_Selector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "Selector"
```

<a id="sym-1159068"></a>

## UBTComposite_Selector::GetNextChildHandler

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Selector.cpp, строка 12 · function

```
int32 UBTComposite_Selector::GetNextChildHandler(FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

AST · строки 12–29

```
15 Объявляет — int32 NextChildIdx = BTSpecialChild::ReturnToParent;
17 Если (PrevChild == BTSpecialChild::NotInitialized)
20   Записывает в NextChildIdx значение 0
22 Иначе
22   Если (LastResult == EBTNodeResult::Failed && (PrevChild + 1) < GetChildrenNum())
25     Записывает в NextChildIdx значение PrevChild + 1
28 Возвращает NextChildIdx
```

<a id="sym-1159069"></a>

## UBTComposite_Selector::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Selector.cpp, строка 33 · function

```
FName UBTComposite_Selector::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Composite.Selector.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FName("BTEditor.Graph.BTNode.Composite.Selector.Icon")
```

<a id="sym-1159070"></a>

## UBTComposite_Sequence::UBTComposite_Sequence

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Sequence.cpp, строка 7 · function

```
UBTComposite_Sequence::UBTComposite_Sequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "Sequence"
```

<a id="sym-1159071"></a>

## UBTComposite_Sequence::GetNextChildHandler

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Sequence.cpp, строка 12 · function

```
int32 UBTComposite_Sequence::GetNextChildHandler(FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

AST · строки 12–29

```
15 Объявляет — int32 NextChildIdx = BTSpecialChild::ReturnToParent;
17 Если (PrevChild == BTSpecialChild::NotInitialized)
20   Записывает в NextChildIdx значение 0
22 Иначе
22   Если (LastResult == EBTNodeResult::Succeeded && (PrevChild + 1) < GetChildrenNum())
25     Записывает в NextChildIdx значение PrevChild + 1
28 Возвращает NextChildIdx
```

<a id="sym-1159072"></a>

## UBTComposite_Sequence::CanAbortLowerPriority

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Sequence.cpp, строка 33 · function

```
bool UBTComposite_Sequence::CanAbortLowerPriority() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–37

```
36 Возвращает false
```

<a id="sym-1159073"></a>

## UBTComposite_Sequence::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_Sequence.cpp, строка 39 · function

```
FName UBTComposite_Sequence::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Composite.Sequence.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FName("BTEditor.Graph.BTNode.Composite.Sequence.Icon")
```

<a id="sym-1159074"></a>

## UBTComposite_SimpleParallel::UBTComposite_SimpleParallel

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 11 · function

```
UBTComposite_SimpleParallel::UBTComposite_SimpleParallel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение "Simple Parallel"
14 Вызывает INIT_COMPOSITE_NODE_NOTIFY_FLAGS()
15 Записывает в bApplyDecoratorScope значение true
```

<a id="sym-1159075"></a>

## UBTComposite_SimpleParallel::GetNextChildHandler

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 18 · function

```
int32 UBTComposite_SimpleParallel::GetNextChildHandler(FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

AST · строки 18–51

```
20 Объявляет — FBTParallelMemory* MyMemory = GetNodeMemory<FBTParallelMemory>(SearchData);
21 Объявляет — int32 NextChildIdx = BTSpecialChild::ReturnToParent;
23 Если (PrevChild == BTSpecialChild::NotInitialized)
25   Записывает в NextChildIdx значение EBTParallelChild::MainTask
26   Записывает в MyMemory->MainTaskResult значение EBTNodeResult::Failed
27   Записывает в MyMemory->bRepeatMainTask значение false
29 Иначе
29   Если ((MyMemory->bMainTaskIsActive || MyMemory->bForceBackgroundTree) && !SearchData.OwnerComp.IsRestartPending())
33     Записывает в NextChildIdx значение EBTParallelChild::BackgroundTree
34     Записывает в MyMemory->bForceBackgroundTree значение false
36   Иначе
36     Если (MyMemory->bRepeatMainTask)
38       Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Repeating main task of %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
39       Записывает в NextChildIdx значение EBTParallelChild::MainTask
40       Записывает в MyMemory->bRepeatMainTask значение false
43 Если ((PrevChild == NextChildIdx) && (MyMemory->LastSearchId == SearchData.SearchId))
46   Записывает в SearchData.bPostponeSearch значение true
49 Записывает в MyMemory->LastSearchId значение SearchData.SearchId
50 Возвращает NextChildIdx
```

<a id="sym-1159076"></a>

## UBTComposite_SimpleParallel::NotifyChildExecution

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 53 · function

```
void UBTComposite_SimpleParallel::NotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

AST · строки 53–108

```
55 Объявляет — FBTParallelMemory* MyMemory = (FBTParallelMemory*)NodeMemory;
56 Если (ChildIdx == EBTParallelChild::MainTask)
58   Записывает в MyMemory->MainTaskResult значение NodeResult
60   Если (NodeResult == EBTNodeResult::InProgress)
62     Объявляет — EBTTaskStatus::Type Status = OwnerComp.GetTaskStatus(Children[EBTParallelChild::MainTask].ChildTask);
63     Если (Status == EBTTaskStatus::Active)
67       Записывает в MyMemory->bMainTaskIsActive значение true
68       Записывает в MyMemory->bForceBackgroundTree значение false
70       Вызывает OwnerComp.RegisterParallelTask(Children[EBTParallelChild::MainTask].ChildTask)
71       Вызывает RequestDelayedExecution(OwnerComp, EBTNodeResult::Succeeded)
74   Иначе
74     Если (MyMemory->bMainTaskIsActive)
76       Записывает в MyMemory->bMainTaskIsActive значение false
79       Объявляет — FBehaviorTreeSearchData FakeSearchData(OwnerComp);
80       Вызывает NotifyDecoratorsOnDeactivation(FakeSearchData, ChildIdx, NodeResult, true /*bIsRequestInSameInstance*/)
82       Объявляет — const int32 MyInstanceIdx = OwnerComp.FindInstanceContainingNode(this);
85       Вызывает check(MyInstanceIdx < MAX_uint16)
86       Вызывает OwnerComp.UnregisterParallelTask(Children[EBTParallelChild::MainTask].ChildTask, static_cast<uint16>(MyInstanceIdx))
87       Если (NodeResult != EBTNodeResult::Aborted && !MyMemory->bRepeatMainTask)
90         Если (FinishMode == EBTParallelMode::AbortBackground)
92           Вызывает OwnerComp.RequestExecution((UBTCompositeNode*)this, MyInstanceIdx, Children[EBTParallelChild::MainTask].ChildTask, EBTParallelChild::MainTask, NodeResult)
98     Иначе
98       Если (NodeResult == EBTNodeResult::Succeeded && FinishMode == EBTParallelMode::WaitForBackground)
103         Записывает в MyMemory->bForceBackgroundTree значение true
105         Вызывает RequestDelayedExecution(OwnerComp, EBTNodeResult::Succeeded)
```

<a id="sym-1159077"></a>

## UBTComposite_SimpleParallel::NotifyNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 110 · function

```
void UBTComposite_SimpleParallel::NotifyNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

AST · строки 110–126

```
112 Объявляет — FBTParallelMemory* MyMemory = GetNodeMemory<FBTParallelMemory>(SearchData);
113 Объявляет — const uint16 ActiveInstanceIdx = SearchData.OwnerComp.GetActiveInstanceIdx();
116 Если (!MyMemory->bMainTaskIsActive)
118   Записывает в NodeResult значение MyMemory->MainTaskResult
122 Если (Children.IsValidIndex(EBTParallelChild::MainTask))
124   Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(Children[EBTParallelChild::MainTask].ChildTask, ActiveInstanceIdx, EBTNodeUpdateMode::Remove))
```

<a id="sym-1159078"></a>

## UBTComposite_SimpleParallel::CanNotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 128 · function

```
bool UBTComposite_SimpleParallel::CanNotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

AST · строки 128–142

```
132 Если (ChildIdx == EBTParallelChild::MainTask)
134   Объявляет — FBTParallelMemory* MyMemory = GetNodeMemory<FBTParallelMemory>(SearchData);
135   Если (MyMemory->bMainTaskIsActive)
137     Возвращает false
141 Возвращает true
```

<a id="sym-1159079"></a>

## UBTComposite_SimpleParallel::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 144 · function

```
uint16 UBTComposite_SimpleParallel::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTParallelMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает sizeof(FBTParallelMemory)
```

<a id="sym-1159080"></a>

## UBTComposite_SimpleParallel::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 149 · function

```
void UBTComposite_SimpleParallel::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 149–152

```
151 Вызывает InitializeNodeMemory<FBTParallelMemory>(NodeMemory, InitType)
```

<a id="sym-1159081"></a>

## UBTComposite_SimpleParallel::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 154 · function

```
void UBTComposite_SimpleParallel::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 154–157

```
156 Вызывает CleanupNodeMemory<FBTParallelMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159082"></a>

## UBTComposite_SimpleParallel::CanPushSubtree

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 159 · function

```
bool UBTComposite_SimpleParallel::CanPushSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx) const
```

AST · строки 159–162

```
161 Возвращает (ChildIdx != EBTParallelChild::MainTask)
```

<a id="sym-1159083"></a>

## UBTComposite_SimpleParallel::SetChildOverride

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 164 · function

```
void UBTComposite_SimpleParallel::SetChildOverride(FBehaviorTreeSearchData & SearchData,int8 Index) const
```

AST · строки 164–175

```
168 Если (Index == EBTParallelChild::MainTask)
170   Объявляет — FBTParallelMemory* MyMemory = GetNodeMemory<FBTParallelMemory>(SearchData);
171   Записывает в MyMemory->bRepeatMainTask значение true
173   Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Log, TEXT("Main task of %s will be repeated."), *UBehaviorTreeTypes::DescribeNodeHelper(this))
```

<a id="sym-1159084"></a>

## UBTComposite_SimpleParallel::DescribeFinishMode

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 177 · function

```
FString UBTComposite_SimpleParallel::DescribeFinishMode(EBTParallelMode::Type Mode)
```

AST · строки 177–181

```
179 Объявляет — static FString FinishDesc[] = { TEXT("AbortBackground"), TEXT("WaitForBackground") };
180 Возвращает FinishDesc[Mode]
```

<a id="sym-1159085"></a>

## UBTComposite_SimpleParallel::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 183 · function

```
FString UBTComposite_SimpleParallel::GetStaticDescription() const
```

AST · строки 183–189

```
185 Объявляет — static FString FinishDesc[] = { TEXT("finish with main task"), TEXT("wait for subtree") };
187 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), FinishMode < 2 ? *FinishDesc[FinishMode] : TEXT(""))
```

<a id="sym-1159086"></a>

## UBTComposite_SimpleParallel::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 191 · function

```
void UBTComposite_SimpleParallel::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 191–205

```
193 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
195 Если (Verbosity == EBTDescriptionVerbosity::Detailed)
197   Объявляет — FBTParallelMemory* MyMemory = (FBTParallelMemory*)NodeMemory;
198   Вызывает Values.Add(FString::Printf(TEXT("main task: %s"), MyMemory->bMainTaskIsActive ? TEXT("active") : TEXT("not active")))
200   Если (MyMemory->bForceBackgroundTree)
202     Вызывает Values.Add(TEXT("force background tree"))
```

<a id="sym-1159087"></a>

## UBTComposite_SimpleParallel::CanAbortLowerPriority

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 209 · function

```
bool UBTComposite_SimpleParallel::CanAbortLowerPriority() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–212

```
211 Возвращает false
```

<a id="sym-1159088"></a>

## UBTComposite_SimpleParallel::CanAbortSelf

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 214 · function

```
bool UBTComposite_SimpleParallel::CanAbortSelf() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–217

```
216 Возвращает false
```

<a id="sym-1159089"></a>

## UBTComposite_SimpleParallel::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Composites/BTComposite_SimpleParallel.cpp, строка 219 · function

```
FName UBTComposite_SimpleParallel::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Composite.SimpleParallel.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FName("BTEditor.Graph.BTNode.Composite.SimpleParallel.Icon")
```

<a id="sym-1159090"></a>

## UBTDecorator_Blackboard::UBTDecorator_Blackboard

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 11 · function

```
UBTDecorator_Blackboard::UBTDecorator_Blackboard(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение "Blackboard Based Condition"
14 Записывает в NotifyObserver значение EBTBlackboardRestart::ResultChange
```

<a id="sym-1159091"></a>

## UBTDecorator_Blackboard::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 17 · function

```
bool UBTDecorator_Blackboard::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 17–23

```
19 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
22 Возвращает BlackboardComp && EvaluateOnBlackboard(*BlackboardComp)
```

<a id="sym-1159092"></a>

## UBTDecorator_Blackboard::EvaluateOnBlackboard

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 25 · function

```
bool UBTDecorator_Blackboard::EvaluateOnBlackboard(const UBlackboardComponent & BlackboardComp) const
```

AST · строки 25–58

```
27 Объявляет — bool bResult = false;
28 Если (BlackboardKey.SelectedKeyType)
30   Объявляет — UBlackboardKeyType* KeyCDO = BlackboardKey.SelectedKeyType->GetDefaultObject<UBlackboardKeyType>();
31   Объявляет — const uint8* KeyMemory = BlackboardComp.GetKeyRawData(BlackboardKey.GetSelectedKeyID());
34   Если (ensure(KeyCDO != NULL) && (KeyMemory != NULL))
36     Объявляет — const EBlackboardKeyOperation::Type Op = KeyCDO->GetTestOperation();
37     Выбор ветви — switch (Op)
39       Ветка EBlackboardKeyOperation::Basic
40         Записывает в bResult значение KeyCDO->WrappedTestBasicOperation(BlackboardComp, KeyMemory, (EBasicKeyOperation::Type)OperationType)
41         Выходит из ближайшего цикла или switch — break;
43       Ветка EBlackboardKeyOperation::Arithmetic
44         Записывает в bResult значение KeyCDO->WrappedTestArithmeticOperation(BlackboardComp, KeyMemory, (EArithmeticKeyOperation::Type)OperationType, IntValue, FloatValue)
45         Выходит из ближайшего цикла или switch — break;
47       Ветка EBlackboardKeyOperation::Text
48         Записывает в bResult значение KeyCDO->WrappedTestTextOperation(BlackboardComp, KeyMemory, (ETextKeyOperation::Type)OperationType, StringValue)
49         Выходит из ближайшего цикла или switch — break;
51       Ветка default
52         Выходит из ближайшего цикла или switch — break;
57 Возвращает bResult
```

<a id="sym-1159093"></a>

## UBTDecorator_Blackboard::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 60 · function

```
EBlackboardNotificationResult UBTDecorator_Blackboard::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 60–77

```
62 Объявляет — UBehaviorTreeComponent* BehaviorComp = (UBehaviorTreeComponent*)Blackboard.GetBrainComponent();
63 Если (BehaviorComp == nullptr)
65   Возвращает EBlackboardNotificationResult::RemoveObserver
68 Если (BlackboardKey.GetSelectedKeyID() == ChangedKeyID)
72   Объявляет — const EBTDecoratorAbortRequest RequestMode = (NotifyObserver == EBTBlackboardRestart::ValueChange) ? EBTDecoratorAbortRequest::ConditionPassing : EBTDecoratorAbortRequest::ConditionResultChanged;
73   Вызывает ConditionalFlowAbort(*BehaviorComp, RequestMode)
76 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159094"></a>

## UBTDecorator_Blackboard::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 79 · function

```
void UBTDecorator_Blackboard::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 79–93

```
81 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
83 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
84 Объявляет — FString DescKeyValue;
86 Если (BlackboardComp)
88   Записывает в DescKeyValue значение BlackboardComp->DescribeKeyValue(BlackboardKey.GetSelectedKeyID(), EBlackboardDescription::OnlyValue)
91 Объявляет — const bool bResult = BlackboardComp && EvaluateOnBlackboard(*BlackboardComp);
92 Вызывает Values.Add(FString::Printf(TEXT("value: %s (%s)"), *DescKeyValue, bResult ? TEXT("pass") : TEXT("fail")))
```

<a id="sym-1159095"></a>

## UBTDecorator_Blackboard::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 95 · function

```
FString UBTDecorator_Blackboard::GetStaticDescription() const
```

AST · строки 95–98

```
97 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *CachedDescription)
```

<a id="sym-1159096"></a>

## CacheOperationEnums

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 105 · function

```
void CacheOperationEnums()
```

AST · строки 105–124

```
107 Если (BasicOpEnum == NULL)
109   Записывает в BasicOpEnum значение StaticEnum<EBasicKeyOperation::Type>()
110   Вызывает check(BasicOpEnum)
113 Если (ArithmeticOpEnum == NULL)
115   Записывает в ArithmeticOpEnum значение StaticEnum<EArithmeticKeyOperation::Type>()
116   Вызывает check(ArithmeticOpEnum)
119 Если (TextOpEnum == NULL)
121   Записывает в TextOpEnum значение StaticEnum<ETextKeyOperation::Type>()
122   Вызывает check(TextOpEnum)
```

<a id="sym-1159097"></a>

## UBTDecorator_Blackboard::BuildDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 126 · function

```
void UBTDecorator_Blackboard::BuildDescription()
```

AST · строки 126–165

```
128 Объявляет — const UBlackboardData* BlackboardAsset = GetBlackboardAsset();
129 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(BlackboardKey.GetSelectedKeyID()) : NULL;
131 Объявляет — FString BlackboardDesc = "invalid";
132 Если (EntryInfo)
136   Если (EntryInfo->KeyType && EntryInfo->KeyType->GetClass() == BlackboardKey.SelectedKeyType)
138     Вызывает RefreshEnumBasedDecorator(*EntryInfo)
140     Объявляет — const FString KeyName = EntryInfo->EntryName.ToString();
141     Вызывает CacheOperationEnums()
143     Объявляет — const EBlackboardKeyOperation::Type Op = EntryInfo->KeyType->GetTestOperation();
144     Выбор ветви — switch (Op)
146       Ветка EBlackboardKeyOperation::Basic
147         Записывает в BlackboardDesc значение FString::Printf(TEXT("%s is %s"), *KeyName, *BasicOpEnum->GetDisplayNameTextByValue(OperationType).ToString())
148         Выходит из ближайшего цикла или switch — break;
150       Ветка EBlackboardKeyOperation::Arithmetic
151         Записывает в BlackboardDesc значение FString::Printf(TEXT("%s %s %s"), *KeyName, *ArithmeticOpEnum->GetDisplayNameTextByValue(OperationType).ToString(), *EntryInfo->KeyType->DescribeArithmeticParam(IntValue, FloatValue))
153         Выходит из ближайшего цикла или switch — break;
155       Ветка EBlackboardKeyOperation::Text
156         Записывает в BlackboardDesc значение FString::Printf(TEXT("%s %s [%s]"), *KeyName, *TextOpEnum->GetDisplayNameTextByValue(OperationType).ToString(), *StringValue)
157         Выходит из ближайшего цикла или switch — break;
159       Ветка default
159         Выходит из ближайшего цикла или switch — break;
164 Записывает в CachedDescription значение BlackboardDesc
```

<a id="sym-1159098"></a>

## UBTDecorator_Blackboard::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 167 · function

```
void UBTDecorator_Blackboard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 167–245

```
169 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
170 Если (PropertyChangedEvent.Property == NULL)
172   Завершает вызов без значения
175 Объявляет — const FName ChangedPropName = PropertyChangedEvent.Property->GetFName();
177 Объявляет — const FName SelectedKeyName = GET_MEMBER_NAME_CHECKED(FBlackboardKeySelector, SelectedKeyName);
178 Объявляет — const FName IntValueName = GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, IntValue);
179 Объявляет — const FName StringValueName = GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, StringValue);
181 Объявляет — const bool bIsEnumKey = BlackboardKey.SelectedKeyType == UBlackboardKeyType_Enum::StaticClass() || BlackboardKey.SelectedKeyType == UBlackboardKeyType_NativeEnum::StaticClass();
184 Если (bIsEnumKey && (ChangedPropName == SelectedKeyName || ChangedPropName == IntValueName || ChangedPropName == StringValueName))
186   Объявляет — const UBlackboardData* BlackboardAsset = GetBlackboardAsset();
187   Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(BlackboardKey.GetSelectedKeyID()) : nullptr;
188   Если (EntryInfo != nullptr)
190     Объявляет — const UEnum* EnumType = (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Enum::StaticClass()) ? ((UBlackboardKeyType_Enum*)(EntryInfo->KeyType))->EnumType : ((UBlackboardKeyType_NativeEnum*)(EntryInfo->KeyType))->EnumType;
194     Если (ChangedPropName == SelectedKeyName)
197       Если (EnumType != nullptr && EnumType->NumEnums())
199         Записывает в IntValue значение IntCastChecked<int32>(EnumType->GetValueByIndex(0))
200         Записывает в StringValue значение EnumType->GetNameStringByIndex(0)
202       Иначе
204         Записывает в IntValue значение INDEX_NONE
205         Вызывает StringValue.Reset()
208     Иначе
208       Если (ChangedPropName == IntValueName)
210         Записывает в StringValue значение (EnumType != nullptr) ? EnumType->GetNameStringByValue(IntValue) : TEXT("")
212       Иначе
212         Если (ChangedPropName == StringValueName)
214           Записывает в IntValue значение (EnumType != nullptr) ? IntCastChecked<int32>(EnumType->GetValueByNameString(StringValue)) : INDEX_NONE
219 Объявляет — const bool bKeyTypeChanged = (ChangedPropName == GET_MEMBER_NAME_CHECKED(FBlackboardKeySelector, SelectedKeyType));
221 Объявляет — const UBlackboardKeyType* KeyCDO = BlackboardKey.SelectedKeyType ? BlackboardKey.SelectedKeyType->GetDefaultObject<UBlackboardKeyType>() : NULL;
222 Если (bKeyTypeChanged || ChangedPropName == GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, BasicOperation))
224   Если (KeyCDO && KeyCDO->GetTestOperation() == EBlackboardKeyOperation::Basic)
226     Записывает в OperationType значение BasicOperation.GetIntValue()
229 Если (bKeyTypeChanged || ChangedPropName == GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, ArithmeticOperation))
231   Если (KeyCDO && KeyCDO->GetTestOperation() == EBlackboardKeyOperation::Arithmetic)
233     Записывает в OperationType значение ArithmeticOperation.GetIntValue()
236 Если (bKeyTypeChanged || ChangedPropName == GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, TextOperation))
238   Если (KeyCDO && KeyCDO->GetTestOperation() == EBlackboardKeyOperation::Text)
240     Записывает в OperationType значение TextOperation.GetIntValue()
244 Вызывает BuildDescription()
```

<a id="sym-1159099"></a>

## UBTDecorator_Blackboard::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 249 · function

```
void UBTDecorator_Blackboard::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 249–263

```
251 Вызывает Super::InitializeFromAsset(Asset)
253 Ветка препроцессора — #if WITH_EDITOR
255   Вызывает BuildDescription()
256   Ветка препроцессора — #else
257     Объявляет — const UBlackboardData* BlackboardAsset = GetBlackboardAsset();
258     Если (const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(BlackboardKey.GetSelectedKeyID()) : nullptr)
260       Вызывает RefreshEnumBasedDecorator(*EntryInfo)
```

<a id="sym-1159100"></a>

## UBTDecorator_Blackboard::RefreshEnumBasedDecorator

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Blackboard.cpp, строка 265 · function

```
void UBTDecorator_Blackboard::RefreshEnumBasedDecorator(const FBlackboardEntry & Entry)
```

AST · строки 265–296

```
267 Если (BlackboardKey.SelectedKeyType != UBlackboardKeyType_Enum::StaticClass() && BlackboardKey.SelectedKeyType != UBlackboardKeyType_NativeEnum::StaticClass())
270   Завершает вызов без значения
273 Объявляет — const UEnum* Enum = (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Enum::StaticClass()) ? ((UBlackboardKeyType_Enum*)(Entry.KeyType))->EnumType : ((UBlackboardKeyType_NativeEnum*)(Entry.KeyType))->EnumType;
276 Если (Enum == nullptr)
278   Завершает вызов без значения
283 Если (!StringValue.IsEmpty())
286   Объявляет — const FName Name = *StringValue;
287   Записывает в IntValue значение IntCastChecked<int32>(Enum->GetValueByName(Name))
289 Иначе
289   Если (IntValue >= 0 && IntValue < Enum->NumEnums())
293     Записывает в StringValue значение Enum->GetNameByIndex(IntValue).ToString()
294     Записывает в IntValue значение IntCastChecked<int32>(Enum->GetValueByIndex(IntValue))
```

<a id="sym-1159101"></a>

## UBTDecorator_BlackboardBase::UBTDecorator_BlackboardBase

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 9 · function

```
UBTDecorator_BlackboardBase::UBTDecorator_BlackboardBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "BlackboardBase"
13 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
17 Вызывает BlackboardKey.AllowNoneAsValue(GET_AI_CONFIG_VAR(bBlackboardKeyDecoratorAllowsNoneAsValue))
```

<a id="sym-1159102"></a>

## UBTDecorator_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 20 · function

```
void UBTDecorator_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 20–32

```
22 Вызывает Super::InitializeFromAsset(Asset)
24 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
26   Вызывает BlackboardKey.ResolveSelectedKey(*BBAsset)
28 Иначе
30   Вызывает BlackboardKey.InvalidateResolvedKey()
```

<a id="sym-1159103"></a>

## UBTDecorator_BlackboardBase::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 34 · function

```
void UBTDecorator_BlackboardBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 34–42

```
36 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
37 Если (BlackboardComp)
39   Объявляет — auto KeyID = BlackboardKey.GetSelectedKeyID();
40   Вызывает BlackboardComp->RegisterObserver(KeyID, this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTDecorator_BlackboardBase::OnBlackboardKeyValueChange))
```

<a id="sym-1159104"></a>

## UBTDecorator_BlackboardBase::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 44 · function

```
void UBTDecorator_BlackboardBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 44–51

```
46 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
47 Если (BlackboardComp)
49   Вызывает BlackboardComp->UnregisterObserversFrom(this)
```

<a id="sym-1159105"></a>

## UBTDecorator_BlackboardBase::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 53 · function

```
EBlackboardNotificationResult UBTDecorator_BlackboardBase::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 53–66

```
55 Объявляет — UBehaviorTreeComponent* BehaviorComp = (UBehaviorTreeComponent*)Blackboard.GetBrainComponent();
56 Если (BehaviorComp == nullptr)
58   Возвращает EBlackboardNotificationResult::RemoveObserver
61 Если (BlackboardKey.GetSelectedKeyID() == ChangedKeyID)
63   Вызывает BehaviorComp->RequestExecution(this)
65 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159106"></a>

## UBTDecorator_BlackboardBase::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 70 · function

```
FName UBTDecorator_BlackboardBase::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Blackboard.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Blackboard.Icon")
```

<a id="sym-1159107"></a>

## UBTDecorator_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlackboardBase.cpp, строка 75 · function

```
FString UBTDecorator_BlackboardBase::GetErrorMessage() const
```

AST · строки 75–82

```
77 Если (GetBlackboardAsset() == nullptr)
79   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
81 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159108"></a>

## UBTDecorator_BlueprintBase::UBTDecorator_BlueprintBase

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 12 · function

```
UBTDecorator_BlueprintBase::UBTDecorator_BlueprintBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–35

```
13 Инициализирует — : Super(ObjectInitializer)
15 Объявляет — UClass* StopAtClass = UBTDecorator_BlueprintBase::StaticClass();
16 Записывает в ReceiveTickImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveTick"), TEXT("ReceiveTickAI"), *this, *StopAtClass)
17 Записывает в ReceiveExecutionStartImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveExecutionStart"), TEXT("ReceiveExecutionStartAI"), *this, *StopAtClass)
18 Записывает в ReceiveExecutionFinishImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveExecutionFinish"), TEXT("ReceiveExecutionFinishAI"), *this, *StopAtClass)
19 Записывает в ReceiveObserverActivatedImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveObserverActivated"), TEXT("ReceiveObserverActivatedAI"), *this, *StopAtClass)
20 Записывает в ReceiveObserverDeactivatedImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveObserverDeactivated"), TEXT("ReceiveObserverDeactivatedAI"), *this, *StopAtClass)
21 Записывает в PerformConditionCheckImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("PerformConditionCheck"), TEXT("PerformConditionCheckAI"), *this, *StopAtClass)
23 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
24 Записывает в bNotifyBecomeRelevant значение ReceiveObserverActivatedImplementations != 0
25 Записывает в bNotifyCeaseRelevant значение ReceiveObserverDeactivatedImplementations != 0
26 Записывает в bNotifyTick значение ReceiveTickImplementations != 0
27 Записывает в bNotifyActivation значение ReceiveExecutionStartImplementations != 0
28 Записывает в bNotifyDeactivation значение ReceiveExecutionFinishImplementations != 0
29 Записывает в bShowPropertyDetails значение true
30 Записывает в bCheckConditionOnlyBlackBoardChanges значение false
31 Записывает в bIsObservingBB значение false
34 Записывает в bCreateNodeInstance значение true
```

<a id="sym-1159109"></a>

## UBTDecorator_BlueprintBase::InitializeProperties

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 37 · function

```
void UBTDecorator_BlueprintBase::InitializeProperties()
```

AST · строки 37–51

```
39 Если (HasAnyFlags(RF_ClassDefaultObject))
41   Объявляет — UClass* StopAtClass = UBTDecorator_BlueprintBase::StaticClass();
42   Вызывает BlueprintNodeHelpers::CollectPropertyData(this, StopAtClass, PropertyData)
44   Записывает в bIsObservingBB значение BlueprintNodeHelpers::HasAnyBlackboardSelectors(this, StopAtClass)
46 Иначе
49   Записывает в bIsObservingBB значение GetClass()->GetDefaultObject<UBTDecorator_BlueprintBase>()->bIsObservingBB
```

<a id="sym-1159110"></a>

## UBTDecorator_BlueprintBase::PostInitProperties

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 53 · function

```
void UBTDecorator_BlueprintBase::PostInitProperties()
```

AST · строки 53–64

```
55 Вызывает Super::PostInitProperties()
57 Вызывает InitializeProperties()
59 Если (PerformConditionCheckImplementations || bIsObservingBB)
61   Записывает в bNotifyBecomeRelevant значение true
62   Записывает в bNotifyCeaseRelevant значение true
```

<a id="sym-1159111"></a>

## UBTDecorator_BlueprintBase::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 66 · function

```
void UBTDecorator_BlueprintBase::PostLoad()
```

AST · строки 66–77

```
68 Вызывает Super::PostLoad()
70 Если (GetFlowAbortMode() != EBTFlowAbortMode::None && bIsObservingBB)
72   Вызывает ObservedKeyNames.Reset()
73   Объявляет — UClass* StopAtClass = UBTDecorator_BlueprintBase::StaticClass();
74   Вызывает BlueprintNodeHelpers::CollectBlackboardSelectors(this, StopAtClass, ObservedKeyNames)
75   Вызывает ensure(ObservedKeyNames.Num() > 0)
```

<a id="sym-1159112"></a>

## UBTDecorator_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 79 · function

```
void UBTDecorator_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 79–86

```
81 Вызывает Super::InitializeFromAsset(Asset)
82 Если (Asset.BlackboardAsset)
84   Вызывает BlueprintNodeHelpers::ResolveBlackboardSelectors(*this, *StaticClass(), *Asset.BlackboardAsset)
```

<a id="sym-1159113"></a>

## UBTDecorator_BlueprintBase::SetOwner

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 88 · function

```
void UBTDecorator_BlueprintBase::SetOwner(AActor * InActorOwner)
```

AST · строки 88–92

```
90 Записывает в ActorOwner значение InActorOwner
91 Записывает в AIOwner значение Cast<AAIController>(InActorOwner)
```

<a id="sym-1159114"></a>

## UBTDecorator_BlueprintBase::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 94 · function

```
void UBTDecorator_BlueprintBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 94–124

```
96 Если (AIOwner != nullptr && (ReceiveObserverActivatedImplementations & FBTNodeBPImplementationHelper::AISpecific))
98   Вызывает ReceiveObserverActivatedAI(AIOwner, AIOwner->GetPawn())
100 Иначе
100   Если (ReceiveObserverActivatedImplementations & FBTNodeBPImplementationHelper::Generic)
102     Вызывает ReceiveObserverActivated(ActorOwner)
105 Если (GetNeedsTickForConditionChecking())
109   Записывает в bNotifyTick значение true
112 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
113 Если (BlackboardComp)
115   Цикл — for (int32 NameIndex = 0; NameIndex < ObservedKeyNames.Num(); NameIndex++)
117     Объявляет — const FBlackboard::FKey KeyID = BlackboardComp->GetKeyID(ObservedKeyNames[NameIndex]);
118     Если (KeyID != FBlackboard::InvalidKey)
120       Вызывает BlackboardComp->RegisterObserver(KeyID, this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTDecorator_BlueprintBase::OnBlackboardKeyValueChange))
```

<a id="sym-1159115"></a>

## UBTDecorator_BlueprintBase::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 126 · function

```
void UBTDecorator_BlueprintBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 126–148

```
128 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
129 Если (BlackboardComp)
131   Вызывает BlackboardComp->UnregisterObserversFrom(this)
134 Если (AIOwner != nullptr && (ReceiveObserverDeactivatedImplementations & FBTNodeBPImplementationHelper::AISpecific))
136   Вызывает ReceiveObserverDeactivatedAI(AIOwner, AIOwner->GetPawn())
138 Иначе
138   Если (ReceiveObserverDeactivatedImplementations & FBTNodeBPImplementationHelper::Generic)
140     Вызывает ReceiveObserverDeactivated(ActorOwner)
143 Если (GetNeedsTickForConditionChecking() == true && ReceiveTickImplementations == 0)
146   Записывает в bNotifyTick значение false
```

<a id="sym-1159116"></a>

## UBTDecorator_BlueprintBase::OnNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 150 · function

```
void UBTDecorator_BlueprintBase::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

AST · строки 150–160

```
152 Если (AIOwner != nullptr && (ReceiveExecutionStartImplementations & FBTNodeBPImplementationHelper::AISpecific))
154   Вызывает ReceiveExecutionStartAI(AIOwner, AIOwner->GetPawn())
156 Иначе
156   Если (ReceiveExecutionStartImplementations & FBTNodeBPImplementationHelper::Generic)
158     Вызывает ReceiveExecutionStart(ActorOwner)
```

<a id="sym-1159117"></a>

## UBTDecorator_BlueprintBase::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 162 · function

```
void UBTDecorator_BlueprintBase::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 162–172

```
164 Если (AIOwner != nullptr && (ReceiveExecutionFinishImplementations & FBTNodeBPImplementationHelper::AISpecific))
166   Вызывает ReceiveExecutionFinishAI(AIOwner, AIOwner->GetPawn(), NodeResult)
168 Иначе
168   Если (ReceiveExecutionFinishImplementations & FBTNodeBPImplementationHelper::Generic)
170     Вызывает ReceiveExecutionFinish(ActorOwner, NodeResult)
```

<a id="sym-1159118"></a>

## UBTDecorator_BlueprintBase::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 174 · function

```
void UBTDecorator_BlueprintBase::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 174–190

```
176 Если (AIOwner != nullptr && (ReceiveTickImplementations & FBTNodeBPImplementationHelper::AISpecific))
178   Вызывает ReceiveTickAI(AIOwner, AIOwner->GetPawn(), DeltaSeconds)
180 Иначе
180   Если (ReceiveTickImplementations & FBTNodeBPImplementationHelper::Generic)
182     Вызывает ReceiveTick(ActorOwner, DeltaSeconds)
186 Если (GetNeedsTickForConditionChecking())
188   Вызывает RequestAbort(OwnerComp, EvaluateAbortType(OwnerComp))
```

<a id="sym-1159119"></a>

## UBTDecorator_BlueprintBase::EvaluateAbortType

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 192 · function

```
UBTDecorator_BlueprintBase::EAbortType UBTDecorator_BlueprintBase::EvaluateAbortType(UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 192–223

```
194 Если (PerformConditionCheckImplementations == 0)
196   Возвращает EAbortType::Unknown
199 Если (FlowAbortMode == EBTFlowAbortMode::None)
201   Возвращает EAbortType::NoAbort
204 Объявляет — const bool bIsOnActiveBranch = OwnerComp.IsExecutingBranch(GetMyNode(), GetChildIndex());
206 Объявляет — EAbortType AbortType = EAbortType::NoAbort;
207 Если (bIsOnActiveBranch)
209   Если ((FlowAbortMode == EBTFlowAbortMode::Self || FlowAbortMode == EBTFlowAbortMode::Both) && CalculateRawConditionValue(OwnerComp, /*NodeMemory*/nullptr) == IsInversed())
211     Записывает в AbortType значение EAbortType::DeactivateBranch
214 Иначе
216   Если ((FlowAbortMode == EBTFlowAbortMode::LowerPriority || FlowAbortMode == EBTFlowAbortMode::Both) && CalculateRawConditionValue(OwnerComp, /*NodeMemory*/nullptr) != IsInversed())
218     Записывает в AbortType значение EAbortType::ActivateBranch
222 Возвращает AbortType
```

<a id="sym-1159120"></a>

## UBTDecorator_BlueprintBase::RequestAbort

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 225 · function

```
void UBTDecorator_BlueprintBase::RequestAbort(UBehaviorTreeComponent & OwnerComp,const EAbortType Type)
```

AST с фрагментами · строки 225–242

```
227 Выбор ветви — switch (Type)
229   Ветка EAbortType::NoAbort
231     Выходит из ближайшего цикла или switch — break;
232   Ветка EAbortType::ActivateBranch
233     Вызывает OwnerComp.RequestBranchActivation(*this, false)
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EAbortType::DeactivateBranch
236     Вызывает OwnerComp.RequestBranchDeactivation(*this)
237     Выходит из ближайшего цикла или switch — break;
238   Ветка EAbortType::Unknown
239     Вызывает checkf(false, TEXT("If decorator is active, it must know whether it needs to abort or not"))
```

<a id="sym-1159121"></a>

## UBTDecorator_BlueprintBase::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 244 · function

```
bool UBTDecorator_BlueprintBase::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 244–263

```
246 Объявляет — bool CurrentCallResult = false;
247 Если (PerformConditionCheckImplementations != 0)
250   Объявляет — UBTDecorator_BlueprintBase* MyNode = (UBTDecorator_BlueprintBase*)this;
252   Если (AIOwner != nullptr && (PerformConditionCheckImplementations & FBTNodeBPImplementationHelper::AISpecific))
254     Записывает в CurrentCallResult значение MyNode->PerformConditionCheckAI(MyNode->AIOwner, MyNode->AIOwner->GetPawn())
256   Иначе
256     Если (PerformConditionCheckImplementations & FBTNodeBPImplementationHelper::Generic)
258       Записывает в CurrentCallResult значение MyNode->PerformConditionCheck(MyNode->ActorOwner)
262 Возвращает CurrentCallResult
```

<a id="sym-1159122"></a>

## UBTDecorator_BlueprintBase::IsDecoratorExecutionActive

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 265 · function

```
bool UBTDecorator_BlueprintBase::IsDecoratorExecutionActive() const
```

AST · строки 265–269

```
267 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
268 Возвращает OwnerComp && OwnerComp->IsExecutingBranch(GetMyNode(), GetChildIndex())
```

<a id="sym-1159123"></a>

## UBTDecorator_BlueprintBase::IsDecoratorObserverActive

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 271 · function

```
bool UBTDecorator_BlueprintBase::IsDecoratorObserverActive() const
```

AST · строки 271–275

```
273 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
274 Возвращает OwnerComp && OwnerComp->IsAuxNodeActive(this)
```

<a id="sym-1159124"></a>

## UBTDecorator_BlueprintBase::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 277 · function

```
FString UBTDecorator_BlueprintBase::GetStaticDescription() const
```

AST с фрагментами · строки 277–298

```
279 Фрагмент с неоднозначным синтаксисом — FString ReturnDesc =
280 Ветка препроцессора — #if WITH_EDITORONLY_DATA
281   Операция — CustomDescription.Len() ? CustomDescription : #endif // WITH_EDITORONLY_DATA Super::GetStaticDescription()
285   Объявляет — UBTDecorator_BlueprintBase* CDO = (UBTDecorator_BlueprintBase*)(GetClass()->GetDefaultObject());
286   Если (bShowPropertyDetails && CDO)
288     Объявляет — UClass* StopAtClass = UBTDecorator_BlueprintBase::StaticClass();
289     Объявляет — FString PropertyDesc = BlueprintNodeHelpers::CollectPropertyDescription(this, StopAtClass, CDO->PropertyData);
290     Если (PropertyDesc.Len())
292       Обновляет ReturnDesc операцией += с TEXT(":\n\n")
293       Обновляет ReturnDesc операцией += с PropertyDesc
297   Возвращает ReturnDesc
```

<a id="sym-1159125"></a>

## UBTDecorator_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 300 · function

```
void UBTDecorator_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 300–307

```
302 Объявляет — UBTDecorator_BlueprintBase* CDO = (UBTDecorator_BlueprintBase*)(GetClass()->GetDefaultObject());
303 Если (CDO && CDO->PropertyData.Num())
305   Вызывает BlueprintNodeHelpers::DescribeRuntimeValues(this, CDO->PropertyData, Values)
```

<a id="sym-1159126"></a>

## UBTDecorator_BlueprintBase::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 309 · function

```
EBlackboardNotificationResult UBTDecorator_BlueprintBase::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 309–321

```
311 Объявляет — UBehaviorTreeComponent* BehaviorComp = Cast<UBehaviorTreeComponent>(Blackboard.GetBrainComponent());
312 Если (BehaviorComp)
314   Объявляет — const EAbortType Type = EvaluateAbortType(*BehaviorComp);
315   Если (Type != EAbortType::Unknown)
317     Вызывает RequestAbort(*BehaviorComp, Type)
320 Возвращает BehaviorComp ? EBlackboardNotificationResult::ContinueObserving : EBlackboardNotificationResult::RemoveObserver
```

<a id="sym-1159127"></a>

## UBTDecorator_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 323 · function

```
void UBTDecorator_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

Передаёт управление BlueprintNodeHelpers::AbortLatentActions с аргументами OwnerComp, *this. Сам вызов записан как отдельная инструкция.

AST · строки 323–327

```
326 Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
```

<a id="sym-1159128"></a>

## UBTDecorator_BlueprintBase::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 331 · function

```
FName UBTDecorator_BlueprintBase::GetNodeIconName() const
```

AST · строки 331–341

```
333 Если (PerformConditionCheckImplementations != 0)
335   Возвращает FName("BTEditor.Graph.BTNode.Decorator.Conditional.Icon")
337 Иначе
339   Возвращает FName("BTEditor.Graph.BTNode.Decorator.NonConditional.Icon")
```

<a id="sym-1159129"></a>

## UBTDecorator_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_BlueprintBase.cpp, строка 343 · function

```
bool UBTDecorator_BlueprintBase::UsesBlueprint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 343–346

```
345 Возвращает true
```

<a id="sym-1159130"></a>

## UBTDecorator_CheckGameplayTagsOnActor::UBTDecorator_CheckGameplayTagsOnActor

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 11 · function

```
UBTDecorator_CheckGameplayTagsOnActor::UBTDecorator_CheckGameplayTagsOnActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–25

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение "Gameplay Tag Condition"
16 Вызывает ActorToCheck.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_CheckGameplayTagsOnActor, ActorToCheck), AActor::StaticClass())
19 Записывает в ActorToCheck.SelectedKeyName значение FBlackboard::KeySelf
22 Записывает в bAllowAbortNone значение false
23 Записывает в bAllowAbortLowerPri значение false
24 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159131"></a>

## UBTDecorator_CheckGameplayTagsOnActor::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 27 · function

```
bool UBTDecorator_CheckGameplayTagsOnActor::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 27–55

```
29 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
30 Если (BlackboardComp == NULL)
32   Возвращает false
35 Объявляет — IGameplayTagAssetInterface* GameplayTagAssetInterface = Cast<IGameplayTagAssetInterface>(BlackboardComp->GetValue<UBlackboardKeyType_Object>(ActorToCheck.GetSelectedKeyID()));
36 Если (GameplayTagAssetInterface == NULL)
38   Возвращает false
41 Выбор ветви — switch (TagsToMatch)
43   Ветка EGameplayContainerMatchType::All
44     Возвращает GameplayTagAssetInterface->HasAllMatchingGameplayTags(GameplayTags)
46   Ветка EGameplayContainerMatchType::Any
47     Возвращает GameplayTagAssetInterface->HasAnyMatchingGameplayTags(GameplayTags)
49   Ветка default
51     Вызывает UE_LOGF(LogBehaviorTree, Warning, "Invalid value for TagsToMatch (EGameplayContainerMatchType) %d.  Should only be Any or All.", static_cast<int32>(TagsToMatch))
52     Возвращает false
```

<a id="sym-1159132"></a>

## UBTDecorator_CheckGameplayTagsOnActor::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 57 · function

```
void UBTDecorator_CheckGameplayTagsOnActor::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

Передаёт управление Super::DescribeRuntimeValues с аргументами OwnerComp, NodeMemory, Verbosity, Values. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
```

<a id="sym-1159133"></a>

## UBTDecorator_CheckGameplayTagsOnActor::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 62 · function

```
FString UBTDecorator_CheckGameplayTagsOnActor::GetStaticDescription() const
```

AST · строки 62–65

```
64 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *CachedDescription)
```

<a id="sym-1159134"></a>

## UBTDecorator_CheckGameplayTagsOnActor::BuildDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 69 · function

```
void UBTDecorator_CheckGameplayTagsOnActor::BuildDescription()
```

AST · строки 69–72

```
71 Записывает в CachedDescription значение GameplayTags.ToMatchingText(TagsToMatch, IsInversed()).ToString()
```

<a id="sym-1159135"></a>

## UBTDecorator_CheckGameplayTagsOnActor::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 74 · function

```
void UBTDecorator_CheckGameplayTagsOnActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–83

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
77 Если (PropertyChangedEvent.Property == NULL)
79   Завершает вызов без значения
82 Вызывает BuildDescription()
```

<a id="sym-1159136"></a>

## UBTDecorator_CheckGameplayTagsOnActor::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 85 · function

```
FString UBTDecorator_CheckGameplayTagsOnActor::GetErrorMessage() const
```

AST · строки 85–92

```
87 Если (GetBlackboardAsset() == nullptr)
89   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
91 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159137"></a>

## UBTDecorator_CheckGameplayTagsOnActor::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.cpp, строка 96 · function

```
void UBTDecorator_CheckGameplayTagsOnActor::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 96–112

```
98 Вызывает Super::InitializeFromAsset(Asset)
100 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
102   Вызывает ActorToCheck.ResolveSelectedKey(*BBAsset)
104 Иначе
106   Вызывает ActorToCheck.InvalidateResolvedKey()
109 Ветка препроцессора — #if WITH_EDITOR
110   Вызывает BuildDescription()
```

<a id="sym-1159138"></a>

## UBTDecorator_CompareBBEntries::UBTDecorator_CompareBBEntries

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 8 · function

```
UBTDecorator_CompareBBEntries::UBTDecorator_CompareBBEntries(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "Compare Blackboard entries"
12 Записывает в Operator значение EBlackBoardEntryComparison::Equal
13 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159139"></a>

## UBTDecorator_CompareBBEntries::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 16 · function

```
void UBTDecorator_CompareBBEntries::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 16–30

```
18 Вызывает Super::InitializeFromAsset(Asset)
20 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
22   Вызывает BlackboardKeyA.ResolveSelectedKey(*BBAsset)
23   Вызывает BlackboardKeyB.ResolveSelectedKey(*BBAsset)
25 Иначе
27   Вызывает BlackboardKeyA.InvalidateResolvedKey()
28   Вызывает BlackboardKeyB.InvalidateResolvedKey()
```

<a id="sym-1159140"></a>

## UBTDecorator_CompareBBEntries::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 34 · function

```
bool UBTDecorator_CompareBBEntries::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 34–52

```
38 Если (BlackboardKeyA.SelectedKeyType != BlackboardKeyB.SelectedKeyType)
40   Возвращает false
43 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
44 Если (BlackboardComp)
46   Объявляет — const EBlackboardCompare::Type Result = BlackboardComp->CompareKeyValues(BlackboardKeyA.SelectedKeyType, BlackboardKeyA.GetSelectedKeyID(), BlackboardKeyB.GetSelectedKeyID());
48   Возвращает ((Result == EBlackboardCompare::Equal) == (Operator == EBlackBoardEntryComparison::Equal))
51 Возвращает false
```

<a id="sym-1159141"></a>

## UBTDecorator_CompareBBEntries::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 54 · function

```
FString UBTDecorator_CompareBBEntries::GetStaticDescription() const
```

AST · строки 54–61

```
56 Возвращает FString::Printf(TEXT("%s:\n%s and %s\ncontain %s values") , *Super::GetStaticDescription() , *BlackboardKeyA.SelectedKeyName.ToString() , *BlackboardKeyB.SelectedKeyName.ToString() , Operator == EBlackBoardEntryComparison::Equal ? TEXT("EQUAL") : TEXT("NOT EQUAL"))
```

<a id="sym-1159142"></a>

## UBTDecorator_CompareBBEntries::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 63 · function

```
void UBTDecorator_CompareBBEntries::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 63–71

```
65 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
66 Если (BlackboardComp)
68   Вызывает BlackboardComp->RegisterObserver(BlackboardKeyA.GetSelectedKeyID(), this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange))
69   Вызывает BlackboardComp->RegisterObserver(BlackboardKeyB.GetSelectedKeyID(), this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange))
```

<a id="sym-1159143"></a>

## UBTDecorator_CompareBBEntries::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 73 · function

```
void UBTDecorator_CompareBBEntries::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 73–80

```
75 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
76 Если (BlackboardComp)
78   Вызывает BlackboardComp->UnregisterObserversFrom(this)
```

<a id="sym-1159144"></a>

## UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 82 · function

```
EBlackboardNotificationResult UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 82–95

```
84 Объявляет — UBehaviorTreeComponent* BehaviorComp = static_cast<UBehaviorTreeComponent*>(Blackboard.GetBrainComponent());
85 Если (BehaviorComp == nullptr)
87   Возвращает EBlackboardNotificationResult::RemoveObserver
89 Иначе
89   Если (BlackboardKeyA.GetSelectedKeyID() == ChangedKeyID || BlackboardKeyB.GetSelectedKeyID() == ChangedKeyID)
91     Вызывает BehaviorComp->RequestExecution(this)
94 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159145"></a>

## UBTDecorator_CompareBBEntries::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 99 · function

```
FName UBTDecorator_CompareBBEntries::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.CompareBlackboardEntries.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FName("BTEditor.Graph.BTNode.Decorator.CompareBlackboardEntries.Icon")
```

<a id="sym-1159146"></a>

## UBTDecorator_CompareBBEntries::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.cpp, строка 104 · function

```
FString UBTDecorator_CompareBBEntries::GetErrorMessage() const
```

AST · строки 104–111

```
106 Если (GetBlackboardAsset() == nullptr)
108   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
110 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159147"></a>

## UBTDecorator_ConditionalLoop::UBTDecorator_ConditionalLoop

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 10 · function

```
UBTDecorator_ConditionalLoop::UBTDecorator_ConditionalLoop(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в NodeName значение "Conditional Loop"
13 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
15 Записывает в bAllowAbortNone значение false
16 Записывает в bAllowAbortLowerPri значение false
17 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159148"></a>

## UBTDecorator_ConditionalLoop::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 20 · function

```
bool UBTDecorator_ConditionalLoop::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–24

```
23 Возвращает true
```

<a id="sym-1159149"></a>

## UBTDecorator_ConditionalLoop::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 26 · function

```
EBlackboardNotificationResult UBTDecorator_ConditionalLoop::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 26–30

```
29 Возвращает EBlackboardNotificationResult::RemoveObserver
```

<a id="sym-1159150"></a>

## UBTDecorator_ConditionalLoop::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 32 · function

```
void UBTDecorator_ConditionalLoop::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 32–55

```
34 Объявляет — FBTConditionalLoopDecoratorMemory* DecoratorMemory = GetNodeMemory<FBTConditionalLoopDecoratorMemory>(SearchData);
35 Вызывает checkf(DecoratorMemory, TEXT("Expecting to always have decorator memory available"))
38 Если (DecoratorMemory->SearchId != SearchData.SearchId)
40   Записывает в DecoratorMemory->SearchId значение SearchData.SearchId
42   Если (NodeResult != EBTNodeResult::Aborted)
44     Объявляет — const UBlackboardComponent* BlackboardComp = SearchData.OwnerComp.GetBlackboardComponent();
45     Объявляет — const bool bEvalResult = BlackboardComp && EvaluateOnBlackboard(*BlackboardComp);
46     Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Loop condition: %s -> %s"), bEvalResult ? TEXT("true") : TEXT("false"), (bEvalResult != IsInversed()) ? TEXT("run again!") : TEXT("break"))
49     Если (bEvalResult != IsInversed())
51       Вызывает GetParentNode()->SetChildOverride(SearchData, GetChildIndex())
```

<a id="sym-1159151"></a>

## UBTDecorator_ConditionalLoop::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 57 · function

```
uint16 UBTDecorator_ConditionalLoop::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTConditionalLoopDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает sizeof(FBTConditionalLoopDecoratorMemory)
```

<a id="sym-1159152"></a>

## UBTDecorator_ConditionalLoop::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 62 · function

```
void UBTDecorator_ConditionalLoop::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 62–65

```
64 Вызывает InitializeNodeMemory<FBTConditionalLoopDecoratorMemory>(NodeMemory, InitType)
```

<a id="sym-1159153"></a>

## UBTDecorator_ConditionalLoop::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 67 · function

```
void UBTDecorator_ConditionalLoop::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 67–70

```
69 Вызывает CleanupNodeMemory<FBTConditionalLoopDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159154"></a>

## UBTDecorator_ConditionalLoop::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.cpp, строка 74 · function

```
FName UBTDecorator_ConditionalLoop::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Loop.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Loop.Icon")
```

<a id="sym-1159155"></a>

## UBTDecorator_ConeCheck::UBTDecorator_ConeCheck

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 9 · function

```
UBTDecorator_ConeCheck::UBTDecorator_ConeCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–28

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Cone Check"
14 Вызывает ConeOrigin.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, ConeOrigin), AActor::StaticClass())
15 Вызывает ConeOrigin.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, ConeOrigin))
16 Вызывает ConeDirection.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, ConeDirection), AActor::StaticClass())
17 Вызывает ConeDirection.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, ConeDirection))
18 Вызывает ConeDirection.AllowNoneAsValue(true)
19 Вызывает Observed.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, Observed), AActor::StaticClass())
20 Вызывает Observed.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_ConeCheck, Observed))
22 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
25 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
27 Записывает в ConeHalfAngle значение 45.0f
```

<a id="sym-1159156"></a>

## UBTDecorator_ConeCheck::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 30 · function

```
void UBTDecorator_ConeCheck::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 30–46

```
32 Вызывает Super::InitializeFromAsset(Asset)
34 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
36   Вызывает ConeOrigin.ResolveSelectedKey(*BBAsset)
37   Вызывает ConeDirection.ResolveSelectedKey(*BBAsset)
38   Вызывает Observed.ResolveSelectedKey(*BBAsset)
40 Иначе
42   Вызывает ConeOrigin.InvalidateResolvedKey()
43   Вызывает ConeDirection.InvalidateResolvedKey()
44   Вызывает Observed.InvalidateResolvedKey()
```

<a id="sym-1159157"></a>

## UBTDecorator_ConeCheck::CalculateDirection

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 48 · function

```
bool UBTDecorator_ConeCheck::CalculateDirection(const UBlackboardComponent * BlackboardComp,const FBlackboardKeySelector & Origin,const FBlackboardKeySelector & End,FVector & Direction) const
```

AST · строки 48–72

```
50 Объявляет — FVector PointA = FVector::ZeroVector;
51 Объявляет — FVector PointB = FVector::ZeroVector;
52 Объявляет — FRotator Rotation = FRotator::ZeroRotator;
54 Если (BlackboardComp)
56   Если (End.IsNone())
58     Если (BlackboardComp->GetRotationFromEntry(Origin.GetSelectedKeyID(), Rotation))
60       Записывает в Direction значение Rotation.Vector()
61       Возвращает true
64   Иначе
64     Если (BlackboardComp->GetLocationFromEntry(Origin.GetSelectedKeyID(), PointA) && BlackboardComp->GetLocationFromEntry(End.GetSelectedKeyID(), PointB))
66       Записывает в Direction значение (PointB - PointA).GetSafeNormal()
67       Возвращает true
71 Возвращает false
```

<a id="sym-1159158"></a>

## UBTDecorator_ConeCheck::CalcConditionImpl

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 74 · function

```
bool UBTDecorator_ConeCheck::CalcConditionImpl(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 74–84

```
76 Объявляет — const UBlackboardComponent* BBComponent = OwnerComp.GetBlackboardComponent();
78 Объявляет — FVector ConeDir;
79 Объявляет — FVector DirectionToObserve;
81 Возвращает CalculateDirection(BBComponent, ConeOrigin, Observed, DirectionToObserve) && CalculateDirection(BBComponent, ConeOrigin, ConeDirection, ConeDir) && ConeDir.CosineAngle2D(DirectionToObserve) > GetConeHalfAngleDot(OwnerComp)
```

<a id="sym-1159159"></a>

## UBTDecorator_ConeCheck::GetConeHalfAngleDot

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 86 · function

```
float UBTDecorator_ConeCheck::GetConeHalfAngleDot(const UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 86–89

```
88 Возвращает FMath::Cos(FMath::DegreesToRadians(ConeHalfAngle.GetValue(OwnerComp)))
```

<a id="sym-1159160"></a>

## UBTDecorator_ConeCheck::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 91 · function

```
bool UBTDecorator_ConeCheck::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

Возвращает результат CalcConditionImpl с аргументами OwnerComp, NodeMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает CalcConditionImpl(OwnerComp, NodeMemory)
```

<a id="sym-1159161"></a>

## UBTDecorator_ConeCheck::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 96 · function

```
void UBTDecorator_ConeCheck::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 96–100

```
98 Объявляет — TNodeInstanceMemory* DecoratorMemory = CastInstanceNodeMemory<TNodeInstanceMemory>(NodeMemory);
99 Записывает в DecoratorMemory->bLastRawResult значение CalcConditionImpl(OwnerComp, NodeMemory)
```

<a id="sym-1159162"></a>

## UBTDecorator_ConeCheck::OnBlackboardChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 102 · function

```
void UBTDecorator_ConeCheck::OnBlackboardChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает check(false)
```

<a id="sym-1159163"></a>

## UBTDecorator_ConeCheck::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 107 · function

```
void UBTDecorator_ConeCheck::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 107–117

```
109 Объявляет — TNodeInstanceMemory* DecoratorMemory = CastInstanceNodeMemory<TNodeInstanceMemory>(NodeMemory);
111 Объявляет — const bool bResult = CalcConditionImpl(OwnerComp, NodeMemory);
112 Если (bResult != DecoratorMemory->bLastRawResult)
114   Записывает в DecoratorMemory->bLastRawResult значение bResult
115   Вызывает OwnerComp.RequestExecution(this)
```

<a id="sym-1159164"></a>

## UBTDecorator_ConeCheck::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 119 · function

```
FString UBTDecorator_ConeCheck::GetStaticDescription() const
```

AST · строки 119–124

```
121 Возвращает FString::Printf(TEXT("%s: is %s in +- %s degrees %s-%s cone") , *Super::GetStaticDescription(), *Observed.SelectedKeyName.ToString() , *ConeHalfAngle.ToString(), *ConeOrigin.SelectedKeyName.ToString(), *ConeDirection.SelectedKeyName.ToString())
```

<a id="sym-1159165"></a>

## UBTDecorator_ConeCheck::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 126 · function

```
void UBTDecorator_ConeCheck::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 126–145

```
128 Объявляет — const UBlackboardComponent* BBComponent = OwnerComp.GetBlackboardComponent();
130 Объявляет — FVector ConeDir;
131 Объявляет — FVector DirectionToObserved;
133 Если (CalculateDirection(BBComponent, ConeOrigin, Observed, DirectionToObserved) && CalculateDirection(BBComponent, ConeOrigin, ConeDirection, ConeDir))
136   Объявляет — const FVector::FReal CurrentAngleDot = ConeDir.CosineAngle2D(DirectionToObserved);
137   Объявляет — const FVector::FReal CurrentAngleRad = FMath::Acos(CurrentAngleDot);
139   Вызывает Values.Add(FString::Printf(TEXT("Angle: %.0f (%s cone)"), FMath::RadiansToDegrees(CurrentAngleRad), CurrentAngleDot < GetConeHalfAngleDot(OwnerComp) ? TEXT("outside") : TEXT("inside") ))
```

<a id="sym-1159166"></a>

## UBTDecorator_ConeCheck::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 147 · function

```
uint16 UBTDecorator_ConeCheck::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами TNodeInstanceMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает sizeof(TNodeInstanceMemory)
```

<a id="sym-1159167"></a>

## UBTDecorator_ConeCheck::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 152 · function

```
void UBTDecorator_ConeCheck::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 152–155

```
154 Вызывает InitializeNodeMemory<TNodeInstanceMemory>(NodeMemory, InitType)
```

<a id="sym-1159168"></a>

## UBTDecorator_ConeCheck::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 157 · function

```
void UBTDecorator_ConeCheck::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 157–160

```
159 Вызывает CleanupNodeMemory<TNodeInstanceMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159169"></a>

## UBTDecorator_ConeCheck::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 164 · function

```
FName UBTDecorator_ConeCheck::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.ConeCheck.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FName("BTEditor.Graph.BTNode.Decorator.ConeCheck.Icon")
```

<a id="sym-1159170"></a>

## UBTDecorator_ConeCheck::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ConeCheck.cpp, строка 169 · function

```
FString UBTDecorator_ConeCheck::GetErrorMessage() const
```

AST · строки 169–176

```
171 Если (GetBlackboardAsset() == nullptr)
173   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
175 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159171"></a>

## UBTDecorator_Cooldown::UBTDecorator_Cooldown

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 8 · function

```
UBTDecorator_Cooldown::UBTDecorator_Cooldown(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–16

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "Cooldown"
11 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
12 Записывает в CoolDownTime значение 5.0f
15 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159172"></a>

## UBTDecorator_Cooldown::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 18 · function

```
void UBTDecorator_Cooldown::PostLoad()
```

AST · строки 18–22

```
20 Вызывает Super::PostLoad()
21 Записывает в bNotifyTick значение (FlowAbortMode != EBTFlowAbortMode::None)
```

<a id="sym-1159173"></a>

## UBTDecorator_Cooldown::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 24 · function

```
bool UBTDecorator_Cooldown::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 24–29

```
26 Объявляет — FBTCooldownDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTCooldownDecoratorMemory>(NodeMemory);
27 Объявляет — const double RecalcTime = (OwnerComp.GetWorld()->GetTimeSeconds() - CoolDownTime.GetValue(OwnerComp));
28 Возвращает RecalcTime >= DecoratorMemory->LastUseTimestamp
```

<a id="sym-1159174"></a>

## UBTDecorator_Cooldown::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 31 · function

```
void UBTDecorator_Cooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 31–36

```
33 Объявляет — FBTCooldownDecoratorMemory* DecoratorMemory = GetNodeMemory<FBTCooldownDecoratorMemory>(SearchData);
34 Записывает в DecoratorMemory->LastUseTimestamp значение SearchData.OwnerComp.GetWorld()->GetTimeSeconds()
35 Записывает в DecoratorMemory->bRequestedRestart значение false
```

<a id="sym-1159175"></a>

## UBTDecorator_Cooldown::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 38 · function

```
void UBTDecorator_Cooldown::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 38–50

```
40 Объявляет — FBTCooldownDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTCooldownDecoratorMemory>(NodeMemory);
41 Если (!DecoratorMemory->bRequestedRestart)
43   Объявляет — const double RecalcTime = (OwnerComp.GetWorld()->GetTimeSeconds() - CoolDownTime.GetValue(OwnerComp));
44   Если (RecalcTime >= DecoratorMemory->LastUseTimestamp)
46     Записывает в DecoratorMemory->bRequestedRestart значение true
47     Вызывает OwnerComp.RequestExecution(this)
```

<a id="sym-1159176"></a>

## UBTDecorator_Cooldown::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 52 · function

```
FString UBTDecorator_Cooldown::GetStaticDescription() const
```

AST · строки 52–57

```
55 Возвращает FString::Printf(TEXT("%s: lock for %s s after execution and return %s"), *Super::GetStaticDescription(), *CoolDownTime.ToString(), *UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Failed))
```

<a id="sym-1159177"></a>

## UBTDecorator_Cooldown::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 59 · function

```
void UBTDecorator_Cooldown::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 59–72

```
61 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
63 Объявляет — FBTCooldownDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTCooldownDecoratorMemory>(NodeMemory);
64 Объявляет — const double TimePassed = OwnerComp.GetWorld()->GetTimeSeconds() - DecoratorMemory->LastUseTimestamp;
66 Если (TimePassed < CoolDownTime.GetValue(OwnerComp))
68   Вызывает Values.Add(FString::Printf(TEXT("%s in %ss"), (FlowAbortMode == EBTFlowAbortMode::None) ? TEXT("unlock") : TEXT("restart"), *FString::SanitizeFloat(CoolDownTime.GetValue(OwnerComp) - TimePassed)))
```

<a id="sym-1159178"></a>

## UBTDecorator_Cooldown::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 74 · function

```
uint16 UBTDecorator_Cooldown::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTCooldownDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает sizeof(FBTCooldownDecoratorMemory)
```

<a id="sym-1159179"></a>

## UBTDecorator_Cooldown::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 79 · function

```
void UBTDecorator_Cooldown::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 79–88

```
81 Объявляет — FBTCooldownDecoratorMemory* DecoratorMemory = InitializeNodeMemory<FBTCooldownDecoratorMemory>(NodeMemory, InitType);
82 Если (InitType == EBTMemoryInit::Initialize)
84   Записывает в DecoratorMemory->LastUseTimestamp значение TNumericLimits<double>::Lowest()
87 Записывает в DecoratorMemory->bRequestedRestart значение false
87 Операция — ;
```

<a id="sym-1159180"></a>

## UBTDecorator_Cooldown::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 90 · function

```
void UBTDecorator_Cooldown::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 90–93

```
92 Вызывает CleanupNodeMemory<FBTCooldownDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159181"></a>

## UBTDecorator_Cooldown::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Cooldown.cpp, строка 97 · function

```
FName UBTDecorator_Cooldown::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Cooldown.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Cooldown.Icon")
```

<a id="sym-1159182"></a>

## UBTDecorator_DoesPathExist::UBTDecorator_DoesPathExist

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 13 · function

```
UBTDecorator_DoesPathExist::UBTDecorator_DoesPathExist(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–30

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в NodeName значение "Does path exist"
18 Вызывает BlackboardKeyA.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_DoesPathExist, BlackboardKeyA), AActor::StaticClass())
19 Вызывает BlackboardKeyA.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_DoesPathExist, BlackboardKeyA))
20 Вызывает BlackboardKeyB.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_DoesPathExist, BlackboardKeyB), AActor::StaticClass())
21 Вызывает BlackboardKeyB.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_DoesPathExist, BlackboardKeyB))
23 Записывает в bAllowAbortLowerPri значение false
24 Записывает в bAllowAbortNone значение true
25 Записывает в bAllowAbortChildNodes значение false
26 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
28 Записывает в BlackboardKeyA.SelectedKeyName значение FBlackboard::KeySelf
29 Записывает в PathQueryType значение EPathExistanceQueryType::HierarchicalQuery
```

<a id="sym-1159183"></a>

## UBTDecorator_DoesPathExist::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 32 · function

```
void UBTDecorator_DoesPathExist::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 32–52

```
34 Вызывает Super::InitializeFromAsset(Asset)
36 Если (bUseSelf)
38   Записывает в BlackboardKeyA.SelectedKeyName значение FBlackboard::KeySelf
39   Записывает в bUseSelf значение false
42 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
44   Вызывает BlackboardKeyA.ResolveSelectedKey(*BBAsset)
45   Вызывает BlackboardKeyB.ResolveSelectedKey(*BBAsset)
47 Иначе
49   Вызывает BlackboardKeyA.InvalidateResolvedKey()
50   Вызывает BlackboardKeyB.InvalidateResolvedKey()
```

<a id="sym-1159184"></a>

## UBTDecorator_DoesPathExist::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 54 · function

```
bool UBTDecorator_DoesPathExist::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 54–95

```
56 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
57 Если (BlackboardComp == NULL)
59   Возвращает false
62 Объявляет — FVector PointA = FVector::ZeroVector;
63 Объявляет — FVector PointB = FVector::ZeroVector;
64 Объявляет — const bool bHasPointA = BlackboardComp->GetLocationFromEntry(BlackboardKeyA.GetSelectedKeyID(), PointA);
65 Объявляет — const bool bHasPointB = BlackboardComp->GetLocationFromEntry(BlackboardKeyB.GetSelectedKeyID(), PointB);
67 Объявляет — bool bHasPath = false;
69 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(OwnerComp.GetWorld());
70 Если (NavSys && bHasPointA && bHasPointB)
72   Объявляет — const AAIController* AIOwner = OwnerComp.GetAIOwner();
73   Объявляет — const ANavigationData* NavData = AIOwner ? NavSys->GetNavDataForProps(AIOwner->GetNavAgentPropertiesRef(), AIOwner->GetNavAgentLocation()) : NULL;
74   Если (NavData)
76     Объявляет — FSharedConstNavQueryFilter QueryFilter = UNavigationQueryFilter::GetQueryFilter(*NavData, AIOwner, FilterClass.GetValue(*BlackboardComp));
78     Объявляет — const EPathExistanceQueryType::Type QueryType = PathQueryType.GetValue<EPathExistanceQueryType::Type>(OwnerComp);
79     Если (QueryType == EPathExistanceQueryType::NavmeshRaycast2D)
81       Объявляет — FVector HitLocation;
82       Объявляет — FNavigationRaycastAdditionalResults AdditionalResults;
83       Объявляет — const bool bDidHit = NavData->Raycast(PointA, PointB, HitLocation, &AdditionalResults, QueryFilter);
84       Записывает в bHasPath значение !bDidHit && AdditionalResults.bIsRayEndInCorridor
86     Иначе
88       Объявляет — EPathFindingMode::Type TestMode = (QueryType == EPathExistanceQueryType::HierarchicalQuery) ? EPathFindingMode::Hierarchical : EPathFindingMode::Regular;
89       Записывает в bHasPath значение NavSys->TestPathSync(FPathFindingQuery(AIOwner, *NavData, PointA, PointB, QueryFilter), TestMode)
94 Возвращает bHasPath
```

<a id="sym-1159185"></a>

## UBTDecorator_DoesPathExist::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 97 · function

```
FString UBTDecorator_DoesPathExist::GetStaticDescription() const
```

AST · строки 97–104

```
99 Возвращает FString::Printf(TEXT("%s: Find path from %s to %s (mode:%s)"), *Super::GetStaticDescription(), *BlackboardKeyA.SelectedKeyName.ToString(), *BlackboardKeyB.SelectedKeyName.ToString(), *PathQueryType.ToString())
```

<a id="sym-1159186"></a>

## UBTDecorator_DoesPathExist::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 108 · function

```
FName UBTDecorator_DoesPathExist::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.DoesPathExist.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FName("BTEditor.Graph.BTNode.Decorator.DoesPathExist.Icon")
```

<a id="sym-1159187"></a>

## UBTDecorator_DoesPathExist::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_DoesPathExist.cpp, строка 113 · function

```
FString UBTDecorator_DoesPathExist::GetErrorMessage() const
```

AST · строки 113–120

```
115 Если (GetBlackboardAsset() == nullptr)
117   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
119 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159188"></a>

## UBTDecorator_ForceSuccess::UBTDecorator_ForceSuccess

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ForceSuccess.cpp, строка 11 · function

```
UBTDecorator_ForceSuccess::UBTDecorator_ForceSuccess(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение TEXT("Force Success")
14 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
16 Записывает в bAllowAbortNone значение false
17 Записывает в bAllowAbortLowerPri значение false
18 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159189"></a>

## UBTDecorator_ForceSuccess::OnNodeProcessed

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ForceSuccess.cpp, строка 21 · function

```
void UBTDecorator_ForceSuccess::OnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

AST · строки 21–43

```
23 Объявляет — bool bCanForceSuccess = true;
28 Если (!SearchData.bSearchInProgress)
30   Объявляет — const int32 InstanceIdx = SearchData.OwnerComp.GetActiveInstanceIdx();
31   Объявляет — const FBTNodeIndex ParentNodeIndex(InstanceIdx, GetParentNode() != nullptr ? GetParentNode()->GetExecutionIndex() : 0);
32   Объявляет — const UBTNode* MyNode = GetMyNode();
33   Объявляет — const FBTNodeIndex MyNodeIndex(InstanceIdx, MyNode != nullptr ? MyNode->GetExecutionIndex() : 0);
34   Записывает в bCanForceSuccess значение (SearchData.SearchRootNode == ParentNodeIndex || SearchData.SearchRootNode == MyNodeIndex)
37 Если (bCanForceSuccess)
39   Вызывает checkf(NodeResult != EBTNodeResult::Aborted, TEXT("Should never change a result set to 'Aborted'"))
40   Записывает в NodeResult значение EBTNodeResult::Succeeded
41   Вызывает BT_SEARCHLOG(SearchData, Log, TEXT("Forcing Success: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
```

<a id="sym-1159190"></a>

## UBTDecorator_ForceSuccess::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ForceSuccess.cpp, строка 47 · function

```
FName UBTDecorator_ForceSuccess::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.ForceSuccess.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FName("BTEditor.Graph.BTNode.Decorator.ForceSuccess.Icon")
```

<a id="sym-1159191"></a>

## UBTDecorator_IsAtLocation::UBTDecorator_IsAtLocation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsAtLocation.cpp, строка 13 · function

```
UBTDecorator_IsAtLocation::UBTDecorator_IsAtLocation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–31

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в NodeName значение "Is At Location"
16 Записывает в AcceptableRadius значение 50.0f
17 Записывает в bUseParametrizedRadius значение false
18 Записывает в bUseNavAgentGoalLocation значение true
19 Записывает в bPathFindingBasedTest значение true
20 Записывает в GeometricDistanceType значение FAIDistanceType::Distance3D
23 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_IsAtLocation, BlackboardKey), AActor::StaticClass())
24 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_IsAtLocation, BlackboardKey))
27 Записывает в bAllowAbortLowerPri значение false
28 Записывает в bAllowAbortNone значение false
29 Записывает в bAllowAbortChildNodes значение false
30 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
```

<a id="sym-1159192"></a>

## UBTDecorator_IsAtLocation::GetGeometricDistanceSquared

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsAtLocation.cpp, строка 33 · function

```
FVector::FReal UBTDecorator_IsAtLocation::GetGeometricDistanceSquared(const FVector & A,const FVector & B) const
```

AST · строки 33–53

```
35 Объявляет — FVector::FReal Result = TNumericLimits<FVector::FReal>::Max();
37 Выбор ветви — switch (GeometricDistanceType)
39   Ветка FAIDistanceType::Distance3D
40     Записывает в Result значение FVector::DistSquared(A, B)
41     Выходит из ближайшего цикла или switch — break;
42   Ветка FAIDistanceType::Distance2D
43     Записывает в Result значение FVector::DistSquaredXY(A, B)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка FAIDistanceType::DistanceZ
46     Записывает в Result значение FMath::Square(A.Z - B.Z)
47     Выходит из ближайшего цикла или switch — break;
48   Ветка default
49     Вызывает checkNoEntry()
50     Выходит из ближайшего цикла или switch — break;
52 Возвращает Result
```

<a id="sym-1159193"></a>

## UBTDecorator_IsAtLocation::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsAtLocation.cpp, строка 55 · function

```
bool UBTDecorator_IsAtLocation::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 55–100

```
57 Объявляет — bool bHasReached = false;
59 Объявляет — AAIController* AIOwner = OwnerComp.GetAIOwner();
60 Объявляет — UPathFollowingComponent* PathFollowingComponent = AIOwner ? AIOwner->GetPathFollowingComponent() : nullptr;
61 Если (PathFollowingComponent)
63   Объявляет — const UBlackboardComponent* MyBlackboard = OwnerComp.GetBlackboardComponent();
65   Объявляет — float Radius = AcceptableRadius;
66   Если (bUseParametrizedRadius && AIOwner && AIOwner->GetPawn() && ParametrizedAcceptableRadius.IsDynamic())
68     Вызывает ParametrizedAcceptableRadius.BindData(AIOwner->GetPawn(), INDEX_NONE)
69     Записывает в Radius значение ParametrizedAcceptableRadius.GetValue()
72   Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
74     Объявляет — UObject* KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Object>(BlackboardKey.GetSelectedKeyID());
75     Объявляет — AActor* TargetActor = Cast<AActor>(KeyValue);
76     Если (TargetActor)
78       Записывает в bHasReached значение bPathFindingBasedTest.GetValue(OwnerComp) ? PathFollowingComponent->HasReached(*TargetActor, EPathFollowingReachMode::OverlapAgentAndGoal, Radius, bUseNavAgentGoalLocation.GetValue(OwnerComp)) : (AIOwner->GetPawn() ? (GetGeometricDistanceSquared(AIOwner->GetPawn()->GetActorLocation(), TargetActor->GetActorLocation()) < FMath::Square(Radius)) : false)
85   Иначе
85     Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
87       Объявляет — const FVector TargetLocation = MyBlackboard->GetValue<UBlackboardKeyType_Vector>(BlackboardKey.GetSelectedKeyID());
88       Если (FAISystem::IsValidLocation(TargetLocation))
90         Записывает в bHasReached значение bPathFindingBasedTest.GetValue(OwnerComp) ? PathFollowingComponent->HasReached(TargetLocation, EPathFollowingReachMode::OverlapAgent, Radius) : (AIOwner->GetPawn() ? (GetGeometricDistanceSquared(AIOwner->GetPawn()->GetActorLocation(), TargetLocation) < FMath::Square(Radius)) : false)
99 Возвращает bHasReached
```

<a id="sym-1159194"></a>

## UBTDecorator_IsAtLocation::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsAtLocation.cpp, строка 102 · function

```
FString UBTDecorator_IsAtLocation::GetStaticDescription() const
```

AST · строки 102–112

```
104 Объявляет — FString KeyDesc("invalid");
105 Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass() || BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
108   Записывает в KeyDesc значение BlackboardKey.SelectedKeyName.ToString()
111 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *KeyDesc)
```

<a id="sym-1159195"></a>

## UBTDecorator_IsAtLocation::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsAtLocation.cpp, строка 116 · function

```
FName UBTDecorator_IsAtLocation::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.ReachedMoveGoal.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FName("BTEditor.Graph.BTNode.Decorator.ReachedMoveGoal.Icon")
```

<a id="sym-1159196"></a>

## UBTDecorator_IsBBEntryOfClass::UBTDecorator_IsBBEntryOfClass

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.cpp, строка 9 · function

```
UBTDecorator_IsBBEntryOfClass::UBTDecorator_IsBBEntryOfClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в NodeName значение TEXT("Is BlackBoard value of given Class")
14 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_IsBBEntryOfClass, BlackboardKey), UObject::StaticClass())
```

<a id="sym-1159197"></a>

## UBTDecorator_IsBBEntryOfClass::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.cpp, строка 18 · function

```
bool UBTDecorator_IsBBEntryOfClass::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 18–30

```
20 Объявляет — const UBlackboardComponent* MyBlackboard = OwnerComp.GetBlackboardComponent();
22 Если (MyBlackboard)
24   Объявляет — UObject* KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Object>(BlackboardKey.GetSelectedKeyID());
26   Возвращает KeyValue != nullptr && KeyValue->GetClass()->IsChildOf(TestClass.GetValue(*MyBlackboard))
29 Возвращает false
```

<a id="sym-1159198"></a>

## UBTDecorator_IsBBEntryOfClass::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.cpp, строка 32 · function

```
EBlackboardNotificationResult UBTDecorator_IsBBEntryOfClass::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 32–44

```
34 Вызывает check(Cast<UBehaviorTreeComponent>(Blackboard.GetBrainComponent()))
35 Вызывает check(BlackboardKey.GetSelectedKeyID() == ChangedKeyID)
38 Если (CalculateRawConditionValue(*CastChecked<UBehaviorTreeComponent>(Blackboard.GetBrainComponent()), nullptr) != IsInversed())
40   Вызывает static_cast<UBehaviorTreeComponent*>(Blackboard.GetBrainComponent())->RequestExecution(this)
43 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159199"></a>

## UBTDecorator_IsBBEntryOfClass::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.cpp, строка 46 · function

```
void UBTDecorator_IsBBEntryOfClass::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 46–49

```
48 Вызывает Values.Add(GetStaticDescription())
```

<a id="sym-1159200"></a>

## UBTDecorator_IsBBEntryOfClass::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.cpp, строка 51 · function

```
FString UBTDecorator_IsBBEntryOfClass::GetStaticDescription() const
```

AST · строки 51–68

```
53 Объявляет — UBlackboardData* BlackboardAsset = GetBlackboardAsset();
54 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(BlackboardKey.GetSelectedKeyID()) : NULL;
56 Объявляет — FString BlackboardDesc = "invalid";
57 Если (EntryInfo != nullptr // safety feature to not crash when changing couple of properties on a bunch // while "post edit property" triggers for every each of them && EntryInfo->KeyType->GetClass() == BlackboardKey.SelectedKeyType)
62   Объявляет — const FString KeyName = EntryInfo->EntryName.ToString();
64   Записывает в BlackboardDesc значение FString::Printf(TEXT("Check if %s is of class %s"), *KeyName, *TestClass.ToString())
67 Возвращает BlackboardDesc
```

<a id="sym-1159201"></a>

## UBTDecorator_KeepInCone::UBTDecorator_KeepInCone

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 9 · function

```
UBTDecorator_KeepInCone::UBTDecorator_KeepInCone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–28

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Keep in Cone"
14 Вызывает ConeOrigin.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_KeepInCone, ConeOrigin), AActor::StaticClass())
15 Вызывает ConeOrigin.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_KeepInCone, ConeOrigin))
16 Вызывает Observed.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_KeepInCone, Observed), AActor::StaticClass())
17 Вызывает Observed.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_KeepInCone, Observed))
19 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
22 Записывает в bAllowAbortLowerPri значение false
23 Записывает в bAllowAbortNone значение false
24 Записывает в FlowAbortMode значение EBTFlowAbortMode::Self
26 Записывает в ConeOrigin.SelectedKeyName значение FBlackboard::KeySelf
27 Записывает в ConeHalfAngle значение 45.0f
```

<a id="sym-1159202"></a>

## UBTDecorator_KeepInCone::GetConeHalfAngleDot

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 30 · function

```
float UBTDecorator_KeepInCone::GetConeHalfAngleDot(const UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 30–33

```
32 Возвращает FMath::Cos(FMath::DegreesToRadians(ConeHalfAngle.GetValue(OwnerComp)))
```

<a id="sym-1159203"></a>

## UBTDecorator_KeepInCone::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 35 · function

```
void UBTDecorator_KeepInCone::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 35–61

```
37 Вызывает Super::InitializeFromAsset(Asset)
39 Если (bUseSelfAsOrigin)
41   Записывает в ConeOrigin.SelectedKeyName значение FBlackboard::KeySelf
42   Записывает в bUseSelfAsOrigin значение false
45 Если (bUseSelfAsObserved)
47   Записывает в Observed.SelectedKeyName значение FBlackboard::KeySelf
48   Записывает в bUseSelfAsObserved значение false
51 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
53   Вызывает ConeOrigin.ResolveSelectedKey(*BBAsset)
54   Вызывает Observed.ResolveSelectedKey(*BBAsset)
56 Иначе
58   Вызывает ConeOrigin.InvalidateResolvedKey()
59   Вызывает Observed.InvalidateResolvedKey()
```

<a id="sym-1159204"></a>

## UBTDecorator_KeepInCone::CalculateCurrentDirection

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 63 · function

```
bool UBTDecorator_KeepInCone::CalculateCurrentDirection(const UBehaviorTreeComponent & OwnerComp,FVector & Direction) const
```

AST · строки 63–83

```
65 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
66 Если (BlackboardComp == nullptr)
68   Возвращает false
71 Объявляет — FVector PointA = FVector::ZeroVector;
72 Объявляет — FVector PointB = FVector::ZeroVector;
73 Объявляет — const bool bHasPointA = BlackboardComp->GetLocationFromEntry(ConeOrigin.GetSelectedKeyID(), PointA);
74 Объявляет — const bool bHasPointB = BlackboardComp->GetLocationFromEntry(Observed.GetSelectedKeyID(), PointB);
76 Если (bHasPointA && bHasPointB)
78   Записывает в Direction значение (PointB - PointA).GetSafeNormal()
79   Возвращает true
82 Возвращает false
```

<a id="sym-1159205"></a>

## UBTDecorator_KeepInCone::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 85 · function

```
void UBTDecorator_KeepInCone::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 85–92

```
87 Объявляет — TNodeInstanceMemory* DecoratorMemory = CastInstanceNodeMemory<TNodeInstanceMemory>(NodeMemory);
88 Объявляет — FVector InitialDir(1.0f, 0, 0);
90 Вызывает CalculateCurrentDirection(OwnerComp, InitialDir)
91 Записывает в DecoratorMemory->InitialDirection значение InitialDir
```

<a id="sym-1159206"></a>

## UBTDecorator_KeepInCone::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 94 · function

```
void UBTDecorator_KeepInCone::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 94–108

```
96 Объявляет — const TNodeInstanceMemory* DecoratorMemory = CastInstanceNodeMemory<TNodeInstanceMemory>(NodeMemory);
97 Объявляет — FVector CurrentDir(1.0f, 0, 0);
99 Если (CalculateCurrentDirection(OwnerComp, CurrentDir))
101   Объявляет — const FVector::FReal Angle = DecoratorMemory->InitialDirection.CosineAngle2D(CurrentDir);
102   Объявляет — const float ConeHalfAngleDot = GetConeHalfAngleDot(OwnerComp);
103   Если (Angle < ConeHalfAngleDot || (IsInversed() && Angle > ConeHalfAngleDot))
105     Вызывает OwnerComp.RequestExecution(this)
```

<a id="sym-1159207"></a>

## UBTDecorator_KeepInCone::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 110 · function

```
FString UBTDecorator_KeepInCone::GetStaticDescription() const
```

AST · строки 110–118

```
112 Возвращает FString::Printf(TEXT("%s: %s in +- %s degree cone of initial direction [%s-%s]"), *Super::GetStaticDescription(), *Observed.SelectedKeyName.ToString(), *ConeHalfAngle.ToString(), *ConeOrigin.SelectedKeyName.ToString(), *Observed.SelectedKeyName.ToString())
```

<a id="sym-1159208"></a>

## UBTDecorator_KeepInCone::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 120 · function

```
void UBTDecorator_KeepInCone::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 120–136

```
122 Объявляет — const TNodeInstanceMemory* DecoratorMemory = CastInstanceNodeMemory<TNodeInstanceMemory>(NodeMemory);
123 Объявляет — FVector CurrentDir(1.0f, 0, 0);
125 Если (CalculateCurrentDirection(OwnerComp, CurrentDir))
127   Объявляет — const FVector::FReal CurrentAngleDot = DecoratorMemory->InitialDirection.CosineAngle2D(CurrentDir);
128   Объявляет — const FVector::FReal CurrentAngleRad = FMath::Acos(CurrentAngleDot);
130   Вызывает Values.Add(FString::Printf(TEXT("Angle: %.0f (%s cone)"), FMath::RadiansToDegrees(CurrentAngleRad), CurrentAngleDot < GetConeHalfAngleDot(OwnerComp) ? TEXT("outside") : TEXT("inside") ))
```

<a id="sym-1159209"></a>

## UBTDecorator_KeepInCone::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 138 · function

```
uint16 UBTDecorator_KeepInCone::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами TNodeInstanceMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает sizeof(TNodeInstanceMemory)
```

<a id="sym-1159210"></a>

## UBTDecorator_KeepInCone::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 143 · function

```
void UBTDecorator_KeepInCone::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 143–146

```
145 Вызывает InitializeNodeMemory<TNodeInstanceMemory>(NodeMemory, InitType)
```

<a id="sym-1159211"></a>

## UBTDecorator_KeepInCone::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 148 · function

```
void UBTDecorator_KeepInCone::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 148–151

```
150 Вызывает CleanupNodeMemory<TNodeInstanceMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159212"></a>

## UBTDecorator_KeepInCone::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 155 · function

```
FName UBTDecorator_KeepInCone::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.KeepInCone.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FName("BTEditor.Graph.BTNode.Decorator.KeepInCone.Icon")
```

<a id="sym-1159213"></a>

## UBTDecorator_KeepInCone::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_KeepInCone.cpp, строка 160 · function

```
FString UBTDecorator_KeepInCone::GetErrorMessage() const
```

AST · строки 160–167

```
162 Если (GetBlackboardAsset() == nullptr)
164   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
166 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159214"></a>

## UBTDecorator_Loop::UBTDecorator_Loop

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 10 · function

```
UBTDecorator_Loop::UBTDecorator_Loop(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–20

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в NodeName значение "Loop"
13 Записывает в NumLoops значение 3
14 Записывает в InfiniteLoopTimeoutTime значение -1.f
15 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
17 Записывает в bAllowAbortNone значение false
18 Записывает в bAllowAbortLowerPri значение false
19 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159215"></a>

## UBTDecorator_Loop::OnNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 22 · function

```
void UBTDecorator_Loop::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

AST · строки 22–66

```
24 Объявляет — FBTLoopDecoratorMemory* DecoratorMemory = GetNodeMemory<FBTLoopDecoratorMemory>(SearchData);
25 Объявляет — FBTCompositeMemory* ParentMemory = GetParentNode()->GetNodeMemory<FBTCompositeMemory>(SearchData);
26 Объявляет — const bool bIsSpecialNode = GetParentNode()->IsA(UBTComposite_SimpleParallel::StaticClass());
28 Если ((bIsSpecialNode && ParentMemory->CurrentChild == BTSpecialChild::NotInitialized) || (!bIsSpecialNode && ParentMemory->CurrentChild != ChildIndex))
32   Записывает в DecoratorMemory->RemainingExecutions значение IntCastChecked<uint8>(NumLoops.GetValue(SearchData.OwnerComp))
33   Записывает в DecoratorMemory->TimeStarted значение GetWorld()->GetTimeSeconds()
36 Объявляет — bool bShouldLoop = false;
37 Если (bInfiniteLoop)
40   Если (SearchData.SearchId != DecoratorMemory->SearchId)
42     Объявляет — const float Timeout = InfiniteLoopTimeoutTime.GetValue(SearchData.OwnerComp);
43     Если ((Timeout < 0.f) || ((DecoratorMemory->TimeStarted + Timeout) > GetWorld()->GetTimeSeconds()))
45       Записывает в bShouldLoop значение true
49   Записывает в DecoratorMemory->SearchId значение SearchData.SearchId
51 Иначе
53   Если (DecoratorMemory->RemainingExecutions > 0)
55     Операция — DecoratorMemory->RemainingExecutions--
57   Записывает в bShouldLoop значение DecoratorMemory->RemainingExecutions > 0
62 Если (bShouldLoop)
64   Вызывает GetParentNode()->SetChildOverride(SearchData, ChildIndex)
```

<a id="sym-1159216"></a>

## UBTDecorator_Loop::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 68 · function

```
FString UBTDecorator_Loop::GetStaticDescription() const
```

AST · строки 68–86

```
71 Если (bInfiniteLoop)
73   Если (InfiniteLoopTimeoutTime.GetKey().IsNone() && InfiniteLoopTimeoutTime.GetValue(static_cast<const UBehaviorTreeComponent*>(nullptr)) <= 0.f)
75     Возвращает FString::Printf(TEXT("%s: infinite"), *Super::GetStaticDescription())
77   Иначе
79     Возвращает FString::Printf(TEXT("%s: loop for %s seconds"), *Super::GetStaticDescription(), *InfiniteLoopTimeoutTime.ToString())
82 Иначе
84   Возвращает FString::Printf(TEXT("%s: %s loops"), *Super::GetStaticDescription(), *NumLoops.ToString())
```

<a id="sym-1159217"></a>

## UBTDecorator_Loop::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 88 · function

```
void UBTDecorator_Loop::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 88–105

```
90 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
92 Объявляет — const float Timeout = InfiniteLoopTimeoutTime.GetValue(OwnerComp);
93 Если (!bInfiniteLoop)
95   Объявляет — FBTLoopDecoratorMemory* DecoratorMemory = (FBTLoopDecoratorMemory*)NodeMemory;
96   Вызывает Values.Add(FString::Printf(TEXT("loops remaining: %d"), DecoratorMemory->RemainingExecutions))
98 Иначе
98   Если (Timeout > 0.f)
100     Объявляет — FBTLoopDecoratorMemory* DecoratorMemory = (FBTLoopDecoratorMemory*)NodeMemory;
102     Объявляет — const double TimeRemaining = FMath::Max(Timeout - (GetWorld()->GetTimeSeconds() - DecoratorMemory->TimeStarted), 0.f);
103     Вызывает Values.Add(FString::Printf(TEXT("time remaining: %s"), *FString::SanitizeFloat(TimeRemaining)))
```

<a id="sym-1159218"></a>

## UBTDecorator_Loop::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 107 · function

```
uint16 UBTDecorator_Loop::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTLoopDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает sizeof(FBTLoopDecoratorMemory)
```

<a id="sym-1159219"></a>

## UBTDecorator_Loop::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 112 · function

```
void UBTDecorator_Loop::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 112–115

```
114 Вызывает InitializeNodeMemory<FBTLoopDecoratorMemory>(NodeMemory, InitType)
```

<a id="sym-1159220"></a>

## UBTDecorator_Loop::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 117 · function

```
void UBTDecorator_Loop::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 117–120

```
119 Вызывает CleanupNodeMemory<FBTLoopDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159221"></a>

## UBTDecorator_Loop::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_Loop.cpp, строка 124 · function

```
FName UBTDecorator_Loop::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Loop.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Loop.Icon")
```

<a id="sym-1159222"></a>

## UBTDecorator_LoopUntil::UBTDecorator_LoopUntil

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 10 · function

```
UBTDecorator_LoopUntil::UBTDecorator_LoopUntil(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
10 Инициализирует — : Super(ObjectInitializer)
12 Вызывает SetNodeName()
13 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
15 Записывает в bAllowAbortNone значение false
16 Записывает в bAllowAbortLowerPri значение false
17 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159223"></a>

## UBTDecorator_LoopUntil::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 20 · function

```
void UBTDecorator_LoopUntil::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 20–45

```
22 Объявляет — FBTLoopUntilDecoratorMemory* DecoratorMemory = GetNodeMemory<FBTLoopUntilDecoratorMemory>(SearchData);
25 Если (DecoratorMemory->SearchId != SearchData.SearchId)
27   Записывает в DecoratorMemory->SearchId значение SearchData.SearchId
30   Если (NodeResult != EBTNodeResult::Aborted)
32     Объявляет — const EBTNodeResult::Type ResolvedRequiredResult = static_cast<EBTNodeResult::Type>(RequiredResult.GetValue(SearchData.OwnerComp));
33     Объявляет — const bool bShouldLoop = NodeResult != ResolvedRequiredResult;
34     Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Loop until %s: Node Result is %s -> %s"), ResolvedRequiredResult == EBTNodeResult::Succeeded ? TEXT("Success") : TEXT("Failure"), NodeResult == EBTNodeResult::Succeeded ? TEXT("Succeeded") : TEXT("Failed"), bShouldLoop ? TEXT("Run Again!") : TEXT("Break"))
39     Если (bShouldLoop)
41       Вызывает GetParentNode()->SetChildOverride(SearchData, GetChildIndex())
```

<a id="sym-1159224"></a>

## UBTDecorator_LoopUntil::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 47 · function

```
uint16 UBTDecorator_LoopUntil::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTLoopUntilDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает sizeof(FBTLoopUntilDecoratorMemory)
```

<a id="sym-1159225"></a>

## UBTDecorator_LoopUntil::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 52 · function

```
void UBTDecorator_LoopUntil::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 52–55

```
54 Вызывает InitializeNodeMemory<FBTLoopUntilDecoratorMemory>(NodeMemory, InitType)
```

<a id="sym-1159226"></a>

## UBTDecorator_LoopUntil::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 57 · function

```
void UBTDecorator_LoopUntil::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 57–60

```
59 Вызывает CleanupNodeMemory<FBTLoopUntilDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159227"></a>

## UBTDecorator_LoopUntil::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 64 · function

```
FString UBTDecorator_LoopUntil::GetErrorMessage() const
```

AST · строки 64–77

```
66 Объявляет — EBTNodeResult::Type DefaultResult = static_cast<EBTNodeResult::Type>(RequiredResult.GetValue(static_cast<UBlackboardComponent*>(nullptr)));
67 Если (DefaultResult == EBTNodeResult::Aborted)
69   Возвращает TEXT("Can't use 'Aborted' as Required Result since the node won't be allowed to loop in that case")
71 Иначе
71   Если (DefaultResult == EBTNodeResult::InProgress)
73     Возвращает TEXT("Can't use 'InProgress' as Required Result since the node can never be in that state when evaluating the condition to loop")
76 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159228"></a>

## UBTDecorator_LoopUntil::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 79 · function

```
FName UBTDecorator_LoopUntil::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Loop.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Loop.Icon")
```

<a id="sym-1159229"></a>

## UBTDecorator_LoopUntil::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 84 · function

```
void UBTDecorator_LoopUntil::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–95

```
86 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
87 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("DefaultValue"))
89   Вызывает SetNodeName()
91 Иначе
91   Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("Key"))
93     Вызывает SetNodeName()
```

<a id="sym-1159230"></a>

## UBTDecorator_LoopUntil::SetNodeName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_LoopUntil.cpp, строка 99 · function

```
void UBTDecorator_LoopUntil::SetNodeName()
```

AST · строки 99–114

```
101 Объявляет — EBTNodeResult::Type DefaultResult = static_cast<EBTNodeResult::Type>(RequiredResult.GetValue(static_cast<UBlackboardComponent*>(nullptr)));
102 Если (DefaultResult == EBTNodeResult::Succeeded)
104   Записывает в NodeName значение TEXT("Loop Until Success")
106 Иначе
106   Если (DefaultResult == EBTNodeResult::Failed)
108     Записывает в NodeName значение TEXT("Loop Until Failure")
110   Иначе
112     Записывает в NodeName значение TEXT("Loop Until")
```

<a id="sym-1159231"></a>

## UBTDecorator_ReachedMoveGoal::UBTDecorator_ReachedMoveGoal

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ReachedMoveGoal.cpp, строка 9 · function

```
UBTDecorator_ReachedMoveGoal::UBTDecorator_ReachedMoveGoal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Reached move goal"
14 Записывает в bAllowAbortLowerPri значение false
15 Записывает в bAllowAbortNone значение false
16 Записывает в bAllowAbortChildNodes значение false
17 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
```

<a id="sym-1159232"></a>

## UBTDecorator_ReachedMoveGoal::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ReachedMoveGoal.cpp, строка 20 · function

```
bool UBTDecorator_ReachedMoveGoal::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 20–25

```
22 Объявляет — AAIController* AIOwner = OwnerComp.GetAIOwner();
23 Объявляет — const bool bReachedGoal = AIOwner && AIOwner->GetPathFollowingComponent() && AIOwner->GetPathFollowingComponent()->DidMoveReachGoal();
24 Возвращает bReachedGoal
```

<a id="sym-1159233"></a>

## UBTDecorator_ReachedMoveGoal::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_ReachedMoveGoal.cpp, строка 29 · function

```
FName UBTDecorator_ReachedMoveGoal::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.ReachedMoveGoal.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FName("BTEditor.Graph.BTNode.Decorator.ReachedMoveGoal.Icon")
```

<a id="sym-1159234"></a>

## UBTDecorator_SetTagCooldown::UBTDecorator_SetTagCooldown

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.cpp, строка 7 · function

```
UBTDecorator_SetTagCooldown::UBTDecorator_SetTagCooldown(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–18

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "Set Tag Cooldown"
10 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
11 Записывает в CooldownDuration значение 5.0f
12 Записывает в bAddToExistingDuration значение false
14 Записывает в bAllowAbortNone значение false
15 Записывает в bAllowAbortLowerPri значение false
16 Записывает в bAllowAbortChildNodes значение false
17 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
```

<a id="sym-1159235"></a>

## UBTDecorator_SetTagCooldown::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.cpp, строка 20 · function

```
void UBTDecorator_SetTagCooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 20–23

```
22 Вызывает SearchData.OwnerComp.AddCooldownTagDuration(CooldownTag, CooldownDuration.GetValue(SearchData.OwnerComp), bAddToExistingDuration.GetValue(SearchData.OwnerComp))
```

<a id="sym-1159236"></a>

## UBTDecorator_SetTagCooldown::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.cpp, строка 25 · function

```
FString UBTDecorator_SetTagCooldown::GetStaticDescription() const
```

AST · строки 25–29

```
28 Возвращает FString::Printf(TEXT("%s: set to %s s after execution"), *CooldownTag.ToString(), *CooldownDuration.ToString())
```

<a id="sym-1159237"></a>

## UBTDecorator_SetTagCooldown::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.cpp, строка 33 · function

```
FName UBTDecorator_SetTagCooldown::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Cooldown.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Cooldown.Icon")
```

<a id="sym-1159238"></a>

## UBTDecorator_TagCooldown::UBTDecorator_TagCooldown

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 8 · function

```
UBTDecorator_TagCooldown::UBTDecorator_TagCooldown(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–18

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "Tag Cooldown"
11 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
12 Записывает в CooldownDuration значение 5.0f
13 Записывает в bAddToExistingDuration значение false
14 Записывает в bActivatesCooldown значение true
17 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-1159239"></a>

## UBTDecorator_TagCooldown::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 20 · function

```
void UBTDecorator_TagCooldown::PostLoad()
```

AST · строки 20–24

```
22 Вызывает Super::PostLoad()
23 Записывает в bNotifyTick значение (FlowAbortMode != EBTFlowAbortMode::None)
```

<a id="sym-1159240"></a>

## UBTDecorator_TagCooldown::HasCooldownFinished

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 26 · function

```
bool UBTDecorator_TagCooldown::HasCooldownFinished(const UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 26–37

```
28 Объявляет — const double TagCooldownEndTime = OwnerComp.GetTagCooldownEndTime(CooldownTag);
30 Если (TagCooldownEndTime == 0.)
33   Возвращает true
36 Возвращает (OwnerComp.GetWorld()->GetTimeSeconds() >= TagCooldownEndTime)
```

<a id="sym-1159241"></a>

## UBTDecorator_TagCooldown::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 39 · function

```
bool UBTDecorator_TagCooldown::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

Возвращает результат HasCooldownFinished с аргументами OwnerComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает HasCooldownFinished(OwnerComp)
```

<a id="sym-1159242"></a>

## UBTDecorator_TagCooldown::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 44 · function

```
void UBTDecorator_TagCooldown::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 44–48

```
46 Объявляет — FBTTagCooldownDecoratorMemory* DecoratorMemory = InitializeNodeMemory<FBTTagCooldownDecoratorMemory>(NodeMemory, InitType);
47 Записывает в DecoratorMemory->bRequestedRestart значение false
```

<a id="sym-1159243"></a>

## UBTDecorator_TagCooldown::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 50 · function

```
void UBTDecorator_TagCooldown::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 50–53

```
52 Вызывает CleanupNodeMemory<FBTTagCooldownDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159244"></a>

## UBTDecorator_TagCooldown::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 55 · function

```
void UBTDecorator_TagCooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 55–64

```
57 Объявляет — FBTTagCooldownDecoratorMemory* DecoratorMemory = GetNodeMemory<FBTTagCooldownDecoratorMemory>(SearchData);
58 Записывает в DecoratorMemory->bRequestedRestart значение false
60 Если (bActivatesCooldown.GetValue(SearchData.OwnerComp))
62   Вызывает SearchData.OwnerComp.AddCooldownTagDuration(CooldownTag, CooldownDuration.GetValue(SearchData.OwnerComp), bAddToExistingDuration.GetValue(SearchData.OwnerComp))
```

<a id="sym-1159245"></a>

## UBTDecorator_TagCooldown::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 66 · function

```
void UBTDecorator_TagCooldown::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 66–77

```
68 Объявляет — FBTTagCooldownDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTTagCooldownDecoratorMemory>(NodeMemory);
69 Если (!DecoratorMemory->bRequestedRestart)
71   Если (HasCooldownFinished(OwnerComp))
73     Записывает в DecoratorMemory->bRequestedRestart значение true
74     Вызывает OwnerComp.RequestExecution(this)
```

<a id="sym-1159246"></a>

## UBTDecorator_TagCooldown::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 79 · function

```
FString UBTDecorator_TagCooldown::GetStaticDescription() const
```

AST · строки 79–83

```
82 Возвращает FString::Printf(TEXT("%s %s: lock for %s s after execution and return %s"), *Super::GetStaticDescription(), *CooldownTag.ToString(), *CooldownDuration.ToString(), *UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Failed))
```

<a id="sym-1159247"></a>

## UBTDecorator_TagCooldown::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 85 · function

```
void UBTDecorator_TagCooldown::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 85–103

```
87 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
89 Объявляет — const double TagCooldownEndTime = OwnerComp.GetTagCooldownEndTime(CooldownTag);
92 Если (TagCooldownEndTime > 0.)
94   Объявляет — const double TimePassed = (OwnerComp.GetWorld()->GetTimeSeconds() - TagCooldownEndTime);
96   Если (TimePassed < CooldownDuration.GetValue(OwnerComp))
98     Вызывает Values.Add(FString::Printf(TEXT("%s in %ss"), (FlowAbortMode == EBTFlowAbortMode::None) ? TEXT("unlock") : TEXT("restart"), *FString::SanitizeFloat(CooldownDuration.GetValue(OwnerComp) - TimePassed)))
```

<a id="sym-1159248"></a>

## UBTDecorator_TagCooldown::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 105 · function

```
uint16 UBTDecorator_TagCooldown::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTTagCooldownDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает sizeof(FBTTagCooldownDecoratorMemory)
```

<a id="sym-1159249"></a>

## UBTDecorator_TagCooldown::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TagCooldown.cpp, строка 112 · function

```
FName UBTDecorator_TagCooldown::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Cooldown.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Cooldown.Icon")
```

<a id="sym-1159250"></a>

## UBTDecorator_TimeLimit::UBTDecorator_TimeLimit

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 13 · function

```
UBTDecorator_TimeLimit::UBTDecorator_TimeLimit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–25

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в NodeName значение "TimeLimit"
17 Записывает в TimeLimit значение 5.0f
18 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
19 Записывает в bTickIntervals значение true
22 Записывает в bAllowAbortLowerPri значение false
23 Записывает в bAllowAbortNone значение false
24 Записывает в FlowAbortMode значение EBTFlowAbortMode::Self
```

<a id="sym-1159251"></a>

## UBTDecorator_TimeLimit::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 27 · function

```
uint16 UBTDecorator_TimeLimit::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTimeLimitMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает sizeof(FBTimeLimitMemory)
```

<a id="sym-1159252"></a>

## UBTDecorator_TimeLimit::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 32 · function

```
void UBTDecorator_TimeLimit::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const EBTMemoryInit::Type InitType) const
```

AST · строки 32–35

```
34 Вызывает InitializeNodeMemory<FBTimeLimitMemory>(NodeMemory, InitType)
```

<a id="sym-1159253"></a>

## UBTDecorator_TimeLimit::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 37 · function

```
void UBTDecorator_TimeLimit::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const EBTMemoryClear::Type CleanupType) const
```

AST · строки 37–40

```
39 Вызывает CleanupNodeMemory<FBTimeLimitMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159254"></a>

## UBTDecorator_TimeLimit::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 42 · function

```
void UBTDecorator_TimeLimit::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 42–47

```
44 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
46 Вызывает SetNextTickTime(NodeMemory, TimeLimit.GetValue(OwnerComp))
```

<a id="sym-1159255"></a>

## UBTDecorator_TimeLimit::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 49 · function

```
void UBTDecorator_TimeLimit::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 49–54

```
51 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
53 Записывает в reinterpret_cast<FBTimeLimitMemory*>(NodeMemory)->bElapsed значение false
```

<a id="sym-1159256"></a>

## UBTDecorator_TimeLimit::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 56 · function

```
bool UBTDecorator_TimeLimit::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 56–59

```
58 Возвращает !reinterpret_cast<FBTimeLimitMemory*>(NodeMemory)->bElapsed
```

<a id="sym-1159257"></a>

## UBTDecorator_TimeLimit::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 61 · function

```
void UBTDecorator_TimeLimit::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const float DeltaSeconds)
```

AST · строки 61–87

```
63 Объявляет — FBTimeLimitMemory* TimeLimitMemory = CastInstanceNodeMemory<FBTimeLimitMemory>(NodeMemory);
64 Объявляет — const float Limit = TimeLimit.GetValue(OwnerComp);
65 Если (DeltaSeconds < Limit && !FMath::IsNearlyEqual(DeltaSeconds, Limit, UE_KINDA_SMALL_NUMBER))
67   Объявляет — const FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
68   Вызывает ensureMsgf(false, TEXT("Using SetNextTickTime in OnBecomeRelevant should guarantee that we are only getting ticked when the time limit is finished. DT=%f, TimeLimit=%f Node:%d, BT: %s, NextTickRemainingTime=%f, AccumulatedDeltaTime=%f, bElapsed=%s"), DeltaSeconds, Limit, static_cast<int32>(GetExecutionIndex()), *GetNameSafe(GetTreeAsset()), AuxMemory->NextTickRemainingTime, AuxMemory->AccumulatedDeltaTime, TimeLimitMemory->bElapsed ? TEXT("True") : TEXT("False"))
80 Записывает в TimeLimitMemory->bElapsed значение true
84 Вызывает SetNextTickTime(NodeMemory, FLT_MAX)
86 Вызывает OwnerComp.RequestExecution(this)
```

<a id="sym-1159258"></a>

## UBTDecorator_TimeLimit::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 89 · function

```
FString UBTDecorator_TimeLimit::GetStaticDescription() const
```

AST · строки 89–94

```
92 Возвращает FString::Printf(TEXT("%s: %s after %s s"), *Super::GetStaticDescription(), *UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Failed), *TimeLimit.ToString())
```

<a id="sym-1159259"></a>

## UBTDecorator_TimeLimit::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 96 · function

```
void UBTDecorator_TimeLimit::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 96–108

```
98 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
100 Объявляет — const FBTAuxiliaryMemory* DecoratorMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
101 Если (OwnerComp.GetWorld())
103   Объявляет — const float TimeLeft = DecoratorMemory->NextTickRemainingTime > 0.f ? DecoratorMemory->NextTickRemainingTime : 0.f;
104   Вызывает Values.Add(FString::Printf(TEXT("%s in %ss"), *UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Failed), *FString::SanitizeFloat(TimeLeft)))
```

<a id="sym-1159260"></a>

## UBTDecorator_TimeLimit::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Decorators/BTDecorator_TimeLimit.cpp, строка 112 · function

```
FName UBTDecorator_TimeLimit::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.TimeLimit.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FName("BTEditor.Graph.BTNode.Decorator.TimeLimit.Icon")
```

<a id="sym-1159261"></a>

## UBTService_BlackboardBase::UBTService_BlackboardBase

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlackboardBase.cpp, строка 7 · function

```
UBTService_BlackboardBase::UBTService_BlackboardBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "BlackboardBase"
```

<a id="sym-1159262"></a>

## UBTService_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlackboardBase.cpp, строка 14 · function

```
void UBTService_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 14–26

```
16 Вызывает Super::InitializeFromAsset(Asset)
18 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
20   Вызывает BlackboardKey.ResolveSelectedKey(*BBAsset)
22 Иначе
24   Вызывает BlackboardKey.InvalidateResolvedKey()
```

<a id="sym-1159263"></a>

## UBTService_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlackboardBase.cpp, строка 29 · function

```
FString UBTService_BlackboardBase::GetErrorMessage() const
```

AST · строки 29–36

```
31 Если (GetBlackboardAsset() == nullptr)
33   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
35 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159264"></a>

## UBTService_BlueprintBase::UBTService_BlueprintBase

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 11 · function

```
UBTService_BlueprintBase::UBTService_BlueprintBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–32

```
11 Инициализирует — : Super(ObjectInitializer)
13 Объявляет — UClass* StopAtClass = UBTService_BlueprintBase::StaticClass();
14 Записывает в ReceiveTickImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveTick"), TEXT("ReceiveTickAI"), *this, *StopAtClass)
15 Записывает в ReceiveActivationImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveActivation"), TEXT("ReceiveActivationAI"), *this, *StopAtClass)
16 Записывает в ReceiveDeactivationImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveDeactivation"), TEXT("ReceiveDeactivationAI"), *this, *StopAtClass)
17 Записывает в ReceiveSearchStartImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveSearchStart"), TEXT("ReceiveSearchStartAI"), *this, *StopAtClass)
19 Записывает в bNotifyBecomeRelevant значение ReceiveActivationImplementations != 0
20 Записывает в bNotifyCeaseRelevant значение ReceiveDeactivationImplementations != 0
21 Записывает в bNotifyOnSearch значение ReceiveSearchStartImplementations != 0
22 Записывает в bNotifyTick значение ReceiveTickImplementations != 0
23 Записывает в bShowPropertyDetails значение true
26 Записывает в bCreateNodeInstance значение true
28 Если (HasAnyFlags(RF_ClassDefaultObject))
30   Вызывает BlueprintNodeHelpers::CollectPropertyData(this, StopAtClass, PropertyData)
```

<a id="sym-1159265"></a>

## UBTService_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 34 · function

```
void UBTService_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 34–41

```
36 Вызывает Super::InitializeFromAsset(Asset)
37 Если (Asset.BlackboardAsset)
39   Вызывает BlueprintNodeHelpers::ResolveBlackboardSelectors(*this, *StaticClass(), *Asset.BlackboardAsset)
```

<a id="sym-1159266"></a>

## UBTService_BlueprintBase::SetOwner

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 43 · function

```
void UBTService_BlueprintBase::SetOwner(AActor * InActorOwner)
```

AST · строки 43–47

```
45 Записывает в ActorOwner значение InActorOwner
46 Записывает в AIOwner значение Cast<AAIController>(InActorOwner)
```

<a id="sym-1159267"></a>

## UBTService_BlueprintBase::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 49 · function

```
void UBTService_BlueprintBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 49–62

```
51 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
54 Если (AIOwner != nullptr && (ReceiveActivationImplementations & FBTNodeBPImplementationHelper::AISpecific))
56   Вызывает ReceiveActivationAI(AIOwner, AIOwner->GetPawn())
58 Иначе
58   Если (ReceiveActivationImplementations & FBTNodeBPImplementationHelper::Generic)
60     Вызывает ReceiveActivation(ActorOwner)
```

<a id="sym-1159268"></a>

## UBTService_BlueprintBase::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 64 · function

```
void UBTService_BlueprintBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 64–91

```
66 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
68 Если (!OwnerComp.HasAnyFlags(RF_BeginDestroyed) && OwnerComp.GetOwner())
72   Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
74   Если (AIOwner != nullptr && (ReceiveDeactivationImplementations & FBTNodeBPImplementationHelper::AISpecific))
76     Вызывает ReceiveDeactivationAI(AIOwner, AIOwner->GetPawn())
78   Иначе
78     Если (ReceiveDeactivationImplementations & FBTNodeBPImplementationHelper::Generic)
80       Вызывает ReceiveDeactivation(ActorOwner)
83 Иначе
85   Вызывает UE_LOGF(LogBehaviorTree, Warning, "OnCeaseRelevant called on Blueprint service %ls with invalid owner.  OwnerComponent: %ls, OwnerComponent Owner: %ls.  %ls" , *GetNameSafe(this), *OwnerComp.GetName(), *GetNameSafe(OwnerComp.GetOwner()) , OwnerComp.HasAnyFlags(RF_BeginDestroyed) ? TEXT("OwnerComponent has BeginDestroyed flag") : TEXT("") )
```

<a id="sym-1159269"></a>

## UBTService_BlueprintBase::OnSearchStart

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 93 · function

```
void UBTService_BlueprintBase::OnSearchStart(FBehaviorTreeSearchData & SearchData)
```

AST · строки 93–108

```
95 Вызывает Super::OnSearchStart(SearchData)
97 Если (ReceiveSearchStartImplementations != 0)
99   Если (AIOwner != nullptr && (ReceiveSearchStartImplementations & FBTNodeBPImplementationHelper::AISpecific))
101     Вызывает ReceiveSearchStartAI(AIOwner, AIOwner->GetPawn())
103   Иначе
103     Если (ReceiveSearchStartImplementations & FBTNodeBPImplementationHelper::Generic)
105       Вызывает ReceiveSearchStart(ActorOwner)
```

<a id="sym-1159270"></a>

## UBTService_BlueprintBase::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 110 · function

```
void UBTService_BlueprintBase::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 110–122

```
112 Вызывает Super::TickNode(OwnerComp, NodeMemory, DeltaSeconds)
114 Если (AIOwner != nullptr && (ReceiveTickImplementations & FBTNodeBPImplementationHelper::AISpecific))
116   Вызывает ReceiveTickAI(AIOwner, AIOwner->GetPawn(), DeltaSeconds)
118 Иначе
118   Если (ReceiveTickImplementations & FBTNodeBPImplementationHelper::Generic)
120     Вызывает ReceiveTick(ActorOwner, DeltaSeconds)
```

<a id="sym-1159271"></a>

## UBTService_BlueprintBase::IsServiceActive

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 124 · function

```
bool UBTService_BlueprintBase::IsServiceActive() const
```

AST · строки 124–129

```
126 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
127 Объявляет — const bool bIsActive = OwnerComp->IsAuxNodeActive(this);
128 Возвращает bIsActive
```

<a id="sym-1159272"></a>

## UBTService_BlueprintBase::GetStaticServiceDescription

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 131 · function

```
FString UBTService_BlueprintBase::GetStaticServiceDescription() const
```

AST с фрагментами · строки 131–173

```
133 Объявляет — FString ReturnDesc #if WITH_EDITORONLY_DATA = CustomDescription #endif // WITH_EDITORONLY_DATA ;
139 Объявляет — UBTService_BlueprintBase* CDO = (UBTService_BlueprintBase*)(GetClass()->GetDefaultObject());
140 Если (CDO)
142   Если (bShowEventDetails)
144     Обновляет ReturnDesc операцией += с FString::Printf(TEXT("%s, %s, %s, %s\n"), ReceiveTickImplementations != 0 ? *GetStaticTickIntervalDescription() : TEXT("No tick"), ReceiveActivationImplementations != 0 ? TEXT("Activation") : TEXT("No Activation"), ReceiveDeactivationImplementations != 0 ? TEXT("Deactivation") : TEXT("No Deactivation"), ReceiveSearchStartImplementations != 0 ? TEXT("Search Start") : TEXT("No Search Start"))
150   Иначе
153     Если (ReceiveTickImplementations != 0)
155       Обновляет ReturnDesc операцией += с Super::GetStaticServiceDescription()
157     Обновляет ReturnDesc операцией += с TEXT('\n')
160   Если (bShowPropertyDetails)
162     Объявляет — UClass* StopAtClass = UBTService_BlueprintBase::StaticClass();
163     Объявляет — FString PropertyDesc = BlueprintNodeHelpers::CollectPropertyDescription(this, StopAtClass, CDO->PropertyData);
164     Если (PropertyDesc.Len())
166       Обновляет ReturnDesc операцией += с TEXT("\n")
167       Обновляет ReturnDesc операцией += с PropertyDesc
172 Возвращает ReturnDesc
```

<a id="sym-1159273"></a>

## UBTService_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 175 · function

```
void UBTService_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 175–183

```
177 Объявляет — UBTService_BlueprintBase* CDO = (UBTService_BlueprintBase*)(GetClass()->GetDefaultObject());
178 Если (CDO && CDO->PropertyData.Num())
180   Объявляет — UClass* StopAtClass = UBTService_BlueprintBase::StaticClass();
181   Вызывает BlueprintNodeHelpers::DescribeRuntimeValues(this, CDO->PropertyData, Values)
```

<a id="sym-1159274"></a>

## UBTService_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 185 · function

```
void UBTService_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

Передаёт управление BlueprintNodeHelpers::AbortLatentActions с аргументами OwnerComp, *this. Сам вызов записан как отдельная инструкция.

AST · строки 185–189

```
188 Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
```

<a id="sym-1159275"></a>

## UBTService_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_BlueprintBase.cpp, строка 193 · function

```
bool UBTService_BlueprintBase::UsesBlueprint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–196

```
195 Возвращает true
```

<a id="sym-1159276"></a>

## UBTService_DefaultFocus::UBTService_DefaultFocus

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 12 · function

```
UBTService_DefaultFocus::UBTService_DefaultFocus(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в NodeName значение "Set default focus"
17 Записывает в bTickIntervals значение false
18 Вызывает INIT_SERVICE_NODE_NOTIFY_FLAGS()
20 Записывает в FocusPriority значение EAIFocusPriority::Default
23 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTService_DefaultFocus, BlackboardKey), AActor::StaticClass())
24 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTService_DefaultFocus, BlackboardKey))
```

<a id="sym-1159277"></a>

## UBTService_DefaultFocus::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 27 · function

```
void UBTService_DefaultFocus::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 27–61

```
29 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
31 Объявляет — FBTFocusMemory* MyMemory = CastInstanceNodeMemory<FBTFocusMemory>(NodeMemory);
32 Вызывает check(MyMemory)
33 Вызывает MyMemory->Reset()
35 Объявляет — AAIController* OwnerController = OwnerComp.GetAIOwner();
36 Объявляет — UBlackboardComponent* MyBlackboard = OwnerComp.GetBlackboardComponent();
38 Если (OwnerController != nullptr && MyBlackboard != nullptr)
40   Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
42     Объявляет — UObject* KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Object>(BlackboardKey.GetSelectedKeyID());
43     Объявляет — AActor* TargetActor = Cast<AActor>(KeyValue);
44     Если (TargetActor)
46       Вызывает OwnerController->SetFocus(TargetActor, FocusPriority)
47       Записывает в MyMemory->FocusActorSet значение TargetActor
48       Записывает в MyMemory->bActorSet значение true
51   Иначе
53     Объявляет — const FVector FocusLocation = MyBlackboard->GetValue<UBlackboardKeyType_Vector>(BlackboardKey.GetSelectedKeyID());
54     Вызывает OwnerController->SetFocalPoint(FocusLocation, FocusPriority)
55     Записывает в MyMemory->FocusLocationSet значение FocusLocation
58   Объявляет — const FBlackboard::FKey KeyID = BlackboardKey.GetSelectedKeyID();
59   Вызывает MyBlackboard->RegisterObserver(KeyID, this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTService_DefaultFocus::OnBlackboardKeyValueChange))
```

<a id="sym-1159278"></a>

## UBTService_DefaultFocus::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 63 · function

```
void UBTService_DefaultFocus::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 63–93

```
65 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
67 Объявляет — FBTFocusMemory* MyMemory = CastInstanceNodeMemory<FBTFocusMemory>(NodeMemory);
68 Вызывает check(MyMemory)
69 Объявляет — AAIController* OwnerController = OwnerComp.GetAIOwner();
70 Если (OwnerController != nullptr)
72   Объявляет — bool bClearFocus = false;
73   Если (MyMemory->bActorSet)
75     Записывает в bClearFocus значение (MyMemory->FocusActorSet == OwnerController->GetFocusActorForPriority(FocusPriority))
77   Иначе
79     Записывает в bClearFocus значение (MyMemory->FocusLocationSet == OwnerController->GetFocalPointForPriority(FocusPriority))
82   Если (bClearFocus)
84     Вызывает OwnerController->ClearFocus(FocusPriority)
88 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
89 Если (BlackboardComp)
91   Вызывает BlackboardComp->UnregisterObserversFrom(this)
```

<a id="sym-1159279"></a>

## UBTService_DefaultFocus::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 95 · function

```
FString UBTService_DefaultFocus::GetStaticDescription() const
```

AST · строки 95–105

```
97 Объявляет — FString KeyDesc("invalid");
98 Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass() || BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
101   Записывает в KeyDesc значение BlackboardKey.SelectedKeyName.ToString()
104 Возвращает FString::Printf(TEXT("Set default focus to %s"), *KeyDesc)
```

<a id="sym-1159280"></a>

## UBTService_DefaultFocus::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 107 · function

```
EBlackboardNotificationResult UBTService_DefaultFocus::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 107–140

```
109 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(Blackboard.GetBrainComponent());
110 Объявляет — AAIController* OwnerController = OwnerComp ? OwnerComp->GetAIOwner() : nullptr;
111 Если (OwnerController == nullptr)
113   Возвращает EBlackboardNotificationResult::ContinueObserving
116 Объявляет — const int32 NodeInstanceIdx = OwnerComp->FindInstanceContainingNode(this);
117 Объявляет — FBTFocusMemory* MyMemory = CastInstanceNodeMemory<FBTFocusMemory>(OwnerComp->GetNodeMemory(this, NodeInstanceIdx));
118 Вызывает MyMemory->Reset()
119 Вызывает OwnerController->ClearFocus(FocusPriority)
121 Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
123   Объявляет — UObject* KeyValue = Blackboard.GetValue<UBlackboardKeyType_Object>(ChangedKeyID);
124   Объявляет — AActor* TargetActor = Cast<AActor>(KeyValue);
125   Если (TargetActor)
127     Вызывает OwnerController->SetFocus(TargetActor, FocusPriority)
128     Записывает в MyMemory->FocusActorSet значение TargetActor
129     Записывает в MyMemory->bActorSet значение true
132 Иначе
134   Объявляет — const FVector FocusLocation = Blackboard.GetValue<UBlackboardKeyType_Vector>(ChangedKeyID);
135   Вызывает OwnerController->SetFocalPoint(FocusLocation, FocusPriority)
136   Записывает в MyMemory->FocusLocationSet значение FocusLocation
139 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159281"></a>

## UBTService_DefaultFocus::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 142 · function

```
void UBTService_DefaultFocus::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 142–145

```
144 Вызывает InitializeNodeMemory<FBTFocusMemory>(NodeMemory, InitType)
```

<a id="sym-1159282"></a>

## UBTService_DefaultFocus::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 147 · function

```
void UBTService_DefaultFocus::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 147–150

```
149 Вызывает CleanupNodeMemory<FBTFocusMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159283"></a>

## UBTService_DefaultFocus::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_DefaultFocus.cpp, строка 154 · function

```
FName UBTService_DefaultFocus::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Service.DefaultFocus.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает FName("BTEditor.Graph.BTNode.Service.DefaultFocus.Icon")
```

<a id="sym-1159284"></a>

## UBTService_RunEQS::UBTService_RunEQS

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 17 · function

```
UBTService_RunEQS::UBTService_RunEQS(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–39

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в NodeName значение "Run EQS query on a regular basis"
22 Записывает в bNotifyBecomeRelevant значение false
23 Записывает в bNotifyCeaseRelevant значение true
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Записывает в bCanTickOnSearchStartBeExposed значение false
29   Записывает в bCallTickOnSearchStart значение false
33 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTService_RunEQS, BlackboardKey), AActor::StaticClass())
34 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTService_RunEQS, BlackboardKey))
36 Записывает в QueryFinishedDelegate значение FQueryFinishedSignature::CreateUObject(this, &UBTService_RunEQS::OnQueryFinished)
38 Записывает в bUpdateBBOnFail значение GET_AI_CONFIG_VAR(bClearBBEntryOnBTEQSFail)
```

<a id="sym-1159285"></a>

## UBTService_RunEQS::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 41 · function

```
void UBTService_RunEQS::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 41–46

```
43 Вызывает Super::InitializeFromAsset(Asset)
45 Вызывает EQSRequest.InitForOwnerAndBlackboard(*this, GetBlackboardAsset())
```

<a id="sym-1159286"></a>

## UBTService_RunEQS::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 48 · function

```
void UBTService_RunEQS::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 48–70

```
50 Объявляет — AActor* QueryOwner = OwnerComp.GetOwner();
51 Объявляет — AController* ControllerOwner = Cast<AController>(QueryOwner);
52 Если (ControllerOwner)
54   Записывает в QueryOwner значение ControllerOwner->GetPawn()
57 Если (QueryOwner && EQSRequest.IsValid())
59   Объявляет — const UBlackboardComponent* BlackboardComponent = OwnerComp.GetBlackboardComponent();
60   Объявляет — FBTEQSServiceMemory* MyMemory = CastInstanceNodeMemory<FBTEQSServiceMemory>(NodeMemory);
63   Если (MyMemory->RequestID == INDEX_NONE)
65     Записывает в MyMemory->RequestID значение EQSRequest.Execute(*QueryOwner, BlackboardComponent, QueryFinishedDelegate)
69 Вызывает Super::TickNode(OwnerComp, NodeMemory, DeltaSeconds)
```

<a id="sym-1159287"></a>

## UBTService_RunEQS::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 72 · function

```
FString UBTService_RunEQS::GetStaticDescription() const
```

AST · строки 72–76

```
74 Возвращает EQSRequest.bUseBBKeyForQueryTemplate ? FString::Printf(TEXT("%s: EQS query indicated by %s blackboard key\nResult Blackboard key: %s"), *Super::GetStaticDescription(), *EQSRequest.EQSQueryBlackboardKey.SelectedKeyName.ToString(), *BlackboardKey.SelectedKeyName.ToString()) : FString::Printf(TEXT("%s: %s\nResult Blackboard key: %s"), *Super::GetStaticDescription(), *GetNameSafe(EQSRequest.QueryTemplate), *BlackboardKey.SelectedKeyName.ToString())
```

<a id="sym-1159288"></a>

## UBTService_RunEQS::OnQueryFinished

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 78 · function

```
void UBTService_RunEQS::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

AST · строки 78–126

```
80 Если (Result->IsAborted())
82   Завершает вызов без значения
85 Объявляет — AActor* MyOwner = Cast<AActor>(Result->Owner.Get());
86 Если (APawn* PawnOwner = Cast<APawn>(MyOwner))
88   Записывает в MyOwner значение PawnOwner->GetController()
91 Объявляет — UBehaviorTreeComponent* BTComp = MyOwner ? MyOwner->FindComponentByClass<UBehaviorTreeComponent>() : NULL;
92 Если (!BTComp)
94   Вызывает UE_LOGF(LogBehaviorTree, Warning, "Unable to find behavior tree to notify about finished query from %ls!", *GetNameSafe(MyOwner))
95   Завершает вызов без значения
98 Объявляет — FBTEQSServiceMemory* MyMemory = CastInstanceNodeMemory<FBTEQSServiceMemory>(BTComp->GetNodeMemory(this, BTComp->FindInstanceContainingNode(this)));
99 Если (!ensureMsgf(MyMemory && MyMemory->RequestID != INDEX_NONE, TEXT("%hs called while the BT node is not or no longer active."), __FUNCTION__))
101   Завершает вызов без значения
104 Объявляет — bool bSuccess = Result->IsSuccessful() && (Result->Items.Num() >= 1);
105 Если (bSuccess)
107   Объявляет — UBlackboardComponent* MyBlackboard = BTComp->GetBlackboardComponent();
108   Объявляет — UEnvQueryItemType* ItemTypeCDO = Result->ItemType->GetDefaultObject<UEnvQueryItemType>();
110   Записывает в bSuccess значение ItemTypeCDO->StoreInBlackboard(BlackboardKey, MyBlackboard, Result->RawData.GetData() + Result->Items[0].DataOffset)
111   Если (!bSuccess)
113     Вызывает UE_VLOG(MyOwner, LogBehaviorTree, Warning, TEXT("Failed to store query result! item:%s key:%s"), *UEnvQueryTypes::GetShortTypeName(Result->ItemType).ToString(), *UBehaviorTreeTypes::GetShortTypeName(BlackboardKey.SelectedKeyType))
118 Иначе
118   Если (bUpdateBBOnFail)
120     Объявляет — UBlackboardComponent* MyBlackboard = BTComp->GetBlackboardComponent();
121     Вызывает check(MyBlackboard)
122     Вызывает MyBlackboard->ClearValue(BlackboardKey.GetSelectedKeyID())
125 Записывает в MyMemory->RequestID значение INDEX_NONE
```

<a id="sym-1159289"></a>

## UBTService_RunEQS::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 128 · function

```
void UBTService_RunEQS::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 128–148

```
130 Объявляет — FBTEQSServiceMemory* MyMemory = CastInstanceNodeMemory<FBTEQSServiceMemory>(NodeMemory);
131 Вызывает check(MyMemory)
133 Если (MyMemory->RequestID != INDEX_NONE)
135   Объявляет — UWorld* World = OwnerComp.GetWorld();
136   Если (World)
139     Объявляет — UEnvQueryManager* EQSManager = UEnvQueryManager::GetCurrent(World);
140     Вызывает check(EQSManager)
141     Вызывает EQSManager->AbortQuery(MyMemory->RequestID)
144   Записывает в MyMemory->RequestID значение INDEX_NONE
147 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
```

<a id="sym-1159290"></a>

## UBTService_RunEQS::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 150 · function

```
void UBTService_RunEQS::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 150–155

```
152 Объявляет — FBTEQSServiceMemory* MyMemory = InitializeNodeMemory<FBTEQSServiceMemory>(NodeMemory, InitType);
153 Вызывает check(MyMemory)
154 Записывает в MyMemory->RequestID значение INDEX_NONE
```

<a id="sym-1159291"></a>

## UBTService_RunEQS::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 157 · function

```
void UBTService_RunEQS::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 157–165

```
159 Ветка препроцессора — #if WITH_EDITOR
160   Объявляет — const FBTEQSServiceMemory* MyMemory = CastInstanceNodeMemory<FBTEQSServiceMemory>(NodeMemory);
161   Вызывает check(MyMemory)
162   Вызывает ensure(MyMemory->RequestID == INDEX_NONE)
164 Вызывает CleanupNodeMemory<FBTEQSServiceMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159292"></a>

## UBTService_RunEQS::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Services/BTService_RunEQS.cpp, строка 168 · function

```
void UBTService_RunEQS::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 168–177

```
170 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
172 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBTService_RunEQS, EQSRequest))
175   Вызывает EQSRequest.PostEditChangeProperty(*this, PropertyChangedEvent)
```

<a id="sym-1159293"></a>

## UBTTask_BlackboardBase::UBTTask_BlackboardBase

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlackboardBase.cpp, строка 7 · function

```
UBTTask_BlackboardBase::UBTTask_BlackboardBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "BlackboardBase"
```

<a id="sym-1159294"></a>

## UBTTask_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlackboardBase.cpp, строка 14 · function

```
void UBTTask_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 14–26

```
16 Вызывает Super::InitializeFromAsset(Asset)
18 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
20   Вызывает BlackboardKey.ResolveSelectedKey(*BBAsset)
22 Иначе
24   Вызывает BlackboardKey.InvalidateResolvedKey()
```

<a id="sym-1159295"></a>

## UBTTask_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlackboardBase.cpp, строка 29 · function

```
FString UBTTask_BlackboardBase::GetErrorMessage() const
```

AST · строки 29–36

```
31 Если (GetBlackboardAsset() == nullptr)
33   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
35 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159296"></a>

## UBTTask_BlueprintBase::UBTTask_BlueprintBase

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 11 · function

```
UBTTask_BlueprintBase::UBTTask_BlueprintBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–30

```
11 Инициализирует — : Super(ObjectInitializer)
13 Объявляет — const UClass* StopAtClass = UBTTask_BlueprintBase::StaticClass();
14 Записывает в ReceiveTickImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveTick"), TEXT("ReceiveTickAI"), *this, *StopAtClass)
15 Записывает в ReceiveExecuteImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveExecute"), TEXT("ReceiveExecuteAI"), *this, *StopAtClass)
16 Записывает в ReceiveAbortImplementations значение FBTNodeBPImplementationHelper::CheckEventImplementationVersion(TEXT("ReceiveAbort"), TEXT("ReceiveAbortAI"), *this, *StopAtClass)
18 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
19 Записывает в bNotifyTick значение ReceiveTickImplementations != FBTNodeBPImplementationHelper::NoImplementation
20 Записывает в bShowPropertyDetails значение true
21 Записывает в bIsAborting значение false
24 Записывает в bCreateNodeInstance значение true
26 Если (HasAnyFlags(RF_ClassDefaultObject))
28   Вызывает BlueprintNodeHelpers::CollectPropertyData(this, StopAtClass, PropertyData)
```

<a id="sym-1159297"></a>

## UBTTask_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 32 · function

```
void UBTTask_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 32–39

```
34 Вызывает Super::InitializeFromAsset(Asset)
35 Если (Asset.BlackboardAsset)
37   Вызывает BlueprintNodeHelpers::ResolveBlackboardSelectors(*this, *StaticClass(), *Asset.BlackboardAsset)
```

<a id="sym-1159298"></a>

## UBTTask_BlueprintBase::SetOwner

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 41 · function

```
void UBTTask_BlueprintBase::SetOwner(AActor * InActorOwner)
```

AST · строки 41–45

```
43 Записывает в ActorOwner значение InActorOwner
44 Записывает в AIOwner значение Cast<AAIController>(InActorOwner)
```

<a id="sym-1159299"></a>

## UBTTask_BlueprintBase::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 47 · function

```
EBTNodeResult::Type UBTTask_BlueprintBase::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 47–70

```
50 Записывает в CurrentCallResult значение (ReceiveExecuteImplementations != 0 || ReceiveTickImplementations != 0) ? EBTNodeResult::InProgress : EBTNodeResult::Failed
51 Записывает в bIsAborting значение false
53 Если (ReceiveExecuteImplementations != FBTNodeBPImplementationHelper::NoImplementation)
55   Записывает в bStoreFinishResult значение true
57   Если (AIOwner != nullptr && (ReceiveExecuteImplementations & FBTNodeBPImplementationHelper::AISpecific))
59     Вызывает ReceiveExecuteAI(AIOwner, AIOwner->GetPawn())
61   Иначе
61     Если (ReceiveExecuteImplementations & FBTNodeBPImplementationHelper::Generic)
63       Вызывает ReceiveExecute(ActorOwner)
66   Записывает в bStoreFinishResult значение false
69 Возвращает CurrentCallResult
```

<a id="sym-1159300"></a>

## UBTTask_BlueprintBase::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 72 · function

```
EBTNodeResult::Type UBTTask_BlueprintBase::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 72–98

```
76 Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
78 Записывает в CurrentCallResult значение ReceiveAbortImplementations != 0 ? EBTNodeResult::InProgress : EBTNodeResult::Aborted
79 Записывает в bIsAborting значение true
81 Если (ReceiveAbortImplementations != FBTNodeBPImplementationHelper::NoImplementation)
83   Записывает в bStoreFinishResult значение true
85   Если (AIOwner != nullptr && (ReceiveAbortImplementations & FBTNodeBPImplementationHelper::AISpecific))
87     Вызывает ReceiveAbortAI(AIOwner, AIOwner->GetPawn())
89   Иначе
89     Если (ReceiveAbortImplementations & FBTNodeBPImplementationHelper::Generic)
91       Вызывает ReceiveAbort(ActorOwner)
94   Записывает в bStoreFinishResult значение false
97 Возвращает CurrentCallResult
```

<a id="sym-1159301"></a>

## UBTTask_BlueprintBase::TickTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 100 · function

```
void UBTTask_BlueprintBase::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 100–117

```
102 Если (TickInterval.Tick(DeltaSeconds))
104   Записывает в DeltaSeconds значение TickInterval.GetElapsedTimeWithFallback(DeltaSeconds)
106   Если (AIOwner != nullptr && (ReceiveTickImplementations & FBTNodeBPImplementationHelper::AISpecific))
108     Вызывает ReceiveTickAI(AIOwner, AIOwner->GetPawn(), DeltaSeconds)
110   Иначе
110     Если (ReceiveTickImplementations & FBTNodeBPImplementationHelper::Generic)
112       Вызывает ReceiveTick(ActorOwner, DeltaSeconds)
115   Вызывает TickInterval.Reset()
```

<a id="sym-1159302"></a>

## UBTTask_BlueprintBase::OnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 119 · function

```
void UBTTask_BlueprintBase::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 119–129

```
121 Вызывает Super::OnTaskFinished(OwnerComp, NodeMemory, TaskResult)
123 Вызывает TickInterval.Set(0)
125 Если (TaskResult != EBTNodeResult::InProgress)
127   Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
```

<a id="sym-1159303"></a>

## UBTTask_BlueprintBase::FinishExecute

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 131 · function

```
void UBTTask_BlueprintBase::FinishExecute(bool bSuccess)
```

AST · строки 131–144

```
133 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
134 Объявляет — const EBTNodeResult::Type NodeResult(bSuccess ? EBTNodeResult::Succeeded : EBTNodeResult::Failed);
136 Если (bStoreFinishResult)
138   Записывает в CurrentCallResult значение NodeResult
140 Иначе
140   Если (OwnerComp && !bIsAborting)
142     Вызывает FinishLatentTask(*OwnerComp, NodeResult)
```

<a id="sym-1159304"></a>

## UBTTask_BlueprintBase::FinishAbort

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 146 · function

```
void UBTTask_BlueprintBase::FinishAbort()
```

AST · строки 146–159

```
148 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
150 Если (bStoreFinishResult)
152   Объявляет — constexpr EBTNodeResult::Type NodeResult(EBTNodeResult::Aborted);
153   Записывает в CurrentCallResult значение NodeResult
155 Иначе
155   Если (OwnerComp && bIsAborting)
157     Вызывает FinishLatentAbort(*OwnerComp)
```

<a id="sym-1159305"></a>

## UBTTask_BlueprintBase::IsTaskExecuting

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 161 · function

```
bool UBTTask_BlueprintBase::IsTaskExecuting() const
```

AST · строки 161–167

```
163 Объявляет — const UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
164 Объявляет — const EBTTaskStatus::Type TaskStatus = OwnerComp->GetTaskStatus(this);
166 Возвращает (TaskStatus == EBTTaskStatus::Active)
```

<a id="sym-1159306"></a>

## UBTTask_BlueprintBase::IsTaskAborting

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 169 · function

```
bool UBTTask_BlueprintBase::IsTaskAborting() const
```

AST · строки 169–173

```
172 Возвращает bIsAborting
```

<a id="sym-1159307"></a>

## UBTTask_BlueprintBase::SetFinishOnMessage

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 175 · function

```
void UBTTask_BlueprintBase::SetFinishOnMessage(FName MessageName)
```

AST · строки 175–182

```
177 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
178 Если (OwnerComp)
180   Вызывает OwnerComp->RegisterMessageObserver(this, MessageName)
```

<a id="sym-1159308"></a>

## UBTTask_BlueprintBase::SetFinishOnMessageWithId

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 184 · function

```
void UBTTask_BlueprintBase::SetFinishOnMessageWithId(FName MessageName,int32 RequestID)
```

AST · строки 184–191

```
186 Объявляет — UBehaviorTreeComponent* OwnerComp = Cast<UBehaviorTreeComponent>(GetOuter());
187 Если (OwnerComp)
189   Вызывает OwnerComp->RegisterMessageObserver(this, MessageName, RequestID)
```

<a id="sym-1159309"></a>

## UBTTask_BlueprintBase::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 193 · function

```
FString UBTTask_BlueprintBase::GetStaticDescription() const
```

AST с фрагментами · строки 193–214

```
195 Фрагмент с неоднозначным синтаксисом — FString ReturnDesc =
196 Ветка препроцессора — #if WITH_EDITORONLY_DATA
197   Операция — CustomDescription.Len() ? CustomDescription : #endif // WITH_EDITORONLY_DATA Super::GetStaticDescription()
201   Объявляет — UBTTask_BlueprintBase* CDO = static_cast<UBTTask_BlueprintBase*>(GetClass()->GetDefaultObject());
202   Если (bShowPropertyDetails && CDO)
204     Объявляет — const UClass* StopAtClass = UBTTask_BlueprintBase::StaticClass();
205     Объявляет — FString PropertyDesc = BlueprintNodeHelpers::CollectPropertyDescription(this, StopAtClass, CDO->PropertyData);
206     Если (PropertyDesc.Len())
208       Обновляет ReturnDesc операцией += с TEXT(":\n\n")
209       Обновляет ReturnDesc операцией += с PropertyDesc
213   Возвращает ReturnDesc
```

<a id="sym-1159310"></a>

## UBTTask_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 216 · function

```
void UBTTask_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 216–223

```
218 Объявляет — UBTTask_BlueprintBase* CDO = static_cast<UBTTask_BlueprintBase*>(GetClass()->GetDefaultObject());
219 Если (CDO && CDO->PropertyData.Num())
221   Вызывает BlueprintNodeHelpers::DescribeRuntimeValues(this, CDO->PropertyData, Values)
```

<a id="sym-1159311"></a>

## UBTTask_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 225 · function

```
void UBTTask_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

Передаёт управление BlueprintNodeHelpers::AbortLatentActions с аргументами OwnerComp, *this. Сам вызов записан как отдельная инструкция.

AST · строки 225–229

```
228 Вызывает BlueprintNodeHelpers::AbortLatentActions(OwnerComp, *this)
```

<a id="sym-1159312"></a>

## UBTTask_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_BlueprintBase.cpp, строка 233 · function

```
bool UBTTask_BlueprintBase::UsesBlueprint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–236

```
235 Возвращает true
```

<a id="sym-1159313"></a>

## UBTTask_FinishWithResult::UBTTask_FinishWithResult

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_FinishWithResult.cpp, строка 7 · function

```
UBTTask_FinishWithResult::UBTTask_FinishWithResult(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "FinishWithResult"
11 Записывает в Result значение EBTNodeResult::Succeeded
```

<a id="sym-1159314"></a>

## UBTTask_FinishWithResult::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_FinishWithResult.cpp, строка 14 · function

```
EBTNodeResult::Type UBTTask_FinishWithResult::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 14–17

```
16 Возвращает Result.GetValue<EBTNodeResult::Type>(OwnerComp)
```

<a id="sym-1159315"></a>

## UBTTask_FinishWithResult::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_FinishWithResult.cpp, строка 19 · function

```
FString UBTTask_FinishWithResult::GetStaticDescription() const
```

AST · строки 19–23

```
21 Возвращает FString::Printf(TEXT("%s %s"), *Super::GetStaticDescription() , *Result.ToString())
```

<a id="sym-1159316"></a>

## UBTTask_GameplayTaskBase::UBTTask_GameplayTaskBase

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 9 · function

```
UBTTask_GameplayTaskBase::UBTTask_GameplayTaskBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "GameplayTask Base"
12 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
13 Записывает в bWaitForGameplayTask значение true
```

<a id="sym-1159317"></a>

## UBTTask_GameplayTaskBase::StartGameplayTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 16 · function

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::StartGameplayTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,UAITask & Task)
```

AST · строки 16–34

```
18 Объявляет — FBTGameplayTaskMemory* MyMemory = CastInstanceNodeMemory<FBTGameplayTaskMemory>(NodeMemory);
19 Записывает в MyMemory->bObserverCanFinishTask значение false
20 Записывает в MyMemory->Task значение &Task
22 Ветка препроцессора — #if ENABLE_VISUAL_LOG
23   Объявляет — const UObject* TaskOwnerOb = Cast<const UObject>(Task.GetTaskOwner());
24   Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Log, TEXT("%s is ready to execute gameplay task: %s, finish %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this), *Task.GetName(), !bWaitForGameplayTask.GetValue(OwnerComp) ? TEXT("instantly") : ((TaskOwnerOb == this) ? TEXT("with gameplay task") : *FString::Printf(TEXT("UNKNOWN (gameplay task owner: %s)"), *GetNameSafe(TaskOwnerOb))) )
30 Вызывает Task.ReadyForActivation()
31 Записывает в MyMemory->bObserverCanFinishTask значение bWaitForGameplayTask.GetValue(OwnerComp)
33 Возвращает (Task.GetState() != EGameplayTaskState::Finished) ? EBTNodeResult::InProgress : DetermineGameplayTaskResult(Task)
```

<a id="sym-1159318"></a>

## UBTTask_GameplayTaskBase::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 36 · function

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 36–56

```
38 Объявляет — FBTGameplayTaskMemory* MyMemory = CastInstanceNodeMemory<FBTGameplayTaskMemory>(NodeMemory);
39 Записывает в MyMemory->bObserverCanFinishTask значение false
41 Объявляет — UAITask* TaskOb = MyMemory->Task.Get();
42 Если (TaskOb && !TaskOb->IsFinished())
44   Если (bWaitForGameplayTask.GetValue(OwnerComp))
46     Вызывает TaskOb->ExternalCancel()
48   Иначе
51     Вызывает TaskOb->MarkOwnerFinished()
55 Возвращает EBTNodeResult::Aborted
```

<a id="sym-1159319"></a>

## UBTTask_GameplayTaskBase::OnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 58 · function

```
void UBTTask_GameplayTaskBase::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 58–64

```
60 Объявляет — FBTGameplayTaskMemory* MyMemory = CastInstanceNodeMemory<FBTGameplayTaskMemory>(NodeMemory);
61 Вызывает MyMemory->Task.Reset()
63 Вызывает Super::OnTaskFinished(OwnerComp, NodeMemory, TaskResult)
```

<a id="sym-1159320"></a>

## UBTTask_GameplayTaskBase::DetermineGameplayTaskResult

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 66 · function

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::DetermineGameplayTaskResult(UAITask & Task) const
```

AST · строки 66–69

```
68 Возвращает EBTNodeResult::Succeeded
```

<a id="sym-1159321"></a>

## UBTTask_GameplayTaskBase::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 71 · function

```
void UBTTask_GameplayTaskBase::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 71–92

```
73 Объявляет — UAITask* AITask = Cast<UAITask>(&Task);
74 Если (AITask && AITask->GetAIController() && AITask->GetState() != EGameplayTaskState::Paused)
76   Объявляет — UBehaviorTreeComponent* BehaviorComp = GetBTComponentForTask(Task);
77   Если (BehaviorComp)
79     Объявляет — uint8* RawMemory = BehaviorComp->GetNodeMemory(this, BehaviorComp->FindInstanceContainingNode(this));
80     Объявляет — const FBTGameplayTaskMemory* MyMemory = CastInstanceNodeMemory<FBTGameplayTaskMemory>(RawMemory);
81     Если (ensureMsgf(MyMemory, TEXT("OnGameplayTaskDeactivated called after behavior tree instance was shutdown." " Make sure that AITask was cancelled ('ExternalCancel'), ended ('TaskOwnerEnded') or informed that owner is done ('MarkOwnerFinished')")))
84       Если (MyMemory->bObserverCanFinishTask && (AITask == MyMemory->Task))
86         Объявляет — const EBTNodeResult::Type FinishResult = DetermineGameplayTaskResult(*AITask);
87         Вызывает FinishLatentTask(*BehaviorComp, FinishResult)
```

<a id="sym-1159322"></a>

## UBTTask_GameplayTaskBase::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 94 · function

```
uint16 UBTTask_GameplayTaskBase::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTGameplayTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает sizeof(FBTGameplayTaskMemory)
```

<a id="sym-1159323"></a>

## UBTTask_GameplayTaskBase::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 99 · function

```
void UBTTask_GameplayTaskBase::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 99–102

```
101 Вызывает InitializeNodeMemory<FBTGameplayTaskMemory>(NodeMemory, InitType)
```

<a id="sym-1159324"></a>

## UBTTask_GameplayTaskBase::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_GameplayTaskBase.cpp, строка 104 · function

```
void UBTTask_GameplayTaskBase::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 104–107

```
106 Вызывает CleanupNodeMemory<FBTGameplayTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159325"></a>

## UBTTask_MakeNoise::UBTTask_MakeNoise

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MakeNoise.cpp, строка 9 · function

```
UBTTask_MakeNoise::UBTTask_MakeNoise(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer) , Loudnes(1.0f)
13 Записывает в NodeName значение "MakeNoise"
```

<a id="sym-1159326"></a>

## UBTTask_MakeNoise::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MakeNoise.cpp, строка 16 · function

```
EBTNodeResult::Type UBTTask_MakeNoise::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 16–28

```
18 Объявляет — const AController* MyController = Cast<AController>(OwnerComp.GetOwner());
19 Объявляет — APawn* MyPawn = MyController ? MyController->GetPawn().Get() : NULL;
21 Если (MyPawn)
23   Вызывает MyPawn->MakeNoise(Loudnes.GetValue(OwnerComp), MyPawn)
24   Возвращает EBTNodeResult::Succeeded
27 Возвращает EBTNodeResult::Failed
```

<a id="sym-1159327"></a>

## UBTTask_MakeNoise::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MakeNoise.cpp, строка 32 · function

```
FName UBTTask_MakeNoise::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.MakeNoise.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FName("BTEditor.Graph.BTNode.Task.MakeNoise.Icon")
```

<a id="sym-1159328"></a>

## UBTTask_MoveDirectlyToward::UBTTask_MoveDirectlyToward

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveDirectlyToward.cpp, строка 7 · function

```
UBTTask_MoveDirectlyToward::UBTTask_MoveDirectlyToward(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "MoveDirectlyToward"
10 Записывает в bUsePathfinding значение false
```

<a id="sym-1159329"></a>

## UBTTask_MoveDirectlyToward::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveDirectlyToward.cpp, строка 15 · function

```
FName UBTTask_MoveDirectlyToward::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.MoveDirectlyToward.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FName("BTEditor.Graph.BTNode.Task.MoveDirectlyToward.Icon")
```

<a id="sym-1159330"></a>

## UBTTask_MoveTo::UBTTask_MoveTo

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 17 · function

```
UBTTask_MoveTo::UBTTask_MoveTo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–37

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в NodeName значение "Move To"
20 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
22 Объявляет — const float AcceptanceRadius = GET_AI_CONFIG_VAR(AcceptanceRadius);
23 Записывает в AcceptableRadius значение AcceptanceRadius
24 Записывает в ObservedBlackboardValueTolerance значение AcceptanceRadius * 0.95f
25 Записывает в bReachTestIncludesGoalRadius значение bReachTestIncludesAgentRadius = GET_AI_CONFIG_VAR(bFinishMoveOnGoalOverlap)
26 Записывает в bAllowStrafe значение GET_AI_CONFIG_VAR(bAllowStrafing)
27 Записывает в bAllowPartialPath значение GET_AI_CONFIG_VAR(bAcceptPartialPaths)
28 Записывает в bTrackMovingGoal значение true
29 Записывает в bRequireNavigableEndLocation значение true
30 Записывает в bProjectGoalLocation значение true
31 Записывает в bUsePathfinding значение true
32 Записывает в bStartFromPreviousPath значение false
35 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_MoveTo, BlackboardKey), AActor::StaticClass())
36 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_MoveTo, BlackboardKey))
```

<a id="sym-1159331"></a>

## UBTTask_MoveTo::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 39 · function

```
EBTNodeResult::Type UBTTask_MoveTo::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 39–73

```
41 Объявляет — EBTNodeResult::Type NodeResult = EBTNodeResult::InProgress;
43 Объявляет — FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(NodeMemory);
44 Записывает в MyMemory->PreviousGoalLocation значение FAISystem::InvalidLocation
45 Записывает в MyMemory->MoveRequestID значение FAIRequestID::InvalidRequest
47 Объявляет — AAIController* MyController = OwnerComp.GetAIOwner();
48 Если (MyController == nullptr)
50   Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Error, TEXT("UBTTask_MoveTo::ExecuteTask failed since AIController is missing."))
51   Записывает в NodeResult значение EBTNodeResult::Failed
53 Иначе
55   Записывает в NodeResult значение PerformMoveTask(OwnerComp, NodeMemory)
58 Если (NodeResult == EBTNodeResult::InProgress && bObserveBlackboardValue)
60   Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
61   Если (ensure(BlackboardComp))
63     Если (MyMemory->BBObserverDelegateHandle.IsValid())
65       Вызывает UE_VLOG(MyController, LogBehaviorTree, Warning, TEXT("UBTTask_MoveTo::ExecuteTask \'%s\' Old BBObserverDelegateHandle is still valid! Removing old Observer."), *GetNodeName())
66       Вызывает BlackboardComp->UnregisterObserver(BlackboardKey.GetSelectedKeyID(), MyMemory->BBObserverDelegateHandle)
68     Записывает в MyMemory->BBObserverDelegateHandle значение BlackboardComp->RegisterObserver(BlackboardKey.GetSelectedKeyID(), this, FOnBlackboardChangeNotification::CreateUObject(this, &UBTTask_MoveTo::OnBlackboardValueChange))
72 Возвращает NodeResult
```

<a id="sym-1159332"></a>

## UBTTask_MoveTo::PerformMoveTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 75 · function

```
EBTNodeResult::Type UBTTask_MoveTo::PerformMoveTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 75–163

```
77 Объявляет — const UBlackboardComponent* MyBlackboard = OwnerComp.GetBlackboardComponent();
78 Объявляет — FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(NodeMemory);
79 Объявляет — AAIController* MyController = OwnerComp.GetAIOwner();
81 Объявляет — EBTNodeResult::Type NodeResult = EBTNodeResult::Failed;
82 Если (MyController && MyBlackboard)
84   Объявляет — TSubclassOf<UNavigationQueryFilter> OverrideFiler = FilterClass.GetValue(*MyBlackboard);
85   Объявляет — FAIMoveRequest MoveReq;
86   Вызывает MoveReq.SetNavigationFilter(*OverrideFiler ? OverrideFiler : MyController->GetDefaultNavigationFilterClass())
87   Вызывает MoveReq.SetAllowPartialPath(bAllowPartialPath.GetValue(*MyBlackboard))
88   Вызывает MoveReq.SetAcceptanceRadius(AcceptableRadius.GetValue(*MyBlackboard))
89   Вызывает MoveReq.SetCanStrafe(bAllowStrafe.GetValue(*MyBlackboard))
90   Вызывает MoveReq.SetReachTestIncludesAgentRadius(bReachTestIncludesAgentRadius.GetValue(*MyBlackboard))
91   Вызывает MoveReq.SetReachTestIncludesGoalRadius(bReachTestIncludesGoalRadius.GetValue(*MyBlackboard))
92   Вызывает MoveReq.SetRequireNavigableEndLocation(bRequireNavigableEndLocation.GetValue(*MyBlackboard))
93   Вызывает MoveReq.SetProjectGoalLocation(bProjectGoalLocation.GetValue(*MyBlackboard))
94   Вызывает MoveReq.SetUsePathfinding(bUsePathfinding)
95   Вызывает MoveReq.SetStartFromPreviousPath(bStartFromPreviousPath.GetValue(*MyBlackboard))
97   Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
99     Объявляет — UObject* KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Object>(BlackboardKey.GetSelectedKeyID());
100     Объявляет — AActor* TargetActor = Cast<AActor>(KeyValue);
101     Если (TargetActor)
103       Если (bTrackMovingGoal.GetValue(*MyBlackboard))
105         Вызывает MoveReq.SetGoalActor(TargetActor)
107       Иначе
109         Вызывает MoveReq.SetGoalLocation(TargetActor->GetActorLocation())
112     Иначе
114       Вызывает UE_VLOG(MyController, LogBehaviorTree, Warning, TEXT("UBTTask_MoveTo::ExecuteTask tried to go to actor while BB %s entry was empty"), *BlackboardKey.SelectedKeyName.ToString())
117   Иначе
117     Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
119       Объявляет — const FVector TargetLocation = MyBlackboard->GetValue<UBlackboardKeyType_Vector>(BlackboardKey.GetSelectedKeyID());
120       Вызывает MoveReq.SetGoalLocation(TargetLocation)
122       Записывает в MyMemory->PreviousGoalLocation значение TargetLocation
125   Если (MoveReq.IsValid())
127     Объявляет — UAITask_MoveTo* MoveTask = MyMemory->Task.Get();
128     Объявляет — const bool bReuseExistingTask = (MoveTask != nullptr);
130     Записывает в MoveTask значение PrepareMoveTask(OwnerComp, MoveTask, MoveReq)
131     Если (MoveTask)
133       Записывает в MyMemory->bObserverCanFinishTask значение false
135       Если (bReuseExistingTask)
137         Если (MoveTask->IsActive())
139           Вызывает UE_VLOG(MyController, LogBehaviorTree, Verbose, TEXT("\'%s\' reusing AITask %s"), *GetNodeName(), *MoveTask->GetName())
140           Вызывает MoveTask->ConditionalPerformMove()
142         Иначе
144           Вызывает UE_VLOG(MyController, LogBehaviorTree, Verbose, TEXT("\'%s\' reusing AITask %s, but task is not active - handing over move performing to task mechanics"), *GetNodeName(), *MoveTask->GetName())
147       Иначе
149         Записывает в MyMemory->Task значение MoveTask
150         Вызывает UE_VLOG(MyController, LogBehaviorTree, Verbose, TEXT("\'%s\' task implementing move with task %s"), *GetNodeName(), *MoveTask->GetName())
151         Вызывает MoveTask->ReadyForActivation()
154       Записывает в MyMemory->bObserverCanFinishTask значение true
155       Записывает в NodeResult значение (MoveTask->GetState() != EGameplayTaskState::Finished) ? EBTNodeResult::InProgress : MoveTask->WasMoveSuccessful() ? EBTNodeResult::Succeeded : EBTNodeResult::Failed
162 Возвращает NodeResult
```

<a id="sym-1159333"></a>

## UBTTask_MoveTo::PrepareMoveTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 165 · function

```
UAITask_MoveTo * UBTTask_MoveTo::PrepareMoveTask(UBehaviorTreeComponent & OwnerComp,UAITask_MoveTo * ExistingTask,FAIMoveRequest & MoveRequest)
```

AST · строки 165–174

```
167 Объявляет — UAITask_MoveTo* MoveTask = ExistingTask ? ExistingTask : NewBTAITask<UAITask_MoveTo>(OwnerComp);
168 Если (MoveTask)
170   Вызывает MoveTask->SetUp(MoveTask->GetAIController(), MoveRequest)
173 Возвращает MoveTask
```

<a id="sym-1159334"></a>

## UBTTask_MoveTo::OnBlackboardValueChange

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 176 · function

```
EBlackboardNotificationResult UBTTask_MoveTo::OnBlackboardValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

AST · строки 176–233

```
178 Объявляет — UBehaviorTreeComponent* BehaviorComp = Cast<UBehaviorTreeComponent>(Blackboard.GetBrainComponent());
179 Если (BehaviorComp == nullptr)
181   Возвращает EBlackboardNotificationResult::RemoveObserver
184 Объявляет — const AAIController* MyController = BehaviorComp->GetAIOwner();
185 Объявляет — uint8* RawMemory = BehaviorComp->GetNodeMemory(this, BehaviorComp->FindInstanceContainingNode(this));
186 Объявляет — FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(RawMemory);
188 Объявляет — const EBTTaskStatus::Type TaskStatus = BehaviorComp->GetTaskStatus(this);
189 Если (TaskStatus != EBTTaskStatus::Active)
191   Вызывает UE_VLOG(MyController, LogBehaviorTree, Error, TEXT("BT MoveTo \'%s\' task observing BB entry while no longer being active!"), *GetNodeName())
195   Вызывает MyMemory->BBObserverDelegateHandle.Reset()
197   Возвращает EBlackboardNotificationResult::RemoveObserver
201 Если (MyMemory != nullptr && BehaviorComp->GetAIOwner() != nullptr)
203   Вызывает check(BehaviorComp->GetAIOwner()->GetPathFollowingComponent())
205   Объявляет — bool bUpdateMove = true;
207   Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
209     Объявляет — const FVector TargetLocation = Blackboard.GetValue<UBlackboardKeyType_Vector>(BlackboardKey.GetSelectedKeyID());
211     Записывает в bUpdateMove значение (FVector::DistSquared(TargetLocation, MyMemory->PreviousGoalLocation) > FMath::Square(ObservedBlackboardValueTolerance.GetValue(Blackboard)))
214   Если (bUpdateMove)
217     Если (MyMemory->MoveRequestID.IsValid())
219       Вызывает UE_VLOG(MyController, LogBehaviorTree, Log, TEXT("Blackboard value for goal has changed, aborting current move request"))
220       Вызывает StopWaitingForMessages(*BehaviorComp)
221       Вызывает BehaviorComp->GetAIOwner()->GetPathFollowingComponent()->AbortMove(*this, FPathFollowingResultFlags::NewRequest, MyMemory->MoveRequestID, EPathFollowingVelocityMode::Keep)
224     Объявляет — const EBTNodeResult::Type NodeResult = PerformMoveTask(*BehaviorComp, RawMemory);
225     Если (NodeResult != EBTNodeResult::InProgress)
227       Вызывает FinishLatentTask(*BehaviorComp, NodeResult)
232 Возвращает EBlackboardNotificationResult::ContinueObserving
```

<a id="sym-1159335"></a>

## UBTTask_MoveTo::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 235 · function

```
EBTNodeResult::Type UBTTask_MoveTo::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 235–257

```
237 Объявляет — FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(NodeMemory);
238 Если (MyMemory->MoveRequestID.IsValid())
240   Объявляет — AAIController* MyController = OwnerComp.GetAIOwner();
241   Если (MyController && MyController->GetPathFollowingComponent())
243     Вызывает MyController->GetPathFollowingComponent()->AbortMove(*this, FPathFollowingResultFlags::OwnerFinished, MyMemory->MoveRequestID)
246 Иначе
248   Записывает в MyMemory->bObserverCanFinishTask значение false
249   Объявляет — UAITask_MoveTo* MoveTask = MyMemory->Task.Get();
250   Если (MoveTask)
252     Вызывает MoveTask->ExternalCancel()
256 Возвращает Super::AbortTask(OwnerComp, NodeMemory)
```

<a id="sym-1159336"></a>

## UBTTask_MoveTo::OnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 259 · function

```
void UBTTask_MoveTo::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 259–276

```
261 Объявляет — FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(NodeMemory);
262 Вызывает MyMemory->Task.Reset()
264 Если (bObserveBlackboardValue)
266   Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
267   Если (ensure(BlackboardComp) && MyMemory->BBObserverDelegateHandle.IsValid())
269     Вызывает BlackboardComp->UnregisterObserver(BlackboardKey.GetSelectedKeyID(), MyMemory->BBObserverDelegateHandle)
272   Вызывает MyMemory->BBObserverDelegateHandle.Reset()
275 Вызывает Super::OnTaskFinished(OwnerComp, NodeMemory, TaskResult)
```

<a id="sym-1159337"></a>

## UBTTask_MoveTo::OnMessage

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 278 · function

```
void UBTTask_MoveTo::OnMessage(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,FName Message,int32 SenderID,bool bSuccess)
```

AST · строки 278–283

```
281 Обновляет bSuccess операцией &= с (Message != UBrainComponent::AIMessage_RepathFailed)
282 Вызывает Super::OnMessage(OwnerComp, NodeMemory, Message, SenderID, bSuccess)
```

<a id="sym-1159338"></a>

## UBTTask_MoveTo::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 285 · function

```
void UBTTask_MoveTo::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 285–304

```
288 Объявляет — UAITask_MoveTo* MoveTask = Cast<UAITask_MoveTo>(&Task);
289 Если (MoveTask && MoveTask->GetAIController() && MoveTask->GetState() != EGameplayTaskState::Paused)
291   Объявляет — UBehaviorTreeComponent* BehaviorComp = GetBTComponentForTask(Task);
292   Если (BehaviorComp)
294     Объявляет — uint8* RawMemory = BehaviorComp->GetNodeMemory(this, BehaviorComp->FindInstanceContainingNode(this));
295     Объявляет — const FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(RawMemory);
297     Если (MyMemory && MyMemory->bObserverCanFinishTask && (MoveTask == MyMemory->Task))
299       Объявляет — const bool bSuccess = MoveTask->WasMoveSuccessful();
300       Вызывает FinishLatentTask(*BehaviorComp, bSuccess ? EBTNodeResult::Succeeded : EBTNodeResult::Failed)
```

<a id="sym-1159339"></a>

## UBTTask_MoveTo::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 306 · function

```
FString UBTTask_MoveTo::GetStaticDescription() const
```

AST · строки 306–316

```
308 Объявляет — FString KeyDesc("invalid");
309 Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass() || BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
312   Записывает в KeyDesc значение BlackboardKey.SelectedKeyName.ToString()
315 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *KeyDesc)
```

<a id="sym-1159340"></a>

## UBTTask_MoveTo::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 318 · function

```
void UBTTask_MoveTo::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 318–335

```
320 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
322 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
324 Если (BlackboardComp)
326   Объявляет — const FString KeyValue = BlackboardComp->DescribeKeyValue(BlackboardKey.GetSelectedKeyID(), EBlackboardDescription::OnlyValue);
328   Объявляет — const FBTMoveToTaskMemory* MyMemory = CastInstanceNodeMemory<FBTMoveToTaskMemory>(NodeMemory);
329   Объявляет — const bool bIsUsingTask = MyMemory->Task.IsValid();
331   Объявляет — const FString ModeDesc = bIsUsingTask ? TEXT("(task)") : TEXT("");
333   Вызывает Values.Add(FString::Printf(TEXT("move target: %s%s"), *KeyValue, *ModeDesc))
```

<a id="sym-1159341"></a>

## UBTTask_MoveTo::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 337 · function

```
uint16 UBTTask_MoveTo::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTMoveToTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает sizeof(FBTMoveToTaskMemory)
```

<a id="sym-1159342"></a>

## UBTTask_MoveTo::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 342 · function

```
void UBTTask_MoveTo::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 342–345

```
344 Вызывает InitializeNodeMemory<FBTMoveToTaskMemory>(NodeMemory, InitType)
```

<a id="sym-1159343"></a>

## UBTTask_MoveTo::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 347 · function

```
void UBTTask_MoveTo::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 347–350

```
349 Вызывает CleanupNodeMemory<FBTMoveToTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159344"></a>

## UBTTask_MoveTo::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_MoveTo.cpp, строка 355 · function

```
FName UBTTask_MoveTo::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.MoveTo.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает FName("BTEditor.Graph.BTNode.Task.MoveTo.Icon")
```

<a id="sym-1159345"></a>

## UBTTask_PlayAnimation::UBTTask_PlayAnimation

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 14 · function

```
UBTTask_PlayAnimation::UBTTask_PlayAnimation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–26

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в NodeName значение "Play Animation"
19 Записывает в bCreateNodeInstance значение true
21 Записывает в bLooping значение false
22 Записывает в bNonBlocking значение false
24 Записывает в TimerDelegate значение FTimerDelegate::CreateUObject(this, &UBTTask_PlayAnimation::OnAnimationTimerDone)
25 Записывает в PreviousAnimationMode значение EAnimationMode::AnimationBlueprint
```

<a id="sym-1159346"></a>

## UBTTask_PlayAnimation::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 28 · function

```
EBTNodeResult::Type UBTTask_PlayAnimation::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 28–77

```
30 Объявляет — AAIController* const MyController = OwnerComp.GetAIOwner();
31 Объявляет — EBTNodeResult::Type Result = EBTNodeResult::Failed;
34 Вызывает TimerHandle.Invalidate()
35 Записывает в MyOwnerComp значение &OwnerComp
37 Объявляет — UAnimationAsset* AnimToPlay = AnimationToPlay.GetValue<UAnimationAsset>(OwnerComp);
38 Если (AnimToPlay && MyController && MyController->GetPawn())
40   Объявляет — USkeletalMeshComponent* SkelMesh = nullptr;
41   Объявляет — ACharacter* const MyCharacter = Cast<ACharacter>(MyController->GetPawn());
42   Если (MyCharacter)
44     Записывает в SkelMesh значение MyCharacter->GetMesh()
46   Иначе
48     Записывает в SkelMesh значение MyController->GetPawn()->FindComponentByClass<USkeletalMeshComponent>()
51   Если (SkelMesh != nullptr)
53     Записывает в PreviousAnimationMode значение SkelMesh->GetAnimationMode()
54     Записывает в CachedSkelMesh значение SkelMesh
56     Вызывает SkelMesh->PlayAnimation(AnimToPlay, bLooping.GetValue(OwnerComp))
57     Объявляет — const float FinishDelay = AnimToPlay->GetPlayLength();
59     Если (bNonBlocking.GetValue(OwnerComp) == false && FinishDelay > 0)
61       Если (bLooping.GetValue(OwnerComp) == false)
63         Вызывает MyController->GetWorld()->GetTimerManager().SetTimer(TimerHandle, TimerDelegate, FinishDelay, /*bLoop=*/false)
65       Записывает в Result значение EBTNodeResult::InProgress
67     Иначе
69       Вызывает UE_CVLOG(bNonBlocking.GetValue(OwnerComp) == false, MyController, LogBehaviorTree, Log, TEXT("%s> Instant success due to having a valid AnimationToPlay and Character with SkelMesh, but 0-length animation"), *GetNodeName())
71       Записывает в Result значение EBTNodeResult::Succeeded
76 Возвращает Result
```

<a id="sym-1159347"></a>

## UBTTask_PlayAnimation::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 79 · function

```
EBTNodeResult::Type UBTTask_PlayAnimation::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 79–93

```
81 Объявляет — AAIController* const MyController = OwnerComp.GetAIOwner();
83 Если (AnimationToPlay.GetValue<UAnimationAsset>(OwnerComp) && MyController && TimerHandle.IsValid())
85   Вызывает MyController->GetWorld()->GetTimerManager().ClearTimer(TimerHandle)
88 Вызывает TimerHandle.Invalidate()
90 Вызывает CleanUp(OwnerComp)
92 Возвращает EBTNodeResult::Aborted
```

<a id="sym-1159348"></a>

## UBTTask_PlayAnimation::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 95 · function

```
FString UBTTask_PlayAnimation::GetStaticDescription() const
```

AST · строки 95–100

```
97 Возвращает FString::Printf(TEXT("%s: Anim:'%s' Looping:%s Blocking:%s"), *Super::GetStaticDescription(), *AnimationToPlay.ToString() , *bLooping.ToString() , *bNonBlocking.ToString())
```

<a id="sym-1159349"></a>

## UBTTask_PlayAnimation::OnAnimationTimerDone

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 102 · function

```
void UBTTask_PlayAnimation::OnAnimationTimerDone()
```

AST · строки 102–109

```
104 Если (MyOwnerComp)
106   Вызывает CleanUp(*MyOwnerComp)
107   Вызывает FinishLatentTask(*MyOwnerComp, EBTNodeResult::Succeeded)
```

<a id="sym-1159350"></a>

## UBTTask_PlayAnimation::CleanUp

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 111 · function

```
void UBTTask_PlayAnimation::CleanUp(UBehaviorTreeComponent & OwnerComp)
```

AST · строки 111–117

```
113 Если (CachedSkelMesh != nullptr && PreviousAnimationMode == EAnimationMode::AnimationBlueprint)
115   Вызывает CachedSkelMesh->SetAnimationMode(EAnimationMode::AnimationBlueprint)
```

<a id="sym-1159351"></a>

## UBTTask_PlayAnimation::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlayAnimation.cpp, строка 121 · function

```
FName UBTTask_PlayAnimation::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.PlaySound.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FName("BTEditor.Graph.BTNode.Task.PlaySound.Icon")
```

<a id="sym-1159352"></a>

## UBTTask_PlaySound::UBTTask_PlaySound

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlaySound.cpp, строка 10 · function

```
UBTTask_PlaySound::UBTTask_PlaySound(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в NodeName значение "PlaySound"
```

<a id="sym-1159353"></a>

## UBTTask_PlaySound::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlaySound.cpp, строка 15 · function

```
EBTNodeResult::Type UBTTask_PlaySound::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–29

```
17 Объявляет — const AAIController* MyController = OwnerComp.GetAIOwner();
19 Объявляет — UAudioComponent* AC = NULL;
20 Объявляет — USoundCue* Sound = SoundToPlay.GetValue<USoundCue>(OwnerComp);
21 Если (Sound && MyController)
23   Если (const APawn* MyPawn = MyController->GetPawn())
25     Записывает в AC значение UGameplayStatics::SpawnSoundAttached(Sound, MyPawn->GetRootComponent())
28 Возвращает AC ? EBTNodeResult::Succeeded : EBTNodeResult::Failed
```

<a id="sym-1159354"></a>

## UBTTask_PlaySound::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlaySound.cpp, строка 31 · function

```
FString UBTTask_PlaySound::GetStaticDescription() const
```

AST · строки 31–34

```
33 Возвращает FString::Printf(TEXT("%s: '%s'"), *Super::GetStaticDescription(), *SoundToPlay.ToString())
```

<a id="sym-1159355"></a>

## UBTTask_PlaySound::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_PlaySound.cpp, строка 38 · function

```
FName UBTTask_PlaySound::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.PlaySound.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FName("BTEditor.Graph.BTNode.Task.PlaySound.Icon")
```

<a id="sym-1159356"></a>

## UBTTask_RotateToFaceBBEntry::UBTTask_RotateToFaceBBEntry

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 13 · function

```
UBTTask_RotateToFaceBBEntry::UBTTask_RotateToFaceBBEntry(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–24

```
14 Инициализирует — : Super(ObjectInitializer) , Precision(10.f)
17 Записывает в NodeName значение "Rotate to face BB entry"
18 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
21 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_RotateToFaceBBEntry, BlackboardKey), AActor::StaticClass())
22 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_RotateToFaceBBEntry, BlackboardKey))
23 Вызывает BlackboardKey.AddRotatorFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_RotateToFaceBBEntry, BlackboardKey))
```

<a id="sym-1159357"></a>

## __anon93e966550111::CalculateAngleDifferenceDot

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 28 · function

```
FVector::FReal __anon93e966550111::CalculateAngleDifferenceDot(const FVector & VectorA,const FVector & VectorB)
```

Границы Ctags · строки 28–33

```
30 Возвращает (VectorA.IsNearlyZero() || VectorB.IsNearlyZero()) ? 1.f : VectorA.CosineAngle2D(VectorB)
```

<a id="sym-1159358"></a>

## UBTTask_RotateToFaceBBEntry::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 36 · function

```
EBTNodeResult::Type UBTTask_RotateToFaceBBEntry::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 36–124

```
38 Объявляет — AAIController* AIController = OwnerComp.GetAIOwner();
40 Если (AIController == NULL || AIController->GetPawn() == NULL)
42   Возвращает EBTNodeResult::Failed
45 Объявляет — FBTFocusMemory* MyMemory = (FBTFocusMemory*)NodeMemory;
46 Вызывает check(MyMemory)
47 Вызывает MyMemory->Reset()
48 Объявляет — const float PrecisionDot = GetPrecisionDot(OwnerComp);
49 Объявляет — EBTNodeResult::Type Result = EBTNodeResult::Failed;
51 Объявляет — APawn* Pawn = AIController->GetPawn();
52 Объявляет — const FVector PawnLocation = Pawn->GetActorLocation();
53 Объявляет — const UBlackboardComponent* MyBlackboard = OwnerComp.GetBlackboardComponent();
55 Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
57   Объявляет — UObject* KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Object>(BlackboardKey.GetSelectedKeyID());
58   Объявляет — AActor* ActorValue = Cast<AActor>(KeyValue);
60   Если (ActorValue != NULL)
62     Объявляет — const FVector::FReal AngleDifference = CalculateAngleDifferenceDot(Pawn->GetActorForwardVector() , (ActorValue->GetActorLocation() - PawnLocation));
65     Если (AngleDifference >= PrecisionDot)
67       Записывает в Result значение EBTNodeResult::Succeeded
69     Иначе
71       Вызывает AIController->SetFocus(ActorValue, EAIFocusPriority::Gameplay)
72       Записывает в MyMemory->FocusActorSet значение ActorValue
73       Записывает в MyMemory->bActorSet значение true
74       Записывает в Result значение EBTNodeResult::InProgress
78 Иначе
78   Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
80     Объявляет — const FVector KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Vector>(BlackboardKey.GetSelectedKeyID());
82     Если (FAISystem::IsValidLocation(KeyValue))
84       Объявляет — const FVector::FReal AngleDifference = CalculateAngleDifferenceDot(Pawn->GetActorForwardVector() , (KeyValue - PawnLocation));
87       Если (AngleDifference >= PrecisionDot)
89         Записывает в Result значение EBTNodeResult::Succeeded
91       Иначе
93         Вызывает AIController->SetFocalPoint(KeyValue, EAIFocusPriority::Gameplay)
94         Записывает в MyMemory->FocusLocationSet значение KeyValue
95         Записывает в Result значение EBTNodeResult::InProgress
99   Иначе
99     Если (BlackboardKey.SelectedKeyType == UBlackboardKeyType_Rotator::StaticClass())
101       Объявляет — const FRotator KeyValue = MyBlackboard->GetValue<UBlackboardKeyType_Rotator>(BlackboardKey.GetSelectedKeyID());
103       Если (FAISystem::IsValidRotation(KeyValue))
105         Объявляет — const FVector DirectionVector = KeyValue.Vector();
106         Объявляет — const FVector::FReal AngleDifference = CalculateAngleDifferenceDot(Pawn->GetActorForwardVector(), DirectionVector);
108         Если (AngleDifference >= PrecisionDot)
110           Записывает в Result значение EBTNodeResult::Succeeded
112         Иначе
114           Объявляет — const FVector FocalPoint = PawnLocation + DirectionVector * 10000.0f;
116           Вызывает AIController->SetFocalPoint(FocalPoint, EAIFocusPriority::Gameplay)
117           Записывает в MyMemory->FocusLocationSet значение FocalPoint
118           Записывает в Result значение EBTNodeResult::InProgress
123 Возвращает Result
```

<a id="sym-1159359"></a>

## UBTTask_RotateToFaceBBEntry::TickTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 126 · function

```
void UBTTask_RotateToFaceBBEntry::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 126–153

```
128 Объявляет — AAIController* AIController = OwnerComp.GetAIOwner();
130 Если (AIController == NULL || AIController->GetPawn() == NULL)
132   Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Failed)
134 Иначе
136   Объявляет — const FVector PawnDirection = AIController->GetPawn()->GetActorForwardVector();
137   Объявляет — const FVector FocalPoint = AIController->GetFocalPointForPriority(EAIFocusPriority::Gameplay);
139   Если (FocalPoint != FAISystem::InvalidLocation)
141     Если (CalculateAngleDifferenceDot(PawnDirection, FocalPoint - AIController->GetPawn()->GetActorLocation()) >= GetPrecisionDot(OwnerComp))
143       Вызывает CleanUp(*AIController, NodeMemory)
144       Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Succeeded)
147   Иначе
149     Вызывает CleanUp(*AIController, NodeMemory)
150     Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Failed)
```

<a id="sym-1159360"></a>

## UBTTask_RotateToFaceBBEntry::GetPrecisionDot

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 155 · function

```
float UBTTask_RotateToFaceBBEntry::GetPrecisionDot(const UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 155–158

```
157 Возвращает FMath::Cos(FMath::DegreesToRadians(Precision.GetValue(OwnerComp)))
157 Операция — ;
```

<a id="sym-1159361"></a>

## UBTTask_RotateToFaceBBEntry::CleanUp

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 160 · function

```
void UBTTask_RotateToFaceBBEntry::CleanUp(AAIController & AIController,uint8 * NodeMemory)
```

AST · строки 160–179

```
162 Объявляет — FBTFocusMemory* MyMemory = (FBTFocusMemory*)NodeMemory;
163 Вызывает check(MyMemory)
165 Объявляет — bool bClearFocus = false;
166 Если (MyMemory->bActorSet)
168   Записывает в bClearFocus значение (MyMemory->FocusActorSet == AIController.GetFocusActorForPriority(EAIFocusPriority::Gameplay))
170 Иначе
172   Записывает в bClearFocus значение (MyMemory->FocusLocationSet == AIController.GetFocalPointForPriority(EAIFocusPriority::Gameplay))
175 Если (bClearFocus)
177   Вызывает AIController.ClearFocus(EAIFocusPriority::Gameplay)
```

<a id="sym-1159362"></a>

## UBTTask_RotateToFaceBBEntry::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 181 · function

```
EBTNodeResult::Type UBTTask_RotateToFaceBBEntry::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 181–191

```
183 Объявляет — AAIController* AIController = OwnerComp.GetAIOwner();
185 Если (AIController != NULL)
187   Вызывает CleanUp(*AIController, NodeMemory)
190 Возвращает EBTNodeResult::Aborted
```

<a id="sym-1159363"></a>

## UBTTask_RotateToFaceBBEntry::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 193 · function

```
void UBTTask_RotateToFaceBBEntry::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 193–219

```
195 Объявляет — FString KeyDesc = BlackboardKey.SelectedKeyName.ToString();
196 Вызывает Values.Add(FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *KeyDesc))
198 Объявляет — AAIController* AIController = OwnerComp.GetAIOwner();
200 Если (AIController != NULL && AIController->GetPawn() != NULL)
202   Объявляет — const FVector PawnDirection = AIController->GetPawn()->GetActorForwardVector();
203   Объявляет — const FVector FocalPoint = AIController->GetFocalPointForPriority(EAIFocusPriority::Gameplay);
205   Если (FocalPoint != FAISystem::InvalidLocation)
207     Объявляет — const FVector::FReal CurrentAngleRadians = CalculateAngleDifferenceDot(PawnDirection, (FocalPoint - AIController->GetPawn()->GetActorLocation()));
208     Вызывает Values.Add(FString::Printf(TEXT("Current angle: %.2f"), FMath::RadiansToDegrees(FMath::Acos(CurrentAngleRadians))))
210   Иначе
212     Вызывает Values.Add(TEXT("FocalPoint is an Invalid Location"))
215 Иначе
217   Вызывает Values.Add(TEXT("Controller or Pawn is NULL"))
```

<a id="sym-1159364"></a>

## UBTTask_RotateToFaceBBEntry::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 221 · function

```
FString UBTTask_RotateToFaceBBEntry::GetStaticDescription() const
```

AST · строки 221–225

```
223 Объявляет — FString KeyDesc = BlackboardKey.SelectedKeyName.ToString();
224 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *KeyDesc)
```

<a id="sym-1159365"></a>

## UBTTask_RotateToFaceBBEntry::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 227 · function

```
void UBTTask_RotateToFaceBBEntry::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 227–230

```
229 Вызывает InitializeNodeMemory<FBTFocusMemory>(NodeMemory, InitType)
```

<a id="sym-1159366"></a>

## UBTTask_RotateToFaceBBEntry::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.cpp, строка 232 · function

```
void UBTTask_RotateToFaceBBEntry::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 232–235

```
234 Вызывает CleanupNodeMemory<FBTFocusMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159367"></a>

## UBTTask_RunBehavior::UBTTask_RunBehavior

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 10 · function

```
UBTTask_RunBehavior::UBTTask_RunBehavior(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в NodeName значение "Run Behavior"
```

<a id="sym-1159368"></a>

## UBTTask_RunBehavior::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 15 · function

```
EBTNodeResult::Type UBTTask_RunBehavior::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–30

```
17 Вызывает UE_CVLOG(BehaviorAsset == nullptr, OwnerComp.GetAIOwner(), LogBehaviorTree, Error, TEXT("\'%s\' is missing BehaviorAsset!"), *GetNodeName())
19 Объявляет — const bool bPushed = BehaviorAsset != nullptr && OwnerComp.PushInstance(*BehaviorAsset);
20 Если (bPushed && OwnerComp.InstanceStack.Num() > 0)
22   Объявляет — FBehaviorTreeInstance& MyInstance = OwnerComp.InstanceStack[OwnerComp.InstanceStack.Num() - 1];
23   Вызывает MyInstance.DeactivationNotify.BindUObject(this, &UBTTask_RunBehavior::OnSubtreeDeactivated)
26   Возвращает EBTNodeResult::InProgress
29 Возвращает EBTNodeResult::Failed
```

<a id="sym-1159369"></a>

## UBTTask_RunBehavior::OnSubtreeDeactivated

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 32 · function

```
void UBTTask_RunBehavior::OnSubtreeDeactivated(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type NodeResult)
```

AST · строки 32–41

```
34 Объявляет — const int32 MyInstanceIdx = OwnerComp.FindInstanceContainingNode(this);
35 Объявляет — uint8* NodeMemory = OwnerComp.GetNodeMemory(this, MyInstanceIdx);
37 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("OnSubtreeDeactivated: %s (result: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(this), *UBehaviorTreeTypes::DescribeNodeResult(NodeResult))
40 Вызывает OnTaskFinished(OwnerComp, NodeMemory, NodeResult)
```

<a id="sym-1159370"></a>

## UBTTask_RunBehavior::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 43 · function

```
FString UBTTask_RunBehavior::GetStaticDescription() const
```

AST · строки 43–55

```
45 Объявляет — bool bIsBBCompatible = false;
46 Если (const UBlackboardData* BlackboardData = GetBlackboardAsset())
48   Если (const UBlackboardData* OtherBlackboardData = BehaviorAsset ? BehaviorAsset->GetBlackboardAsset() : nullptr )
50     Записывает в bIsBBCompatible значение BlackboardData == OtherBlackboardData || BlackboardData->IsChildOf(*OtherBlackboardData)
54 Возвращает FString::Printf(TEXT("%s: %s%s"), *Super::GetStaticDescription(), *GetNameSafe(BehaviorAsset), bIsBBCompatible ? TEXT("") : TEXT(" (Blackboard not compatible)"))
```

<a id="sym-1159371"></a>

## UBTTask_RunBehavior::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 59 · function

```
FName UBTTask_RunBehavior::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.RunBehavior.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FName("BTEditor.Graph.BTNode.Task.RunBehavior.Icon")
```

<a id="sym-1159372"></a>

## UBTTask_RunBehavior::GetAssociatedAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehavior.cpp, строка 64 · function

```
const UObject * UBTTask_RunBehavior::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

AST · строки 64–67

```
66 Возвращает BehaviorAsset
```

<a id="sym-1159373"></a>

## UBTTask_RunBehaviorDynamic::UBTTask_RunBehaviorDynamic

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 11 · function

```
UBTTask_RunBehaviorDynamic::UBTTask_RunBehaviorDynamic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение "Run Behavior Dynamic"
14 Записывает в bCreateNodeInstance значение true
```

<a id="sym-1159374"></a>

## UBTTask_RunBehaviorDynamic::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 17 · function

```
EBTNodeResult::Type UBTTask_RunBehaviorDynamic::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 17–36

```
19 Вызывает UE_CLOGF(BehaviorAsset == nullptr, LogBehaviorTree, Warning, "BTTask_RunBehaviorDynamic node (\"%ls\") executed with no BehaviorAsset" , *GetNodeName())
21 Вызывает UE_CLOGF(BehaviorAsset != nullptr && BehaviorAsset->RootDecorators.Num() > 0, LogBehaviorTree , Error, "BTTask_RunBehaviorDynamic node (\"%ls\") executed with a BehaviorAsset (\"%ls\") containing root level decorators. These decorators will be ignored by design." , *GetNodeName(), *BehaviorAsset->GetName())
25 Объявляет — const bool bPushed = BehaviorAsset != nullptr && OwnerComp.PushInstance(*BehaviorAsset);
26 Если (bPushed && OwnerComp.InstanceStack.Num() > 0)
28   Объявляет — FBehaviorTreeInstance& MyInstance = OwnerComp.InstanceStack[OwnerComp.InstanceStack.Num() - 1];
29   Вызывает MyInstance.DeactivationNotify.BindUObject(this, &UBTTask_RunBehaviorDynamic::OnSubtreeDeactivated)
32   Возвращает EBTNodeResult::InProgress
35 Возвращает EBTNodeResult::Failed
```

<a id="sym-1159375"></a>

## UBTTask_RunBehaviorDynamic::OnInstanceCreated

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 38 · function

```
void UBTTask_RunBehaviorDynamic::OnInstanceCreated(UBehaviorTreeComponent & OwnerComp)
```

AST · строки 38–42

```
40 Вызывает Super::OnInstanceCreated(OwnerComp)
41 Записывает в BehaviorAsset значение DefaultBehaviorAsset
```

<a id="sym-1159376"></a>

## UBTTask_RunBehaviorDynamic::OnSubtreeDeactivated

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 44 · function

```
void UBTTask_RunBehaviorDynamic::OnSubtreeDeactivated(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type NodeResult)
```

AST · строки 44–53

```
46 Объявляет — const int32 MyInstanceIdx = OwnerComp.FindInstanceContainingNode(this);
47 Объявляет — uint8* NodeMemory = OwnerComp.GetNodeMemory(this, MyInstanceIdx);
49 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("OnSubtreeDeactivated: %s (result: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(this), *UBehaviorTreeTypes::DescribeNodeResult(NodeResult))
52 Вызывает OnTaskFinished(OwnerComp, NodeMemory, NodeResult)
```

<a id="sym-1159377"></a>

## UBTTask_RunBehaviorDynamic::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 55 · function

```
FString UBTTask_RunBehaviorDynamic::GetStaticDescription() const
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *InjectionTag.ToString())
```

<a id="sym-1159378"></a>

## UBTTask_RunBehaviorDynamic::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 60 · function

```
void UBTTask_RunBehaviorDynamic::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 60–68

```
62 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
63 Вызывает Values.Add(FString::Printf(TEXT("subtree: %s"), *GetNameSafe(BehaviorAsset)))
64 Если (BehaviorAsset)
66   Вызывает Values.Add(FString::Printf(TEXT("subtree path: %s"), *BehaviorAsset->GetPathName()))
```

<a id="sym-1159379"></a>

## UBTTask_RunBehaviorDynamic::SetBehaviorAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 70 · function

```
bool UBTTask_RunBehaviorDynamic::SetBehaviorAsset(UBehaviorTree * NewBehaviorAsset)
```

AST · строки 70–78

```
72 Если (BehaviorAsset != NewBehaviorAsset)
74   Записывает в BehaviorAsset значение NewBehaviorAsset
75   Возвращает true
77 Возвращает false
```

<a id="sym-1159380"></a>

## UBTTask_RunBehaviorDynamic::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 81 · function

```
FName UBTTask_RunBehaviorDynamic::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.RunBehavior.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FName("BTEditor.Graph.BTNode.Task.RunBehavior.Icon")
```

<a id="sym-1159381"></a>

## UBTTask_RunBehaviorDynamic::GetAssociatedAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 86 · function

```
const UObject * UBTTask_RunBehaviorDynamic::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

AST · строки 86–100

```
88 Если (DebugContext.IsSet())
90   Объявляет — static const FRegexPattern RegexPatern(FString("[\\n\\r].*subtree path:\\s*([^\\n\\r]*)"));
91   Объявляет — FRegexMatcher Matcher(RegexPatern, DebugContext->RuntimeDescription);
92   Если (Matcher.FindNext())
95     Объявляет — const FString SubtreePath = Matcher.GetCaptureGroup(1);
96     Возвращает FindObject<UBehaviorTree>(nullptr, *SubtreePath)
99 Возвращает GetDefaultBehaviorAsset()
```

<a id="sym-1159382"></a>

## UBTTask_RunBehaviorDynamic::GetBehaviorAssetFromRuntimeValue

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.cpp, строка 102 · function

```
UBehaviorTree * UBTTask_RunBehaviorDynamic::GetBehaviorAssetFromRuntimeValue(const FString & RuntimeValue) const
```

AST · строки 102–113

```
104 Объявляет — static const FRegexPattern RegexPatern(FString("[\\n\\r].*subtree path:\\s*([^\\n\\r]*)"));
105 Объявляет — FRegexMatcher Matcher(RegexPatern, RuntimeValue);
106 Если (Matcher.FindNext())
109   Объявляет — const FString SubtreePath = Matcher.GetCaptureGroup(1);
110   Возвращает FindObject<UBehaviorTree>(nullptr, *SubtreePath)
112 Возвращает nullptr
```

<a id="sym-1159383"></a>

## UBTTask_RunEQSQuery::UBTTask_RunEQSQuery

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 17 · function

```
UBTTask_RunEQSQuery::UBTTask_RunEQSQuery(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–32

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в NodeName значение "Run EQS Query"
24 Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
26   Вызывает CollectKeyFilters()
29 Записывает в QueryFinishedDelegate значение FQueryFinishedSignature::CreateUObject(this, &UBTTask_RunEQSQuery::OnQueryFinished)
31 Записывает в bUpdateBBOnFail значение GET_AI_CONFIG_VAR(bClearBBEntryOnBTEQSFail)
```

<a id="sym-1159384"></a>

## UBTTask_RunEQSQuery::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 34 · function

```
void UBTTask_RunEQSQuery::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 34–39

```
36 Вызывает Super::InitializeFromAsset(Asset)
38 Вызывает EQSRequest.InitForOwnerAndBlackboard(*this, GetBlackboardAsset())
```

<a id="sym-1159385"></a>

## UBTTask_RunEQSQuery::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 41 · function

```
EBTNodeResult::Type UBTTask_RunEQSQuery::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 41–66

```
43 Объявляет — AActor* QueryOwner = OwnerComp.GetOwner();
44 Объявляет — AController* ControllerOwner = Cast<AController>(QueryOwner);
45 Если (ControllerOwner)
47   Записывает в QueryOwner значение ControllerOwner->GetPawn()
50 Если (QueryOwner && EQSRequest.IsValid())
52   Объявляет — const UBlackboardComponent* BlackboardComponent = OwnerComp.GetBlackboardComponent();
53   Объявляет — FBTEnvQueryTaskMemory* MyMemory = CastInstanceNodeMemory<FBTEnvQueryTaskMemory>(NodeMemory);
55   Записывает в MyMemory->RequestID значение EQSRequest.Execute(*QueryOwner, BlackboardComponent, QueryFinishedDelegate)
57   Объявляет — const bool bValid = (MyMemory->RequestID >= 0);
58   Если (bValid)
60     Вызывает WaitForMessage(OwnerComp, UBrainComponent::AIMessage_QueryFinished, MyMemory->RequestID)
61     Возвращает EBTNodeResult::InProgress
65 Возвращает EBTNodeResult::Failed
```

<a id="sym-1159386"></a>

## UBTTask_RunEQSQuery::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 68 · function

```
EBTNodeResult::Type UBTTask_RunEQSQuery::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 68–80

```
70 Объявляет — UWorld* MyWorld = OwnerComp.GetWorld();
71 Объявляет — UEnvQueryManager* QueryManager = UEnvQueryManager::GetCurrent(MyWorld);
73 Если (QueryManager)
75   Объявляет — FBTEnvQueryTaskMemory* MyMemory = (FBTEnvQueryTaskMemory*)NodeMemory;
76   Вызывает QueryManager->AbortQuery(MyMemory->RequestID)
79 Возвращает EBTNodeResult::Aborted
```

<a id="sym-1159387"></a>

## UBTTask_RunEQSQuery::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 82 · function

```
FString UBTTask_RunEQSQuery::GetStaticDescription() const
```

AST · строки 82–86

```
84 Возвращает EQSRequest.bUseBBKeyForQueryTemplate ? FString::Printf(TEXT("%s: EQS query indicated by %s blackboard key\nResult Blackboard key: %s"), *Super::GetStaticDescription(), *EQSRequest.EQSQueryBlackboardKey.SelectedKeyName.ToString(), *BlackboardKey.SelectedKeyName.ToString()) : FString::Printf(TEXT("%s: %s\nResult Blackboard key: %s"), *Super::GetStaticDescription(), *GetNameSafe(EQSRequest.QueryTemplate), *BlackboardKey.SelectedKeyName.ToString())
```

<a id="sym-1159388"></a>

## UBTTask_RunEQSQuery::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 88 · function

```
void UBTTask_RunEQSQuery::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 88–97

```
90 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
92 Если (Verbosity == EBTDescriptionVerbosity::Detailed)
94   Объявляет — FBTEnvQueryTaskMemory* MyMemory = (FBTEnvQueryTaskMemory*)NodeMemory;
95   Вызывает Values.Add(FString::Printf(TEXT("request: %d"), MyMemory->RequestID))
```

<a id="sym-1159389"></a>

## UBTTask_RunEQSQuery::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 99 · function

```
uint16 UBTTask_RunEQSQuery::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTEnvQueryTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает sizeof(FBTEnvQueryTaskMemory)
```

<a id="sym-1159390"></a>

## UBTTask_RunEQSQuery::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 104 · function

```
void UBTTask_RunEQSQuery::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 104–107

```
106 Вызывает InitializeNodeMemory<FBTEnvQueryTaskMemory>(NodeMemory, InitType)
```

<a id="sym-1159391"></a>

## UBTTask_RunEQSQuery::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 109 · function

```
void UBTTask_RunEQSQuery::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 109–112

```
111 Вызывает CleanupNodeMemory<FBTEnvQueryTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-1159392"></a>

## UBTTask_RunEQSQuery::OnQueryFinished

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 114 · function

```
void UBTTask_RunEQSQuery::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

AST · строки 114–156

```
116 Если (Result->IsAborted())
118   Завершает вызов без значения
121 Объявляет — AActor* MyOwner = Cast<AActor>(Result->Owner.Get());
122 Если (APawn* PawnOwner = Cast<APawn>(MyOwner))
124   Записывает в MyOwner значение PawnOwner->GetController()
127 Объявляет — UBehaviorTreeComponent* MyComp = MyOwner ? MyOwner->FindComponentByClass<UBehaviorTreeComponent>() : NULL;
128 Если (!MyComp)
130   Вызывает UE_LOGF(LogBehaviorTree, Warning, "Unable to find behavior tree to notify about finished query from %ls!", *GetNameSafe(MyOwner))
131   Завершает вызов без значения
134 Объявляет — bool bSuccess = Result->IsSuccessful() && (Result->Items.Num() >= 1);
135 Если (bSuccess)
137   Объявляет — UBlackboardComponent* MyBlackboard = MyComp->GetBlackboardComponent();
138   Объявляет — UEnvQueryItemType* ItemTypeCDO = Result->ItemType->GetDefaultObject<UEnvQueryItemType>();
140   Записывает в bSuccess значение ItemTypeCDO->StoreInBlackboard(BlackboardKey, MyBlackboard, Result->RawData.GetData() + Result->Items[0].DataOffset)
141   Если (!bSuccess)
143     Вызывает UE_VLOG(MyOwner, LogBehaviorTree, Warning, TEXT("Failed to store query result! item:%s key:%s"), *UEnvQueryTypes::GetShortTypeName(Result->ItemType).ToString(), *UBehaviorTreeTypes::GetShortTypeName(BlackboardKey.SelectedKeyType))
148 Иначе
148   Если (bUpdateBBOnFail)
150     Объявляет — UBlackboardComponent* MyBlackboard = MyComp->GetBlackboardComponent();
151     Вызывает check(MyBlackboard)
152     Вызывает MyBlackboard->ClearValue(BlackboardKey.GetSelectedKeyID())
155 Вызывает FAIMessage::Send(MyComp, FAIMessage(UBrainComponent::AIMessage_QueryFinished, this, Result->QueryID, bSuccess))
```

<a id="sym-1159393"></a>

## UBTTask_RunEQSQuery::CollectKeyFilters

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 158 · function

```
void UBTTask_RunEQSQuery::CollectKeyFilters()
```

AST · строки 158–165

```
159 Пустое тело функции.
```

<a id="sym-1159394"></a>

## UBTTask_RunEQSQuery::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 168 · function

```
void UBTTask_RunEQSQuery::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 168–177

```
170 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
172 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBTTask_RunEQSQuery, EQSRequest))
175   Вызывает EQSRequest.PostEditChangeProperty(*this, PropertyChangedEvent)
```

<a id="sym-1159395"></a>

## UBTTask_RunEQSQuery::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_RunEQSQuery.cpp, строка 179 · function

```
FName UBTTask_RunEQSQuery::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.RunEQSQuery.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FName("BTEditor.Graph.BTNode.Task.RunEQSQuery.Icon")
```

<a id="sym-1159396"></a>

## FBlackboard::SetBlackboardKeyValue

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 13 · function

```
EBTNodeResult::Type FBlackboard::SetBlackboardKeyValue(UBehaviorTreeComponent & OwnerComp,const FBlackboardKeySelector & BlackboardKey,const ValueType & Value)
```

AST · строки 13–28

```
15 Объявляет — UBlackboardComponent* Blackboard = OwnerComp.GetBlackboardComponent();
16 Если (!Blackboard)
18   Возвращает EBTNodeResult::Failed
21 Если (BlackboardKey.GetSelectedKeyID() == FBlackboard::InvalidKey)
23   Возвращает EBTNodeResult::Failed
26 Вызывает Blackboard->SetValue<KeyType>(BlackboardKey.GetSelectedKeyID(), Value.GetValue(*Blackboard))
27 Возвращает EBTNodeResult::Succeeded
```

<a id="sym-1159397"></a>

## UBTTask_SetKeyValueBool::UBTTask_SetKeyValueBool

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 31 · function

```
UBTTask_SetKeyValueBool::UBTTask_SetKeyValueBool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–38

```
32 Инициализирует — : Super(ObjectInitializer)
34 Записывает в NodeName значение "Set Bool Key"
35 Вызывает BlackboardKey.AllowNoneAsValue(false)
36 Вызывает BlackboardKey.AddBoolFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueBool, BlackboardKey))
37 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159398"></a>

## UBTTask_SetKeyValueClass::UBTTask_SetKeyValueClass

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 40 · function

```
UBTTask_SetKeyValueClass::UBTTask_SetKeyValueClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–46

```
42 Записывает в NodeName значение "Set Class Key"
43 Вызывает BlackboardKey.AllowNoneAsValue(false)
44 Вызывает BlackboardKey.AddClassFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueClass, BlackboardKey), BaseClass)
45 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159399"></a>

## UBTTask_SetKeyValueEnum::UBTTask_SetKeyValueEnum

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 48 · function

```
UBTTask_SetKeyValueEnum::UBTTask_SetKeyValueEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–53

```
50 Записывает в NodeName значение "Set Enum Key"
52 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159400"></a>

## UBTTask_SetKeyValueInt32::UBTTask_SetKeyValueInt32

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 55 · function

```
UBTTask_SetKeyValueInt32::UBTTask_SetKeyValueInt32(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–61

```
57 Записывает в NodeName значение "Set Int Key"
58 Вызывает BlackboardKey.AllowNoneAsValue(false)
59 Вызывает BlackboardKey.AddIntFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueInt32, BlackboardKey))
60 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159401"></a>

## UBTTask_SetKeyValueFloat::UBTTask_SetKeyValueFloat

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 63 · function

```
UBTTask_SetKeyValueFloat::UBTTask_SetKeyValueFloat(const FObjectInitializer & ObjectInitializer)
```

AST · строки 63–69

```
65 Записывает в NodeName значение "Set Float Key"
66 Вызывает BlackboardKey.AllowNoneAsValue(false)
67 Вызывает BlackboardKey.AddFloatFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueFloat, BlackboardKey))
68 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159402"></a>

## UBTTask_SetKeyValueName::UBTTask_SetKeyValueName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 71 · function

```
UBTTask_SetKeyValueName::UBTTask_SetKeyValueName(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–77

```
73 Записывает в NodeName значение "Set Name Key"
74 Вызывает BlackboardKey.AllowNoneAsValue(false)
75 Вызывает BlackboardKey.AddNameFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueName, BlackboardKey))
76 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159403"></a>

## UBTTask_SetKeyValueString::UBTTask_SetKeyValueString

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 79 · function

```
UBTTask_SetKeyValueString::UBTTask_SetKeyValueString(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–85

```
81 Записывает в NodeName значение "Set String Key"
82 Вызывает BlackboardKey.AllowNoneAsValue(false)
83 Вызывает BlackboardKey.AddStringFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueString, BlackboardKey))
84 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159404"></a>

## UBTTask_SetKeyValueObject::UBTTask_SetKeyValueObject

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 87 · function

```
UBTTask_SetKeyValueObject::UBTTask_SetKeyValueObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 87–93

```
89 Записывает в NodeName значение "Set Object Key"
90 Вызывает BlackboardKey.AllowNoneAsValue(false)
91 Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueObject, BlackboardKey), BaseClass)
92 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159405"></a>

## UBTTask_SetKeyValueRotator::UBTTask_SetKeyValueRotator

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 95 · function

```
UBTTask_SetKeyValueRotator::UBTTask_SetKeyValueRotator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 95–101

```
97 Записывает в NodeName значение "Set Rotator Key"
98 Вызывает BlackboardKey.AllowNoneAsValue(false)
99 Вызывает BlackboardKey.AddRotatorFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueRotator, BlackboardKey))
100 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159406"></a>

## UBTTask_SetKeyValueStruct::UBTTask_SetKeyValueStruct

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 103 · function

```
UBTTask_SetKeyValueStruct::UBTTask_SetKeyValueStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 103–108

```
105 Записывает в NodeName значение "Set Struct Key"
107 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159407"></a>

## UBTTask_SetKeyValueVector::UBTTask_SetKeyValueVector

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 110 · function

```
UBTTask_SetKeyValueVector::UBTTask_SetKeyValueVector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 110–116

```
112 Записывает в NodeName значение "Set Vector Key"
113 Вызывает BlackboardKey.AllowNoneAsValue(false)
114 Вызывает BlackboardKey.AddVectorFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueVector, BlackboardKey))
115 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159408"></a>

## UBTTask_SetKeyValueBool::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 118 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueBool::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 118–121

```
120 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Bool>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159409"></a>

## UBTTask_SetKeyValueClass::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 123 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueClass::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 123–126

```
125 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Class>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159410"></a>

## UBTTask_SetKeyValueEnum::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 128 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueEnum::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 128–131

```
130 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Enum>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159411"></a>

## UBTTask_SetKeyValueInt32::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 133 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueInt32::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 133–136

```
135 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Int>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159412"></a>

## UBTTask_SetKeyValueFloat::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 138 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueFloat::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 138–141

```
140 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Float>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159413"></a>

## UBTTask_SetKeyValueName::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 143 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueName::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 143–146

```
145 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Name>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159414"></a>

## UBTTask_SetKeyValueString::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 148 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueString::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 148–151

```
150 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_String>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159415"></a>

## UBTTask_SetKeyValueObject::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 153 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueObject::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 153–156

```
155 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Object>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159416"></a>

## UBTTask_SetKeyValueRotator::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 158 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueRotator::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 158–161

```
160 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Rotator>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159417"></a>

## UBTTask_SetKeyValueStruct::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 163 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueStruct::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 163–166

```
165 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Struct>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159418"></a>

## UBTTask_SetKeyValueVector::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 168 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueVector::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 168–171

```
170 Возвращает FBlackboard::SetBlackboardKeyValue<UBlackboardKeyType_Vector>(OwnerComp, BlackboardKey, Value)
```

<a id="sym-1159419"></a>

## UBTTask_SetKeyValueBool::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 173 · function

```
FString UBTTask_SetKeyValueBool::GetStaticDescription() const
```

AST · строки 173–176

```
175 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159420"></a>

## UBTTask_SetKeyValueClass::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 178 · function

```
FString UBTTask_SetKeyValueClass::GetStaticDescription() const
```

AST · строки 178–181

```
180 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159421"></a>

## UBTTask_SetKeyValueEnum::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 183 · function

```
FString UBTTask_SetKeyValueEnum::GetStaticDescription() const
```

AST · строки 183–186

```
185 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159422"></a>

## UBTTask_SetKeyValueInt32::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 188 · function

```
FString UBTTask_SetKeyValueInt32::GetStaticDescription() const
```

AST · строки 188–191

```
190 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159423"></a>

## UBTTask_SetKeyValueFloat::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 193 · function

```
FString UBTTask_SetKeyValueFloat::GetStaticDescription() const
```

AST · строки 193–196

```
195 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159424"></a>

## UBTTask_SetKeyValueName::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 198 · function

```
FString UBTTask_SetKeyValueName::GetStaticDescription() const
```

AST · строки 198–201

```
200 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159425"></a>

## UBTTask_SetKeyValueString::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 203 · function

```
FString UBTTask_SetKeyValueString::GetStaticDescription() const
```

AST · строки 203–206

```
205 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159426"></a>

## UBTTask_SetKeyValueObject::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 208 · function

```
FString UBTTask_SetKeyValueObject::GetStaticDescription() const
```

AST · строки 208–211

```
210 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159427"></a>

## UBTTask_SetKeyValueRotator::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 213 · function

```
FString UBTTask_SetKeyValueRotator::GetStaticDescription() const
```

AST · строки 213–216

```
215 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159428"></a>

## UBTTask_SetKeyValueStruct::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 218 · function

```
FString UBTTask_SetKeyValueStruct::GetStaticDescription() const
```

AST · строки 218–221

```
220 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159429"></a>

## UBTTask_SetKeyValueVector::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 223 · function

```
FString UBTTask_SetKeyValueVector::GetStaticDescription() const
```

AST · строки 223–226

```
225 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-1159430"></a>

## UBTTask_SetKeyValueClass::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 228 · function

```
void UBTTask_SetKeyValueClass::PostLoad()
```

AST · строки 228–238

```
230 Вызывает Super::PostLoad()
232 Если (BaseClass != UObject::StaticClass())
234   Вызывает BlackboardKey.AllowedTypes.Empty()
235   Вызывает BlackboardKey.AddClassFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueClass, BlackboardKey), BaseClass)
236   Вызывает Value.SetBaseClass(BaseClass)
```

<a id="sym-1159431"></a>

## UBTTask_SetKeyValueEnum::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 240 · function

```
void UBTTask_SetKeyValueEnum::PostLoad()
```

AST · строки 240–251

```
242 Вызывает Super::PostLoad()
244 Если (EnumType)
246   Вызывает BlackboardKey.AllowedTypes.Empty()
247   Вызывает BlackboardKey.AddEnumFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueEnum, BlackboardKey), EnumType)
248   Вызывает BlackboardKey.AllowNoneAsValue(false)
249   Вызывает Value.SetEnumType(EnumType)
```

<a id="sym-1159432"></a>

## UBTTask_SetKeyValueObject::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 253 · function

```
void UBTTask_SetKeyValueObject::PostLoad()
```

AST · строки 253–263

```
255 Вызывает Super::PostLoad()
257 Если (BaseClass && BaseClass != UObject::StaticClass())
259   Вызывает BlackboardKey.AllowedTypes.Empty()
260   Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueObject, BlackboardKey), BaseClass)
261   Вызывает Value.SetBaseClass(BaseClass)
```

<a id="sym-1159433"></a>

## UBTTask_SetKeyValueStruct::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 265 · function

```
void UBTTask_SetKeyValueStruct::PostLoad()
```

AST · строки 265–276

```
267 Вызывает Super::PostLoad()
269 Если (StructType)
271   Вызывает BlackboardKey.AllowedTypes.Empty()
272   Вызывает BlackboardKey.AddStructFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueStruct, BlackboardKey), StructType)
273   Вызывает BlackboardKey.AllowNoneAsValue(false)
274   Вызывает Value.SetStructType(StructType)
```

<a id="sym-1159434"></a>

## UBTTask_SetKeyValueClass::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 279 · function

```
void UBTTask_SetKeyValueClass::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 279–294

```
281 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueClass, BaseClass))
283   Вызывает BlackboardKey.AllowedTypes.Empty()
284   Вызывает BlackboardKey.AddClassFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueClass, BlackboardKey), BaseClass)
285   Записывает в BlackboardKey.SelectedKeyName значение NAME_None
286   Вызывает BlackboardKey.InvalidateResolvedKey()
287   Если (const UBlackboardData* Blackboard = GetBlackboardAsset())
289     Вызывает BlackboardKey.ResolveSelectedKey(*Blackboard)
291   Вызывает Value.SetBaseClass(BaseClass)
293 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159435"></a>

## UBTTask_SetKeyValueEnum::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 296 · function

```
void UBTTask_SetKeyValueEnum::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 296–314

```
298 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueEnum, EnumType))
300   Вызывает BlackboardKey.AllowedTypes.Empty()
301   Вызывает BlackboardKey.AddEnumFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueEnum, BlackboardKey), EnumType)
302   Записывает в BlackboardKey.SelectedKeyName значение NAME_None
303   Вызывает BlackboardKey.InvalidateResolvedKey()
304   Вызывает BlackboardKey.AllowNoneAsValue(EnumType != nullptr)
305   Если (const UBlackboardData* Blackboard = GetBlackboardAsset())
307     Вызывает BlackboardKey.ResolveSelectedKey(*Blackboard)
309   Вызывает Value.SetEnumType(EnumType)
313 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159436"></a>

## UBTTask_SetKeyValueObject::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 316 · function

```
void UBTTask_SetKeyValueObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 316–331

```
318 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueObject, BaseClass))
320   Вызывает BlackboardKey.AllowedTypes.Empty()
321   Вызывает BlackboardKey.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueObject, BlackboardKey), BaseClass)
322   Записывает в BlackboardKey.SelectedKeyName значение NAME_None
323   Вызывает BlackboardKey.InvalidateResolvedKey()
324   Если (const UBlackboardData* Blackboard = GetBlackboardAsset())
326     Вызывает BlackboardKey.ResolveSelectedKey(*Blackboard)
328   Вызывает Value.SetBaseClass(BaseClass)
330 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159437"></a>

## UBTTask_SetKeyValueStruct::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetKeyValue.cpp, строка 333 · function

```
void UBTTask_SetKeyValueStruct::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 333–349

```
335 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueStruct, StructType))
337   Вызывает BlackboardKey.AllowedTypes.Empty()
338   Вызывает BlackboardKey.AddStructFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueStruct, BlackboardKey), StructType)
339   Записывает в BlackboardKey.SelectedKeyName значение NAME_None
340   Вызывает BlackboardKey.InvalidateResolvedKey()
341   Вызывает BlackboardKey.AllowNoneAsValue(StructType != nullptr)
342   Если (const UBlackboardData* Blackboard = GetBlackboardAsset())
344     Вызывает BlackboardKey.ResolveSelectedKey(*Blackboard)
346   Вызывает Value.SetStructType(StructType)
348 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159438"></a>

## UBTTask_SetTagCooldown::UBTTask_SetTagCooldown

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetTagCooldown.cpp, строка 7 · function

```
UBTTask_SetTagCooldown::UBTTask_SetTagCooldown(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "Set Tag Cooldown"
10 Записывает в CooldownDuration значение 5.0f
11 Записывает в bAddToExistingDuration значение false
```

<a id="sym-1159439"></a>

## UBTTask_SetTagCooldown::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetTagCooldown.cpp, строка 14 · function

```
EBTNodeResult::Type UBTTask_SetTagCooldown::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 14–19

```
16 Вызывает OwnerComp.AddCooldownTagDuration(CooldownTag, CooldownDuration.GetValue(OwnerComp), bAddToExistingDuration.GetValue(OwnerComp))
18 Возвращает EBTNodeResult::Succeeded
```

<a id="sym-1159440"></a>

## UBTTask_SetTagCooldown::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetTagCooldown.cpp, строка 21 · function

```
FString UBTTask_SetTagCooldown::GetStaticDescription() const
```

AST · строки 21–24

```
23 Возвращает FString::Printf(TEXT("%s %s: %s s"), *Super::GetStaticDescription(), *CooldownTag.ToString(), *CooldownDuration.ToString())
```

<a id="sym-1159441"></a>

## UBTTask_SetTagCooldown::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_SetTagCooldown.cpp, строка 28 · function

```
FName UBTTask_SetTagCooldown::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Decorator.Cooldown.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FName("BTEditor.Graph.BTNode.Decorator.Cooldown.Icon")
```

<a id="sym-1159442"></a>

## UBTTask_Wait::UBTTask_Wait

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 7 · function

```
UBTTask_Wait::UBTTask_Wait(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение "Wait"
10 Записывает в WaitTime значение 5.0f
11 Записывает в bTickIntervals значение true
12 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-1159443"></a>

## UBTTask_Wait::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 15 · function

```
EBTNodeResult::Type UBTTask_Wait::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–23

```
17 Объявляет — const float WaitSecond = WaitTime.GetValue(OwnerComp);
18 Объявляет — const float DeviationSecond = RandomDeviation.GetValue(OwnerComp);
19 Объявляет — const float RemainingWaitTime = FMath::FRandRange(FMath::Max(0.0f, WaitSecond - DeviationSecond), (WaitSecond + DeviationSecond));
20 Вызывает SetNextTickTime(NodeMemory, RemainingWaitTime)
22 Возвращает EBTNodeResult::InProgress
```

<a id="sym-1159444"></a>

## UBTTask_Wait::TickTask

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 25 · function

```
void UBTTask_Wait::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 25–32

```
28 Вызывает ensure(GetSpecialNodeMemory<FBTTaskMemory>(NodeMemory)->NextTickRemainingTime <= 0.f)
31 Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Succeeded)
```

<a id="sym-1159445"></a>

## UBTTask_Wait::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 34 · function

```
FString UBTTask_Wait::GetStaticDescription() const
```

AST · строки 34–44

```
36 Если (!RandomDeviation.IsBoundOrNonZero())
38   Возвращает FString::Printf(TEXT("%s: %s s"), *Super::GetStaticDescription(), *WaitTime.ToString())
40 Иначе
42   Возвращает FString::Printf(TEXT("%s: %s s +- %s s"), *Super::GetStaticDescription(), *WaitTime.ToString(), *RandomDeviation.ToString())
```

<a id="sym-1159446"></a>

## UBTTask_Wait::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 46 · function

```
void UBTTask_Wait::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 46–55

```
48 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
50 Объявляет — FBTTaskMemory* TaskMemory = GetSpecialNodeMemory<FBTTaskMemory>(NodeMemory);
51 Если (TaskMemory->NextTickRemainingTime)
53   Вызывает Values.Add(FString::Printf(TEXT("remaining: %ss"), *FString::SanitizeFloat(TaskMemory->NextTickRemainingTime)))
```

<a id="sym-1159447"></a>

## UBTTask_Wait::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_Wait.cpp, строка 59 · function

```
FName UBTTask_Wait::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.Wait.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FName("BTEditor.Graph.BTNode.Task.Wait.Icon")
```

<a id="sym-1159448"></a>

## UBTTask_WaitBlackboardTime::UBTTask_WaitBlackboardTime

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.cpp, строка 9 · function

```
UBTTask_WaitBlackboardTime::UBTTask_WaitBlackboardTime(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Wait Blackboard Time"
13 Вызывает BlackboardKey.AddFloatFilter(this, GET_MEMBER_NAME_CHECKED(UBTTask_WaitBlackboardTime, BlackboardKey))
```

<a id="sym-1159449"></a>

## UBTTask_WaitBlackboardTime::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.cpp, строка 16 · function

```
void UBTTask_WaitBlackboardTime::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 16–30

```
18 Вызывает Super::InitializeFromAsset(Asset)
20 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
22   Вызывает BlackboardKey.ResolveSelectedKey(*BBAsset)
23   Вызывает WaitTime.SetKey(BlackboardKey.SelectedKeyName)
25 Иначе
27   Вызывает BlackboardKey.InvalidateResolvedKey()
28   Записывает в WaitTime значение {}
```

<a id="sym-1159450"></a>

## UBTTask_WaitBlackboardTime::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.cpp, строка 33 · function

```
FString UBTTask_WaitBlackboardTime::GetErrorMessage() const
```

AST · строки 33–40

```
35 Если (GetBlackboardAsset() == nullptr)
37   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
39 Возвращает Super::GetErrorMessage()
```

<a id="sym-1159451"></a>

## FBlackboard::TryGetBlackboardKeyStruct

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 24 · function

```
FConstStructView FBlackboard::TryGetBlackboardKeyStruct(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey,const UScriptStruct * TargetStruct)
```

AST · строки 24–46

```
26 Если (InOutCachedKey == FBlackboard::InvalidKey)
28   Записывает в InOutCachedKey значение Blackboard.GetKeyID(Name)
31 Если (const UBlackboardData* BlackBoarData = Blackboard.GetBlackboardAsset())
33   Если (const FBlackboardEntry* BBEntry = BlackBoarData->GetKey(InOutCachedKey))
35     Если (UBlackboardKeyType_Struct* StructKeyType = Cast<UBlackboardKeyType_Struct>(BBEntry->KeyType))
37       Если (StructKeyType->DefaultValue.GetScriptStruct() == TargetStruct)
39         Возвращает Blackboard.GetValue<UBlackboardKeyType_Struct>(InOutCachedKey)
45 Возвращает FConstStructView{}
```

<a id="sym-1159452"></a>

## FBlackboard::GetStructValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 48 · function

```
FConstStructView FBlackboard::GetStructValue(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey,const FConstStructView & DefaultValue)
```

AST · строки 48–59

```
50 Если (!Name.IsNone())
52   Объявляет — FConstStructView KeyValue = FBlackboard::TryGetBlackboardKeyStruct(Blackboard, Name, InOutCachedKey, DefaultValue.GetScriptStruct());
53   Если (KeyValue.IsValid())
55     Возвращает KeyValue
58 Возвращает DefaultValue
```

<a id="sym-1159453"></a>

## FBlackboard::GetStructValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 61 · function

```
FConstStructView FBlackboard::GetStructValue(const UBehaviorTreeComponent & BehaviorComp,const FName & Name,FBlackboard::FKey & InOutCachedKey,const FConstStructView & DefaultValue)
```

AST · строки 61–68

```
63 Если (const UBlackboardComponent* Blackboard = BehaviorComp.GetBlackboardComponent())
65   Возвращает GetStructValue(*Blackboard, Name, InOutCachedKey, DefaultValue)
67 Возвращает DefaultValue
```

<a id="sym-1159454"></a>

## FValueOrBlackboardKeyBase::GetKeyId

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 71 · function

```
FBlackboard::FKey FValueOrBlackboardKeyBase::GetKeyId(const UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 71–81

```
73 Если (KeyId == FBlackboard::InvalidKey)
75   Если (const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent())
77     Записывает в KeyId значение BlackboardComp->GetKeyID(Key)
80 Возвращает KeyId
```

<a id="sym-1159455"></a>

## FValueOrBlackboardKeyBase::ToStringKeyName

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 83 · function

```
FString FValueOrBlackboardKeyBase::ToStringKeyName() const
```

AST · строки 83–86

```
85 Возвращает FString::Format(TEXT("Key: {0}"), { *Key.ToString() })
```

<a id="sym-1159456"></a>

## FValueOrBBKey_Class::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 88 · function

```
FString FValueOrBBKey_Class::ToString() const
```

AST · строки 88–98

```
90 Если (!Key.IsNone())
92   Возвращает ToStringKeyName()
94 Иначе
96   Возвращает GetNameSafe(DefaultValue)
```

<a id="sym-1159457"></a>

## FValueOrBBKey_Enum::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 100 · function

```
FString FValueOrBBKey_Enum::ToString() const
```

AST · строки 100–110

```
102 Если (!Key.IsNone())
104   Возвращает ToStringKeyName()
106 Иначе
108   Возвращает EnumType ? EnumType->GetNameStringByValue(DefaultValue) : TEXT("Invalid Enum")
```

<a id="sym-1159458"></a>

## FValueOrBBKey_Float::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 112 · function

```
FString FValueOrBBKey_Float::ToString() const
```

AST · строки 112–122

```
114 Если (!Key.IsNone())
116   Возвращает ToStringKeyName()
118 Иначе
120   Возвращает FString::Printf(TEXT("%.2f"), DefaultValue)
```

<a id="sym-1159459"></a>

## FValueOrBBKey_Float::IsBoundOrNonZero

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 124 · function

```
bool FValueOrBBKey_Float::IsBoundOrNonZero() const
```

AST · строки 124–127

```
126 Возвращает !Key.IsNone() || !FMath::IsNearlyEqual(DefaultValue, 0.f)
```

<a id="sym-1159460"></a>

## FValueOrBBKey_Name::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 129 · function

```
FString FValueOrBBKey_Name::ToString() const
```

AST · строки 129–139

```
131 Если (!Key.IsNone())
133   Возвращает ToStringKeyName()
135 Иначе
137   Возвращает DefaultValue.ToString()
```

<a id="sym-1159461"></a>

## FValueOrBBKey_Object::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 141 · function

```
FString FValueOrBBKey_Object::ToString() const
```

AST · строки 141–151

```
143 Если (!Key.IsNone())
145   Возвращает ToStringKeyName()
147 Иначе
149   Возвращает GetNameSafe(DefaultValue)
```

<a id="sym-1159462"></a>

## FValueOrBBKey_Rotator::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 153 · function

```
FString FValueOrBBKey_Rotator::ToString() const
```

AST · строки 153–163

```
155 Если (!Key.IsNone())
157   Возвращает ToStringKeyName()
159 Иначе
161   Возвращает DefaultValue.ToString()
```

<a id="sym-1159463"></a>

## FValueOrBBKey_Struct::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 165 · function

```
FString FValueOrBBKey_Struct::ToString() const
```

AST · строки 165–175

```
167 Если (!Key.IsNone())
169   Возвращает ToStringKeyName()
171 Иначе
173   Возвращает GetNameSafe(DefaultValue.GetScriptStruct())
```

<a id="sym-1159464"></a>

## FValueOrBBKey_Vector::ToString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 177 · function

```
FString FValueOrBBKey_Vector::ToString() const
```

AST · строки 177–187

```
179 Если (!Key.IsNone())
181   Возвращает ToStringKeyName()
183 Иначе
185   Возвращает DefaultValue.ToString()
```

<a id="sym-1159465"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 189 · function

```
bool FValueOrBBKey_Bool::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 189–192

```
191 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Bool>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159466"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 194 · function

```
bool FValueOrBBKey_Bool::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 194–197

```
196 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159467"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 199 · function

```
bool FValueOrBBKey_Bool::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 199–202

```
201 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Bool>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159468"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 204 · function

```
bool FValueOrBBKey_Bool::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 204–207

```
206 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159469"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 209 · function

```
UClass * FValueOrBBKey_Class::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 209–212

```
211 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Class>(Blackboard, Key, KeyId, DefaultValue.Get())
```

<a id="sym-1159470"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 214 · function

```
UClass * FValueOrBBKey_Class::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 214–217

```
216 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue.Get()
```

<a id="sym-1159471"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 219 · function

```
UClass * FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 219–222

```
221 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Class>(BehaviorComp, Key, KeyId, DefaultValue.Get())
```

<a id="sym-1159472"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 224 · function

```
UClass * FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 224–227

```
226 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue.Get()
```

<a id="sym-1159473"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 229 · function

```
uint8 FValueOrBBKey_Enum::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 229–232

```
231 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Enum>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159474"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 234 · function

```
uint8 FValueOrBBKey_Enum::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 234–237

```
236 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159475"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 239 · function

```
uint8 FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 239–242

```
241 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Enum>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159476"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 244 · function

```
uint8 FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 244–247

```
246 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159477"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 249 · function

```
float FValueOrBBKey_Float::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 249–252

```
251 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Float>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159478"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 254 · function

```
float FValueOrBBKey_Float::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 254–257

```
256 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159479"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 259 · function

```
float FValueOrBBKey_Float::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 259–262

```
261 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Float>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159480"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 264 · function

```
float FValueOrBBKey_Float::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 264–267

```
266 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159481"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 269 · function

```
int32 FValueOrBBKey_Int32::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 269–272

```
271 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Int>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159482"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 274 · function

```
int32 FValueOrBBKey_Int32::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 274–277

```
276 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159483"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 279 · function

```
int32 FValueOrBBKey_Int32::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 279–282

```
281 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Int>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159484"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 284 · function

```
int32 FValueOrBBKey_Int32::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 284–287

```
286 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159485"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 289 · function

```
FName FValueOrBBKey_Name::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 289–292

```
291 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Name>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159486"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 294 · function

```
FName FValueOrBBKey_Name::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 294–297

```
296 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159487"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 299 · function

```
FName FValueOrBBKey_Name::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 299–302

```
301 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Name>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159488"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 304 · function

```
FName FValueOrBBKey_Name::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 304–307

```
306 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159489"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 309 · function

```
FString FValueOrBBKey_String::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 309–312

```
311 Возвращает FBlackboard::GetValue<UBlackboardKeyType_String>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159490"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 314 · function

```
FString FValueOrBBKey_String::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 314–317

```
316 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159491"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 319 · function

```
FString FValueOrBBKey_String::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 319–322

```
321 Возвращает FBlackboard::GetValue<UBlackboardKeyType_String>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159492"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 324 · function

```
FString FValueOrBBKey_String::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 324–327

```
326 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159493"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 329 · function

```
UObject * FValueOrBBKey_Object::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 329–332

```
331 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Object>(Blackboard, Key, KeyId, DefaultValue.Get())
```

<a id="sym-1159494"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 334 · function

```
UObject * FValueOrBBKey_Object::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 334–337

```
336 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue.Get()
```

<a id="sym-1159495"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 339 · function

```
UObject * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 339–342

```
341 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Object>(BehaviorComp, Key, KeyId, DefaultValue.Get())
```

<a id="sym-1159496"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 344 · function

```
UObject * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 344–347

```
346 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue.Get()
```

<a id="sym-1159497"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 349 · function

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 349–352

```
351 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Rotator>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159498"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 354 · function

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 354–357

```
356 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159499"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 359 · function

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 359–362

```
361 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Rotator>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159500"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 364 · function

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 364–367

```
366 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159501"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 369 · function

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 369–372

```
371 Возвращает FBlackboard::GetStructValue(Blackboard, Key, KeyId, FConstStructView(DefaultValue))
```

<a id="sym-1159502"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 374 · function

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 374–377

```
376 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159503"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 379 · function

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 379–382

```
381 Возвращает FBlackboard::GetStructValue(BehaviorComp, Key, KeyId, FConstStructView(DefaultValue))
```

<a id="sym-1159504"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 384 · function

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 384–387

```
386 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159505"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 389 · function

```
FVector FValueOrBBKey_Vector::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 389–392

```
391 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Vector>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-1159506"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 394 · function

```
FVector FValueOrBBKey_Vector::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 394–397

```
396 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-1159507"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 399 · function

```
FVector FValueOrBBKey_Vector::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 399–402

```
401 Возвращает FBlackboard::GetValue<UBlackboardKeyType_Vector>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-1159508"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 404 · function

```
FVector FValueOrBBKey_Vector::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 404–407

```
406 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-1159509"></a>

## FValueOrBBKey_Bool::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 409 · function

```
bool FValueOrBBKey_Bool::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 409–417

```
411 Если (Tag.Type == NAME_BoolProperty)
413   Записывает в DefaultValue значение Tag.BoolVal != 0
414   Возвращает true
416 Возвращает false
```

<a id="sym-1159510"></a>

## FValueOrBBKey_Class::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 419 · function

```
bool FValueOrBBKey_Class::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 419–427

```
421 Если (Tag.Type == NAME_ObjectProperty)
423   Операция — Slot << DefaultValue
424   Возвращает true
426 Возвращает false
```

<a id="sym-1159511"></a>

## FValueOrBBKey_Enum::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 429 · function

```
bool FValueOrBBKey_Enum::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 429–442

```
431 Если ((Tag.Type == NAME_EnumProperty || Tag.Type == NAME_ByteProperty) && Tag.GetType().GetParameterCount() > 0)
433   Если (const UEnum* Enum = FindFirstObject<UEnum>(*Tag.GetType().GetParameterName(0).ToString(), EFindFirstObjectOptions::NativeFirst))
435     Объявляет — FName EnumValue;
436     Операция — Slot << EnumValue
437     Записывает в DefaultValue значение static_cast<uint8>(Enum->GetValueByName(EnumValue))
438     Возвращает true
441 Возвращает false
```

<a id="sym-1159512"></a>

## FValueOrBBKey_Float::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 444 · function

```
bool FValueOrBBKey_Float::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 444–452

```
446 Если (Tag.Type == NAME_FloatProperty)
448   Операция — Slot << DefaultValue
449   Возвращает true
451 Возвращает false
```

<a id="sym-1159513"></a>

## FValueOrBBKey_Int32::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 454 · function

```
bool FValueOrBBKey_Int32::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 454–462

```
456 Если (Tag.Type == NAME_Int32Property || Tag.Type == NAME_IntProperty)
458   Операция — Slot << DefaultValue
459   Возвращает true
461 Возвращает false
```

<a id="sym-1159514"></a>

## FValueOrBBKey_Name::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 464 · function

```
bool FValueOrBBKey_Name::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 464–472

```
466 Если (Tag.Type == NAME_NameProperty)
468   Операция — Slot << DefaultValue
469   Возвращает true
471 Возвращает false
```

<a id="sym-1159515"></a>

## FValueOrBBKey_String::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 474 · function

```
bool FValueOrBBKey_String::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 474–482

```
476 Если (Tag.Type == NAME_StrProperty)
478   Операция — Slot << DefaultValue
479   Возвращает true
481 Возвращает false
```

<a id="sym-1159516"></a>

## FValueOrBBKey_Object::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 484 · function

```
bool FValueOrBBKey_Object::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 484–492

```
486 Если (Tag.Type == NAME_ObjectProperty)
488   Операция — Slot << DefaultValue
489   Возвращает true
491 Возвращает false
```

<a id="sym-1159517"></a>

## FValueOrBBKey_Rotator::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 494 · function

```
bool FValueOrBBKey_Rotator::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 494–502

```
496 Если (Tag.Type == NAME_RotatorProperty)
498   Операция — Slot << DefaultValue
499   Возвращает true
501 Возвращает false
```

<a id="sym-1159518"></a>

## FValueOrBBKey_Struct::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 504 · function

```
bool FValueOrBBKey_Struct::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 504–521

```
506 Если (Tag.Type == NAME_StructProperty && Tag.GetType().GetParameterCount() > 0)
508   Если (UScriptStruct* Struct = FindFirstObject<UScriptStruct>(*Tag.GetType().GetParameterName(0).ToString(), EFindFirstObjectOptions::NativeFirst))
510     Если (Struct == DefaultValue.GetScriptStruct() || DefaultValue.GetScriptStruct() == nullptr)
512       Объявляет — TUniquePtr<uint8[]> SerializedStruct = MakeUnique<uint8[]>(Struct->GetStructureSize());
513       Вызывает Struct->InitializeStruct(SerializedStruct.Get())
514       Вызывает Struct->SerializeItem(Slot, SerializedStruct.Get(), nullptr)
515       Вызывает DefaultValue.InitializeAs(Struct, SerializedStruct.Get())
516       Возвращает true
520 Возвращает false
```

<a id="sym-1159519"></a>

## FValueOrBBKey_Vector::SerializeFromMismatchedTag

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 523 · function

```
bool FValueOrBBKey_Vector::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 523–531

```
525 Если (Tag.Type == NAME_VectorProperty)
527   Операция — Slot << DefaultValue
528   Возвращает true
530 Возвращает false
```

<a id="sym-1159520"></a>

## FValueOrBBKey_Class::SetBaseClass

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 533 · function

```
void FValueOrBBKey_Class::SetBaseClass(UClass * NewBaseClass)
```

AST · строки 533–544

```
535 Если (NewBaseClass != BaseClass)
537   Если (!BaseClass || !BaseClass->IsChildOf(NewBaseClass))
539     Записывает в Key значение NAME_None
540     Записывает в DefaultValue значение nullptr
542   Записывает в BaseClass значение NewBaseClass
```

<a id="sym-1159521"></a>

## FValueOrBBKey_Enum::SetEnumType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 546 · function

```
void FValueOrBBKey_Enum::SetEnumType(UEnum * NewEnumType)
```

AST · строки 546–557

```
548 Если (EnumType != NewEnumType)
550   Записывает в Key значение NAME_None
551   Записывает в EnumType значение NewEnumType
552   Если (EnumType)
554     Записывает в DefaultValue значение static_cast<uint8>(EnumType->GetValueByIndex(0))
```

<a id="sym-1159522"></a>

## FValueOrBBKey_Object::SetBaseClass

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 559 · function

```
void FValueOrBBKey_Object::SetBaseClass(UClass * NewBaseClass)
```

AST · строки 559–570

```
561 Если (NewBaseClass != BaseClass)
563   Если (!BaseClass || !BaseClass->IsChildOf(NewBaseClass))
565     Записывает в Key значение NAME_None
566     Записывает в DefaultValue значение nullptr
568   Записывает в BaseClass значение NewBaseClass
```

<a id="sym-1159523"></a>

## FValueOrBBKey_Struct::SetStructType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 572 · function

```
void FValueOrBBKey_Struct::SetStructType(UScriptStruct * NewStructType)
```

AST · строки 572–579

```
574 Если (NewStructType != DefaultValue.GetScriptStruct())
576   Вызывает DefaultValue.InitializeAs(NewStructType, nullptr)
577   Записывает в Key значение NAME_None
```

<a id="sym-1159524"></a>

## FValueOrBlackboardKeyBase::PreSave

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 582 · function

```
void FValueOrBlackboardKeyBase::PreSave(const UObject * Outer,const UBlackboardData & Blackboard,FName PropertyName)
```

AST · строки 582–611

```
584 Если (!Key.IsNone())
586   Объявляет — const FBlackboard::FKey Id = Blackboard.GetKeyID(Key);
587   Если (Id != FBlackboard::InvalidKey)
589     Если (const FBlackboardEntry* BlackboardEntry = Blackboard.GetKey(Id))
591       Если (IsCompatibleType(BlackboardEntry->KeyType))
593         Завершает вызов без значения
595       Иначе
597         Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls but the type doesn't match in blackboard %ls. Resetting the key to none.", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *Key.ToString(), *Blackboard.GetFullName())
600     Иначе
602       Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls but the key doesn't exist in blackboard %ls. Resetting the key to none.", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *Key.ToString(), *Blackboard.GetFullName())
605   Иначе
607     Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls but the key doesn't exist in blackboard %ls. Resetting the key to none.", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *Key.ToString(), *Blackboard.GetFullName())
609   Записывает в Key значение NAME_None
```

<a id="sym-1159525"></a>

## FValueOrBBKey_Bool::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 613 · function

```
bool FValueOrBBKey_Bool::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 613–616

```
615 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Bool::StaticClass()
```

<a id="sym-1159526"></a>

## FValueOrBBKey_Class::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 618 · function

```
bool FValueOrBBKey_Class::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 618–628

```
620 Если (const UBlackboardKeyType_Class* ClassKey = Cast<UBlackboardKeyType_Class>(KeyType))
622   Если (BaseClass && ClassKey->BaseClass)
624     Возвращает ClassKey->BaseClass->IsChildOf(BaseClass)
627 Возвращает false
```

<a id="sym-1159527"></a>

## FValueOrBBKey_Enum::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 630 · function

```
bool FValueOrBBKey_Enum::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 630–640

```
632 Если (const UBlackboardKeyType_Enum* EnumKey = Cast<UBlackboardKeyType_Enum>(KeyType))
634   Если (EnumType && EnumKey->EnumType)
636     Возвращает EnumKey->EnumType == EnumType
639 Возвращает false
```

<a id="sym-1159528"></a>

## FValueOrBBKey_Float::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 642 · function

```
bool FValueOrBBKey_Float::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 642–645

```
644 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Float::StaticClass()
```

<a id="sym-1159529"></a>

## FValueOrBBKey_Int32::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 647 · function

```
bool FValueOrBBKey_Int32::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 647–650

```
649 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Int::StaticClass()
```

<a id="sym-1159530"></a>

## FValueOrBBKey_Name::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 652 · function

```
bool FValueOrBBKey_Name::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 652–655

```
654 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Name::StaticClass()
```

<a id="sym-1159531"></a>

## FValueOrBBKey_String::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 657 · function

```
bool FValueOrBBKey_String::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 657–660

```
659 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_String::StaticClass()
```

<a id="sym-1159532"></a>

## FValueOrBBKey_Object::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 662 · function

```
bool FValueOrBBKey_Object::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 662–672

```
664 Если (const UBlackboardKeyType_Object* ObjectKey = Cast<UBlackboardKeyType_Object>(KeyType))
666   Если (BaseClass && ObjectKey->BaseClass)
668     Возвращает ObjectKey->BaseClass->IsChildOf(BaseClass)
671 Возвращает false
```

<a id="sym-1159533"></a>

## FValueOrBBKey_Rotator::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 674 · function

```
bool FValueOrBBKey_Rotator::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 674–677

```
676 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Rotator::StaticClass()
```

<a id="sym-1159534"></a>

## FValueOrBBKey_Struct::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 679 · function

```
bool FValueOrBBKey_Struct::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 679–686

```
681 Если (const UBlackboardKeyType_Struct* StructKey = Cast<UBlackboardKeyType_Struct>(KeyType))
683   Возвращает StructKey->DefaultValue.GetScriptStruct() == DefaultValue.GetScriptStruct()
685 Возвращает false
```

<a id="sym-1159535"></a>

## FValueOrBBKey_Vector::IsCompatibleType

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKey.cpp, строка 688 · function

```
bool FValueOrBBKey_Vector::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 688–691

```
690 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_Vector::StaticClass()
```

<a id="sym-1159536"></a>

## UValueOrBBKeyBlueprintUtility::GetBool

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 10 · function

```
bool UValueOrBBKeyBlueprintUtility::GetBool(const FValueOrBBKey_Bool & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159537"></a>

## UValueOrBBKeyBlueprintUtility::GetClass

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 15 · function

```
UClass * UValueOrBBKeyBlueprintUtility::GetClass(const FValueOrBBKey_Class & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159538"></a>

## UValueOrBBKeyBlueprintUtility::GetEnum

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 20 · function

```
uint8 UValueOrBBKeyBlueprintUtility::GetEnum(const FValueOrBBKey_Enum & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159539"></a>

## UValueOrBBKeyBlueprintUtility::GetFloat

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 25 · function

```
float UValueOrBBKeyBlueprintUtility::GetFloat(const FValueOrBBKey_Float & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159540"></a>

## UValueOrBBKeyBlueprintUtility::GetInt32

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 30 · function

```
int32 UValueOrBBKeyBlueprintUtility::GetInt32(const FValueOrBBKey_Int32 & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159541"></a>

## UValueOrBBKeyBlueprintUtility::GetName

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 35 · function

```
FName UValueOrBBKeyBlueprintUtility::GetName(const FValueOrBBKey_Name & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159542"></a>

## UValueOrBBKeyBlueprintUtility::GetString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 40 · function

```
FString UValueOrBBKeyBlueprintUtility::GetString(const FValueOrBBKey_String & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159543"></a>

## UValueOrBBKeyBlueprintUtility::GetObject

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 45 · function

```
UObject * UValueOrBBKeyBlueprintUtility::GetObject(const FValueOrBBKey_Object & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159544"></a>

## UValueOrBBKeyBlueprintUtility::GetRotator

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 50 · function

```
FRotator UValueOrBBKeyBlueprintUtility::GetRotator(const FValueOrBBKey_Rotator & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159545"></a>

## UValueOrBBKeyBlueprintUtility::GetVector

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 55 · function

```
FVector UValueOrBBKeyBlueprintUtility::GetVector(const FValueOrBBKey_Vector & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-1159546"></a>

## UValueOrBBKeyBlueprintUtility::GetStruct

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.cpp, строка 60 · function

```
FInstancedStruct UValueOrBBKeyBlueprintUtility::GetStruct(const FValueOrBBKey_Struct & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

AST · строки 60–63

```
62 Возвращает FInstancedStruct(Value.GetValue(BehaviorTreeComp))
```

<a id="sym-1159547"></a>

## UValueOrBBKeyBlueprintUtility::GetBool

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 26 · prototype

```
bool UValueOrBBKeyBlueprintUtility::GetBool(const FValueOrBBKey_Bool & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159536)

<a id="sym-1159548"></a>

## UValueOrBBKeyBlueprintUtility::GetClass

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 29 · prototype

```
UClass * UValueOrBBKeyBlueprintUtility::GetClass(const FValueOrBBKey_Class & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159537)

<a id="sym-1159549"></a>

## UValueOrBBKeyBlueprintUtility::GetEnum

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 32 · prototype

```
uint8 UValueOrBBKeyBlueprintUtility::GetEnum(const FValueOrBBKey_Enum & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159538)

<a id="sym-1159550"></a>

## UValueOrBBKeyBlueprintUtility::GetFloat

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 35 · prototype

```
float UValueOrBBKeyBlueprintUtility::GetFloat(const FValueOrBBKey_Float & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159539)

<a id="sym-1159551"></a>

## UValueOrBBKeyBlueprintUtility::GetInt32

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 38 · prototype

```
int32 UValueOrBBKeyBlueprintUtility::GetInt32(const FValueOrBBKey_Int32 & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159540)

<a id="sym-1159552"></a>

## UValueOrBBKeyBlueprintUtility::GetName

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 41 · prototype

```
FName UValueOrBBKeyBlueprintUtility::GetName(const FValueOrBBKey_Name & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159541)

<a id="sym-1159553"></a>

## UValueOrBBKeyBlueprintUtility::GetString

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 44 · prototype

```
FString UValueOrBBKeyBlueprintUtility::GetString(const FValueOrBBKey_String & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159542)

<a id="sym-1159554"></a>

## UValueOrBBKeyBlueprintUtility::GetObject

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 47 · prototype

```
UObject * UValueOrBBKeyBlueprintUtility::GetObject(const FValueOrBBKey_Object & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159543)

<a id="sym-1159555"></a>

## UValueOrBBKeyBlueprintUtility::GetRotator

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 50 · prototype

```
FRotator UValueOrBBKeyBlueprintUtility::GetRotator(const FValueOrBBKey_Rotator & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159544)

<a id="sym-1159556"></a>

## UValueOrBBKeyBlueprintUtility::GetVector

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 53 · prototype

```
FVector UValueOrBBKeyBlueprintUtility::GetVector(const FValueOrBBKey_Vector & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159545)

<a id="sym-1159557"></a>

## UValueOrBBKeyBlueprintUtility::GetStruct

Source/Runtime/AIModule/Private/BehaviorTree/ValueOrBBKeyBlueprintUtility.h, строка 56 · prototype

```
FInstancedStruct UValueOrBBKeyBlueprintUtility::GetStruct(const FValueOrBBKey_Struct & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159546)

<a id="sym-1159558"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAIBlueprint,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1159559"></a>

## UAIAsyncTaskBlueprintProxy::UAIAsyncTaskBlueprintProxy

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 32 · function

```
UAIAsyncTaskBlueprintProxy::UAIAsyncTaskBlueprintProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–45

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в MyWorld значение Cast<UWorld>(GetOuter())
36 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
38   Вызывает SetFlags(RF_StrongRefOnFrame)
39   Объявляет — UAISystem* const AISystem = UAISystem::GetCurrentSafe(MyWorld.Get());
40   Если (AISystem)
42     Вызывает AISystem->AddReferenceFromProxyObject(this)
```

<a id="sym-1159560"></a>

## UAIAsyncTaskBlueprintProxy::OnMoveCompleted

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 47 · function

```
void UAIAsyncTaskBlueprintProxy::OnMoveCompleted(FAIRequestID RequestID,EPathFollowingResult::Type MovementResult)
```

AST · строки 47–68

```
49 Если (RequestID.IsEquivalent(MoveRequestId) && AIController.IsValid(true))
51   Вызывает AIController->ReceiveMoveCompleted.RemoveDynamic(this, &UAIAsyncTaskBlueprintProxy::OnMoveCompleted)
53   Если (MovementResult == EPathFollowingResult::Success)
55     Вызывает OnSuccess.Broadcast(MovementResult)
57   Иначе
59     Вызывает OnFail.Broadcast(MovementResult)
62   Объявляет — UAISystem* const AISystem = UAISystem::GetCurrentSafe(MyWorld.Get());
63   Если (AISystem)
65     Вызывает AISystem->RemoveReferenceToProxyObject(this)
```

<a id="sym-1159561"></a>

## UAIAsyncTaskBlueprintProxy::OnNoPath

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 70 · function

```
void UAIAsyncTaskBlueprintProxy::OnNoPath()
```

AST · строки 70–78

```
72 Вызывает OnFail.Broadcast(EPathFollowingResult::Aborted)
73 Объявляет — UAISystem* const AISystem = UAISystem::GetCurrentSafe(MyWorld.Get());
74 Если (AISystem)
76   Вызывает AISystem->RemoveReferenceToProxyObject(this)
```

<a id="sym-1159562"></a>

## UAIAsyncTaskBlueprintProxy::OnAtGoal

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 80 · function

```
void UAIAsyncTaskBlueprintProxy::OnAtGoal()
```

AST · строки 80–88

```
82 Вызывает OnSuccess.Broadcast(EPathFollowingResult::Success)
83 Объявляет — UAISystem* const AISystem = UAISystem::GetCurrentSafe(MyWorld.Get());
84 Если (AISystem)
86   Вызывает AISystem->RemoveReferenceToProxyObject(this)
```

<a id="sym-1159563"></a>

## UAIAsyncTaskBlueprintProxy::BeginDestroy

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 90 · function

```
void UAIAsyncTaskBlueprintProxy::BeginDestroy()
```

AST · строки 90–98

```
92 Объявляет — UAISystem* const AISystem = UAISystem::GetCurrentSafe(MyWorld.Get());
93 Если (AISystem)
95   Вызывает AISystem->RemoveReferenceToProxyObject(this)
97 Вызывает Super::BeginDestroy()
```

<a id="sym-1159564"></a>

## UAIBlueprintHelperLibrary::UAIBlueprintHelperLibrary

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 104 · function

```
UAIBlueprintHelperLibrary::UAIBlueprintHelperLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 104–107

```
105 Инициализирует — : Super(ObjectInitializer)
106 Пустое тело функции.
```

<a id="sym-1159565"></a>

## UAIBlueprintHelperLibrary::CreateMoveToProxyObject

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 109 · function

```
UAIAsyncTaskBlueprintProxy * UAIBlueprintHelperLibrary::CreateMoveToProxyObject(UObject * WorldContextObject,APawn * Pawn,FVector Destination,AActor * TargetActor,float AcceptanceRadius,bool bStopOnOverlap)
```

AST · строки 109–205

```
111 Если (!ensureMsgf(WorldContextObject == nullptr || IsValid(WorldContextObject), TEXT("Unusable WorldContextObject pointer provided (i.e., garbage)")))
113   Возвращает nullptr
116 Если (!ensureMsgf(Pawn == nullptr || IsValid(Pawn), TEXT("Unusable Pawn pointer provided (i.e., garbage)")))
118   Возвращает nullptr
121 Если (WorldContextObject == nullptr)
123   Если (Pawn != nullptr)
125     Записывает в WorldContextObject значение Pawn
127   Иначе
129     Вызывает UE_LOGF(LogAIBlueprint, Warning, "Empty (None) world context as well as Pawn passed in while trying to create a MoveTo proxy")
130     Возвращает nullptr
134 Если (Pawn == nullptr)
137   Объявляет — AAIController* AsController = Cast<AAIController>(WorldContextObject);
138   Если (AsController)
140     Записывает в Pawn значение AsController->GetPawn()
144 Если (Pawn == nullptr || !ensureMsgf(IsValid(Pawn), TEXT("Unusable Pawn pointer fetched from AIController (i.e., garbage)")))
147   Возвращает nullptr
150 Объявляет — UAIAsyncTaskBlueprintProxy* MyObj = nullptr;
158 Объявляет — const TWeakObjectPtr WeakAIController = Cast<AAIController>(Pawn->GetController());
159 Объявляет — const TStrongObjectPtr<AAIController> AIController = WeakAIController.Pin();
160 Если (AIController != nullptr)
162   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
163   Если (World == nullptr)
165     Возвращает nullptr
168   Записывает в MyObj значение NewObject<UAIAsyncTaskBlueprintProxy>(World)
170   Объявляет — FAIMoveRequest MoveReq;
171   Вызывает MoveReq.SetUsePathfinding(true)
172   Вызывает MoveReq.SetAcceptanceRadius(AcceptanceRadius)
173   Вызывает MoveReq.SetReachTestIncludesAgentRadius(bStopOnOverlap)
174   Если (TargetActor)
176     Вызывает MoveReq.SetGoalActor(TargetActor)
178   Иначе
180     Вызывает MoveReq.SetGoalLocation(Destination)
182   Вызывает MoveReq.SetNavigationFilter(AIController->GetDefaultNavigationFilterClass())
183   Вызывает MoveReq.SetCanStrafe(AIController->bAllowStrafe)
185   Объявляет — const FPathFollowingRequestResult ResultData = AIController->MoveTo(MoveReq);
186   Выбор ветви — switch (ResultData.Code)
188     Ветка EPathFollowingRequestResult::RequestSuccessful
189       Записывает в MyObj->AIController значение WeakAIController
190       Вызывает MyObj->AIController->ReceiveMoveCompleted.AddDynamic(MyObj, &UAIAsyncTaskBlueprintProxy::OnMoveCompleted)
191       Записывает в MyObj->MoveRequestId значение ResultData.MoveId
192       Выходит из ближайшего цикла или switch — break;
194     Ветка EPathFollowingRequestResult::AlreadyAtGoal
195       Вызывает World->GetTimerManager().SetTimer(MyObj->TimerHandle_OnInstantFinish, MyObj, &UAIAsyncTaskBlueprintProxy::OnAtGoal, 0.1f, false)
196       Выходит из ближайшего цикла или switch — break;
198     Ветка EPathFollowingRequestResult::Failed
199     Ветка default
200       Вызывает World->GetTimerManager().SetTimer(MyObj->TimerHandle_OnInstantFinish, MyObj, &UAIAsyncTaskBlueprintProxy::OnNoPath, 0.1f, false)
201       Выходит из ближайшего цикла или switch — break;
204 Возвращает MyObj
```

<a id="sym-1159566"></a>

## UAIBlueprintHelperLibrary::SendAIMessage

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 207 · function

```
void UAIBlueprintHelperLibrary::SendAIMessage(APawn * Target,FName Message,UObject * MessageSource,bool bSuccess)
```

AST · строки 207–210

```
209 Вызывает FAIMessage::Send(Target, FAIMessage(Message, MessageSource, bSuccess))
```

<a id="sym-1159567"></a>

## UAIBlueprintHelperLibrary::SpawnAIFromClass

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 212 · function

```
APawn * UAIBlueprintHelperLibrary::SpawnAIFromClass(UObject * WorldContextObject,TSubclassOf<APawn> PawnClass,UBehaviorTree * BehaviorTree,FVector Location,FRotator Rotation,bool bNoCollisionFail,AActor * Owner)
```

AST · строки 212–245

```
214 Объявляет — APawn* NewPawn = NULL;
216 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
217 Если (World && *PawnClass)
219   Объявляет — FActorSpawnParameters ActorSpawnParams;
220   Записывает в ActorSpawnParams.Owner значение Owner
221   Записывает в ActorSpawnParams.SpawnCollisionHandlingOverride значение bNoCollisionFail ? ESpawnActorCollisionHandlingMethod::AlwaysSpawn : ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding
223   Записывает в NewPawn значение World->SpawnActor<APawn>(*PawnClass, Location, Rotation, ActorSpawnParams)
225   Если (NewPawn != NULL)
227     Если (NewPawn->GetController() == NULL)
229       Вызывает NewPawn->SpawnDefaultController()
232     Если (BehaviorTree != NULL)
234       Объявляет — AAIController* AIController = Cast<AAIController>(NewPawn->GetController());
236       Если (AIController != NULL)
238         Вызывает AIController->RunBehaviorTree(BehaviorTree)
244 Возвращает NewPawn
```

<a id="sym-1159568"></a>

## UAIBlueprintHelperLibrary::GetAIController

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 247 · function

```
AAIController * UAIBlueprintHelperLibrary::GetAIController(AActor * ControlledActor)
```

AST · строки 247–255

```
249 Объявляет — APawn* AsPawn = Cast<APawn>(ControlledActor);
250 Если (AsPawn != nullptr)
252   Возвращает Cast<AAIController>(AsPawn->GetController())
254 Возвращает Cast<AAIController>(ControlledActor)
```

<a id="sym-1159569"></a>

## UAIBlueprintHelperLibrary::GetBlackboard

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 257 · function

```
UBlackboardComponent * UAIBlueprintHelperLibrary::GetBlackboard(AActor * Target)
```

AST · строки 257–276

```
259 Объявляет — UBlackboardComponent* BlackboardComp = nullptr;
261 Если (Target != nullptr)
263   Объявляет — APawn* TargetPawn = Cast<APawn>(Target);
264   Если (TargetPawn && TargetPawn->GetController())
266     Записывает в BlackboardComp значение TargetPawn->GetController()->FindComponentByClass<UBlackboardComponent>()
269   Если (BlackboardComp == nullptr)
271     Записывает в BlackboardComp значение Target->FindComponentByClass<UBlackboardComponent>()
275 Возвращает BlackboardComp
```

<a id="sym-1159570"></a>

## UAIBlueprintHelperLibrary::LockAIResourcesWithAnimation

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 278 · function

```
void UAIBlueprintHelperLibrary::LockAIResourcesWithAnimation(UAnimInstance * AnimInstance,bool bLockMovement,bool LockAILogic)
```

AST · строки 278–301

```
280 Если (AnimInstance == NULL)
282   Завершает вызов без значения
285 Объявляет — APawn* PawnOwner = AnimInstance->TryGetPawnOwner();
286 Если (PawnOwner)
288   Объявляет — AAIController* OwningAI = Cast<AAIController>(PawnOwner->GetController());
289   Если (OwningAI)
291     Если (bLockMovement && OwningAI->GetPathFollowingComponent())
293       Вызывает OwningAI->GetPathFollowingComponent()->LockResource(EAIRequestPriority::HardScript)
295     Если (LockAILogic && OwningAI->BrainComponent)
297       Вызывает OwningAI->BrainComponent->LockResource(EAIRequestPriority::HardScript)
```

<a id="sym-1159571"></a>

## UAIBlueprintHelperLibrary::UnlockAIResourcesWithAnimation

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 303 · function

```
void UAIBlueprintHelperLibrary::UnlockAIResourcesWithAnimation(UAnimInstance * AnimInstance,bool bUnlockMovement,bool UnlockAILogic)
```

AST · строки 303–326

```
305 Если (AnimInstance == NULL)
307   Завершает вызов без значения
310 Объявляет — APawn* PawnOwner = AnimInstance->TryGetPawnOwner();
311 Если (PawnOwner)
313   Объявляет — AAIController* OwningAI = Cast<AAIController>(PawnOwner->GetController());
314   Если (OwningAI)
316     Если (bUnlockMovement && OwningAI->GetPathFollowingComponent())
318       Вызывает OwningAI->GetPathFollowingComponent()->ClearResourceLock(EAIRequestPriority::HardScript)
320     Если (UnlockAILogic && OwningAI->BrainComponent)
322       Вызывает OwningAI->BrainComponent->ClearResourceLock(EAIRequestPriority::HardScript)
```

<a id="sym-1159572"></a>

## UAIBlueprintHelperLibrary::IsValidAILocation

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 328 · function

```
bool UAIBlueprintHelperLibrary::IsValidAILocation(FVector Location)
```

Возвращает результат FAISystem::IsValidLocation с аргументами Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает FAISystem::IsValidLocation(Location)
```

<a id="sym-1159573"></a>

## UAIBlueprintHelperLibrary::IsValidAIDirection

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 333 · function

```
bool UAIBlueprintHelperLibrary::IsValidAIDirection(FVector DirectionVector)
```

Возвращает результат FAISystem::IsValidDirection с аргументами DirectionVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает FAISystem::IsValidDirection(DirectionVector)
```

<a id="sym-1159574"></a>

## UAIBlueprintHelperLibrary::IsValidAIRotation

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 338 · function

```
bool UAIBlueprintHelperLibrary::IsValidAIRotation(FRotator Rotation)
```

Возвращает результат FAISystem::IsValidRotation с аргументами Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FAISystem::IsValidRotation(Rotation)
```

<a id="sym-1159575"></a>

## UAIBlueprintHelperLibrary::GetCurrentPath

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 343 · function

```
UNavigationPath * UAIBlueprintHelperLibrary::GetCurrentPath(AController * Controller)
```

AST · строки 343–373

```
345 Объявляет — UNavigationPath* ResultPath = nullptr;
346 Если (Controller)
348   Объявляет — AAIController* AIController = Cast<AAIController>(Controller);
349   Объявляет — UPathFollowingComponent* PFComp = nullptr;
350   Если (AIController)
352     Записывает в PFComp значение AIController->GetPathFollowingComponent()
354   Иначе
357     Записывает в PFComp значение Controller->FindComponentByClass<UPathFollowingComponent>()
360   Если (PFComp != nullptr)
362     Объявляет — const FNavPathSharedPtr Path = PFComp->GetPath();
363     Если (Path.IsValid())
366       Записывает в ResultPath значение NewObject<UNavigationPath>()
367       Вызывает ResultPath->SetPath(Path)
372 Возвращает ResultPath
```

<a id="sym-1159576"></a>

## UAIBlueprintHelperLibrary::GetCurrentPathPoints

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 375 · function

```
const TArray<FVector> UAIBlueprintHelperLibrary::GetCurrentPathPoints(AController * Controller)
```

AST · строки 375–389

```
377 Объявляет — TArray<FVector> PathPoints;
379 Объявляет — const UPathFollowingComponent* PFComp = GetPathComp(Controller);
380 Если (PFComp && PFComp->GetPath().IsValid())
382   Вызывает PathPoints.Reserve(PFComp->GetPath()->GetPathPoints().Num())
383   Перебор — for (const FNavPathPoint& NavPathPoint : PFComp->GetPath()->GetPathPoints())
385     Вызывает PathPoints.Add(NavPathPoint.Location)
388 Возвращает PathPoints
```

<a id="sym-1159577"></a>

## UAIBlueprintHelperLibrary::GetPathComp

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 391 · function

```
UPathFollowingComponent * UAIBlueprintHelperLibrary::GetPathComp(const AController * Controller)
```

AST · строки 391–408

```
393 Если (Controller)
395   Объявляет — UPathFollowingComponent* PFComp = nullptr;
396   Объявляет — const AAIController* AIController = Cast<AAIController>(Controller);
397   Если (AIController)
399     Возвращает AIController->GetPathFollowingComponent()
401   Иначе
404     Возвращает Controller->FindComponentByClass<UPathFollowingComponent>()
407 Возвращает nullptr
```

<a id="sym-1159578"></a>

## UAIBlueprintHelperLibrary::GetCurrentPathIndex

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 410 · function

```
int32 UAIBlueprintHelperLibrary::GetCurrentPathIndex(const AController * Controller)
```

AST · строки 410–414

```
412 Объявляет — const UPathFollowingComponent* PFComp = GetPathComp(Controller);
413 Возвращает PFComp ? static_cast<int32>(PFComp->GetCurrentPathIndex()) : INDEX_NONE
```

<a id="sym-1159579"></a>

## UAIBlueprintHelperLibrary::GetNextNavLinkIndex

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 416 · function

```
int32 UAIBlueprintHelperLibrary::GetNextNavLinkIndex(const AController * Controller)
```

AST · строки 416–435

```
418 Если (const UPathFollowingComponent* PFComp = GetPathComp(Controller))
420   Объявляет — const FNavPathSharedPtr Path = PFComp->GetPath();
421   Если (Path.IsValid())
423     Объявляет — const TArray<FNavPathPoint>& PathPoints = Path->GetPathPoints();
424     Цикл — for (int32 i = PFComp->GetCurrentPathIndex(); i < PathPoints.Num(); ++i)
426       Если (FNavMeshNodeFlags(PathPoints[i].Flags).IsNavLink())
428         Возвращает i
434 Возвращает INDEX_NONE
```

<a id="sym-1159580"></a>

## __anon55e0e54a0111::InitNavigationControl

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 439 · function

```
UPathFollowingComponent * __anon55e0e54a0111::InitNavigationControl(AController & Controller)
```

AST · строки 439–460

```
441 Объявляет — AAIController* AsAIController = Cast<AAIController>(&Controller);
442 Объявляет — UPathFollowingComponent* PathFollowingComp = nullptr;
444 Если (AsAIController)
446   Записывает в PathFollowingComp значение AsAIController->GetPathFollowingComponent()
448 Иначе
450   Записывает в PathFollowingComp значение Controller.FindComponentByClass<UPathFollowingComponent>()
451   Если (PathFollowingComp == nullptr)
453     Записывает в PathFollowingComp значение NewObject<UPathFollowingComponent>(&Controller)
454     Вызывает PathFollowingComp->RegisterComponentWithWorld(Controller.GetWorld())
455     Вызывает PathFollowingComp->Initialize()
459 Возвращает PathFollowingComp
```

<a id="sym-1159581"></a>

## UAIBlueprintHelperLibrary::SimpleMoveToActor

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 463 · function

```
void UAIBlueprintHelperLibrary::SimpleMoveToActor(AController * Controller,const AActor * Goal)
```

AST · строки 463–525

```
465 Объявляет — UNavigationSystemV1* NavSys = Controller ? FNavigationSystem::GetCurrent<UNavigationSystemV1>(Controller->GetWorld()) : nullptr;
466 Если (NavSys == nullptr || Goal == nullptr || Controller == nullptr || Controller->GetPawn() == nullptr)
468   Вызывает UE_LOGF(LogNavigation, Warning, "UNavigationSystemV1::SimpleMoveToActor called for NavSys:%ls Controller:%ls controlling Pawn:%ls with goal actor %ls (if any of these is None then there's your problem", *GetNameSafe(NavSys), *GetNameSafe(Controller), Controller ? *GetNameSafe(Controller->GetPawn()) : TEXT("NULL"), *GetNameSafe(Goal))
470   Завершает вызов без значения
473 Объявляет — UPathFollowingComponent* PFollowComp = InitNavigationControl(*Controller);
475 Если (PFollowComp == nullptr)
477   Вызывает FMessageLog("PIE").Warning(FText::Format( LOCTEXT("SimpleMoveErrorNoComp", "SimpleMove failed for {0}: missing components"), FText::FromName(Controller->GetFName()) ))
481   Завершает вызов без значения
484 Если (!PFollowComp->IsPathFollowingAllowed())
486   Вызывает FMessageLog("PIE").Warning(FText::Format( LOCTEXT("SimpleMoveErrorMovement", "SimpleMove failed for {0}: movement not allowed"), FText::FromName(Controller->GetFName()) ))
490   Завершает вызов без значения
493 Объявляет — const bool bAlreadyAtGoal = PFollowComp->HasReached(*Goal, EPathFollowingReachMode::OverlapAgentAndGoal);
496 Если (PFollowComp->GetStatus() != EPathFollowingStatus::Idle)
498   Вызывает PFollowComp->AbortMove(*NavSys, FPathFollowingResultFlags::ForcedScript | FPathFollowingResultFlags::NewRequest , FAIRequestID::AnyRequest, bAlreadyAtGoal ? EPathFollowingVelocityMode::Reset : EPathFollowingVelocityMode::Keep)
502 Если (bAlreadyAtGoal)
504   Вызывает PFollowComp->RequestMoveWithImmediateFinish(EPathFollowingResult::Success)
506 Иначе
508   Объявляет — const FVector AgentNavLocation = Controller->GetNavAgentLocation();
509   Объявляет — const ANavigationData* NavData = NavSys->GetNavDataForProps(Controller->GetNavAgentPropertiesRef(), AgentNavLocation);
510   Если (NavData)
512     Объявляет — FPathFindingQuery Query(Controller, *NavData, AgentNavLocation, Goal->GetActorLocation());
513     Объявляет — FPathFindingResult Result = NavSys->FindPathSync(Query);
514     Если (Result.IsSuccessful())
516       Вызывает Result.Path->SetGoalActorObservation(*Goal, 100.0f)
517       Вызывает PFollowComp->RequestMove(FAIMoveRequest(Goal), Result.Path)
519     Иначе
519       Если (PFollowComp->GetStatus() != EPathFollowingStatus::Idle)
521         Вызывает PFollowComp->RequestMoveWithImmediateFinish(EPathFollowingResult::Invalid)
```

<a id="sym-1159582"></a>

## UAIBlueprintHelperLibrary::SimpleMoveToLocation

Source/Runtime/AIModule/Private/Blueprint/AIBlueprintHelperLibrary.cpp, строка 527 · function

```
void UAIBlueprintHelperLibrary::SimpleMoveToLocation(AController * Controller,const FVector & GoalLocation)
```

AST · строки 527–594

```
529 Объявляет — UNavigationSystemV1* NavSys = Controller ? FNavigationSystem::GetCurrent<UNavigationSystemV1>(Controller->GetWorld()) : nullptr;
530 Если (NavSys == nullptr || Controller == nullptr || Controller->GetPawn() == nullptr)
532   Вызывает UE_LOGF(LogNavigation, Warning, "UNavigationSystemV1::SimpleMoveToActor called for NavSys:%ls Controller:%ls controlling Pawn:%ls (if any of these is None then there's your problem", *GetNameSafe(NavSys), *GetNameSafe(Controller), Controller ? *GetNameSafe(Controller->GetPawn()) : TEXT("NULL"))
534   Завершает вызов без значения
537 Объявляет — UPathFollowingComponent* PFollowComp = InitNavigationControl(*Controller);
539 Если (PFollowComp == nullptr)
541   Вызывает FMessageLog("PIE").Warning(FText::Format( LOCTEXT("SimpleMoveErrorNoComp", "SimpleMove failed for {0}: missing components"), FText::FromName(Controller->GetFName()) ))
545   Завершает вызов без значения
548 Если (!PFollowComp->IsPathFollowingAllowed())
550   Вызывает FMessageLog("PIE").Warning(FText::Format( LOCTEXT("SimpleMoveErrorMovement", "SimpleMove failed for {0}: movement not allowed"), FText::FromName(Controller->GetFName()) ))
554   Завершает вызов без значения
557 Объявляет — const bool bAlreadyAtGoal = PFollowComp->HasReached(GoalLocation, EPathFollowingReachMode::OverlapAgent);
560 Если (PFollowComp->GetStatus() != EPathFollowingStatus::Idle)
562   Вызывает PFollowComp->AbortMove(*NavSys, FPathFollowingResultFlags::ForcedScript | FPathFollowingResultFlags::NewRequest , FAIRequestID::AnyRequest, bAlreadyAtGoal ? EPathFollowingVelocityMode::Reset : EPathFollowingVelocityMode::Keep)
567 Если (PFollowComp->GetStatus() != EPathFollowingStatus::Idle)
569   Вызывает PFollowComp->AbortMove(*NavSys, FPathFollowingResultFlags::ForcedScript | FPathFollowingResultFlags::NewRequest)
572 Если (bAlreadyAtGoal)
574   Вызывает PFollowComp->RequestMoveWithImmediateFinish(EPathFollowingResult::Success)
576 Иначе
578   Объявляет — const FVector AgentNavLocation = Controller->GetNavAgentLocation();
579   Объявляет — const ANavigationData* NavData = NavSys->GetNavDataForProps(Controller->GetNavAgentPropertiesRef(), AgentNavLocation);
580   Если (NavData)
582     Объявляет — FPathFindingQuery Query(Controller, *NavData, AgentNavLocation, GoalLocation);
583     Объявляет — FPathFindingResult Result = NavSys->FindPathSync(Query);
584     Если (Result.IsSuccessful())
586       Вызывает PFollowComp->RequestMove(FAIMoveRequest(GoalLocation), Result.Path)
588     Иначе
588       Если (PFollowComp->GetStatus() != EPathFollowingStatus::Idle)
590         Вызывает PFollowComp->RequestMoveWithImmediateFinish(EPathFollowingResult::Invalid)
```

<a id="sym-1159583"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogBrain)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1159584"></a>

## FindBrainComponentHelper

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 23 · function

```
UBrainComponent * FindBrainComponentHelper(const AController * Controller)
```

AST · строки 23–26

```
25 Возвращает Controller ? Controller->FindComponentByClass<UBrainComponent>() : NULL
```

<a id="sym-1159585"></a>

## FindBrainComponentHelper

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 28 · function

```
UBrainComponent * FindBrainComponentHelper(const APawn * Pawn)
```

AST · строки 28–48

```
30 Если (Pawn == NULL)
32   Возвращает NULL
35 Объявляет — UBrainComponent* Comp = NULL;
37 Если (Pawn->GetController())
39   Записывает в Comp значение FindBrainComponentHelper(Pawn->GetController())
42 Если (Pawn && Comp == NULL)
44   Записывает в Comp значение Pawn->FindComponentByClass<UBrainComponent>()
47 Возвращает Comp
```

<a id="sym-1159586"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 50 · function

```
void FAIMessage::Send(AController * Controller,const FAIMessage & Message)
```

AST · строки 50–54

```
52 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Controller);
53 Вызывает Send(BrainComp, Message)
```

<a id="sym-1159587"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 56 · function

```
void FAIMessage::Send(APawn * Pawn,const FAIMessage & Message)
```

AST · строки 56–60

```
58 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Pawn);
59 Вызывает Send(BrainComp, Message)
```

<a id="sym-1159588"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 62 · function

```
void FAIMessage::Send(UBrainComponent * BrainComp,const FAIMessage & Message)
```

AST · строки 62–68

```
64 Если (BrainComp)
66   Вызывает BrainComp->HandleMessage(Message)
```

<a id="sym-1159589"></a>

## FAIMessage::Broadcast

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 70 · function

```
void FAIMessage::Broadcast(UObject * WorldContextObject,const FAIMessage & Message)
```

AST · строки 70–80

```
72 Объявляет — UWorld* MyWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
73 Если (MyWorld)
75   Цикл — for (FConstControllerIterator It = MyWorld->GetControllerIterator(); It; ++It)
77     Вызывает FAIMessage::Send(It->Get(), Message)
```

<a id="sym-1159590"></a>

## FAIMessageObserver::FAIMessageObserver

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 82 · function

```
FAIMessageObserver::FAIMessageObserver()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1159591"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 86 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(AController * Controller,FName MessageType,FOnAIMessage const & Delegate)
```

AST · строки 86–90

```
88 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Controller);
89 Возвращает Create(BrainComp, MessageType, Delegate)
```

<a id="sym-1159592"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 92 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(AController * Controller,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

AST · строки 92–96

```
94 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Controller);
95 Возвращает Create(BrainComp, MessageType, MessageID, Delegate)
```

<a id="sym-1159593"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 98 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(APawn * Pawn,FName MessageType,FOnAIMessage const & Delegate)
```

AST · строки 98–102

```
100 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Pawn);
101 Возвращает Create(BrainComp, MessageType, Delegate)
```

<a id="sym-1159594"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 104 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(APawn * Pawn,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

AST · строки 104–108

```
106 Объявляет — UBrainComponent* BrainComp = FindBrainComponentHelper(Pawn);
107 Возвращает Create(BrainComp, MessageType, MessageID, Delegate)
```

<a id="sym-1159595"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 110 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(UBrainComponent * BrainComp,FName MessageType,FOnAIMessage const & Delegate)
```

AST · строки 110–125

```
112 Объявляет — FAIMessageObserverHandle ObserverHandle;
113 Если (BrainComp)
115   Объявляет — FAIMessageObserver* NewObserver = new FAIMessageObserver();
116   Записывает в NewObserver->MessageType значение MessageType
117   Записывает в NewObserver->bFilterByID значение false
118   Записывает в NewObserver->ObserverDelegate значение Delegate
119   Вызывает NewObserver->Register(BrainComp)
121   Записывает в ObserverHandle значение MakeShareable(NewObserver)
124 Возвращает ObserverHandle
```

<a id="sym-1159596"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 127 · function

```
FAIMessageObserverHandle FAIMessageObserver::Create(UBrainComponent * BrainComp,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

AST · строки 127–143

```
129 Объявляет — FAIMessageObserverHandle ObserverHandle;
130 Если (BrainComp)
132   Объявляет — FAIMessageObserver* NewObserver = new FAIMessageObserver();
133   Записывает в NewObserver->MessageType значение MessageType
134   Записывает в NewObserver->MessageID значение MessageID
135   Записывает в NewObserver->bFilterByID значение true
136   Записывает в NewObserver->ObserverDelegate значение Delegate
137   Вызывает NewObserver->Register(BrainComp)
139   Записывает в ObserverHandle значение MakeShareable(NewObserver)
142 Возвращает ObserverHandle
```

<a id="sym-1159597"></a>

## FAIMessageObserver::~FAIMessageObserver

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 145 · function

```
FAIMessageObserver::~FAIMessageObserver()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Unregister()
```

<a id="sym-1159598"></a>

## FAIMessageObserver::Register

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 150 · function

```
void FAIMessageObserver::Register(UBrainComponent * OwnerComp)
```

AST · строки 150–154

```
152 Вызывает OwnerComp->MessageObservers.Add(this)
153 Записывает в Owner значение OwnerComp
```

<a id="sym-1159599"></a>

## FAIMessageObserver::Unregister

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 156 · function

```
void FAIMessageObserver::Unregister()
```

AST · строки 156–163

```
158 Объявляет — UBrainComponent* OwnerComp = Owner.Get();
159 Если (OwnerComp)
161   Вызывает OwnerComp->MessageObservers.RemoveSingle(this)
```

<a id="sym-1159600"></a>

## FAIMessageObserver::OnMessage

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 165 · function

```
void FAIMessageObserver::OnMessage(const FAIMessage & Message)
```

AST · строки 165–174

```
167 Если (Message.MessageName == MessageType)
169   Если (!bFilterByID || Message.RequestID.IsEquivalent(MessageID))
171     Вызывает ObserverDelegate.ExecuteIfBound(Owner.Get(), Message)
```

<a id="sym-1159601"></a>

## FAIMessageObserver::DescribeObservedMessage

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 176 · function

```
FString FAIMessageObserver::DescribeObservedMessage() const
```

AST · строки 176–186

```
178 Объявляет — FString Description = MessageType.ToString();
179 Если (bFilterByID)
181   Вызывает Description.AppendChar(TEXT(':'))
182   Вызывает Description.AppendInt(MessageID.GetID())
185 Возвращает Description
```

<a id="sym-1159602"></a>

## UBrainComponent::UBrainComponent

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 191 · function

```
UBrainComponent::UBrainComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 191–195

```
191 Инициализирует — : Super(ObjectInitializer)
193 Записывает в PrimaryComponentTick.bCanEverTick значение true
194 Записывает в bDoLogicRestartOnUnlock значение false
```

<a id="sym-1159603"></a>

## UBrainComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 198 · function

```
void UBrainComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 198–219

```
200 Объявляет — const static UEnum* PriorityEnum = StaticEnum<EAIRequestPriority::Type>();
202 Если (!IsValidChecked(this))
204   Завершает вызов без значения
207 Объявляет — FVisualLogStatusCategory StatusCategory;
208 Записывает в StatusCategory.Category значение FString::Printf(TEXT("Resource lock: %s"), *ResourceLock.GetLockPriorityName())
209 Цикл — for (int32 LockLevel = 0; LockLevel < int32(EAIRequestPriority::MAX); ++LockLevel)
211   Вызывает StatusCategory.Add(*PriorityEnum->GetNameStringByValue(LockLevel), ResourceLock.IsLockedBy(EAIRequestPriority::Type(LockLevel)) ? TEXT("Locked") : TEXT("Unlocked"))
213 Вызывает Snapshot->Status.Add(StatusCategory)
215 Если (BlackboardComp)
217   Вызывает BlackboardComp->DescribeSelfToVisLog(Snapshot)
```

<a id="sym-1159604"></a>

## UBrainComponent::LockResource

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 222 · function

```
void UBrainComponent::LockResource(EAIRequestPriority::Type LockSource)
```

AST · строки 222–230

```
224 Объявляет — const bool bWasLocked = ResourceLock.IsLocked();
225 Вызывает ResourceLock.SetLock(LockSource)
226 Если (bWasLocked == false)
228   Вызывает PauseLogic(FString::Printf(TEXT("Locking Resource with source %s"), *ResourceLock.GetLockPriorityName()))
```

<a id="sym-1159605"></a>

## UBrainComponent::ClearResourceLock

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 232 · function

```
void UBrainComponent::ClearResourceLock(EAIRequestPriority::Type LockSource)
```

AST · строки 232–240

```
234 Вызывает ResourceLock.ClearLock(LockSource)
236 Если (ResourceLock.IsLocked() == false)
238   Вызывает ResumeLogic(TEXT("unlocked"))
```

<a id="sym-1159606"></a>

## UBrainComponent::ForceUnlockResource

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 242 · function

```
void UBrainComponent::ForceUnlockResource()
```

AST · строки 242–246

```
244 Вызывает ResourceLock.ForceClearAllLocks()
245 Вызывает ResumeLogic(TEXT("unlocked: forced"))
```

<a id="sym-1159607"></a>

## UBrainComponent::IsResourceLocked

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 248 · function

```
bool UBrainComponent::IsResourceLocked() const
```

Возвращает результат ResourceLock.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает ResourceLock.IsLocked()
```

<a id="sym-1159608"></a>

## UBrainComponent::OnRegister

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 253 · function

```
void UBrainComponent::OnRegister()
```

AST · строки 253–258

```
255 Вызывает Super::OnRegister()
257 Записывает в AIOwner значение Cast<AAIController>(GetOwner())
```

<a id="sym-1159609"></a>

## UBrainComponent::InitializeComponent

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 260 · function

```
void UBrainComponent::InitializeComponent()
```

AST · строки 260–275

```
262 Вызывает Super::InitializeComponent()
266 Объявляет — AActor* Owner = GetOwner();
267 Если (Owner)
269   Записывает в BlackboardComp значение GetOwner()->FindComponentByClass<UBlackboardComponent>()
270   Если (BlackboardComp)
272     Вызывает BlackboardComp->CacheBrainComponent(*this)
```

<a id="sym-1159610"></a>

## UBrainComponent::TickComponent

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 277 · function

```
void UBrainComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 277–294

```
279 Если (MessagesToProcess.Num() > 0)
281   Объявляет — const int32 NumMessages = MessagesToProcess.Num();
282   Цикл — for (int32 Idx = 0; Idx < NumMessages; Idx++)
285     Объявляет — const FAIMessage MessageCopy(MessagesToProcess[Idx]);
287     Цикл — for (int32 ObserverIndex = 0; ObserverIndex < MessageObservers.Num(); ObserverIndex++)
289       Вызывает MessageObservers[ObserverIndex]->OnMessage(MessageCopy)
292   Вызывает MessagesToProcess.RemoveAt(0, NumMessages, EAllowShrinking::No)
```

<a id="sym-1159611"></a>

## UBrainComponent::CacheBlackboardComponent

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 296 · function

```
void UBrainComponent::CacheBlackboardComponent(UBlackboardComponent * BBComp)
```

AST · строки 296–302

```
298 Если (BBComp)
300   Записывает в BlackboardComp значение BBComp
```

<a id="sym-1159612"></a>

## UBrainComponent::HandleMessage

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 304 · function

```
void UBrainComponent::HandleMessage(const FAIMessage & Message)
```

Передаёт управление MessagesToProcess.Add с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает MessagesToProcess.Add(Message)
```

<a id="sym-1159613"></a>

## UBrainComponent::RequestLogicRestartOnUnlock

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 309 · function

```
void UBrainComponent::RequestLogicRestartOnUnlock()
```

AST · строки 309–316

```
311 Если (IsResourceLocked())
313   Вызывает UE_VLOG(GetOwner(), LogBrain, Log, TEXT("Scheduling Logic Restart on next braing unlocking"))
314   Записывает в bDoLogicRestartOnUnlock значение true
```

<a id="sym-1159614"></a>

## UBrainComponent::ResumeLogic

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 318 · function

```
EAILogicResuming::Type UBrainComponent::ResumeLogic(const FString & Reason)
```

AST · строки 318–331

```
320 Вызывает UE_VLOG(GetOwner(), LogBrain, Log, TEXT("Execution updates: RESUMED (%s)"), *Reason)
322 Если (bDoLogicRestartOnUnlock == true)
324   Записывает в bDoLogicRestartOnUnlock значение false
325   Вызывает RestartLogic()
327   Возвращает EAILogicResuming::RestartedInstead
330 Возвращает EAILogicResuming::Continue
```

<a id="sym-1159615"></a>

## UBrainComponent::StartLogic

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 333 · function

```
void UBrainComponent::StartLogic()
```

AST · строки 333–336

```
334 Пустое тело функции.
```

<a id="sym-1159616"></a>

## UBrainComponent::RestartLogic

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 338 · function

```
void UBrainComponent::RestartLogic()
```

AST · строки 338–341

```
339 Пустое тело функции.
```

<a id="sym-1159617"></a>

## UBrainComponent::StopLogic

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 343 · function

```
void UBrainComponent::StopLogic(const FString & Reason)
```

AST · строки 343–346

```
344 Пустое тело функции.
```

<a id="sym-1159618"></a>

## UBrainComponent::IsRunning

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 348 · function

```
bool UBrainComponent::IsRunning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 348–351

```
350 Возвращает false
```

<a id="sym-1159619"></a>

## UBrainComponent::IsPaused

Source/Runtime/AIModule/Private/BrainComponent.cpp, строка 353 · function

```
bool UBrainComponent::IsPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 353–356

```
355 Возвращает false
```

<a id="sym-1159620"></a>

## FAIDataProviderValue::IsMatchingType

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 11 · function

```
bool FAIDataProviderValue::IsMatchingType(FProperty * PropType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–14

```
13 Возвращает true
```

<a id="sym-1159621"></a>

## FAIDataProviderValue::GetMatchingProperties

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 16 · function

```
void FAIDataProviderValue::GetMatchingProperties(TArray<FName> & MatchingProperties) const
```

AST · строки 16–33

```
18 Если (DataBinding)
20   Цикл — for (FProperty* Prop = DataBinding->GetClass()->PropertyLink; Prop; Prop = Prop->PropertyLinkNext)
22     Если (Prop->HasAnyPropertyFlags(CPF_Edit))
24       Переходит к следующей итерации — continue;
27     Если (IsMatchingType(Prop))
29       Вызывает MatchingProperties.Add(Prop->GetFName())
```

<a id="sym-1159622"></a>

## FAIDataProviderValue::BindData

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 35 · function

```
void FAIDataProviderValue::BindData(const UObject * Owner,int32 RequestId) const
```

AST · строки 35–51

```
37 Если (DataBinding && ensure(Owner))
39   Записывает в CachedProperty значение nullptr
40   Вызывает DataBinding->BindData(*Owner, RequestId)
41   Если (!DataField.IsNone())
43     Объявляет — FProperty* Prop = DataBinding->GetClass()->FindPropertyByName(DataField);
44     Если (ensureAlwaysMsgf(Prop != nullptr && IsMatchingType(Prop) , TEXT("We expect UEnvQueryNode::PostEditChangeProperty to prevent copying an incompatible provider value on top of an existing one.")))
47       Записывает в CachedProperty значение Prop
```

<a id="sym-1159623"></a>

## FAIDataProviderValue::ToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 53 · function

```
FString FAIDataProviderValue::ToString() const
```

AST · строки 53–56

```
55 Возвращает IsDynamic() ? DataBinding->ToString(DataField) : ValueToString()
```

<a id="sym-1159624"></a>

## FAIDataProviderValue::ValueToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 58 · function

```
FString FAIDataProviderValue::ValueToString() const
```

Возвращает результат TEXT с аргументами "??". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("??")
```

<a id="sym-1159625"></a>

## FAIDataProviderTypedValue::IsMatchingType

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 66 · function

```
bool FAIDataProviderTypedValue::IsMatchingType(FProperty * PropType) const
```

AST · строки 66–69

```
68 Возвращает PropType->GetClass() == PropertyType
```

<a id="sym-1159626"></a>

## FAIDataProviderTypedValue::Serialize

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 71 · function

```
bool FAIDataProviderTypedValue::Serialize(FArchive & Ar)
```

AST · строки 71–100

```
73 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
75 Объявляет — UScriptStruct* Struct = FAIDataProviderTypedValue::StaticStruct();
77 Если (Ar.IsLoading() || Ar.IsSaving())
79   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
82 Если (Ar.CustomVer(FCoreObjectVersion::GUID) >= FCoreObjectVersion::FProperties)
84   Операция — Ar << PropertyType
86 Иначе
86   Если (Ar.IsLoading())
88     Если (PropertyType_DEPRECATED)
90       Записывает в PropertyType значение FFieldClass::GetNameToFieldClassMap().FindRef(PropertyType_DEPRECATED->GetFName())
91       Записывает в PropertyType_DEPRECATED значение nullptr
93     Иначе
95       Записывает в PropertyType значение nullptr
99 Возвращает true
```

<a id="sym-1159627"></a>

## FAIDataProviderStructValue::IsMatchingType

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 105 · function

```
bool FAIDataProviderStructValue::IsMatchingType(FProperty * PropType) const
```

AST · строки 105–116

```
107 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(PropType);
108 Если (StructProp)
111   Объявляет — FString CPPType = StructProp->GetCPPType(nullptr, CPPF_None).Mid(8);
112   Возвращает CPPType == StructName
115 Возвращает false
```

<a id="sym-1159628"></a>

## FAIDataProviderIntValue::FAIDataProviderIntValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 121 · function

```
FAIDataProviderIntValue::FAIDataProviderIntValue()
```

AST · строки 121–125

```
122 Инициализирует — : DefaultValue(0)
124 Записывает в PropertyType значение FIntProperty::StaticClass()
```

<a id="sym-1159629"></a>

## FAIDataProviderIntValue::GetValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 127 · function

```
int32 FAIDataProviderIntValue::GetValue() const
```

AST · строки 127–131

```
129 Объявляет — int32* PropValue = GetRawValuePtr<int32>();
130 Возвращает PropValue ? *PropValue : DefaultValue
```

<a id="sym-1159630"></a>

## FAIDataProviderIntValue::ValueToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 133 · function

```
FString FAIDataProviderIntValue::ValueToString() const
```

AST · строки 133–136

```
135 Возвращает TTypeToString<int32>().ToSanitizedString(DefaultValue)
```

<a id="sym-1159631"></a>

## FAIDataProviderFloatValue::FAIDataProviderFloatValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 141 · function

```
FAIDataProviderFloatValue::FAIDataProviderFloatValue()
```

AST · строки 141–145

```
142 Инициализирует — : DefaultValue(0.0f)
144 Записывает в PropertyType значение FFloatProperty::StaticClass()
```

<a id="sym-1159632"></a>

## FAIDataProviderFloatValue::GetValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 147 · function

```
float FAIDataProviderFloatValue::GetValue() const
```

AST · строки 147–151

```
149 Объявляет — float* PropValue = GetRawValuePtr<float>();
150 Возвращает PropValue ? *PropValue : DefaultValue
```

<a id="sym-1159633"></a>

## FAIDataProviderFloatValue::ValueToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 153 · function

```
FString FAIDataProviderFloatValue::ValueToString() const
```

AST · строки 153–156

```
155 Возвращает TTypeToString<float>().ToSanitizedString(DefaultValue)
```

<a id="sym-1159634"></a>

## FAIDataProviderBoolValue::FAIDataProviderBoolValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 161 · function

```
FAIDataProviderBoolValue::FAIDataProviderBoolValue()
```

AST · строки 161–165

```
162 Инициализирует — : DefaultValue(false)
164 Записывает в PropertyType значение FBoolProperty::StaticClass()
```

<a id="sym-1159635"></a>

## FAIDataProviderBoolValue::GetValue

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 167 · function

```
bool FAIDataProviderBoolValue::GetValue() const
```

AST · строки 167–171

```
169 Объявляет — bool* PropValue = GetRawValuePtr<bool>();
170 Возвращает PropValue ? *PropValue : DefaultValue
```

<a id="sym-1159636"></a>

## FAIDataProviderBoolValue::ValueToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 173 · function

```
FString FAIDataProviderBoolValue::ValueToString() const
```

AST · строки 173–178

```
175 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
177 Возвращает DefaultValue ? CoreTexts.True.ToString() : CoreTexts.False.ToString()
```

<a id="sym-1159637"></a>

## UAIDataProvider::UAIDataProvider

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 183 · function

```
UAIDataProvider::UAIDataProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 183–185

```
183 Инициализирует — : Super(ObjectInitializer)
184 Пустое тело функции.
```

<a id="sym-1159638"></a>

## UAIDataProvider::BindData

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 187 · function

```
void UAIDataProvider::BindData(const UObject & Owner,int32 RequestId)
```

AST · строки 187–190

```
188 Пустое тело функции.
```

<a id="sym-1159639"></a>

## UAIDataProvider::ToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider.cpp, строка 192 · function

```
FString UAIDataProvider::ToString(FName PropName) const
```

AST · строки 192–205

```
194 Объявляет — FString ProviderName = GetClass()->GetName();
195 Объявляет — int32 SplitIdx = 0;
196 Объявляет — const bool bFound = ProviderName.FindChar(TEXT('_'), SplitIdx);
197 Если (bFound)
199   Вызывает ProviderName.MidInline(SplitIdx + 1, MAX_int32, EAllowShrinking::No)
202 Обновляет ProviderName операцией += с TEXT('.')
203 Обновляет ProviderName операцией += с PropName.ToString()
204 Возвращает ProviderName
```

<a id="sym-1159640"></a>

## UAIDataProvider_QueryParams::BindData

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider_QueryParams.cpp, строка 8 · function

```
void UAIDataProvider_QueryParams::BindData(const UObject & Owner,int32 RequestId)
```

AST · строки 8–27

```
10 Объявляет — UEnvQueryManager* QueryManager = UEnvQueryManager::GetCurrent(&Owner);
11 Если (QueryManager)
13   Записывает в FloatValue значение QueryManager->FindNamedParam(RequestId, ParamName)
16   Записывает в IntValue значение *((int32*)&FloatValue)
19   Записывает в BoolValue значение FloatValue > 0.f
21 Иначе
23   Записывает в IntValue значение 0
24   Записывает в FloatValue значение 0.0f
25   Записывает в BoolValue значение false
```

<a id="sym-1159641"></a>

## UAIDataProvider_QueryParams::ToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider_QueryParams.cpp, строка 29 · function

```
FString UAIDataProvider_QueryParams::ToString(FName PropName) const
```

AST · строки 29–32

```
31 Возвращает FString::Printf(TEXT("QueryParam.%s"), *ParamName.ToString())
```

<a id="sym-1159642"></a>

## UAIDataProvider_Random::UAIDataProvider_Random

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider_Random.cpp, строка 8 · function

```
UAIDataProvider_Random::UAIDataProvider_Random(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в Min значение 0.f
12 Записывает в Max значение 1.f
13 Записывает в bInteger значение false
```

<a id="sym-1159643"></a>

## UAIDataProvider_Random::BindData

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider_Random.cpp, строка 16 · function

```
void UAIDataProvider_Random::BindData(const UObject & Owner,int32 RequestId)
```

AST · строки 16–32

```
18 Объявляет — const float RandNumber = UAISystem::GetRandomStream().GetFraction();
19 Объявляет — const float ReturnValue = RandNumber * (Max - Min) + Min;
21 Записывает в IntValue значение FMath::RoundToInt(ReturnValue)
22 Записывает в BoolValue значение (IntValue != 0)
24 Если (bInteger)
26   Записывает в FloatValue значение float(IntValue)
28 Иначе
30   Записывает в FloatValue значение ReturnValue
```

<a id="sym-1159644"></a>

## UAIDataProvider_Random::ToString

Source/Runtime/AIModule/Private/DataProviders/AIDataProvider_Random.cpp, строка 34 · function

```
FString UAIDataProvider_Random::ToString(FName PropName) const
```

AST · строки 34–37

```
36 Возвращает FString::Printf(TEXT("Random number"))
```

<a id="sym-1159645"></a>

## ADetourCrowdAIController::ADetourCrowdAIController

Source/Runtime/AIModule/Private/DetourCrowdAIController.cpp, строка 8 · function

```
ADetourCrowdAIController::ADetourCrowdAIController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UCrowdFollowingComponent>(TEXT("PathFollowingComponent")))
10 Пустое тело функции.
```

<a id="sym-1159646"></a>

## __anon7a7966c60111::DoesImplementBPFunction

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.cpp, строка 14 · function

```
bool __anon7a7966c60111::DoesImplementBPFunction(FName FuncName,const UObject * Ob,const UClass * StopAtClass)
```

AST · строки 14–17

```
16 Возвращает (Ob->GetClass()->FindFunctionByName(FuncName)->GetOuter() != StopAtClass)
```

<a id="sym-1159647"></a>

## UEnvQueryContext_BlueprintBase::UEnvQueryContext_BlueprintBase

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.cpp, строка 20 · function

```
UEnvQueryContext_BlueprintBase::UEnvQueryContext_BlueprintBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–58

```
21 Инициализирует — : Super(ObjectInitializer), CallMode(UEnvQueryContext_BlueprintBase::InvalidCallMode)
23 Объявляет — UClass* StopAtClass = UEnvQueryContext_BlueprintBase::StaticClass();
24 Объявляет — bool bImplementsProvideSingleActor = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryContext_BlueprintBase, ProvideSingleActor), this, StopAtClass);
25 Объявляет — bool bImplementsProvideSingleLocation = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryContext_BlueprintBase, ProvideSingleLocation), this, StopAtClass);
26 Объявляет — bool bImplementsProvideActorSet = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryContext_BlueprintBase, ProvideActorsSet), this, StopAtClass);
27 Объявляет — bool bImplementsProvideLocationsSet = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryContext_BlueprintBase, ProvideLocationsSet), this, StopAtClass);
29 Объявляет — int32 ImplementationsCount = 0;
30 Если (bImplementsProvideSingleActor)
32   Операция — ++ImplementationsCount
33   Записывает в CallMode значение SingleActor
36 Если (bImplementsProvideSingleLocation)
38   Операция — ++ImplementationsCount
39   Записывает в CallMode значение SingleLocation
42 Если (bImplementsProvideActorSet)
44   Операция — ++ImplementationsCount
45   Записывает в CallMode значение ActorSet
48 Если (bImplementsProvideLocationsSet)
50   Операция — ++ImplementationsCount
51   Записывает в CallMode значение LocationSet
54 Если (ImplementationsCount != 1)
```

<a id="sym-1159648"></a>

## UEnvQueryContext_BlueprintBase::ProvideContext

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.cpp, строка 60 · function

```
void UEnvQueryContext_BlueprintBase::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

AST · строки 60–123

```
62 Объявляет — UObject* QuerierObject = QueryInstance.Owner.Get();
63 Если ((QuerierObject == nullptr) || (CallMode == InvalidCallMode))
65   Завершает вызов без значения
70 Объявляет — AActor* QuerierActor = Cast<AActor>(QuerierObject);
71 Выбор ветви — switch (CallMode)
73   Ветка SingleActor
75     Объявляет — AActor* ResultingActor = NULL;
76     Вызывает ProvideSingleActor(QuerierObject, QuerierActor, ResultingActor)
79     Если (ResultingActor)
81       Вызывает UEnvQueryItemType_Actor::SetContextHelper(ContextData, ResultingActor)
84     Выходит из ближайшего цикла или switch — break;
85   Ветка SingleLocation
87     Объявляет — FVector ResultingLocation = FAISystem::InvalidLocation;
88     Вызывает ProvideSingleLocation(QuerierObject, QuerierActor, ResultingLocation)
90     Если (FAISystem::IsValidLocation(ResultingLocation))
92       Вызывает UEnvQueryItemType_Point::SetContextHelper(ContextData, ResultingLocation)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка ActorSet
98     Объявляет — TArray<AActor*> ActorSet;
99     Вызывает ProvideActorsSet(QuerierObject, QuerierActor, ActorSet)
101     Вызывает ActorSet.Remove(nullptr)
102     Если (ActorSet.Num())
104       Вызывает UEnvQueryItemType_Actor::SetContextHelper(ContextData, ActorSet)
107     Выходит из ближайшего цикла или switch — break;
108   Ветка LocationSet
110     Объявляет — TArray<FVector> LocationSet;
111     Вызывает ProvideLocationsSet(QuerierObject, QuerierActor, LocationSet)
113     Вызывает LocationSet.RemoveAll([](const FVector& Element) { return !FAISystem::IsValidLocation(Element); })
114     Если (LocationSet.Num())
116       Вызывает UEnvQueryItemType_Point::SetContextHelper(ContextData, LocationSet)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка default
121     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1159649"></a>

## UEnvQueryContext_BlueprintBase::ProvideContext::__anon7a7966c60202

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.cpp, строка 113 · function

```
UEnvQueryContext_BlueprintBase::ProvideContext::__anon7a7966c60202(const FVector& Element)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Возвращает !FAISystem::IsValidLocation(Element)
```

<a id="sym-1159650"></a>

## UEnvQueryContext_BlueprintBase::GetWorld

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.cpp, строка 125 · function

```
UWorld * UEnvQueryContext_BlueprintBase::GetWorld() const
```

AST · строки 125–142

```
127 Вызывает check(GetOuter() != NULL)
129 Объявляет — UEnvQueryManager* EnvQueryManager = Cast<UEnvQueryManager>(GetOuter());
130 Если (EnvQueryManager != NULL)
132   Возвращает EnvQueryManager->GetWorld()
141 Возвращает NULL
```

<a id="sym-1159651"></a>

## UEnvQueryContext_Item::UEnvQueryContext_Item

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_Item.cpp, строка 7 · function

```
UEnvQueryContext_Item::UEnvQueryContext_Item(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1159652"></a>

## UEnvQueryContext_NavigationData::UEnvQueryContext_NavigationData

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_NavigationData.cpp, строка 11 · function

```
UEnvQueryContext_NavigationData::UEnvQueryContext_NavigationData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1159653"></a>

## UEnvQueryContext_NavigationData::ProvideContext

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_NavigationData.cpp, строка 16 · function

```
void UEnvQueryContext_NavigationData::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

AST · строки 16–25

```
18 Объявляет — const UNavigationSystemV1* NavigationSystem = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
19 Объявляет — const ANavigationData* NavigationData = NavigationSystem ? NavigationSystem->GetNavDataForProps(NavAgentProperties) : nullptr;
21 Если (NavigationData)
23   Вызывает UEnvQueryItemType_Actor::SetContextHelper(ContextData, NavigationData)
```

<a id="sym-1159654"></a>

## UEnvQueryContext_Querier::UEnvQueryContext_Querier

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_Querier.cpp, строка 13 · function

```
UEnvQueryContext_Querier::UEnvQueryContext_Querier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1159655"></a>

## UEnvQueryContext_Querier::ProvideContext

Source/Runtime/AIModule/Private/EnvironmentQuery/Contexts/EnvQueryContext_Querier.cpp, строка 17 · function

```
void UEnvQueryContext_Querier::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

AST · строки 17–22

```
19 Объявляет — AActor* QueryOwner = Cast<AActor>(QueryInstance.Owner.Get());
20 Вызывает UE_CVLOG(GET_AI_CONFIG_VAR(bAllowControllersAsEQSQuerier) == false && Cast<AController>(QueryOwner) != nullptr, QueryOwner, LogEQS, Warning, TEXT("Using Controller as query's owner is dangerous since Controller's location is usually not what you expect it to be!"))
21 Вызывает UEnvQueryItemType_Actor::SetContextHelper(ContextData, QueryOwner)
```

<a id="sym-1159656"></a>

## FEQSRenderingHelper::ExtractLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 15 · function

```
FVector FEQSRenderingHelper::ExtractLocation(TSubclassOf<UEnvQueryItemType> ItemType,const TArray<uint8> & RawData,const TArray<FEnvQueryItem> & Items,int32 Index)
```

AST · строки 15–24

```
17 Если (Items.IsValidIndex(Index) && ItemType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
20   Объявляет — const UEnvQueryItemType_VectorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_VectorBase>();
21   Возвращает DefTypeOb->GetItemLocation(RawData.GetData() + Items[Index].DataOffset)
23 Возвращает FVector::ZeroVector
```

<a id="sym-1159657"></a>

## FEQSSceneProxy::GetTypeHash

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 32 · function

```
SIZE_T FEQSSceneProxy::GetTypeHash() const
```

AST · строки 32–36

```
34 Объявляет — static size_t UniquePointer;
35 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1159658"></a>

## FEQSSceneProxy::FEQSSceneProxy

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 38 · function

```
FEQSSceneProxy::FEQSSceneProxy(const UPrimitiveComponent & InComponent,const FString & InViewFlagName,const TArray<FSphere> & InSpheres,const TArray<FText3d> & InTexts)
```

AST · строки 38–69

```
39 Инициализирует — : FDebugRenderSceneProxy(&InComponent) , ActorOwner(nullptr) , QueryDataSource(nullptr)
43 Записывает в DrawType значение SolidAndWireMeshes
44 Записывает в TextWithoutShadowDistance значение 1500
45 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*InViewFlagName))
46 Записывает в ViewFlagName значение InViewFlagName
47 Записывает в bWantsSelectionOutline значение false
49 Записывает в Spheres значение InSpheres
50 Записывает в Texts значение InTexts
52 Объявляет — const UEQSRenderingComponent* MyRenderComp = Cast<const UEQSRenderingComponent>(&InComponent);
53 Записывает в bDrawOnlyWhenSelected значение MyRenderComp && MyRenderComp->bDrawOnlyWhenSelected
55 Записывает в ActorOwner значение InComponent.GetOwner()
56 Записывает в QueryDataSource значение Cast<const IEQSQueryResultSourceInterface>(ActorOwner)
57 Если (QueryDataSource == nullptr)
59   Записывает в QueryDataSource значение Cast<const IEQSQueryResultSourceInterface>(&InComponent)
62 Ветка препроцессора — #if USE_EQS_DEBUGGER
63   Если (Spheres.Num() == 0 && Texts.Num() == 0 && QueryDataSource != nullptr)
65     Объявляет — TArray<EQSDebug::FDebugHelper> DebugItems;
66     Вызывает FEQSSceneProxy::CollectEQSData(&InComponent, QueryDataSource, Spheres, Texts, DebugItems)
```

<a id="sym-1159659"></a>

## FEQSSceneProxy::CollectEQSData

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 72 · function

```
void FEQSSceneProxy::CollectEQSData(const UPrimitiveComponent * InComponent,const IEQSQueryResultSourceInterface * InQueryDataSource,TArray<FSphere> & Spheres,TArray<FText3d> & Texts,TArray<EQSDebug::FDebugHelper> & DebugItems)
```

AST · строки 72–103

```
74 Объявляет — AActor* ActorOwner = InComponent ? InComponent->GetOwner() : nullptr;
75 Объявляет — IEQSQueryResultSourceInterface* QueryDataSource = const_cast<IEQSQueryResultSourceInterface*>(InQueryDataSource);
76 Если (QueryDataSource == nullptr)
78   Записывает в QueryDataSource значение Cast<IEQSQueryResultSourceInterface>(ActorOwner)
79   Если (QueryDataSource == nullptr)
81     Записывает в QueryDataSource значение Cast<IEQSQueryResultSourceInterface>(const_cast<UPrimitiveComponent*>(InComponent))
82     Если (QueryDataSource == nullptr)
84       Завершает вызов без значения
89 Объявляет — const FEnvQueryResult* ResultItems = QueryDataSource->GetQueryResult();
90 Объявляет — const FEnvQueryInstance* QueryInstance = QueryDataSource->GetQueryInstance();
92 Вызывает FEQSSceneProxy::CollectEQSData(ResultItems, QueryInstance, QueryDataSource->GetHighlightRangePct(), QueryDataSource->GetShouldDrawFailedItems(), Spheres, Texts, DebugItems)
96 Если (ActorOwner && Spheres.Num() > EQSMaxItemsDrawn)
98   Вызывает UE_VLOG(ActorOwner, LogEQS, Warning, TEXT("EQS drawing: too much items to draw! Drawing first %d from set of %d") , EQSMaxItemsDrawn , Spheres.Num() )
```

<a id="sym-1159660"></a>

## FEQSSceneProxy::CollectEQSData

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 105 · function

```
void FEQSSceneProxy::CollectEQSData(const FEnvQueryResult * ResultItems,const FEnvQueryInstance * QueryInstance,float HighlightRangePct,bool ShouldDrawFailedItems,TArray<FSphere> & Spheres,TArray<FText3d> & Texts,TArray<EQSDebug::FDebugHelper> & DebugItems)
```

AST · строки 105–235

```
107 Если (ResultItems == nullptr)
109   Если (QueryInstance == nullptr)
111     Завершает вызов без значения
113   Иначе
115     Записывает в ResultItems значение QueryInstance
120 Объявляет — const bool bUseMidResults = QueryInstance && (QueryInstance->Items.Num() < QueryInstance->DebugData.DebugItems.Num());
123 Объявляет — const TArray<FEnvQueryItem>& Items = bUseMidResults ? QueryInstance->DebugData.DebugItems : ResultItems->Items;
124 Объявляет — const TArray<uint8>& RawData = bUseMidResults ? QueryInstance->DebugData.RawData : ResultItems->RawData;
125 Объявляет — const int32 ItemCountLimit = FMath::Clamp(Items.Num(), 0, EQSMaxItemsDrawn);
126 Объявляет — const bool bNoTestsPerformed = QueryInstance != nullptr && QueryInstance->CurrentTest <= 0;
128 Объявляет — const bool bSingleItemResult = QueryInstance != nullptr && QueryInstance->DebugData.bSingleItemResult;
130 Объявляет — float MinScore = 0.f;
131 Объявляет — float MaxScore = -BIG_NUMBER;
132 Если (bUseMidResults || HighlightRangePct < 1.0f)
134   Объявляет — const FEnvQueryItem* ItemInfo = Items.GetData();
135   Цикл — for (int32 ItemIndex = 0; ItemIndex < Items.Num(); ItemIndex++, ItemInfo++)
137     Если (ItemInfo->IsValid())
139       Записывает в MinScore значение FMath::Min(MinScore, ItemInfo->Score)
140       Записывает в MaxScore значение FMath::Max(MaxScore, ItemInfo->Score)
145 Объявляет — const float ScoreNormalizer = bUseMidResults && (MaxScore != MinScore) ? (1.f / (MaxScore - MinScore)) : 1.f;
146 Объявляет — const float HighlightThreshold = (HighlightRangePct < 1.0f) ? (MaxScore * HighlightRangePct) : FLT_MAX;
148 Если (bSingleItemResult == false)
150   Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCountLimit; ++ItemIndex)
152     Если (Items[ItemIndex].IsValid())
154       Объявляет — const float NormalizedScore = bNoTestsPerformed ? 1 : (Items[ItemIndex].Score - MinScore) * ScoreNormalizer;
155       Объявляет — const bool bLowRadius = (HighlightThreshold < FLT_MAX) && (bNoTestsPerformed || (Items[ItemIndex].Score < HighlightThreshold));
156       Объявляет — const float Radius = ItemDrawRadius.X * (bLowRadius ? 0.2f : 1.0f);
157       Объявляет — const FVector Loc = FEQSRenderingHelper::ExtractLocation(ResultItems->ItemType, RawData, Items, ItemIndex);
158       Вызывает Spheres.Add(FSphere(Radius, Loc, bNoTestsPerformed == false ? FLinearColor(FColor::MakeRedToGreenColorFromScalar(NormalizedScore)) : FLinearColor(0.2f, 1.0f, 1.0f, 1)))
162       Вызывает DebugItems.Add(EQSDebug::FDebugHelper(Loc, Radius))
164       Объявляет — const FString Label = bNoTestsPerformed ? TEXT("") : FString::Printf(TEXT("%.2f"), Items[ItemIndex].Score);
165       Вызывает Texts.Add(FText3d(Label, Loc, FLinearColor::White))
169 Иначе
169   Если (ItemCountLimit > 0)
171     Если (Items[0].IsValid())
173       Объявляет — const float Score = Items[0].Score;
174       Объявляет — constexpr bool bLowRadius = false;
175       Объявляет — const float Radius = ItemDrawRadius.X * (bLowRadius ? 0.2f : 1.0f);
176       Объявляет — const FVector Loc = FEQSRenderingHelper::ExtractLocation(ResultItems->ItemType, RawData, Items, 0);
177       Вызывает Spheres.Add(FSphere(Radius, Loc, FLinearColor(0.0f, 1.0f, 0.12f, 1)))
179       Вызывает DebugItems.Add(EQSDebug::FDebugHelper(Loc, Radius))
181       Объявляет — const FString Label = FString::Printf(TEXT("Winner %.2f"), Score);
182       Вызывает Texts.Add(FText3d(Label, Loc, FLinearColor::White))
185     Цикл — for (int32 ItemIndex = 1; ItemIndex < ItemCountLimit; ++ItemIndex)
187       Если (Items[ItemIndex].IsValid())
189         Объявляет — const float Score = bNoTestsPerformed ? 1 : Items[ItemIndex].Score;
190         Объявляет — const bool bLowRadius = (HighlightThreshold < FLT_MAX) && (bNoTestsPerformed || (Items[ItemIndex].Score < HighlightThreshold));
191         Объявляет — const float Radius = ItemDrawRadius.X * (bLowRadius ? 0.2f : 1.0f);
192         Объявляет — const FVector Loc = FEQSRenderingHelper::ExtractLocation(ResultItems->ItemType, RawData, Items, ItemIndex);
193         Вызывает Spheres.Add(FSphere(Radius, Loc, FLinearColor(0.0, 0.2f, 0.025f, 1)))
195         Вызывает DebugItems.Add(EQSDebug::FDebugHelper(Loc, Radius))
197         Объявляет — const FString Label = bNoTestsPerformed ? TEXT("") : FString::Printf(TEXT("%.2f"), Score);
198         Вызывает Texts.Add(FText3d(Label, Loc, FLinearColor::White))
203 Если (ShouldDrawFailedItems && QueryInstance)
205   Объявляет — const FEnvQueryDebugData& InstanceDebugData = QueryInstance->DebugData;
206   Объявляет — const TArray<FEnvQueryItem>& DebugQueryItems = InstanceDebugData.DebugItems;
207   Объявляет — const TArray<FEnvQueryItemDetails>& Details = InstanceDebugData.DebugItemDetails;
209   Объявляет — const int32 DebugItemCountLimit = DebugQueryItems.Num() == Details.Num() ? FMath::Clamp(DebugQueryItems.Num(), 0, EQSMaxItemsDrawn) : 0;
211   Цикл — for (int32 ItemIndex = 0; ItemIndex < DebugItemCountLimit; ++ItemIndex)
213     Если (DebugQueryItems[ItemIndex].IsValid())
215       Переходит к следующей итерации — continue;
218     Объявляет — const bool bLowRadius = (HighlightThreshold < FLT_MAX) && (bNoTestsPerformed || (Items[ItemIndex].Score < HighlightThreshold));
219     Объявляет — const float Radius = ItemDrawRadius.X * (bLowRadius ? 0.2f : 1.0f);
220     Объявляет — const FVector Loc = FEQSRenderingHelper::ExtractLocation(QueryInstance->ItemType, InstanceDebugData.RawData, DebugQueryItems, ItemIndex);
221     Вызывает Spheres.Add(FSphere(Radius, Loc, FLinearColor(0.0f, 0.0f, 0.6f, 0.6f)))
223     Объявляет — auto& DebugHelper = DebugItems[DebugItems.Add(EQSDebug::FDebugHelper(Loc, Radius))];
224     Записывает в DebugHelper.AdditionalInformation значение Details[ItemIndex].FailedDescription
225     Если (Details[ItemIndex].FailedTestIndex != INDEX_NONE)
227       Записывает в DebugHelper.FailedTestIndex значение Details[ItemIndex].FailedTestIndex
228       Записывает в DebugHelper.FailedScore значение Details[ItemIndex].TestResults[DebugHelper.FailedTestIndex]
230       Объявляет — const FString Label = InstanceDebugData.PerformedTestNames[DebugHelper.FailedTestIndex] + FString::Printf(TEXT("(%d)"), DebugHelper.FailedTestIndex);
231       Вызывает Texts.Add(FText3d(Label, Loc, FLinearColor::White))
```

<a id="sym-1159661"></a>

## FEQSRenderingDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 237 · function

```
void FEQSRenderingDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController * PC)
```

AST · строки 237–247

```
239 Если ( !ActorOwner || (ActorOwner->IsSelected() == false && bDrawOnlyWhenSelected == true) || (QueryDataSource && QueryDataSource->GetShouldDebugDrawLabels() == false))
243   Завершает вызов без значения
246 Вызывает FDebugDrawDelegateHelper::DrawDebugLabels(Canvas, PC)
```

<a id="sym-1159662"></a>

## FEQSSceneProxy::SafeIsActorSelected

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 250 · function

```
bool FEQSSceneProxy::SafeIsActorSelected() const
```

AST · строки 250–258

```
252 Если (ActorOwner)
254   Возвращает ActorOwner->IsSelected()
257 Возвращает false
```

<a id="sym-1159663"></a>

## FEQSSceneProxy::GetViewRelevance

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 260 · function

```
FPrimitiveViewRelevance FEQSSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 260–269

```
262 Объявляет — FPrimitiveViewRelevance Result;
263 Записывает в Result.bDrawRelevance значение View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex) && IsShown(View) && (!bDrawOnlyWhenSelected || SafeIsActorSelected())
265 Записывает в Result.bDynamicRelevance значение true
267 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View)
268 Возвращает Result
```

<a id="sym-1159664"></a>

## UEQSRenderingComponent::UEQSRenderingComponent

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 274 · function

```
UEQSRenderingComponent::UEQSRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 274–279

```
275 Инициализирует — : Super(ObjectInitializer) , DrawFlagName("GameplayDebug") , bDrawOnlyWhenSelected(true)
278 Пустое тело функции.
```

<a id="sym-1159665"></a>

## UEQSRenderingComponent::CreateDebugSceneProxy

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 282 · function

```
FDebugRenderSceneProxy * UEQSRenderingComponent::CreateDebugSceneProxy()
```

AST · строки 282–287

```
284 Объявляет — FEQSSceneProxy* NewSceneProxy = new FEQSSceneProxy(*this, DrawFlagName, DebugDataSolidSpheres, DebugDataTexts);
285 Вызывает EQSRenderingDebugDrawDelegateHelper.SetupFromProxy(NewSceneProxy)
286 Возвращает NewSceneProxy
```

<a id="sym-1159666"></a>

## UEQSRenderingComponent::ClearStoredDebugData

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 290 · function

```
void UEQSRenderingComponent::ClearStoredDebugData()
```

AST · строки 290–298

```
292 Вызывает DebugDataSolidSpheres.Reset()
293 Вызывает DebugDataTexts.Reset()
294 Ветка препроцессора — #if USE_EQS_DEBUGGER
295   Вызывает EQSRenderingDebugDrawDelegateHelper.Reset()
297 Вызывает MarkRenderStateDirty()
```

<a id="sym-1159667"></a>

## UEQSRenderingComponent::StoreDebugData

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 301 · function

```
void UEQSRenderingComponent::StoreDebugData(const EQSDebug::FQueryData & DebugData)
```

AST · строки 301–306

```
303 Записывает в DebugDataSolidSpheres значение DebugData.SolidSpheres
304 Записывает в DebugDataTexts значение DebugData.Texts
305 Вызывает MarkRenderStateDirty()
```

<a id="sym-1159668"></a>

## UEQSRenderingComponent::CalcBounds

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 309 · function

```
FBoxSphereBounds UEQSRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 309–342

```
311 Ветка препроцессора — #if USE_EQS_DEBUGGER
312   Объявляет — TArray<FDebugRenderSceneProxy::FSphere> Spheres;
313   Вызывает Spheres.Append(DebugDataSolidSpheres)
314   Объявляет — const IEQSQueryResultSourceInterface* QueryDataSource = Cast<const IEQSQueryResultSourceInterface>(GetOwner());
315   Если (QueryDataSource == nullptr)
317     Записывает в QueryDataSource значение Cast<const IEQSQueryResultSourceInterface>(this)
320   Если (QueryDataSource != nullptr)
322     Объявляет — TArray<EQSDebug::FDebugHelper> DebugItems;
324     Объявляет — TArray<FDebugRenderSceneProxy::FText3d> Texts;
325     Вызывает FEQSSceneProxy::CollectEQSData(this, QueryDataSource, Spheres, Texts, DebugItems)
328   Если (Spheres.Num())
330     Объявляет — FBoxSphereBounds::Builder DebugBoundsBuilder;
331     Цикл — for (int32 Index = 0; Index < Spheres.Num(); ++Index)
333       Обновляет DebugBoundsBuilder операцией += с FSphere(Spheres[Index].Location, Spheres[Index].Radius)
336     Возвращает DebugBoundsBuilder
340 Объявляет — static FSphere BoundingSphere(FVector::ZeroVector, 0.f);
341 Возвращает FBoxSphereBounds(BoundingSphere).TransformBy(LocalToWorld)
```

<a id="sym-1159669"></a>

## UEQSQueryResultSourceInterface::UEQSQueryResultSourceInterface

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSRenderingComponent.cpp, строка 347 · function

```
UEQSQueryResultSourceInterface::UEQSQueryResultSourceInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 347–350

```
348 Инициализирует — : Super(ObjectInitializer)
349 Пустое тело функции.
```

<a id="sym-1159670"></a>

## AEQSTestingPawn::AEQSTestingPawn

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 34 · function

```
AEQSTestingPawn::AEQSTestingPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–110

```
35 Инициализирует — : Super(ObjectInitializer) , TimeLimitPerStep(-1) , StepToDebugDraw(0) , bDrawLabels(true) , bDrawFailedItems(true) , bReRunQueryOnlyOnFinishedMove(true) , bRunQueryOnSelectionChanged(false) , QueryingMode(EEnvQueryRunMode::AllMatching)
44 Объявляет — static FName CollisionProfileName("NoCollision");
45 Вызывает GetCapsuleComponent()->SetCollisionProfileName(CollisionProfileName)
47 Записывает в NavAgentProperties значение FNavAgentProperties::DefaultProperties
49 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Записывает в EdRenderComp значение CreateEditorOnlyDefaultSubobject<UEQSRenderingComponent>(TEXT("EQSRender"))
51   Если (EdRenderComp)
53     Вызывает EdRenderComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
56   Если (HasAnyFlags(RF_ClassDefaultObject) == false)
58     Объявляет — UArrowComponent* ArrowComp = FindComponentByClass<UArrowComponent>();
59     Если (ArrowComp != NULL)
61       Вызывает ArrowComp->SetRelativeScale3D(FVector(2, 2, 2))
62       Записывает в ArrowComp->bIsScreenSizeScaled значение true
65     Объявляет — UBillboardComponent* SpriteComponent = CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"));
66     Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
68       Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> TextureObject; FName ID_Misc; FText NAME_Misc; FConstructorStatics() : TextureObject(TEXT("/Engine/EditorResources/S_Pawn")) , ID_Misc(TEXT("Misc")) , NAME_Misc(NSLOCTEXT("SpriteCategory", "Misc", "Misc")) { } }
80       Объявляет — static FConstructorStatics ConstructorStatics;
82       Записывает в SpriteComponent->Sprite значение ConstructorStatics.TextureObject.Get()
83       Вызывает SpriteComponent->SetRelativeScale3D(FVector(1, 1, 1))
84       Записывает в SpriteComponent->bHiddenInGame значение true
86       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Misc
87       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Misc
88       Вызывает SpriteComponent->SetupAttachment(RootComponent)
89       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
95 Записывает в PrimaryActorTick.bCanEverTick значение false
96 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
98 Если (GetCharacterMovement())
100   Записывает в GetCharacterMovement()->DefaultLandMovementMode значение MOVE_None
103 Ветка препроцессора — #if WITH_EDITOR
104   Если (HasAnyFlags(RF_ClassDefaultObject) && GetClass() == StaticClass())
106     Вызывает USelection::SelectObjectEvent.AddStatic(&AEQSTestingPawn::OnEditorSelectionChanged)
107     Вызывает USelection::SelectionChangedEvent.AddStatic(&AEQSTestingPawn::OnEditorSelectionChanged)
```

<a id="sym-1159671"></a>

## AEQSTestingPawn::AEQSTestingPawn::FConstructorStatics::FConstructorStatics

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 73 · function

```
AEQSTestingPawn::AEQSTestingPawn::FConstructorStatics::FConstructorStatics()
```

AST · строки 73–78

```
74 Инициализирует — : TextureObject(TEXT("/Engine/EditorResources/S_Pawn")) , ID_Misc(TEXT("Misc")) , NAME_Misc(NSLOCTEXT("SpriteCategory", "Misc", "Misc"))
77 Пустое тело функции.
```

<a id="sym-1159672"></a>

## AEQSTestingPawn::GetHighlightRangePct

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 112 · function

```
float AEQSTestingPawn::GetHighlightRangePct() const
```

AST · строки 112–115

```
114 Возвращает (HighlightMode == EEnvQueryHightlightMode::Best25Pct) ? 0.75f : (HighlightMode == EEnvQueryHightlightMode::Best5Pct) ? 0.95f : 1.0f
```

<a id="sym-1159673"></a>

## AEQSTestingPawn::GetNavAgentPropertiesRef

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 117 · function

```
const FNavAgentProperties & AEQSTestingPawn::GetNavAgentPropertiesRef() const
```

Границы Ctags · строки 117–120

```
119 Возвращает NavAgentProperties
```

<a id="sym-1159674"></a>

## AEQSTestingPawn::OnEditorSelectionChanged

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 123 · function

```
void AEQSTestingPawn::OnEditorSelectionChanged(UObject * NewSelection)
```

AST · строки 123–160

```
125 Объявляет — TArray<AEQSTestingPawn*> SelectedPawns;
126 Объявляет — AEQSTestingPawn* SelectedPawn = Cast<AEQSTestingPawn>(NewSelection);
127 Если (SelectedPawn)
129   Вызывает SelectedPawns.Add(Cast<AEQSTestingPawn>(NewSelection))
131 Иначе
133   Объявляет — USelection* Selection = Cast<USelection>(NewSelection);
134   Если (Selection != NULL)
136     Вызывает Selection->GetSelectedObjects<AEQSTestingPawn>(SelectedPawns)
140 Перебор — for (AEQSTestingPawn* EQSPawn : SelectedPawns)
142   Если (EQSPawn->QueryTemplate != nullptr && EQSPawn->QueryInstance.IsValid() == false)
144     Вызывает EQSPawn->QueryTemplate->CollectQueryParams(*EQSPawn, EQSPawn->QueryConfig)
145     Вызывает EQSPawn->RunEQSQuery()
149 Если (UWorld* SelectionWorld = NewSelection ? NewSelection->GetWorld() : nullptr)
151   Цикл — for (TActorIterator<AEQSTestingPawn> EQSPawnIterator(SelectionWorld); EQSPawnIterator; ++EQSPawnIterator)
153     Если (!SelectedPawns.Contains(*EQSPawnIterator) && EQSPawnIterator->bRunQueryOnSelectionChanged)
155       Вызывает EQSPawnIterator->QueryTemplate->CollectQueryParams(**EQSPawnIterator, EQSPawnIterator->QueryConfig)
156       Вызывает EQSPawnIterator->RunEQSQuery()
```

<a id="sym-1159675"></a>

## AEQSTestingPawn::TickActor

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 163 · function

```
void AEQSTestingPawn::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 163–180

```
165 Вызывает Super::Tick(DeltaTime)
167 Если (QueryTemplate && !QueryInstance.IsValid())
169   Объявляет — UAISystem* AISys = UAISystem::GetCurrentSafe(GetWorld());
170   Если (AISys)
172     Вызывает RunEQSQuery()
176 Если (QueryInstance.IsValid() && QueryInstance->IsFinished() == false)
178   Вызывает MakeOneStep()
```

<a id="sym-1159676"></a>

## AEQSTestingPawn::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 182 · function

```
void AEQSTestingPawn::PostLoad()
```

AST · строки 182–222

```
184 Вызывает Super::PostLoad()
186 Объявляет — UBillboardComponent* SpriteComponent = FindComponentByClass<UBillboardComponent>();
187 Если (SpriteComponent != NULL)
189   Записывает в SpriteComponent->bHiddenInGame значение !bShouldBeVisibleInGame
192 Если (QueryParams.Num() > 0)
195   Перебор — for (FEnvNamedValue& NamedValue : QueryParams)
197     Если (uint8(NamedValue.ParamType) >= uint8(EAIParamType::MAX))
199       Записывает в NamedValue.ParamType значение EAIParamType::Float
203   Вызывает FAIDynamicParam::GenerateConfigurableParamsFromNamedValues(*this, QueryConfig, QueryParams)
204   Вызывает QueryParams.Empty()
207 Объявляет — UWorld* World = GetWorld();
208 Записывает в PrimaryActorTick.bCanEverTick значение World && ((World->IsGameWorld() == false) || bTickDuringGame)
210 Если (PrimaryActorTick.bCanEverTick == false)
213   Если (GetCharacterMovement())
215     Записывает в GetCharacterMovement()->PrimaryComponentTick.bCanEverTick значение false
217   Если (GetMesh())
219     Записывает в GetMesh()->PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-1159677"></a>

## AEQSTestingPawn::AddReferencedObjects

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 224 · function

```
void AEQSTestingPawn::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 224–233

```
226 Объявляет — const AEQSTestingPawn* This = CastChecked<AEQSTestingPawn>(InThis);
227 Если (This->QueryInstance)
229   Вызывает Collector.AddPropertyReferencesWithStructARO(FEnvQueryInstance::StaticStruct(), This->QueryInstance.Get(), This)
232 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1159678"></a>

## AEQSTestingPawn::RunEQSQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 235 · function

```
void AEQSTestingPawn::RunEQSQuery()
```

AST · строки 235–249

```
237 Если (HasAnyFlags(RF_ClassDefaultObject) == true)
239   Завершает вызов без значения
242 Вызывает Reset()
245 Тело цикла — do
247   Вызывает MakeOneStep()
245 Условие продолжения — (TimeLimitPerStep <= 0.f && QueryInstance.IsValid() == true && QueryInstance->IsFinished() == false)
```

<a id="sym-1159679"></a>

## AEQSTestingPawn::Reset

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 251 · function

```
void AEQSTestingPawn::Reset()
```

AST · строки 251–261

```
253 Записывает в QueryInstance значение NULL
254 Записывает в StepToDebugDraw значение 0
255 Вызывает StepResults.Reset()
257 Если (GetController() == nullptr)
259   Вызывает SpawnDefaultController()
```

<a id="sym-1159680"></a>

## AEQSTestingPawn::MakeOneStep

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 263 · function

```
void AEQSTestingPawn::MakeOneStep()
```

AST · строки 263–301

```
265 Объявляет — UEnvQueryManager* EQS = UEnvQueryManager::GetCurrent(GetWorld());
266 Если (EQS == NULL)
268   Завершает вызов без значения
271 Если (QueryInstance.IsValid() == false && QueryTemplate != NULL)
273   Объявляет — UBlackboardComponent* BlackboardComponent = FindComponentByClass<UBlackboardComponent>();
274   Объявляет — FEnvQueryRequest QueryRequest(QueryTemplate, this);
275   Перебор — for (FAIDynamicParam& RuntimeParam : QueryConfig)
277     Если (ensureMsgf(RuntimeParam.BBKey.IsSet() == false || BlackboardComponent, TEXT("BBKey.IsSet but no BlackboardComponent provided")))
279       Вызывает QueryRequest.SetDynamicParam(RuntimeParam, BlackboardComponent)
282   Записывает в QueryInstance значение EQS->PrepareQueryInstance(QueryRequest, QueryingMode)
283   Если (QueryInstance.IsValid())
285     Вызывает EQS->RegisterExternalQuery(QueryInstance)
290 Если (QueryInstance.IsValid() == true && QueryInstance->IsFinished() == false)
292   Вызывает QueryInstance->ExecuteOneStep(TimeLimitPerStep)
293   Вызывает StepResults.Add(*(QueryInstance.Get()))
295   Если (QueryInstance->IsFinished())
297     Записывает в StepToDebugDraw значение StepResults.Num() - 1
298     Вызывает UpdateDrawing()
```

<a id="sym-1159681"></a>

## AEQSTestingPawn::UpdateDrawing

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 303 · function

```
void AEQSTestingPawn::UpdateDrawing()
```

AST · строки 303–329

```
305 Ветка препроцессора — #if WITH_EDITORONLY_DATA
306   Если (HasAnyFlags(RF_ClassDefaultObject) == true)
308     Завершает вызов без значения
311   Объявляет — UBillboardComponent* SpriteComponent = FindComponentByClass<UBillboardComponent>();
312   Если (SpriteComponent != NULL)
314     Вызывает SpriteComponent->MarkRenderStateDirty()
317   Если (EdRenderComp != NULL && EdRenderComp->GetVisibleFlag())
319     Вызывает EdRenderComp->MarkRenderStateDirty()
321     Ветка препроцессора — #if WITH_EDITOR
322       Если (GEditor != NULL)
324         Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1159682"></a>

## AEQSTestingPawn::GetQueryResult

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 331 · function

```
const FEnvQueryResult * AEQSTestingPawn::GetQueryResult() const
```

AST · строки 331–334

```
333 Возвращает StepResults.IsValidIndex(StepToDebugDraw) ? &StepResults[StepToDebugDraw] : nullptr
```

<a id="sym-1159683"></a>

## AEQSTestingPawn::GetQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 336 · function

```
const FEnvQueryInstance * AEQSTestingPawn::GetQueryInstance() const
```

AST · строки 336–339

```
338 Возвращает StepResults.IsValidIndex(StepToDebugDraw) ? &StepResults[StepToDebugDraw] : nullptr
```

<a id="sym-1159684"></a>

## AEQSTestingPawn::OnPropertyChanged

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 343 · function

```
void AEQSTestingPawn::OnPropertyChanged(const FName PropName)
```

AST · строки 343–391

```
345 Объявляет — static const FName NAME_QueryTemplate = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, QueryTemplate);
346 Объявляет — static const FName NAME_StepToDebugDraw = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, StepToDebugDraw);
347 Объявляет — static const FName NAME_QueryConfig = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, QueryConfig);
348 Объявляет — static const FName NAME_ShouldBeVisibleInGame = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, bShouldBeVisibleInGame);
349 Объявляет — static const FName NAME_QueryingMode = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, QueryingMode);
350 Объявляет — static const FName NAME_bRunQueryOnSelectionChanged = GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, bRunQueryOnSelectionChanged);
352 Если (PropName == NAME_QueryTemplate || PropName == NAME_QueryConfig)
354   Если (QueryTemplate)
356     Вызывает QueryTemplate->CollectQueryParams(*this, QueryConfig)
359   Вызывает RunEQSQuery()
361 Иначе
361   Если (PropName == NAME_StepToDebugDraw)
363     Записывает в StepToDebugDraw значение FMath::Clamp(StepToDebugDraw, 0, StepResults.Num() - 1 )
364     Вызывает UpdateDrawing()
366   Иначе
366     Если (PropName == GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, bDrawFailedItems) || PropName == GET_MEMBER_NAME_CHECKED(AEQSTestingPawn, HighlightMode))
369       Вызывает UpdateDrawing()
371     Иначе
371       Если (PropName == NAME_ShouldBeVisibleInGame)
373         Объявляет — UBillboardComponent* SpriteComponent = FindComponentByClass<UBillboardComponent>();
374         Если (SpriteComponent != NULL)
376           Записывает в SpriteComponent->bHiddenInGame значение !bShouldBeVisibleInGame
379       Иначе
379         Если (PropName == NAME_QueryingMode)
381           Вызывает RunEQSQuery()
383         Иначе
383           Если (PropName == NAME_bRunQueryOnSelectionChanged)
385             Если (bRunQueryOnSelectionChanged)
387               Записывает в EdRenderComp->bDrawOnlyWhenSelected значение false
389             Вызывает UpdateDrawing()
```

<a id="sym-1159685"></a>

## AEQSTestingPawn::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 393 · function

```
void AEQSTestingPawn::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 393–401

```
395 Если (PropertyChangedEvent.Property != nullptr)
397   Вызывает OnPropertyChanged(PropertyChangedEvent.MemberProperty->GetFName())
400 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159686"></a>

## AEQSTestingPawn::PostEditMove

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 403 · function

```
void AEQSTestingPawn::PostEditMove(bool bFinished)
```

AST · строки 403–411

```
405 Вызывает Super::PostEditMove(bFinished)
407 Если (bFinished || !bReRunQueryOnlyOnFinishedMove)
409   Вызывает RunEQSQuery()
```

<a id="sym-1159687"></a>

## AEQSTestingPawn::PostTransacted

Source/Runtime/AIModule/Private/EnvironmentQuery/EQSTestingPawn.cpp, строка 413 · function

```
void AEQSTestingPawn::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 413–433

```
415 Вызывает Super::PostTransacted(TransactionEvent)
417 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
419   Если (TransactionEvent.GetChangedProperties().Num() > 0)
422     Перебор — for (const FName PropertyName : TransactionEvent.GetChangedProperties())
424       Вызывает OnPropertyChanged(PropertyName)
427   Иначе
430     Вызывает RunEQSQuery()
```

<a id="sym-1159688"></a>

## FEQSParamsExporter::HasNamedValue

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 15 · function

```
bool FEQSParamsExporter::HasNamedValue(const FName & ParamName,const TArray<FAIDynamicParam> & NamedValues)
```

AST · строки 15–26

```
17 Цикл — for (int32 ValueIndex = 0; ValueIndex < NamedValues.Num(); ValueIndex++)
19   Если (NamedValues[ValueIndex].ParamName == ParamName)
21     Возвращает true
25 Возвращает false
```

<a id="sym-1159689"></a>

## FEQSParamsExporter::AddNamedValue

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 28 · function

```
void FEQSParamsExporter::AddNamedValue(UObject & QueryOwner,const FName & ParamName,const EAIParamType ParamType,float Value,TArray<FAIDynamicParam> & NamedValues,TArray<FName> & RequiredParams)
```

AST · строки 28–42

```
30 Вызывает check(ParamName.IsNone() == false)
32 Если (HasNamedValue(ParamName, NamedValues) == false)
34   Объявляет — FAIDynamicParam& NewValue = NamedValues[NamedValues.Add(FAIDynamicParam())];
35   Записывает в NewValue.ParamName значение ParamName
36   Записывает в NewValue.ParamType значение ParamType
37   Записывает в NewValue.Value значение Value
38   Вызывает NewValue.ConfigureBBKey(QueryOwner)
41 Вызывает RequiredParams.AddUnique(ParamName)
```

<a id="sym-1159690"></a>

## FEQSParamsExporter::AddNamedValuesFromObject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 47 · function

```
void FEQSParamsExporter::AddNamedValuesFromObject(UObject & QueryOwner,const UEnvQueryNode & QueryNode,TArray<FAIDynamicParam> & NamedValues,TArray<FName> & RequiredParams)
```

AST · строки 47–112

```
49 Цикл — for (FProperty* TestProperty = QueryNode.GetClass()->PropertyLink; TestProperty; TestProperty = TestProperty->PropertyLinkNext)
51   Объявляет — FArrayProperty* TestArray = CastField<FArrayProperty>(TestProperty);
52   Если (TestArray)
54     Объявляет — FObjectPropertyBase* ArrayInnerProperty = CastField<FObjectPropertyBase>(TestArray->Inner);
55     Если (ArrayInnerProperty == nullptr)
57       Переходит к следующей итерации — continue;
60     Если (ArrayInnerProperty->PropertyClass == nullptr || ArrayInnerProperty->PropertyClass->IsChildOf<UEnvQueryNode>() == false)
62       Переходит к следующей итерации — continue;
65     Объявляет — FScriptArrayHelper ArrayHelper(TestArray, TestArray->ContainerPtrToValuePtr<void>(&QueryNode));
67     Цикл — for (int32 SubNodeIndex = 0; SubNodeIndex < ArrayHelper.Num(); ++SubNodeIndex)
69       Объявляет — const UEnvQueryNode** SubNode = reinterpret_cast<const UEnvQueryNode**>(ArrayHelper.GetRawPtr(SubNodeIndex));
70       Если (SubNode && *SubNode)
72         Вызывает AddNamedValuesFromObject(QueryOwner, **SubNode, NamedValues, RequiredParams)
77   Объявляет — FStructProperty* TestStruct = CastField<FStructProperty>(TestProperty);
78   Если (TestStruct == NULL)
80     Переходит к следующей итерации — continue;
83   Объявляет — const FString TypeDesc = TestStruct->GetCPPType(NULL, CPPF_None);
84   Если (TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderIntValue)))
86     Объявляет — const FAIDataProviderIntValue* PropertyValue = TestStruct->ContainerPtrToValuePtr<FAIDataProviderIntValue>(&QueryNode);
87     Объявляет — const UAIDataProvider_QueryParams* QueryParamProvider = PropertyValue ? Cast<const UAIDataProvider_QueryParams>(PropertyValue->DataBinding) : nullptr;
88     Если (QueryParamProvider && !QueryParamProvider->ParamName.IsNone())
90       Вызывает AddNamedValue(QueryOwner, QueryParamProvider->ParamName, EAIParamType::Int, *((float*)&PropertyValue->DefaultValue), NamedValues, RequiredParams)
93   Иначе
93     Если (TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderFloatValue)))
95       Объявляет — const FAIDataProviderFloatValue* PropertyValue = TestStruct->ContainerPtrToValuePtr<FAIDataProviderFloatValue>(&QueryNode);
96       Объявляет — const UAIDataProvider_QueryParams* QueryParamProvider = PropertyValue ? Cast<const UAIDataProvider_QueryParams>(PropertyValue->DataBinding) : nullptr;
97       Если (QueryParamProvider && !QueryParamProvider->ParamName.IsNone())
99         Вызывает AddNamedValue(QueryOwner, QueryParamProvider->ParamName, EAIParamType::Float, PropertyValue->DefaultValue, NamedValues, RequiredParams)
102     Иначе
102       Если (TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderBoolValue)))
104         Объявляет — const FAIDataProviderBoolValue* PropertyValue = TestStruct->ContainerPtrToValuePtr<FAIDataProviderBoolValue>(&QueryNode);
105         Объявляет — const UAIDataProvider_QueryParams* QueryParamProvider = PropertyValue ? Cast<const UAIDataProvider_QueryParams>(PropertyValue->DataBinding) : nullptr;
106         Если (QueryParamProvider && !QueryParamProvider->ParamName.IsNone())
108           Вызывает AddNamedValue(QueryOwner, QueryParamProvider->ParamName, EAIParamType::Bool, PropertyValue->DefaultValue ? 1.0f : -1.0f, NamedValues, RequiredParams)
```

<a id="sym-1159691"></a>

## UEnvQuery::UEnvQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 117 · function

```
UEnvQuery::UEnvQuery(const FObjectInitializer & ObjectInitializer)
```

AST · строки 117–119

```
117 Инициализирует — : Super(ObjectInitializer)
118 Пустое тело функции.
```

<a id="sym-1159692"></a>

## UEnvQuery::CollectQueryParams

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 121 · function

```
void UEnvQuery::CollectQueryParams(UObject & QueryOwner,TArray<FAIDynamicParam> & NamedValues) const
```

AST · строки 121–154

```
123 Объявляет — TArray<FName> RequiredParams;
126 Цикл — for (int32 OptionIndex = 0; OptionIndex < Options.Num(); OptionIndex++)
128   Объявляет — const UEnvQueryOption* Option = Options[OptionIndex];
129   Если (Option->Generator == nullptr)
131     Переходит к следующей итерации — continue;
134   Вызывает FEQSParamsExporter::AddNamedValuesFromObject(QueryOwner, *(Option->Generator), NamedValues, RequiredParams)
136   Цикл — for (int32 TestIndex = 0; TestIndex < Option->Tests.Num(); TestIndex++)
138     Объявляет — const UEnvQueryTest* TestOb = Option->Tests[TestIndex];
139     Если (TestOb)
141       Вызывает FEQSParamsExporter::AddNamedValuesFromObject(QueryOwner, *TestOb, NamedValues, RequiredParams)
147 Цикл — for (int32 ValueIndex = NamedValues.Num() - 1; ValueIndex >= 0; ValueIndex--)
149   Если (!RequiredParams.Contains(NamedValues[ValueIndex].ParamName))
151     Вызывает NamedValues.RemoveAt(ValueIndex)
```

<a id="sym-1159693"></a>

## UEnvQuery::PostInitProperties

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 156 · function

```
void UEnvQuery::PostInitProperties()
```

AST · строки 156–160

```
158 Вызывает Super::PostInitProperties()
159 Записывает в QueryName значение GetFName()
```

<a id="sym-1159694"></a>

## UEnvQuery::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 162 · function

```
void UEnvQuery::PostLoad()
```

AST · строки 162–170

```
164 Вызывает Super::PostLoad()
166 Если (QueryName == NAME_None || QueryName.IsValid() == false)
168   Записывает в QueryName значение GetFName()
```

<a id="sym-1159695"></a>

## UEnvQuery::PostRename

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 173 · function

```
void UEnvQuery::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 173–178

```
175 Вызывает Super::PostRename(OldOuter, OldName)
177 Записывает в QueryName значение GetFName()
```

<a id="sym-1159696"></a>

## UEnvQuery::PostDuplicate

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQuery.cpp, строка 180 · function

```
void UEnvQuery::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 180–188

```
182 Если (bDuplicateForPIE == false)
184   Записывает в QueryName значение GetFName()
187 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1159697"></a>

## UEnvQueryContext::UEnvQueryContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryContext.cpp, строка 7 · function

```
UEnvQueryContext::UEnvQueryContext(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1159698"></a>

## UEnvQueryContext::ProvideContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryContext.cpp, строка 11 · function

```
void UEnvQueryContext::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-1159699"></a>

## UEnvQueryDebugHelpers::QueryToBlobArray

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 15 · function

```
void UEnvQueryDebugHelpers::QueryToBlobArray(FEnvQueryInstance & Query,TArray<uint8> & BlobArray,bool bUseCompression)
```

AST · строки 15–21

```
17 Объявляет — EQSDebug::FQueryData EQSLocalData;
18 Вызывает UEnvQueryDebugHelpers::QueryToDebugData(Query, EQSLocalData)
20 Вызывает DebugDataToBlobArray(EQSLocalData, BlobArray, bUseCompression)
```

<a id="sym-1159700"></a>

## UEnvQueryDebugHelpers::DebugDataToBlobArray

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 23 · function

```
void UEnvQueryDebugHelpers::DebugDataToBlobArray(EQSDebug::FQueryData & EQSLocalData,TArray<uint8> & BlobArray,bool bUseCompression)
```

AST · строки 23–49

```
25 Если (!bUseCompression)
27   Объявляет — FMemoryWriter ArWriter(BlobArray);
28   Операция — ArWriter << EQSLocalData
30 Иначе
32   Объявляет — TArray<uint8> UncompressedBuffer;
33   Объявляет — FMemoryWriter ArWriter(UncompressedBuffer);
34   Операция — ArWriter << EQSLocalData
36   Объявляет — const int32 UncompressedSize = UncompressedBuffer.Num();
37   Объявляет — const int32 HeaderSize = sizeof(int32);
38   Вызывает BlobArray.Init(0, HeaderSize + FMath::TruncToInt(1.1f * UncompressedSize))
40   Объявляет — int32 CompressedSize = BlobArray.Num() - HeaderSize;
41   Объявляет — uint8* DestBuffer = BlobArray.GetData();
42   Вызывает FMemory::Memcpy(DestBuffer, &UncompressedSize, HeaderSize)
43   Обновляет DestBuffer операцией += с HeaderSize
45   Вызывает FCompression::CompressMemory(NAME_Zlib, (void*)DestBuffer, CompressedSize, (void*)UncompressedBuffer.GetData(), UncompressedSize, COMPRESS_BiasMemory)
47   Вызывает BlobArray.SetNum(CompressedSize + HeaderSize, EAllowShrinking::No)
```

<a id="sym-1159701"></a>

## UEnvQueryDebugHelpers::QueryToDebugData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 51 · function

```
void UEnvQueryDebugHelpers::QueryToDebugData(FEnvQueryInstance & Query,EQSDebug::FQueryData & EQSLocalData,int32 MaxItemsToStore)
```

AST · строки 51–113

```
54 Вызывает EQSLocalData.Reset()
56 Вызывает FEQSSceneProxy::CollectEQSData(&Query, &Query, 1.0f, true, EQSLocalData.SolidSpheres, EQSLocalData.Texts, EQSLocalData.RenderDebugHelpers)
59 Объявляет — const int32 FirstItemIndex = 0;
61 Объявляет — const int32 NumTests = Query.ItemDetails.IsValidIndex(0) ? Query.ItemDetails[0].TestResults.Num() : 0;
62 Объявляет — const int32 NumItems = FMath::Min(MaxItemsToStore, Query.NumValidItems);
64 Записывает в EQSLocalData.Name значение Query.QueryName
65 Записывает в EQSLocalData.Id значение Query.QueryID
66 Вызывает EQSLocalData.Items.Reset(NumItems)
67 Вызывает EQSLocalData.Tests.Reset(NumTests)
68 Записывает в EQSLocalData.NumValidItems значение Query.NumValidItems
70 Объявляет — UEnvQueryItemType* ItemCDO = Query.ItemType.GetDefaultObject();
71 Цикл — for (int32 ItemIdx = 0; ItemIdx < NumItems; ItemIdx++)
73   Объявляет — EQSDebug::FItemData ItemInfo;
74   Записывает в ItemInfo.ItemIdx значение ItemIdx + FirstItemIndex
75   Записывает в ItemInfo.TotalScore значение Query.Items[ItemInfo.ItemIdx].Score
77   Объявляет — const uint8* ItemData = Query.RawData.GetData() + Query.Items[ItemInfo.ItemIdx].DataOffset;
78   Записывает в ItemInfo.Desc значение FString::Printf(TEXT("[%d] %s"), ItemInfo.ItemIdx, *ItemCDO->GetDescription(ItemData))
80   Вызывает ItemInfo.TestValues.Reserve(NumTests)
81   Вызывает ItemInfo.TestScores.Reserve(NumTests)
82   Цикл — for (int32 TestIdx = 0; TestIdx < NumTests; TestIdx++)
84     Объявляет — const float ScoreN = Query.ItemDetails[ItemInfo.ItemIdx].TestResults[TestIdx];
85     Объявляет — const float ScoreW = Query.ItemDetails[ItemInfo.ItemIdx].TestWeightedScores[TestIdx];
87     Вызывает ItemInfo.TestValues.Add(ScoreN)
88     Вызывает ItemInfo.TestScores.Add(ScoreW)
91   Вызывает EQSLocalData.Items.Add(ItemInfo)
94 Объявляет — const int32 NumAllTests = Query.Options[Query.OptionIndex].Tests.Num();
95 Цикл — for (int32 TestIdx = 0; TestIdx < NumAllTests; TestIdx++)
97   Объявляет — EQSDebug::FTestData TestInfo;
99   Объявляет — UEnvQueryTest* TestOb = Query.Options[Query.OptionIndex].Tests[TestIdx];
100   Записывает в TestInfo.ShortName значение TestOb->GetDescriptionTitle().ToString()
101   Записывает в TestInfo.Detailed значение TestOb->GetDescriptionDetails().ToString().Replace(TEXT("\n"), TEXT(", "))
103   Вызывает EQSLocalData.Tests.Add(TestInfo)
106 Записывает в EQSLocalData.UsedOption значение Query.OptionIndex
107 Объявляет — const int32 NumOptions = Query.Options.Num();
108 Цикл — for (int32 OptionIndex = 0; OptionIndex < NumOptions; ++OptionIndex)
110   Объявляет — const FString UserName = Query.Options[OptionIndex].Generator->OptionName;
111   Вызывает EQSLocalData.Options.Add(UserName.Len() > 0 ? UserName : Query.Options[OptionIndex].Generator->GetName())
```

<a id="sym-1159702"></a>

## UEnvQueryDebugHelpers::BlobArrayToDebugData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 115 · function

```
void UEnvQueryDebugHelpers::BlobArrayToDebugData(const TArray<uint8> & BlobArray,EQSDebug::FQueryData & EQSLocalData,bool bUseCompression)
```

AST · строки 115–139

```
117 Если (!bUseCompression)
119   Объявляет — FMemoryReader ArReader(BlobArray);
120   Операция — ArReader << EQSLocalData
122 Иначе
124   Объявляет — TArray<uint8> UncompressedBuffer;
125   Объявляет — int32 UncompressedSize = 0;
126   Объявляет — const int32 HeaderSize = sizeof(int32);
127   Объявляет — uint8* SrcBuffer = (uint8*)BlobArray.GetData();
128   Вызывает FMemory::Memcpy(&UncompressedSize, SrcBuffer, HeaderSize)
129   Обновляет SrcBuffer операцией += с HeaderSize
130   Объявляет — const int32 CompressedSize = BlobArray.Num() - HeaderSize;
132   Вызывает UncompressedBuffer.AddZeroed(UncompressedSize)
134   Вызывает FCompression::UncompressMemory(NAME_Zlib, (void*)UncompressedBuffer.GetData(), UncompressedSize, SrcBuffer, CompressedSize)
135   Объявляет — FMemoryReader ArReader(UncompressedBuffer);
137   Операция — ArReader << EQSLocalData
```

<a id="sym-1159703"></a>

## __anon1b83e8450111::DrawEQSItemDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 154 · function

```
void __anon1b83e8450111::DrawEQSItemDetails(const EQSDebug::FQueryData & EQSLocalData,int32 ItemIdx,FVisualLogLine & LogLine)
```

AST · строки 154–178

```
156 Объявляет — const EQSDebug::FItemData& ItemData = EQSLocalData.Items[ItemIdx];
158 Вызывает PRINT_TABLE_ROW(ItemData.Desc, LogLine.Line, 27)
160 Вызывает PRINT_TABLE_ROW(FString::Printf(TEXT(" | %.2f"), ItemData.TotalScore), LogLine.Line, 8)
162 Объявляет — const int32 NumTests = ItemData.TestScores.Num();
163 Объявляет — float TotalWeightedScore = 0.0f;
164 Цикл — for (int32 Idx = 0; Idx < NumTests; Idx++)
166   Обновляет TotalWeightedScore операцией += с ItemData.TestScores[Idx]
169 Цикл — for (int32 Idx = 0; Idx < NumTests; Idx++)
171   Объявляет — const float ScoreW = ItemData.TestScores[Idx];
172   Объявляет — const float ScoreN = ItemData.TestValues[Idx];
173   Объявляет — FString DescScoreW = FString::Printf(TEXT("%.2f"), ScoreW);
174   Объявляет — FString DescScoreN = (ScoreN == UEnvQueryTypes::SkippedItemValue) ? TEXT("SKIP") : FString::Printf(TEXT("%.2f"), ScoreN);
176   Вызывает PRINT_TABLE_ROW(FString(" | ") + DescScoreW + FString(" ") + DescScoreN, LogLine.Line, 15)
```

<a id="sym-1159704"></a>

## UEnvQueryDebugHelpers::LogQueryInternal

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryDebugHelpers.cpp, строка 181 · function

```
void UEnvQueryDebugHelpers::LogQueryInternal(FEnvQueryInstance & Query,const FName & CategoryName,ELogVerbosity::Type Verbosity,double TimeSeconds,FVisualLogEntry * CurrentEntry)
```

AST · строки 181–238

```
183 Объявляет — const int32 UniqueId = FVisualLogger::Get().GetUniqueId(TimeSeconds);
185 Объявляет — EQSDebug::FQueryData EQSLocalData;
186 Вызывает UEnvQueryDebugHelpers::QueryToDebugData(Query, EQSLocalData)
188 Объявляет — TArray<uint8> BlobArray;
189 Вызывает DebugDataToBlobArray(EQSLocalData, BlobArray)
191 Объявляет — const FString AdditionalLogInfo = FString::Printf(TEXT("Executed EQS: \n - Name: '%s' (id=%d, option=%d),\n - All Items: %d,\n - ValidItems: %d"), *Query.QueryName, Query.QueryID, Query.OptionIndex, Query.ItemDetails.Num(), Query.NumValidItems);
192 Объявляет — FVisualLogLine Line(CategoryName, Verbosity, AdditionalLogInfo, Query.QueryID);
193 Записывает в Line.TagName значение *EVisLogTags::TAG_EQS
194 Записывает в Line.UniqueId значение UniqueId
196 Записывает в CurrentEntry->AddDataBlock(EVisLogTags::TAG_EQS, BlobArray, CategoryName, Verbosity).UniqueId значение UniqueId
199 Если (EQSLocalData.NumValidItems > 0)
201   Объявляет — const int32 NumTests = EQSLocalData.Tests.Num();
202   Обновляет Line.Line операцией += с FString("\n")
205   Объявляет — const int32 NumItems = EQSLocalData.Items.Num();
208   Объявляет — const FEnvQueryOptionInstance& Option = Query.Options[Query.OptionIndex];
209   Цикл — for (int32 TestIdx = 0; TestIdx < NumTests; TestIdx++)
211     Обновляет Line.Line операцией += с FString::Printf(TEXT("%d: %s\n"), TestIdx, *Option.Tests[TestIdx]->GetDescriptionTitle().ToString())
216   Объявляет — FString HeaderString;
217   Вызывает PRINT_TABLE_ROW(TEXT("Item "), HeaderString, 27)
219   Вызывает PRINT_TABLE_ROW(TEXT(" | Score"), HeaderString, 8)
221   Цикл — for (int32 TestIdx = 0; TestIdx < NumTests; TestIdx++)
223     Вызывает PRINT_TABLE_ROW(FString::Printf(TEXT(" | Test %d  "), TestIdx), HeaderString, 15)
226   Обновляет Line.Line операцией += с HeaderString
228   Обновляет Line.Line операцией += с FString("\n")
231   Цикл — for (int32 Idx = 0; Idx < NumItems; Idx++)
233     Вызывает DrawEQSItemDetails(EQSLocalData, Idx, Line)
234     Обновляет Line.Line операцией += с FString("\n")
237 Вызывает CurrentEntry->LogLines.Add(Line)
```

<a id="sym-1159705"></a>

## UEnvQueryGenerator::UEnvQueryGenerator

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryGenerator.cpp, строка 7 · function

```
UEnvQueryGenerator::UEnvQueryGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в bAutoSortTests значение true
10 Записывает в bCanRunAsync значение false
```

<a id="sym-1159706"></a>

## UEnvQueryGenerator::UpdateNodeVersion

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryGenerator.cpp, строка 13 · function

```
void UEnvQueryGenerator::UpdateNodeVersion()
```

Выполняет присваивание VerNum из EnvQueryGeneratorVersion::Latest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в VerNum значение EnvQueryGeneratorVersion::Latest
```

<a id="sym-1159707"></a>

## UEnvQueryGenerator::GetNormalizationOption

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryGenerator.cpp, строка 18 · function

```
EEnvQueryResultNormalizationOption UEnvQueryGenerator::GetNormalizationOption() const
```

AST · строки 18–21

```
20 Возвращает EnvQueryResultNormalizationOption
```

<a id="sym-1159708"></a>

## UEnvQueryGenerator::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryGenerator.cpp, строка 23 · function

```
void UEnvQueryGenerator::PostLoad()
```

AST · строки 23–27

```
25 Вызывает Super::PostLoad()
26 Вызывает UpdateNodeVersion()
```

<a id="sym-1159709"></a>

## FEnvQueryDebugData::Store

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 29 · function

```
void FEnvQueryDebugData::Store(const FEnvQueryInstance & QueryInstance,const float ExecutionTime,const bool bStepDone)
```

AST · строки 29–43

```
31 Ветка препроцессора — #if USE_EQS_DEBUGGER
32   Объявляет — const int32 GeneratorIdx = (CurrentOptionGeneratorIdx != INDEX_NONE ? CurrentOptionGeneratorIdx : OptionData[QueryInstance.OptionIndex].NumGenerators);
33   Объявляет — const int32 StepIdx = QueryInstance.CurrentTest + GeneratorIdx;
34   Обновляет OptionStats[QueryInstance.OptionIndex].StepData[StepIdx].ExecutionTime операцией += с ExecutionTime
35   Записывает в OptionStats[QueryInstance.OptionIndex].StepData[StepIdx].NumProcessedItems значение QueryInstance.NumProcessedItems
36   Если (bStepDone)
38     Записывает в DebugItemDetails значение QueryInstance.ItemDetails
39     Записывает в DebugItems значение QueryInstance.Items
40     Записывает в RawData значение QueryInstance.RawData
```

<a id="sym-1159710"></a>

## FEnvQueryDebugData::PrepareOption

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 45 · function

```
void FEnvQueryDebugData::PrepareOption(const FEnvQueryInstance & QueryInstance,const TArray<UEnvQueryGenerator * > & Generators,const int32 NumTests)
```

AST · строки 45–70

```
47 Ветка препроцессора — #if USE_EQS_DEBUGGER
48   Объявляет — const int32 NumGenerators = FMath::Max(Generators.Num(), 1);
49   Объявляет — const int32 NumSteps = NumGenerators + NumTests;
51   Вызывает OptionStats.AddDefaulted(1)
52   Вызывает OptionStats.Last().StepData.AddZeroed(NumSteps)
53   Записывает в OptionStats.Last().NumRuns значение 1
55   Записывает в OptionData[QueryInstance.OptionIndex].NumGenerators значение NumGenerators
58   Цикл — for (int32 Idx = 0; Idx < Generators.Num(); Idx++)
60     Вызывает check(Generators[Idx])
61     Вызывает OptionData[QueryInstance.OptionIndex].GeneratorNames.Add(Generators[Idx]->GetFName())
64   Вызывает DebugItems.Reset()
65   Вызывает DebugItemDetails.Reset()
66   Вызывает RawData.Reset()
67   Вызывает PerformedTestNames.Reset()
68   Записывает в bSingleItemResult значение false
```

<a id="sym-1159711"></a>

## FEnvQueryDebugProfileData::Add

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 72 · function

```
void FEnvQueryDebugProfileData::Add(const FEnvQueryDebugProfileData & Other)
```

AST · строки 72–101

```
74 Если (Other.OptionStats.Num() > OptionStats.Num())
76   Вызывает OptionStats.AddDefaulted(Other.OptionStats.Num() - OptionStats.Num())
79 Цикл — for (int32 OptionIdx = 0; OptionIdx < Other.OptionStats.Num(); OptionIdx++)
81   Объявляет — const FOptionStat& OtherStat = Other.OptionStats[OptionIdx];
82   Объявляет — FOptionStat& OptionStat = OptionStats[OptionIdx];
84   Если (OptionStat.StepData.Num() < OtherStat.StepData.Num())
86     Вызывает OptionStat.StepData.AddZeroed(OtherStat.StepData.Num() - OptionStat.StepData.Num())
89   Обновляет OptionStat.NumRuns операцией += с OtherStat.NumRuns
90   Цикл — for (int32 StepIdx = 0; StepIdx < OtherStat.StepData.Num(); StepIdx++)
92     Обновляет OptionStat.StepData[StepIdx].ExecutionTime операцией += с OtherStat.StepData[StepIdx].ExecutionTime
93     Обновляет OptionStat.StepData[StepIdx].NumProcessedItems операцией += с OtherStat.StepData[StepIdx].NumProcessedItems
97 Если (Other.OptionData.Num() > OptionData.Num())
99   Записывает в OptionData значение Other.OptionData
```

<a id="sym-1159712"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 110 · function

```
bool FEnvQueryInstance::PrepareContext(UClass * ContextClass,FEnvQueryContextData & ContextData)
```

AST · строки 110–159

```
112 Если (ContextClass == nullptr)
114   Возвращает false
117 Если (ContextClass != UEnvQueryContext_Item::StaticClass())
119   Объявляет — const FEnvQueryInstanceContextCacheItem* CachedData = ContextCache.FindByPredicate([ContextClass](const FEnvQueryInstanceContextCacheItem& Item) { return Item.Class == ContextClass; });
123   Если (CachedData == nullptr)
125     Объявляет — UEnvQueryManager* QueryManager = UEnvQueryManager::GetCurrent(World);
126     Объявляет — const UEnvQueryContext* ContextOb = QueryManager->PrepareLocalContext(ContextClass);
128     Вызывает check(ContextOb)
129     Вызывает ContextOb->ProvideContext(*this, ContextData)
131     Ветка препроцессора — #if STATS
133       Объявляет — const uint32 AllocatedSize = GetContextAllocatedSize();
134       Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, AllocatedSize)
137     Вызывает ContextCache.Add({ContextClass, ContextData})
139     Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, GetContextAllocatedSize())
141   Иначе
143     Записывает в ContextData значение CachedData->ContextData
147 Если (ContextData.NumValues == 0)
149   Вызывает UE_LOGF(LogEQS, Log, "Query [%ls] is missing values for context [%ls], skipping test %d:%d [%ls]", *QueryName, *UEnvQueryTypes::GetShortTypeName(ContextClass).ToString(), OptionIndex, CurrentTest, CurrentTest >=0 ? *UEnvQueryTypes::GetShortTypeName(Options[OptionIndex].Tests[CurrentTest]).ToString() : TEXT("Generator") )
155   Возвращает false
158 Возвращает true
```

<a id="sym-1159713"></a>

## FEnvQueryInstance::PrepareContext::__anon451be6000102

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 120 · function

```
FEnvQueryInstance::PrepareContext::__anon451be6000102(const FEnvQueryInstanceContextCacheItem& Item)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [ContextClass]
121 Возвращает Item.Class == ContextClass
```

<a id="sym-1159714"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 161 · function

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FEnvQuerySpatialData> & Data)
```

AST · строки 161–187

```
163 Если (Context == NULL)
165   Возвращает false
168 Объявляет — FEnvQueryContextData ContextData;
169 Объявляет — const bool bSuccess = PrepareContext(Context, ContextData);
171 Если (bSuccess && ContextData.ValueType && ContextData.ValueType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
173   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = (UEnvQueryItemType_VectorBase*)ContextData.ValueType->GetDefaultObject();
174   Объявляет — const uint16 DefTypeValueSize = DefTypeOb->GetValueSize();
175   Объявляет — uint8* ContextRawData = ContextData.RawData.GetData();
177   Вызывает Data.SetNumUninitialized(ContextData.NumValues)
178   Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
180     Записывает в Data[ValueIndex].Location значение DefTypeOb->GetItemLocation(ContextRawData)
181     Записывает в Data[ValueIndex].Rotation значение DefTypeOb->GetItemRotation(ContextRawData)
182     Обновляет ContextRawData операцией += с DefTypeValueSize
186 Возвращает bSuccess
```

<a id="sym-1159715"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 189 · function

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FVector> & Data)
```

AST · строки 189–223

```
191 Если (Context == NULL)
193   Возвращает false
196 Объявляет — FEnvQueryContextData ContextData;
197 Объявляет — const bool bSuccess = PrepareContext(Context, ContextData);
199 Если (bSuccess && ContextData.ValueType && ContextData.ValueType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
201   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = (UEnvQueryItemType_VectorBase*)ContextData.ValueType->GetDefaultObject();
202   Объявляет — const uint16 DefTypeValueSize = DefTypeOb->GetValueSize();
203   Объявляет — uint8* ContextRawData = (uint8*)ContextData.RawData.GetData();
205   Вызывает Data.Reserve(ContextData.NumValues)
206   Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
208     Объявляет — const FVector ItemLocation = DefTypeOb->GetItemLocation(ContextRawData);
209     Если (FAISystem::IsValidLocation(ItemLocation))
211       Вызывает Data.Add(ItemLocation)
213     Обновляет ContextRawData операцией += с DefTypeValueSize
216   Если (Data.Num() != ContextData.NumValues)
218     Вызывает UE_LOGF(LogEQS, Warning, "FEnvQuery::PrepareContext found %d invalid vectors from context %ls", ContextData.NumValues - Data.Num(), *Context->GetPathName())
222 Возвращает Data.Num() > 0
```

<a id="sym-1159716"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 225 · function

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FRotator> & Data)
```

AST · строки 225–259

```
227 Если (Context == NULL)
229   Возвращает false
232 Объявляет — FEnvQueryContextData ContextData;
233 Объявляет — const bool bSuccess = PrepareContext(Context, ContextData);
235 Если (bSuccess && ContextData.ValueType && ContextData.ValueType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
237   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = (UEnvQueryItemType_VectorBase*)ContextData.ValueType->GetDefaultObject();
238   Объявляет — const uint16 DefTypeValueSize = DefTypeOb->GetValueSize();
239   Объявляет — uint8* ContextRawData = ContextData.RawData.GetData();
241   Вызывает Data.Reserve(ContextData.NumValues)
242   Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
244     Объявляет — const FRotator ItemRotation = DefTypeOb->GetItemRotation(ContextRawData);
245     Если (FAISystem::IsValidRotation(ItemRotation))
247       Вызывает Data.Add(ItemRotation)
249     Обновляет ContextRawData операцией += с DefTypeValueSize
252   Если (Data.Num() != ContextData.NumValues)
254     Вызывает UE_LOGF(LogEQS, Warning, "FEnvQuery::PrepareContext found %d invalid rotators from context %ls", ContextData.NumValues - Data.Num(), *Context->GetPathName())
258 Возвращает Data.Num() > 0
```

<a id="sym-1159717"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 261 · function

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<AActor * > & Data)
```

AST · строки 261–290

```
263 Если (Context == NULL)
265   Возвращает false
268 Объявляет — FEnvQueryContextData ContextData;
269 Объявляет — const bool bSuccess = PrepareContext(Context, ContextData);
271 Если (bSuccess && ContextData.ValueType && ContextData.ValueType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass()))
273   Объявляет — UEnvQueryItemType_ActorBase* DefTypeOb = (UEnvQueryItemType_ActorBase*)ContextData.ValueType->GetDefaultObject();
274   Объявляет — const uint16 DefTypeValueSize = DefTypeOb->GetValueSize();
275   Объявляет — uint8* ContextRawData = ContextData.RawData.GetData();
277   Вызывает Data.Reserve(ContextData.NumValues)
278   Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
280     Объявляет — AActor* Actor = DefTypeOb->GetActor(ContextRawData);
281     Если (Actor)
283       Вызывает Data.Add(Actor)
285     Обновляет ContextRawData операцией += с DefTypeValueSize
289 Возвращает Data.Num() > 0
```

<a id="sym-1159718"></a>

## FEnvQueryInstance::ExecuteOneStep

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 292 · function

```
void FEnvQueryInstance::ExecuteOneStep(double TimeLimit)
```

AST · строки 292–521

```
294 Если (!Owner.IsValid())
296   Вызывает MarkAsOwnerLost()
297   Завершает вызов без значения
300 Вызывает check(IsFinished() == false)
302 Если (!Options.IsValidIndex(OptionIndex))
304   Записывает в NumValidItems значение 0
305   Вызывает FinalizeQuery()
306   Завершает вызов без значения
309 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_ExecuteOneStep)
311 Объявляет — FEnvQueryOptionInstance& OptionItem = Options[OptionIndex];
312 Объявляет — double StepStartTime = FPlatformTime::Seconds();
314 Объявляет — const bool bDoingLastTest = (CurrentTest >= OptionItem.Tests.Num() - 1);
315 Объявляет — bool bStepDone = true;
316 Записывает в bIsCurrentlyRunningAsync значение false
317 Записывает в CurrentStepTimeLimit значение TimeLimit
319 Если (CurrentTest < 0)
321   Объявляет — bool bRunGenerator = true;
322   Ветка препроцессора — #if USE_EQS_DEBUGGER
323     Объявляет — int32 LastValidItems = 0;
325   Если (!OptionItem.Generator->IsCurrentlyRunningAsync())
327     Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_GeneratorTime)
328     Вызывает DEC_DWORD_STAT_BY(STAT_AI_EQS_NumItems, Items.Num())
330     Вызывает RawData.Reset()
331     Вызывает Items.Reset()
332     Записывает в ItemType значение OptionItem.ItemType
333     Записывает в bPassOnSingleResult значение false
334     Записывает в ValueSize значение (ItemType->GetDefaultObject<UEnvQueryItemType>())->GetValueSize()
336     Ветка препроцессора — #if USE_EQS_DEBUGGER
337       Если (bStoreDebugInfo)
339         Объявляет — UEnvQueryGenerator_Composite* CompositeGen = Cast<UEnvQueryGenerator_Composite>(OptionItem.Generator);
340         Объявляет — TArray<UEnvQueryGenerator*> GeneratorList;
342         Если (CompositeGen)
345           Вызывает GeneratorList.Append(CompositeGen->Generators)
346           Цикл — for (int32 InnerIdx = 0; InnerIdx < GeneratorList.Num(); InnerIdx++)
348             Объявляет — UEnvQueryGenerator_Composite* InnerCompositeGen = Cast<UEnvQueryGenerator_Composite>(GeneratorList[InnerIdx]);
349             Если (InnerCompositeGen)
351               Вызывает GeneratorList.Append(InnerCompositeGen->Generators)
352               Вызывает GeneratorList.RemoveAt(InnerIdx, EAllowShrinking::No)
353               Операция — InnerIdx--
358         Вызывает DebugData.PrepareOption(*this, GeneratorList, OptionItem.Tests.Num())
361         Если (GeneratorList.Num())
363           Записывает в bRunGenerator значение false
364           Записывает в DebugData.CurrentOptionGeneratorIdx значение 0
365           Цикл — for (int32 GeneratorIdx = 0; GeneratorIdx < GeneratorList.Num() - 1; GeneratorIdx++)
368             Объявляет — FScopeCycleCounterUObject GeneratorScope(GeneratorList[GeneratorIdx]);
369             Вызывает GeneratorList[GeneratorIdx]->GenerateItems(*this)
372             Объявляет — const double GenTime = FPlatformTime::Seconds();
373             Объявляет — const double StepExecutionTime = GenTime - StepStartTime;
374             Обновляет StepStartTime операцией += с StepExecutionTime
375             Обновляет TotalExecutionTime операцией += с StepExecutionTime
376             Записывает в StartTime значение GenTime
377             Записывает в NumProcessedItems значение Items.Num() - LastValidItems
378             Записывает в LastValidItems значение Items.Num()
379             Операция — DebugData.CurrentOptionGeneratorIdx++
380             Вызывает DebugData.Store(*this, FloatCastChecked<float>(StepExecutionTime, /* Precision */ 1. / 512.), false)
381             Записывает в NumProcessedItems значение 0
385           Объявляет — FScopeCycleCounterUObject GeneratorScope(GeneratorList.Last());
386           Вызывает GeneratorList.Last()->GenerateItems(*this)
388           Записывает в DebugData.CurrentOptionGeneratorIdx значение INDEX_NONE
394   Если (bRunGenerator)
396     Ветка препроцессора — #if !UE_BUILD_SHIPPING
397       Объявляет — const double BeforeGenTime = FPlatformTime::Seconds();
400     Объявляет — FScopeCycleCounterUObject GeneratorScope(OptionItem.Generator);
401     Вызывает OptionItem.Generator->GenerateItems(*this)
403     Ветка препроцессора — #if !UE_BUILD_SHIPPING
404       Объявляет — const double GenTime = FPlatformTime::Seconds() - BeforeGenTime;
405       Если (GenTime >= GenerationTimeWarningSeconds)
407         Вызывает UE_LOGF(LogEQS, Warning, "Query %ls is over generation time warning. %f second (limit is %f second)", *QueryName, GenTime, GenerationTimeWarningSeconds)
412   Обновляет bIsCurrentlyRunningAsync операцией |= с OptionItem.Generator->IsCurrentlyRunningAsync()
413   Записывает в bStepDone значение !bIsCurrentlyRunningAsync
415   Если (bStepDone)
417     Вызывает FinalizeGeneration()
420   Ветка препроцессора — #if USE_EQS_DEBUGGER
421     Записывает в NumProcessedItems значение Items.Num() - LastValidItems
424 Иначе
424   Если (OptionItem.Tests.IsValidIndex(CurrentTest))
426     Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_TestTime)
428     Объявляет — UEnvQueryTest* TestObject = OptionItem.Tests[CurrentTest];
430     Если (!TestObject->IsCurrentlyRunningAsync())
433       Записывает в bPassOnSingleResult значение (bDoingLastTest && Mode == EEnvQueryRunMode::SingleResult && TestObject->CanRunAsFinalCondition())
435       Если (bPassOnSingleResult && (CurrentTestStartingItem == 0))
438         Объявляет — bool bSortTests = false;
439         Цикл — for (int32 TestIndex = 0; TestIndex < OptionItem.Tests.Num() - 1; ++TestIndex)
441           Если (OptionItem.Tests[TestIndex]->TestPurpose != EEnvTestPurpose::Filter)
444             Записывает в bSortTests значение true
445             Выходит из ближайшего цикла или switch — break;
449         Если (bSortTests)
451           Вызывает SortScores()
456     Объявляет — const int32 ItemsAlreadyProcessed = CurrentTestStartingItem;
459     Объявляет — FScopeCycleCounterUObject TestScope(TestObject);
460     Вызывает TestObject->RunTest(*this)
463     Обновляет bIsCurrentlyRunningAsync операцией |= с TestObject->IsCurrentlyRunningAsync()
464     Записывает в bStepDone значение !bIsCurrentlyRunningAsync && (CurrentTestStartingItem >= Items.Num() || bFoundSingleResult // or no items processed ==> this means error, unless this test is running async || (ItemsAlreadyProcessed == CurrentTestStartingItem))
468     Если (bStepDone)
470       Вызывает FinalizeTest()
473   Иначе
475     Вызывает UE_LOGF(LogEQS, Warning, "Query [%ls] is trying to execute non existing test! [option:%d test:%d]", *QueryName, OptionIndex, CurrentTest)
479 Объявляет — const double StepExecutionTime = FPlatformTime::Seconds() - StepStartTime;
480 Обновляет TotalExecutionTime операцией += с StepExecutionTime
482 Ветка препроцессора — #if USE_EQS_DEBUGGER
483   Если (bStoreDebugInfo && !bIsCurrentlyRunningAsync)
485     Вызывает DebugData.Store(*this, FloatCastChecked<float>(StepExecutionTime, /* Precision */ 1./512.), bStepDone)
489 Если (bStepDone)
491   Операция — CurrentTest++
492   Записывает в CurrentTestStartingItem значение 0
493   Ветка препроцессора — #if USE_EQS_DEBUGGER
494     Записывает в NumProcessedItems значение 0
499 Если (!bIsCurrentlyRunningAsync && IsFinished() == false && (OptionItem.Tests.Num() == CurrentTest || NumValidItems <= 0))
501   Если (NumValidItems > 0)
504     Вызывает FinalizeQuery()
506   Иначе
509     Если (OptionIndex + 1 >= Options.Num())
512       Вызывает FinalizeQuery()
514     Иначе
516       Операция — OptionIndex++
517       Записывает в CurrentTest значение -1
```

<a id="sym-1159719"></a>

## FEnvQueryInstance::GetExecutionTimeDescription

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 523 · function

```
FString FEnvQueryInstance::GetExecutionTimeDescription() const
```

AST · строки 523–563

```
525 Объявляет — FString Description = FString::Printf(TEXT("Total Execution Time: %.2f ms"), TotalExecutionTime * 1000.);
527 Ветка препроцессора — #if USE_EQS_DEBUGGER
528   Цикл — for (int32 OptionIdx = 0; OptionIdx <= OptionIndex; OptionIdx++)
530     Объявляет — const FEnvQueryOptionInstance& OptionItem = Options[OptionIdx];
531     Объявляет — const int32 LastTestIndex = IsFinished() ? (OptionItem.Tests.Num() - 1) : CurrentTest;
532     Объявляет — const int32 NumGenerators = DebugData.OptionData.IsValidIndex(OptionIdx) ? DebugData.OptionData[OptionIdx].NumGenerators : 1;
534     Цикл — for (int32 StepIdx = 0; StepIdx <= LastTestIndex; StepIdx++)
536       Обновляет Description операцией += с (StepIdx < NumGenerators) ? TEXT("\n  generator[") : TEXT("\n    test[")
537       Обновляет Description операцией += с TTypeToString<int32>().ToString((StepIdx < NumGenerators) ? StepIdx : (StepIdx - NumGenerators))
538       Обновляет Description операцией += с TEXT("]: ")
540       Если (DebugData.OptionStats.IsValidIndex(OptionIdx) && DebugData.OptionStats[OptionIdx].StepData.IsValidIndex(StepIdx))
542         Обновляет Description операцией += с FString::Printf(TEXT("%.2f ms (items:%d)"), DebugData.OptionStats[OptionIdx].StepData[StepIdx].ExecutionTime * 1000.0f, DebugData.OptionStats[OptionIdx].StepData[StepIdx].NumProcessedItems)
546       Иначе
548         Обновляет Description операцией += с TEXT("N/A")
551       Обновляет Description операцией += с FString::Printf(TEXT(" (%s)"), StepIdx >= NumGenerators ? (OptionItem.Tests.IsValidIndex(StepIdx - NumGenerators) ? *GetNameSafe(OptionItem.Tests[StepIdx - NumGenerators]) : TEXT("unknown test!")) : (DebugData.OptionData.IsValidIndex(OptionIdx) && DebugData.OptionData[OptionIdx].GeneratorNames.Num() ? (DebugData.OptionData[OptionIdx].GeneratorNames.IsValidIndex(StepIdx) ? *DebugData.OptionData[OptionIdx].GeneratorNames[StepIdx].ToString() : TEXT("unknown generator!")) : *GetNameSafe(OptionItem.Generator)))
558   Ветка препроцессора — #else
559     Обновляет Description операцией += с TEXT(" (detailed data not available without USE_EQS_DEBUGGER)")
562 Возвращает Description
```

<a id="sym-1159720"></a>

## FEnvQueryInstance::Log

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 566 · function

```
void FEnvQueryInstance::Log(const FString Msg) const
```

Передаёт управление UE_LOGF с аргументами LogEQS, Warning, "%ls", *Msg. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает UE_LOGF(LogEQS, Warning, "%ls", *Msg)
```

<a id="sym-1159721"></a>

## FEnvQueryInstance::ReserveItemData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 572 · function

```
void FEnvQueryInstance::ReserveItemData(const int32 NumAdditionalItems)
```

AST · строки 572–579

```
574 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize())
576 Вызывает RawData.Reserve(RawData.Num() + (NumAdditionalItems * ValueSize))
578 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize())
```

<a id="sym-1159722"></a>

## FEnvQueryInstance::FItemIterator::FItemIterator

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 581 · function

```
FEnvQueryInstance::FItemIterator::FItemIterator(const UEnvQueryTest * QueryTest,FEnvQueryInstance & QueryInstance,int32 StartingItemIndex)
```

Границы Ctags · строки 581–592

```
584 Вызывает check(QueryTest)
586 Записывает в CachedFilterOp значение QueryTest->MultipleContextFilterOp.GetIntValue()
587 Записывает в CachedScoreOp значение QueryTest->MultipleContextScoreOp.GetIntValue()
588 Записывает в bIsFiltering значение (QueryTest->TestPurpose == EEnvTestPurpose::Filter) || (QueryTest->TestPurpose == EEnvTestPurpose::FilterAndScore)
590 Записывает в Deadline значение QueryInstance.CurrentStepTimeLimit > 0.0 ? (FPlatformTime::Seconds() + QueryInstance.CurrentStepTimeLimit) : -1.0
591 Вызывает InitItemScore()
```

<a id="sym-1159723"></a>

## FEnvQueryInstance::FItemIterator::HandleFailedTestResult

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 594 · function

```
void FEnvQueryInstance::FItemIterator::HandleFailedTestResult()
```

Границы Ctags · строки 594–602

```
596 Записывает в ItemScore значение -1.f
597 Вызывает Instance.Items[CurrentItem].Discard()
598 Ветка препроцессора — #if USE_EQS_DEBUGGER
599   Записывает в Instance.ItemDetails[CurrentItem].FailedTestIndex значение Instance.CurrentTest
601 Операция — Instance.NumValidItems--
```

<a id="sym-1159724"></a>

## FEnvQueryInstance::FItemIterator::StoreTestResult

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 604 · function

```
void FEnvQueryInstance::FItemIterator::StoreTestResult()
```

Границы Ctags · строки 604–653

```
606 Вызывает CheckItemPassed()
607 Вызывает eqs_ensure(FMath::IsNaN(ItemScore) == false)
609 Ветка препроцессора — #if USE_EQS_DEBUGGER
610   Операция — Instance.NumProcessedItems++
613 Если (Instance.IsInSingleItemFinalSearch())
617   Если (bPassed)
619     Если (bForced)
622       Записывает в Instance.ItemDetails[CurrentItem].TestResults[Instance.CurrentTest] значение ItemScore
625     Вызывает Instance.PickSingleItem(CurrentItem)
626     Записывает в Instance.bFoundSingleResult значение true
628   Иначе
628     Если (!bPassed)
630       Вызывает HandleFailedTestResult()
633 Иначе
635   Если (!bPassed && bIsFiltering)
637     Вызывает HandleFailedTestResult()
639   Иначе
639     Если (CachedScoreOp == EEnvTestScoreOperator::AverageScore && !bForced)
641       Если (NumPassedForItem != 0)
643         Обновляет ItemScore операцией /= с NumPassedForItem
645       Иначе
647         Записывает в ItemScore значение 0
651   Записывает в Instance.ItemDetails[CurrentItem].TestResults[Instance.CurrentTest] значение ItemScore
```

<a id="sym-1159725"></a>

## FEnvQueryInstance::NormalizeScores

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 655 · function

```
void FEnvQueryInstance::NormalizeScores()
```

AST с фрагментами · строки 655–690

```
659 Вызывает check(NumValidItems <= Items.Num())
661 Объявляет — float MinScore = 0.f;
662 Объявляет — float MaxScore = -BIG_NUMBER;
664 Объявляет — FEnvQueryItem* ItemInfo = Items.GetData();
665 Цикл — for (int32 ItemIndex = 0; ItemIndex < NumValidItems; ItemIndex++, ItemInfo++)
667   Вызывает ensure(ItemInfo->IsValid())
669   Записывает в MinScore значение FMath::Min(MinScore, ItemInfo->Score)
670   Записывает в MaxScore значение FMath::Max(MaxScore, ItemInfo->Score)
673 Записывает в ItemInfo значение Items.GetData()
674 Если (MinScore == MaxScore)
676   Объявляет — const float Score = (MinScore == 0.f) ? 0.f : 1.f;
677   Цикл — for (int32 ItemIndex = 0; ItemIndex < NumValidItems; ItemIndex++, ItemInfo++)
679     Записывает в ItemInfo->Score значение Score
682 Иначе
684   Объявляет — const float ScoreRange = MaxScore - MinScore;
685   Цикл — for (int32 ItemIndex = 0; ItemIndex < NumValidItems; ItemIndex++, ItemInfo++)
687     Записывает в ItemInfo->Score значение (ItemInfo->Score - MinScore) / ScoreRange
```

<a id="sym-1159726"></a>

## FEnvQueryInstance::SortScores

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 692 · function

```
void FEnvQueryInstance::SortScores()
```

AST · строки 692–723

```
694 Объявляет — const int32 NumItems = Items.Num();
695 Ветка препроцессора — #if USE_EQS_DEBUGGER
696   Операция — struct FSortHelperForDebugData { FEnvQueryItem Item; FEnvQueryItemDetails ItemDetails; FSortHelperForDebugData(const FEnvQueryItem& InItem, FEnvQueryItemDetails& InDebugDetails) : Item(InItem), ItemDetails(InDebugDetails) {} bool operator<(const FSortHelperForDebugData& Other) const { return Item < Other.Item; } }
707   Объявляет — TArray<FSortHelperForDebugData> AllData;
708   Вызывает AllData.Reserve(NumItems)
709   Цикл — for (int32 Index = 0; Index < NumItems; ++Index)
711     Вызывает AllData.Add(FSortHelperForDebugData(Items[Index], ItemDetails[Index]))
713   Вызывает AllData.Sort(TGreater<FSortHelperForDebugData>())
715   Цикл — for (int32 Index = 0; Index < NumItems; ++Index)
717     Записывает в Items[Index] значение AllData[Index].Item
718     Записывает в ItemDetails[Index] значение AllData[Index].ItemDetails
720   Ветка препроцессора — #else
721     Вызывает Items.Sort(TGreater<FEnvQueryItem>())
```

<a id="sym-1159727"></a>

## FEnvQueryInstance::SortScores::FSortHelperForDebugData::FSortHelperForDebugData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 701 · function

```
FEnvQueryInstance::SortScores::FSortHelperForDebugData::FSortHelperForDebugData(const FEnvQueryItem & InItem,FEnvQueryItemDetails & InDebugDetails)
```

AST · строки 701–701

```
701 Инициализирует — : Item(InItem), ItemDetails(InDebugDetails)
701 Пустое тело функции.
```

<a id="sym-1159728"></a>

## FEnvQueryInstance::SortScores::FSortHelperForDebugData::operator <

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 702 · function

```
bool FEnvQueryInstance::SortScores::FSortHelperForDebugData::operator <(const FSortHelperForDebugData & Other) const
```

Результат определяет оператор < для левого операнда Item и правого операнда Other.Item.

AST · строки 702–705

```
704 Возвращает Item < Other.Item
```

<a id="sym-1159729"></a>

## FEnvQueryInstance::StripRedundantData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 725 · function

```
void FEnvQueryInstance::StripRedundantData()
```

AST · строки 725–734

```
727 Ветка препроцессора — #if USE_EQS_DEBUGGER
728   Если (bStoreDebugInfo)
730     Записывает в DebugData значение FEnvQueryDebugData()
733 Вызывает Items.SetNum(NumValidItems)
```

<a id="sym-1159730"></a>

## FEnvQueryInstance::PickRandomItemOfScoreAtLeast

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 736 · function

```
void FEnvQueryInstance::PickRandomItemOfScoreAtLeast(float MinScore)
```

AST · строки 736–751

```
739 Объявляет — int32 NumBestItems = NumValidItems;
740 Цикл — for (int32 ItemIndex = 1; ItemIndex < NumValidItems; ItemIndex++)
742   Если (Items[ItemIndex].Score < MinScore)
744     Записывает в NumBestItems значение ItemIndex
745     Выходит из ближайшего цикла или switch — break;
750 Вызывает PickSingleItem(UAISystem::GetRandomStream().RandHelper(NumBestItems))
```

<a id="sym-1159731"></a>

## FEnvQueryInstance::PickSingleItem

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 753 · function

```
void FEnvQueryInstance::PickSingleItem(int32 ItemIndex)
```

AST с фрагментами · строки 753–799

```
755 Вызывает check(Items.Num() > 0)
757 Если (Items.IsValidIndex(ItemIndex) == false)
759   Вызывает UE_LOGF(LogEQS, Warning , "Query [%ls] tried to pick item %d as best item, but this index is out of scope (num items: %d). Falling back to item 0." , *QueryName, ItemIndex, Items.Num())
762   Записывает в ItemIndex значение 0
765 Объявляет — FEnvQueryItem BestItem;
768 Записывает в BestItem.Score значение Items[ItemIndex].Score
769 Записывает в BestItem.DataOffset значение Items[ItemIndex].DataOffset
771 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Items.GetAllocatedSize())
773 Ветка препроцессора — #if USE_EQS_DEBUGGER
774   Если (bStoreDebugInfo)
776     Вызывает Items.Swap(0, ItemIndex)
777     Вызывает ItemDetails.Swap(0, ItemIndex)
779     Записывает в DebugData.bSingleItemResult значение true
787   Иначе
789     Операция — #endif
790     Вызывает Items.Empty(1)
791     Вызывает Items.Add(BestItem)
792     Записывает в NumValidItems значение 1
793     Ветка препроцессора — #if USE_EQS_DEBUGGER
797 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Items.GetAllocatedSize())
```

<a id="sym-1159732"></a>

## FEnvQueryInstance::FinalizeQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 801 · function

```
void FEnvQueryInstance::FinalizeQuery()
```

AST · строки 801–879

```
803 Если (NumValidItems > 0)
805   Объявляет — EEnvQueryResultNormalizationOption NormalizationOption = EEnvQueryResultNormalizationOption::Default;
806   Если (const UEnvQueryGenerator* Generator = Options[OptionIndex].Generator)
808     Записывает в NormalizationOption значение Generator->GetNormalizationOption()
811   Если (Mode == EEnvQueryRunMode::SingleResult)
814     Если (bFoundSingleResult == false && bPassOnSingleResult == false)
816       Вызывает SortScores()
818       Выбор ветви — switch (NormalizationOption)
820         Ветка EEnvQueryResultNormalizationOption::Default
821         Ветка EEnvQueryResultNormalizationOption::Unaltered
822           Выходит из ближайшего цикла или switch — break;
823         Ветка EEnvQueryResultNormalizationOption::Normalized
824           Вызывает NormalizeScores()
825           Выходит из ближайшего цикла или switch — break;
828       Вызывает PickSingleItem(0)
831   Иначе
831     Если (Mode == EEnvQueryRunMode::RandomBest5Pct || Mode == EEnvQueryRunMode::RandomBest25Pct)
833       Вызывает SortScores()
835       Выбор ветви — switch (NormalizationOption)
837         Ветка EEnvQueryResultNormalizationOption::Default
838         Ветка EEnvQueryResultNormalizationOption::Unaltered
839           Выходит из ближайшего цикла или switch — break;
840         Ветка EEnvQueryResultNormalizationOption::Normalized
841           Вызывает NormalizeScores()
842           Выходит из ближайшего цикла или switch — break;
845       Объявляет — const float ScoreRangePct = (Mode == EEnvQueryRunMode::RandomBest5Pct) ? 0.95f : 0.75f;
846       Вызывает PickRandomItemOfScoreAtLeast(Items[0].Score * ScoreRangePct)
848     Иначе
850       Вызывает SortScores()
852       Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Items.GetAllocatedSize())
855       Вызывает Items.SetNum(NumValidItems)
857       Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Items.GetAllocatedSize())
861       Выбор ветви — switch (NormalizationOption)
863         Ветка EEnvQueryResultNormalizationOption::Unaltered
864           Выходит из ближайшего цикла или switch — break;
865         Ветка EEnvQueryResultNormalizationOption::Default
866         Ветка EEnvQueryResultNormalizationOption::Normalized
867           Вызывает NormalizeScores()
868           Выходит из ближайшего цикла или switch — break;
872   Вызывает MarkAsFinishedWithoutIssues()
874 Иначе
876   Вызывает Items.Reset()
877   Вызывает MarkAsFailed()
```

<a id="sym-1159733"></a>

## FEnvQueryInstance::FinalizeGeneration

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 881 · function

```
void FEnvQueryInstance::FinalizeGeneration()
```

AST · строки 881–909

```
883 Объявляет — FEnvQueryOptionInstance& OptionInstance = Options[OptionIndex];
884 Объявляет — const int32 NumTests = OptionInstance.Tests.Num();
886 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, ItemDetails.GetAllocatedSize())
887 Вызывает INC_DWORD_STAT_BY(STAT_AI_EQS_NumItems, Items.Num())
889 Записывает в NumValidItems значение Items.Num()
890 Вызывает ItemDetails.Reset()
891 Записывает в bFoundSingleResult значение false
893 Если (NumValidItems > 0)
895   Вызывает ItemDetails.Reserve(NumValidItems)
896   Цикл — for (int32 ItemIndex = 0; ItemIndex < NumValidItems; ItemIndex++)
898     Вызывает ItemDetails.Add(FEnvQueryItemDetails(NumTests, ItemIndex))
902 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, ItemDetails.GetAllocatedSize())
904 Записывает в ItemTypeVectorCDO значение (ItemType && ItemType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass())) ? ItemType->GetDefaultObject<UEnvQueryItemType_VectorBase>() : NULL
907 Записывает в ItemTypeActorCDO значение (ItemType && ItemType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass())) ? ItemType->GetDefaultObject<UEnvQueryItemType_ActorBase>() : NULL
```

<a id="sym-1159734"></a>

## FEnvQueryInstance::FinalizeTest

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 911 · function

```
void FEnvQueryInstance::FinalizeTest()
```

AST с фрагментами · строки 911–937

```
913 Объявляет — FEnvQueryOptionInstance& OptionInstance = Options[OptionIndex];
914 Объявляет — const int32 NumTests = OptionInstance.Tests.Num();
916 Объявляет — UEnvQueryTest* TestOb = OptionInstance.Tests[CurrentTest];
917 Ветка препроцессора — #if USE_EQS_DEBUGGER
918   Если (bStoreDebugInfo)
920     Вызывает DebugData.PerformedTestNames.Add(UEnvQueryTypes::GetShortTypeName(TestOb).ToString())
925 Если (IsInSingleItemFinalSearch() == false)
928   Вызывает TestOb->NormalizeItemScores(*this)
930 Иначе
932   Ветка препроцессора — #if USE_EQS_DEBUGGER
933     Если (bStoreDebugInfo == false)
933       Операция — 
935   Вызывает ItemDetails.Reset()
```

<a id="sym-1159735"></a>

## FEnvQueryInstance::GetAllocatedSize

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 940 · function

```
uint32 FEnvQueryInstance::GetAllocatedSize() const
```

AST · строки 940–954

```
942 Объявляет — SIZE_T MemSize = sizeof(*this) + Items.GetAllocatedSize() + RawData.GetAllocatedSize();
943 Обновляет MemSize операцией += с GetContextAllocatedSize()
944 Обновляет MemSize операцией += с NamedParams.GetAllocatedSize()
945 Обновляет MemSize операцией += с ItemDetails.GetAllocatedSize()
946 Обновляет MemSize операцией += с Options.GetAllocatedSize()
948 Цикл — for (int32 OptionCount = 0; OptionCount < Options.Num(); OptionCount++)
950   Обновляет MemSize операцией += с Options[OptionCount].GetAllocatedSize()
953 Возвращает IntCastChecked<uint32>(MemSize)
```

<a id="sym-1159736"></a>

## FEnvQueryInstance::GetContextAllocatedSize

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 956 · function

```
uint32 FEnvQueryInstance::GetContextAllocatedSize() const
```

AST · строки 956–965

```
958 Объявляет — SIZE_T MemSize = ContextCache.GetAllocatedSize();
959 Перебор — for (const FEnvQueryInstanceContextCacheItem& CacheItem : ContextCache)
961   Обновляет MemSize операцией += с CacheItem.ContextData.GetAllocatedSize()
964 Возвращает IntCastChecked<uint32>(MemSize)
```

<a id="sym-1159737"></a>

## FEnvQueryInstance::GetBoundingBox

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstance.cpp, строка 968 · function

```
FBox FEnvQueryInstance::GetBoundingBox() const
```

AST с фрагментами · строки 968–995

```
970 Фрагмент с неоднозначным синтаксисом — const TArray<FEnvQueryItem>& QueryItems = #if USE_EQS_DEBUGGER DebugData.DebugItems.Num() > 0 ? DebugData.DebugItems : #endif // USE_EQS_DEBUGGER Items; const TArray<uint8>& QueryRawData = #if USE_EQS_DEBUGGER DebugData.RawData.Num() > 0 ? DebugData.RawData : #endif // USE_EQS_DEBUGGER RawData; FBox BBox(ForceInit); if (ItemType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass())) { UEnvQueryItemType_VectorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_VectorBase>(); for (int32 Index = 0; Index < QueryItems.Num(); ++Index) { BBox += DefTypeOb->GetItemLocation(QueryRawData.GetData() + QueryItems[Index].DataOffset); } } return BBox;
```

<a id="sym-1159738"></a>

## UEnvQueryInstanceBlueprintWrapper::UEnvQueryInstanceBlueprintWrapper

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 9 · function

```
UEnvQueryInstanceBlueprintWrapper::UEnvQueryInstanceBlueprintWrapper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer) , QueryID(INDEX_NONE)
12 Пустое тело функции.
```

<a id="sym-1159739"></a>

## UEnvQueryInstanceBlueprintWrapper::OnQueryFinished

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 16 · function

```
void UEnvQueryInstanceBlueprintWrapper::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

AST · строки 16–34

```
18 Вызывает check(Result.IsValid())
19 Записывает в QueryResult значение Result
20 Записывает в ItemType значение Result->ItemType
21 Записывает в OptionIndex значение Result->OptionIndex
23 Вызывает OnQueryFinishedEvent.Broadcast(this, Result->GetRawStatus())
26 Записывает в QueryInstance значение nullptr
29 Объявляет — UEnvQueryManager* EnvQueryManager = Cast<UEnvQueryManager>(GetOuter());
30 Если (ensure(EnvQueryManager))
32   Вызывает EnvQueryManager->UnregisterActiveWrapper(*this)
```

<a id="sym-1159740"></a>

## UEnvQueryInstanceBlueprintWrapper::GetItemScore

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 36 · function

```
float UEnvQueryInstanceBlueprintWrapper::GetItemScore(int32 ItemIndex) const
```

AST · строки 36–39

```
38 Возвращает QueryResult.IsValid() ? QueryResult->GetItemScore(ItemIndex) : -1.f
```

<a id="sym-1159741"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsActors

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 41 · function

```
bool UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsActors(TArray<AActor * > & ResultActors) const
```

AST · строки 41–63

```
43 Вызывает ResultActors.Empty()
45 Если (QueryResult.IsValid() && (QueryResult->GetRawStatus() == EEnvQueryStatus::Success) && (ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass()))
50   Если (RunMode != EEnvQueryRunMode::AllMatching)
52     Вызывает ResultActors.Add(QueryResult->GetItemAsActor(0))
54   Иначе
56     Вызывает QueryResult->GetAllAsActors(ResultActors)
59   Возвращает (ResultActors.Num() > 0)
62 Возвращает false
```

<a id="sym-1159742"></a>

## UEnvQueryInstanceBlueprintWrapper::GetResultsAsActors

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 65 · function

```
TArray<AActor * > UEnvQueryInstanceBlueprintWrapper::GetResultsAsActors() const
```

AST · строки 65–84

```
67 Объявляет — TArray<AActor*> Results;
69 Если (QueryResult.IsValid() && (ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass()))
73   Если (RunMode != EEnvQueryRunMode::AllMatching)
75     Вызывает Results.Add(QueryResult->GetItemAsActor(0))
77   Иначе
79     Вызывает QueryResult->GetAllAsActors(Results)
83 Возвращает Results
```

<a id="sym-1159743"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsLocations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 86 · function

```
bool UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsLocations(TArray<FVector> & ResultLocations) const
```

AST · строки 86–106

```
88 Вызывает ResultLocations.Empty()
90 Если (QueryResult.IsValid() && (QueryResult->GetRawStatus() == EEnvQueryStatus::Success))
93   Если (RunMode != EEnvQueryRunMode::AllMatching)
95     Вызывает ResultLocations.Add(QueryResult->GetItemAsLocation(0))
97   Иначе
99     Вызывает QueryResult->GetAllAsLocations(ResultLocations)
102   Возвращает (ResultLocations.Num() > 0)
105 Возвращает false
```

<a id="sym-1159744"></a>

## UEnvQueryInstanceBlueprintWrapper::GetResultsAsLocations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 108 · function

```
TArray<FVector> UEnvQueryInstanceBlueprintWrapper::GetResultsAsLocations() const
```

AST · строки 108–125

```
110 Объявляет — TArray<FVector> Results;
112 Если (QueryResult.IsValid())
114   Если (RunMode != EEnvQueryRunMode::AllMatching)
116     Вызывает Results.Add(QueryResult->GetItemAsLocation(0))
118   Иначе
120     Вызывает QueryResult->GetAllAsLocations(Results)
124 Возвращает Results
```

<a id="sym-1159745"></a>

## UEnvQueryInstanceBlueprintWrapper::RunQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 127 · function

```
void UEnvQueryInstanceBlueprintWrapper::RunQuery(const EEnvQueryRunMode::Type InRunMode,FEnvQueryRequest & QueryRequest)
```

AST · строки 127–141

```
129 Записывает в RunMode значение InRunMode
130 Записывает в QueryID значение QueryRequest.Execute(RunMode, this, &UEnvQueryInstanceBlueprintWrapper::OnQueryFinished)
131 Если (QueryID != INDEX_NONE)
134   Объявляет — UEnvQueryManager* EnvQueryManager = Cast<UEnvQueryManager>(GetOuter());
135   Если (ensure(EnvQueryManager))
137     Вызывает EnvQueryManager->RegisterActiveWrapper(*this)
138     Записывает в QueryInstance значение EnvQueryManager->FindQueryInstance(QueryID)
```

<a id="sym-1159746"></a>

## UEnvQueryInstanceBlueprintWrapper::SetNamedParam

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 143 · function

```
void UEnvQueryInstanceBlueprintWrapper::SetNamedParam(FName ParamName,float Value)
```

AST · строки 143–150

```
145 Объявляет — FEnvQueryInstance* InstancePtr = QueryInstance.Get();
146 Если (InstancePtr != nullptr)
148   Вызывает InstancePtr->NamedParams.Add(ParamName, Value)
```

<a id="sym-1159747"></a>

## UEnvQueryInstanceBlueprintWrapper::SetInstigator

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 152 · function

```
void UEnvQueryInstanceBlueprintWrapper::SetInstigator(const UObject * Object)
```

AST · строки 152–157

```
154 Ветка препроцессора — #if !UE_BUILD_SHIPPING
155   Записывает в Instigator значение Object
```

<a id="sym-1159748"></a>

## UEnvQueryInstanceBlueprintWrapper::IsSupportedForNetworking

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.cpp, строка 159 · function

```
bool UEnvQueryInstanceBlueprintWrapper::IsSupportedForNetworking() const
```

AST · строки 159–175

```
162 Объявляет — FEnvQueryInstance* InstancePtr = QueryInstance.Get();
163 Объявляет — FString InstigatorName = "not available in shipping";
164 Ветка препроцессора — #if !UE_BUILD_SHIPPING
165   Записывает в InstigatorName значение *GetNameSafe(Instigator.Get())
168 Вызывает UE_LOGF(LogEQS, Warning, "%ls can't be replicated over network!\n- Query: %ls\n- Querier:%ls\n- Instigator:%ls", *GetName(), InstancePtr ? *InstancePtr->QueryName : TEXT("instance not found"), InstancePtr ? *GetNameSafe(InstancePtr->Owner.Get()) : TEXT("instance not found"), *InstigatorName)
174 Возвращает false
```

<a id="sym-1159749"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogEQS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1159750"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_AI_EQS_Tick)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159751"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_AI_EQS_TickWork)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159752"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_AI_EQS_TickNotifies)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159753"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_AI_EQS_TickQueryRemovals)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159754"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_AI_EQS_LoadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159755"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_AI_EQS_ExecuteOneStep)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159756"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_AI_EQS_GeneratorTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159757"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 47 · prototype

```
DEFINE_STAT(STAT_AI_EQS_TestTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159758"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 48 · prototype

```
DEFINE_STAT(STAT_AI_EQS_NumInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159759"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 49 · prototype

```
DEFINE_STAT(STAT_AI_EQS_NumItems)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159760"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 50 · prototype

```
DEFINE_STAT(STAT_AI_EQS_InstanceMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159761"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_AI_EQS_AvgInstanceResponseTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159762"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 52 · prototype

```
DEFINE_STAT(STAT_AI_EQS_Debug_StoreQuery)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159763"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 53 · prototype

```
DEFINE_STAT(STAT_AI_EQS_Debug_StoreTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159764"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 54 · prototype

```
DEFINE_STAT(STAT_AI_EQS_Debug_StoreStats)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1159765"></a>

## FEnvQueryRequest::SetNamedParams

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 68 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetNamedParams(const TArray<FEnvNamedValue> & Params)
```

Границы Ctags · строки 68–76

```
70 Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ParamIndex++)
72   Вызывает NamedParams.Add(Params[ParamIndex].ParamName, Params[ParamIndex].Value)
75 Возвращает *this
```

<a id="sym-1159766"></a>

## FEnvQueryRequest::SetDynamicParam

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 78 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetDynamicParam(const FAIDynamicParam & Param,const UBlackboardComponent * BlackboardComponent)
```

Границы Ctags · строки 78–139

```
80 Вызывает checkf(BlackboardComponent || (Param.BBKey.IsSet() == false), TEXT("BBKey.IsSet but no BlackboardComponent provided"))
81 Вызывает ensureMsgf(Param.bAllowBBKey || !Param.BBKey.IsSet(), TEXT("Dynamic Param %s for query template %s doesn't allow BBKey but has a bbkey set."), *Param.ParamName.ToString(), *GetNameSafe(QueryTemplate))
84 Если (Param.bAllowBBKey && Param.BBKey.IsSet() && BlackboardComponent)
87   Выбор ветви — switch (Param.ParamType)
89     Ветка EAIParamType::Float
91       Объявляет — const float Value = BlackboardComponent->GetValue<UBlackboardKeyType_Float>(Param.BBKey.GetSelectedKeyID());
92       Вызывает SetFloatParam(Param.ParamName, Value)
94       Выходит из ближайшего цикла или switch — break;
95     Ветка EAIParamType::Int
97       Объявляет — const int32 Value = BlackboardComponent->GetValue<UBlackboardKeyType_Int>(Param.BBKey.GetSelectedKeyID());
98       Вызывает SetIntParam(Param.ParamName, Value)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка EAIParamType::Bool
103       Объявляет — const bool Value = BlackboardComponent->GetValue<UBlackboardKeyType_Bool>(Param.BBKey.GetSelectedKeyID());
104       Вызывает SetBoolParam(Param.ParamName, Value)
106       Выходит из ближайшего цикла или switch — break;
107     Ветка default
108       Вызывает checkNoEntry()
109       Выходит из ближайшего цикла или switch — break;
112 Иначе
114   Выбор ветви — switch (Param.ParamType)
116     Ветка EAIParamType::Float
118       Вызывает SetFloatParam(Param.ParamName, Param.Value)
120       Выходит из ближайшего цикла или switch — break;
121     Ветка EAIParamType::Int
123       Вызывает SetIntParam(Param.ParamName, static_cast<int32>(Param.Value))
125       Выходит из ближайшего цикла или switch — break;
126     Ветка EAIParamType::Bool
128       Объявляет — bool Result = Param.Value > 0.;
129       Вызывает SetBoolParam(Param.ParamName, Result)
131       Выходит из ближайшего цикла или switch — break;
132     Ветка default
133       Вызывает checkNoEntry()
134       Выходит из ближайшего цикла или switch — break;
138 Возвращает *this
```

<a id="sym-1159767"></a>

## FEnvQueryRequest::Execute

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 141 · function

```
int32 FEnvQueryRequest::Execute(EEnvQueryRunMode::Type RunMode,FQueryFinishedSignature const & FinishDelegate)
```

AST · строки 141–171

```
143 Если (Owner == NULL)
145   Записывает в Owner значение FinishDelegate.GetUObject()
146   Если (Owner == NULL)
148     Вызывает UE_LOGF(LogEQS, Warning, "Unknown owner of request: %ls", *GetNameSafe(QueryTemplate))
149     Возвращает INDEX_NONE
153 Если (World == NULL)
155   Записывает в World значение GEngine->GetWorldFromContextObject(Owner, EGetWorldErrorMode::ReturnNull)
156   Если (World == NULL)
158     Вызывает UE_LOGF(LogEQS, Warning, "Unable to access world with owner: %ls", *GetNameSafe(Owner))
159     Возвращает INDEX_NONE
163 Объявляет — UEnvQueryManager* EnvQueryManager = UEnvQueryManager::GetCurrent(World);
164 Если (EnvQueryManager == NULL)
166   Вызывает UE_LOGF(LogEQS, Warning, "Missing EQS manager!")
167   Возвращает INDEX_NONE
170 Возвращает EnvQueryManager->RunQuery(*this, RunMode, FinishDelegate)
```

<a id="sym-1159768"></a>

## UEnvQueryManager::UEnvQueryManager

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 179 · function

```
UEnvQueryManager::UEnvQueryManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 179–198

```
179 Инициализирует — : Super(ObjectInitializer)
181 Записывает в NextQueryID значение 0
182 Записывает в MaxAllowedTestingTime значение 0.01f
183 Записывает в bTestQueriesUsingBreadth значение true
184 Записывает в NumRunningQueriesAbortedSinceLastUpdate значение 0
186 Записывает в QueryCountWarningThreshold значение 0
187 Записывает в QueryCountWarningInterval значение 30.0
188 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
189   Записывает в LastQueryCountWarningThresholdTime значение -FLT_MAX
192 Ветка препроцессора — #if USE_EQS_DEBUGGER
193   Если (!HasAnyFlags(RF_ClassDefaultObject))
195     Вызывает UEnvQueryManager::DebuggerStats.Empty()
```

<a id="sym-1159769"></a>

## UEnvQueryManager::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 200 · function

```
void UEnvQueryManager::PostLoad()
```

AST · строки 200–204

```
202 Вызывает Super::PostLoad()
203 Вызывает MarkAsGarbage()
```

<a id="sym-1159770"></a>

## UEnvQueryManager::PostInitProperties

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 206 · function

```
void UEnvQueryManager::PostInitProperties()
```

AST · строки 206–215

```
208 Вызывает Super::PostInitProperties()
209 Ветка препроцессора — #if WITH_EDITOR
210   Если (GEditor)
212     Записывает в OnBlueprintCompiledHandle значение GEditor->OnBlueprintCompiled().AddUObject(this, &UEnvQueryManager::OnBlueprintCompiled)
```

<a id="sym-1159771"></a>

## UEnvQueryManager::FinishDestroy

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 217 · function

```
void UEnvQueryManager::FinishDestroy()
```

AST · строки 217–221

```
219 Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll(this)
220 Вызывает Super::FinishDestroy()
```

<a id="sym-1159772"></a>

## UEnvQueryManager::GetCurrent

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 223 · function

```
UEnvQueryManager * UEnvQueryManager::GetCurrent(UWorld * World)
```

AST · строки 223–227

```
225 Объявляет — UAISystem* AISys = UAISystem::GetCurrentSafe(World);
226 Возвращает AISys ? AISys->GetEnvironmentQueryManager() : nullptr
```

<a id="sym-1159773"></a>

## UEnvQueryManager::GetCurrent

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 229 · function

```
UEnvQueryManager * UEnvQueryManager::GetCurrent(const UObject * WorldContextObject)
```

AST · строки 229–234

```
231 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
232 Объявляет — UAISystem* AISys = UAISystem::GetCurrentSafe(World);
233 Возвращает AISys ? AISys->GetEnvironmentQueryManager() : nullptr
```

<a id="sym-1159774"></a>

## UEnvQueryManager::NotifyAssetUpdate

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 237 · function

```
void UEnvQueryManager::NotifyAssetUpdate(UEnvQuery * Query)
```

AST · строки 237–273

```
239 Ветка препроцессора — #if WITH_EDITOR
240   Если (GEditor == NULL)
242     Завершает вызов без значения
245   Перебор — for (const FWorldContext& WorldContext : GEditor->GetWorldContexts())
247     Если (UWorld* World = WorldContext.World())
249       Объявляет — UEnvQueryManager* EQS = UEnvQueryManager::GetCurrent(World);
250       Если (EQS)
252         Вызывает EQS->InstanceCache.Reset()
257       Цикл — for (TActorIterator<AActor> It(World); It; ++It)
259         Объявляет — AEQSTestingPawn* EQSPawn = Cast<AEQSTestingPawn>(*It);
260         Если (EQSPawn == NULL)
262           Переходит к следующей итерации — continue;
265         Если (EQSPawn->QueryTemplate == Query || Query == NULL)
267           Вызывает EQSPawn->RunEQSQuery()
```

<a id="sym-1159775"></a>

## UEnvQueryManager::GetStatId

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 276 · function

```
TStatId UEnvQueryManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UEnvQueryManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UEnvQueryManager, STATGROUP_Tickables)
```

<a id="sym-1159776"></a>

## UEnvQueryManager::RunQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 281 · function

```
int32 UEnvQueryManager::RunQuery(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode,FQueryFinishedSignature const & FinishDelegate)
```

AST · строки 281–285

```
283 Объявляет — TSharedPtr<FEnvQueryInstance> QueryInstance = PrepareQueryInstance(Request, RunMode);
284 Возвращает RunQuery(QueryInstance, FinishDelegate)
```

<a id="sym-1159777"></a>

## UEnvQueryManager::RunQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 287 · function

```
int32 UEnvQueryManager::RunQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance,FQueryFinishedSignature const & FinishDelegate)
```

AST · строки 287–303

```
289 Если (QueryInstance.IsValid() == false)
291   Возвращает INDEX_NONE
294 Записывает в QueryInstance->FinishDelegate значение FinishDelegate
295 Вызывает RunningQueries.Add(QueryInstance)
297 Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("%hs: Query: %s - Owner: %s"), __FUNCTION__, *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
302 Возвращает QueryInstance->QueryID
```

<a id="sym-1159778"></a>

## UEnvQueryManager::RunInstantQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 305 · function

```
TSharedPtr<FEnvQueryResult> UEnvQueryManager::RunInstantQuery(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode)
```

AST · строки 305–316

```
307 Объявляет — TSharedPtr<FEnvQueryInstance> QueryInstance = PrepareQueryInstance(Request, RunMode);
308 Если (!QueryInstance.IsValid())
310   Возвращает NULL
313 Вызывает RunInstantQuery(QueryInstance)
315 Возвращает QueryInstance
```

<a id="sym-1159779"></a>

## UEnvQueryManager::RunInstantQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 318 · function

```
void UEnvQueryManager::RunInstantQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

AST · строки 318–347

```
320 Если (! ensure(QueryInstance.IsValid()))
322   Завершает вызов без значения
325 Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("%hs: Query: %s - Owner: %s"), __FUNCTION__, *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
331 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EnvQueryManager)
333 Вызывает RegisterExternalQuery(QueryInstance)
334 Цикл с условием — while (QueryInstance->IsFinished() == false)
336   Вызывает QueryInstance->ExecuteOneStep(UEnvQueryTypes::UnlimitedStepTime)
339 Вызывает UnregisterExternalQuery(QueryInstance)
342 Вызывает UE_VLOG_EQS(*QueryInstance.Get(), LogEQS, All)
344 Ветка препроцессора — #if USE_EQS_DEBUGGER
345   Вызывает EQSDebugger.StoreQuery(QueryInstance)
```

<a id="sym-1159780"></a>

## UEnvQueryManager::RemoveAllQueriesByQuerier

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 349 · function

```
void UEnvQueryManager::RemoveAllQueriesByQuerier(const UObject & Querier,bool bExecuteFinishDelegate)
```

AST · строки 349–375

```
351 Цикл — for (int32 QueryIndex = RunningQueries.Num() - 1; QueryIndex >= 0; --QueryIndex)
353   Объявляет — const TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueries[QueryIndex];
354   Если (QueryInstance.IsValid() == false || QueryInstance->Owner.IsValid() == false || QueryInstance->Owner.Get() == &Querier)
356     Если (QueryInstance->IsFinished() == false)
358       Вызывает QueryInstance->MarkAsAborted()
360       Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("%hs: Query: %s - Owner: %s"), __FUNCTION__, *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
365       Если (bExecuteFinishDelegate)
367         Вызывает QueryInstance->FinishDelegate.ExecuteIfBound(QueryInstance)
371       Операция — ++NumRunningQueriesAbortedSinceLastUpdate
```

<a id="sym-1159781"></a>

## UEnvQueryManager::PrepareQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 377 · function

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::PrepareQueryInstance(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode)
```

AST · строки 377–406

```
379 Объявляет — TSharedPtr<FEnvQueryInstance> QueryInstance = CreateQueryInstance(Request.QueryTemplate, RunMode);
380 Если (!QueryInstance.IsValid())
382   Вызывает UE_VLOG_UELOG(Request.Owner.Get(), LogEQS, Warning, TEXT("Error creating query instance for QueryTemplate: %s - Owner: %s"), Request.QueryTemplate != nullptr ? *Request.QueryTemplate->QueryName.ToString() : TEXT("NONE"), *GetNameSafe(Request.Owner))
386   Возвращает nullptr
389 Записывает в QueryInstance->World значение GetWorldFast()
390 Записывает в QueryInstance->Owner значение Request.Owner
391 Записывает в QueryInstance->StartTime значение FPlatformTime::Seconds()
392 Ветка препроцессора — #if !UE_BUILD_SHIPPING
393   Записывает в QueryInstance->GenerationTimeWarningSeconds значение GenerationTimeWarningSeconds
396 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, QueryInstance->NamedParams.GetAllocatedSize())
399 Записывает в QueryInstance->NamedParams значение Request.NamedParams
401 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, QueryInstance->NamedParams.GetAllocatedSize())
403 Записывает в QueryInstance->QueryID значение NextQueryID++
405 Возвращает QueryInstance
```

<a id="sym-1159782"></a>

## UEnvQueryManager::AbortQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 408 · function

```
bool UEnvQueryManager::AbortQuery(int32 RequestID)
```

AST · строки 408–432

```
410 Цикл — for (int32 QueryIndex = 0; QueryIndex < RunningQueries.Num(); QueryIndex++)
412   Объявляет — TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueries[QueryIndex];
413   Если (QueryInstance->QueryID == RequestID && QueryInstance->IsFinished() == false)
416     Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("%hs: Query: %s - Owner: %s"), __FUNCTION__, *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
421     Вызывает QueryInstance->MarkAsAborted()
422     Вызывает QueryInstance->FinishDelegate.ExecuteIfBound(QueryInstance)
425     Операция — ++NumRunningQueriesAbortedSinceLastUpdate
427     Возвращает true
431 Возвращает false
```

<a id="sym-1159783"></a>

## UEnvQueryManager::Tick

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 434 · function

```
void UEnvQueryManager::Tick(float DeltaTime)
```

AST с фрагментами · строки 434–642

```
436 Вызывает SCOPE_TIME_GUARD_MS(TEXT("UEnvQueryManager::Tick"), 10)
437 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_Tick)
438 Вызывает SET_DWORD_STAT(STAT_AI_EQS_NumInstances, RunningQueries.Num())
440 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EnvQueryManager)
442 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
443   Вызывает CheckQueryCount()
446 Объявляет — double TimeLeft = MaxAllowedTestingTime;
447 Объявляет — int32 QueriesFinishedDuringUpdate = 0;
450 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_TickWork)
452 Объявляет — const int32 NumRunningQueries = RunningQueries.Num();
453 Объявляет — int32 NumQueriesRunningAsync = 0;
454 Объявляет — int32 Index = 0;
456 Цикл с условием — while ((TimeLeft > 0.0) && (Index < NumRunningQueries) // make sure we account for queries that have finished (been aborted) // before UEnvQueryManager::Tick has been called && (QueriesFinishedDuringUpdate + NumRunningQueriesAbortedSinceLastUpdate + NumQueriesRunningAsync < NumRunningQueries))
462   Объявляет — const double StepStartTime = FPlatformTime::Seconds();
463   Объявляет — double ResultHandlingDuration = 0.;
464   Ветка препроцессора — #if USE_EQS_DEBUGGER
465     Объявляет — bool bWorkHasBeenDone = false;
468   Объявляет — TSharedPtr<FEnvQueryInstance> QueryInstance = RunningQueries[Index];
469   Объявляет — FEnvQueryInstance* QueryInstancePtr = QueryInstance.Get();
470   Если (QueryInstancePtr == nullptr || QueryInstancePtr->IsFinished())
473     Операция — ++Index
475   Иначе
477     Ветка препроцессора — #if STATS
478       Объявляет — FScopeCycleCounterUObject OwnerScopeCounter(QueryInstance->Owner.Get());
479       Объявляет — FScopeCycleCounter QueryScopeCounter(QueryInstance->StatId);
482     Вызывает QueryInstancePtr->ExecuteOneStep(TimeLeft)
484     Ветка препроцессора — #if USE_EQS_DEBUGGER
485       Записывает в bWorkHasBeenDone значение true
487     Если (QueryInstancePtr->IsFinished())
490       Если (QueryInstancePtr->TotalExecutionTime > ExecutionTimeWarningSeconds)
492         Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Warning, TEXT("Query %s (Owner: %s) has finished in %.2f ms, exceeding the configured limit of %.2f ms. Execution details: %s"), *QueryInstancePtr->QueryName, *GetNameSafe(QueryInstancePtr->Owner.Get()), 1000.f * QueryInstancePtr->TotalExecutionTime, 1000.f * ExecutionTimeWarningSeconds, *QueryInstancePtr->GetExecutionTimeDescription())
497         Записывает в QueryInstancePtr->bHasLoggedTimeLimitWarning значение true
503       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_TickNotifies)
504       Объявляет — const double ResultHandlingStartTime = FPlatformTime::Seconds();
506       Вызывает UE_VLOG_EQS(*QueryInstancePtr, LogEQS, All)
508       Ветка препроцессора — #if USE_EQS_DEBUGGER
509         Вызывает EQSDebugger.StoreStats(*QueryInstancePtr)
510         Вызывает EQSDebugger.StoreQuery(QueryInstance)
513       Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("%hs: Finished Query: %s - Owner: %s"), __FUNCTION__, *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
518       Вызывает QueryInstancePtr->FinishDelegate.ExecuteIfBound(QueryInstance)
520       Записывает в ResultHandlingDuration значение FPlatformTime::Seconds() - ResultHandlingStartTime
523       Если (ResultHandlingDuration > HandlingResultTimeWarningSeconds)
525         Объявляет — FName FunctionName("Unavailable");
526         Ветка препроцессора — #if USE_DELEGATE_TRYGETBOUNDFUNCTIONNAME
527           Записывает в FunctionName значение QueryInstancePtr->FinishDelegate.TryGetBoundFunctionName()
530         Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Warning, TEXT("FinishDelegate for EQS query %s took %f seconds and is over handling time limit warning of %f. Delegate info: object = %s method = %s"), *QueryInstancePtr->QueryName, ResultHandlingDuration, HandlingResultTimeWarningSeconds, *GetNameSafe(QueryInstancePtr->FinishDelegate.GetUObject()), *FunctionName.ToString())
538       Операция — ++QueriesFinishedDuringUpdate
539       Операция — ++Index
543     Иначе
543       Если (QueryInstancePtr->IsCurrentlyRunningAsync())
545         Операция — ++NumQueriesRunningAsync
546         Операция — ++Index
550       Иначе
550         Если (bTestQueriesUsingBreadth)
552           Операция — ++Index
555     Если (QueryInstancePtr->TotalExecutionTime > ExecutionTimeWarningSeconds && !QueryInstancePtr->bHasLoggedTimeLimitWarning)
557       Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Warning, TEXT("Query %s (Owner: %s) has taken %.2f ms so far, exceeding the configured limit of %.2f ms. Execution details: %s"), *QueryInstancePtr->QueryName, *GetNameSafe(QueryInstancePtr->Owner.Get()), 1000.f * QueryInstancePtr->TotalExecutionTime, 1000.f * ExecutionTimeWarningSeconds, *QueryInstancePtr->GetExecutionTimeDescription())
562       Записывает в QueryInstancePtr->bHasLoggedTimeLimitWarning значение true
567   Если (bTestQueriesUsingBreadth && (Index == NumRunningQueries))
569     Записывает в Index значение 0
572   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
573     Если (bAllowEQSTimeSlicing)
573       Операция — 
576   Объявляет — const double StepProcessingTime = ((FPlatformTime::Seconds() - StepStartTime) - ResultHandlingDuration);
577   Обновляет TimeLeft операцией -= с StepProcessingTime
579   Ветка препроцессора — #if USE_EQS_DEBUGGER
581     Если (QueryInstancePtr && bWorkHasBeenDone)
583       Вызывает EQSDebugger.StoreTickTime(*QueryInstancePtr, StepProcessingTime, MaxAllowedTestingTime)
591 Объявляет — const int32 NumQueriesFinished = QueriesFinishedDuringUpdate + NumRunningQueriesAbortedSinceLastUpdate;
592 Объявляет — double FinishedQueriesTotalTime = 0.;
594 Если (NumQueriesFinished > 0)
596   Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_TickQueryRemovals)
603   Если ((NumQueriesFinished != RunningQueries.Num()) && (bTestQueriesUsingBreadth || (NumRunningQueriesAbortedSinceLastUpdate > 0)))
605     Цикл — for (int32 Index = RunningQueries.Num() - 1, FinishedQueriesCounter = NumQueriesFinished; Index >= 0 && FinishedQueriesCounter > 0; --Index)
607       Объявляет — TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueries[Index];
608       Если (!QueryInstance.IsValid())
610         Вызывает RunningQueries.RemoveAt(Index, EAllowShrinking::No)
611         Переходит к следующей итерации — continue;
614       Если (QueryInstance->IsFinished())
616         Обновляет FinishedQueriesTotalTime операцией += с (FPlatformTime::Seconds() - QueryInstance->StartTime)
617         Вызывает RunningQueries.RemoveAt(Index, EAllowShrinking::No)
618         Операция — --FinishedQueriesCounter
622   Иначе
624     Цикл — for (int32 Index = 0; Index < NumQueriesFinished; ++Index)
626       Объявляет — TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueries[Index];
627       Вызывает ensure(QueryInstance->IsFinished())
629       Обновляет FinishedQueriesTotalTime операцией += с (FPlatformTime::Seconds() - QueryInstance->StartTime)
632     Вызывает RunningQueries.RemoveAt(0, NumQueriesFinished, EAllowShrinking::No)
637 Записывает в NumRunningQueriesAbortedSinceLastUpdate значение 0
639 Объявляет — const double InstanceAverageResponseTime = (NumQueriesFinished > 0) ? (1000. * FinishedQueriesTotalTime / NumQueriesFinished) : 0.;
640 Вызывает SET_FLOAT_STAT(STAT_AI_EQS_AvgInstanceResponseTime, InstanceAverageResponseTime)
```

<a id="sym-1159784"></a>

## UEnvQueryManager::CheckQueryCount

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 645 · function

```
void UEnvQueryManager::CheckQueryCount() const
```

AST · строки 645–658

```
647 Если ((QueryCountWarningThreshold > 0) && (RunningQueries.Num() >= QueryCountWarningThreshold))
649   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
651   Если ((LastQueryCountWarningThresholdTime < 0.0) || ((LastQueryCountWarningThresholdTime + QueryCountWarningInterval) < CurrentTime))
653     Вызывает LogQueryInfo(true /* bDisplayThresholdWarning */)
655     Записывает в LastQueryCountWarningThresholdTime значение CurrentTime
```

<a id="sym-1159785"></a>

## UEnvQueryManager::LogQueryInfo

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 660 · function

```
void UEnvQueryManager::LogQueryInfo(bool bDisplayThresholdWarning) const
```

AST · строки 660–685

```
662 Если (bDisplayThresholdWarning)
664   Вызывает UE_VLOG_UELOG(this, LogEQS, Warning, TEXT("The number of EQS queries (%d) has reached the warning threshold (%d).  Logging queries."), RunningQueries.Num(), QueryCountWarningThreshold)
666 Иначе
668   Вызывает UE_VLOG_UELOG(this, LogEQS, Warning, TEXT("The number of EQS queries is (%d).  Logging queries."), RunningQueries.Num())
671 Перебор — for (const TSharedPtr<FEnvQueryInstance>& RunningQuery : RunningQueries)
673   Если (RunningQuery.IsValid())
675     Вызывает UE_VLOG_UELOG(this, LogEQS, Warning, TEXT("Query: %s - Owner: %s - %s"), *RunningQuery->QueryName, RunningQuery->Owner.IsValid() ? *RunningQuery->Owner->GetName() : TEXT("Invalid"), *RunningQuery->GetExecutionTimeDescription())
680   Иначе
682     Вызывает UE_VLOG_UELOG(this, LogEQS, Warning, TEXT("Invalid query found in list!"))
```

<a id="sym-1159786"></a>

## UEnvQueryManager::PrintActiveQueryInfo

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 688 · function

```
void UEnvQueryManager::PrintActiveQueryInfo() const
```

AST · строки 688–693

```
690 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
691   Вызывает LogQueryInfo(false /* bDisplayThresholdWarning */)
```

<a id="sym-1159787"></a>

## UEnvQueryManager::OnWorldCleanup

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 695 · function

```
void UEnvQueryManager::OnWorldCleanup()
```

AST · строки 695–719

```
697 Если (RunningQueries.Num() > 0)
700   Объявляет — TArray<TSharedPtr<FEnvQueryInstance> > RunningQueriesCopy = RunningQueries;
701   Вызывает RunningQueries.Reset()
703   Цикл — for (int32 Index = 0; Index < RunningQueriesCopy.Num(); Index++)
705     Объявляет — TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueriesCopy[Index];
706     Если (QueryInstance->IsFinished() == false)
708       Вызывает UE_VLOG_UELOG(QueryInstance->Owner.Get(), LogEQS, Verbose, TEXT("Query failed due to world cleanup: Query: %s - Owner: %s"), *QueryInstance->QueryName, *GetNameSafe(QueryInstance->Owner.Get()))
712       Вызывает QueryInstance->MarkAsFailed()
713       Вызывает QueryInstance->FinishDelegate.ExecuteIfBound(QueryInstance)
718 Вызывает GCShieldedWrappers.Reset()
```

<a id="sym-1159788"></a>

## UEnvQueryManager::RegisterExternalQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 721 · function

```
void UEnvQueryManager::RegisterExternalQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

AST · строки 721–727

```
723 Если (QueryInstance.IsValid())
725   Вызывает ExternalQueries.Add(QueryInstance->QueryID, QueryInstance)
```

<a id="sym-1159789"></a>

## UEnvQueryManager::UnregisterExternalQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 729 · function

```
void UEnvQueryManager::UnregisterExternalQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

AST · строки 729–735

```
731 Если (QueryInstance.IsValid())
733   Вызывает ExternalQueries.Remove(QueryInstance->QueryID)
```

<a id="sym-1159790"></a>

## EnvQueryTestSort::FAllMatching::operator ()

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 741 · function

```
bool EnvQueryTestSort::FAllMatching::operator ()(const UEnvQueryTest & TestA,const UEnvQueryTest & TestB) const
```

AST · строки 741–753

```
744 Объявляет — const bool bConditionA = (TestA.TestPurpose != EEnvTestPurpose::Score);
745 Объявляет — const bool bConditionB = (TestB.TestPurpose != EEnvTestPurpose::Score);
746 Если (bConditionA != bConditionB)
748   Возвращает bConditionA
752 Возвращает (TestA.Cost < TestB.Cost)
```

<a id="sym-1159791"></a>

## UEnvQueryManager::FindQueryTemplate

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 757 · function

```
UEnvQuery * UEnvQueryManager::FindQueryTemplate(const FString & QueryName) const
```

AST · строки 757–778

```
759 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCache.Num(); InstanceIndex++)
761   Объявляет — const UEnvQuery* QueryTemplate = InstanceCache[InstanceIndex].Template;
763   Если (QueryTemplate != NULL && QueryTemplate->GetName() == QueryName)
765     Возвращает const_cast<UEnvQuery*>(QueryTemplate)
769 Цикл — for (FThreadSafeObjectIterator It(UEnvQuery::StaticClass()); It; ++It)
771   Если (It->GetName() == QueryName)
773     Возвращает Cast<UEnvQuery>(*It)
777 Возвращает NULL
```

<a id="sym-1159792"></a>

## UEnvQueryManager::CreateQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 780 · function

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::CreateQueryInstance(const UEnvQuery * Template,EEnvQueryRunMode::Type RunMode)
```

AST · строки 780–968

```
782 Если (Template == nullptr || Template->Options.Num() == 0)
784   Вызывает UE_CVLOG_UELOG(Template != nullptr && Template->Options.Num() == 0, this, LogEQS, Warning, TEXT("Query [%s] doesn't have any valid options!"), *Template->GetName())
785   Возвращает nullptr
788 Объявляет — const FName TemplateFullName = FName(Template->GetFullName());
791 Объявляет — FEnvQueryInstance* InstanceTemplate = NULL;
792 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCache.Num(); InstanceIndex++)
794   Если (InstanceCache[InstanceIndex].AssetName == TemplateFullName && InstanceCache[InstanceIndex].Instance.Mode == RunMode)
797     Записывает в InstanceTemplate значение &InstanceCache[InstanceIndex].Instance
798     Выходит из ближайшего цикла или switch — break;
803 Если (InstanceTemplate == NULL)
805   Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_LoadTime)
806   Объявляет — static const UEnum* RunModeEnum = StaticEnum<EEnvQueryRunMode::Type>();
809   Объявляет — const FString NewInstanceName = RunModeEnum ? FString::Printf(TEXT("%s_%s"), *MakeUniqueObjectName(this, Template->GetClass(), Template->GetFName()).ToString(), *RunModeEnum->GetNameStringByValue(RunMode)) : FString::Printf(TEXT("%s_%d"), *MakeUniqueObjectName(this, Template->GetClass(), Template->GetFName()).ToString(), uint8(RunMode));
812   Объявляет — UEnvQuery* LocalTemplate = (UEnvQuery*)StaticDuplicateObject(Template, this, *NewInstanceName);
816   Объявляет — FEnvQueryInstanceCache NewCacheEntry;
817   Записывает в NewCacheEntry.AssetName значение TemplateFullName
818   Записывает в NewCacheEntry.Template значение LocalTemplate
819   Записывает в NewCacheEntry.Instance.UniqueName значение LocalTemplate->GetFName()
820   Записывает в NewCacheEntry.Instance.QueryName значение LocalTemplate->GetQueryName().ToString()
821   Записывает в NewCacheEntry.Instance.Mode значение RunMode
822   Вызывает STAT(NewCacheEntry.Instance.StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_AI_EQS>(NewCacheEntry.Instance.UniqueName))
824   Объявляет — const int32 Idx = InstanceCache.Add(NewCacheEntry);
825   Записывает в InstanceTemplate значение &InstanceCache[Idx].Instance
831   Объявляет — int32 SourceOptionIndex = 0;
832   Цикл — for (int32 OptionIndex = 0; OptionIndex < LocalTemplate->Options.Num(); ++OptionIndex, ++SourceOptionIndex)
834     Объявляет — UEnvQueryOption* MyOption = LocalTemplate->Options[OptionIndex];
835     Если (MyOption == nullptr || MyOption->Generator == nullptr || MyOption->Generator->IsValidGenerator() == false)
839       Если (MyOption == nullptr)
841         Вызывает UE_VLOG_UELOG(this, LogEQS, Error, TEXT("Trying to spawn a query with broken Template (null option): %s, option %d"), *GetNameSafe(LocalTemplate), OptionIndex)
844       Иначе
844         Если (MyOption->Generator == nullptr)
846           Вызывает UE_VLOG_UELOG(this, LogEQS, Error, TEXT("Trying to spawn a query with broken Template (generator:MISSING): %s, option %d"), *GetNameSafe(LocalTemplate), OptionIndex)
849         Иначе
851           Вызывает UE_VLOG_UELOG(this, LogEQS, Error, TEXT("Trying to spawn a query with broken Template (generator:%s itemType:%s): %s, option %d"), MyOption->Generator->IsValidGenerator() ? TEXT("ok") : TEXT("invalid"), MyOption->Generator->ItemType ? TEXT("ok") : TEXT("MISSING"), *GetNameSafe(LocalTemplate), OptionIndex)
857       Вызывает LocalTemplate->Options.RemoveAt(OptionIndex, EAllowShrinking::No)
858       Операция — --OptionIndex
859       Переходит к следующей итерации — continue;
862     Объявляет — UEnvQueryOption* LocalOption = (UEnvQueryOption*)StaticDuplicateObject(MyOption, this);
863     Объявляет — UEnvQueryGenerator* LocalGenerator = (UEnvQueryGenerator*)StaticDuplicateObject(MyOption->Generator, this);
864     Записывает в LocalTemplate->Options[OptionIndex] значение LocalOption
865     Записывает в LocalOption->Generator значение LocalGenerator
867     Если (MyOption->Tests.Num() == 0)
870       Вызывает CreateOptionInstance(LocalOption, SourceOptionIndex, TArray<UEnvQueryTest*>(), *InstanceTemplate)
871       Переходит к следующей итерации — continue;
876     Если (MyOption->Tests.Num() > 1 && MyOption->Tests.Last() && MyOption->Tests.Last()->TestOrder == 0)
878       Цикл — for (int32 TestIndex = 0; TestIndex < MyOption->Tests.Num(); TestIndex++)
880         Если (MyOption->Tests[TestIndex])
882           Записывает в MyOption->Tests[TestIndex]->TestOrder значение TestIndex
887     Объявляет — const bool bOptionSingleResultSearch = (RunMode == EEnvQueryRunMode::SingleResult) && LocalGenerator->bAutoSortTests;
888     Объявляет — EEnvTestCost::Type HighestFilterCost(EEnvTestCost::Low);
889     Объявляет — UEnvQueryTest* MostExpensiveFilter = nullptr;
890     Объявляет — int32 MostExpensiveFilterIndex = INDEX_NONE;
891     Объявляет — TArray<UEnvQueryTest*> SortedTests = MyOption->Tests;
892     Объявляет — TSubclassOf<UEnvQueryItemType> GeneratedType = MyOption->Generator->ItemType;
893     Цикл — for (int32 TestIndex = SortedTests.Num() - 1; TestIndex >= 0; TestIndex--)
895       Объявляет — UEnvQueryTest* TestOb = SortedTests[TestIndex];
896       Если (TestOb == NULL || !TestOb->IsSupportedItem(GeneratedType))
898         Вызывает UE_VLOG_UELOG(this, LogEQS, Warning, TEXT("Query [%s] can't use test [%s] in option %d [%s], removing it"), *GetNameSafe(LocalTemplate), *GetNameSafe(TestOb), OptionIndex, *MyOption->Generator->OptionName)
901         Вызывает SortedTests.RemoveAt(TestIndex, EAllowShrinking::No)
902         Если (MostExpensiveFilterIndex != INDEX_NONE)
904           Операция — --MostExpensiveFilterIndex
907       Иначе
907         Если (bOptionSingleResultSearch && TestOb->TestPurpose == EEnvTestPurpose::Filter && (HighestFilterCost < TestOb->Cost || MostExpensiveFilterIndex == INDEX_NONE))
911           Записывает в HighestFilterCost значение TestOb->Cost
912           Записывает в MostExpensiveFilterIndex значение TestIndex
916     Вызывает LocalOption->Tests.Reset(SortedTests.Num())
919     Если (bOptionSingleResultSearch && MostExpensiveFilterIndex != INDEX_NONE)
923       Записывает в MostExpensiveFilter значение (UEnvQueryTest*)StaticDuplicateObject(SortedTests[MostExpensiveFilterIndex], this)
924       Цикл — for (int32 TestIdx = 0; TestIdx < SortedTests.Num(); TestIdx++)
926         Если (TestIdx == MostExpensiveFilterIndex)
928           Переходит к следующей итерации — continue;
930         Объявляет — UEnvQueryTest* LocalTest = (UEnvQueryTest*)StaticDuplicateObject(SortedTests[TestIdx], this);
931         Вызывает LocalOption->Tests.Add(LocalTest)
934     Иначе
936       Цикл — for (int32 TestIdx = 0; TestIdx < SortedTests.Num(); TestIdx++)
938         Объявляет — UEnvQueryTest* LocalTest = (UEnvQueryTest*)StaticDuplicateObject(SortedTests[TestIdx], this);
939         Вызывает LocalOption->Tests.Add(LocalTest)
943     Если (SortedTests.Num() && LocalGenerator->bAutoSortTests)
945       Вызывает LocalOption->Tests.StableSort(EnvQueryTestSort::FAllMatching())
946       Если (bOptionSingleResultSearch && MostExpensiveFilter)
952         Вызывает LocalOption->Tests.Add(MostExpensiveFilter)
956     Вызывает CreateOptionInstance(LocalOption, SourceOptionIndex, LocalOption->Tests, *InstanceTemplate)
960 Если (InstanceTemplate->Options.Num() == 0)
962   Возвращает nullptr
966 Объявляет — TSharedPtr<FEnvQueryInstance> NewInstance(new FEnvQueryInstance(*InstanceTemplate));
967 Возвращает NewInstance
```

<a id="sym-1159793"></a>

## UEnvQueryManager::CreateOptionInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 970 · function

```
void UEnvQueryManager::CreateOptionInstance(UEnvQueryOption * OptionTemplate,int32 SourceOptionIndex,const TArray<UEnvQueryTest * > & SortedTests,FEnvQueryInstance & Instance)
```

AST · строки 970–995

```
972 Объявляет — FEnvQueryOptionInstance OptionInstance;
973 Записывает в OptionInstance.Generator значение OptionTemplate->Generator
974 Записывает в OptionInstance.ItemType значение OptionTemplate->Generator->ItemType
975 Записывает в OptionInstance.SourceOptionIndex значение SourceOptionIndex
976 Записывает в OptionInstance.Tests значение SortedTests
978 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Instance.Options.GetAllocatedSize())
980 Объявляет — const int32 AddedIdx = Instance.Options.Add(OptionInstance);
982 Ветка препроцессора — #if USE_EQS_DEBUGGER
983   Вызывает Instance.DebugData.OptionData.AddDefaulted(1)
984   Объявляет — FEnvQueryDebugProfileData::FOptionData& OptionData = Instance.DebugData.OptionData.Last();
986   Записывает в OptionData.OptionIdx значение SourceOptionIndex
987   Цикл — for (int32 TestIndex = 0; TestIndex < SortedTests.Num(); TestIndex++)
989     Объявляет — UEnvQueryTest* TestOb = SortedTests[TestIndex];
990     Вызывает OptionData.TestIndices.Add(TestOb->TestOrder)
994 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, Instance.Options.GetAllocatedSize() + Instance.Options[AddedIdx].GetAllocatedSize())
```

<a id="sym-1159794"></a>

## UEnvQueryManager::PrepareLocalContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 997 · function

```
UEnvQueryContext * UEnvQueryManager::PrepareLocalContext(TSubclassOf<UEnvQueryContext> ContextClass)
```

AST · строки 997–1008

```
999 Объявляет — UEnvQueryContext* LocalContext = LocalContextMap.FindRef(ContextClass->GetFName());
1000 Если (LocalContext == NULL)
1002   Записывает в LocalContext значение (UEnvQueryContext*)StaticDuplicateObject(ContextClass.GetDefaultObject(), this)
1003   Вызывает LocalContexts.Add(LocalContext)
1004   Вызывает LocalContextMap.Add(ContextClass->GetFName(), LocalContext)
1007 Возвращает LocalContext
```

<a id="sym-1159795"></a>

## UEnvQueryManager::FindNamedParam

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1010 · function

```
float UEnvQueryManager::FindNamedParam(int32 QueryId,FName ParamName) const
```

AST · строки 1010–1037

```
1012 Объявляет — float ParamValue = 0.0f;
1014 Объявляет — const TWeakPtr<FEnvQueryInstance>* QueryInstancePtr = ExternalQueries.Find(QueryId);
1015 Если (QueryInstancePtr)
1017   Объявляет — TSharedPtr<FEnvQueryInstance> QueryInstance = (*QueryInstancePtr).Pin();
1018   Если (QueryInstance.IsValid())
1020     Записывает в ParamValue значение QueryInstance->NamedParams.FindRef(ParamName)
1023 Иначе
1025   Цикл — for (int32 QueryIndex = 0; QueryIndex < RunningQueries.Num(); QueryIndex++)
1027     Объявляет — const TSharedPtr<FEnvQueryInstance>& QueryInstance = RunningQueries[QueryIndex];
1028     Если (QueryInstance->QueryID == QueryId)
1030       Записывает в ParamValue значение QueryInstance->NamedParams.FindRef(ParamName)
1031       Выходит из ближайшего цикла или switch — break;
1036 Возвращает ParamValue
```

<a id="sym-1159796"></a>

## UEnvQueryManager::RunEQSQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1042 · function

```
UEnvQueryInstanceBlueprintWrapper * UEnvQueryManager::RunEQSQuery(UObject * WorldContextObject,UEnvQuery * QueryTemplate,UObject * Querier,TEnumAsByte<EEnvQueryRunMode::Type> RunMode,TSubclassOf<UEnvQueryInstanceBlueprintWrapper> WrapperClass)
```

AST · строки 1042–1085

```
1044 Если (QueryTemplate == nullptr || Querier == nullptr)
1046   Возвращает nullptr
1049 Объявляет — UEnvQueryManager* EQSManager = GetCurrent(WorldContextObject);
1050 Объявляет — UEnvQueryInstanceBlueprintWrapper* QueryInstanceWrapper = nullptr;
1052 Если (EQSManager)
1054   Объявляет — bool bValidQuerier = true;
1057   Если (GET_AI_CONFIG_VAR(bAllowControllersAsEQSQuerier) == false && Cast<AController>(Querier))
1059     Объявляет — AController* Controller = Cast<AController>(Querier);
1060     Если (Controller->GetPawn())
1062       Записывает в Querier значение Controller->GetPawn()
1064     Иначе
1066       Вызывает UE_VLOG(Controller, LogEQS, Error, TEXT("Trying to run EQS query while not having a pawn! Aborting."))
1067       Записывает в bValidQuerier значение false
1071   Если (bValidQuerier)
1073     Записывает в QueryInstanceWrapper значение NewObject<UEnvQueryInstanceBlueprintWrapper>(EQSManager, (UClass*)(WrapperClass) ? (UClass*)WrapperClass : UEnvQueryInstanceBlueprintWrapper::StaticClass())
1074     Вызывает check(QueryInstanceWrapper)
1076     Объявляет — FEnvQueryRequest QueryRequest(QueryTemplate, Querier);
1079     Вызывает QueryInstanceWrapper->SetInstigator(WorldContextObject)
1080     Вызывает QueryInstanceWrapper->RunQuery(RunMode, QueryRequest)
1084 Возвращает QueryInstanceWrapper
```

<a id="sym-1159797"></a>

## UEnvQueryManager::RegisterActiveWrapper

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1087 · function

```
void UEnvQueryManager::RegisterActiveWrapper(UEnvQueryInstanceBlueprintWrapper & Wrapper)
```

Передаёт управление GCShieldedWrappers.AddUnique с аргументами &Wrapper. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1090

```
1089 Вызывает GCShieldedWrappers.AddUnique(&Wrapper)
```

<a id="sym-1159798"></a>

## UEnvQueryManager::UnregisterActiveWrapper

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1092 · function

```
void UEnvQueryManager::UnregisterActiveWrapper(UEnvQueryInstanceBlueprintWrapper & Wrapper)
```

Передаёт управление GCShieldedWrappers.RemoveSingleSwap с аргументами &Wrapper, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 1092–1095

```
1094 Вызывает GCShieldedWrappers.RemoveSingleSwap(&Wrapper, EAllowShrinking::No)
```

<a id="sym-1159799"></a>

## UEnvQueryManager::FindQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1097 · function

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::FindQueryInstance(const int32 QueryID)
```

AST · строки 1097–1112

```
1099 Если (QueryID != INDEX_NONE)
1102   Цикл — for (int32 QueryIndex = RunningQueries.Num() - 1; QueryIndex >= 0; --QueryIndex)
1104     Если (RunningQueries[QueryIndex]->QueryID == QueryID)
1106       Возвращает RunningQueries[QueryIndex]
1111 Возвращает nullptr
```

<a id="sym-1159800"></a>

## UEnvQueryManager::OnBlueprintCompiled

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1115 · function

```
void UEnvQueryManager::OnBlueprintCompiled()
```

Передаёт управление LocalContextMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1115–1118

```
1117 Вызывает LocalContextMap.Reset()
```

<a id="sym-1159801"></a>

## UEnvQueryManager::SetAllowTimeSlicing

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1124 · function

```
void UEnvQueryManager::SetAllowTimeSlicing(bool bAllowTimeSlicing)
```

AST · строки 1124–1134

```
1126 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1127   Записывает в bAllowEQSTimeSlicing значение bAllowTimeSlicing
1129   Вызывает UE_LOGF(LogEQS, Log, "Set allow time slicing to %ls.", bAllowEQSTimeSlicing ? TEXT("true") : TEXT("false"))
1131   Ветка препроцессора — #else
1132     Вызывает UE_LOGF(LogEQS, Log, "Time slicing cannot be disabled in Test or Shipping builds.  SetAllowTimeSlicing does nothing.")
```

<a id="sym-1159802"></a>

## UEnvQueryManager::Exec_Dev

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1136 · function

```
bool UEnvQueryManager::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1136–1149

```
1138 Ветка препроцессора — #if USE_EQS_DEBUGGER
1139   Если (FParse::Command(&Cmd, TEXT("DumpEnvQueryStats")))
1141     Объявляет — const FString FileName = FPaths::CreateTempFilename(*FPaths::ProjectLogDir(), TEXT("EnvQueryStats"), TEXT(".ue_eqs"));
1143     Вызывает FEQSDebugger::SaveStats(FileName)
1144     Возвращает true
1148 Возвращает false
```

<a id="sym-1159803"></a>

## UEnvQueryManager::Configure

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1152 · function

```
void UEnvQueryManager::Configure(const FEnvQueryManagerConfig & NewConfig)
```

AST · строки 1152–1163

```
1154 Вызывает UE_VLOG_UELOG(this, LogEQS, Log, TEXT("Applying new FEnvQueryManagerConfig: %s"), *NewConfig.ToString())
1156 Записывает в MaxAllowedTestingTime значение NewConfig.MaxAllowedTestingTime
1157 Записывает в bTestQueriesUsingBreadth значение NewConfig.bTestQueriesUsingBreadth
1158 Записывает в QueryCountWarningThreshold значение NewConfig.QueryCountWarningThreshold
1159 Записывает в QueryCountWarningInterval значение NewConfig.QueryCountWarningInterval
1160 Записывает в ExecutionTimeWarningSeconds значение NewConfig.ExecutionTimeWarningSeconds
1161 Записывает в HandlingResultTimeWarningSeconds значение NewConfig.HandlingResultTimeWarningSeconds
1162 Записывает в GenerationTimeWarningSeconds значение NewConfig.GenerationTimeWarningSeconds
```

<a id="sym-1159804"></a>

## FEQSDebugger::StoreStats

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1170 · function

```
void FEQSDebugger::StoreStats(const FEnvQueryInstance & QueryInstance)
```

AST · строки 1170–1198

```
1172 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_Debug_StoreStats)
1174 Объявляет — FStatsInfo& UpdateInfo = UEnvQueryManager::DebuggerStats.FindOrAdd(FName(*QueryInstance.QueryName));
1176 Объявляет — const FEnvQueryDebugProfileData& QueryStats = QueryInstance.DebugData;
1177 Объявляет — const double ExecutionTime = QueryInstance.TotalExecutionTime;
1179 Если (ExecutionTime > UpdateInfo.MostExpensiveDuration)
1181   Записывает в UpdateInfo.MostExpensiveDuration значение ExecutionTime
1182   Записывает в UpdateInfo.MostExpensive значение QueryStats
1186 Если (UpdateInfo.TotalAvgCount >= 100000)
1188   Записывает в UpdateInfo.TotalAvgData значение QueryStats
1189   Записывает в UpdateInfo.TotalAvgDuration значение ExecutionTime
1190   Записывает в UpdateInfo.TotalAvgCount значение 1
1192 Иначе
1194   Вызывает UpdateInfo.TotalAvgData.Add(QueryStats)
1195   Обновляет UpdateInfo.TotalAvgDuration операцией += с ExecutionTime
1196   Операция — UpdateInfo.TotalAvgCount++
```

<a id="sym-1159805"></a>

## FEQSDebugger::StoreQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1200 · function

```
void FEQSDebugger::StoreQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

AST · строки 1200–1238

```
1202 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_Debug_StoreQuery)
1204 Цикл — for (TMap<FObjectKey, TArray<FEnvQueryInfo>>::TIterator It(StoredQueries); It; ++It)
1206   Если (It.Key().ResolveObjectPtr() == nullptr)
1208     Вызывает It.RemoveCurrent()
1212 Если (!QueryInstance.IsValid() || QueryInstance->World == nullptr)
1214   Завершает вызов без значения
1217 Объявляет — TArray<FEnvQueryInfo>& AllQueries = StoredQueries.FindOrAdd(QueryInstance->Owner.Get());
1218 Объявляет — int32 QueryIdx = INDEX_NONE;
1220 Цикл — for (int32 Idx = 0; Idx < AllQueries.Num(); Idx++)
1222   Объявляет — const FEnvQueryInfo& TestInfo = AllQueries[Idx];
1223   Если (TestInfo.Instance.IsValid() && QueryInstance->QueryName == TestInfo.Instance->QueryName)
1225     Записывает в QueryIdx значение Idx
1226     Выходит из ближайшего цикла или switch — break;
1230 Если (QueryIdx == INDEX_NONE)
1232   Записывает в QueryIdx значение AllQueries.AddDefaulted(1)
1235 Объявляет — FEnvQueryInfo& UpdateInfo = AllQueries[QueryIdx];
1236 Записывает в UpdateInfo.Instance значение QueryInstance
1237 Записывает в UpdateInfo.Timestamp значение QueryInstance->World->GetTimeSeconds()
```

<a id="sym-1159806"></a>

## FEQSDebugger::StoreTickTime

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1240 · function

```
void FEQSDebugger::StoreTickTime(const FEnvQueryInstance & QueryInstance,double TickTime,double MaxTickTime)
```

AST · строки 1240–1267

```
1242 Ветка препроцессора — #if USE_EQS_TICKLOADDATA
1243   Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_EQS_Debug_StoreTickTime)
1245   Объявляет — const int32 NumRecordedTicks = 0x4000;
1247   Объявляет — FStatsInfo& UpdateInfo = UEnvQueryManager::DebuggerStats.FindOrAdd(FName(*QueryInstance.QueryName));
1248   Если (UpdateInfo.TickPct.Num() != NumRecordedTicks)
1250     Вызывает UpdateInfo.TickPct.Reset()
1251     Вызывает UpdateInfo.TickPct.AddZeroed(NumRecordedTicks)
1254   Если (UpdateInfo.LastTickFrame != GFrameCounter)
1256     Записывает в UpdateInfo.LastTickFrame значение GFrameCounter
1257     Записывает в UpdateInfo.LastTickTime значение 0.
1260   Объявляет — const uint16 TickIdx = GFrameCounter & (NumRecordedTicks - 1);
1261   Записывает в UpdateInfo.FirstTickEntry значение (TickIdx < UpdateInfo.FirstTickEntry) ? TickIdx : UpdateInfo.FirstTickEntry
1262   Записывает в UpdateInfo.LastTickEntry значение (TickIdx > UpdateInfo.LastTickEntry) ? TickIdx : UpdateInfo.LastTickEntry
1264   Обновляет UpdateInfo.LastTickTime операцией += с TickTime
1265   Записывает в UpdateInfo.TickPct[TickIdx] значение static_cast<uint8>(FMath::Min(255, FMath::TruncToInt(255 * UpdateInfo.LastTickTime / MaxTickTime)))
```

<a id="sym-1159807"></a>

## FEQSDebugger::GetAllQueriesForOwner

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1269 · function

```
const TArray<FEQSDebugger::FEnvQueryInfo> & FEQSDebugger::GetAllQueriesForOwner(const UObject * Owner)
```

Границы Ctags · строки 1269–1273

```
1271 Объявляет — TArray<FEnvQueryInfo>& AllQueries = StoredQueries.FindOrAdd(Owner);
1272 Возвращает AllQueries
```

<a id="sym-1159808"></a>

## operator <<

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1275 · function

```
FArchive & operator <<(FArchive & Ar,FEQSDebugger::FStatsInfo & Data)
```

Границы Ctags · строки 1275–1289

```
1277 Объявляет — int32 VersionNum = 1;
1278 Операция — Ar << VersionNum
1280 Операция — Ar << Data.MostExpensive
1281 Операция — Ar << Data.MostExpensiveDuration
1282 Операция — Ar << Data.TotalAvgData
1283 Операция — Ar << Data.TotalAvgDuration
1284 Операция — Ar << Data.TotalAvgCount
1285 Операция — Ar << Data.TickPct
1286 Операция — Ar << Data.FirstTickEntry
1287 Операция — Ar << Data.LastTickEntry
1288 Возвращает Ar
```

<a id="sym-1159809"></a>

## FEQSDebugger::SaveStats

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1291 · function

```
void FEQSDebugger::SaveStats(const FString & FileName)
```

AST · строки 1291–1311

```
1293 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*FileName);
1294 Если (FileWriter)
1296   Объявляет — int32 NumRecords = UEnvQueryManager::DebuggerStats.Num();
1297   Операция — (*FileWriter) << NumRecords
1299   Перебор — for (auto It : UEnvQueryManager::DebuggerStats)
1301     Объявляет — FString QueryName = It.Key.ToString();
1302     Операция — (*FileWriter) << QueryName
1303     Операция — (*FileWriter) << It.Value
1306   Вызывает FileWriter->Close()
1307   Операция — delete FileWriter
1309   Вызывает UE_LOGF(LogEQS, Display, "EQS debugger data saved! File: %ls", *FileName)
```

<a id="sym-1159810"></a>

## FEQSDebugger::LoadStats

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1313 · function

```
void FEQSDebugger::LoadStats(const FString & FileName)
```

AST · строки 1313–1337

```
1315 Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*FileName);
1316 Если (FileReader)
1318   Вызывает UEnvQueryManager::DebuggerStats.Reset()
1320   Объявляет — int32 NumRecords = UEnvQueryManager::DebuggerStats.Num();
1321   Операция — (*FileReader) << NumRecords
1323   Цикл — for (int32 Idx = 0; Idx < NumRecords; Idx++)
1325     Объявляет — FString QueryName;
1326     Объявляет — FEQSDebugger::FStatsInfo Stats;
1328     Операция — (*FileReader) << QueryName
1329     Операция — (*FileReader) << Stats
1331     Вызывает UEnvQueryManager::DebuggerStats.Add(*QueryName, Stats)
1334   Вызывает FileReader->Close()
1335   Операция — delete FileReader
```

<a id="sym-1159811"></a>

## FEnvQueryManagerConfig::ToString

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryManager.cpp, строка 1344 · function

```
FString FEnvQueryManagerConfig::ToString() const
```

AST · строки 1344–1347

```
1346 Возвращает FString::Printf(TEXT("MaxAllowedTestingTime=%f bTestQueriesUsingBreadth=%d QueryCountWarningThreshold=%d QueryCountWarningInterval=%f ExecutionTimeWarningSeconds=%f HandlingResultTimeWarningSeconds=%f GenerationTimeWarningSeconds=%f"), MaxAllowedTestingTime, bTestQueriesUsingBreadth, QueryCountWarningThreshold, QueryCountWarningInterval, ExecutionTimeWarningSeconds, HandlingResultTimeWarningSeconds, GenerationTimeWarningSeconds)
```

<a id="sym-1159812"></a>

## UEnvQueryNode::UEnvQueryNode

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryNode.cpp, строка 11 · function

```
UEnvQueryNode::UEnvQueryNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1159813"></a>

## UEnvQueryNode::UpdateNodeVersion

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryNode.cpp, строка 15 · function

```
void UEnvQueryNode::UpdateNodeVersion()
```

Выполняет присваивание VerNum из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в VerNum значение 0
```

<a id="sym-1159814"></a>

## UEnvQueryNode::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryNode.cpp, строка 20 · function

```
FText UEnvQueryNode::GetDescriptionTitle() const
```

Возвращает результат UEnvQueryTypes::GetShortTypeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UEnvQueryTypes::GetShortTypeName(this)
```

<a id="sym-1159815"></a>

## UEnvQueryNode::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryNode.cpp, строка 25 · function

```
FText UEnvQueryNode::GetDescriptionDetails() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FText::GetEmpty()
```

<a id="sym-1159816"></a>

## UEnvQueryNode::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryNode.cpp, строка 31 · function

```
void UEnvQueryNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 31–102

```
33 Объявляет — static const FName NAME_DataBinding = GET_MEMBER_NAME_CHECKED(FAIDataProviderValue, DataBinding);
35 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
37 Если (const FStructProperty* TestStruct = CastField<FStructProperty>(PropertyChangedEvent.MemberProperty))
40   Если (TestStruct->Struct != nullptr && TestStruct->Struct->IsChildOf(FAIDataProviderValue::StaticStruct()))
43     Если (FAIDataProviderValue* AIDataProviderValue = TestStruct->ContainerPtrToValuePtr<FAIDataProviderValue>(this))
45       Объявляет — TArray<FName> MatchingProperties;
46       Вызывает AIDataProviderValue->GetMatchingProperties(MatchingProperties)
48       Объявляет — const FName NameValue = AIDataProviderValue->DataField;
51       Если (MatchingProperties.Num() && !MatchingProperties.Contains(NameValue))
53         Записывает в AIDataProviderValue->DataField значение MatchingProperties[0]
57       Иначе
57         Если (MatchingProperties.IsEmpty() && !NameValue.IsNone())
59           Записывает в AIDataProviderValue->DataField значение FName()
60           Записывает в AIDataProviderValue->DataBinding значение nullptr
66   Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : FName();
67   Если (PropertyName == NAME_DataBinding)
69     Объявляет — const FString TypeDesc = TestStruct->GetCPPType(nullptr, CPPF_None);
71     Операция — #define GET_STRUCT_NAME_CHECKED(StructName) ((void)sizeof(StructName), TEXT(#StructName))
73     Если (TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderIntValue)) || TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderFloatValue)) || TypeDesc.Contains(GET_STRUCT_NAME_CHECKED(FAIDataProviderBoolValue)))
77       Если (const FAIDataProviderTypedValue* PropertyValue = TestStruct->ContainerPtrToValuePtr<FAIDataProviderTypedValue>(this))
79         Объявляет — UAIDataProvider_QueryParams* QueryParamProvider = Cast<UAIDataProvider_QueryParams>(PropertyValue->DataBinding);
80         Если (QueryParamProvider && QueryParamProvider->ParamName.IsNone())
82           Объявляет — FString Stripped;
83           Объявляет — const FString NodeName = GetFName().GetPlainNameString();
84           Если (NodeName.Split(TEXT("_"), nullptr, &Stripped))
86             Записывает в QueryParamProvider->ParamName значение *FString::Printf(TEXT("%s.%s"), *Stripped, *PropertyChangedEvent.MemberProperty->GetName())
88           Иначе
90             Записывает в QueryParamProvider->ParamName значение PropertyChangedEvent.MemberProperty->GetFName()
95     Операция — #undef GET_STRUCT_NAME_CHECKED
99 Ветка препроцессора — #if USE_EQS_DEBUGGER
100   Вызывает UEnvQueryManager::NotifyAssetUpdate(nullptr)
```

<a id="sym-1159817"></a>

## UEnvQueryOption::UEnvQueryOption

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryOption.cpp, строка 10 · function

```
UEnvQueryOption::UEnvQueryOption(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1159818"></a>

## UEnvQueryOption::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryOption.cpp, строка 14 · function

```
FText UEnvQueryOption::GetDescriptionTitle() const
```

AST · строки 14–17

```
16 Возвращает Generator ? Generator->GetDescriptionTitle() : FText::GetEmpty()
```

<a id="sym-1159819"></a>

## UEnvQueryOption::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryOption.cpp, строка 19 · function

```
FText UEnvQueryOption::GetDescriptionDetails() const
```

AST · строки 19–30

```
21 Объявляет — FText DetailsDesc = FText::GetEmpty();
22 Если (Generator)
24   Объявляет — FText OptionDetails = Generator->GetDescriptionDetails();
25   Записывает в DetailsDesc значение Generator->bAutoSortTests ? OptionDetails : FText::Format(FText::FromString("{0}\n{1}"), OptionDetails, LOCTEXT("NoSortMode", "TEST SORTING DISABLED"))
29 Возвращает DetailsDesc
```

<a id="sym-1159820"></a>

## UEnvQueryTest::UEnvQueryTest

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 11 · function

```
UEnvQueryTest::UEnvQueryTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–24

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в TestPurpose значение EEnvTestPurpose::FilterAndScore
14 Записывает в Cost значение EEnvTestCost::Low
15 Записывает в FilterType значение EEnvTestFilterType::Range
16 Записывает в ScoringEquation значение EEnvTestScoreEquation::Linear
17 Записывает в ClampMinType значение EEnvQueryTestClamping::None
18 Записывает в ClampMaxType значение EEnvQueryTestClamping::None
19 Записывает в BoolValue.DefaultValue значение true
20 Записывает в ScoringFactor.DefaultValue значение 1.0f
21 Записывает в NormalizationType значение EEQSNormalizationType::Absolute
23 Записывает в bWorkOnFloatValues значение true
```

<a id="sym-1159821"></a>

## UEnvQueryTest::NormalizeItemScores

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 26 · function

```
void UEnvQueryTest::NormalizeItemScores(FEnvQueryInstance & QueryInstance)
```

AST · строки 26–166

```
28 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
29 Если (QueryOwner == nullptr || !IsScoring())
31   Завершает вызов без значения
34 Вызывает ScoringFactor.BindData(QueryOwner, QueryInstance.QueryID)
35 Объявляет — const float ScoringFactorValue = ScoringFactor.GetValue();
37 Объявляет — float MinScore = (NormalizationType == EEQSNormalizationType::Absolute) ? 0 : BIG_NUMBER;
38 Объявляет — float MaxScore = -BIG_NUMBER;
40 Если (ClampMinType == EEnvQueryTestClamping::FilterThreshold)
42   Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
43   Записывает в MinScore значение FloatValueMin.GetValue()
45 Иначе
45   Если (ClampMinType == EEnvQueryTestClamping::SpecifiedValue)
47     Вызывает ScoreClampMin.BindData(QueryOwner, QueryInstance.QueryID)
48     Записывает в MinScore значение ScoreClampMin.GetValue()
51 Если (ClampMaxType == EEnvQueryTestClamping::FilterThreshold)
53   Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
54   Записывает в MaxScore значение FloatValueMax.GetValue()
56 Иначе
56   Если (ClampMaxType == EEnvQueryTestClamping::SpecifiedValue)
58     Вызывает ScoreClampMax.BindData(QueryOwner, QueryInstance.QueryID)
59     Записывает в MaxScore значение ScoreClampMax.GetValue()
62 Объявляет — FEnvQueryItemDetails* DetailInfo = QueryInstance.ItemDetails.GetData();
63 Если ((ClampMinType == EEnvQueryTestClamping::None) || (ClampMaxType == EEnvQueryTestClamping::None) )
67   Цикл — for (int32 ItemIndex = 0; ItemIndex < QueryInstance.Items.Num(); ItemIndex++, DetailInfo++)
69     Если (!QueryInstance.Items[ItemIndex].IsValid())
71       Переходит к следующей итерации — continue;
74     Объявляет — float TestValue = DetailInfo->TestResults[QueryInstance.CurrentTest];
75     Если (TestValue != UEnvQueryTypes::SkippedItemValue)
77       Если (ClampMinType == EEnvQueryTestClamping::None)
79         Записывает в MinScore значение FMath::Min(MinScore, TestValue)
82       Если (ClampMaxType == EEnvQueryTestClamping::None)
84         Записывает в MaxScore значение FMath::Max(MaxScore, TestValue)
90 Записывает в DetailInfo значение QueryInstance.ItemDetails.GetData()
92 Если (MinScore != MaxScore)
94   Если (bDefineReferenceValue)
96     Вызывает ReferenceValue.BindData(QueryOwner, QueryInstance.QueryID)
98   Объявляет — const float TargetScore = bDefineReferenceValue ? ReferenceValue.GetValue() : MaxScore;
99   Объявляет — const float ValueSpan = FMath::Max(FMath::Abs(TargetScore - MinScore), FMath::Abs(TargetScore - MaxScore));
100   Объявляет — const float AbsoluteWeight = FMath::Abs(ScoringFactorValue);
102   Цикл — for (int32 ItemIndex = 0; ItemIndex < QueryInstance.ItemDetails.Num(); ItemIndex++, DetailInfo++)
104     Если (QueryInstance.Items[ItemIndex].IsValid() == false)
106       Переходит к следующей итерации — continue;
109     Объявляет — float WeightedScore = 0.0f;
111     Объявляет — float& TestValue = DetailInfo->TestResults[QueryInstance.CurrentTest];
112     Если (TestValue != UEnvQueryTypes::SkippedItemValue)
114       Объявляет — const float ClampedScore = FMath::Clamp(TestValue, MinScore, MaxScore);
115       Объявляет — const float NormalizedScore = (ScoringFactorValue >= 0) ? (1.f - (FMath::Abs(TargetScore - ClampedScore) / ValueSpan)) : (FMath::Abs(TargetScore - ClampedScore) / ValueSpan);
119       Выбор ветви — switch (ScoringEquation)
121         Ветка EEnvTestScoreEquation::Linear
122           Записывает в WeightedScore значение AbsoluteWeight * NormalizedScore
123           Выходит из ближайшего цикла или switch — break;
125         Ветка EEnvTestScoreEquation::InverseLinear
131           Объявляет — float InverseNormalizedScore = (1.0f - NormalizedScore);
132           Записывает в WeightedScore значение AbsoluteWeight * InverseNormalizedScore
133           Выходит из ближайшего цикла или switch — break;
136         Ветка EEnvTestScoreEquation::Square
137           Записывает в WeightedScore значение AbsoluteWeight * (NormalizedScore * NormalizedScore)
138           Выходит из ближайшего цикла или switch — break;
140         Ветка EEnvTestScoreEquation::SquareRoot
141           Записывает в WeightedScore значение AbsoluteWeight * FMath::Sqrt(NormalizedScore)
142           Выходит из ближайшего цикла или switch — break;
144         Ветка EEnvTestScoreEquation::Constant
146           Записывает в WeightedScore значение (NormalizedScore > 0) ? AbsoluteWeight : 0.0f
147           Выходит из ближайшего цикла или switch — break;
149         Ветка default
150           Выходит из ближайшего цикла или switch — break;
153     Иначе
157       Записывает в WeightedScore значение 0.0f
160     Ветка препроцессора — #if USE_EQS_DEBUGGER
161       Записывает в DetailInfo->TestWeightedScores[QueryInstance.CurrentTest] значение WeightedScore
163     Обновляет QueryInstance.Items[ItemIndex].Score операцией += с WeightedScore
```

<a id="sym-1159822"></a>

## UEnvQueryTest::IsContextPerItem

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 168 · function

```
bool UEnvQueryTest::IsContextPerItem(TSubclassOf<UEnvQueryContext> CheckContext) const
```

AST · строки 168–171

```
170 Возвращает CheckContext == UEnvQueryContext_Item::StaticClass()
```

<a id="sym-1159823"></a>

## UEnvQueryTest::GetItemLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 173 · function

```
FVector UEnvQueryTest::GetItemLocation(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

AST · строки 173–178

```
175 Возвращает QueryInstance.ItemTypeVectorCDO ? QueryInstance.ItemTypeVectorCDO->GetItemLocation(QueryInstance.RawData.GetData() + QueryInstance.Items[ItemIndex].DataOffset) : FVector::ZeroVector
```

<a id="sym-1159824"></a>

## UEnvQueryTest::GetItemRotation

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 180 · function

```
FRotator UEnvQueryTest::GetItemRotation(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

AST · строки 180–185

```
182 Возвращает QueryInstance.ItemTypeVectorCDO ? QueryInstance.ItemTypeVectorCDO->GetItemRotation(QueryInstance.RawData.GetData() + QueryInstance.Items[ItemIndex].DataOffset) : FRotator::ZeroRotator
```

<a id="sym-1159825"></a>

## UEnvQueryTest::GetItemActor

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 187 · function

```
AActor * UEnvQueryTest::GetItemActor(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

AST · строки 187–192

```
189 Возвращает QueryInstance.ItemTypeActorCDO ? QueryInstance.ItemTypeActorCDO->GetActor(QueryInstance.RawData.GetData() + QueryInstance.Items[ItemIndex].DataOffset) : NULL
```

<a id="sym-1159826"></a>

## UEnvQueryTest::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 194 · function

```
void UEnvQueryTest::PostLoad()
```

AST с фрагментами · строки 194–247

```
196 Вызывает Super::PostLoad()
198 Если (VerNum < EnvQueryTestVersion::ReferenceValueFix && bDefineReferenceValue)
204   Объявляет — UWorld* World = GetWorld();
205   Если (World == nullptr)
208     Если (ScoringFactor.IsDynamic() == false)
210       Обновляет ScoringFactor.DefaultValue операцией *= с -1
211       Вызывает UE_LOG(LogEQS, Verbose, TEXT("%s using a ScoringFactor. Due to a bug-fix the effect will be flipped so the\
					value\'s sign has been flipped for this EQS Test asset instance.") , *GetPathName())
215     Иначе
215       Если (ScoringEquation == EEnvTestScoreEquation::Linear)
218         Записывает в ScoringEquation значение EEnvTestScoreEquation::InverseLinear
219         Вызывает UE_LOGF(LogEQS, Verbose, "%ls using a AIDataProvider for ScoringFactor. Due to a bug-fix the effect will be flipped so ScoringEquation has been automatically flipped from Linear to InverseLinear for this EQS Test instance." , *GetPathName())
222       Иначе
222         Если (ScoringEquation == EEnvTestScoreEquation::InverseLinear)
225           Записывает в ScoringEquation значение EEnvTestScoreEquation::Linear
226           Вызывает UE_LOGF(LogEQS, Verbose, "%ls using a AIDataProvider for ScoringFactor. Due to a bug-fix the effect will be flipped so ScoringEquation has been automatically flipped from InverseLinear to Linear for this EQS Test instance." , *GetPathName())
229         Иначе
231           Вызывает UE_LOGF(LogEQS, Warning, "%ls using a AIDataProvider for ScoringFactor. Due to a bug-fix the effect will be flipped and an automated change could not be performed. Please address manually." , *GetPathName())
235     Если (MarkPackageDirty() == false)
237       Вызывает UE_LOGF(LogEQS, Warning, "%ls unable to mark package dirty - please resave manually or use a commandlet." , *GetPathName())
243 Вызывает UpdateNodeVersion()
244 Ветка препроцессора — #if WITH_EDITOR
245   Вызывает UpdatePreviewData()
```

<a id="sym-1159827"></a>

## UEnvQueryTest::UpdateNodeVersion

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 249 · function

```
void UEnvQueryTest::UpdateNodeVersion()
```

Выполняет присваивание VerNum из EnvQueryTestVersion::Latest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в VerNum значение EnvQueryTestVersion::Latest
```

<a id="sym-1159828"></a>

## UEnvQueryTest::DescribeFloatTestParams

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 254 · function

```
FText UEnvQueryTest::DescribeFloatTestParams() const
```

AST · строки 254–310

```
256 Объявляет — FText FilterDesc;
257 Если (IsFiltering())
259   Выбор ветви — switch (FilterType)
261     Ветка EEnvTestFilterType::Minimum
262       Записывает в FilterDesc значение FText::Format(LOCTEXT("FilterAtLeast", "at least {0}"), FText::FromString(FloatValueMin.ToString()))
263       Выходит из ближайшего цикла или switch — break;
265     Ветка EEnvTestFilterType::Maximum
266       Записывает в FilterDesc значение FText::Format(LOCTEXT("FilterUpTo", "up to {0}"), FText::FromString(FloatValueMax.ToString()))
267       Выходит из ближайшего цикла или switch — break;
269     Ветка EEnvTestFilterType::Range
270       Записывает в FilterDesc значение FText::Format(LOCTEXT("FilterBetween", "between {0} and {1}"), FText::FromString(FloatValueMin.ToString()), FText::FromString(FloatValueMax.ToString()))
272       Выходит из ближайшего цикла или switch — break;
274     Ветка default
275       Выходит из ближайшего цикла или switch — break;
279 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
280 Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 2
282 Объявляет — FText ScoreDesc;
283 Если (!IsScoring())
285   Записывает в ScoreDesc значение LOCTEXT("DontScore", "don't score")
287 Иначе
287   Если (ScoringEquation == EEnvTestScoreEquation::Constant)
289     Объявляет — FText FactorDesc = ScoringFactor.IsDynamic() ? FText::FromString(ScoringFactor.ToString()) : FText::Format(FText::FromString("x{0}"), FText::AsNumber(FMath::Abs(ScoringFactor.DefaultValue), &NumberFormattingOptions));
293     Записывает в ScoreDesc значение FText::Format(FText::FromString("{0} [{1}]"), LOCTEXT("ScoreConstant", "constant score"), FactorDesc)
295   Иначе
295     Если (ScoringFactor.IsDynamic())
297       Записывает в ScoreDesc значение FText::Format(FText::FromString("{0}: {1}"), LOCTEXT("ScoreFactor", "score factor"), FText::FromString(ScoringFactor.ToString()))
299     Иначе
301       Объявляет — const bool bScalesUp = (ScoringEquation == EEnvTestScoreEquation::InverseLinear) ? (ScoringFactor.DefaultValue < 0) : (ScoringFactor.DefaultValue > 0);
304       Объявляет — const FText ScoreSignDesc = bScalesUp ? LOCTEXT("Greater", "greater") : LOCTEXT("Lesser", "lesser");
305       Объявляет — const FText ScoreValueDesc = FText::AsNumber(FMath::Abs(ScoringFactor.DefaultValue), &NumberFormattingOptions);
306       Записывает в ScoreDesc значение FText::Format(FText::FromString("{0} {1} [x{2}]"), LOCTEXT("ScorePrefer", "prefer"), ScoreSignDesc, ScoreValueDesc)
309 Возвращает FilterDesc.IsEmpty() ? ScoreDesc : FText::Format(FText::FromString("{0}, {1}"), FilterDesc, ScoreDesc)
```

<a id="sym-1159829"></a>

## UEnvQueryTest::DescribeBoolTestParams

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 312 · function

```
FText UEnvQueryTest::DescribeBoolTestParams(const FString & ConditionDesc) const
```

AST · строки 312–350

```
314 Объявляет — FText FilterDesc;
315 Если (IsFiltering() && FilterType == EEnvTestFilterType::Match)
317   Записывает в FilterDesc значение BoolValue.IsDynamic() ? FText::Format(FText::FromString("{0} {1}: {2}"), LOCTEXT("FilterRequire", "require"), FText::FromString(ConditionDesc), FText::FromString(BoolValue.ToString())) : FText::Format(FText::FromString("{0} {1}{2}"), LOCTEXT("FilterRequire", "require"), BoolValue.DefaultValue ? FText::GetEmpty() : LOCTEXT("NotWithSpace", "not "), FText::FromString(ConditionDesc))
322 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
323 Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 2
325 Объявляет — FText ScoreDesc;
326 Если (!IsScoring())
328   Записывает в ScoreDesc значение LOCTEXT("DontScore", "don't score")
330 Иначе
330   Если (ScoringEquation == EEnvTestScoreEquation::Constant)
332     Объявляет — FText FactorDesc = ScoringFactor.IsDynamic() ? FText::FromString(ScoringFactor.ToString()) : FText::Format(FText::FromString("x{0}"), FText::AsNumber(FMath::Abs(ScoringFactor.DefaultValue), &NumberFormattingOptions));
336     Записывает в ScoreDesc значение FText::Format(FText::FromString("{0} [{1}]"), LOCTEXT("ScoreConstant", "constant score"), FactorDesc)
338   Иначе
338     Если (ScoringFactor.IsDynamic())
340       Записывает в ScoreDesc значение FText::Format(FText::FromString("{0}: {1}"), LOCTEXT("ScoreFactor", "score factor"), FText::FromString(ScoringFactor.ToString()))
342     Иначе
344       Объявляет — FText ScoreSignDesc = (ScoringFactor.DefaultValue > 0) ? FText::GetEmpty() : LOCTEXT("NotWithSpace", "not ");
345       Объявляет — FText ScoreValueDesc = FText::AsNumber(FMath::Abs(ScoringFactor.DefaultValue), &NumberFormattingOptions);
346       Записывает в ScoreDesc значение FText::Format(FText::FromString("{0} {1}{2} [x{3}]"), LOCTEXT("ScorePrefer", "prefer"), ScoreSignDesc, FText::FromString(ConditionDesc), ScoreValueDesc)
349 Возвращает FilterDesc.IsEmpty() ? ScoreDesc : FText::Format(FText::FromString("{0}, {1}"), FilterDesc, ScoreDesc)
```

<a id="sym-1159830"></a>

## UEnvQueryTest::SetWorkOnFloatValues

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 352 · function

```
void UEnvQueryTest::SetWorkOnFloatValues(bool bWorkOnFloats)
```

AST · строки 352–376

```
354 Записывает в bWorkOnFloatValues значение bWorkOnFloats
357 Если (bWorkOnFloats)
359   Если (FilterType == EEnvTestFilterType::Match)
361     Записывает в FilterType значение EEnvTestFilterType::Range
364 Иначе
366   Если (FilterType != EEnvTestFilterType::Match)
368     Записывает в FilterType значение EEnvTestFilterType::Match
372   Записывает в ScoringEquation значение EEnvTestScoreEquation::Constant
375 Вызывает UpdatePreviewData()
```

<a id="sym-1159831"></a>

## UEnvQueryTest::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 379 · function

```
void UEnvQueryTest::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 379–397

```
381 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
383 Если (PropertyChangedEvent.MemberProperty)
385   Объявляет — const FName MemberPropName = PropertyChangedEvent.MemberProperty->GetFName();
387   Если (MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, TestPurpose) || MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FilterType) || MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ClampMaxType) || MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ClampMinType) || MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoringEquation) || MemberPropName == GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoringFactor))
394     Вызывает UpdatePreviewData()
```

<a id="sym-1159832"></a>

## UEnvQueryTest::UpdatePreviewData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTest.cpp, строка 400 · function

```
void UEnvQueryTest::UpdatePreviewData()
```

AST · строки 400–491

```
402 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
403   Вызывает PreviewData.Samples.Reset(FEnvQueryTestScoringPreview::DefaultSamplesCount)
405   Выбор ветви — switch (ScoringEquation)
407     Ветка EEnvTestScoreEquation::Linear
409       Цикл — for (int32 SampleIndex = 0; SampleIndex < FEnvQueryTestScoringPreview::DefaultSamplesCount; ++SampleIndex)
411         Вызывает PreviewData.Samples.Add(static_cast<float>(SampleIndex) / (FEnvQueryTestScoringPreview::DefaultSamplesCount - 1))
414       Выходит из ближайшего цикла или switch — break;
415     Ветка EEnvTestScoreEquation::Square
417       Цикл — for (int32 SampleIndex = 0; SampleIndex < FEnvQueryTestScoringPreview::DefaultSamplesCount; ++SampleIndex)
419         Вызывает PreviewData.Samples.Add(FMath::Square(static_cast<float>(SampleIndex) / (FEnvQueryTestScoringPreview::DefaultSamplesCount - 1)))
422       Выходит из ближайшего цикла или switch — break;
423     Ветка EEnvTestScoreEquation::InverseLinear
425       Цикл — for (int32 SampleIndex = 0; SampleIndex < FEnvQueryTestScoringPreview::DefaultSamplesCount; ++SampleIndex)
427         Вызывает PreviewData.Samples.Add(1.f - static_cast<float>(SampleIndex) / (FEnvQueryTestScoringPreview::DefaultSamplesCount - 1))
430       Выходит из ближайшего цикла или switch — break;
431     Ветка EEnvTestScoreEquation::SquareRoot
433       Цикл — for (int32 SampleIndex = 0; SampleIndex < FEnvQueryTestScoringPreview::DefaultSamplesCount; ++SampleIndex)
435         Вызывает PreviewData.Samples.Add(FMath::Sqrt(static_cast<float>(SampleIndex) / (FEnvQueryTestScoringPreview::DefaultSamplesCount - 1)))
438       Выходит из ближайшего цикла или switch — break;
439     Ветка EEnvTestScoreEquation::Constant
441       Цикл — for (int32 SampleIndex = 0; SampleIndex < FEnvQueryTestScoringPreview::DefaultSamplesCount; ++SampleIndex)
443         Вызывает PreviewData.Samples.Add(0.5f)
446       Выходит из ближайшего цикла или switch — break;
447     Ветка default
448       Вызывает checkNoEntry()
449       Выходит из ближайшего цикла или switch — break;
452   Объявляет — const bool bInversed = ScoringFactor.GetValue() < 0.0f;
453   Если (bInversed)
455     Перебор — for (float& Sample : PreviewData.Samples)
457       Записывает в Sample значение 1.f - Sample
462   Записывает в PreviewData.bShowClampMin значение (ClampMinType != EEnvQueryTestClamping::None)
463   Записывает в PreviewData.bShowClampMax значение (ClampMaxType != EEnvQueryTestClamping::None)
464   Объявляет — const bool bCanFilter = (TestPurpose != EEnvTestPurpose::Score);
465   Записывает в PreviewData.bShowFilterHigh значение ((FilterType == EEnvTestFilterType::Maximum) || (FilterType == EEnvTestFilterType::Range)) && bCanFilter
466   Записывает в PreviewData.bShowFilterLow значение ((FilterType == EEnvTestFilterType::Minimum) || (FilterType == EEnvTestFilterType::Range)) && bCanFilter
468   Записывает в PreviewData.FilterLow значение 0.2f
469   Записывает в PreviewData.FilterHigh значение 0.8f
470   Записывает в PreviewData.ClampMin значение (ClampMinType == EEnvQueryTestClamping::FilterThreshold) ? PreviewData.FilterLow : 0.3f
471   Записывает в PreviewData.ClampMax значение (ClampMaxType == EEnvQueryTestClamping::FilterThreshold) ? PreviewData.FilterHigh : 0.7f
473   Если (PreviewData.bShowClampMin)
475     Объявляет — const int32 FixedIdx = FMath::RoundToInt(PreviewData.ClampMin * (PreviewData.Samples.Num() - 1));
476     Цикл — for (int32 Idx = 0; Idx < FixedIdx; Idx++)
478       Записывает в PreviewData.Samples[Idx] значение PreviewData.Samples[FixedIdx]
482   Если (PreviewData.bShowClampMax)
484     Объявляет — const int32 FixedIdx = FMath::RoundToInt(PreviewData.ClampMax * (PreviewData.Samples.Num() - 1));
485     Цикл — for (int32 Idx = FixedIdx + 1; Idx < PreviewData.Samples.Num(); Idx++)
487       Записывает в PreviewData.Samples[Idx] значение PreviewData.Samples[FixedIdx]
```

<a id="sym-1159833"></a>

## FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 10 · function

```
void FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations(const FVector & Source,TArray<FNavLocation> & Points)
```

Границы Ctags · строки 10–25

```
12 Объявляет — FVector HitPos(FVector::ZeroVector);
13 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
15   Объявляет — const bool bHit = RunLineTrace(Source, Points[Idx].Location, HitPos);
16   Если (bHit)
18     Записывает в Points[Idx] значение FNavLocation(HitPos)
20   Иначе
20     Если (TraceMode == ETraceMode::Discard)
22       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1159834"></a>

## FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 28 · function

```
void FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations(const FVector & Source,TArray<FNavLocation> & Points)
```

Границы Ctags · строки 28–43

```
30 Объявляет — FVector HitPos(FVector::ZeroVector);
31 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
33   Объявляет — const bool bHit = RunBoxTrace(Source, Points[Idx].Location, HitPos);
34   Если (bHit)
36     Записывает в Points[Idx] значение FNavLocation(HitPos)
38   Иначе
38     Если (TraceMode == ETraceMode::Discard)
40       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1159835"></a>

## FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 46 · function

```
void FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations(const FVector & Source,TArray<FNavLocation> & Points)
```

Границы Ctags · строки 46–61

```
48 Объявляет — FVector HitPos(FVector::ZeroVector);
49 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
51   Объявляет — const bool bHit = RunSphereTrace(Source, Points[Idx].Location, HitPos);
52   Если (bHit)
54     Записывает в Points[Idx] значение FNavLocation(HitPos)
56   Иначе
56     Если (TraceMode == ETraceMode::Discard)
58       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1159836"></a>

## FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 64 · function

```
void FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations(const FVector & Source,TArray<FNavLocation> & Points)
```

Границы Ctags · строки 64–79

```
66 Объявляет — FVector HitPos(FVector::ZeroVector);
67 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
69   Объявляет — const bool bHit = RunCapsuleTrace(Source, Points[Idx].Location, HitPos);
70   Если (bHit)
72     Записывает в Points[Idx] значение FNavLocation(HitPos)
74   Иначе
74     Если (TraceMode == ETraceMode::Discard)
76       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1159837"></a>

## FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 82 · function

```
void FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D(const TArray<FRayStartEnd> & Rays,TArray<FNavLocation> & OutPoints)
```

Границы Ctags · строки 82–98

```
84 Объявляет — FVector HitPos(FVector::ZeroVector);
86 Цикл — for (int32 RayIndex = 0; RayIndex < Rays.Num(); ++RayIndex)
88   Объявляет — const FVector StartLocation = Rays[RayIndex].RayStart;
90   Объявляет — FVector EndLocation = Rays[RayIndex].RayEnd;
91   Записывает в EndLocation.Z значение StartLocation.Z
92   Объявляет — const bool bHit = RunLineTrace(StartLocation, Rays[RayIndex].RayEnd, HitPos);
93   Если (bHit || TraceMode != ETraceMode::Discard)
95     Вызывает OutPoints.Add(FNavLocation(bHit ? HitPos : EndLocation))
```

<a id="sym-1159838"></a>

## FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 101 · function

```
void FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D(const TArray<FRayStartEnd> & Rays,TArray<FNavLocation> & OutPoints)
```

Границы Ctags · строки 101–117

```
103 Объявляет — FVector HitPos(FVector::ZeroVector);
105 Цикл — for (int32 RayIndex = 0; RayIndex < Rays.Num(); ++RayIndex)
107   Объявляет — const FVector StartLocation = Rays[RayIndex].RayStart;
109   Объявляет — FVector EndLocation = Rays[RayIndex].RayEnd;
110   Записывает в EndLocation.Z значение StartLocation.Z
111   Объявляет — const bool bHit = RunBoxTrace(StartLocation, Rays[RayIndex].RayEnd, HitPos);
112   Если (bHit || TraceMode != ETraceMode::Discard)
114     Вызывает OutPoints.Add(FNavLocation(bHit ? HitPos : EndLocation))
```

<a id="sym-1159839"></a>

## FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 120 · function

```
void FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D(const TArray<FRayStartEnd> & Rays,TArray<FNavLocation> & OutPoints)
```

Границы Ctags · строки 120–136

```
122 Объявляет — FVector HitPos(FVector::ZeroVector);
124 Цикл — for (int32 RayIndex = 0; RayIndex < Rays.Num(); ++RayIndex)
126   Объявляет — const FVector StartLocation = Rays[RayIndex].RayStart;
128   Объявляет — FVector EndLocation = Rays[RayIndex].RayEnd;
129   Записывает в EndLocation.Z значение StartLocation.Z
130   Объявляет — const bool bHit = RunSphereTrace(StartLocation, Rays[RayIndex].RayEnd, HitPos);
131   Если (bHit || TraceMode != ETraceMode::Discard)
133     Вызывает OutPoints.Add(FNavLocation(bHit ? HitPos : EndLocation))
```

<a id="sym-1159840"></a>

## FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 139 · function

```
void FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D(const TArray<FRayStartEnd> & Rays,TArray<FNavLocation> & OutPoints)
```

Границы Ctags · строки 139–155

```
141 Объявляет — FVector HitPos(FVector::ZeroVector);
143 Цикл — for (int32 RayIndex = 0; RayIndex < Rays.Num(); ++RayIndex)
145   Объявляет — const FVector StartLocation = Rays[RayIndex].RayStart;
147   Объявляет — FVector EndLocation = Rays[RayIndex].RayEnd;
148   Записывает в EndLocation.Z значение StartLocation.Z
149   Объявляет — const bool bHit = RunCapsuleTrace(StartLocation, Rays[RayIndex].RayEnd, HitPos);
150   Если (bHit || TraceMode != ETraceMode::Discard)
152     Вызывает OutPoints.Add(FNavLocation(bHit ? HitPos : EndLocation))
```

<a id="sym-1159841"></a>

## FEQSHelpers::FBatchTrace::DoProject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 158 · function

```
void FEQSHelpers::FBatchTrace::DoProject(TArray<FNavLocation> & Points,float StartOffsetZ,float EndOffsetZ,float HitOffsetZ)
```

Границы Ctags · строки 158–179

```
160 Объявляет — FVector HitPos(FVector::ZeroVector);
161 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
163   Объявляет — const bool bHit = RunLineTrace(Points[Idx].Location + FVector(0, 0, StartOffsetZ), Points[Idx].Location + FVector(0, 0, EndOffsetZ), HitPos);
165   Если (bHit)
167     Записывает в Points[Idx] значение FNavLocation(HitPos + FVector(0, 0, HitOffsetZ))
169   Иначе
169     Если (TraceMode == ETraceMode::Discard)
171       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
174   Если (TraceHits.IsValidIndex(Idx))
176     Записывает в TraceHits[Idx] значение bHit ? 1 : 0
```

<a id="sym-1159842"></a>

## FEQSHelpers::FBatchTrace::DoProject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 182 · function

```
void FEQSHelpers::FBatchTrace::DoProject(TArray<FNavLocation> & Points,float StartOffsetZ,float EndOffsetZ,float HitOffsetZ)
```

Границы Ctags · строки 182–202

```
184 Объявляет — FVector HitPos(FVector::ZeroVector);
185 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
187   Объявляет — const bool bHit = RunBoxTrace(Points[Idx].Location + FVector(0, 0, StartOffsetZ), Points[Idx].Location + FVector(0, 0, EndOffsetZ), HitPos);
188   Если (bHit)
190     Записывает в Points[Idx] значение FNavLocation(HitPos + FVector(0, 0, HitOffsetZ))
192   Иначе
192     Если (TraceMode == ETraceMode::Discard)
194       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
197   Если (TraceHits.IsValidIndex(Idx))
199     Записывает в TraceHits[Idx] значение bHit ? 1 : 0
```

<a id="sym-1159843"></a>

## FEQSHelpers::FBatchTrace::DoProject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 205 · function

```
void FEQSHelpers::FBatchTrace::DoProject(TArray<FNavLocation> & Points,float StartOffsetZ,float EndOffsetZ,float HitOffsetZ)
```

Границы Ctags · строки 205–225

```
207 Объявляет — FVector HitPos(FVector::ZeroVector);
208 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
210   Объявляет — const bool bHit = RunSphereTrace(Points[Idx].Location + FVector(0, 0, StartOffsetZ), Points[Idx].Location + FVector(0, 0, EndOffsetZ), HitPos);
211   Если (bHit)
213     Записывает в Points[Idx] значение FNavLocation(HitPos + FVector(0, 0, HitOffsetZ))
215   Иначе
215     Если (TraceMode == ETraceMode::Discard)
217       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
220   Если (TraceHits.IsValidIndex(Idx))
222     Записывает в TraceHits[Idx] значение bHit ? 1 : 0
```

<a id="sym-1159844"></a>

## FEQSHelpers::FBatchTrace::DoProject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 228 · function

```
void FEQSHelpers::FBatchTrace::DoProject(TArray<FNavLocation> & Points,float StartOffsetZ,float EndOffsetZ,float HitOffsetZ)
```

Границы Ctags · строки 228–248

```
230 Объявляет — FVector HitPos(FVector::ZeroVector);
231 Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
233   Объявляет — const bool bHit = RunCapsuleTrace(Points[Idx].Location + FVector(0, 0, StartOffsetZ), Points[Idx].Location + FVector(0, 0, EndOffsetZ), HitPos);
234   Если (bHit)
236     Записывает в Points[Idx] значение FNavLocation(HitPos + FVector(0, 0, HitOffsetZ))
238   Иначе
238     Если (TraceMode == ETraceMode::Discard)
240       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
243   Если (TraceHits.IsValidIndex(Idx))
245     Записывает в TraceHits[Idx] значение bHit ? 1 : 0
```

<a id="sym-1159845"></a>

## FEQSHelpers::RunRaycastsOnNavHitOnlyWalls

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 250 · function

```
void FEQSHelpers::RunRaycastsOnNavHitOnlyWalls(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const TArray<AActor * > & IgnoredActors,const ETraceMode TraceMode)
```

AST · строки 250–320

```
252 Объявляет — FSharedConstNavQueryFilter NavigationFilter = UNavigationQueryFilter::GetQueryFilter(NavData, &Querier, TraceData.NavigationFilter);
254 Объявляет — TArray<FNavigationRaycastWork> RaycastWorkload;
255 Вызывает RaycastWorkload.Reserve(Points.Num())
257 Перебор — for (const auto& ItemLocation : Points)
259   Вызывает RaycastWorkload.Add(FNavigationRaycastWork(SourcePt, ItemLocation.Location))
262 Вызывает NavData.BatchRaycast(RaycastWorkload, NavigationFilter)
268 Вызывает Points.Reset()
269 Объявляет — TArray<FRayStartEnd> GeometryTraceCandidates;
270 Цикл — for (int32 ResultIndex = 0; ResultIndex < RaycastWorkload.Num(); ResultIndex++)
272   Если (RaycastWorkload[ResultIndex].bDidHit)
274     Если (GeometryTraceCandidates.GetSlack() == 0)
277       Вызывает GeometryTraceCandidates.Reserve(RaycastWorkload.Num())
279     Вызывает GeometryTraceCandidates.Add(FRayStartEnd(RaycastWorkload[ResultIndex].HitLocation.Location, RaycastWorkload[ResultIndex].RayEnd))
281   Иначе
283     Вызывает Points.Add(RaycastWorkload[ResultIndex].HitLocation)
287 Если (GeometryTraceCandidates.Num() > 0)
289   Вызывает check(NavData.GetWorld())
291   Объявляет — FVector TraceExtent(TraceData.ExtentX, TraceData.ExtentY, TraceData.ExtentZ);
293   Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(EnvQueryTrace), TraceData.bTraceComplex);
294   Вызывает TraceParams.AddIgnoredActors(IgnoredActors)
296   Объявляет — FBatchTrace TraceHelper(NavData.GetWorld(), TraceData, TraceParams, TraceExtent, TraceMode);
298   Выбор ветви — switch (TraceData.TraceShape)
300     Ветка EEnvTraceShape::Line
301       Вызывает TraceHelper.DoMultiSourceMultiDestinations2D<EEnvTraceShape::Line>(GeometryTraceCandidates, Points)
302       Выходит из ближайшего цикла или switch — break;
304     Ветка EEnvTraceShape::Sphere
305       Вызывает TraceHelper.DoMultiSourceMultiDestinations2D<EEnvTraceShape::Sphere>(GeometryTraceCandidates, Points)
306       Выходит из ближайшего цикла или switch — break;
308     Ветка EEnvTraceShape::Capsule
309       Вызывает TraceHelper.DoMultiSourceMultiDestinations2D<EEnvTraceShape::Capsule>(GeometryTraceCandidates, Points)
310       Выходит из ближайшего цикла или switch — break;
312     Ветка EEnvTraceShape::Box
313       Вызывает TraceHelper.DoMultiSourceMultiDestinations2D<EEnvTraceShape::Box>(GeometryTraceCandidates, Points)
314       Выходит из ближайшего цикла или switch — break;
316     Ветка default
317       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1159846"></a>

## FEQSHelpers::FBatchTrace::RunLineTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 322 · function

```
bool FEQSHelpers::FBatchTrace::RunLineTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

Границы Ctags · строки 322–328

```
324 Объявляет — FHitResult OutHit;
325 Объявляет — const bool bHit = World->LineTraceSingleByChannel(OutHit, StartPos, EndPos, Channel, QueryParams, ResponseParams);
326 Записывает в HitPos значение OutHit.Location
327 Возвращает bHit
```

<a id="sym-1159847"></a>

## FEQSHelpers::FBatchTrace::RunSphereTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 330 · function

```
bool FEQSHelpers::FBatchTrace::RunSphereTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

Границы Ctags · строки 330–336

```
332 Объявляет — FHitResult OutHit;
333 Объявляет — const bool bHit = World->SweepSingleByChannel(OutHit, StartPos, EndPos, FQuat::Identity, Channel, FCollisionShape::MakeSphere(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision)), QueryParams, ResponseParams);
334 Записывает в HitPos значение OutHit.Location
335 Возвращает bHit
```

<a id="sym-1159848"></a>

## FEQSHelpers::FBatchTrace::RunCapsuleTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 338 · function

```
bool FEQSHelpers::FBatchTrace::RunCapsuleTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

Границы Ctags · строки 338–344

```
340 Объявляет — FHitResult OutHit;
341 Объявляет — const bool bHit = World->SweepSingleByChannel(OutHit, StartPos, EndPos, FQuat::Identity, Channel, FCollisionShape::MakeCapsule(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision), FloatCastChecked<float>(Extent.Z, 1./16.)), QueryParams, ResponseParams);
342 Записывает в HitPos значение OutHit.Location
343 Возвращает bHit
```

<a id="sym-1159849"></a>

## FEQSHelpers::FBatchTrace::RunBoxTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 346 · function

```
bool FEQSHelpers::FBatchTrace::RunBoxTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

Границы Ctags · строки 346–352

```
348 Объявляет — FHitResult OutHit;
349 Объявляет — const bool bHit = World->SweepSingleByChannel(OutHit, StartPos, EndPos, FQuat((EndPos - StartPos).Rotation()), Channel, FCollisionShape::MakeBox(Extent), QueryParams, ResponseParams);
350 Записывает в HitPos значение OutHit.Location
351 Возвращает bHit
```

<a id="sym-1159850"></a>

## FEQSHelpers::RunNavRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 354 · function

```
void FEQSHelpers::RunNavRaycasts(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const ETraceMode TraceMode)
```

AST · строки 354–383

```
356 Объявляет — FSharedConstNavQueryFilter NavigationFilter = UNavigationQueryFilter::GetQueryFilter(NavData, &Querier, TraceData.NavigationFilter);
358 Объявляет — TArray<FNavigationRaycastWork> RaycastWorkload;
359 Вызывает RaycastWorkload.Reserve(Points.Num())
361 Перебор — for (const auto& ItemLocation : Points)
363   Вызывает RaycastWorkload.Add(FNavigationRaycastWork(SourcePt, ItemLocation.Location))
366 Вызывает NavData.BatchRaycast(RaycastWorkload, NavigationFilter)
368 Цикл — for (int32 Idx = 0; Idx < Points.Num(); Idx++)
370   Записывает в Points[Idx] значение RaycastWorkload[Idx].HitLocation
373 Если (TraceMode == ETraceMode::Discard)
375   Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; --Idx)
377     Если (!RaycastWorkload[Idx].bDidHit)
379       Вызывает Points.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1159851"></a>

## FEQSHelpers::RunNavProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 385 · function

```
void FEQSHelpers::RunNavProjection(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,const ETraceMode TraceMode)
```

AST · строки 385–428

```
387 Объявляет — FSharedConstNavQueryFilter NavigationFilter = UNavigationQueryFilter::GetQueryFilter(NavData, &Querier, TraceData.NavigationFilter);
388 Объявляет — TArray<FNavigationProjectionWork> Workload;
389 Вызывает Workload.Reserve(Points.Num())
391 Если (TraceData.ProjectDown == TraceData.ProjectUp)
393   Перебор — for (const auto& Point : Points)
395     Вызывает Workload.Add(FNavigationProjectionWork(Point.Location))
398 Иначе
400   Объявляет — const FVector VerticalOffset = FVector(0, 0, (TraceData.ProjectUp - TraceData.ProjectDown) / 2);
401   Перебор — for (const auto& Point : Points)
403     Вызывает Workload.Add(FNavigationProjectionWork(Point.Location + VerticalOffset))
407 Объявляет — const FVector ProjectionExtent(TraceData.ExtentX, TraceData.ExtentX, (TraceData.ProjectDown + TraceData.ProjectUp) / 2);
408 Вызывает NavData.BatchProjectPoints(Workload, ProjectionExtent, NavigationFilter)
410 Цикл — for (int32 Idx = Workload.Num() - 1; Idx >= 0; Idx--)
412   Если (Workload[Idx].bResult)
414     Записывает в Points[Idx] значение Workload[Idx].OutLocation
415     Обновляет Points[Idx].Location.Z операцией += с TraceData.PostProjectionVerticalOffset
419 Если (TraceMode == ETraceMode::Discard)
421   Объявляет — const FNavLocation* PointsBegin = Points.GetData();
422   Объявляет — int32 NewNum = Algo::StableRemoveIf(Points, [&Workload, PointsBegin](FNavLocation& Point) { return !Workload[IntCastChecked<int32>(&Point - PointsBegin)].bResult; });
426   Вызывает Points.SetNum(NewNum, EAllowShrinking::No)
```

<a id="sym-1159852"></a>

## FEQSHelpers::RunNavProjection::__anonf7a139ad0102

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 423 · function

```
FEQSHelpers::RunNavProjection::__anonf7a139ad0102(FNavLocation& Point)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&Workload, PointsBegin]
424 Возвращает !Workload[IntCastChecked<int32>(&Point - PointsBegin)].bResult
```

<a id="sym-1159853"></a>

## FEQSHelpers::RunPhysRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 430 · function

```
void FEQSHelpers::RunPhysRaycasts(UWorld * World,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const TArray<AActor * > & IgnoredActors,const ETraceMode TraceMode)
```

AST · строки 430–460

```
432 Объявляет — FVector TraceExtent(TraceData.ExtentX, TraceData.ExtentY, TraceData.ExtentZ);
434 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(EnvQueryTrace), TraceData.bTraceComplex);
435 Вызывает TraceParams.AddIgnoredActors(IgnoredActors)
437 Объявляет — FBatchTrace BatchOb(World, TraceData, TraceParams, TraceExtent, TraceMode);
439 Выбор ветви — switch (TraceData.TraceShape)
441   Ветка EEnvTraceShape::Line
442     Вызывает BatchOb.DoSingleSourceMultiDestinations<EEnvTraceShape::Line>(SourcePt, Points)
443     Выходит из ближайшего цикла или switch — break;
445   Ветка EEnvTraceShape::Sphere
446     Вызывает BatchOb.DoSingleSourceMultiDestinations<EEnvTraceShape::Sphere>(SourcePt, Points)
447     Выходит из ближайшего цикла или switch — break;
449   Ветка EEnvTraceShape::Capsule
450     Вызывает BatchOb.DoSingleSourceMultiDestinations<EEnvTraceShape::Capsule>(SourcePt, Points)
451     Выходит из ближайшего цикла или switch — break;
453   Ветка EEnvTraceShape::Box
454     Вызывает BatchOb.DoSingleSourceMultiDestinations<EEnvTraceShape::Box>(SourcePt, Points)
455     Выходит из ближайшего цикла или switch — break;
457   Ветка default
458     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1159854"></a>

## FEQSHelpers::RunPhysProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 462 · function

```
void FEQSHelpers::RunPhysProjection(UWorld * World,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,const ETraceMode TraceMode)
```

AST · строки 462–491

```
464 Объявляет — FVector TraceExtent(TraceData.ExtentX, TraceData.ExtentY, TraceData.ExtentZ);
466 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(EnvQueryTrace), TraceData.bTraceComplex);
468 Объявляет — FBatchTrace BatchOb(World, TraceData, TraceParams, TraceExtent, TraceMode);
470 Выбор ветви — switch (TraceData.TraceShape)
472   Ветка EEnvTraceShape::Line
473     Вызывает BatchOb.DoProject<EEnvTraceShape::Line>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
474     Выходит из ближайшего цикла или switch — break;
476   Ветка EEnvTraceShape::Sphere
477     Вызывает BatchOb.DoProject<EEnvTraceShape::Sphere>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
478     Выходит из ближайшего цикла или switch — break;
480   Ветка EEnvTraceShape::Capsule
481     Вызывает BatchOb.DoProject<EEnvTraceShape::Capsule>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
482     Выходит из ближайшего цикла или switch — break;
484   Ветка EEnvTraceShape::Box
485     Вызывает BatchOb.DoProject<EEnvTraceShape::Box>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
486     Выходит из ближайшего цикла или switch — break;
488   Ветка default
489     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1159855"></a>

## FEQSHelpers::RunPhysProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 493 · function

```
void FEQSHelpers::RunPhysProjection(UWorld * World,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,TArray<uint8> & TraceHits)
```

AST · строки 493–525

```
495 Объявляет — FVector TraceExtent(TraceData.ExtentX, TraceData.ExtentY, TraceData.ExtentZ);
497 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(EnvQueryTrace), TraceData.bTraceComplex);
499 Объявляет — FBatchTrace BatchOb(World, TraceData, TraceParams, TraceExtent, ETraceMode::Keep);
500 Вызывает BatchOb.TraceHits.AddZeroed(Points.Num())
502 Выбор ветви — switch (TraceData.TraceShape)
504   Ветка EEnvTraceShape::Line
505     Вызывает BatchOb.DoProject<EEnvTraceShape::Line>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
506     Выходит из ближайшего цикла или switch — break;
508   Ветка EEnvTraceShape::Sphere
509     Вызывает BatchOb.DoProject<EEnvTraceShape::Sphere>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
510     Выходит из ближайшего цикла или switch — break;
512   Ветка EEnvTraceShape::Capsule
513     Вызывает BatchOb.DoProject<EEnvTraceShape::Capsule>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
514     Выходит из ближайшего цикла или switch — break;
516   Ветка EEnvTraceShape::Box
517     Вызывает BatchOb.DoProject<EEnvTraceShape::Box>(Points, TraceData.ProjectUp, -TraceData.ProjectDown, TraceData.PostProjectionVerticalOffset)
518     Выходит из ближайшего цикла или switch — break;
520   Ветка default
521     Выходит из ближайшего цикла или switch — break;
524 Вызывает TraceHits.Append(BatchOb.TraceHits)
```

<a id="sym-1159856"></a>

## FEQSHelpers::RunNavRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 530 · function

```
void FEQSHelpers::RunNavRaycasts(const ANavigationData & NavData,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,ETraceMode TraceMode)
```

Передаёт управление RunNavRaycasts с аргументами NavData, NavData, TraceData, SourcePt, Points, TraceMode. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает RunNavRaycasts(NavData, NavData, TraceData, SourcePt, Points, TraceMode)
```

<a id="sym-1159857"></a>

## FEQSHelpers::RunNavProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.cpp, строка 535 · function

```
void FEQSHelpers::RunNavProjection(const ANavigationData & NavData,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,ETraceMode TraceMode)
```

Передаёт управление RunNavProjection с аргументами NavData, NavData, TraceData, Points, TraceMode. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает RunNavProjection(NavData, NavData, TraceData, Points, TraceMode)
```

<a id="sym-1159858"></a>

## FEQSHelpers::FBatchTrace::FBatchTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 35 · function

```
FEQSHelpers::FBatchTrace::FBatchTrace(UWorld * InWorld,enum ECollisionChannel InChannel,const FCollisionQueryParams & InParams,const FVector & InExtent,ETraceMode InTraceMode)
```

AST · строки 35–40

```
37 Инициализирует — : World(InWorld), Extent(InExtent), QueryParams(InParams), Channel(InChannel), TraceMode(InTraceMode)
38 Пустое тело функции.
```

<a id="sym-1159859"></a>

## FEQSHelpers::FBatchTrace::FBatchTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 42 · function

```
FEQSHelpers::FBatchTrace::FBatchTrace(UWorld * InWorld,const FEnvTraceData & TraceData,const FCollisionQueryParams & InParams,const FVector & InExtent,ETraceMode InTraceMode)
```

AST · строки 42–54

```
44 Инициализирует — : World(InWorld), Extent(InExtent), QueryParams(InParams), TraceMode(InTraceMode)
46 Если (TraceData.TraceMode == EEnvQueryTrace::GeometryByProfile)
48   Вызывает UCollisionProfile::GetChannelAndResponseParams(TraceData.TraceProfileName, Channel, ResponseParams)
50 Иначе
52   Записывает в Channel значение UEngineTypes::ConvertToCollisionChannel(TraceData.TraceChannel)
```

<a id="sym-1159860"></a>

## FEQSHelpers::FBatchTrace::RunLineTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 56 · prototype

```
bool FEQSHelpers::FBatchTrace::RunLineTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159846)

<a id="sym-1159861"></a>

## FEQSHelpers::FBatchTrace::RunSphereTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 58 · prototype

```
bool FEQSHelpers::FBatchTrace::RunSphereTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159847)

<a id="sym-1159862"></a>

## FEQSHelpers::FBatchTrace::RunCapsuleTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 60 · prototype

```
bool FEQSHelpers::FBatchTrace::RunCapsuleTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159848)

<a id="sym-1159863"></a>

## FEQSHelpers::FBatchTrace::RunBoxTrace

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 62 · prototype

```
bool FEQSHelpers::FBatchTrace::RunBoxTrace(const FVector & StartPos,const FVector & EndPos,FVector & HitPos) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159849)

<a id="sym-1159864"></a>

## FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 65 · function

```
void FEQSHelpers::FBatchTrace::DoSingleSourceMultiDestinations(const FVector & Source,TArray<FNavLocation> & Points)
```

AST · строки 65–68

```
67 Вызывает UE_LOGF(LogEQS, Error, "FBatchTrace::DoSingleSourceMultiDestinations called with unhandled trace type: %d", int32(TraceType))
```

<a id="sym-1159865"></a>

## FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 73 · function

```
void FEQSHelpers::FBatchTrace::DoMultiSourceMultiDestinations2D(const TArray<FRayStartEnd> & Rays,TArray<FNavLocation> & OutPoints)
```

AST · строки 73–76

```
75 Вызывает UE_LOGF(LogEQS, Error, "FBatchTrace::DoMultiSourceMultiDestinations2D called with unhandled trace type: %d", int32(TraceType))
```

<a id="sym-1159866"></a>

## FEQSHelpers::FBatchTrace::DoProject

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 79 · function

```
void FEQSHelpers::FBatchTrace::DoProject(TArray<FNavLocation> & Points,float StartOffsetZ,float EndOffsetZ,float HitOffsetZ)
```

AST · строки 79–82

```
81 Вызывает UE_LOGF(LogEQS, Error, "FBatchTrace::DoSingleSourceMultiDestinations called with unhandled trace type: %d", int32(TraceType))
```

<a id="sym-1159867"></a>

## FEQSHelpers::RunNavRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 85 · prototype

```
void FEQSHelpers::RunNavRaycasts(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const ETraceMode TraceMode=ETraceMode::Keep)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159850)

<a id="sym-1159868"></a>

## FEQSHelpers::RunNavProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 86 · prototype

```
void FEQSHelpers::RunNavProjection(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,const ETraceMode TraceMode=ETraceMode::Discard)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159851)

<a id="sym-1159869"></a>

## FEQSHelpers::RunPhysRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 87 · prototype

```
void FEQSHelpers::RunPhysRaycasts(UWorld * World,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const TArray<AActor * > & IgnoredActors,const ETraceMode TraceMode=ETraceMode::Keep)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159853)

<a id="sym-1159870"></a>

## FEQSHelpers::RunPhysProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 88 · prototype

```
void FEQSHelpers::RunPhysProjection(UWorld * World,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,const ETraceMode TraceMode=ETraceMode::Discard)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159854)

<a id="sym-1159871"></a>

## FEQSHelpers::RunPhysProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 89 · prototype

```
void FEQSHelpers::RunPhysProjection(UWorld * World,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,TArray<uint8> & TraceHits)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159855)

<a id="sym-1159872"></a>

## FEQSHelpers::RunRaycastsOnNavHitOnlyWalls

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 93 · prototype

```
void FEQSHelpers::RunRaycastsOnNavHitOnlyWalls(const ANavigationData & NavData,const UObject & Querier,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,const TArray<AActor * > & IgnoredActors,const ETraceMode TraceMode=ETraceMode::Keep)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159845)

Комментарий исходника

```
Does initial raycast on navmesh, just like, RunNavRaycasts but
once it hits navmesh edge it does a geometry trace to determine whether
it hit a wall or a ledge (empty space).
```

<a id="sym-1159873"></a>

## FEQSHelpers::RunNavRaycasts

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 98 · prototype

```
UE_DEPRECATED_FORGAME (4.12,"This function is now deprecated, please use version with Querier argument instead.")void FEQSHelpers::RunNavRaycasts(const ANavigationData & NavData,const FEnvTraceData & TraceData,const FVector & SourcePt,TArray<FNavLocation> & Points,ETraceMode TraceMode=ETraceMode::Keep)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1160.md#sym-1159942)

<a id="sym-1159874"></a>

## FEQSHelpers::RunNavProjection

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTraceHelpers.h, строка 101 · prototype

```
UE_DEPRECATED_FORGAME (4.12,"This function is now deprecated, please use version with Querier argument instead.")void FEQSHelpers::RunNavProjection(const ANavigationData & NavData,const FEnvTraceData & TraceData,TArray<FNavLocation> & Points,ETraceMode TraceMode=ETraceMode::Discard)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 34](symbols-1160.md#sym-1159956)

<a id="sym-1159875"></a>

## FEnvQueryResult::GetItemAsActor

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 29 · function

```
AActor * FEnvQueryResult::GetItemAsActor(int32 Index) const
```

AST · строки 29–41

```
31 Если (Items.IsValidIndex(Index) && (ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass()))
35   Объявляет — UEnvQueryItemType_ActorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_ActorBase>();
36   Вызывает check(DefTypeOb != nullptr)
37   Возвращает DefTypeOb->GetActor(RawData.GetData() + Items[Index].DataOffset)
40 Возвращает nullptr
```

<a id="sym-1159876"></a>

## FEnvQueryResult::GetItemAsLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 43 · function

```
FVector FEnvQueryResult::GetItemAsLocation(int32 Index) const
```

AST · строки 43–55

```
45 Если (Items.IsValidIndex(Index) && (ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
49   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_VectorBase>();
50   Вызывает check(DefTypeOb != nullptr)
51   Возвращает DefTypeOb->GetItemLocation(RawData.GetData() + Items[Index].DataOffset)
54 Возвращает FVector::ZeroVector
```

<a id="sym-1159877"></a>

## FEnvQueryResult::GetAllAsActors

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 57 · function

```
void FEnvQueryResult::GetAllAsActors(TArray<AActor * > & OutActors) const
```

AST · строки 57–73

```
59 Если ((ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_ActorBase::StaticClass()) && (Items.Num() > 0))
63   Объявляет — UEnvQueryItemType_ActorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_ActorBase>();
64   Вызывает check(DefTypeOb != nullptr)
66   Вызывает OutActors.Reserve(OutActors.Num() + Items.Num())
68   Перебор — for (const FEnvQueryItem& Item : Items)
70     Вызывает OutActors.Add(DefTypeOb->GetActor(RawData.GetData() + Item.DataOffset))
```

<a id="sym-1159878"></a>

## FEnvQueryResult::GetAllAsLocations

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 75 · function

```
void FEnvQueryResult::GetAllAsLocations(TArray<FVector> & OutLocations) const
```

AST · строки 75–91

```
77 Если ((ItemType.Get() != nullptr) && ItemType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()) && (Items.Num() > 0))
81   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = ItemType->GetDefaultObject<UEnvQueryItemType_VectorBase>();
82   Вызывает check(DefTypeOb != nullptr)
84   Вызывает OutLocations.Reserve(OutLocations.Num() + Items.Num())
86   Перебор — for (const FEnvQueryItem& Item : Items)
88     Вызывает OutLocations.Add(DefTypeOb->GetItemLocation(RawData.GetData() + Item.DataOffset))
```

<a id="sym-1159879"></a>

## UEnvQueryTypes::GetShortTypeName

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 96 · function

```
FText UEnvQueryTypes::GetShortTypeName(const UObject * Ob)
```

AST · строки 96–118

```
98 Если (Ob == nullptr)
100   Возвращает LOCTEXT("Unknown", "unknown")
103 Объявляет — const UClass* ObClass = Ob->IsA(UClass::StaticClass()) ? (const UClass*)Ob : Ob->GetClass();
104 Вызывает check(ObClass != nullptr)
105 Если (ObClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
107   Возвращает FText::FromString(ObClass->GetName().LeftChop(2))
110 Объявляет — FString TypeDesc = ObClass->GetName();
111 Объявляет — const int32 ShortNameIdx = TypeDesc.Find(TEXT("_"), ESearchCase::CaseSensitive);
112 Если (ShortNameIdx != INDEX_NONE)
114   Вызывает TypeDesc.MidInline(ShortNameIdx + 1, MAX_int32, EAllowShrinking::No)
117 Возвращает FText::FromString(TypeDesc)
```

<a id="sym-1159880"></a>

## UEnvQueryTypes::DescribeContext

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 120 · function

```
FText UEnvQueryTypes::DescribeContext(TSubclassOf<UEnvQueryContext> ContextClass)
```

Возвращает результат GetShortTypeName с аргументами ContextClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GetShortTypeName(ContextClass)
```

<a id="sym-1159881"></a>

## FEnvDirection::ToText

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 125 · function

```
FText FEnvDirection::ToText() const
```

AST · строки 125–142

```
127 Если (DirMode == EEnvDirection::TwoPoints)
129   Объявляет — FFormatNamedArguments Args;
130   Вызывает Args.Add(TEXT("LineFrom"), UEnvQueryTypes::DescribeContext(LineFrom))
131   Вызывает Args.Add(TEXT("LineTo"), UEnvQueryTypes::DescribeContext(LineTo))
133   Возвращает FText::Format(LOCTEXT("DescribeLineFromAndTo", "[From: {LineFrom} To: {LineTo}]"), Args)
135 Иначе
137   Объявляет — FFormatNamedArguments Args;
138   Вызывает Args.Add(TEXT("Rotation"), UEnvQueryTypes::DescribeContext(Rotation))
140   Возвращает FText::Format(LOCTEXT("DescribeRotation", "[{Rotation} rotation]"), Args)
```

<a id="sym-1159882"></a>

## FEnvTraceData::FEnvTraceData

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 144 · function

```
FEnvTraceData::FEnvTraceData()
```

AST · строки 144–152

```
144 Инициализирует — : VersionNum(0), ProjectDown(1024.0f), ProjectUp(1024.0f), ExtentX(10.0f), ExtentY(10.0f), ExtentZ(10.0f), PostProjectionVerticalOffset(0.0f), TraceChannel(TraceTypeQuery1), SerializedChannel(ECC_WorldStatic), TraceProfileName(NAME_None), TraceShape(EEnvTraceShape::Line), TraceMode(EEnvQueryTrace::None), bTraceComplex(false), bOnlyBlockingHits(true), bCanTraceOnNavMesh(true), bCanTraceOnGeometry(true), bCanDisableTrace(true), bCanProjectDown(false)
151 Пустое тело функции.
```

<a id="sym-1159883"></a>

## FEnvTraceData::ToText

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 154 · function

```
FText FEnvTraceData::ToText(FEnvTraceData::EDescriptionMode DescMode) const
```

AST · строки 154–255

```
156 Объявляет — FText Desc;
158 Если (TraceMode == EEnvQueryTrace::GeometryByChannel || TraceMode == EEnvQueryTrace::GeometryByProfile)
160   Объявляет — FNumberFormattingOptions NumberFormatOptions;
161   Записывает в NumberFormatOptions.MaximumFractionalDigits значение 2
164   Объявляет — FFormatNamedArguments Args;
165   Вызывает Args.Add(TEXT("ExtentX"), FText::AsNumber(ExtentX, &NumberFormatOptions))
166   Вызывает Args.Add(TEXT("ExtentY"), FText::AsNumber(ExtentY, &NumberFormatOptions))
167   Вызывает Args.Add(TEXT("ExtentZ"), FText::AsNumber(ExtentZ, &NumberFormatOptions))
169   Записывает в Desc значение (TraceShape == EEnvTraceShape::Line) ? LOCTEXT("Line", "line") : (TraceShape == EEnvTraceShape::Sphere) ? FText::Format(LOCTEXT("SphereWithRadius", "sphere (radius: {ExtentX})"), Args) : (TraceShape == EEnvTraceShape::Capsule) ? FText::Format(LOCTEXT("CasuleWithRadiusHalfHeight", "capsule (radius: {ExtentX}, half height: {ExtentZ})"), Args) : (TraceShape == EEnvTraceShape::Box) ? FText::Format(LOCTEXT("BoxWithExtents", "box (extent: {ExtentX} {ExtentY} {ExtentZ)"), Args) : LOCTEXT("Unknown", "unknown")
176   Если (DescMode == FEnvTraceData::Brief)
178     Объявляет — static UEnum* ChannelEnum = StaticEnum<ETraceTypeQuery>();
179     Вызывает check(ChannelEnum != nullptr)
181     Объявляет — FFormatNamedArguments Args;
182     Вызывает Args.Add(TEXT("ExtentDescription"), Desc)
183     Вызывает Args.Add(TEXT("ProjectionTraceDesc"), bCanProjectDown ? LOCTEXT("Projection", "projection") : LOCTEXT("Trace", "trace"))
184     Вызывает Args.Add(TEXT("Channel"), ChannelEnum->GetDisplayNameTextByValue(TraceChannel))
186     Записывает в Desc значение FText::Format(LOCTEXT("GeometryBriefDescription", "{ExtentDescription} {ProjectionTraceDesc} on {Channel}"), Args)
188   Иначе
190     Объявляет — FFormatNamedArguments Args;
191     Вызывает Args.Add(TEXT("Description"), Desc)
193     Если (bTraceComplex)
195       Записывает в Desc значение FText::Format(LOCTEXT("DescWithComplexCollision", "{Description}, complex collision"), Args)
198     Если (!bOnlyBlockingHits)
200       Записывает в Desc значение FText::Format(LOCTEXT("DescWithNonBlocking", "{Description}, accept non blocking"), Args)
204 Иначе
204   Если (TraceMode == EEnvQueryTrace::Navigation)
206     Записывает в Desc значение LOCTEXT("Navmesh", "navmesh")
207     Если (bCanProjectDown)
209       Объявляет — FNumberFormattingOptions NumberFormatOptions;
210       Записывает в NumberFormatOptions.MaximumFractionalDigits значение 0
212       Объявляет — FFormatNamedArguments Args;
213       Вызывает Args.Add(TEXT("Description"), Desc)
214       Вызывает Args.Add(TEXT("Direction"), (ProjectDown == ProjectUp) ? LOCTEXT("Height", "height") : (ProjectDown > ProjectUp) ? LOCTEXT("Down", "down") : LOCTEXT("Up", "up"))
215       Вызывает Args.Add(TEXT("ProjectionAmount"), FText::AsNumber(FMath::Max(ProjectDown, ProjectUp), &NumberFormatOptions))
217       Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithProjection", "projection ({Direction}: {ProjectionAmount}"), Args)
219       Если (ExtentX > 1.0f)
221         Записывает в NumberFormatOptions.MaximumFractionalDigits значение 2
223         Объявляет — FFormatNamedArguments RadiusArgs;
224         Вызывает RadiusArgs.Add(TEXT("Description"), Desc)
225         Вызывает RadiusArgs.Add(TEXT("Radius"), FText::AsNumber(ExtentX, &NumberFormatOptions))
227         Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithRadius", "{Description}, radius {Radius}"), RadiusArgs)
230       Объявляет — FFormatNamedArguments EndingArgs;
231       Вызывает EndingArgs.Add(TEXT("Description"), Desc)
232       Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithEnding", "{Description})"), EndingArgs)
234     Иначе
236       Объявляет — FFormatNamedArguments Args;
237       Вызывает Args.Add(TEXT("Description"), Desc)
239       Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithTrace", "{Description} trace"), Args)
240       Если (NavigationFilter)
242         Объявляет — FFormatNamedArguments NavFilterArgs;
243         Вызывает NavFilterArgs.Add(TEXT("Description"), Desc)
244         Вызывает NavFilterArgs.Add(TEXT("NavigationFilter"), FText::FromString(NavigationFilter->GetName()))
245         Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithNavigationFilter", "{Description} (filter: {NavigationFilter})"), NavFilterArgs)
249   Иначе
249     Если (TraceMode == EEnvQueryTrace::NavigationOverLedges)
251       Записывает в Desc значение LOCTEXT("NavigationOverLedges", "Navmesh trace going over navmesh ledges")
254 Возвращает Desc
```

<a id="sym-1159884"></a>

## FEnvTraceData::SetGeometryOnly

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 257 · function

```
void FEnvTraceData::SetGeometryOnly()
```

AST · строки 257–263

```
259 Записывает в TraceMode значение EEnvQueryTrace::GeometryByChannel
260 Записывает в bCanTraceOnGeometry значение true
261 Записывает в bCanTraceOnNavMesh значение false
262 Записывает в bCanDisableTrace значение false
```

<a id="sym-1159885"></a>

## FEnvTraceData::SetNavmeshOnly

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 265 · function

```
void FEnvTraceData::SetNavmeshOnly()
```

AST · строки 265–271

```
267 Записывает в TraceMode значение EEnvQueryTrace::Navigation
268 Записывает в bCanTraceOnGeometry значение false
269 Записывает в bCanTraceOnNavMesh значение true
270 Записывает в bCanDisableTrace значение false
```

<a id="sym-1159886"></a>

## FEnvTraceData::OnPostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 273 · function

```
void FEnvTraceData::OnPostLoad()
```

AST · строки 273–283

```
275 Если (VersionNum == 0)
278   Записывает в SerializedChannel значение UEngineTypes::ConvertToCollisionChannel(TraceChannel.GetValue())
281 Записывает в TraceChannel значение UEngineTypes::ConvertToTraceType(SerializedChannel)
282 Записывает в VersionNum значение 1
```

<a id="sym-1159887"></a>

## FEQSHelpers::FindNavigationDataForQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 291 · function

```
const ANavigationData * FEQSHelpers::FindNavigationDataForQuery(FEnvQueryInstance & QueryInstance,TSubclassOf<UEnvQueryContext> NavDataOverrideContext)
```

AST · строки 291–341

```
293 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(QueryInstance.World);
294 Если (NavSys == nullptr)
296   Возвращает nullptr
299 Если (NavDataOverrideContext)
301   Объявляет — TArray<AActor*> NavDataCandidateActors;
302   Если (QueryInstance.PrepareContext(NavDataOverrideContext, NavDataCandidateActors))
304     Перебор — for (const AActor* NavDataCandidateActor : NavDataCandidateActors)
306       Если (const ANavigationData* NavDataCandidate = Cast<ANavigationData>(NavDataCandidateActor))
309         Возвращает NavDataCandidate
311       Если (NavSys)
314         Если (const INavAgentInterface* NavAgent = Cast<INavAgentInterface>(QueryInstance.Owner.Get()))
316           Объявляет — const FNavAgentProperties& NavAgentProps = NavAgent->GetNavAgentPropertiesRef();
317           Если (NavAgentProps.IsValid() || NavAgentProps.PreferredNavData.IsValid())
319             Если (const ANavigationData* AgentNavData = NavSys->GetNavDataForProps(NavAgent->GetNavAgentPropertiesRef()))
321               Возвращает AgentNavData
331 Если (const INavAgentInterface* NavAgent = QueryInstance.Owner.IsValid() ? Cast<INavAgentInterface>(QueryInstance.Owner.Get()) : nullptr)
333   Объявляет — const FNavAgentProperties& NavAgentProps = NavAgent->GetNavAgentPropertiesRef();
334   Если (NavAgentProps.IsValid() || NavAgentProps.PreferredNavData.IsValid())
336     Возвращает NavSys->GetNavDataForProps(NavAgentProps, NavAgent->GetNavAgentLocation())
340 Возвращает NavSys->GetDefaultNavDataInstance()
```

<a id="sym-1159888"></a>

## FEnvQueryInstance::FEnvQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 347 · function

```
FEnvQueryInstance::FEnvQueryInstance()
```

AST · строки 347–369

```
348 Инициализирует — : World(nullptr) , CurrentTest(INDEX_NONE) , CurrentTestStartingItem(INDEX_NONE) , NumValidItems(0) , ValueSize(0) #if USE_EQS_DEBUGGER , NumProcessedItems(0) , bStoreDebugInfo(bDebuggingInfoEnabled) #endif // USE_EQS_DEBUGGER , bFoundSingleResult(false) , bPassOnSingleResult(false) , bHasLoggedTimeLimitWarning(false) , bIsCurrentlyRunningAsync(false) , StartTime(0) , TotalExecutionTime(0) , CurrentStepTimeLimit(0) , Mode(EEnvQueryRunMode::SingleResult) , ItemTypeVectorCDO(nullptr) , ItemTypeActorCDO(nullptr)
368 Вызывает IncStats()
```

<a id="sym-1159889"></a>

## FEnvQueryInstance::FEnvQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 371 · function

```
FEnvQueryInstance::FEnvQueryInstance(const FEnvQueryInstance & Other)
```

AST · строки 371–375

```
373 Записывает в *this значение Other
374 Вызывает IncStats()
```

<a id="sym-1159890"></a>

## FEnvQueryInstance::~FEnvQueryInstance

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 377 · function

```
FEnvQueryInstance::~FEnvQueryInstance()
```

Передаёт управление DecStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает DecStats()
```

<a id="sym-1159891"></a>

## FAIDynamicParam::ConfigureBBKey

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 385 · function

```
void FAIDynamicParam::ConfigureBBKey(UObject & QueryOwner)
```

AST · строки 385–403

```
387 Вызывает BBKey.AllowNoneAsValue(true)
389 Выбор ветви — switch (ParamType)
391   Ветка EAIParamType::Float
392   Ветка EAIParamType::Int
393     Вызывает BBKey.AddFloatFilter(&QueryOwner, ParamName)
394     Вызывает BBKey.AddIntFilter(&QueryOwner, ParamName)
395     Выходит из ближайшего цикла или switch — break;
396   Ветка EAIParamType::Bool
397     Вызывает BBKey.AddBoolFilter(&QueryOwner, ParamName)
398     Выходит из ближайшего цикла или switch — break;
399   Ветка default
400     Вызывает checkNoEntry()
401     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1159892"></a>

## FAIDynamicParam::GenerateConfigurableParamsFromNamedValues

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 405 · function

```
void FAIDynamicParam::GenerateConfigurableParamsFromNamedValues(UObject & QueryOwner,TArray<FAIDynamicParam> & OutQueryConfig,TArray<FEnvNamedValue> & InQueryParams)
```

AST · строки 405–415

```
407 Перебор — for (const FEnvNamedValue& Param : InQueryParams)
409   Объявляет — FAIDynamicParam& NewParam = OutQueryConfig[OutQueryConfig.Add(FAIDynamicParam())];
410   Записывает в NewParam.ParamName значение Param.ParamName
411   Записывает в NewParam.ParamType значение Param.ParamType
412   Записывает в NewParam.Value значение Param.Value
413   Вызывает NewParam.ConfigureBBKey(QueryOwner)
```

<a id="sym-1159893"></a>

## FEQSParametrizedQueryExecutionRequest::FEQSParametrizedQueryExecutionRequest

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 420 · function

```
FEQSParametrizedQueryExecutionRequest::FEQSParametrizedQueryExecutionRequest()
```

AST · строки 420–427

```
421 Инициализирует — : QueryTemplate(nullptr) , RunMode(EEnvQueryRunMode::SingleResult) , bUseBBKeyForQueryTemplate(false) , bInitialized(false)
425 Пустое тело функции.
```

<a id="sym-1159894"></a>

## FEQSParametrizedQueryExecutionRequest::InitForOwnerAndBlackboard

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 429 · function

```
void FEQSParametrizedQueryExecutionRequest::InitForOwnerAndBlackboard(UObject & Owner,UBlackboardData * BBAsset)
```

AST · строки 429–455

```
431 Если (bInitialized == true)
433   Завершает вызов без значения
436 Записывает в bInitialized значение true
438 Вызывает EQSQueryBlackboardKey.AddObjectFilter(&Owner, NAME_None, UEnvQuery::StaticClass())
440 Если ((bUseBBKeyForQueryTemplate || QueryConfig.Num() > 0) && BBAsset)
442   Перебор — for (FAIDynamicParam& RuntimeParam : QueryConfig)
444     Если (RuntimeParam.BBKey.NeedsResolving())
446       Вызывает RuntimeParam.BBKey.ResolveSelectedKey(*BBAsset)
450   Если (bUseBBKeyForQueryTemplate)
452     Вызывает EQSQueryBlackboardKey.ResolveSelectedKey(*BBAsset)
```

<a id="sym-1159895"></a>

## FEQSParametrizedQueryExecutionRequest::Execute

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 457 · function

```
int32 FEQSParametrizedQueryExecutionRequest::Execute(UObject & QueryOwner,const UBlackboardComponent * BlackboardComponent,FQueryFinishedSignature & QueryFinishedDelegate)
```

AST · строки 457–487

```
459 Если (bUseBBKeyForQueryTemplate)
461   Вызывает check(BlackboardComponent)
464   Объявляет — UObject* QueryTemplateObject = BlackboardComponent->GetValue<UBlackboardKeyType_Object>(EQSQueryBlackboardKey.GetSelectedKeyID());
465   Записывает в QueryTemplate значение Cast<UEnvQuery>(QueryTemplateObject)
467   Вызывает UE_CVLOG(QueryTemplate == nullptr, &QueryOwner, LogBehaviorTree, Warning, TEXT("Trying to run EQS query configured to use BB key, but indicated key (%s) doesn't contain EQS template pointer") , *EQSQueryBlackboardKey.SelectedKeyName.ToString())
471 Если (QueryTemplate != nullptr)
473   Объявляет — FEnvQueryRequest QueryRequest(QueryTemplate, &QueryOwner);
474   Если (QueryConfig.Num() > 0)
477     Перебор — for (FAIDynamicParam& RuntimeParam : QueryConfig)
479       Вызывает QueryRequest.SetDynamicParam(RuntimeParam, BlackboardComponent)
483   Возвращает QueryRequest.Execute(RunMode, QueryFinishedDelegate)
486 Возвращает INDEX_NONE
```

<a id="sym-1159896"></a>

## FEQSParametrizedQueryExecutionRequest::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 490 · function

```
void FEQSParametrizedQueryExecutionRequest::PostEditChangeProperty(UObject & Owner,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 490–517

```
492 Вызывает check(PropertyChangedEvent.MemberProperty)
493 Вызывает check(PropertyChangedEvent.Property)
495 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FEQSParametrizedQueryExecutionRequest, QueryTemplate))
497   Если (QueryTemplate)
499     Вызывает QueryTemplate->CollectQueryParams(Owner, QueryConfig)
501   Иначе
503     Вызывает QueryConfig.Reset()
506 Иначе
506   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAIDynamicParam, bAllowBBKey))
508     Объявляет — const int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FEQSParametrizedQueryExecutionRequest, QueryConfig).ToString());
509     Если (QueryConfig.IsValidIndex(ChangedIndex))
511       Если (!QueryConfig[ChangedIndex].bAllowBBKey)
513         Вызывает QueryConfig[ChangedIndex].BBKey.InvalidateResolvedKey()
```

<a id="sym-1159897"></a>

## operator <<

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 520 · function

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FStep & Data)
```

Границы Ctags · строки 520–525

```
522 Операция — Ar << Data.ExecutionTime
523 Операция — Ar << Data.NumProcessedItems
524 Возвращает Ar
```

<a id="sym-1159898"></a>

## operator <<

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 527 · function

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FOptionStat & Data)
```

Границы Ctags · строки 527–532

```
529 Операция — Ar << Data.StepData
530 Операция — Ar << Data.NumRuns
531 Возвращает Ar
```

<a id="sym-1159899"></a>

## operator <<

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 534 · function

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FOptionData & Data)
```

Границы Ctags · строки 534–541

```
536 Операция — Ar << Data.NumGenerators
537 Операция — Ar << Data.GeneratorNames
538 Операция — Ar << Data.OptionIdx
539 Операция — Ar << Data.TestIndices
540 Возвращает Ar
```

<a id="sym-1159900"></a>

## operator <<

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 543 · function

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData & Data)
```

Границы Ctags · строки 543–551

```
545 Объявляет — int32 VersionNum = 1;
546 Операция — Ar << VersionNum
548 Операция — Ar << Data.OptionStats
549 Операция — Ar << Data.OptionData
550 Возвращает Ar
```

<a id="sym-1159901"></a>

## FEQSHelpers::FindNavMeshForQuery

Source/Runtime/AIModule/Private/EnvironmentQuery/EnvQueryTypes.cpp, строка 560 · function

```
const ARecastNavMesh * FEQSHelpers::FindNavMeshForQuery(FEnvQueryInstance & QueryInstance)
```

AST · строки 560–563

```
562 Возвращает Cast<const ARecastNavMesh>(FEQSHelpers::FindNavigationDataForQuery(QueryInstance))
```

<a id="sym-1159902"></a>

## UEnvQueryGenerator_ActorsOfClass::UEnvQueryGenerator_ActorsOfClass

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.cpp, строка 14 · function

```
UEnvQueryGenerator_ActorsOfClass::UEnvQueryGenerator_ActorsOfClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–23

```
14 Инициализирует — : Super(ObjectInitializer)
17 Записывает в ItemType значение UEnvQueryItemType_Actor::StaticClass()
19 Записывает в SearchedActorClass значение AActor::StaticClass()
20 Записывает в GenerateOnlyActorsInRadius.DefaultValue значение true
21 Записывает в SearchRadius.DefaultValue значение 500.0f
22 Записывает в SearchCenter значение UEnvQueryContext_Querier::StaticClass()
```

<a id="sym-1159903"></a>

## UEnvQueryGenerator_ActorsOfClass::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.cpp, строка 25 · function

```
void UEnvQueryGenerator_ActorsOfClass::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 25–79

```
27 Если (SearchedActorClass == nullptr)
29   Завершает вызов без значения
32 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
33 Если (QueryOwner == nullptr)
35   Завершает вызов без значения
38 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(QueryOwner, EGetWorldErrorMode::LogAndReturnNull);
39 Если (World == nullptr)
41   Завершает вызов без значения
44 Вызывает GenerateOnlyActorsInRadius.BindData(QueryOwner, QueryInstance.QueryID)
45 Объявляет — bool bUseRadius = GenerateOnlyActorsInRadius.GetValue();
47 Объявляет — TArray<AActor*> MatchingActors;
48 Если (bUseRadius)
50   Объявляет — TArray<FVector> ContextLocations;
51   Вызывает QueryInstance.PrepareContext(SearchCenter, ContextLocations)
53   Вызывает SearchRadius.BindData(QueryOwner, QueryInstance.QueryID)
54   Объявляет — const float RadiusValue = SearchRadius.GetValue();
55   Объявляет — const float RadiusSq = FMath::Square(RadiusValue);
57   Цикл — for (TActorIterator<AActor> ItActor = TActorIterator<AActor>(World, SearchedActorClass); ItActor; ++ItActor)
59     Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ++ContextIndex)
61       Если (FVector::DistSquared(ContextLocations[ContextIndex], ItActor->GetActorLocation()) < RadiusSq)
63         Вызывает MatchingActors.Add(*ItActor)
64         Выходит из ближайшего цикла или switch — break;
69 Иначе
71   Цикл — for (TActorIterator<AActor> ItActor = TActorIterator<AActor>(World, SearchedActorClass); ItActor; ++ItActor)
73     Вызывает MatchingActors.Add(*ItActor)
77 Вызывает ProcessItems(QueryInstance, MatchingActors)
78 Вызывает QueryInstance.AddItemData<UEnvQueryItemType_Actor>(MatchingActors)
```

<a id="sym-1159904"></a>

## UEnvQueryGenerator_ActorsOfClass::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.cpp, строка 81 · function

```
FText UEnvQueryGenerator_ActorsOfClass::GetDescriptionTitle() const
```

AST · строки 81–94

```
83 Объявляет — FFormatNamedArguments Args;
84 Вызывает Args.Add(TEXT("DescriptionTitle"), Super::GetDescriptionTitle())
85 Вызывает Args.Add(TEXT("ActorsClass"), FText::FromString(GetNameSafe(SearchedActorClass)))
87 Если (!GenerateOnlyActorsInRadius.IsDynamic() && !GenerateOnlyActorsInRadius.GetValue())
89   Возвращает FText::Format(LOCTEXT("DescriptionGenerateActors", "{DescriptionTitle}: generate set of actors of {ActorsClass}"), Args)
92 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(SearchCenter))
93 Возвращает FText::Format(LOCTEXT("DescriptionGenerateActorsAroundContext", "{DescriptionTitle}: generate set of actors of {ActorsClass} around {DescribeContext}"), Args)
```

<a id="sym-1159905"></a>

## UEnvQueryGenerator_ActorsOfClass::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.cpp, строка 96 · function

```
FText UEnvQueryGenerator_ActorsOfClass::GetDescriptionDetails() const
```

AST · строки 96–104

```
98 Объявляет — FFormatNamedArguments Args;
99 Вызывает Args.Add(TEXT("Radius"), FText::FromString(SearchRadius.ToString()))
101 Объявляет — FText Desc = FText::Format(LOCTEXT("ActorsOfClassDescription", "radius: {Radius}"), Args);
103 Возвращает Desc
```

<a id="sym-1159906"></a>

## UE::AI::EQS::Private::DoesImplementBPFunction

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 16 · function

```
bool UE::AI::EQS::Private::DoesImplementBPFunction(const FName FuncName,const UObject & Ob,const UClass * StopAtClass)
```

AST с фрагментами · строки 16–21

```
18 Объявляет — const UFunction* Function = Ob.GetClass()->FindFunctionByName(FuncName);
19 Вызывает checkSlow(Function)
20 Возвращает (Function->GetOuter() != StopAtClass)
```

<a id="sym-1159907"></a>

## UEnvQueryGenerator_BlueprintBase::UEnvQueryGenerator_BlueprintBase

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 24 · function

```
UEnvQueryGenerator_BlueprintBase::UEnvQueryGenerator_BlueprintBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–48

```
25 Инициализирует — : Super(ObjectInitializer)
27 Объявляет — using namespace UE::AI::EQS::Private;
28 Записывает в Context значение UEnvQueryContext_Querier::StaticClass()
29 Записывает в ItemType значение UEnvQueryItemType_Actor::StaticClass()
30 Записывает в GeneratedItemType значение UEnvQueryItemType_Actor::StaticClass()
32 Объявляет — const UClass* StopAtClass = UEnvQueryGenerator_BlueprintBase::StaticClass();
33 Объявляет — const bool bImplementsGenerateFromVectors = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryGenerator_BlueprintBase, DoItemGeneration), *this, StopAtClass);
34 Объявляет — const bool bImplementsGenerateFromActors = DoesImplementBPFunction(GET_FUNCTION_NAME_CHECKED(UEnvQueryGenerator_BlueprintBase, DoItemGenerationFromActors), *this, StopAtClass);
35 Если (bImplementsGenerateFromVectors)
37   Записывает в CallMode значение ECallMode::FromVectors
39 Иначе
39   Если (bImplementsGenerateFromActors)
41     Записывает в CallMode значение ECallMode::FromActors
44 Если (CallMode == ECallMode::Invalid && GetClass() != StopAtClass)
46   Вызывает UE_LOGF(LogEQS, Error, "Blueprint Generator class %ls doesn't override DoItemGeneration or DoItemGenerationFromActors and can't generate anything.", *GetNameSafe(GetClass()))
```

<a id="sym-1159908"></a>

## UEnvQueryGenerator_BlueprintBase::PostInitProperties

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 50 · function

```
void UEnvQueryGenerator_BlueprintBase::PostInitProperties()
```

AST · строки 50–54

```
52 Вызывает Super::PostInitProperties()
53 Записывает в ItemType значение GeneratedItemType
```

<a id="sym-1159909"></a>

## UEnvQueryGenerator_BlueprintBase::GetWorld

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 56 · function

```
UWorld * UEnvQueryGenerator_BlueprintBase::GetWorld() const
```

Выбирает возвращаемое выражение по условию CachedQueryInstance. При истинном условии вычисляется CachedQueryInstance->World, при ложном — NULL.

AST · строки 56–59

```
58 Возвращает CachedQueryInstance ? CachedQueryInstance->World : NULL
```

<a id="sym-1159910"></a>

## UEnvQueryGenerator_BlueprintBase::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 61 · function

```
void UEnvQueryGenerator_BlueprintBase::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 61–82

```
63 Записывает в CachedQueryInstance значение &QueryInstance
64 Если (CallMode == ECallMode::FromVectors)
66   Объявляет — TArray<FVector> ContextLocations;
67   Вызывает QueryInstance.PrepareContext(Context, ContextLocations)
68   Вызывает const_cast<UEnvQueryGenerator_BlueprintBase*>(this)->DoItemGeneration(ContextLocations)
71 Иначе
71   Если (CallMode == ECallMode::FromActors)
73     Объявляет — TArray<AActor*> ContextActors;
74     Вызывает QueryInstance.PrepareContext(Context, ContextActors)
74     Операция — ;
75     Вызывает const_cast<UEnvQueryGenerator_BlueprintBase*>(this)->DoItemGenerationFromActors(ContextActors)
77   Иначе
79     Вызывает UE_LOGF(LogEQS, Warning, "Blueprint generator %ls with class %ls doesn't override DoItemGeneration or DoItemGenerationFromActors and can't generate anything.", *GetName(), *GetNameSafe(GetClass()))
81 Записывает в CachedQueryInstance значение NULL
```

<a id="sym-1159911"></a>

## UEnvQueryGenerator_BlueprintBase::AddGeneratedVector

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 84 · function

```
void UEnvQueryGenerator_BlueprintBase::AddGeneratedVector(FVector Vector) const
```

AST · строки 84–96

```
86 Вызывает check(CachedQueryInstance)
87 Если (ensure(ItemType->IsChildOf<UEnvQueryItemType_ActorBase>() == false))
89   Вызывает CachedQueryInstance->AddItemData<UEnvQueryItemType_Point>(Vector)
91 Иначе
93   Вызывает UE_LOGF(LogEQS, Error, "Trying to generate a Vector item while generator %ls is configured to produce Actor items" , *GetName())
```

<a id="sym-1159912"></a>

## UEnvQueryGenerator_BlueprintBase::AddGeneratedActor

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 98 · function

```
void UEnvQueryGenerator_BlueprintBase::AddGeneratedActor(AActor * Actor) const
```

AST · строки 98–114

```
100 Вызывает check(CachedQueryInstance)
101 Если (ensure(ItemType->IsChildOf<UEnvQueryItemType_ActorBase>()))
103   Вызывает CachedQueryInstance->AddItemData<UEnvQueryItemType_Actor>(Actor)
105 Иначе
107   Вызывает UE_LOGF(LogEQS, Error, "Trying to generate an Actor item while generator %ls is configured to produce Vector items. Will use Actor\'s location, but please update your BP code." , *GetName())
109   Если (Actor)
111     Вызывает CachedQueryInstance->AddItemData<UEnvQueryItemType_Point>(Actor->GetActorLocation())
```

<a id="sym-1159913"></a>

## UEnvQueryGenerator_BlueprintBase::GetQuerier

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 116 · function

```
UObject * UEnvQueryGenerator_BlueprintBase::GetQuerier() const
```

AST · строки 116–120

```
118 Вызывает check(CachedQueryInstance)
119 Возвращает CachedQueryInstance->Owner.Get()
```

<a id="sym-1159914"></a>

## UEnvQueryGenerator_BlueprintBase::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 122 · function

```
FText UEnvQueryGenerator_BlueprintBase::GetDescriptionTitle() const
```

AST · строки 122–130

```
124 Объявляет — FFormatNamedArguments Args;
125 Вызывает Args.Add(TEXT("DescriptionTitle"), Super::GetDescriptionTitle())
126 Вызывает Args.Add(TEXT("DescribeGeneratorAction"), GeneratorsActionDescription)
127 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(Context))
129 Возвращает FText::Format(LOCTEXT("DescriptionBlueprintImplementedGenerator", "{DescriptionTitle}: {DescribeGeneratorAction} around {DescribeContext}"), Args)
```

<a id="sym-1159915"></a>

## UEnvQueryGenerator_BlueprintBase::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.cpp, строка 132 · function

```
FText UEnvQueryGenerator_BlueprintBase::GetDescriptionDetails() const
```

AST · строки 132–135

```
134 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-1159916"></a>

## UEnvQueryGenerator_Composite::UEnvQueryGenerator_Composite

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.cpp, строка 10 · function

```
UEnvQueryGenerator_Composite::UEnvQueryGenerator_Composite(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ItemType значение UEnvQueryItemType_Point::StaticClass()
13 Записывает в bHasMatchingItemType значение true
```

<a id="sym-1159917"></a>

## UEnvQueryGenerator_Composite::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.cpp, строка 16 · function

```
void UEnvQueryGenerator_Composite::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 16–30

```
18 Если (bHasMatchingItemType)
20   Цикл — for (int32 Idx = 0; Idx < Generators.Num(); Idx++)
22     Если (Generators[Idx])
24       Объявляет — FScopeCycleCounterUObject GeneratorScope(Generators[Idx]);
25       Вызывает Generators[Idx]->GenerateItems(QueryInstance)
26       Вызывает ensureMsgf(!Generators[Idx]->IsCurrentlyRunningAsync(), TEXT("Composite Generators do not yet support asynchronous processing."))
```

<a id="sym-1159918"></a>

## UEnvQueryGenerator_Composite::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.cpp, строка 32 · function

```
FText UEnvQueryGenerator_Composite::GetDescriptionTitle() const
```

AST · строки 32–44

```
34 Объявляет — FText Desc = Super::GetDescriptionTitle();
35 Цикл — for (int32 Idx = 0; Idx < Generators.Num(); Idx++)
37   Если (Generators[Idx])
39     Записывает в Desc значение FText::Format(LOCTEXT("DescTitleExtention", "{0}\n  {1}"), Desc, Generators[Idx]->GetDescriptionTitle())
43 Возвращает Desc
```

<a id="sym-1159919"></a>

## UEnvQueryGenerator_Composite::IsValidGenerator

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.cpp, строка 46 · function

```
bool UEnvQueryGenerator_Composite::IsValidGenerator() const
```

AST · строки 46–64

```
48 Если (!Super::IsValidGenerator() || Generators.Num() == 0)
50   Возвращает false
53 Объявляет — bool bValid = true;
54 Перебор — for (const UEnvQueryGenerator* Generator : Generators)
56   Если (Generator == nullptr || !Generator->IsValidGenerator())
58     Записывает в bValid значение false
59     Выходит из ближайшего цикла или switch — break;
63 Возвращает bValid
```

<a id="sym-1159920"></a>

## UEnvQueryGenerator_Composite::VerifyItemTypes

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.cpp, строка 66 · function

```
void UEnvQueryGenerator_Composite::VerifyItemTypes()
```

AST с фрагментами · строки 66–113

```
68 Объявляет — TSubclassOf<UEnvQueryItemType> CommonItemType = nullptr;
69 Записывает в bHasMatchingItemType значение true
71 Если (bAllowDifferentItemTypes)
77   Записывает в CommonItemType значение ForcedItemType
78   Записывает в bHasMatchingItemType значение (ForcedItemType != nullptr)
80 Иначе
82   Цикл — for (int32 Idx = 0; Idx < Generators.Num(); Idx++)
84     Если (Generators[Idx])
86       Вызывает checkf(!Generators[Idx]->CanRunAsync(), TEXT("Async Generators such as [%s] are not supported members of Composite Generators."), *Generators[Idx]->GetName())
88       Если (CommonItemType)
90         Если (CommonItemType != Generators[Idx]->ItemType)
92           Записывает в bHasMatchingItemType значение false
93           Выходит из ближайшего цикла или switch — break;
96       Иначе
98         Записывает в CommonItemType значение Generators[Idx]->ItemType
104 Если (bHasMatchingItemType)
106   Записывает в ItemType значение CommonItemType
108 Иначе
111   Записывает в ItemType значение UEnvQueryItemType_Point::StaticClass()
```

<a id="sym-1159921"></a>

## UEnvQueryGenerator_Cone::UEnvQueryGenerator_Cone

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.cpp, строка 11 · function

```
UEnvQueryGenerator_Cone::UEnvQueryGenerator_Cone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–20

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в CenterActor значение UEnvQueryContext_Querier::StaticClass()
15 Записывает в AlignedPointsDistance.DefaultValue значение 100.f
16 Записывает в ConeDegrees.DefaultValue значение 90.f
17 Записывает в AngleStep.DefaultValue значение 10.f
18 Записывает в Range.DefaultValue значение 1000.f
19 Записывает в bIncludeContextLocation значение false
```

<a id="sym-1159922"></a>

## UEnvQueryGenerator_Cone::BindDataToDataProviders

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.cpp, строка 22 · function

```
void UEnvQueryGenerator_Cone::BindDataToDataProviders(FEnvQueryInstance & QueryInstance) const
```

AST · строки 22–30

```
25 Объявляет — UObject* BindOwner = QueryInstance.Owner.Get();
26 Вызывает AlignedPointsDistance.BindData(BindOwner, QueryInstance.QueryID)
27 Вызывает ConeDegrees.BindData(BindOwner, QueryInstance.QueryID)
28 Вызывает AngleStep.BindData(BindOwner, QueryInstance.QueryID)
29 Вызывает Range.BindData(BindOwner, QueryInstance.QueryID)
```

<a id="sym-1159923"></a>

## UEnvQueryGenerator_Cone::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.cpp, строка 32 · function

```
void UEnvQueryGenerator_Cone::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 32–85

```
34 Объявляет — TArray<AActor*> CenterActors;
35 Вызывает QueryInstance.PrepareContext(CenterActor, CenterActors)
37 Если (CenterActors.Num() <= 0)
39   Завершает вызов без значения
42 Вызывает BindDataToDataProviders(QueryInstance)
44 Объявляет — const float ConeDegreesValue = FMath::Clamp(FMath::Abs(ConeDegrees.GetValue()), 0.f, 359.f);
45 Если (ConeDegreesValue == 0)
47   Завершает вызов без значения
51 Объявляет — const float AlignedPointDistanceValue = AlignedPointsDistance.GetValue();
52 Объявляет — const float AngleStepValue = FMath::Clamp(AngleStep.GetValue(), 1.f, 359.f);
53 Объявляет — const float GenerationRange = FMath::Clamp(Range.GetValue(), 0.f, MAX_flt);
54 Объявляет — const int32 MaxPointsPerAngleValue = FMath::FloorToInt(GenerationRange / AlignedPointDistanceValue);
56 Объявляет — TArray<FNavLocation> GeneratedItems;
57 Вызывает GeneratedItems.Reserve(CenterActors.Num() * FMath::CeilToInt(ConeDegreesValue / AngleStepValue) * MaxPointsPerAngleValue + 1)
60 Цикл — for (int32 CenterIndex = 0; CenterIndex < CenterActors.Num(); CenterIndex++)
62   Объявляет — const FVector ForwardVector = CenterActors[CenterIndex]->GetActorForwardVector();
63   Объявляет — const FVector ActorLocation = CenterActors[CenterIndex]->GetActorLocation();
65   Цикл — for (float Angle = -(ConeDegreesValue * 0.5f); Angle < (ConeDegreesValue * 0.5f); Angle += AngleStepValue)
67     Объявляет — const FVector AxisDirection = ForwardVector.RotateAngleAxis(Angle, FVector::UpVector);
70     Цикл — for (int32 PointIndex = 1; PointIndex <= MaxPointsPerAngleValue; PointIndex++)
72       Объявляет — const FVector GeneratedLocation = ActorLocation + (AxisDirection * PointIndex * AlignedPointDistanceValue);
73       Вызывает GeneratedItems.Add(FNavLocation(GeneratedLocation))
77   Если (bIncludeContextLocation)
79     Вызывает GeneratedItems.Add(FNavLocation(ActorLocation))
83 Вызывает ProjectAndFilterNavPoints(GeneratedItems, QueryInstance)
84 Вызывает StoreNavPoints(GeneratedItems, QueryInstance)
```

<a id="sym-1159924"></a>

## UEnvQueryGenerator_Cone::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.cpp, строка 87 · function

```
FText UEnvQueryGenerator_Cone::GetDescriptionTitle() const
```

AST · строки 87–91

```
89 Возвращает FText::Format(LOCTEXT("ConeDescriptionGenerateAroundContext", "{0}: generate in front of {1}"), Super::GetDescriptionTitle(), UEnvQueryTypes::DescribeContext(CenterActor))
```

<a id="sym-1159925"></a>

## UEnvQueryGenerator_Cone::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.cpp, строка 93 · function

```
FText UEnvQueryGenerator_Cone::GetDescriptionDetails() const
```

AST · строки 93–108

```
95 Объявляет — FText Desc = FText::Format(LOCTEXT("ConeDescription", "degrees: {0}, angle step: {1}"), FText::FromString(ConeDegrees.ToString()), FText::FromString(AngleStep.ToString()));
98 Объявляет — FText ProjDesc = ProjectionData.ToText(FEnvTraceData::Brief);
99 Если (!ProjDesc.IsEmpty())
101   Объявляет — FFormatNamedArguments ProjArgs;
102   Вызывает ProjArgs.Add(TEXT("Description"), Desc)
103   Вызывает ProjArgs.Add(TEXT("ProjectionDescription"), ProjDesc)
104   Записывает в Desc значение FText::Format(LOCTEXT("ConeDescriptionWithProjection", "{Description}, {ProjectionDescription}"), ProjArgs)
107 Возвращает Desc
```

<a id="sym-1159926"></a>

## UEnvQueryGenerator_CurrentLocation::UEnvQueryGenerator_CurrentLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.cpp, строка 13 · function

```
UEnvQueryGenerator_CurrentLocation::UEnvQueryGenerator_CurrentLocation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в QueryContext значение UEnvQueryContext_Querier::StaticClass()
17 Записывает в ItemType значение UEnvQueryItemType_Point::StaticClass()
18 Записывает в ProjectionData.TraceMode значение EEnvQueryTrace::None
```

<a id="sym-1159927"></a>

## UEnvQueryGenerator_CurrentLocation::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.cpp, строка 21 · function

```
void UEnvQueryGenerator_CurrentLocation::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 21–35

```
23 Объявляет — TArray<FVector> ContextLocations;
24 Вызывает QueryInstance.PrepareContext(QueryContext, ContextLocations)
26 Объявляет — TArray<FNavLocation> NavLocations;
27 Вызывает NavLocations.Reserve(ContextLocations.Num())
28 Перебор — for (const FVector& Location : ContextLocations)
30   Вызывает NavLocations.Emplace(Location)
33 Вызывает ProjectAndFilterNavPoints(NavLocations, QueryInstance)
34 Вызывает StoreNavPoints(NavLocations, QueryInstance)
```

<a id="sym-1159928"></a>

## UEnvQueryGenerator_CurrentLocation::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.cpp, строка 37 · function

```
FText UEnvQueryGenerator_CurrentLocation::GetDescriptionTitle() const
```

AST · строки 37–47

```
39 Если (ProjectionData.TraceMode != EEnvQueryTrace::None)
41   Возвращает FText::Format(LOCTEXT("CurrentLocationProjectedOn", "Current Location of {0} projected on {1}"), UEnvQueryTypes::DescribeContext(QueryContext), UEnum::GetDisplayValueAsText(ProjectionData.TraceMode))
43 Иначе
45   Возвращает FText::Format(LOCTEXT("CurrentLocationOn", "Current Location of {0}"), UEnvQueryTypes::DescribeContext(QueryContext))
```

<a id="sym-1159929"></a>

## UEnvQueryGenerator_CurrentLocation::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.cpp, строка 49 · function

```
FText UEnvQueryGenerator_CurrentLocation::GetDescriptionDetails() const
```

Возвращает результат ProjectionData.ToText с аргументами FEnvTraceData::EDescriptionMode::Brief. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ProjectionData.ToText(FEnvTraceData::EDescriptionMode::Brief)
```

<a id="sym-1159930"></a>

## UEnvQueryGenerator_Donut::UEnvQueryGenerator_Donut

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 10 · function

```
UEnvQueryGenerator_Donut::UEnvQueryGenerator_Donut(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–26

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в Center значение UEnvQueryContext_Querier::StaticClass()
13 Записывает в InnerRadius.DefaultValue значение 300.0f
14 Записывает в OuterRadius.DefaultValue значение 1000.0f
15 Записывает в PointOnRingSpacingMethod значение EEnvQueryPointSpacingMethod::ByNumberOfPoints
16 Записывает в SpaceBetweenPoints.DefaultValue значение 50.f
17 Записывает в NumberOfRings.DefaultValue значение 3
18 Записывает в PointsPerRing.DefaultValue значение 8
19 Записывает в ArcDirection.DirMode значение EEnvDirection::TwoPoints
20 Записывает в ArcDirection.LineFrom значение UEnvQueryContext_Querier::StaticClass()
21 Записывает в ArcDirection.Rotation значение UEnvQueryContext_Querier::StaticClass()
22 Записывает в ArcAngle.DefaultValue значение 360.f
23 Записывает в bUseSpiralPattern значение false
25 Записывает в ProjectionData.TraceMode значение EEnvQueryTrace::None
```

<a id="sym-1159931"></a>

## UEnvQueryGenerator_Donut::GetArcBisectorAngle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 28 · function

```
FVector::FReal UEnvQueryGenerator_Donut::GetArcBisectorAngle(FEnvQueryInstance & QueryInstance) const
```

AST · строки 28–61

```
30 Объявляет — FRotator::FReal BisectAngle = 0.;
32 Если (bDefineArc)
34   Если (ArcDirection.DirMode == EEnvDirection::TwoPoints)
36     Объявляет — TArray<FVector> Start;
37     Объявляет — TArray<FVector> End;
38     Вызывает QueryInstance.PrepareContext(ArcDirection.LineFrom, Start)
39     Вызывает QueryInstance.PrepareContext(ArcDirection.LineTo, End)
41     Если (Start.Num() > 0 && End.Num() > 0)
43       Объявляет — const FVector LineDir = (End[0] - Start[0]).GetSafeNormal();
44       Объявляет — const FRotator LineRot = LineDir.Rotation();
45       Записывает в BisectAngle значение LineRot.Yaw
48   Иначе
50     Объявляет — TArray<FRotator> Rot;
51     Вызывает QueryInstance.PrepareContext(ArcDirection.Rotation, Rot)
53     Если (Rot.Num() > 0)
55       Записывает в BisectAngle значение Rot[0].Yaw
60 Возвращает BisectAngle
```

<a id="sym-1159932"></a>

## UEnvQueryGenerator_Donut::IsAngleAllowed

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 63 · function

```
bool UEnvQueryGenerator_Donut::IsAngleAllowed(FVector::FReal TestAngleRad,FVector::FReal BisectAngleDeg,FVector::FReal AngleRangeDeg,bool bConstrainAngle) const
```

AST · строки 63–73

```
65 Если (bConstrainAngle)
67   Объявляет — const FVector::FReal TestAngleDeg = FMath::RadiansToDegrees(TestAngleRad);
68   Объявляет — const FVector::FReal AngleDelta = FRotator::NormalizeAxis(TestAngleDeg - BisectAngleDeg);
69   Возвращает (FMath::Abs(AngleDelta) - 0.01) < AngleRangeDeg
72 Возвращает true
```

<a id="sym-1159933"></a>

## UEnvQueryGenerator_Donut::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 75 · function

```
void UEnvQueryGenerator_Donut::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 75–90

```
77 Объявляет — TArray<FVector> CenterPoints;
78 Вызывает QueryInstance.PrepareContext(Center, CenterPoints)
80 Если (CenterPoints.Num() <= 0)
82   Завершает вызов без значения
85 Объявляет — TArray<FNavLocation> Points;
86 Вызывает GenerateDonutNavPoints(CenterPoints, Points, QueryInstance)
88 Вызывает ProjectAndFilterNavPoints(Points, QueryInstance)
89 Вызывает StoreNavPoints(Points, QueryInstance)
```

<a id="sym-1159934"></a>

## UEnvQueryGenerator_Donut::GenerateDonutNavPoints

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 92 · function

```
bool UEnvQueryGenerator_Donut::GenerateDonutNavPoints(const TArray<FVector> & CenterPoints,TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

AST · строки 92–233

```
94 Объявляет — UObject* BindOwner = QueryInstance.Owner.Get();
95 Вызывает InnerRadius.BindData(BindOwner, QueryInstance.QueryID)
96 Вызывает OuterRadius.BindData(BindOwner, QueryInstance.QueryID)
97 Вызывает NumberOfRings.BindData(BindOwner, QueryInstance.QueryID)
98 Вызывает PointsPerRing.BindData(BindOwner, QueryInstance.QueryID)
99 Вызывает SpaceBetweenPoints.BindData(BindOwner, QueryInstance.QueryID)
100 Вызывает ArcAngle.BindData(BindOwner, QueryInstance.QueryID)
102 Объявляет — const FVector::FReal ArcAngleValue = ArcAngle.GetValue();
103 Объявляет — const FVector::FReal InnerRadiusValue = InnerRadius.GetValue();
104 Объявляет — const FVector::FReal OuterRadiusValue = OuterRadius.GetValue();
105 Объявляет — const int32 NumRings = NumberOfRings.GetValue();
107 Если ((InnerRadiusValue < 0.) || (OuterRadiusValue <= 0.) || (InnerRadiusValue > OuterRadiusValue) || (NumRings < 1))
110   Возвращает false
113 Объявляет — const FVector::FReal ArcBisectDeg = GetArcBisectorAngle(QueryInstance);
114 Объявляет — const FVector::FReal ArcAngleDeg = FMath::Clamp(ArcAngleValue, 0., 360.);
115 Объявляет — const FVector::FReal RadiusDelta = NumRings > 1 ? (OuterRadiusValue - InnerRadiusValue) / (NumRings - 1) : 0.;
118 Если (PointOnRingSpacingMethod == EEnvQueryPointSpacingMethod::ByNumberOfPoints)
121   Объявляет — const int32 NumPoints = PointsPerRing.GetValue();
122   Если (NumPoints < 1)
124     Возвращает false
127   Объявляет — const FVector::FReal AngleDelta = 2. * UE_DOUBLE_PI / NumPoints;
128   Объявляет — FVector::FReal SectionAngle = FMath::DegreesToRadians(ArcBisectDeg);
130   Вызывает Points.Reserve(NumPoints * NumRings * CenterPoints.Num())
132   Если (!bUseSpiralPattern)
134     Цикл — for (int32 SectionIdx = 0; SectionIdx < NumPoints; SectionIdx++, SectionAngle += AngleDelta)
136       Если (IsAngleAllowed(SectionAngle, ArcBisectDeg, ArcAngleDeg, bDefineArc))
138         Объявляет — const FVector::FReal SinValue = FMath::Sin(SectionAngle);
139         Объявляет — const FVector::FReal CosValue = FMath::Cos(SectionAngle);
141         Объявляет — FVector::FReal RingRadius = InnerRadiusValue;
142         Цикл — for (int32 RingIdx = 0; RingIdx < NumRings; RingIdx++, RingRadius += RadiusDelta)
144           Объявляет — const FVector RingPos(RingRadius * CosValue, RingRadius * SinValue, 0.);
145           Цикл — for (int32 ContextIdx = 0; ContextIdx < CenterPoints.Num(); ContextIdx++)
147             Объявляет — const FNavLocation PointPos = FNavLocation(CenterPoints[ContextIdx] + RingPos);
148             Вызывает Points.Add(PointPos)
154   Иначе
158     Объявляет — const FVector::FReal RingAngleDelta = AngleDelta / NumRings;
159     Объявляет — FVector::FReal RingRadius = InnerRadiusValue;
160     Объявляет — FVector::FReal CurrentRingAngleDelta = 0.f;
163     Цикл — for (int32 RingIdx = 0; RingIdx < NumRings; RingIdx++, RingRadius += RadiusDelta, CurrentRingAngleDelta += RingAngleDelta)
165       Цикл — for (int32 SectionIdx = 0; SectionIdx < NumPoints; SectionIdx++, SectionAngle += AngleDelta)
167         Объявляет — FVector::FReal RingSectionAngle = CurrentRingAngleDelta + SectionAngle;
168         Если (IsAngleAllowed(RingSectionAngle, ArcBisectDeg, ArcAngleDeg, bDefineArc))
170           Объявляет — const FVector::FReal SinValue = FMath::Sin(RingSectionAngle);
171           Объявляет — const FVector::FReal CosValue = FMath::Cos(RingSectionAngle);
173           Объявляет — const FVector RingPos(RingRadius * CosValue, RingRadius * SinValue, 0.);
174           Цикл — for (int32 ContextIdx = 0; ContextIdx < CenterPoints.Num(); ContextIdx++)
176             Объявляет — const FNavLocation PointPos = FNavLocation(CenterPoints[ContextIdx] + RingPos);
177             Вызывает Points.Add(PointPos)
184 Иначе
187   Объявляет — const FVector::FReal SpaceBetweenPointsValue = SpaceBetweenPoints.GetValue();
188   Если (SpaceBetweenPointsValue <= 0.0)
190     Возвращает false
193   Объявляет — FVector::FReal RingRadius = InnerRadiusValue;
196   Объявляет — const FVector::FReal OuterArcLength = 2.0 * UE_DOUBLE_PI * OuterRadiusValue * ArcAngleDeg / 360.0;
197   Объявляет — const int32 ApproxMaxPoints = FMath::CeilToInt(OuterArcLength / SpaceBetweenPointsValue) + 1;
198   Вызывает Points.Reserve(ApproxMaxPoints * NumRings * CenterPoints.Num())
200   Объявляет — FVector::FReal SectionAngle = FMath::DegreesToRadians(ArcBisectDeg);
202   Цикл — for (int32 RingIdx = 0; RingIdx < NumRings; RingIdx++, RingRadius += RadiusDelta)
205     Объявляет — const FVector::FReal RingLength = 2.0 * UE_DOUBLE_PI * RingRadius;
206     Объявляет — const int32 RingPointCount = FMath::CeilToInt(RingLength / SpaceBetweenPointsValue) + 1;
209     Объявляет — const FVector::FReal RingAngleDelta = 2.0 * UE_DOUBLE_PI / RingPointCount;
211     Цикл — for (int32 PointIdx = 0; PointIdx < RingPointCount; PointIdx++, SectionAngle += RingAngleDelta)
213       Если (IsAngleAllowed(SectionAngle, ArcBisectDeg, ArcAngleDeg, bDefineArc))
215         Объявляет — const FVector::FReal SinValue = FMath::Sin(SectionAngle);
216         Объявляет — const FVector::FReal CosValue = FMath::Cos(SectionAngle);
217         Объявляет — const FVector RingPos(RingRadius * CosValue, RingRadius * SinValue, 0.);
219         Цикл — for (int32 ContextIdx = 0; ContextIdx < CenterPoints.Num(); ContextIdx++)
221           Объявляет — const FNavLocation PointPos = FNavLocation(CenterPoints[ContextIdx] + RingPos);
222           Вызывает Points.Add(PointPos)
228     Записывает в SectionAngle значение bUseSpiralPattern ? (SectionAngle + RingAngleDelta) : FMath::DegreesToRadians(ArcBisectDeg)
232 Возвращает Points.Num() > 0
```

<a id="sym-1159935"></a>

## UEnvQueryGenerator_Donut::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 235 · function

```
FText UEnvQueryGenerator_Donut::GetDescriptionTitle() const
```

AST · строки 235–242

```
237 Объявляет — FFormatNamedArguments Args;
238 Вызывает Args.Add(TEXT("DescriptionTitle"), Super::GetDescriptionTitle())
239 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(Center))
241 Возвращает FText::Format(LOCTEXT("DescriptionGenerateDonutAroundContext", "{DescriptionTitle}: generate items around {DescribeContext}"), Args)
```

<a id="sym-1159936"></a>

## UEnvQueryGenerator_Donut::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 244 · function

```
FText UEnvQueryGenerator_Donut::GetDescriptionDetails() const
```

AST · строки 244–282

```
246 Объявляет — FFormatNamedArguments Args;
247 Вызывает Args.Add(TEXT("InnerRadius"), FText::FromString(InnerRadius.ToString()))
248 Вызывает Args.Add(TEXT("OuterRadius"), FText::FromString(OuterRadius.ToString()))
249 Вызывает Args.Add(TEXT("NumRings"), FText::FromString(NumberOfRings.ToString()))
251 Объявляет — FText Desc;
252 Если (PointOnRingSpacingMethod == EEnvQueryPointSpacingMethod::ByNumberOfPoints)
254   Вызывает Args.Add(TEXT("NumPerRing"), FText::FromString(PointsPerRing.ToString()))
255   Записывает в Desc значение FText::Format(LOCTEXT("DonutDescriptionByCount", "radius: {InnerRadius} to {OuterRadius}\nrings: {NumRings}, points per ring: {NumPerRing}"), Args)
257 Иначе
259   Вызывает Args.Add(TEXT("Spacing"), FText::FromString(SpaceBetweenPoints.ToString()))
260   Записывает в Desc значение FText::Format(LOCTEXT("DonutDescriptionBySpacing", "radius: {InnerRadius} to {OuterRadius}\nrings: {NumRings}, spacing: {Spacing} (points vary per ring)"), Args)
263 Если (bDefineArc)
265   Объявляет — FFormatNamedArguments ArcArgs;
266   Вызывает ArcArgs.Add(TEXT("Description"), Desc)
267   Вызывает ArcArgs.Add(TEXT("AngleValue"), ArcAngle.DefaultValue)
268   Вызывает ArcArgs.Add(TEXT("ArcDirection"), ArcDirection.ToText())
269   Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithArc", "{Description}\nLimit to {AngleValue} angle both sides on {ArcDirection}"), ArcArgs)
272 Объявляет — FText ProjDesc = ProjectionData.ToText(FEnvTraceData::Brief);
273 Если (!ProjDesc.IsEmpty())
275   Объявляет — FFormatNamedArguments ProjArgs;
276   Вызывает ProjArgs.Add(TEXT("Description"), Desc)
277   Вызывает ProjArgs.Add(TEXT("ProjectionDescription"), ProjDesc)
278   Записывает в Desc значение FText::Format(LOCTEXT("OnCircle_DescriptionWithProjection", "{Description}, {ProjectionDescription}"), ProjArgs)
281 Возвращает Desc
```

<a id="sym-1159937"></a>

## UEnvQueryGenerator_Donut::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.cpp, строка 286 · function

```
void UEnvQueryGenerator_Donut::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 286–311

```
288 Если (PropertyChangedEvent.Property != NULL)
290   Объявляет — const FName PropName = PropertyChangedEvent.MemberProperty->GetFName();
291   Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_Donut, ArcAngle))
293     Записывает в ArcAngle.DefaultValue значение FMath::Clamp(ArcAngle.DefaultValue, 0.0f, 360.f)
294     Записывает в bDefineArc значение (ArcAngle.DefaultValue < 360.f) && (ArcAngle.DefaultValue > 0.f)
296   Иначе
296     Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_Donut, NumberOfRings))
298       Записывает в NumberOfRings.DefaultValue значение FMath::Max(1, NumberOfRings.DefaultValue)
300     Иначе
300       Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_Donut, PointsPerRing))
302         Записывает в PointsPerRing.DefaultValue значение FMath::Max(1, PointsPerRing.DefaultValue)
304       Иначе
304         Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_Donut, SpaceBetweenPoints))
306           Записывает в SpaceBetweenPoints.DefaultValue значение FMath::Max(1.0f, SpaceBetweenPoints.DefaultValue)
310 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159938"></a>

## UEnvQueryGenerator_OnCircle::UEnvQueryGenerator_OnCircle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 19 · function

```
UEnvQueryGenerator_OnCircle::UEnvQueryGenerator_OnCircle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–39

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в CircleCenter значение UEnvQueryContext_Querier::StaticClass()
23 Записывает в ItemType значение UEnvQueryItemType_Point::StaticClass()
24 Записывает в CircleRadius.DefaultValue значение 1000.0f
25 Записывает в SpaceBetween.DefaultValue значение 50.0f
26 Записывает в NumberOfPoints.DefaultValue значение 8
27 Записывает в PointOnCircleSpacingMethod значение EEnvQueryPointSpacingMethod::BySpaceBetween
28 Записывает в ArcDirection.DirMode значение EEnvDirection::TwoPoints
29 Записывает в ArcDirection.LineFrom значение UEnvQueryContext_Querier::StaticClass()
30 Записывает в ArcDirection.Rotation значение UEnvQueryContext_Querier::StaticClass()
31 Записывает в ArcAngle.DefaultValue значение 360.f
32 Записывает в bIgnoreAnyContextActorsWhenGeneratingCircle значение false
34 Записывает в TraceData.bCanProjectDown значение false
35 Записывает в TraceData.bCanDisableTrace значение true
36 Записывает в TraceData.TraceMode значение EEnvQueryTrace::Navigation
38 Записывает в ProjectionData.TraceMode значение EEnvQueryTrace::None
```

<a id="sym-1159939"></a>

## UEnvQueryGenerator_OnCircle::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 41 · function

```
void UEnvQueryGenerator_OnCircle::PostLoad()
```

AST · строки 41–51

```
43 Вызывает Super::PostLoad()
45 Если (ArcAngle.DefaultValue <= 0)
47   Записывает в ArcAngle.DefaultValue значение 360.f
50 Вызывает TraceData.OnPostLoad()
```

<a id="sym-1159940"></a>

## UEnvQueryGenerator_OnCircle::CalcDirection

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 53 · function

```
FVector UEnvQueryGenerator_OnCircle::CalcDirection(FEnvQueryInstance & QueryInstance) const
```

AST · строки 53–124

```
55 Объявляет — UObject* Querier = QueryInstance.Owner.Get();
56 Вызывает check(Querier != NULL)
60 Объявляет — FVector Direction(FVector::ForwardVector);
61 Если (bDefineArc)
65   Объявляет — AActor* QuerierActor = Cast<AActor>(Querier);
66   Если (QuerierActor != nullptr)
68     Записывает в Direction значение QuerierActor->GetActorForwardVector()
71   Если (ArcDirection.DirMode == EEnvDirection::TwoPoints)
73     Объявляет — TArray<FVector> Start;
74     Объявляет — TArray<FVector> End;
75     Вызывает QueryInstance.PrepareContext(ArcDirection.LineFrom, Start)
76     Вызывает QueryInstance.PrepareContext(ArcDirection.LineTo, End)
78     Если (Start.Num() > 0 && End.Num() > 0)
80       Записывает в Direction значение (End[0] - Start[0]).GetSafeNormal()
82     Иначе
84       Если (QuerierActor != NULL)
86         Вызывает UE_VLOG(Querier, LogEQS, Warning, TEXT("UEnvQueryGenerator_OnCircle::CalcDirection failed to calc direction in %s. Using querier facing."), *QueryInstance.QueryName)
90       Иначе
92         Вызывает UE_VLOG(Querier, LogEQS, Warning, TEXT("UEnvQueryGenerator_OnCircle::CalcDirection failed to calc direction in %s.  Querier is not an actor, so we'll just use the world 'forward' direction."), *QueryInstance.QueryName)
98   Иначе
100     Объявляет — TArray<FRotator> Rot;
101     Вызывает QueryInstance.PrepareContext(ArcDirection.Rotation, Rot)
103     Если (Rot.Num() > 0)
105       Записывает в Direction значение Rot[0].Vector()
107     Иначе
109       Если (QuerierActor != NULL)
111         Вызывает UE_VLOG(Querier, LogEQS, Warning, TEXT("UEnvQueryGenerator_OnCircle::CalcDirection failed to calc direction in %s. Using querier facing."), *QueryInstance.QueryName)
113       Иначе
115         Вызывает UE_VLOG(Querier, LogEQS, Warning, TEXT("UEnvQueryGenerator_OnCircle::CalcDirection failed to calc direction in %s.  Querier is not an actor, so we'll just use the world 'forward' direction."), *QueryInstance.QueryName)
123 Возвращает Direction
```

<a id="sym-1159941"></a>

## UEnvQueryGenerator_OnCircle::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 126 · function

```
void UEnvQueryGenerator_OnCircle::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 126–231

```
128 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
129 Если (QueryOwner == nullptr)
131   Завершает вызов без значения
134 Вызывает CircleRadius.BindData(QueryOwner, QueryInstance.QueryID)
135 Вызывает SpaceBetween.BindData(QueryOwner, QueryInstance.QueryID)
136 Вызывает ArcAngle.BindData(QueryOwner, QueryInstance.QueryID)
137 Вызывает CircleCenterZOffset.BindData(QueryOwner, QueryInstance.QueryID)
138 Вызывает NumberOfPoints.BindData(QueryOwner, QueryInstance.QueryID)
139 Вызывает ArcDirectionOffsetDegrees.BindData(QueryOwner, QueryInstance.QueryID)
141 Объявляет — const float AngleDegree = ArcAngle.GetValue();
142 Объявляет — const float RadiusValue = CircleRadius.GetValue();
143 Объявляет — const float ItemSpace = SpaceBetween.GetValue();
144 Объявляет — const int32 NumPoints = NumberOfPoints.GetValue();
145 Объявляет — const float DirectionOffsetDegrees = ArcDirectionOffsetDegrees.GetValue();
147 Если ((AngleDegree <= 0.f) || (AngleDegree > 360.f) || (RadiusValue <= 0.f) || ((PointOnCircleSpacingMethod == EEnvQueryPointSpacingMethod::BySpaceBetween) && (ItemSpace <= 0.f)) || ((PointOnCircleSpacingMethod == EEnvQueryPointSpacingMethod::ByNumberOfPoints) && (NumPoints <= 0)))
153   Завершает вызов без значения
157 Объявляет — const float CircumferenceLength = 2.f * PI * RadiusValue;
158 Объявляет — const float ArcAnglePercentage = AngleDegree / 360.f;
159 Объявляет — const float ArcLength = CircumferenceLength * ArcAnglePercentage;
161 Объявляет — int32 StepsCount;
162 Объявляет — int32 NumStepsBetween;
163 Выбор ветви — switch (PointOnCircleSpacingMethod)
165   Ветка EEnvQueryPointSpacingMethod::BySpaceBetween
167     Записывает в StepsCount значение FMath::CeilToInt(ArcLength / ItemSpace) + 1
168     Записывает в NumStepsBetween значение StepsCount - 1
169     Выходит из ближайшего цикла или switch — break;
172   Ветка EEnvQueryPointSpacingMethod::ByNumberOfPoints
174     Записывает в StepsCount значение NumPoints
175     Записывает в NumStepsBetween значение StepsCount
176     Выходит из ближайшего цикла или switch — break;
179   Ветка default
181     Вызывает ensure(false)
182     Завершает вызов без значения
186 Объявляет — const float AngleStep = AngleDegree / NumStepsBetween;
188 Объявляет — FVector StartDirection = CalcDirection(QueryInstance);
189 Записывает в StartDirection значение StartDirection.RotateAngleAxis(DirectionOffsetDegrees - AngleDegree/2, FVector::UpVector) * RadiusValue
192 Объявляет — FEnvQueryContextData ContextData;
193 Объявляет — const bool bSuccess = QueryInstance.PrepareContext(CircleCenter, ContextData);
195 Если (bSuccess && ContextData.ValueType && ContextData.ValueType->IsChildOf(UEnvQueryItemType_VectorBase::StaticClass()))
197   Объявляет — UEnvQueryItemType_VectorBase* DefTypeOb = (UEnvQueryItemType_VectorBase*)ContextData.ValueType->GetDefaultObject();
198   Объявляет — const uint16 DefTypeValueSize = DefTypeOb->GetValueSize();
200   Объявляет — TArray<AActor*> ContextActorsToIgnoreWhenGeneratingCircle;
201   Если (bIgnoreAnyContextActorsWhenGeneratingCircle)
203     Объявляет — UEnvQueryItemType_ActorBase* DefEnvQueryActorBaseItemTypeOb = Cast<UEnvQueryItemType_ActorBase>(ContextData.ValueType->GetDefaultObject());
204     Если (DefEnvQueryActorBaseItemTypeOb != nullptr)
206       Объявляет — uint8* ActorRawData = ContextData.RawData.GetData();
208       Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
210         Объявляет — AActor* Actor = DefEnvQueryActorBaseItemTypeOb->GetActor(ActorRawData);
211         Если (Actor)
213           Вызывает ContextActorsToIgnoreWhenGeneratingCircle.Add(Actor)
215         Обновляет ActorRawData операцией += с DefTypeValueSize
220   Объявляет — uint8* RawData = ContextData.RawData.GetData();
221   Объявляет — const FVector CircleCenterOffset = FVector(0.f, 0.f, CircleCenterZOffset.GetValue());
223   Цикл — for (int32 ValueIndex = 0; ValueIndex < ContextData.NumValues; ValueIndex++)
225     Объявляет — const FVector ContextItemLocation = DefTypeOb->GetItemLocation(RawData) + CircleCenterOffset;
226     Вызывает GenerateItemsForCircle(RawData, DefTypeOb, ContextItemLocation, StartDirection, ContextActorsToIgnoreWhenGeneratingCircle, StepsCount, AngleStep, QueryInstance)
228     Обновляет RawData операцией += с DefTypeValueSize
```

<a id="sym-1159942"></a>

## UEnvQueryGenerator_OnCircle::GenerateItemsForCircle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 233 · function

```
void UEnvQueryGenerator_OnCircle::GenerateItemsForCircle(uint8 * ContextRawData,UEnvQueryItemType * ContextItemType,const FVector & CenterLocation,const FVector & StartDirection,const TArray<AActor * > & IgnoredActors,int32 StepsCount,float AngleStep,FEnvQueryInstance & OutQueryInstance) const
```

AST · строки 233–292

```
238 Объявляет — TArray<FNavLocation> ItemCandidates;
239 Вызывает ItemCandidates.AddZeroed(StepsCount)
241 Цикл — for (int32 Step = 0; Step < StepsCount; ++Step)
243   Записывает в ItemCandidates[Step] значение FNavLocation(CenterLocation + StartDirection.RotateAngleAxis(AngleStep*Step, FVector::UpVector))
246 Выбор ветви — switch (TraceData.TraceMode)
248   Ветка EEnvQueryTrace::Navigation
250     Объявляет — ANavigationData* NavData = const_cast<ANavigationData*>(FEQSHelpers::FindNavigationDataForQuery(OutQueryInstance));
251     Объявляет — const UObject* Querier = OutQueryInstance.Owner.Get();
252     Если (NavData && Querier)
254       Вызывает FEQSHelpers::RunNavRaycasts(*NavData, *Querier, TraceData, CenterLocation, ItemCandidates)
256     Выходит из ближайшего цикла или switch — break;
259   Ветка EEnvQueryTrace::GeometryByChannel
260   Ветка EEnvQueryTrace::GeometryByProfile
262     Вызывает FEQSHelpers::RunPhysRaycasts(OutQueryInstance.World, TraceData, CenterLocation, ItemCandidates, IgnoredActors)
263     Выходит из ближайшего цикла или switch — break;
266   Ветка EEnvQueryTrace::NavigationOverLedges
268     Объявляет — ANavigationData* NavData = const_cast<ANavigationData*>(FEQSHelpers::FindNavigationDataForQuery(OutQueryInstance));
269     Объявляет — const UObject* Querier = OutQueryInstance.Owner.Get();
270     Если (NavData && Querier)
272       Вызывает FEQSHelpers::RunRaycastsOnNavHitOnlyWalls(*NavData, *Querier, TraceData, CenterLocation, ItemCandidates, IgnoredActors)
275     Выходит из ближайшего цикла или switch — break;
277   Ветка EEnvQueryTrace::None
280     Выходит из ближайшего цикла или switch — break;
283   Ветка default
285     Вызывает UE_VLOG(Cast<AActor>(OutQueryInstance.Owner.Get()), LogEQS, Warning, TEXT("UEnvQueryGenerator_OnCircle::CalcDirection has invalid value for TraceData.TraceMode.  Query: %s"), *OutQueryInstance.QueryName)
286     Выходит из ближайшего цикла или switch — break;
290 Вызывает ProjectAndFilterNavPoints(ItemCandidates, OutQueryInstance)
291 Вызывает AddItemDataForCircle(ContextRawData, ContextItemType, ItemCandidates, OutQueryInstance)
```

<a id="sym-1159943"></a>

## UEnvQueryGenerator_OnCircle::AddItemDataForCircle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 294 · function

```
void UEnvQueryGenerator_OnCircle::AddItemDataForCircle(uint8 * ContextRawData,UEnvQueryItemType * ContextItemType,const TArray<FNavLocation> & Locations,FEnvQueryInstance & OutQueryInstance) const
```

Передаёт управление StoreNavPoints с аргументами Locations, OutQueryInstance. Сам вызов записан как отдельная инструкция.

AST · строки 294–298

```
297 Вызывает StoreNavPoints(Locations, OutQueryInstance)
```

<a id="sym-1159944"></a>

## UEnvQueryGenerator_OnCircle::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 300 · function

```
FText UEnvQueryGenerator_OnCircle::GetDescriptionTitle() const
```

AST · строки 300–307

```
302 Объявляет — FFormatNamedArguments Args;
303 Вызывает Args.Add(TEXT("DescriptionTitle"), Super::GetDescriptionTitle())
304 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(CircleCenter))
306 Возвращает FText::Format(LOCTEXT("DescriptionGenerateCircleAroundContext", "{DescriptionTitle}: generate items on circle around {DescribeContext}"), Args)
```

<a id="sym-1159945"></a>

## UEnvQueryGenerator_OnCircle::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 309 · function

```
FText UEnvQueryGenerator_OnCircle::GetDescriptionDetails() const
```

AST · строки 309–340

```
311 Объявляет — FFormatNamedArguments Args;
312 Вызывает Args.Add(TEXT("Radius"), FText::FromString(CircleRadius.ToString()))
313 Вызывает Args.Add(TEXT("ItemSpacing"), FText::FromString(SpaceBetween.ToString()))
314 Вызывает Args.Add(TEXT("NumberOfPoints"), FText::FromString(NumberOfPoints.ToString()))
315 Вызывает Args.Add(TEXT("TraceData"), TraceData.ToText(FEnvTraceData::Detailed))
317 Объявляет — FText Desc = PointOnCircleSpacingMethod == EEnvQueryPointSpacingMethod::BySpaceBetween ? FText::Format(LOCTEXT("OnCircleDescriptionSpan", "radius: {Radius}, item span: {ItemSpacing}\n{TraceData}"), Args) : FText::Format(LOCTEXT("OnCircleDescriptionNumItems", "radius: {Radius}, number of items to generate: {NumberOfPoints}\n{TraceData}"), Args);
321 Если (bDefineArc)
323   Объявляет — FFormatNamedArguments ArcArgs;
324   Вызывает ArcArgs.Add(TEXT("Description"), Desc)
325   Вызывает ArcArgs.Add(TEXT("AngleValue"), FText::FromString(ArcAngle.ToString()))
326   Вызывает ArcArgs.Add(TEXT("ArcDirection"), ArcDirection.ToText())
327   Записывает в Desc значение FText::Format(LOCTEXT("DescriptionWithArc", "{Description}\nLimit to {AngleValue} angle both sides on {ArcDirection}"), ArcArgs)
330 Объявляет — FText ProjDesc = ProjectionData.ToText(FEnvTraceData::Brief);
331 Если (!ProjDesc.IsEmpty())
333   Объявляет — FFormatNamedArguments ProjArgs;
334   Вызывает ProjArgs.Add(TEXT("Description"), Desc)
335   Вызывает ProjArgs.Add(TEXT("ProjectionDescription"), ProjDesc)
336   Записывает в Desc значение FText::Format(LOCTEXT("OnCircle_DescriptionWithProjection", "{Description}, {ProjectionDescription}"), ProjArgs)
339 Возвращает Desc
```

<a id="sym-1159946"></a>

## UEnvQueryGenerator_OnCircle::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.cpp, строка 344 · function

```
void UEnvQueryGenerator_OnCircle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 344–368

```
346 Если (PropertyChangedEvent.Property != NULL)
348   Объявляет — const FName PropName = PropertyChangedEvent.MemberProperty->GetFName();
349   Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_OnCircle, ArcAngle))
351     Записывает в ArcAngle.DefaultValue значение FMath::Clamp(ArcAngle.DefaultValue, 0.0f, 360.f)
352     Записывает в bDefineArc значение (ArcAngle.DefaultValue < 360.f) && (ArcAngle.DefaultValue > 0.f)
354   Иначе
354     Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_OnCircle, CircleRadius))
356       Если (CircleRadius.DefaultValue <= 0.f)
358         Записывает в CircleRadius.DefaultValue значение 100.f
361     Иначе
361       Если (PropName == GET_MEMBER_NAME_CHECKED(UEnvQueryGenerator_OnCircle, SpaceBetween))
363         Записывает в SpaceBetween.DefaultValue значение FMath::Max(1.0f, SpaceBetween.DefaultValue)
367 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1159947"></a>

## UEnvQueryGenerator_PathingGrid::UEnvQueryGenerator_PathingGrid

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PathingGrid.cpp, строка 11 · function

```
UEnvQueryGenerator_PathingGrid::UEnvQueryGenerator_PathingGrid(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–18

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает ProjectionData.SetNavmeshOnly()
14 Записывает в GridSize.DefaultValue значение 1000.0f
15 Записывает в SpaceBetween.DefaultValue значение 100.0f
16 Записывает в PathToItem.DefaultValue значение true
17 Записывает в ScanRangeMultiplier.DefaultValue значение 1.5f
```

<a id="sym-1159948"></a>

## PathGridHelpers::HasPath

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PathingGrid.cpp, строка 23 · function

```
bool PathGridHelpers::HasPath(const FRecastDebugPathfindingData & NodePool,const NavNodeRef & NodeRef)
```

AST · строки 23–28

```
25 Объявляет — FRecastDebugPathfindingNode SearchKey(NodeRef);
26 Объявляет — const FRecastDebugPathfindingNode* MyNode = NodePool.Nodes.Find(SearchKey);
27 Возвращает MyNode != nullptr
```

<a id="sym-1159949"></a>

## UEnvQueryGenerator_PathingGrid::ProjectAndFilterNavPoints

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PathingGrid.cpp, строка 32 · function

```
void UEnvQueryGenerator_PathingGrid::ProjectAndFilterNavPoints(TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

AST · строки 32–118

```
34 Вызывает Super::ProjectAndFilterNavPoints(Points, QueryInstance)
35 Ветка препроцессора — #if WITH_RECAST
36   Объявляет — UObject* DataOwner = QueryInstance.Owner.Get();
37   Вызывает PathToItem.BindData(DataOwner, QueryInstance.QueryID)
38   Вызывает ScanRangeMultiplier.BindData(DataOwner, QueryInstance.QueryID)
40   Объявляет — bool bPathToItem = PathToItem.GetValue();
41   Объявляет — float RangeMultiplierValue = ScanRangeMultiplier.GetValue();
43   Объявляет — const ANavigationData* QueryNavData = FEQSHelpers::FindNavigationDataForQuery(QueryInstance);
44   Объявляет — const ARecastNavMesh* NavMeshData = Cast<const ARecastNavMesh>(QueryNavData);
45   Если (NavMeshData == nullptr || DataOwner == nullptr)
47     Завершает вызов без значения
50   Объявляет — TArray<FVector> ContextLocations;
51   Вызывает QueryInstance.PrepareContext(GenerateAround, ContextLocations)
53   Объявляет — FSharedConstNavQueryFilter NavQueryFilter = NavigationFilter ? UNavigationQueryFilter::GetQueryFilter(*NavMeshData, DataOwner, NavigationFilter) : NavMeshData->GetDefaultQueryFilter();
54   Если (!NavQueryFilter.IsValid())
56     Вызывает UE_LOGF(LogEQS, Error, "%ls (%d:%ls) can't obtain navigation filter! NavData:%ls FilterClass:%ls", *QueryInstance.QueryName, QueryInstance.OptionIndex, *OptionName, *GetNameSafe(NavMeshData), *GetNameSafe(NavigationFilter.Get()))
59     Завершает вызов без значения
62   Объявляет — FSharedNavQueryFilter NavigationFilterCopy = NavQueryFilter->GetCopy();
63   Если (NavigationFilterCopy.IsValid())
65     Объявляет — TArray<NavNodeRef> Polys;
66     Объявляет — TArray<FNavLocation> HitLocations;
67     Объявляет — const FVector ProjectionExtent(ProjectionData.ExtentX, ProjectionData.ExtentX, (ProjectionData.ProjectDown + ProjectionData.ProjectUp) / 2);
69     Цикл — for (int32 ContextIdx = 0; ContextIdx < ContextLocations.Num() && Points.Num(); ContextIdx++)
71       Объявляет — FVector::FReal CollectDistanceSq = 0.0f;
72       Цикл — for (int32 Idx = 0; Idx < Points.Num(); Idx++)
74         Объявляет — const FVector::FReal TestDistanceSq = FVector::DistSquared(Points[Idx].Location, ContextLocations[ContextIdx]);
75         Записывает в CollectDistanceSq значение FMath::Max(CollectDistanceSq, TestDistanceSq)
78       Объявляет — const FVector::FReal MaxPathDistance = FMath::Sqrt(CollectDistanceSq) * RangeMultiplierValue;
80       Вызывает Polys.Reset()
82       Объявляет — FRecastDebugPathfindingData NodePoolData;
83       Записывает в NodePoolData.Flags значение ERecastDebugPathfindingFlags::Basic
85       Вызывает NavMeshData->GetPolysWithinPathingDistance(ContextLocations[ContextIdx], MaxPathDistance, Polys, NavigationFilterCopy, nullptr, &NodePoolData)
87       Цикл — for (int32 Idx = Points.Num() - 1; Idx >= 0; Idx--)
89         Объявляет — bool bHasPath = PathGridHelpers::HasPath(NodePoolData, Points[Idx].NodeRef);
90         Если (!bHasPath && Points[Idx].NodeRef != INVALID_NAVNODEREF)
93           Вызывает HitLocations.Reset()
94           Объявляет — FVector TestPt(Points[Idx].Location.X, Points[Idx].Location.Y, ContextLocations[ContextIdx].Z);
96           Вызывает NavMeshData->ProjectPointMulti(TestPt, HitLocations, ProjectionExtent, TestPt.Z - ProjectionData.ProjectDown, TestPt.Z + ProjectionData.ProjectUp, NavigationFilterCopy, nullptr)
97           Цикл — for (int32 HitIdx = 0; HitIdx < HitLocations.Num(); HitIdx++)
99             Объявляет — const bool bHasPathTest = PathGridHelpers::HasPath(NodePoolData, HitLocations[HitIdx].NodeRef);
100             Если (bHasPathTest)
102               Записывает в Points[Idx] значение HitLocations[HitIdx]
103               Обновляет Points[Idx].Location.Z операцией += с ProjectionData.PostProjectionVerticalOffset
104               Записывает в bHasPath значение true
105               Выходит из ближайшего цикла или switch — break;
110         Если (!bHasPath)
112           Вызывает Points.RemoveAt(Idx)
```

<a id="sym-1159950"></a>

## UE::AI::EQS::Internal::RemoveDuplicatesSorted

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.cpp, строка 20 · function

```
void UE::AI::EQS::Internal::RemoveDuplicatesSorted(TArray<AActor * > & InOutActors)
```

AST · строки 20–46

```
22 Если (InOutActors.Num() <= 1)
24   Завершает вызов без значения
27 Вызывает InOutActors.Sort()
29 Объявляет — AActor* PrevValue = InOutActors[0];
30 Цикл — for (int i = 1; i < InOutActors.Num();)
32   Если (InOutActors[i] == PrevValue)
34     Объявляет — const int32 Num = InOutActors.Num();
35     Объявляет — int Skip = 1;
36     Цикл с условием — while ((i + Skip) < Num && InOutActors[i + Skip] == PrevValue)
38       Операция — ++Skip
41     Вызывает InOutActors.RemoveAt(i, Skip, EAllowShrinking::No)
42     Переходит к следующей итерации — continue;
44   Записывает в PrevValue значение InOutActors[i++]
```

<a id="sym-1159951"></a>

## UEnvQueryGenerator_PerceivedActors::UEnvQueryGenerator_PerceivedActors

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.cpp, строка 50 · function

```
UEnvQueryGenerator_PerceivedActors::UEnvQueryGenerator_PerceivedActors(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–57

```
50 Инициализирует — : Super(ObjectInitializer)
53 Записывает в ItemType значение UEnvQueryItemType_Actor::StaticClass()
55 Записывает в SearchRadius.DefaultValue значение -1.f
56 Записывает в ListenerContext значение UEnvQueryContext_Querier::StaticClass()
```

<a id="sym-1159952"></a>

## UEnvQueryGenerator_PerceivedActors::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.cpp, строка 59 · function

```
void UEnvQueryGenerator_PerceivedActors::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 59–133

```
61 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
62 Если (QueryOwner == nullptr)
64   Завершает вызов без значения
67 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(QueryOwner, EGetWorldErrorMode::LogAndReturnNull);
68 Если (World == nullptr)
70   Завершает вызов без значения
73 Объявляет — TArray<AActor*> AllPerceivedActors;
74 Объявляет — TArray<AActor*> Listeners;
75 Вызывает QueryInstance.PrepareContext(ListenerContext, Listeners)
77 Вызывает SearchRadius.BindData(QueryOwner, QueryInstance.QueryID)
78 Объявляет — const float RadiusValue = SearchRadius.GetValue();
79 Объявляет — const float RadiusSq = FMath::Square(RadiusValue);
81 Перебор — for (AActor* ListenerActor : Listeners)
83   Объявляет — IAIPerceptionListenerInterface* Listener = Cast<IAIPerceptionListenerInterface>(ListenerActor);
84   Если (Listener == nullptr && ListenerActor != nullptr)
86     Объявляет — APawn* ListenerAsPawn = Cast<APawn>(QueryOwner);
87     Если (ListenerAsPawn)
89       Записывает в Listener значение Cast<IAIPerceptionListenerInterface>(ListenerAsPawn->GetController())
93   Если (Listener == nullptr)
95     Вызывает UE_VLOG(QueryOwner, LogEQS, Error, TEXT("Tried to use EnvQueryGenerator_PerceivedActors while query context actor %s doesn\'t represent a valid perception listener") , *GetNameSafe(ListenerActor))
97     Переходит к следующей итерации — continue;
100   Объявляет — UAIPerceptionComponent* PerceptionComponent = Listener->GetPerceptionComponent();
101   Если (PerceptionComponent == nullptr)
103     Вызывает UE_VLOG(QueryOwner, LogEQS, Error, TEXT("Tried to use EnvQueryGenerator_PerceivedActors while query context actor\'s %s UAIPerceptionComponent is missing") , *ListenerActor->GetName())
105     Переходит к следующей итерации — continue;
108   Объявляет — const FVector ListenerLocation = ListenerActor->GetActorLocation();
109   Объявляет — TArray<AActor*> LocalPerceivedActors;
110   Если (bIncludeKnownActors)
112     Вызывает PerceptionComponent->GetKnownPerceivedActors(SenseToUse, LocalPerceivedActors)
114   Иначе
116     Вызывает PerceptionComponent->GetCurrentlyPerceivedActors(SenseToUse, LocalPerceivedActors)
119   Перебор — for (AActor* PerceivedActor : LocalPerceivedActors)
121     Если (PerceivedActor && (RadiusValue <= 0 || FVector::DistSquared(ListenerLocation, PerceivedActor->GetActorLocation()) < RadiusSq) && (!AllowedActorClass || PerceivedActor->IsA(AllowedActorClass.Get())))
125       Вызывает AllPerceivedActors.Add(PerceivedActor)
130 Вызывает UE::AI::EQS::Internal::RemoveDuplicatesSorted(AllPerceivedActors)
132 Вызывает QueryInstance.AddItemData<UEnvQueryItemType_Actor>(AllPerceivedActors)
```

<a id="sym-1159953"></a>

## UEnvQueryGenerator_PerceivedActors::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.cpp, строка 135 · function

```
FText UEnvQueryGenerator_PerceivedActors::GetDescriptionTitle() const
```

AST · строки 135–140

```
137 Объявляет — FFormatNamedArguments Args;
138 Вызывает Args.Add(TEXT("DescribeContext"), UEnvQueryTypes::DescribeContext(ListenerContext))
139 Возвращает FText::Format(LOCTEXT("DescriptionGeneratePerceivedActors", "Actors perceived by {DescribeContext}"), Args)
```

<a id="sym-1159954"></a>

## UEnvQueryGenerator_PerceivedActors::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.cpp, строка 142 · function

```
FText UEnvQueryGenerator_PerceivedActors::GetDescriptionDetails() const
```

AST · строки 142–170

```
144 Объявляет — FFormatNamedArguments Args;
145 Если (SearchRadius.IsDynamic() == false && SearchRadius.GetValue() <= 0.f)
147   Вызывает Args.Add(TEXT("Radius"), FText::FromString(TEXT("Perception Range")))
149 Иначе
151   Вызывает Args.Add(TEXT("Radius"), FText::FromString(SearchRadius.ToString()))
154 Если (SenseToUse)
156   Вызывает Args.Add(TEXT("Sense"), FText::FromString(SenseToUse->GetName()))
158 Иначе
160   Вызывает Args.Add(TEXT("Sense"), FText::FromString(TEXT("All senses")))
163 Если (AllowedActorClass)
165   Вызывает Args.Add(TEXT("ActorClass"), FText::FromString(AllowedActorClass->GetName()))
166   Возвращает FText::Format(LOCTEXT("PerceivedActorsOfClassDescription", "radius: {Radius}\nsense: {Sense}\nactors of class: {ActorClass}"), Args)
169 Возвращает FText::Format(LOCTEXT("PerceivedActorsDescription", "radius: {Radius}\nsense: {Sense}"), Args)
```

<a id="sym-1159955"></a>

## UEnvQueryGenerator_ProjectedPoints::UEnvQueryGenerator_ProjectedPoints

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.cpp, строка 13 · function

```
UEnvQueryGenerator_ProjectedPoints::UEnvQueryGenerator_ProjectedPoints(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в ProjectionData.TraceMode значение EEnvQueryTrace::Navigation
16 Записывает в ProjectionData.bCanProjectDown значение true
17 Записывает в ProjectionData.bCanDisableTrace значение true
18 Записывает в ProjectionData.ExtentX значение 0.0f
20 Записывает в ItemType значение UEnvQueryItemType_Point::StaticClass()
```

<a id="sym-1159956"></a>

## UEnvQueryGenerator_ProjectedPoints::ProjectAndFilterNavPoints

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.cpp, строка 23 · function

```
void UEnvQueryGenerator_ProjectedPoints::ProjectAndFilterNavPoints(TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

AST · строки 23–41

```
25 Объявляет — const ANavigationData* NavData = nullptr;
26 Если (ProjectionData.TraceMode != EEnvQueryTrace::None)
28   Записывает в NavData значение FEQSHelpers::FindNavigationDataForQuery(QueryInstance, NavDataOverrideContext)
31 Объявляет — const UObject* Querier = QueryInstance.Owner.Get();
32 Если (NavData && Querier && (ProjectionData.TraceMode == EEnvQueryTrace::Navigation))
34   Вызывает FEQSHelpers::RunNavProjection(*NavData, *Querier, ProjectionData, Points, FEQSHelpers::ETraceMode::Discard)
37 Если (ProjectionData.TraceMode == EEnvQueryTrace::GeometryByChannel || ProjectionData.TraceMode == EEnvQueryTrace::GeometryByProfile)
39   Вызывает FEQSHelpers::RunPhysProjection(QueryInstance.World, ProjectionData, Points)
```

<a id="sym-1159957"></a>

## UEnvQueryGenerator_ProjectedPoints::StoreNavPoints

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.cpp, строка 43 · function

```
void UEnvQueryGenerator_ProjectedPoints::StoreNavPoints(const TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

AST · строки 43–55

```
45 Объявляет — const int32 InitialElementsCount = QueryInstance.Items.Num();
46 Вызывает QueryInstance.ReserveItemData(InitialElementsCount + Points.Num())
47 Цикл — for (int32 Idx = 0; Idx < Points.Num(); Idx++)
50   Вызывает QueryInstance.AddItemData<UEnvQueryItemType_Point>(Points[Idx])
53 Объявляет — FEnvQueryOptionInstance& OptionInstance = QueryInstance.Options[QueryInstance.OptionIndex];
54 Записывает в OptionInstance.bHasNavLocations значение (ProjectionData.TraceMode == EEnvQueryTrace::Navigation)
```

<a id="sym-1159958"></a>

## UEnvQueryGenerator_ProjectedPoints::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.cpp, строка 57 · function

```
void UEnvQueryGenerator_ProjectedPoints::PostLoad()
```

AST · строки 57–61

```
59 Вызывает Super::PostLoad()
60 Вызывает ProjectionData.OnPostLoad()
```

<a id="sym-1159959"></a>

## UEnvQueryGenerator_SimpleGrid::UEnvQueryGenerator_SimpleGrid

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.cpp, строка 11 · function

```
UEnvQueryGenerator_SimpleGrid::UEnvQueryGenerator_SimpleGrid(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в GenerateAround значение UEnvQueryContext_Querier::StaticClass()
14 Записывает в GridSize.DefaultValue значение 500.0f
15 Записывает в SpaceBetween.DefaultValue значение 100.0f
```

<a id="sym-1159960"></a>

## UEnvQueryGenerator_SimpleGrid::GenerateItems

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.cpp, строка 18 · function

```
void UEnvQueryGenerator_SimpleGrid::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

AST · строки 18–76

```
20 Объявляет — UObject* BindOwner = QueryInstance.Owner.Get();
21 Вызывает GridSize.BindData(BindOwner, QueryInstance.QueryID)
22 Вызывает SpaceBetween.BindData(BindOwner, QueryInstance.QueryID)
24 Объявляет — const float DensityValue = SpaceBetween.GetValue();
25 Объявляет — const float RadiusValue = GridSize.GetValue();
27 Если (DensityValue > 0.f && RadiusValue > 0.f)
29   Объявляет — const int32 ItemCount = FPlatformMath::TruncToInt((RadiusValue * 2.0f / DensityValue) + 1);
31   Объявляет — TArray<FVector> ContextLocations;
32   Вызывает QueryInstance.PrepareContext(GenerateAround, ContextLocations)
34   Объявляет — const uint64 TotalItemsCount = static_cast<uint64>(ItemCount) * static_cast<uint64>(ItemCount) * static_cast<uint64>(ContextLocations.Num());
36   Если (TotalItemsCount <= static_cast<uint64>(TNumericLimits<int32>::Max()))
38     Объявляет — const int32 ItemCountHalf = ItemCount / 2;
40     Объявляет — TArray<FNavLocation> GridPoints;
41     Вызывает GridPoints.Reserve(static_cast<int32>(TotalItemsCount))
43     Перебор — for (FVector ContextLocation : ContextLocations)
45       Цикл — for (int32 IndexX = 0; IndexX < ItemCount; ++IndexX)
47         Цикл — for (int32 IndexY = 0; IndexY < ItemCount; ++IndexY)
49           Объявляет — const FVector ItemRelativeLocation(DensityValue * (IndexX - ItemCountHalf), DensityValue * (IndexY - ItemCountHalf), 0);
50           Объявляет — FNavLocation TestPoint = FNavLocation(ContextLocation - ItemRelativeLocation);
51           Вызывает GridPoints.Add(MoveTemp(TestPoint))
56     Вызывает ProjectAndFilterNavPoints(GridPoints, QueryInstance)
57     Вызывает StoreNavPoints(GridPoints, QueryInstance)
59   Иначе
61     Вызывает UE_VLOG_UELOG(QueryInstance.Owner.Get(), LogEQS, Error , TEXT("%hs, query %s: attempting to generate %llu items. That's way more than expected or supported. Please review the query's config.") , __FUNCTION__, *QueryInstance.QueryName, TotalItemsCount)
66 Иначе
68   Объявляет — const UObject* Querier = QueryInstance.Owner.Get();
69   Вызывает UE_CVLOG(DensityValue <= 0.f, Querier, LogEQS, Error , TEXT("%hs, query %s: Zero or negative `SpaceBetween` values are not supported") , __FUNCTION__, *QueryInstance.QueryName)
72   Вызывает UE_CVLOG(RadiusValue <= 0.f, Querier, LogEQS, Error , TEXT("%hs, query %s: Zero or negative `GridSize` values are not supported") , __FUNCTION__, *QueryInstance.QueryName)
```

<a id="sym-1159961"></a>

## UEnvQueryGenerator_SimpleGrid::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.cpp, строка 78 · function

```
FText UEnvQueryGenerator_SimpleGrid::GetDescriptionTitle() const
```

AST · строки 78–82

```
80 Возвращает FText::Format(LOCTEXT("SimpleGridDescriptionGenerateAroundContext", "{0}: generate around {1}"), Super::GetDescriptionTitle(), UEnvQueryTypes::DescribeContext(GenerateAround))
```

<a id="sym-1159962"></a>

## UEnvQueryGenerator_SimpleGrid::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.cpp, строка 84 · function

```
FText UEnvQueryGenerator_SimpleGrid::GetDescriptionDetails() const
```

AST · строки 84–99

```
86 Объявляет — FText Desc = FText::Format(LOCTEXT("SimpleGridDescription", "radius: {0}, space between: {1}"), FText::FromString(GridSize.ToString()), FText::FromString(SpaceBetween.ToString()));
89 Объявляет — FText ProjDesc = ProjectionData.ToText(FEnvTraceData::Brief);
90 Если (!ProjDesc.IsEmpty())
92   Объявляет — FFormatNamedArguments ProjArgs;
93   Вызывает ProjArgs.Add(TEXT("Description"), Desc)
94   Вызывает ProjArgs.Add(TEXT("ProjectionDescription"), ProjDesc)
95   Записывает в Desc значение FText::Format(LOCTEXT("SimpleGridDescriptionWithProjection", "{Description}, {ProjectionDescription}"), ProjArgs)
98 Возвращает Desc
```

<a id="sym-1159963"></a>

## UEnvQueryItemType::UEnvQueryItemType

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType.cpp, строка 8 · function

```
UEnvQueryItemType::UEnvQueryItemType(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
8 Инициализирует — : Super(ObjectInitializer)
11 Если (HasAnyFlags(RF_ClassDefaultObject) && !GetClass()->HasAnyClassFlags(CLASS_Abstract))
13   Вызывает UEnvQueryManager::RegisteredItemTypes.Add(GetClass())
```

<a id="sym-1159964"></a>

## UEnvQueryItemType::FinishDestroy

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType.cpp, строка 17 · function

```
void UEnvQueryItemType::FinishDestroy()
```

AST · строки 17–26

```
20 Если (HasAnyFlags(RF_ClassDefaultObject))
22   Вызывает UEnvQueryManager::RegisteredItemTypes.RemoveSingleSwap(GetClass())
25 Вызывает Super::FinishDestroy()
```

<a id="sym-1159965"></a>

## UEnvQueryItemType::AddBlackboardFilters

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType.cpp, строка 28 · function

```
void UEnvQueryItemType::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1159966"></a>

## UEnvQueryItemType::StoreInBlackboard

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType.cpp, строка 32 · function

```
bool UEnvQueryItemType::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1159967"></a>

## UEnvQueryItemType::GetDescription

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType.cpp, строка 37 · function

```
FString UEnvQueryItemType::GetDescription(const uint8 * RawData) const
```

Возвращает результат TEXT с аргументами "item". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("item")
```

<a id="sym-1159968"></a>

## UEnvQueryItemType_Actor::UEnvQueryItemType_Actor

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 16 · function

```
UEnvQueryItemType_Actor::UEnvQueryItemType_Actor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в ValueSize значение sizeof(FWeakObjectPtr)
```

<a id="sym-1159969"></a>

## UEnvQueryItemType_Actor::GetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 21 · function

```
AActor * UEnvQueryItemType_Actor::GetValue(const uint8 * RawData)
```

AST · строки 21–25

```
23 Объявляет — FWeakObjectPtr WeakObjPtr = GetValueFromMemory<FWeakObjectPtr>(RawData);
24 Возвращает (AActor*)(WeakObjPtr.Get())
```

<a id="sym-1159970"></a>

## UEnvQueryItemType_Actor::SetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 27 · function

```
void UEnvQueryItemType_Actor::SetValue(uint8 * RawData,const FWeakObjectPtr & Value)
```

AST · строки 27–31

```
29 Объявляет — FWeakObjectPtr WeakObjPtr(Value);
30 Вызывает SetValueInMemory<FWeakObjectPtr>(RawData, WeakObjPtr)
```

<a id="sym-1159971"></a>

## UEnvQueryItemType_Actor::GetItemLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 33 · function

```
FVector UEnvQueryItemType_Actor::GetItemLocation(const uint8 * RawData) const
```

AST · строки 33–37

```
35 Объявляет — AActor* MyActor = UEnvQueryItemType_Actor::GetValue(RawData);
36 Возвращает MyActor ? MyActor->GetActorLocation() : FAISystem::InvalidLocation
```

<a id="sym-1159972"></a>

## UEnvQueryItemType_Actor::GetItemRotation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 39 · function

```
FRotator UEnvQueryItemType_Actor::GetItemRotation(const uint8 * RawData) const
```

AST · строки 39–43

```
41 Объявляет — AActor* MyActor = UEnvQueryItemType_Actor::GetValue(RawData);
42 Возвращает MyActor ? MyActor->GetActorRotation() : FAISystem::InvalidRotation
```

<a id="sym-1159973"></a>

## UEnvQueryItemType_Actor::GetActor

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 45 · function

```
AActor * UEnvQueryItemType_Actor::GetActor(const uint8 * RawData) const
```

Возвращает результат UEnvQueryItemType_Actor::GetValue с аргументами RawData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UEnvQueryItemType_Actor::GetValue(RawData)
```

<a id="sym-1159974"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 50 · function

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const AActor * SingleActor)
```

AST · строки 50–57

```
52 Записывает в ContextData.ValueType значение UEnvQueryItemType_Actor::StaticClass()
53 Записывает в ContextData.NumValues значение 1
54 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FWeakObjectPtr))
56 Вызывает UEnvQueryItemType_Actor::SetValue(ContextData.RawData.GetData(), SingleActor)
```

<a id="sym-1159975"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 59 · function

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<const AActor * > & MultipleActors)
```

AST · строки 59–73

```
61 Записывает в ContextData.ValueType значение UEnvQueryItemType_Actor::StaticClass()
62 Записывает в ContextData.NumValues значение MultipleActors.Num()
63 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FWeakObjectPtr) * MultipleActors.Num())
65 Вызывает checkf(ContextData.RawData.Num() == sizeof(FWeakObjectPtr) * MultipleActors.Num(), TEXT("Failed to allocate the appropriate amount of memory"))
67 Объявляет — uint8* RawData = (uint8*)ContextData.RawData.GetData();
68 Цикл — for (int32 ActorIndex = 0; ActorIndex < MultipleActors.Num(); ActorIndex++)
70   Вызывает UEnvQueryItemType_Actor::SetValue(RawData, MultipleActors[ActorIndex])
71   Обновляет RawData операцией += с sizeof(FWeakObjectPtr)
```

<a id="sym-1159976"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 75 · function

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<AActor * > & MultipleActors)
```

AST · строки 75–89

```
77 Записывает в ContextData.ValueType значение UEnvQueryItemType_Actor::StaticClass()
78 Записывает в ContextData.NumValues значение MultipleActors.Num()
79 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FWeakObjectPtr) * MultipleActors.Num())
81 Вызывает checkf(ContextData.RawData.Num() == sizeof(FWeakObjectPtr) * MultipleActors.Num(), TEXT("Failed to allocate the appropriate amount of memory"))
83 Объявляет — uint8* RawData = (uint8*)ContextData.RawData.GetData();
84 Цикл — for (int32 ActorIndex = 0; ActorIndex < MultipleActors.Num(); ActorIndex++)
86   Вызывает UEnvQueryItemType_Actor::SetValue(RawData, MultipleActors[ActorIndex])
87   Обновляет RawData операцией += с sizeof(FWeakObjectPtr)
```

<a id="sym-1159977"></a>

## UEnvQueryItemType_Actor::AddEditorSelectedActors

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Actor.cpp, строка 91 · function

```
void UEnvQueryItemType_Actor::AddEditorSelectedActors(FEnvQueryContextData & ContextData)
```

AST · строки 91–108

```
93 Ветка препроцессора — #if WITH_EDITOR
94   Если (GEditor && !GEditor->IsPlayingSessionInEditor())
96     Объявляет — TArray<AActor*> SelectedActors;
97     Вызывает SelectedActors.Reserve(GEditor->GetSelectedActorCount())
98     Цикл — for (FSelectionIterator It = GEditor->GetSelectedActorIterator(); It; ++It)
100       Если (AActor* Actor = Cast<AActor>(*It))
102         Вызывает SelectedActors.Add(Actor)
105     Вызывает SetContextHelper(ContextData, SelectedActors)
```

<a id="sym-1159978"></a>

## UEnvQueryItemType_ActorBase::AddBlackboardFilters

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.cpp, строка 10 · function

```
void UEnvQueryItemType_ActorBase::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

AST · строки 10–14

```
12 Вызывает Super::AddBlackboardFilters(KeySelector, FilterOwner)
13 Вызывает KeySelector.AddObjectFilter(FilterOwner, GetClass()->GetFName(), AActor::StaticClass())
```

<a id="sym-1159979"></a>

## UEnvQueryItemType_ActorBase::StoreInBlackboard

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.cpp, строка 16 · function

```
bool UEnvQueryItemType_ActorBase::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

AST · строки 16–28

```
18 Объявляет — bool bStored = Super::StoreInBlackboard(KeySelector, Blackboard, RawData);
19 Если (!bStored && KeySelector.SelectedKeyType == UBlackboardKeyType_Object::StaticClass())
21   Объявляет — UObject* MyObject = GetActor(RawData);
22   Вызывает Blackboard->SetValue<UBlackboardKeyType_Object>(KeySelector.GetSelectedKeyID(), MyObject)
24   Записывает в bStored значение true
27 Возвращает bStored
```

<a id="sym-1159980"></a>

## UEnvQueryItemType_ActorBase::GetDescription

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.cpp, строка 30 · function

```
FString UEnvQueryItemType_ActorBase::GetDescription(const uint8 * RawData) const
```

AST · строки 30–34

```
32 Объявляет — const AActor* Actor = GetActor(RawData);
33 Возвращает GetNameSafe(Actor)
```

<a id="sym-1159981"></a>

## UEnvQueryItemType_ActorBase::GetActor

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.cpp, строка 36 · function

```
AActor * UEnvQueryItemType_ActorBase::GetActor(const uint8 * RawData) const
```

AST · строки 36–39

```
38 Возвращает NULL
```

<a id="sym-1159982"></a>

## UEnvQueryItemType_Direction::UEnvQueryItemType_Direction

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 8 · function

```
UEnvQueryItemType_Direction::UEnvQueryItemType_Direction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в ValueSize значение sizeof(FVector)
```

<a id="sym-1159983"></a>

## UEnvQueryItemType_Direction::GetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 13 · function

```
FVector UEnvQueryItemType_Direction::GetValue(const uint8 * RawData)
```

AST · строки 13–16

```
15 Возвращает GetValueFromMemory<FVector>(RawData)
```

<a id="sym-1159984"></a>

## UEnvQueryItemType_Direction::SetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 18 · function

```
void UEnvQueryItemType_Direction::SetValue(uint8 * RawData,const FVector & Value)
```

AST · строки 18–21

```
20 Возвращает SetValueInMemory<FVector>(RawData, Value)
```

<a id="sym-1159985"></a>

## UEnvQueryItemType_Direction::GetValueRot

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 23 · function

```
FRotator UEnvQueryItemType_Direction::GetValueRot(const uint8 * RawData)
```

AST · строки 23–26

```
25 Возвращает GetValueFromMemory<FVector>(RawData).Rotation()
```

<a id="sym-1159986"></a>

## UEnvQueryItemType_Direction::SetValueRot

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 28 · function

```
void UEnvQueryItemType_Direction::SetValueRot(uint8 * RawData,const FRotator & Value)
```

AST · строки 28–31

```
30 Возвращает SetValueInMemory<FVector>(RawData, Value.Vector())
```

<a id="sym-1159987"></a>

## UEnvQueryItemType_Direction::GetItemRotation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 33 · function

```
FRotator UEnvQueryItemType_Direction::GetItemRotation(const uint8 * RawData) const
```

Возвращает результат UEnvQueryItemType_Direction::GetValueRot с аргументами RawData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UEnvQueryItemType_Direction::GetValueRot(RawData)
```

<a id="sym-1159988"></a>

## UEnvQueryItemType_Direction::GetDescription

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 38 · function

```
FString UEnvQueryItemType_Direction::GetDescription(const uint8 * RawData) const
```

AST · строки 38–42

```
40 Объявляет — FRotator Rot = GetItemRotation(RawData);
41 Возвращает FString::Printf(TEXT("(P=%.0f,Y=%.0f,R=%.0f)"), Rot.Pitch, Rot.Yaw, Rot.Roll)
```

<a id="sym-1159989"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 44 · function

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const FVector & SingleDirection)
```

AST · строки 44–51

```
46 Записывает в ContextData.ValueType значение UEnvQueryItemType_Direction::StaticClass()
47 Записывает в ContextData.NumValues значение 1
48 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FVector))
50 Вызывает UEnvQueryItemType_Direction::SetValue((uint8*)ContextData.RawData.GetData(), SingleDirection)
```

<a id="sym-1159990"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 53 · function

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const FRotator & SingleRotation)
```

AST · строки 53–60

```
55 Записывает в ContextData.ValueType значение UEnvQueryItemType_Direction::StaticClass()
56 Записывает в ContextData.NumValues значение 1
57 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FVector))
59 Вызывает UEnvQueryItemType_Direction::SetValueRot((uint8*)ContextData.RawData.GetData(), SingleRotation)
```

<a id="sym-1159991"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 62 · function

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FVector> & MultipleDirections)
```

AST · строки 62–76

```
64 Записывает в ContextData.ValueType значение UEnvQueryItemType_Direction::StaticClass()
65 Записывает в ContextData.NumValues значение MultipleDirections.Num()
66 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FVector) * MultipleDirections.Num())
68 Вызывает checkf(ContextData.RawData.Num() == sizeof(FVector) * MultipleDirections.Num(), TEXT("Failed to allocate the appropriate amount of memory"))
70 Объявляет — uint8* RawData = (uint8*)ContextData.RawData.GetData();
71 Цикл — for (int32 DirectionIndex = 0; DirectionIndex < MultipleDirections.Num(); DirectionIndex++)
73   Вызывает UEnvQueryItemType_Direction::SetValue(RawData, MultipleDirections[DirectionIndex])
74   Обновляет RawData операцией += с sizeof(FVector)
```

<a id="sym-1159992"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Direction.cpp, строка 78 · function

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FRotator> & MultipleRotations)
```

AST · строки 78–92

```
80 Записывает в ContextData.ValueType значение UEnvQueryItemType_Direction::StaticClass()
81 Записывает в ContextData.NumValues значение MultipleRotations.Num()
82 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FVector) * MultipleRotations.Num())
84 Вызывает checkf(ContextData.RawData.Num() == sizeof(FVector) * MultipleRotations.Num(), TEXT("Failed to allocate the appropriate amount of memory"))
86 Объявляет — uint8* RawData = (uint8*)ContextData.RawData.GetData();
87 Цикл — for (int32 RotationIndex = 0; RotationIndex < MultipleRotations.Num(); RotationIndex++)
89   Вызывает UEnvQueryItemType_Direction::SetValueRot(RawData, MultipleRotations[RotationIndex])
90   Обновляет RawData операцией += с sizeof(FVector)
```

<a id="sym-1159993"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 8 · function

```
void FEnvQueryInstance::AddItemData(FVector ItemValue)
```

Границы Ctags · строки 8–12

```
10 Объявляет — const FNavLocation Item = FNavLocation(ItemValue);
11 Вызывает AddItemData<UEnvQueryItemType_Point>(Item)
```

<a id="sym-1159994"></a>

## UEnvQueryItemType_Point::UEnvQueryItemType_Point

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 14 · function

```
UEnvQueryItemType_Point::UEnvQueryItemType_Point(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ValueSize значение sizeof(FNavLocation)
```

<a id="sym-1159995"></a>

## UEnvQueryItemType_Point::GetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 19 · function

```
FNavLocation UEnvQueryItemType_Point::GetValue(const uint8 * RawData)
```

AST · строки 19–22

```
21 Возвращает GetValueFromMemory<FNavLocation>(RawData)
```

<a id="sym-1159996"></a>

## UEnvQueryItemType_Point::SetValue

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 24 · function

```
void UEnvQueryItemType_Point::SetValue(uint8 * RawData,const FNavLocation & Value)
```

AST · строки 24–27

```
26 Возвращает SetValueInMemory<FNavLocation>(RawData, Value)
```

<a id="sym-1159997"></a>

## UEnvQueryItemType_Point::GetItemLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 29 · function

```
FVector UEnvQueryItemType_Point::GetItemLocation(const uint8 * RawData) const
```

Возвращает результат UEnvQueryItemType_Point::GetValue с аргументами RawData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UEnvQueryItemType_Point::GetValue(RawData)
```

<a id="sym-1159998"></a>

## UEnvQueryItemType_Point::GetItemNavLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 34 · function

```
FNavLocation UEnvQueryItemType_Point::GetItemNavLocation(const uint8 * RawData) const
```

Возвращает результат UEnvQueryItemType_Point::GetValue с аргументами RawData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UEnvQueryItemType_Point::GetValue(RawData)
```

<a id="sym-1159999"></a>

## UEnvQueryItemType_Point::SetItemNavLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 39 · function

```
void UEnvQueryItemType_Point::SetItemNavLocation(uint8 * RawData,const FNavLocation & Value) const
```

Передаёт управление UEnvQueryItemType_Point::SetValue с аргументами RawData, Value. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает UEnvQueryItemType_Point::SetValue(RawData, Value)
```

<a id="sym-1160000"></a>

## UEnvQueryItemType_Point::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 44 · function

```
void UEnvQueryItemType_Point::SetContextHelper(FEnvQueryContextData & ContextData,const FVector & SinglePoint)
```

AST · строки 44–51

```
46 Записывает в ContextData.ValueType значение UEnvQueryItemType_Point::StaticClass()
47 Записывает в ContextData.NumValues значение 1
48 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FNavLocation))
50 Вызывает UEnvQueryItemType_Point::SetValue((uint8*)ContextData.RawData.GetData(), FNavLocation(SinglePoint))
```

