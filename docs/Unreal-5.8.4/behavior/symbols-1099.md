# Записи 1098001–1099000

[По модулям](README.md) · [Предыдущий том](symbols-1098.md) · [Следующий том](symbols-1100.md)

<a id="sym-1098001"></a>

## FSequencerCustomizationBuilder::GetSequencer

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 114 · function

```
ISequencer & FSequencerCustomizationBuilder::GetSequencer() const
```

Границы Ctags · строки 114–114

```
114 Возвращает Sequencer
```

<a id="sym-1098002"></a>

## FSequencerCustomizationBuilder::GetFocusedSequence

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 116 · function

```
UMovieSceneSequence & FSequencerCustomizationBuilder::GetFocusedSequence() const
```

Границы Ctags · строки 116–116

```
116 Возвращает FocusedSequence
```

<a id="sym-1098003"></a>

## FSequencerCustomizationBuilder::GetCustomizations

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 118 · function

```
const TArray<FSequencerCustomizationInfo> & FSequencerCustomizationBuilder::GetCustomizations() const
```

Границы Ctags · строки 118–118

```
118 Возвращает Customizations
```

<a id="sym-1098004"></a>

## FSequencerCustomizationBuilder::AddCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 121 · function

```
void FSequencerCustomizationBuilder::AddCustomization(const FSequencerCustomizationInfo & Customization)
```

Передаёт управление Customizations.Add с аргументами Customization. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает Customizations.Add(Customization)
```

<a id="sym-1098005"></a>

## ISequencerCustomization::~ISequencerCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 133 · prototype

```
ISequencerCustomization::~ISequencerCustomization()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1098006"></a>

## ISequencerCustomization::RegisterSequencerCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 134 · prototype

```
void ISequencerCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1098007"></a>

## ISequencerCustomization::UnregisterSequencerCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 135 · prototype

```
void ISequencerCustomization::UnregisterSequencerCustomization()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1098008"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 138 · prototype

```
DECLARE_DELEGATE_RetVal(ISequencerCustomization *,FOnGetSequencerCustomizationInstance)
```

Явное объявление · строки 138–138

```
Объявляет одноадресный делегат. Аргументы объявления — (ISequencerCustomization *,FOnGetSequencerCustomizationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1098009"></a>

## FSequencerCustomizationManager::FSequencerCustomizationManager

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 144 · prototype

```
UE_API FSequencerCustomizationManager::FSequencerCustomizationManager()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092914)

<a id="sym-1098010"></a>

## FSequencerCustomizationManager::RegisterInstancedSequencerCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 149 · prototype

```
UE_API void FSequencerCustomizationManager::RegisterInstancedSequencerCustomization(const UClass * SequenceClass,FOnGetSequencerCustomizationInstance GetCustomizationDelegate)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092915)

Комментарий исходника

```
Registers a sequencer customization against a specific type of sequence.
```

<a id="sym-1098011"></a>

## FSequencerCustomizationManager::UnregisterInstancedSequencerCustomization

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 153 · prototype

```
UE_API void FSequencerCustomizationManager::UnregisterInstancedSequencerCustomization(const UClass * SequenceClass)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092917)

Комментарий исходника

```
Unregisters a sequencer customization that was previously registered against a specific type of sequence.
```

<a id="sym-1098012"></a>

## FSequencerCustomizationManager::GetSequencerCustomizations

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 158 · prototype

```
UE_API void FSequencerCustomizationManager::GetSequencerCustomizations(UMovieSceneSequence * FocusedSequence,TArray<TUniquePtr<ISequencerCustomization>> & OutCustomizations)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092918)

Комментарий исходника

```
Gets the sequencer customizations for the given sequence.
```

<a id="sym-1098013"></a>

## FSequencerCustomizationManager::NeedsCustomizationChange

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 163 · prototype

```
UE_API bool FSequencerCustomizationManager::NeedsCustomizationChange(const UMovieSceneSequence * OldFocusedSequence,const UMovieSceneSequence * NewFocusedSequence) const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092921)

Комментарий исходника

```
Determines whether the new edited sequence requires changing the customizations.
```

<a id="sym-1098014"></a>

## FSequencerCustomizationManager::FSequencerCustomizationManager

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 166 · prototype

```
FSequencerCustomizationManager::FSequencerCustomizationManager(const FSequencerCustomizationManager &)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098015"></a>

## FSequencerCustomizationManager::operator =

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 167 · prototype

```
FSequencerCustomizationManager & FSequencerCustomizationManager::operator =(const FSequencerCustomizationManager &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1098016"></a>

## FSequencerKeyCollectionSignature::FSequencerKeyCollectionSignature

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 47 · function

```
FSequencerKeyCollectionSignature::FSequencerKeyCollectionSignature()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1098017"></a>

## FSequencerKeyCollectionSignature::FromNodes

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 51 · prototype

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodes(const TArray<TSharedRef<FViewModel>> & InNodes,FFrameNumber InDuplicateThreshold)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093160)

Комментарий исходника

```
Initialize this key collection from the specified nodes. Only gathers keys from those explicitly specified.
```

<a id="sym-1098018"></a>

## FSequencerKeyCollectionSignature::FromNodesRecursive

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 54 · prototype

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodesRecursive(const TArray<TSharedRef<FViewModel>> & InNodes,FFrameNumber InDuplicateThreshold)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093161)

Комментарий исходника

```
Initialize this key collection from the specified nodes. Gathers keys from all child nodes.
```

<a id="sym-1098019"></a>

## FSequencerKeyCollectionSignature::FromNodeRecursive

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 57 · prototype

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodeRecursive(TSharedRef<FViewModel> InNode,UMovieSceneSection * InSection,FFrameNumber InDuplicateThreshold)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093162)

Комментарий исходника

```
Initialize this key collection from the specified node and section index.
```

<a id="sym-1098020"></a>

## FSequencerKeyCollectionSignature::GetKeyAreas

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 66 · function

```
const TMap<TSharedRef<IKeyArea>,FGuid> & FSequencerKeyCollectionSignature::GetKeyAreas() const
```

Границы Ctags · строки 66–69

```
68 Возвращает KeyAreaToSignature
```

<a id="sym-1098021"></a>

## FSequencerKeyCollectionSignature::GetSectionBounds

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 72 · function

```
const TMap<FGuid,TRange<FFrameNumber>> & FSequencerKeyCollectionSignature::GetSectionBounds() const
```

Границы Ctags · строки 72–75

```
74 Возвращает SignatureToSectionBounds
```

<a id="sym-1098022"></a>

## FSequencerKeyCollectionSignature::GetDuplicateThreshold

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 78 · function

```
FFrameNumber FSequencerKeyCollectionSignature::GetDuplicateThreshold() const
```

AST · строки 78–81

```
80 Возвращает DuplicateThresholdTime
```

<a id="sym-1098023"></a>

## FSequencerKeyCollectionSignature::HasUncachableContent

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 86 · prototype

```
bool FSequencerKeyCollectionSignature::HasUncachableContent() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093163)

Комментарий исходника

```
Check whether this signature contains content that cannot be cached (such content causes this signature to never compare equal with another)
```

<a id="sym-1098024"></a>

## FSequencerKeyCollection::FindFirstKeyInRange

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 113 · prototype

```
TOptional<FFrameNumber> FSequencerKeyCollection::FindFirstKeyInRange(const TRange<FFrameNumber> & Range,EFindKeyDirection Direction,EFindKeyType FindKeyType=EFindKeyType::FKT_All) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093170)

Комментарий исходника

```
Search forwards or backwards for the first key within the specified range

@param Range       The range to search within
@param Direction   Whether to return the first or last key that reside in the given range
@param FindKeyType Whether to find all keys, sections or all
@return (Optional) the time of the key that matched the range
```

<a id="sym-1098025"></a>

## FSequencerKeyCollection::FindFirstSectionKeyInRange

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 115 · function

```
TOptional<FFrameNumber> FSequencerKeyCollection::FindFirstSectionKeyInRange(const TRange<FFrameNumber> & Range,EFindKeyDirection Direction) const
```

Возвращает результат FindFirstKeyInRange с аргументами Range, Direction, EFindKeyType::FKT_Sections. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FindFirstKeyInRange(Range, Direction, EFindKeyType::FKT_Sections)
```

<a id="sym-1098026"></a>

## FSequencerKeyCollection::GetKeysInRange

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 124 · prototype

```
TArrayView<const FFrameNumber> FSequencerKeyCollection::GetKeysInRange(const TRange<FFrameNumber> & Range,EFindKeyType FindKeyType=EFindKeyType::FKT_All) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093171)

Комментарий исходника

```
Get a view of all key times that reside within the specified range

@param Range       The range to search within
@param FindKeyType Whether to find all keys, sections or all
@return A (possibly empty) array view of all the times that lie within the range
```

<a id="sym-1098027"></a>

## FSequencerKeyCollection::GetSectionKeysInRange

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 126 · function

```
TArrayView<const FFrameNumber> FSequencerKeyCollection::GetSectionKeysInRange(const TRange<FFrameNumber> & Range) const
```

Возвращает результат GetKeysInRange с аргументами Range, EFindKeyType::FKT_Sections. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает GetKeysInRange(Range, EFindKeyType::FKT_Sections)
```

<a id="sym-1098028"></a>

## FSequencerKeyCollection::GetNextKey

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 137 · prototype

```
TOptional<FFrameNumber> FSequencerKeyCollection::GetNextKey(FFrameNumber FrameNumber,EFindKeyDirection Direction,const TRange<FFrameNumber> & Range,EFindKeyType FindKeyType=EFindKeyType::FKT_All,const bool bAllowLoop=true) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093172)

Комментарий исходника

```
Search forwards or backwards for the next key from the specified frame number
@param FrameNumber The frame number to search from
@param Direction   Whether to return the next key or previous key from that time
@param Range       The range to search within
@param FindKeyType Whether to find all keys, sections or all
@param bAllowLoop  Whether to loop around if past the last key when retrieving the next key (or past the first key when retrieving the previous key)
@return (Optional)  Frame number of the key that's next or previous from that time
```

<a id="sym-1098029"></a>

## FSequencerKeyCollection::GetNextSectionKey

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 139 · function

```
TOptional<FFrameNumber> FSequencerKeyCollection::GetNextSectionKey(FFrameNumber FrameNumber,EFindKeyDirection Direction,const TRange<FFrameNumber> & Range) const
```

Возвращает результат GetNextKey с аргументами FrameNumber, Direction, Range, EFindKeyType::FKT_Sections. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает GetNextKey(FrameNumber, Direction, Range, EFindKeyType::FKT_Sections)
```

<a id="sym-1098030"></a>

## FSequencerKeyCollection::GetSignature

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 146 · function

```
const FSequencerKeyCollectionSignature & FSequencerKeyCollection::GetSignature() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Signature
```

<a id="sym-1098031"></a>

## FSequencerKeyCollection::Update

Source/Editor/Sequencer/Public/SequencerKeyCollection.h, строка 159 · prototype

```
bool FSequencerKeyCollection::Update(const FSequencerKeyCollectionSignature & InSignature)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093166)

Комментарий исходника

```
Update this key collection using the specified signature

@param InSignature    The signature to generate keys for, containing all key areas to use for the generation
@return true if this collection was updated, or false if it was already up to date
```

<a id="sym-1098032"></a>

## UE::Sequencer::FKeySectionOperation::Apply

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 46 · prototype

```
void UE::Sequencer::FKeySectionOperation::Apply(FFrameNumber InKeyTime,ISequencer & InSequencer) const
```

Комментарий исходника

```
Default application function that adds keys to the section by calling IKeyArea->AddOrUpdateKey on each channel

@param InKeyTime      The time at which to add keys
@param InSequencer    The current sequencer instance that is adding the keys
```

<a id="sym-1098033"></a>

## UE::Sequencer::FKeyOperation::IterateOperations

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 65 · prototype

```
void UE::Sequencer::FKeyOperation::IterateOperations(TFunctionRef<CallbackType> Callback) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093173)

Комментарий исходника

```
Iterate all the individual operations
```

<a id="sym-1098034"></a>

## UE::Sequencer::FKeyOperation::ApplyDefault

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 75 · prototype

```
void UE::Sequencer::FKeyOperation::ApplyDefault(FFrameNumber InKeyTime,ISequencer & InSequencer,TArray<FAddKeyResult> * OutResults=nullptr) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093175)

Комментарий исходника

```
Apply this operation

@param InKeyTime      The time at which to add keys
@param InSequencer    The current sequencer instance that is adding the keys
@param OutResults     The key handles that were added with this operation
```

<a id="sym-1098035"></a>

## UE::Sequencer::FKeyOperation::ApplyOperations

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 85 · prototype

```
void UE::Sequencer::FKeyOperation::ApplyOperations(FFrameNumber InKeyTime,TArrayView<const FKeySectionOperation> InOperations,const FGuid & ObjectBindingID,ISequencer & InSequencer,TArray<FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093177)

Комментарий исходника

```
Apply a specific set of section operations

@param InKeyTime      The time at which to add keys
@param InOperations   The operations to apply
@param InSequencer    The current sequencer instance that is adding the keys
@param OutResults     The key handles that were added with this operation
```

<a id="sym-1098036"></a>

## UE::Sequencer::FKeyOperation::Populate

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 99 · prototype

```
void UE::Sequencer::FKeyOperation::Populate(UMovieSceneTrack * InTrack,TSharedPtr<ISequencerSection> InSection,TSharedPtr<IKeyArea> InKeyArea)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093178)

Комментарий исходника

```
Populate this operation with a specific track, section and channel.
@note This channel may or may not be used for the final operation depending on the result of ChooseOperation()

@param InTrack        The track object that owns the section. WARNING: Must relate to this operation's track editor.
@param InSection      The section interface for the section to add keys to
@param InKeyArea      They key area relating to the channel to key
```

<a id="sym-1098037"></a>

## UE::Sequencer::FKeyOperation::InitializeOperation

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 107 · prototype

```
void UE::Sequencer::FKeyOperation::InitializeOperation(FFrameNumber InKeyTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093174)

Комментарий исходника

```
Called before this operation is applied - intializes the sections and adds them to the transaction buffer

@param InKeyTime      The time that keys will be added at
```

<a id="sym-1098038"></a>

## UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations

Source/Editor/Sequencer/Public/SequencerKeyParams.h, строка 114 · prototype

```
void UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations(UMovieSceneTrack * Track,FFrameNumber KeyTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093179)

<a id="sym-1098039"></a>

## UMovieSceneKeyStructType::UMovieSceneKeyStructType

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 44 · prototype

```
UE_API UMovieSceneKeyStructType::UMovieSceneKeyStructType(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093183)

<a id="sym-1098040"></a>

## UMovieSceneKeyStructType::InitializeStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 46 · prototype

```
UE_API void UMovieSceneKeyStructType::InitializeStruct(void * InDest,int32 ArrayDim) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093184)

<a id="sym-1098041"></a>

## UMovieSceneKeyStructType::DestroyStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 47 · prototype

```
UE_API void UMovieSceneKeyStructType::DestroyStruct(void * Dest,int32 ArrayDim) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093185)

<a id="sym-1098042"></a>

## UMovieSceneKeyStructType::IsComplete

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 52 · function

```
bool UMovieSceneKeyStructType::IsComplete() const
```

AST · строки 52–55

```
54 Возвращает SourceValuesProperty.Get() && SourceTimesProperty.Get() && DestValueProperty.Get() && DestTimeProperty.Get()
```

<a id="sym-1098043"></a>

## FSequencerKeyStructGenerator::Get

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 87 · prototype

```
UE_API FSequencerKeyStructGenerator & FSequencerKeyStructGenerator::Get()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093186)

Комментарий исходника

```
Access the singlton instance of this class
```

<a id="sym-1098044"></a>

## FSequencerKeyStructGenerator::AllocateNewKeyStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 93 · prototype

```
UE_API UMovieSceneKeyStructType * FSequencerKeyStructGenerator::AllocateNewKeyStruct()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093187)

Комментарий исходника

```
Allocate a brand new, empty key struct type. Must be fully completed and finalized with FinalizeNewKeyStruct
```

<a id="sym-1098045"></a>

## FSequencerKeyStructGenerator::AllocateNewKeyStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 99 · prototype

```
UE_API UMovieSceneKeyStructType * FSequencerKeyStructGenerator::AllocateNewKeyStruct(UScriptStruct * ChannelType)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093188)

Комментарий исходника

```
Allocate a brand new, key struct type, automatically discovering time/value properties from property meta-data. Must be finalized with FinalizeNewKeyStruct
```

<a id="sym-1098046"></a>

## FSequencerKeyStructGenerator::FinalizeNewKeyStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 105 · prototype

```
UE_API void FSequencerKeyStructGenerator::FinalizeNewKeyStruct(UMovieSceneKeyStructType * InStruct)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093190)

Комментарий исходника

```
Finalize the specified struct type by prepending a time property and linking the struct
```

<a id="sym-1098047"></a>

## FSequencerKeyStructGenerator::FindArrayPropertyWithTag

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 111 · prototype

```
UE_API FArrayProperty * FSequencerKeyStructGenerator::FindArrayPropertyWithTag(UScriptStruct * ChannelStruct,FName MetaDataTag)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093194)

Комментарий исходника

```
Helper function to locate an array property with the specified meta-data tag
```

<a id="sym-1098048"></a>

## FSequencerKeyStructGenerator::AddGeneratedStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 122 · prototype

```
UE_API void FSequencerKeyStructGenerator::AddGeneratedStruct(FName InstancedStructName,UMovieSceneKeyStructType * Struct)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093192)

Комментарий исходника

```
Add the specified struct to this manager with the specified unique name, explicitly keeping it alive through AddReferencedObjects.

@param InstancedStructName       A unique name to associate with this struct, potentially for later retrieval. May include a specific property postfix such as an object or enum type for dynamic channels.
@param GeneratedStruct           The generated struct to associate with the name
```

<a id="sym-1098049"></a>

## FSequencerKeyStructGenerator::FindGeneratedStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 131 · prototype

```
UE_API UMovieSceneKeyStructType * FSequencerKeyStructGenerator::FindGeneratedStruct(FName InstancedStructName)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093193)

Комментарий исходника

```
Attempt to locate an existing struct type with the specified name

@param InstancedStructName       The unique name to look for
@return A generated struct that was added with the specified name, or nullptr if one does not exist.
```

<a id="sym-1098050"></a>

## FSequencerKeyStructGenerator::DefaultInstanceGeneratedStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 140 · prototype

```
UE_API UMovieSceneKeyStructType * FSequencerKeyStructGenerator::DefaultInstanceGeneratedStruct(UScriptStruct * ChannelType)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093189)

Комментарий исходника

```
Create a new generated key struct by reflecting array properties with 'KeyTimes' and 'KeyValues' meta-data

@param ChannelType     The struct type of the channel (normally retrieved through ::StaticStruct())
@return A valid pointer to a UMovieSceneKeyStructType struct type, or nullptr if one could not be found or allocated
```

<a id="sym-1098051"></a>

## FSequencerKeyStructGenerator::CreateKeyStructInstance

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 153 · prototype

```
TSharedPtr<FStructOnScope> FSequencerKeyStructGenerator::CreateKeyStructInstance(const TMovieSceneChannelHandle<ChannelType> & ChannelHandle,FKeyHandle InHandle)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098060)

Комментарий исходника

```
Create a new struct instance using the specified channel and key handles

@note: Specific generation logic may be implemented by overloading the following free-function for your channel type:
UMovieSceneKeyStructType* InstanceGeneratedStruct(ChannelType* Channel, FSequencerKeyStructGenerator* Generator)

@return An instance of a key struct for use on an edit UI, or nullptr if no valid one could be generated.
```

<a id="sym-1098052"></a>

## FSequencerKeyStructGenerator::FSequencerKeyStructGenerator

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 160 · function

```
FSequencerKeyStructGenerator::FSequencerKeyStructGenerator()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1098053"></a>

## FSequencerKeyStructGenerator::~FSequencerKeyStructGenerator

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 161 · prototype

```
FSequencerKeyStructGenerator::~FSequencerKeyStructGenerator()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1098054"></a>

## FSequencerKeyStructGenerator::CreateInitialStructInstance

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 166 · prototype

```
UE_API TSharedPtr<FStructOnScope> FSequencerKeyStructGenerator::CreateInitialStructInstance(const void * SourceChannel,UMovieSceneKeyStructType * GeneratedStructType,int32 InitialKeyIndex)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093195)

Комментарий исходника

```
Create a new struct instance populated with the time and value for the specified key index, but no OnPropertyChangedEvent initialized.
```

<a id="sym-1098055"></a>

## FSequencerKeyStructGenerator::AddReferencedObjects

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 171 · prototype

```
UE_API void FSequencerKeyStructGenerator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093191)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-1098056"></a>

## FSequencerKeyStructGenerator::GetReferencerName

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 172 · function

```
FString FSequencerKeyStructGenerator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSequencerKeyStructGenerator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает TEXT("FSequencerKeyStructGenerator")
```

<a id="sym-1098057"></a>

## FSequencerKeyStructGenerator::CopyInstanceToKey

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 181 · prototype

```
void FSequencerKeyStructGenerator::CopyInstanceToKey(const TMovieSceneChannelHandle<ChannelType> & DestChannelHandle,FKeyHandle DestHandle,FStructOnScope * SourceInstance)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098062)

Комментарий исходника

```
Applies reflected values from the key struct instance back into the channel, called on user-interaction with the edit instance
```

<a id="sym-1098058"></a>

## InstanceGeneratedStruct

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 191 · function

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(void * Channel,FSequencerKeyStructGenerator * Generator)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 191–194

```
193 Возвращает nullptr
```

<a id="sym-1098059"></a>

## PostConstructKeyInstance

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 201 · function

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<ChannelType> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

AST · строки 201–221

```
203 Объявляет — ChannelType* Channel = ChannelHandle.Get();
204 Если (Channel)
206   Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<const UMovieSceneKeyStructType>(Struct->GetStruct());
207   Объявляет — void* StructPtr = Struct->GetStructMemory();
209   Объявляет — const int32 InitialKeyIndex = Channel->GetData().GetIndex(InHandle);
212   Если (InitialKeyIndex != INDEX_NONE)
214     Объявляет — const uint8* SrcValueData = GeneratedStructType->SourceValuesProperty->ContainerPtrToValuePtr<uint8>(Channel);
215     Объявляет — uint8* DestValueData = GeneratedStructType->DestValueProperty->ContainerPtrToValuePtr<uint8>(StructPtr);
217     Объявляет — FScriptArrayHelper SourceValuesArray(GeneratedStructType->SourceValuesProperty.Get(), SrcValueData);
218     Вызывает GeneratedStructType->SourceValuesProperty->Inner->CopyCompleteValue(DestValueData, SourceValuesArray.GetRawPtr(InitialKeyIndex))
```

<a id="sym-1098060"></a>

## FSequencerKeyStructGenerator::CreateKeyStructInstance

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 224 · function

```
TSharedPtr<FStructOnScope> FSequencerKeyStructGenerator::CreateKeyStructInstance(const TMovieSceneChannelHandle<ChannelType> & ChannelHandle,FKeyHandle InHandle)
```

AST · строки 224–258

```
226 Объявляет — ChannelType* Channel = ChannelHandle.Get();
227 Если (Channel)
229   Объявляет — const int32 KeyIndex = Channel->GetData().GetIndex(InHandle);
230   Если (KeyIndex != INDEX_NONE)
232     Объявляет — UMovieSceneKeyStructType* GeneratedStructType = InstanceGeneratedStruct(Channel, this);
233     Если (!GeneratedStructType)
235       Записывает в GeneratedStructType значение DefaultInstanceGeneratedStruct(ChannelType::StaticStruct())
238     Если (GeneratedStructType && GeneratedStructType->IsComplete())
240       Объявляет — TSharedPtr<FStructOnScope> StructInstance = CreateInitialStructInstance(Channel, GeneratedStructType, KeyIndex);
242       Объявляет — auto CopyInstanceToKeyLambda = [ChannelHandle, InHandle, StructPtr = StructInstance.Get()](const FPropertyChangedEvent&) { FSequencerKeyStructGenerator::CopyInstanceToKey(ChannelHandle, InHandle, StructPtr); };
247       Объявляет — FGeneratedMovieSceneKeyStruct* KeyStruct = reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(StructInstance->GetStructMemory());
248       Записывает в KeyStruct->OnPropertyChangedEvent значение CopyInstanceToKeyLambda
250       Вызывает PostConstructKeyInstance(ChannelHandle, InHandle, StructInstance.Get())
252       Возвращает StructInstance
257 Возвращает nullptr
```

<a id="sym-1098061"></a>

## FSequencerKeyStructGenerator::CreateKeyStructInstance::__anondb0ba5b90102

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 243 · function

```
FSequencerKeyStructGenerator::CreateKeyStructInstance::__anondb0ba5b90102(const FPropertyChangedEvent&)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [ChannelHandle, InHandle, StructPtr = StructInstance.Get()]
244 Вызывает FSequencerKeyStructGenerator::CopyInstanceToKey(ChannelHandle, InHandle, StructPtr)
```

<a id="sym-1098062"></a>

## FSequencerKeyStructGenerator::CopyInstanceToKey

Source/Editor/Sequencer/Public/SequencerKeyStructGenerator.h, строка 261 · function

```
void FSequencerKeyStructGenerator::CopyInstanceToKey(const TMovieSceneChannelHandle<ChannelType> & DestChannelHandle,FKeyHandle DestHandle,FStructOnScope * SourceInstance)
```

AST · строки 261–287

```
263 Объявляет — ChannelType* DestinationChannel = DestChannelHandle.Get();
264 Если (DestinationChannel)
266   Объявляет — const int32 KeyIndex = DestinationChannel->GetData().GetIndex(DestHandle);
267   Если (KeyIndex != INDEX_NONE)
269     Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<UMovieSceneKeyStructType>(SourceInstance->GetStruct());
273     Объявляет — uint8* DestValueData = GeneratedStructType->SourceValuesProperty->ContainerPtrToValuePtr<uint8>(DestinationChannel);
274     Объявляет — const uint8* SrcValueData = GeneratedStructType->DestValueProperty->ContainerPtrToValuePtr<uint8>(SourceInstance->GetStructMemory());
276     Объявляет — FScriptArrayHelper SourceValuesArray(GeneratedStructType->SourceValuesProperty.Get(), DestValueData);
277     Вызывает GeneratedStructType->DestValueProperty->CopyCompleteValue(SourceValuesArray.GetRawPtr(KeyIndex), SrcValueData)
282     Объявляет — FFrameNumber SrcTimeData = *GeneratedStructType->DestTimeProperty->ContainerPtrToValuePtr<FFrameNumber>(SourceInstance->GetStructMemory());
283     Вызывает DestinationChannel->SetKeyTime(DestHandle, SrcTimeData)
```

<a id="sym-1098063"></a>

## UE::Sequencer::FSequencerObjectBindingDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Sequencer/Public/SequencerObjectBindingDragDropOp.h, строка 20 · prototype

```
UE::Sequencer::FSequencerObjectBindingDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSequencerObjectBindingDragDropOp,FOutlinerViewModelDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1098064"></a>

## UE::Sequencer::FSequencerObjectBindingDragDropOp::GetDraggedRebindableBindings

Source/Editor/Sequencer/Public/SequencerObjectBindingDragDropOp.h, строка 23 · prototype

```
TArray<UE::MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerObjectBindingDragDropOp::GetDraggedRebindableBindings() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1098065"></a>

## FSequencerSectionPainter::UE_NONCOPYABLE

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 45 · prototype

```
FSequencerSectionPainter::UE_NONCOPYABLE(FSequencerSectionPainter)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1098066"></a>

## FSequencerSectionPainter::~FSequencerSectionPainter

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 51 · prototype

```
UE_API FSequencerSectionPainter::~FSequencerSectionPainter()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093428)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1098067"></a>

## FSequencerSectionPainter::PaintSectionBackground

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 54 · prototype

```
int32 FSequencerSectionPainter::PaintSectionBackground(const FLinearColor & Tint)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1098068"></a>

## FSequencerSectionPainter::PaintSectionBackground

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 57 · prototype

```
UE_API int32 FSequencerSectionPainter::PaintSectionBackground()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093429)

Комментарий исходника

```
Paint the section background with the tint stored on the track
```

<a id="sym-1098069"></a>

## FSequencerSectionPainter::GetTrack

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 60 · prototype

```
UE_API UMovieSceneTrack * FSequencerSectionPainter::GetTrack() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093430)

Комментарий исходника

```
Get the track that this painter is painting sections for
```

<a id="sym-1098070"></a>

## FSequencerSectionPainter::GetSectionColor

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 62 · prototype

```
UE_API FLinearColor FSequencerSectionPainter::GetSectionColor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093432)

<a id="sym-1098071"></a>

## FSequencerSectionPainter::BlendColor

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 65 · prototype

```
UE_API FLinearColor FSequencerSectionPainter::BlendColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093431)

Комментарий исходника

```
Blend the specified color with the default track color
```

<a id="sym-1098072"></a>

## FSequencerSectionPainter::GetTimeConverter

Source/Editor/Sequencer/Public/SequencerSectionPainter.h, строка 70 · prototype

```
const FTimeToPixel & FSequencerSectionPainter::GetTimeConverter() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1098073"></a>

## USequencerSettingsContainer::GetOrCreate

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 93 · function

```
T * USequencerSettingsContainer::GetOrCreate(const TCHAR * InName)
```

AST · строки 93–112

```
95 Объявляет — static const TCHAR* SettingsContainerName = TEXT("SequencerSettingsContainer");
97 Объявляет — auto* Outer = FindObject<USequencerSettingsContainer>(GetTransientPackage(), SettingsContainerName);
98 Если (!Outer)
100   Записывает в Outer значение NewObject<USequencerSettingsContainer>(GetTransientPackage(), USequencerSettingsContainer::StaticClass(), SettingsContainerName)
101   Вызывает Outer->AddToRoot()
104 Объявляет — T* Inst = FindObject<T>( Outer, InName );
105 Если (!Inst)
107   Записывает в Inst значение NewObject<T>( Outer, T::StaticClass(), InName )
108   Вызывает Inst->LoadConfig()
111 Возвращает Inst
```

<a id="sym-1098074"></a>

## FColumnVisibilitySetting::operator ==

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 127 · function

```
bool FColumnVisibilitySetting::operator ==(const FColumnVisibilitySetting & Other) const
```

AST · строки 127–130

```
129 Возвращает ColumnName == Other.ColumnName && bIsVisible == Other.bIsVisible
```

<a id="sym-1098075"></a>

## FColumnVisibilitySetting::FColumnVisibilitySetting

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 132 · function

```
FColumnVisibilitySetting::FColumnVisibilitySetting(FName InColumnName,bool InbIsVisible)
```

AST · строки 132–135

```
133 Инициализирует — : ColumnName(InColumnName) , bIsVisible(InbIsVisible)
135 Пустое тело функции.
```

<a id="sym-1098076"></a>

## FColumnVisibilitySetting::FColumnVisibilitySetting

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 137 · function

```
FColumnVisibilitySetting::FColumnVisibilitySetting()
```

AST · строки 137–140

```
138 Инициализирует — : ColumnName(NAME_None) , bIsVisible(false)
140 Пустое тело функции.
```

<a id="sym-1098077"></a>

## USequencerSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 151 · prototype

```
USequencerSettings::DECLARE_MULTICAST_DELEGATE(FOnEvaluateSubSequencesInIsolationChanged)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEvaluateSubSequencesInIsolationChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1098078"></a>

## USequencerSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 152 · prototype

```
USequencerSettings::DECLARE_MULTICAST_DELEGATE(FOnShowSelectedNodesOnlyChanged)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnShowSelectedNodesOnlyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1098079"></a>

## USequencerSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 153 · prototype

```
USequencerSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAllowEditsModeChanged,EAllowEditsMode)
```

Явное объявление · строки 153–153

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAllowEditsModeChanged,EAllowEditsMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098080"></a>

## USequencerSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 154 · prototype

```
USequencerSettings::DECLARE_MULTICAST_DELEGATE(FOnLoopStateChanged)
```

Явное объявление · строки 154–154

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoopStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1098081"></a>

## USequencerSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 155 · prototype

```
USequencerSettings::DECLARE_MULTICAST_DELEGATE(FOnTimeDisplayFormatChanged)
```

Явное объявление · строки 155–155

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimeDisplayFormatChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1098082"></a>

## USequencerSettings::GetAutoChangeMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 158 · prototype

```
UE_API EAutoChangeMode USequencerSettings::GetAutoChangeMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093483)

Комментарий исходника

```
Gets the current auto change mode.
```

<a id="sym-1098083"></a>

## USequencerSettings::SetAutoChangeMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 160 · prototype

```
UE_API void USequencerSettings::SetAutoChangeMode(EAutoChangeMode AutoChangeMode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093484)

Комментарий исходника

```
Sets the current auto change mode.
```

<a id="sym-1098084"></a>

## USequencerSettings::GetAllowEditsMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 163 · prototype

```
UE_API EAllowEditsMode USequencerSettings::GetAllowEditsMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093485)

Комментарий исходника

```
Gets the current allow edits mode.
```

<a id="sym-1098085"></a>

## USequencerSettings::SetAllowEditsMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 165 · prototype

```
UE_API void USequencerSettings::SetAllowEditsMode(EAllowEditsMode AllowEditsMode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093486)

Комментарий исходника

```
Sets the current auto-key mode.
```

<a id="sym-1098086"></a>

## USequencerSettings::GetOnAllowEditsModeChanged

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 167 · function

```
FOnAllowEditsModeChanged & USequencerSettings::GetOnAllowEditsModeChanged()
```

Границы Ctags · строки 167–167

```
167 Возвращает OnAllowEditsModeChangedEvent
```

<a id="sym-1098087"></a>

## USequencerSettings::GetKeyGroupMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 170 · prototype

```
UE_API EKeyGroupMode USequencerSettings::GetKeyGroupMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093487)

Комментарий исходника

```
Returns what channels will get keyed when one channel changes
```

<a id="sym-1098088"></a>

## USequencerSettings::SetKeyGroupMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 172 · prototype

```
UE_API void USequencerSettings::SetKeyGroupMode(EKeyGroupMode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093488)

Комментарий исходника

```
Sets which channels are keyed when a channel is keyed
```

<a id="sym-1098089"></a>

## USequencerSettings::GetKeyInterpolation

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 175 · prototype

```
UE_API EMovieSceneKeyInterpolation USequencerSettings::GetKeyInterpolation() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093489)

Комментарий исходника

```
Get the initial Interpolation type for newly created keyframes if the channel does not already have keyframes
```

<a id="sym-1098090"></a>

## USequencerSettings::SetKeyInterpolation

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 177 · prototype

```
UE_API void USequencerSettings::SetKeyInterpolation(EMovieSceneKeyInterpolation InKeyInterpolation)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093490)

Комментарий исходника

```
Sets initial key interpolation for creating new keys on empty channels
```

<a id="sym-1098091"></a>

## USequencerSettings::GetSpawnPosition

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 180 · prototype

```
UE_API ESequencerSpawnPosition USequencerSettings::GetSpawnPosition() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093491)

Комментарий исходника

```
Get initial spawn position.
```

<a id="sym-1098092"></a>

## USequencerSettings::SetSpawnPosition

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 182 · prototype

```
UE_API void USequencerSettings::SetSpawnPosition(ESequencerSpawnPosition InSpawnPosition)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093492)

Комментарий исходника

```
Set initial spawn position.
```

<a id="sym-1098093"></a>

## USequencerSettings::GetCreateSpawnableCameras

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 185 · prototype

```
UE_API bool USequencerSettings::GetCreateSpawnableCameras() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093493)

Комментарий исходника

```
Get whether to create spawnable cameras.
```

<a id="sym-1098094"></a>

## USequencerSettings::SetCreateSpawnableCameras

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 187 · prototype

```
UE_API void USequencerSettings::SetCreateSpawnableCameras(bool bInCreateSpawnableCameras)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093494)

Комментарий исходника

```
Set whether to create spawnable cameras.
```

<a id="sym-1098095"></a>

## USequencerSettings::GetShowRangeSlider

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 190 · prototype

```
UE_API bool USequencerSettings::GetShowRangeSlider() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093495)

Комментарий исходника

```
Gets whether or not to show the time range slider.
```

<a id="sym-1098096"></a>

## USequencerSettings::SetShowRangeSlider

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 192 · prototype

```
UE_API void USequencerSettings::SetShowRangeSlider(bool InbShowRangeSlider)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093496)

Комментарий исходника

```
Sets whether or not to show the time range slider.
```

<a id="sym-1098097"></a>

## USequencerSettings::GetShowBottomTimeSlider

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 195 · prototype

```
UE_API bool USequencerSettings::GetShowBottomTimeSlider() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093497)

Комментарий исходника

```
Gets whether or not to show the bottom time slider.
```

<a id="sym-1098098"></a>

## USequencerSettings::SetShowBottomTimeSlider

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 197 · prototype

```
UE_API void USequencerSettings::SetShowBottomTimeSlider(const bool bInbShow)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093498)

Комментарий исходника

```
Sets whether or not to show the bottom time slider.
```

<a id="sym-1098099"></a>

## USequencerSettings::GetIsSnapEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 200 · prototype

```
UE_API bool USequencerSettings::GetIsSnapEnabled() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093499)

Комментарий исходника

```
Gets whether or not snapping is enabled.
```

<a id="sym-1098100"></a>

## USequencerSettings::SetIsSnapEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 202 · prototype

```
UE_API void USequencerSettings::SetIsSnapEnabled(bool InbIsSnapEnabled)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093500)

Комментарий исходника

```
Sets whether or not snapping is enabled.
```

<a id="sym-1098101"></a>

## USequencerSettings::GetSnapKeyTimesToElements

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 205 · prototype

```
UE_API bool USequencerSettings::GetSnapKeyTimesToElements() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093501)

Комментарий исходника

```
Gets whether or not to snap keys to other elements.
```

<a id="sym-1098102"></a>

## USequencerSettings::SetSnapKeyTimesToElements

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 207 · prototype

```
UE_API void USequencerSettings::SetSnapKeyTimesToElements(bool InbSnapKeyTimesToElements)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093502)

Комментарий исходника

```
Sets whether or not to snap keys to other elements.
```

<a id="sym-1098103"></a>

## USequencerSettings::GetSnapSectionTimesToElements

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 210 · prototype

```
UE_API bool USequencerSettings::GetSnapSectionTimesToElements() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093505)

Комментарий исходника

```
Gets whether or not to snap sections to other elements.
```

<a id="sym-1098104"></a>

## USequencerSettings::SetSnapSectionTimesToElements

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 212 · prototype

```
UE_API void USequencerSettings::SetSnapSectionTimesToElements(bool InbSnapSectionTimesToElements)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093506)

Комментарий исходника

```
sets whether or not to snap sections to other elements.
```

<a id="sym-1098105"></a>

## USequencerSettings::GetSnapPlayTimeToKeys

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 215 · prototype

```
UE_API bool USequencerSettings::GetSnapPlayTimeToKeys() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093507)

Комментарий исходника

```
Gets whether or not to snap the play time to keys while scrubbing.
```

<a id="sym-1098106"></a>

## USequencerSettings::SetSnapPlayTimeToKeys

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 217 · prototype

```
UE_API void USequencerSettings::SetSnapPlayTimeToKeys(bool InbSnapPlayTimeToKeys)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093508)

Комментарий исходника

```
Sets whether or not to snap the play time to keys while scrubbing.
```

<a id="sym-1098107"></a>

## USequencerSettings::GetSnapPlayTimeToSections

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 220 · prototype

```
UE_API bool USequencerSettings::GetSnapPlayTimeToSections() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093509)

Комментарий исходника

```
Gets whether or not to snap the play time to section bounds while scrubbing.
```

<a id="sym-1098108"></a>

## USequencerSettings::SetSnapPlayTimeToSections

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 222 · prototype

```
UE_API void USequencerSettings::SetSnapPlayTimeToSections(bool InbSnapPlayTimeToSections)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093510)

Комментарий исходника

```
Sets whether or not to snap the play time to section bounds while scrubbing.
```

<a id="sym-1098109"></a>

## USequencerSettings::GetSnapPlayTimeToMarkers

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 225 · prototype

```
UE_API bool USequencerSettings::GetSnapPlayTimeToMarkers() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093511)

Комментарий исходника

```
Gets whether or not to snap the play time to markers while scrubbing.
```

<a id="sym-1098110"></a>

## USequencerSettings::SetSnapPlayTimeToMarkers

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 227 · prototype

```
UE_API void USequencerSettings::SetSnapPlayTimeToMarkers(bool InbSnapPlayTimeToMarkers)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093512)

Комментарий исходника

```
Sets whether or not to snap the play time to markers while scrubbing.
```

<a id="sym-1098111"></a>

## USequencerSettings::GetSnapPlayTimeToPressedKey

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 230 · prototype

```
UE_API bool USequencerSettings::GetSnapPlayTimeToPressedKey() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093513)

Комментарий исходника

```
Gets whether or not to snap the play time to the pressed key.
```

<a id="sym-1098112"></a>

## USequencerSettings::SetSnapPlayTimeToPressedKey

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 232 · prototype

```
UE_API void USequencerSettings::SetSnapPlayTimeToPressedKey(bool InbSnapPlayTimeToPressedKey)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093514)

Комментарий исходника

```
Sets whether or not to snap the play time to the pressed key.
```

<a id="sym-1098113"></a>

## USequencerSettings::GetSnapPlayTimeToDraggedKey

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 235 · prototype

```
UE_API bool USequencerSettings::GetSnapPlayTimeToDraggedKey() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093515)

Комментарий исходника

```
Gets whether or not to snap the play time to the dragged key.
```

<a id="sym-1098114"></a>

## USequencerSettings::SetSnapPlayTimeToDraggedKey

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 237 · prototype

```
UE_API void USequencerSettings::SetSnapPlayTimeToDraggedKey(bool InbSnapPlayTimeToDraggedKey)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093516)

Комментарий исходника

```
Sets whether or not to snap the play time to the dragged key.
```

<a id="sym-1098115"></a>

## USequencerSettings::GetCurveValueSnapInterval

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 240 · prototype

```
UE_API float USequencerSettings::GetCurveValueSnapInterval() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093517)

Комментарий исходника

```
Gets the snapping interval for curve values.
```

<a id="sym-1098116"></a>

## USequencerSettings::SetCurveValueSnapInterval

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 242 · prototype

```
UE_API void USequencerSettings::SetCurveValueSnapInterval(float InCurveValueSnapInterval)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093518)

Комментарий исходника

```
Sets the snapping interval for curve values.
```

<a id="sym-1098117"></a>

## USequencerSettings::GetForceWholeFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 245 · prototype

```
UE_API bool USequencerSettings::GetForceWholeFrames() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093523)

Комментарий исходника

```
Gets whether or not to snap keys/sections/playhead to the interval which forces whole frames
```

<a id="sym-1098118"></a>

## USequencerSettings::SetForceWholeFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 247 · prototype

```
UE_API void USequencerSettings::SetForceWholeFrames(bool bInForceWholeFrames)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093524)

Комментарий исходника

```
Sets whether or not to snap keys/sections/playhead to the interval which forces whole frames
```

<a id="sym-1098119"></a>

## USequencerSettings::GetGridSpacing

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 250 · prototype

```
UE_API TOptional<float> USequencerSettings::GetGridSpacing() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093519)

Комментарий исходника

```
Gets the state for spacing between grid lines
```

<a id="sym-1098120"></a>

## USequencerSettings::SetGridSpacing

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 252 · prototype

```
UE_API void USequencerSettings::SetGridSpacing(TOptional<float> InGridSpacing)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093520)

Комментарий исходника

```
Sets the grid line spacing state
```

<a id="sym-1098121"></a>

## USequencerSettings::GetSnapCurveValueToInterval

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 255 · prototype

```
UE_API bool USequencerSettings::GetSnapCurveValueToInterval() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093521)

Комментарий исходника

```
Gets whether or not to snap curve values to the interval.
```

<a id="sym-1098122"></a>

## USequencerSettings::SetSnapCurveValueToInterval

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 257 · prototype

```
UE_API void USequencerSettings::SetSnapCurveValueToInterval(bool InbSnapCurveValueToInterval)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093522)

Комментарий исходника

```
Sets whether or not to snap curve values to the interval.
```

<a id="sym-1098123"></a>

## USequencerSettings::GetShowSelectedNodesOnly

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 260 · prototype

```
UE_API bool USequencerSettings::GetShowSelectedNodesOnly() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093525)

Комментарий исходника

```
Gets whether or not to show selected nodes only.
```

<a id="sym-1098124"></a>

## USequencerSettings::SetShowSelectedNodesOnly

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 262 · prototype

```
UE_API void USequencerSettings::SetShowSelectedNodesOnly(bool Visible)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093526)

Комментарий исходника

```
Sets whether or not to show selected nodes only.
```

<a id="sym-1098125"></a>

## USequencerSettings::GetOnShowSelectedNodesOnlyChanged

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 263 · function

```
FOnShowSelectedNodesOnlyChanged & USequencerSettings::GetOnShowSelectedNodesOnlyChanged()
```

Границы Ctags · строки 263–263

```
263 Возвращает OnShowSelectedNodesOnlyChangedEvent
```

<a id="sym-1098126"></a>

## USequencerSettings::GetLeftMouseDragDoesMarquee

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 266 · prototype

```
UE_API bool USequencerSettings::GetLeftMouseDragDoesMarquee() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093503)

Комментарий исходника

```
Gets whether left mouse drag does marquee select instead of camera orbit and ALT always moves the camera
```

<a id="sym-1098127"></a>

## USequencerSettings::SetLeftMouseDragDoesMarque

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 268 · prototype

```
UE_API void USequencerSettings::SetLeftMouseDragDoesMarque(bool bDoMarque)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093504)

Комментарий исходника

```
Sets whether left mouse drag does marquee select instead of camera orbit and ALT always moves the camera
```

<a id="sym-1098128"></a>

## USequencerSettings::GetZoomPosition

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 271 · prototype

```
UE_API ESequencerZoomPosition USequencerSettings::GetZoomPosition() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093527)

Комментарий исходника

```
Get zoom in/out position (mouse position or current time).
```

<a id="sym-1098129"></a>

## USequencerSettings::SetZoomPosition

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 273 · prototype

```
UE_API void USequencerSettings::SetZoomPosition(ESequencerZoomPosition InZoomPosition)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093528)

Комментарий исходника

```
Set zoom in/out position (mouse position or current time).
```

<a id="sym-1098130"></a>

## USequencerSettings::GetAutoScrollEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 276 · prototype

```
UE_API bool USequencerSettings::GetAutoScrollEnabled() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093529)

Комментарий исходника

```
Gets whether or not auto-scroll is enabled when playing.
```

<a id="sym-1098131"></a>

## USequencerSettings::SetAutoScrollEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 278 · prototype

```
UE_API void USequencerSettings::SetAutoScrollEnabled(bool bInAutoScrollEnabled)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093530)

Комментарий исходника

```
Sets whether or not auto-scroll is enabled when playing.
```

<a id="sym-1098132"></a>

## USequencerSettings::GetScrubTimeStartFromCursor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 281 · prototype

```
UE_API bool USequencerSettings::GetScrubTimeStartFromCursor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093531)

Комментарий исходника

```
Gets whether or not scrubbing time hot key starts from cursor.
```

<a id="sym-1098133"></a>

## USequencerSettings::SetScrubTimeStartFromCursor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 283 · prototype

```
UE_API void USequencerSettings::SetScrubTimeStartFromCursor(bool bInValue)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093532)

Комментарий исходника

```
Sets whether or not scrubing time hot key starts from cursor.
```

<a id="sym-1098134"></a>

## USequencerSettings::GetStopPlayingWhenJumpingToStartOrEnd

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 286 · prototype

```
UE_API bool USequencerSettings::GetStopPlayingWhenJumpingToStartOrEnd() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093533)

Комментарий исходника

```
Gets whether or not we stop playing when jumping to start or end.
```

<a id="sym-1098135"></a>

## USequencerSettings::SetStopPlayingWhenJumpingToStartOrEnd

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 289 · prototype

```
UE_API void USequencerSettings::SetStopPlayingWhenJumpingToStartOrEnd(bool bInValue)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093534)

Комментарий исходника

```
Sets whether or not we stop playing when jumping to start or end.
```

<a id="sym-1098136"></a>

## USequencerSettings::GetLinkCurveEditorTimeRange

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 292 · prototype

```
UE_API bool USequencerSettings::GetLinkCurveEditorTimeRange() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093545)

Комментарий исходника

```
Gets whether or not to link the curve editor time range.
```

<a id="sym-1098137"></a>

## USequencerSettings::SetLinkCurveEditorTimeRange

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 294 · prototype

```
UE_API void USequencerSettings::SetLinkCurveEditorTimeRange(bool InbLinkCurveEditorTimeRange)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093546)

Комментарий исходника

```
Sets whether or not to link the curve editor time range.
```

<a id="sym-1098138"></a>

## USequencerSettings::GetLinkFiltersWithCurveEditor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 298 · prototype

```
UE_API bool USequencerSettings::GetLinkFiltersWithCurveEditor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093547)

Комментарий исходника

```
Gets whether or not to link sequence filters with the curve editor tree
```

<a id="sym-1098139"></a>

## USequencerSettings::SetLinkFiltersWithCurveEditor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 301 · prototype

```
UE_API void USequencerSettings::SetLinkFiltersWithCurveEditor(bool bInLinkFiltersWithCurveEditor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093548)

Комментарий исходника

```
Sets whether or not to link sequence filters with the curve editor tree
```

<a id="sym-1098140"></a>

## USequencerSettings::ShouldSyncCurveEditorSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 304 · function

```
bool USequencerSettings::ShouldSyncCurveEditorSelection() const
```

AST · строки 304–304

```
304 Возвращает bSynchronizeCurveEditorSelection
```

<a id="sym-1098141"></a>

## USequencerSettings::SyncCurveEditorSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 306 · prototype

```
UE_API void USequencerSettings::SyncCurveEditorSelection(bool bInSynchronizeCurveEditorSelection)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093549)

Комментарий исходника

```
Assign whether changing the sequencer tree selection will also select the relevant nodes in the curve editor tree if possible
```

<a id="sym-1098142"></a>

## USequencerSettings::ShouldSyncOutlinerSelectionToCurveEditor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 309 · function

```
bool USequencerSettings::ShouldSyncOutlinerSelectionToCurveEditor() const
```

AST · строки 309–309

```
309 Возвращает bSynchronizeOutlinerSelectionToCurveEditor
```

<a id="sym-1098143"></a>

## USequencerSettings::SyncOutlinerSelectionToCurveEditor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 311 · prototype

```
UE_API void USequencerSettings::SyncOutlinerSelectionToCurveEditor(bool bInValue)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093550)

Комментарий исходника

```
Assign whether changing the curve editor tree selection will also select the relevant nodes in the outliner tree.
```

<a id="sym-1098144"></a>

## USequencerSettings::ShouldIsolateToCurveEditorSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 314 · function

```
bool USequencerSettings::ShouldIsolateToCurveEditorSelection() const
```

AST · строки 314–314

```
314 Возвращает bIsolateCurveEditorToSelection
```

<a id="sym-1098145"></a>

## USequencerSettings::IsolateCurveEditorToSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 316 · prototype

```
UE_API void USequencerSettings::IsolateCurveEditorToSelection(bool bInIsolateCurveEditorToSelection)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093551)

Комментарий исходника

```
Assign whether we should filter the curve editor tree to only nodes that are relevant to the current sequencer selection
```

<a id="sym-1098146"></a>

## USequencerSettings::GetCurveEditorVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 319 · function

```
bool USequencerSettings::GetCurveEditorVisible() const
```

AST · строки 319–319

```
319 Возвращает bCurveEditorVisible
```

<a id="sym-1098147"></a>

## USequencerSettings::SetCurveEditorVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 321 · prototype

```
UE_API void USequencerSettings::SetCurveEditorVisible(bool bCurveEditorVisible)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093552)

Комментарий исходника

```
Assign whether we should filter the curve editor tree to only nodes that are relevant to the current sequencer selection
```

<a id="sym-1098148"></a>

## USequencerSettings::GetCurveEditorZoomScaling

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 324 · function

```
const FCurveEditorZoomScaleConfig & USequencerSettings::GetCurveEditorZoomScaling()
```

Границы Ctags · строки 324–324

```
324 Возвращает CurveEditorZoomScaling
```

<a id="sym-1098149"></a>

## USequencerSettings::SetCurveEditorZoomScaling

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 326 · prototype

```
UE_API void USequencerSettings::SetCurveEditorZoomScaling(const FCurveEditorZoomScaleConfig & Value)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093535)

Комментарий исходника

```
Sets the config affecting the zooming behaviour of Sequencer's Curve Editor.
```

<a id="sym-1098150"></a>

## USequencerSettings::GetLoopMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 329 · prototype

```
UE_API ESequencerLoopMode USequencerSettings::GetLoopMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093536)

Комментарий исходника

```
Gets the loop mode.
```

<a id="sym-1098151"></a>

## USequencerSettings::SetLoopMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 331 · prototype

```
UE_API void USequencerSettings::SetLoopMode(ESequencerLoopMode InLoopMode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093537)

Комментарий исходника

```
Sets the loop mode.
```

<a id="sym-1098152"></a>

## USequencerSettings::ShouldResetPlayheadWhenNavigating

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 334 · prototype

```
UE_API bool USequencerSettings::ShouldResetPlayheadWhenNavigating() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093538)

Комментарий исходника

```
@return true if the cursor reset when navigating in and out of subsequences, false otherwise
```

<a id="sym-1098153"></a>

## USequencerSettings::SetResetPlayheadWhenNavigating

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 336 · prototype

```
UE_API void USequencerSettings::SetResetPlayheadWhenNavigating(bool bInResetPlayheadWhenNavigating)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093539)

Комментарий исходника

```
Set whether or not the cursor should be reset when navigating in and out of subsequences
```

<a id="sym-1098154"></a>

## USequencerSettings::GetPlayheadScrubbingLimit

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 339 · prototype

```
UE_API ESequencerPlayheadScrubbingLimit USequencerSettings::GetPlayheadScrubbingLimit() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093540)

Комментарий исходника

```
@return the limit that the playhead should be restricted to when scrubbing
```

<a id="sym-1098155"></a>

## USequencerSettings::SetPlayheadScrubbingLimit

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 341 · prototype

```
UE_API void USequencerSettings::SetPlayheadScrubbingLimit(ESequencerPlayheadScrubbingLimit InPlayheadScrubbingLimit)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093541)

Комментарий исходника

```
Set the limit that the playhead should be restricted to when scrubbing
```

<a id="sym-1098156"></a>

## USequencerSettings::GetPlayheadScrubbingRange

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 343 · prototype

```
UE_API TRange<FFrameNumber> USequencerSettings::GetPlayheadScrubbingRange(TWeakPtr<ISequencer> InSequencer) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093542)

Комментарий исходника

```
Get the actual frame number range that the playhead should be restricted to when scrubbing
```

<a id="sym-1098157"></a>

## USequencerSettings::ShouldKeepPlayRangeInSectionBounds

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 346 · prototype

```
UE_API bool USequencerSettings::ShouldKeepPlayRangeInSectionBounds() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093543)

Комментарий исходника

```
@return true if the playback range should be synced to the section bounds, false otherwise
```

<a id="sym-1098158"></a>

## USequencerSettings::SetKeepPlayRangeInSectionBounds

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 348 · prototype

```
UE_API void USequencerSettings::SetKeepPlayRangeInSectionBounds(bool bInKeepPlayRangeInSectionBounds)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093544)

Комментарий исходника

```
Set whether or not the playback range should be synced to the section bounds
```

<a id="sym-1098159"></a>

## USequencerSettings::GetZeroPadFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 351 · prototype

```
UE_API uint8 USequencerSettings::GetZeroPadFrames() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093553)

Комментарий исходника

```
Get the number of digits we should zero-pad to when showing frame numbers in sequencer
```

<a id="sym-1098160"></a>

## USequencerSettings::SetZeroPadFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 353 · prototype

```
UE_API void USequencerSettings::SetZeroPadFrames(uint8 InZeroPadFrames)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093554)

Комментарий исходника

```
Set the number of digits we should zero-pad to when showing frame numbers in sequencer
```

<a id="sym-1098161"></a>

## USequencerSettings::GetJumpFrameIncrement

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 356 · prototype

```
UE_API FFrameNumber USequencerSettings::GetJumpFrameIncrement() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093555)

Комментарий исходника

```
Get the number of frames to increment when jumping forwards/backwards
```

<a id="sym-1098162"></a>

## USequencerSettings::SetJumpFrameIncrement

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 358 · prototype

```
UE_API void USequencerSettings::SetJumpFrameIncrement(FFrameNumber InJumpFrameIncrement)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093556)

Комментарий исходника

```
Set the number of frames to increment when jumping forwards/backwards
```

<a id="sym-1098163"></a>

## USequencerSettings::GetTimeWarpDisplayMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 361 · prototype

```
UE_API ESequencerTimeWarpDisplay USequencerSettings::GetTimeWarpDisplayMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093557)

Комментарий исходника

```
Get the time-warp display mode
```

<a id="sym-1098164"></a>

## USequencerSettings::SetTimeWarpDisplayMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 363 · prototype

```
UE_API void USequencerSettings::SetTimeWarpDisplayMode(ESequencerTimeWarpDisplay InTimeWarpDisplay)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093558)

Комментарий исходника

```
Set the time-warp display mode
```

<a id="sym-1098165"></a>

## USequencerSettings::GetShowLayerBars

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 366 · prototype

```
UE_API bool USequencerSettings::GetShowLayerBars() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093559)

Комментарий исходника

```
@return true if showing layer bars
```

<a id="sym-1098166"></a>

## USequencerSettings::SetShowLayerBars

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 368 · prototype

```
UE_API void USequencerSettings::SetShowLayerBars(bool bInShowLayerBars)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093560)

Комментарий исходника

```
Set whether to show layer bars
```

<a id="sym-1098167"></a>

## USequencerSettings::GetShowKeyBars

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 371 · prototype

```
UE_API bool USequencerSettings::GetShowKeyBars() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093561)

Комментарий исходника

```
@return true if showing key bars
```

<a id="sym-1098168"></a>

## USequencerSettings::SetShowKeyBars

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 373 · prototype

```
UE_API void USequencerSettings::SetShowKeyBars(bool bInShowKeyBars)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093562)

Комментарий исходника

```
Set whether to show key bars
```

<a id="sym-1098169"></a>

## USequencerSettings::GetInfiniteKeyAreas

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 376 · prototype

```
UE_API bool USequencerSettings::GetInfiniteKeyAreas() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093563)

Комментарий исходника

```
@return true if key areas are infinite
```

<a id="sym-1098170"></a>

## USequencerSettings::SetInfiniteKeyAreas

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 378 · prototype

```
UE_API void USequencerSettings::SetInfiniteKeyAreas(bool bInInfiniteKeyAreas)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093564)

Комментарий исходника

```
Set whether to show channel colors
```

<a id="sym-1098171"></a>

## USequencerSettings::GetShowChannelColors

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 381 · prototype

```
UE_API bool USequencerSettings::GetShowChannelColors() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093565)

Комментарий исходника

```
@return true if showing channel colors for the key bars
```

<a id="sym-1098172"></a>

## USequencerSettings::SetShowChannelColors

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 383 · prototype

```
UE_API void USequencerSettings::SetShowChannelColors(bool bInShowChannelColors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093566)

Комментарий исходника

```
Set whether to show channel colors for the key bars
```

<a id="sym-1098173"></a>

## USequencerSettings::GetShowInfoButton

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 386 · prototype

```
UE_API bool USequencerSettings::GetShowInfoButton() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093567)

Комментарий исходника

```
@return true if showing the info button in the playback controls
```

<a id="sym-1098174"></a>

## USequencerSettings::SetShowInfoButton

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 388 · prototype

```
UE_API void USequencerSettings::SetShowInfoButton(bool bInShowInfoButton)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093568)

Комментарий исходника

```
Set whether to show the info button in the playback controls
```

<a id="sym-1098175"></a>

## USequencerSettings::GetShowTickLines

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 391 · prototype

```
UE_API bool USequencerSettings::GetShowTickLines() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093569)

Комментарий исходника

```
@return true if showing tick lines
```

<a id="sym-1098176"></a>

## USequencerSettings::SetShowTickLines

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 393 · prototype

```
UE_API void USequencerSettings::SetShowTickLines(bool bInDrawTickLines)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093570)

Комментарий исходника

```
Set whether to show status bar
```

<a id="sym-1098177"></a>

## USequencerSettings::GetShowSequencerToolbar

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 396 · prototype

```
UE_API bool USequencerSettings::GetShowSequencerToolbar() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093571)

Комментарий исходника

```
@return true if showing sequencer toolbar
```

<a id="sym-1098178"></a>

## USequencerSettings::SetShowSequencerToolbar

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 398 · prototype

```
UE_API void USequencerSettings::SetShowSequencerToolbar(bool bInShowSequencerToolbar)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093572)

Комментарий исходника

```
Set whether to show sequencer toolbar bar
```

<a id="sym-1098179"></a>

## USequencerSettings::GetShowMarkedFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 401 · prototype

```
UE_API bool USequencerSettings::GetShowMarkedFrames() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093573)

Комментарий исходника

```
@return true if showing marked frames
```

<a id="sym-1098180"></a>

## USequencerSettings::SetShowMarkedFrames

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 403 · prototype

```
UE_API void USequencerSettings::SetShowMarkedFrames(bool bShowMarkedFrames)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093574)

Комментарий исходника

```
Set whether to show marked frames
```

<a id="sym-1098181"></a>

## USequencerSettings::GetShowScalingAnchors

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 406 · prototype

```
UE_API bool USequencerSettings::GetShowScalingAnchors() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093575)

Комментарий исходника

```
@return true if showing scaling anchors
```

<a id="sym-1098182"></a>

## USequencerSettings::SetShowScalingAnchors

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 408 · prototype

```
UE_API void USequencerSettings::SetShowScalingAnchors(bool bShowScalingAnchors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093576)

Комментарий исходника

```
Set whether to show scaling anchors
```

<a id="sym-1098183"></a>

## USequencerSettings::HasKeyAreaCurveExtents

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 411 · prototype

```
UE_API bool USequencerSettings::HasKeyAreaCurveExtents(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093577)

Комментарий исходника

```
@return Whether the given channel has curve extents
```

<a id="sym-1098184"></a>

## USequencerSettings::RemoveKeyAreaCurveExtents

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 413 · prototype

```
UE_API void USequencerSettings::RemoveKeyAreaCurveExtents(const FString & ChannelName)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093578)

Комментарий исходника

```
@ Remove curve extents for the given channel
```

<a id="sym-1098185"></a>

## USequencerSettings::GetKeyAreaCurveExtents

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 415 · prototype

```
UE_API void USequencerSettings::GetKeyAreaCurveExtents(const FString & ChannelName,double & InMin,double & InMax) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093580)

Комментарий исходника

```
@return Get the key area curve extents for the given channel
```

<a id="sym-1098186"></a>

## USequencerSettings::SetKeyAreaCurveExtents

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 417 · prototype

```
UE_API void USequencerSettings::SetKeyAreaCurveExtents(const FString & ChannelName,double InMin,double InMax)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093579)

Комментарий исходника

```
Set the key area curve extents for the given channel
```

<a id="sym-1098187"></a>

## USequencerSettings::GetKeyAreaHeightWithCurves

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 420 · prototype

```
UE_API float USequencerSettings::GetKeyAreaHeightWithCurves() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093581)

Комментарий исходника

```
@return The key area height when showing curves
```

<a id="sym-1098188"></a>

## USequencerSettings::SetKeyAreaHeightWithCurves

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 422 · prototype

```
UE_API void USequencerSettings::SetKeyAreaHeightWithCurves(float InKeyAreaHeightWithCurves)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093582)

Комментарий исходника

```
Set the key area height when showing curves
```

<a id="sym-1098189"></a>

## USequencerSettings::GetReduceKeysTolerance

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 425 · prototype

```
UE_API float USequencerSettings::GetReduceKeysTolerance() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093583)

Комментарий исходника

```
@return The tolerance to use when reducing keys
```

<a id="sym-1098190"></a>

## USequencerSettings::SetReduceKeysTolerance

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 427 · prototype

```
UE_API void USequencerSettings::SetReduceKeysTolerance(float InReduceKeysTolerance)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093584)

Комментарий исходника

```
Set the tolerance to use when reducing keys
```

<a id="sym-1098191"></a>

## USequencerSettings::GetDeleteKeysWhenTrimming

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 430 · prototype

```
UE_API bool USequencerSettings::GetDeleteKeysWhenTrimming() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093585)

Комментарий исходника

```
@return true if deleting keys that fall beyond the section range when trimming
```

<a id="sym-1098192"></a>

## USequencerSettings::SetDeleteKeysWhenTrimming

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 432 · prototype

```
UE_API void USequencerSettings::SetDeleteKeysWhenTrimming(bool bInDeleteKeysWhenTrimming)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093586)

Комментарий исходника

```
Set whether to delete keys that fall beyond the section range when trimming
```

<a id="sym-1098193"></a>

## USequencerSettings::GetDisableSectionsAfterBaking

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 435 · prototype

```
UE_API bool USequencerSettings::GetDisableSectionsAfterBaking() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093587)

Комментарий исходника

```
@return true if disable sections when baking
```

<a id="sym-1098194"></a>

## USequencerSettings::SetDisableSectionsAfterBaking

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 437 · prototype

```
UE_API void USequencerSettings::SetDisableSectionsAfterBaking(bool bInDisableSectionsAfterBaking)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093588)

Комментарий исходника

```
Set whether to disable sections when baking, as opposed to deleting
```

<a id="sym-1098195"></a>

## USequencerSettings::GetPlaybackRangeStartColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 440 · prototype

```
UE_API FLinearColor USequencerSettings::GetPlaybackRangeStartColor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093589)

Комментарий исходника

```
Set the playback range start color
```

<a id="sym-1098196"></a>

## USequencerSettings::SetPlaybackRangeStartColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 442 · prototype

```
UE_API void USequencerSettings::SetPlaybackRangeStartColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093590)

Комментарий исходника

```
Set the playback range start color
```

<a id="sym-1098197"></a>

## USequencerSettings::GetPlaybackRangeEndColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 445 · prototype

```
UE_API FLinearColor USequencerSettings::GetPlaybackRangeEndColor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093591)

Комментарий исходника

```
Set the playback range end color
```

<a id="sym-1098198"></a>

## USequencerSettings::SetPlaybackRangeEndColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 447 · prototype

```
UE_API void USequencerSettings::SetPlaybackRangeEndColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093592)

Комментарий исходника

```
Set the playback range end color
```

<a id="sym-1098199"></a>

## USequencerSettings::GetMarkedFrameColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 450 · prototype

```
UE_API FLinearColor USequencerSettings::GetMarkedFrameColor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093593)

Комментарий исходника

```
@return the default marked frame color
```

<a id="sym-1098200"></a>

## USequencerSettings::SetMarkedFrameColor

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 452 · prototype

```
UE_API void USequencerSettings::SetMarkedFrameColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093594)

Комментарий исходника

```
Set the default marked frame color
```

<a id="sym-1098201"></a>

## USequencerSettings::GetSectionColorTints

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 455 · prototype

```
UE_API TArray<FColor> USequencerSettings::GetSectionColorTints() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093595)

Комментарий исходника

```
@return the section color tints
```

<a id="sym-1098202"></a>

## USequencerSettings::SetSectionColorTints

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 457 · prototype

```
UE_API void USequencerSettings::SetSectionColorTints(const TArray<FColor> & InSectionColorTints)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093596)

Комментарий исходника

```
Set the section color tints
```

<a id="sym-1098203"></a>

## USequencerSettings::GetSectionColorAlpha

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 460 · prototype

```
UE_API float USequencerSettings::GetSectionColorAlpha() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093597)

Комментарий исходника

```
@return The alpha opacity to use for section background colors
```

<a id="sym-1098204"></a>

## USequencerSettings::SetSectionColorAlpha

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 462 · prototype

```
UE_API void USequencerSettings::SetSectionColorAlpha(const float InAlpha)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093598)

Комментарий исходника

```
Set the alpha opacity to use for section background colors
```

<a id="sym-1098205"></a>

## USequencerSettings::ShouldDrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 465 · prototype

```
UE_API bool USequencerSettings::ShouldDrawHorizontalTrackSeparatorLines() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093599)

Комментарий исходника

```
@return True if horizontal track separator lines should be drawn in the track area
```

<a id="sym-1098206"></a>

## USequencerSettings::SetDrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 467 · prototype

```
UE_API void USequencerSettings::SetDrawHorizontalTrackSeparatorLines(const bool bInDraw)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093600)

Комментарий исходника

```
Set if horizontal track separator lines should be drawn in the track area
```

<a id="sym-1098207"></a>

## USequencerSettings::GetCleanPlaybackMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 470 · prototype

```
UE_API bool USequencerSettings::GetCleanPlaybackMode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093601)

Комментарий исходника

```
@return Whether to playback in clean mode (game view, hide viewport UI)
```

<a id="sym-1098208"></a>

## USequencerSettings::SetCleanPlaybackMode

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 472 · prototype

```
UE_API void USequencerSettings::SetCleanPlaybackMode(bool bInCleanPlaybackMode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093602)

Комментарий исходника

```
Toggle whether to playback in clean mode
```

<a id="sym-1098209"></a>

## USequencerSettings::ShouldActivateRealtimeViewports

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 475 · prototype

```
UE_API bool USequencerSettings::ShouldActivateRealtimeViewports() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093603)

Комментарий исходника

```
@return Whether to activate realtime viewports when in sequencer
```

<a id="sym-1098210"></a>

## USequencerSettings::SetActivateRealtimeViewports

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 477 · prototype

```
UE_API void USequencerSettings::SetActivateRealtimeViewports(bool bInActivateRealtimeViewports)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093604)

Комментарий исходника

```
Toggle whether to allow possession of PIE viewports
```

<a id="sym-1098211"></a>

## USequencerSettings::GetAutoSetTrackDefaults

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 480 · prototype

```
UE_API bool USequencerSettings::GetAutoSetTrackDefaults() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093605)

Комментарий исходника

```
Gets whether or not track defaults will be automatically set when modifying tracks.
```

<a id="sym-1098212"></a>

## USequencerSettings::SetAutoSetTrackDefaults

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 482 · prototype

```
UE_API void USequencerSettings::SetAutoSetTrackDefaults(bool bInAutoSetTrackDefaults)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093606)

Комментарий исходника

```
Sets whether or not track defaults will be automatically set when modifying tracks.
```

<a id="sym-1098213"></a>

## USequencerSettings::ShouldShowDebugVisualization

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 485 · prototype

```
UE_API bool USequencerSettings::ShouldShowDebugVisualization() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093607)

Комментарий исходника

```
@return Whether to show debug vis
```

<a id="sym-1098214"></a>

## USequencerSettings::SetShowDebugVisualization

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 487 · prototype

```
UE_API void USequencerSettings::SetShowDebugVisualization(bool bInShowDebugVisualization)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093608)

Комментарий исходника

```
Toggle whether to show debug vis
```

<a id="sym-1098215"></a>

## USequencerSettings::ShouldEvaluateSubSequencesInIsolation

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 490 · prototype

```
UE_API bool USequencerSettings::ShouldEvaluateSubSequencesInIsolation() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093609)

Комментарий исходника

```
@return Whether to evaluate sub sequences in isolation
```

<a id="sym-1098216"></a>

## USequencerSettings::SetEvaluateSubSequencesInIsolation

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 492 · prototype

```
UE_API void USequencerSettings::SetEvaluateSubSequencesInIsolation(bool bInEvaluateSubSequencesInIsolation)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093610)

Комментарий исходника

```
Set whether to evaluate sub sequences in isolation
```

<a id="sym-1098217"></a>

## USequencerSettings::GetOnEvaluateSubSequencesInIsolationChanged

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 494 · function

```
FOnEvaluateSubSequencesInIsolationChanged & USequencerSettings::GetOnEvaluateSubSequencesInIsolationChanged()
```

Границы Ctags · строки 494–494

```
494 Возвращает OnEvaluateSubSequencesInIsolationChangedEvent
```

<a id="sym-1098218"></a>

## USequencerSettings::ShouldRerunConstructionScripts

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 497 · prototype

```
UE_API bool USequencerSettings::ShouldRerunConstructionScripts() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093611)

Комментарий исходника

```
@return Whether to rerun construction scripts on bound actors every frame
```

<a id="sym-1098219"></a>

## USequencerSettings::SetRerunConstructionScripts

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 499 · prototype

```
UE_API void USequencerSettings::SetRerunConstructionScripts(bool bInRerunConstructionScripts)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093612)

Комментарий исходника

```
Set whether to rerun construction scripts on bound actors every frame
```

<a id="sym-1098220"></a>

## USequencerSettings::SnapTimeToInterval

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 502 · prototype

```
UE_API float USequencerSettings::SnapTimeToInterval(float InTimeValue) const
```

Комментарий исходника

```
Snaps a time value in seconds to the currently selected interval.
```

<a id="sym-1098221"></a>

## USequencerSettings::ShouldShowPrePostRoll

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 505 · prototype

```
UE_API bool USequencerSettings::ShouldShowPrePostRoll() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093613)

Комментарий исходника

```
Check whether to show pre and post roll in sequencer
```

<a id="sym-1098222"></a>

## USequencerSettings::SetShouldShowPrePostRoll

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 507 · prototype

```
UE_API void USequencerSettings::SetShouldShowPrePostRoll(bool bInVisualizePreAndPostRoll)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093614)

Комментарий исходника

```
Toggle whether to show pre and post roll in sequencer
```

<a id="sym-1098223"></a>

## USequencerSettings::ShouldCompileDirectorOnEvaluate

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 510 · prototype

```
UE_API bool USequencerSettings::ShouldCompileDirectorOnEvaluate() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093615)

Комментарий исходника

```
Check whether whether to recompile the director blueprint when the sequence is evaluated (if one exists)
```

<a id="sym-1098224"></a>

## USequencerSettings::SetCompileDirectorOnEvaluate

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 512 · prototype

```
UE_API void USequencerSettings::SetCompileDirectorOnEvaluate(bool bInCompileDirectorOnEvaluate)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093616)

Комментарий исходника

```
Assign whether whether to recompile the director blueprint when the sequence is evaluated (if one exists)
```

<a id="sym-1098225"></a>

## USequencerSettings::GetTrajectoryPathCap

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 514 · function

```
uint32 USequencerSettings::GetTrajectoryPathCap() const
```

AST · строки 514–514

```
514 Возвращает TrajectoryPathCap
```

<a id="sym-1098226"></a>

## USequencerSettings::GetOnLoopStateChanged

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 516 · prototype

```
UE_API FOnLoopStateChanged & USequencerSettings::GetOnLoopStateChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093617)

<a id="sym-1098227"></a>

## USequencerSettings::GetOnTimeDisplayFormatChanged

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 518 · prototype

```
UE_API FOnTimeDisplayFormatChanged & USequencerSettings::GetOnTimeDisplayFormatChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093618)

<a id="sym-1098228"></a>

## USequencerSettings::GetTimeDisplayFormat

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 521 · function

```
EFrameNumberDisplayFormats USequencerSettings::GetTimeDisplayFormat() const
```

AST · строки 521–521

```
521 Возвращает FrameNumberDisplayFormat
```

<a id="sym-1098229"></a>

## USequencerSettings::SetTimeDisplayFormat

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 523 · prototype

```
UE_API void USequencerSettings::SetTimeDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093619)

Комментарий исходника

```
Sets the time display format to the specified type.
```

<a id="sym-1098230"></a>

## USequencerSettings::GetMovieRendererName

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 526 · function

```
FString USequencerSettings::GetMovieRendererName() const
```

AST · строки 526–526

```
526 Возвращает MovieRendererName
```

<a id="sym-1098231"></a>

## USequencerSettings::SetMovieRendererName

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 528 · prototype

```
UE_API void USequencerSettings::SetMovieRendererName(const FString & InMovieRendererName)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093620)

Комментарий исходника

```
Sets the movie renderer to use
```

<a id="sym-1098232"></a>

## USequencerSettings::GetAutoExpandNodesOnSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 531 · function

```
bool USequencerSettings::GetAutoExpandNodesOnSelection() const
```

AST · строки 531–531

```
531 Возвращает bAutoExpandNodesOnSelection
```

<a id="sym-1098233"></a>

## USequencerSettings::SetAutoExpandNodesOnSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 533 · prototype

```
UE_API void USequencerSettings::SetAutoExpandNodesOnSelection(bool bInAutoExpandNodesOnSelection)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093621)

Комментарий исходника

```
Sets whether or not to expand the outliner tree view when a child element is selected (from outside of the tree view).
```

<a id="sym-1098234"></a>

## USequencerSettings::GetAutoExpandCurveEditorOnSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 536 · function

```
bool USequencerSettings::GetAutoExpandCurveEditorOnSelection() const
```

AST · строки 536–536

```
536 Возвращает bAutoExpandOnCurveEditorSelection
```

<a id="sym-1098235"></a>

## USequencerSettings::SetAutoExpandCurveEditorOnSelection

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 538 · prototype

```
UE_API void USequencerSettings::SetAutoExpandCurveEditorOnSelection(bool bValue)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093622)

Комментарий исходника

```
Sets whether when selecting items in Sequencer's Outliner will expand Curve Editor's tree view to show the item.
```

<a id="sym-1098236"></a>

## USequencerSettings::GetRestoreOriginalViewportOnCameraCutUnlock

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 544 · function

```
bool USequencerSettings::GetRestoreOriginalViewportOnCameraCutUnlock() const
```

AST · строки 544–544

```
544 Возвращает bRestoreOriginalViewportOnCameraCutUnlock
```

<a id="sym-1098237"></a>

## USequencerSettings::SetRestoreOriginalViewportOnCameraCutUnlock

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 549 · prototype

```
UE_API void USequencerSettings::SetRestoreOriginalViewportOnCameraCutUnlock(bool bInRestoreOriginalViewportOnCameraCutUnlock)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093623)

Комментарий исходника

```
Sets whether unlocking a camera cut track should return the viewport to its original location, or keep it where
the camera cut was.
```

<a id="sym-1098238"></a>

## USequencerSettings::GetTreeViewWidth

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 552 · function

```
float USequencerSettings::GetTreeViewWidth() const
```

AST · строки 552–552

```
552 Возвращает TreeViewWidth
```

<a id="sym-1098239"></a>

## USequencerSettings::SetTreeViewWidth

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 554 · prototype

```
UE_API void USequencerSettings::SetTreeViewWidth(float InTreeViewWidth)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093624)

Комментарий исходника

```
Sets the tree view width in pixels
```

<a id="sym-1098240"></a>

## USequencerSettings::GetViewDensity

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 557 · prototype

```
UE_API UE::Sequencer::EViewDensity USequencerSettings::GetViewDensity() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093625)

Комментарий исходника

```
Gets the saved view density
```

<a id="sym-1098241"></a>

## USequencerSettings::SetViewDensity

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 559 · prototype

```
UE_API void USequencerSettings::SetViewDensity(FName InViewDensity)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093626)

Комментарий исходника

```
Sets the saved view density
```

<a id="sym-1098242"></a>

## USequencerSettings::GetAssetBrowserWidth

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 562 · function

```
float USequencerSettings::GetAssetBrowserWidth() const
```

AST · строки 562–562

```
562 Возвращает AssetBrowserWidth
```

<a id="sym-1098243"></a>

## USequencerSettings::SetAssetBrowserWidth

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 564 · prototype

```
UE_API void USequencerSettings::SetAssetBrowserWidth(float InAssetBrowserWidth)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093627)

Комментарий исходника

```
Sets the asset browser width
```

<a id="sym-1098244"></a>

## USequencerSettings::GetAssetBrowserHeight

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 567 · function

```
float USequencerSettings::GetAssetBrowserHeight() const
```

AST · строки 567–567

```
567 Возвращает AssetBrowserHeight
```

<a id="sym-1098245"></a>

## USequencerSettings::SetAssetBrowserHeight

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 569 · prototype

```
UE_API void USequencerSettings::SetAssetBrowserHeight(float InAssetBrowserHeight)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093628)

Комментарий исходника

```
Sets the asset browser width
```

<a id="sym-1098246"></a>

## USequencerSettings::IsTrackFilterEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 572 · prototype

```
UE_API bool USequencerSettings::IsTrackFilterEnabled(const FString & TrackFilter) const
```

Комментарий исходника

```
Gets whether the given track filter is enabled
```

<a id="sym-1098247"></a>

## USequencerSettings::SetTrackFilterEnabled

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 574 · prototype

```
UE_API void USequencerSettings::SetTrackFilterEnabled(const FString & TrackFilter,bool bEnabled)
```

Комментарий исходника

```
Sets whether the track filter should be enabled/disabled
```

<a id="sym-1098248"></a>

## USequencerSettings::GetOutlinerColumnSettings

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 577 · function

```
TArray<FColumnVisibilitySetting> USequencerSettings::GetOutlinerColumnSettings() const
```

AST · строки 577–577

```
577 Возвращает ColumnVisibilitySettings
```

<a id="sym-1098249"></a>

## USequencerSettings::SetOutlinerColumnVisibility

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 579 · prototype

```
UE_API void USequencerSettings::SetOutlinerColumnVisibility(const TArray<FColumnVisibilitySetting> & InColumnVisibilitySettings)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093631)

Комментарий исходника

```
Sets the visibility of outliner columns in display order
```

<a id="sym-1098250"></a>

## USequencerSettings::GetSidebarState

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 582 · prototype

```
UE_API FSidebarState & USequencerSettings::GetSidebarState()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093629)

Комментарий исходника

```
Gets the last saved sidebar state
```

<a id="sym-1098251"></a>

## USequencerSettings::SetSidebarState

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 584 · prototype

```
UE_API void USequencerSettings::SetSidebarState(const FSidebarState & InSidebarState)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093630)

Комментарий исходника

```
Sets the sidebar state to be restored on Sequencer initialize
```

<a id="sym-1098252"></a>

## USequencerSettings::FindOrAddTrackFilterBar

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 586 · prototype

```
UE_API FSequencerFilterBarConfig & USequencerSettings::FindOrAddTrackFilterBar(const FName InIdentifier,const bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093632)

<a id="sym-1098253"></a>

## USequencerSettings::FindTrackFilterBar

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 587 · prototype

```
UE_API FSequencerFilterBarConfig * USequencerSettings::FindTrackFilterBar(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093633)

<a id="sym-1098254"></a>

## USequencerSettings::RemoveTrackFilterBar

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 588 · prototype

```
UE_API bool USequencerSettings::RemoveTrackFilterBar(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093634)

<a id="sym-1098255"></a>

## USequencerSettings::FindOrAddTrackFilterArea

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 590 · prototype

```
UE_API FSequencerFilterAreaConfig & USequencerSettings::FindOrAddTrackFilterArea(const FName InIdentifier,bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093635)

<a id="sym-1098256"></a>

## USequencerSettings::FindTrackFilterArea

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 591 · prototype

```
UE_API FSequencerFilterAreaConfig * USequencerSettings::FindTrackFilterArea(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093636)

<a id="sym-1098257"></a>

## USequencerSettings::RemoveTrackFilterArea

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 592 · prototype

```
UE_API bool USequencerSettings::RemoveTrackFilterArea(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093637)

<a id="sym-1098258"></a>

## USequencerSettings::GetIncludePinnedInFilter

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 595 · prototype

```
UE_API bool USequencerSettings::GetIncludePinnedInFilter() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093638)

<a id="sym-1098259"></a>

## USequencerSettings::SetIncludePinnedInFilter

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 596 · prototype

```
UE_API void USequencerSettings::SetIncludePinnedInFilter(const bool bInIncludePinned)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093639)

<a id="sym-1098260"></a>

## USequencerSettings::GetAutoExpandNodesOnFilterPass

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 598 · prototype

```
UE_API bool USequencerSettings::GetAutoExpandNodesOnFilterPass() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093640)

<a id="sym-1098261"></a>

## USequencerSettings::SetAutoExpandNodesOnFilterPass

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 599 · prototype

```
UE_API void USequencerSettings::SetAutoExpandNodesOnFilterPass(const bool bInIncludePinned)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093641)

<a id="sym-1098262"></a>

## USequencerSettings::GetUseFilterSubmenusForCategories

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 601 · prototype

```
UE_API bool USequencerSettings::GetUseFilterSubmenusForCategories() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093642)

<a id="sym-1098263"></a>

## USequencerSettings::SetUseFilterSubmenusForCategories

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 602 · prototype

```
UE_API void USequencerSettings::SetUseFilterSubmenusForCategories(const bool bInUseFilterSubmenusForCategories)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093643)

<a id="sym-1098264"></a>

## USequencerSettings::IsFilterBarVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 605 · prototype

```
UE_API bool USequencerSettings::IsFilterBarVisible() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093644)

<a id="sym-1098265"></a>

## USequencerSettings::SetFilterBarVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 607 · prototype

```
UE_API void USequencerSettings::SetFilterBarVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093645)

<a id="sym-1098266"></a>

## USequencerSettings::GetFilterBarLayout

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 610 · prototype

```
UE_API EFilterBarLayout USequencerSettings::GetFilterBarLayout() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093646)

<a id="sym-1098267"></a>

## USequencerSettings::SetFilterBarLayout

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 612 · prototype

```
UE_API void USequencerSettings::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093647)

<a id="sym-1098268"></a>

## USequencerSettings::GetLastFilterBarSizeCoefficient

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 614 · prototype

```
UE_API float USequencerSettings::GetLastFilterBarSizeCoefficient() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093648)

<a id="sym-1098269"></a>

## USequencerSettings::SetLastFilterBarSizeCoefficient

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 615 · prototype

```
UE_API void USequencerSettings::SetLastFilterBarSizeCoefficient(const float bInSizeCoefficient,const bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093649)

<a id="sym-1098270"></a>

## USequencerSettings::GetThumbnailCaptureSettings

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 618 · function

```
const FSequencerThumbnailCaptureSettings & USequencerSettings::GetThumbnailCaptureSettings() const
```

Границы Ctags · строки 618–618

```
618 Возвращает ThumbnailCaptureSettings
```

<a id="sym-1098271"></a>

## USequencerSettings::SetThumbnailCaptureSettings

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 620 · prototype

```
UE_API void USequencerSettings::SetThumbnailCaptureSettings(const FSequencerThumbnailCaptureSettings & InNewValue)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093650)

Комментарий исходника

```
Sets how the asset thumbnail is captured when the sequence is saved.
```

<a id="sym-1098272"></a>

## USequencerSettings::IsNavigationToolVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 623 · function

```
bool USequencerSettings::IsNavigationToolVisible() const
```

AST · строки 623–623

```
623 Возвращает bNavigationToolVisible
```

<a id="sym-1098273"></a>

## USequencerSettings::SetNavigationToolVisible

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 625 · prototype

```
UE_API void USequencerSettings::SetNavigationToolVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093652)

Комментарий исходника

```
Sets the visibility of the Sequence Navigator
```

<a id="sym-1098274"></a>

## USequencerSettings::IsSelectionDetailsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 628 · function

```
bool USequencerSettings::IsSelectionDetailsPoppedOut() const
```

AST · строки 628–628

```
628 Возвращает bSelectionDetailsPoppedOut
```

<a id="sym-1098275"></a>

## USequencerSettings::SetSelectionDetailsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 630 · prototype

```
UE_API void USequencerSettings::SetSelectionDetailsPoppedOut(const bool bInPoppedOut)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093653)

Комментарий исходника

```
Sets the popped out state of the selection details in the Sequencer tab
```

<a id="sym-1098276"></a>

## USequencerSettings::ShouldShowTransportControls

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 633 · prototype

```
UE_API bool USequencerSettings::ShouldShowTransportControls() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093654)

Комментарий исходника

```
@return True if the transport control panel is visible in the Sequencer tab
```

<a id="sym-1098277"></a>

## USequencerSettings::SetShowTransportControls

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 635 · prototype

```
UE_API void USequencerSettings::SetShowTransportControls(const bool bInShow)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093655)

Комментарий исходника

```
Sets the visibility of the transport control panel in the Sequencer tab
```

<a id="sym-1098278"></a>

## USequencerSettings::AreTransportControlsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 638 · prototype

```
UE_API bool USequencerSettings::AreTransportControlsPoppedOut() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093656)

Комментарий исходника

```
@return True if the transport control panel is popped out from the Sequencer tab to its own tab
```

<a id="sym-1098279"></a>

## USequencerSettings::SetTransportControlsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 640 · prototype

```
UE_API void USequencerSettings::SetTransportControlsPoppedOut(const bool bInPoppedOut)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093657)

Комментарий исходника

```
Sets the popped out state of the transport controls panel in the Sequencer tab
```

<a id="sym-1098280"></a>

## USequencerSettings::ShouldRestoreTransportControlsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 643 · prototype

```
bool USequencerSettings::ShouldRestoreTransportControlsPoppedOut() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093658)

Комментарий исходника

```
@return True if the persisted preference for restoring transport controls in a popped-out state when shown.
```

<a id="sym-1098281"></a>

## USequencerSettings::SetRestoreTransportControlsPoppedOut

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 645 · prototype

```
void USequencerSettings::SetRestoreTransportControlsPoppedOut(const bool bInRestorePoppedOut)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093659)

Комментарий исходника

```
Sets the persisted preference for restoring transport controls in a popped-out state when shown.
```

<a id="sym-1098282"></a>

## USequencerSettings::IsSimpleView

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 648 · function

```
bool USequencerSettings::IsSimpleView() const
```

AST · строки 648–648

```
648 Возвращает bSimpleView
```

<a id="sym-1098283"></a>

## USequencerSettings::SetIsSimpleView

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 650 · prototype

```
void USequencerSettings::SetIsSimpleView(const bool bInSimpleView)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093660)

Комментарий исходника

```
Switches between full Sequencer and a simplified Sequencer view
```

<a id="sym-1098284"></a>

## USequencerSettings::ShouldShowThumbnailCaptureSettings

Source/Editor/Sequencer/Public/SequencerSettings.h, строка 1054 · prototype

```
UE_API bool USequencerSettings::ShouldShowThumbnailCaptureSettings()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093651)

<a id="sym-1098285"></a>

## UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride

Source/Editor/Sequencer/Public/SequencerTimeDomainOverride.h, строка 26 · function

```
UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride(ETimeDomain * Ptr,ETimeDomain NewValue)
```

AST · строки 26–34

```
27 Инициализирует — : ValuePtr(Ptr)
29 Если (Ptr)
31   Записывает в OriginalValue значение *Ptr
32   Записывает в *Ptr значение NewValue
```

<a id="sym-1098286"></a>

## UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride

Source/Editor/Sequencer/Public/SequencerTimeDomainOverride.h, строка 36 · prototype

```
UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride(const FTimeDomainOverride & Other)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098287"></a>

## UE::Sequencer::FTimeDomainOverride::operator =

Source/Editor/Sequencer/Public/SequencerTimeDomainOverride.h, строка 37 · prototype

```
FTimeDomainOverride & UE::Sequencer::FTimeDomainOverride::operator =(const FTimeDomainOverride & Other)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1098288"></a>

## UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride

Source/Editor/Sequencer/Public/SequencerTimeDomainOverride.h, строка 39 · function

```
UE::Sequencer::FTimeDomainOverride::FTimeDomainOverride(FTimeDomainOverride && Other)
```

AST · строки 39–44

```
40 Инициализирует — : ValuePtr(Other.ValuePtr) , OriginalValue(Other.OriginalValue)
43 Записывает в Other.ValuePtr значение nullptr
```

<a id="sym-1098289"></a>

## UE::Sequencer::FTimeDomainOverride::~FTimeDomainOverride

Source/Editor/Sequencer/Public/SequencerTimeDomainOverride.h, строка 46 · function

```
UE::Sequencer::FTimeDomainOverride::~FTimeDomainOverride()
```

AST · строки 46–52

```
48 Если (ValuePtr)
50   Записывает в *ValuePtr значение OriginalValue
```

<a id="sym-1098290"></a>

## FSequencerTimeSliderController::FSequencerTimeSliderController

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 30 · prototype

```
FSequencerTimeSliderController::FSequencerTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FSequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093686)

<a id="sym-1098291"></a>

## FSequencerTimeSliderController::~FSequencerTimeSliderController

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 31 · prototype

```
FSequencerTimeSliderController::~FSequencerTimeSliderController()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093687)

<a id="sym-1098292"></a>

## FSequencerTimeSliderController::DetermineOptimalSpacing

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 42 · prototype

```
float FSequencerTimeSliderController::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-1098293"></a>

## FSequencerTimeSliderController::GetTimeSliderArgs

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 44 · function

```
const FTimeSliderArgs & FSequencerTimeSliderController::GetTimeSliderArgs() const
```

Границы Ctags · строки 44–44

```
44 Возвращает TimeSliderArgs
```

<a id="sym-1098294"></a>

## FSequencerTimeSliderController::OnPaintTimeSlider

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 47 · prototype

```
int32 FSequencerTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093700)

Комментарий исходника

```
ITimeSliderController Interface
```

<a id="sym-1098295"></a>

## FSequencerTimeSliderController::OnMouseButtonDown

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 48 · prototype

```
FReply FSequencerTimeSliderController::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093711)

<a id="sym-1098296"></a>

## FSequencerTimeSliderController::OnMouseButtonUp

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 49 · prototype

```
FReply FSequencerTimeSliderController::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093714)

<a id="sym-1098297"></a>

## FSequencerTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 50 · prototype

```
FReply FSequencerTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093715)

<a id="sym-1098298"></a>

## FSequencerTimeSliderController::OnMouseMove

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 51 · prototype

```
FReply FSequencerTimeSliderController::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093717)

<a id="sym-1098299"></a>

## FSequencerTimeSliderController::OnMouseWheel

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 52 · prototype

```
FReply FSequencerTimeSliderController::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093723)

<a id="sym-1098300"></a>

## FSequencerTimeSliderController::OnTimeSliderMouseMove

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 53 · prototype

```
FReply FSequencerTimeSliderController::OnTimeSliderMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093718)

<a id="sym-1098301"></a>

## FSequencerTimeSliderController::OnCursorQuery

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 54 · prototype

```
FCursorReply FSequencerTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093724)

<a id="sym-1098302"></a>

## FSequencerTimeSliderController::ComputeHeight

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 55 · prototype

```
double FSequencerTimeSliderController::ComputeHeight() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093716)

<a id="sym-1098303"></a>

## FSequencerTimeSliderController::GetSequencer

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 59 · prototype

```
TSharedPtr<ISequencer> FSequencerTimeSliderController::GetSequencer() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093787)

Комментарий исходника

```
Get the owning sequencer instance
```

<a id="sym-1098304"></a>

## FSequencerTimeSliderController::GetDisplayRate

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 62 · function

```
FFrameRate FSequencerTimeSliderController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-1098305"></a>

## FSequencerTimeSliderController::GetTickResolution

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 65 · function

```
FFrameRate FSequencerTimeSliderController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-1098306"></a>

## FSequencerTimeSliderController::GetViewRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 68 · function

```
FAnimatedRange FSequencerTimeSliderController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-1098307"></a>

## FSequencerTimeSliderController::GetClampRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 71 · function

```
FAnimatedRange FSequencerTimeSliderController::GetClampRange() const
```

Возвращает результат TimeSliderArgs.ClampRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает TimeSliderArgs.ClampRange.Get()
```

<a id="sym-1098308"></a>

## FSequencerTimeSliderController::GetPlayRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 74 · function

```
TRange<FFrameNumber> FSequencerTimeSliderController::GetPlayRange() const
```

AST · строки 74–74

```
74 Возвращает TimeSliderArgs.PlaybackRange.Get(TRange<FFrameNumber>())
```

<a id="sym-1098309"></a>

## FSequencerTimeSliderController::GetTimeBounds

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 77 · function

```
TRange<FFrameNumber> FSequencerTimeSliderController::GetTimeBounds() const
```

AST · строки 77–77

```
77 Возвращает TimeSliderArgs.TimeBounds.Get(TRange<FFrameNumber>())
```

<a id="sym-1098310"></a>

## FSequencerTimeSliderController::GetSelectionRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 80 · function

```
TRange<FFrameNumber> FSequencerTimeSliderController::GetSelectionRange() const
```

AST · строки 80–80

```
80 Возвращает TimeSliderArgs.SelectionRange.Get(TRange<FFrameNumber>())
```

<a id="sym-1098311"></a>

## FSequencerTimeSliderController::GetScrubPosition

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 83 · function

```
FFrameTime FSequencerTimeSliderController::GetScrubPosition() const
```

AST · строки 83–83

```
83 Возвращает TimeSliderArgs.ScrubPosition.Get(FFrameTime())
```

<a id="sym-1098312"></a>

## FSequencerTimeSliderController::SetStoppedPosition

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 86 · prototype

```
void FSequencerTimeSliderController::SetStoppedPosition(FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093726)

Комментарий исходника

```
Set the current time for the handle when playback is stopped
```

<a id="sym-1098313"></a>

## FSequencerTimeSliderController::SetScrubPosition

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 89 · function

```
void FSequencerTimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

AST · строки 89–89

```
89 Вызывает CommitScrubPosition(InTime, GetPlaybackStatus() == ETimeSliderPlaybackStatus::Scrubbing, bEvaluate)
```

<a id="sym-1098314"></a>

## FSequencerTimeSliderController::SetPlaybackStatus

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 92 · prototype

```
void FSequencerTimeSliderController::SetPlaybackStatus(ETimeSliderPlaybackStatus InStatus)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093727)

Комментарий исходника

```
Set the playback status for the controller
```

<a id="sym-1098315"></a>

## FSequencerTimeSliderController::GetPlaybackStatus

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 95 · prototype

```
ETimeSliderPlaybackStatus FSequencerTimeSliderController::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093728)

Комментарий исходника

```
Get the playback status for the controller, by default it is ETimeSliderPlaybackStatus::Stopped
```

<a id="sym-1098316"></a>

## FSequencerTimeSliderController::ClampViewRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 103 · prototype

```
void FSequencerTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093762)

Комментарий исходника

```
Clamp the given range to the clamp range 

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
```

<a id="sym-1098317"></a>

## FSequencerTimeSliderController::SetViewRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 112 · prototype

```
void FSequencerTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093763)

Комментарий исходника

```
Set a new range based on a min, max and an interpolation mode

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
@param Interpolation		How to set the new range (either immediately, or animated)
```

<a id="sym-1098318"></a>

## FSequencerTimeSliderController::SetClampRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 120 · prototype

```
void FSequencerTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093764)

Комментарий исходника

```
Set a new clamp range based on a min, max

@param NewRangeMin		The new lower bound of the clamp range
@param NewRangeMax		The new upper bound of the clamp range
```

<a id="sym-1098319"></a>

## FSequencerTimeSliderController::SetPlayRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 128 · prototype

```
void FSequencerTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093765)

Комментарий исходника

```
Set a new playback range based on a min, max

@param RangeStart		The new lower bound of the playback range
@param RangeDuration		The total number of frames that we play for
```

<a id="sym-1098320"></a>

## FSequencerTimeSliderController::SetSelectionRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 135 · prototype

```
void FSequencerTimeSliderController::SetSelectionRange(const TRange<FFrameNumber> & NewRange)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093766)

Комментарий исходника

```
Set a new selection range

@param NewRange		The new selection range
```

<a id="sym-1098321"></a>

## FSequencerTimeSliderController::ZoomByDelta

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 143 · prototype

```
bool FSequencerTimeSliderController::ZoomByDelta(float InDelta,float ZoomBias=0.5f)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093767)

Комментарий исходника

```
Zoom the range by a given delta.

@param InDelta		The total amount to zoom by (+ve = zoom out, -ve = zoom in)
@param ZoomBias		Bias to apply to lower/upper extents of the range. (0 = lower, 0.5 = equal, 1 = upper)
```

<a id="sym-1098322"></a>

## FSequencerTimeSliderController::PanByDelta

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 150 · prototype

```
void FSequencerTimeSliderController::PanByDelta(float InDelta)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093768)

Комментарий исходника

```
Pan the range by a given delta

@param InDelta		The total amount to pan by (+ve = pan forwards in time, -ve = pan backwards in time)
```

<a id="sym-1098323"></a>

## FSequencerTimeSliderController::OnPaintViewArea

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 155 · prototype

```
int32 FSequencerTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093725)

Комментарий исходника

```
Draws major tick lines in the section view
```

<a id="sym-1098324"></a>

## FSequencerTimeSliderController::CommitScrubPosition

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 164 · prototype

```
void FSequencerTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing,bool bEvaluate)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093722)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
@param bEvaluate				If true evaluate, if not just change time
```

<a id="sym-1098325"></a>

## FSequencerTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 186 · function

```
FSequencerTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 186–192

```
188 Объявляет — float ViewInputRange = InViewInput.Size<double>();
190 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
191 Записывает в PixelsPerInput значение ViewInputRange > 0 ? (InWidgetSize.X / ViewInputRange) : 0
```

<a id="sym-1098326"></a>

## FSequencerTimeSliderController::FScrubRangeToScreen::LocalXToInput

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 195 · function

```
double FSequencerTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 195–198

```
197 Возвращает PixelsPerInput > 0 ? (ScreenX / PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-1098327"></a>

## FSequencerTimeSliderController::FScrubRangeToScreen::LocalDeltaXToDeltaInput

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 201 · function

```
double FSequencerTimeSliderController::FScrubRangeToScreen::LocalDeltaXToDeltaInput(float ScreenDeltaX) const
```

AST · строки 201–204

```
203 Возвращает PixelsPerInput > 0 ? (ScreenDeltaX / PixelsPerInput) : 0
```

<a id="sym-1098328"></a>

## FSequencerTimeSliderController::FScrubRangeToScreen::InputToLocalX

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 207 · function

```
float FSequencerTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 207–210

```
209 Возвращает (Input - ViewStart) * PixelsPerInput
```

<a id="sym-1098329"></a>

## FSequencerTimeSliderController::IsEvaluating

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 238 · function

```
bool FSequencerTimeSliderController::IsEvaluating() const
```

AST · строки 238–238

```
238 Возвращает bIsEvaluating
```

<a id="sym-1098330"></a>

## FSequencerTimeSliderController::SetIsEvaluating

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 241 · function

```
void FSequencerTimeSliderController::SetIsEvaluating()
```

Выполняет присваивание bIsEvaluating из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–244

```
243 Записывает в bIsEvaluating значение true
```

<a id="sym-1098331"></a>

## FSequencerTimeSliderController::OnMouseMoveImpl

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 248 · prototype

```
FReply FSequencerTimeSliderController::OnMouseMoveImpl(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093719)

<a id="sym-1098332"></a>

## FSequencerTimeSliderController::OnMouseButtonUp_ContextMenu

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 253 · prototype

```
FReply FSequencerTimeSliderController::OnMouseButtonUp_ContextMenu(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093712)

<a id="sym-1098333"></a>

## FSequencerTimeSliderController::OnMouseButtonUp_MouseDragType

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 254 · prototype

```
FReply FSequencerTimeSliderController::OnMouseButtonUp_MouseDragType(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const FScrubRangeToScreen & InRangeToScreen,const FFrameTime & InMouseTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093713)

<a id="sym-1098334"></a>

## FSequencerTimeSliderController::OnMouseMove_LeftAndMiddleMouseDown

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 260 · prototype

```
FReply FSequencerTimeSliderController::OnMouseMove_LeftAndMiddleMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider,const FScrubRangeToScreen & InRangeToScreen,const USequencerSettings & InSequencerSettings)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093720)

<a id="sym-1098335"></a>

## FSequencerTimeSliderController::OnMouseMove_RightMouseDown

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 265 · prototype

```
FReply FSequencerTimeSliderController::OnMouseMove_RightMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const USequencerSettings & InSequencerSettings)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093721)

<a id="sym-1098336"></a>

## FSequencerTimeSliderController::HandleDragMark_NoDragType

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 268 · prototype

```
void FSequencerTimeSliderController::HandleDragMark_NoDragType(const int32 InMarkIndex)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093778)

<a id="sym-1098337"></a>

## FSequencerTimeSliderController::HandleDragMark

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 269 · prototype

```
void FSequencerTimeSliderController::HandleDragMark(const FFrameNumber & InLastDiffFrame)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093779)

<a id="sym-1098338"></a>

## FSequencerTimeSliderController::ResetMouseDown

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 271 · prototype

```
void FSequencerTimeSliderController::ResetMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093710)

<a id="sym-1098339"></a>

## FSequencerTimeSliderController::EndAnyInProgressTransactionalDrag

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 276 · prototype

```
void FSequencerTimeSliderController::EndAnyInProgressTransactionalDrag()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093709)

Комментарий исходника

```
Fire the End delegate for any transactional drag currently in progress and clear MouseDragType.
```

<a id="sym-1098340"></a>

## FSequencerTimeSliderController::DrawTicks

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 286 · prototype

```
void FSequencerTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093693)

Комментарий исходника

```
Draw time tick marks

@param OutDrawElements	List to add draw elements to
@param ViewRange			The currently visible time range in seconds
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-1098341"></a>

## FSequencerTimeSliderController::DrawLinearTicks

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 296 · prototype

```
void FSequencerTimeSliderController::DrawLinearTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093694)

Комментарий исходника

```
Draw time tick marks

@param OutDrawElements	List to add draw elements to
@param ViewRange			The currently visible time range in seconds
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-1098342"></a>

## FSequencerTimeSliderController::DrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 301 · prototype

```
void FSequencerTimeSliderController::DrawHorizontalTrackSeparatorLines(FSlateWindowElementList & OutDrawElements,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093695)

Комментарий исходника

```
Draw horizontal separator lines between tracks
```

<a id="sym-1098343"></a>

## FSequencerTimeSliderController::DrawSelectionRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 308 · prototype

```
int32 FSequencerTimeSliderController::DrawSelectionRange(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093701)

Комментарий исходника

```
Draw the selection range.

@return The new layer ID.
```

<a id="sym-1098344"></a>

## FSequencerTimeSliderController::DrawPlaybackRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 320 · prototype

```
int32 FSequencerTimeSliderController::DrawPlaybackRange(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093702)

Комментарий исходника

```
Draw the playback range.

@return the new layer ID
```

<a id="sym-1098345"></a>

## FSequencerTimeSliderController::DrawPlaybackRangeMarkers

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 328 · prototype

```
int32 FSequencerTimeSliderController::DrawPlaybackRangeMarkers(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093703)

Комментарий исходника

```
Draw playback range start/end markers only.
```

<a id="sym-1098346"></a>

## FSequencerTimeSliderController::DrawPlaybackRangeExcludedRegions

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 336 · prototype

```
int32 FSequencerTimeSliderController::DrawPlaybackRangeExcludedRegions(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093704)

Комментарий исходника

```
Draw dimmed regions outside the playback range only.
```

<a id="sym-1098347"></a>

## FSequencerTimeSliderController::DrawSubSequenceRange

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 348 · prototype

```
int32 FSequencerTimeSliderController::DrawSubSequenceRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093705)

Комментарий исходника

```
Draw the playback range.

@return the new layer ID
```

<a id="sym-1098348"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeMarkers

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 351 · prototype

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeMarkers(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093706)

Комментарий исходника

```
Draw subsequence range start/end markers only.
```

<a id="sym-1098349"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeExcludedRegions

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 354 · prototype

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeExcludedRegions(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093707)

Комментарий исходника

```
Draw dimmed regions outside the subsequence range only.
```

<a id="sym-1098350"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeHashMarks

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 357 · prototype

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeHashMarks(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093708)

Комментарий исходника

```
Draw subsequence boundary hash marks only.
```

<a id="sym-1098351"></a>

## FSequencerTimeSliderController::DrawVerticalFrames

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 364 · prototype

```
int32 FSequencerTimeSliderController::DrawVerticalFrames(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & DrawEffects) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093699)

Комментарий исходника

```
Draw the vertical frames.

@return the new layer ID
```

<a id="sym-1098352"></a>

## FSequencerTimeSliderController::DrawMarkedFrames

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 371 · prototype

```
int32 FSequencerTimeSliderController::DrawMarkedFrames(const FGeometry & InGeometry,const FScrubRangeToScreen & InRangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & InDrawEffects,bool bInDrawLabels) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093697)

Комментарий исходника

```
Draw the marked frames.

@return the new layer ID
```

<a id="sym-1098353"></a>

## FSequencerTimeSliderController::DrawScalingAnchors

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 383 · prototype

```
int32 FSequencerTimeSliderController::DrawScalingAnchors(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & DrawEffects) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093696)

Комментарий исходника

```
Draw any scaling anchors.

@return the new layer ID
```

<a id="sym-1098354"></a>

## FSequencerTimeSliderController::HitTestRangeStart

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 388 · prototype

```
bool FSequencerTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093769)

Комментарий исходника

```
Hit test the lower bound of a range
```

<a id="sym-1098355"></a>

## FSequencerTimeSliderController::HitTestRangeEnd

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 393 · prototype

```
bool FSequencerTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093770)

Комментарий исходника

```
Hit test the upper bound of a range
```

<a id="sym-1098356"></a>

## FSequencerTimeSliderController::HitTestMark

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 402 · prototype

```
bool FSequencerTimeSliderController::HitTestMark(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,float HitPixel,bool bTestLabelBox,int32 * OutMarkIndex=nullptr,FFrameNumber * OutMarkFrameNumber=nullptr) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093771)

Комментарий исходника

```
Hit test marks

@return The mark index hit
```

<a id="sym-1098357"></a>

## FSequencerTimeSliderController::GetMarkLabelGeometry

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 409 · prototype

```
void FSequencerTimeSliderController::GetMarkLabelGeometry(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,const FMovieSceneMarkedFrame & MarkedFrame,FVector2D & OutPosition,FVector2D & OutSize,bool & bIsDrawLeft) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093772)

Комментарий исходника

```
Get marked frame label box size
```

<a id="sym-1098358"></a>

## FSequencerTimeSliderController::SnapTimeToNearestKey

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 411 · prototype

```
FFrameTime FSequencerTimeSliderController::SnapTimeToNearestKey(const FPointerEvent & MouseEvent,const FScrubRangeToScreen & RangeToScreen,float CursorPos,FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093773)

<a id="sym-1098359"></a>

## FSequencerTimeSliderController::SetPlaybackRangeStart

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 414 · prototype

```
void FSequencerTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093774)

<a id="sym-1098360"></a>

## FSequencerTimeSliderController::SetPlaybackRangeEnd

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 415 · prototype

```
void FSequencerTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093775)

<a id="sym-1098361"></a>

## FSequencerTimeSliderController::SetSelectionRangeStart

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 417 · prototype

```
void FSequencerTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093776)

<a id="sym-1098362"></a>

## FSequencerTimeSliderController::SetSelectionRangeEnd

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 418 · prototype

```
void FSequencerTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093777)

<a id="sym-1098363"></a>

## FSequencerTimeSliderController::ComputeScrubTimeFromMouse

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 420 · prototype

```
FFrameTime FSequencerTimeSliderController::ComputeScrubTimeFromMouse(const FGeometry & Geometry,const FPointerEvent & MouseEvent,FScrubRangeToScreen RangeToScreen) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093689)

<a id="sym-1098364"></a>

## FSequencerTimeSliderController::ComputeFrameTimeFromMouse

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 421 · prototype

```
FFrameTime FSequencerTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping=true) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093690)

<a id="sym-1098365"></a>

## FSequencerTimeSliderController::GetScrubPixelMetrics

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 430 · prototype

```
FScrubberMetrics FSequencerTimeSliderController::GetScrubPixelMetrics(const FQualifiedFrameTime & ScrubTime,const FScrubRangeToScreen & RangeToScreen,float DilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093692)

Комментарий исходника

```
Get the pixel matrics of the Scrubber
@param ScrubTime			The qualified time of the scrubber
@param RangeToScreen		Range to screen helper
@param DilationPixels	Number of pixels to dilate the handle by
return FScrubberMetrics struct
```

<a id="sym-1098366"></a>

## FSequencerTimeSliderController::ClearMarkSelection

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 432 · prototype

```
void FSequencerTimeSliderController::ClearMarkSelection()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093780)

<a id="sym-1098367"></a>

## FSequencerTimeSliderController::GetMarkFrameNumber

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 433 · prototype

```
TOptional<FFrameNumber> FSequencerTimeSliderController::GetMarkFrameNumber(const int32 InMarkIndex) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093781)

<a id="sym-1098368"></a>

## FSequencerTimeSliderController::AddMarkAtFrame

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 434 · prototype

```
void FSequencerTimeSliderController::AddMarkAtFrame(const FFrameNumber InFrameNumber)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093782)

<a id="sym-1098369"></a>

## FSequencerTimeSliderController::SetMarkAtFrame

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 435 · prototype

```
void FSequencerTimeSliderController::SetMarkAtFrame(const int32 InMarkIndex,const FFrameNumber InFrameNumber)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093783)

<a id="sym-1098370"></a>

## FSequencerTimeSliderController::DeleteSelectedMarks

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 436 · prototype

```
void FSequencerTimeSliderController::DeleteSelectedMarks()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093784)

<a id="sym-1098371"></a>

## FSequencerTimeSliderController::DeleteAllMarks

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 437 · prototype

```
void FSequencerTimeSliderController::DeleteAllMarks()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093786)

<a id="sym-1098372"></a>

## FSequencerTimeSliderController::OpenContextMenu

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 440 · prototype

```
TSharedPtr<SWidget> FSequencerTimeSliderController::OpenContextMenu(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093729)

<a id="sym-1098373"></a>

## FSequencerTimeSliderController::SnapSequencerTime

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 442 · prototype

```
FFrameTime FSequencerTimeSliderController::SnapSequencerTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093688)

<a id="sym-1098374"></a>

## FSequencerTimeSliderController::GetHitTestScrubPixelMetrics

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 444 · prototype

```
FScrubberMetrics FSequencerTimeSliderController::GetHitTestScrubPixelMetrics(const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093691)

<a id="sym-1098375"></a>

## FSequencerTimeSliderController::ResetMouseInput

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 446 · prototype

```
void FSequencerTimeSliderController::ResetMouseInput()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093788)

<a id="sym-1098376"></a>

## FContextMenuSuppressor::FContextMenuSuppressor

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 521 · function

```
FContextMenuSuppressor::FContextMenuSuppressor(TSharedRef<FSequencerTimeSliderController> InTimeSliderController)
```

AST · строки 521–525

```
522 Инициализирует — : TimeSliderController(InTimeSliderController)
524 Операция — ++TimeSliderController->ContextMenuSuppression
```

<a id="sym-1098377"></a>

## FContextMenuSuppressor::~FContextMenuSuppressor

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 526 · function

```
FContextMenuSuppressor::~FContextMenuSuppressor()
```

AST · строки 526–529

```
528 Операция — --TimeSliderController->ContextMenuSuppression
```

<a id="sym-1098378"></a>

## FContextMenuSuppressor::FContextMenuSuppressor

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 532 · prototype

```
FContextMenuSuppressor::FContextMenuSuppressor(const FContextMenuSuppressor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1098379"></a>

## FContextMenuSuppressor::operator =

Source/Editor/Sequencer/Public/SequencerTimeSliderController.h, строка 533 · prototype

```
FContextMenuSuppressor & FContextMenuSuppressor::operator =(const FContextMenuSuppressor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1098380"></a>

## UE::Sequencer::FCreateBindingParams::FCreateBindingParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 46 · function

```
UE::Sequencer::FCreateBindingParams::FCreateBindingParams(const FString & InBindingNameOverride)
```

AST · строки 46–48

```
47 Инициализирует — : BindingNameOverride(InBindingNameOverride)
48 Пустое тело функции.
```

<a id="sym-1098381"></a>

## UE::Sequencer::FCreateBindingParams::FCreateBindingParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 50 · function

```
UE::Sequencer::FCreateBindingParams::FCreateBindingParams()
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-1098382"></a>

## UE::Sequencer::FCreateBindingParams::Name

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 53 · function

```
FCreateBindingParams & UE::Sequencer::FCreateBindingParams::Name(FString && InName)
```

Границы Ctags · строки 53–57

```
55 Записывает в BindingNameOverride значение MoveTemp(InName)
56 Возвращает *this
```

<a id="sym-1098383"></a>

## UE::Sequencer::FCreateBindingParams::Folder

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 58 · function

```
FCreateBindingParams & UE::Sequencer::FCreateBindingParams::Folder(const FName & InFolder)
```

Границы Ctags · строки 58–62

```
60 Записывает в DesiredFolder значение InFolder
61 Возвращает *this
```

<a id="sym-1098384"></a>

## UE::Sequencer::GetPathToObject

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 88 · prototype

```
bool UE::Sequencer::GetPathToObject(UObject * InObject,TArray<UObject * > & OutObjectPath)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093800)

<a id="sym-1098385"></a>

## FMovieScenePasteFoldersParams::FMovieScenePasteFoldersParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 98 · function

```
FMovieScenePasteFoldersParams::FMovieScenePasteFoldersParams()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1098386"></a>

## FMovieScenePasteFoldersParams::FMovieScenePasteFoldersParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 99 · function

```
FMovieScenePasteFoldersParams::FMovieScenePasteFoldersParams(UMovieSceneSequence * InSequence,UMovieSceneFolder * InParentFolder=nullptr)
```

AST · строки 99–101

```
100 Инициализирует — : Sequence(InSequence) , ParentFolder(InParentFolder)
101 Пустое тело функции.
```

<a id="sym-1098387"></a>

## FMovieScenePasteSectionsParams::FMovieScenePasteSectionsParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 130 · function

```
FMovieScenePasteSectionsParams::FMovieScenePasteSectionsParams()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1098388"></a>

## FMovieScenePasteSectionsParams::FMovieScenePasteSectionsParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 131 · function

```
FMovieScenePasteSectionsParams::FMovieScenePasteSectionsParams(const TArray<UMovieSceneTrack * > & InTracks,const TArray<int32> & InTrackRowIndices,FFrameTime InTime)
```

AST · строки 131–134

```
132 Инициализирует — : Tracks(InTracks) , TrackRowIndices(InTrackRowIndices) , Time(InTime)
134 Пустое тело функции.
```

<a id="sym-1098389"></a>

## FMovieScenePasteSectionsParams::AddTarget

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 150 · prototype

```
void FMovieScenePasteSectionsParams::AddTarget(UMovieSceneTrack * Track,int32 RowIndex=INDEX_NONE,UMovieSceneDecorationContainerObject * DecorationContainer=nullptr,UObject * PreferredDecoration=nullptr)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093789)

Комментарий исходника

```
Append a paste target. Decoration info is recorded in DecorationTargets only when at least one of Container / PreferredDecoration is supplied.
```

<a id="sym-1098390"></a>

## FMovieScenePasteDecorationsParams::FMovieScenePasteDecorationsParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 163 · function

```
FMovieScenePasteDecorationsParams::FMovieScenePasteDecorationsParams()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1098391"></a>

## FMovieScenePasteDecorationsParams::FMovieScenePasteDecorationsParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 164 · function

```
FMovieScenePasteDecorationsParams::FMovieScenePasteDecorationsParams(const TArray<UMovieSceneDecorationContainerObject * > & InContainers)
```

AST · строки 164–165

```
165 Инициализирует — : Containers(InContainers)
165 Пустое тело функции.
```

<a id="sym-1098392"></a>

## FMovieScenePasteTracksParams::FMovieScenePasteTracksParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 178 · function

```
FMovieScenePasteTracksParams::FMovieScenePasteTracksParams()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1098393"></a>

## FMovieScenePasteTracksParams::FMovieScenePasteTracksParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 179 · function

```
FMovieScenePasteTracksParams::FMovieScenePasteTracksParams(UMovieSceneSequence * InSequence,const TArray<FMovieSceneBindingProxy> & InBindings=TArray<FMovieSceneBindingProxy> (),UMovieSceneFolder * InParentFolder=nullptr,const TArray<UMovieSceneFolder * > & InFolders=TArray<UMovieSceneFolder * > ())
```

AST · строки 179–183

```
180 Инициализирует — : Sequence(InSequence) , Bindings(InBindings) , ParentFolder(InParentFolder) , Folders(InFolders)
183 Пустое тело функции.
```

<a id="sym-1098394"></a>

## FMovieScenePasteBindingsParams::FMovieScenePasteBindingsParams

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 204 · function

```
FMovieScenePasteBindingsParams::FMovieScenePasteBindingsParams(const TArray<FMovieSceneBindingProxy> & InBindings=TArray<FMovieSceneBindingProxy> (),UMovieSceneFolder * InParentFolder=nullptr,const TArray<UMovieSceneFolder * > & InFolders=TArray<UMovieSceneFolder * > (),bool bInDuplicateExistingActors=false)
```

AST · строки 204–208

```
205 Инициализирует — : Bindings(InBindings) , ParentFolder(InParentFolder) , Folders(InFolders) , bDuplicateExistingActors(bInDuplicateExistingActors)
208 Пустое тело функции.
```

<a id="sym-1098395"></a>

## FSequencerChangeBindingInfo::FSequencerChangeBindingInfo

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 232 · function

```
FSequencerChangeBindingInfo::FSequencerChangeBindingInfo()
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1098396"></a>

## FSequencerChangeBindingInfo::FSequencerChangeBindingInfo

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 233 · function

```
FSequencerChangeBindingInfo::FSequencerChangeBindingInfo(FGuid InBindingID,int32 InBindingIndex)
```

AST · строки 233–235

```
234 Инициализирует — : BindingID(InBindingID) , BindingIndex(InBindingIndex)
235 Пустое тело функции.
```

<a id="sym-1098397"></a>

## FOpenSequencerWatcher::DoStartup

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 254 · prototype

```
UE_API void FOpenSequencerWatcher::DoStartup(TFunction<void ()> StartupComplete)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093928)

Комментарий исходника

```
Begin watching the sequencer.

@param OnStartup - will be called when we start listening for sequencer events. This will always be after engine startup if called during module load; otherwise it will be immediately called.
```

<a id="sym-1098398"></a>

## FOpenSequencerWatcher::OnSequencerCreated

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 257 · prototype

```
UE_API void FOpenSequencerWatcher::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093930)

Комментарий исходника

```
Invoked when a new sequencer is created.
```

<a id="sym-1098399"></a>

## FOpenSequencerWatcher::OnSequencerClosed

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 260 · prototype

```
UE_API void FOpenSequencerWatcher::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093931)

Комментарий исходника

```
Registered delegate when a sequencer is closed.
```

<a id="sym-1098400"></a>

## FSequencerUtilities::MakeAddButton

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 279 · prototype

```
UE_API TSharedRef<SWidget> FSequencerUtilities::MakeAddButton(FText HoverText,FOnGetContent MenuContent,const TAttribute<bool> & HoverState,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093802)

Комментарий исходника

```
Creates a button (used for +Section) that opens a ComboButton with a user-defined sub-menu content.
```

<a id="sym-1098401"></a>

## FSequencerUtilities::MakeAddButton

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 282 · prototype

```
UE_API TSharedRef<SWidget> FSequencerUtilities::MakeAddButton(FText HoverText,FOnClicked OnClicked,const TAttribute<bool> & HoverState,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093804)

Комментарий исходника

```
Creates a button (used for +Section) that fires a user-defined OnClick response with no sub-menu.
```

<a id="sym-1098402"></a>

## FSequencerUtilities::MakeTimeWarpMenuEntry

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 284 · prototype

```
UE_API void FSequencerUtilities::MakeTimeWarpMenuEntry(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093806)

<a id="sym-1098403"></a>

## FSequencerUtilities::PopulateTimeWarpSubMenu

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 286 · prototype

```
UE_API void FSequencerUtilities::PopulateTimeWarpSubMenu(FMenuBuilder & MenuBuilder,TFunction<void (TSubclassOf<UMovieSceneTimeWarpGetter>)> OnTimeWarpPicked)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093807)

<a id="sym-1098404"></a>

## FSequencerUtilities::PopulateTimeWarpChannelSubMenu

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 289 · prototype

```
UE_API void FSequencerUtilities::PopulateTimeWarpChannelSubMenu(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::ITrackExtension> TrackModel)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093809)

<a id="sym-1098405"></a>

## FSequencerUtilities::PopulateTimeWarpChannelSubMenu

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 291 · prototype

```
UE_API void FSequencerUtilities::PopulateTimeWarpChannelSubMenu(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::ISectionOwnerExtension> SectionOwner)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093810)

<a id="sym-1098406"></a>

## FSequencerUtilities::CreateNewSection

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 293 · prototype

```
UE_API void FSequencerUtilities::CreateNewSection(UMovieSceneTrack * InTrack,TWeakPtr<ISequencer> InSequencer,int32 InRowIndex,EMovieSceneBlendType InBlendType)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093812)

<a id="sym-1098407"></a>

## FSequencerUtilities::PopulateMenu_CreateNewSection

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 295 · prototype

```
UE_API void FSequencerUtilities::PopulateMenu_CreateNewSection(FMenuBuilder & MenuBuilder,int32 RowIndex,UMovieSceneTrack * Track,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093813)

<a id="sym-1098408"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 297 · prototype

```
UE_API void FSequencerUtilities::PopulateMenu_BlenderSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093816)

<a id="sym-1098409"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 299 · prototype

```
UE_API void FSequencerUtilities::PopulateMenu_SetBlendType(FMenuBuilder & MenuBuilder,UMovieSceneSection * Section,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093821)

<a id="sym-1098410"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 301 · prototype

```
UE_API void FSequencerUtilities::PopulateMenu_SetBlendType(FMenuBuilder & MenuBuilder,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InSections,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093822)

<a id="sym-1098411"></a>

## FSequencerUtilities::GetAssociatedLevelSequenceMapPackages

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 303 · prototype

```
UE_API TArray<FString> FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(const ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093827)

<a id="sym-1098412"></a>

## FSequencerUtilities::GetAssociatedLevelSequenceMapPackages

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 304 · prototype

```
UE_API TArray<FString> FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(FName LevelSequencePackageName)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093828)

<a id="sym-1098413"></a>

## FSequencerUtilities::GetUniqueName

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 310 · prototype

```
UE_API FName FSequencerUtilities::GetUniqueName(FName CandidateName,const TArray<FName> & ExistingNames)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093826)

Комментарий исходника

```
Generates a unique FName from a candidate name given a set of already existing names.  
The name is made unique by appending a number to the end.
```

<a id="sym-1098414"></a>

## FSequencerUtilities::AddActors

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 313 · prototype

```
UE_API TArray<FGuid> FSequencerUtilities::AddActors(TSharedRef<ISequencer> Sequencer,const TArray<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093837)

Комментарий исходника

```
Add existing actors to Sequencer
```

<a id="sym-1098415"></a>

## FSequencerUtilities::CreateCamera

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 316 · prototype

```
UE_API FGuid FSequencerUtilities::CreateCamera(TSharedRef<ISequencer> Sequencer,const bool bSpawnable,ACineCameraActor * & OutActor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093835)

Комментарий исходника

```
Create a new camera actor and add it to Sequencer
```

<a id="sym-1098416"></a>

## FSequencerUtilities::CreateCameraWithRig

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 319 · prototype

```
UE_API FGuid FSequencerUtilities::CreateCameraWithRig(TSharedRef<ISequencer> Sequencer,AActor * Actor,const bool bSpawnable,ACineCameraActor * & OutActor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093836)

Комментарий исходника

```
Create a new camera from a rig and add it to Sequencer
```

<a id="sym-1098417"></a>

## FSequencerUtilities::MakeNewSpawnable

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 321 · prototype

```
UE_API FGuid FSequencerUtilities::MakeNewSpawnable(TSharedRef<ISequencer> Sequencer,UObject & SourceObject,UActorFactory * ActorFactory=nullptr,bool bSetupDefaults=true,FName SpawnableName=NAME_None)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093834)

<a id="sym-1098418"></a>

## FSequencerUtilities::ConvertToSpawnable

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 324 · prototype

```
UE_API TArray<FMovieSceneSpawnable * > FSequencerUtilities::ConvertToSpawnable(TSharedRef<ISequencer> Sequencer,FGuid PossessableGuid)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093838)

Комментарий исходника

```
Convert the requested object binding to old-style spawnable. If there are multiple objects assigned to the possessable, multiple spawnables will be created
```

<a id="sym-1098419"></a>

## FSequencerUtilities::CanConvertToPossessable

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 327 · prototype

```
UE_API bool FSequencerUtilities::CanConvertToPossessable(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,int32 BindingIndex=0)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093922)

Комментарий исходника

```
Convert the requested object binding and object binding index to a possessable
```

<a id="sym-1098420"></a>

## FSequencerUtilities::ConvertToPossessable

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 328 · prototype

```
UE_API FMovieScenePossessable * FSequencerUtilities::ConvertToPossessable(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,int32 BindingIndex=0)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093839)

<a id="sym-1098421"></a>

## FSequencerUtilities::CanConvertToCustomBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 331 · prototype

```
UE_API bool FSequencerUtilities::CanConvertToCustomBinding(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,TSubclassOf<UMovieSceneCustomBinding> CustomBindingType,int32 BindingIndex=0)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093923)

Комментарий исходника

```
Convert the selected object binding and object binding index to a custom binding of the chosen type.
```

<a id="sym-1098422"></a>

## FSequencerUtilities::ConvertToCustomBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 332 · prototype

```
UE_API FMovieScenePossessable * FSequencerUtilities::ConvertToCustomBinding(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,TSubclassOf<UMovieSceneCustomBinding> CustomBindingType,int32 BindingIndex=0)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093841)

<a id="sym-1098423"></a>

## FSequencerUtilities::CopyFolders

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 335 · prototype

```
UE_API void FSequencerUtilities::CopyFolders(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneFolder * > & Folders,FString & FoldersExportedText,FString & TracksExportedText,FString & ObjectsExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093849)

Комментарий исходника

```
Copy/paste folders
```

<a id="sym-1098424"></a>

## FSequencerUtilities::PasteFolders

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 336 · prototype

```
UE_API bool FSequencerUtilities::PasteFolders(const FString & TextToImport,FMovieScenePasteFoldersParams PasteFoldersParams,TArray<UMovieSceneFolder * > & OutFolders,TArray<FNotificationInfo> & OutErrors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093854)

<a id="sym-1098425"></a>

## FSequencerUtilities::CanPasteFolders

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 337 · prototype

```
UE_API bool FSequencerUtilities::CanPasteFolders(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093855)

<a id="sym-1098426"></a>

## FSequencerUtilities::CopyFolders

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 340 · prototype

```
UE_API void FSequencerUtilities::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093846)

<a id="sym-1098427"></a>

## FSequencerUtilities::CopyTracks

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 343 · prototype

```
UE_API void FSequencerUtilities::CopyTracks(const TArray<UMovieSceneTrack * > & Tracks,const TArray<UMovieSceneFolder * > & InFolders,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093856)

Комментарий исходника

```
Copy/paste tracks
```

<a id="sym-1098428"></a>

## FSequencerUtilities::PasteTracks

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 344 · prototype

```
UE_API bool FSequencerUtilities::PasteTracks(const FString & TextToImport,FMovieScenePasteTracksParams PasteTracksParams,TArray<UMovieSceneTrack * > & OutTracks,TArray<FNotificationInfo> & OutErrors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093861)

<a id="sym-1098429"></a>

## FSequencerUtilities::CanPasteTracks

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 345 · prototype

```
UE_API bool FSequencerUtilities::CanPasteTracks(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093862)

<a id="sym-1098430"></a>

## FSequencerUtilities::CopySections

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 348 · prototype

```
UE_API void FSequencerUtilities::CopySections(const TArray<UMovieSceneSection * > & Sections,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093863)

Комментарий исходника

```
Copy/paste sections
```

<a id="sym-1098431"></a>

## FSequencerUtilities::PasteSections

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 349 · prototype

```
UE_API bool FSequencerUtilities::PasteSections(const FString & TextToImport,FMovieScenePasteSectionsParams PasteSectionsParams,TArray<UMovieSceneSection * > & OutSections,TArray<FNotificationInfo> & OutErrors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093868)

<a id="sym-1098432"></a>

## FSequencerUtilities::CanPasteSections

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 350 · prototype

```
UE_API bool FSequencerUtilities::CanPasteSections(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093871)

<a id="sym-1098433"></a>

## FSequencerUtilities::CopyDecorations

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 353 · prototype

```
UE_API void FSequencerUtilities::CopyDecorations(const TArray<UObject * > & Decorations,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093872)

Комментарий исходника

```
Copy/paste decorations
```

<a id="sym-1098434"></a>

## FSequencerUtilities::PasteDecorations

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 354 · prototype

```
UE_API bool FSequencerUtilities::PasteDecorations(const FString & TextToImport,FMovieScenePasteDecorationsParams PasteDecorationsParams,TArray<UObject * > & OutDecorations,TArray<FNotificationInfo> & OutErrors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093877)

<a id="sym-1098435"></a>

## FSequencerUtilities::CanPasteDecorations

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 355 · prototype

```
UE_API bool FSequencerUtilities::CanPasteDecorations(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093879)

<a id="sym-1098436"></a>

## FSequencerUtilities::CopyBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 358 · prototype

```
UE_API void FSequencerUtilities::CopyBindings(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & Bindings,const TArray<UMovieSceneFolder * > & InFolders,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093881)

Комментарий исходника

```
Copy/paste object bindings
```

<a id="sym-1098437"></a>

## FSequencerUtilities::CopyBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 359 · prototype

```
UE_API void FSequencerUtilities::CopyBindings(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & Bindings,const TArray<UMovieSceneFolder * > & InFolders,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093882)

<a id="sym-1098438"></a>

## FSequencerUtilities::PasteBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 360 · prototype

```
UE_API bool FSequencerUtilities::PasteBindings(const FString & TextToImport,TSharedRef<ISequencer> Sequencer,FMovieScenePasteBindingsParams PasteBindingsParams,TArray<FMovieSceneBindingProxy> & OutBindings,TArray<FNotificationInfo> & OutErrors)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093890)

<a id="sym-1098439"></a>

## FSequencerUtilities::CanPasteBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 361 · prototype

```
UE_API bool FSequencerUtilities::CanPasteBindings(TSharedRef<ISequencer> Sequencer,const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093892)

<a id="sym-1098440"></a>

## FSequencerUtilities::GetPasteBindingsObjectNames

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 362 · prototype

```
UE_API TArray<FString> FSequencerUtilities::GetPasteBindingsObjectNames(TSharedRef<ISequencer> Sequencer,const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093893)

<a id="sym-1098441"></a>

## FSequencerUtilities::FindResolutionContext

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 367 · prototype

```
UE_API UObject * FSequencerUtilities::FindResolutionContext(TSharedRef<ISequencer> Sequencer,UMovieSceneSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentGuid,UObject * InPlaybackContext)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093895)

<a id="sym-1098442"></a>

## FSequencerUtilities::CreateBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 374 · prototype

```
UE_API FGuid FSequencerUtilities::CreateBinding(TSharedRef<ISequencer> Sequencer,UObject & InObject,const UE::Sequencer::FCreateBindingParams & Params=UE::Sequencer::FCreateBindingParams ())
```

[Разбор связанной реализации](symbols-1094.md#sym-1093896)

Комментарий исходника

```
Utility functions for managing bindings
```

<a id="sym-1098443"></a>

## FSequencerUtilities::CreateOrReplaceBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 375 · prototype

```
UE_API FGuid FSequencerUtilities::CreateOrReplaceBinding(TSharedRef<ISequencer> Sequencer,UObject * Object,const UE::Sequencer::FCreateBindingParams & Params=UE::Sequencer::FCreateBindingParams ())
```

[Разбор связанной реализации](symbols-1094.md#sym-1093897)

<a id="sym-1098444"></a>

## FSequencerUtilities::CreateOrReplaceBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 376 · prototype

```
UE_API FGuid FSequencerUtilities::CreateOrReplaceBinding(TSharedPtr<ISequencer> Sequencer,UMovieSceneSequence * Sequence,UObject * Object,const UE::Sequencer::FCreateBindingParams & Params=UE::Sequencer::FCreateBindingParams ())
```

[Разбор связанной реализации](symbols-1094.md#sym-1093898)

<a id="sym-1098445"></a>

## FSequencerUtilities::UpdateBindingIDs

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 377 · prototype

```
UE_API void FSequencerUtilities::UpdateBindingIDs(TSharedRef<ISequencer> Sequencer,FGuid OldGuid,FGuid NewGuid)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093899)

<a id="sym-1098446"></a>

## FSequencerUtilities::AssignActor

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 378 · prototype

```
UE_API FGuid FSequencerUtilities::AssignActor(TSharedRef<ISequencer> Sequencer,AActor * Actor,FGuid InObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093900)

<a id="sym-1098447"></a>

## FSequencerUtilities::AddActorsToBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 379 · prototype

```
UE_API void FSequencerUtilities::AddActorsToBinding(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093902)

<a id="sym-1098448"></a>

## FSequencerUtilities::AddObjectsToBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 380 · prototype

```
UE_API void FSequencerUtilities::AddObjectsToBinding(TSharedRef<ISequencer> Sequencer,const TArray<UObject * > & Objects,const FMovieSceneBindingProxy & ObjectBinding,UObject * ResolutionContext)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093904)

<a id="sym-1098449"></a>

## FSequencerUtilities::ReplaceBindingWithActors

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 381 · prototype

```
UE_API void FSequencerUtilities::ReplaceBindingWithActors(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093905)

<a id="sym-1098450"></a>

## FSequencerUtilities::RemoveActorsFromBinding

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 382 · prototype

```
UE_API void FSequencerUtilities::RemoveActorsFromBinding(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093906)

<a id="sym-1098451"></a>

## FSequencerUtilities::RemoveAllBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 383 · prototype

```
UE_API void FSequencerUtilities::RemoveAllBindings(TSharedRef<ISequencer> Sequencer,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093907)

<a id="sym-1098452"></a>

## FSequencerUtilities::RemoveInvalidBindings

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 384 · prototype

```
UE_API void FSequencerUtilities::RemoveInvalidBindings(TSharedRef<ISequencer> Sequencer,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093908)

<a id="sym-1098453"></a>

## FSequencerUtilities::BakeTransform

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 386 · prototype

```
UE_API bool FSequencerUtilities::BakeTransform(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & ObjectBindings,const FBakingAnimationKeySettings & InSettings)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093910)

<a id="sym-1098454"></a>

## FSequencerUtilities::ShowReadOnlyError

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 389 · prototype

```
UE_API void FSequencerUtilities::ShowReadOnlyError()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093911)

Комментарий исходника

```
Show a read only error if the movie scene is locked
```

<a id="sym-1098455"></a>

## FSequencerUtilities::ShowSpawnableNotAllowedError

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 392 · prototype

```
UE_API void FSequencerUtilities::ShowSpawnableNotAllowedError()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093912)

Комментарий исходника

```
Show an error if spawnable is not allowed in a movie scene
```

<a id="sym-1098456"></a>

## FSequencerUtilities::SaveCurrentMovieSceneAs

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 396 · prototype

```
UE_API void FSequencerUtilities::SaveCurrentMovieSceneAs(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093913)

Комментарий исходника

```
Methods exposing FSequencer functionality outside of the Sequencer module.
This is needed while things are moving into view-models here and there, step by step.
```

<a id="sym-1098457"></a>

## FSequencerUtilities::SynchronizeExternalSelectionWithSequencerSelection

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 397 · prototype

```
UE_API void FSequencerUtilities::SynchronizeExternalSelectionWithSequencerSelection(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093914)

<a id="sym-1098458"></a>

## FSequencerUtilities::GetTimeBounds

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 398 · prototype

```
UE_API TRange<FFrameNumber> FSequencerUtilities::GetTimeBounds(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093915)

<a id="sym-1098459"></a>

## FSequencerUtilities::AddChangeClassMenu

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 401 · prototype

```
UE_API void FSequencerUtilities::AddChangeClassMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToConvert,TFunction<void ()> OnBindingChanged)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093916)

Комментарий исходника

```
Functions allowing menus to be built for modifying bindings
```

<a id="sym-1098460"></a>

## FSequencerUtilities::HandleTemplateActorClassPicked

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 402 · prototype

```
UE_API void FSequencerUtilities::HandleTemplateActorClassPicked(UClass * ChosenClass,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToConvert,TFunction<void ()> OnBindingChanged)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093921)

<a id="sym-1098461"></a>

## FSequencerUtilities::GetMovieSceneSequence

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 405 · prototype

```
UE_API UMovieSceneSequence * FSequencerUtilities::GetMovieSceneSequence(TSharedPtr<ISequencer> & InSequencer,const FMovieSceneSequenceID & SequenceID)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093924)

Комментарий исходника

```
Get a movie scene sequence from a FMovideSceneSequenceID
```

<a id="sym-1098462"></a>

## FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 408 · prototype

```
UE_API void FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneSection * > & Sections)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093925)

Комментарий исходника

```
Snap sections to timeline using source timecode
```

<a id="sym-1098463"></a>

## FSequencerUtilities::SyncSectionsUsingSourceTimecode

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 411 · prototype

```
UE_API void FSequencerUtilities::SyncSectionsUsingSourceTimecode(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneSection * > & Sections)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093926)

Комментарий исходника

```
Sync section using source timecode
```

<a id="sym-1098464"></a>

## FSequencerUtilities::FixActorReferences

Source/Editor/Sequencer/Public/SequencerUtilities.h, строка 414 · prototype

```
UE_API void FSequencerUtilities::FixActorReferences(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093927)

Комментарий исходника

```
Attempts to automatically fix up broken actor references in the current scene
```

<a id="sym-1098465"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEnumerateAdditionalSimpleViewSelectedModels,const ISequencer &,TFunctionRef<bool (const UE::Sequencer::FViewModelPtr &)>)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnumerateAdditionalSimpleViewSelectedModels,const ISequencer &,TFunctionRef<bool (const UE::Sequencer::FViewModelPtr &)>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1098466"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterChannelFilter

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 43 · prototype

```
UE_API FDelegateHandle UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterChannelFilter(ToolableTimeline::FChannelFilterFunction && InFilter)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093970)

Комментарий исходника

```
Registers a new channel filter function to be applied in the Sequencer's Simple View and triggers
a notification to signal the change in filters.

@param InFilter The channel filter function to be registered. This function determines
                whether a channel will be included based on custom filtering logic.
@return A handle representing the registered channel filter, which can be used to
        identify and unregister the filter later if needed.
```

<a id="sym-1098467"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 51 · prototype

```
UE_API void UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093971)

Комментарий исходника

```
Unregisters a channel filter from the Sequencer Simple View using the specified delegate handle
and triggers a notification to signal the change in filters.

@param InDelegateHandle The handle of the channel filter to be unregistered.
```

<a id="sym-1098468"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredChannelFilters

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 58 · prototype

```
TArray<ToolableTimeline::FRegisteredChannelFilter> & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredChannelFilters()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093967)

Комментарий исходника

```
Retrieves the collection of registered channel filters.

@return A reference to the static array containing all registered channel filters.
```

<a id="sym-1098469"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnChannelFiltersChanged

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 63 · prototype

```
UE_API FSimpleMulticastDelegate & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnChannelFiltersChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093968)

Комментарий исходника

```
@return A reference to the multicast delegate that is broadcast whenever channel filters are updated.
```

<a id="sym-1098470"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterAdditionalSelectedModels

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 72 · prototype

```
UE_API FDelegateHandle UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterAdditionalSelectedModels(FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate && InDelegate)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093973)

Комментарий исходника

```
Registers a delegate that contributes additional selected view models to the Sequencer Simple View.

@param InDelegate The delegate to register.
@return A handle representing the registered delegate, which can be used to
        identify and unregister the delegate later if needed.
```

<a id="sym-1098471"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 79 · prototype

```
UE_API void UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093974)

Комментарий исходника

```
Unregisters an additional selected view model delegate from the Sequencer Simple View.

@param InDelegateHandle The handle of the delegate to be unregistered.
```

<a id="sym-1098472"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 84 · prototype

```
UE_API FSimpleMulticastDelegate & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093969)

Комментарий исходника

```
@return A reference to the multicast delegate that is broadcast whenever additional selected view models are updated.
```

<a id="sym-1098473"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 89 · prototype

```
UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender()
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098474"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::~FSequencerSimpleViewExtender

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 90 · prototype

```
UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::~FSequencerSimpleViewExtender()
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098475"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 91 · prototype

```
UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender(const FSequencerSimpleViewExtender &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098476"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 92 · prototype

```
UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::FSequencerSimpleViewExtender(FSequencerSimpleViewExtender &&)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1098477"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::operator =

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 93 · prototype

```
FSequencerSimpleViewExtender & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::operator =(const FSequencerSimpleViewExtender &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1098478"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::operator =

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 94 · prototype

```
FSequencerSimpleViewExtender & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::operator =(FSequencerSimpleViewExtender &&)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1098479"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredAdditionalSelectedModels

Source/Editor/Sequencer/Public/SimpleView/SequencerSimpleViewExtender.h, строка 97 · prototype

```
UE_API TMap<FDelegateHandle,FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate> & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredAdditionalSelectedModels()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093975)

Комментарий исходника

```
Retrieves the collection of registered additional selected view model delegates.
```

<a id="sym-1098480"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 18 · prototype

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu(UToolMenu * InMenu,ETrailCategory Category=ETrailCategory::All)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095522)

Комментарий исходника

```
Populates a UToolMenu with the full motion trail settings submenu content:
path mode radio buttons, pinning management, trail style, and advanced options.
Category scopes the pin/unpin actions to the relevant trail type.
```

<a id="sym-1098481"></a>

## UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 23 · prototype

```
FToolUIAction UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095532)

Комментарий исходника

```
Creates the toggle action for a trail category toolbar button.
Toggles bShowTrails on/off and per-category visibility.
Also handles modifier keys (Shift=pin, Ctrl=replace pin, Alt=unpin).
```

<a id="sym-1098482"></a>

## UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 28 · prototype

```
void UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry(const FName & InMenuName,const FName & OwnerName,const FName & EntryName,const FText & Label,const FText & Tooltip,ETrailCategory Category)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095536)

Комментарий исходника

```
Registers a motion trails submenu entry on the given toolbar menu.
Each entry controls visibility for the specified trail category.
EntryName must be unique per toolbar (e.g., "ControlRigTrails", "MixerTrails").
```

<a id="sym-1098483"></a>

## UE::Sequencer::MotionTrailMenu::UnregisterMotionPathsToolbarEntry

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 37 · prototype

```
void UE::Sequencer::MotionTrailMenu::UnregisterMotionPathsToolbarEntry(const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095538)

Комментарий исходника

```
Unregisters toolbar entries previously registered with RegisterMotionPathsToolbarEntry.
```

<a id="sym-1098484"></a>

## UE::Sequencer::MotionTrailMenu::CreatePropertyWidget

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 42 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::CreatePropertyWidget(UObject * Settings,FName PropertyName)
```

AST · строки 42–90

```
45 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<NumericType>) .MinValue(0) .MaxValue(100) .MinDesiredWidth(50) .ToolTipText_Lambda( [Settings, PropertyName]() -> FText { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); NumericType Value = Binding.GetCurrentValue<NumericType>(*Settings); return FText::AsNumber(Value); } ) .Value_Lambda( [Settings, PropertyName]() -> NumericType { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); NumericType Value = Binding.GetCurrentValue<NumericType>(*Settings); return Value; } ) .OnValueChanged_Lambda( [Settings, PropertyName](NumericType InValue) { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); Binding.CallFunction<NumericType>(*Settings, InValue); FPropertyChangedEvent Event(Binding.GetProperty(*Settings)); Settings->PostEditChangeProperty(Event); } ) ] ] ]
```

<a id="sym-1098485"></a>

## UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30102

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 63 · function

```
FText UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30102()
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [Settings, PropertyName]
64 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
65 Объявляет — NumericType Value = Binding.GetCurrentValue<NumericType>(*Settings);
66 Возвращает FText::AsNumber(Value)
```

<a id="sym-1098486"></a>

## UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30202

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 71 · function

```
NumericType UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30202()
```

Лямбда AST · строки 71–75

```
70 Захват лямбды — [Settings, PropertyName]
72 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
73 Объявляет — NumericType Value = Binding.GetCurrentValue<NumericType>(*Settings);
74 Возвращает Value
```

<a id="sym-1098487"></a>

## UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30302

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 79 · function

```
UE::Sequencer::MotionTrailMenu::CreatePropertyWidget::__anon734de9f30302(NumericType InValue)
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [Settings, PropertyName]
80 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
81 Вызывает Binding.CallFunction<NumericType>(*Settings, InValue)
82 Объявляет — FPropertyChangedEvent Event(Binding.GetProperty(*Settings));
83 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1098488"></a>

## UE::Sequencer::MotionTrailMenu::CreateProperty

Source/Editor/Sequencer/Public/Tools/MotionTrailMenuHelpers.h, строка 93 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::CreateProperty(UObject * Settings,FName PropertyName,FName Label)
```

AST · строки 93–97

```
95 Объявляет — FText Text = FText::FromString(Label.ToString());
96 Возвращает FToolMenuEntry::InitWidget(PropertyName, CreatePropertyWidget<NumericType>(Settings, PropertyName), Text)
```

<a id="sym-1098489"></a>

## UMotionTrailToolOptions::UMotionTrailToolOptions

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 45 · function

```
UMotionTrailToolOptions::UMotionTrailToolOptions()
```

AST · строки 45–74

```
46 Инициализирует — : bShowTrails(false) , bShowSelectedTrails(false) , TrailStyle(EMotionTrailTrailStyle::Default) , DefaultColor(.22f, 0.15f, 1.0f) , TimePreColor(.22f, 0.35f, 0.8f) , TimePostColor(.85f, 0.25f, 0.1f) , DashPreColor(0.2f, 0.9f, 0.3f) , DashPostColor(0.7f, 0.2f, 0.7f) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bShowFullTrail(false) //deprecrated 5.8 PRAGMA_ENABLE_DEPRECATION_WARNINGS , MotionTrailRange(EMotionTrailRange::PlaybackRange) , TrailThickness(0.0f) , FramesBefore(10) , FramesAfter(10) , EvalsPerFrame(1) , bShowKeys(true) , bShowFrameNumber_DEPRECATED(false) , KeyColor(1.0, 1.0, 1.0) , SelectedKeyColor(0.8f, 0.8f, 0.0f) , KeySize(3.0f) , bShowMarks(false) , MarkColor(0.25f, 1.0f, 0.15f) , CurrentFrameMarkColor(0.4f, 0.9f, 0.1f) , MarkSize(5.0) , MaxNumberPinned(10) , bLockMarksToFrames_DEPRECATED(true) , SecondsPerMark_DEPRECATED(0.1)
74 Пустое тело функции.
```

<a id="sym-1098490"></a>

## UMotionTrailToolOptions::PostEditChangeProperty

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 178 · function

```
void UMotionTrailToolOptions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 178–183

```
180 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
181 Вызывает OnDisplayPropertyChanged.Broadcast(PropertyName)
182 Вызывает SaveConfig()
```

<a id="sym-1098491"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 185 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisplayPropertyChanged,FName)
```

Явное объявление · строки 185–185

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisplayPropertyChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098492"></a>

## UMotionTrailToolOptions::GetTrailOptions

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 188 · function

```
UMotionTrailToolOptions * UMotionTrailToolOptions::GetTrailOptions()
```

AST · строки 188–188

```
188 Возвращает GetMutableDefault<UMotionTrailToolOptions>()
```

<a id="sym-1098493"></a>

## UMotionTrailToolOptions::FPinnedTrail::operator ==

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 200 · function

```
bool UMotionTrailToolOptions::FPinnedTrail::operator ==(const FGuid & InId) const
```

Результат определяет оператор == для левого операнда TrailGuid и правого операнда InId.

AST · строки 200–200

```
200 Возвращает TrailGuid == InId
```

<a id="sym-1098494"></a>

## UMotionTrailToolOptions::ResetPinnedItems

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 203 · prototype

```
UE_API void UMotionTrailToolOptions::ResetPinnedItems()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095542)

<a id="sym-1098495"></a>

## UMotionTrailToolOptions::GetNumPinned

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 204 · prototype

```
UE_API int32 UMotionTrailToolOptions::GetNumPinned() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095540)

<a id="sym-1098496"></a>

## UMotionTrailToolOptions::GetPinnedTrail

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 205 · prototype

```
UE_API FPinnedTrail * UMotionTrailToolOptions::GetPinnedTrail(int32 Index)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095541)

<a id="sym-1098497"></a>

## UMotionTrailToolOptions::GetIndexFromGuid

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 207 · prototype

```
UE_API int32 UMotionTrailToolOptions::GetIndexFromGuid(FGuid InGuid) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095544)

<a id="sym-1098498"></a>

## UMotionTrailToolOptions::PinSelection

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 208 · prototype

```
UE_API void UMotionTrailToolOptions::PinSelection(ETrailCategory Category=ETrailCategory::All) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095545)

<a id="sym-1098499"></a>

## UMotionTrailToolOptions::UnPinSelection

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 209 · prototype

```
UE_API void UMotionTrailToolOptions::UnPinSelection(ETrailCategory Category=ETrailCategory::All)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095546)

<a id="sym-1098500"></a>

## UMotionTrailToolOptions::AddPinned

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 210 · prototype

```
UE_API void UMotionTrailToolOptions::AddPinned(const FPinnedTrail & InPinnedTrail)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095543)

<a id="sym-1098501"></a>

## UMotionTrailToolOptions::PinComponent

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 211 · prototype

```
UE_API void UMotionTrailToolOptions::PinComponent(USceneComponent * InSceneComponent,const FName & InSocketName) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095547)

<a id="sym-1098502"></a>

## UMotionTrailToolOptions::DeletePinned

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 212 · prototype

```
UE_API void UMotionTrailToolOptions::DeletePinned(int32 Index)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095548)

<a id="sym-1098503"></a>

## UMotionTrailToolOptions::DeleteAllPinned

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 213 · prototype

```
UE_API void UMotionTrailToolOptions::DeleteAllPinned(ETrailCategory Category=ETrailCategory::All)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095549)

<a id="sym-1098504"></a>

## UMotionTrailToolOptions::PutPinnnedInSpace

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 214 · prototype

```
UE_API void UMotionTrailToolOptions::PutPinnnedInSpace(int32 Index,AActor * InActor,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095550)

<a id="sym-1098505"></a>

## UMotionTrailToolOptions::SetLinearColor

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 215 · prototype

```
UE_API void UMotionTrailToolOptions::SetLinearColor(int32 Index,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095551)

<a id="sym-1098506"></a>

## UMotionTrailToolOptions::SetHasOffset

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 216 · prototype

```
UE_API void UMotionTrailToolOptions::SetHasOffset(int32 Index,bool bHasOffset)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095552)

<a id="sym-1098507"></a>

## UMotionTrailToolOptions::GetTrailStyles

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 218 · prototype

```
UE_API TArray<TPair<FText,FText>> & UMotionTrailToolOptions::GetTrailStyles()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095553)

Комментарий исходника

```
get name and tooltip name for the color types
```

<a id="sym-1098508"></a>

## UMotionTrailToolOptions::SetTrailStyle

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 219 · prototype

```
UE_API void UMotionTrailToolOptions::SetTrailStyle(int32 Index)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095554)

<a id="sym-1098509"></a>

## UMotionTrailToolOptions::GetTrailStyleIndex

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 220 · prototype

```
UE_API int32 UMotionTrailToolOptions::GetTrailStyleIndex() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095555)

<a id="sym-1098510"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 222 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinSelection,ETrailCategory)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinSelection,ETrailCategory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098511"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 225 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUnPinSelection,ETrailCategory)
```

Явное объявление · строки 225–225

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnPinSelection,ETrailCategory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098512"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 228 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddPinned,FGuid)
```

Явное объявление · строки 228–228

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddPinned,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098513"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 231 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams(FPinComponent,USceneComponent *,FName)
```

Явное объявление · строки 231–231

```
Объявляет многоадресный делегат. Аргументы объявления — (FPinComponent,USceneComponent *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1098514"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 234 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDeletePinned,FGuid)
```

Явное объявление · строки 234–234

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeletePinned,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098515"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 237 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDeleteAllPinned,ETrailCategory)
```

Явное объявление · строки 237–237

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteAllPinned,ETrailCategory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1098516"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 240 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPutPinnedInSpace,FGuid,AActor *,FName)
```

Явное объявление · строки 240–240

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPutPinnedInSpace,FGuid,AActor *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1098517"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 243 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSetLinearColor,FGuid,FLinearColor)
```

Явное объявление · строки 243–243

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetLinearColor,FGuid,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1098518"></a>

## UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/Tools/MotionTrailOptions.h, строка 246 · prototype

```
UMotionTrailToolOptions::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSetHasOffset,FGuid,bool)
```

Явное объявление · строки 246–246

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetHasOffset,FGuid,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1098519"></a>

## SMotionTrailOptions::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Public/Tools/SMotionTrailOptions.h, строка 20 · function

```
SMotionTrailOptions::SLATE_BEGIN_ARGS(SMotionTrailOptions)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1098520"></a>

## SMotionTrailOptions::~SMotionTrailOptions

Source/Editor/Sequencer/Public/Tools/SMotionTrailOptions.h, строка 23 · prototype

```
SLATE_END_ARGS () SMotionTrailOptions::~SMotionTrailOptions()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1098521"></a>

## SMotionTrailOptions::Construct

Source/Editor/Sequencer/Public/Tools/SMotionTrailOptions.h, строка 25 · prototype

```
UE_API void SMotionTrailOptions::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095539)

<a id="sym-1098522"></a>

## FSequencerSelectionAlignmentUtils::CanAlignSelection

Source/Editor/Sequencer/Public/Tools/SequencerSelectionAlignmentUtils.h, строка 14 · prototype

```
bool FSequencerSelectionAlignmentUtils::CanAlignSelection(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095683)

Комментарий исходника

```
Returns true if there is a valid layer bar or key selection. False if there are both layer bars and keys selected.
```

<a id="sym-1098523"></a>

## FSequencerSelectionAlignmentUtils::AlignSelectionToTime

Source/Editor/Sequencer/Public/Tools/SequencerSelectionAlignmentUtils.h, строка 17 · prototype

```
void FSequencerSelectionAlignmentUtils::AlignSelectionToTime(const ISequencer & InSequencer,const FQualifiedFrameTime & InFrameTime,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095684)

Комментарий исходника

```
Aligns the Sequencer selection to a specified time, optionally transacting.
```

<a id="sym-1098524"></a>

## FSequencerSelectionAlignmentUtils::AlignSelectionToPlayhead

Source/Editor/Sequencer/Public/Tools/SequencerSelectionAlignmentUtils.h, строка 20 · prototype

```
void FSequencerSelectionAlignmentUtils::AlignSelectionToPlayhead(const ISequencer & InSequencer,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095685)

Комментарий исходника

```
Aligns the Sequencer selection to the current playhead location, optionally transacting.
```

<a id="sym-1098525"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Sequencer/Public/Tools/TrailCategory.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ETrailCategory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1098526"></a>

## FTrailCategoryRegistry::SetCategoryVisible

Source/Editor/Sequencer/Public/Tools/TrailCategory.h, строка 28 · prototype

```
void FTrailCategoryRegistry::SetCategoryVisible(ETrailCategory Category,bool bVisible)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095706)

<a id="sym-1098527"></a>

## FTrailCategoryRegistry::IsCategoryVisible

Source/Editor/Sequencer/Public/Tools/TrailCategory.h, строка 29 · prototype

```
bool FTrailCategoryRegistry::IsCategoryVisible(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095707)

<a id="sym-1098528"></a>

## FTrailCategoryRegistry::GetVisibleCategories

Source/Editor/Sequencer/Public/Tools/TrailCategory.h, строка 30 · prototype

```
ETrailCategory FTrailCategoryRegistry::GetVisibleCategories()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095708)

<a id="sym-1098529"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamic

Source/Editor/SequencerCore/Private/MVVM/Extensions/DynamicExtensionContainer.cpp, строка 9 · function

```
const void * UE::Sequencer::FDynamicExtensionContainer::CastDynamic(FViewModelTypeID Type) const
```

AST · строки 9–20

```
11 Перебор — for (const FDynamicExtensionInfo& DynamicExtension : DynamicExtensions)
13   Объявляет — const void* Result = DynamicExtension.Extension ? DynamicExtension.TypeTable->Cast(DynamicExtension.Extension.Get(), Type.GetTypeID()) : nullptr;
14   Если (Result)
16     Возвращает Result
19 Возвращает nullptr
```

<a id="sym-1098530"></a>

## UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension

Source/Editor/SequencerCore/Private/MVVM/Extensions/DynamicExtensionContainer.cpp, строка 22 · function

```
void UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension(FViewModelTypeID Type)
```

AST · строки 22–34

```
24 Цикл — for (int32 Index = DynamicExtensions.Num()-1; Index >= 0; --Index)
26   Объявляет — const FDynamicExtensionInfo& DynamicExtension = DynamicExtensions[Index];
27   Если (DynamicExtension.Extension && DynamicExtension.TypeTable->Cast(DynamicExtension.Extension.Get(), Type.GetTypeID()) != nullptr)
30     Записывает в DynamicExtensions[Index].Extension значение nullptr
31     Завершает вызов без значения
```

<a id="sym-1098531"></a>

## UE::Sequencer::FDynamicExtensionContainerIterator::FDynamicExtensionContainerIterator

Source/Editor/SequencerCore/Private/MVVM/Extensions/DynamicExtensionContainer.cpp, строка 36 · function

```
UE::Sequencer::FDynamicExtensionContainerIterator::FDynamicExtensionContainerIterator(IteratorType && InIterator,FViewModelTypeID InType)
```

AST · строки 36–49

```
37 Инициализирует — : CurrentExtension(nullptr) , Iterator(MoveTemp(InIterator)) , Type(InType)
41 Цикл — for ( ; Iterator; ++Iterator)
43   Записывает в CurrentExtension значение Iterator->Extension ? const_cast<void*>(Iterator->TypeTable->Cast(Iterator->Extension.Get(), Type.GetTypeID())) : nullptr
44   Если (CurrentExtension)
46     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1098532"></a>

## UE::Sequencer::FDynamicExtensionContainerIterator::operator ++

Source/Editor/SequencerCore/Private/MVVM/Extensions/DynamicExtensionContainer.cpp, строка 51 · function

```
FDynamicExtensionContainerIterator & UE::Sequencer::FDynamicExtensionContainerIterator::operator ++()
```

Границы Ctags · строки 51–65

```
53 Операция — ++Iterator
55 Цикл — for (CurrentExtension = nullptr; Iterator; ++Iterator)
57   Записывает в CurrentExtension значение Iterator->Extension ? const_cast<void*>(Iterator->TypeTable->Cast(Iterator->Extension.Get(), Type.GetTypeID())) : nullptr
58   Если (CurrentExtension)
60     Выходит из ближайшего цикла или switch — break;
64 Возвращает *this
```

<a id="sym-1098533"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Private/MVVM/Extensions/DynamicExtensionContainer.cpp, строка 67 · function

```
bool UE::Sequencer::operator !=(const FDynamicExtensionContainerIterator & A,const FDynamicExtensionContainerIterator & B)
```

AST · строки 67–70

```
69 Возвращает A.Iterator != B.Iterator || A.Type != B.Type
```

<a id="sym-1098534"></a>

## UE::Sequencer::FHierarchicalCacheExtension::~FHierarchicalCacheExtension

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 11 · function

```
UE::Sequencer::FHierarchicalCacheExtension::~FHierarchicalCacheExtension()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1098535"></a>

## UE::Sequencer::FHierarchicalCacheExtension::OnCreated

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 15 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

Выполняет присваивание WeakOwnerModel из InWeakOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в WeakOwnerModel значение InWeakOwner
```

<a id="sym-1098536"></a>

## UE::Sequencer::FHierarchicalCacheExtension::Initialize

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 20 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::Initialize(const FViewModelPtr & InRootModel)
```

Выполняет присваивание WeakRootModel из InRootModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в WeakRootModel значение InRootModel
```

<a id="sym-1098537"></a>

## UE::Sequencer::FHierarchicalCacheExtension::OnHierarchyUpdated

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 25 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::OnHierarchyUpdated()
```

Передаёт управление UpdateCachedFlags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UpdateCachedFlags()
```

<a id="sym-1098538"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 30 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlags()
```

AST · строки 30–52

```
32 Объявляет — FViewModelPtr Owner = WeakOwnerModel.Pin();
33 Если (!Owner)
35   Завершает вызов без значения
39 Вызывает PreUpdateCachesEvent.Broadcast(Owner)
41 Объявляет — TArray<IHierarchicalCache*> HierarchicalCaches;
43 Перебор — for (IHierarchicalCache& HierarchicalCache : Owner->FilterDynamic<IHierarchicalCache>())
45   Вызывает HierarchicalCaches.Add(&HierarchicalCache)
48 Если (FViewModelPtr RootModel = WeakRootModel.Pin())
50   Вызывает UpdateAllCachedFlags(RootModel, HierarchicalCaches)
```

<a id="sym-1098539"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateAllCachedFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 54 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::UpdateAllCachedFlags(const FViewModelPtr & ViewModel,TArrayView<IHierarchicalCache * const> HierarchicalCaches)
```

AST · строки 54–70

```
56 Перебор — for (IHierarchicalCache* HierarchicalCache : HierarchicalCaches)
58   Вызывает HierarchicalCache->BeginUpdate()
61 Если (ViewModel)
63   Вызывает UpdateCachedFlagsForModel(ViewModel, HierarchicalCaches)
66 Перебор — for (IHierarchicalCache* HierarchicalCache : HierarchicalCaches)
68   Вызывает HierarchicalCache->EndUpdate()
```

<a id="sym-1098540"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlagsForModel

Source/Editor/SequencerCore/Private/MVVM/Extensions/HierarchicalCacheExtension.cpp, строка 72 · function

```
void UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlagsForModel(const FViewModelPtr & ViewModel,TArrayView<IHierarchicalCache * const> HierarchicalCaches)
```

AST · строки 72–90

```
75 Перебор — for (IHierarchicalCache* HierarchicalCache : HierarchicalCaches)
77   Вызывает HierarchicalCache->PreVisitChildren(ViewModel)
80 Перебор — for (const FViewModelPtr& Child : ViewModel->GetChildren(ModelListFilter))
82   Вызывает UpdateCachedFlagsForModel(Child, HierarchicalCaches)
86 Перебор — for (IHierarchicalCache* HierarchicalCache : HierarchicalCaches)
88   Вызывает HierarchicalCache->PostVisitChildren(ViewModel)
```

<a id="sym-1098541"></a>

## UE::Sequencer::CombinePropagatedChildFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/IDeactivatableExtension.cpp, строка 8 · function

```
ECachedDeactiveState UE::Sequencer::CombinePropagatedChildFlags(const ECachedDeactiveState ParentFlags,ECachedDeactiveState CombinedChildFlags)
```

AST · строки 8–19

```
11 Если ((ParentFlags & (ECachedDeactiveState::Deactivatable | ECachedDeactiveState::Deactivated)) == ECachedDeactiveState::Deactivatable && EnumHasAnyFlags(CombinedChildFlags, ECachedDeactiveState::Deactivated))
14   Обновляет CombinedChildFlags операцией &= с ~ECachedDeactiveState::Deactivated
15   Обновляет CombinedChildFlags операцией |= с ECachedDeactiveState::PartiallyDeactivatedChildren
18 Возвращает ParentFlags | CombinedChildFlags
```

<a id="sym-1098542"></a>

## UE::Sequencer::FDeactiveStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Private/MVVM/Extensions/IDeactivatableExtension.cpp, строка 21 · function

```
ECachedDeactiveState UE::Sequencer::FDeactiveStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

AST · строки 21–45

```
23 Объявляет — ECachedDeactiveState ParentFlags = IndividualItemFlags.Last();
24 Объявляет — ECachedDeactiveState ThisModelFlags = ECachedDeactiveState::None;
26 Если (EnumHasAnyFlags(ParentFlags, ECachedDeactiveState::Deactivated | ECachedDeactiveState::ImplicitlyDeactivatedByParent))
28   Обновляет ThisModelFlags операцией |= с ECachedDeactiveState::ImplicitlyDeactivatedByParent
31 Если (TViewModelPtr<IDeactivatableExtension> Deactivatable = ViewModel.ImplicitCast())
33   Обновляет ThisModelFlags операцией |= с ECachedDeactiveState::Deactivatable
34   Если (Deactivatable->IsDeactivated())
36     Обновляет ThisModelFlags операцией |= с ECachedDeactiveState::Deactivated
38   Если (Deactivatable->IsInheritable())
40     Обновляет ThisModelFlags операцией |= с ECachedDeactiveState::Inheritable
44 Возвращает ThisModelFlags
```

<a id="sym-1098543"></a>

## UE::Sequencer::FDeactiveStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/IDeactivatableExtension.cpp, строка 47 · function

```
void UE::Sequencer::FDeactiveStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedDeactiveState & OutThisModelFlags,ECachedDeactiveState & OutPropagateToParentFlags)
```

AST · строки 47–91

```
49 Объявляет — const bool bIsInheritable = EnumHasAnyFlags(OutThisModelFlags, ECachedDeactiveState::Inheritable);
50 Если (!bIsInheritable)
52   Завершает вызов без значения
57 Объявляет — const bool bIsDeactivatable = EnumHasAnyFlags(OutThisModelFlags, ECachedDeactiveState::Deactivatable);
58 Объявляет — const bool bIsDeactivated = EnumHasAnyFlags(OutThisModelFlags, ECachedDeactiveState::Deactivated);
59 Объявляет — const bool bHasDeactivatableChildren = EnumHasAnyFlags(OutThisModelFlags, ECachedDeactiveState::DeactivatableChildren);
60 Объявляет — const bool bSiblingsPartiallyDeactivated = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedDeactiveState::PartiallyDeactivatedChildren);
61 Объявляет — const bool bSiblingsFullyDeactivated = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedDeactiveState::Deactivated);
62 Объявляет — const bool bHasAnyDeactivatableSiblings = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedDeactiveState::DeactivatableChildren);
64 Если (bIsDeactivated)
66   Если (!bSiblingsPartiallyDeactivated)
68     Если (bHasAnyDeactivatableSiblings && !bSiblingsFullyDeactivated)
71       Обновляет OutPropagateToParentFlags операцией |= с ECachedDeactiveState::PartiallyDeactivatedChildren
73     Иначе
76       Обновляет OutPropagateToParentFlags операцией |= с ECachedDeactiveState::Deactivated
80 Иначе
80   Если (bIsDeactivatable && bSiblingsFullyDeactivated)
83     Обновляет OutPropagateToParentFlags операцией |= с ECachedDeactiveState::PartiallyDeactivatedChildren
84     Обновляет OutPropagateToParentFlags операцией &= с ~ECachedDeactiveState::Deactivated
87 Если (bIsDeactivatable)
89   Обновляет OutPropagateToParentFlags операцией |= с ECachedDeactiveState::DeactivatableChildren
```

<a id="sym-1098544"></a>

## UE::Sequencer::IGeometryExtension::UpdateVirtualGeometry

Source/Editor/SequencerCore/Private/MVVM/Extensions/IGeometryExtension.cpp, строка 16 · function

```
float UE::Sequencer::IGeometryExtension::UpdateVirtualGeometry(float InitialVirtualPosition,TSharedPtr<FViewModel> InItem)
```

AST · строки 16–63

```
18 Объявляет — float VirtualOffset = InitialVirtualPosition;
20 Если (IOutlinerExtension* OutlinerExtension = InItem->CastThis<IOutlinerExtension>())
22   Объявляет — FOutlinerSizing Sizing = OutlinerExtension->GetOutlinerSizing();
23   Обновляет VirtualOffset операцией += с Sizing.GetTotalHeight()
26   Перебор — for (TSharedPtr<FViewModel> Child : InItem->GetChildren())
28     Записывает в VirtualOffset значение UpdateVirtualGeometry(VirtualOffset, Child)
31   Объявляет — FVirtualGeometry Geometry(InitialVirtualPosition, Sizing.GetTotalHeight(), VirtualOffset);
33   Если (IGeometryExtension* VirtualGeometryExtension = InItem->CastThis<IGeometryExtension>())
35     Вызывает VirtualGeometryExtension->ReportVirtualGeometry(Geometry)
39   Если (ITrackAreaExtension* TrackAreaExtension = InItem->CastThis<ITrackAreaExtension>())
41     Цикл — for (TTypedIterator<IGeometryExtension, FViewModelVariantIterator> It(TrackAreaExtension->GetTrackAreaModelList()); It; ++It)
44       Вызывает It->ReportVirtualGeometry(Geometry)
47     Цикл — for (TTypedIterator<IGeometryExtension, FViewModelVariantIterator> It(TrackAreaExtension->GetTopLevelChildTrackAreaModels()); It; ++It)
50       Вызывает It->ReportVirtualGeometry(Geometry)
54 Иначе
56   Перебор — for (TSharedPtr<FViewModel> Child : InItem->GetChildren())
58     Записывает в VirtualOffset значение UpdateVirtualGeometry(VirtualOffset, Child)
62 Возвращает VirtualOffset
```

<a id="sym-1098545"></a>

## UE::Sequencer::FCachedKeys::FCachedKey::IsValid

Source/Editor/SequencerCore/Private/MVVM/Extensions/IKeyExtension.cpp, строка 8 · function

```
bool UE::Sequencer::FCachedKeys::FCachedKey::IsValid() const
```

Границы Ctags · строки 8–11

```
10 Возвращает Handle != FKeyHandle::Invalid()
```

<a id="sym-1098546"></a>

## UE::Sequencer::FCachedKeys::FCachedKey::Reset

Source/Editor/SequencerCore/Private/MVVM/Extensions/IKeyExtension.cpp, строка 13 · function

```
void UE::Sequencer::FCachedKeys::FCachedKey::Reset()
```

Границы Ctags · строки 13–16

```
15 Записывает в Handle значение FKeyHandle::Invalid()
```

<a id="sym-1098547"></a>

## UE::Sequencer::FCachedKeys::GetKeysInRange

Source/Editor/SequencerCore/Private/MVVM/Extensions/IKeyExtension.cpp, строка 18 · function

```
void UE::Sequencer::FCachedKeys::GetKeysInRange(const TRange<FFrameTime> & Range,TArrayView<const FFrameTime> * OutKeyTimes,TArrayView<const FKeyHandle> * OutHandles) const
```

Передаёт управление GetKeysInRangeWithBounds с аргументами Range, OutKeyTimes, OutHandles, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает GetKeysInRangeWithBounds(Range, OutKeyTimes, OutHandles, nullptr, nullptr)
```

<a id="sym-1098548"></a>

## UE::Sequencer::FCachedKeys::GetKeysInRangeWithBounds

Source/Editor/SequencerCore/Private/MVVM/Extensions/IKeyExtension.cpp, строка 23 · function

```
void UE::Sequencer::FCachedKeys::GetKeysInRangeWithBounds(const TRange<FFrameTime> & Range,TArrayView<const FFrameTime> * OutKeyTimes,TArrayView<const FKeyHandle> * OutHandles,FCachedKey * OutLeadingKey,FCachedKey * OutTrailingKey) const
```

AST · строки 23–79

```
26 Объявляет — const int32 FirstVisibleIndex = Algo::LowerBound(KeyTimes, Range.GetLowerBoundValue());
28 Объявляет — const int32 LastVisibleIndex = Algo::UpperBound(KeyTimes, Range.GetUpperBoundValue());
30 Объявляет — int32 Num = LastVisibleIndex - FirstVisibleIndex;
31 Если (KeyTimes.IsValidIndex(FirstVisibleIndex) && LastVisibleIndex <= KeyTimes.Num())
33   Если (OutKeyTimes)
35     Записывает в *OutKeyTimes значение MakeArrayView(&KeyTimes[FirstVisibleIndex], Num)
38   Если (OutHandles)
40     Записывает в *OutHandles значение MakeArrayView(&KeyHandles[FirstVisibleIndex], Num)
43 Иначе
45   Если (OutKeyTimes)
47     Записывает в *OutKeyTimes значение TArrayView<const FFrameTime>()
50   Если (OutHandles)
52     Записывает в *OutHandles значение TArrayView<const FKeyHandle>()
56 Если (OutLeadingKey)
58   Если (KeyTimes.IsValidIndex(FirstVisibleIndex-1))
60     Записывает в *OutLeadingKey значение FCachedKey{ KeyTimes[FirstVisibleIndex-1], KeyHandles[FirstVisibleIndex-1] }
62   Иначе
64     Записывает в *OutLeadingKey значение FCachedKey()
68 Если (OutTrailingKey)
70   Если (KeyTimes.IsValidIndex(LastVisibleIndex))
72     Записывает в *OutTrailingKey значение FCachedKey{ KeyTimes[LastVisibleIndex], KeyHandles[LastVisibleIndex] }
74   Иначе
76     Записывает в *OutTrailingKey значение FCachedKey()
```

<a id="sym-1098549"></a>

## UE::Sequencer::FLockStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Private/MVVM/Extensions/ILockableExtension.cpp, строка 8 · function

```
ECachedLockState UE::Sequencer::FLockStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

AST · строки 8–39

```
10 Объявляет — ECachedLockState& ParentFlags = IndividualItemFlags.Last();
11 Объявляет — ECachedLockState ThisModelFlags = ECachedLockState::None;
13 Если (EnumHasAnyFlags(ParentFlags, ECachedLockState::Locked | ECachedLockState::ImplicitlyLockedByParent))
15   Обновляет ThisModelFlags операцией |= с ECachedLockState::ImplicitlyLockedByParent
18 Если (TViewModelPtr<ILockableExtension> Lockable = ViewModel.ImplicitCast())
20   Обновляет ThisModelFlags операцией |= с ECachedLockState::Lockable
22   Выбор ветви — switch (Lockable->GetLockState())
24     Ветка ELockableLockState::Locked
25       Обновляет ThisModelFlags операцией |= с ECachedLockState::Locked
26       Выходит из ближайшего цикла или switch — break;
27     Ветка ELockableLockState::PartiallyLocked
29       Если (EnumHasAnyFlags(ParentFlags, ECachedLockState::Locked))
31         Обновляет ParentFlags операцией |= с ECachedLockState::PartiallyLockedChildren
32         Обновляет ParentFlags операцией &= с ~ECachedLockState::Locked
34       Выходит из ближайшего цикла или switch — break;
38 Возвращает ThisModelFlags
```

<a id="sym-1098550"></a>

## UE::Sequencer::FLockStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/ILockableExtension.cpp, строка 41 · function

```
void UE::Sequencer::FLockStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedLockState & OutThisModelFlags,ECachedLockState & OutPropagateToParentFlags)
```

AST · строки 41–79

```
45 Объявляет — const bool bIsLockable = EnumHasAnyFlags(OutThisModelFlags, ECachedLockState::Lockable);
46 Объявляет — const bool bIsLocked = EnumHasAnyFlags(OutThisModelFlags, ECachedLockState::Locked);
47 Объявляет — const bool bHasLockableChildren = EnumHasAnyFlags(OutThisModelFlags, ECachedLockState::LockableChildren);
48 Объявляет — const bool bSiblingsPartiallyLocked = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedLockState::PartiallyLockedChildren);
49 Объявляет — const bool bSiblingsFullyLocked = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedLockState::Locked);
50 Объявляет — const bool bHasAnyLockableSiblings = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedLockState::LockableChildren);
52 Если (bIsLocked)
54   Если (!bSiblingsPartiallyLocked)
56     Если (bHasAnyLockableSiblings && !bSiblingsFullyLocked)
59       Обновляет OutPropagateToParentFlags операцией |= с ECachedLockState::PartiallyLockedChildren
61     Иначе
64       Обновляет OutPropagateToParentFlags операцией |= с ECachedLockState::Locked
68 Иначе
68   Если (bIsLockable && bSiblingsFullyLocked)
71     Обновляет OutPropagateToParentFlags операцией |= с ECachedLockState::PartiallyLockedChildren
72     Обновляет OutPropagateToParentFlags операцией &= с ~ECachedLockState::Locked
75 Если (bIsLockable)
77   Обновляет OutPropagateToParentFlags операцией |= с ECachedLockState::LockableChildren
```

<a id="sym-1098551"></a>

## UE::Sequencer::CombinePropagatedChildFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/IMutableExtension.cpp, строка 7 · function

```
ECachedMuteState UE::Sequencer::CombinePropagatedChildFlags(ECachedMuteState ParentFlags,ECachedMuteState CombinedChildFlags)
```

AST · строки 7–17

```
10 Если ((ParentFlags & (ECachedMuteState::Mutable | ECachedMuteState::Muted)) == ECachedMuteState::Mutable && EnumHasAnyFlags(CombinedChildFlags, ECachedMuteState::Muted))
12   Обновляет CombinedChildFlags операцией &= с ~ECachedMuteState::Muted
13   Обновляет CombinedChildFlags операцией |= с ECachedMuteState::PartiallyMutedChildren
16 Возвращает ParentFlags | CombinedChildFlags
```

<a id="sym-1098552"></a>

## UE::Sequencer::FMuteStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Private/MVVM/Extensions/IMutableExtension.cpp, строка 19 · function

```
ECachedMuteState UE::Sequencer::FMuteStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

AST · строки 19–43

```
21 Объявляет — ECachedMuteState ParentFlags = IndividualItemFlags.Last();
22 Объявляет — ECachedMuteState ThisModelFlags = ECachedMuteState::None;
24 Если (EnumHasAnyFlags(ParentFlags, ECachedMuteState::Muted | ECachedMuteState::ImplicitlyMutedByParent))
26   Обновляет ThisModelFlags операцией |= с ECachedMuteState::ImplicitlyMutedByParent
29 Если (TViewModelPtr<IMutableExtension> Mutable = ViewModel.ImplicitCast())
31   Обновляет ThisModelFlags операцией |= с ECachedMuteState::Mutable
32   Если (Mutable->IsMuted())
34     Обновляет ThisModelFlags операцией |= с ECachedMuteState::Muted
36   Если (Mutable->IsInheritable())
38     Обновляет ThisModelFlags операцией |= с ECachedMuteState::Inheritable
42 Возвращает ThisModelFlags
```

<a id="sym-1098553"></a>

## UE::Sequencer::FMuteStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/IMutableExtension.cpp, строка 45 · function

```
void UE::Sequencer::FMuteStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedMuteState & OutThisModelFlags,ECachedMuteState & OutPropagateToParentFlags)
```

AST · строки 45–89

```
47 Объявляет — const bool bIsInheritable = EnumHasAnyFlags(OutThisModelFlags, ECachedMuteState::Inheritable);
48 Если (!bIsInheritable)
50   Завершает вызов без значения
55 Объявляет — const bool bIsMutable = EnumHasAnyFlags(OutThisModelFlags, ECachedMuteState::Mutable);
56 Объявляет — const bool bIsMuted = EnumHasAnyFlags(OutThisModelFlags, ECachedMuteState::Muted);
57 Объявляет — const bool bHasMutableChildren = EnumHasAnyFlags(OutThisModelFlags, ECachedMuteState::MutableChildren);
58 Объявляет — const bool bSiblingsPartiallyMuted = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedMuteState::PartiallyMutedChildren);
59 Объявляет — const bool bSiblingsFullyMuted = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedMuteState::Muted);
60 Объявляет — const bool bHasAnyMutableSiblings = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedMuteState::MutableChildren);
62 Если (bIsMuted)
64   Если (!bSiblingsPartiallyMuted)
66     Если (bHasAnyMutableSiblings && !bSiblingsFullyMuted)
69       Обновляет OutPropagateToParentFlags операцией |= с ECachedMuteState::PartiallyMutedChildren
71     Иначе
74       Обновляет OutPropagateToParentFlags операцией |= с ECachedMuteState::Muted
78 Иначе
78   Если (bIsMutable && bSiblingsFullyMuted)
81     Обновляет OutPropagateToParentFlags операцией |= с ECachedMuteState::PartiallyMutedChildren
82     Обновляет OutPropagateToParentFlags операцией &= с ~ECachedMuteState::Muted
85 Если (bIsMutable)
87   Обновляет OutPropagateToParentFlags операцией |= с ECachedMuteState::MutableChildren
```

<a id="sym-1098554"></a>

## UE::Sequencer::GetParentPathImpl

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 17 · function

```
void UE::Sequencer::GetParentPathImpl(TParentModelIterator<IOutlinerExtension> & Iterator,FStringBuilderBase & OutString)
```

AST · строки 17–31

```
20 Объявляет — TViewModelPtr<IOutlinerExtension> TreeItem = *Iterator;
21 Операция — ++Iterator
23 Если (Iterator)
25   Вызывает GetParentPathImpl(Iterator, OutString)
29 Вызывает TreeItem->GetIdentifier().AppendString(OutString)
30 Вызывает OutString.AppendChar('.')
```

<a id="sym-1098555"></a>

## UE::Sequencer::IOutlinerExtension::ToggleSelectionState

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 33 · function

```
void UE::Sequencer::IOutlinerExtension::ToggleSelectionState(EOutlinerSelectionState InState,bool bInValue)
```

AST · строки 33–44

```
35 Объявляет — EOutlinerSelectionState CurrentState = GetSelectionState();
36 Если (bInValue)
38   Вызывает SetSelectionState(CurrentState | InState)
40 Иначе
42   Вызывает SetSelectionState(CurrentState & (~InState))
```

<a id="sym-1098556"></a>

## UE::Sequencer::IOutlinerExtension::GetLabel

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 46 · function

```
FText UE::Sequencer::IOutlinerExtension::GetLabel() const
```

AST · строки 46–49

```
48 Возвращает FText::FromName(GetIdentifier())
```

<a id="sym-1098557"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelFont

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 51 · function

```
FSlateFontInfo UE::Sequencer::IOutlinerExtension::GetLabelFont() const
```

Возвращает результат FAppStyle::GetFontStyle с аргументами "Sequencer.AnimationOutliner.RegularFont". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")
```

<a id="sym-1098558"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelColor

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 56 · function

```
FSlateColor UE::Sequencer::IOutlinerExtension::GetLabelColor() const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1098559"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelToolTipText

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 61 · function

```
FText UE::Sequencer::IOutlinerExtension::GetLabelToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FText()
```

<a id="sym-1098560"></a>

## UE::Sequencer::IOutlinerExtension::GetIconBrush

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 66 · function

```
const FSlateBrush * UE::Sequencer::IOutlinerExtension::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–69

```
68 Возвращает nullptr
```

<a id="sym-1098561"></a>

## UE::Sequencer::IOutlinerExtension::GetIconTint

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 71 · function

```
FSlateColor UE::Sequencer::IOutlinerExtension::GetIconTint() const
```

Возвращает результат GetLabelColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GetLabelColor()
```

<a id="sym-1098562"></a>

## UE::Sequencer::IOutlinerExtension::GetIconOverlayBrush

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 76 · function

```
const FSlateBrush * UE::Sequencer::IOutlinerExtension::GetIconOverlayBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–79

```
78 Возвращает nullptr
```

<a id="sym-1098563"></a>

## UE::Sequencer::IOutlinerExtension::GetIconToolTipText

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 81 · function

```
FText UE::Sequencer::IOutlinerExtension::GetIconToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FText()
```

<a id="sym-1098564"></a>

## UE::Sequencer::IOutlinerExtension::HasBackground

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 86 · function

```
bool UE::Sequencer::IOutlinerExtension::HasBackground() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-1098565"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 91 · function

```
FString UE::Sequencer::IOutlinerExtension::GetPathName(const FViewModel & Item)
```

AST · строки 91–96

```
93 Объявляет — TStringBuilder<256> Builder;
94 Вызывает IOutlinerExtension::GetPathName(Item, Builder)
95 Возвращает Builder.ToString()
```

<a id="sym-1098566"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 98 · function

```
FString UE::Sequencer::IOutlinerExtension::GetPathName(const TSharedPtr<const FViewModel> Item)
```

AST · строки 98–105

```
100 Если (const FViewModel* Model = Item.Get())
102   Возвращает GetPathName(*Model)
104 Возвращает FString()
```

<a id="sym-1098567"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 107 · function

```
FString UE::Sequencer::IOutlinerExtension::GetPathName(const TSharedPtr<FViewModel> Item)
```

AST · строки 107–114

```
109 Если (const FViewModel* Model = Item.Get())
111   Возвращает GetPathName(*Model)
113 Возвращает FString()
```

<a id="sym-1098568"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 116 · function

```
FString UE::Sequencer::IOutlinerExtension::GetPathName(const TWeakPtr<const FViewModel> Item)
```

AST · строки 116–123

```
118 Если (TSharedPtr<const FViewModel> Model = Item.Pin())
120   Возвращает GetPathName(*Model.Get())
122 Возвращает FString()
```

<a id="sym-1098569"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 125 · function

```
void UE::Sequencer::IOutlinerExtension::GetPathName(const FViewModel & Item,FStringBuilderBase & OutString)
```

AST · строки 125–139

```
128 Объявляет — TParentModelIterator<IOutlinerExtension> Ancestors = const_cast<FViewModel&>(Item).GetAncestorsOfType<IOutlinerExtension>();
129 Если (Ancestors)
131   Вызывает GetParentPathImpl(Ancestors, OutString)
135 Если (const IOutlinerExtension* TreeItem = Item.CastThis<IOutlinerExtension>())
137   Вызывает TreeItem->GetIdentifier().AppendString(OutString)
```

<a id="sym-1098570"></a>

## UE::Sequencer::IOutlinerExtension::CreateOutlinerView

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 141 · function

```
TSharedRef<SWidget> UE::Sequencer::IOutlinerExtension::CreateOutlinerView(const FCreateOutlinerViewParams & InParams)
```

AST · строки 141–144

```
143 Возвращает SNullWidget::NullWidget
```

<a id="sym-1098571"></a>

## UE::Sequencer::IOutlinerExtension::CreateOutlinerViewForColumn

Source/Editor/SequencerCore/Private/MVVM/Extensions/IOutlinerExtension.cpp, строка 146 · function

```
TSharedPtr<SWidget> UE::Sequencer::IOutlinerExtension::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-1098572"></a>

## UE::Sequencer::FPinnableExtensionShim::IsPinned

Source/Editor/SequencerCore/Private/MVVM/Extensions/IPinnableExtension.cpp, строка 15 · function

```
bool UE::Sequencer::FPinnableExtensionShim::IsPinned() const
```

AST · строки 15–18

```
17 Возвращает bIsPinned || bIsInPinnedBranch
```

<a id="sym-1098573"></a>

## UE::Sequencer::FPinnableExtensionShim::SetPinned

Source/Editor/SequencerCore/Private/MVVM/Extensions/IPinnableExtension.cpp, строка 20 · function

```
void UE::Sequencer::FPinnableExtensionShim::SetPinned(bool bInIsPinned)
```

Выполняет присваивание bIsPinned из bInIsPinned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в bIsPinned значение bInIsPinned
```

<a id="sym-1098574"></a>

## UE::Sequencer::FPinnableExtensionShim::ReportPinnedParent

Source/Editor/SequencerCore/Private/MVVM/Extensions/IPinnableExtension.cpp, строка 25 · function

```
void UE::Sequencer::FPinnableExtensionShim::ReportPinnedParent(bool bInIsInPinnedBranch)
```

Выполняет присваивание bIsInPinnedBranch из bInIsInPinnedBranch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bIsInPinnedBranch значение bInIsInPinnedBranch
```

<a id="sym-1098575"></a>

## UE::Sequencer::FPinnableExtensionShim::UpdateCachedPinnedState

Source/Editor/SequencerCore/Private/MVVM/Extensions/IPinnableExtension.cpp, строка 30 · function

```
void UE::Sequencer::FPinnableExtensionShim::UpdateCachedPinnedState(TSharedPtr<FViewModel> RootModel)
```

AST · строки 30–44

```
33 Объявляет — const bool bIncludeRootModel = true;
34 Перебор — for (const TViewModelPtr<IPinnableExtension>& Item : RootModel->GetChildrenOfType<IPinnableExtension>())
36   Объявляет — const bool bIsParentPinned = Item->IsPinned();
39   Перебор — for (const TViewModelPtr<IPinnableExtension>& Child : Item.AsModel()->GetDescendantsOfType<IPinnableExtension>())
41     Вызывает Child->ReportPinnedParent(bIsParentPinned)
```

<a id="sym-1098576"></a>

## UE::Sequencer::IRecyclableExtension::CallOnRecycle

Source/Editor/SequencerCore/Private/MVVM/Extensions/IRecyclableExtension.cpp, строка 11 · function

```
void UE::Sequencer::IRecyclableExtension::CallOnRecycle(const TViewModelPtr<IRecyclableExtension> & RecyclableItem)
```

AST · строки 11–17

```
13 Если (RecyclableItem)
15   Вызывает RecyclableItem->OnRecycle()
```

<a id="sym-1098577"></a>

## UE::Sequencer::IRenameableExtension::IsRenameValid

Source/Editor/SequencerCore/Private/MVVM/Extensions/IRenameableExtension.cpp, строка 15 · function

```
bool UE::Sequencer::IRenameableExtension::IsRenameValid(const FText & NewName,FText & OutErrorMessage) const
```

AST · строки 15–29

```
17 Если (NewName.IsEmpty())
19   Записывает в OutErrorMessage значение NSLOCTEXT("Sequencer", "RenameFailed_LeftBlank", "Labels cannot be left blank")
20   Возвращает false
22 Иначе
22   Если (NewName.ToString().Len() >= NAME_SIZE)
24     Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("Sequencer", "RenameFailed_TooLong", "Names must be less than {0} characters long"), NAME_SIZE)
25     Возвращает false
28 Возвращает IsRenameValidImpl(NewName, OutErrorMessage)
```

<a id="sym-1098578"></a>

## UE::Sequencer::FSoloStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISoloableExtension.cpp, строка 8 · function

```
ECachedSoloState UE::Sequencer::FSoloStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

AST · строки 8–28

```
10 Объявляет — ECachedSoloState ParentFlags = IndividualItemFlags.Last();
11 Объявляет — ECachedSoloState ThisModelFlags = ECachedSoloState::None;
13 Если (EnumHasAnyFlags(ParentFlags, ECachedSoloState::Soloed | ECachedSoloState::ImplicitlySoloedByParent))
15   Обновляет ThisModelFlags операцией |= с ECachedSoloState::ImplicitlySoloedByParent
18 Если (TViewModelPtr<ISoloableExtension> Soloable = ViewModel.ImplicitCast())
20   Обновляет ThisModelFlags операцией |= с ECachedSoloState::Soloable
21   Если (Soloable->IsSolo())
23     Обновляет ThisModelFlags операцией |= с ECachedSoloState::Soloed
27 Возвращает ThisModelFlags
```

<a id="sym-1098579"></a>

## UE::Sequencer::FSoloStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISoloableExtension.cpp, строка 30 · function

```
void UE::Sequencer::FSoloStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedSoloState & OutThisModelFlags,ECachedSoloState & OutPropagateToParentFlags)
```

AST · строки 30–68

```
34 Объявляет — const bool bIsSoloable = EnumHasAnyFlags(OutThisModelFlags, ECachedSoloState::Soloable);
35 Объявляет — const bool bIsSoloed = EnumHasAnyFlags(OutThisModelFlags, ECachedSoloState::Soloed);
36 Объявляет — const bool bHasSoloableChildren = EnumHasAnyFlags(OutThisModelFlags, ECachedSoloState::SoloableChildren);
37 Объявляет — const bool bSiblingsPartiallySoloed = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedSoloState::PartiallySoloedChildren);
38 Объявляет — const bool bSiblingsFullySoloed = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedSoloState::Soloed);
39 Объявляет — const bool bHasAnySoloableSiblings = EnumHasAnyFlags(OutPropagateToParentFlags, ECachedSoloState::SoloableChildren);
41 Если (bIsSoloed)
43   Если (!bSiblingsPartiallySoloed)
45     Если (bHasAnySoloableSiblings && !bSiblingsFullySoloed)
48       Обновляет OutPropagateToParentFlags операцией |= с ECachedSoloState::PartiallySoloedChildren
50     Иначе
53       Обновляет OutPropagateToParentFlags операцией |= с ECachedSoloState::Soloed
57 Иначе
57   Если (bIsSoloable && bSiblingsFullySoloed)
60     Обновляет OutPropagateToParentFlags операцией |= с ECachedSoloState::PartiallySoloedChildren
61     Обновляет OutPropagateToParentFlags операцией &= с ~ECachedSoloState::Soloed
64 Если (bIsSoloable)
66   Обновляет OutPropagateToParentFlags операцией |= с ECachedSoloState::SoloableChildren
```

<a id="sym-1098580"></a>

## UE::Sequencer::FSortingKey::ComparePriorityFirst

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 21 · function

```
bool UE::Sequencer::FSortingKey::ComparePriorityFirst(const FSortingKey & A,const FSortingKey & B)
```

AST · строки 21–38

```
23 Если (A.Priority == B.Priority)
26   Объявляет — const int32 Compare = A.DisplayName.CompareToCaseIgnored(B.DisplayName);
27   Если (Compare != 0)
29     Возвращает Compare < 0
35   Возвращает A.CustomOrder < B.CustomOrder
37 Возвращает A.Priority < B.Priority
```

<a id="sym-1098581"></a>

## UE::Sequencer::FSortingKey::CompareCustomOrderFirst

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 40 · function

```
bool UE::Sequencer::FSortingKey::CompareCustomOrderFirst(const FSortingKey & A,const FSortingKey & B)
```

AST · строки 40–48

```
42 Если (A.CustomOrder >= 0 && B.CustomOrder >= 0)
45   Возвращает A.CustomOrder < B.CustomOrder
47 Возвращает ComparePriorityFirst(A, B)
```

<a id="sym-1098582"></a>

## UE::Sequencer::ISortableExtension::SortChildren

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 50 · function

```
void UE::Sequencer::ISortableExtension::SortChildren(TSharedPtr<FViewModel> ParentModel,ESortingMode SortingMode)
```

AST · строки 50–57

```
52 Объявляет — TOptional<FViewModelChildren> OutlinerChildren = ParentModel->FindChildList(EViewModelListType::Outliner);
53 Если (OutlinerChildren)
55   Вызывает SortChildren(*OutlinerChildren, SortingMode)
```

<a id="sym-1098583"></a>

## UE::Sequencer::ISortableExtension::SortChildren

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 59 · function

```
void UE::Sequencer::ISortableExtension::SortChildren(FViewModelChildren & Children,ESortingMode SortingMode)
```

AST · строки 59–120

```
61 Объявляет — FViewModelHierarchyOperation Operation(Children.GetParent()->GetSharedData());
63 Операция — struct FModelAndSortingKey { TSharedPtr<FViewModel> Model; FSortingKey SortingKey; static bool ComparePriorityFirst(const FModelAndSortingKey& A, const FModelAndSortingKey& B) { return FSortingKey::ComparePriorityFirst(A.SortingKey, B.SortingKey); } static bool CompareCustomOrderFirst(const FModelAndSortingKey& A, const FModelAndSortingKey& B) { return FSortingKey::CompareCustomOrderFirst(A.SortingKey, B.SortingKey); } }
81 Объявляет — uint32 NumSortable = 0;
82 Объявляет — TArray<FModelAndSortingKey> ChildrenArray;
83 Перебор — for (TSharedPtr<FViewModel> Child : Children.IterateSubList())
85   Объявляет — FSortingKey SortingKey;
86   Если (ISortableExtension* Sortable = Child->CastThis<ISortableExtension>())
88     Записывает в SortingKey значение Sortable->GetSortingKey()
89     Операция — ++NumSortable
91   Вызывает ChildrenArray.Add(FModelAndSortingKey { Child, SortingKey })
95 Если (NumSortable <= 1)
97   Завершает вызов без значения
101 Выбор ветви — switch (SortingMode)
103   Ветка ESortingMode::PriorityFirst
104   Ветка default
105     Вызывает Algo::StableSort(ChildrenArray, FModelAndSortingKey::ComparePriorityFirst)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка ESortingMode::CustomOrderFirst
108     Вызывает Algo::StableSort(ChildrenArray, FModelAndSortingKey::CompareCustomOrderFirst)
109     Выходит из ближайшего цикла или switch — break;
113 Вызывает Children.InsertChild(ChildrenArray[0].Model, nullptr)
116 Цикл — for (int32 Index = 1; Index < ChildrenArray.Num(); ++Index)
118   Вызывает Children.InsertChild(ChildrenArray[Index].Model, ChildrenArray[Index-1].Model)
```

<a id="sym-1098584"></a>

## UE::Sequencer::ISortableExtension::SortChildren::FModelAndSortingKey::ComparePriorityFirst

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 68 · function

```
bool UE::Sequencer::ISortableExtension::SortChildren::FModelAndSortingKey::ComparePriorityFirst(const FModelAndSortingKey & A,const FModelAndSortingKey & B)
```

Возвращает результат FSortingKey::ComparePriorityFirst с аргументами A.SortingKey, B.SortingKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FSortingKey::ComparePriorityFirst(A.SortingKey, B.SortingKey)
```

<a id="sym-1098585"></a>

## UE::Sequencer::ISortableExtension::SortChildren::FModelAndSortingKey::CompareCustomOrderFirst

Source/Editor/SequencerCore/Private/MVVM/Extensions/ISortableExtension.cpp, строка 73 · function

```
bool UE::Sequencer::ISortableExtension::SortChildren::FModelAndSortingKey::CompareCustomOrderFirst(const FModelAndSortingKey & A,const FModelAndSortingKey & B)
```

Возвращает результат FSortingKey::CompareCustomOrderFirst с аргументами A.SortingKey, B.SortingKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FSortingKey::CompareCustomOrderFirst(A.SortingKey, B.SortingKey)
```

<a id="sym-1098586"></a>

## UE::Sequencer::FTrackLaneVerticalAlignment::ArrangeWithin

Source/Editor/SequencerCore/Private/MVVM/Extensions/ITrackLaneExtension.cpp, строка 21 · function

```
FTrackLaneVerticalArrangement UE::Sequencer::FTrackLaneVerticalAlignment::ArrangeWithin(float LayoutHeight) const
```

AST · строки 21–51

```
23 Объявляет — const float AllowableHeight = LayoutHeight - VPadding*2.f;
25 Объявляет — float DesiredHeight = 0.f;
26 Если (Mode == FTrackLaneVerticalAlignment::ESizeMode::Fixed)
28   Записывает в DesiredHeight значение VSizeParam
30 Иначе
30   Если (Mode == FTrackLaneVerticalAlignment::ESizeMode::Proportional)
32     Записывает в DesiredHeight значение AllowableHeight * VSizeParam
35 Если (VAlign == VAlign_Fill)
37   Записывает в DesiredHeight значение AllowableHeight
40 Объявляет — const float FinalHeight = FMath::Min(DesiredHeight, AllowableHeight);
42 Объявляет — float OffsetY = 0.f;
43 Выбор ветви — switch(VAlign)
45   Ветка VAlign_Center
45     Записывает в OffsetY значение (LayoutHeight-FinalHeight) * .5f
45     Выходит из ближайшего цикла или switch — break;
46   Ветка VAlign_Bottom
46     Записывает в OffsetY значение LayoutHeight-(VPadding+FinalHeight)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка default
47     Выходит из ближайшего цикла или switch — break;
50 Возвращает FTrackLaneVerticalArrangement { OffsetY, FinalHeight }
```

<a id="sym-1098587"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::GetFiniteLength

Source/Editor/SequencerCore/Private/MVVM/Extensions/ITrackLaneExtension.cpp, строка 53 · function

```
TOptional<FFrameNumber> UE::Sequencer::FTrackLaneVirtualAlignment::GetFiniteLength() const
```

AST · строки 53–60

```
55 Если (Range.GetLowerBound().IsClosed() && Range.GetUpperBound().IsClosed())
57   Возвращает FFrameNumber(UE::MovieScene::DiscreteSize(Range))
59 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1098588"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::ToScreen

Source/Editor/SequencerCore/Private/MVVM/Extensions/ITrackLaneExtension.cpp, строка 62 · function

```
FTrackLaneScreenAlignment UE::Sequencer::FTrackLaneVirtualAlignment::ToScreen(const FTimeToPixel & TimeToPixel,const FGeometry & ParentGeometry) const
```

AST · строки 62–82

```
64 Объявляет — using namespace UE::MovieScene;
66 Если (!IsVisible())
68   Возвращает FTrackLaneScreenAlignment{}
71 Объявляет — const bool bHasStartFrame = Range.GetLowerBound().IsClosed();
72 Объявляет — const bool bHasEndFrame = Range.GetUpperBound().IsClosed();
74 Объявляет — const float PixelStartX = bHasStartFrame ? TimeToPixel.FrameToPixel(DiscreteInclusiveLower(Range)) : 0.f;
75 Объявляет — const float PixelEndX = bHasEndFrame ? TimeToPixel.FrameToPixel(DiscreteExclusiveUpper(Range)) : ParentGeometry.GetLocalSize().X;
77 Объявляет — FTrackLaneScreenAlignment ScreenAlignment;
78 Записывает в ScreenAlignment.LeftPosPx значение PixelStartX
79 Записывает в ScreenAlignment.WidthPx значение PixelEndX-PixelStartX
80 Записывает в ScreenAlignment.VerticalAlignment значение VerticalAlignment
81 Возвращает ScreenAlignment
```

<a id="sym-1098589"></a>

## UE::Sequencer::FTrackLaneScreenAlignment::ArrangeWidget

Source/Editor/SequencerCore/Private/MVVM/Extensions/ITrackLaneExtension.cpp, строка 84 · function

```
FArrangedWidget UE::Sequencer::FTrackLaneScreenAlignment::ArrangeWidget(TSharedRef<SWidget> InWidget,const FGeometry & ParentGeometry) const
```

AST · строки 84–95

```
86 Вызывает ensure(IsVisible())
88 Объявляет — FTrackLaneVerticalArrangement VerticalLayout = VerticalAlignment.ArrangeWithin(ParentGeometry.GetLocalSize().Y);
90 Возвращает ParentGeometry.MakeChild( InWidget, FVector2D(LeftPosPx, VerticalLayout.Offset), FVector2D(WidthPx, VerticalLayout.Height) )
```

<a id="sym-1098590"></a>

## UE::Sequencer::ITrackLaneWidget::GetAlignment

Source/Editor/SequencerCore/Private/MVVM/Extensions/ITrackLaneExtension.cpp, строка 98 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTrackLaneScreenAlignment UE::Sequencer::ITrackLaneWidget::GetAlignment(const ITrackLaneWidgetSpace & ScreenSpace,const FGeometry & InParentGeometry) const
```

AST · строки 98–102

```
100 Вызывает ensureMsgf(false, TEXT("FTrackLaneScreenAlignment GetAlignment(const FTimeToPixel&, const FGeometry&) is deprecated. Please update your code to override the new method"))
101 Возвращает GetAlignment(ScreenSpace.GetScreenSpace(), InParentGeometry)
```

<a id="sym-1098591"></a>

## UE::Sequencer::FLinkedOutlinerExtension::FLinkedOutlinerExtension

Source/Editor/SequencerCore/Private/MVVM/Extensions/LinkedOutlinerExtension.cpp, строка 12 · function

```
UE::Sequencer::FLinkedOutlinerExtension::FLinkedOutlinerExtension()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1098592"></a>

## UE::Sequencer::FLinkedOutlinerExtension::GetLinkedOutlinerItem

Source/Editor/SequencerCore/Private/MVVM/Extensions/LinkedOutlinerExtension.cpp, строка 16 · function

```
TViewModelPtr<IOutlinerExtension> UE::Sequencer::FLinkedOutlinerExtension::GetLinkedOutlinerItem() const
```

Возвращает результат WeakModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает WeakModel.Pin()
```

<a id="sym-1098593"></a>

## UE::Sequencer::FLinkedOutlinerExtension::SetLinkedOutlinerItem

Source/Editor/SequencerCore/Private/MVVM/Extensions/LinkedOutlinerExtension.cpp, строка 21 · function

```
void UE::Sequencer::FLinkedOutlinerExtension::SetLinkedOutlinerItem(const TViewModelPtr<IOutlinerExtension> & InOutlinerItem)
```

Выполняет присваивание WeakModel из InOutlinerItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в WeakModel значение InOutlinerItem
```

<a id="sym-1098594"></a>

## UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 17 · function

```
UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection(FViewModelTypeID InExtensionType)
```

AST · строки 17–20

```
18 Инициализирует — : ExtensionType(InExtensionType) , bNeedsUpdate(true)
20 Пустое тело функции.
```

<a id="sym-1098595"></a>

## UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 22 · function

```
UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection(FViewModelTypeID InExtensionType,TWeakPtr<FViewModel> InWeakModel,int32 InDesiredRecursionDepth)
```

AST · строки 22–33

```
23 Инициализирует — : WeakModel(InWeakModel) , ExtensionType(InExtensionType) , DesiredRecursionDepth(InDesiredRecursionDepth) , bNeedsUpdate(true)
28 Объявляет — TSharedPtr<FViewModel> Model = InWeakModel.Pin();
29 Если (Model && Model->IsConstructed())
31   Вызывает Initialize()
```

<a id="sym-1098596"></a>

## UE::Sequencer::FViewModelExtensionCollection::~FViewModelExtensionCollection

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 35 · function

```
UE::Sequencer::FViewModelExtensionCollection::~FViewModelExtensionCollection()
```

Передаёт управление DestroyImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–40

```
39 Вызывает DestroyImpl()
```

<a id="sym-1098597"></a>

## UE::Sequencer::FViewModelExtensionCollection::Initialize

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 42 · function

```
void UE::Sequencer::FViewModelExtensionCollection::Initialize()
```

AST · строки 42–56

```
44 Если (!OnHierarchyUpdatedHandle.IsValid())
46   Если (TSharedPtr<FViewModel> Model = WeakModel.Pin())
48     Объявляет — TSharedPtr<FSharedViewModelData> SharedData = Model->GetSharedData();
49     Записывает в OnHierarchyUpdatedHandle значение SharedData->SubscribeToHierarchyChanged(Model) .AddRaw(this, &FViewModelExtensionCollection::OnHierarchyUpdated)
54 Записывает в bNeedsUpdate значение true
55 Вызывает OnExtensionsDirtied()
```

<a id="sym-1098598"></a>

## UE::Sequencer::FViewModelExtensionCollection::Reinitialize

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 58 · function

```
void UE::Sequencer::FViewModelExtensionCollection::Reinitialize(TWeakPtr<FViewModel> InWeakModel,int32 InDesiredRecursionDepth)
```

AST · строки 58–66

```
60 Вызывает Destroy()
62 Записывает в DesiredRecursionDepth значение InDesiredRecursionDepth
63 Записывает в WeakModel значение InWeakModel
65 Вызывает Initialize()
```

<a id="sym-1098599"></a>

## UE::Sequencer::FViewModelExtensionCollection::ConditionalUpdate

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 68 · function

```
void UE::Sequencer::FViewModelExtensionCollection::ConditionalUpdate() const
```

AST · строки 68–95

```
70 Объявляет — TSharedPtr<FViewModel> Model = WeakModel.Pin();
74 Если (Model && OnHierarchyUpdatedHandle.IsValid())
76   Объявляет — TSharedPtr<FSharedViewModelData> SharedData = Model->GetSharedData();
77   Если (SharedData)
79     Вызывает SharedData->ReportLatentHierarchicalOperations()
82 Иначе
82   Если (ExtensionContainer.Num() != 0)
86     Записывает в bNeedsUpdate значение false
87     Вызывает ExtensionContainer.Reset()
90 Если (bNeedsUpdate)
93   Вызывает Update()
```

<a id="sym-1098600"></a>

## UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection::Update

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 97 · function

```
void UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection::Update() const
```

Границы Ctags · строки 97–122

```
99 Записывает в bNeedsUpdate значение false
100 Вызывает ExtensionContainer.Reset()
102 Объявляет — TSharedPtr<FViewModel> Model = WeakModel.Pin();
106 Если (Model && OnHierarchyUpdatedHandle.IsValid())
108   Объявляет — FParentFirstChildIterator ChildIt = Model->GetDescendants();
109   Если (DesiredRecursionDepth != -1)
111     Вызывает ChildIt.SetMaxDepth(DesiredRecursionDepth)
114   Цикл — for (; ChildIt; ++ChildIt)
116     Если (void* Extension = ChildIt->CastRaw(ExtensionType))
118       Вызывает ExtensionContainer.Add(Extension)
```

<a id="sym-1098601"></a>

## UE::Sequencer::FViewModelExtensionCollection::OnHierarchyUpdated

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 124 · function

```
void UE::Sequencer::FViewModelExtensionCollection::OnHierarchyUpdated()
```

AST · строки 124–128

```
126 Записывает в bNeedsUpdate значение true
127 Вызывает OnExtensionsDirtied()
```

<a id="sym-1098602"></a>

## UE::Sequencer::FViewModelExtensionCollection::Destroy

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 130 · function

```
void UE::Sequencer::FViewModelExtensionCollection::Destroy()
```

AST · строки 130–136

```
132 Вызывает DestroyImpl()
134 Записывает в bNeedsUpdate значение true
135 Вызывает OnExtensionsDirtied()
```

<a id="sym-1098603"></a>

## UE::Sequencer::FViewModelExtensionCollection::DestroyImpl

Source/Editor/SequencerCore/Private/MVVM/Extensions/ViewModelExtensionCollection.cpp, строка 138 · function

```
void UE::Sequencer::FViewModelExtensionCollection::DestroyImpl()
```

AST · строки 138–150

```
140 Если (TSharedPtr<FViewModel> Model = WeakModel.Pin())
142   Объявляет — TSharedPtr<FSharedViewModelData> SharedData = Model->GetSharedData();
143   Если (SharedData)
145     Вызывает SharedData->UnsubscribeFromHierarchyChanged(Model, OnHierarchyUpdatedHandle)
149 Записывает в OnHierarchyUpdatedHandle значение FDelegateHandle()
```

<a id="sym-1098604"></a>

## UE::Sequencer::FCastableTypeInfo::~FCastableTypeInfo

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 15 · function

```
UE::Sequencer::FCastableTypeInfo::~FCastableTypeInfo()
```

AST · строки 15–21

```
17 Перебор — for (TTuple<FName, void*>& Pair : TypeNameToAllocation)
19   Вызывает FMemory::Free(Pair.Value)
```

<a id="sym-1098605"></a>

## UE::Sequencer::ICastable::CastRaw

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 27 · function

```
void * UE::Sequencer::ICastable::CastRaw(FViewModelTypeID InType)
```

AST · строки 27–31

```
29 Объявляет — const void* Result = static_cast<const ICastable*>(this)->CastRaw(InType);
30 Возвращает const_cast<void*>(Result)
```

<a id="sym-1098606"></a>

## UE::Sequencer::ICastable::CastRaw

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 33 · function

```
const void * UE::Sequencer::ICastable::CastRaw(FViewModelTypeID InType) const
```

AST · строки 33–45

```
36 Объявляет — const FCastableTypeTable& TypeInfo = GetTypeTable();
38 Объявляет — const void* Result = TypeInfo.Cast(this, InType.GetTypeID());
39 Если (!Result && DynamicTypes)
41   Записывает в Result значение DynamicTypes->CastDynamic(InType)
44 Возвращает Result
```

<a id="sym-1098607"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTable

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 47 · function

```
UE::Sequencer::FCastableTypeTable::FCastableTypeTable(uint8 * InTypeMaskStorage)
```

AST · строки 47–49

```
48 Инициализирует — : TypeMask(InTypeMaskStorage)
49 Пустое тело функции.
```

<a id="sym-1098608"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Commit

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 51 · function

```
FCastableTypeTable * UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Commit(uint32 TypeID,FName InName)
```

Границы Ctags · строки 51–84

```
53 Объявляет — using namespace UE::MovieScene;
55 Объявляет — uint8* NewType = (uint8*)FMemory::Malloc(ByteSize(), alignof(FCastableTypeTable));
65 Объявляет — uint8* DataOffset = NewType + sizeof(FCastableTypeTable);
67 Объявляет — FCastableTypeTable* NewTable = new (NewType) FCastableTypeTable(DataOffset);
68 Записывает в NewTable->ThisTypeID значение TypeID
69 Записывает в NewTable->ThisTypeName значение InName
71 Вызывает TypeMask.CopyToUnsafe(NewTable->TypeMask, TypeMask.NumBuckets())
73 Обновляет DataOffset операцией += с TypeMask.NumBuckets()*sizeof(decltype(NewTable->TypeMask)::BucketType)
76 Записывает в NewTable->StaticTypeOffsets значение reinterpret_cast<int16*>(DataOffset)
77 Записывает в NewTable->NumStaticTypes значение (uint32)StaticTypeOffsets.Num()
78 Вызывает FMemory::Memcpy(NewTable->StaticTypeOffsets, StaticTypeOffsets.GetData(), sizeof(int16)*StaticTypeOffsets.Num())
80 Вызывает checkf(!GCastableTypeInfo.TypeNameToAllocation.Contains(InName), TEXT("Type name %s has already been registered. This is not supported!"), *InName.ToString())
81 Вызывает GCastableTypeInfo.TypeNameToAllocation.Add(InName, NewType)
83 Возвращает NewTable
```

<a id="sym-1098609"></a>

## UE::Sequencer::FCastableTypeTable::FindTypeByName

Source/Editor/SequencerCore/Private/MVVM/ICastable.cpp, строка 86 · function

```
const FCastableTypeTable * UE::Sequencer::FCastableTypeTable::FindTypeByName(FName InName)
```

AST · строки 86–93

```
88 Если (void* const * TypeInfo = GCastableTypeInfo.TypeNameToAllocation.Find(InName))
90   Возвращает reinterpret_cast<const FCastableTypeTable*>(*TypeInfo)
92 Возвращает nullptr
```

<a id="sym-1098610"></a>

## UE::Sequencer::FSequencerCoreSelection::Empty

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelection.cpp, строка 9 · function

```
void UE::Sequencer::FSequencerCoreSelection::Empty()
```

AST · строки 9–16

```
11 Объявляет — FSelectionEventSuppressor Suppressor = SuppressEvents();
12 Перебор — for (FSelectionBase* Selection : SelectionSets)
14   Вызывает Selection->Empty()
```

<a id="sym-1098611"></a>

## UE::Sequencer::FSequencerCoreSelection::SuppressEvents

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelection.cpp, строка 18 · function

```
FSelectionEventSuppressor UE::Sequencer::FSequencerCoreSelection::SuppressEvents()
```

Возвращает результат FSelectionEventSuppressor с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FSelectionEventSuppressor(this)
```

<a id="sym-1098612"></a>

## UE::Sequencer::FSequencerCoreSelection::SuppressEventsLongRunning

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelection.cpp, строка 23 · function

```
TUniquePtr<FSelectionEventSuppressor> UE::Sequencer::FSequencerCoreSelection::SuppressEventsLongRunning()
```

AST · строки 23–26

```
25 Возвращает MakeUnique<FSelectionEventSuppressor>(this)
```

<a id="sym-1098613"></a>

## UE::Sequencer::FSequencerCoreSelection::BroadcastSelectionChanged

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelection.cpp, строка 28 · function

```
void UE::Sequencer::FSequencerCoreSelection::BroadcastSelectionChanged()
```

AST · строки 28–65

```
30 Объявляет — TOptional<FSelectionEventSuppressor> Suppressor;
32 Объявляет — TGuardValue<bool> TriggerGuard(bTriggeringSelectionEvents, true);
34 Объявляет — const uint32 OldSerialNumber = SerialNumber;
36 Перебор — for (FSelectionBase* Selection : SelectionSets)
38   Если (Selection->bSelectionChanged)
40     Записывает в Selection->bSelectionChanged значение false
43     Если (OldSerialNumber == SerialNumber)
45       Операция — ++SerialNumber
46       Вызывает PreBroadcastChangeEvent()
50     Вызывает Suppressor.Emplace(this)
52     Вызывает Selection->OnChanged.Broadcast()
54     Если (!ensureMsgf(!Selection->bSelectionChanged, TEXT("Recursive event loop detected for selection changed event. Is something missing a check for IsTriggeringSelectionChangedEvents()?")))
56       Записывает в Selection->bSelectionChanged значение false
61 Если (OldSerialNumber != SerialNumber)
63   Вызывает OnChanged.Broadcast()
```

<a id="sym-1098614"></a>

## UE::Sequencer::FSelectionBase::Empty

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelectionTypes.cpp, строка 9 · function

```
void UE::Sequencer::FSelectionBase::Empty()
```

AST · строки 9–13

```
11 Объявляет — FSelectionEventSuppressor SuppressEvents(Owner);
12 Вызывает EmptyImpl()
```

<a id="sym-1098615"></a>

## UE::Sequencer::FSelectionBase::ReportChanges

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerCoreSelectionTypes.cpp, строка 15 · function

```
void UE::Sequencer::FSelectionBase::ReportChanges(bool bInSelectionChanged)
```

AST · строки 15–25

```
17 Если (Owner)
19   Если (bInSelectionChanged && !bSelectionChanged)
21     Вызывает Owner->PreSelectionSetChangeEvent(this)
23   Обновляет bSelectionChanged операцией |= с bInSelectionChanged
```

<a id="sym-1098616"></a>

## UE::Sequencer::FOutlinerSelection::OnSelectItem

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerOutlinerSelection.cpp, строка 10 · function

```
bool UE::Sequencer::FOutlinerSelection::OnSelectItem(const TWeakViewModelPtr<IOutlinerExtension> & WeakViewModel)
```

AST · строки 10–25

```
12 Если (TViewModelPtr<IOutlinerExtension> Outliner = WeakViewModel.Pin())
14   Объявляет — ISelectableExtension* Selectable = Outliner.AsModel()->CastThis<ISelectableExtension>();
15   Если (Selectable && Selectable->IsSelectable() == ESelectionIntent::Never)
17     Возвращает false
20   Вызывает Outliner->SetSelectionState(EOutlinerSelectionState::SelectedDirectly)
21   Возвращает true
24 Возвращает false
```

<a id="sym-1098617"></a>

## UE::Sequencer::FOutlinerSelection::OnDeselectItem

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerOutlinerSelection.cpp, строка 26 · function

```
void UE::Sequencer::FOutlinerSelection::OnDeselectItem(const TWeakViewModelPtr<IOutlinerExtension> & WeakViewModel)
```

AST · строки 26–32

```
28 Если (TViewModelPtr<IOutlinerExtension> Outliner = WeakViewModel.Pin())
30   Вызывает Outliner->SetSelectionState(EOutlinerSelectionState::None)
```

<a id="sym-1098618"></a>

## UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerSelectionEventSuppressor.cpp, строка 9 · function

```
UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor(FSequencerCoreSelection * InSelection)
```

AST · строки 9–16

```
10 Инициализирует — : Selection(InSelection)
12 Если (Selection)
14   Операция — ++Selection->ScopedSuppressionCount
```

<a id="sym-1098619"></a>

## UE::Sequencer::FSelectionEventSuppressor::~FSelectionEventSuppressor

Source/Editor/SequencerCore/Private/MVVM/Selection/SequencerSelectionEventSuppressor.cpp, строка 18 · function

```
UE::Sequencer::FSelectionEventSuppressor::~FSelectionEventSuppressor()
```

AST · строки 18–30

```
20 Если (Selection)
22   Объявляет — const int32 NewCount = --Selection->ScopedSuppressionCount;
23   Вызывает ensureMsgf(NewCount >= 0, TEXT("RAII Mismatch between scoped selection suppressors! Count reached %d"), NewCount)
25   Если (NewCount == 0)
27     Вызывает Selection->BroadcastSelectionChanged()
```

<a id="sym-1098620"></a>

## UE::Sequencer::FSharedViewModelData::SubscribeToHierarchyChanged

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 14 · function

```
FSimpleMulticastDelegate & UE::Sequencer::FSharedViewModelData::SubscribeToHierarchyChanged(const TSharedPtr<FViewModel> & InModel)
```

Возвращает результат HierarchyChangedEventsByModel.FindOrAdd с аргументами InModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает HierarchyChangedEventsByModel.FindOrAdd(InModel)
```

<a id="sym-1098621"></a>

## UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 19 · function

```
void UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged(const TSharedPtr<FViewModel> & InModel,FDelegateHandle InHandle)
```

AST · строки 19–30

```
21 Если (FSimpleMulticastDelegate* Event = HierarchyChangedEventsByModel.Find(InModel))
23   Вызывает Event->Remove(InHandle)
25   Если (!Event->IsBound())
27     Вызывает HierarchyChangedEventsByModel.Remove(InModel)
```

<a id="sym-1098622"></a>

## UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 32 · function

```
void UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged(const TSharedPtr<FViewModel> & InModel,FDelegateUserObjectConst InUserObject)
```

AST · строки 32–43

```
34 Если (FSimpleMulticastDelegate* Event = HierarchyChangedEventsByModel.Find(InModel))
36   Вызывает Event->RemoveAll(InUserObject)
38   Если (!Event->IsBound())
40     Вызывает HierarchyChangedEventsByModel.Remove(InModel)
```

<a id="sym-1098623"></a>

## UE::Sequencer::FSharedViewModelData::PurgeStaleHandlers

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 45 · function

```
void UE::Sequencer::FSharedViewModelData::PurgeStaleHandlers()
```

AST · строки 45–55

```
47 Цикл — for (auto It = HierarchyChangedEventsByModel.CreateIterator(); It; ++It)
49   Объявляет — TSharedPtr<FViewModel> Model = It.Key().Pin();
50   Если (Model == nullptr || Model->GetSharedData().Get() != this)
52     Вызывает It.RemoveCurrent()
```

<a id="sym-1098624"></a>

## UE::Sequencer::FSharedViewModelData::PreHierarchicalChange

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 57 · function

```
void UE::Sequencer::FSharedViewModelData::PreHierarchicalChange(const TSharedPtr<FViewModel> & InChangedModel)
```

AST · строки 57–67

```
60 Если (!CurrentHierarchicalOperation)
62   Записывает в LatentOperation значение MakeUnique<FViewModelHierarchyOperation>(SharedThis(this))
65 Вызывает check(CurrentHierarchicalOperation)
66 Вызывает CurrentHierarchicalOperation->PreHierarchicalChange(InChangedModel)
```

<a id="sym-1098625"></a>

## UE::Sequencer::FSharedViewModelData::BroadcastHierarchicalChange

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 69 · function

```
void UE::Sequencer::FSharedViewModelData::BroadcastHierarchicalChange(const TSharedPtr<FViewModel> & InChangedModel)
```

AST · строки 69–80

```
71 Если (FSimpleMulticastDelegate* Event = HierarchyChangedEventsByModel.Find(InChangedModel))
73   Вызывает Event->Broadcast()
75   Если (!Event->IsBound())
77     Вызывает HierarchyChangedEventsByModel.Remove(InChangedModel)
```

<a id="sym-1098626"></a>

## UE::Sequencer::FSharedViewModelData::ReportLatentHierarchicalOperations

Source/Editor/SequencerCore/Private/MVVM/SharedViewModelData.cpp, строка 82 · function

```
void UE::Sequencer::FSharedViewModelData::ReportLatentHierarchicalOperations()
```

Передаёт управление LatentOperation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает LatentOperation.Reset()
```

<a id="sym-1098627"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<FViewModel>

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 8 · function

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<FViewModel>() const
```

Границы Ctags · строки 8–11

```
10 Возвращает static_cast<const TViewModelPtr<FViewModel>*>(this)->Storage.GetModel()
```

<a id="sym-1098628"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<FViewModel>

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 12 · function

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<FViewModel>() const
```

Границы Ctags · строки 12–15

```
14 Возвращает static_cast<const TViewModelPtr<FViewModel>*>(this)->Storage.GetModel()
```

<a id="sym-1098629"></a>

## UE::Sequencer::TViewModelConversions::AsWeak

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 16 · function

```
TWeakViewModelPtr<FViewModel> UE::Sequencer::TViewModelConversions::AsWeak() const
```

AST · строки 16–19

```
18 Возвращает *static_cast<const TViewModelPtr<FViewModel>*>(this)
```

<a id="sym-1098630"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<const FViewModel>

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 21 · function

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<const FViewModel>() const
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<const TViewModelPtr<const FViewModel>*>(this)->Storage.GetModel()
```

<a id="sym-1098631"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<const FViewModel>

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 25 · function

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<const FViewModel>() const
```

Границы Ctags · строки 25–28

```
27 Возвращает static_cast<const TViewModelPtr<const FViewModel>*>(this)->Storage.GetModel()
```

<a id="sym-1098632"></a>

## UE::Sequencer::TViewModelConversions::AsWeak

Source/Editor/SequencerCore/Private/MVVM/ViewModelPtr.cpp, строка 29 · function

```
TWeakViewModelPtr<const FViewModel> UE::Sequencer::TViewModelConversions::AsWeak() const
```

AST · строки 29–32

```
31 Возвращает *static_cast<const TViewModelPtr<const FViewModel>*>(this)
```

<a id="sym-1098633"></a>

## UE::Sequencer::FViewModelTypeID::RegisterNewID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeID.cpp, строка 10 · function

```
uint32 UE::Sequencer::FViewModelTypeID::RegisterNewID()
```

AST · строки 10–14

```
12 Объявляет — static uint32 ID = 0;
13 Возвращает ID++
```

<a id="sym-1098634"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 52 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ICompoundOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

Комментарий исходника

```
Interface types
```

<a id="sym-1098635"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 53 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDimmableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098636"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 54 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDraggableOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098637"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 55 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDraggableTrackAreaExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098638"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 56 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDroppableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098639"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 57 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IGeometryExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098640"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 58 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IGroupableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098641"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 59 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IHotspotExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098642"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 60 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IHoveredExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098643"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 61 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ILayerBarExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098644"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 62 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDeactivatableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098645"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 63 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IMutableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098646"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 64 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ILockableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098647"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 65 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IOutlinerDropTargetOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098648"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 66 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackAreaViewSpaceProviderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098649"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 67 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IViewSpaceClientExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098650"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 68 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FViewSpaceClientExtensionShim)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098651"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 69 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IObjectModelExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098652"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 70 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IHierarchicalCache)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098653"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 71 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098654"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 72 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IPinnableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098655"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 73 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IRecyclableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098656"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 74 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IRenameableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098657"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 75 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IResizableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098658"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 76 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISelectableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098659"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 77 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISoloableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098660"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 78 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISortableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098661"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 79 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IStretchableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098662"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 80 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITopTimeSliderOverlayExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098663"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 81 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackAreaExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098664"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 82 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackAreaOverlayExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098665"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 83 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackLaneExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098666"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 84 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDeletableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098667"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 85 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IKeyExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098668"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 88 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IDynamicExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

Комментарий исходника

```
Extension types
```

<a id="sym-1098669"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 89 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FDynamicExtensionContainer)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098670"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 90 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FLinkedOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098671"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 91 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FDeactiveStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098672"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 92 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FMuteStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098673"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 93 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FSoloStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098674"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 94 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FLockStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1098675"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 97 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FEditorViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

Комментарий исходника

```
View models
```

<a id="sym-1098676"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 98 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FOutlinerSpacer)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098677"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 99 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FOutlinerViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098678"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 100 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FTrackAreaViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098679"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 101 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FTrackAreaViewSpace)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098680"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 102 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098681"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 103 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSharedViewModelData)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098682"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 104 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FEditorSharedViewModelData)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1098683"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/SequencerCore/Private/MVVM/ViewModelTypeIDs.cpp, строка 107 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(ITrackAreaHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

Комментарий исходника

```
Views
```

<a id="sym-1098684"></a>

## UE::Sequencer::FEditorViewModel::GetEditorPanelType

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 19 · function

```
EViewModelListType UE::Sequencer::FEditorViewModel::GetEditorPanelType()
```

AST · строки 19–23

```
21 Объявляет — static EViewModelListType EditorPanelType = RegisterCustomModelListType();
22 Возвращает EditorPanelType
```

<a id="sym-1098685"></a>

## UE::Sequencer::FEditorViewModel::FEditorViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 25 · function

```
UE::Sequencer::FEditorViewModel::FEditorViewModel()
```

AST · строки 25–29

```
26 Инициализирует — : PanelList(GetEditorPanelType())
28 Вызывает RegisterChildList(&PanelList)
```

<a id="sym-1098686"></a>

## UE::Sequencer::FEditorViewModel::~FEditorViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 31 · function

```
UE::Sequencer::FEditorViewModel::~FEditorViewModel()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1098687"></a>

## UE::Sequencer::FEditorViewModel::InitializeEditor

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 35 · function

```
void UE::Sequencer::FEditorViewModel::InitializeEditor()
```

AST · строки 35–63

```
37 Вызывает ensureMsgf(!Outliner && !TrackArea, TEXT("This editor view-model has already been initialized"))
39 Вызывает PreInitializeEditorImpl()
41 Записывает в RootDataModel значение CreateRootModelImpl()
43 Объявляет — FViewModelChildren PanelChildren = GetEditorPanels();
45 Записывает в Outliner значение CreateOutlinerImpl()
46 Вызывает PanelChildren.AddChild(Outliner)
48 Записывает в TrackArea значение CreateTrackAreaImpl()
49 Вызывает PanelChildren.AddChild(TrackArea)
51 Объявляет — TWeakPtr<FViewModel> WeakRootDataModel(RootDataModel);
52 Вызывает Outliner->Initialize(FWeakViewModelPtr(WeakRootDataModel))
54 Записывает в Selection значение CreateSelectionImpl()
56 Объявляет — USequencerScriptingLayer* Scripting = CreateScriptingLayerImpl();
57 Вызывает Scripting->Initialize(SharedThis(this))
59 Вызывает ScriptingLayer.Reset(Scripting)
61 Вызывает SetSharedData(MakeShared<FSharedViewModelData>())
62 Вызывает InitializeEditorImpl()
```

<a id="sym-1098688"></a>

## UE::Sequencer::FEditorViewModel::GetRootModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 65 · function

```
FViewModelPtr UE::Sequencer::FEditorViewModel::GetRootModel() const
```

Возвращает результат FViewModelPtr с аргументами RootDataModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FViewModelPtr(RootDataModel)
```

<a id="sym-1098689"></a>

## UE::Sequencer::FEditorViewModel::GetEditorPanels

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 70 · function

```
FViewModelChildren UE::Sequencer::FEditorViewModel::GetEditorPanels()
```

Возвращает результат GetChildrenForList с аргументами &PanelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetChildrenForList(&PanelList)
```

<a id="sym-1098690"></a>

## UE::Sequencer::FEditorViewModel::GetOutliner

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 75 · function

```
TSharedPtr<FOutlinerViewModel> UE::Sequencer::FEditorViewModel::GetOutliner() const
```

AST · строки 75–78

```
77 Возвращает Outliner
```

<a id="sym-1098691"></a>

## UE::Sequencer::FEditorViewModel::GetTrackArea

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 80 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FEditorViewModel::GetTrackArea() const
```

AST · строки 80–83

```
82 Возвращает TrackArea
```

<a id="sym-1098692"></a>

## UE::Sequencer::FEditorViewModel::GetSelection

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 85 · function

```
TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FEditorViewModel::GetSelection() const
```

AST · строки 85–88

```
87 Возвращает Selection
```

<a id="sym-1098693"></a>

## UE::Sequencer::FEditorViewModel::GetScriptingLayer

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 90 · function

```
USequencerScriptingLayer * UE::Sequencer::FEditorViewModel::GetScriptingLayer() const
```

Возвращает результат ScriptingLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает ScriptingLayer.Get()
```

<a id="sym-1098694"></a>

## UE::Sequencer::FEditorViewModel::CreateRootModelImpl

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 95 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FEditorViewModel::CreateRootModelImpl()
```

AST · строки 95–98

```
97 Возвращает MakeShared<FViewModel>()
```

<a id="sym-1098695"></a>

## UE::Sequencer::FEditorViewModel::CreateOutlinerImpl

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 100 · function

```
TSharedPtr<FOutlinerViewModel> UE::Sequencer::FEditorViewModel::CreateOutlinerImpl()
```

AST · строки 100–103

```
102 Возвращает MakeShared<FOutlinerViewModel>()
```

<a id="sym-1098696"></a>

## UE::Sequencer::FEditorViewModel::CreateTrackAreaImpl

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 105 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FEditorViewModel::CreateTrackAreaImpl()
```

AST · строки 105–108

```
107 Возвращает MakeShared<FTrackAreaViewModel>()
```

<a id="sym-1098697"></a>

## UE::Sequencer::FEditorViewModel::CreateSelectionImpl

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 110 · function

```
TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FEditorViewModel::CreateSelectionImpl()
```

AST · строки 110–115

```
112 Операция — struct FShellSelection : FSequencerCoreSelection {}
114 Возвращает MakeShared<FShellSelection>()
```

<a id="sym-1098698"></a>

## UE::Sequencer::FEditorViewModel::CreateScriptingLayerImpl

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 117 · function

```
USequencerScriptingLayer * UE::Sequencer::FEditorViewModel::CreateScriptingLayerImpl()
```

AST · строки 117–120

```
119 Возвращает NewObject<USequencerScriptingLayer>()
```

<a id="sym-1098699"></a>

## UE::Sequencer::FEditorViewModel::IsReadOnly

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 122 · function

```
bool UE::Sequencer::FEditorViewModel::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-1098700"></a>

## UE::Sequencer::FEditorViewModel::GetViewDensity

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 127 · function

```
FViewDensityInfo UE::Sequencer::FEditorViewModel::GetViewDensity() const
```

AST · строки 127–130

```
129 Возвращает ViewDensity
```

<a id="sym-1098701"></a>

## UE::Sequencer::FEditorViewModel::SetViewDensity

Source/Editor/SequencerCore/Private/MVVM/ViewModels/EditorViewModel.cpp, строка 132 · function

```
void UE::Sequencer::FEditorViewModel::SetViewDensity(const FViewDensityInfo & InViewDensity)
```

Выполняет присваивание ViewDensity из InViewDensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в ViewDensity значение InViewDensity
```

<a id="sym-1098702"></a>

## UE::Sequencer::FAddOutlinerColumn::FAddOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/AddOutlinerColumn.cpp, строка 8 · function

```
UE::Sequencer::FAddOutlinerColumn::FAddOutlinerColumn()
```

AST · строки 8–14

```
10 Записывает в Name значение FCommonOutlinerNames::Add
11 Записывает в Label значение NSLOCTEXT("FAddOutlinerColumn", "AddColumnAdd", "Add")
12 Записывает в Position значение FOutlinerColumnPosition{ 20, EOutlinerColumnGroup::Center }
13 Записывает в Layout значение FOutlinerColumnLayout{ 14.f, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098703"></a>

## UE::Sequencer::FColorPickerOutlinerColumn::FColorPickerOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/ColorPickerOutlinerColumn.cpp, строка 8 · function

```
UE::Sequencer::FColorPickerOutlinerColumn::FColorPickerOutlinerColumn()
```

AST · строки 8–14

```
10 Записывает в Name значение FCommonOutlinerNames::ColorPicker
11 Записывает в Label значение NSLOCTEXT("FColorPickerOutlinerColumn", "ColorPickerColumnColorPicker", "Color Picker")
12 Записывает в Position значение FOutlinerColumnPosition{ 30, EOutlinerColumnGroup::RightGutter }
13 Записывает в Layout значение FOutlinerColumnLayout{ 6.f, FMargin(0.f), HAlign_Fill, VAlign_Fill, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098704"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::FDeactivateOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.cpp, строка 14 · function

```
UE::Sequencer::FDeactivateOutlinerColumn::FDeactivateOutlinerColumn()
```

AST · строки 14–20

```
16 Записывает в Name значение FCommonOutlinerNames::Deactivate
17 Записывает в Label значение LOCTEXT("DeactivateColumnLabel", "Deactivate")
18 Записывает в Position значение FOutlinerColumnPosition{ 20, EOutlinerColumnGroup::AssetToggles }
19 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098705"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.cpp, строка 22 · function

```
bool UE::Sequencer::FDeactivateOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 22–31

```
24 Если (const FDeactiveStateCacheExtension* const StateCache = InParams.OutlinerExtension.AsModel()->GetSharedData()->CastThis<FDeactiveStateCacheExtension>())
26   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(InParams.OutlinerExtension) , ECachedDeactiveState::Deactivatable | ECachedDeactiveState::DeactivatableChildren)
30 Возвращает false
```

<a id="sym-1098706"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.cpp, строка 33 · function

```
TSharedPtr<SWidget> UE::Sequencer::FDeactivateOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 33–36

```
35 Возвращает SNew(SDeactivateColumnWidget, SharedThis(this), InParams)
```

<a id="sym-1098707"></a>

## UE::Sequencer::FEditOutlinerColumn::FEditOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/EditOutlinerColumn.cpp, строка 8 · function

```
UE::Sequencer::FEditOutlinerColumn::FEditOutlinerColumn()
```

AST · строки 8–16

```
10 Объявляет — EOutlinerColumnFlags Flags = EOutlinerColumnFlags::OverflowSubsequentEmptyCells | EOutlinerColumnFlags::OverflowOnHover;
12 Записывает в Name значение FCommonOutlinerNames::Edit
13 Записывает в Label значение NSLOCTEXT("FEditOutlinerColumn", "EditColumnEdit", "Edit")
14 Записывает в Position значение FOutlinerColumnPosition{ 10, EOutlinerColumnGroup::Center }
15 Записывает в Layout значение FOutlinerColumnLayout{ 0.4f, FMargin(4.f, 1.f), HAlign_Fill, VAlign_Center, EOutlinerColumnSizeMode::Stretch, Flags }
```

<a id="sym-1098708"></a>

## UE::Sequencer::FKeyFrameOutlinerColumn::FKeyFrameOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/KeyFrameOutlinerColumn.cpp, строка 8 · function

```
UE::Sequencer::FKeyFrameOutlinerColumn::FKeyFrameOutlinerColumn()
```

AST · строки 8–14

```
10 Записывает в Name значение FCommonOutlinerNames::KeyFrame
11 Записывает в Label значение NSLOCTEXT("FKeyFrameOutlinerColumn", "ColumnName", "Key Frame")
12 Записывает в Position значение FOutlinerColumnPosition{ 20, EOutlinerColumnGroup::RightGutter }
13 Записывает в Layout значение FOutlinerColumnLayout{ 34.f, FMargin(0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed }
```

<a id="sym-1098709"></a>

## UE::Sequencer::FKeyFrameOutlinerColumn::IsColumnVisibleByDefault

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/KeyFrameOutlinerColumn.cpp, строка 16 · function

```
bool UE::Sequencer::FKeyFrameOutlinerColumn::IsColumnVisibleByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-1098710"></a>

## UE::Sequencer::FLabelOutlinerColumn::FLabelOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/LabelOutlinerColumn.cpp, строка 11 · function

```
UE::Sequencer::FLabelOutlinerColumn::FLabelOutlinerColumn()
```

AST · строки 11–19

```
13 Объявляет — EOutlinerColumnFlags Flags = EOutlinerColumnFlags::OverflowSubsequentEmptyCells | EOutlinerColumnFlags::OverflowOnHover | EOutlinerColumnFlags::Hidden;
15 Записывает в Name значение FCommonOutlinerNames::Label
16 Записывает в Label значение LOCTEXT("LabelColumnLabel", "Label")
17 Записывает в Position значение FOutlinerColumnPosition{ 0, EOutlinerColumnGroup::Center }
18 Записывает в Layout значение FOutlinerColumnLayout{ 0.6f, FMargin(4.f, 0.f), HAlign_Fill, VAlign_Center, EOutlinerColumnSizeMode::Stretch, Flags }
```

<a id="sym-1098711"></a>

## UE::Sequencer::FLabelOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/LabelOutlinerColumn.cpp, строка 21 · function

```
TSharedPtr<SWidget> UE::Sequencer::FLabelOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

Возвращает результат InParams.OutlinerExtension->CreateOutlinerView с аргументами FCreateOutlinerViewParams{ TreeViewRow, InParams.Editor }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает InParams.OutlinerExtension->CreateOutlinerView(FCreateOutlinerViewParams{ TreeViewRow, InParams.Editor })
```

<a id="sym-1098712"></a>

## UE::Sequencer::FLockOutlinerColumn::FLockOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.cpp, строка 13 · function

```
UE::Sequencer::FLockOutlinerColumn::FLockOutlinerColumn()
```

AST · строки 13–19

```
15 Записывает в Name значение FCommonOutlinerNames::Lock
16 Записывает в Label значение LOCTEXT("LockColumnLabel", "Lock")
17 Записывает в Position значение FOutlinerColumnPosition{ 10, EOutlinerColumnGroup::AssetToggles }
18 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098713"></a>

## UE::Sequencer::FLockOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.cpp, строка 21 · function

```
bool UE::Sequencer::FLockOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 21–29

```
23 Если (FLockStateCacheExtension* LockStateCache = InParams.OutlinerExtension.AsModel()->GetSharedData()->CastThis<FLockStateCacheExtension>())
25   Возвращает EnumHasAnyFlags(LockStateCache->GetCachedFlags(InParams.OutlinerExtension), ECachedLockState::Lockable | ECachedLockState::LockableChildren)
28 Возвращает false
```

<a id="sym-1098714"></a>

## UE::Sequencer::FLockOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.cpp, строка 31 · function

```
TSharedPtr<SWidget> UE::Sequencer::FLockOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 31–34

```
33 Возвращает SNew(SLockColumnWidget, SharedThis(this), InParams)
```

<a id="sym-1098715"></a>

## UE::Sequencer::FMuteOutlinerColumn::FMuteOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.cpp, строка 15 · function

```
UE::Sequencer::FMuteOutlinerColumn::FMuteOutlinerColumn()
```

AST · строки 15–21

```
17 Записывает в Name значение FCommonOutlinerNames::Mute
18 Записывает в Label значение LOCTEXT("MuteColumnLabel", "Mute")
19 Записывает в Position значение FOutlinerColumnPosition{ 0, EOutlinerColumnGroup::TransientToggles }
20 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098716"></a>

## UE::Sequencer::FMuteOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.cpp, строка 23 · function

```
bool UE::Sequencer::FMuteOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 23–31

```
25 Если (FMuteStateCacheExtension* MuteStateCache = InParams.OutlinerExtension.AsModel()->GetSharedData()->CastThis<FMuteStateCacheExtension>())
27   Возвращает EnumHasAnyFlags(MuteStateCache->GetCachedFlags(InParams.OutlinerExtension), ECachedMuteState::Mutable | ECachedMuteState::MutableChildren)
30 Возвращает false
```

<a id="sym-1098717"></a>

## UE::Sequencer::FMuteOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.cpp, строка 33 · function

```
TSharedPtr<SWidget> UE::Sequencer::FMuteOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 33–36

```
35 Возвращает SNew(SMuteColumnWidget, SharedThis(this), InParams)
```

<a id="sym-1098718"></a>

## UE::Sequencer::FNavOutlinerColumn::FNavOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/NavOutlinerColumn.cpp, строка 8 · function

```
UE::Sequencer::FNavOutlinerColumn::FNavOutlinerColumn()
```

AST · строки 8–14

```
10 Записывает в Name значение FCommonOutlinerNames::Nav
11 Записывает в Label значение NSLOCTEXT("FNavOutlinerColumn", "ColumnName", "Key Navigation")
12 Записывает в Position значение FOutlinerColumnPosition{ 10, EOutlinerColumnGroup::RightGutter }
13 Записывает в Layout значение FOutlinerColumnLayout{ 74.f, FMargin(0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed }
```

<a id="sym-1098719"></a>

## UE::Sequencer::FOutlinerHeaderRowWidgetMetaData::SLATE_METADATA_TYPE

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/OutlinerColumnTypesPrivate.h, строка 14 · prototype

```
UE::Sequencer::FOutlinerHeaderRowWidgetMetaData::SLATE_METADATA_TYPE(FOutlinerHeaderRowWidgetMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1098720"></a>

## UE::Sequencer::FSoloOutlinerColumn::FSoloOutlinerColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.cpp, строка 13 · function

```
UE::Sequencer::FSoloOutlinerColumn::FSoloOutlinerColumn()
```

AST · строки 13–19

```
15 Записывает в Name значение FCommonOutlinerNames::Solo
16 Записывает в Label значение LOCTEXT("SoloColumnLabel", "Solo")
17 Записывает в Position значение FOutlinerColumnPosition{ 10, EOutlinerColumnGroup::TransientToggles }
18 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1098721"></a>

## UE::Sequencer::FSoloOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.cpp, строка 21 · function

```
bool UE::Sequencer::FSoloOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 21–29

```
23 Если (FSoloStateCacheExtension* SoloStateCache = InParams.OutlinerExtension.AsModel()->GetSharedData()->CastThis<FSoloStateCacheExtension>())
25   Возвращает EnumHasAnyFlags(SoloStateCache->GetCachedFlags(InParams.OutlinerExtension), ECachedSoloState::Soloable | ECachedSoloState::SoloableChildren)
28 Возвращает false
```

<a id="sym-1098722"></a>

## UE::Sequencer::FSoloOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.cpp, строка 31 · function

```
TSharedPtr<SWidget> UE::Sequencer::FSoloOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 31–34

```
33 Возвращает SNew(SSoloColumnWidget, SharedThis(this), InParams)
```

<a id="sym-1098723"></a>

## UE::Sequencer::FOutlinerSpacer::FOutlinerSpacer

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 24 · function

```
UE::Sequencer::FOutlinerSpacer::FOutlinerSpacer(float InDesiredSpacerHeight)
```

AST · строки 24–28

```
25 Инициализирует — : DesiredSpacerHeight(InDesiredSpacerHeight) , CustomOrder(-1)
27 Пустое тело функции.
```

<a id="sym-1098724"></a>

## UE::Sequencer::FOutlinerSpacer::~FOutlinerSpacer

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 30 · function

```
UE::Sequencer::FOutlinerSpacer::~FOutlinerSpacer()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1098725"></a>

## UE::Sequencer::FOutlinerSpacer::HasBackground

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 34 · function

```
bool UE::Sequencer::FOutlinerSpacer::HasBackground() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1098726"></a>

## UE::Sequencer::FOutlinerSpacer::GetIdentifier

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 39 · function

```
FName UE::Sequencer::FOutlinerSpacer::GetIdentifier() const
```

AST · строки 39–42

```
41 Возвращает "Spacer"
```

<a id="sym-1098727"></a>

## UE::Sequencer::FOutlinerSpacer::GetOutlinerSizing

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 44 · function

```
FOutlinerSizing UE::Sequencer::FOutlinerSpacer::GetOutlinerSizing() const
```

AST · строки 44–49

```
46 Объявляет — FOutlinerSizing Sizing{ DesiredSpacerHeight };
47 Записывает в Sizing.Flags значение EOutlinerSizingFlags::None
48 Возвращает Sizing
```

<a id="sym-1098728"></a>

## UE::Sequencer::FOutlinerSpacer::CreateContextMenuWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 51 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerSpacer::CreateContextMenuWidget(const FCreateOutlinerContextMenuWidgetParams & InParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–54

```
53 Возвращает nullptr
```

<a id="sym-1098729"></a>

## UE::Sequencer::FOutlinerSpacer::SortChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 56 · function

```
void UE::Sequencer::FOutlinerSpacer::SortChildren()
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1098730"></a>

## UE::Sequencer::FOutlinerSpacer::GetSortingKey

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 61 · function

```
FSortingKey UE::Sequencer::FOutlinerSpacer::GetSortingKey() const
```

AST · строки 61–67

```
63 Объявляет — FSortingKey Key;
64 Записывает в Key.Priority значение MAX_int8
65 Записывает в Key.CustomOrder значение CustomOrder
66 Возвращает Key
```

<a id="sym-1098731"></a>

## UE::Sequencer::FOutlinerSpacer::SetCustomOrder

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 69 · function

```
void UE::Sequencer::FOutlinerSpacer::SetCustomOrder(int32 InCustomOrder)
```

Выполняет присваивание CustomOrder из InCustomOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в CustomOrder значение InCustomOrder
```

<a id="sym-1098732"></a>

## UE::Sequencer::FOutlinerSpacer::CanAcceptDrop

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 74 · function

```
TOptional<EItemDropZone> UE::Sequencer::FOutlinerSpacer::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 74–83

```
76 Объявляет — TSharedPtr<FOutlinerViewModelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FOutlinerViewModelDragDropOp>();
77 Если (!DragDropOp)
79   Возвращает TOptional<EItemDropZone>()
82 Возвращает EItemDropZone::AboveItem
```

<a id="sym-1098733"></a>

## UE::Sequencer::FOutlinerSpacer::PerformDrop

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerSpacer.cpp, строка 85 · function

```
void UE::Sequencer::FOutlinerSpacer::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 85–92

```
87 Объявляет — TViewModelPtr<IOutlinerDropTargetOutlinerExtension> Parent = FindAncestorOfType<IOutlinerDropTargetOutlinerExtension>();
88 Если (Parent)
90   Вызывает Parent->PerformDrop(SharedThis(this), DragDropEvent, EItemDropZone::AboveItem)
```

<a id="sym-1098734"></a>

## UE::Sequencer::FOutlinerViewModel::FOutlinerViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 27 · function

```
UE::Sequencer::FOutlinerViewModel::FOutlinerViewModel()
```

AST · строки 27–30

```
28 Инициализирует — : bRootItemsInvalidated(false)
29 Пустое тело функции.
```

<a id="sym-1098735"></a>

## UE::Sequencer::FOutlinerViewModel::Initialize

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 32 · function

```
void UE::Sequencer::FOutlinerViewModel::Initialize(const FWeakViewModelPtr & InWeakRootDataModel)
```

AST · строки 32–46

```
34 Вызывает ensureMsgf(!WeakRootDataModel.Pin().IsValid(), TEXT("This outliner has already been initialized"))
35 Вызывает ensureMsgf(GetParent().IsValid(), TEXT("This outliner must be parented to an FEditorViewModel before being initialized"))
37 Записывает в WeakRootDataModel значение InWeakRootDataModel
38 Записывает в bRootItemsInvalidated значение true
40 Если (FViewModelPtr NewRootDataModel = WeakRootDataModel.Pin())
42   Объявляет — TSharedPtr<FSharedViewModelData> NewRootSharedData = NewRootDataModel->GetSharedData();
43   Вызывает NewRootSharedData->SubscribeToHierarchyChanged(NewRootDataModel) .AddSP(this, &FOutlinerViewModel::HandleDataHierarchyChanged)
```

<a id="sym-1098736"></a>

## UE::Sequencer::FOutlinerViewModel::HandleDataHierarchyChanged

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 48 · function

```
void UE::Sequencer::FOutlinerViewModel::HandleDataHierarchyChanged()
```

AST · строки 48–52

```
50 Записывает в bRootItemsInvalidated значение true
51 Вызывает OnRefreshed.Broadcast()
```

<a id="sym-1098737"></a>

## UE::Sequencer::FOutlinerViewModel::GetEditor

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 54 · function

```
TSharedPtr<FEditorViewModel> UE::Sequencer::FOutlinerViewModel::GetEditor() const
```

AST · строки 54–61

```
56 Если (TSharedPtr<FViewModel> Parent = GetParent())
58   Возвращает Parent->CastThisSharedChecked<FEditorViewModel>()
60 Возвращает nullptr
```

<a id="sym-1098738"></a>

## UE::Sequencer::FOutlinerViewModel::SetHoveredItem

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 63 · function

```
void UE::Sequencer::FOutlinerViewModel::SetHoveredItem(TViewModelPtr<IOutlinerExtension> InHoveredItem)
```

AST · строки 63–91

```
66 Если (InHoveredItem && InHoveredItem.AsModel()->IsA<FOutlinerSpacer>())
68   Записывает в InHoveredItem значение nullptr
71 Объявляет — TViewModelPtr<IOutlinerExtension> CurrentHovered = GetHoveredItem();
72 Если (CurrentHovered == InHoveredItem)
74   Завершает вызов без значения
77 Если (CurrentHovered)
79   Если (TSharedPtr<IHoveredExtension> CurrentHoveredExtension = CurrentHovered.ImplicitCast())
81     Вызывает CurrentHoveredExtension->OnUnhovered()
85 Записывает в WeakHoveredItem значение InHoveredItem
87 Если (TSharedPtr<IHoveredExtension> NewHoveredExtension = InHoveredItem.ImplicitCast())
89   Вызывает NewHoveredExtension->OnHovered()
```

<a id="sym-1098739"></a>

## UE::Sequencer::FOutlinerViewModel::GetHoveredItem

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 93 · function

```
TViewModelPtr<IOutlinerExtension> UE::Sequencer::FOutlinerViewModel::GetHoveredItem() const
```

Возвращает результат WeakHoveredItem.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает WeakHoveredItem.Pin()
```

<a id="sym-1098740"></a>

## UE::Sequencer::FOutlinerViewModel::CreateContextMenuWidget

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 98 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerViewModel::CreateContextMenuWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–101

```
100 Возвращает nullptr
```

<a id="sym-1098741"></a>

## UE::Sequencer::FOutlinerViewModel::RequestUpdate

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 103 · function

```
void UE::Sequencer::FOutlinerViewModel::RequestUpdate()
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-1098742"></a>

## UE::Sequencer::FOutlinerViewModel::GetRootItem

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 108 · function

```
FViewModelPtr UE::Sequencer::FOutlinerViewModel::GetRootItem() const
```

Возвращает результат WeakRootDataModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает WeakRootDataModel.Pin()
```

<a id="sym-1098743"></a>

## UE::Sequencer::FOutlinerViewModel::GetTopLevelItems

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 113 · function

```
TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FOutlinerViewModel::GetTopLevelItems() const
```

AST · строки 113–135

```
116 Если (bRootItemsInvalidated)
118   Объявляет — FOutlinerViewModel* MutableThis = const_cast<FOutlinerViewModel*>(this);
120   Записывает в MutableThis->bRootItemsInvalidated значение false
121   Вызывает MutableThis->RootItems.Reset()
123   Объявляет — TSharedPtr<FViewModel> Root = WeakRootDataModel.Pin();
124   Если (Root)
127     Цикл — for (TParentFirstChildIterator<IOutlinerExtension> It = Root->GetDescendantsOfType<IOutlinerExtension>(); It; ++It)
129       Вызывает MutableThis->RootItems.Add(*It)
130       Вызывает It.IgnoreCurrentChildren()
134 Возвращает RootItems
```

<a id="sym-1098744"></a>

## UE::Sequencer::FOutlinerViewModel::UnpinAllNodes

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 137 · function

```
void UE::Sequencer::FOutlinerViewModel::UnpinAllNodes()
```

AST · строки 137–146

```
138 Пустое тело функции.
```

<a id="sym-1098745"></a>

## UE::Sequencer::FOutlinerViewModel::InitiateDrag

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModel.cpp, строка 148 · function

```
TSharedRef<FDragDropOperation> UE::Sequencer::FOutlinerViewModel::InitiateDrag(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedModels)
```

AST · строки 148–152

```
150 Объявляет — FText DefaultText = FText::Format( NSLOCTEXT( "OutlinerViewModel", "DefaultDragDropFormat", "Move {0} item(s)" ), FText::AsNumber( InDraggedModels.Num() ) );
151 Возвращает FOutlinerViewModelDragDropOp::New( MoveTemp(InDraggedModels), DefaultText, nullptr )
```

<a id="sym-1098746"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::New

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 30 · function

```
TSharedRef<FOutlinerViewModelDragDropOp> UE::Sequencer::FOutlinerViewModelDragDropOp::New(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedViewModels,FText InDefaultText,const FSlateBrush * InDefaultIcon)
```

AST · строки 30–40

```
32 Объявляет — TSharedRef<FOutlinerViewModelDragDropOp> NewOp = MakeShareable(new FOutlinerViewModelDragDropOp);
34 Записывает в NewOp->WeakViewModels значение MoveTemp(InDraggedViewModels)
35 Записывает в NewOp->DefaultHoverText значение NewOp->CurrentHoverText = InDefaultText
36 Записывает в NewOp->DefaultHoverIcon значение NewOp->CurrentIconBrush = InDefaultIcon
38 Вызывает NewOp->Construct()
39 Возвращает NewOp
```

<a id="sym-1098747"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::ResetToDefaultToolTip

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 42 · function

```
void UE::Sequencer::FOutlinerViewModelDragDropOp::ResetToDefaultToolTip()
```

AST · строки 42–46

```
44 Записывает в CurrentHoverText значение DefaultHoverText
45 Записывает в CurrentIconBrush значение DefaultHoverIcon
```

<a id="sym-1098748"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::Construct

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 48 · function

```
void UE::Sequencer::FOutlinerViewModelDragDropOp::Construct()
```

AST · строки 48–77

```
50 Вызывает FGraphEditorDragDropAction::Construct()
52 Вызывает SetFeedbackMessage( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FOutlinerViewModelDragDropOp::GetDecoratorIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FOutlinerViewModelDragDropOp::GetDecoratorText) ] ] )
```

<a id="sym-1098749"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetDraggedViewModels

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 79 · function

```
TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FOutlinerViewModelDragDropOp::GetDraggedViewModels() const
```

AST · строки 79–82

```
81 Возвращает WeakViewModels
```

<a id="sym-1098750"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::ValidateParentChildDrop

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 84 · function

```
bool UE::Sequencer::FOutlinerViewModelDragDropOp::ValidateParentChildDrop(const FViewModel & ProspectiveItem)
```

AST · строки 84–95

```
86 Перебор — for (const TViewModelPtr<IOutlinerExtension>& OutlinerItem : ProspectiveItem.GetAncestorsOfType<IOutlinerExtension>())
88   Если (WeakViewModels.Contains(OutlinerItem))
90     Записывает в CurrentHoverText значение LOCTEXT("ParentIntoChildDragError", "Can't drag a parent into one of its children.")
91     Возвращает false
94 Возвращает true
```

<a id="sym-1098751"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetTargetAndDropModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/OutlinerViewModelDragDropOp.cpp, строка 97 · function

```
void UE::Sequencer::FOutlinerViewModelDragDropOp::GetTargetAndDropModel(const FViewModelPtr & CurrentViewModel,EItemDropZone InItemDropZone,FViewModelPtr & DropModel,FViewModelPtr & TargetModel) const
```

AST · строки 97–107

```
99 Записывает в DropModel значение CurrentViewModel
102 Если (InItemDropZone == EItemDropZone::AboveItem || InItemDropZone == EItemDropZone::BelowItem)
104   Записывает в TargetModel значение DropModel
105   Записывает в DropModel значение DropModel->CastParent<IOutlinerDropTargetOutlinerExtension>()
```

<a id="sym-1098752"></a>

## UE::Sequencer::FTrackAreaViewModel::FTrackAreaViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 20 · function

```
UE::Sequencer::FTrackAreaViewModel::FTrackAreaViewModel()
```

AST · строки 20–24

```
22 Записывает в bHotspotLocked значение false
23 Записывает в bEditToolLocked значение false
```

<a id="sym-1098753"></a>

## UE::Sequencer::FTrackAreaViewModel::~FTrackAreaViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 26 · function

```
UE::Sequencer::FTrackAreaViewModel::~FTrackAreaViewModel()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1098754"></a>

## UE::Sequencer::FTrackAreaViewModel::OnConstruct

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 30 · function

```
void UE::Sequencer::FTrackAreaViewModel::OnConstruct()
```

Передаёт управление UpdateViewSpaces без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UpdateViewSpaces()
```

<a id="sym-1098755"></a>

## UE::Sequencer::FTrackAreaViewModel::GetEditor

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 35 · function

```
TSharedPtr<FEditorViewModel> UE::Sequencer::FTrackAreaViewModel::GetEditor() const
```

AST · строки 35–42

```
37 Если (TSharedPtr<FViewModel> Parent = GetParent())
39   Возвращает Parent->CastThisSharedChecked<FEditorViewModel>()
41 Возвращает nullptr
```

<a id="sym-1098756"></a>

## UE::Sequencer::FTrackAreaViewModel::UpdateViewSpaces

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 44 · function

```
void UE::Sequencer::FTrackAreaViewModel::UpdateViewSpaces()
```

AST · строки 44–59

```
46 Вызывает ViewSpaces.Empty()
48 Объявляет — FViewModelPtr RootModel = GetEditor()->GetRootModel();
49 Объявляет — FSimpleMulticastDelegate& Event = RootModel->GetSharedData()->SubscribeToHierarchyChanged(RootModel);
50 Если (!Event.IsBoundToObject(this))
52   Вызывает Event.AddSP(this, &FTrackAreaViewModel::UpdateViewSpaces)
55 Перебор — for (TViewModelPtr<ITrackAreaViewSpaceProviderExtension> ViewSpace : RootModel->GetChildrenOfType<ITrackAreaViewSpaceProviderExtension>())
57   Вызывает ViewSpace->UpdateViewSpaces(*this)
```

<a id="sym-1098757"></a>

## UE::Sequencer::FTrackAreaViewModel::AddEditTool

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 61 · function

```
void UE::Sequencer::FTrackAreaViewModel::AddEditTool(TSharedPtr<ISequencerEditTool> InNewTool)
```

AST · строки 61–64

```
63 Вызывает EditTools.Add(MoveTemp(InNewTool))
```

<a id="sym-1098758"></a>

## UE::Sequencer::FTrackAreaViewModel::GetTimeToPixel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 66 · function

```
FTimeToPixel UE::Sequencer::FTrackAreaViewModel::GetTimeToPixel(float TrackAreaWidth) const
```

AST · строки 66–69

```
68 Возвращает FTimeToPixel(TrackAreaWidth, GetViewRange(), GetTickResolution())
```

<a id="sym-1098759"></a>

## UE::Sequencer::FTrackAreaViewModel::GetTickResolution

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 71 · function

```
FFrameRate UE::Sequencer::FTrackAreaViewModel::GetTickResolution() const
```

Возвращает результат FFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FFrameRate()
```

<a id="sym-1098760"></a>

## UE::Sequencer::FTrackAreaViewModel::GetViewRange

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 76 · function

```
TRange<double> UE::Sequencer::FTrackAreaViewModel::GetViewRange() const
```

AST · строки 76–79

```
78 Возвращает TRange<double>::Empty()
```

<a id="sym-1098761"></a>

## UE::Sequencer::FTrackAreaViewModel::GetHotspot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 81 · function

```
TSharedPtr<ITrackAreaHotspot> UE::Sequencer::FTrackAreaViewModel::GetHotspot() const
```

AST · строки 81–84

```
83 Возвращает HotspotStack.Num() > 0 ? HotspotStack[0] : nullptr
```

<a id="sym-1098762"></a>

## UE::Sequencer::FTrackAreaViewModel::SetHotspot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 86 · function

```
void UE::Sequencer::FTrackAreaViewModel::SetHotspot(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

AST · строки 86–103

```
89 Если (HotspotStack.Num() == 0 || bHotspotLocked == false)
91   Вызывает HotspotStack.Empty()
93   Если (NewHotspot)
95     Вызывает HotspotStack.Push(NewHotspot)
98     Вызывает NewHotspot->UpdateOnHover(*this)
101   Вызывает OnHotspotChangedDelegate.Broadcast(NewHotspot)
```

<a id="sym-1098763"></a>

## UE::Sequencer::FTrackAreaViewModel::AddHotspot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 105 · function

```
void UE::Sequencer::FTrackAreaViewModel::AddHotspot(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

AST · строки 105–126

```
108 Если (bHotspotLocked == false)
110   Объявляет — TSharedPtr<ITrackAreaHotspot> PreviousHotspot = GetHotspot();
112   Вызывает HotspotStack.Push(NewHotspot)
113   Вызывает HotspotStack.Sort([](TSharedPtr<ITrackAreaHotspot> A, TSharedPtr<ITrackAreaHotspot> B){ return A->Priority() > B->Priority(); })
118   Вызывает NewHotspot->UpdateOnHover(*this)
120   Объявляет — TSharedPtr<ITrackAreaHotspot> CurrentHotspot = GetHotspot();
121   Если (PreviousHotspot != CurrentHotspot)
123     Вызывает OnHotspotChangedDelegate.Broadcast(CurrentHotspot)
```

<a id="sym-1098764"></a>

## UE::Sequencer::FTrackAreaViewModel::AddHotspot::__anon143910d60102

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 113 · function

```
UE::Sequencer::FTrackAreaViewModel::AddHotspot::__anon143910d60102(TSharedPtr<ITrackAreaHotspot> A, TSharedPtr<ITrackAreaHotspot> B)
```

Лямбда AST · строки 113–115

```
113 Захват лямбды — []
114 Возвращает A->Priority() > B->Priority()
```

<a id="sym-1098765"></a>

## UE::Sequencer::FTrackAreaViewModel::RemoveHotspot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 128 · function

```
void UE::Sequencer::FTrackAreaViewModel::RemoveHotspot(FViewModelTypeID Type)
```

AST · строки 128–144

```
130 Если (bHotspotLocked == false)
132   Объявляет — TSharedPtr<ITrackAreaHotspot> PreviousHotspot = GetHotspot();
134   Вызывает HotspotStack.RemoveAll([Type](TSharedPtr<ITrackAreaHotspot> In){ return In->CastRaw(Type) != nullptr; })
138   Объявляет — TSharedPtr<ITrackAreaHotspot> CurrentHotspot = GetHotspot();
139   Если (PreviousHotspot != CurrentHotspot)
141     Вызывает OnHotspotChangedDelegate.Broadcast(CurrentHotspot)
```

<a id="sym-1098766"></a>

## UE::Sequencer::FTrackAreaViewModel::RemoveHotspot::__anon143910d60202

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 134 · function

```
UE::Sequencer::FTrackAreaViewModel::RemoveHotspot::__anon143910d60202(TSharedPtr<ITrackAreaHotspot> In)
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — [Type]
135 Возвращает In->CastRaw(Type) != nullptr
```

<a id="sym-1098767"></a>

## UE::Sequencer::FTrackAreaViewModel::ClearHotspots

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 146 · function

```
void UE::Sequencer::FTrackAreaViewModel::ClearHotspots()
```

AST · строки 146–153

```
148 Если (bHotspotLocked == false)
150   Вызывает HotspotStack.Empty()
151   Вызывает OnHotspotChangedDelegate.Broadcast(nullptr)
```

<a id="sym-1098768"></a>

## UE::Sequencer::FTrackAreaViewModel::LockHotspot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 155 · function

```
void UE::Sequencer::FTrackAreaViewModel::LockHotspot(bool bIsLocked)
```

Выполняет присваивание bHotspotLocked из bIsLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в bHotspotLocked значение bIsLocked
```

<a id="sym-1098769"></a>

## UE::Sequencer::FTrackAreaViewModel::GetOnHotspotChangedDelegate

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 160 · function

```
FOnTrackAreaHotspotChanged & UE::Sequencer::FTrackAreaViewModel::GetOnHotspotChangedDelegate()
```

Границы Ctags · строки 160–163

```
162 Возвращает OnHotspotChangedDelegate
```

<a id="sym-1098770"></a>

## UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 165 · function

```
bool UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool(FName Identifier) const
```

AST · строки 165–186

```
167 Объявляет — auto IdentifierIsFound = [=](TSharedPtr<ISequencerEditTool> InEditTool){ return InEditTool->GetIdentifier() == Identifier; };
168 Если (bEditToolLocked)
170   Возвращает false
172 Иначе
172   Если (!EditTool.IsValid())
174     Возвращает EditTools.ContainsByPredicate(IdentifierIsFound)
177   Иначе
177     Если (EditTool->GetIdentifier() == Identifier)
179       Возвращает false
182     Иначе
184       Возвращает EditTool->CanDeactivate() && EditTools.ContainsByPredicate(IdentifierIsFound)
```

<a id="sym-1098771"></a>

## UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool::__anon143910d60302

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 167 · function

```
UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool::__anon143910d60302(TSharedPtr<ISequencerEditTool> InEditTool)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [=]
167 Возвращает InEditTool->GetIdentifier() == Identifier
```

<a id="sym-1098772"></a>

## UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 188 · function

```
bool UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool(FName Identifier)
```

AST · строки 188–197

```
190 Если ( CanActivateEditTool(Identifier) )
192   Записывает в EditTool значение *EditTools.FindByPredicate([=](TSharedPtr<ISequencerEditTool> InEditTool){ return InEditTool->GetIdentifier() == Identifier; })
193   Возвращает true
196 Возвращает false
```

<a id="sym-1098773"></a>

## UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool::__anon143910d60402

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 192 · function

```
UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool::__anon143910d60402(TSharedPtr<ISequencerEditTool> InEditTool)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [=]
192 Возвращает InEditTool->GetIdentifier() == Identifier
```

<a id="sym-1098774"></a>

## UE::Sequencer::FTrackAreaViewModel::LockEditTool

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 199 · function

```
void UE::Sequencer::FTrackAreaViewModel::LockEditTool()
```

Выполняет присваивание bEditToolLocked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bEditToolLocked значение true
```

<a id="sym-1098775"></a>

## UE::Sequencer::FTrackAreaViewModel::UnlockEditTool

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 204 · function

```
void UE::Sequencer::FTrackAreaViewModel::UnlockEditTool()
```

Выполняет присваивание bEditToolLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в bEditToolLocked значение false
```

<a id="sym-1098776"></a>

## UE::Sequencer::FTrackAreaViewModel::AddViewSpace

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 209 · function

```
void UE::Sequencer::FTrackAreaViewModel::AddViewSpace(const FGuid & InID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

AST · строки 209–217

```
211 Объявляет — TSharedPtr<FTrackAreaViewSpace> Existing = ViewSpaces.FindRef(InID);
212 Если (Existing != ViewSpace)
214   Вызывает ViewSpaces.Add(InID, ViewSpace)
215   Вызывает OnViewSpaceAdded.Broadcast(InID, ViewSpace)
```

<a id="sym-1098777"></a>

## UE::Sequencer::FTrackAreaViewModel::RemoveViewSpace

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 219 · function

```
void UE::Sequencer::FTrackAreaViewModel::RemoveViewSpace(const FGuid & InID)
```

AST · строки 219–227

```
221 Объявляет — TSharedPtr<FTrackAreaViewSpace> Existing = ViewSpaces.FindRef(InID);
222 Если (Existing)
224   Вызывает ViewSpaces.Remove(InID)
225   Вызывает OnViewSpaceRemoved.Broadcast(InID, Existing)
```

<a id="sym-1098778"></a>

## UE::Sequencer::FTrackAreaViewModel::FindViewSpace

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewModel.cpp, строка 229 · function

```
TSharedPtr<FTrackAreaViewSpace> UE::Sequencer::FTrackAreaViewModel::FindViewSpace(const FGuid & InID) const
```

Возвращает результат ViewSpaces.FindRef с аргументами InID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает ViewSpaces.FindRef(InID)
```

<a id="sym-1098779"></a>

## UE::Sequencer::FTrackAreaViewSpace::FTrackAreaViewSpace

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewSpace.cpp, строка 9 · function

```
UE::Sequencer::FTrackAreaViewSpace::FTrackAreaViewSpace()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1098780"></a>

## UE::Sequencer::FTrackAreaViewSpace::~FTrackAreaViewSpace

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewSpace.cpp, строка 13 · function

```
UE::Sequencer::FTrackAreaViewSpace::~FTrackAreaViewSpace()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1098781"></a>

## UE::Sequencer::FTrackAreaViewSpace::SourceToView

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewSpace.cpp, строка 17 · function

```
double UE::Sequencer::FTrackAreaViewSpace::SourceToView(double Seconds) const
```

AST · строки 17–20

```
19 Возвращает Seconds
```

<a id="sym-1098782"></a>

## UE::Sequencer::FTrackAreaViewSpace::ViewToSource

Source/Editor/SequencerCore/Private/MVVM/ViewModels/TrackAreaViewSpace.cpp, строка 22 · function

```
double UE::Sequencer::FTrackAreaViewSpace::ViewToSource(double Source) const
```

AST · строки 22–25

```
24 Возвращает Source
```

<a id="sym-1098783"></a>

## UE::Sequencer::FViewDensityInfo::FViewDensityInfo

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewDensity.cpp, строка 23 · function

```
UE::Sequencer::FViewDensityInfo::FViewDensityInfo()
```

AST · строки 23–26

```
24 Инициализирует — : UniformHeight(GetUniformHeight(EViewDensity::Compact)) , Density(EViewDensity::Compact)
26 Пустое тело функции.
```

<a id="sym-1098784"></a>

## UE::Sequencer::FViewDensityInfo::FViewDensityInfo

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewDensity.cpp, строка 28 · function

```
UE::Sequencer::FViewDensityInfo::FViewDensityInfo(EViewDensity InViewDensity)
```

AST · строки 28–31

```
29 Инициализирует — : UniformHeight(GetUniformHeight(InViewDensity)) , Density(InViewDensity)
31 Пустое тело функции.
```

<a id="sym-1098785"></a>

## UE::Sequencer::FViewDensityInfo::GetUniformHeight

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewDensity.cpp, строка 33 · function

```
TOptional<float> UE::Sequencer::FViewDensityInfo::GetUniformHeight(EViewDensity Density)
```

AST · строки 33–41

```
35 Выбор ветви — switch(Density)
37   Ветка EViewDensity::Compact
37     Возвращает GSequencerOutlinerCompactHeight
38   Ветка EViewDensity::Relaxed
38     Возвращает GSequencerOutlinerRelaxedHeight
39   Ветка default
39     Возвращает TOptional<float>()
```

<a id="sym-1098786"></a>

## UE::Sequencer::FViewModel::FViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 19 · function

```
UE::Sequencer::FViewModel::FViewModel()
```

AST · строки 19–26

```
20 Инициализирует — : FirstChildListHead(nullptr) , ActiveIterationCount(0) , bNeedsConstruction(1)
25 Записывает в ModelID значение GNextViewModelID++
```

<a id="sym-1098787"></a>

## UE::Sequencer::FViewModel::~FViewModel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 28 · function

```
UE::Sequencer::FViewModel::~FViewModel()
```

AST · строки 28–31

```
30 Вызывает ensureAlwaysMsgf(ActiveIterationCount == 0, TEXT("Attempting to make hierarchical changes to a view model while an iteration is active"))
```

<a id="sym-1098788"></a>

## UE::Sequencer::FViewModel::IsConstructed

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 33 · function

```
bool UE::Sequencer::FViewModel::IsConstructed() const
```

AST · строки 33–36

```
35 Возвращает SharedData != nullptr && bNeedsConstruction == false
```

<a id="sym-1098789"></a>

## UE::Sequencer::FViewModel::RegisterChildList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 38 · function

```
void UE::Sequencer::FViewModel::RegisterChildList(FViewModelListHead * InChildren)
```

AST · строки 38–55

```
40 Вызывает checkf(InChildren->NextListHead == nullptr, TEXT("Cannot register a child list that has attached child lists itself"))
41 Вызывает checkf(InChildren->GetHead() == nullptr, TEXT("Cannot attach a child list that has been populated with children"))
43 Если (FirstChildListHead)
45   Если (FirstChildListHead->NextListHead)
47     Записывает в InChildren->NextListHead значение FirstChildListHead->NextListHead
49   Записывает в FirstChildListHead->NextListHead значение InChildren
51 Иначе
53   Записывает в FirstChildListHead значение InChildren
```

<a id="sym-1098790"></a>

## UE::Sequencer::FViewModel::FindChildList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 57 · function

```
TOptional<FViewModelChildren> UE::Sequencer::FViewModel::FindChildList(EViewModelListType InFilter)
```

AST · строки 57–75

```
59 Объявляет — FViewModelListHead* CurrentList = FirstChildListHead;
62 Цикл с условием — while (CurrentList && !EnumHasAnyFlags(CurrentList->Type, InFilter))
64   Записывает в CurrentList значение CurrentList->NextListHead
67 Если (CurrentList)
69   Возвращает FViewModelChildren(AsShared(), CurrentList)
71 Иначе
73   Возвращает TOptional<FViewModelChildren>()
```

<a id="sym-1098791"></a>

## UE::Sequencer::FViewModel::GetChildList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 77 · function

```
FViewModelChildren UE::Sequencer::FViewModel::GetChildList(EViewModelListType InType)
```

AST · строки 77–82

```
79 Объявляет — TOptional<FViewModelChildren> Result = FindChildList(InType);
80 Вызывает check(Result.IsSet())
81 Возвращает Result.GetValue()
```

<a id="sym-1098792"></a>

## UE::Sequencer::FViewModel::GetParent

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 84 · function

```
FViewModelPtr UE::Sequencer::FViewModel::GetParent() const
```

Возвращает результат WeakParent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает WeakParent.Pin()
```

<a id="sym-1098793"></a>

## UE::Sequencer::FViewModel::GetRoot

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 89 · function

```
FViewModelPtr UE::Sequencer::FViewModel::GetRoot() const
```

AST · строки 89–97

```
91 Объявляет — TSharedPtr<FViewModel> CurrentItem(SharedThis(const_cast<FViewModel*>(this)));
92 Цикл с условием — while (CurrentItem->GetParent())
94   Записывает в CurrentItem значение CurrentItem->GetParent()
96 Возвращает CurrentItem
```

<a id="sym-1098794"></a>

## UE::Sequencer::FViewModel::SetParentOnly

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 99 · function

```
FViewModel::ESetParentResult UE::Sequencer::FViewModel::SetParentOnly(const TSharedPtr<FViewModel> & NewParent,bool bReportChanges)
```

AST · строки 99–134

```
101 Вызывает ensureAlwaysMsgf(ActiveIterationCount == 0, TEXT("Attempting to make hierarchical changes to a view model while an iteration is active"))
103 Объявляет — TSharedPtr<FViewModel> OldParent = WeakParent.Pin();
104 Если (OldParent == NewParent)
106   Возвращает ESetParentResult::AlreadySameParent
109 Если (bReportChanges && SharedData)
111   Вызывает SharedData->PreHierarchicalChange(AsShared())
114 Если (NewParent)
117   Если (bReportChanges && NewParent->SharedData && NewParent->SharedData != SharedData)
119     Вызывает NewParent->SharedData->PreHierarchicalChange(AsShared())
122   Записывает в WeakParent значение NewParent
123   Вызывает SetSharedData(NewParent->SharedData)
125   Возвращает ESetParentResult::ChangedParent
127 Иначе
129   Записывает в WeakParent значение nullptr
130   Вызывает SetSharedData(nullptr)
132   Возвращает ESetParentResult::ClearedParent
```

<a id="sym-1098795"></a>

## UE::Sequencer::FViewModel::GetChildrenForList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 136 · function

```
FViewModelChildren UE::Sequencer::FViewModel::GetChildrenForList(FViewModelListHead * ListHead)
```

AST · строки 136–139

```
138 Возвращает FViewModelChildren(AsShared(), ListHead)
```

<a id="sym-1098796"></a>

## UE::Sequencer::FViewModel::RemoveFromParent

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 141 · function

```
void UE::Sequencer::FViewModel::RemoveFromParent()
```

AST · строки 141–149

```
143 Объявляет — FViewModelHierarchyOperation Operation(SharedData);
145 Вызывает Link.Unlink()
148 Вызывает SetParentOnly(nullptr)
```

<a id="sym-1098797"></a>

## UE::Sequencer::FViewModel::DiscardAllChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 151 · function

```
void UE::Sequencer::FViewModel::DiscardAllChildren()
```

AST · строки 151–168

```
153 Объявляет — FViewModelHierarchyOperation Operation(SharedData);
156 Перебор — for (TSharedPtr<FViewModel> Child : GetChildren().ToArray())
158   Вызывает Child->SetParentOnly(nullptr)
162 Объявляет — FViewModelListHead* CurrentHead = FirstChildListHead;
163 Цикл с условием — while (CurrentHead)
165   Вызывает CurrentHead->ReliquishList()
166   Записывает в CurrentHead значение CurrentHead->NextListHead
```

<a id="sym-1098798"></a>

## UE::Sequencer::FViewModel::GetSharedData

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 170 · function

```
TSharedPtr<FSharedViewModelData> UE::Sequencer::FViewModel::GetSharedData() const
```

AST · строки 170–173

```
172 Возвращает SharedData
```

<a id="sym-1098799"></a>

## UE::Sequencer::FViewModel::SetSharedDataFromConstructor

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 175 · function

```
void UE::Sequencer::FViewModel::SetSharedDataFromConstructor(TSharedPtr<FSharedViewModelData> InSharedData)
```

Выполняет присваивание SharedData из InSharedData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в SharedData значение InSharedData
```

<a id="sym-1098800"></a>

## UE::Sequencer::FViewModel::SetSharedData

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 180 · function

```
void UE::Sequencer::FViewModel::SetSharedData(TSharedPtr<FSharedViewModelData> InSharedData)
```

AST · строки 180–232

```
182 Если (SharedData == InSharedData)
184   Завершает вызов без значения
187 Если (InSharedData)
189   Записывает в bNeedsConstruction значение true
190   Записывает в SharedData значение InSharedData
192   Перебор — for (const FViewModelPtr& Child : GetDescendants())
194     Записывает в Child->bNeedsConstruction значение true
195     Записывает в Child->SharedData значение InSharedData
198   Вызывает OnConstruct()
199   Записывает в bNeedsConstruction значение false
201   Перебор — for (const FViewModelPtr& Child : GetDescendants())
203     Если (Child->bNeedsConstruction)
208       Вызывает Child->OnConstruct()
209       Записывает в Child->bNeedsConstruction значение false
213 Иначе
215   Записывает в SharedData значение nullptr
217   Перебор — for (const FViewModelPtr& Child : GetDescendants())
219     Записывает в Child->SharedData значение nullptr
222   Вызывает OnDestruct()
224   Перебор — for (const FViewModelPtr& Child : GetDescendants())
229     Вызывает Child->OnDestruct()
```

<a id="sym-1098801"></a>

## UE::Sequencer::FViewModel::HasChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 234 · function

```
bool UE::Sequencer::FViewModel::HasChildren() const
```

AST · строки 234–246

```
236 Объявляет — const FViewModelListHead* CurrentHead = FirstChildListHead;
237 Цикл с условием — while (CurrentHead)
239   Если (CurrentHead->GetHead())
241     Возвращает true
243   Записывает в CurrentHead значение CurrentHead->NextListHead
245 Возвращает false
```

<a id="sym-1098802"></a>

## UE::Sequencer::FViewModel::GetPreviousSibling

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 248 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModel::GetPreviousSibling() const
```

AST · строки 248–259

```
253 Объявляет — TSharedPtr<FViewModelListLink> PreviousLink = Link.WeakPrev.Pin();
256 Объявляет — TSharedPtr<FViewModelListLink> PreviousPreviousLink = PreviousLink ? PreviousLink->WeakPrev.Pin() : nullptr;
258 Возвращает PreviousPreviousLink ? PreviousPreviousLink->Next : nullptr
```

<a id="sym-1098803"></a>

## UE::Sequencer::FViewModel::GetNextSibling

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 261 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModel::GetNextSibling() const
```

AST · строки 261–264

```
263 Возвращает Link.Next
```

<a id="sym-1098804"></a>

## UE::Sequencer::FViewModel::GetChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 266 · function

```
FViewModelListIterator UE::Sequencer::FViewModel::GetChildren(EViewModelListType InFilter) const
```

AST · строки 266–269

```
268 Возвращает FViewModelListIterator{ FirstChildListHead, InFilter }
```

<a id="sym-1098805"></a>

## UE::Sequencer::FViewModel::GetDescendantsOfType

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 271 · function

```
void UE::Sequencer::FViewModel::GetDescendantsOfType(FViewModelTypeID Type,TArray<TSharedPtr<FViewModel>> & OutChildren,EViewModelListType InFilter) const
```

AST · строки 271–280

```
273 Перебор — for (TSharedPtr<FViewModel> Child : GetDescendants(false, InFilter))
275   Если (Child->CastRaw(Type) != nullptr)
277     Вызывает OutChildren.Add(Child)
```

<a id="sym-1098806"></a>

## UE::Sequencer::FViewModel::GetDescendants

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 282 · function

```
FParentFirstChildIterator UE::Sequencer::FViewModel::GetDescendants(bool bIncludeThis,EViewModelListType InFilter) const
```

AST · строки 282–285

```
284 Возвращает FParentFirstChildIterator{ SharedThis(const_cast<FViewModel*>(this)), bIncludeThis, InFilter }
```

<a id="sym-1098807"></a>

## UE::Sequencer::FViewModel::GetAncestors

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 287 · function

```
FParentModelIterator UE::Sequencer::FViewModel::GetAncestors(bool bIncludeThis) const
```

AST · строки 287–290

```
289 Возвращает FParentModelIterator(SharedThis(const_cast<FViewModel*>(this)), bIncludeThis)
```

<a id="sym-1098808"></a>

## UE::Sequencer::FViewModel::FindAncestorOfType

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 292 · function

```
FViewModelPtr UE::Sequencer::FViewModel::FindAncestorOfType(FViewModelTypeID Type,bool bIncludeThis) const
```

AST · строки 292–304

```
294 Объявляет — TSharedPtr<FViewModel> Parent = bIncludeThis ? SharedThis(const_cast<FViewModel*>(this)) : GetParent();
295 Цикл с условием — while (Parent)
297   Если (Parent->CastRaw(Type) != nullptr)
299     Возвращает Parent
301   Записывает в Parent значение Parent->GetParent()
303 Возвращает nullptr
```

<a id="sym-1098809"></a>

## UE::Sequencer::FViewModel::FindAncestorOfTypes

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModel.cpp, строка 306 · function

```
FViewModelPtr UE::Sequencer::FViewModel::FindAncestorOfTypes(TArrayView<const FViewModelTypeID> Types,bool bIncludeThis) const
```

AST · строки 306–327

```
308 Объявляет — TSharedPtr<FViewModel> Parent = bIncludeThis ? SharedThis(const_cast<FViewModel*>(this)) : GetParent();
309 Цикл с условием — while (Parent)
311   Объявляет — bool bSupportsAllTypes = true;
312   Перебор — for (const FViewModelTypeID Type : Types)
314     Если (Parent->CastRaw(Type) == nullptr)
316       Записывает в bSupportsAllTypes значение false
317       Выходит из ближайшего цикла или switch — break;
320   Если (bSupportsAllTypes)
322     Возвращает Parent
324   Записывает в Parent значение Parent->GetParent()
326 Возвращает nullptr
```

<a id="sym-1098810"></a>

## UE::Sequencer::RegisterCustomModelListType

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 14 · function

```
EViewModelListType UE::Sequencer::RegisterCustomModelListType()
```

AST · строки 14–23

```
16 Объявляет — static EViewModelListType NextCustom = EViewModelListType::Custom;
17 Объявляет — EViewModelListType Result = NextCustom;
19 Записывает в NextCustom значение (EViewModelListType)((uint32)NextCustom << 1)
20 Вызывает check(NextCustom != EViewModelListType::Recycled)
22 Возвращает Result
```

<a id="sym-1098811"></a>

## UE::Sequencer::FViewModelListLink::~FViewModelListLink

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 25 · function

```
UE::Sequencer::FViewModelListLink::~FViewModelListLink()
```

Передаёт управление Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Unlink()
```

<a id="sym-1098812"></a>

## UE::Sequencer::FViewModelListLink::Unlink

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 30 · function

```
void UE::Sequencer::FViewModelListLink::Unlink()
```

AST · строки 30–49

```
32 Объявляет — TSharedPtr<FViewModelListLink> PreviousLink = WeakPrev.Pin();
33 Если (PreviousLink)
36   Записывает в PreviousLink->Next значение Next
37   Если (Next)
39     Записывает в Next->Link.WeakPrev значение WeakPrev
40     Записывает в Next значение nullptr
42   Записывает в WeakPrev значение nullptr
44 Иначе
44   Если (Next)
46     Записывает в Next->Link.WeakPrev значение nullptr
47     Записывает в Next значение nullptr
```

<a id="sym-1098813"></a>

## UE::Sequencer::FViewModelListLink::FindLastLink

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 51 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModelListLink::FindLastLink() const
```

AST · строки 51–59

```
53 Объявляет — TSharedPtr<FViewModel> Last = Next;
54 Цикл с условием — while (Last && Last->Link.Next)
56   Записывает в Last значение Last->Link.Next
58 Возвращает Last
```

<a id="sym-1098814"></a>

## UE::Sequencer::FViewModelListLink::LinkModelTo

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 61 · function

```
void UE::Sequencer::FViewModelListLink::LinkModelTo(TSharedPtr<FViewModel> Model,TSharedPtr<FViewModelListLink> ToLink)
```

AST · строки 61–79

```
63 Вызывает ensureAlwaysMsgf(Model->ActiveIterationCount == 0, TEXT("Attempting to make hierarchical changes to a view model while an iteration is active"))
66 Вызывает Model->Link.Unlink()
69 Записывает в Model->Link.Next значение ToLink->Next
70 Если (ToLink->Next)
72   Записывает в ToLink->Next->Link.WeakPrev значение TSharedPtr<FViewModelListLink>(Model, &Model->Link)
75 Записывает в ToLink->Next значение Model
76 Записывает в Model->Link.WeakPrev значение ToLink
78 Вызывает DetectLinkListCycle(Model)
```

<a id="sym-1098815"></a>

## UE::Sequencer::FViewModelListLink::DetectLinkListCycle

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 81 · function

```
void UE::Sequencer::FViewModelListLink::DetectLinkListCycle()
```

Передаёт управление DetectLinkListCycle с аргументами Next. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает DetectLinkListCycle(Next)
```

<a id="sym-1098816"></a>

## UE::Sequencer::FViewModelListLink::DetectLinkListCycle

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 86 · function

```
void UE::Sequencer::FViewModelListLink::DetectLinkListCycle(TSharedPtr<FViewModel> StartAt)
```

AST с фрагментами · строки 86–136

```
88 Ветка препроцессора — #if UE_SEQUENCER_DETECT_LINK_LIST_CYCLES
90   Если (StartAt)
95     Объявляет — TSharedPtr<FViewModel> Tortoise = StartAt->Link.Next;
96     Объявляет — TSharedPtr<FViewModel> Hare = Tortoise ? Tortoise->Link.Next : nullptr;
97     Цикл с условием — while (Hare && Tortoise != Hare)
99       Записывает в Tortoise значение Tortoise->Link.Next
100       Записывает в Hare значение Hare->Link.Next
101       Если (Hare)
103         Записывает в Hare значение Hare->Link.Next
107     Если (!Hare)
109       Завершает вызов без значения
113     Объявляет — int32 CycleStartIndex = 0;
114     Записывает в Tortoise значение StartAt
115     Цикл с условием — while (Tortoise != Hare)
117       Записывает в Tortoise значение Tortoise->Link.Next
118       Записывает в Hare значение Hare->Link.Next
119       Операция — ++CycleStartIndex
121     Объявляет — TSharedPtr<FViewModel> CycleStart = Tortoise;
124     Объявляет — int32 CycleLength = 1;
125     Записывает в Hare значение Tortoise->Link.Next
126     Цикл с условием — while (Tortoise != Hare)
128       Записывает в Hare значение Hare->Link.Next
129       Операция — ++CycleLength
132     Вызывает ensureAlwaysMsgf(false, TEXT("Cycle detected! Starts at %" UPTRINT_x_FMT " (index %d) and is %d items long"), CycleStart.Get(), CycleStartIndex, CycleLength)
```

<a id="sym-1098817"></a>

## UE::Sequencer::FViewModelListHead::GetHead

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 138 · function

```
FViewModelPtr UE::Sequencer::FViewModelListHead::GetHead() const
```

AST · строки 138–141

```
140 Возвращает HeadLink.Next
```

<a id="sym-1098818"></a>

## UE::Sequencer::FViewModelListHead::GetTail

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 144 · function

```
FViewModelPtr UE::Sequencer::FViewModelListHead::GetTail() const
```

Возвращает результат HeadLink.FindLastLink без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает HeadLink.FindLastLink()
```

<a id="sym-1098819"></a>

## UE::Sequencer::FViewModelListHead::Iterate

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 149 · function

```
FViewModelSubListIterator UE::Sequencer::FViewModelListHead::Iterate() const
```

Возвращает результат FViewModelSubListIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FViewModelSubListIterator(this)
```

<a id="sym-1098820"></a>

## UE::Sequencer::FViewModelListHead::ReliquishList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 154 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModelListHead::ReliquishList()
```

AST · строки 154–165

```
157 Объявляет — TSharedPtr<FViewModel> Head = GetHead();
158 Если (Head)
160   Записывает в Head->Link.WeakPrev значение nullptr
162 Записывает в HeadLink.Next значение nullptr
164 Возвращает Head
```

<a id="sym-1098821"></a>

## UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 167 · function

```
UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead(const TSharedPtr<FViewModel> & InModel,EViewModelListType InType)
```

AST · строки 167–173

```
168 Инициализирует — : Model(InModel) , ListHead(InType)
171 Вызывает check(InModel)
172 Вызывает InModel->RegisterChildList(&ListHead)
```

<a id="sym-1098822"></a>

## UE::Sequencer::FScopedViewModelListHead::~FScopedViewModelListHead

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 175 · function

```
UE::Sequencer::FScopedViewModelListHead::~FScopedViewModelListHead()
```

AST · строки 175–192

```
178 Вызывает GetChildren().Empty()
180 Объявляет — FViewModelListHead* ThisList = &ListHead;
181 Объявляет — FViewModelListHead** Ptr = &Model->FirstChildListHead;
182 Цикл с условием — while (*Ptr)
184   Если (*Ptr == ThisList)
186     Записывает в *Ptr значение ThisList->NextListHead
187     Записывает в ThisList->NextListHead значение nullptr
188     Выходит из ближайшего цикла или switch — break;
190   Записывает в Ptr значение &(*Ptr)->NextListHead
```

<a id="sym-1098823"></a>

## UE::Sequencer::FScopedViewModelListHead::GetChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 194 · function

```
FViewModelChildren UE::Sequencer::FScopedViewModelListHead::GetChildren()
```

Возвращает результат FViewModelChildren с аргументами Model, &ListHead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FViewModelChildren(Model, &ListHead)
```

<a id="sym-1098824"></a>

## UE::Sequencer::FViewModelChildren::FViewModelChildren

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 199 · function

```
UE::Sequencer::FViewModelChildren::FViewModelChildren(const TSharedPtr<FViewModel> & InOwner,FViewModelListHead * InListHead)
```

AST · строки 199–202

```
200 Инициализирует — : Owner(InOwner) , ListHead(InListHead)
202 Пустое тело функции.
```

<a id="sym-1098825"></a>

## UE::Sequencer::FViewModelChildren::GetType

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 204 · function

```
EViewModelListType UE::Sequencer::FViewModelChildren::GetType() const
```

AST · строки 204–207

```
206 Возвращает ListHead->Type
```

<a id="sym-1098826"></a>

## UE::Sequencer::FViewModelChildren::GetParent

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 209 · function

```
FViewModelPtr UE::Sequencer::FViewModelChildren::GetParent() const
```

AST · строки 209–212

```
211 Возвращает Owner
```

<a id="sym-1098827"></a>

## UE::Sequencer::FViewModelChildren::GetHead

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 214 · function

```
FViewModelPtr UE::Sequencer::FViewModelChildren::GetHead() const
```

Возвращает результат ListHead->GetHead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает ListHead->GetHead()
```

<a id="sym-1098828"></a>

## UE::Sequencer::FViewModelChildren::GetTail

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 219 · function

```
FViewModelPtr UE::Sequencer::FViewModelChildren::GetTail() const
```

Возвращает результат ListHead->GetTail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает ListHead->GetTail()
```

<a id="sym-1098829"></a>

## UE::Sequencer::FViewModelChildren::IterateSubList

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 224 · function

```
FViewModelSubListIterator UE::Sequencer::FViewModelChildren::IterateSubList() const
```

Возвращает результат FViewModelSubListIterator с аргументами ListHead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает FViewModelSubListIterator(ListHead)
```

<a id="sym-1098830"></a>

## UE::Sequencer::FViewModelChildren::AddChild

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 229 · function

```
void UE::Sequencer::FViewModelChildren::AddChild(const TSharedPtr<FViewModel> & Child)
```

AST · строки 229–251

```
231 Если (!ensureMsgf(Child != Owner, TEXT("Cannot attach a model to itself")))
233   Завершает вызов без значения
235 Если (!ensureMsgf(Child, TEXT("Unable to add a null child")))
237   Завершает вызов без значения
240 Если (Child->SetParentOnly(Owner) == FViewModel::ESetParentResult::AlreadySameParent)
244   Если (Child->SharedData)
246     Вызывает Child->SharedData->PreHierarchicalChange(Child)
250 Вызывает FViewModelListLink::LinkModelTo(Child, TSharedPtr<FViewModelListLink>(Owner, &ListHead->HeadLink))
```

<a id="sym-1098831"></a>

## UE::Sequencer::FViewModelChildren::InsertChild

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 253 · function

```
void UE::Sequencer::FViewModelChildren::InsertChild(const TSharedPtr<FViewModel> & Child,const TSharedPtr<FViewModel> & PreviousSibling)
```

AST · строки 253–283

```
255 Если (!ensureMsgf(Child, TEXT("Unable to add a null child")))
257   Завершает вызов без значения
260 Если (!ensureMsgf(PreviousSibling == nullptr || PreviousSibling->GetParent() == Owner, TEXT("Specified PreviousSibling does not belong to this child list")))
262   Завершает вызов без значения
266 Объявляет — TSharedPtr<FViewModelListLink> TargetLink = PreviousSibling ? TSharedPtr<FViewModelListLink>(PreviousSibling, &PreviousSibling->Link) : TSharedPtr<FViewModelListLink>(Owner, &ListHead->HeadLink);
270 Если (TargetLink->Next != Child)
273   Если (Child->SetParentOnly(Owner) == FViewModel::ESetParentResult::AlreadySameParent && Child->SharedData)
277     Вызывает Child->SharedData->PreHierarchicalChange(Child)
281   Вызывает FViewModelListLink::LinkModelTo(Child, TargetLink)
```

<a id="sym-1098832"></a>

## UE::Sequencer::FViewModelChildren::MoveChildrenTo

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 285 · function

```
void UE::Sequencer::FViewModelChildren::MoveChildrenTo(const FViewModelChildren & OutDestination)
```

AST · строки 285–351

```
287 Если (IsEmpty())
289   Завершает вызов без значения
293 Если (!ensure(ListHead != OutDestination.ListHead))
295   Завершает вызов без значения
300 Объявляет — TSharedPtr<FViewModel> ListTail;
301 Если (OutDestination.Owner == Owner)
304   Записывает в ListTail значение GetTail()
306 Иначе
310   Объявляет — bool bReportChanges = true;
312   Перебор — for (const FViewModelPtr& Child : IterateSubList().ToArray())
314     Вызывает Child->SetParentOnly(OutDestination.Owner, bReportChanges)
315     Записывает в ListTail значение Child
317     Записывает в bReportChanges значение false
321 Вызывает check(ListTail && ListTail->Link.Next == nullptr)
324 Объявляет — TSharedPtr<FViewModel> OldHead = OutDestination.GetHead();
325 Если (OldHead)
327   Если (OldHead->SharedData)
330     Вызывает OldHead->SharedData->PreHierarchicalChange(OldHead)
333   Записывает в ListTail->Link.Next значение OldHead
334   Записывает в OldHead->Link.WeakPrev значение TSharedPtr<FViewModelListLink>(ListTail, &ListTail->Link)
337 Объявляет — TSharedPtr<FViewModel> NewHead = GetHead();
339 Если (NewHead->SharedData)
342   Вызывает NewHead->SharedData->PreHierarchicalChange(NewHead)
346 Записывает в OutDestination.ListHead->HeadLink.Next значение NewHead
347 Записывает в NewHead->Link.WeakPrev значение TSharedPtr<FViewModelListLink>(Owner, &OutDestination.ListHead->HeadLink)
350 Записывает в ListHead->HeadLink.Next значение nullptr
```

<a id="sym-1098833"></a>

## UE::Sequencer::FViewModelChildren::Empty

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 353 · function

```
void UE::Sequencer::FViewModelChildren::Empty()
```

AST · строки 353–366

```
355 Если (ListHead->HeadLink.Next)
357   Объявляет — FViewModelHierarchyOperation Operation(Owner->GetSharedData());
359   Перебор — for (const FViewModelPtr& Child : IterateSubList().ToArray())
361     Вызывает Child->SetParentOnly(nullptr)
364   Вызывает ListHead->ReliquishList()
```

<a id="sym-1098834"></a>

## UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 368 · function

```
UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation(const TSharedPtr<FSharedViewModelData> & InSharedData)
```

AST · строки 368–372

```
369 Инициализирует — : SharedData(InSharedData)
371 Вызывает Construct()
```

<a id="sym-1098835"></a>

## UE::Sequencer::FViewModelHierarchyOperation::Construct

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 374 · function

```
void UE::Sequencer::FViewModelHierarchyOperation::Construct()
```

AST · строки 374–389

```
376 Если (SharedData)
378   Записывает в OldOperation значение SharedData->CurrentHierarchicalOperation
379   Если (OldOperation)
381     Записывает в AccumulationBuffer значение OldOperation->AccumulationBuffer
383   Иначе
385     Записывает в AccumulationBuffer значение MakeShared<FOperationAccumulationBuffer>()
387   Записывает в SharedData->CurrentHierarchicalOperation значение this
```

<a id="sym-1098836"></a>

## UE::Sequencer::FViewModelHierarchyOperation::~FViewModelHierarchyOperation

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 391 · function

```
UE::Sequencer::FViewModelHierarchyOperation::~FViewModelHierarchyOperation()
```

AST · строки 391–468

```
393 Если (SharedData)
398   Записывает в SharedData->CurrentHierarchicalOperation значение OldOperation
400   Если (OldOperation == nullptr)
403     Объявляет — TSet<FViewModel*> AlreadyVisitedModels;
405     Операция — struct FSortData { TSharedPtr<FViewModel> Model; int32 Depth = 0; }
410     Объявляет — TArray<FSortData> SortedModels;
411     Вызывает SortedModels.Reserve(AccumulationBuffer->ChangedModels.Num())
413     Перебор — for (const TPair<TWeakPtr<FViewModel>, FCachedHierarchicalPosition>& Pair : AccumulationBuffer->ChangedModels)
415       Объявляет — TSharedPtr<FViewModel> Model = Pair.Key.Pin();
416       Объявляет — TSharedPtr<FViewModel> CurrentParent = Model ? Model->GetParent() : nullptr;
417       Объявляет — TSharedPtr<FViewModel> PreviousParent = Pair.Value.PreviousParent.Pin();
418       Объявляет — TSharedPtr<FViewModel> PreviousSibling = Pair.Value.PreviousSibling.Pin();
422       Объявляет — bool bTriggerEvent = Model == nullptr;
426       Записывает в bTriggerEvent значение bTriggerEvent || (CurrentParent != PreviousParent || Model->GetPreviousSibling() != PreviousSibling)
428       Если (bTriggerEvent)
431         Если (CurrentParent)
433           Вызывает SortedModels.Add({ CurrentParent, CurrentParent->GetHierarchicalDepth() })
435         Если (PreviousParent && CurrentParent != PreviousParent)
437           Вызывает SortedModels.Add({ PreviousParent, PreviousParent->GetHierarchicalDepth() })
442     Если (SortedModels.Num() != 0)
444       Вызывает Algo::SortBy(SortedModels, &FSortData::Depth, TGreater<int32>())
446       Перебор — for (const FSortData& SortElement : SortedModels)
449         Объявляет — constexpr bool bIncludeThis = true;
450         Перебор — for (const FViewModelPtr& Parent : SortElement.Model->GetAncestors(bIncludeThis))
452           Если (AlreadyVisitedModels.Contains(Parent.Get()))
454             Выходит из ближайшего цикла или switch — break;
457           Вызывает SharedData->BroadcastHierarchicalChange(Parent)
458           Вызывает AlreadyVisitedModels.Add(Parent.Get())
463     Записывает в AccumulationBuffer значение nullptr
466   Вызывает SharedData->PurgeStaleHandlers()
```

<a id="sym-1098837"></a>

## UE::Sequencer::FViewModelHierarchyOperation::PreHierarchicalChange

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelHierarchy.cpp, строка 470 · function

```
void UE::Sequencer::FViewModelHierarchyOperation::PreHierarchicalChange(const TSharedPtr<FViewModel> & InChangedModel)
```

AST · строки 470–487

```
472 Если (AccumulationBuffer)
474   Объявляет — TSharedPtr<FViewModel> Parent = InChangedModel->GetParent();
476   Если (!AccumulationBuffer->ChangedModels.Contains(InChangedModel))
478     Вызывает AccumulationBuffer->ChangedModels.Add(InChangedModel, { Parent, InChangedModel->GetPreviousSibling() })
481   Объявляет — TSharedPtr<FViewModel> NextSibling = InChangedModel->GetNextSibling();
482   Если (NextSibling && !AccumulationBuffer->ChangedModels.Contains(NextSibling))
484     Вызывает AccumulationBuffer->ChangedModels.Add(NextSibling, { Parent, InChangedModel })
```

<a id="sym-1098838"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 10 · function

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(FViewModelPtr && InViewModel)
```

AST · строки 10–17

```
11 Инициализирует — : ViewModel(MoveTemp(InViewModel))
13 Если (ViewModel)
15   Операция — ++ViewModel->ActiveIterationCount
```

<a id="sym-1098839"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 19 · function

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(const FViewModelIterationState & RHS)
```

AST · строки 19–26

```
20 Инициализирует — : ViewModel(RHS.ViewModel)
22 Если (ViewModel)
24   Операция — ++ViewModel->ActiveIterationCount
```

<a id="sym-1098840"></a>

## UE::Sequencer::FViewModelIterationState::operator =

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 27 · function

```
FViewModelIterationState & UE::Sequencer::FViewModelIterationState::operator =(const FViewModelIterationState & RHS)
```

Границы Ctags · строки 27–50

```
29 Если (ViewModel == RHS.ViewModel)
31   Возвращает *this
35 Если (ViewModel)
37   Операция — --ViewModel->ActiveIterationCount
41 Записывает в ViewModel значение RHS.ViewModel
44 Если (ViewModel)
46   Операция — ++ViewModel->ActiveIterationCount
49 Возвращает *this
```

<a id="sym-1098841"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 52 · function

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(FViewModelIterationState && RHS)
```

AST · строки 52–57

```
53 Инициализирует — : ViewModel(MoveTemp(RHS.ViewModel))
56 Записывает в RHS.ViewModel значение nullptr
```

<a id="sym-1098842"></a>

## UE::Sequencer::FViewModelIterationState::operator =

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 58 · function

```
FViewModelIterationState & UE::Sequencer::FViewModelIterationState::operator =(FViewModelIterationState && RHS)
```

Границы Ctags · строки 58–72

```
61 Если (ViewModel)
63   Операция — --ViewModel->ActiveIterationCount
66 Записывает в ViewModel значение MoveTemp(RHS.ViewModel)
69 Записывает в RHS.ViewModel значение nullptr
71 Возвращает *this
```

<a id="sym-1098843"></a>

## UE::Sequencer::FViewModelIterationState::~FViewModelIterationState

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 74 · function

```
UE::Sequencer::FViewModelIterationState::~FViewModelIterationState()
```

AST · строки 74–80

```
76 Если (ViewModel)
78   Операция — --ViewModel->ActiveIterationCount
```

<a id="sym-1098844"></a>

## UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 83 · function

```
UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator(const TSharedPtr<FViewModel> & StartAt,bool bIncludeThis,EViewModelListType InFilter)
```

AST · строки 83–93

```
84 Инициализирует — : CurrentItem(StartAt) , Filter(InFilter) , DepthLimit(-1) , bIgnoreCurrentChildren(false)
89 Если (StartAt && !bIncludeThis)
91   Операция — ++*this
```

<a id="sym-1098845"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNext

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 95 · function

```
void UE::Sequencer::FParentFirstChildIterator::IterateToNext()
```

AST · строки 95–108

```
98 Объявляет — const bool bCanRecurse = (DepthLimit == -1 || IterStack.Num() < DepthLimit);
99 Если (bCanRecurse)
101   Если (IterateToNextChild())
103     Завершает вызов без значения
107 Вызывает IterateToNextSibling()
```

<a id="sym-1098846"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNextChild

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 110 · function

```
bool UE::Sequencer::FParentFirstChildIterator::IterateToNextChild()
```

AST · строки 110–120

```
112 Объявляет — FViewModelListIterator NewIter(CurrentItem->FirstChildListHead, Filter);
113 Если (NewIter)
115   Записывает в CurrentItem значение NewIter.GetCurrentItem()
116   Вызывает IterStack.Add(NewIter)
117   Возвращает true
119 Возвращает false
```

<a id="sym-1098847"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNextSibling

Source/Editor/SequencerCore/Private/MVVM/ViewModels/ViewModelIterators.cpp, строка 122 · function

```
void UE::Sequencer::FParentFirstChildIterator::IterateToNextSibling()
```

AST · строки 122–143

```
126 Цикл — for (; IterStack.Num() != 0; )
128   Объявляет — FViewModelListIterator& Top = IterStack.Top();
129   Операция — ++Top
130   Если (Top)
132     Записывает в CurrentItem значение Top.GetCurrentItem()
133     Выходит из ближайшего цикла или switch — break;
135   Вызывает IterStack.Pop()
138 Если (IterStack.Num() == 0)
141   Записывает в CurrentItem значение nullptr
```

<a id="sym-1098848"></a>

## UE::Sequencer::FVirtualTrackArea::FVirtualTrackArea

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 17 · function

```
UE::Sequencer::FVirtualTrackArea::FVirtualTrackArea(const FTrackAreaViewModel & InTrackArea,SOutlinerView & InTreeView,const FGeometry & InTrackAreaGeometry)
```

AST · строки 17–22

```
18 Инициализирует — : FTimeToPixel(InTrackAreaGeometry, InTrackArea.GetViewRange(), InTrackArea.GetTickResolution()) , TreeView(InTreeView) , TrackAreaGeometry(InTrackAreaGeometry)
21 Пустое тело функции.
```

<a id="sym-1098849"></a>

## UE::Sequencer::FVirtualTrackArea::PixelToVerticalOffset

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 24 · function

```
float UE::Sequencer::FVirtualTrackArea::PixelToVerticalOffset(float InPixel) const
```

Возвращает результат TreeView.PhysicalToVirtual с аргументами InPixel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TreeView.PhysicalToVirtual(InPixel)
```

<a id="sym-1098850"></a>

## UE::Sequencer::FVirtualTrackArea::VerticalOffsetToPixel

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 29 · function

```
float UE::Sequencer::FVirtualTrackArea::VerticalOffsetToPixel(float InOffset) const
```

Возвращает результат TreeView.VirtualToPhysical с аргументами InOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TreeView.VirtualToPhysical(InOffset)
```

<a id="sym-1098851"></a>

## UE::Sequencer::FVirtualTrackArea::PhysicalToVirtual

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 34 · function

```
FVector2D UE::Sequencer::FVirtualTrackArea::PhysicalToVirtual(FVector2D InPosition) const
```

AST · строки 34–40

```
36 Записывает в InPosition.Y значение PixelToVerticalOffset(InPosition.Y)
37 Записывает в InPosition.X значение PixelToSeconds(InPosition.X)
39 Возвращает InPosition
```

<a id="sym-1098852"></a>

## UE::Sequencer::FVirtualTrackArea::VirtualToPhysical

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 42 · function

```
FVector2D UE::Sequencer::FVirtualTrackArea::VirtualToPhysical(FVector2D InPosition) const
```

AST · строки 42–48

```
44 Записывает в InPosition.Y значение VerticalOffsetToPixel(InPosition.Y)
45 Записывает в InPosition.X значение SecondsToPixel(InPosition.X)
47 Возвращает InPosition
```

<a id="sym-1098853"></a>

## UE::Sequencer::FVirtualTrackArea::GetPhysicalSize

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 50 · function

```
FVector2D UE::Sequencer::FVirtualTrackArea::GetPhysicalSize() const
```

AST · строки 50–53

```
52 Возвращает TrackAreaGeometry.Size
```

<a id="sym-1098854"></a>

## UE::Sequencer::FVirtualTrackArea::HitTestNode

Source/Editor/SequencerCore/Private/MVVM/ViewModels/VirtualTrackArea.cpp, строка 55 · function

```
TSharedPtr<UE::Sequencer::FViewModel> UE::Sequencer::FVirtualTrackArea::HitTestNode(float InPhysicalPosition) const
```

Возвращает результат TreeView.HitTestNode с аргументами InPhysicalPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TreeView.HitTestNode(InPhysicalPosition)
```

<a id="sym-1098855"></a>

## UE::Sequencer::FKeyRenderer::Initialize

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 24 · function

```
void UE::Sequencer::FKeyRenderer::Initialize(const FViewModelPtr & InViewModel)
```

AST · строки 24–30

```
26 Записывает в WeakViewModels значение { InViewModel }
28 Записывает в bEvaluatePartialKeysByGroup значение false
29 Вызывает PartialKeyGroupIDsByModelID.Reset()
```

<a id="sym-1098856"></a>

## UE::Sequencer::FKeyRenderer::Initialize

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 32 · function

```
void UE::Sequencer::FKeyRenderer::Initialize(const TSet<FWeakViewModelPtr> & InViewModels)
```

AST · строки 32–38

```
34 Записывает в WeakViewModels значение InViewModels
36 Записывает в bEvaluatePartialKeysByGroup значение false
37 Вызывает PartialKeyGroupIDsByModelID.Reset()
```

<a id="sym-1098857"></a>

## UE::Sequencer::FKeyRenderer::InitializeGrouped

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 40 · function

```
void UE::Sequencer::FKeyRenderer::InitializeGrouped(const TSet<FWeakViewModelPtr> & InViewModels,TMap<uint32,uint32> InGroupIDsByModelID)
```

AST · строки 40–46

```
42 Записывает в WeakViewModels значение InViewModels
44 Записывает в bEvaluatePartialKeysByGroup значение true
45 Записывает в PartialKeyGroupIDsByModelID значение MoveTemp(InGroupIDsByModelID)
```

<a id="sym-1098858"></a>

## UE::Sequencer::FKeyRenderer::HasCurve

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 48 · function

```
bool UE::Sequencer::FKeyRenderer::HasCurve() const
```

AST · строки 48–51

```
50 Возвращает PrecomputedCurve.Num() >= 2
```

<a id="sym-1098859"></a>

## UE::Sequencer::FKeyRenderer::HitTestKeys

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 53 · function

```
void UE::Sequencer::FKeyRenderer::HitTestKeys(const FFrameTime & Time,TArray<FKeysForModel> & OutAllKeys,const bool bInLeftAlignCollision) const
```

AST · строки 53–197

```
55 Объявляет — const int32 PrecomputedKeysCount = PrecomputedKeys.Num();
56 Если (PrecomputedKeysCount == 0)
58   Завершает вызов без значения
61 Объявляет — const FFrameTime HalfKeyWidth = KeyWidthInFrames * .5f;
63 Объявляет — int32 HitIndex = INDEX_NONE;
65 Если (bInLeftAlignCollision)
71   Объявляет — const FFrameTime KeyWidth = KeyWidthInFrames;
73   Объявляет — const int32 LowerIndex = Algo::LowerBoundBy(PrecomputedKeys, Time - KeyWidth, &FKey::FinalKeyPosition);
74   Объявляет — const int32 UpperIndex = Algo::UpperBoundBy(PrecomputedKeys, Time, &FKey::FinalKeyPosition);
76   Если (LowerIndex >= PrecomputedKeys.Num())
78     Завершает вызов без значения
81   Объявляет — FFrameTime BestDistance = TNumericLimits<FFrameNumber>::Max();
82   Цикл — for (int32 Index = LowerIndex; Index < UpperIndex && Index < PrecomputedKeys.Num(); ++Index)
84     Объявляет — const FKey& Key = PrecomputedKeys[Index];
86     Объявляет — const FFrameTime Start = Key.FinalKeyPosition;
87     Объявляет — const FFrameTime End = Start + KeyWidth;
89     Объявляет — FFrameTime Distance = FFrameTime(0);
91     Если (Time < Start)
93       Записывает в Distance значение Start - Time
95     Иначе
95       Если (Time > End)
97         Записывает в Distance значение Time - End
100     Если (Distance <= BestDistance)
102       Записывает в BestDistance значение Distance
103       Записывает в HitIndex значение Index
105       Если (Distance == FFrameTime(0))
108         Выходит из ближайшего цикла или switch — break;
111     Иначе
111       Если (Start > Time)
114         Выходит из ближайшего цикла или switch — break;
118   Если (HitIndex == INDEX_NONE)
120     Завершает вызов без значения
123   Объявляет — const FFrameTime HitStart = PrecomputedKeys[HitIndex].FinalKeyPosition;
124   Объявляет — const FFrameTime HitEnd = HitStart + KeyWidth;
125   Если (Time < HitStart || Time > HitEnd)
127     Завершает вызов без значения
130 Иначе
134   Объявляет — const int32 LowerIndex = Algo::LowerBoundBy(PrecomputedKeys, Time - HalfKeyWidth, &FKey::FinalKeyPosition);
135   Объявляет — const int32 UpperIndex = Algo::UpperBoundBy(PrecomputedKeys, Time + HalfKeyWidth, &FKey::FinalKeyPosition);
137   Если (LowerIndex >= PrecomputedKeysCount)
140     Завершает вызов без значения
146   Записывает в HitIndex значение LowerIndex
147   Цикл — for (int32 Index = LowerIndex + 1; Index < UpperIndex && Index < PrecomputedKeysCount; ++Index)
149     Объявляет — const FKey& PrevKey = PrecomputedKeys[Index - 1];
150     Объявляет — const FKey& ThisKey = PrecomputedKeys[Index];
153     Объявляет — FFrameTime PrevKeyDistance = FMath::Abs((PrevKey.KeyTickStart + PrevKey.KeyTickEnd) * .5f - Time);
154     Объявляет — FFrameTime ThisKeyDistance = FMath::Abs((ThisKey.KeyTickStart + ThisKey.KeyTickEnd) * .5f - Time);
156     Если (ThisKeyDistance <= PrevKeyDistance)
158       Записывает в HitIndex значение Index
160     Иначе
162       Выходит из ближайшего цикла или switch — break;
166   Если (!(HitIndex < PrecomputedKeys.Num() && FMath::Abs(PrecomputedKeys[HitIndex].FinalKeyPosition - Time) <= HalfKeyWidth))
169     Завершает вызов без значения
173 Объявляет — const FFrameTime Start = PrecomputedKeys[HitIndex].KeyTickStart;
174 Объявляет — const FFrameTime End = PrecomputedKeys[HitIndex].KeyTickEnd;
177 Перебор — for (const FCachedKeyDrawInformation& Entry : KeyDrawInfo)
179   Объявляет — const int32 FrameStart = Algo::LowerBound(Entry.FramesInRange, Start);
180   Объявляет — const int32 FrameEnd = Algo::UpperBound(Entry.FramesInRange, End);
181   Объявляет — const int32 NumKeys = FrameEnd - FrameStart;
183   Если (NumKeys > 0 && FrameStart < Entry.HandlesInRange.Num())
185     Объявляет — FKeysForModel Keys;
186     Записывает в Keys.Model значение Entry.WeakKeyExtension.Pin()
187     Вызывает Keys.Keys.SetNumUninitialized(NumKeys)
189     Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
191       Записывает в Keys.Keys[Index] значение Entry.HandlesInRange[FrameStart + Index]
194     Вызывает OutAllKeys.Emplace(MoveTemp(Keys))
```

<a id="sym-1098860"></a>

## UE::Sequencer::FKeyRenderer::HitTestKeyBar

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 199 · function

```
bool UE::Sequencer::FKeyRenderer::HitTestKeyBar(const FFrameTime & Time,FKeyBar & OutKeyBar) const
```

AST · строки 199–269

```
201 Объявляет — const FFrameTime HalfKeyWidth = KeyWidthInFrames * .5f;
205 Объявляет — const int32 HitIndex = Algo::LowerBoundBy(PrecomputedKeyBars, Time, &FCachedKeyBar::EndTime);
206 Если (HitIndex >= PrecomputedKeyBars.Num() || PrecomputedKeyBars[HitIndex].StartTime > Time)
209   Возвращает false
212 Записывает в OutKeyBar.Range значение TRange<FFrameTime>::Inclusive(PrecomputedKeyBars[HitIndex].StartTime+HalfKeyWidth, PrecomputedKeyBars[HitIndex].EndTime-HalfKeyWidth)
216 Объявляет — FFrameTime LeadingStart = PrecomputedKeyBars[HitIndex].StartTime - HalfKeyWidth;
217 Объявляет — FFrameTime LeadingEnd = PrecomputedKeyBars[HitIndex].StartTime + HalfKeyWidth;
219 Перебор — for (const FCachedKeyDrawInformation& Entry : KeyDrawInfo)
221   Объявляет — const int32 FrameStart = Algo::LowerBound(Entry.CachedKeys->KeyTimes, LeadingStart);
222   Объявляет — const int32 FrameEnd = Algo::UpperBound(Entry.CachedKeys->KeyTimes, LeadingEnd);
223   Объявляет — const int32 NumKeys = FrameEnd - FrameStart;
225   Если (NumKeys > 0 && FrameStart < Entry.CachedKeys->KeyHandles.Num())
227     Объявляет — FKeysForModel Keys;
228     Записывает в Keys.Model значение Entry.WeakKeyExtension.Pin()
229     Вызывает Keys.Keys.SetNumUninitialized(NumKeys)
231     Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
233       Записывает в Keys.Keys[Index] значение Entry.CachedKeys->KeyHandles[FrameStart + Index]
236     Вызывает OutKeyBar.LeadingKeys.Emplace(MoveTemp(Keys))
243 Объявляет — FFrameTime TrailingStart = PrecomputedKeyBars[HitIndex].EndTime - HalfKeyWidth;
244 Объявляет — FFrameTime TrailingEnd = PrecomputedKeyBars[HitIndex].EndTime + HalfKeyWidth;
246 Перебор — for (const FCachedKeyDrawInformation& Entry : KeyDrawInfo)
248   Объявляет — const int32 FrameStart = Algo::LowerBound(Entry.CachedKeys->KeyTimes, TrailingStart);
249   Объявляет — const int32 FrameEnd = Algo::UpperBound(Entry.CachedKeys->KeyTimes, TrailingEnd);
250   Объявляет — const int32 NumKeys = FrameEnd - FrameStart;
252   Если (NumKeys > 0 && FrameStart < Entry.CachedKeys->KeyHandles.Num())
254     Объявляет — FKeysForModel Keys;
255     Записывает в Keys.Model значение Entry.WeakKeyExtension.Pin()
256     Вызывает Keys.Keys.SetNumUninitialized(NumKeys)
258     Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
260       Записывает в Keys.Keys[Index] значение Entry.CachedKeys->KeyHandles[FrameStart + Index]
263     Вызывает OutKeyBar.TrailingKeys.Emplace(MoveTemp(Keys))
268 Возвращает true
```

<a id="sym-1098861"></a>

## UE::Sequencer::FKeyRenderer::Update

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 271 · function

```
void UE::Sequencer::FKeyRenderer::Update(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry) const
```

AST · строки 271–292

```
273 Если (EnumHasAnyFlags(Params.CacheState, EViewDependentCacheFlags::Empty))
275   Вызывает KeyDrawInfo.Reset()
276   Завершает вызов без значения
279 Если (EnumHasAnyFlags(Params.CacheState, EViewDependentCacheFlags::DataChanged))
281   Вызывает CacheKeyExtensions(Params)
284 Объявляет — FKeyBatchParameters NewParams = Params;
285 Если (Params.bUpdateViewIndependentData)
287   Обновляет NewParams.CacheState операцией |= с UpdateViewIndependentData()
291 Вызывает UpdateViewDependentData(NewParams, AllottedGeometry)
```

<a id="sym-1098862"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewIndependentData

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 294 · function

```
EViewDependentCacheFlags UE::Sequencer::FKeyRenderer::UpdateViewIndependentData() const
```

AST · строки 294–304

```
296 Объявляет — EViewDependentCacheFlags CacheFlags = EViewDependentCacheFlags::None;
298 Перебор — for (FCachedKeyDrawInformation& CachedKeyDrawInfo : KeyDrawInfo)
300   Обновляет CacheFlags операцией |= с CachedKeyDrawInfo.UpdateViewIndependentData()
303 Возвращает CacheFlags
```

<a id="sym-1098863"></a>

## UE::Sequencer::FKeyRenderer::CacheKeyExtensions

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 306 · function

```
void UE::Sequencer::FKeyRenderer::CacheKeyExtensions(const FKeyBatchParameters & Params) const
```

AST · строки 306–361

```
308 Вызывает KeyDrawInfo.Empty()
311 Объявляет — TMap<uint32, int32> GroupIndices;
313 Объявляет — const auto GetGroupIndex = [this, &GroupIndices](const FViewModelPtr& CurrentViewModel) -> int32 { const uint32 ModelID = CurrentViewModel->GetModelID(); const uint32* const PartialKeyGroupID = PartialKeyGroupIDsByModelID.Find(ModelID); const uint32 GroupID = PartialKeyGroupID ? *PartialKeyGroupID : ModelID; if (int32* const ExistingGroupIndex = GroupIndices.Find(GroupID)) { return *ExistingGroupIndex; } const int32 NewGroupIndex = GroupIndices.Num(); GroupIndices.Add(GroupID, NewGroupIndex); return NewGroupIndex; };
329 Перебор — for (const FWeakViewModelPtr& WeakViewModel : WeakViewModels)
331   Объявляет — const TViewModelPtr<FViewModel> ViewModel = WeakViewModel.Pin();
332   Если (!ViewModel.IsValid())
334     Переходит к следующей итерации — continue;
337   Объявляет — constexpr bool bIncludeThis = true;
338   Цикл — for (FParentFirstChildIterator ChildIt(ViewModel, bIncludeThis) ; ChildIt; ++ChildIt)
340     Объявляет — FViewModelPtr CurrentViewModel = *ChildIt;
342     Объявляет — TViewModelPtr<FLinkedOutlinerExtension> OutlinerExtension = CurrentViewModel.ImplicitCast();
343     Если (OutlinerExtension && OutlinerExtension->GetLinkedOutlinerItem() && OutlinerExtension->GetLinkedOutlinerItem()->IsFilteredOut())
345       Вызывает ChildIt.IgnoreCurrentChildren()
346       Переходит к следующей итерации — continue;
349     Если (const TViewModelPtr<IKeyExtension> KeyExtension = CurrentViewModel.ImplicitCast())
351       Объявляет — const int32 GroupIndex = bEvaluatePartialKeysByGroup ? GetGroupIndex(CurrentViewModel) : 0;
352       Вызывает KeyDrawInfo.Emplace(KeyExtension, GroupIndex)
355     Если (Params.bCollapseChildren == false)
357       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1098864"></a>

## UE::Sequencer::FKeyRenderer::CacheKeyExtensions::__anona8c9838b0102

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 314 · function

```
int32 UE::Sequencer::FKeyRenderer::CacheKeyExtensions::__anona8c9838b0102(const FViewModelPtr& CurrentViewModel)
```

Лямбда AST · строки 314–327

```
313 Захват лямбды — [this, &GroupIndices]
315 Объявляет — const uint32 ModelID = CurrentViewModel->GetModelID();
316 Объявляет — const uint32* const PartialKeyGroupID = PartialKeyGroupIDsByModelID.Find(ModelID);
317 Объявляет — const uint32 GroupID = PartialKeyGroupID ? *PartialKeyGroupID : ModelID;
319 Если (int32* const ExistingGroupIndex = GroupIndices.Find(GroupID))
321   Возвращает *ExistingGroupIndex
324 Объявляет — const int32 NewGroupIndex = GroupIndices.Num();
325 Вызывает GroupIndices.Add(GroupID, NewGroupIndex)
326 Возвращает NewGroupIndex
```

<a id="sym-1098865"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 363 · function

```
void UE::Sequencer::FKeyRenderer::UpdateViewDependentData(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry) const
```

AST · строки 363–794

```
365 Если (Params.CacheState == EViewDependentCacheFlags::None)
368   Завершает вызов без значения
371 Записывает в KeyWidthInFrames значение Params.TimeToPixel.PixelDeltaToFrame(Params.KeySizePx.X)
373 Объявляет — const bool bHasAnySelection = Params.ClientInterface && Params.ClientInterface->HasAnySelectedKeys();
374 Объявляет — const bool bHasAnySelectionPreview = Params.ClientInterface && Params.ClientInterface->HasAnyPreviewSelectedKeys();
375 Объявляет — const bool bHasAnyHoveredKeys = Params.ClientInterface && Params.ClientInterface->HasAnyHoveredKeys();
377 Объявляет — const int32 NumFramesInRange = Algo::Accumulate(KeyDrawInfo, 0, [](int32 Current, const FCachedKeyDrawInformation& In) { return Current + In.Num(); });
381 Объявляет — const bool bForceSingleThread = NumFramesInRange <= 50000;
382 Вызывает ParallelFor(KeyDrawInfo.Num(), [this, &Params](int32 Index){ this->KeyDrawInfo[Index].CacheViewDependentData(Params); }, bForceSingleThread)
389 Объявляет — const bool bCanPreserveKeys = !EnumHasAnyFlags(Params.CacheState, EViewDependentCacheFlags::DataChanged | EViewDependentCacheFlags::ViewZoomed | EViewDependentCacheFlags::KeyStateChanged);
391 Объявляет — double PreserveStartFrame = TNumericLimits<double>::Max();
392 Объявляет — TArray<FKey> PreservedKeys;
395 Если (bCanPreserveKeys && PrecomputedKeys.Num() != 0)
397   Объявляет — const FFrameTime LowerBoundFrame = Params.VisibleRange.GetLowerBoundValue();
398   Объявляет — const FFrameTime UpperBoundFrame = Params.VisibleRange.GetUpperBoundValue();
400   Объявляет — const int32 PreserveStartIndex = Algo::LowerBoundBy(PrecomputedKeys, LowerBoundFrame, &FKey::KeyTickStart);
401   Объявляет — const int32 PreserveEndIndex = Algo::UpperBoundBy(PrecomputedKeys, UpperBoundFrame, &FKey::KeyTickEnd);
403   Объявляет — const int32 PreserveNum = PreserveEndIndex - PreserveStartIndex;
404   Если (PreserveNum > 0)
406     Записывает в PreservedKeys значение TArray<FKey>(PrecomputedKeys.GetData() + PreserveStartIndex, PreserveNum)
407     Записывает в PreserveStartFrame значение PreservedKeys[0].KeyTickStart.AsDecimal()
409     Объявляет — FFrameTime ActualPreserveEndFrame = PreservedKeys.Last().KeyTickEnd;
410     Перебор — for (FCachedKeyDrawInformation& Info : KeyDrawInfo)
412       Записывает в Info.PreserveToIndex значение Algo::UpperBound(Info.FramesInRange, ActualPreserveEndFrame)
419 Вызывает PrecomputedKeys.Reset()
421 Объявляет — static float PixelOverlapThreshold = 3.f;
422 Объявляет — const double TimeOverlapThreshold = Params.TimeToPixel.PixelDeltaToFrame(PixelOverlapThreshold).AsDecimal();
424 Объявляет — auto AnythingLeftToDraw = [](const FCachedKeyDrawInformation& In) { return In.NextUnhandledIndex < In.FramesInRange.Num(); };
432 Цикл с условием — while (KeyDrawInfo.ContainsByPredicate(AnythingLeftToDraw))
435   Объявляет — double CardinalKeyFrame = TNumericLimits<double>::Max();
436   Перебор — for (const FCachedKeyDrawInformation& Info : KeyDrawInfo)
438     Если (Info.NextUnhandledIndex < Info.FramesInRange.Num())
440       Записывает в CardinalKeyFrame значение FMath::Min(CardinalKeyFrame, Info.FramesInRange[Info.NextUnhandledIndex].AsDecimal())
445   Если (CardinalKeyFrame >= PreserveStartFrame && PreservedKeys.Num() != 0)
447     Вызывает PrecomputedKeys.Append(PreservedKeys)
448     Вызывает PreservedKeys.Empty()
449     Перебор — for (FCachedKeyDrawInformation& Info : KeyDrawInfo)
451       Записывает в Info.NextUnhandledIndex значение Info.PreserveToIndex
453     Переходит к следующей итерации — continue;
458   Объявляет — double CardinalKeyTime = CardinalKeyFrame + TimeOverlapThreshold*0.9994f;
460   Объявляет — TSet<int32> GroupsWithKeyAtCardinalTime;
462   Если (bEvaluatePartialKeysByGroup)
464     Перебор — for (const FCachedKeyDrawInformation& Info : KeyDrawInfo)
466       Если (Info.NextUnhandledIndex < Info.FramesInRange.Num() && FMath::IsNearlyEqual(Info.FramesInRange[Info.NextUnhandledIndex].AsDecimal(), CardinalKeyTime, TimeOverlapThreshold))
469         Вызывает GroupsWithKeyAtCardinalTime.Add(Info.GroupIndex)
475   Объявляет — bool bIsInRange = true;
477   Объявляет — bool bIsOnSubFrame = false;
479   Объявляет — const FFrameTime ValidPlayRangeMin = Params.ValidPlayRangeMin;
480   Объявляет — const FFrameTime ValidPlayRangeMax = Params.ValidPlayRangeMax;
482   Объявляет — double AverageKeyTime = 0.0;
483   Объявляет — int32 NumKeyTimes = 0;
485   Объявляет — FFrameTime KeyTickStart = TNumericLimits<FFrameNumber>::Max();
486   Объявляет — FFrameTime KeyTickEnd = TNumericLimits<FFrameNumber>::Lowest();
487   Объявляет — EKeyConnectionStyle ConnectionStyle = EKeyConnectionStyle::None;
489   Объявляет — auto HandleKey = [&bIsInRange, &bIsOnSubFrame, &AverageKeyTime, &NumKeyTimes, &KeyTickStart, &KeyTickEnd , ValidPlayRangeMin, ValidPlayRangeMax] (const FFrameTime& KeyFrame) { if (bIsInRange && (KeyFrame < ValidPlayRangeMin || KeyFrame >= ValidPlayRangeMax)) { bIsInRange = false; } bIsOnSubFrame = KeyFrame.GetSubFrame() != 0.f; KeyTickStart = FMath::Min(KeyFrame, KeyTickStart); KeyTickEnd = FMath::Max(KeyFrame, KeyTickEnd); AverageKeyTime += KeyFrame.AsDecimal(); ++NumKeyTimes; };
508   Объявляет — bool bFoundKey = false;
509   Объявляет — FKey NewKey;
511   Объявляет — int32 NumPreviewSelected = 0;
512   Объявляет — int32 NumPreviewNotSelected = 0;
513   Объявляет — int32 NumSelected = 0;
514   Объявляет — int32 NumHovered = 0;
515   Объявляет — int32 TotalNumKeys = 0;
516   Объявляет — int32 NumOverlaps = 0;
517   Объявляет — TMap<int32, FKeyDrawParams> GroupDrawParams;
519   Объявляет — static int32 MaxNumKeysToConsider = 500;
522   Цикл — for (int32 DrawIndex = 0; DrawIndex < KeyDrawInfo.Num(); ++DrawIndex)
524     Объявляет — FCachedKeyDrawInformation& Info = KeyDrawInfo[DrawIndex];
525     Объявляет — TViewModelPtr<IKeyExtension> KeyExtension = Info.WeakKeyExtension.Pin();
526     Если (!KeyExtension)
528       Переходит к следующей итерации — continue;
530     Если (Info.NextUnhandledIndex >= Info.FramesInRange.Num())
532       Если (!bEvaluatePartialKeysByGroup || GroupsWithKeyAtCardinalTime.Contains(Info.GroupIndex))
534         Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PartialKey
536       Переходит к следующей итерации — continue;
538     Иначе
538       Если (!FMath::IsNearlyEqual(Info.FramesInRange[Info.NextUnhandledIndex].AsDecimal(), CardinalKeyTime, TimeOverlapThreshold))
540         Если (!bEvaluatePartialKeysByGroup || GroupsWithKeyAtCardinalTime.Contains(Info.GroupIndex))
542           Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PartialKey
544         Переходит к следующей итерации — continue;
547     Объявляет — int32 ThisNumOverlaps = -1;
548     Тело цикла — do
550       Вызывает HandleKey(Info.FramesInRange[Info.NextUnhandledIndex])
551       Объявляет — const FKeyDrawParams& CurrentDrawParams = Info.DrawParams[Info.NextUnhandledIndex];
553       Если (!bFoundKey)
555         Записывает в NewKey.Params значение CurrentDrawParams
556         Записывает в bFoundKey значение true
558       Иначе
558         Если (!bEvaluatePartialKeysByGroup && CurrentDrawParams != NewKey.Params)
560           Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PartialKey
563       Если (bEvaluatePartialKeysByGroup)
565         Если (const FKeyDrawParams* const ExistingGroupDrawParams = GroupDrawParams.Find(Info.GroupIndex))
567           Если (CurrentDrawParams != *ExistingGroupDrawParams)
569             Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PartialKey
572         Иначе
574           Вызывает GroupDrawParams.Add(Info.GroupIndex, CurrentDrawParams)
578       Обновляет NewKey.Params.ConnectionStyle операцией |= с CurrentDrawParams.ConnectionStyle
581       Объявляет — FKeyHandle ThisKeyHandle = Info.HandlesInRange[Info.NextUnhandledIndex];
583       Если (bHasAnySelection && NumSelected < MaxNumKeysToConsider && Params.ClientInterface->IsKeySelected(KeyExtension, ThisKeyHandle))
585         Операция — ++NumSelected
587       Если (bHasAnySelectionPreview && NumPreviewSelected < MaxNumKeysToConsider && NumPreviewNotSelected < MaxNumKeysToConsider)
589         Объявляет — EKeySelectionPreviewState SelectionState = Params.ClientInterface->GetPreviewSelectionState(KeyExtension, ThisKeyHandle);
591         Обновляет NumPreviewSelected операцией += с int32(SelectionState == EKeySelectionPreviewState::Selected)
592         Обновляет NumPreviewNotSelected операцией += с int32(SelectionState == EKeySelectionPreviewState::NotSelected)
594       Если (bHasAnyHoveredKeys && NumHovered < MaxNumKeysToConsider && Params.ClientInterface->IsKeyHovered(KeyExtension, ThisKeyHandle))
596         Операция — ++NumHovered
599       Операция — ++TotalNumKeys
600       Операция — ++Info.NextUnhandledIndex
601       Операция — ++ThisNumOverlaps
548     Условие продолжения — (Info.NextUnhandledIndex < Info.FramesInRange.Num() && FMath::IsNearlyEqual(Info.FramesInRange[Info.NextUnhandledIndex].AsDecimal(), CardinalKeyTime, TimeOverlapThreshold))
605     Обновляет NumOverlaps операцией += с ThisNumOverlaps
608   Если (NumKeyTimes == 0)
612     Выходит из ближайшего цикла или switch — break;
615   Записывает в NewKey.FinalKeyPosition значение FFrameTime::FromDecimal(AverageKeyTime / NumKeyTimes)
616   Записывает в NewKey.KeyTickStart значение KeyTickStart
617   Записывает в NewKey.KeyTickEnd значение KeyTickEnd
619   Если (EnumHasAnyFlags(NewKey.Flags, EKeyRenderingFlags::PartialKey))
621     Объявляет — static const FSlateBrush* PartialKeyBrush = FAppStyle::GetBrush("Sequencer.PartialKey");
622     Записывает в NewKey.Params.FillBrush значение NewKey.Params.BorderBrush = PartialKeyBrush
626   Если (NumPreviewSelected == FMath::Min(TotalNumKeys, MaxNumKeysToConsider))
628     Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PreviewSelected
630   Иначе
630     Если (NumPreviewNotSelected == FMath::Min(TotalNumKeys, MaxNumKeysToConsider))
632       Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::PreviewNotSelected
634     Иначе
634       Если (NumSelected == FMath::Min(TotalNumKeys, MaxNumKeysToConsider))
636         Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::Selected
638       Иначе
638         Если (NumSelected != 0)
640           Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::AnySelected
642         Иначе
642           Если (NumHovered == FMath::Min(TotalNumKeys, MaxNumKeysToConsider))
644             Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::Hovered
647   Если (NumOverlaps > 0)
649     Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::Overlaps
652   Если (!bIsInRange)
654     Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::OutOfRange
657   Если (bIsOnSubFrame)
659     Обновляет NewKey.Flags операцией |= с EKeyRenderingFlags::SubFrame
662   Объявляет — const int32 NumStyles = FMath::CountBits(static_cast<__underlying_type(EKeyConnectionStyle)>(NewKey.Params.ConnectionStyle));
663   Если (NumStyles > 1)
665     Записывает в NewKey.Params.ConnectionStyle значение EKeyConnectionStyle::Dotted
668   Вызывает PrecomputedKeys.Add(NewKey)
673 Вызывает PrecomputedKeyBars.Reset()
674 Если (Params.bShowKeyBars)
676   Объявляет — const FKeyDrawParams* LeadingKeyParams = nullptr;
677   Объявляет — const FKeyDrawParams* TrailingKeyParams = nullptr;
679   Объявляет — const FCachedKeys::FCachedKey* LeadingKey = nullptr;
680   Объявляет — const FCachedKeys::FCachedKey* TrailingKey = nullptr;
682   Перебор — for (const FCachedKeyDrawInformation& Info : KeyDrawInfo)
684     Если (Info.LeadingKey.IsValid())
686       Если (!LeadingKey || Info.LeadingKey.Time > LeadingKey->Time)
688         Записывает в LeadingKey значение &Info.LeadingKey
689         Записывает в LeadingKeyParams значение &Info.LeadingKeyParams
692     Если (Info.TrailingKey.IsValid())
694       Если (!TrailingKey || Info.TrailingKey.Time < TrailingKey->Time)
696         Записывает в TrailingKey значение &Info.TrailingKey
697         Записывает в TrailingKeyParams значение &Info.TrailingKeyParams
702   Если (PrecomputedKeys.Num() == 0)
704     Если (LeadingKey && TrailingKey)
706       Вызывает PrecomputedKeyBars.Add(FCachedKeyBar{ LeadingKey->Time, TrailingKey->Time, EKeyBarRenderingFlags::None })
709   Иначе
711     Если (LeadingKey && LeadingKeyParams->ConnectionStyle != EKeyConnectionStyle::None && Params.TimeToPixel.FrameDeltaToPixel(PrecomputedKeys[0].FinalKeyPosition - LeadingKey->Time) > Params.KeySizePx.X)
714       Вызывает PrecomputedKeyBars.Add(FCachedKeyBar{ LeadingKey->Time, PrecomputedKeys[0].FinalKeyPosition, EKeyBarRenderingFlags::None, LeadingKeyParams->ConnectionStyle })
717     Цикл — for (int32 Index = 0; Index < PrecomputedKeys.Num()-1; ++Index)
719       Объявляет — FKey ThisKey = PrecomputedKeys[Index];
720       Объявляет — FKey NextKey = PrecomputedKeys[Index+1];
721       Если (ThisKey.Params.ConnectionStyle != EKeyConnectionStyle::None && Params.TimeToPixel.FrameDeltaToPixel(NextKey.FinalKeyPosition - ThisKey.FinalKeyPosition) > Params.KeySizePx.X)
724         Вызывает PrecomputedKeyBars.Add(FCachedKeyBar{ ThisKey.FinalKeyPosition, NextKey.FinalKeyPosition, EKeyBarRenderingFlags::None, ThisKey.Params.ConnectionStyle })
728     Если (TrailingKey && PrecomputedKeys.Last().Params.ConnectionStyle != EKeyConnectionStyle::None && Params.TimeToPixel.FrameDeltaToPixel(TrailingKey->Time - PrecomputedKeys.Last().FinalKeyPosition) > Params.KeySizePx.X)
731       Вызывает PrecomputedKeyBars.Add(FCachedKeyBar{ PrecomputedKeys.Last().FinalKeyPosition, TrailingKey->Time, EKeyBarRenderingFlags::None, PrecomputedKeys.Last().Params.ConnectionStyle })
736 Вызывает PrecomputedCurve.Reset()
737 Если (Params.bShowCurve)
739   Перебор — for (FCachedKeyDrawInformation& Info : KeyDrawInfo)
741     Объявляет — TViewModelPtr<IKeyExtension> KeyExtension = Info.WeakKeyExtension.Pin();
742     Если (!KeyExtension)
744       Переходит к следующей итерации — continue;
747     Объявляет — TUniquePtr<FCurveModel> CurveModel = KeyExtension->CreateCurveModel();
748     Если (CurveModel)
751       Объявляет — const double MinTimeSeconds = Params.VisibleRange.GetLowerBoundValue() / Params.TimeToPixel.GetTickResolution();
752       Объявляет — const double MaxTimeSeconds = Params.VisibleRange.GetUpperBoundValue() / Params.TimeToPixel.GetTickResolution();
753       Объявляет — const double TimeRangeSeconds = MaxTimeSeconds - MinTimeSeconds;
755       Объявляет — double Min = 0.0;
756       Объявляет — double Max = 1.0;
757       Если (!KeyExtension->GetFixedExtents(Min, Max))
759         Вызывает CurveModel->GetValueRange(Min, Max)
762       Если (Min == Max)
764         Вызывает PrecomputedCurve.Add(MakeTuple(Params.TimeToPixel.FrameToPixel(Params.VisibleRange.GetLowerBoundValue()), 0.0f))
765         Вызывает PrecomputedCurve.Add(MakeTuple(Params.TimeToPixel.FrameToPixel(Params.VisibleRange.GetUpperBoundValue()), 0.0f))
767       Иначе
769         Объявляет — const double Range = Max - Min;
771         Объявляет — FCurveEditor Dummy;
774         Объявляет — FCurveEditorScreenSpace ScreenSpace( AllottedGeometry.GetLocalSize(), MinTimeSeconds, MaxTimeSeconds, Min, Max);
779         Вызывает CurveModel->DrawCurve(Dummy, ScreenSpace, PrecomputedCurve)
782         Перебор — for (TTuple<double, double>& Pair : PrecomputedCurve)
784           Записывает в Pair.Key значение Params.TimeToPixel.SecondsToPixel(Pair.Key)
785           Если (Range > 0.0)
787             Записывает в Pair.Value значение (Pair.Value - Min) / Range
```

<a id="sym-1098866"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0202

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 377 · function

```
UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0202(int32 Current, const FCachedKeyDrawInformation& In)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — []
377 Возвращает Current + In.Num()
```

<a id="sym-1098867"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0302

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 382 · function

```
UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0302(int32 Index)
```

Лямбда AST · строки 382–384

```
382 Захват лямбды — [this, &Params]
383 Вызывает this->KeyDrawInfo[Index].CacheViewDependentData(Params)
```

<a id="sym-1098868"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0402

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 425 · function

```
UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0402(const FCachedKeyDrawInformation& In)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — []
426 Возвращает In.NextUnhandledIndex < In.FramesInRange.Num()
```

<a id="sym-1098869"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0502

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 492 · function

```
UE::Sequencer::FKeyRenderer::UpdateViewDependentData::__anona8c9838b0502(const FFrameTime& KeyFrame)
```

Лямбда AST · строки 492–505

```
489 Захват лямбды — [&bIsInRange, &bIsOnSubFrame, &AverageKeyTime, &NumKeyTimes, &KeyTickStart, &KeyTickEnd , ValidPlayRangeMin, ValidPlayRangeMax]
493 Если (bIsInRange && (KeyFrame < ValidPlayRangeMin || KeyFrame >= ValidPlayRangeMax))
495   Записывает в bIsInRange значение false
498 Записывает в bIsOnSubFrame значение KeyFrame.GetSubFrame() != 0.f
500 Записывает в KeyTickStart значение FMath::Min(KeyFrame, KeyTickStart)
501 Записывает в KeyTickEnd значение FMath::Max(KeyFrame, KeyTickEnd)
503 Обновляет AverageKeyTime операцией += с KeyFrame.AsDecimal()
504 Операция — ++NumKeyTimes
```

<a id="sym-1098870"></a>

## UE::Sequencer::FKeyRenderer::DrawCurve

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 796 · function

```
int32 UE::Sequencer::FKeyRenderer::DrawCurve(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,const FKeyRendererPaintArgs & PaintArgs,int32 LayerId) const
```

AST · строки 796–827

```
798 Вызывает PaintArgs.DrawElements->PushClip(FSlateClippingZone(AllottedGeometry))
800 Объявляет — TArray<FVector2D> CurvePoints;
801 Перебор — for (const TTuple<double, double>& CurveKey : PrecomputedCurve)
803   Вызывает CurvePoints.Add( FVector2D( CurveKey.Get<0>(), (1.0f - CurveKey.Get<1>()) * (AllottedGeometry.GetLocalSize().Y-2.f) + 1.f // Inset the curve 1 px so it doesn't clip ) )
811 Объявляет — const float CurveThickness = 1.f;
812 Объявляет — const bool bAntiAliasCurves = true;
814 Вызывает FSlateDrawElement::MakeLines( *PaintArgs.DrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), CurvePoints, PaintArgs.DrawEffects, PaintArgs.CurveColor, bAntiAliasCurves, CurveThickness )
825 Вызывает PaintArgs.DrawElements->PopClip()
826 Возвращает LayerId + 1
```

<a id="sym-1098871"></a>

## UE::Sequencer::FKeyRenderer::Draw

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 829 · function

```
int32 UE::Sequencer::FKeyRenderer::Draw(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,const FKeyRendererPaintArgs & PaintArgs,int32 LayerId) const
```

AST · строки 829–1076

```
831 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
832 Объявляет — const FVector2f HalfLocalSize = LocalSize * .5f;
836 Объявляет — static const FSlateBrush* DottedKeyBarBrush = FAppStyle::GetBrush("Sequencer.KeyBar.Dotted");
837 Объявляет — static const FSlateBrush* DashedKeyBarBrush = FAppStyle::GetBrush("Sequencer.KeyBar.Dashed");
838 Объявляет — static const FSlateBrush* SolidKeyBarBrush = FAppStyle::GetBrush("Sequencer.KeyBar.Solid");
840 Объявляет — const float KeyBarFadeWidthPx = MyCullingRect.GetSize2f().X;
841 Объявляет — const float KeyBarFadeThresholdPx = KeyBarFadeWidthPx * 0.25f;
843 Объявляет — static float KeyBarHeight = 2.f;
844 Объявляет — const float KeyBarTop = HalfLocalSize.Y - KeyBarHeight*.5f;
845 Перебор — for (const FCachedKeyBar& KeyBar : PrecomputedKeyBars)
847   Объявляет — const float StartPx = Params.TimeToPixel.FrameToPixel(KeyBar.StartTime);
848   Объявляет — const float EndPx = Params.TimeToPixel.FrameToPixel(KeyBar.EndTime);
849   Объявляет — const float KeyBarWidth = EndPx - StartPx;
851   Объявляет — const float FadeAlpha = 1.f - FMath::Clamp((KeyBarWidth - KeyBarFadeThresholdPx) / (KeyBarFadeWidthPx - KeyBarFadeThresholdPx), 0.f, 1.f);
852   Объявляет — const float Opacity = FMath::Lerp(.25f, 1.f, FadeAlpha);
854   Объявляет — const FSlateBrush* Brush = SolidKeyBarBrush;
855   Если (EnumHasAnyFlags(KeyBar.ConnectionStyle, EKeyConnectionStyle::Dotted))
857     Записывает в Brush значение DottedKeyBarBrush
859   Иначе
859     Если (EnumHasAnyFlags(KeyBar.ConnectionStyle, EKeyConnectionStyle::Dashed))
861       Записывает в Brush значение DashedKeyBarBrush
864   Если (Opacity < 1.f && Brush == SolidKeyBarBrush)
866     Объявляет — TArray<FSlateGradientStop> Stops;
867     Вызывает Stops.Add(FSlateGradientStop(FVector2d(0.0, 0.0), PaintArgs.KeyBarColor))
868     Вызывает Stops.Add(FSlateGradientStop(FVector2d(KeyBarFadeThresholdPx*0.5f, 0.0), PaintArgs.KeyBarColor.CopyWithNewOpacity(Opacity)))
869     Вызывает Stops.Add(FSlateGradientStop(FVector2d(KeyBarWidth - KeyBarFadeThresholdPx*0.5f * 0.75f, 0.0), PaintArgs.KeyBarColor.CopyWithNewOpacity(Opacity)))
870     Вызывает Stops.Add(FSlateGradientStop(FVector2d(KeyBarWidth, 0.0), PaintArgs.KeyBarColor))
872     Вызывает FSlateDrawElement::MakeGradient( *PaintArgs.DrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(KeyBarWidth, KeyBarHeight), FSlateLayoutTransform(FVector2D(StartPx, KeyBarTop)) ), MoveTemp(Stops), EOrientation::Orient_Vertical, PaintArgs.DrawEffects )
884   Иначе
886     Вызывает FSlateDrawElement::MakeBox( *PaintArgs.DrawElements, LayerId, // Center the key along Y. Ensure the middle of the key is at the actual key time AllottedGeometry.ToPaintGeometry( FVector2D(EndPx - StartPx, KeyBarHeight), FSlateLayoutTransform(FVector2D(StartPx, KeyBarTop)) ), Brush, PaintArgs.DrawEffects, PaintArgs.KeyBarColor.CopyWithNewOpacity(Opacity) )
900 Операция — ++LayerId
903 Объявляет — static constexpr FLinearColor KeyBorderTint = FLinearColor(0.05f, 0.05f, 0.05f, 1.0f);
904 Объявляет — static constexpr FLinearColor KeyOverlapTint = FLinearColor(0.83f, 0.12f, 0.12f, 1.0f);
906 Перебор — for (const FKey& Key : PrecomputedKeys)
908   Объявляет — FKeyDrawParams KeyDrawParams = Key.Params;
910   Записывает в KeyDrawParams.FillTint значение PaintArgs.KeyFillColor
911   Записывает в KeyDrawParams.BorderTint значение KeyBorderTint
913   Объявляет — const bool bPartialKey = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::PartialKey);
914   Объявляет — const bool bSelected = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::Selected);
915   Объявляет — const bool bPartiallySelected = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::AnySelected);
916   Объявляет — const bool bHovered = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::Hovered);
917   Объявляет — const bool bSubFrame = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::SubFrame);
918   Объявляет — const bool bOverlapped = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::Overlaps);
920   Если (bPartialKey)
922     Записывает в KeyDrawParams.FillOffset значение FVector2D(0.f, 0.f)
923     Записывает в KeyDrawParams.FillTint значение PaintArgs.PartialKeyFillColor
924     Записывает в KeyDrawParams.BorderTint значение PaintArgs.PartialKeyFillColor
928   Если (EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::PreviewSelected))
930     Объявляет — FLinearColor PreviewSelectionColor = PaintArgs.KeySelectionFillColor.LinearRGBToHSV();
931     Обновляет PreviewSelectionColor.R операцией += с 0.1f
932     Записывает в PreviewSelectionColor.G значение 0.6f
933     Записывает в KeyDrawParams.BorderTint значение KeyDrawParams.FillTint = PreviewSelectionColor.HSVToLinearRGB()
935   Иначе
935     Если (EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::PreviewNotSelected))
937       Записывает в KeyDrawParams.BorderTint значение KeyBorderTint
939     Иначе
939       Если (bSelected)
941         Записывает в KeyDrawParams.BorderTint значение PaintArgs.KeySelectionFillColor
942         Записывает в KeyDrawParams.FillTint значение PaintArgs.KeySelectionFillColor
944       Иначе
944         Если (bPartiallySelected)
946           Записывает в KeyDrawParams.BorderTint значение PaintArgs.PartialKeySelectionFillColor
947           Записывает в KeyDrawParams.FillTint значение PaintArgs.PartialKeySelectionFillColor
949         Иначе
949           Если (bHovered)
951             Объявляет — FLinearColor HoveredKeyFillColor = PaintArgs.HoveredKeyFillColor;
953             Если (PaintArgs.bBlendHoveredKeyColorWithBaseKeyColor)
955               Объявляет — const float ClampedBlendFactor = FMath::Clamp(PaintArgs.HoveredKeyBlendFactor, 0.f, 1.f);
956               Записывает в HoveredKeyFillColor значение FLinearColor::LerpUsingHSV(KeyDrawParams.FillTint, PaintArgs.HoveredKeyFillColor, ClampedBlendFactor)
959             Записывает в KeyDrawParams.BorderTint значение HoveredKeyFillColor
960             Записывает в KeyDrawParams.FillTint значение HoveredKeyFillColor
964   Если (bOverlapped)
966     Записывает в KeyDrawParams.BorderTint значение KeyOverlapTint
969   Объявляет — const ESlateDrawEffect KeyDrawEffects = EnumHasAnyFlags(Key.Flags, EKeyRenderingFlags::OutOfRange) ? ESlateDrawEffect::DisabledEffect : PaintArgs.DrawEffects;
973   Объявляет — const float KeyPositionPx = Params.TimeToPixel.FrameToPixel(Key.FinalKeyPosition);
975   Объявляет — FVector2D KeySize = bSelected ? Params.KeySizePx + (PaintArgs.ThrobAmount * PaintArgs.KeyThrobValue) : Params.KeySizePx;
978   Записывает в KeySize.X значение FMath::Max(KeySize.X, 1.f)
979   Объявляет — const FVector2D HalfKeySize = KeySize * .5f;
981   Если (PaintArgs.KeyStyle == EKeyRendererStyle::Line || PaintArgs.KeyStyle == EKeyRendererStyle::FrameBlock)
984     Объявляет — const FPaintGeometry KeyFrameGeometry = AllottedGeometry.ToPaintGeometry( KeySize, FSlateLayoutTransform(FVector2D(KeyPositionPx, 0.) + PaintArgs.KeyOffset) );
989     Записывает в KeyDrawParams.FillBrush значение bSubFrame ? FAppStyle::GetBrush(TEXT("Checker")) : FAppStyle::GetBrush(TEXT("Brushes.White"))
991     Записывает в KeyDrawParams.BorderBrush значение FAppStyle::GetBrush(TEXT("PlainBorder"))
994     Вызывает FSlateDrawElement::MakeBox( *PaintArgs.DrawElements, bSelected ? LayerId + 1 : LayerId, KeyFrameGeometry, KeyDrawParams.FillBrush, KeyDrawEffects, KeyDrawParams.FillTint )
1004     Если (PaintArgs.KeyStyle == EKeyRendererStyle::FrameBlock)
1006       Объявляет — const bool bFrameBlockAggregateOverlap = PaintArgs.KeyStyle == EKeyRendererStyle::FrameBlock && Key.KeyTickStart != Key.KeyTickEnd;
1008       Объявляет — const bool bShowFrameBlockBorder = bSelected || bPartiallySelected || bHovered || bOverlapped || bFrameBlockAggregateOverlap;
1010       Если (bShowFrameBlockBorder)
1012         Вызывает FSlateDrawElement::MakeBox( *PaintArgs.DrawElements, bSelected ? LayerId + 2 : LayerId + 1, KeyFrameGeometry, KeyDrawParams.BorderBrush, KeyDrawEffects, KeyDrawParams.BorderTint )
1023   Иначе
1023     Если (PaintArgs.KeyStyle == EKeyRendererStyle::Circle || PaintArgs.KeyStyle == EKeyRendererStyle::Diamond)
1025       Объявляет — static constexpr float BrushBorderWidth = 2.f;
1027       Если (PaintArgs.KeyStyle == EKeyRendererStyle::Diamond)
1029         Записывает в KeyDrawParams.FillBrush значение FAppStyle::Get().GetBrush(TEXT("Sequencer.KeyDiamond"))
1031       Записывает в KeyDrawParams.ConnectionStyle значение EKeyConnectionStyle::None
1034       Объявляет — const FVector2D BorderOffset = FVector2D( KeyPositionPx - FMath::CeilToFloat(HalfKeySize.X), HalfLocalSize.Y - HalfKeySize.Y );
1039       Вызывает FSlateDrawElement::MakeBox( *PaintArgs.DrawElements, // always draw selected keys on top of other keys bSelected ? LayerId + 1 : LayerId, // Center the key along Y. Ensure the middle of the key is at the actual key time AllottedGeometry.ToPaintGeometry( KeySize, FSlateLayoutTransform(BorderOffset + PaintArgs.KeyOffset) ), KeyDrawParams.FillBrush, KeyDrawEffects, KeyDrawParams.BorderTint )
1054       Объявляет — const FVector2D FillOffset = FVector2D( KeyPositionPx - FMath::CeilToFloat(HalfKeySize.X - BrushBorderWidth), HalfLocalSize.Y - (HalfKeySize.Y - BrushBorderWidth) );
1059       Вызывает FSlateDrawElement::MakeBox( *PaintArgs.DrawElements, // always draw selected keys on top of other keys bSelected ? LayerId + 2 : LayerId + 1, // Center the key along Y. Ensure the middle of the key is at the actual key time AllottedGeometry.ToPaintGeometry( KeySize - (2.f * BrushBorderWidth), FSlateLayoutTransform(FillOffset + KeyDrawParams.FillOffset + PaintArgs.KeyOffset) ), KeyDrawParams.FillBrush, KeyDrawEffects, KeyDrawParams.FillTint )
1075 Возвращает LayerId + 2
```

<a id="sym-1098872"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::UpdateViewIndependentData

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 1078 · function

```
EViewDependentCacheFlags UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::UpdateViewIndependentData()
```

Границы Ctags · строки 1078–1094

```
1080 Объявляет — TViewModelPtr<IKeyExtension> KeyExtension = WeakKeyExtension.Pin();
1081 Если (KeyExtension)
1083   Объявляет — const bool bDataChanged = KeyExtension->UpdateCachedKeys(CachedKeys);
1085   Возвращает bDataChanged ? EViewDependentCacheFlags::DataChanged : EViewDependentCacheFlags::None
1087 Иначе
1087   Если (CachedKeys.IsValid())
1089     Записывает в CachedKeys значение nullptr
1090     Возвращает EViewDependentCacheFlags::DataChanged
1093 Возвращает EViewDependentCacheFlags::None
```

<a id="sym-1098873"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::CacheViewDependentData

Source/Editor/SequencerCore/Private/MVVM/Views/KeyRenderer.cpp, строка 1096 · function

```
void UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::CacheViewDependentData(const FKeyBatchParameters & Params)
```

Границы Ctags · строки 1096–1216

```
1098 Объявляет — TViewModelPtr<IKeyExtension> KeyExtension = WeakKeyExtension.Pin();
1099 Если (!KeyExtension)
1101   Записывает в CachedKeys значение nullptr
1103   Вызывает DrawParams.Empty()
1104   Записывает в FramesInRange значение {}
1105   Записывает в HandlesInRange значение {}
1107   Вызывает LeadingKey.Reset()
1108   Вызывает TrailingKey.Reset()
1110   Записывает в PreserveToIndex значение FramesInRange.Num()
1111   Записывает в NextUnhandledIndex значение 0
1112   Завершает вызов без значения
1115 Если (EnumHasAnyFlags(Params.CacheState, EViewDependentCacheFlags::DataChanged | EViewDependentCacheFlags::ViewChanged | EViewDependentCacheFlags::ViewZoomed))
1117   Объявляет — TArrayView<const FFrameTime> OldFramesInRange = FramesInRange;
1119   Объявляет — FFrameTime KeyWidth = Params.TimeToPixel.PixelDeltaToFrame(Params.KeySizePx.X);
1122   Объявляет — TRange<FFrameTime> DilatedVisibleRange = Params.VisibleRange;
1123   Вызывает DilatedVisibleRange.SetLowerBoundValue(DilatedVisibleRange.GetLowerBoundValue() - KeyWidth*.5f)
1124   Вызывает DilatedVisibleRange.SetUpperBoundValue(DilatedVisibleRange.GetUpperBoundValue() + KeyWidth*.5f)
1127   Вызывает CachedKeys->GetKeysInRangeWithBounds(DilatedVisibleRange, &FramesInRange, &HandlesInRange, &LeadingKey, &TrailingKey)
1129   Если (LeadingKey.IsValid())
1131     Вызывает KeyExtension->DrawKeys(MakeArrayView(&LeadingKey.Handle, 1), TArrayView<FKeyDrawParams>(&LeadingKeyParams, 1))
1133   Если (TrailingKey.IsValid())
1135     Вызывает KeyExtension->DrawKeys(MakeArrayView(&TrailingKey.Handle, 1), TArrayView<FKeyDrawParams>(&TrailingKeyParams, 1))
1138   Объявляет — bool bDrawnKeys = false;
1139   Если (!EnumHasAnyFlags(Params.CacheState, EViewDependentCacheFlags::DataChanged) && OldFramesInRange.Num() != 0 && FramesInRange.Num() != 0)
1142     Объявляет — const int32 PreserveStart = Algo::LowerBound(OldFramesInRange, FramesInRange[0]);
1143     Объявляет — const int32 PreserveEnd = Algo::UpperBound(OldFramesInRange, FramesInRange.Last());
1145     Объявляет — const int32 PreserveNum = PreserveEnd - PreserveStart;
1147     Если (PreserveNum > 0)
1149       Объявляет — const int32 HeadNum = Algo::LowerBound(FramesInRange, OldFramesInRange[PreserveStart]);
1150       Объявляет — const int32 TailStart = Algo::LowerBound(FramesInRange, OldFramesInRange[PreserveEnd-1]);
1151       Объявляет — const int32 TailNum = FramesInRange.Num() - TailStart;
1153       Если (HeadNum == 0 && TailNum == 0)
1156         Записывает в bDrawnKeys значение true
1158       Иначе
1160         Объявляет — const int32 HeadPreserveDiff = HeadNum - PreserveStart;
1163         Если (HeadPreserveDiff > 0)
1165           Вызывает DrawParams.InsertUninitialized(0, HeadPreserveDiff)
1168         Иначе
1168           Если (HeadPreserveDiff < 0)
1170             Вызывает DrawParams.RemoveAt(0, -HeadPreserveDiff, EAllowShrinking::No)
1174         Если (HeadNum > 0)
1176           Вызывает KeyExtension->DrawKeys(HandlesInRange.Slice(0, HeadNum), TArrayView<FKeyDrawParams>(DrawParams).Slice(0, HeadNum))
1180         Вызывает DrawParams.SetNum(FramesInRange.Num(), EAllowShrinking::No)
1183         Если (TailNum > 0)
1185           Вызывает KeyExtension->DrawKeys(HandlesInRange.Slice(TailStart, TailNum), TArrayView<FKeyDrawParams>(DrawParams).Slice(TailStart, TailNum))
1188         Записывает в bDrawnKeys значение true
1193   Если (!bDrawnKeys)
1195     Вызывает DrawParams.SetNum(FramesInRange.Num(), EAllowShrinking::No)
1197     Если (FramesInRange.Num())
1200       Вызывает KeyExtension->DrawKeys(HandlesInRange, DrawParams)
1204   Вызывает check(DrawParams.Num() == FramesInRange.Num() && FramesInRange.Num() == HandlesInRange.Num())
1207   Если (DrawParams.GetSlack() > DrawParams.Num() / 3)
1209     Вызывает DrawParams.Shrink()
1214 Записывает в PreserveToIndex значение FramesInRange.Num()
1215 Записывает в NextUnhandledIndex значение 0
```

<a id="sym-1098874"></a>

## UE::Sequencer::FColumnToggleDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 20 · prototype

```
UE::Sequencer::FColumnToggleDragDropOp::DRAG_DROP_OPERATOR_TYPE(FColumnToggleDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1098875"></a>

## UE::Sequencer::FColumnToggleDragDropOp::GetDefaultDecorator

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 34 · function

```
TSharedPtr<SWidget> UE::Sequencer::FColumnToggleDragDropOp::GetDefaultDecorator() const
```

AST · строки 34–37

```
36 Возвращает SNullWidget::NullWidget
```

<a id="sym-1098876"></a>

## UE::Sequencer::FColumnToggleDragDropOp::OnDrop

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 40 · function

```
void UE::Sequencer::FColumnToggleDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 40–46

```
42 Если (TSharedPtr<SColumnToggleWidget> CurrentColumnToggleWidget = ColumnToggleWidget.Pin())
44   Вызывает CurrentColumnToggleWidget->OnToggleOperationComplete()
```

<a id="sym-1098877"></a>

## UE::Sequencer::FColumnToggleDragDropOp::New

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 49 · function

```
TSharedRef<FColumnToggleDragDropOp> UE::Sequencer::FColumnToggleDragDropOp::New(const bool _bActive,FName _ColumnName,TWeakPtr<SColumnToggleWidget> _ColumnToggleWidget,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 49–60

```
51 Объявляет — TSharedRef<FColumnToggleDragDropOp> Operation = MakeShareable(new FColumnToggleDragDropOp);
53 Записывает в Operation->bActive значение _bActive
54 Записывает в Operation->ColumnName значение _ColumnName
55 Записывает в Operation->ColumnToggleWidget значение _ColumnToggleWidget
56 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
58 Вызывает Operation->Construct()
59 Возвращает Operation
```

<a id="sym-1098878"></a>

## UE::Sequencer::SColumnToggleWidget::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 63 · function

```
void UE::Sequencer::SColumnToggleWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 63–94

```
68 Записывает в WeakOutlinerColumn значение InOutlinerColumn
70 Записывает в WeakOutlinerExtension значение InParams.OutlinerExtension
71 Записывает в WeakEditor значение InParams.Editor
73 Записывает в ModelID значение InParams.OutlinerExtension.AsModel()->GetModelID()
75 Записывает в bIsMouseOverWidget значение false
76 Записывает в bIsActive значение false
77 Записывает в bIsChildActive значение false
78 Записывает в bIsImplicitlyActive значение false
80 Записывает в ActiveBrush значение GetActiveBrush()
81 Записывает в InactiveBrush значение GetInactiveBrush()
83 Вызывает SetCanTick(true)
85 Объявляет — static const FName NAME_ChildActiveBrush = TEXT("Sequencer.Column.CheckBoxIndeterminate");
86 Записывает в ChildActiveBrush значение FAppStyle::Get().GetBrush(NAME_ChildActiveBrush)
88 Вызывает SImage::Construct( SImage::FArguments() .Image(this, &SColumnToggleWidget::GetBrush) .IsEnabled(this, &SColumnToggleWidget::IsEnabled) .ColorAndOpacity(this, &SColumnToggleWidget::GetImageColorAndOpacity) )
```

<a id="sym-1098879"></a>

## UE::Sequencer::SColumnToggleWidget::Tick

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 96 · function

```
void UE::Sequencer::SColumnToggleWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 96–101

```
98 Записывает в bIsActive значение IsActive()
99 Записывает в bIsChildActive значение IsChildActive()
100 Записывает в bIsImplicitlyActive значение IsImplicitlyActive()
```

<a id="sym-1098880"></a>

## UE::Sequencer::SColumnToggleWidget::GetImageColorAndOpacity

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 103 · function

```
FSlateColor UE::Sequencer::SColumnToggleWidget::GetImageColorAndOpacity() const
```

AST · строки 103–150

```
105 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
106 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
108 Объявляет — FLinearColor OutColor = FLinearColor::White;
110 Если (!Editor || !OutlinerItem)
112   Возвращает OutColor
115 Объявляет — float Opacity = 0.0f;
117 Если (bIsActive)
120   Записывает в Opacity значение 1.0f
122 Иначе
122   Если (bIsChildActive && !bIsMouseOverWidget)
125     Записывает в Opacity значение 1.0f
127   Иначе
127     Если (bIsMouseOverWidget)
130       Записывает в Opacity значение .8f
132     Иначе
132       Если (bIsImplicitlyActive)
135         Записывает в Opacity значение .35f
137       Иначе
137         Если (Editor->GetOutliner()->GetHoveredItem() == OutlinerItem)
140           Записывает в Opacity значение .25f
142         Иначе
145           Записывает в Opacity значение 0.1f
148 Записывает в OutColor.A значение Opacity
149 Возвращает OutColor
```

<a id="sym-1098881"></a>

## UE::Sequencer::SColumnToggleWidget::GetBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 152 · function

```
const FSlateBrush * UE::Sequencer::SColumnToggleWidget::GetBrush() const
```

AST · строки 152–173

```
154 Если (!bIsActive && !bIsImplicitlyActive)
156   Если (bIsChildActive)
158     Если (bIsMouseOverWidget)
160       Возвращает ActiveBrush
163     Возвращает ChildActiveBrush
166   Если (InactiveBrush)
168     Возвращает InactiveBrush
172 Возвращает ActiveBrush
```

<a id="sym-1098882"></a>

## UE::Sequencer::SColumnToggleWidget::OnDragDetected

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 175 · function

```
FReply UE::Sequencer::SColumnToggleWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 175–187

```
177 Объявляет — TSharedPtr<IOutlinerColumn> OutlinerColumn = WeakOutlinerColumn.Pin();
178 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && OutlinerColumn)
181   Возвращает FReply::Handled().BeginDragDrop(FColumnToggleDragDropOp::New(IsActive(), OutlinerColumn->GetColumnName(), SharedThis(this), UndoTransaction))
183 Иначе
185   Возвращает FReply::Unhandled()
```

<a id="sym-1098883"></a>

## UE::Sequencer::SColumnToggleWidget::OnDragEnter

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 189 · function

```
void UE::Sequencer::SColumnToggleWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 189–199

```
191 Объявляет — auto ColumnToggleDragOp = DragDropEvent.GetOperationAs<FColumnToggleDragDropOp>();
192 Объявляет — TSharedPtr<IOutlinerColumn> OutlinerColumn = WeakOutlinerColumn.Pin();
193 Если (ColumnToggleDragOp.IsValid() && OutlinerColumn && ColumnToggleDragOp->ColumnName == OutlinerColumn->GetColumnName())
197   Вызывает SetIsActive(ColumnToggleDragOp->bActive)
```

<a id="sym-1098884"></a>

## UE::Sequencer::SColumnToggleWidget::HandleClick

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 201 · function

```
FReply UE::Sequencer::SColumnToggleWidget::HandleClick()
```

AST · строки 201–221

```
203 Объявляет — TSharedPtr<IOutlinerColumn> OutlinerColumn = WeakOutlinerColumn.Pin();
206 Если (OutlinerColumn)
208   Вызывает UndoTransaction.Reset(new FScopedTransaction(FText::Format(LOCTEXT("Toggle Outliner Column", "Toggle {0}"), OutlinerColumn->GetColumnLabel())))
211 Если (bIsActive)
213   Вызывает SetIsActive(false)
215 Иначе
217   Вызывает SetIsActive(true)
220 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1098885"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonDoubleClick

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 223 · function

```
FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает HandleClick()
```

<a id="sym-1098886"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonDown

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 228 · function

```
FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 228–236

```
230 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
232   Возвращает FReply::Unhandled()
235 Возвращает HandleClick()
```

<a id="sym-1098887"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseCaptureLost

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 239 · function

```
void UE::Sequencer::SColumnToggleWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 239–243

```
241 Вызывает OnToggleOperationComplete()
242 Вызывает UndoTransaction.Reset()
```

<a id="sym-1098888"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonUp

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 245 · function

```
FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 245–255

```
247 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
249   Вызывает OnToggleOperationComplete()
250   Вызывает UndoTransaction.Reset()
251   Возвращает FReply::Handled()
254 Возвращает FReply::Unhandled()
```

<a id="sym-1098889"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseEnter

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 257 · function

```
void UE::Sequencer::SColumnToggleWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Выполняет присваивание bIsMouseOverWidget из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в bIsMouseOverWidget значение true
```

<a id="sym-1098890"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseLeave

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 262 · function

```
void UE::Sequencer::SColumnToggleWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Выполняет присваивание bIsMouseOverWidget из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–265

```
264 Записывает в bIsMouseOverWidget значение false
```

<a id="sym-1098891"></a>

## UE::Sequencer::SColumnToggleWidget::RefreshSequencerTree

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SColumnToggleWidget.cpp, строка 267 · function

```
void UE::Sequencer::SColumnToggleWidget::RefreshSequencerTree()
```

AST · строки 267–276

```
269 Если (TSharedPtr<FEditorViewModel> EditorViewModel = WeakEditor.Pin())
271   Если (TSharedPtr<FOutlinerViewModel> Outliner = EditorViewModel->GetOutliner())
273     Вызывает Outliner->RequestUpdate()
```

<a id="sym-1098892"></a>

## UE::Sequencer::SDeactivateColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 18 · function

```
void UE::Sequencer::SDeactivateColumnWidget::OnToggleOperationComplete()
```

Передаёт управление RefreshSequencerTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает RefreshSequencerTree()
```

<a id="sym-1098893"></a>

## UE::Sequencer::SDeactivateColumnWidget::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 24 · function

```
void UE::Sequencer::SDeactivateColumnWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 24–36

```
26 Вызывает SetToolTipText(LOCTEXT("DeactivateTooltip", "Deactivate this track and disable evaluation.\n\n" "Saved with the asset."))
29 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
35 Записывает в WeakStateCacheExtension значение CastViewModel<FDeactiveStateCacheExtension>(InParams.OutlinerExtension.AsModel()->GetSharedData())
```

<a id="sym-1098894"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 38 · function

```
bool UE::Sequencer::SDeactivateColumnWidget::IsActive() const
```

AST · строки 38–46

```
40 Если (const TViewModelPtr<FDeactiveStateCacheExtension> StateCache = WeakStateCacheExtension.Pin())
42   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedDeactiveState::Deactivated)
45 Возвращает false
```

<a id="sym-1098895"></a>

## UE::Sequencer::SDeactivateColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 48 · function

```
void UE::Sequencer::SDeactivateColumnWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 48–71

```
50 Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
51 Объявляет — const TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
52 Если (!OutlinerItem || !Editor)
54   Завершает вызов без значения
57 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeDeactivated", "Set Node Deactivated"));
59 Если (OutlinerItem->GetSelectionState() == EOutlinerSelectionState::SelectedDirectly)
62   Перебор — for (const FViewModelPtr Selected : *Editor->GetSelection()->GetOutlinerSelection())
64     Вызывает SetIsActive_Internal(Selected, bInIsActive)
67 Иначе
69   Вызывает SetIsActive_Internal(OutlinerItem.AsModel(), bInIsActive)
```

<a id="sym-1098896"></a>

## UE::Sequencer::SDeactivateColumnWidget::SetIsActive_Internal

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 73 · function

```
void UE::Sequencer::SDeactivateColumnWidget::SetIsActive_Internal(const FViewModelPtr & ViewModel,const bool bInIsActive)
```

AST · строки 73–88

```
76 Если (const TViewModelPtr<IDeactivatableExtension> Deactivatable = ViewModel.ImplicitCast())
78   Вызывает Deactivatable->SetIsDeactivated(bInIsActive)
81 Иначе
81   Перебор — for (const TViewModelPtr<IDeactivatableExtension>& Child : ViewModel->GetDescendantsOfType<IDeactivatableExtension>())
83     Если (Child->IsInheritable())
85       Вызывает Child->SetIsDeactivated(bInIsActive)
```

<a id="sym-1098897"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 90 · function

```
bool UE::Sequencer::SDeactivateColumnWidget::IsChildActive() const
```

AST · строки 90–98

```
92 Если (const TViewModelPtr<FDeactiveStateCacheExtension> StateCache = WeakStateCacheExtension.Pin())
94   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedDeactiveState::PartiallyDeactivatedChildren)
97 Возвращает false
```

<a id="sym-1098898"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 100 · function

```
bool UE::Sequencer::SDeactivateColumnWidget::IsImplicitlyActive() const
```

AST · строки 100–108

```
102 Если (const TViewModelPtr<FDeactiveStateCacheExtension> StateCache = WeakStateCacheExtension.Pin())
104   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedDeactiveState::ImplicitlyDeactivatedByParent)
107 Возвращает false
```

<a id="sym-1098899"></a>

## UE::Sequencer::SDeactivateColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.cpp, строка 110 · function

```
const FSlateBrush * UE::Sequencer::SDeactivateColumnWidget::GetActiveBrush() const
```

AST · строки 110–141

```
112 Если (const TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin())
114   Объявляет — bool bHasTrackAreaModels = false;
116   Если (const TViewModelPtr<ITrackAreaExtension> TrackArea = OutlinerItem.ImplicitCast())
118     Если (const auto DeactivatableTrackArea = TrackArea->GetTrackAreaModelList())
120       Записывает в bHasTrackAreaModels значение true
124   Если (!bHasTrackAreaModels)
126     Если (const TViewModelPtr<IDeactivatableExtension> Deactivatable = OutlinerItem.ImplicitCast())
128       Объявляет — const TParentFirstChildIterator<IDeactivatableExtension> DeactivatableDescendants = OutlinerItem.AsModel()->GetDescendantsOfType<IDeactivatableExtension>();
130       Если (!DeactivatableDescendants)
132         Объявляет — static const FName PartialBrushName = TEXT("Sequencer.Column.CheckBoxIndeterminate");
133         Возвращает FAppStyle::Get().GetBrush(PartialBrushName)
139 Объявляет — static const FName BrushName = TEXT("Sequencer.Column.Mute");
140 Возвращает FAppStyle::Get().GetBrush(BrushName)
```

<a id="sym-1098900"></a>

## UE::Sequencer::SDeactivateColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 20 · function

```
UE::Sequencer::SDeactivateColumnWidget::SLATE_BEGIN_ARGS(SDeactivateColumnWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1098901"></a>

## UE::Sequencer::SDeactivateColumnWidget::SLATE_END_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 21 · prototype

```
UE::Sequencer::SDeactivateColumnWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1098902"></a>

## UE::Sequencer::SDeactivateColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 26 · prototype

```
void UE::Sequencer::SDeactivateColumnWidget::OnToggleOperationComplete()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098892)

Комментарий исходника

```
Refreshes the Sequencer Tree.
```

<a id="sym-1098903"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 32 · prototype

```
bool UE::Sequencer::SDeactivateColumnWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098894)

Комментарий исходника

```
Returns whether or not this item is deactivated.
```

<a id="sym-1098904"></a>

## UE::Sequencer::SDeactivateColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 35 · prototype

```
void UE::Sequencer::SDeactivateColumnWidget::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098895)

Комментарий исходника

```
Sets this item as activated or deactivated. If selected, applies to all selected items.
```

<a id="sym-1098905"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 38 · prototype

```
bool UE::Sequencer::SDeactivateColumnWidget::IsChildActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098897)

Комментарий исходника

```
Returns whether or not a child of this item is deactivated.
```

<a id="sym-1098906"></a>

## UE::Sequencer::SDeactivateColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 41 · prototype

```
bool UE::Sequencer::SDeactivateColumnWidget::IsImplicitlyActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098898)

Комментарий исходника

```
Returns true if this item is implicitly deactivated, but not directly deactivated
```

<a id="sym-1098907"></a>

## UE::Sequencer::SDeactivateColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 44 · prototype

```
const FSlateBrush * UE::Sequencer::SDeactivateColumnWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098899)

Комментарий исходника

```
Returns the brush to display when this item is deactivated.
```

<a id="sym-1098908"></a>

## UE::Sequencer::SDeactivateColumnWidget::SetIsActive_Internal

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SDeactivateColumnWidget.h, строка 49 · prototype

```
void UE::Sequencer::SDeactivateColumnWidget::SetIsActive_Internal(const FViewModelPtr & ViewModel,const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098896)

<a id="sym-1098909"></a>

## UE::Sequencer::SLockColumnWidget::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.cpp, строка 18 · function

```
void UE::Sequencer::SLockColumnWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 18–30

```
20 Вызывает SetToolTipText(LOCTEXT("LockTooltip", "Lock this track and disable editing.\n\n" "Saved with the asset."))
23 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
29 Записывает в WeakLockStateCacheExtension значение CastViewModel<FLockStateCacheExtension>(InParams.OutlinerExtension.AsModel()->GetSharedData())
```

<a id="sym-1098910"></a>

## UE::Sequencer::SLockColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.cpp, строка 32 · function

```
bool UE::Sequencer::SLockColumnWidget::IsActive() const
```

AST · строки 32–40

```
34 Если (TViewModelPtr<FLockStateCacheExtension> StateCache = WeakLockStateCacheExtension.Pin())
36   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedLockState::Locked)
39 Возвращает false
```

<a id="sym-1098911"></a>

## UE::Sequencer::SLockColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.cpp, строка 42 · function

```
void UE::Sequencer::SLockColumnWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 42–73

```
44 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
45 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
46 Если (!OutlinerItem || !Editor)
48   Завершает вызов без значения
51 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeLocked", "Set Node Locked"));
53 Если (OutlinerItem->GetSelectionState() == EOutlinerSelectionState::SelectedDirectly)
56   Перебор — for (FViewModelPtr OutlinerNode : *Editor->GetSelection()->GetOutlinerSelection())
58     Перебор — for (TSharedPtr<ILockableExtension> Lockable : OutlinerNode->GetDescendantsOfType<ILockableExtension>(true))
60       Вызывает Lockable->SetIsLocked(bInIsActive)
64 Иначе
67   Объявляет — FViewModelPtr Item = OutlinerItem;
68   Перебор — for (TSharedPtr<ILockableExtension> Lockable : Item->GetDescendantsOfType<ILockableExtension>(true))
70     Вызывает Lockable->SetIsLocked(bInIsActive)
```

<a id="sym-1098912"></a>

## UE::Sequencer::SLockColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.cpp, строка 75 · function

```
bool UE::Sequencer::SLockColumnWidget::IsChildActive() const
```

AST · строки 75–83

```
77 Если (TViewModelPtr<FLockStateCacheExtension> StateCache = WeakLockStateCacheExtension.Pin())
79   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedLockState::PartiallyLockedChildren)
82 Возвращает false
```

<a id="sym-1098913"></a>

## UE::Sequencer::SLockColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.cpp, строка 85 · function

```
const FSlateBrush * UE::Sequencer::SLockColumnWidget::GetActiveBrush() const
```

AST · строки 85–89

```
87 Объявляет — static const FName NAME_LockBrush = TEXT("Sequencer.Column.Locked");
88 Возвращает FAppStyle::Get().GetBrush(NAME_LockBrush)
```

<a id="sym-1098914"></a>

## UE::Sequencer::SLockColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 19 · function

```
UE::Sequencer::SLockColumnWidget::SLATE_BEGIN_ARGS(SLockColumnWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1098915"></a>

## UE::Sequencer::SLockColumnWidget::SLATE_END_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 20 · prototype

```
UE::Sequencer::SLockColumnWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1098916"></a>

## UE::Sequencer::SLockColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 26 · prototype

```
bool UE::Sequencer::SLockColumnWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098910)

Комментарий исходника

```
Returns whether or not this outliner item is locked.
```

<a id="sym-1098917"></a>

## UE::Sequencer::SLockColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 29 · prototype

```
void UE::Sequencer::SLockColumnWidget::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098911)

Комментарий исходника

```
Sets this item and it's sections as locked or unlocked. If selected, applies to all selected items.
```

<a id="sym-1098918"></a>

## UE::Sequencer::SLockColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 32 · prototype

```
bool UE::Sequencer::SLockColumnWidget::IsChildActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098912)

Комментарий исходника

```
Returns whether or not a child of this item is locked.
```

<a id="sym-1098919"></a>

## UE::Sequencer::SLockColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SLockColumnWidget.h, строка 35 · prototype

```
const FSlateBrush * UE::Sequencer::SLockColumnWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098913)

Комментарий исходника

```
Returns the brush to display when this item is locked.
```

<a id="sym-1098920"></a>

## UE::Sequencer::SMuteColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 18 · function

```
void UE::Sequencer::SMuteColumnWidget::OnToggleOperationComplete()
```

Передаёт управление RefreshSequencerTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает RefreshSequencerTree()
```

<a id="sym-1098921"></a>

## UE::Sequencer::SMuteColumnWidget::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 24 · function

```
void UE::Sequencer::SMuteColumnWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 24–36

```
26 Вызывает SetToolTipText(LOCTEXT("MuteTooltip", "Mute this track and disable evaluation locally.\n\n" "*Not* saved with the asset, but saved in memory until editor restart"))
29 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
35 Записывает в WeakMuteStateCacheExtension значение CastViewModel<FMuteStateCacheExtension>(InParams.OutlinerExtension.AsModel()->GetSharedData())
```

<a id="sym-1098922"></a>

## UE::Sequencer::SMuteColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 38 · function

```
bool UE::Sequencer::SMuteColumnWidget::IsActive() const
```

AST · строки 38–46

```
40 Если (TViewModelPtr<FMuteStateCacheExtension> MuteStateCache = WeakMuteStateCacheExtension.Pin())
42   Возвращает EnumHasAnyFlags(MuteStateCache->GetCachedFlags(ModelID), ECachedMuteState::Muted)
45 Возвращает false
```

<a id="sym-1098923"></a>

## UE::Sequencer::SMuteColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 48 · function

```
void UE::Sequencer::SMuteColumnWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 48–71

```
50 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
51 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
52 Если (!OutlinerItem || !Editor)
54   Завершает вызов без значения
57 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeMuted", "Set Node Muted"));
59 Если (OutlinerItem->GetSelectionState() == EOutlinerSelectionState::SelectedDirectly)
62   Перебор — for (FViewModelPtr Selected : *Editor->GetSelection()->GetOutlinerSelection())
64     Вызывает SetIsActive_Internal(Selected, bInIsActive)
67 Иначе
69   Вызывает SetIsActive_Internal(OutlinerItem.AsModel(), bInIsActive)
```

<a id="sym-1098924"></a>

## UE::Sequencer::SMuteColumnWidget::SetIsActive_Internal

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 73 · function

```
void UE::Sequencer::SMuteColumnWidget::SetIsActive_Internal(const FViewModelPtr & ViewModel,const bool bInIsActive)
```

AST · строки 73–88

```
76 Если (const TViewModelPtr<IMutableExtension> Mutable = ViewModel.ImplicitCast())
78   Вызывает Mutable->SetIsMuted(bInIsActive)
81 Иначе
81   Перебор — for (TViewModelPtr<IMutableExtension> Child : ViewModel->GetDescendantsOfType<IMutableExtension>())
83     Если (Child->IsInheritable())
85       Вызывает Child->SetIsMuted(bInIsActive)
```

<a id="sym-1098925"></a>

## UE::Sequencer::SMuteColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 90 · function

```
bool UE::Sequencer::SMuteColumnWidget::IsChildActive() const
```

AST · строки 90–98

```
92 Если (TViewModelPtr<FMuteStateCacheExtension> MuteStateCache = WeakMuteStateCacheExtension.Pin())
94   Возвращает EnumHasAnyFlags(MuteStateCache->GetCachedFlags(ModelID), ECachedMuteState::PartiallyMutedChildren)
97 Возвращает false
```

<a id="sym-1098926"></a>

## UE::Sequencer::SMuteColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 100 · function

```
bool UE::Sequencer::SMuteColumnWidget::IsImplicitlyActive() const
```

AST · строки 100–108

```
102 Если (TViewModelPtr<FMuteStateCacheExtension> MuteStateCache = WeakMuteStateCacheExtension.Pin())
104   Возвращает EnumHasAnyFlags(MuteStateCache->GetCachedFlags(ModelID), ECachedMuteState::ImplicitlyMutedByParent)
107 Возвращает false
```

<a id="sym-1098927"></a>

## UE::Sequencer::SMuteColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 110 · function

```
const FSlateBrush * UE::Sequencer::SMuteColumnWidget::GetActiveBrush() const
```

AST · строки 110–114

```
112 Объявляет — static const FName NAME_MutedBrush = TEXT("Level.NotVisibleIcon16x");
113 Возвращает FAppStyle::Get().GetBrush(NAME_MutedBrush)
```

<a id="sym-1098928"></a>

## UE::Sequencer::SMuteColumnWidget::GetInactiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.cpp, строка 116 · function

```
const FSlateBrush * UE::Sequencer::SMuteColumnWidget::GetInactiveBrush() const
```

AST · строки 116–120

```
118 Объявляет — static const FName NAME_NotMutedBrush = TEXT("Level.VisibleIcon16x");
119 Возвращает FAppStyle::Get().GetBrush(NAME_NotMutedBrush)
```

<a id="sym-1098929"></a>

## UE::Sequencer::SMuteColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 19 · function

```
UE::Sequencer::SMuteColumnWidget::SLATE_BEGIN_ARGS(SMuteColumnWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1098930"></a>

## UE::Sequencer::SMuteColumnWidget::SLATE_END_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 20 · prototype

```
UE::Sequencer::SMuteColumnWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1098931"></a>

## UE::Sequencer::SMuteColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 27 · prototype

```
void UE::Sequencer::SMuteColumnWidget::OnToggleOperationComplete()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098920)

Комментарий исходника

```
Refreshes the Sequencer Tree to handle simultaneous mute and solo modifiers.
```

<a id="sym-1098932"></a>

## UE::Sequencer::SMuteColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 31 · prototype

```
bool UE::Sequencer::SMuteColumnWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098922)

Комментарий исходника

```
Returns whether or not this item is muted.
```

<a id="sym-1098933"></a>

## UE::Sequencer::SMuteColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 34 · prototype

```
void UE::Sequencer::SMuteColumnWidget::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098923)

Комментарий исходника

```
Sets this item as muted or unmuted. If selected, applies to all selected items.
```

<a id="sym-1098934"></a>

## UE::Sequencer::SMuteColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 37 · prototype

```
bool UE::Sequencer::SMuteColumnWidget::IsChildActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098925)

Комментарий исходника

```
Returns whether or not a child of this item is muted.
```

<a id="sym-1098935"></a>

## UE::Sequencer::SMuteColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 40 · prototype

```
bool UE::Sequencer::SMuteColumnWidget::IsImplicitlyActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098926)

Комментарий исходника

```
Returns true if this item is implicitly active, but not directly active
```

<a id="sym-1098936"></a>

## UE::Sequencer::SMuteColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 43 · prototype

```
const FSlateBrush * UE::Sequencer::SMuteColumnWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098927)

Комментарий исходника

```
Returns the brush to display when this item is muted.
```

<a id="sym-1098937"></a>

## UE::Sequencer::SMuteColumnWidget::GetInactiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 46 · prototype

```
const FSlateBrush * UE::Sequencer::SMuteColumnWidget::GetInactiveBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098928)

Комментарий исходника

```
Returns the brush to display when this item is not muted.
```

<a id="sym-1098938"></a>

## UE::Sequencer::SMuteColumnWidget::SetIsActive_Internal

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SMuteColumnWidget.h, строка 50 · prototype

```
void UE::Sequencer::SMuteColumnWidget::SetIsActive_Internal(const FViewModelPtr & ViewModel,const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098924)

<a id="sym-1098939"></a>

## UE::Sequencer::SOutlinerColumnButton::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.cpp, строка 12 · function

```
void UE::Sequencer::SOutlinerColumnButton::Construct(const FArguments & InArgs)
```

AST · строки 12–53

```
14 Записывает в IsRowHovered значение InArgs._IsRowHovered
15 Записывает в IsChecked значение InArgs._IsChecked
16 Записывает в Image значение InArgs._Image
17 Записывает в UncheckedImage значение InArgs._UncheckedImage
19 Объявляет — TSharedRef<SButton> Button = SNew(SButton) .IsFocusable(InArgs._IsFocusable) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FMargin(0.f)) .ButtonStyle(FAppStyle::Get(), "Sequencer.Outliner.ColumnButton") .ToolTipText(InArgs._ToolTipText) [ SNew(SImage) .ColorAndOpacity(this, &SOutlinerColumnButton::GetColorAndOpacity) .Image(this, &SOutlinerColumnButton::GetImage) ];
32 Если (InArgs._OnGetMenuContent.IsBound())
34   Вызывает Button->SetOnClicked(FOnClicked::CreateSP(this, &SOutlinerColumnButton::ToggleMenu))
36   Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .OnGetMenuContent(InArgs._OnGetMenuContent) [ Button ] ]
45 Иначе
47   Вызывает Button->SetOnClicked(InArgs._OnClicked)
48   Операция — ChildSlot [ Button ]
```

<a id="sym-1098940"></a>

## UE::Sequencer::SOutlinerColumnButton::GetImage

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.cpp, строка 55 · function

```
const FSlateBrush * UE::Sequencer::SOutlinerColumnButton::GetImage() const
```

AST · строки 55–62

```
57 Если (IsChecked.IsBound())
59   Возвращает IsChecked.Get() ? Image.Get() : UncheckedImage.Get()
61 Возвращает Image.Get()
```

<a id="sym-1098941"></a>

## UE::Sequencer::SOutlinerColumnButton::GetColorAndOpacity

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.cpp, строка 64 · function

```
FSlateColor UE::Sequencer::SOutlinerColumnButton::GetColorAndOpacity() const
```

AST · строки 64–77

```
66 Объявляет — const uint8 IntIsRowHovered = uint8(IsRowHovered.Get(false));
67 Объявляет — const uint8 IntIsButtonHovered = uint8(IsHovered()) << 1;
69 Объявляет — static constexpr FLinearColor Colors[] = { FLinearColor(1.f, 1.f, 1.f, 0.1f), // NoHover FLinearColor(1.f, 1.f, 1.f, 0.25f), // Row Hover FLinearColor(1.f, 1.f, 1.f, 0.25f), // Button Hover FLinearColor(1.f, 1.f, 1.f, 0.8f) // Both Hovered };
76 Возвращает Colors[IntIsRowHovered | IntIsButtonHovered]
```

<a id="sym-1098942"></a>

## UE::Sequencer::SOutlinerColumnButton::ToggleMenu

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.cpp, строка 79 · function

```
FReply UE::Sequencer::SOutlinerColumnButton::ToggleMenu()
```

AST · строки 79–83

```
81 Вызывает MenuAnchor->SetIsOpen(!MenuAnchor->IsOpen())
82 Возвращает FReply::Handled()
```

<a id="sym-1098943"></a>

## UE::Sequencer::SSoloColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 17 · function

```
void UE::Sequencer::SSoloColumnWidget::OnToggleOperationComplete()
```

Передаёт управление RefreshSequencerTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает RefreshSequencerTree()
```

<a id="sym-1098944"></a>

## UE::Sequencer::SSoloColumnWidget::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 23 · function

```
void UE::Sequencer::SSoloColumnWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 23–35

```
25 Вызывает SetToolTipText(LOCTEXT("SoloTooltip", "Solo this track and disable evaluation for all other tracks locally.\n\n" "*Not* saved with the asset, but saved in memory until editor restart"))
28 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
34 Записывает в WeakSoloStateCacheExtension значение CastViewModel<FSoloStateCacheExtension>(InParams.OutlinerExtension.AsModel()->GetSharedData())
```

<a id="sym-1098945"></a>

## UE::Sequencer::SSoloColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 37 · function

```
bool UE::Sequencer::SSoloColumnWidget::IsActive() const
```

AST · строки 37–45

```
39 Если (TViewModelPtr<FSoloStateCacheExtension> SoloStateCache = WeakSoloStateCacheExtension.Pin())
41   Возвращает EnumHasAnyFlags(SoloStateCache->GetCachedFlags(ModelID), ECachedSoloState::Soloed)
44 Возвращает false
```

<a id="sym-1098946"></a>

## UE::Sequencer::SSoloColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 47 · function

```
void UE::Sequencer::SSoloColumnWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 47–70

```
49 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
50 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
51 Если (!OutlinerItem || !Editor)
53   Завершает вызов без значения
56 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeSoloed", "Set Node Soloed"));
58 Если (OutlinerItem->GetSelectionState() == EOutlinerSelectionState::SelectedDirectly)
61   Перебор — for (TViewModelPtr<ISoloableExtension> Soloable : Editor->GetSelection()->GetOutlinerSelection()->Filter<ISoloableExtension>())
63     Вызывает Soloable->SetIsSoloed(bInIsActive)
66 Иначе
66   Если (TViewModelPtr<ISoloableExtension> Soloable = OutlinerItem.ImplicitCast())
68     Вызывает Soloable->SetIsSoloed(bInIsActive)
```

<a id="sym-1098947"></a>

## UE::Sequencer::SSoloColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 72 · function

```
bool UE::Sequencer::SSoloColumnWidget::IsChildActive() const
```

AST · строки 72–80

```
74 Если (TViewModelPtr<FSoloStateCacheExtension> SoloStateCache = WeakSoloStateCacheExtension.Pin())
76   Возвращает EnumHasAnyFlags(SoloStateCache->GetCachedFlags(ModelID), ECachedSoloState::PartiallySoloedChildren)
79 Возвращает false
```

<a id="sym-1098948"></a>

## UE::Sequencer::SSoloColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 82 · function

```
bool UE::Sequencer::SSoloColumnWidget::IsImplicitlyActive() const
```

AST · строки 82–90

```
84 Если (TViewModelPtr<FSoloStateCacheExtension> SoloStateCache = WeakSoloStateCacheExtension.Pin())
86   Возвращает EnumHasAnyFlags(SoloStateCache->GetCachedFlags(ModelID), ECachedSoloState::ImplicitlySoloedByParent)
89 Возвращает false
```

<a id="sym-1098949"></a>

## UE::Sequencer::SSoloColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.cpp, строка 92 · function

```
const FSlateBrush * UE::Sequencer::SSoloColumnWidget::GetActiveBrush() const
```

AST · строки 92–96

```
94 Объявляет — static const FName NAME_SoloedBrush = TEXT("Sequencer.Column.Solo");
95 Возвращает FAppStyle::Get().GetBrush(NAME_SoloedBrush)
```

<a id="sym-1098950"></a>

## UE::Sequencer::SSoloColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 19 · function

```
UE::Sequencer::SSoloColumnWidget::SLATE_BEGIN_ARGS(SSoloColumnWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1098951"></a>

## UE::Sequencer::SSoloColumnWidget::SLATE_END_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 20 · prototype

```
UE::Sequencer::SSoloColumnWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1098952"></a>

## UE::Sequencer::SSoloColumnWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 27 · prototype

```
void UE::Sequencer::SSoloColumnWidget::OnToggleOperationComplete()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098943)

Комментарий исходника

```
Refreshes the Sequencer Tree to show other outliner items as greyed out if they are not also soloed.
```

<a id="sym-1098953"></a>

## UE::Sequencer::SSoloColumnWidget::IsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 32 · prototype

```
bool UE::Sequencer::SSoloColumnWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098945)

Комментарий исходника

```
Returns whether or not this outliner item is soloed.
```

<a id="sym-1098954"></a>

## UE::Sequencer::SSoloColumnWidget::SetIsActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 35 · prototype

```
void UE::Sequencer::SSoloColumnWidget::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098946)

Комментарий исходника

```
Sets this item as soloed or not soloed. If selected, applies to all selected items.
```

<a id="sym-1098955"></a>

## UE::Sequencer::SSoloColumnWidget::IsChildActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 38 · prototype

```
bool UE::Sequencer::SSoloColumnWidget::IsChildActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098947)

Комментарий исходника

```
Returns whether or not a child of this item is soloed.
```

<a id="sym-1098956"></a>

## UE::Sequencer::SSoloColumnWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 41 · prototype

```
bool UE::Sequencer::SSoloColumnWidget::IsImplicitlyActive() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098948)

Комментарий исходника

```
Returns true if this item is implicitly active, but not directly active
```

<a id="sym-1098957"></a>

## UE::Sequencer::SSoloColumnWidget::GetActiveBrush

Source/Editor/SequencerCore/Private/MVVM/Views/OutlinerColumns/SSoloColumnWidget.h, строка 44 · prototype

```
const FSlateBrush * UE::Sequencer::SSoloColumnWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098949)

Комментарий исходника

```
Returns the brush to display when this item is pinned.
```

<a id="sym-1098958"></a>

## UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 12 · function

```
UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot(TSharedPtr<ITrackLaneWidget> InInterface,TWeakPtr<STrackLane> InOwningLane)
```

Границы Ctags · строки 12–15

```
15 Пустое тело функции.
```

<a id="sym-1098959"></a>

## UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 16 · function

```
UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot(TWeakPtr<ITrackLaneWidget> InWeakInterface,TWeakPtr<STrackLane> InOwningLane)
```

Границы Ctags · строки 16–19

```
19 Пустое тело функции.
```

<a id="sym-1098960"></a>

## UE::Sequencer::SCompoundTrackLaneView::SCompoundTrackLaneView

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 21 · function

```
UE::Sequencer::SCompoundTrackLaneView::SCompoundTrackLaneView()
```

AST · строки 21–24

```
22 Инициализирует — : Children(this)
23 Пустое тело функции.
```

<a id="sym-1098961"></a>

## UE::Sequencer::SCompoundTrackLaneView::~SCompoundTrackLaneView

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 26 · function

```
UE::Sequencer::SCompoundTrackLaneView::~SCompoundTrackLaneView()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1098962"></a>

## UE::Sequencer::SCompoundTrackLaneView::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 30 · function

```
void UE::Sequencer::SCompoundTrackLaneView::Construct(const FArguments & InArgs,TSharedPtr<ITrackLaneWidgetSpace> InTrackLaneWidgetSpace)
```

AST · строки 30–35

```
32 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
34 Записывает в WeakTrackLaneWidgetSpace значение InTrackLaneWidgetSpace
```

<a id="sym-1098963"></a>

## UE::Sequencer::SCompoundTrackLaneView::AddWeakWidget

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 37 · function

```
void UE::Sequencer::SCompoundTrackLaneView::AddWeakWidget(TSharedPtr<ITrackLaneWidget> InWidget,TWeakPtr<STrackLane> InOwningLane)
```

AST · строки 37–44

```
39 Объявляет — FSlot::FSlotArguments SlotArguments(MakeUnique<FSlot>(TWeakPtr<ITrackLaneWidget>(InWidget), InOwningLane));
40 Вызывает SlotArguments.AttachWidget( SNew(SWeakWidget).PossiblyNullContent(InWidget->AsWidget()) )
43 Вызывает Children.AddSlot(MoveTemp(SlotArguments))
```

<a id="sym-1098964"></a>

## UE::Sequencer::SCompoundTrackLaneView::AddStrongWidget

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 46 · function

```
void UE::Sequencer::SCompoundTrackLaneView::AddStrongWidget(TSharedPtr<ITrackLaneWidget> InWidget,TWeakPtr<STrackLane> InOwningLane)
```

AST · строки 46–51

```
48 Объявляет — FSlot::FSlotArguments SlotArguments(MakeUnique<FSlot>(InWidget, InOwningLane));
49 Вызывает SlotArguments.AttachWidget(InWidget->AsWidget())
50 Вызывает Children.AddSlot(MoveTemp(SlotArguments))
```

<a id="sym-1098965"></a>

## UE::Sequencer::SCompoundTrackLaneView::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 53 · function

```
void UE::Sequencer::SCompoundTrackLaneView::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 53–96

```
55 Объявляет — TSharedPtr<ITrackLaneWidgetSpace> WidgetSpace = WeakTrackLaneWidgetSpace.Pin();
56 Если (!WidgetSpace)
58   Завершает вызов без значения
61 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
63   Объявляет — const FSlot& Slot = Children[WidgetIndex];
64   Объявляет — TSharedRef<SWidget> Widget = Slot.GetWidget();
66   Объявляет — EVisibility WidgetVisibility = Widget->GetVisibility();
67   Если (ArrangedChildren.Accepts(WidgetVisibility))
69     Объявляет — TSharedPtr<ITrackLaneWidget> Interface = Slot.GetInterface();
70     Объявляет — TSharedPtr<STrackLane> TrackLane = Slot.WeakOwningLane.Pin();
72     Если (!Interface || !TrackLane)
74       Переходит к следующей итерации — continue;
77     Объявляет — FGeometry LaneGeometry = AllottedGeometry;
79     Если (TSharedPtr<STrackLane> ParentLane = TrackLane->GetParentLane())
82       Записывает в LaneGeometry значение AllottedGeometry.MakeChild( FVector2D(AllottedGeometry.GetLocalSize().X, TrackLane->GetDesiredSize().Y), FSlateLayoutTransform(FVector2D(0.f, TrackLane->GetVerticalPosition() - ParentLane->GetVerticalPosition())) )
88     Объявляет — FTrackLaneScreenAlignment ScreenAlignment = Interface->GetAlignment(*WidgetSpace, LaneGeometry);
89     Если (ScreenAlignment.IsVisible())
91       Объявляет — FArrangedWidget ArrangedWidget = ScreenAlignment.ArrangeWidget(Widget, LaneGeometry);
92       Вызывает ArrangedChildren.AddWidget(WidgetVisibility, ArrangedWidget)
```

<a id="sym-1098966"></a>

## UE::Sequencer::SCompoundTrackLaneView::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 98 · function

```
FVector2D UE::Sequencer::SCompoundTrackLaneView::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 10.f, 10.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FVector2D(10.f, 10.f)
```

<a id="sym-1098967"></a>

## UE::Sequencer::SCompoundTrackLaneView::GetChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 103 · function

```
FChildren * UE::Sequencer::SCompoundTrackLaneView::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 103–106

```
105 Возвращает &Children
```

<a id="sym-1098968"></a>

## UE::Sequencer::SCompoundTrackLaneView::OnPaint

Source/Editor/SequencerCore/Private/MVVM/Views/SCompoundTrackLaneView.cpp, строка 108 · function

```
int32 UE::Sequencer::SCompoundTrackLaneView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 108–112

```
110 Вызывает SPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
111 Возвращает LayerId
```

<a id="sym-1098969"></a>

## UE::Sequencer::SKeyNavigationButtons::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SKeyNavigationButtons.cpp, строка 31 · function

```
void UE::Sequencer::SKeyNavigationButtons::Construct(const FArguments & InArgs,const TSharedPtr<FViewModel> & InModel)
```

AST · строки 31–112

```
33 Записывает в WeakModel значение InModel
35 Объявляет — TAttribute<bool> IsHovered;
36 Если (TSharedPtr<IHoveredExtension> Hoverable = InModel->CastThisShared<IHoveredExtension>())
38   Записывает в IsHovered значение MakeAttributeSP(Hoverable.ToSharedRef(), &IHoveredExtension::IsHovered)
41 Записывает в GetNavigatableTimesEvent значение InArgs._GetNavigatableTimes
42 Записывает в AddKeyEvent значение InArgs._OnAddKey
43 Записывает в SetTimeEvent значение InArgs._OnSetTime
44 Записывает в TimeAttribute значение InArgs._Time
46 Объявляет — TSharedRef<SHorizontalBox> BoxPanel = SNew(SHorizontalBox);
48 Объявляет — const float CommonPadding = 4.f;
50 Если (EnumHasAnyFlags(InArgs._Buttons, EKeyNavigationButtons::PreviousKey))
52   Операция — BoxPanel->AddSlot() .VAlign(VAlign_Center) .Padding(CommonPadding, 0.f) .AutoWidth() [ SNew(SOutlinerColumnButton) .IsFocusable(false) .IsRowHovered(IsHovered) .ToolTipText(InArgs._PreviousKeyToolTip) .Image(FAppStyle::GetBrush("Sequencer.Outliner.PreviousKey")) .OnClicked(this, &SKeyNavigationButtons::OnPreviousKeyClicked) ]
66 Если (EnumHasAnyFlags(InArgs._Buttons, EKeyNavigationButtons::AddKey))
68   Операция — BoxPanel->AddSlot() .VAlign(VAlign_Center) .Padding(CommonPadding, 0.f) .AutoWidth() [ SNew(SOutlinerColumnButton) .IsFocusable(false) .IsRowHovered(IsHovered) .ToolTipText(InArgs._AddKeyToolTip) .Image(FAppStyle::GetBrush("Sequencer.Outliner.AddKey")) .OnClicked(this, &SKeyNavigationButtons::OnAddKeyClicked) ]
82 Если (EnumHasAnyFlags(InArgs._Buttons, EKeyNavigationButtons::NextKey))
84   Операция — BoxPanel->AddSlot() .VAlign(VAlign_Center) .Padding(CommonPadding, 0.f) .AutoWidth() [ SNew(SOutlinerColumnButton) .IsFocusable(false) .IsRowHovered(IsHovered) .ToolTipText(InArgs._NextKeyToolTip) .Image(FAppStyle::GetBrush("Sequencer.Outliner.NextKey")) .OnClicked(this, &SKeyNavigationButtons::OnNextKeyClicked) ]
98 Если (BoxPanel->NumSlots() > 0)
100   Объявляет — FMargin LeadingPadding = BoxPanel->GetSlot(0).GetPadding();
101   Обновляет LeadingPadding.Left операцией += с CommonPadding
102   Вызывает BoxPanel->GetSlot(0).SetPadding(LeadingPadding)
104   Объявляет — FMargin TrailingPadding = BoxPanel->GetSlot(BoxPanel->NumSlots()-1).GetPadding();
105   Обновляет TrailingPadding.Right операцией += с CommonPadding
106   Вызывает BoxPanel->GetSlot(BoxPanel->NumSlots()-1).SetPadding(TrailingPadding)
108 Операция — ChildSlot [ BoxPanel ]
```

<a id="sym-1098970"></a>

## UE::Sequencer::SKeyNavigationButtons::OnPreviousKeyClicked

Source/Editor/SequencerCore/Private/MVVM/Views/SKeyNavigationButtons.cpp, строка 114 · function

```
FReply UE::Sequencer::SKeyNavigationButtons::OnPreviousKeyClicked()
```

AST · строки 114–148

```
116 Объявляет — FFrameTime ClosestPreviousKeyDistance = FFrameTime(TNumericLimits<int32>::Max(), 0.99999f);
117 Объявляет — FFrameTime CurrentTime = TimeAttribute.Get();
118 Объявляет — TOptional<FFrameTime> PreviousTime;
120 Объявляет — TArray<FFrameNumber> AllTimes;
121 Вызывает GetNavigatableTimesEvent.ExecuteIfBound(AllTimes)
122 Если (AllTimes.IsEmpty())
124   Возвращает FReply::Handled()
127 Перебор — for (FFrameNumber Time : AllTimes)
129   Если (Time < CurrentTime && CurrentTime - Time < ClosestPreviousKeyDistance)
131     Записывает в PreviousTime значение Time
132     Записывает в ClosestPreviousKeyDistance значение CurrentTime - Time
136 Если (!PreviousTime.IsSet() && AllTimes.Num() > 0)
138   Вызывает AllTimes.Sort()
140   Записывает в PreviousTime значение AllTimes.Last()
143 Если (PreviousTime.IsSet())
145   Вызывает SetTimeEvent.ExecuteIfBound(PreviousTime.GetValue())
147 Возвращает FReply::Handled()
```

<a id="sym-1098971"></a>

## UE::Sequencer::SKeyNavigationButtons::OnNextKeyClicked

Source/Editor/SequencerCore/Private/MVVM/Views/SKeyNavigationButtons.cpp, строка 150 · function

```
FReply UE::Sequencer::SKeyNavigationButtons::OnNextKeyClicked()
```

AST · строки 150–185

```
152 Объявляет — FFrameTime ClosestNextKeyDistance = FFrameTime(TNumericLimits<int32>::Max(), 0.99999f);
153 Объявляет — FFrameTime CurrentTime = TimeAttribute.Get();
154 Объявляет — TOptional<FFrameTime> NextTime;
156 Объявляет — TArray<FFrameNumber> AllTimes;
157 Вызывает GetNavigatableTimesEvent.ExecuteIfBound(AllTimes)
158 Если (AllTimes.IsEmpty())
160   Возвращает FReply::Handled()
163 Перебор — for (FFrameNumber Time : AllTimes)
165   Если (Time > CurrentTime && Time - CurrentTime < ClosestNextKeyDistance)
167     Записывает в NextTime значение Time
168     Записывает в ClosestNextKeyDistance значение Time - CurrentTime
172 Если (!NextTime.IsSet() && AllTimes.Num() > 0)
174   Вызывает AllTimes.Sort()
176   Записывает в NextTime значение AllTimes[0]
179 Если (NextTime.IsSet())
181   Вызывает SetTimeEvent.ExecuteIfBound(NextTime.GetValue())
184 Возвращает FReply::Handled()
```

<a id="sym-1098972"></a>

## UE::Sequencer::SKeyNavigationButtons::OnAddKeyClicked

Source/Editor/SequencerCore/Private/MVVM/Views/SKeyNavigationButtons.cpp, строка 187 · function

```
FReply UE::Sequencer::SKeyNavigationButtons::OnAddKeyClicked()
```

AST · строки 187–196

```
189 Если (TSharedPtr<FViewModel> DataModel = WeakModel.Pin())
191   Объявляет — FFrameTime CurrentTime = TimeAttribute.Get();
192   Вызывает AddKeyEvent.ExecuteIfBound(CurrentTime, DataModel)
195 Возвращает FReply::Handled()
```

<a id="sym-1098973"></a>

## UE::Sequencer::SOutlinerItemViewBase::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 53 · function

```
void UE::Sequencer::SOutlinerItemViewBase::Construct(const FArguments & InArgs,TWeakViewModelPtr<IOutlinerExtension> InWeakExtension,TWeakPtr<FEditorViewModel> InWeakEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

AST · строки 53–241

```
59 Записывает в WeakOutlinerExtension значение InWeakExtension
60 Записывает в WeakRenameExtension значение InWeakExtension.ImplicitPin()
61 Записывает в WeakEditor значение InWeakEditor
63 Записывает в ItemStyle значение InArgs._ItemStyle
64 Записывает в IsReadOnlyAttribute значение InArgs._IsReadOnly
65 Записывает в IsRowSelectedAttribute значение MakeAttributeSP(&InTableRow.Get(), &ISequencerTreeViewRow::IsItemSelected)
67 Если (!IsReadOnlyAttribute.IsSet())
69   Записывает в IsReadOnlyAttribute значение MakeAttributeSP(InWeakEditor.Pin().ToSharedRef(), &FEditorViewModel::IsReadOnly)
72 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerExtension = WeakOutlinerExtension.Pin();
73 Вызывает checkf(OutlinerExtension, TEXT("Attempting to create an outliner node from a null model"))
75 Если (ItemStyle == EOutlinerItemViewBaseStyle::ContainerHeader)
77   Записывает в ExpandedBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.TopLevelBorder_Expanded" )
78   Записывает в CollapsedBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.TopLevelBorder_Collapsed" )
80 Иначе
82   Записывает в ExpandedBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.DefaultBorder" )
83   Записывает в CollapsedBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.DefaultBorder" )
86 Объявляет — FMargin InnerNodePadding;
87 Если (ItemStyle == EOutlinerItemViewBaseStyle::InsideContainer)
89   Записывает в InnerBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.TopLevelBorder_Expanded" )
90   Записывает в InnerNodePadding значение FMargin(0.f, 1.f)
92 Иначе
94   Записывает в InnerBackgroundBrush значение FAppStyle::GetBrush( "Sequencer.AnimationOutliner.TransparentBorder" )
95   Записывает в InnerNodePadding значение FMargin(0.f)
98 Записывает в TableRowStyle значение &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("Sequencer.Outliner.Row")
100 Объявляет — TSharedPtr<SWidget> LabelContent;
102 Если (TViewModelPtr<IRenameableExtension> Renameable = WeakRenameExtension.Pin())
104   Объявляет — TSharedRef<SInlineEditableTextBlock> EditableLabel = SNew(SInlineEditableTextBlock) .IsReadOnly(this, &SOutlinerItemViewBase::IsNodeLabelReadOnly) .Font(this, &SOutlinerItemViewBase::GetLabelFont) .Text(this, &SOutlinerItemViewBase::GetLabel) .ToolTipText(this, &SOutlinerItemViewBase::GetLabelToolTipText) .ColorAndOpacity(this, &SOutlinerItemViewBase::GetLabelColor) .OnVerifyTextChanged(this, &SOutlinerItemViewBase::IsRenameValid) .OnTextCommitted(this, &SOutlinerItemViewBase::OnNodeLabelTextCommitted) .Clipping(EWidgetClipping::ClipToBounds) .IsSelected(FIsSelected::CreateSP(&InTableRow.Get(), &ISequencerTreeViewRow::IsSelectedExclusively));
115   Вызывает Renameable->OnRenameRequested().AddSP(EditableLabel, &SInlineEditableTextBlock::EnterEditingMode)
116   Записывает в LabelContent значение EditableLabel
118 Иначе
120   Записывает в LabelContent значение SNew(STextBlock) .Font(this, &SOutlinerItemViewBase::GetLabelFont) .Text(this, &SOutlinerItemViewBase::GetLabel) .ToolTipText(this, &SOutlinerItemViewBase::GetLabelToolTipText) .ColorAndOpacity(this, &SOutlinerItemViewBase::GetLabelColor) .Clipping(EWidgetClipping::ClipToBounds)
128 Если (InArgs._AdditionalLabelContent.Widget != SNullWidget::NullWidget)
130   Записывает в LabelContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 5.f, 0.f)) [ LabelContent.ToSharedRef() ] + SHorizontalBox::Slot() [ InArgs._AdditionalLabelContent.Widget ]
144   Вызывает LabelContent->SetClipping(EWidgetClipping::ClipToBounds)
147 Вызывает SetForegroundColor(MakeAttributeSP(this, &SOutlinerItemViewBase::GetForegroundBasedOnSelection))
149 Объявляет — static float IndentAmount = 10.f;
151 Объявляет — TSharedRef<SWidget> FinalWidget = SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew(SBox) .HeightOverride(this, &SOutlinerItemViewBase::GetHeight) [ SNew( SHorizontalBox ) // Expand track lanes button + SHorizontalBox::Slot() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) .VAlign( VAlign_Center ) .AutoWidth() [ SNew(SExpanderArrow, InTableRow) .IndentAmount(IndentAmount) ] + SHorizontalBox::Slot() .Padding( InnerNodePadding ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Sequencer.AnimationOutliner.TopLevelBorder_Collapsed" ) ) .BorderBackgroundColor( this, &SOutlinerItemViewBase::GetNodeInnerBackgroundTint ) .Padding( FMargin(0) ) [ SNew( SHorizontalBox ) // Icon + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(this, &SOutlinerItemViewBase::GetIconBrush) .ColorAndOpacity(this, &SOutlinerItemViewBase::GetIconTint) ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SImage) .Image(this, &SOutlinerItemViewBase::GetIconOverlayBrush) ] + SOverlay::Slot() [ SNew(SSpacer) .Visibility(EVisibility::Visible) .ToolTipText(this, &SOutlinerItemViewBase::GetIconToolTipText) ] ] // Label Slot + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ LabelContent.ToSharedRef() ] // Arbitrary customization slot + SHorizontalBox::Slot() .AutoWidth() [ InArgs._CustomContent.Widget ] ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ InArgs._RightGutterContent.Widget ];
237 Операция — ChildSlot [ FinalWidget ]
```

<a id="sym-1098974"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabel

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 243 · function

```
FText UE::Sequencer::SOutlinerItemViewBase::GetLabel() const
```

AST · строки 243–247

```
245 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
246 Возвращает Outliner ? Outliner->GetLabel() : FText()
```

<a id="sym-1098975"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelColor

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 249 · function

```
FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetLabelColor() const
```

AST · строки 249–253

```
251 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
252 Возвращает Outliner ? Outliner->GetLabelColor() : (IsDimmed() ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground())
```

<a id="sym-1098976"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelFont

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 255 · function

```
FSlateFontInfo UE::Sequencer::SOutlinerItemViewBase::GetLabelFont() const
```

AST · строки 255–262

```
257 Если (TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin())
259   Возвращает Outliner->GetLabelFont()
261 Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")
```

<a id="sym-1098977"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelToolTipText

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 264 · function

```
FText UE::Sequencer::SOutlinerItemViewBase::GetLabelToolTipText() const
```

AST · строки 264–268

```
266 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
267 Возвращает Outliner ? Outliner->GetLabelToolTipText() : FText()
```

<a id="sym-1098978"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsRenameValid

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 270 · function

```
bool UE::Sequencer::SOutlinerItemViewBase::IsRenameValid(const FText & NewName,FText & OutErrorMessage) const
```

AST · строки 270–281

```
273 Объявляет — TViewModelPtr<IRenameableExtension> Renamable = WeakRenameExtension.Pin();
274 Если (Renamable)
276   Возвращает Renamable->IsRenameValid(NewName, OutErrorMessage)
279 Записывает в OutErrorMessage значение LOCTEXT("NotRenameable", "Item is not renamable")
280 Возвращает false
```

<a id="sym-1098979"></a>

## UE::Sequencer::SOutlinerItemViewBase::OnNodeLabelTextCommitted

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 283 · function

```
void UE::Sequencer::SOutlinerItemViewBase::OnNodeLabelTextCommitted(const FText & NewLabel,ETextCommit::Type CommitType)
```

AST · строки 283–290

```
285 Объявляет — TViewModelPtr<IRenameableExtension> Renamable = WeakRenameExtension.Pin();
286 Если (Renamable)
288   Вызывает Renamable->Rename(NewLabel)
```

<a id="sym-1098980"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconBrush

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 292 · function

```
const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetIconBrush() const
```

AST · строки 292–296

```
294 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
295 Возвращает Outliner ? Outliner->GetIconBrush() : nullptr
```

<a id="sym-1098981"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconTint

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 298 · function

```
FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetIconTint() const
```

AST · строки 298–302

```
300 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
301 Возвращает Outliner ? Outliner->GetIconTint() : GetLabelColor()
```

<a id="sym-1098982"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconOverlayBrush

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 304 · function

```
const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetIconOverlayBrush() const
```

AST · строки 304–308

```
306 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
307 Возвращает Outliner ? Outliner->GetIconOverlayBrush() : nullptr
```

<a id="sym-1098983"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconToolTipText

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 310 · function

```
FText UE::Sequencer::SOutlinerItemViewBase::GetIconToolTipText() const
```

AST · строки 310–314

```
312 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
313 Возвращает Outliner ? Outliner->GetIconToolTipText() : FText()
```

<a id="sym-1098984"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsNodeLabelReadOnly

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 316 · function

```
bool UE::Sequencer::SOutlinerItemViewBase::IsNodeLabelReadOnly() const
```

AST · строки 316–323

```
318 Объявляет — const bool bIsReadOnly = IsReadOnlyAttribute.Get();
319 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
320 Объявляет — TViewModelPtr<IRenameableExtension> Renamable = WeakRenameExtension.Pin();
322 Возвращает bIsReadOnly || !Editor || Editor->IsReadOnly() || !Renamable || !Renamable->CanRename()
```

<a id="sym-1098985"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsDimmed

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 325 · function

```
bool UE::Sequencer::SOutlinerItemViewBase::IsDimmed() const
```

AST · строки 325–361

```
327 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
328 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
329 Если (!Outliner || !Editor)
331   Возвращает true
334 Если (Editor->IsReadOnly())
336   Возвращает true
341 Объявляет — TViewModelPtr<IDimmableExtension> Dimmable = Outliner.ImplicitCast();
342 Если (Dimmable)
344   Возвращает Dimmable->IsDimmed()
347 Объявляет — const TViewModelPtr<IDeactivatableExtension> Deactivatable = Outliner.ImplicitCast();
348 Если (Deactivatable && Deactivatable->IsDeactivated())
350   Возвращает true
354 Объявляет — TViewModelPtr<IMutableExtension> Mutable = Outliner.ImplicitCast();
355 Если (Mutable && Mutable->IsMuted())
357   Возвращает true
360 Возвращает false
```

<a id="sym-1098986"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetHeight

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 363 · function

```
FOptionalSize UE::Sequencer::SOutlinerItemViewBase::GetHeight() const
```

AST · строки 363–370

```
365 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
367 Возвращает Outliner ? Outliner->GetOutlinerSizing().GetTotalHeight() : 10.f
```

<a id="sym-1098987"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetNodeBorderImage

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 372 · function

```
const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetNodeBorderImage() const
```

AST · строки 372–378

```
374 Объявляет — TSharedPtr<FViewModel> DataModel = WeakOutlinerExtension.Pin().AsModel();
375 Объявляет — const bool bHasChildren = DataModel.IsValid() && (bool)DataModel->GetDescendantsOfType<IOutlinerExtension>();
377 Возвращает bHasChildren ? ExpandedBackgroundBrush : CollapsedBackgroundBrush
```

<a id="sym-1098988"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetNodeInnerBackgroundTint

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 380 · function

```
FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetNodeInnerBackgroundTint() const
```

AST · строки 380–408

```
382 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
383 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
384 Если (OutlinerItem && ItemStyle == EOutlinerItemViewBaseStyle::InsideContainer)
386   Объявляет — EOutlinerSelectionState SelectionState = OutlinerItem->GetSelectionState();
387   Если (EnumHasAnyFlags(SelectionState, EOutlinerSelectionState::SelectedDirectly))
389     Возвращает FStyleColors::Select
391   Иначе
391     Если (EnumHasAnyFlags(SelectionState, EOutlinerSelectionState::HasSelectedKeys | EOutlinerSelectionState::HasSelectedTrackAreaItems))
393       Возвращает FStyleColors::Header
395     Иначе
395       Если (Editor->GetOutliner()->GetHoveredItem() == OutlinerItem)
397         Возвращает FLinearColor( FColor( 52, 52, 52, 255 ) )
399       Иначе
401         Возвращает FLinearColor( FColor( 48, 48, 48, 255 ) )
404 Иначе
406   Возвращает FLinearColor( 0.f, 0.f, 0.f, 0.f )
```

<a id="sym-1098989"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetForegroundBasedOnSelection

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerItemViewBase.cpp, строка 410 · function

```
FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetForegroundBasedOnSelection() const
```

AST · строки 410–413

```
412 Возвращает IsRowSelectedAttribute.Get() ? TableRowStyle->SelectedTextColor : TableRowStyle->TextColor
```

<a id="sym-1098990"></a>

## UE::Sequencer::SOutlinerView::SOutlinerView

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 61 · function

```
UE::Sequencer::SOutlinerView::SOutlinerView()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1098991"></a>

## UE::Sequencer::SOutlinerView::~SOutlinerView

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 64 · function

```
UE::Sequencer::SOutlinerView::~SOutlinerView()
```

AST · строки 64–68

```
66 Вызывает TrackArea.Reset()
67 Вызывает PinnedTreeViews.Empty()
```

<a id="sym-1098992"></a>

## UE::Sequencer::SOutlinerView::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 70 · function

```
void UE::Sequencer::SOutlinerView::Construct(const FArguments & InArgs,TWeakPtr<FOutlinerViewModel> InWeakOutliner,const TSharedRef<STrackAreaView> & InTrackArea)
```

AST · строки 70–121

```
72 Записывает в WeakOutliner значение InWeakOutliner
73 Записывает в TrackArea значение InTrackArea
74 Записывает в bUpdatingTreeSelection значение false
75 Записывает в bRightMouseButtonDown значение false
76 Записывает в bShowPinnedNodes значение false
77 Записывает в bSelectionChangesPending значение false
78 Записывает в bRefreshPhysicalGeometry значение false
80 Записывает в Selection значение InArgs._Selection
82 Если (Selection)
84   Объявляет — TSharedPtr<FOutlinerSelection> OutlinerSelection = Selection->GetOutlinerSelection();
85   Если (OutlinerSelection)
87     Вызывает OutlinerSelection->OnChanged.AddSP(this, &SOutlinerView::UpdateViewSelectionFromModel)
91 Записывает в ColumnMetaData значение MakeShared<FOutlinerHeaderRowWidgetMetaData>()
93 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) .AddMetaData(ColumnMetaData.ToSharedRef())
97 Вызывает UpdateOutlinerColumns()
99 Вызывает WeakOutliner.Pin()->OnRefreshed.AddSP(this, &SOutlinerView::Refresh)
101 Вызывает STreeView::Construct ( STreeView::FArguments() .TreeItemsSource(&RootNodes) .OnItemToString_Debug(this, &SOutlinerView::OnItemToString_Debug) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SOutlinerView::OnGenerateRow) .OnGetChildren(this, &SOutlinerView::OnGetChildren) .HeaderRow(HeaderRow) .ExternalScrollbar(InArgs._ExternalScrollbar) .OnExpansionChanged(this, &SOutlinerView::OnExpansionChanged) .OnTreeViewScrolled(this, &SOutlinerView::HandleTableViewScrolled) .AllowOverscroll(EAllowOverscroll::No) .OnContextMenuOpening( this, &SOutlinerView::OnContextMenuOpening ) .OnSetExpansionRecursive(this, &SOutlinerView::SetItemExpansionRecursive) .HighlightParentNodesForSelection(true) .AllowInvisibleItemSelection(true) //without this we deselect everything when we filter or we collapse, etc.. )
120 Вызывает UpdateViewSelectionFromModel()
```

<a id="sym-1098993"></a>

## UE::Sequencer::SOutlinerView::Tick

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 123 · function

```
void UE::Sequencer::SOutlinerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 123–147

```
125 Объявляет — const bool bWasPendingRefresh = IsPendingRefresh();
127 Вызывает STreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
129 Если (!FSlateApplication::Get().AnyMenusVisible())
131   Записывает в DelayedEventSuppressor значение nullptr
134 Если (bWasPendingRefresh || bRefreshPhysicalGeometry)
136   Вызывает UpdatePhysicalGeometry(true)
137   Записывает в bRefreshPhysicalGeometry значение false
140 Если (bWasPendingRefresh && TrackArea)
145   Вызывает TrackArea->PurgeDeadTrackSlots()
```

<a id="sym-1098994"></a>

## UE::Sequencer::SOutlinerView::GetOutlinerModel

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 149 · function

```
TSharedPtr<FOutlinerViewModel> UE::Sequencer::SOutlinerView::GetOutlinerModel() const
```

Возвращает результат WeakOutliner.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает WeakOutliner.Pin()
```

<a id="sym-1098995"></a>

## UE::Sequencer::SOutlinerView::OnItemToString_Debug

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 154 · function

```
FString UE::Sequencer::SOutlinerView::OnItemToString_Debug(TWeakViewModelPtr<IOutlinerExtension> InWeakModel)
```

AST · строки 154–158

```
156 Объявляет — TViewModelPtr<IOutlinerExtension> Model = InWeakModel.ImplicitPin();
157 Возвращает Model ? Model->GetLabel().ToString() : FString()
```

<a id="sym-1098996"></a>

## UE::Sequencer::SOutlinerView::OnPaint

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 160 · function

```
int32 UE::Sequencer::SOutlinerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат STreeView::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает STreeView::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1098997"></a>

## UE::Sequencer::SOutlinerView::OnDragRow

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 165 · function

```
FReply UE::Sequencer::SOutlinerView::OnDragRow(const FGeometry &,const FPointerEvent &,TSharedRef<SOutlinerViewRow> InRow)
```

AST · строки 165–197

```
167 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
168 Если (!Outliner)
170   Возвращает FReply::Unhandled()
173 Объявляет — TArray<TWeakViewModelPtr<IOutlinerExtension>> WeakSelectedItems = GetSelectedItems();
174 Если (WeakSelectedItems.Num() > 0)
176   Цикл — for (int32 Index = WeakSelectedItems.Num()-1; Index >= 0; --Index)
178     Объявляет — TSharedPtr<IDraggableOutlinerExtension> Draggable = WeakSelectedItems[Index].ImplicitPin();
179     Если (!Draggable || !Draggable->CanDrag())
182       Вызывает WeakSelectedItems.RemoveAtSwap(Index, EAllowShrinking::No)
187   Если (WeakSelectedItems.Num() == 0)
189     Возвращает FReply::Unhandled()
192   Объявляет — TSharedRef<FDragDropOperation> DragDropOp = Outliner->InitiateDrag( MoveTemp(WeakSelectedItems) );
193   Возвращает FReply::Handled().BeginDragDrop( DragDropOp )
196 Возвращает FReply::Unhandled()
```

<a id="sym-1098998"></a>

## UE::Sequencer::SOutlinerView::ReportChildRowGeometry

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 199 · function

```
void UE::Sequencer::SOutlinerView::ReportChildRowGeometry(const TViewModelPtr<IOutlinerExtension> & InNode,const FGeometry & InGeometry)
```

AST · строки 199–207

```
201 Объявляет — FCachedGeometry* PhysicalNode = PhysicalNodes.FindByPredicate( [InNode](FCachedGeometry& Item) { return Item.WeakItem.Pin() == InNode; });
203 Если (PhysicalNode)
205   Записывает в PhysicalNode->PhysicalHeight значение InGeometry.Size.Y
```

<a id="sym-1098999"></a>

## UE::Sequencer::SOutlinerView::ReportChildRowGeometry::__anon3e4184cb0102

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 202 · function

```
UE::Sequencer::SOutlinerView::ReportChildRowGeometry::__anon3e4184cb0102(FCachedGeometry& Item)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — [InNode]
202 Возвращает Item.WeakItem.Pin() == InNode
```

<a id="sym-1099000"></a>

## UE::Sequencer::SOutlinerView::GetVisibleItems

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 209 · function

```
void UE::Sequencer::SOutlinerView::GetVisibleItems(TArray<TViewModelPtr<IOutlinerExtension>> & OutItems) const
```

AST · строки 209–219

```
211 Вызывает OutItems.Reserve(OutItems.Num() + PhysicalNodes.Num())
212 Перебор — for (const FCachedGeometry& CachedGeometry : PhysicalNodes)
214   Если (TViewModelPtr<IOutlinerExtension> Item = CachedGeometry.WeakItem.Pin())
216     Вызывает OutItems.Add(Item)
```

