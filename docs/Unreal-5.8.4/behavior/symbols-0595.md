# Записи 594001–595000

[По модулям](README.md) · [Предыдущий том](symbols-0594.md) · [Следующий том](symbols-0596.md)

<a id="sym-594001"></a>

## UAudioModulationStatics::GetModulatorsFromDestination

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 420 · prototype

```
UE_API TSet<USoundModulatorBase * > UAudioModulationStatics::GetModulatorsFromDestination(const FSoundModulationDestinationSettings & Destination)
```

[Разбор связанной реализации](symbols-0594.md#sym-593290)

<a id="sym-594002"></a>

## UAudioModulationStyle::GetModulationGeneratorColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStyle.h, строка 17 · function

```
const FColor UAudioModulationStyle::GetModulationGeneratorColor()
```

Возвращает результат FColor с аргументами 204, 51, 153. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FColor(204, 51, 153)
```

<a id="sym-594003"></a>

## UAudioModulationStyle::GetControlBusColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStyle.h, строка 20 · function

```
const FColor UAudioModulationStyle::GetControlBusColor()
```

Возвращает результат FColor с аргументами 255, 51, 153. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FColor(255, 51, 153)
```

<a id="sym-594004"></a>

## UAudioModulationStyle::GetControlBusMixColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStyle.h, строка 23 · function

```
const FColor UAudioModulationStyle::GetControlBusMixColor()
```

Возвращает результат FColor с аргументами 255, 153, 153. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FColor(255, 153, 153)
```

<a id="sym-594005"></a>

## UAudioModulationStyle::GetPatchColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStyle.h, строка 26 · function

```
const FColor UAudioModulationStyle::GetPatchColor()
```

Возвращает результат FColor с аргументами 255, 204, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FColor(255, 204, 255)
```

<a id="sym-594006"></a>

## UAudioModulationStyle::GetParameterColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStyle.h, строка 29 · function

```
const FColor UAudioModulationStyle::GetParameterColor()
```

Возвращает результат FColor с аргументами 255, 102, 153. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FColor(255, 102, 153)
```

<a id="sym-594007"></a>

## UAudioModulationSubsystem::UAudioModulationSubsystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 20 · prototype

```
UAudioModulationSubsystem::UAudioModulationSubsystem()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594008"></a>

## UAudioModulationSubsystem::~UAudioModulationSubsystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 21 · prototype

```
UAudioModulationSubsystem::~UAudioModulationSubsystem()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594009"></a>

## UAudioModulationSubsystem::ShouldCreateSubsystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 24 · prototype

```
UE_API bool UAudioModulationSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593297)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-594010"></a>

## UAudioModulationSubsystem::Deinitialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 25 · prototype

```
UE_API void UAudioModulationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0594.md#sym-593298)

<a id="sym-594011"></a>

## UAudioModulationSubsystem::SetModulationParameterClampOverride

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 29 · prototype

```
void UAudioModulationSubsystem::SetModulationParameterClampOverride(const FString & ParameterName,bool bClamp) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593299)

Комментарий исходника

```
Modulation Parameter Overrides
```

<a id="sym-594012"></a>

## UAudioModulationSubsystem::ClearModulationParameterClampOverride

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 30 · prototype

```
void UAudioModulationSubsystem::ClearModulationParameterClampOverride(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593300)

<a id="sym-594013"></a>

## UAudioModulationSubsystem::ClearAllModulationParameterClampOverrides

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSubsystem.h, строка 31 · prototype

```
void UAudioModulationSubsystem::ClearAllModulationParameterClampOverrides() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593301)

<a id="sym-594014"></a>

## FSoundModulationADEnvelopeParams::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationADEnvelope.h, строка 16 · prototype

```
FSoundModulationADEnvelopeParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594015"></a>

## USoundModulationGeneratorADEnvelope::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationADEnvelope.h, строка 53 · prototype

```
AudioModulation::FGeneratorPtr USoundModulationGeneratorADEnvelope::CreateInstance() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593497)

<a id="sym-594016"></a>

## FEnvelopeFollowerGeneratorParams::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationEnvelopeFollower.h, строка 28 · prototype

```
FEnvelopeFollowerGeneratorParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594017"></a>

## USoundModulationGeneratorEnvelopeFollower::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationEnvelopeFollower.h, строка 64 · prototype

```
UE_API AudioModulation::FGeneratorPtr USoundModulationGeneratorEnvelopeFollower::CreateInstance() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593513)

<a id="sym-594018"></a>

## FSoundModulationLFOParams::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationLFO.h, строка 32 · prototype

```
FSoundModulationLFOParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594019"></a>

## USoundModulationGeneratorLFO::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/Generators/SoundModulationLFO.h, строка 81 · prototype

```
AudioModulation::FGeneratorPtr USoundModulationGeneratorLFO::CreateInstance() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593527)

<a id="sym-594020"></a>

## AudioModulation::FControlBusMixDebugInfo::operator ==

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 37 · function

```
bool AudioModulation::FControlBusMixDebugInfo::operator ==(const FControlBusMixDebugInfo & Other) const
```

AST · строки 37–40

```
39 Возвращает this->Id == Other.Id && this->Name == Other.Name
```

<a id="sym-594021"></a>

## AudioModulation::GetTypeHash

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 43 · function

```
uint32 AudioModulation::GetTypeHash(const FControlBusMixDebugInfo & DebugInfo)
```

AST · строки 43–46

```
45 Возвращает HashCombine(GetTypeHash(DebugInfo.Name), DebugInfo.Id)
```

<a id="sym-594022"></a>

## AudioModulation::FControlBusDebugInfo::operator ==

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 59 · function

```
bool AudioModulation::FControlBusDebugInfo::operator ==(const FControlBusDebugInfo & Other) const
```

AST · строки 59–62

```
61 Возвращает this->Id == Other.Id && this->Name == Other.Name
```

<a id="sym-594023"></a>

## AudioModulation::GetTypeHash

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 65 · function

```
uint32 AudioModulation::GetTypeHash(const FControlBusDebugInfo & DebugInfo)
```

AST · строки 65–68

```
67 Возвращает HashCombine(GetTypeHash(DebugInfo.Name), DebugInfo.Id)
```

<a id="sym-594024"></a>

## AudioModulation::IDebugDataProvider::GetAssociatedDeviceID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 74 · prototype

```
Audio::FDeviceId AudioModulation::IDebugDataProvider::GetAssociatedDeviceID()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594025"></a>

## AudioModulation::IDebugDataProvider::GetControlBusDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 75 · prototype

```
UE_API void AudioModulation::IDebugDataProvider::GetControlBusDebugInfo(TArray<FControlBusDebugInfo> & OutDebugInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593528)

<a id="sym-594026"></a>

## AudioModulation::IDebugDataProvider::GetControlBusMixDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/IAudioModulationDebugDataProvider.h, строка 76 · prototype

```
UE_API void AudioModulation::IDebugDataProvider::GetControlBusMixDebugInfo(TArray<FControlBusMixDebugInfo> & OutDebugInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593529)

<a id="sym-594027"></a>

## UMovieSceneAudioControlBusMixSection::CacheChannelProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixSection.h, строка 24 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAudioControlBusMixSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593552)

<a id="sym-594028"></a>

## UMovieSceneAudioControlBusMixSection::ImportEntityImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixSection.h, строка 25 · prototype

```
void UMovieSceneAudioControlBusMixSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0594.md#sym-593553)

<a id="sym-594029"></a>

## UMovieSceneAudioControlBusMixSection::SetMixBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixSection.h, строка 27 · prototype

```
void UMovieSceneAudioControlBusMixSection::SetMixBus(USoundControlBusMix * NewMixBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593554)

<a id="sym-594030"></a>

## UMovieSceneAudioControlBusMixTrack::AddNewControlBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 20 · prototype

```
UMovieSceneSection * UMovieSceneAudioControlBusMixTrack::AddNewControlBusMix(USoundControlBusMix * BusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593577)

<a id="sym-594031"></a>

## UMovieSceneAudioControlBusMixTrack::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 24 · prototype

```
bool UMovieSceneAudioControlBusMixTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593578)

<a id="sym-594032"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveAllAnimationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 25 · prototype

```
void UMovieSceneAudioControlBusMixTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0594.md#sym-593579)

<a id="sym-594033"></a>

## UMovieSceneAudioControlBusMixTrack::HasSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 26 · prototype

```
bool UMovieSceneAudioControlBusMixTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593580)

<a id="sym-594034"></a>

## UMovieSceneAudioControlBusMixTrack::AddSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 27 · prototype

```
void UMovieSceneAudioControlBusMixTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0594.md#sym-593581)

<a id="sym-594035"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 28 · prototype

```
void UMovieSceneAudioControlBusMixTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0594.md#sym-593582)

<a id="sym-594036"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveSectionAt

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 29 · prototype

```
void UMovieSceneAudioControlBusMixTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0594.md#sym-593583)

<a id="sym-594037"></a>

## UMovieSceneAudioControlBusMixTrack::IsEmpty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 30 · prototype

```
bool UMovieSceneAudioControlBusMixTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593584)

<a id="sym-594038"></a>

## UMovieSceneAudioControlBusMixTrack::GetAllSections

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 31 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioControlBusMixTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593585)

<a id="sym-594039"></a>

## UMovieSceneAudioControlBusMixTrack::SupportsMultipleRows

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 32 · prototype

```
bool UMovieSceneAudioControlBusMixTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593586)

<a id="sym-594040"></a>

## UMovieSceneAudioControlBusMixTrack::CreateNewSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 33 · prototype

```
UMovieSceneSection * UMovieSceneAudioControlBusMixTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0594.md#sym-593587)

<a id="sym-594041"></a>

## UMovieSceneAudioControlBusMixTrack::GetCompatibleUserDecorationsImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 35 · prototype

```
void UMovieSceneAudioControlBusMixTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593588)

<a id="sym-594042"></a>

## UMovieSceneAudioControlBusMixTrack::GetDefaultDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 38 · prototype

```
FText UMovieSceneAudioControlBusMixTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593589)

<a id="sym-594043"></a>

## UMovieSceneAudioControlBusMixTrack::PostLoad

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusMixTrack.h, строка 45 · prototype

```
void UMovieSceneAudioControlBusMixTrack::PostLoad()
```

[Разбор связанной реализации](symbols-0594.md#sym-593590)

<a id="sym-594044"></a>

## UMovieSceneAudioControlBusSection::CacheChannelProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusSection.h, строка 24 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAudioControlBusSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593592)

<a id="sym-594045"></a>

## UMovieSceneAudioControlBusSection::ImportEntityImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusSection.h, строка 25 · prototype

```
void UMovieSceneAudioControlBusSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0594.md#sym-593593)

<a id="sym-594046"></a>

## UMovieSceneAudioControlBusSection::SetBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusSection.h, строка 28 · prototype

```
void UMovieSceneAudioControlBusSection::SetBus(USoundControlBus * NewBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593594)

<a id="sym-594047"></a>

## UMovieSceneAudioControlBusTrack::AddNewControlBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 21 · prototype

```
UMovieSceneSection * UMovieSceneAudioControlBusTrack::AddNewControlBus(USoundControlBus * Bus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593617)

<a id="sym-594048"></a>

## UMovieSceneAudioControlBusTrack::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 25 · prototype

```
bool UMovieSceneAudioControlBusTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593618)

<a id="sym-594049"></a>

## UMovieSceneAudioControlBusTrack::RemoveAllAnimationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 26 · prototype

```
void UMovieSceneAudioControlBusTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0594.md#sym-593619)

<a id="sym-594050"></a>

## UMovieSceneAudioControlBusTrack::HasSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 27 · prototype

```
bool UMovieSceneAudioControlBusTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593620)

<a id="sym-594051"></a>

## UMovieSceneAudioControlBusTrack::AddSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 28 · prototype

```
void UMovieSceneAudioControlBusTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0594.md#sym-593621)

<a id="sym-594052"></a>

## UMovieSceneAudioControlBusTrack::RemoveSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 29 · prototype

```
void UMovieSceneAudioControlBusTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0594.md#sym-593622)

<a id="sym-594053"></a>

## UMovieSceneAudioControlBusTrack::RemoveSectionAt

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 30 · prototype

```
void UMovieSceneAudioControlBusTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0594.md#sym-593623)

<a id="sym-594054"></a>

## UMovieSceneAudioControlBusTrack::IsEmpty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 31 · prototype

```
bool UMovieSceneAudioControlBusTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593624)

<a id="sym-594055"></a>

## UMovieSceneAudioControlBusTrack::GetAllSections

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 32 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioControlBusTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593625)

<a id="sym-594056"></a>

## UMovieSceneAudioControlBusTrack::SupportsMultipleRows

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 33 · prototype

```
bool UMovieSceneAudioControlBusTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593626)

<a id="sym-594057"></a>

## UMovieSceneAudioControlBusTrack::CreateNewSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 34 · prototype

```
UMovieSceneSection * UMovieSceneAudioControlBusTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0594.md#sym-593627)

<a id="sym-594058"></a>

## UMovieSceneAudioControlBusTrack::GetCompatibleUserDecorationsImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 36 · prototype

```
void UMovieSceneAudioControlBusTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593628)

<a id="sym-594059"></a>

## UMovieSceneAudioControlBusTrack::GetDefaultDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 39 · prototype

```
FText UMovieSceneAudioControlBusTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593629)

<a id="sym-594060"></a>

## UMovieSceneAudioControlBusTrack::PostLoad

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioControlBusTrack.h, строка 46 · prototype

```
void UMovieSceneAudioControlBusTrack::PostLoad()
```

[Разбор связанной реализации](symbols-0594.md#sym-593630)

<a id="sym-594061"></a>

## FMovieSceneAudioModulationComponentTypes::~FMovieSceneAudioModulationComponentTypes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioModulationComponentTypes.h, строка 34 · prototype

```
FMovieSceneAudioModulationComponentTypes::~FMovieSceneAudioModulationComponentTypes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593632)

<a id="sym-594062"></a>

## FMovieSceneAudioModulationComponentTypes::Get

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioModulationComponentTypes.h, строка 36 · prototype

```
FMovieSceneAudioModulationComponentTypes * FMovieSceneAudioModulationComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0594.md#sym-593633)

<a id="sym-594063"></a>

## FMovieSceneAudioModulationComponentTypes::Destroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioModulationComponentTypes.h, строка 37 · prototype

```
void FMovieSceneAudioModulationComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593634)

<a id="sym-594064"></a>

## FMovieSceneAudioModulationComponentTypes::FMovieSceneAudioModulationComponentTypes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/MovieSceneAudioModulationComponentTypes.h, строка 43 · prototype

```
FMovieSceneAudioModulationComponentTypes::FMovieSceneAudioModulationComponentTypes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593631)

<a id="sym-594065"></a>

## USoundControlBus::PostDuplicate

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 56 · prototype

```
void USoundControlBus::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0594.md#sym-593637)

<a id="sym-594066"></a>

## USoundControlBus::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 57 · prototype

```
void USoundControlBus::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593638)

<a id="sym-594067"></a>

## USoundControlBus::PostInitProperties

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 58 · prototype

```
void USoundControlBus::PostInitProperties()
```

[Разбор связанной реализации](symbols-0594.md#sym-593640)

<a id="sym-594068"></a>

## USoundControlBus::PostRename

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 59 · prototype

```
void USoundControlBus::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0594.md#sym-593641)

<a id="sym-594069"></a>

## USoundControlBus::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 62 · prototype

```
void USoundControlBus::BeginDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593642)

<a id="sym-594070"></a>

## USoundControlBus::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 65 · prototype

```
TUniquePtr<Audio::IModulatorSettings> USoundControlBus::CreateProxySettings() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593636)

Комментарий исходника

```
USoundModulatorBase Implementation
```

<a id="sym-594071"></a>

## USoundControlBus::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 66 · prototype

```
TSharedPtr<Audio::IProxyData> USoundControlBus::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593644)

<a id="sym-594072"></a>

## USoundControlBus::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 67 · prototype

```
const Audio::FModulationParameter & USoundControlBus::GetOutputParameter() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593645)

<a id="sym-594073"></a>

## USoundControlBus::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 69 · prototype

```
const Audio::FModulationMixFunction USoundControlBus::GetMixFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593643)

<a id="sym-594074"></a>

## USoundControlBus::GetDefaultNormalizedValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBus.h, строка 71 · function

```
float USoundControlBus::GetDefaultNormalizedValue() const
```

Выбирает возвращаемое выражение по условию Parameter. При истинном условии вычисляется Parameter->Settings.ValueNormalized, при ложном — 1.0f.

AST · строки 71–71

```
71 Возвращает Parameter ? Parameter->Settings.ValueNormalized : 1.0f
```

<a id="sym-594075"></a>

## FSoundControlBusMixStage::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 22 · prototype

```
FSoundControlBusMixStage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594076"></a>

## FSoundControlBusMixStage::FSoundControlBusMixStage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 25 · prototype

```
UE_API FSoundControlBusMixStage::FSoundControlBusMixStage(USoundControlBus * InBus,const float TargetValue)
```

[Разбор связанной реализации](symbols-0594.md#sym-593647)

<a id="sym-594077"></a>

## USoundControlBusMix::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 44 · prototype

```
void USoundControlBusMix::LoadMixFromProfile()
```

[Разбор связанной реализации](symbols-0594.md#sym-593657)

Комментарий исходника

```
Loads the mix from the provided profile index
```

<a id="sym-594078"></a>

## USoundControlBusMix::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 48 · prototype

```
void USoundControlBusMix::SaveMixToProfile()
```

[Разбор связанной реализации](symbols-0594.md#sym-593662)

Комментарий исходника

```
Saves the mix to the provided profile index
```

<a id="sym-594079"></a>

## USoundControlBusMix::SoloMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 54 · prototype

```
void USoundControlBusMix::SoloMix()
```

[Разбор связанной реализации](symbols-0594.md#sym-593663)

Комментарий исходника

```
Solos this mix, deactivating all others and activating this
(if its not already active), while testing in-editor in all
active worlds
```

<a id="sym-594080"></a>

## USoundControlBusMix::ActivateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 58 · prototype

```
void USoundControlBusMix::ActivateMix()
```

[Разбор связанной реализации](symbols-0594.md#sym-593651)

Комментарий исходника

```
Activates this mix in all active worlds.
```

<a id="sym-594081"></a>

## USoundControlBusMix::DeactivateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 62 · prototype

```
void USoundControlBusMix::DeactivateMix()
```

[Разбор связанной реализации](symbols-0594.md#sym-593653)

Комментарий исходника

```
Deactivates this mix in all active worlds. The mix is fully deactivated once all stages have finished their release times.
```

<a id="sym-594082"></a>

## USoundControlBusMix::DeactivateAllMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 66 · prototype

```
void USoundControlBusMix::DeactivateAllMixes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593655)

Комментарий исходника

```
Deactivates all mixes in all active worlds
```

<a id="sym-594083"></a>

## USoundControlBusMix::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 87 · prototype

```
void USoundControlBusMix::BeginDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593649)

<a id="sym-594084"></a>

## USoundControlBusMix::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 90 · prototype

```
void USoundControlBusMix::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593658)

<a id="sym-594085"></a>

## USoundControlBusMix::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 91 · prototype

```
void USoundControlBusMix::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593659)

<a id="sym-594086"></a>

## USoundControlBusMix::OnPropertyChanged

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundControlBusMix.h, строка 92 · prototype

```
void USoundControlBusMix::OnPropertyChanged(FProperty * Property,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0594.md#sym-593660)

<a id="sym-594087"></a>

## AudioModulation::IGeneratorFixLayout::~IGeneratorFixLayout

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 28 · prototype

```
AudioModulation::IGeneratorFixLayout::~IGeneratorFixLayout()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594088"></a>

## AudioModulation::IGenerator::~IGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 34 · prototype

```
AudioModulation::IGenerator::~IGenerator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594089"></a>

## AudioModulation::IGenerator::PumpCommands

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 37 · prototype

```
UE_API void AudioModulation::IGenerator::PumpCommands()
```

[Разбор связанной реализации](symbols-0594.md#sym-593735)

Комментарий исходника

```
Pumps commands from Audio Thread to the generator's modulation processing thread.
```

<a id="sym-594090"></a>

## AudioModulation::IGenerator::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 40 · prototype

```
FGeneratorPtr AudioModulation::IGenerator::Clone() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594091"></a>

## AudioModulation::IGenerator::UpdateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 48 · prototype

```
void AudioModulation::IGenerator::UpdateGenerator(FGeneratorPtr && InGenerator)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594092"></a>

## AudioModulation::IGenerator::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 51 · prototype

```
float AudioModulation::IGenerator::GetValue() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594093"></a>

## AudioModulation::IGenerator::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 54 · function

```
void AudioModulation::IGenerator::Init(Audio::FDeviceId InDeviceId)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-594094"></a>

## AudioModulation::IGenerator::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 57 · prototype

```
bool AudioModulation::IGenerator::IsBypassed() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594095"></a>

## AudioModulation::IGenerator::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 60 · prototype

```
void AudioModulation::IGenerator::Update(double InElapsed)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594096"></a>

## AudioModulation::IGenerator::GetDebugValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 63 · prototype

```
void AudioModulation::IGenerator::GetDebugValues(TArray<FString> & OutDebugValues) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594097"></a>

## AudioModulation::IGenerator::GetDebugCategories

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 65 · prototype

```
void AudioModulation::IGenerator::GetDebugCategories(TArray<FString> & OutDebugCategories) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594098"></a>

## AudioModulation::IGenerator::GetDebugName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 68 · prototype

```
const FString & AudioModulation::IGenerator::GetDebugName() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594099"></a>

## AudioModulation::IGenerator::AudioRenderThreadCommand

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 72 · prototype

```
UE_API void AudioModulation::IGenerator::AudioRenderThreadCommand(TUniqueFunction<void ()> && InCommand)
```

[Разбор связанной реализации](symbols-0594.md#sym-593734)

<a id="sym-594100"></a>

## USoundModulationGenerator::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 92 · function

```
AudioModulation::FGeneratorPtr USoundModulationGenerator::CreateInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–95

```
94 Возвращает nullptr
```

<a id="sym-594101"></a>

## USoundModulationGenerator::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 98 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> USoundModulationGenerator::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593738)

Комментарий исходника

```
USoundModulatorBase Implementation
```

<a id="sym-594102"></a>

## USoundModulationGenerator::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 99 · prototype

```
UE_API TUniquePtr<Audio::IModulatorSettings> USoundModulationGenerator::CreateProxySettings() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593739)

<a id="sym-594103"></a>

## USoundModulationGenerator::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 102 · prototype

```
UE_API void USoundModulationGenerator::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593736)

<a id="sym-594104"></a>

## USoundModulationGenerator::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationGenerator.h, строка 105 · prototype

```
UE_API void USoundModulationGenerator::BeginDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593740)

<a id="sym-594105"></a>

## FSoundModulationParameterSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 19 · prototype

```
FSoundModulationParameterSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594106"></a>

## USoundModulationParameter::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 59 · function

```
bool USoundModulationParameter::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-594107"></a>

## USoundModulationParameter::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 65 · function

```
Audio::FModulationMixFunction USoundModulationParameter::GetMixFunction() const
```

Возвращает результат Audio::FModulationParameter::GetDefaultMixFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Audio::FModulationParameter::GetDefaultMixFunction()
```

<a id="sym-594108"></a>

## USoundModulationParameter::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 71 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameter::GetUnitConversionFunction() const
```

Возвращает результат Audio::FModulationParameter::GetDefaultUnitConversionFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Audio::FModulationParameter::GetDefaultUnitConversionFunction()
```

<a id="sym-594109"></a>

## USoundModulationParameter::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 77 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameter::GetNormalizedConversionFunction() const
```

Возвращает результат Audio::FModulationParameter::GetDefaultNormalizedConversionFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Audio::FModulationParameter::GetDefaultNormalizedConversionFunction()
```

<a id="sym-594110"></a>

## USoundModulationParameter::ConvertNormalizedToUnit

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 83 · function

```
float USoundModulationParameter::ConvertNormalizedToUnit(float InNormalizedValue) const
```

AST · строки 83–88

```
85 Объявляет — float UnitValue = InNormalizedValue;
86 Вызывает GetUnitConversionFunction()(UnitValue)
87 Возвращает UnitValue
```

<a id="sym-594111"></a>

## USoundModulationParameter::ConvertUnitToNormalized

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 91 · function

```
float USoundModulationParameter::ConvertUnitToNormalized(float InUnitValue) const
```

AST · строки 91–96

```
93 Объявляет — float NormalizedValue = InUnitValue;
94 Вызывает GetNormalizedConversionFunction()(NormalizedValue)
95 Возвращает NormalizedValue
```

<a id="sym-594112"></a>

## USoundModulationParameter::GetUnitDefault

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 99 · function

```
float USoundModulationParameter::GetUnitDefault() const
```

Возвращает результат ConvertNormalizedToUnit с аргументами Settings.ValueNormalized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает ConvertNormalizedToUnit(Settings.ValueNormalized)
```

<a id="sym-594113"></a>

## USoundModulationParameter::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 104 · function

```
float USoundModulationParameter::GetUnitMin() const
```

AST · строки 104–107

```
106 Возвращает 0.0f
```

<a id="sym-594114"></a>

## USoundModulationParameter::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 109 · function

```
float USoundModulationParameter::GetUnitMax() const
```

AST · строки 109–112

```
111 Возвращает 1.0f
```

<a id="sym-594115"></a>

## USoundModulationParameter::GetNormalizedLimits

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 117 · function

```
TRange<float> USoundModulationParameter::GetNormalizedLimits() const
```

AST · строки 117–120

```
119 Возвращает TRange<float>(0.0f, 1.0f)
```

<a id="sym-594116"></a>

## USoundModulationParameter::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 123 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> USoundModulationParameter::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593764)

Комментарий исходника

```
~Begin IAudioProxyDataFactory Interface.
```

<a id="sym-594117"></a>

## USoundModulationParameter::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 127 · prototype

```
UE_API void USoundModulationParameter::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593765)

<a id="sym-594118"></a>

## USoundModulationParameter::RefreshNormalizedValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 129 · prototype

```
UE_API void USoundModulationParameter::RefreshNormalizedValue()
```

[Разбор связанной реализации](symbols-0594.md#sym-593766)

<a id="sym-594119"></a>

## USoundModulationParameter::RefreshUnitValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 130 · prototype

```
UE_API void USoundModulationParameter::RefreshUnitValue()
```

[Разбор связанной реализации](symbols-0594.md#sym-593767)

<a id="sym-594120"></a>

## USoundModulationParameter::CreateParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 133 · prototype

```
UE_API Audio::FModulationParameter USoundModulationParameter::CreateParameter() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593768)

<a id="sym-594121"></a>

## USoundModulationParameter::IsModulationParameterClamped

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 135 · prototype

```
UE_API bool USoundModulationParameter::IsModulationParameterClamped() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593769)

<a id="sym-594122"></a>

## USoundModulationParameterScaled::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 153 · prototype

```
bool USoundModulationParameterScaled::RequiresUnitConversion() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593782)

<a id="sym-594123"></a>

## USoundModulationParameterScaled::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 154 · prototype

```
Audio::FModulationUnitConversionFunction USoundModulationParameterScaled::GetUnitConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593783)

<a id="sym-594124"></a>

## USoundModulationParameterScaled::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 155 · prototype

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterScaled::GetNormalizedConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593785)

<a id="sym-594125"></a>

## USoundModulationParameterScaled::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 156 · prototype

```
float USoundModulationParameterScaled::GetUnitMin() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593787)

<a id="sym-594126"></a>

## USoundModulationParameterScaled::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 157 · prototype

```
float USoundModulationParameterScaled::GetUnitMax() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593788)

<a id="sym-594127"></a>

## USoundModulationParameterFrequencyBase::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 167 · prototype

```
bool USoundModulationParameterFrequencyBase::RequiresUnitConversion() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593770)

<a id="sym-594128"></a>

## USoundModulationParameterFrequencyBase::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 168 · prototype

```
Audio::FModulationUnitConversionFunction USoundModulationParameterFrequencyBase::GetUnitConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593771)

<a id="sym-594129"></a>

## USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 169 · prototype

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593773)

<a id="sym-594130"></a>

## USoundModulationParameterFrequency::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 187 · function

```
float USoundModulationParameterFrequency::GetUnitMin() const
```

AST · строки 187–190

```
189 Возвращает UnitMin
```

<a id="sym-594131"></a>

## USoundModulationParameterFrequency::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 192 · function

```
float USoundModulationParameterFrequency::GetUnitMax() const
```

AST · строки 192–195

```
194 Возвращает UnitMax
```

<a id="sym-594132"></a>

## USoundModulationParameterFilterFrequency::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 205 · function

```
float USoundModulationParameterFilterFrequency::GetUnitMin() const
```

AST · строки 205–208

```
207 Возвращает MIN_FILTER_FREQUENCY
```

<a id="sym-594133"></a>

## USoundModulationParameterFilterFrequency::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 210 · function

```
float USoundModulationParameterFilterFrequency::GetUnitMax() const
```

AST · строки 210–213

```
212 Возвращает MAX_FILTER_FREQUENCY
```

<a id="sym-594134"></a>

## USoundModulationParameterLPFFrequency::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 224 · prototype

```
Audio::FModulationMixFunction USoundModulationParameterLPFFrequency::GetMixFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593779)

<a id="sym-594135"></a>

## USoundModulationParameterLPFFrequency::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 225 · prototype

```
Audio::FModulationParameter USoundModulationParameterLPFFrequency::CreateDefaultParameter()
```

[Разбор связанной реализации](symbols-0594.md#sym-593781)

<a id="sym-594136"></a>

## USoundModulationParameterHPFFrequency::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 236 · prototype

```
Audio::FModulationMixFunction USoundModulationParameterHPFFrequency::GetMixFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593775)

<a id="sym-594137"></a>

## USoundModulationParameterHPFFrequency::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 237 · prototype

```
Audio::FModulationParameter USoundModulationParameterHPFFrequency::CreateDefaultParameter()
```

[Разбор связанной реализации](symbols-0594.md#sym-593777)

<a id="sym-594138"></a>

## USoundModulationParameterBipolar::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 251 · prototype

```
bool USoundModulationParameterBipolar::RequiresUnitConversion() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593790)

<a id="sym-594139"></a>

## USoundModulationParameterBipolar::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 252 · prototype

```
Audio::FModulationMixFunction USoundModulationParameterBipolar::GetMixFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593791)

<a id="sym-594140"></a>

## USoundModulationParameterBipolar::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 253 · prototype

```
Audio::FModulationUnitConversionFunction USoundModulationParameterBipolar::GetUnitConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593793)

<a id="sym-594141"></a>

## USoundModulationParameterBipolar::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 254 · prototype

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterBipolar::GetNormalizedConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593795)

<a id="sym-594142"></a>

## USoundModulationParameterBipolar::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 255 · prototype

```
float USoundModulationParameterBipolar::GetUnitMax() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593797)

<a id="sym-594143"></a>

## USoundModulationParameterBipolar::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 256 · prototype

```
float USoundModulationParameterBipolar::GetUnitMin() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593798)

<a id="sym-594144"></a>

## USoundModulationParameterBipolar::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 257 · prototype

```
Audio::FModulationParameter USoundModulationParameterBipolar::CreateDefaultParameter(float UnitRange=2.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593799)

<a id="sym-594145"></a>

## USoundModulationParameterVolume::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 274 · prototype

```
bool USoundModulationParameterVolume::RequiresUnitConversion() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593801)

<a id="sym-594146"></a>

## USoundModulationParameterVolume::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 275 · prototype

```
Audio::FModulationUnitConversionFunction USoundModulationParameterVolume::GetUnitConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593802)

<a id="sym-594147"></a>

## USoundModulationParameterVolume::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 276 · prototype

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterVolume::GetNormalizedConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593804)

<a id="sym-594148"></a>

## USoundModulationParameterVolume::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 277 · prototype

```
float USoundModulationParameterVolume::GetUnitMin() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593806)

<a id="sym-594149"></a>

## USoundModulationParameterVolume::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 278 · prototype

```
float USoundModulationParameterVolume::GetUnitMax() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593807)

<a id="sym-594150"></a>

## USoundModulationParameterVolume::GetNormalizedLimits

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 279 · prototype

```
TRange<float> USoundModulationParameterVolume::GetNormalizedLimits() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593808)

<a id="sym-594151"></a>

## USoundModulationParameterVolume::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 280 · prototype

```
Audio::FModulationParameter USoundModulationParameterVolume::CreateDefaultParameter(float MinUnitVolume=-100.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593809)

<a id="sym-594152"></a>

## USoundModulationParameterVolume::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 283 · prototype

```
void USoundModulationParameterVolume::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593810)

<a id="sym-594153"></a>

## USoundModulationParameterAdditive::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 303 · prototype

```
bool USoundModulationParameterAdditive::RequiresUnitConversion() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593812)

<a id="sym-594154"></a>

## USoundModulationParameterAdditive::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 304 · prototype

```
Audio::FModulationMixFunction USoundModulationParameterAdditive::GetMixFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593813)

<a id="sym-594155"></a>

## USoundModulationParameterAdditive::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 305 · prototype

```
Audio::FModulationUnitConversionFunction USoundModulationParameterAdditive::GetUnitConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593815)

<a id="sym-594156"></a>

## USoundModulationParameterAdditive::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 306 · prototype

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterAdditive::GetNormalizedConversionFunction() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593817)

<a id="sym-594157"></a>

## USoundModulationParameterAdditive::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 307 · prototype

```
float USoundModulationParameterAdditive::GetUnitMax() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593819)

<a id="sym-594158"></a>

## USoundModulationParameterAdditive::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 308 · prototype

```
float USoundModulationParameterAdditive::GetUnitMin() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593820)

<a id="sym-594159"></a>

## AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 316 · prototype

```
AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy(USoundModulationParameter * InParameter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593822)

<a id="sym-594160"></a>

## AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 317 · prototype

```
AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy(const FSoundModulationPluginParameterAssetProxy & InProxy)
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594161"></a>

## AudioModulation::GetOrRegisterParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationParameter.h, строка 327 · prototype

```
const Audio::FModulationParameter & AudioModulation::GetOrRegisterParameter(const USoundModulationParameter * InParameter,const FString & InName,const FString & InClassName)
```

[Разбор связанной реализации](symbols-0594.md#sym-593821)

Комментарий исходника

```
Returns given registered parameter instance reference or creates it from the given asset if not registered.
@param InParameter - Parameter asset associated with the pre-existing or to-create parameter
@param InName	  - Name of the modulator requesting the parameter.
@param InClassName - Name of the modulator class requesting the parameter.
```

<a id="sym-594162"></a>

## FSoundModulationTransform::~FSoundModulationTransform

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 25 · prototype

```
GENERATED_USTRUCT_BODY () FSoundModulationTransform::~FSoundModulationTransform()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594163"></a>

## FSoundModulationTransform::ShouldClampToNormalizedRange

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 26 · function

```
bool FSoundModulationTransform::ShouldClampToNormalizedRange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-594164"></a>

## FSoundControlModulationInput::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 34 · prototype

```
FSoundControlModulationInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594165"></a>

## FSoundControlModulationInput::GetBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 50 · prototype

```
UE_API const USoundControlBus * FSoundControlModulationInput::GetBus() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593834)

<a id="sym-594166"></a>

## FSoundControlModulationInput::GetBusChecked

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 51 · prototype

```
UE_API const USoundControlBus & FSoundControlModulationInput::GetBusChecked() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593835)

<a id="sym-594167"></a>

## FSoundControlModulationPatch::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 57 · prototype

```
FSoundControlModulationPatch::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594168"></a>

## USoundModulationPatch::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 81 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> USoundModulationPatch::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593824)

Комментарий исходника

```
USoundModulatorBase Implementation
```

<a id="sym-594169"></a>

## USoundModulationPatch::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 82 · prototype

```
UE_API const Audio::FModulationParameter & USoundModulationPatch::GetOutputParameter() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593826)

<a id="sym-594170"></a>

## USoundModulationPatch::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 84 · prototype

```
UE_API TUniquePtr<Audio::IModulatorSettings> USoundModulationPatch::CreateProxySettings() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593825)

<a id="sym-594171"></a>

## USoundModulationPatch::Serialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 87 · prototype

```
UE_API void USoundModulationPatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0594.md#sym-593831)

<a id="sym-594172"></a>

## USoundModulationPatch::PreSave

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 91 · prototype

```
UE_API void USoundModulationPatch::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0594.md#sym-593832)

<a id="sym-594173"></a>

## USoundModulationPatch::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 92 · prototype

```
UE_API void USoundModulationPatch::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593827)

<a id="sym-594174"></a>

## USoundModulationPatch::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationPatch.h, строка 93 · prototype

```
UE_API void USoundModulationPatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593829)

<a id="sym-594175"></a>

## FSoundModulationMixValue::FSoundModulationMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 17 · prototype

```
GENERATED_USTRUCT_BODY () FSoundModulationMixValue::FSoundModulationMixValue()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594176"></a>

## FSoundModulationMixValue::FSoundModulationMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 18 · prototype

```
UE_API FSoundModulationMixValue::FSoundModulationMixValue(float InValue,float InAttackTime,float InReleaseTime)
```

[Разбор связанной реализации](symbols-0594.md#sym-593903)

<a id="sym-594177"></a>

## FSoundModulationMixValue::SetActiveFade

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 50 · prototype

```
UE_API void FSoundModulationMixValue::SetActiveFade(EActiveFade InActiveFade,float InFadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593904)

<a id="sym-594178"></a>

## FSoundModulationMixValue::SetCurrentValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 53 · prototype

```
UE_API void FSoundModulationMixValue::SetCurrentValue(float InValue)
```

[Разбор связанной реализации](symbols-0594.md#sym-593905)

Комментарий исходника

```
Set current value (for resetting value state only as circumvents lerp, and may result in discontinuity).
```

<a id="sym-594179"></a>

## FSoundModulationMixValue::GetCurrentValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 56 · prototype

```
UE_API float FSoundModulationMixValue::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593906)

Комментарий исходника

```
Current value lerping toward target
```

<a id="sym-594180"></a>

## FSoundModulationMixValue::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 58 · prototype

```
UE_API void FSoundModulationMixValue::Update(double Elapsed)
```

[Разбор связанной реализации](symbols-0594.md#sym-593907)

<a id="sym-594181"></a>

## FSoundModulationMixValue::UpdateDelta

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulationValue.h, строка 61 · prototype

```
UE_API void FSoundModulationMixValue::UpdateDelta()
```

[Разбор связанной реализации](symbols-0594.md#sym-593908)

<a id="sym-594182"></a>

## AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 22 · prototype

```
AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594183"></a>

## AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 24 · function

```
AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset(const FSoundModulatorAsset & InOther)
```

AST · строки 24–27

```
25 Инициализирует — : Proxy(InOther.Proxy)
26 Пустое тело функции.
```

<a id="sym-594184"></a>

## AudioModulation::FSoundModulatorAsset::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 29 · function

```
FSoundModulatorAsset & AudioModulation::FSoundModulatorAsset::operator =(const FSoundModulatorAsset & InOther)
```

Границы Ctags · строки 29–33

```
31 Записывает в Proxy значение InOther.Proxy
32 Возвращает *this
```

<a id="sym-594185"></a>

## AudioModulation::FSoundModulatorAsset::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 35 · function

```
FSoundModulatorAsset & AudioModulation::FSoundModulatorAsset::operator =(FSoundModulatorAsset && InOther)
```

Границы Ctags · строки 35–39

```
37 Записывает в Proxy значение MoveTemp(InOther.Proxy)
38 Возвращает *this
```

<a id="sym-594186"></a>

## AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 41 · prototype

```
AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

[Разбор связанной реализации](symbols-0594.md#sym-593909)

<a id="sym-594187"></a>

## AudioModulation::FSoundModulatorAsset::GetModulatorId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 43 · function

```
Audio::FModulatorId AudioModulation::FSoundModulatorAsset::GetModulatorId() const
```

AST · строки 43–51

```
45 Если (Proxy.IsValid())
47   Возвращает Proxy->GetModulatorId()
50 Возвращает INDEX_NONE
```

<a id="sym-594188"></a>

## AudioModulation::FSoundModulatorAsset::IsValid

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 53 · function

```
bool AudioModulation::FSoundModulatorAsset::IsValid() const
```

Возвращает результат Proxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Proxy.IsValid()
```

<a id="sym-594189"></a>

## AudioModulation::FSoundModulatorAsset::GetProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 58 · function

```
const FSoundModulatorAssetProxyPtr & AudioModulation::FSoundModulatorAsset::GetProxy() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Proxy
```

<a id="sym-594190"></a>

## AudioModulation::FSoundModulatorAsset::operator ->

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 63 · function

```
const FSoundModulatorAssetProxy * AudioModulation::FSoundModulatorAsset::operator ->() const
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Proxy.Get()
```

<a id="sym-594191"></a>

## AudioModulation::FSoundModulatorAsset::operator ->

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 68 · function

```
FSoundModulatorAssetProxy * AudioModulation::FSoundModulatorAsset::operator ->()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Proxy.Get()
```

<a id="sym-594192"></a>

## AudioModulation::GetTypeHash

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 73 · function

```
uint32 AudioModulation::GetTypeHash(const AudioModulation::FSoundModulatorAsset & InModulatorAsset)
```

AST · строки 73–80

```
75 Если (InModulatorAsset.IsValid())
77   Возвращает InModulatorAsset->GetModulatorId()
79 Возвращает INDEX_NONE
```

<a id="sym-594193"></a>

## AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 88 · prototype

```
AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594194"></a>

## AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 89 · prototype

```
AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset(const FSoundModulationParameterAsset & InOther)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594195"></a>

## AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 90 · prototype

```
AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset(FSoundModulationParameterAsset && InOther)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594196"></a>

## AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 91 · prototype

```
AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

[Разбор связанной реализации](symbols-0594.md#sym-593910)

<a id="sym-594197"></a>

## AudioModulation::FSoundModulationParameterAsset::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 93 · prototype

```
FSoundModulationParameterAsset & AudioModulation::FSoundModulationParameterAsset::operator =(const FSoundModulationParameterAsset & InOther)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-594198"></a>

## AudioModulation::FSoundModulationParameterAsset::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 94 · prototype

```
FSoundModulationParameterAsset & AudioModulation::FSoundModulationParameterAsset::operator =(FSoundModulationParameterAsset && InOther)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-594199"></a>

## AudioModulation::FSoundModulationParameterAsset::IsValid

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 96 · function

```
bool AudioModulation::FSoundModulationParameterAsset::IsValid() const
```

Возвращает результат Proxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Proxy.IsValid()
```

<a id="sym-594200"></a>

## AudioModulation::FSoundModulationParameterAsset::GetProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 101 · function

```
const FSoundModulationParameterAssetProxyPtr & AudioModulation::FSoundModulationParameterAsset::GetProxy() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Proxy
```

<a id="sym-594201"></a>

## AudioModulation::FSoundModulationParameterAsset::operator ->

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 106 · function

```
const FSoundModulationParameterAssetProxy * AudioModulation::FSoundModulationParameterAsset::operator ->() const
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Proxy.Get()
```

<a id="sym-594202"></a>

## AudioModulation::FSoundModulationParameterAsset::operator ->

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 111 · function

```
FSoundModulationParameterAssetProxy * AudioModulation::FSoundModulationParameterAsset::operator ->()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Proxy.Get()
```

<a id="sym-594203"></a>

## AudioModulation::GetTypeHash

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/SoundModulatorAsset.h, строка 116 · function

```
uint32 AudioModulation::GetTypeHash(const AudioModulation::FSoundModulationParameterAsset & InModulationParameterAsset)
```

AST · строки 116–123

```
118 Если (InModulationParameterAsset.IsValid())
120   Возвращает GetTypeHash(InModulationParameterAsset->GetParameter())
122 Возвращает INDEX_NONE
```

<a id="sym-594204"></a>

## UAssetDefinition_SoundControlBus::GetAssetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBus.h, строка 16 · function

```
FText UAssetDefinition_SoundControlBus::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundControlBus", "Control Bus". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBus", "Control Bus")
```

<a id="sym-594205"></a>

## UAssetDefinition_SoundControlBus::GetAssetColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBus.h, строка 17 · function

```
FLinearColor UAssetDefinition_SoundControlBus::GetAssetColor() const
```

Возвращает результат UAudioModulationStyle::GetControlBusColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioModulationStyle::GetControlBusColor()
```

<a id="sym-594206"></a>

## UAssetDefinition_SoundControlBus::GetAssetClass

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBus.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundControlBus::GetAssetClass() const
```

Возвращает результат USoundControlBus::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает USoundControlBus::StaticClass()
```

<a id="sym-594207"></a>

## UAssetDefinition_SoundControlBus::GetAssetDescription

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBus.h, строка 19 · function

```
FText UAssetDefinition_SoundControlBus::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 19–26

```
21 Если (const USoundControlBus* Bus = Cast<USoundControlBus>(AssetData.GetAsset()))
23   Возвращает FText::FromString(Bus->Description)
25 Возвращает FText::GetEmpty()
```

<a id="sym-594208"></a>

## UAssetDefinition_SoundControlBus::GetAssetCategories

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBus.h, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundControlBus::GetAssetCategories() const
```

AST · строки 28–38

```
30 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBusSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBusSubMenuSection", "Audio Modulation"), ECategoryMenuType::Section)) };
37 Возвращает Categories
```

<a id="sym-594209"></a>

## UAssetDefinition_SoundControlBusMix::GetAssetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBusMix.h, строка 16 · function

```
FText UAssetDefinition_SoundControlBusMix::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundControlBusMix", "Control Bus Mix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBusMix", "Control Bus Mix")
```

<a id="sym-594210"></a>

## UAssetDefinition_SoundControlBusMix::GetAssetColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBusMix.h, строка 17 · function

```
FLinearColor UAssetDefinition_SoundControlBusMix::GetAssetColor() const
```

Возвращает результат UAudioModulationStyle::GetControlBusMixColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioModulationStyle::GetControlBusMixColor()
```

<a id="sym-594211"></a>

## UAssetDefinition_SoundControlBusMix::GetAssetClass

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBusMix.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundControlBusMix::GetAssetClass() const
```

Возвращает результат USoundControlBusMix::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает USoundControlBusMix::StaticClass()
```

<a id="sym-594212"></a>

## UAssetDefinition_SoundControlBusMix::GetAssetCategories

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundControlBusMix.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundControlBusMix::GetAssetCategories() const
```

AST · строки 19–29

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBusMixSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundControlBusMixSubMenuSection", "Audio Modulation"), ECategoryMenuType::Section)) };
28 Возвращает Categories
```

<a id="sym-594213"></a>

## UAssetDefinition_SoundModulationGenerator::GetAssetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationGenerator.h, строка 16 · function

```
FText UAssetDefinition_SoundModulationGenerator::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundModulationGenerator", "Modulation Generator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationGenerator", "Modulation Generator")
```

<a id="sym-594214"></a>

## UAssetDefinition_SoundModulationGenerator::GetAssetColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationGenerator.h, строка 17 · function

```
FLinearColor UAssetDefinition_SoundModulationGenerator::GetAssetColor() const
```

Возвращает результат UAudioModulationStyle::GetModulationGeneratorColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioModulationStyle::GetModulationGeneratorColor()
```

<a id="sym-594215"></a>

## UAssetDefinition_SoundModulationGenerator::GetAssetClass

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationGenerator.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundModulationGenerator::GetAssetClass() const
```

Возвращает результат USoundModulationGenerator::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает USoundModulationGenerator::StaticClass()
```

<a id="sym-594216"></a>

## UAssetDefinition_SoundModulationGenerator::GetAssetCategories

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationGenerator.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundModulationGenerator::GetAssetCategories() const
```

AST · строки 19–29

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationGeneratorSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationGeneratorSubMenuSection", "Audio Modulation"), ECategoryMenuType::Section)) };
28 Возвращает Categories
```

<a id="sym-594217"></a>

## UAssetDefinition_SoundModulationParameter::GetAssetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationParameter.h, строка 16 · function

```
FText UAssetDefinition_SoundModulationParameter::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundModulationParameter", "Modulation Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationParameter", "Modulation Parameter")
```

<a id="sym-594218"></a>

## UAssetDefinition_SoundModulationParameter::GetAssetColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationParameter.h, строка 17 · function

```
FLinearColor UAssetDefinition_SoundModulationParameter::GetAssetColor() const
```

Возвращает результат UAudioModulationStyle::GetParameterColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioModulationStyle::GetParameterColor()
```

<a id="sym-594219"></a>

## UAssetDefinition_SoundModulationParameter::GetAssetClass

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationParameter.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundModulationParameter::GetAssetClass() const
```

Возвращает результат USoundModulationParameter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает USoundModulationParameter::StaticClass()
```

<a id="sym-594220"></a>

## UAssetDefinition_SoundModulationParameter::GetAssetCategories

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationParameter.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundModulationParameter::GetAssetCategories() const
```

AST · строки 19–29

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationParameterSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationParameterSubMenuSection", "Audio Modulation"), ECategoryMenuType::Section)) };
28 Возвращает Categories
```

<a id="sym-594221"></a>

## UAssetDefinition_SoundModulationPatch::OpenAssets

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.cpp, строка 7 · function

```
EAssetCommandResult UAssetDefinition_SoundModulationPatch::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 7–21

```
9 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
11 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
12 Перебор — for (UObject* Object : Objects)
14   Если (USoundModulationPatch* Patch = Cast<USoundModulationPatch>(Object))
16     Объявляет — const TSharedRef<FModulationPatchEditor> PatchEditor = MakeShared<FModulationPatchEditor>();
17     Вызывает PatchEditor->Init(Mode, OpenArgs.ToolkitHost, Patch)
20 Возвращает EAssetCommandResult::Handled
```

<a id="sym-594222"></a>

## UAssetDefinition_SoundModulationPatch::GetAssetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.h, строка 16 · function

```
FText UAssetDefinition_SoundModulationPatch::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundModulationPatch", "Parameter Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationPatch", "Parameter Patch")
```

<a id="sym-594223"></a>

## UAssetDefinition_SoundModulationPatch::GetAssetColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.h, строка 17 · function

```
FLinearColor UAssetDefinition_SoundModulationPatch::GetAssetColor() const
```

Возвращает результат UAudioModulationStyle::GetPatchColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioModulationStyle::GetPatchColor()
```

<a id="sym-594224"></a>

## UAssetDefinition_SoundModulationPatch::GetAssetClass

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundModulationPatch::GetAssetClass() const
```

Возвращает результат USoundModulationPatch::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает USoundModulationPatch::StaticClass()
```

<a id="sym-594225"></a>

## UAssetDefinition_SoundModulationPatch::GetAssetCategories

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundModulationPatch::GetAssetCategories() const
```

AST · строки 19–29

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationPatchSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundModulationPatchSubMenuSection", "Audio Modulation"), ECategoryMenuType::Section)) };
28 Возвращает Categories
```

<a id="sym-594226"></a>

## UAssetDefinition_SoundModulationPatch::OpenAssets

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AssetDefinition/AssetDefinition_SoundModulationPatch.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_SoundModulationPatch::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594221)

<a id="sym-594227"></a>

## FAudioControlBusBaseTrackEditor::FAudioControlBusBaseTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 18 · function

```
FAudioControlBusBaseTrackEditor::FAudioControlBusBaseTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 18–22

```
19 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
21 Записывает в CVarUseControlBusTracks значение IConsoleManager::Get().FindConsoleVariable(TEXT("au.ControlBusTracks"))
```

<a id="sym-594228"></a>

## FAudioControlBusBaseTrackEditor::~FAudioControlBusBaseTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 24 · function

```
FAudioControlBusBaseTrackEditor::~FAudioControlBusBaseTrackEditor()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-594229"></a>

## FAudioControlBusBaseTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 28 · function

```
bool FAudioControlBusBaseTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-594230"></a>

## FAudioControlBusBaseTrackEditor::IsResizable

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 33 · function

```
bool FAudioControlBusBaseTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-594231"></a>

## FAudioControlBusBaseTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 38 · function

```
void FAudioControlBusBaseTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-594232"></a>

## FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.cpp, строка 42 · function

```
void FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

AST · строки 42–49

```
45 Если (AssetData.Num() > 0)
47   Вызывает AddControlBusAssetTrackToSequence(AssetData[0])
```

<a id="sym-594233"></a>

## FAudioControlBusBaseTrackEditor::FAudioControlBusBaseTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 20 · prototype

```
UE_API FAudioControlBusBaseTrackEditor::FAudioControlBusBaseTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594227)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-594234"></a>

## FAudioControlBusBaseTrackEditor::~FAudioControlBusBaseTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 23 · prototype

```
UE_API FAudioControlBusBaseTrackEditor::~FAudioControlBusBaseTrackEditor()
```

[Разбор связанной реализации](symbols-0595.md#sym-594228)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-594235"></a>

## FAudioControlBusBaseTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 25 · prototype

```
UE_API bool FAudioControlBusBaseTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594229)

<a id="sym-594236"></a>

## FAudioControlBusBaseTrackEditor::IsResizable

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 26 · prototype

```
UE_API bool FAudioControlBusBaseTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594230)

<a id="sym-594237"></a>

## FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 28 · prototype

```
UE_API void FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594232)

Комментарий исходника

```
Audio control bus asset enter pressed
```

<a id="sym-594238"></a>

## FAudioControlBusBaseTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusBaseTrackEditor.h, строка 32 · prototype

```
UE_API void FAudioControlBusBaseTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594231)

Комментарий исходника

```
Add new control bus Asset track to sequence
```

<a id="sym-594239"></a>

## FAudioControlBusMixTrackEditor::FAudioControlBusMixTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 16 · function

```
FAudioControlBusMixTrackEditor::FAudioControlBusMixTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 16–19

```
17 Инициализирует — : FAudioControlBusBaseTrackEditor(InSequencer)
18 Пустое тело функции.
```

<a id="sym-594240"></a>

## FAudioControlBusMixTrackEditor::~FAudioControlBusMixTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 21 · function

```
FAudioControlBusMixTrackEditor::~FAudioControlBusMixTrackEditor()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-594241"></a>

## FAudioControlBusMixTrackEditor::CreateTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 25 · function

```
TSharedRef<ISequencerTrackEditor> FAudioControlBusMixTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FAudioControlBusMixTrackEditor(OwningSequencer))
```

<a id="sym-594242"></a>

## FAudioControlBusMixTrackEditor::GetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 30 · function

```
FText FAudioControlBusMixTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioControlBusMixTrackEditor_DisplayName", "Control Bus Mix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("AudioControlBusMixTrackEditor_DisplayName", "Control Bus Mix")
```

<a id="sym-594243"></a>

## FAudioControlBusMixTrackEditor::BuildAddTrackMenu

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 35 · function

```
void FAudioControlBusMixTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 35–82

```
37 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
39   Завершает вызов без значения
42 Объявляет — auto SubMenuCallback = [this](FMenuBuilder& SubMenuBuilder) { TSharedPtr<ISequencer> Sequencer = GetSequencer(); UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr; FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateRaw(this, &FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence); AssetPickerConfig.OnAssetEnterPressed = FOnAssetEnterPressed::CreateRaw(this, &FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed); AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bAddFilterUI = true; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(USoundControlBusMix::StaticClass()->GetClassPathName()); AssetPickerConfig.SaveSettingsName = TEXT("SequencerAssetPicker"); AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence)); } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; TSharedRef<SWidget> ListWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; SubMenuBuilder.AddWidget(ListWidget, FText::GetEmpty(), true); };
75 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddTrack", "Control Bus Mix Track"), LOCTEXT("AddTooltip", "Adds a new control bus mix track that can toggle a mix on or off"), FNewMenuDelegate::CreateLambda(SubMenuCallback), false, FSlateIconFinder::FindIconForClass(USoundControlBusMix::StaticClass()) )
```

<a id="sym-594244"></a>

## FAudioControlBusMixTrackEditor::BuildAddTrackMenu::__anon3a7f174c0102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 43 · function

```
FAudioControlBusMixTrackEditor::BuildAddTrackMenu::__anon3a7f174c0102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 43–73

```
42 Захват лямбды — [this]
44 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
45 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
47 Объявляет — FAssetPickerConfig AssetPickerConfig;
49 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence)
50 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed)
51 Записывает в AssetPickerConfig.bAllowNullSelection значение false
52 Записывает в AssetPickerConfig.bAddFilterUI значение true
53 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
54 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
55 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USoundControlBusMix::StaticClass()->GetClassPathName())
56 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
57 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
60 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
62 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
63 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
65 Объявляет — TSharedRef<SWidget> ListWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
72 Вызывает SubMenuBuilder.AddWidget(ListWidget, FText::GetEmpty(), true)
```

<a id="sym-594245"></a>

## FAudioControlBusMixTrackEditor::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 84 · function

```
bool FAudioControlBusMixTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 84–87

```
86 Возвращает Type == UMovieSceneAudioControlBusMixTrack::StaticClass()
```

<a id="sym-594246"></a>

## FAudioControlBusMixTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 89 · function

```
bool FAudioControlBusMixTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 89–97

```
91 Если (InSequence && InSequence->IsTrackSupported(UMovieSceneAudioControlBusMixTrack::StaticClass()) == ETrackSupport::NotSupported)
93   Возвращает false
96 Возвращает InSequence && InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-594247"></a>

## FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 99 · function

```
void FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

AST · строки 99–138

```
101 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
103   Завершает вызов без значения
106 Вызывает FSlateApplication::Get().DismissAllMenus()
108 Объявляет — USoundControlBusMix* ControlBusMix = Cast<USoundControlBusMix>(InAssetData.GetAsset());
109 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
110 Если (!ControlBusMix || !MovieScene)
112   Завершает вызов без значения
115 Если (MovieScene->IsReadOnly())
117   Завершает вызов без значения
120 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAudioControlBusMixTrack_Transaction", "Add Control Bus Mix Track"));
122 Вызывает MovieScene->Modify()
123 Объявляет — UMovieSceneAudioControlBusMixTrack* NewTrack = MovieScene->AddTrack<UMovieSceneAudioControlBusMixTrack>();
125 Если (NewTrack == nullptr)
127   Вызывает UE_LOGF(LogMovieScene, Warning, "Control Bus Mix Track: New track could not be added for sequence %ls", *MovieScene->GetName())
128   Завершает вызов без значения
131 Объявляет — UMovieSceneSection* NewSection = NewTrack->AddNewControlBusMix(ControlBusMix);
132 Вызывает check(NewSection)
134 Если (GetSequencer().IsValid())
136   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-594248"></a>

## FAudioControlBusMixTrackEditor::HandleAssetAdded

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 140 · function

```
bool FAudioControlBusMixTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 140–154

```
142 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
144   Возвращает false
147 Объявляет — USoundControlBusMix* ControlBus = Cast<USoundControlBusMix>(Asset);
148 Если (ControlBus)
150   Вызывает AddControlBusAssetTrackToSequence(FAssetData(ControlBus))
153 Возвращает ControlBus != nullptr
```

<a id="sym-594249"></a>

## FAudioControlBusMixTrackEditor::GetIconBrush

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.cpp, строка 156 · function

```
const FSlateBrush * FAudioControlBusMixTrackEditor::GetIconBrush() const
```

AST · строки 156–159

```
158 Возвращает FSlateIconFinder::FindIconForClass(USoundControlBusMix::StaticClass()).GetIcon()
```

<a id="sym-594250"></a>

## FAudioControlBusMixTrackEditor::FAudioControlBusMixTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 20 · prototype

```
UE_API FAudioControlBusMixTrackEditor::FAudioControlBusMixTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594239)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-594251"></a>

## FAudioControlBusMixTrackEditor::~FAudioControlBusMixTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 23 · prototype

```
UE_API FAudioControlBusMixTrackEditor::~FAudioControlBusMixTrackEditor()
```

[Разбор связанной реализации](symbols-0595.md#sym-594240)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-594252"></a>

## FAudioControlBusMixTrackEditor::CreateTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 31 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FAudioControlBusMixTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594241)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-594253"></a>

## FAudioControlBusMixTrackEditor::GetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 35 · prototype

```
UE_API FText FAudioControlBusMixTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594242)

<a id="sym-594254"></a>

## FAudioControlBusMixTrackEditor::BuildAddTrackMenu

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 36 · prototype

```
UE_API void FAudioControlBusMixTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0595.md#sym-594243)

<a id="sym-594255"></a>

## FAudioControlBusMixTrackEditor::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 37 · prototype

```
UE_API bool FAudioControlBusMixTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594245)

<a id="sym-594256"></a>

## FAudioControlBusMixTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 38 · prototype

```
UE_API bool FAudioControlBusMixTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594246)

<a id="sym-594257"></a>

## FAudioControlBusMixTrackEditor::HandleAssetAdded

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 39 · prototype

```
UE_API bool FAudioControlBusMixTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0595.md#sym-594248)

<a id="sym-594258"></a>

## FAudioControlBusMixTrackEditor::GetIconBrush

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 40 · prototype

```
UE_API const FSlateBrush * FAudioControlBusMixTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594249)

<a id="sym-594259"></a>

## FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusMixTrackEditor.h, строка 44 · prototype

```
UE_API void FAudioControlBusMixTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594247)

Комментарий исходника

```
Add new control bus mix track to sequence
```

<a id="sym-594260"></a>

## FAudioControlBusTrackEditor::FAudioControlBusTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 17 · function

```
FAudioControlBusTrackEditor::FAudioControlBusTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 17–20

```
18 Инициализирует — : FAudioControlBusBaseTrackEditor(InSequencer)
19 Пустое тело функции.
```

<a id="sym-594261"></a>

## FAudioControlBusTrackEditor::~FAudioControlBusTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 22 · function

```
FAudioControlBusTrackEditor::~FAudioControlBusTrackEditor()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-594262"></a>

## FAudioControlBusTrackEditor::CreateTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FAudioControlBusTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 26–29

```
28 Возвращает MakeShareable(new FAudioControlBusTrackEditor(OwningSequencer))
```

<a id="sym-594263"></a>

## FAudioControlBusTrackEditor::GetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 31 · function

```
FText FAudioControlBusTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioControlBusTrackEditor_DisplayName", "Control Bus". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("AudioControlBusTrackEditor_DisplayName", "Control Bus")
```

<a id="sym-594264"></a>

## FAudioControlBusTrackEditor::BuildAddTrackMenu

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 36 · function

```
void FAudioControlBusTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 36–83

```
38 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
40   Завершает вызов без значения
43 Объявляет — auto SubMenuCallback = [this](FMenuBuilder& SubMenuBuilder) { TSharedPtr<ISequencer> Sequencer = GetSequencer(); UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr; FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateRaw(this, &FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence); AssetPickerConfig.OnAssetEnterPressed = FOnAssetEnterPressed::CreateRaw(this, &FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed); AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bAddFilterUI = true; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(USoundControlBus::StaticClass()->GetClassPathName()); AssetPickerConfig.SaveSettingsName = TEXT("SequencerAssetPicker"); AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence)); } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; TSharedRef<SWidget> ListWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; SubMenuBuilder.AddWidget(ListWidget, FText::GetEmpty(), true); };
76 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddTrack", "Control Bus Track"), LOCTEXT("AddTooltip", "Adds a new control track that can be used for mixing"), FNewMenuDelegate::CreateLambda(SubMenuCallback), false, FSlateIconFinder::FindIconForClass(USoundControlBus::StaticClass()) )
```

<a id="sym-594265"></a>

## FAudioControlBusTrackEditor::BuildAddTrackMenu::__anon4116c51e0102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 44 · function

```
FAudioControlBusTrackEditor::BuildAddTrackMenu::__anon4116c51e0102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 44–74

```
43 Захват лямбды — [this]
45 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
46 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
48 Объявляет — FAssetPickerConfig AssetPickerConfig;
50 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence)
51 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FAudioControlBusBaseTrackEditor::OnAudioControlBusAssetEnterPressed)
52 Записывает в AssetPickerConfig.bAllowNullSelection значение false
53 Записывает в AssetPickerConfig.bAddFilterUI значение true
54 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
55 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
56 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USoundControlBus::StaticClass()->GetClassPathName())
57 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
58 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
61 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
63 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
64 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
66 Объявляет — TSharedRef<SWidget> ListWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
73 Вызывает SubMenuBuilder.AddWidget(ListWidget, FText::GetEmpty(), true)
```

<a id="sym-594266"></a>

## FAudioControlBusTrackEditor::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 85 · function

```
bool FAudioControlBusTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 85–88

```
87 Возвращает Type == UMovieSceneAudioControlBusTrack::StaticClass()
```

<a id="sym-594267"></a>

## FAudioControlBusTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 90 · function

```
bool FAudioControlBusTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 90–98

```
92 Если (InSequence && InSequence->IsTrackSupported(UMovieSceneAudioControlBusTrack::StaticClass()) == ETrackSupport::NotSupported)
94   Возвращает false
97 Возвращает InSequence && InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-594268"></a>

## FAudioControlBusTrackEditor::GetIconBrush

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 100 · function

```
const FSlateBrush * FAudioControlBusTrackEditor::GetIconBrush() const
```

AST · строки 100–103

```
102 Возвращает FSlateIconFinder::FindIconForClass(USoundControlBus::StaticClass()).GetIcon()
```

<a id="sym-594269"></a>

## FAudioControlBusTrackEditor::HandleAssetAdded

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 105 · function

```
bool FAudioControlBusTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 105–119

```
107 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
109   Возвращает false
112 Объявляет — USoundControlBus* ControlBus = Cast<USoundControlBus>(Asset);
113 Если (ControlBus)
115   Вызывает AddControlBusAssetTrackToSequence(FAssetData(ControlBus))
118 Возвращает ControlBus != nullptr
```

<a id="sym-594270"></a>

## FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.cpp, строка 121 · function

```
void FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

AST · строки 121–160

```
123 Если (!CVarUseControlBusTracks || !CVarUseControlBusTracks->GetBool())
125   Завершает вызов без значения
128 Вызывает FSlateApplication::Get().DismissAllMenus()
130 Объявляет — USoundControlBus* ControlBus = Cast<USoundControlBus>(InAssetData.GetAsset());
131 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
132 Если (!ControlBus || !MovieScene)
134   Завершает вызов без значения
137 Если (MovieScene->IsReadOnly())
139   Завершает вызов без значения
142 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAudioControlBusTrack_Transaction", "Add Control Bus Track"));
144 Вызывает MovieScene->Modify()
145 Объявляет — UMovieSceneAudioControlBusTrack* NewTrack = MovieScene->AddTrack<UMovieSceneAudioControlBusTrack>();
147 Если (NewTrack == nullptr)
149   Вызывает UE_LOGF(LogMovieScene, Warning, "Control Bus Track: New track could not be added for sequence %ls", *MovieScene->GetName())
150   Завершает вызов без значения
153 Объявляет — UMovieSceneSection* NewSection = NewTrack->AddNewControlBus(ControlBus);
154 Вызывает check(NewSection)
156 Если (GetSequencer().IsValid())
158   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-594271"></a>

## FAudioControlBusTrackEditor::FAudioControlBusTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 20 · prototype

```
UE_API FAudioControlBusTrackEditor::FAudioControlBusTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594260)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-594272"></a>

## FAudioControlBusTrackEditor::~FAudioControlBusTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 23 · prototype

```
UE_API FAudioControlBusTrackEditor::~FAudioControlBusTrackEditor()
```

[Разбор связанной реализации](symbols-0595.md#sym-594261)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-594273"></a>

## FAudioControlBusTrackEditor::CreateTrackEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 31 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FAudioControlBusTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594262)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-594274"></a>

## FAudioControlBusTrackEditor::GetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 35 · prototype

```
UE_API FText FAudioControlBusTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594263)

<a id="sym-594275"></a>

## FAudioControlBusTrackEditor::BuildAddTrackMenu

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 36 · prototype

```
UE_API void FAudioControlBusTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0595.md#sym-594264)

<a id="sym-594276"></a>

## FAudioControlBusTrackEditor::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 37 · prototype

```
UE_API bool FAudioControlBusTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594266)

<a id="sym-594277"></a>

## FAudioControlBusTrackEditor::SupportsSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 38 · prototype

```
UE_API bool FAudioControlBusTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594267)

<a id="sym-594278"></a>

## FAudioControlBusTrackEditor::GetIconBrush

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 39 · prototype

```
UE_API const FSlateBrush * FAudioControlBusTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594268)

<a id="sym-594279"></a>

## FAudioControlBusTrackEditor::HandleAssetAdded

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 40 · prototype

```
UE_API bool FAudioControlBusTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0595.md#sym-594269)

<a id="sym-594280"></a>

## FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioControlBusTrackEditor.h, строка 44 · prototype

```
UE_API void FAudioControlBusTrackEditor::AddControlBusAssetTrackToSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594270)

Комментарий исходника

```
Add new control bus track to sequence
```

<a id="sym-594281"></a>

## USoundModulationClassTemplate::USoundModulationClassTemplate

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationClassTemplates.cpp, строка 6 · function

```
USoundModulationClassTemplate::USoundModulationClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : UPluginClassTemplate(ObjectInitializer)
9 Записывает в PluginName значение TEXT("AudioModulation")
```

<a id="sym-594282"></a>

## USoundModulationGeneratorClassTemplate::USoundModulationGeneratorClassTemplate

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationClassTemplates.cpp, строка 12 · function

```
USoundModulationGeneratorClassTemplate::USoundModulationGeneratorClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : USoundModulationClassTemplate(ObjectInitializer)
15 Вызывает SetGeneratedBaseClass(USoundModulationGenerator::StaticClass())
```

<a id="sym-594283"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioModulationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-594284"></a>

## AudioModulationEditor::AddAssetAction

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 44 · function

```
void AudioModulationEditor::AddAssetAction(IAssetTools & AssetTools,TArray<TSharedPtr<FAssetTypeActions_Base>> & AssetArray)
```

AST · строки 44–50

```
46 Объявляет — TSharedPtr<T> AssetAction = MakeShared<T>();
47 Объявляет — TSharedPtr<FAssetTypeActions_Base> AssetActionBase = StaticCastSharedPtr<FAssetTypeActions_Base>(AssetAction);
48 Вызывает AssetTools.RegisterAssetTypeActions(AssetAction.ToSharedRef())
49 Вызывает AssetArray.Add(AssetActionBase)
```

<a id="sym-594285"></a>

## FAudioModulationEditorModule::FAudioModulationEditorModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 53 · function

```
FAudioModulationEditorModule::FAudioModulationEditorModule()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-594286"></a>

## FAudioModulationEditorModule::GetModulationPatchMenuExtensibilityManager

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 57 · function

```
TSharedPtr<FExtensibilityManager> FAudioModulationEditorModule::GetModulationPatchMenuExtensibilityManager()
```

AST · строки 57–60

```
59 Возвращает ModulationPatchMenuExtensibilityManager
```

<a id="sym-594287"></a>

## FAudioModulationEditorModule::GetModulationPatchToolbarExtensibilityManager

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 62 · function

```
TSharedPtr<FExtensibilityManager> FAudioModulationEditorModule::GetModulationPatchToolbarExtensibilityManager()
```

AST · строки 62–65

```
64 Возвращает ModulationPatchToolBarExtensibilityManager
```

<a id="sym-594288"></a>

## FAudioModulationEditorModule::SetIcon

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 67 · function

```
void FAudioModulationEditorModule::SetIcon(const FString & ClassName)
```

AST · строки 67–79

```
69 Объявляет — static const FVector2D Icon16 = FVector2D(16.0f, 16.0f);
70 Объявляет — static const FVector2D Icon64 = FVector2D(64.0f, 64.0f);
72 Объявляет — static const FString IconDir = FPaths::EnginePluginsDir() / FString(TEXT("Runtime/AudioModulation/Content"));
74 Объявляет — const FString IconFileName16 = FString::Printf(TEXT("%s_16x.png"), *ClassName);
75 Объявляет — const FString IconFileName64 = FString::Printf(TEXT("%s_64x.png"), *ClassName);
77 Вызывает StyleSet->Set(*FString::Printf(TEXT("ClassIcon.%s"), *ClassName), new FSlateImageBrush(IconDir / IconFileName16, Icon16))
78 Вызывает StyleSet->Set(*FString::Printf(TEXT("ClassThumbnail.%s"), *ClassName), new FSlateImageBrush(IconDir / IconFileName64, Icon64))
```

<a id="sym-594289"></a>

## FAudioModulationEditorModule::StartupModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 81 · function

```
void FAudioModulationEditorModule::StartupModule()
```

AST · строки 81–157

```
84 Вызывает FModuleManager::LoadModuleChecked<FAudioModulationModule>("AudioModulation")
86 Объявляет — static const FName AudioModulationStyleName(TEXT("AudioModulationStyle"));
87 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(AudioModulationStyleName)
89 Записывает в ModulationPatchToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
90 Записывает в ModulationPatchMenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
92 Вызывает SetIcon(TEXT("SoundControlBus"))
93 Вызывает SetIcon(TEXT("SoundControlBusMix"))
94 Вызывает SetIcon(TEXT("SoundModulationGenerator"))
95 Вызывает SetIcon(TEXT("SoundModulationPatch"))
96 Вызывает SetIcon(TEXT("SoundModulationParameter"))
98 Вызывает RegisterCustomPropertyLayouts()
100 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::LoadModuleChecked<ICurveEditorModule>("CurveEditor");
101 Записывает в FModPatchCurveEditorModel::ModPatchViewId значение CurveEditorModule.RegisterView(FOnCreateCurveEditorView::CreateStatic( [](TWeakPtr<FCurveEditor> WeakCurveEditor) -> TSharedRef<SCurveEditorView> { return SNew(SModulationPatchEditorViewStacked, WeakCurveEditor); } ))
108 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
110 Объявляет — using namespace UE::MovieScene;
112 Ветка препроцессора — #if WITH_EDITOR
113   Если (GIsEditor)
115     Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
116     Записывает в AudioControlBusTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FAudioControlBusTrackEditor::CreateTrackEditor))
117     Записывает в AudioControlBusMixTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FAudioControlBusMixTrackEditor::CreateTrackEditor))
121 Ветка препроцессора — #if WITH_AUDIOMODULATION_METASOUND_SUPPORT
123   Объявляет — using namespace Metasound;
124   Объявляет — using namespace Metasound::Editor;
125   Объявляет — IMetasoundEditorModule& Module = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
126   Объявляет — TSharedRef<IMetaSoundGraphPanelPinFactory> PinFactory = Module.GetGraphPanelPinFactory();
127   Вызывает PinFactory->RegisterPin("Modulator")
128   Вызывает PinFactory->RegisterPin(CreateArrayTypeNameFromElementTypeName("Modulator"))
129   Вызывает PinFactory->RegisterPin("ModulationParameter")
130   Вызывает PinFactory->RegisterPin(CreateArrayTypeNameFromElementTypeName("ModulationParameter"))
136 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
150 Вызывает AssetRegistry.OnInMemoryAssetDeleted().AddLambda([](UObject* ObjectDeleted) { if (USoundModulationParameter* Parameter = Cast<USoundModulationParameter>(ObjectDeleted)) { Parameter->RemoveFromRoot(); } })
```

<a id="sym-594290"></a>

## FAudioModulationEditorModule::StartupModule::__anonbac096ba0102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 103 · function

```
TSharedRef<SCurveEditorView> FAudioModulationEditorModule::StartupModule::__anonbac096ba0102(TWeakPtr<FCurveEditor> WeakCurveEditor)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает SNew(SModulationPatchEditorViewStacked, WeakCurveEditor)
```

<a id="sym-594291"></a>

## FAudioModulationEditorModule::StartupModule::__anonbac096ba0202

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 151 · function

```
FAudioModulationEditorModule::StartupModule::__anonbac096ba0202(UObject* ObjectDeleted)
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — []
152 Если (USoundModulationParameter* Parameter = Cast<USoundModulationParameter>(ObjectDeleted))
154   Вызывает Parameter->RemoveFromRoot()
```

<a id="sym-594292"></a>

## FAudioModulationEditorModule::RegisterCustomPropertyLayouts

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 159 · function

```
void FAudioModulationEditorModule::RegisterCustomPropertyLayouts()
```

AST · строки 159–174

```
161 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
162 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SoundModulationTransform", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FSoundModulationTransformLayoutCustomization::MakeInstance))
165 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SoundModulationParameterSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FSoundModulationParameterSettingsLayoutCustomization::MakeInstance))
168 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SoundControlModulationPatch", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FSoundControlModulationPatchLayoutCustomization::MakeInstance))
171 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SoundControlBusMixStage", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FSoundControlBusMixStageLayoutCustomization::MakeInstance))
```

<a id="sym-594293"></a>

## FAudioModulationEditorModule::ShutdownModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 176 · function

```
void FAudioModulationEditorModule::ShutdownModule()
```

AST · строки 176–222

```
178 Вызывает ModulationPatchToolBarExtensibilityManager.Reset()
179 Вызывает ModulationPatchMenuExtensibilityManager.Reset()
181 Если (FModuleManager::Get().IsModuleLoaded(AudioModulationEditor::ToolName))
183   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(AudioModulationEditor::ToolName).Get();
184   Перебор — for (TSharedPtr<FAssetTypeActions_Base>& AssetAction : AssetActions)
186     Вызывает AssetTools.UnregisterAssetTypeActions(AssetAction.ToSharedRef())
189 Вызывает AssetActions.Reset()
191 Если (ICurveEditorModule* CurveEditorModule = FModuleManager::GetModulePtr<ICurveEditorModule>("CurveEditor"))
193   Вызывает CurveEditorModule->UnregisterView(FModPatchCurveEditorModel::ModPatchViewId)
196 Записывает в FModPatchCurveEditorModel::ModPatchViewId значение ECurveEditorViewID::Invalid
198 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
200 Ветка препроцессора — #if WITH_AUDIOMODULATION_METASOUND_SUPPORT
201   Если (FModuleManager::Get().IsModuleLoaded(Metasound::Editor::IMetasoundEditorModule::ModuleName))
203     Объявляет — using namespace Metasound;
204     Объявляет — using namespace Metasound::Editor;
205     Объявляет — IMetasoundEditorModule& Module = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
206     Объявляет — TSharedRef<IMetaSoundGraphPanelPinFactory> PinFactory = Module.GetGraphPanelPinFactory();
207     Вызывает PinFactory->UnregisterPin("Modulator")
208     Вызывает PinFactory->UnregisterPin(CreateArrayTypeNameFromElementTypeName("Modulator"))
209     Вызывает PinFactory->UnregisterPin("ModulationParameter")
210     Вызывает PinFactory->UnregisterPin(CreateArrayTypeNameFromElementTypeName("ModulationParameter"))
214 Ветка препроцессора — #if WITH_EDITOR
215   Если (GIsEditor)
217     Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
218     Вызывает SequencerModule.UnRegisterTrackEditor(AudioControlBusTrackCreateEditorHandle)
219     Вызывает SequencerModule.UnRegisterTrackEditor(AudioControlBusMixTrackCreateEditorHandle)
```

<a id="sym-594294"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.cpp, строка 224 · prototype

```
IMPLEMENT_MODULE(FAudioModulationEditorModule,AudioModulationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-594295"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioModulationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-594296"></a>

## FAudioModulationEditorModule::FAudioModulationEditorModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 18 · prototype

```
FAudioModulationEditorModule::FAudioModulationEditorModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594285)

<a id="sym-594297"></a>

## FAudioModulationEditorModule::GetModulationPatchMenuExtensibilityManager

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 20 · prototype

```
TSharedPtr<FExtensibilityManager> FAudioModulationEditorModule::GetModulationPatchMenuExtensibilityManager()
```

[Разбор связанной реализации](symbols-0595.md#sym-594286)

<a id="sym-594298"></a>

## FAudioModulationEditorModule::GetModulationPatchToolbarExtensibilityManager

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 21 · prototype

```
TSharedPtr<FExtensibilityManager> FAudioModulationEditorModule::GetModulationPatchToolbarExtensibilityManager()
```

[Разбор связанной реализации](symbols-0595.md#sym-594287)

<a id="sym-594299"></a>

## FAudioModulationEditorModule::StartupModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 23 · prototype

```
void FAudioModulationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594289)

<a id="sym-594300"></a>

## FAudioModulationEditorModule::RegisterCustomPropertyLayouts

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 25 · prototype

```
void FAudioModulationEditorModule::RegisterCustomPropertyLayouts()
```

[Разбор связанной реализации](symbols-0595.md#sym-594292)

<a id="sym-594301"></a>

## FAudioModulationEditorModule::ShutdownModule

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 27 · prototype

```
void FAudioModulationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594293)

<a id="sym-594302"></a>

## FAudioModulationEditorModule::SetIcon

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/AudioModulationEditor.h, строка 30 · prototype

```
void FAudioModulationEditorModule::SetIcon(const FString & ClassName)
```

[Разбор связанной реализации](symbols-0595.md#sym-594288)

<a id="sym-594303"></a>

## PatchCurveViewUtils::FormatLabel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 23 · function

```
void PatchCurveViewUtils::FormatLabel(const USoundModulationParameter & InParameter,const FNumberFormattingOptions & InNumFormatOptions,FText & InOutLabel)
```

AST · строки 23–38

```
25 Объявляет — const float NormalizedValue = FCString::Atof(*InOutLabel.ToString());
26 Объявляет — const float UnitValue = InParameter.ConvertNormalizedToUnit(NormalizedValue);
27 Объявляет — FText UnitLabel = FText::AsNumber(UnitValue, &InNumFormatOptions);
30 Если (InParameter.Settings.ValueNormalized == NormalizedValue)
32   Записывает в InOutLabel значение FText::Format(LOCTEXT("ModulationPatchCurveView_UnitFormat_Default", "{0} ({1}) (Default)"), UnitLabel, InOutLabel)
34 Иначе
36   Записывает в InOutLabel значение FText::Format(LOCTEXT("ModulationPatchCurveView_UnitFormat", "{0} ({1})"), UnitLabel, InOutLabel)
```

<a id="sym-594304"></a>

## SModulationPatchEditorViewStacked::FormatInputLabel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 41 · function

```
void SModulationPatchEditorViewStacked::FormatInputLabel(const WaveTable::Editor::FWaveTableCurveModel & EditorModel,const FNumberFormattingOptions & InLabelFormat,FText & InOutLabel) const
```

AST · строки 41–55

```
43 Если (const USoundModulationPatch* Patch = static_cast<const FModPatchCurveEditorModel&>(EditorModel).GetPatch())
45   Объявляет — const int32 Index = EditorModel.GetCurveIndex();
46   Объявляет — const FSoundControlModulationInput& Input = Patch->PatchSettings.Inputs[Index];
47   Если (const USoundControlBus* Bus = Input.Bus)
49     Если (const USoundModulationParameter* Parameter = Bus->Parameter)
51       Вызывает PatchCurveViewUtils::FormatLabel(*Parameter, InLabelFormat, InOutLabel)
```

<a id="sym-594305"></a>

## SModulationPatchEditorViewStacked::FormatOutputLabel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 57 · function

```
void SModulationPatchEditorViewStacked::FormatOutputLabel(const WaveTable::Editor::FWaveTableCurveModel & EditorModel,const FNumberFormattingOptions & InLabelFormat,FText & InOutLabel) const
```

AST · строки 57–66

```
59 Если (const USoundModulationPatch* Patch = static_cast<const FModPatchCurveEditorModel&>(EditorModel).GetPatch())
61   Если (const USoundModulationParameter* Parameter = Patch->PatchSettings.OutputParameter)
63     Вызывает PatchCurveViewUtils::FormatLabel(*Parameter, InLabelFormat, InOutLabel)
```

<a id="sym-594306"></a>

## SModulationPatchEditorViewStacked::FormatToolTipValue

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 68 · function

```
FText SModulationPatchEditorViewStacked::FormatToolTipValue(const FCurveModel & CurveModel,double EvaluatedValue) const
```

AST · строки 68–89

```
70 Объявляет — FNumberFormattingOptions FormatOptions;
71 Записывает в FormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
72 Объявляет — const FText NormalizedValue = FText::AsNumber(EvaluatedValue, &FormatOptions);
73 Объявляет — const FModPatchCurveEditorModel& PatchCurveModel = static_cast<const FModPatchCurveEditorModel&>(CurveModel);
74 Объявляет — const USoundModulationPatch* Patch = PatchCurveModel.GetPatch();
75 Объявляет — FText UnitValue;
76 Объявляет — FText UnitLabel;
77 Если (const TObjectPtr<USoundModulationParameter> Parameter = Patch->PatchSettings.OutputParameter)
79   Объявляет — const float Value = Parameter->ConvertNormalizedToUnit(EvaluatedValue);
82   Объявляет — const float MinMaxDiff = Parameter->GetUnitMax() - Parameter->GetUnitMin();
83   Объявляет — const int DiffDigits = FMath::Floor(FMath::LogX(10, FMath::Abs(MinMaxDiff)));
84   Записывает в FormatOptions.MaximumFractionalDigits значение FMath::Clamp(MaximumFractionalDigits - DiffDigits, 0, MaximumFractionalDigits)
85   Записывает в UnitValue значение FText::AsNumber(Value, &FormatOptions)
86   Записывает в UnitLabel значение Parameter->Settings.UnitDisplayName
88 Возвращает FText::Format(LOCTEXT("ModulationPatch_PointToolTipValue", "Value:  {0}{1} ({2})"), UnitValue, UnitLabel, NormalizedValue)
```

<a id="sym-594307"></a>

## FModPatchCurveEditorModel::FModPatchCurveEditorModel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 93 · function

```
FModPatchCurveEditorModel::FModPatchCurveEditorModel(FRichCurve & InRichCurve,UObject * InOwner,EWaveTableCurveSource InSource)
```

AST · строки 93–96

```
94 Инициализирует — : WaveTable::Editor::FWaveTableCurveModel(InRichCurve, InOwner, InSource)
95 Пустое тело функции.
```

<a id="sym-594308"></a>

## FModPatchCurveEditorModel::GetValueRange

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 98 · function

```
void FModPatchCurveEditorModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 98–118

```
100 Если (ParentObject.IsValid())
102   Если (USoundModulationPatch* Patch = CastChecked<USoundModulationPatch>(ParentObject))
104     Если (TObjectPtr<USoundModulationParameter> Parameter = Patch->PatchSettings.OutputParameter)
106       Если (!Parameter->IsModulationParameterClamped())
108         Объявляет — TRange<float> Range = Parameter->GetNormalizedLimits();
109         Записывает в MinValue значение Range.GetLowerBoundValue()
110         Записывает в MaxValue значение Range.GetUpperBoundValue()
111         Завершает вызов без значения
116 Записывает в MinValue значение 0.0f
117 Записывает в MaxValue значение 1.0f
```

<a id="sym-594309"></a>

## FModPatchCurveEditorModel::ShowDefaultDashedLine

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 120 · function

```
bool FModPatchCurveEditorModel::ShowDefaultDashedLine() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–123

```
122 Возвращает true
```

<a id="sym-594310"></a>

## FModPatchCurveEditorModel::GetDefaultDashedLineValue

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 125 · function

```
double FModPatchCurveEditorModel::GetDefaultDashedLineValue() const
```

AST · строки 125–135

```
127 Если (const USoundModulationPatch* Patch = GetPatch())
129   Если (Patch->PatchSettings.OutputParameter)
131     Возвращает Patch->PatchSettings.OutputParameter->Settings.ValueNormalized
134 Возвращает 1.0
```

<a id="sym-594311"></a>

## FModPatchCurveEditorModel::GetIsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 137 · function

```
bool FModPatchCurveEditorModel::GetIsBypassed() const
```

AST · строки 137–145

```
139 Если (const USoundModulationPatch* Patch = GetPatch())
141   Возвращает Patch->PatchSettings.bBypass
144 Возвращает true
```

<a id="sym-594312"></a>

## FModPatchCurveEditorModel::GetPatch

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 147 · function

```
USoundModulationPatch * FModPatchCurveEditorModel::GetPatch()
```

AST · строки 147–155

```
149 Если (ParentObject.IsValid())
151   Возвращает CastChecked<USoundModulationPatch>(ParentObject)
154 Возвращает nullptr
```

<a id="sym-594313"></a>

## FModPatchCurveEditorModel::GetPatch

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 157 · function

```
const USoundModulationPatch * FModPatchCurveEditorModel::GetPatch() const
```

AST · строки 157–165

```
159 Если (ParentObject.IsValid())
161   Возвращает CastChecked<const USoundModulationPatch>(ParentObject)
164 Возвращает nullptr
```

<a id="sym-594314"></a>

## FModPatchCurveEditorModel::RefreshCurveDescriptorText

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.cpp, строка 167 · function

```
void FModPatchCurveEditorModel::RefreshCurveDescriptorText(const FWaveTableTransform & InTransform,FText & OutShortDisplayName,FText & OutInputAxisName,FText & OutOutputAxisName)
```

AST · строки 167–195

```
169 Записывает в OutShortDisplayName значение LOCTEXT("ModulationCurveDisplayTitle_BusUnset", "Bus (Unset)")
170 Записывает в OutInputAxisName значение PatchCurveViewUtils::NormalizedAxisName
171 Записывает в OutOutputAxisName значение PatchCurveViewUtils::NormalizedAxisName
173 Если (const USoundModulationPatch* Patch = GetPatch())
175   Объявляет — const int32 Index = GetCurveIndex();
177   Объявляет — const FSoundControlModulationInput& Input = Patch->PatchSettings.Inputs[Index];
178   Если (const USoundControlBus* Bus = Input.GetBus())
180     Записывает в OutShortDisplayName значение FText::FromString(Bus->GetName())
182     Если (const USoundModulationParameter* Parameter = Bus->Parameter)
184       Объявляет — static const FText AxisNameFormat = LOCTEXT("ModulationCurveDisplayTitle_InputAxisNameFormat", "{0} ({1})");
185       Записывает в OutInputAxisName значение FText::Format(AxisNameFormat, FText::FromString(Parameter->GetName()), Parameter->Settings.UnitDisplayName)
189   Если (USoundModulationParameter* Parameter = Patch->PatchSettings.OutputParameter)
191     Объявляет — static const FText AxisNameFormat = LOCTEXT("ModulationCurveDisplayTitle_OutputAxisNameFormat", "{0} ({1})");
192     Записывает в OutOutputAxisName значение FText::Format(AxisNameFormat, FText::FromString(Parameter->GetName()), Parameter->Settings.UnitDisplayName)
```

<a id="sym-594315"></a>

## SModulationPatchEditorViewStacked::FormatInputLabel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 23 · prototype

```
void SModulationPatchEditorViewStacked::FormatInputLabel(const WaveTable::Editor::FWaveTableCurveModel & EditorModel,const FNumberFormattingOptions & InLabelFormat,FText & InOutLabel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594304)

<a id="sym-594316"></a>

## SModulationPatchEditorViewStacked::FormatOutputLabel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 24 · prototype

```
void SModulationPatchEditorViewStacked::FormatOutputLabel(const WaveTable::Editor::FWaveTableCurveModel & EditorModel,const FNumberFormattingOptions & InLabelFormat,FText & InOutLabel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594305)

<a id="sym-594317"></a>

## SModulationPatchEditorViewStacked::FormatToolTipValue

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 27 · prototype

```
FText SModulationPatchEditorViewStacked::FormatToolTipValue(const FCurveModel & CurveModel,double EvaluatedValue) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594306)

<a id="sym-594318"></a>

## FModPatchCurveEditorModel::FModPatchCurveEditorModel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 37 · prototype

```
FModPatchCurveEditorModel::FModPatchCurveEditorModel(FRichCurve & InRichCurve,UObject * InOwner,EWaveTableCurveSource InSource)
```

[Разбор связанной реализации](symbols-0595.md#sym-594307)

<a id="sym-594319"></a>

## FModPatchCurveEditorModel::RefreshCurveDescriptorText

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 39 · prototype

```
void FModPatchCurveEditorModel::RefreshCurveDescriptorText(const FWaveTableTransform & InTransform,FText & OutShortDisplayName,FText & OutInputAxisName,FText & OutOutputAxisName)
```

[Разбор связанной реализации](symbols-0595.md#sym-594314)

<a id="sym-594320"></a>

## FModPatchCurveEditorModel::GetViewId

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 41 · function

```
ECurveEditorViewID FModPatchCurveEditorModel::GetViewId() const
```

AST · строки 41–41

```
41 Возвращает ModPatchViewId
```

<a id="sym-594321"></a>

## FModPatchCurveEditorModel::GetCurveColor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 42 · function

```
FColor FModPatchCurveEditorModel::GetCurveColor() const
```

Возвращает результат UAudioModulationStyle::GetControlBusColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает UAudioModulationStyle::GetControlBusColor()
```

<a id="sym-594322"></a>

## FModPatchCurveEditorModel::GetPropertyEditorDisabled

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 43 · function

```
bool FModPatchCurveEditorModel::GetPropertyEditorDisabled() const
```

Возвращает результат GetIsBypassed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает GetIsBypassed()
```

<a id="sym-594323"></a>

## FModPatchCurveEditorModel::GetPropertyEditorDisabledText

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 44 · function

```
FText FModPatchCurveEditorModel::GetPropertyEditorDisabledText() const
```

Возвращает результат LOCTEXT с аргументами "ModulationPatchCurveEditorView_Bypassed", "Bypassed". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает LOCTEXT("ModulationPatchCurveEditorView_Bypassed", "Bypassed")
```

<a id="sym-594324"></a>

## FModPatchCurveEditorModel::GetValueRange

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 46 · prototype

```
void FModPatchCurveEditorModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594308)

<a id="sym-594325"></a>

## FModPatchCurveEditorModel::ShowDefaultDashedLine

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 48 · prototype

```
bool FModPatchCurveEditorModel::ShowDefaultDashedLine() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594309)

<a id="sym-594326"></a>

## FModPatchCurveEditorModel::GetDefaultDashedLineValue

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 49 · prototype

```
double FModPatchCurveEditorModel::GetDefaultDashedLineValue() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594310)

<a id="sym-594327"></a>

## FModPatchCurveEditorModel::GetIsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 51 · prototype

```
bool FModPatchCurveEditorModel::GetIsBypassed() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594311)

<a id="sym-594328"></a>

## FModPatchCurveEditorModel::GetPatch

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 53 · prototype

```
USoundModulationPatch * FModPatchCurveEditorModel::GetPatch()
```

[Разбор связанной реализации](symbols-0595.md#sym-594312)

<a id="sym-594329"></a>

## FModPatchCurveEditorModel::GetPatch

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchCurveEditorViewStacked.h, строка 54 · prototype

```
const USoundModulationPatch * FModPatchCurveEditorModel::GetPatch() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594313)

<a id="sym-594330"></a>

## FModulationPatchEditor::ConstructCurveModel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.cpp, строка 17 · function

```
TUniquePtr<WaveTable::Editor::FWaveTableCurveModel> FModulationPatchEditor::ConstructCurveModel(FRichCurve & InRichCurve,UObject * InParentObject,EWaveTableCurveSource InSource)
```

AST · строки 17–21

```
19 Объявляет — using namespace WaveTable::Editor;
20 Возвращает TUniquePtr<FWaveTableCurveModel>(new FModPatchCurveEditorModel(InRichCurve, GetEditingObject(), InSource))
```

<a id="sym-594331"></a>

## FModulationPatchEditor::GetIsPropertyEditorDisabled

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.cpp, строка 23 · function

```
bool FModulationPatchEditor::GetIsPropertyEditorDisabled() const
```

Возвращает результат GetIsBypassed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает GetIsBypassed()
```

<a id="sym-594332"></a>

## FModulationPatchEditor::GetIsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.cpp, строка 28 · function

```
bool FModulationPatchEditor::GetIsBypassed() const
```

AST · строки 28–36

```
30 Если (USoundModulationPatch* Patch = Cast<USoundModulationPatch>(GetEditingObject()))
32   Возвращает Patch->PatchSettings.bBypass
35 Возвращает false
```

<a id="sym-594333"></a>

## FModulationPatchEditor::GetNumTransforms

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.cpp, строка 38 · function

```
int32 FModulationPatchEditor::GetNumTransforms() const
```

AST · строки 38–46

```
40 Если (USoundModulationPatch* Patch = Cast<USoundModulationPatch>(GetEditingObject()))
42   Возвращает Patch->PatchSettings.Inputs.Num()
45 Возвращает 0
```

<a id="sym-594334"></a>

## FModulationPatchEditor::GetTransform

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.cpp, строка 48 · function

```
FWaveTableTransform * FModulationPatchEditor::GetTransform(int32 InTransformIndex) const
```

AST · строки 48–60

```
50 Если (USoundModulationPatch* Patch = Cast<USoundModulationPatch>(GetEditingObject()))
52   Объявляет — FSoundControlModulationPatch& Settings = Patch->PatchSettings;
53   Если (Settings.Inputs.IsValidIndex(InTransformIndex))
55     Возвращает &Settings.Inputs[InTransformIndex].Transform
59 Возвращает nullptr
```

<a id="sym-594335"></a>

## FModulationPatchEditor::FModulationPatchEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 12 · prototype

```
FModulationPatchEditor::FModulationPatchEditor()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594336"></a>

## FModulationPatchEditor::~FModulationPatchEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 13 · prototype

```
FModulationPatchEditor::~FModulationPatchEditor()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594337"></a>

## FModulationPatchEditor::GetIsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 16 · prototype

```
bool FModulationPatchEditor::GetIsBypassed() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594332)

<a id="sym-594338"></a>

## FModulationPatchEditor::GetIsPropertyEditorDisabled

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 17 · prototype

```
bool FModulationPatchEditor::GetIsPropertyEditorDisabled() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594331)

<a id="sym-594339"></a>

## FModulationPatchEditor::GetTransform

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 18 · prototype

```
FWaveTableTransform * FModulationPatchEditor::GetTransform(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594334)

<a id="sym-594340"></a>

## FModulationPatchEditor::GetNumTransforms

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 19 · prototype

```
int32 FModulationPatchEditor::GetNumTransforms() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594333)

<a id="sym-594341"></a>

## FModulationPatchEditor::ConstructCurveModel

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Editors/ModulationPatchEditor.h, строка 21 · prototype

```
TUniquePtr<WaveTable::Editor::FWaveTableCurveModel> FModulationPatchEditor::ConstructCurveModel(FRichCurve & InRichCurve,UObject * InParentObject,EWaveTableCurveSource InSource)
```

[Разбор связанной реализации](symbols-0595.md#sym-594330)

<a id="sym-594342"></a>

## USoundControlBusFactory::USoundControlBusFactory

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusFactory.cpp, строка 12 · function

```
USoundControlBusFactory::USoundControlBusFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение USoundControlBus::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditorImport значение false
18 Записывает в bEditAfterNew значение true
```

<a id="sym-594343"></a>

## USoundControlBusFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusFactory.cpp, строка 21 · function

```
UObject * USoundControlBusFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–33

```
23 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioModulation.ControlBusCreated"))
24 Объявляет — USoundControlBus* NewControlBus = NewObject<USoundControlBus>(InParent, Name, Flags);
25 Если (NewControlBus)
27   Если (const UAudioModulationSettings* ModulationSettings = GetDefault<UAudioModulationSettings>())
29     Записывает в NewControlBus->Parameter значение ModulationSettings->GetModulationParameter("Volume")
32 Возвращает NewControlBus
```

<a id="sym-594344"></a>

## USoundControlBusFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusFactory.h, строка 20 · prototype

```
UObject * USoundControlBusFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0595.md#sym-594343)

<a id="sym-594345"></a>

## USoundControlBusMixFactory::USoundControlBusMixFactory

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusMixFactory.cpp, строка 11 · function

```
USoundControlBusMixFactory::USoundControlBusMixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–18

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение USoundControlBusMix::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditorImport значение false
17 Записывает в bEditAfterNew значение true
```

<a id="sym-594346"></a>

## USoundControlBusMixFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusMixFactory.cpp, строка 20 · function

```
UObject * USoundControlBusMixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–24

```
22 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioModulation.ControlBusMixCreated"))
23 Возвращает NewObject<USoundControlBusMix>(InParent, Name, Flags)
```

<a id="sym-594347"></a>

## USoundControlBusMixFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundControlBusMixFactory.h, строка 16 · prototype

```
UObject * USoundControlBusMixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0595.md#sym-594346)

<a id="sym-594348"></a>

## AudioModulation::Editor::FGeneratorClassViewerFilter::FGeneratorClassViewerFilter

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 27 · function

```
AudioModulation::Editor::FGeneratorClassViewerFilter::FGeneratorClassViewerFilter()
```

AST · строки 27–31

```
28 Инициализирует — : DisallowedClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists)
30 Вызывает AllowedChildrenOfClasses.Add(USoundModulationGenerator::StaticClass())
```

<a id="sym-594349"></a>

## AudioModulation::Editor::FGeneratorClassViewerFilter::IsClassAllowed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 33 · function

```
bool AudioModulation::Editor::FGeneratorClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 33–37

```
35 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-594350"></a>

## AudioModulation::Editor::FGeneratorClassViewerFilter::IsUnloadedClassAllowed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 39 · function

```
bool AudioModulation::Editor::FGeneratorClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 39–43

```
41 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-594351"></a>

## USoundModulationGeneratorFactory::USoundModulationGeneratorFactory

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 48 · function

```
USoundModulationGeneratorFactory::USoundModulationGeneratorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–56

```
49 Инициализирует — : Super(ObjectInitializer)
51 Записывает в SupportedClass значение USoundModulationGenerator::StaticClass()
52 Записывает в bCreateNew значение true
53 Записывает в bEditorImport значение false
54 Записывает в bEditAfterNew значение true
55 Записывает в GeneratorClass значение nullptr
```

<a id="sym-594352"></a>

## USoundModulationGeneratorFactory::ConfigureProperties

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 58 · function

```
bool USoundModulationGeneratorFactory::ConfigureProperties()
```

AST · строки 58–75

```
60 Объявляет — using namespace AudioModulation::Editor;
62 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
64 Объявляет — FClassViewerInitializationOptions Options;
65 Вызывает Options.ClassFilters.Add(MakeShared<FGeneratorClassViewerFilter>())
66 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
68 Объявляет — const FText TitleText = LOCTEXT("CreateModulationGeneratorClassSelect", "Select Generator Class");
70 Объявляет — UClass* PickedClass = nullptr;
71 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, PickedClass, USoundModulationGenerator::StaticClass());
72 Записывает в GeneratorClass значение bPressedOk ? PickedClass : nullptr
74 Возвращает bPressedOk
```

<a id="sym-594353"></a>

## USoundModulationGeneratorFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.cpp, строка 77 · function

```
UObject * USoundModulationGeneratorFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 77–86

```
79 Если (GeneratorClass)
81   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioModulation.ModulationGeneratorCreated"))
82   Возвращает NewObject<USoundModulationGenerator>(InParent, GeneratorClass, InName, Flags)
85 Возвращает nullptr
```

<a id="sym-594354"></a>

## USoundModulationGeneratorFactory::ConfigureProperties

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.h, строка 20 · prototype

```
bool USoundModulationGeneratorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0595.md#sym-594352)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-594355"></a>

## USoundModulationGeneratorFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationGeneratorFactory.h, строка 21 · prototype

```
UObject * USoundModulationGeneratorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0595.md#sym-594353)

<a id="sym-594356"></a>

## FAssetClassParentFilter::IsClassAllowed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.cpp, строка 22 · function

```
bool FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 22–26

```
24 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-594357"></a>

## FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.cpp, строка 28 · function

```
bool FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 28–32

```
30 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-594358"></a>

## USoundModulationParameterFactory::USoundModulationParameterFactory

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.cpp, строка 35 · function

```
USoundModulationParameterFactory::USoundModulationParameterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–43

```
36 Инициализирует — : Super(ObjectInitializer)
38 Записывает в SupportedClass значение USoundModulationParameter::StaticClass()
39 Записывает в bCreateNew значение true
40 Записывает в bEditorImport значение false
41 Записывает в bEditAfterNew значение true
42 Записывает в ParameterClass значение nullptr
```

<a id="sym-594359"></a>

## USoundModulationParameterFactory::ConfigureProperties

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.cpp, строка 45 · function

```
bool USoundModulationParameterFactory::ConfigureProperties()
```

AST · строки 45–69

```
47 Записывает в ParameterClass значение nullptr
49 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
50 Объявляет — FClassViewerInitializationOptions Options;
51 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
53 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShared<FAssetClassParentFilter>();
54 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
56 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
57 Вызывает Filter->AllowedChildrenOfClasses.Add(USoundModulationParameter::StaticClass())
59 Объявляет — const FText TitleText = NSLOCTEXT("AudioModulation", "CreateSoundModulationParameterOptions", "Select Parameter Class");
60 Объявляет — UClass* ChosenClass = nullptr;
61 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, USoundModulationParameter::StaticClass());
63 Если (bPressedOk)
65   Записывает в ParameterClass значение ChosenClass
68 Возвращает bPressedOk
```

<a id="sym-594360"></a>

## USoundModulationParameterFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.cpp, строка 71 · function

```
UObject * USoundModulationParameterFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 71–82

```
73 Объявляет — USoundModulationParameter* NewParameter = nullptr;
74 Если (ParameterClass != nullptr)
76   Записывает в NewParameter значение NewObject<USoundModulationParameter>(InParent, ParameterClass, InName, Flags)
78   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioModulation.ModulationParameterCreated"))
81 Возвращает NewParameter
```

<a id="sym-594361"></a>

## USoundModulationParameterFactory::ConfigureProperties

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.h, строка 15 · prototype

```
bool USoundModulationParameterFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0595.md#sym-594359)

<a id="sym-594362"></a>

## USoundModulationParameterFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationParameterFactory.h, строка 16 · prototype

```
UObject * USoundModulationParameterFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0595.md#sym-594360)

<a id="sym-594363"></a>

## USoundModulationPatchFactory::USoundModulationPatchFactory

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationPatchFactory.cpp, строка 10 · function

```
USoundModulationPatchFactory::USoundModulationPatchFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение USoundModulationPatch::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditorImport значение false
16 Записывает в bEditAfterNew значение true
```

<a id="sym-594364"></a>

## USoundModulationPatchFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationPatchFactory.cpp, строка 19 · function

```
UObject * USoundModulationPatchFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–38

```
21 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioModulation.ParameterPatchCreated"))
22 Объявляет — USoundModulationPatch* NewPatch = NewObject<USoundModulationPatch>(InParent, Name, Flags);
24 Если (NewPatch)
26   Записывает в NewPatch->PatchSettings.bBypass значение false
28   Объявляет — FSoundControlModulationInput DefaultInput;
30   Записывает в DefaultInput.Transform.Curve значение EWaveTableCurve::Custom
31   Вызывает DefaultInput.Transform.CurveCustom.AddKey(0.0f, 0.0f)
32   Вызывает DefaultInput.Transform.CurveCustom.AddKey(1.0f, 1.0f)
34   Вызывает NewPatch->PatchSettings.Inputs.Add(DefaultInput)
37 Возвращает NewPatch
```

<a id="sym-594365"></a>

## USoundModulationPatchFactory::FactoryCreateNew

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Factories/SoundModulationPatchFactory.h, строка 17 · prototype

```
UObject * USoundModulationPatchFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0595.md#sym-594364)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-594366"></a>

## AudioModulationEditorUtils::GetParameterFromBus

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 39 · function

```
USoundModulationParameter * AudioModulationEditorUtils::GetParameterFromBus(TSharedRef<IPropertyHandle> BusHandle)
```

AST · строки 39–51

```
41 Объявляет — UObject* Object = nullptr;
42 Если (BusHandle->GetValue(Object) == FPropertyAccess::Success)
44   Если (USoundControlBus* ControlBus = Cast<USoundControlBus>(Object))
46     Возвращает ControlBus->Parameter
50 Возвращает nullptr
```

<a id="sym-594367"></a>

## AudioModulationEditorUtils::HandleConvertNormalizedToUnit

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 53 · function

```
void AudioModulationEditorUtils::HandleConvertNormalizedToUnit(TSharedRef<IPropertyHandle> BusHandle,TSharedRef<IPropertyHandle> NormalizedValueHandle,TSharedRef<IPropertyHandle> UnitValueHandle)
```

AST · строки 53–73

```
55 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
57   Если (Parameter->RequiresUnitConversion())
59     Объявляет — float NormalizedValue = 1.0f;
60     Если (NormalizedValueHandle->GetValue(NormalizedValue) == FPropertyAccess::Success)
62       Объявляет — const float UnitValue = Parameter->ConvertNormalizedToUnit(NormalizedValue);
63       Вызывает UnitValueHandle->SetValue(UnitValue, EPropertyValueSetFlags::NotTransactable)
66   Иначе
68     Объявляет — float NormalizedValue = 1.0f;
69     Вызывает NormalizedValueHandle->GetValue(NormalizedValue)
70     Вызывает UnitValueHandle->SetValue(NormalizedValue)
```

<a id="sym-594368"></a>

## AudioModulationEditorUtils::HandleConvertUnitToNormalized

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 75 · function

```
void AudioModulationEditorUtils::HandleConvertUnitToNormalized(TSharedRef<IPropertyHandle> BusHandle,TSharedRef<IPropertyHandle> UnitValueHandle,TSharedRef<IPropertyHandle> NormalizedValueHandle)
```

AST · строки 75–95

```
77 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
79   Если (Parameter->RequiresUnitConversion())
81     Объявляет — float UnitValue = 1.0f;
82     Если (UnitValueHandle->GetValue(UnitValue) == FPropertyAccess::Success)
84       Объявляет — const float NormalizedValue = Parameter->ConvertUnitToNormalized(UnitValue);
85       Вызывает NormalizedValueHandle->SetValue(NormalizedValue)
88   Иначе
90     Объявляет — float UnitValue = 1.0f;
91     Вызывает UnitValueHandle->GetValue(UnitValue)
92     Вызывает NormalizedValueHandle->SetValue(UnitValue)
```

<a id="sym-594369"></a>

## AudioModulationEditorUtils::HandleSetDefault

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 97 · function

```
void AudioModulationEditorUtils::HandleSetDefault(TSharedRef<IPropertyHandle> BusHandle,TSharedRef<IPropertyHandle> UnitValueHandle,TSharedRef<IPropertyHandle> NormalizedValueHandle)
```

AST · строки 97–113

```
99 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
101   Вызывает NormalizedValueHandle->SetValue(Parameter->Settings.ValueNormalized)
102   Вызывает UnitValueHandle->SetValue(Parameter->GetUnitDefault())
104 Иначе
106   Объявляет — const Audio::FModulationParameter& DefaultParam = Audio::GetDefaultModulationParameter();
108   Объявляет — float NormalizedValue = 1.0f;
109   Вызывает DefaultParam.GetDefaultNormalizedConversionFunction()(NormalizedValue)
110   Вызывает NormalizedValueHandle->SetValue(NormalizedValue)
111   Вызывает UnitValueHandle->SetValue(DefaultParam.DefaultValue)
```

<a id="sym-594370"></a>

## AudioModulationEditorUtils::HandleIsDefaultValue

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 115 · function

```
bool AudioModulationEditorUtils::HandleIsDefaultValue(TSharedRef<IPropertyHandle> BusHandle,TSharedRef<IPropertyHandle> NormalizedValueHandle)
```

AST · строки 115–126

```
117 Объявляет — float ValueNormalized = 1.0f;
118 Вызывает NormalizedValueHandle->GetValue(ValueNormalized)
120 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
122   Возвращает FMath::IsNearlyEqual(Parameter->Settings.ValueNormalized, ValueNormalized)
125 Возвращает FMath::IsNearlyEqual(ValueNormalized, 1.0f)
```

<a id="sym-594371"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 129 · function

```
void FSoundControlBusMixStageLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 129–192

```
131 Операция — HeaderRow.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.4f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() .MinDesiredWidth(300.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.4f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda( [StructPropertyHandle]() { constexpr bool bRecurse = false; if (TSharedPtr<IPropertyHandle> BusProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus), bRecurse)) { const UObject* BusObject = nullptr; if (BusProperty->GetValue(BusObject) == FPropertyAccess::Success) { return FText::AsCultureInvariant(GetNameSafe(BusObject)); } } return FText::Format(LOCTEXT("BusMixStageHeader_Format", "Bus Stage {0}"), StructPropertyHandle->GetPropertyDisplayName()); } ) .ToolTipText_Lambda( [StructPropertyHandle]() { constexpr bool bRecurse = false; if (TSharedPtr<IPropertyHandle> BusProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus), bRecurse)) { const UObject* BusObject = nullptr; if (BusProperty->GetValue(BusObject) == FPropertyAccess::Success) { if (BusObject != nullptr) { UPackage* Package = BusObject->GetPackage(); return FText::AsCultureInvariant(GetPathNameSafe(Package ? (UObject*)Package : BusObject)); } return FText::GetEmpty(); } } return StructPropertyHandle->GetToolTipText(); } ) ] ]
```

<a id="sym-594372"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeHeader::__anonace1c7b90102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 155 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeHeader::__anonace1c7b90102()
```

Лямбда AST · строки 155–167

```
154 Захват лямбды — [StructPropertyHandle]
156 Объявляет — constexpr bool bRecurse = false;
157 Если (TSharedPtr<IPropertyHandle> BusProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus), bRecurse))
159   Объявляет — const UObject* BusObject = nullptr;
160   Если (BusProperty->GetValue(BusObject) == FPropertyAccess::Success)
162     Возвращает FText::AsCultureInvariant(GetNameSafe(BusObject))
166 Возвращает FText::Format(LOCTEXT("BusMixStageHeader_Format", "Bus Stage {0}"), StructPropertyHandle->GetPropertyDisplayName())
```

<a id="sym-594373"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeHeader::__anonace1c7b90202

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 171 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeHeader::__anonace1c7b90202()
```

Лямбда AST · строки 171–188

```
170 Захват лямбды — [StructPropertyHandle]
172 Объявляет — constexpr bool bRecurse = false;
173 Если (TSharedPtr<IPropertyHandle> BusProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus), bRecurse))
175   Объявляет — const UObject* BusObject = nullptr;
176   Если (BusProperty->GetValue(BusObject) == FPropertyAccess::Success)
178     Если (BusObject != nullptr)
180       Объявляет — UPackage* Package = BusObject->GetPackage();
181       Возвращает FText::AsCultureInvariant(GetPathNameSafe(Package ? (UObject*)Package : BusObject))
183     Возвращает FText::GetEmpty()
187 Возвращает StructPropertyHandle->GetToolTipText()
```

<a id="sym-594374"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 194 · function

```
void FSoundControlBusMixStageLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 194–334

```
196 Объявляет — uint32 NumChildren;
197 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
199 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
201 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
203   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
204   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
205   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
208 Объявляет — TSharedRef<IPropertyHandle> BusHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus)).ToSharedRef();
209 Объявляет — TSharedRef<IPropertyHandle> NormalizedValueHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetValue)).ToSharedRef();
210 Объявляет — TSharedRef<IPropertyHandle> UnitValueHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetUnitValue)).ToSharedRef();
212 Объявляет — auto ResetLambda = [BusHandle, NormalizedValueHandle, UnitValueHandle]() { AudioModulationEditorUtils::HandleSetDefault(BusHandle, UnitValueHandle, NormalizedValueHandle); };
217 Вызывает BusHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda(ResetLambda))
218 Вызывает BusHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda(ResetLambda))
219 Вызывает ChildBuilder.AddProperty(BusHandle)
222 Вызывает AudioModulationEditorUtils::HandleConvertNormalizedToUnit(BusHandle, NormalizedValueHandle, UnitValueHandle)
224 Вызывает NormalizedValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([BusHandle, NormalizedValueHandle, UnitValueHandle]() { AudioModulationEditorUtils::HandleConvertNormalizedToUnit(BusHandle, NormalizedValueHandle, UnitValueHandle); }))
229 Вызывает UnitValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([BusHandle, UnitValueHandle, NormalizedValueHandle]() { AudioModulationEditorUtils::HandleConvertUnitToNormalized(BusHandle, UnitValueHandle, NormalizedValueHandle); AudioModulationEditorUtils::HandleConvertNormalizedToUnit(BusHandle, NormalizedValueHandle, UnitValueHandle); }))
235 Объявляет — FResetToDefaultOverride ResetToDefault = FResetToDefaultOverride::Create( TAttribute<bool>::Create([BusHandle, NormalizedValueHandle]() { return !AudioModulationEditorUtils::HandleIsDefaultValue(BusHandle, NormalizedValueHandle); }), FSimpleDelegate::CreateLambda(ResetLambda) );
243 Объявляет — TSharedRef<SWidget> UnitValueWidget = UnitValueHandle->CreatePropertyValueWidget();
244 Объявляет — TSharedRef<SWidget> NormalizedValueWidget = NormalizedValueHandle->CreatePropertyValueWidget();
245 Вызывает NormalizedValueWidget->SetVisibility(TAttribute<EVisibility>::Create([BusHandle]() { if (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle)) { return Parameter->RequiresUnitConversion() ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; }))
255 Вызывает ChildBuilder.AddCustomRow(StructPropertyHandle->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BusModulationValue_MixValueName", "Value")) .ToolTipText(LOCTEXT("BusModulationValue_MixValueTooltip", "Value the mix stage is set to. If the bus's parameter has a unit conversion (eg. dB), there will be a unit value followed by a normalized (0-1) value. Changing one will update the other to have the corresponding value.")) ] .ValueContent() .MinDesiredWidth(300.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.455f) .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ UnitValueWidget ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(TAttribute<FText>::Create([BusHandle]() { USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle); if (Parameter) { return Parameter->Settings.UnitDisplayName; } return FText(); })) .Visibility(TAttribute<EVisibility>::Create([BusHandle]() { if (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle)) { return Parameter->Settings.UnitDisplayName.IsEmptyOrWhitespace() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Visible; })) ] + SHorizontalBox::Slot() .FillWidth(0.4f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ NormalizedValueWidget ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SoundModulationControl_UnitValueNormalized", "Normalized")) .Visibility(TAttribute<EVisibility>::Create([BusHandle]() { if (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle)) { return Parameter->RequiresUnitConversion() ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; })) ] ] .OverrideResetToDefault(ResetToDefault)
329 Объявляет — TSharedRef<IPropertyHandle> AttackTimeHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, AttackTime)).ToSharedRef();
330 Вызывает ChildBuilder.AddProperty(AttackTimeHandle)
332 Объявляет — TSharedRef<IPropertyHandle> ReleaseTimeHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, ReleaseTime)).ToSharedRef();
333 Вызывает ChildBuilder.AddProperty(ReleaseTimeHandle)
```

<a id="sym-594375"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90302

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 213 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90302()
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [BusHandle, NormalizedValueHandle, UnitValueHandle]
214 Вызывает AudioModulationEditorUtils::HandleSetDefault(BusHandle, UnitValueHandle, NormalizedValueHandle)
```

<a id="sym-594376"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90402

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 225 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90402()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [BusHandle, NormalizedValueHandle, UnitValueHandle]
226 Вызывает AudioModulationEditorUtils::HandleConvertNormalizedToUnit(BusHandle, NormalizedValueHandle, UnitValueHandle)
```

<a id="sym-594377"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90502

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 230 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90502()
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [BusHandle, UnitValueHandle, NormalizedValueHandle]
231 Вызывает AudioModulationEditorUtils::HandleConvertUnitToNormalized(BusHandle, UnitValueHandle, NormalizedValueHandle)
232 Вызывает AudioModulationEditorUtils::HandleConvertNormalizedToUnit(BusHandle, NormalizedValueHandle, UnitValueHandle)
```

<a id="sym-594378"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90602

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 237 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90602()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [BusHandle, NormalizedValueHandle]
238 Возвращает !AudioModulationEditorUtils::HandleIsDefaultValue(BusHandle, NormalizedValueHandle)
```

<a id="sym-594379"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90702

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 246 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90702()
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [BusHandle]
247 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
249   Возвращает Parameter->RequiresUnitConversion() ? EVisibility::Visible : EVisibility::Hidden
252 Возвращает EVisibility::Hidden
```

<a id="sym-594380"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90802

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 282 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90802()
```

Лямбда AST · строки 282–290

```
281 Захват лямбды — [BusHandle]
283 Объявляет — USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle);
284 Если (Parameter)
286   Возвращает Parameter->Settings.UnitDisplayName
289 Возвращает FText()
```

<a id="sym-594381"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90902

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 292 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90902()
```

Лямбда AST · строки 292–299

```
291 Захват лямбды — [BusHandle]
293 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
295   Возвращает Parameter->Settings.UnitDisplayName.IsEmptyOrWhitespace() ? EVisibility::Collapsed : EVisibility::Visible
298 Возвращает EVisibility::Visible
```

<a id="sym-594382"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90a02

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.cpp, строка 317 · function

```
FSoundControlBusMixStageLayoutCustomization::CustomizeChildren::__anonace1c7b90a02()
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [BusHandle]
318 Если (USoundModulationParameter* Parameter = AudioModulationEditorUtils::GetParameterFromBus(BusHandle))
320   Возвращает Parameter->RequiresUnitConversion() ? EVisibility::Visible : EVisibility::Hidden
323 Возвращает EVisibility::Hidden
```

<a id="sym-594383"></a>

## FSoundControlBusMixStageLayoutCustomization::MakeInstance

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundControlBusMixStageLayoutCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FSoundControlBusMixStageLayoutCustomization>()
```

<a id="sym-594384"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.h, строка 23 · prototype

```
void FSoundControlBusMixStageLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594371)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-594385"></a>

## FSoundControlBusMixStageLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlBusMixStageLayout.h, строка 24 · prototype

```
void FSoundControlBusMixStageLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594374)

<a id="sym-594386"></a>

## AudioModulationEditorUtils::GetPropertyHandleMap

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.cpp, строка 20 · function

```
void AudioModulationEditorUtils::GetPropertyHandleMap(TSharedRef<IPropertyHandle> StructPropertyHandle,TMap<FName,TSharedPtr<IPropertyHandle>> & PropertyHandles)
```

AST · строки 20–31

```
22 Объявляет — uint32 NumChildren;
23 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
25 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
27   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
28   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
29   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
```

<a id="sym-594387"></a>

## AudioModulationEditorUtils::GetMismatchedBuses

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.cpp, строка 33 · function

```
TArray<USoundControlBus * > AudioModulationEditorUtils::GetMismatchedBuses(TSharedRef<IPropertyHandle> InputsHandle,const USoundModulationParameter * InputParameter)
```

AST · строки 33–66

```
35 Объявляет — uint32 NumInputs;
36 Объявляет — TSharedPtr<IPropertyHandleArray> InputArray = InputsHandle->AsArray();
37 Вызывает InputArray->GetNumElements(NumInputs)
39 Если (!InputParameter)
41   Возвращает TArray<USoundControlBus*>()
44 Объявляет — TArray<USoundControlBus*> MismatchBuses;
45 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
47   Объявляет — TSharedRef<IPropertyHandle> Input = InputArray->GetElement(static_cast<int32>(i));
48   Объявляет — TSharedRef<IPropertyHandle> BusInputHandle = Input->GetChildHandle("Bus", false /* bRecurse */).ToSharedRef();
49   Объявляет — UObject* LinkedObj = nullptr;
50   Если (BusInputHandle->GetValue(LinkedObj) == FPropertyAccess::Success)
52     Если (USoundControlBus* Bus = Cast<USoundControlBus>(LinkedObj))
54       Если (Bus->Parameter)
56         Если (Bus->Parameter != nullptr && Bus->Parameter != InputParameter)
58           Вызывает MismatchBuses.Add(Bus)
65 Возвращает MismatchBuses
```

<a id="sym-594388"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.cpp, строка 69 · function

```
void FSoundControlModulationPatchLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 69–88

```
71 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
72 Вызывает AudioModulationEditorUtils::GetPropertyHandleMap(StructPropertyHandle, PropertyHandles)
74 Объявляет — TSharedRef<IPropertyHandle> BypassHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundControlModulationPatch, bBypass)).ToSharedRef();
75 Объявляет — TSharedRef<IPropertyHandle> InputsHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundControlModulationPatch, Inputs)).ToSharedRef();
76 Объявляет — TSharedRef<IPropertyHandle> ParameterHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundControlModulationPatch, OutputParameter)).ToSharedRef();
78 Объявляет — TAttribute<bool> EditCondition = TAttribute<bool>::Create([this, BypassHandle]() { bool bIsBypassed = false; BypassHandle->GetValue(bIsBypassed); return !bIsBypassed; });
85 Вызывает ChildBuilder.AddProperty(BypassHandle)
86 Вызывает ChildBuilder.AddProperty(ParameterHandle).EditCondition(EditCondition, nullptr)
87 Вызывает ChildBuilder.AddProperty(InputsHandle).EditCondition(EditCondition, nullptr)
```

<a id="sym-594389"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeChildren::__anonae3623d90102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.cpp, строка 79 · function

```
FSoundControlModulationPatchLayoutCustomization::CustomizeChildren::__anonae3623d90102()
```

Лямбда AST · строки 79–83

```
78 Захват лямбды — [this, BypassHandle]
80 Объявляет — bool bIsBypassed = false;
81 Вызывает BypassHandle->GetValue(bIsBypassed)
82 Возвращает !bIsBypassed
```

<a id="sym-594390"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.cpp, строка 90 · function

```
void FSoundControlModulationPatchLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-594391"></a>

## FSoundControlModulationPatchLayoutCustomization::MakeInstance

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundControlModulationPatchLayoutCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FSoundControlModulationPatchLayoutCustomization>()
```

<a id="sym-594392"></a>

## FSoundControlModulationPatchLayoutCustomization::AddPatchProperties

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.h, строка 28 · function

```
void FSoundControlModulationPatchLayoutCustomization::AddPatchProperties(TAttribute<EVisibility> VisibilityAttribute,TMap<FName,TSharedPtr<IPropertyHandle>> & PropertyHandles,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 28–37

```
30 Объявляет — TSharedPtr<IPropertyHandle>InputsHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(T, Inputs));
31 Вызывает ChildBuilder.AddProperty(InputsHandle.ToSharedRef()) .Visibility(VisibilityAttribute)
34 Объявляет — TSharedPtr<IPropertyHandle>OutputHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(T, Output));
35 Вызывает ChildBuilder.AddProperty(OutputHandle.ToSharedRef()) .Visibility(VisibilityAttribute)
```

<a id="sym-594393"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.h, строка 40 · prototype

```
void FSoundControlModulationPatchLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594390)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-594394"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.h, строка 41 · prototype

```
void FSoundControlModulationPatchLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594388)

<a id="sym-594395"></a>

## FSoundControlModulationPatchLayoutCustomization::CustomizeControl

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundControlModulationPatchLayout.h, строка 44 · prototype

```
TAttribute<EVisibility> FSoundControlModulationPatchLayoutCustomization::CustomizeControl(TMap<FName,TSharedPtr<IPropertyHandle>> & PropertyHandles,IDetailChildrenBuilder & ChildBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-594396"></a>

## ModParamSettingsUtils::GetStructParameter

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 37 · function

```
USoundModulationParameter * ModParamSettingsUtils::GetStructParameter(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 37–44

```
39 Объявляет — TArray<UObject*> Objects;
40 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
42 Вызывает check(Objects.Num() == 1)
43 Возвращает CastChecked<USoundModulationParameter>(Objects[0])
```

<a id="sym-594397"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 47 · function

```
void FSoundModulationParameterSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-594398"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 51 · function

```
void FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–183

```
53 Объявляет — uint32 NumChildren;
54 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
56 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
58 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
60   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
61   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
62   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
65 Объявляет — TSharedRef<IPropertyHandle> NormalizedValueHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationParameterSettings, ValueNormalized)).ToSharedRef();
66 Объявляет — TSharedRef<IPropertyHandle> UnitValueHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationParameterSettings, ValueUnit)).ToSharedRef();
67 Объявляет — TSharedRef<IPropertyHandle> UnitDisplayNameHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationParameterSettings, UnitDisplayName)).ToSharedRef();
68 Объявляет — TSharedRef<IPropertyHandle> ClampToNormalizedHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationParameterSettings, bClampToNormalizedRange)).ToSharedRef();
71 Объявляет — USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle);
72 Вызывает ensure(Parameter)
74 Если (Parameter && Parameter->RequiresUnitConversion())
77   Вызывает Parameter->RefreshUnitValue()
79   Вызывает UnitValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([StructPropertyHandle]() { if (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle)) { Parameter->RefreshNormalizedValue(); Parameter->RefreshUnitValue(); } }))
88   Вызывает NormalizedValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([StructPropertyHandle]() { if (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle)) { Parameter->RefreshUnitValue(); } }))
96   Операция — ChildBuilder.AddCustomRow(StructPropertyHandle->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("BusModulationValue_DisplayNameFormat", "Default {0} Value "), StructPropertyHandle->GetPropertyDisplayName())) .ToolTipText(UnitValueHandle->GetToolTipText()) .IsEnabled(false) ] .ValueContent() .MinDesiredWidth(300.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.4f) .Padding(1.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ UnitValueHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(TAttribute<FText>::Create([StructPropertyHandle]() { if (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle)) { if (Parameter->RequiresUnitConversion()) { return Parameter->Settings.UnitDisplayName; } } return FText(); })) ] + SHorizontalBox::Slot() .FillWidth(0.4f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ NormalizedValueHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SoundModulationControl_UnitValueNormalized", "Normalized")) .IsEnabled(false) ] ]
155 Иначе
157   Операция — ChildBuilder.AddCustomRow(StructPropertyHandle->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("BusModulationValue_DisplayNameFormat", "Default {0} Value "), StructPropertyHandle->GetPropertyDisplayName())) .ToolTipText(StructPropertyHandle->GetToolTipText()) .IsEnabled(false) ] .ValueContent() [ NormalizedValueHandle->CreatePropertyValueWidget() ]
172 Объявляет — TAttribute<bool> EditCondition = TAttribute<bool>::Create([Parameter]() { if (Parameter) { return Parameter->Settings.bShowClampOption; } return false; });
181 Вызывает ChildBuilder.AddProperty(UnitDisplayNameHandle)
182 Вызывает ChildBuilder.AddProperty(ClampToNormalizedHandle).EditCondition(EditCondition, nullptr)
```

<a id="sym-594399"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0102

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 80 · function

```
FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0102()
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — [StructPropertyHandle]
81 Если (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle))
83   Вызывает Parameter->RefreshNormalizedValue()
84   Вызывает Parameter->RefreshUnitValue()
```

<a id="sym-594400"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0202

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 89 · function

```
FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0202()
```

Лямбда AST · строки 89–94

```
88 Захват лямбды — [StructPropertyHandle]
90 Если (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle))
92   Вызывает Parameter->RefreshUnitValue()
```

<a id="sym-594401"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0302

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 124 · function

```
FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0302()
```

Лямбда AST · строки 124–133

```
123 Захват лямбды — [StructPropertyHandle]
125 Если (USoundModulationParameter* Parameter = ModParamSettingsUtils::GetStructParameter(StructPropertyHandle))
127   Если (Parameter->RequiresUnitConversion())
129     Возвращает Parameter->Settings.UnitDisplayName
132 Возвращает FText()
```

<a id="sym-594402"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0402

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.cpp, строка 173 · function

```
FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren::__anonf4f833da0402()
```

Лямбда AST · строки 173–179

```
172 Захват лямбды — [Parameter]
174 Если (Parameter)
176   Возвращает Parameter->Settings.bShowClampOption
178 Возвращает false
```

<a id="sym-594403"></a>

## FSoundModulationParameterSettingsLayoutCustomization::MakeInstance

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundModulationParameterSettingsLayoutCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FSoundModulationParameterSettingsLayoutCustomization>()
```

<a id="sym-594404"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeHeader

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.h, строка 24 · prototype

```
void FSoundModulationParameterSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594397)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-594405"></a>

## FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationParameterSettingsLayout.h, строка 25 · prototype

```
void FSoundModulationParameterSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0595.md#sym-594398)

<a id="sym-594406"></a>

## FSoundModulationTransformLayoutCustomization::GetSupportedCurves

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.cpp, строка 9 · function

```
TSet<EWaveTableCurve> FSoundModulationTransformLayoutCustomization::GetSupportedCurves() const
```

AST · строки 9–14

```
11 Объявляет — TSet<EWaveTableCurve> Curves = WaveTable::Editor::FTransformLayoutCustomizationBase::GetSupportedCurves();
12 Вызывает Curves.Remove(EWaveTableCurve::File)
13 Возвращает Curves
```

<a id="sym-594407"></a>

## FSoundModulationTransformLayoutCustomization::GetTransform

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.cpp, строка 16 · function

```
FWaveTableTransform * FSoundModulationTransformLayoutCustomization::GetTransform() const
```

AST · строки 16–40

```
18 Если (ensure(WaveTableOptionsHandle.IsValid()))
20   Объявляет — TArray<UObject*> OuterObjects;
21   Вызывает WaveTableOptionsHandle->GetOuterObjects(OuterObjects)
22   Если (OuterObjects.Num() == 1)
24     Если (USoundModulationPatch* Patch = Cast<USoundModulationPatch>(OuterObjects.Last()))
26       Объявляет — const int32 InputIndex = GetOwningArrayIndex();
27       Если (InputIndex != INDEX_NONE)
29         Объявляет — FSoundControlModulationPatch& PatchSettings = Patch->PatchSettings;
30         Если (InputIndex < PatchSettings.Inputs.Num())
32           Возвращает &PatchSettings.Inputs[InputIndex].Transform
39 Возвращает nullptr
```

<a id="sym-594408"></a>

## FSoundModulationTransformLayoutCustomization::IsBipolar

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.cpp, строка 42 · function

```
bool FSoundModulationTransformLayoutCustomization::IsBipolar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-594409"></a>

## FSoundModulationTransformLayoutCustomization::MakeInstance

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundModulationTransformLayoutCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FSoundModulationTransformLayoutCustomization>()
```

<a id="sym-594410"></a>

## FSoundModulationTransformLayoutCustomization::GetSupportedCurves

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.h, строка 28 · prototype

```
TSet<EWaveTableCurve> FSoundModulationTransformLayoutCustomization::GetSupportedCurves() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594406)

Комментарий исходника

```
~ Begin FTransformLayoutCustomizationBase
```

<a id="sym-594411"></a>

## FSoundModulationTransformLayoutCustomization::GetTransform

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.h, строка 29 · prototype

```
FWaveTableTransform * FSoundModulationTransformLayoutCustomization::GetTransform() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594407)

<a id="sym-594412"></a>

## FSoundModulationTransformLayoutCustomization::IsBipolar

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/Private/Layouts/SoundModulationTransformLayout.h, строка 30 · prototype

```
bool FSoundModulationTransformLayoutCustomization::IsBipolar() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594408)

<a id="sym-594413"></a>

## AudioMotorModelComponentPrivate::DebugPrintParam

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 32 · function

```
void AudioMotorModelComponentPrivate::DebugPrintParam(const FName ParamName,ParamType Value,const FColor & TextColor,const UObject * WorldContextObject)
```

AST · строки 32–82

```
34 Операция — static_assert( std::is_same_v<ParamType, float> || std::is_same_v<ParamType, int32> || std::is_same_v<ParamType, bool>, "Unsupported parameter type.");
40 Объявляет — const FString ParamNameAsString = ParamName.ToString();
41 Объявляет — FString Message;
43 Объявляет — const UObject* Owner = WorldContextObject ? WorldContextObject->GetOuter() : WorldContextObject;
44 Объявляет — const FString ContextObjectName = Owner ? Owner->GetName() : TEXT("");
48 Если (std::is_same_v<ParamType, float>)
50   Записывает в Message значение FString::Printf(TEXT("[%s] %s: %f"), *ContextObjectName, *ParamNameAsString, Value)
52 Иначе
52   Если (std::is_same_v<ParamType, int32>)
54     Записывает в Message значение FString::Printf(TEXT("[%s] %s: %d"), *ContextObjectName, *ParamNameAsString, Value)
56   Иначе
56     Если (std::is_same_v<ParamType, bool>)
58       Записывает в Message значение FString::Printf(TEXT("[%s] %s: %s"), *ContextObjectName, *ParamNameAsString, Value ? TEXT("True") : TEXT("False"))
61 Объявляет — constexpr bool bPrintToScreen = true;
62 Объявляет — constexpr bool bPrintToLog = false;
63 Объявляет — constexpr float TimeToDisplay = 0.f;
65 Объявляет — const FString AudioMotorModelComponentDebugValue = AudioMotorModelComponentCVars::DebugPrintMotorModel;
67 Если (!AudioMotorModelComponentDebugValue.IsEmpty() && !Message.Contains(AudioMotorModelComponentDebugValue))
69   Завершает вызов без значения
72 Объявляет — FName DebugKey = FName(FString::Printf(TEXT("%s_%s"), *ContextObjectName, *ParamNameAsString));
74 Вызывает UKismetSystemLibrary::PrintString( WorldContextObject, Message, bPrintToScreen, bPrintToLog, TextColor, TimeToDisplay, DebugKey)
```

<a id="sym-594414"></a>

## AudioMotorModelComponentPrivate::DebugPrintString

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 84 · function

```
void AudioMotorModelComponentPrivate::DebugPrintString(const FString & Message,const FColor & TextColor,const UObject * WorldContextObject)
```

AST · строки 84–109

```
86 Объявляет — constexpr bool bPrintToScreen = true;
87 Объявляет — constexpr bool bPrintToLog = false;
88 Объявляет — constexpr float TimeToDisplay = 0.f;
90 Объявляет — const UObject* Owner = WorldContextObject ? WorldContextObject->GetOuter() : WorldContextObject;
91 Объявляет — const FString ContextObjectName = Owner ? Owner->GetName() : TEXT("");
92 Объявляет — FString StringToPrint = FString::Printf(TEXT("[%s] %s"), *ContextObjectName, *Message);
94 Объявляет — const FString AudioMotorModelComponentDebugValue = AudioMotorModelComponentCVars::DebugPrintMotorModel;
96 Если (!AudioMotorModelComponentDebugValue.IsEmpty() && !StringToPrint.Contains(AudioMotorModelComponentDebugValue))
98   Завершает вызов без значения
101 Вызывает UKismetSystemLibrary::PrintString( WorldContextObject, StringToPrint, bPrintToScreen, bPrintToLog, TextColor, TimeToDisplay, FName(StringToPrint))
```

<a id="sym-594415"></a>

## UAudioMotorModelComponent::BeginPlay

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 112 · function

```
void UAudioMotorModelComponent::BeginPlay()
```

AST · строки 112–127

```
114 Вызывает Super::BeginPlay()
116 Ветка препроцессора — #if !UE_BUILD_SHIPPING
117   Объявляет — TArray<IAudioMotorModelDebugger*> DebuggersToRegisterTo = IModularFeatures::Get().GetModularFeatureImplementations<IAudioMotorModelDebugger>(AudioMotorModelDebugger::DebuggerModularFeatureName);
119   Перебор — for(IAudioMotorModelDebugger* Debugger : DebuggersToRegisterTo)
121     Если (Debugger)
123       Вызывает Debugger->RegisterComponentWithDebugger(this)
```

<a id="sym-594416"></a>

## UAudioMotorModelComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 129 · function

```
void UAudioMotorModelComponent::Update(const FAudioMotorSimInputContext & Input)
```

AST · строки 129–159

```
131 Записывает в CachedInputContext значение Input
133 Перебор — for(const FMotorSimEntry& Entry : SimComponents)
135   Если (Entry.Sim && Entry.Sim->GetEnabled())
137     Вызывает Entry.Sim->Update(CachedInputContext, CachedRuntimeContext)
141 Перебор — for(TScriptInterface<IAudioMotorSimOutput>& Component : AudioComponents)
143   Если (Component)
145     Вызывает Component->Update(CachedInputContext, CachedRuntimeContext)
149 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
151   Объявляет — const FString& AudioMotorModelComponentDebugValue = AudioMotorModelComponentCVars::DebugPrintMotorModel;
153   Если (AudioMotorModelComponentDebugValue != TEXT("0") && AudioMotorModelComponentDebugValue.ToLower() != TEXT("false"))
155     Вызывает DebugPrintInputContext()
156     Вызывает DebugPrintRuntimeInfo()
```

<a id="sym-594417"></a>

## UAudioMotorModelComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 161 · function

```
void UAudioMotorModelComponent::Reset()
```

AST · строки 161–170

```
163 Перебор — for(FMotorSimEntry& Entry : SimComponents)
165   Если (Entry.Sim.GetObject() && Entry.Sim.GetObject()->IsValidLowLevel())
167     Вызывает Entry.Sim->Reset()
```

<a id="sym-594418"></a>

## UAudioMotorModelComponent::StartOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 172 · function

```
void UAudioMotorModelComponent::StartOutput()
```

AST · строки 172–181

```
174 Перебор — for(TScriptInterface<IAudioMotorSimOutput> Component : AudioComponents)
176   Если (Component)
178     Вызывает Component->StartOutput()
```

<a id="sym-594419"></a>

## UAudioMotorModelComponent::StopOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 183 · function

```
void UAudioMotorModelComponent::StopOutput()
```

AST · строки 183–192

```
185 Перебор — for(TScriptInterface<IAudioMotorSimOutput> Component : AudioComponents)
187   Если (Component)
189     Вызывает Component->StopOutput()
```

<a id="sym-594420"></a>

## UAudioMotorModelComponent::AddMotorAudioComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 194 · function

```
void UAudioMotorModelComponent::AddMotorAudioComponent(TScriptInterface<IAudioMotorSimOutput> InComponent)
```

AST · строки 194–200

```
196 Если (InComponent)
198   Вызывает AudioComponents.Add(InComponent)
```

<a id="sym-594421"></a>

## UAudioMotorModelComponent::RemoveMotorAudioComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 202 · function

```
void UAudioMotorModelComponent::RemoveMotorAudioComponent(TScriptInterface<IAudioMotorSimOutput> InComponent)
```

AST · строки 202–208

```
204 Если (InComponent)
206   Вызывает AudioComponents.Remove(InComponent)
```

<a id="sym-594422"></a>

## UAudioMotorModelComponent::AddMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 210 · function

```
void UAudioMotorModelComponent::AddMotorSimComponent(TScriptInterface<IAudioMotorSim> InComponent,const int32 SortOrder)
```

AST · строки 210–232

```
212 Объявляет — const FMotorSimEntry NewEntry = {InComponent, SortOrder};
214 Цикл — for(auto SimIt = SimComponents.CreateIterator(); SimIt; ++SimIt)
216   Если (SimIt->SortOrder > SortOrder)
218     Объявляет — const int32 Index = SimIt.GetIndex();
219     Если (SimIt.GetIndex() == 0)
221       Вызывает SimComponents.Insert(NewEntry, 0)
222       Завершает вызов без значения
225     Вызывает SimComponents.Insert(NewEntry, Index)
226     Завершает вызов без значения
230 Вызывает SimComponents.Add(NewEntry)
231 Вызывает NewEntry.Sim->Init()
```

<a id="sym-594423"></a>

## UAudioMotorModelComponent::RemoveMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 234 · function

```
void UAudioMotorModelComponent::RemoveMotorSimComponent(TScriptInterface<IAudioMotorSim> InComponent)
```

AST · строки 234–244

```
236 Цикл — for(auto SimIt = SimComponents.CreateIterator(); SimIt; ++SimIt)
238   Если (SimIt->Sim == InComponent)
240     Вызывает SimIt.RemoveCurrent()
241     Завершает вызов без значения
```

<a id="sym-594424"></a>

## UAudioMotorModelComponent::ConfigureMotorSimComponents

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 246 · function

```
void UAudioMotorModelComponent::ConfigureMotorSimComponents(const TArray<FInstancedStruct> & InConfigData)
```

AST · строки 246–258

```
248 Перебор — for(const FInstancedStruct& ConfigData : InConfigData)
250   Перебор — for(FMotorSimEntry& SimComponent : SimComponents)
252     Если (SimComponent.Sim.GetObject() && SimComponent.Sim.GetObject()->IsValidLowLevel())
254       Вызывает SimComponent.Sim->ConfigMotorSim(ConfigData)
```

<a id="sym-594425"></a>

## UAudioMotorModelComponent::RemoveAllMotorSimComponents

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 260 · function

```
void UAudioMotorModelComponent::RemoveAllMotorSimComponents()
```

AST · строки 260–264

```
262 Вызывает StopOutput()
263 Вызывает SimComponents.Empty()
```

<a id="sym-594426"></a>

## UAudioMotorModelComponent::DebugPrintRuntimeInfo

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 267 · function

```
void UAudioMotorModelComponent::DebugPrintRuntimeInfo() const
```

AST · строки 267–279

```
269 Объявляет — const FColor TextColor = FColor::Red;
271 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("RPM", CachedRuntimeContext.Rpm, TextColor, this)
272 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Gear", CachedRuntimeContext.Gear, TextColor, this)
273 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Volume", CachedRuntimeContext.Volume, TextColor, this)
274 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Is Shifting", CachedRuntimeContext.bShifting, TextColor, this)
275 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Pitch", CachedRuntimeContext.Pitch, TextColor, this)
277 Объявляет — FString HeaderDebugMessage = FString::Printf(TEXT("=== [%s] Audio Motor Model Component Runtime Info ==="), *this->GetFName().ToString());
278 Вызывает AudioMotorModelComponentPrivate::DebugPrintString(HeaderDebugMessage, TextColor, this)
```

<a id="sym-594427"></a>

## UAudioMotorModelComponent::DebugPrintInputContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorModelComponent.cpp, строка 281 · function

```
void UAudioMotorModelComponent::DebugPrintInputContext() const
```

AST · строки 281–302

```
283 Объявляет — const FColor TextColor = FColor::Red;
285 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("DeltaTime", CachedInputContext.DeltaTime, TextColor, this)
286 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Throttle", CachedInputContext.Throttle, TextColor, this)
287 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Brake", CachedInputContext.Brake, TextColor, this)
288 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Speed", CachedInputContext.Speed, TextColor, this)
289 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("ForwardSpeed", CachedInputContext.ForwardSpeed, TextColor, this)
290 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("SideSpeed", CachedInputContext.SideSpeed, TextColor, this)
291 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("UpSpeed", CachedInputContext.UpSpeed, TextColor, this)
292 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("SurfaceFrictionModifier", CachedInputContext.SurfaceFrictionModifier, TextColor, this)
293 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("MotorFrictionModifier", CachedInputContext.MotorFrictionModifier, TextColor, this)
294 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("Boost", CachedInputContext.Boost, TextColor, this)
295 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("bDriving", CachedInputContext.bDriving, TextColor, this)
296 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("bGrounded", CachedInputContext.bGrounded, TextColor, this)
297 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("bCanShift", CachedInputContext.bCanShift, TextColor, this)
298 Вызывает AudioMotorModelComponentPrivate::DebugPrintParam("bClutchEngaged", CachedInputContext.bClutchEngaged, TextColor, this)
300 Объявляет — FString HeaderDebugMessage = FString::Printf(TEXT("=== [%s] Audio Motor Model Input Context ==="), *this->GetFName().ToString());
301 Вызывает AudioMotorModelComponentPrivate::DebugPrintString(HeaderDebugMessage, TextColor, this)
```

<a id="sym-594428"></a>

## FAudioMotorSimModule::StartupModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorSimModule.cpp, строка 10 · function

```
void FAudioMotorSimModule::StartupModule()
```

Границы Ctags · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-594429"></a>

## FAudioMotorSimModule::ShutdownModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorSimModule.cpp, строка 11 · function

```
void FAudioMotorSimModule::ShutdownModule()
```

Границы Ctags · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-594430"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/AudioMotorSimModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FAudioMotorSimModule,AudioMotorSim)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-594431"></a>

## UAudioMotorSim::UAudioMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 21 · function

```
UAudioMotorSim::UAudioMotorSim(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-594432"></a>

## UAudioMotorSimComponent::UAudioMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 26 · function

```
UAudioMotorSimComponent::UAudioMotorSimComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–30

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-594433"></a>

## UAudioMotorSimComponent::BeginPlay

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 32 · function

```
void UAudioMotorSimComponent::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Super::BeginPlay()
```

<a id="sym-594434"></a>

## UAudioMotorSimComponent::Init

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 37 · function

```
void UAudioMotorSimComponent::Init()
```

AST · строки 37–50

```
39 Объявляет — static const FName UpdateFunctionName(TEXT("BP_Update"));
40 Если (!GetClass()->IsFunctionImplementedInScript(UpdateFunctionName))
42   Записывает в bUpdateImplemented значение false
45 Ветка препроцессора — #if !UE_BUILD_SHIPPING
46   Записывает в MotorModelDebuggers значение IModularFeatures::Get().GetModularFeatureImplementations<IAudioMotorModelDebugger>(AudioMotorModelDebugger::DebuggerModularFeatureName)
47   Вызывает CachedDebugData.InitializeAs<FAudioMotorSimDebugDataBase>()
48   Вызывает ensure(CachedDebugData.IsValid())
```

<a id="sym-594435"></a>

## UAudioMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 52 · function

```
void UAudioMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 52–73

```
54 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UAudioMotorSimComponent_Update)
56 Если (bEnabled && bUpdateImplemented)
58   Вызывает BP_Update(Input, RuntimeInfo)
61 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Записывает в CachedInput значение Input
63   Записывает в CachedRuntimeInfo значение RuntimeInfo
66 Ветка препроцессора — #if !UE_BUILD_SHIPPING
67   Записывает в bCollectDebugData значение AudioMotorSim_CVars::bEnableDebugDataCollection
68   Если (bCollectDebugData)
70     Вызывает SendCachedDebugData()
```

<a id="sym-594436"></a>

## UAudioMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 75 · function

```
void UAudioMotorSimComponent::Reset()
```

AST · строки 75–83

```
77 Вызывает BP_Reset()
79 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Записывает в CachedInput значение FAudioMotorSimInputContext()
81   Записывает в CachedRuntimeInfo значение FAudioMotorSimRuntimeContext()
```

<a id="sym-594437"></a>

## UAudioMotorSimComponent::SetEnabled

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 85 · function

```
void UAudioMotorSimComponent::SetEnabled(bool bNewEnabled)
```

Выполняет присваивание bEnabled из bNewEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в bEnabled значение bNewEnabled
```

<a id="sym-594438"></a>

## UAudioMotorSimComponent::ConfigMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 90 · function

```
void UAudioMotorSimComponent::ConfigMotorSim(const FInstancedStruct & InConfigData)
```

AST · строки 90–95

```
92 Вызывает IAudioMotorSim::ConfigMotorSim(InConfigData)
94 Вызывает ensureMsgf(InConfigData.GetPtr<FAudioMotorSimConfigData>(), TEXT("Expected instance struct of being a FAudioMotorSimConfigData type"))
```

<a id="sym-594439"></a>

## UAudioMotorSimComponent::GetCachedData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 98 · function

```
void UAudioMotorSimComponent::GetCachedData(FAudioMotorSimInputContext & OutInput,FAudioMotorSimRuntimeContext & OutRuntimeInfo)
```

AST · строки 98–102

```
100 Записывает в OutInput значение CachedInput
101 Записывает в OutRuntimeInfo значение CachedRuntimeInfo
```

<a id="sym-594440"></a>

## UAudioMotorSimComponent::ShouldCollectDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 106 · function

```
bool UAudioMotorSimComponent::ShouldCollectDebugData() const
```

AST · строки 106–109

```
108 Возвращает bCollectDebugData
```

<a id="sym-594441"></a>

## UAudioMotorSimComponent::SendCachedDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSim.cpp, строка 111 · function

```
void UAudioMotorSimComponent::SendCachedDebugData()
```

AST · строки 111–125

```
113 Если (!CachedDebugData.IsValid())
115   Завершает вызов без значения
118 Перебор — for(IAudioMotorModelDebugger* Debugger : MotorModelDebuggers)
120   Если (Debugger)
122     Вызывает Debugger->SendAdditionalDebugData(this, CachedDebugData)
```

<a id="sym-594442"></a>

## UAudioMotorSimOutput::UAudioMotorSimOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Private/IAudioMotorSimOutput.cpp, строка 7 · function

```
UAudioMotorSimOutput::UAudioMotorSimOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-594443"></a>

## UAudioMotorModelComponent::BeginPlay

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 33 · prototype

```
void UAudioMotorModelComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0595.md#sym-594415)

<a id="sym-594444"></a>

## UAudioMotorModelComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 42 · prototype

```
UE_API void UAudioMotorModelComponent::Update(const FAudioMotorSimInputContext & Input)
```

[Разбор связанной реализации](symbols-0595.md#sym-594416)

<a id="sym-594445"></a>

## UAudioMotorModelComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 45 · prototype

```
UE_API void UAudioMotorModelComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594417)

<a id="sym-594446"></a>

## UAudioMotorModelComponent::StartOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 48 · prototype

```
UE_API void UAudioMotorModelComponent::StartOutput()
```

[Разбор связанной реализации](symbols-0595.md#sym-594418)

<a id="sym-594447"></a>

## UAudioMotorModelComponent::StopOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 51 · prototype

```
UE_API void UAudioMotorModelComponent::StopOutput()
```

[Разбор связанной реализации](symbols-0595.md#sym-594419)

<a id="sym-594448"></a>

## UAudioMotorModelComponent::AddMotorAudioComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 54 · prototype

```
UE_API void UAudioMotorModelComponent::AddMotorAudioComponent(TScriptInterface<IAudioMotorSimOutput> InComponent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594420)

<a id="sym-594449"></a>

## UAudioMotorModelComponent::RemoveMotorAudioComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 57 · prototype

```
UE_API void UAudioMotorModelComponent::RemoveMotorAudioComponent(TScriptInterface<IAudioMotorSimOutput> InComponent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594421)

<a id="sym-594450"></a>

## UAudioMotorModelComponent::AddMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 60 · prototype

```
UE_API void UAudioMotorModelComponent::AddMotorSimComponent(TScriptInterface<IAudioMotorSim> InComponent,const int32 SortOrder=0)
```

[Разбор связанной реализации](symbols-0595.md#sym-594422)

<a id="sym-594451"></a>

## UAudioMotorModelComponent::RemoveMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 63 · prototype

```
UE_API void UAudioMotorModelComponent::RemoveMotorSimComponent(TScriptInterface<IAudioMotorSim> InComponent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594423)

<a id="sym-594452"></a>

## UAudioMotorModelComponent::RemoveAllMotorSimComponents

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 66 · prototype

```
UE_API void UAudioMotorModelComponent::RemoveAllMotorSimComponents()
```

[Разбор связанной реализации](symbols-0595.md#sym-594425)

<a id="sym-594453"></a>

## UAudioMotorModelComponent::ConfigureMotorSimComponents

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 69 · prototype

```
UE_API void UAudioMotorModelComponent::ConfigureMotorSimComponents(const TArray<FInstancedStruct> & InConfigData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594424)

<a id="sym-594454"></a>

## UAudioMotorModelComponent::GetRpm

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 72 · function

```
float UAudioMotorModelComponent::GetRpm() const
```

AST · строки 72–72

```
72 Возвращает CachedRuntimeContext.Rpm
```

<a id="sym-594455"></a>

## UAudioMotorModelComponent::GetGear

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 75 · function

```
int32 UAudioMotorModelComponent::GetGear() const
```

AST · строки 75–75

```
75 Возвращает CachedRuntimeContext.Gear
```

<a id="sym-594456"></a>

## UAudioMotorModelComponent::GetRuntimeInfo

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 78 · function

```
FAudioMotorSimRuntimeContext UAudioMotorModelComponent::GetRuntimeInfo() const
```

AST · строки 78–78

```
78 Возвращает CachedRuntimeContext
```

<a id="sym-594457"></a>

## UAudioMotorModelComponent::GetCachedInputData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 81 · function

```
const FAudioMotorSimInputContext & UAudioMotorModelComponent::GetCachedInputData() const
```

Границы Ctags · строки 81–81

```
81 Возвращает CachedInputContext
```

<a id="sym-594458"></a>

## UAudioMotorModelComponent::GetMotorSimOfType

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 84 · function

```
TObjectPtr<T> UAudioMotorModelComponent::GetMotorSimOfType()
```

AST · строки 84–100

```
86 Операция — static_assert(TIsDerivedFrom<T, IAudioMotorSim>::Value, "Type must be derived from IAudioMotorSim");
88 Цикл — for(auto SimIt = SimComponents.CreateIterator(); SimIt; ++SimIt)
90   Если (SimIt->Sim.GetObject())
92     Если (TObjectPtr<T> CastedSimComponent = Cast<T>(SimIt->Sim.GetObject()))
94       Возвращает CastedSimComponent
99 Возвращает nullptr
```

<a id="sym-594459"></a>

## UAudioMotorModelComponent::DebugPrintRuntimeInfo

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 103 · prototype

```
UE_API void UAudioMotorModelComponent::DebugPrintRuntimeInfo() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594426)

<a id="sym-594460"></a>

## UAudioMotorModelComponent::DebugPrintInputContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorModelComponent.h, строка 104 · prototype

```
UE_API void UAudioMotorModelComponent::DebugPrintInputContext() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594427)

<a id="sym-594461"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorSimLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMotorSim,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-594462"></a>

## AudioMotorSim::CmsToKmh

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorSimTypes.h, строка 102 · function

```
float AudioMotorSim::CmsToKmh(const float InSpeed)
```

AST · строки 102–102

```
102 Возвращает InSpeed * 0.036f
```

<a id="sym-594463"></a>

## AudioMotorSim::KmhToCms

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/AudioMotorSimTypes.h, строка 103 · function

```
float AudioMotorSim::KmhToCms(const float InSpeed)
```

AST · строки 103–103

```
103 Возвращает InSpeed / 0.036f
```

<a id="sym-594464"></a>

## IAudioMotorModelDebugger::~IAudioMotorModelDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorModelDebugger.h, строка 17 · prototype

```
IAudioMotorModelDebugger::~IAudioMotorModelDebugger()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594465"></a>

## IAudioMotorModelDebugger::RegisterComponentWithDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorModelDebugger.h, строка 19 · prototype

```
void IAudioMotorModelDebugger::RegisterComponentWithDebugger(class UAudioMotorModelComponent * MotorModelComponent)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594466"></a>

## IAudioMotorModelDebugger::SendAdditionalDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorModelDebugger.h, строка 20 · prototype

```
void IAudioMotorModelDebugger::SendAdditionalDebugData(UObject * Object,const FInstancedStruct & InData)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594467"></a>

## IAudioMotorSim::Init

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 37 · prototype

```
void IAudioMotorSim::Init()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594468"></a>

## IAudioMotorSim::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 39 · prototype

```
void IAudioMotorSim::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594469"></a>

## IAudioMotorSim::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 43 · function

```
void IAudioMotorSim::Reset()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-594470"></a>

## IAudioMotorSim::GetEnabled

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 46 · function

```
bool IAudioMotorSim::GetEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-594471"></a>

## IAudioMotorSim::ConfigMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 49 · function

```
void IAudioMotorSim::ConfigMotorSim(const FInstancedStruct & InConfigData)
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-594472"></a>

## UAudioMotorSimComponent::UAudioMotorSimComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 58 · prototype

```
UE_API UAudioMotorSimComponent::UAudioMotorSimComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594432)

<a id="sym-594473"></a>

## UAudioMotorSimComponent::BeginPlay

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 60 · prototype

```
UE_API void UAudioMotorSimComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0595.md#sym-594433)

<a id="sym-594474"></a>

## UAudioMotorSimComponent::Init

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 62 · prototype

```
UE_API void UAudioMotorSimComponent::Init()
```

[Разбор связанной реализации](symbols-0595.md#sym-594434)

<a id="sym-594475"></a>

## UAudioMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 64 · prototype

```
UE_API void UAudioMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594435)

<a id="sym-594476"></a>

## UAudioMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 66 · prototype

```
UE_API void UAudioMotorSimComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594436)

<a id="sym-594477"></a>

## UAudioMotorSimComponent::GetEnabled

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 68 · function

```
bool UAudioMotorSimComponent::GetEnabled()
```

AST · строки 68–68

```
68 Возвращает bEnabled
```

<a id="sym-594478"></a>

## UAudioMotorSimComponent::BP_Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 76 · prototype

```
UE_API bool UAudioMotorSimComponent::BP_Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

Явное объявление · строки 76–76

```
76 Объявляет событие UAudioMotorSimComponent::BP_Update для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-594479"></a>

## UAudioMotorSimComponent::BP_Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 80 · prototype

```
UE_API void UAudioMotorSimComponent::BP_Reset()
```

Явное объявление · строки 80–80

```
80 Объявляет событие UAudioMotorSimComponent::BP_Reset для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-594480"></a>

## UAudioMotorSimComponent::SetEnabled

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 84 · prototype

```
UE_API void UAudioMotorSimComponent::SetEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0595.md#sym-594437)

Комментарий исходника

```
controls whether this will run its update function
```

<a id="sym-594481"></a>

## UAudioMotorSimComponent::ConfigMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 86 · prototype

```
UE_API void UAudioMotorSimComponent::ConfigMotorSim(const FInstancedStruct & InConfigData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594438)

<a id="sym-594482"></a>

## UAudioMotorSimComponent::GetCachedData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 97 · prototype

```
UE_API void UAudioMotorSimComponent::GetCachedData(FAudioMotorSimInputContext & OutInput,FAudioMotorSimRuntimeContext & OutRuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594439)

<a id="sym-594483"></a>

## UAudioMotorSimComponent::ShouldCollectDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 107 · prototype

```
UE_API bool UAudioMotorSimComponent::ShouldCollectDebugData() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594440)

<a id="sym-594484"></a>

## UAudioMotorSimComponent::SendCachedDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSim.h, строка 114 · prototype

```
void UAudioMotorSimComponent::SendCachedDebugData()
```

[Разбор связанной реализации](symbols-0595.md#sym-594441)

<a id="sym-594485"></a>

## IAudioMotorSimOutput::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSimOutput.h, строка 21 · prototype

```
void IAudioMotorSimOutput::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594486"></a>

## IAudioMotorSimOutput::StartOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSimOutput.h, строка 23 · prototype

```
void IAudioMotorSimOutput::StartOutput()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594487"></a>

## IAudioMotorSimOutput::StopOutput

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/Public/IAudioMotorSimOutput.h, строка 24 · prototype

```
void IAudioMotorSimOutput::StopOutput()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594488"></a>

## AudioMotorModelDebugWidgetPrivate::GenerateParamString

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 22 · function

```
FString AudioMotorModelDebugWidgetPrivate::GenerateParamString(const FProperty & ParamProperty,void * ParamValuePtr)
```

AST · строки 22–50

```
24 Вызывает check(ParamValuePtr)
26 Объявляет — FString Message;
27 Объявляет — FString ParamName = ParamProperty.GetName();
29 Если (const FIntProperty* IntProp = CastField<FIntProperty>(&ParamProperty))
31   Объявляет — const int32 Value = IntProp->GetPropertyValue(ParamValuePtr);
32   Записывает в Message значение FString::Printf(TEXT("%s: %d"), *ParamName, Value)
34 Иначе
34   Если (const FFloatProperty* FloatProp = CastField<FFloatProperty>(&ParamProperty))
36     Объявляет — const float Value = FloatProp->GetPropertyValue(ParamValuePtr);
37     Записывает в Message значение FString::Printf(TEXT("%s: %f"), *ParamName, Value)
39   Иначе
39     Если (const FBoolProperty* BoolProp = CastField<FBoolProperty>(&ParamProperty))
41       Объявляет — const bool Value = BoolProp->GetPropertyValue(ParamValuePtr);
42       Записывает в Message значение FString::Printf(TEXT("%s: %d"), *ParamName, Value)
44     Иначе
46       Записывает в Message значение FString::Printf(TEXT("Could not create param string for param %s"), *ParamName)
49 Возвращает Message
```

<a id="sym-594489"></a>

## AudioMotorModelDebugWidgetPrivate::IsPropertyHiddenByClassCategory

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 53 · function

```
bool AudioMotorModelDebugWidgetPrivate::IsPropertyHiddenByClassCategory(const FProperty & InProperty,const UClass & ContainerClass)
```

AST · строки 53–75

```
55 Объявляет — FString PropertyCategory = InProperty.GetMetaData(TEXT("Category"));
56 Объявляет — const UClass* ClassToCheck = &ContainerClass;
58 Цикл с условием — while (ClassToCheck)
60   Объявляет — TArray<FString> HiddenCategoryList;
61   Вызывает FEditorCategoryUtils::GetClassHideCategories(ClassToCheck, HiddenCategoryList)
63   Перебор — for (FString& Category : HiddenCategoryList)
65     Если (Category == PropertyCategory)
67       Возвращает true
71   Записывает в ClassToCheck значение ClassToCheck->GetSuperClass()
74 Возвращает false
```

<a id="sym-594490"></a>

## FAudioMotorModelDebugWidget::FAudioMotorModelDebugWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 80 · function

```
FAudioMotorModelDebugWidget::FAudioMotorModelDebugWidget()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-594491"></a>

## FAudioMotorModelDebugWidget::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 84 · function

```
void FAudioMotorModelDebugWidget::Draw()
```

AST · строки 84–104

```
86 Вызывает UpdateDebugContexts()
87 Вызывает PollRegisteredModels()
88 Вызывает PollParameterGraphs()
90 Вызывает SlateIM::BeginBorder(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
91 Вызывает SlateIM::Fill()
92 Вызывает SlateIM::HAlign(HAlign_Fill)
93 Вызывает SlateIM::VAlign(VAlign_Fill)
94 Вызывает SlateIM::Padding({ 5.f })
96 Вызывает SlateIM::BeginScrollBox()
98 Вызывает DrawMotorModelSelection()
99 Вызывает DrawParameterGraphs()
101 Вызывает SlateIM::EndScrollBox()
103 Вызывает SlateIM::EndBorder()
```

<a id="sym-594492"></a>

## FAudioMotorModelDebugWidget::DrawMotorModelSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 106 · function

```
void FAudioMotorModelDebugWidget::DrawMotorModelSelection()
```

AST · строки 106–169

```
108 Вызывает SlateIM::BeginScrollBox()
110 Вызывает SlateIM::BeginVerticalStack()
112 Вызывает SlateIM::HAlign(HAlign_Center)
113 Вызывает SlateIM::MaxHeight(150.f)
114 Вызывает SlateIM::BeginScrollBox()
116 Цикл — for (int32 i = 0; i < RegisteredMotorModels.Num(); ++i)
118   Если (const UAudioMotorModelComponent* Model = RegisteredMotorModels[i])
120     Если (!IsValid(Model))
122       Переходит к следующей итерации — continue;
125     Вызывает SlateIM::BeginHorizontalStack()
127     Объявляет — bool CheckState = SelectedMotorModelIndex == i;
129     Вызывает SlateIM::VAlign(VAlign_Center)
130     Вызывает SlateIM::CheckBox(TEXT(""), CheckState)
132     Если (CheckState && SelectedMotorModelIndex != i)
134       Вызывает MotorSimDebugContexts.Empty()
135       Записывает в SelectedMotorModelIndex значение i
138     Вызывает SlateIM::VAlign(VAlign_Center)
140     Объявляет — const bool bHasValidOwner = Model->GetOwner() && Model->GetOwner()->IsValidLowLevel();
141     Объявляет — const FString MotorModelOwnerName = bHasValidOwner ? Model->GetOwner()->GetName() : Model->GetName();
142     Объявляет — const bool bIsBeingDriven = Model->GetCachedInputData().bDriving && Model->GetRuntimeInfo().Rpm > 0.f;
143     Вызывает SlateIM::Text(MotorModelOwnerName, bIsBeingDriven ? FColor::Green : FColor::Silver)
145     Вызывает SlateIM::EndHorizontalStack()
149 Вызывает SlateIM::EndScrollBox()
151 Вызывает SlateIM::EndVerticalStack()
154 Вызывает SlateIM::Spacer({ 1, 1 })
156 Если (RegisteredMotorModels.Num() > 0)
159   Если (SelectedMotorModelIndex < 0 || SelectedMotorModelIndex > RegisteredMotorModels.Num() - 1)
161     Вызывает MotorSimDebugContexts.Empty()
164   Записывает в SelectedMotorModelIndex значение FMath::Clamp(SelectedMotorModelIndex, 0, RegisteredMotorModels.Num() - 1)
166   Вызывает InstantiateMotorModelDetails(RegisteredMotorModels[SelectedMotorModelIndex])
168 Вызывает SlateIM::EndScrollBox()
```

<a id="sym-594493"></a>

## FAudioMotorModelDebugWidget::InstantiateMotorModelDetails

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 171 · function

```
void FAudioMotorModelDebugWidget::InstantiateMotorModelDetails(UAudioMotorModelComponent * Model)
```

AST · строки 171–190

```
173 Вызывает ensure(Model)
174 Объявляет — AudioMotorModelDebug::FDebugContext* MotorModelDebugContext = CreateMotorModelObjectDebugContext(Model);
176 Если (!MotorModelDebugContext)
178   Завершает вызов без значения
181 Записывает в MotorModelDebugContext->bDrawGraphs значение true
183 Вызывает SlateIM::BeginHorizontalStack()
185 Вызывает DrawParameterSelection(*MotorModelDebugContext)
186 Вызывает CreateModelSimComponentsDebugContexts(Model)
187 Вызывает DrawMotorSimComponentList()
189 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594494"></a>

## FAudioMotorModelDebugWidget::DrawObjectPropertiesTree

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 192 · function

```
void FAudioMotorModelDebugWidget::DrawObjectPropertiesTree(const TObjectPtr<UObject> & InObject)
```

AST · строки 192–251

```
194 Если (!ensureMsgf(InObject, TEXT("Expected valid object, property tree will nopt be drawn")))
196   Завершает вызов без значения
199 Если (SlateIM::BeginTableRowChildren())
201   Цикл — for (TFieldIterator<FProperty> PropIt(InObject->GetClass()); PropIt; ++PropIt)
203     Объявляет — const FProperty* Property = *PropIt;
205     Если (!Property)
207       Переходит к следующей итерации — continue;
210     Объявляет — const bool bIsEditableProperty = Property->HasAllPropertyFlags(CPF_Edit) && !Property->HasAnyPropertyFlags(CPF_EditConst);
211     Объявляет — const bool bUISupportedType = AudioMotorModelDebuggerPropertyUI::CanDrawProperty(*Property) || CastField<FArrayProperty>(Property);
212     Объявляет — bool bHiddenByMetadata = false;
214     Ветка препроцессора — #if WITH_METADATA
215       Записывает в bHiddenByMetadata значение AudioMotorModelDebugWidgetPrivate::IsPropertyHiddenByClassCategory(*Property, *UAudioMotorSimComponent::StaticClass())
218     Если (bIsEditableProperty && bUISupportedType && !bHiddenByMetadata)
220       Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
222         Объявляет — bool bSupportedArrayType = AudioMotorModelDebuggerPropertyUI::CanDrawProperty(*ArrayProperty->Inner);
224         Если (!bSupportedArrayType)
226           Переходит к следующей итерации — continue;
229         Если (SlateIM::NextTableCell())
231           Вызывает SlateIM::Text(ArrayProperty->GetName())
232           Если (SlateIM::BeginTableRowChildren())
234             Объявляет — constexpr bool bDisplayArrayName = false;
235             Вызывает AudioMotorModelDebuggerPropertyUI::DrawArrayPropertyUI(*ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(InObject.Get()), bDisplayArrayName)
237           Вызывает SlateIM::EndTableRowChildren()
240       Иначе
242         Если (SlateIM::NextTableCell())
244           Вызывает AudioMotorModelDebuggerPropertyUI::DrawPropertyUI(*Property, InObject.Get())
250 Вызывает SlateIM::EndTableRowChildren()
```

<a id="sym-594495"></a>

## FAudioMotorModelDebugWidget::DrawMotorSimComponentDetailButton

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 253 · function

```
void FAudioMotorModelDebugWidget::DrawMotorSimComponentDetailButton(AudioMotorModelDebug::FDebugContext & DebugContext)
```

AST · строки 253–281

```
255 Если (!DebugContext.DebuggedObject)
257   Завершает вызов без значения
260 Объявляет — UAudioMotorSimComponent* DebuggedMotorSimComponent = Cast<UAudioMotorSimComponent>(DebugContext.DebuggedObject);
262 Если (!DebuggedMotorSimComponent)
264   Завершает вызов без значения
267 Вызывает SlateIM::VAlign(VAlign_Center)
268 Если (SlateIM::Button(TEXT("Debug")))
270   Если (TSharedPtr<FAudioMotorModelDebugWidgetChildWindow> DetailWindow = DebugContext.DetailWindow)
272     Вызывает DetailWindow->ToggleWidget()
274   Иначе
276     Объявляет — FString WindowName = FString::Printf(TEXT("%s (%s)"), *DebuggedMotorSimComponent->GetName(), *DebuggedMotorSimComponent->GetOuter()->GetName());
277     Записывает в DebugContext.DetailWindow значение MakeShared<FMotorSimComponentDetailWindow>(WindowName)
278     Вызывает DebugContext.DetailWindow->ToggleWidget()
```

<a id="sym-594496"></a>

## FAudioMotorModelDebugWidget::DrawMotorSimComponentList

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 283 · function

```
void FAudioMotorModelDebugWidget::DrawMotorSimComponentList()
```

AST · строки 283–358

```
285 Вызывает SlateIM::BeginVerticalStack()
287 Вызывает SlateIM::Text(TEXT("Motor Sim Components"), FColorList::Green)
289 Объявляет — const FTableRowStyle* TableRowStyle = &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow");
290 Вызывает SlateIM::BeginTable(nullptr, TableRowStyle)
292 Вызывает SlateIM::AddTableColumn(TEXT("Components"), TEXT("Components"))
294 Перебор — for(AudioMotorModelDebug::FDebugContext& DebugContext : MotorSimDebugContexts)
296   Если (UAudioMotorSimComponent* DebuggedMotorSimComponent = Cast<UAudioMotorSimComponent>(DebugContext.DebuggedObject))
298     Объявляет — bool bIsMotorSimEnabled = DebuggedMotorSimComponent->bEnabled;
300     Если (SlateIM::NextTableCell())
303       Вызывает SlateIM::BeginHorizontalStack()
305       Вызывает SlateIM::SetToolTip(TEXT("Is Enabled"))
306       Вызывает SlateIM::CheckBox(TEXT(""), bIsMotorSimEnabled)
308       Если (bIsMotorSimEnabled != DebuggedMotorSimComponent->bEnabled)
310         Записывает в DebuggedMotorSimComponent->bEnabled значение bIsMotorSimEnabled
313       Если (!bIsMotorSimEnabled)
316         Вызывает SlateIM::BeginDisabledState()
319       Вызывает SlateIM::SetToolTip(TEXT("Graph local contexts"))
320       Объявляет — bool bDrawGraphCheckBox = DebugContext.bDrawGraphs;
321       Вызывает SlateIM::CheckBox(TEXT(""), bDrawGraphCheckBox)
323       Если (DebugContext.bDrawGraphs != bDrawGraphCheckBox)
325         Если (DebugContext.bDrawGraphs)
327           Записывает в DebugContext.bDrawGraphs значение false
329         Иначе
331           Записывает в DebugContext.bDrawGraphs значение true
331           Операция — ;
335       Вызывает SlateIM::VAlign(VAlign_Center)
336       Объявляет — FString ComponentName = FString::Printf(TEXT("%s"), *DebuggedMotorSimComponent->GetName());
337       Вызывает SlateIM::Text(ComponentName)
339       Вызывает DrawMotorSimComponentDetailButton(DebugContext)
341       Вызывает SlateIM::EndHorizontalStack()
345     Вызывает DrawObjectPropertiesTree(DebugContext.DebuggedObject)
347     Если (!bIsMotorSimEnabled)
349       Вызывает SlateIM::EndDisabledState()
355 Вызывает SlateIM::EndTable()
357 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-594497"></a>

## FAudioMotorModelDebugWidget::RegisterTrackedObject

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 360 · function

```
void FAudioMotorModelDebugWidget::RegisterTrackedObject(const AudioMotorModelDebug::FDebugContext & InTrackedObject)
```

Передаёт управление MotorSimDebugContexts.AddUnique с аргументами InTrackedObject. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает MotorSimDebugContexts.AddUnique(InTrackedObject)
```

<a id="sym-594498"></a>

## FAudioMotorModelDebugWidget::UnregisterTrackedObject

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 365 · function

```
void FAudioMotorModelDebugWidget::UnregisterTrackedObject(TObjectPtr<UObject> DebuggedObject)
```

AST · строки 365–376

```
367 Если (!ensure(DebuggedObject))
369   Завершает вызов без значения
372 Вызывает MotorSimDebugContexts.RemoveAllSwap([&](const AudioMotorModelDebug::FDebugContext& DebugContext) { return DebugContext.DebuggedObject == DebuggedObject; })
```

<a id="sym-594499"></a>

## FAudioMotorModelDebugWidget::UnregisterTrackedObject::__anon4c86f1e00102

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 373 · function

```
FAudioMotorModelDebugWidget::UnregisterTrackedObject::__anon4c86f1e00102(const AudioMotorModelDebug::FDebugContext& DebugContext)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [&]
374 Возвращает DebugContext.DebuggedObject == DebuggedObject
```

<a id="sym-594500"></a>

## FAudioMotorModelDebugWidget::GenerateParamSelector

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 378 · function

```
void FAudioMotorModelDebugWidget::GenerateParamSelector(const FProperty & ParamProperty,void * PropertyContainer)
```

AST · строки 378–411

```
380 Вызывает ensure(PropertyContainer)
382 Объявляет — const bool bIsParamDrawn = PropertiesToGraph.Find(&ParamProperty) != INDEX_NONE;
383 Объявляет — bool CheckState = bIsParamDrawn;
385 Вызывает SlateIM::BeginHorizontalStack()
387 Вызывает SlateIM::VAlign(VAlign_Center)
388 Вызывает SlateIM::CheckBox(TEXT(""), CheckState)
390 Если (CheckState != bIsParamDrawn)
392   Если (!bIsParamDrawn)
394     Вызывает PropertiesToGraph.AddUnique(&ParamProperty)
396   Иначе
398     Вызывает PropertiesToGraph.RemoveAllSwap([PropToRemoveName = ParamProperty.GetFName()](const FProperty* ArrayProperty) { return ArrayProperty->GetFName() == PropToRemoveName; })
405 Объявляет — void* ValuePtr = ParamProperty.ContainerPtrToValuePtr<void>(PropertyContainer);
407 Вызывает SlateIM::VAlign(VAlign_Center)
408 Вызывает SlateIM::Text(AudioMotorModelDebugWidgetPrivate::GenerateParamString(ParamProperty, ValuePtr))
410 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594501"></a>

## FAudioMotorModelDebugWidget::GenerateParamSelector::__anon4c86f1e00202

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 399 · function

```
FAudioMotorModelDebugWidget::GenerateParamSelector::__anon4c86f1e00202(const FProperty* ArrayProperty)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [PropToRemoveName = ParamProperty.GetFName()]
400 Возвращает ArrayProperty->GetFName() == PropToRemoveName
```

<a id="sym-594502"></a>

## FAudioMotorModelDebugWidget::CreateParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 413 · function

```
TSharedPtr<AudioMotorModelDebug::IParamGraph> FAudioMotorModelDebugWidget::CreateParamGraph(const FProperty & ParamProperty,void * PropertyContainer)
```

AST · строки 413–417

```
415 Вызывает ensure(PropertyContainer)
416 Возвращает MakeShared<AudioMotorModelDebug::FPropertyGraph>(ParamProperty.GetFName(), ParamProperty, PropertyContainer)
```

<a id="sym-594503"></a>

## FAudioMotorModelDebugWidget::CreateParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 419 · function

```
TSharedPtr<AudioMotorModelDebug::IParamGraph> FAudioMotorModelDebugWidget::CreateParamGraph(const FName & GraphedPropertyName,const FProperty & ParamProperty,void * PropertyContainer)
```

AST · строки 419–423

```
421 Вызывает ensure(PropertyContainer)
422 Возвращает MakeShared<AudioMotorModelDebug::FPropertyGraph>(GraphedPropertyName, ParamProperty, PropertyContainer)
```

<a id="sym-594504"></a>

## FAudioMotorModelDebugWidget::RegisterMotorModelComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 425 · function

```
void FAudioMotorModelDebugWidget::RegisterMotorModelComponent(UAudioMotorModelComponent * Component)
```

AST · строки 425–433

```
427 Если (!ensureAlways(Component))
429   Завершает вызов без значения
432 Вызывает RegisteredMotorModels.AddUnique(Component)
```

<a id="sym-594505"></a>

## FAudioMotorModelDebugWidget::SendAdditionalDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 435 · function

```
void FAudioMotorModelDebugWidget::SendAdditionalDebugData(UObject * Object,const FInstancedStruct & AdditionalData)
```

AST · строки 435–466

```
437 Если (!ensure(Object))
439   Завершает вызов без значения
442 Если (!ensure(AdditionalData.IsValid()))
444   Завершает вызов без значения
447 Перебор — for(AudioMotorModelDebug::FDebugContext& DebugContext : MotorSimDebugContexts)
449   Если (DebugContext.DebuggedObject == Object)
451     Объявляет — auto FindDebugDataOfSameType = [&](const FInstancedStruct& ArrayDebugData) { return ArrayDebugData.GetScriptStruct() == AdditionalData.GetScriptStruct(); };
456     Если (FInstancedStruct* MatchingDebugDataPtr = DebugContext.DebugData.FindByPredicate(FindDebugDataOfSameType))
458       Записывает в *MatchingDebugDataPtr значение AdditionalData
460     Иначе
462       Вызывает DebugContext.DebugData.AddUnique(AdditionalData)
```

<a id="sym-594506"></a>

## FAudioMotorModelDebugWidget::SendAdditionalDebugData::__anon4c86f1e00302

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 452 · function

```
FAudioMotorModelDebugWidget::SendAdditionalDebugData::__anon4c86f1e00302(const FInstancedStruct& ArrayDebugData)
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [&]
453 Возвращает ArrayDebugData.GetScriptStruct() == AdditionalData.GetScriptStruct()
```

<a id="sym-594507"></a>

## FAudioMotorModelDebugWidget::UpdateDebugContexts

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 468 · function

```
void FAudioMotorModelDebugWidget::UpdateDebugContexts()
```

AST · строки 468–523

```
470 Цикл — for (int32 i = MotorSimDebugContexts.Num() - 1; i >= 0; --i)
472   Объявляет — AudioMotorModelDebug::FDebugContext& MotorSimDebugContext = MotorSimDebugContexts[i];
474   Если (!MotorSimDebugContext.DebuggedObject || !MotorSimDebugContext.DebuggedObject->IsValidLowLevel())
476     Вызывает MotorSimDebugContexts.RemoveAt(i)
477     Переходит к следующей итерации — continue;
480   Если (const UAudioMotorModelComponent* AsMotorModelComponent = Cast<UAudioMotorModelComponent>(MotorSimDebugContext.DebuggedObject))
482     Если (!MotorSimDebugContext.bDrawGraphs)
484       Переходит к следующей итерации — continue;
487     Перебор — for(FInstancedStruct& DebugData : MotorSimDebugContext.DebugData)
489       Если (FAudioMotorSimInputContext* AsInputContext = DebugData.GetMutablePtr<FAudioMotorSimInputContext>())
491         Записывает в *AsInputContext значение AsMotorModelComponent->GetCachedInputData()
493       Иначе
493         Если (FAudioMotorSimRuntimeContext* AsRuntimeContext = DebugData.GetMutablePtr<FAudioMotorSimRuntimeContext>())
495           Записывает в *AsRuntimeContext значение AsMotorModelComponent->GetRuntimeInfo()
499   Ветка препроцессора — #if WITH_EDITORONLY_DATA
500     Вложенное определение — else if(const UAudioMotorSimComponent* AsMotorSimComponent = Cast<UAudioMotorSimComponent>(MotorSimDebugContext.DebuggedObject))
518   Если (MotorSimDebugContext.DetailWindow)
520     Вызывает MotorSimDebugContext.DetailWindow->SendDebugData(MotorSimDebugContext.DebugData)
```

<a id="sym-594508"></a>

## FAudioMotorModelDebugWidget::PollRegisteredModels

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 525 · function

```
void FAudioMotorModelDebugWidget::PollRegisteredModels()
```

AST · строки 525–541

```
527 Цикл — for(auto It = RegisteredMotorModels.CreateIterator(); It; ++It)
529   Объявляет — TObjectPtr<UAudioMotorModelComponent> MotorModel = *It;
531   Если (!MotorModel || !MotorModel->IsValidLowLevel())
533     Вызывает It.RemoveCurrent()
537 Если (RegisteredMotorModels.IsEmpty())
539   Вызывает MotorSimDebugContexts.Empty()
```

<a id="sym-594509"></a>

## FAudioMotorModelDebugWidget::DrawParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 543 · function

```
void FAudioMotorModelDebugWidget::DrawParameterGraphs()
```

AST · строки 543–619

```
545 Вызывает SlateIM::BeginVerticalStack()
547 Вызывает SlateIM::BeginVerticalStack()
549 Вызывает SlateIM::Text(TEXT("Parameter Graphs"), FColorList::Green)
551 Вызывает SlateIM::BeginHorizontalStack()
553 Вызывает SlateIM::Text(TEXT("Num Graphs in Row "))
554 Вызывает SlateIM::MinWidth(50.f)
555 Если (SlateIM::EditableText(GraphRowSizeText))
557   Записывает в LiveGraphRowSize значение FMath::Clamp(FCString::Atoi(*GraphRowSizeText), 1, MaxGraphRowSize)
560 Вызывает SlateIM::EndHorizontalStack()
562 Вызывает SlateIM::Text(FString::Printf(TEXT("Scale: %f"), ParamGraphScale))
563 Вызывает SlateIM::Slider(ParamGraphScale, 0, ParamGraphScaleMax, 1)
565 Вызывает SlateIM::Text(FString::Printf(TEXT("NumFrames: %0.f"), ParamGraphNumFrames))
566 Вызывает SlateIM::Slider(ParamGraphNumFrames, 1, ParamGraphNumFramesMax, 1)
568 Вызывает SlateIM::EndVerticalStack()
570 Вызывает SlateIM::BeginVerticalStack()
572 Объявляет — int32 NumDrawnGraphs = 0;
573 Перебор — for(const FProperty* PropertyToGraph : PropertiesToGraph)
575   Если (!PropertyToGraph)
577     Переходит к следующей итерации — continue;
580   Перебор — for(AudioMotorModelDebug::FDebugContext& DebugContext : MotorSimDebugContexts)
582     Если (!DebugContext.bDrawGraphs)
584       Переходит к следующей итерации — continue;
587     Перебор — for(TPair<FName, TSharedPtr<AudioMotorModelDebug::IParamGraph>>& PropertyGraphPair : DebugContext.ParamGraphs)
589       Если (PropertyToGraph->GetName() == PropertyGraphPair.Key && PropertyGraphPair.Value)
591         Если (NumDrawnGraphs % LiveGraphRowSize == 0)
593           Вызывает SlateIM::BeginHorizontalStack()
596         Вызывает PropertyGraphPair.Value->Draw()
597         Вызывает PropertyGraphPair.Value->SetScale(ParamGraphScale)
598         Вызывает PropertyGraphPair.Value->SetNumFrames(ParamGraphNumFrames)
599         Операция — NumDrawnGraphs++
601         Если (NumDrawnGraphs % LiveGraphRowSize == 0)
603           Вызывает SlateIM::EndHorizontalStack()
610 Если (NumDrawnGraphs % LiveGraphRowSize != 0)
612   Вызывает SlateIM::EndHorizontalStack()
615 Вызывает SlateIM::EndVerticalStack()
617 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-594510"></a>

## FAudioMotorModelDebugWidget::PollParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 621 · function

```
void FAudioMotorModelDebugWidget::PollParameterGraphs()
```

AST · строки 621–688

```
623 Цикл — for (auto It = PropertiesToGraph.CreateIterator(); It; ++It)
625   Объявляет — const FProperty* Property = *It;
627   Если (!ensure(Property))
629     Вызывает It.RemoveCurrent()
630     Переходит к следующей итерации — continue;
633   Перебор — for(AudioMotorModelDebug::FDebugContext& DebugContext : MotorSimDebugContexts)
635     Если (!DebugContext.ParamGraphs.Find(Property->GetFName()))
637       Объявляет — TSharedPtr<AudioMotorModelDebug::IParamGraph> ParamGraphPtr = nullptr;
639       Перебор — for(FInstancedStruct& DebugData : DebugContext.DebugData)
641         Если (DebugData.GetScriptStruct()->FindPropertyByName(Property->GetFName()))
643           Объявляет — const FString GraphName = FString::Printf(TEXT("%s (%s)"), *Property->GetName(), DebugContext.DebuggedObject ? *DebugContext.DebuggedObject->GetName() : TEXT("NULL"));
644           Записывает в ParamGraphPtr значение CreateParamGraph(FName(GraphName), *Property, DebugData.GetMutableMemory())
648       Если (ParamGraphPtr)
650         Вызывает DebugContext.ParamGraphs.Add(Property->GetFName(), ParamGraphPtr)
658 Перебор — for(AudioMotorModelDebug::FDebugContext& DebugContext : MotorSimDebugContexts)
660   Если (PropertiesToGraph.IsEmpty())
662     Вызывает DebugContext.ParamGraphs.Empty()
664   Иначе
666     Объявляет — TArray<FName> PropertiesToRemove;
668     Перебор — for(const TPair<FName, TSharedPtr<AudioMotorModelDebug::IParamGraph>>& PropertyGraphPair : DebugContext.ParamGraphs)
670       Объявляет — auto FindMatchingParamGraph = [GraphedPropertyName = PropertyGraphPair.Key](const FProperty* ArrayProperty) { return ArrayProperty && GraphedPropertyName == ArrayProperty->GetFName(); };
675       Если (PropertiesToGraph.FindByPredicate(FindMatchingParamGraph) == nullptr)
677         Вызывает PropertiesToRemove.AddUnique(PropertyGraphPair.Key)
681     Перебор — for(const FName& PropertyToRemove : PropertiesToRemove)
683       Вызывает DebugContext.ParamGraphs.Remove(PropertyToRemove)
```

<a id="sym-594511"></a>

## FAudioMotorModelDebugWidget::PollParameterGraphs::__anon4c86f1e00402

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 671 · function

```
FAudioMotorModelDebugWidget::PollParameterGraphs::__anon4c86f1e00402(const FProperty* ArrayProperty)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — [GraphedPropertyName = PropertyGraphPair.Key]
672 Возвращает ArrayProperty && GraphedPropertyName == ArrayProperty->GetFName()
```

<a id="sym-594512"></a>

## FAudioMotorModelDebugWidget::DrawParameterSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 690 · function

```
void FAudioMotorModelDebugWidget::DrawParameterSelection(AudioMotorModelDebug::FDebugContext & DebugContext)
```

AST · строки 690–749

```
692 Вызывает SlateIM::BeginHorizontalStack()
694 Вызывает SlateIM::BeginScrollBox()
696 Вызывает SlateIM::Text(TEXT("Runtime Context"), FColorList::Green)
698 Объявляет — auto FindRuntimeContextData = [](const FInstancedStruct& StoredStruct) { return StoredStruct.GetPtr<FAudioMotorSimRuntimeContext>() != nullptr; };
703 Если (FInstancedStruct* RuntimeContext = DebugContext.DebugData.FindByPredicate(FindRuntimeContextData))
705   Цикл — for (TFieldIterator<FProperty> PropIt(FAudioMotorSimRuntimeContext::StaticStruct()); PropIt; ++PropIt)
707     Объявляет — const FProperty* Property = *PropIt;
709     Если (!Property)
711       Переходит к следующей итерации — continue;
714     Вызывает GenerateParamSelector(*Property, RuntimeContext->GetMutableMemory())
718 Вызывает SlateIM::EndScrollBox()
720 Вызывает SlateIM::Spacer({ 5, 1 })
722 Вызывает SlateIM::BeginScrollBox()
724 Вызывает SlateIM::Text(TEXT("Input Context"), FColorList::Green)
726 Объявляет — auto FindInputContextData = [](const FInstancedStruct& StoredStruct) { return StoredStruct.GetPtr<FAudioMotorSimInputContext>() != nullptr; };
731 Если (FInstancedStruct* InputContext = DebugContext.DebugData.FindByPredicate(FindInputContextData))
733   Цикл — for (TFieldIterator<FProperty> PropIt(FAudioMotorSimInputContext::StaticStruct()); PropIt; ++PropIt)
735     Объявляет — const FProperty* Property = *PropIt;
737     Если (!Property)
739       Переходит к следующей итерации — continue;
742     Вызывает GenerateParamSelector(*Property, InputContext->GetMutableMemory())
746 Вызывает SlateIM::EndScrollBox()
748 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594513"></a>

## FAudioMotorModelDebugWidget::DrawParameterSelection::__anon4c86f1e00502

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 699 · function

```
FAudioMotorModelDebugWidget::DrawParameterSelection::__anon4c86f1e00502(const FInstancedStruct& StoredStruct)
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — []
700 Возвращает StoredStruct.GetPtr<FAudioMotorSimRuntimeContext>() != nullptr
```

<a id="sym-594514"></a>

## FAudioMotorModelDebugWidget::DrawParameterSelection::__anon4c86f1e00602

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 727 · function

```
FAudioMotorModelDebugWidget::DrawParameterSelection::__anon4c86f1e00602(const FInstancedStruct& StoredStruct)
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — []
728 Возвращает StoredStruct.GetPtr<FAudioMotorSimInputContext>() != nullptr
```

<a id="sym-594515"></a>

## FAudioMotorModelDebugWidget::CreateMotorModelObjectDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 751 · function

```
AudioMotorModelDebug::FDebugContext * FAudioMotorModelDebugWidget::CreateMotorModelObjectDebugContext(UObject * ObjectToTrack)
```

AST · строки 751–763

```
753 Вызывает ensure(ObjectToTrack)
755 Объявляет — uint32 Index = MotorSimDebugContexts.AddUnique(AudioMotorModelDebug::FDebugContext(ObjectToTrack));
757 Вызывает ensure(&MotorSimDebugContexts[Index])
759 Вызывает MotorSimDebugContexts[Index].DebugData.Add(FInstancedStruct::Make<FAudioMotorSimInputContext>())
760 Вызывает MotorSimDebugContexts[Index].DebugData.Add(FInstancedStruct::Make<FAudioMotorSimRuntimeContext>())
762 Возвращает &MotorSimDebugContexts[Index]
```

<a id="sym-594516"></a>

## FAudioMotorModelDebugWidget::CreateModelSimComponentsDebugContexts

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.cpp, строка 765 · function

```
void FAudioMotorModelDebugWidget::CreateModelSimComponentsDebugContexts(const UAudioMotorModelComponent * Model)
```

AST · строки 765–781

```
767 Если (!ensure(Model))
769   Завершает вызов без значения
774 Перебор — for(const FMotorSimEntry& MotorSimComponent : Model->SimComponents)
776   Если (UObject* MotorSimObj = MotorSimComponent.Sim.GetObject())
778     Вызывает CreateMotorModelObjectDebugContext(MotorSimObj)
```

<a id="sym-594517"></a>

## AudioMotorModelDebug::FDebugContext::FDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 20 · prototype

```
AudioMotorModelDebug::FDebugContext::FDebugContext()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594518"></a>

## AudioMotorModelDebug::FDebugContext::FDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 22 · function

```
AudioMotorModelDebug::FDebugContext::FDebugContext(const TObjectPtr<UObject> & InDebuggedObject)
```

AST · строки 22–24

```
23 Инициализирует — : DebuggedObject(InDebuggedObject)
24 Пустое тело функции.
```

<a id="sym-594519"></a>

## AudioMotorModelDebug::FDebugContext::FDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 26 · function

```
AudioMotorModelDebug::FDebugContext::FDebugContext(const TObjectPtr<UObject> & InDebuggedObject,const TArray<FInstancedStruct> & InDebugData,const TMap<FName,TSharedPtr<IParamGraph>> & InParamGraphs,bool bInDrawGraphs)
```

AST · строки 26–31

```
27 Инициализирует — : DebuggedObject(InDebuggedObject) , DebugData(InDebugData) , ParamGraphs(InParamGraphs) , bDrawGraphs(bInDrawGraphs)
31 Пустое тело функции.
```

<a id="sym-594520"></a>

## AudioMotorModelDebug::FDebugContext::~FDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 33 · function

```
AudioMotorModelDebug::FDebugContext::~FDebugContext()
```

AST · строки 33–39

```
35 Если (DetailWindow && DetailWindow->IsWidgetEnabled())
37   Вызывает DetailWindow->DisableWidget()
```

<a id="sym-594521"></a>

## AudioMotorModelDebug::FDebugContext::operator ==

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 41 · function

```
bool AudioMotorModelDebug::FDebugContext::operator ==(const FDebugContext & A) const
```

Результат определяет оператор == для левого операнда DebuggedObject и правого операнда A.DebuggedObject.

AST · строки 41–44

```
43 Возвращает DebuggedObject == A.DebuggedObject
```

<a id="sym-594522"></a>

## FAudioMotorModelDebugWidget::FAudioMotorModelDebugWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 57 · prototype

```
FAudioMotorModelDebugWidget::FAudioMotorModelDebugWidget()
```

[Разбор связанной реализации](symbols-0595.md#sym-594490)

<a id="sym-594523"></a>

## FAudioMotorModelDebugWidget::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 58 · prototype

```
void FAudioMotorModelDebugWidget::Draw()
```

[Разбор связанной реализации](symbols-0595.md#sym-594491)

<a id="sym-594524"></a>

## FAudioMotorModelDebugWidget::RegisterMotorModelComponent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 59 · prototype

```
void FAudioMotorModelDebugWidget::RegisterMotorModelComponent(UAudioMotorModelComponent * Component)
```

[Разбор связанной реализации](symbols-0595.md#sym-594504)

<a id="sym-594525"></a>

## FAudioMotorModelDebugWidget::SendAdditionalDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 60 · prototype

```
void FAudioMotorModelDebugWidget::SendAdditionalDebugData(UObject * Object,const FInstancedStruct & AdditionalData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594505)

<a id="sym-594526"></a>

## FAudioMotorModelDebugWidget::UpdateDebugContexts

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 63 · prototype

```
void FAudioMotorModelDebugWidget::UpdateDebugContexts()
```

[Разбор связанной реализации](symbols-0595.md#sym-594507)

<a id="sym-594527"></a>

## FAudioMotorModelDebugWidget::PollRegisteredModels

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 65 · prototype

```
void FAudioMotorModelDebugWidget::PollRegisteredModels()
```

[Разбор связанной реализации](symbols-0595.md#sym-594508)

<a id="sym-594528"></a>

## FAudioMotorModelDebugWidget::DrawMotorModelSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 66 · prototype

```
void FAudioMotorModelDebugWidget::DrawMotorModelSelection()
```

[Разбор связанной реализации](symbols-0595.md#sym-594492)

<a id="sym-594529"></a>

## FAudioMotorModelDebugWidget::DrawParameterSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 67 · prototype

```
void FAudioMotorModelDebugWidget::DrawParameterSelection(AudioMotorModelDebug::FDebugContext & DebugContext)
```

[Разбор связанной реализации](symbols-0595.md#sym-594512)

<a id="sym-594530"></a>

## FAudioMotorModelDebugWidget::InstantiateMotorModelDetails

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 69 · prototype

```
void FAudioMotorModelDebugWidget::InstantiateMotorModelDetails(UAudioMotorModelComponent * Model)
```

[Разбор связанной реализации](symbols-0595.md#sym-594493)

<a id="sym-594531"></a>

## FAudioMotorModelDebugWidget::DrawMotorSimComponentList

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 70 · prototype

```
void FAudioMotorModelDebugWidget::DrawMotorSimComponentList()
```

[Разбор связанной реализации](symbols-0595.md#sym-594496)

<a id="sym-594532"></a>

## FAudioMotorModelDebugWidget::CreateMotorModelObjectDebugContext

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 71 · prototype

```
AudioMotorModelDebug::FDebugContext * FAudioMotorModelDebugWidget::CreateMotorModelObjectDebugContext(UObject * ObjectToTrack)
```

[Разбор связанной реализации](symbols-0595.md#sym-594515)

<a id="sym-594533"></a>

## FAudioMotorModelDebugWidget::CreateModelSimComponentsDebugContexts

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 72 · prototype

```
void FAudioMotorModelDebugWidget::CreateModelSimComponentsDebugContexts(const UAudioMotorModelComponent * Model)
```

[Разбор связанной реализации](symbols-0595.md#sym-594516)

<a id="sym-594534"></a>

## FAudioMotorModelDebugWidget::GenerateParamSelector

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 74 · prototype

```
void FAudioMotorModelDebugWidget::GenerateParamSelector(const FProperty & ParamProperty,void * PropertyContainer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594500)

<a id="sym-594535"></a>

## FAudioMotorModelDebugWidget::DrawParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 75 · prototype

```
void FAudioMotorModelDebugWidget::DrawParameterGraphs()
```

[Разбор связанной реализации](symbols-0595.md#sym-594509)

<a id="sym-594536"></a>

## FAudioMotorModelDebugWidget::PollParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 76 · prototype

```
void FAudioMotorModelDebugWidget::PollParameterGraphs()
```

[Разбор связанной реализации](symbols-0595.md#sym-594510)

<a id="sym-594537"></a>

## FAudioMotorModelDebugWidget::DrawObjectPropertiesTree

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 78 · prototype

```
void FAudioMotorModelDebugWidget::DrawObjectPropertiesTree(const TObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-0595.md#sym-594494)

<a id="sym-594538"></a>

## FAudioMotorModelDebugWidget::DrawMotorSimComponentDetailButton

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 79 · prototype

```
void FAudioMotorModelDebugWidget::DrawMotorSimComponentDetailButton(AudioMotorModelDebug::FDebugContext & DebugContext)
```

[Разбор связанной реализации](symbols-0595.md#sym-594495)

<a id="sym-594539"></a>

## FAudioMotorModelDebugWidget::CreateParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 81 · prototype

```
TSharedPtr<AudioMotorModelDebug::IParamGraph> FAudioMotorModelDebugWidget::CreateParamGraph(const FProperty & ParamProperty,void * PropertyContainer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594502)

<a id="sym-594540"></a>

## FAudioMotorModelDebugWidget::CreateParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 82 · prototype

```
TSharedPtr<AudioMotorModelDebug::IParamGraph> FAudioMotorModelDebugWidget::CreateParamGraph(const FName & GraphedPropertyName,const FProperty & ParamProperty,void * PropertyContainer)
```

[Разбор связанной реализации](symbols-0595.md#sym-594503)

<a id="sym-594541"></a>

## FAudioMotorModelDebugWidget::RegisterTrackedObject

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 84 · prototype

```
void FAudioMotorModelDebugWidget::RegisterTrackedObject(const AudioMotorModelDebug::FDebugContext & InTrackedObject)
```

[Разбор связанной реализации](symbols-0595.md#sym-594497)

<a id="sym-594542"></a>

## FAudioMotorModelDebugWidget::UnregisterTrackedObject

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidget.h, строка 85 · prototype

```
void FAudioMotorModelDebugWidget::UnregisterTrackedObject(TObjectPtr<UObject> DebuggedObject)
```

[Разбор связанной реализации](symbols-0595.md#sym-594498)

<a id="sym-594543"></a>

## FAudioMotorModelDebugWidgetChildWindow::FAudioMotorModelDebugWidgetChildWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidgetChildWindow.h, строка 13 · function

```
FAudioMotorModelDebugWidgetChildWindow::FAudioMotorModelDebugWidgetChildWindow(const FStringView & WindowTitle,FVector2f WindowSize)
```

AST · строки 13–17

```
14 Инициализирует — : FSlateIMWidgetBase(WindowTitle) , WindowTitle(WindowTitle) , WindowSize(WindowSize)
17 Пустое тело функции.
```

<a id="sym-594544"></a>

## FAudioMotorModelDebugWidgetChildWindow::DrawWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidgetChildWindow.h, строка 20 · prototype

```
void FAudioMotorModelDebugWidgetChildWindow::DrawWindow(float DeltaTime)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594545"></a>

## FAudioMotorModelDebugWidgetChildWindow::DrawWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidgetChildWindow.h, строка 23 · function

```
void FAudioMotorModelDebugWidgetChildWindow::DrawWidget(float DeltaTime)
```

AST · строки 23–41

```
25 Если (!SlateIM::CanUpdateSlateIM())
27   Завершает вызов без значения
30 Объявляет — const bool bIsDrawingWindow = SlateIM::BeginWindowRoot(GetWidgetName(), WindowTitle, WindowSize);
31 Если (bIsDrawingWindow)
33   Вызывает DrawWindow(DeltaTime)
35 Вызывает SlateIM::EndRoot()
37 Если (!bIsDrawingWindow)
39   Вызывает DisableWidget()
```

<a id="sym-594546"></a>

## FAudioMotorModelDebugDetailWindow::FAudioMotorModelDebugDetailWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidgetChildWindow.h, строка 51 · function

```
FAudioMotorModelDebugDetailWindow::FAudioMotorModelDebugDetailWindow(const FStringView & WindowTitle,const FVector2f & WindowSize)
```

AST · строки 51–53

```
52 Инициализирует — : FAudioMotorModelDebugWidgetChildWindow(WindowTitle, WindowSize)
53 Пустое тело функции.
```

<a id="sym-594547"></a>

## FAudioMotorModelDebugDetailWindow::SendDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebugWidgetChildWindow.h, строка 55 · prototype

```
void FAudioMotorModelDebugDetailWindow::SendDebugData(TConstArrayView<FInstancedStruct> DebugDataView)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594548"></a>

## AudioMotorModelDebug::FDoubleRingBufferParamGraph::FDoubleRingBufferParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.cpp, строка 5 · function

```
AudioMotorModelDebug::FDoubleRingBufferParamGraph::FDoubleRingBufferParamGraph(const FName & ParameterName,const FParamGraphSettings & InGraphSettings)
```

Границы Ctags · строки 5–10

```
10 Пустое тело функции.
```

<a id="sym-594549"></a>

## AudioMotorModelDebug::FDoubleRingBufferParamGraph::DrawGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.cpp, строка 12 · function

```
void AudioMotorModelDebug::FDoubleRingBufferParamGraph::DrawGraph(const double & ParamValue)
```

Границы Ctags · строки 12–67

```
14 Если (GraphValues.Num() >= NumFrames)
16   Вызывает GraphValues.PopFront()
19 Вызывает GraphValues.Emplace(ParamValue)
21 Вызывает SlateIM::Padding(FMargin(1, 1))
23 Вызывает SlateIM::BeginVerticalStack()
25 Вызывает SlateIM::BeginHorizontalStack()
27 Вызывает SlateIM::Text(ParamName.ToString(), GraphLineColor)
28 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), ParamValue), GraphLineColor)
30 Вызывает SlateIM::EndHorizontalStack()
33 Вызывает SlateIM::BeginHorizontalStack()
35 Вызывает SlateIM::MaxHeight(100.f * Scale)
36 Вызывает SlateIM::MaxWidth(200.f * Scale)
39 Вызывает SlateIM::BeginGraph()
41 Если (ParamValue > GraphRange.GetUpperBoundValue())
43   Вызывает GraphRange.SetUpperBoundValue(ParamValue)
46 Если (ParamValue < GraphRange.GetLowerBoundValue())
48   Вызывает GraphRange.SetLowerBoundValue(ParamValue)
51 Вызывает SlateIM::GraphLine(GraphValues.Compact(), GraphLineColor, 3.f, GraphRange)
52 Вызывает SlateIM::EndGraph()
54 Вызывает SlateIM::BeginVerticalStack()
55 Вызывает SlateIM::Padding(FMargin(0, 0))
56 Вызывает SlateIM::VAlign(VAlign_Top)
57 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), GraphRange.GetUpperBoundValue()), GraphLineColor)
58 Вызывает SlateIM::Fill()
59 Вызывает SlateIM::VAlign(VAlign_Bottom)
60 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), GraphRange.GetLowerBoundValue()), GraphLineColor)
61 Вызывает SlateIM::EndVerticalStack()
63 Вызывает SlateIM::EndHorizontalStack()
66 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-594550"></a>

## AudioMotorModelDebug::FPropertyGraph::FPropertyGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.cpp, строка 69 · function

```
AudioMotorModelDebug::FPropertyGraph::FPropertyGraph(const FName & InPropertyName,const FProperty & InParamProperty,const void * PropertyContainerPtr,const FParamGraphSettings & InGraphSettings)
```

Границы Ctags · строки 69–89

```
73 Если (const FIntProperty* IntProp = CastField<FIntProperty>(&InParamProperty))
75   Вызывает PropertyFieldVariant.Set<const FIntProperty*>(IntProp)
77 Иначе
77   Если (const FFloatProperty* FloatProp = CastField<FFloatProperty>(&InParamProperty))
79     Вызывает PropertyFieldVariant.Set<const FFloatProperty*>(FloatProp)
81   Иначе
81     Если (const FBoolProperty* BoolProp = CastField<FBoolProperty>(&InParamProperty))
83       Вызывает PropertyFieldVariant.Set<const FBoolProperty*>(BoolProp)
85     Иначе
87       Вызывает ensureMsgf(false, TEXT("Unsupported property type for graphing"))
```

<a id="sym-594551"></a>

## AudioMotorModelDebug::FPropertyGraph::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.cpp, строка 91 · function

```
void AudioMotorModelDebug::FPropertyGraph::Draw()
```

Границы Ctags · строки 91–97

```
93 Объявляет — const double PropertyValue = GetPropertyValue<double>();
94 Вызывает DrawGraph(PropertyValue)
96 Вызывает GraphValues.Emplace(PropertyValue)
```

<a id="sym-594552"></a>

## AudioMotorModelDebug::IParamGraph::~IParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 23 · prototype

```
AudioMotorModelDebug::IParamGraph::~IParamGraph()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-594553"></a>

## AudioMotorModelDebug::IParamGraph::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 25 · prototype

```
void AudioMotorModelDebug::IParamGraph::Draw()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594554"></a>

## AudioMotorModelDebug::IParamGraph::SetScale

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 26 · prototype

```
void AudioMotorModelDebug::IParamGraph::SetScale(const float InScale)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594555"></a>

## AudioMotorModelDebug::IParamGraph::SetNumFrames

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 27 · prototype

```
void AudioMotorModelDebug::IParamGraph::SetNumFrames(const uint32 InNumFrames)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-594556"></a>

## AudioMotorModelDebug::TParamGraphRingBuffer::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 34 · function

```
void AudioMotorModelDebug::TParamGraphRingBuffer::Draw()
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-594557"></a>

## AudioMotorModelDebug::TParamGraphRingBuffer::SetScale

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 35 · function

```
void AudioMotorModelDebug::TParamGraphRingBuffer::SetScale(const float InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Scale значение InScale
```

<a id="sym-594558"></a>

## AudioMotorModelDebug::TParamGraphRingBuffer::SetNumFrames

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 40 · function

```
void AudioMotorModelDebug::TParamGraphRingBuffer::SetNumFrames(const uint32 InNumFrames)
```

AST · строки 40–51

```
42 Объявляет — int32 ClampedInNumFrames = FMath::Clamp(InNumFrames, 1, NumFramesMax);
44 Если (ClampedInNumFrames < GraphValues.Num())
46   Объявляет — int32 FramesToPop = FMath::Abs(GraphValues.Num() - ClampedInNumFrames);
47   Вызывает GraphValues.Pop(FramesToPop)
50 Записывает в NumFrames значение InNumFrames
```

<a id="sym-594559"></a>

## AudioMotorModelDebug::FDoubleRingBufferParamGraph::FDoubleRingBufferParamGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 65 · prototype

```
AudioMotorModelDebug::FDoubleRingBufferParamGraph::FDoubleRingBufferParamGraph(const FName & ParameterName,const FParamGraphSettings & InGraphSettings=FParamGraphSettings ())
```

[Разбор связанной реализации](symbols-0595.md#sym-594548)

<a id="sym-594560"></a>

## AudioMotorModelDebug::FDoubleRingBufferParamGraph::DrawGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 68 · prototype

```
void AudioMotorModelDebug::FDoubleRingBufferParamGraph::DrawGraph(const double & ParamValue)
```

[Разбор связанной реализации](symbols-0595.md#sym-594549)

<a id="sym-594561"></a>

## AudioMotorModelDebug::FPropertyGraph::FPropertyGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 83 · prototype

```
AudioMotorModelDebug::FPropertyGraph::FPropertyGraph(const FName & InPropertyName,const FProperty & InParamProperty,const void * PropertyContainerPtr,const FParamGraphSettings & InGraphSettings=FParamGraphSettings ())
```

[Разбор связанной реализации](symbols-0595.md#sym-594550)

<a id="sym-594562"></a>

## AudioMotorModelDebug::FPropertyGraph::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 85 · prototype

```
void AudioMotorModelDebug::FPropertyGraph::Draw()
```

[Разбор связанной реализации](symbols-0595.md#sym-594551)

<a id="sym-594563"></a>

## AudioMotorModelDebug::FPropertyGraph::GetPropertyValue

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 89 · function

```
OutValue AudioMotorModelDebug::FPropertyGraph::GetPropertyValue()
```

AST · строки 89–119

```
91 Если (!ensureMsgf(PropertyValuePtr, TEXT("Null property value ptr, property will not be graphed")))
93   Возвращает OutValue()
96 Если (const FIntProperty** StoredIntPropPtr = PropertyFieldVariant.TryGet<const FIntProperty*>())
98   Если (const FIntProperty* IntPropPtr = *StoredIntPropPtr)
100     Возвращает static_cast<OutValue>(IntPropPtr->GetPropertyValue(PropertyValuePtr))
103 Иначе
103   Если (const FFloatProperty** StoredFloatPropPtr = PropertyFieldVariant.TryGet<const FFloatProperty*>())
105     Если (const FFloatProperty* FloatPropPtr = *StoredFloatPropPtr)
107       Возвращает static_cast<OutValue>(FloatPropPtr->GetPropertyValue(PropertyValuePtr))
110   Иначе
110     Если (const FBoolProperty** StoredBoolPropPtr = PropertyFieldVariant.TryGet<const FBoolProperty*>())
112       Если (const FBoolProperty* BoolPropPtr = *StoredBoolPropPtr)
114         Возвращает static_cast<OutValue>(BoolPropPtr->GetPropertyValue(PropertyValuePtr))
118 Возвращает OutValue()
```

<a id="sym-594564"></a>

## AudioMotorModelDebug::FParamPtrGraph::FParamPtrGraph

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 131 · function

```
AudioMotorModelDebug::FParamPtrGraph::FParamPtrGraph(const FName & InParamName,const ParamType * InParamToDraw,const FParamGraphSettings & InGraphSettings=FParamGraphSettings ())
```

AST · строки 131–134

```
132 Инициализирует — : FDoubleRingBufferParamGraph(InParamName, InGraphSettings) , ParamToDraw(InParamToDraw)
134 Пустое тело функции.
```

<a id="sym-594565"></a>

## AudioMotorModelDebug::FParamPtrGraph::Draw

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerParamGraph.h, строка 136 · function

```
void AudioMotorModelDebug::FParamPtrGraph::Draw()
```

AST · строки 136–144

```
138 Если (ParamToDraw == nullptr)
140   Завершает вызов без значения
143 Вызывает DrawGraph(*ParamToDraw)
```

<a id="sym-594566"></a>

## AudioMotorModelDebuggerPropertyUI::DrawPropertyUI

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.cpp, строка 13 · function

```
void AudioMotorModelDebuggerPropertyUI::DrawPropertyUI(const FProperty & InProperty,void * ContainerPtr,bool bDisplayPropertyName)
```

AST · строки 13–96

```
15 Если (!ensure(ContainerPtr))
17   Завершает вызов без значения
20 Если (!CanDrawProperty(InProperty))
22   Завершает вызов без значения
25 Вызывает SlateIM::BeginHorizontalStack()
27 Если (bDisplayPropertyName)
29   Вызывает SlateIM::VAlign(VAlign_Center)
30   Вызывает SlateIM::Text(FString::Printf(TEXT("%s"), *InProperty.GetName()))
33 Если (const FFloatProperty* FloatProp = CastField<FFloatProperty>(&InProperty))
35   Объявляет — const float PropertyValue = FloatProp->GetPropertyValue_InContainer(ContainerPtr);
36   Объявляет — float SpinBoxValue = PropertyValue;
38   Объявляет — float MinSpinBoxValue = AudioMotorModelDebuggerPropertyUIPrivate::MinSpinboxValue;
39   Объявляет — float MaxSpinBoxValue = AudioMotorModelDebuggerPropertyUIPrivate::MaxSpinboxValue;
41   Ветка препроцессора — #if WITH_METADATA
42     Объявляет — TPair<float,float> MinMax = GetMinMaxClampFromPropertyMetadata<float>(InProperty, TPair<float, float>(MinSpinBoxValue, MaxSpinBoxValue));
43     Записывает в MinSpinBoxValue значение MinMax.Key
44     Записывает в MaxSpinBoxValue значение MinMax.Value
47   Вызывает SlateIM::VAlign(VAlign_Center)
48   Если (SlateIM::SpinBox(SpinBoxValue, MinSpinBoxValue, MaxSpinBoxValue))
50     Если (SpinBoxValue != PropertyValue)
52       Вызывает FloatProp->SetValue_InContainer(ContainerPtr, SpinBoxValue)
56 Иначе
56   Если (const FIntProperty* IntProp = CastField<FIntProperty>(&InProperty))
58     Объявляет — const int32 PropertyValue = IntProp->GetPropertyValue_InContainer(ContainerPtr);
59     Объявляет — int32 SpinBoxValue = PropertyValue;
61     Объявляет — int32 MinSpinBoxValue = AudioMotorModelDebuggerPropertyUIPrivate::MinSpinboxValue;
62     Объявляет — int32 MaxSpinBoxValue = AudioMotorModelDebuggerPropertyUIPrivate::MaxSpinboxValue;
64     Ветка препроцессора — #if WITH_EDITORONLY_DATA
65       Объявляет — TPair<int32,int32> MinMax = GetMinMaxClampFromPropertyMetadata<int32>(InProperty, TPair<int32, int32>(MinSpinBoxValue, MaxSpinBoxValue));
66       Записывает в MinSpinBoxValue значение MinMax.Key
67       Записывает в MaxSpinBoxValue значение MinMax.Value
70     Вызывает SlateIM::VAlign(VAlign_Center)
71     Если (SlateIM::SpinBox(SpinBoxValue, MinSpinBoxValue, MaxSpinBoxValue))
73       Если (SpinBoxValue != PropertyValue)
75         Вызывает IntProp->SetValue_InContainer(ContainerPtr, SpinBoxValue)
79   Иначе
79     Если (const FBoolProperty* BoolProp = CastField<FBoolProperty>(&InProperty))
81       Объявляет — const bool PropertyValue = BoolProp->GetPropertyValue_InContainer(ContainerPtr);
82       Объявляет — bool CheckBoxValue = PropertyValue;
84       Вызывает SlateIM::VAlign(VAlign_Center)
85       Если (SlateIM::CheckBox(TEXT(""), CheckBoxValue))
87         Если (CheckBoxValue != PropertyValue)
89           Вызывает BoolProp->SetValue_InContainer(ContainerPtr, &CheckBoxValue)
95 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594567"></a>

## AudioMotorModelDebuggerPropertyUI::DrawArrayPropertyUI

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.cpp, строка 98 · function

```
void AudioMotorModelDebuggerPropertyUI::DrawArrayPropertyUI(const FArrayProperty & InArrayProperty,const void * ContainerPtr,bool bDisplayArrayName)
```

AST · строки 98–121

```
100 Если (bDisplayArrayName)
102   Вызывает SlateIM::Text(InArrayProperty.GetName())
105 Объявляет — FScriptArrayHelper ArrayHelper(&InArrayProperty, ContainerPtr);
107 Вызывает SlateIM::BeginVerticalStack()
108 Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ++ElementIndex)
110   Объявляет — void* ValueAddress = ArrayHelper.GetRawPtr(ElementIndex);
112   Вызывает SlateIM::BeginHorizontalStack()
114   Вызывает SlateIM::VAlign(VAlign_Center)
115   Вызывает SlateIM::Text(FString::Printf(TEXT("%d"), ElementIndex))
116   Вызывает DrawPropertyUI(*InArrayProperty.Inner, ValueAddress, false)
118   Вызывает SlateIM::EndHorizontalStack()
120 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-594568"></a>

## AudioMotorModelDebuggerPropertyUI::CanDrawProperty

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.cpp, строка 123 · function

```
bool AudioMotorModelDebuggerPropertyUI::CanDrawProperty(const FProperty & InProperty)
```

AST · строки 123–128

```
125 Объявляет — bool bSupportedType = InProperty.IsA<FFloatProperty>() || InProperty.IsA<FIntProperty>() || InProperty.IsA<FBoolProperty>();
126 Возвращает bSupportedType
```

<a id="sym-594569"></a>

## AudioMotorModelDebuggerPropertyUI::DrawPropertyUI

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.h, строка 11 · prototype

```
void AudioMotorModelDebuggerPropertyUI::DrawPropertyUI(const FProperty & InProperty,void * ContainerPtr,bool bDisplayPropertyName=true)
```

[Разбор связанной реализации](symbols-0595.md#sym-594566)

<a id="sym-594570"></a>

## AudioMotorModelDebuggerPropertyUI::DrawArrayPropertyUI

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.h, строка 12 · prototype

```
void AudioMotorModelDebuggerPropertyUI::DrawArrayPropertyUI(const FArrayProperty & InArrayProperty,const void * ContainerPtr,bool bDisplayArrayName=true)
```

[Разбор связанной реализации](symbols-0595.md#sym-594567)

<a id="sym-594571"></a>

## AudioMotorModelDebuggerPropertyUI::CanDrawProperty

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelDebuggerPropertyUI.h, строка 13 · prototype

```
bool AudioMotorModelDebuggerPropertyUI::CanDrawProperty(const FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0595.md#sym-594568)

<a id="sym-594572"></a>

## FAudioMotorModelSlateIMDebugger::FAudioMotorModelSlateIMDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.cpp, строка 5 · function

```
FAudioMotorModelSlateIMDebugger::FAudioMotorModelSlateIMDebugger()
```

AST · строки 5–11

```
6 Инициализирует — : SlateIMWindow(TEXT("Fort.VehicleAudio.ToggleMotorModelDebuggerWindow"), TEXT("")) #if WITH_ENGINE , SlateIMViewportWidget(TEXT("Fort.VehicleAudio.ToggleMotorModelDebuggerViewport"), TEXT(""))
10 Пустое тело функции.
```

<a id="sym-594573"></a>

## FAudioMotorModelSlateIMDebugger::RegisterComponentWithDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.cpp, строка 13 · function

```
void FAudioMotorModelSlateIMDebugger::RegisterComponentWithDebugger(UAudioMotorModelComponent * Component)
```

AST · строки 13–17

```
15 Вызывает SlateIMWindow.DebugWidget.RegisterMotorModelComponent(Component)
16 Вызывает SlateIMViewportWidget.DebugWidget.RegisterMotorModelComponent(Component)
```

<a id="sym-594574"></a>

## FAudioMotorModelSlateIMDebugger::SendAdditionalDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.cpp, строка 19 · function

```
void FAudioMotorModelSlateIMDebugger::SendAdditionalDebugData(UObject * Object,const FInstancedStruct & InData)
```

AST · строки 19–23

```
21 Вызывает SlateIMWindow.DebugWidget.SendAdditionalDebugData(Object, InData)
22 Вызывает SlateIMViewportWidget.DebugWidget.SendAdditionalDebugData(Object, InData)
```

<a id="sym-594575"></a>

## FAudioMotorModelSlateIMDebugger::FAudioMotorModelSlateIMDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.h, строка 12 · prototype

```
FAudioMotorModelSlateIMDebugger::FAudioMotorModelSlateIMDebugger()
```

[Разбор связанной реализации](symbols-0595.md#sym-594572)

<a id="sym-594576"></a>

## FAudioMotorModelSlateIMDebugger::RegisterComponentWithDebugger

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.h, строка 14 · prototype

```
void FAudioMotorModelSlateIMDebugger::RegisterComponentWithDebugger(UAudioMotorModelComponent * MotorModelComponent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594573)

<a id="sym-594577"></a>

## FAudioMotorModelSlateIMDebugger::SendAdditionalDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMDebugger.h, строка 15 · prototype

```
void FAudioMotorModelSlateIMDebugger::SendAdditionalDebugData(UObject * Object,const FInstancedStruct & InData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594574)

<a id="sym-594578"></a>

## FAudioMotorModelSlateIMWindow::FAudioMotorModelSlateIMWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.cpp, строка 18 · function

```
FAudioMotorModelSlateIMWindow::FAudioMotorModelSlateIMWindow(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 18–20

```
19 Инициализирует — : FSlateIMNomadTabBase(TEXT("Audio Motor Model Slate IM Window"), Command, CommandHelp, FSlateIcon("CoreStyle", "Launcher.Tabs.Tools"))
20 Пустое тело функции.
```

<a id="sym-594579"></a>

## FAudioMotorModelSlateIMWindow::DrawContent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.cpp, строка 22 · function

```
void FAudioMotorModelSlateIMWindow::DrawContent(float DeltaTime)
```

Передаёт управление DebugWidget.Draw без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает DebugWidget.Draw()
```

<a id="sym-594580"></a>

## FAudioMotorModelSlateIMViewportWidget::FAudioMotorModelSlateIMViewportWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.cpp, строка 28 · function

```
FAudioMotorModelSlateIMViewportWidget::FAudioMotorModelSlateIMViewportWidget(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 28–33

```
29 Инициализирует — : FSlateIMWidgetWithCommandBase(Command, CommandHelp)
31 Записывает в Layout.Anchors значение AudioMotorModelSlateIMWindowPrivate::ViewportAnchors
32 Записывает в Layout.Alignment значение AudioMotorModelSlateIMWindowPrivate::ViewportAlignment
```

<a id="sym-594581"></a>

## FAudioMotorModelSlateIMViewportWidget::DrawWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.cpp, строка 35 · function

```
void FAudioMotorModelSlateIMViewportWidget::DrawWidget(float DeltaTime)
```

AST · строки 35–45

```
37 Если (GEngine && GEngine->GameViewport)
39   Если (SlateIM::BeginViewportRoot("AudioMotorModelSlateIMViewportWidget", GEngine->GameViewport, Layout))
41     Вызывает DebugWidget.Draw()
43   Вызывает SlateIM::EndRoot()
```

<a id="sym-594582"></a>

## FAudioMotorModelSlateIMWindow::FAudioMotorModelSlateIMWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.h, строка 12 · prototype

```
FAudioMotorModelSlateIMWindow::FAudioMotorModelSlateIMWindow(const TCHAR * Command,const TCHAR * CommandHelp)
```

[Разбор связанной реализации](symbols-0595.md#sym-594578)

<a id="sym-594583"></a>

## FAudioMotorModelSlateIMWindow::DrawContent

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.h, строка 14 · prototype

```
void FAudioMotorModelSlateIMWindow::DrawContent(float DeltaTime)
```

[Разбор связанной реализации](symbols-0595.md#sym-594579)

<a id="sym-594584"></a>

## FAudioMotorModelSlateIMViewportWidget::FAudioMotorModelSlateIMViewportWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.h, строка 23 · prototype

```
FAudioMotorModelSlateIMViewportWidget::FAudioMotorModelSlateIMViewportWidget(const TCHAR * Command,const TCHAR * CommandHelp)
```

[Разбор связанной реализации](symbols-0595.md#sym-594580)

<a id="sym-594585"></a>

## FAudioMotorModelSlateIMViewportWidget::DrawWidget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorModelSlateIMWindow.h, строка 25 · prototype

```
void FAudioMotorModelSlateIMViewportWidget::DrawWidget(float DeltaTime)
```

[Разбор связанной реализации](symbols-0595.md#sym-594581)

<a id="sym-594586"></a>

## FAudioMotorSimDebugModule::StartupModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorSimDebug.cpp, строка 11 · function

```
void FAudioMotorSimDebugModule::StartupModule()
```

AST · строки 11–15

```
13 Записывает в SlateIMDebugger значение MakeUnique<FAudioMotorModelSlateIMDebugger>()
14 Вызывает IModularFeatures::Get().RegisterModularFeature(AudioMotorModelDebugger::DebuggerModularFeatureName, SlateIMDebugger.Get())
```

<a id="sym-594587"></a>

## FAudioMotorSimDebugModule::ShutdownModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/AudioMotorSimDebug.cpp, строка 17 · function

```
void FAudioMotorSimDebugModule::ShutdownModule()
```

AST · строки 17–21

```
19 Вызывает IModularFeatures::Get().UnregisterModularFeature(AudioMotorModelDebugger::DebuggerModularFeatureName, SlateIMDebugger.Get())
20 Вызывает SlateIMDebugger.Reset()
```

<a id="sym-594588"></a>

## FMotorSimComponentDetailWindow::FMotorSimComponentDetailWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 12 · function

```
FMotorSimComponentDetailWindow::FMotorSimComponentDetailWindow(const FStringView & WindowTitle)
```

AST · строки 12–16

```
13 Инициализирует — : FAudioMotorModelDebugDetailWindow(WindowTitle, FVector2f(600,400))
15 Вызывает EnableMotorSimComponentDetails()
```

<a id="sym-594589"></a>

## FMotorSimComponentDetailWindow::SendDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 18 · function

```
void FMotorSimComponentDetailWindow::SendDebugData(TConstArrayView<FInstancedStruct> DebugDataView)
```

AST · строки 18–35

```
20 Если (!IsWidgetEnabled())
22   Завершает вызов без значения
25 Перебор — for(const FInstancedStruct& InstancedStruct : DebugDataView)
27   Если (const FAudioMotorSimDebugDataBase* MotorSimDebugData = InstancedStruct.GetPtr<FAudioMotorSimDebugDataBase>())
29     Перебор — for(const TPair<FName, double>& ParameterNameAndValue : MotorSimDebugData->ParameterValues)
31       Вызывает ParameterValues.Add(ParameterNameAndValue.Key, ParameterNameAndValue.Value)
```

<a id="sym-594590"></a>

## FMotorSimComponentDetailWindow::DrawWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 37 · function

```
void FMotorSimComponentDetailWindow::DrawWindow(float DeltaTime)
```

AST · строки 37–56

```
39 Вызывает SlateIM::BeginBorder(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
40 Вызывает SlateIM::Fill()
41 Вызывает SlateIM::HAlign(HAlign_Fill)
42 Вызывает SlateIM::VAlign(VAlign_Fill)
43 Вызывает SlateIM::Padding({ 5.f })
45 Вызывает SlateIM::BeginScrollBox()
47 Вызывает SlateIM::BeginHorizontalStack()
49 Вызывает DrawParameterSelection()
50 Вызывает SlateIM::Spacer({ 10, 1 })
51 Вызывает DrawParameterGraphs()
53 Вызывает SlateIM::EndHorizontalStack()
55 Вызывает SlateIM::EndScrollBox()
```

<a id="sym-594591"></a>

## FMotorSimComponentDetailWindow::GenerateParamSelector

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 58 · function

```
void FMotorSimComponentDetailWindow::GenerateParamSelector(const TPair<FName,double> & ParamNameValue)
```

AST · строки 58–89

```
60 Объявляет — const FName& ParamName = ParamNameValue.Key;
61 Объявляет — const double& ParamValue = ParamNameValue.Value;
63 Объявляет — const bool bIsParamDrawn = ParamGraphs.Find(ParamName) != nullptr;
64 Объявляет — bool CheckState = bIsParamDrawn;
66 Вызывает SlateIM::BeginHorizontalStack()
68 Вызывает SlateIM::VAlign(VAlign_Center)
69 Вызывает SlateIM::CheckBox(TEXT(""), CheckState)
72 Если (CheckState != bIsParamDrawn)
74   Если (!bIsParamDrawn)
76     Вызывает ParamGraphs.Add(ParamName, AudioMotorModelDebug::FParamPtrGraph<const double>(ParamName, &ParamValue))
78   Иначе
80     Вызывает ParamGraphs.Remove(ParamName)
85 Вызывает SlateIM::VAlign(VAlign_Center)
86 Вызывает SlateIM::Text(FString::Printf(TEXT("%s: %f"), *ParamName.ToString(), ParamValue))
88 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594592"></a>

## FMotorSimComponentDetailWindow::DrawParameterSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 91 · function

```
void FMotorSimComponentDetailWindow::DrawParameterSelection()
```

AST · строки 91–107

```
93 Вызывает SlateIM::BeginHorizontalStack()
95 Вызывает SlateIM::BeginScrollBox()
97 Вызывает SlateIM::Text(TEXT("Params"), FColorList::Green)
99 Перебор — for (const TPair<FName, double>& NameValuePair : ParameterValues)
101   Вызывает GenerateParamSelector(NameValuePair)
104 Вызывает SlateIM::EndScrollBox()
106 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-594593"></a>

## FMotorSimComponentDetailWindow::DrawParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 109 · function

```
void FMotorSimComponentDetailWindow::DrawParameterGraphs()
```

AST · строки 109–168

```
111 Вызывает SlateIM::BeginVerticalStack()
113 Вызывает SlateIM::BeginVerticalStack()
115 Вызывает SlateIM::Text(TEXT("Parameter Graphs"), FColorList::Green)
117 Вызывает SlateIM::BeginHorizontalStack()
119 Вызывает SlateIM::Text(TEXT("Num Graphs in Row "))
120 Вызывает SlateIM::MinWidth(50.f)
122 Если (SlateIM::EditableText(GraphRowSizeText))
124   Записывает в LiveGraphRowSize значение FMath::Clamp(FCString::Atoi(*GraphRowSizeText), 1, MaxGraphRowSize)
127 Вызывает SlateIM::EndHorizontalStack()
129 Вызывает SlateIM::Text(FString::Printf(TEXT("Scale: %f"), ParamGraphScale))
130 Вызывает SlateIM::Slider(ParamGraphScale, 0, ParamGraphScaleMax, 1)
132 Вызывает SlateIM::Text(FString::Printf(TEXT("NumFrames: %0.f"), ParamGraphNumFrames))
133 Вызывает SlateIM::Slider(ParamGraphNumFrames, 1, ParamGraphNumFramesMax, 1)
136 Вызывает SlateIM::EndVerticalStack()
138 Вызывает SlateIM::BeginVerticalStack()
140 Объявляет — int32 NumDrawnGraphs = 0;
141 Перебор — for(TPair<FName, AudioMotorModelDebug::FParamPtrGraph<const double>>& PropertyGraph : ParamGraphs)
144   Если (NumDrawnGraphs % LiveGraphRowSize == 0)
146     Вызывает SlateIM::BeginHorizontalStack()
149   Вызывает PropertyGraph.Value.Draw()
150   Вызывает PropertyGraph.Value.SetScale(ParamGraphScale)
151   Вызывает PropertyGraph.Value.SetNumFrames(ParamGraphNumFrames)
152   Операция — NumDrawnGraphs++
154   Если (NumDrawnGraphs % LiveGraphRowSize == 0)
156     Вызывает SlateIM::EndHorizontalStack()
160 Если (NumDrawnGraphs % LiveGraphRowSize != 0)
162   Вызывает SlateIM::EndHorizontalStack()
165 Вызывает SlateIM::EndVerticalStack()
167 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-594594"></a>

## FMotorSimComponentDetailWindow::EnableMotorSimComponentDetails

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.cpp, строка 170 · function

```
void FMotorSimComponentDetailWindow::EnableMotorSimComponentDetails() const
```

AST · строки 170–186

```
172 Объявляет — IConsoleVariable* MotorSimComponentDetailsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Fort.VehicleAudio.MotorSimDebugDataCollection"));
174 Если (MotorSimComponentDetailsCVar)
176   Объявляет — bool IsEnabled = MotorSimComponentDetailsCVar->GetBool();
177   Если (!IsEnabled)
179     Вызывает MotorSimComponentDetailsCVar->Set(true)
182 Иначе
184   Вызывает UE_LOGF(LogInit, Log, "MotorSimComponentDetailsCVar not found. Detail window will not work")
```

<a id="sym-594595"></a>

## FMotorSimComponentDetailWindow::FMotorSimComponentDetailWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 16 · prototype

```
FMotorSimComponentDetailWindow::FMotorSimComponentDetailWindow(const FStringView & WindowTitle)
```

[Разбор связанной реализации](symbols-0595.md#sym-594588)

<a id="sym-594596"></a>

## FMotorSimComponentDetailWindow::SendDebugData

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 18 · prototype

```
void FMotorSimComponentDetailWindow::SendDebugData(TConstArrayView<FInstancedStruct> DebugDataView)
```

[Разбор связанной реализации](symbols-0595.md#sym-594589)

<a id="sym-594597"></a>

## FMotorSimComponentDetailWindow::DrawWindow

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 21 · prototype

```
void FMotorSimComponentDetailWindow::DrawWindow(float DeltaTime)
```

[Разбор связанной реализации](symbols-0595.md#sym-594590)

<a id="sym-594598"></a>

## FMotorSimComponentDetailWindow::GenerateParamSelector

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 22 · prototype

```
void FMotorSimComponentDetailWindow::GenerateParamSelector(const TPair<FName,double> & ParamNameValue)
```

[Разбор связанной реализации](symbols-0595.md#sym-594591)

<a id="sym-594599"></a>

## FMotorSimComponentDetailWindow::DrawParameterSelection

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 23 · prototype

```
void FMotorSimComponentDetailWindow::DrawParameterSelection()
```

[Разбор связанной реализации](symbols-0595.md#sym-594592)

<a id="sym-594600"></a>

## FMotorSimComponentDetailWindow::DrawParameterGraphs

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 24 · prototype

```
void FMotorSimComponentDetailWindow::DrawParameterGraphs()
```

[Разбор связанной реализации](symbols-0595.md#sym-594593)

<a id="sym-594601"></a>

## FMotorSimComponentDetailWindow::EnableMotorSimComponentDetails

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Private/MotorSimComponentDetailWindow.h, строка 25 · prototype

```
void FMotorSimComponentDetailWindow::EnableMotorSimComponentDetails() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594594)

<a id="sym-594602"></a>

## FAudioMotorSimDebugModule::StartupModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Public/AudioMotorSimDebug.h, строка 12 · prototype

```
void FAudioMotorSimDebugModule::StartupModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594586)

<a id="sym-594603"></a>

## FAudioMotorSimDebugModule::ShutdownModule

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/Public/AudioMotorSimDebug.h, строка 13 · prototype

```
void FAudioMotorSimDebugModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594587)

<a id="sym-594604"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/AudioMotorSimStandardComponentsModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAudioMotorSimStandardComponentsModule,AudioMotorSimStandardComponents)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-594605"></a>

## UBoostMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/BoostMotorSimComponent.cpp, строка 9 · function

```
void UBoostMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 9–35

```
11 Если (bModifyPitch)
13   Объявляет — const float PitchTarget = BoostToPitchCurve.GetRichCurveConst()->Eval(Input.Boost);
14   Записывает в RuntimeInfo.Pitch значение FMath::FInterpTo(RuntimeInfo.Pitch, PitchTarget, Input.DeltaTime, PitchModifierInterpSpeed)
17 Если (Input.Boost <= 0.f)
19   Записывает в ActiveTime значение 0.0f
20   Вызывает Super::Update(Input, RuntimeInfo)
21   Завершает вызов без значения
24 Обновляет ActiveTime операцией += с Input.DeltaTime
26 Объявляет — float InterpScale = ThrottleScale;
27 Если (ScaleThrottleWithBoostStrength)
29   Обновляет InterpScale операцией *= с Input.Boost
32 Записывает в Input.Throttle значение UKismetMathLibrary::Ease(InterpScale, 1.0, FMath::Min(ActiveTime / InterpTime, 1.0f), EEasingFunc::EaseIn, InterpExp)
34 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594606"></a>

## UBoostMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/BoostMotorSimComponent.cpp, строка 36 · function

```
void UBoostMotorSimComponent::Reset()
```

AST · строки 36–40

```
38 Вызывает Super::Reset()
39 Записывает в ActiveTime значение 0.f
```

<a id="sym-594607"></a>

## UMotorPhysicsSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 10 · function

```
void UMotorPhysicsSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST с фрагментами · строки 10–102

```
12 Если (ensure(Weight > 0.f && EngineGearRatio > 0.f) == false)
14   Завершает вызов без значения
17 Объявляет — const int32 MaxGear = GearRatios.Num() - 1;
18 Объявляет — const float GearRatio = GetGearRatio(RuntimeInfo.Gear, Input.bClutchEngaged);
19 Объявляет — const float Throttle = FMath::Abs(Input.Throttle);
21 Объявляет — int32& Gear = RuntimeInfo.Gear;
22 Объявляет — const int32 PrevGear = Gear;
24 Объявляет — const float ClutchModifier = Input.bClutchEngaged ? ClutchedForceModifier : 1.f;
25 Объявляет — const float ClutchDecelModifier = Input.bClutchEngaged ? FMath::Max(ClutchedDecelScale * (1.f - Throttle), 0.f) : 1.f;
28 Объявляет — const float CurrentEngineTorque = EngineTorque * Throttle * GearRatio * ClutchModifier;
30 Объявляет — const float BrakingForce = Input.Brake * BrakingHorsePower;
31 Объявляет — const float WindResistance = WindResistancePerVelocity * FMath::Square(RuntimeInfo.VirtualSpeedKmh);
32 Объявляет — const float GroundFrictionResistance = Weight * GroundFriction * Input.SurfaceFrictionModifier;
33 Объявляет — const float EngineResistance = EngineTorque * FMath::Max(Input.MotorFrictionModifier - Throttle, 0.0f) * EngineFriction * ClutchDecelModifier;
35 Объявляет — const float NetForce = CurrentEngineTorque - BrakingForce - WindResistance - GroundFrictionResistance - EngineResistance;
37 Вызывает UE_LOGF(LogAudioMotorSim, Verbose, "[UMotorPhysicsSimComponent] NetForce: %f (CurrentEngineTorque: %f - BrakingForce: %f - WindResistance %f - GroundFrictionResistance %f - EngineResistance %f", NetForce, CurrentEngineTorque, BrakingForce, WindResistance, GroundFrictionResistance, EngineResistance)
40 Объявляет — float VirtualSpeedKmh = CalcVelocity(GearRatio, RuntimeInfo.Rpm);
41 Обновляет VirtualSpeedKmh операцией += с ((NetForce / Weight) * Input.DeltaTime)
42 Записывает в VirtualSpeedKmh значение FMath::Max(VirtualSpeedKmh, 0.0f)
43 Записывает в RuntimeInfo.VirtualSpeedKmh значение VirtualSpeedKmh
46 Объявляет — float Rpm = CalcRpm(GearRatio, VirtualSpeedKmh);
48 Вызывает UE_LOGF(LogAudioMotorSim, Verbose, "[UMotorPhysicsSimComponent] Curr Gear %d - RPM: %f", Gear, Rpm)
49 Вызывает UE_LOGF(LogAudioMotorSim, Verbose, "[UMotorPhysicsSimComponent] Prev Gear %d - RPM: %f", (Gear >= 1 ? Gear - 1 : 0), CalcRpm(GetGearRatio((Gear >= 1 ? Gear - 1 : 0), Input.bClutchEngaged), VirtualSpeedKmh))
52 Если (Input.bCanShift && (Rpm > UpShiftMaxRpm))
54   Если (Gear < MaxGear || bUseInfiniteGears)
56     Операция — ++Gear
59   Записывает в Rpm значение CalcRpm(GetGearRatio(Gear, Input.bClutchEngaged), VirtualSpeedKmh)
62 Иначе
62   Если (Gear >= 1 && DownShiftStartRpm > CalcRpm(GetGearRatio(Gear - 1, Input.bClutchEngaged), VirtualSpeedKmh))
64     Записывает в Gear значение bAlwaysDownshiftToZerothGear ? 0 : Gear - 1
65     Записывает в Rpm значение DownShiftStartRpm
68 Если (Gear != PrevGear)
70   Вызывает OnGearChangedEvent.Broadcast(Gear)
73 Записывает в RuntimeInfo.Rpm значение FMath::FInterpTo(RuntimeInfo.Rpm, Rpm, Input.DeltaTime, RpmInterpSpeed)
75 Ветка препроцессора — #if !UE_BUILD_SHIPPING
76   Если (ShouldCollectDebugData())
78     Если (!CachedDebugData.IsValid())
80       Вызывает CachedDebugData.InitializeAs<FAudioMotorSimDebugDataBase>()
80       Операция — ;
83     Если (FAudioMotorSimDebugDataBase* DebugData = CachedDebugData.GetMutablePtr<FAudioMotorSimDebugDataBase>())
85       Вызывает DebugData->ParameterValues.Add("CurrentEngineTorque", CurrentEngineTorque)
86       Вызывает DebugData->ParameterValues.Add("BrakingForce", BrakingForce)
87       Вызывает DebugData->ParameterValues.Add("WindResistance", WindResistance)
88       Вызывает DebugData->ParameterValues.Add("GroundFrictionResistance", GroundFrictionResistance)
89       Вызывает DebugData->ParameterValues.Add("EngineResistance", EngineResistance)
90       Вызывает DebugData->ParameterValues.Add("NetForce", NetForce)
91       Вызывает DebugData->ParameterValues.Add("VirtualSpeedKmh", VirtualSpeedKmh)
92       Вызывает DebugData->ParameterValues.Add("ClutchDecelModifier", ClutchDecelModifier)
93       Вызывает DebugData->ParameterValues.Add("Gear", Gear)
94       Вызывает DebugData->ParameterValues.Add("GearRatio", GetGearRatio(Gear, Input.bClutchEngaged))
95       Вызывает DebugData->ParameterValues.Add("RPM", GetGearRatio(Gear, Input.bClutchEngaged))
101 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594608"></a>

## UMotorPhysicsSimComponent::ConfigMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 104 · function

```
void UMotorPhysicsSimComponent::ConfigMotorSim(const FInstancedStruct & InConfigData)
```

AST · строки 104–114

```
106 Вызывает Super::ConfigMotorSim(InConfigData)
108 Если (const FMotorPhysicsSimConfigData* MotorPhysicsSimConfigData = InConfigData.GetPtr<FMotorPhysicsSimConfigData>())
110   Записывает в Weight значение MotorPhysicsSimConfigData->Weight
111   Записывает в EngineTorque значение MotorPhysicsSimConfigData->EngineTorque
112   Записывает в BrakingHorsePower значение MotorPhysicsSimConfigData->BrakingHorsePower
```

<a id="sym-594609"></a>

## UMotorPhysicsSimComponent::CalcRpm

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 116 · function

```
float UMotorPhysicsSimComponent::CalcRpm(const float InGearRatio,const float InSpeed) const
```

AST · строки 116–119

```
118 Возвращает InSpeed * InGearRatio / EngineGearRatio
```

<a id="sym-594610"></a>

## UMotorPhysicsSimComponent::CalcVelocity

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 121 · function

```
float UMotorPhysicsSimComponent::CalcVelocity(const float InGearRatio,const float InRpm) const
```

AST · строки 121–125

```
123 Вызывает check(InGearRatio > 0.f)
124 Возвращает InRpm * EngineGearRatio / InGearRatio
```

<a id="sym-594611"></a>

## UMotorPhysicsSimComponent::GetGearRatio

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 127 · function

```
float UMotorPhysicsSimComponent::GetGearRatio(const int32 InGear,const bool bInClutched) const
```

AST · строки 127–141

```
129 Если (bInClutched)
131   Возвращает ClutchedGearRatio
134 Объявляет — int32 Gear = InGear;
135 Если (bUseInfiniteGears == false)
137   Записывает в Gear значение FMath::Clamp(Gear, 0, GearRatios.Num())
140 Возвращает InterpGearRatio(Gear)
```

<a id="sym-594612"></a>

## UMotorPhysicsSimComponent::InterpGearRatio

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/MotorPhysicsSimComponent.cpp, строка 143 · function

```
float UMotorPhysicsSimComponent::InterpGearRatio(const int32 InGear) const
```

AST · строки 143–152

```
145 Объявляет — const int32 MaxGear = GearRatios.Num() - 1;
146 Если (InGear <= MaxGear)
148   Возвращает GearRatios[InGear]
151 Возвращает GearRatios[MaxGear] * FMath::Pow(InfiniteGearRatio, InGear - MaxGear)
```

<a id="sym-594613"></a>

## UResistanceMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/ResistanceMotorSimComponent.cpp, строка 8 · function

```
void UResistanceMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 8–47

```
10 Если (Input.bClutchEngaged || !Input.bDriving || !Input.bGrounded)
12   Завершает вызов без значения
15 Если (Input.Speed > MinSpeed)
17   Вызывает check(MinSpeed != 0.f)
19   Объявляет — const float SideFriction = SideSpeedFrictionCurve.GetRichCurveConst()->Eval(Input.SideSpeed);
20   Объявляет — const float UpSpeedRatio = Input.UpSpeed / Input.Speed;
21   Объявляет — const float ZFriction = UpSpeedMaxFriction * UpSpeedRatio;
23   Обновляет Input.SurfaceFrictionModifier операцией += с ZFriction + SideFriction
25   Ветка препроцессора — #if !UE_BUILD_SHIPPING
26     Если (ShouldCollectDebugData())
28       Если (!CachedDebugData.IsValid())
30         Вызывает CachedDebugData.InitializeAs<FAudioMotorSimDebugDataBase>()
30         Операция — ;
33       Если (FAudioMotorSimDebugDataBase* DebugData = CachedDebugData.GetMutablePtr<FAudioMotorSimDebugDataBase>())
35         Вызывает DebugData->ParameterValues.Add("SideSpeed", Input.SideSpeed)
36         Вызывает DebugData->ParameterValues.Add("UpSpeed", Input.UpSpeed)
37         Вызывает DebugData->ParameterValues.Add("Speed", Input.Speed)
38         Вызывает DebugData->ParameterValues.Add("UpSpeed Ratio (UpSpeed / Speed)", UpSpeedRatio)
39         Вызывает DebugData->ParameterValues.Add("ZFriction", ZFriction)
40         Вызывает DebugData->ParameterValues.Add("SideFriction", SideFriction)
46 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594614"></a>

## URevLimiterMotorSimComponent::RevLimitToTarget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RevLimiterMotorSimComponent.cpp, строка 8 · function

```
void URevLimiterMotorSimComponent::RevLimitToTarget(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo,const float LimitRPM,const float TargetRPM)
```

AST · строки 8–26

```
10 Если (RuntimeInfo.Rpm >= LimitRPM && !bActive)
12   Записывает в bActive значение true
13   Записывает в TimeRemaining значение LimitTime
14   Вызывает OnRevLimiterHit.Broadcast()
15   Вызывает OnRevLimiterStateChanged.Broadcast(bActive)
18 Если (RuntimeInfo.Rpm <= TargetRPM && bActive)
20   Записывает в bActive значение false
21   Вызывает OnRevLimiterStateChanged.Broadcast(bActive)
25 Записывает в Input.Throttle значение bActive ? 0.0f : Input.Throttle
```

<a id="sym-594615"></a>

## URevLimiterMotorSimComponent::EngageClutchAndShiftBackToZero

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RevLimiterMotorSimComponent.cpp, строка 28 · function

```
void URevLimiterMotorSimComponent::EngageClutchAndShiftBackToZero(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo) const
```

AST · строки 28–35

```
30 Записывает в Input.bClutchEngaged значение true
31 Если (bShiftBackToZero)
33   Записывает в RuntimeInfo.Gear значение 0
```

<a id="sym-594616"></a>

## URevLimiterMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RevLimiterMotorSimComponent.cpp, строка 37 · function

```
void URevLimiterMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 37–155

```
39 Если (bRevLimitOnClutchEngaged && Input.bClutchEngaged)
41   Записывает в RuntimeInfo.Gear значение bShiftBackToZero ? 0 : RuntimeInfo.Gear
42   Вызывает RevLimitToTarget(Input, RuntimeInfo, LimiterMaxRpm, ClutchedRecoverRPM)
43   Вызывает Super::Update(Input, RuntimeInfo)
44   Завершает вызов без значения
47 Объявляет — const bool bIsGroundedDriving = Input.bDriving && Input.bGrounded;
49 Если (bRevLimitOnReverse && bIsGroundedDriving)
51   Объявляет — const bool bIsReversing = Input.ForwardSpeed < 0.f && Input.Throttle <= 0.f;
53   Если (bIsReversing)
55     Если (bHoldRPMInReverse)
58       Если (Input.Throttle < 0 && RuntimeInfo.Rpm > ReverseMaxRPM)
60         Записывает в RuntimeInfo.Rpm значение ReverseMaxRPM
63     Иначе
65       Вызывает RevLimitToTarget(Input, RuntimeInfo, ReverseMaxRPM, ReverseRecoverRPM)
68     Вызывает Super::Update(Input, RuntimeInfo)
69     Завершает вызов без значения
73 Если (bIsGroundedDriving && Input.SideSpeed < SideSpeedThreshold)
75   Записывает в TimeRemaining значение 0.f
76   Записывает в TimeInAir значение 0.0f
78   Если (bActive)
80     Записывает в bActive значение false
81     Вызывает OnRevLimiterStateChanged.Broadcast(bActive)
84   Вызывает Super::Update(Input, RuntimeInfo)
85   Завершает вызов без значения
88 Если (bActive == false)
90   Записывает в bActive значение true
91   Вызывает OnRevLimiterStateChanged.Broadcast(bActive)
94 Записывает в Input.bCanShift значение false
97 Если (RuntimeInfo.Rpm >= LimiterMaxRpm)
99   Записывает в TimeRemaining значение LimitTime
100   Записывает в RuntimeInfo.Rpm значение LimiterMaxRpm
101   Вызывает OnRevLimiterHit.Broadcast()
104 Если (TimeRemaining > 0.0f)
106   Записывает в Input.Throttle значение 0.0f
108   Обновляет TimeRemaining операцией -= с Input.DeltaTime
110   Вызывает EngageClutchAndShiftBackToZero(Input, RuntimeInfo)
112 Иначе
112   Если (Input.bDriving == false)
114     Записывает в Input.bClutchEngaged значение true
117 Если (Input.bGrounded)
119   Записывает в TimeInAir значение 0.0f
120   Вызывает Super::Update(Input, RuntimeInfo)
121   Завершает вызов без значения
124 Вызывает EngageClutchAndShiftBackToZero(Input, RuntimeInfo)
126 Если (TimeRemaining > 0.0f)
128   Обновляет TimeInAir операцией += с Input.DeltaTime
131 Если (TimeInAir >= AirMaxThrottleTime)
133   Записывает в Input.Throttle значение 0.0f
136 Ветка препроцессора — #if !UE_BUILD_SHIPPING
137   Если (ShouldCollectDebugData())
139     Если (!CachedDebugData.IsValid())
141       Вызывает CachedDebugData.InitializeAs<FAudioMotorSimDebugDataBase>()
141       Операция — ;
144     Если (FAudioMotorSimDebugDataBase* DebugData = CachedDebugData.GetMutablePtr<FAudioMotorSimDebugDataBase>())
146       Вызывает DebugData->ParameterValues.Add("TimeRemaining", TimeRemaining)
147       Вызывает DebugData->ParameterValues.Add("TimeInAir", TimeInAir)
148       Вызывает DebugData->ParameterValues.Add("bActive", bActive)
149       Вызывает DebugData->ParameterValues.Add("bRevLimitOnClutchEngaged", bRevLimitOnClutchEngaged)
154 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594617"></a>

## URevLimiterMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RevLimiterMotorSimComponent.cpp, строка 157 · function

```
void URevLimiterMotorSimComponent::Reset()
```

AST · строки 157–163

```
159 Вызывает Super::Reset()
161 Записывает в TimeRemaining значение 0.f
162 Записывает в TimeInAir значение 0.f
```

<a id="sym-594618"></a>

## UReverseMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/ReverseMotorSimComponent.cpp, строка 8 · function

```
void UReverseMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 8–19

```
10 Если (Input.ForwardSpeed >= 0.f)
12   Вызывает Super::Update(Input, RuntimeInfo)
13   Завершает вызов без значения
16 Обновляет Input.MotorFrictionModifier операцией *= с ReverseEngineResistanceModifier
18 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594619"></a>

## URpmCurveMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RpmCurveMotorSimComponent.cpp, строка 8 · function

```
void URpmCurveMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 8–59

```
10 Если (Gears.Num() == 0)
12   Вызывает Super::Update(Input, RuntimeInfo)
13   Завершает вызов без значения
16 Объявляет — const float SpeedKmh = Input.Speed;
18 Объявляет — int32 DesiredGear = 0;
20 Если (Input.bCanShift)
22   Записывает в DesiredGear значение GetDesiredGearForSpeed(SpeedKmh)
24 Иначе
26   Записывает в DesiredGear значение RuntimeInfo.Gear
29 Объявляет — const float SpeedCeil = Gears[DesiredGear].SpeedTopThreshold;
30 Объявляет — const float SpeedFloor = DesiredGear > 0 ? Gears[DesiredGear - 1].SpeedTopThreshold : 0.0f;
32 Если (DesiredGear != RuntimeInfo.Gear)
34   Если (DesiredGear > RuntimeInfo.Gear)
36     Вызывает OnUpShift.Broadcast(DesiredGear)
38   Иначе
40     Вызывает OnDownShift.Broadcast(DesiredGear)
43   Записывает в RuntimeInfo.Gear значение DesiredGear
46 Объявляет — const float SpeedRatio = FMath::Clamp(FMath::GetRangePct(SpeedFloor, SpeedCeil, SpeedKmh), 0.0f, 1.0f);
47 Объявляет — const float TargetRpm = Gears[RuntimeInfo.Gear].RpmCurve.GetRichCurveConst()->Eval(SpeedRatio);
49 Если (InterpSpeed > 0.f)
51   Записывает в RuntimeInfo.Rpm значение FMath::FInterpTo(RuntimeInfo.Rpm, TargetRpm, Input.DeltaTime, InterpSpeed)
53 Иначе
55   Записывает в RuntimeInfo.Rpm значение TargetRpm
58 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594620"></a>

## URpmCurveMotorSimComponent::GetDesiredGearForSpeed

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/RpmCurveMotorSimComponent.cpp, строка 61 · function

```
int32 URpmCurveMotorSimComponent::GetDesiredGearForSpeed(const float Speed) const
```

AST · строки 61–77

```
63 Если (Gears.IsEmpty())
65   Возвращает 0
68 Цикл — for (int32 Gear = 0; Gear < Gears.Num(); ++Gear)
70   Если (Speed < Gears[Gear].SpeedTopThreshold)
72     Возвращает Gear
76 Возвращает Gears.Num() - 1
```

<a id="sym-594621"></a>

## UThrottleStateMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/ThrottleStateMotorSimComponent.cpp, строка 8 · function

```
void UThrottleStateMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 8–43

```
10 Объявляет — const bool bCarIdling = Input.Throttle == 0.f;
11 Объявляет — const bool bCarReversing = Input.Throttle < 0.f;
12 Объявляет — const bool bFullThrottle = Input.Throttle >= 1.f;
13 Объявляет — const bool bCarAccelerating = !bCarIdling && !bCarReversing;
15 Если (bFullThrottle)
17   Обновляет FullThrottleTime операцией += с Input.DeltaTime
19 Иначе
19   Если (FullThrottleTime > 0.0f)
21     Если (Input.Throttle <= 0.0f && FullThrottleTime > BlowoffMinThrottleTime)
23       Вызывает OnEngineBlowoff.Broadcast(FullThrottleTime)
24       Записывает в FullThrottleTime значение 0.0f
27     Записывает в FullThrottleTime значение FMath::Max(FullThrottleTime - Input.DeltaTime, 0.0f)
30 Если (!bPrevCarAccelerating && bCarAccelerating)
32   Вызывает OnThrottleEngaged.Broadcast()
34 Иначе
34   Если (!bPrevCarIdling && bCarIdling)
36     Вызывает OnThrottleReleased.Broadcast()
39 Записывает в bPrevCarAccelerating значение bCarAccelerating
40 Записывает в bPrevCarIdling значение bCarIdling
42 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594622"></a>

## UThrottleStateMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/ThrottleStateMotorSimComponent.cpp, строка 45 · function

```
void UThrottleStateMotorSimComponent::Reset()
```

AST · строки 45–53

```
47 Вызывает Super::Reset()
49 Записывает в FullThrottleTime значение 0.f
51 Записывает в bPrevCarAccelerating значение false
52 Записывает в bPrevCarIdling значение true
```

<a id="sym-594623"></a>

## UVelocitySyncMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/VelocitySyncMotorSimComponent.cpp, строка 7 · function

```
void UVelocitySyncMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

AST · строки 7–39

```
9 Если (Input.bClutchEngaged || !Input.bDriving || !Input.bGrounded)
11   Вызывает Super::Update(Input, RuntimeInfo)
12   Завершает вызов без значения
15 Если (FMath::IsNearlyZero(Input.Throttle) || (RuntimeInfo.Gear == 0 && FMath::Abs(Input.Throttle) < FirstGearThrottleThreshold))
18   Обновляет NoThrottleTimeElapsed операцией += с Input.DeltaTime
20 Иначе
22   Записывает в NoThrottleTimeElapsed значение 0.0f
25 Если (NoThrottleTimeElapsed > NoThrottleTime)
27   Записывает в InterpTimeLeft значение InterpTime
30 Если (Input.Speed < SpeedThreshold || InterpTimeLeft > 0.f)
32   Объявляет — const float TargetRpm = SpeedToRpmCurve.GetRichCurveConst()->Eval(Input.Speed);
33   Записывает в RuntimeInfo.Rpm значение FMath::FInterpTo(RuntimeInfo.Rpm, TargetRpm, Input.DeltaTime, InterpSpeed)
35   Обновляет InterpTimeLeft операцией -= с Input.DeltaTime
38 Вызывает Super::Update(Input, RuntimeInfo)
```

<a id="sym-594624"></a>

## UVelocitySyncMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Private/VelocitySyncMotorSimComponent.cpp, строка 40 · function

```
void UVelocitySyncMotorSimComponent::Reset()
```

AST · строки 40–46

```
42 Вызывает Super::Reset()
44 Записывает в NoThrottleTimeElapsed значение 0.f
45 Записывает в InterpTimeLeft значение 0.f
```

<a id="sym-594625"></a>

## UBoostMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/BoostMotorSimComponent.h, строка 43 · prototype

```
void UBoostMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594605)

<a id="sym-594626"></a>

## UBoostMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/BoostMotorSimComponent.h, строка 44 · prototype

```
void UBoostMotorSimComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594606)

<a id="sym-594627"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 8 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnGearChanged,int32,NewGear)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGearChanged,int32,NewGear). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594628"></a>

## UMotorPhysicsSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 93 · prototype

```
void UMotorPhysicsSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594607)

<a id="sym-594629"></a>

## UMotorPhysicsSimComponent::ConfigMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 95 · prototype

```
void UMotorPhysicsSimComponent::ConfigMotorSim(const FInstancedStruct & InConfigData)
```

[Разбор связанной реализации](symbols-0595.md#sym-594608)

<a id="sym-594630"></a>

## UMotorPhysicsSimComponent::CalcRpm

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 98 · prototype

```
float UMotorPhysicsSimComponent::CalcRpm(const float InGearRatio,const float InSpeed) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594609)

<a id="sym-594631"></a>

## UMotorPhysicsSimComponent::CalcVelocity

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 100 · prototype

```
float UMotorPhysicsSimComponent::CalcVelocity(const float InGearRatio,const float InRpm) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594610)

<a id="sym-594632"></a>

## UMotorPhysicsSimComponent::GetGearRatio

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 102 · prototype

```
float UMotorPhysicsSimComponent::GetGearRatio(const int32 InGear,const bool bInClutched) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594611)

<a id="sym-594633"></a>

## UMotorPhysicsSimComponent::InterpGearRatio

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/MotorPhysicsSimComponent.h, строка 104 · prototype

```
float UMotorPhysicsSimComponent::InterpGearRatio(const int32 InGear) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594612)

<a id="sym-594634"></a>

## UResistanceMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ResistanceMotorSimComponent.h, строка 27 · prototype

```
void UResistanceMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594613)

<a id="sym-594635"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 8 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnRevLimiterHit)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRevLimiterHit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-594636"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnRevLimiterStateChanged,bool,bNewState)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRevLimiterStateChanged,bool,bNewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594637"></a>

## URevLimiterMotorSimComponent::RevLimitToTarget

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 72 · prototype

```
void URevLimiterMotorSimComponent::RevLimitToTarget(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo,const float LimitRPM,const float TargetRPM)
```

[Разбор связанной реализации](symbols-0595.md#sym-594614)

<a id="sym-594638"></a>

## URevLimiterMotorSimComponent::EngageClutchAndShiftBackToZero

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 73 · prototype

```
void URevLimiterMotorSimComponent::EngageClutchAndShiftBackToZero(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594615)

<a id="sym-594639"></a>

## URevLimiterMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 82 · prototype

```
void URevLimiterMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594616)

<a id="sym-594640"></a>

## URevLimiterMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RevLimiterMotorSimComponent.h, строка 83 · prototype

```
void URevLimiterMotorSimComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594617)

<a id="sym-594641"></a>

## UReverseMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ReverseMotorSimComponent.h, строка 18 · prototype

```
void UReverseMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594618)

<a id="sym-594642"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RpmCurveMotorSimComponent.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnGearChangedEvent,int32,NewGear)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGearChangedEvent,int32,NewGear). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594643"></a>

## URpmCurveMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RpmCurveMotorSimComponent.h, строка 31 · prototype

```
void URpmCurveMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594619)

<a id="sym-594644"></a>

## URpmCurveMotorSimComponent::GetDesiredGearForSpeed

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/RpmCurveMotorSimComponent.h, строка 46 · prototype

```
int32 URpmCurveMotorSimComponent::GetDesiredGearForSpeed(const float Speed) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594620)

<a id="sym-594645"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ThrottleStateMotorSimComponent.h, строка 7 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnEngineBlowoff,float,BlowoffStrength)
```

Явное объявление · строки 7–7

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEngineBlowoff,float,BlowoffStrength). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594646"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ThrottleStateMotorSimComponent.h, строка 8 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnThrottleChanged)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnThrottleChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-594647"></a>

## UThrottleStateMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ThrottleStateMotorSimComponent.h, строка 30 · prototype

```
void UThrottleStateMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594621)

<a id="sym-594648"></a>

## UThrottleStateMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/ThrottleStateMotorSimComponent.h, строка 31 · prototype

```
void UThrottleStateMotorSimComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594622)

<a id="sym-594649"></a>

## UVelocitySyncMotorSimComponent::Update

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/VelocitySyncMotorSimComponent.h, строка 34 · prototype

```
void UVelocitySyncMotorSimComponent::Update(FAudioMotorSimInputContext & Input,FAudioMotorSimRuntimeContext & RuntimeInfo)
```

[Разбор связанной реализации](symbols-0595.md#sym-594623)

<a id="sym-594650"></a>

## UVelocitySyncMotorSimComponent::Reset

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/Public/VelocitySyncMotorSimComponent.h, строка 35 · prototype

```
void UVelocitySyncMotorSimComponent::Reset()
```

[Разбор связанной реализации](symbols-0595.md#sym-594624)

<a id="sym-594651"></a>

## UAudioSynesthesiaSettings::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesia.h, строка 19 · prototype

```
const TArray<FText> & UAudioSynesthesiaSettings::GetAssetActionSubmenus() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594791)

<a id="sym-594652"></a>

## UAudioSynesthesiaSettings::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesia.h, строка 20 · prototype

```
FColor UAudioSynesthesiaSettings::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594792)

<a id="sym-594653"></a>

## UAudioSynesthesiaNRTSettings::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesiaNRT.h, строка 18 · prototype

```
const TArray<FText> & UAudioSynesthesiaNRTSettings::GetAssetActionSubmenus() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594797)

<a id="sym-594654"></a>

## UAudioSynesthesiaNRTSettings::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesiaNRT.h, строка 21 · prototype

```
FColor UAudioSynesthesiaNRTSettings::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594798)

<a id="sym-594655"></a>

## UAudioSynesthesiaNRT::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesiaNRT.h, строка 36 · prototype

```
const TArray<FText> & UAudioSynesthesiaNRT::GetAssetActionSubmenus() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594799)

<a id="sym-594656"></a>

## UAudioSynesthesiaNRT::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/AudioSynesthesiaNRT.h, строка 39 · prototype

```
FColor UAudioSynesthesiaNRT::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594800)

<a id="sym-594657"></a>

## UConstantQSettings::UConstantQSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 22 · function

```
UConstantQSettings::UConstantQSettings()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-594658"></a>

## UConstantQSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 69 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> UConstantQSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594806)

Комментарий исходника

```
Convert UConstantQSettings to FConstantQSettings
```

<a id="sym-594659"></a>

## UConstantQSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 72 · prototype

```
UE_API FText UConstantQSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594807)

<a id="sym-594660"></a>

## UConstantQSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 74 · prototype

```
UE_API UClass * UConstantQSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594808)

<a id="sym-594661"></a>

## FConstantQResults::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 82 · prototype

```
FConstantQResults::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594662"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 94 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnConstantQResults,int32,ChannelIndex,const TArray<FConstantQResults> &,ConstantQResults)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstantQResults,int32,ChannelIndex,const TArray<FConstantQResults> &,ConstantQResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594663"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 97 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConstantQResultsNative,UConstantQAnalyzer *,int32,const TArray<FConstantQResults> &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstantQResultsNative,UConstantQAnalyzer *,int32,const TArray<FConstantQResults> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594664"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 100 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnLatestConstantQResults,int32,ChannelIndex,const FConstantQResults &,LatestConstantQResults)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestConstantQResults,int32,ChannelIndex,const FConstantQResults &,LatestConstantQResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594665"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 103 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLatestConstantQResultsNative,UConstantQAnalyzer *,int32,const FConstantQResults &)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestConstantQResultsNative,UConstantQAnalyzer *,int32,const FConstantQResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594666"></a>

## UConstantQAnalyzer::UConstantQAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 115 · prototype

```
UE_API UConstantQAnalyzer::UConstantQAnalyzer()
```

[Разбор связанной реализации](symbols-0595.md#sym-594809)

<a id="sym-594667"></a>

## UConstantQAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 134 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> UConstantQAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594810)

Комментарий исходника

```
Convert UConstantQSettings to FConstantQSettings
```

<a id="sym-594668"></a>

## UConstantQAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 137 · prototype

```
UE_API void UConstantQAnalyzer::BroadcastResults()
```

[Разбор связанной реализации](symbols-0595.md#sym-594813)

Комментарий исходника

```
Broadcasts results to any delegates if hooked up.
```

<a id="sym-594669"></a>

## UConstantQAnalyzer::GetCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 140 · prototype

```
UE_API void UConstantQAnalyzer::GetCenterFrequencies(TArray<float> & OutCenterFrequencies)
```

[Разбор связанной реализации](symbols-0595.md#sym-594814)

<a id="sym-594670"></a>

## UConstantQAnalyzer::GetNumCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 143 · prototype

```
UE_API const int32 UConstantQAnalyzer::GetNumCenterFrequencies() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594815)

<a id="sym-594671"></a>

## UConstantQAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQ.h, строка 148 · prototype

```
UE_API FName UConstantQAnalyzer::GetAnalyzerFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594816)

Комментарий исходника

```
Return the name of the IAudioAnalyzerFactory associated with this UAudioAnalyzer
```

<a id="sym-594672"></a>

## UConstantQNRTSettings::UConstantQNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 75 · prototype

```
UE_API UConstantQNRTSettings::UConstantQNRTSettings()
```

[Разбор связанной реализации](symbols-0595.md#sym-594823)

<a id="sym-594673"></a>

## UConstantQNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 121 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> UConstantQNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594824)

Комментарий исходника

```
Convert UConstantQNRTSettings to FConstantQNRTSettings
```

<a id="sym-594674"></a>

## UConstantQNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 124 · prototype

```
UE_API FText UConstantQNRTSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594825)

<a id="sym-594675"></a>

## UConstantQNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 126 · prototype

```
UE_API UClass * UConstantQNRTSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594826)

<a id="sym-594676"></a>

## UConstantQNRT::UConstantQNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 143 · prototype

```
UE_API UConstantQNRT::UConstantQNRT()
```

[Разбор связанной реализации](symbols-0595.md#sym-594827)

<a id="sym-594677"></a>

## UConstantQNRT::GetChannelConstantQAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 151 · prototype

```
UE_API void UConstantQNRT::GetChannelConstantQAtTime(const float InSeconds,const int32 InChannel,TArray<float> & OutConstantQ) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594828)

Комментарий исходника

```
Get a specific channel cqt of the analyzed sound at a given time.
```

<a id="sym-594678"></a>

## UConstantQNRT::GetNormalizedChannelConstantQAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 155 · prototype

```
UE_API void UConstantQNRT::GetNormalizedChannelConstantQAtTime(const float InSeconds,const int32 InChannel,TArray<float> & OutConstantQ) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594829)

Комментарий исходника

```
Get a specific channel cqt of the analyzed sound at a given time.
```

<a id="sym-594679"></a>

## UConstantQNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 158 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> UConstantQNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594830)

Комментарий исходника

```
Convert ULoudnessNRTSettings to FLoudnessNRTSettings
```

<a id="sym-594680"></a>

## UConstantQNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 161 · prototype

```
UE_API FText UConstantQNRT::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594831)

<a id="sym-594681"></a>

## UConstantQNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 163 · prototype

```
UE_API UClass * UConstantQNRT::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594832)

<a id="sym-594682"></a>

## UConstantQNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 165 · prototype

```
UE_API bool UConstantQNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594833)

<a id="sym-594683"></a>

## UConstantQNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/ConstantQNRT.h, строка 171 · prototype

```
UE_API FName UConstantQNRT::GetAnalyzerNRTFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594834)

Комментарий исходника

```
Return the name of the IAudioAnalyzerNRTFactory associated with this UAudioAnalyzerNRT
```

<a id="sym-594684"></a>

## ULKFSSettings::ULKFSSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 22 · function

```
ULKFSSettings::ULKFSSettings()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-594685"></a>

## ULKFSSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 55 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> ULKFSSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594835)

Комментарий исходника

```
Convert ULKFSSettings to IAnalyzerSettings
```

<a id="sym-594686"></a>

## ULKFSSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 58 · prototype

```
UE_API FText ULKFSSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594836)

<a id="sym-594687"></a>

## ULKFSSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 60 · prototype

```
UE_API UClass * ULKFSSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594837)

<a id="sym-594688"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 65 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOverallLKFSResults,const TArray<FLKFSResults> &,LKFSResults)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverallLKFSResults,const TArray<FLKFSResults> &,LKFSResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594689"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 68 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOverallLKFSResultsNative,ULKFSAnalyzer *,TArrayView<const FLKFSResults>)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverallLKFSResultsNative,ULKFSAnalyzer *,TArrayView<const FLKFSResults>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-594690"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 71 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLatestOverallLKFSResults,const FLKFSResults &,LatestOverallLKFSResults)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestOverallLKFSResults,const FLKFSResults &,LatestOverallLKFSResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594691"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLatestOverallLKFSResultsNative,ULKFSAnalyzer *,const FLKFSResults &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestOverallLKFSResultsNative,ULKFSAnalyzer *,const FLKFSResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-594692"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 77 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPerChannelLKFSResults,int32,ChannelIndex,const TArray<FLKFSResults> &,LKFSResults)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerChannelLKFSResults,int32,ChannelIndex,const TArray<FLKFSResults> &,LKFSResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594693"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 80 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPerChannelLKFSResultsNative,ULKFSAnalyzer *,int32,TArrayView<const FLKFSResults>)
```

Явное объявление · строки 80–80

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerChannelLKFSResultsNative,ULKFSAnalyzer *,int32,TArrayView<const FLKFSResults>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594694"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 83 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnLatestPerChannelLKFSResults,int32,ChannelIndex,const FLKFSResults &,LatestLKFSResults)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestPerChannelLKFSResults,int32,ChannelIndex,const FLKFSResults &,LatestLKFSResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594695"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 86 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLatestPerChannelLKFSResultsNative,ULKFSAnalyzer *,int32,const FLKFSResults &)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestPerChannelLKFSResultsNative,ULKFSAnalyzer *,int32,const FLKFSResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594696"></a>

## ULKFSAnalyzer::ULKFSAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 100 · prototype

```
UE_API ULKFSAnalyzer::ULKFSAnalyzer()
```

[Разбор связанной реализации](symbols-0595.md#sym-594838)

<a id="sym-594697"></a>

## ULKFSAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 131 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> ULKFSAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594839)

Комментарий исходника

```
Convert ULKFSSettings to IAnalyzerSettings
```

<a id="sym-594698"></a>

## ULKFSAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 134 · prototype

```
UE_API void ULKFSAnalyzer::BroadcastResults()
```

[Разбор связанной реализации](symbols-0595.md#sym-594840)

Комментарий исходника

```
Broadcasts results to any delegates if hooked up.
```

<a id="sym-594699"></a>

## ULKFSAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFS.h, строка 139 · prototype

```
UE_API FName ULKFSAnalyzer::GetAnalyzerFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594841)

Комментарий исходника

```
Return the name of the IAudioAnalyzerFactory associated with this UAudioAnalyzer
```

<a id="sym-594700"></a>

## ULKFSNRTSettings::ULKFSNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 22 · prototype

```
UE_API ULKFSNRTSettings::ULKFSNRTSettings()
```

[Разбор связанной реализации](symbols-0595.md#sym-594843)

<a id="sym-594701"></a>

## ULKFSNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 37 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> ULKFSNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594844)

Комментарий исходника

```
Convert ULKFSNRTSettings to FLKFSNRTSettings
```

<a id="sym-594702"></a>

## ULKFSNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 40 · prototype

```
UE_API FText ULKFSNRTSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594845)

<a id="sym-594703"></a>

## ULKFSNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 42 · prototype

```
UE_API UClass * ULKFSNRTSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594846)

<a id="sym-594704"></a>

## ULKFSNRT::ULKFSNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 60 · prototype

```
UE_API ULKFSNRT::ULKFSNRT()
```

[Разбор связанной реализации](symbols-0595.md#sym-594847)

<a id="sym-594705"></a>

## ULKFSNRT::GetLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 68 · prototype

```
UE_API void ULKFSNRT::GetLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594848)

Комментарий исходника

```
Get the overall loudness of the analyzed sound at a given time.
```

<a id="sym-594706"></a>

## ULKFSNRT::GetChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 72 · prototype

```
UE_API void ULKFSNRT::GetChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594849)

Комментарий исходника

```
Get a specific channel loudness of the analyzed sound at a given time.
```

<a id="sym-594707"></a>

## ULKFSNRT::GetLoudnessDataForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 76 · prototype

```
UE_API TArray<FLKFSNRTResults> ULKFSNRT::GetLoudnessDataForChannel(int32 InChannel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594850)

Комментарий исходника

```
Return the entire array of loudness data for a specific audio channel.
```

<a id="sym-594708"></a>

## ULKFSNRT::GetLoudnessData

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 80 · prototype

```
UE_API TArray<FLKFSNRTResults> ULKFSNRT::GetLoudnessData() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594851)

Комментарий исходника

```
Return the entire array of loudness data for the combination of all audio channels.
```

<a id="sym-594709"></a>

## ULKFSNRT::GetLoudnessDataForChannelAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 84 · prototype

```
UE_API FLKFSNRTResults ULKFSNRT::GetLoudnessDataForChannelAtTime(const float InSeconds,int32 InChannel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594852)

Комментарий исходника

```
Return the instantaneous loudness data for a specific time and audio channel.
```

<a id="sym-594710"></a>

## ULKFSNRT::GetLoudnessDataAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 88 · prototype

```
UE_API FLKFSNRTResults ULKFSNRT::GetLoudnessDataAtTime(const float InSeconds) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594853)

Комментарий исходника

```
Return the instantaneous loudness data for the combination of all audio channels at a specific time.
```

<a id="sym-594711"></a>

## ULKFSNRT::GetIntegratedLoudnessForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 92 · prototype

```
UE_API float ULKFSNRT::GetIntegratedLoudnessForChannel(int32 InChannel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594854)

Комментарий исходника

```
Return the integrated (average) loudness for a specific audio channel.
```

<a id="sym-594712"></a>

## ULKFSNRT::GetIntegratedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 96 · prototype

```
UE_API float ULKFSNRT::GetIntegratedLoudness() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594855)

Комментарий исходника

```
Return the integrated (average) loudness for the combination of all audio channels.
```

<a id="sym-594713"></a>

## ULKFSNRT::GetGatedLoudnessForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 100 · prototype

```
UE_API float ULKFSNRT::GetGatedLoudnessForChannel(int32 InChannel) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594856)

Комментарий исходника

```
Return the gated loudness for a specific audio channel.
```

<a id="sym-594714"></a>

## ULKFSNRT::GetGatedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 104 · prototype

```
UE_API float ULKFSNRT::GetGatedLoudness() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594857)

Комментарий исходника

```
Return the gated loudness for the combination of all audio channels.
```

<a id="sym-594715"></a>

## ULKFSNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 107 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> ULKFSNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594858)

Комментарий исходника

```
Convert ULKFSNRTSettings to FLKFSNRTSettings
```

<a id="sym-594716"></a>

## ULKFSNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 110 · prototype

```
UE_API FText ULKFSNRT::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594859)

<a id="sym-594717"></a>

## ULKFSNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 112 · prototype

```
UE_API UClass * ULKFSNRT::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594860)

<a id="sym-594718"></a>

## ULKFSNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 114 · prototype

```
UE_API bool ULKFSNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594861)

<a id="sym-594719"></a>

## ULKFSNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LKFSNRT.h, строка 120 · prototype

```
UE_API FName ULKFSNRT::GetAnalyzerNRTFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594862)

Комментарий исходника

```
Return the name of the IAudioAnalyzerNRTFactory associated with this UAudioAnalyzerNRT
```

<a id="sym-594720"></a>

## ULoudnessSettings::ULoudnessSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 42 · function

```
ULoudnessSettings::ULoudnessSettings()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-594721"></a>

## ULoudnessSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 69 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> ULoudnessSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594863)

Комментарий исходника

```
Convert ULoudnessSettings to FLoudnessSettings
```

<a id="sym-594722"></a>

## ULoudnessSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 72 · prototype

```
UE_API FText ULoudnessSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594864)

<a id="sym-594723"></a>

## ULoudnessSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 74 · prototype

```
UE_API UClass * ULoudnessSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594865)

<a id="sym-594724"></a>

## FLoudnessResults::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 82 · prototype

```
FLoudnessResults::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594725"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 102 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOverallLoudnessResults,const TArray<FLoudnessResults> &,OverallLoudnessResults)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverallLoudnessResults,const TArray<FLoudnessResults> &,OverallLoudnessResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594726"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 105 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLatestOverallLoudnessResults,const FLoudnessResults &,LatestOverallLoudnessResults)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestOverallLoudnessResults,const FLoudnessResults &,LatestOverallLoudnessResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594727"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 108 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPerChannelLoudnessResults,int32,ChannelIndex,const TArray<FLoudnessResults> &,LoudnessResults)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerChannelLoudnessResults,int32,ChannelIndex,const TArray<FLoudnessResults> &,LoudnessResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594728"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 111 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnLatestPerChannelLoudnessResults,int32,ChannelIndex,const FLoudnessResults &,LatestLoudnessResults)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestPerChannelLoudnessResults,int32,ChannelIndex,const FLoudnessResults &,LatestLoudnessResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594729"></a>

## ULoudnessAnalyzer::ULoudnessAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 127 · prototype

```
UE_API ULoudnessAnalyzer::ULoudnessAnalyzer()
```

[Разбор связанной реализации](symbols-0595.md#sym-594866)

<a id="sym-594730"></a>

## ULoudnessAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 150 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> ULoudnessAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594867)

Комментарий исходника

```
Convert ULoudnessSettings to FLoudnessSettings
```

<a id="sym-594731"></a>

## ULoudnessAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 153 · prototype

```
UE_API void ULoudnessAnalyzer::BroadcastResults()
```

[Разбор связанной реализации](symbols-0595.md#sym-594870)

Комментарий исходника

```
Broadcasts results to any delegates if hooked up.
```

<a id="sym-594732"></a>

## ULoudnessAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Loudness.h, строка 158 · prototype

```
UE_API FName ULoudnessAnalyzer::GetAnalyzerFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594871)

Комментарий исходника

```
Return the name of the IAudioAnalyzerFactory associated with this UAudioAnalyzer
```

<a id="sym-594733"></a>

## ULoudnessNRTSettings::ULoudnessNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 41 · prototype

```
UE_API ULoudnessNRTSettings::ULoudnessNRTSettings()
```

[Разбор связанной реализации](symbols-0595.md#sym-594873)

<a id="sym-594734"></a>

## ULoudnessNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 64 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> ULoudnessNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594874)

Комментарий исходника

```
Convert ULoudnessNRTSettings to FLoudnessNRTSettings
```

<a id="sym-594735"></a>

## ULoudnessNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 67 · prototype

```
UE_API FText ULoudnessNRTSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594875)

<a id="sym-594736"></a>

## ULoudnessNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 69 · prototype

```
UE_API UClass * ULoudnessNRTSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594876)

<a id="sym-594737"></a>

## ULoudnessNRT::ULoudnessNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 88 · prototype

```
UE_API ULoudnessNRT::ULoudnessNRT()
```

[Разбор связанной реализации](symbols-0595.md#sym-594877)

<a id="sym-594738"></a>

## ULoudnessNRT::GetLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 96 · prototype

```
UE_API void ULoudnessNRT::GetLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594878)

Комментарий исходника

```
Get the overall loudness of the analyzed sound at a given time.
```

<a id="sym-594739"></a>

## ULoudnessNRT::GetChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 100 · prototype

```
UE_API void ULoudnessNRT::GetChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594879)

Комментарий исходника

```
Get a specific channel loudness of the analyzed sound at a given time.
```

<a id="sym-594740"></a>

## ULoudnessNRT::GetNormalizedLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 108 · prototype

```
UE_API void ULoudnessNRT::GetNormalizedLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594880)

Комментарий исходника

```
Get the normalized overall loudness of the analyzed sound at a given time. Normalized loudness
is always between 0.0 to 1.0. 0.0 refers to the noise floor while 1.0 refers to the maximum 
loudness in the sound.
```

<a id="sym-594741"></a>

## ULoudnessNRT::GetNormalizedChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 116 · prototype

```
UE_API void ULoudnessNRT::GetNormalizedChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594881)

Комментарий исходника

```
Get a specific channel normalized loudness of the analyzed sound at a given time. Normalized 
loudness is always between 0.0 to 1.0. 0.0 refers to the noise floor while 1.0 refers to the 
maximum loudness in the sound.
```

<a id="sym-594742"></a>

## ULoudnessNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 119 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> ULoudnessNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594882)

Комментарий исходника

```
Convert ULoudnessNRTSettings to FLoudnessNRTSettings
```

<a id="sym-594743"></a>

## ULoudnessNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 122 · prototype

```
UE_API FText ULoudnessNRT::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594883)

<a id="sym-594744"></a>

## ULoudnessNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 124 · prototype

```
UE_API UClass * ULoudnessNRT::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594884)

<a id="sym-594745"></a>

## ULoudnessNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 126 · prototype

```
UE_API bool ULoudnessNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594885)

<a id="sym-594746"></a>

## ULoudnessNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/LoudnessNRT.h, строка 132 · prototype

```
UE_API FName ULoudnessNRT::GetAnalyzerNRTFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594886)

Комментарий исходника

```
Return the name of the IAudioAnalyzerNRTFactory associated with this UAudioAnalyzerNRT
```

<a id="sym-594747"></a>

## UMeterSettings::UMeterSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 32 · function

```
UMeterSettings::UMeterSettings()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-594748"></a>

## UMeterSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 63 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> UMeterSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594887)

Комментарий исходника

```
Convert UMeterSettings to IAnalyzerSettings
```

<a id="sym-594749"></a>

## UMeterSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 66 · prototype

```
UE_API FText UMeterSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594888)

<a id="sym-594750"></a>

## UMeterSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 68 · prototype

```
UE_API UClass * UMeterSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594889)

<a id="sym-594751"></a>

## FMeterResults::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 76 · prototype

```
FMeterResults::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594752"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 100 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOverallMeterResults,const TArray<FMeterResults> &,MeterResults)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverallMeterResults,const TArray<FMeterResults> &,MeterResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594753"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 103 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOverallMeterResultsNative,UMeterAnalyzer *,const TArray<FMeterResults> &)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverallMeterResultsNative,UMeterAnalyzer *,const TArray<FMeterResults> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-594754"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 106 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLatestOverallMeterResults,const FMeterResults &,LatestOverallMeterResults)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestOverallMeterResults,const FMeterResults &,LatestOverallMeterResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-594755"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLatestOverallMeterResultsNative,UMeterAnalyzer *,const FMeterResults &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestOverallMeterResultsNative,UMeterAnalyzer *,const FMeterResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-594756"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 112 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPerChannelMeterResults,int32,ChannelIndex,const TArray<FMeterResults> &,MeterResults)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerChannelMeterResults,int32,ChannelIndex,const TArray<FMeterResults> &,MeterResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594757"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 115 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPerChannelMeterResultsNative,UMeterAnalyzer *,int32,const TArray<FMeterResults> &)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerChannelMeterResultsNative,UMeterAnalyzer *,int32,const TArray<FMeterResults> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594758"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 118 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnLatestPerChannelMeterResults,int32,ChannelIndex,const FMeterResults &,LatestMeterResults)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestPerChannelMeterResults,int32,ChannelIndex,const FMeterResults &,LatestMeterResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594759"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 121 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLatestPerChannelMeterResultsNative,UMeterAnalyzer *,int32,const FMeterResults &)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestPerChannelMeterResultsNative,UMeterAnalyzer *,int32,const FMeterResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594760"></a>

## UMeterAnalyzer::UMeterAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 135 · prototype

```
UE_API UMeterAnalyzer::UMeterAnalyzer()
```

[Разбор связанной реализации](symbols-0595.md#sym-594890)

<a id="sym-594761"></a>

## UMeterAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 166 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> UMeterAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594891)

Комментарий исходника

```
Convert UMeterSettings to IAnalyzerSettings
```

<a id="sym-594762"></a>

## UMeterAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 169 · prototype

```
UE_API void UMeterAnalyzer::BroadcastResults()
```

[Разбор связанной реализации](symbols-0595.md#sym-594894)

Комментарий исходника

```
Broadcasts results to any delegates if hooked up.
```

<a id="sym-594763"></a>

## UMeterAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/Meter.h, строка 174 · prototype

```
UE_API FName UMeterAnalyzer::GetAnalyzerFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594895)

Комментарий исходника

```
Return the name of the IAudioAnalyzerFactory associated with this UAudioAnalyzer
```

<a id="sym-594764"></a>

## UOnsetNRTSettings::UOnsetNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 20 · prototype

```
UE_API UOnsetNRTSettings::UOnsetNRTSettings()
```

[Разбор связанной реализации](symbols-0595.md#sym-594899)

<a id="sym-594765"></a>

## UOnsetNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 43 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> UOnsetNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594900)

Комментарий исходника

```
Convert UOnsetNRTSettings to FOnsetNRTSettings
```

<a id="sym-594766"></a>

## UOnsetNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 46 · prototype

```
UE_API FText UOnsetNRTSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594902)

<a id="sym-594767"></a>

## UOnsetNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 48 · prototype

```
UE_API UClass * UOnsetNRTSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594903)

<a id="sym-594768"></a>

## UOnsetNRT::UOnsetNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 65 · prototype

```
UE_API UOnsetNRT::UOnsetNRT()
```

[Разбор связанной реализации](symbols-0595.md#sym-594904)

<a id="sym-594769"></a>

## UOnsetNRT::GetChannelOnsetsBetweenTimes

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 73 · prototype

```
UE_API void UOnsetNRT::GetChannelOnsetsBetweenTimes(const float InStartSeconds,const float InEndSeconds,const int32 InChannel,TArray<float> & OutOnsetTimestamps,TArray<float> & OutOnsetStrengths) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594905)

Комментарий исходника

```
Returns onsets which occured between start and end timestamps.
```

<a id="sym-594770"></a>

## UOnsetNRT::GetNormalizedChannelOnsetsBetweenTimes

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 77 · prototype

```
UE_API void UOnsetNRT::GetNormalizedChannelOnsetsBetweenTimes(const float InStartSeconds,const float InEndSeconds,const int32 InChannel,TArray<float> & OutOnsetTimestamps,TArray<float> & OutOnsetStrengths) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594906)

Комментарий исходника

```
Get a specific channel cqt of the analyzed sound at a given time.
```

<a id="sym-594771"></a>

## UOnsetNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 80 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerNRTSettings> UOnsetNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594907)

Комментарий исходника

```
Convert ULoudnessNRTSettings to FLoudnessNRTSettings
```

<a id="sym-594772"></a>

## UOnsetNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 83 · prototype

```
UE_API FText UOnsetNRT::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594908)

<a id="sym-594773"></a>

## UOnsetNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 85 · prototype

```
UE_API UClass * UOnsetNRT::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594909)

<a id="sym-594774"></a>

## UOnsetNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 87 · prototype

```
UE_API bool UOnsetNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0595.md#sym-594910)

<a id="sym-594775"></a>

## UOnsetNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/OnsetNRT.h, строка 92 · prototype

```
UE_API FName UOnsetNRT::GetAnalyzerNRTFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594911)

Комментарий исходника

```
Return the name of the IAudioAnalyzerNRTFactory associated with this UAudioAnalyzerNRT
```

<a id="sym-594776"></a>

## USynesthesiaSpectrumAnalysisSettings::USynesthesiaSpectrumAnalysisSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 23 · function

```
USynesthesiaSpectrumAnalysisSettings::USynesthesiaSpectrumAnalysisSettings()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-594777"></a>

## USynesthesiaSpectrumAnalysisSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 46 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> USynesthesiaSpectrumAnalysisSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594915)

Комментарий исходника

```
Convert USynesthesiaSpectrumAnalysisSettings to IAnalyzerSettings
```

<a id="sym-594778"></a>

## USynesthesiaSpectrumAnalysisSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 49 · prototype

```
UE_API FText USynesthesiaSpectrumAnalysisSettings::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594916)

<a id="sym-594779"></a>

## USynesthesiaSpectrumAnalysisSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 51 · prototype

```
UE_API UClass * USynesthesiaSpectrumAnalysisSettings::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594917)

<a id="sym-594780"></a>

## FSynesthesiaSpectrumResults::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 59 · prototype

```
FSynesthesiaSpectrumResults::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-594781"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 71 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSpectrumResults,int32,ChannelIndex,const TArray<FSynesthesiaSpectrumResults> &,SpectrumResults)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpectrumResults,int32,ChannelIndex,const TArray<FSynesthesiaSpectrumResults> &,SpectrumResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594782"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSpectrumResultsNative,USynesthesiaSpectrumAnalyzer *,int32,const TArray<FSynesthesiaSpectrumResults> &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpectrumResultsNative,USynesthesiaSpectrumAnalyzer *,int32,const TArray<FSynesthesiaSpectrumResults> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594783"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 77 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnLatestSpectrumResults,int32,ChannelIndex,const FSynesthesiaSpectrumResults &,LatestSpectrumResults)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestSpectrumResults,int32,ChannelIndex,const FSynesthesiaSpectrumResults &,LatestSpectrumResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-594784"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 80 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLatestSpectrumResultsNative,USynesthesiaSpectrumAnalyzer *,int32,const FSynesthesiaSpectrumResults &)
```

Явное объявление · строки 80–80

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLatestSpectrumResultsNative,USynesthesiaSpectrumAnalyzer *,int32,const FSynesthesiaSpectrumResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-594785"></a>

## USynesthesiaSpectrumAnalyzer::USynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 94 · prototype

```
UE_API USynesthesiaSpectrumAnalyzer::USynesthesiaSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0595.md#sym-594918)

<a id="sym-594786"></a>

## USynesthesiaSpectrumAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 113 · prototype

```
UE_API TUniquePtr<Audio::IAnalyzerSettings> USynesthesiaSpectrumAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594919)

Комментарий исходника

```
Convert USynesthesiaSpectrumAnalysisSettings to IAnalyzerSettings
```

<a id="sym-594787"></a>

## USynesthesiaSpectrumAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 116 · prototype

```
UE_API void USynesthesiaSpectrumAnalyzer::BroadcastResults()
```

[Разбор связанной реализации](symbols-0595.md#sym-594922)

Комментарий исходника

```
Broadcasts results to any delegates if hooked up.
```

<a id="sym-594788"></a>

## USynesthesiaSpectrumAnalyzer::GetCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 119 · prototype

```
UE_API void USynesthesiaSpectrumAnalyzer::GetCenterFrequencies(const float InSampleRate,TArray<float> & OutCenterFrequencies)
```

[Разбор связанной реализации](symbols-0595.md#sym-594923)

<a id="sym-594789"></a>

## USynesthesiaSpectrumAnalyzer::GetNumCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 122 · prototype

```
UE_API const int32 USynesthesiaSpectrumAnalyzer::GetNumCenterFrequencies() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594924)

<a id="sym-594790"></a>

## USynesthesiaSpectrumAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Classes/SynesthesiaSpectrumAnalysis.h, строка 127 · prototype

```
UE_API FName USynesthesiaSpectrumAnalyzer::GetAnalyzerFactoryName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594925)

Комментарий исходника

```
Return the name of the IAudioAnalyzerFactory associated with this UAudioAnalyzer
```

<a id="sym-594791"></a>

## UAudioSynesthesiaSettings::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesia.cpp, строка 9 · function

```
const TArray<FText> & UAudioSynesthesiaSettings::GetAssetActionSubmenus() const
```

Границы Ctags · строки 9–17

```
11 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundAnalysisSubmenu", "Analysis") };
16 Возвращает SubMenus
```

<a id="sym-594792"></a>

## UAudioSynesthesiaSettings::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesia.cpp, строка 19 · function

```
FColor UAudioSynesthesiaSettings::GetTypeColor() const
```

Возвращает результат FColor с аргументами 150.0f, 200.0f, 200.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(150.0f, 200.0f, 200.0f)
```

<a id="sym-594793"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioSynesthesia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-594794"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioSynesthesia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-594795"></a>

## Audio::FAudioSynesthesiaModule::StartupModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaModule.cpp, строка 15 · function

```
void Audio::FAudioSynesthesiaModule::StartupModule()
```

AST с фрагментами · строки 15–20

```
17 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE FModuleManager::Get().LoadModuleChecked<IModuleInterface>("AudioSynesthesiaCore");
19 Вызывает FModuleManager::Get().LoadModuleChecked<FAudioAnalyzerModule>("AudioAnalyzer")
```

<a id="sym-594796"></a>

## Audio::FAudioSynesthesiaModule::ShutdownModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaModule.cpp, строка 22 · function

```
void Audio::FAudioSynesthesiaModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-594797"></a>

## UAudioSynesthesiaNRTSettings::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaNRT.cpp, строка 8 · function

```
const TArray<FText> & UAudioSynesthesiaNRTSettings::GetAssetActionSubmenus() const
```

Границы Ctags · строки 8–16

```
10 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundAnalysisSubmenu", "Analysis") };
15 Возвращает SubMenus
```

<a id="sym-594798"></a>

## UAudioSynesthesiaNRTSettings::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaNRT.cpp, строка 19 · function

```
FColor UAudioSynesthesiaNRTSettings::GetTypeColor() const
```

Возвращает результат FColor с аргументами 200.0f, 150.0f, 200.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(200.0f, 150.0f, 200.0f)
```

<a id="sym-594799"></a>

## UAudioSynesthesiaNRT::GetAssetActionSubmenus

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaNRT.cpp, строка 25 · function

```
const TArray<FText> & UAudioSynesthesiaNRT::GetAssetActionSubmenus() const
```

Границы Ctags · строки 25–33

```
27 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundAnalysisSubmenu", "Analysis") };
32 Возвращает SubMenus
```

<a id="sym-594800"></a>

## UAudioSynesthesiaNRT::GetTypeColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/AudioSynesthesiaNRT.cpp, строка 36 · function

```
FColor UAudioSynesthesiaNRT::GetTypeColor() const
```

Возвращает результат FColor с аргументами 200.0f, 150.0f, 200.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FColor(200.0f, 150.0f, 200.0f)
```

<a id="sym-594801"></a>

## ConstantQPrivate::ConvertType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 13 · function

```
OutType ConstantQPrivate::ConvertType(const TMap<InType,OutType> & InMap,const InType & InValue,const OutType & InDefaultValue)
```

AST · строки 13–23

```
15 Вызывает checkf(InMap.Contains(InValue), TEXT("Unhandled value conversion"))
17 Если (InMap.Contains(InValue))
19   Возвращает InMap[InValue]
22 Возвращает InDefaultValue
```

<a id="sym-594802"></a>

## ConstantQPrivate::BPConstantQFFTSizeEnumToInt

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 27 · function

```
int32 ConstantQPrivate::BPConstantQFFTSizeEnumToInt(const EConstantQFFTSizeEnum InFFTSizeEnum)
```

AST · строки 27–44

```
29 Объявляет — static const TMap<EConstantQFFTSizeEnum, int32> FFTSizeMap = { {EConstantQFFTSizeEnum::Min, 64}, {EConstantQFFTSizeEnum::XXSmall, 128}, {EConstantQFFTSizeEnum::XSmall, 256}, {EConstantQFFTSizeEnum::Small, 512}, {EConstantQFFTSizeEnum::Medium, 1024}, {EConstantQFFTSizeEnum::Large, 2048}, {EConstantQFFTSizeEnum::XLarge, 4096}, {EConstantQFFTSizeEnum::XXLarge, 8192}, {EConstantQFFTSizeEnum::Max, 16384} };
42 Возвращает ConvertType(FFTSizeMap, InFFTSizeEnum, 2048)
```

<a id="sym-594803"></a>

## ConstantQPrivate::BPWindowTypeToAudioWindowType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 47 · function

```
Audio::EWindowType ConstantQPrivate::BPWindowTypeToAudioWindowType(const EFFTWindowType InWindowType)
```

AST · строки 47–58

```
49 Объявляет — static const TMap<EFFTWindowType, Audio::EWindowType> WindowTypeMap = { {EFFTWindowType::None, Audio::EWindowType::None}, {EFFTWindowType::Hamming, Audio::EWindowType::Hamming}, {EFFTWindowType::Hann, Audio::EWindowType::Hann}, {EFFTWindowType::Blackman, Audio::EWindowType::Blackman} };
57 Возвращает ConvertType(WindowTypeMap, InWindowType, Audio::EWindowType::None)
```

<a id="sym-594804"></a>

## ConstantQPrivate::BPSpectrumTypeToAudioSpectrumType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 61 · function

```
Audio::ESpectrumType ConstantQPrivate::BPSpectrumTypeToAudioSpectrumType(const EAudioSpectrumType InSpectrumType)
```

AST · строки 61–70

```
63 Объявляет — static const TMap<EAudioSpectrumType, Audio::ESpectrumType> SpectrumTypeMap = { {EAudioSpectrumType::MagnitudeSpectrum, Audio::ESpectrumType::MagnitudeSpectrum}, {EAudioSpectrumType::PowerSpectrum, Audio::ESpectrumType::PowerSpectrum} };
69 Возвращает ConvertType(SpectrumTypeMap, InSpectrumType, Audio::ESpectrumType::PowerSpectrum)
```

<a id="sym-594805"></a>

## ConstantQPrivate::BPCQTNormalizationToAudioCQTNormalization

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 73 · function

```
Audio::EPseudoConstantQNormalization ConstantQPrivate::BPCQTNormalizationToAudioCQTNormalization(const EConstantQNormalizationEnum InNormalization)
```

AST · строки 73–83

```
75 Объявляет — static const TMap<EConstantQNormalizationEnum, Audio::EPseudoConstantQNormalization> NormalizationMap = { {EConstantQNormalizationEnum::EqualAmplitude, Audio::EPseudoConstantQNormalization::EqualAmplitude}, {EConstantQNormalizationEnum::EqualEuclideanNorm, Audio::EPseudoConstantQNormalization::EqualEuclideanNorm}, {EConstantQNormalizationEnum::EqualEnergy, Audio::EPseudoConstantQNormalization::EqualEnergy} };
82 Возвращает ConvertType(NormalizationMap, InNormalization, Audio::EPseudoConstantQNormalization::EqualEnergy)
```

<a id="sym-594806"></a>

## UConstantQSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 88 · function

```
TUniquePtr<Audio::IAnalyzerSettings> UConstantQSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 88–107

```
90 Объявляет — using namespace ConstantQPrivate;
92 Объявляет — TUniquePtr<Audio::FConstantQSettings> Settings = MakeUnique<Audio::FConstantQSettings>();
94 Записывает в Settings->AnalysisPeriodInSeconds значение AnalysisPeriodInSeconds
95 Записывает в Settings->bDownmixToMono значение bDownmixToMono
96 Записывает в Settings->FFTSize значение BPConstantQFFTSizeEnumToInt(FFTSize)
97 Записывает в Settings->WindowType значение BPWindowTypeToAudioWindowType(WindowType)
98 Записывает в Settings->SpectrumType значение BPSpectrumTypeToAudioSpectrumType(SpectrumType)
99 Записывает в Settings->NumBands значение NumBands
100 Записывает в Settings->NumBandsPerOctave значение NumBandsPerOctave
101 Записывает в Settings->KernelLowestCenterFreq значение StartingFrequencyHz
102 Записывает в Settings->BandWidthStretch значение BandWidthStretch
103 Записывает в Settings->Normalization значение BPCQTNormalizationToAudioCQTNormalization(CQTNormalization)
104 Записывает в Settings->Scaling значение (SpectrumType == EAudioSpectrumType::Decibel) ? Audio::EConstantQScaling::Decibel : Audio::EConstantQScaling::Linear
106 Возвращает Settings
```

<a id="sym-594807"></a>

## UConstantQSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 110 · function

```
FText UConstantQSettings::GetAssetActionName() const
```

AST · строки 110–113

```
112 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaConstantQSettings", "Synesthesia Real-Time Settings (ConstantQ)")
```

<a id="sym-594808"></a>

## UConstantQSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 115 · function

```
UClass * UConstantQSettings::GetSupportedClass() const
```

Возвращает результат UConstantQSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает UConstantQSettings::StaticClass()
```

<a id="sym-594809"></a>

## UConstantQAnalyzer::UConstantQAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 121 · function

```
UConstantQAnalyzer::UConstantQAnalyzer()
```

AST · строки 121–124

```
123 Записывает в Settings значение CreateDefaultSubobject<UConstantQSettings>(TEXT("DefaultConstantQSettings"))
```

<a id="sym-594810"></a>

## UConstantQAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 126 · function

```
TUniquePtr<Audio::IAnalyzerSettings> UConstantQAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 126–136

```
128 Объявляет — TUniquePtr<Audio::IAnalyzerSettings> AnalyzerSettings;
130 Если (Settings)
132   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
135 Возвращает AnalyzerSettings
```

<a id="sym-594811"></a>

## ConvertToBlueprintResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 138 · function

```
TArray<FConstantQResults> ConvertToBlueprintResults(UConstantQSettings * Settings,const TArray<Audio::FConstantQFrame> & InConstantQFrameArray)
```

AST · строки 138–159

```
140 Объявляет — TArray<FConstantQResults> ResultsArray;
142 Перебор — for (const Audio::FConstantQFrame& ConstantQFrame : InConstantQFrameArray)
144   Объявляет — FConstantQResults NewResults;
146   Записывает в NewResults.SpectrumValues значение ConstantQFrame.Spectrum
147   Записывает в NewResults.TimeSeconds значение ConstantQFrame.Timestamp
149   Вызывает ResultsArray.Add(NewResults)
153 Вызывает ResultsArray.Sort([](const FConstantQResults& A, const FConstantQResults& B) { return A.TimeSeconds < B.TimeSeconds; })
158 Возвращает MoveTemp(ResultsArray)
```

<a id="sym-594812"></a>

## ConvertToBlueprintResults::__anon82be8c210102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 154 · function

```
ConvertToBlueprintResults::__anon82be8c210102(const FConstantQResults& A, const FConstantQResults& B)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Возвращает A.TimeSeconds < B.TimeSeconds
```

<a id="sym-594813"></a>

## UConstantQAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 161 · function

```
void UConstantQAnalyzer::BroadcastResults()
```

AST · строки 161–198

```
163 Объявляет — TUniquePtr<const Audio::FConstantQResult> ConstantQResults = GetResults<Audio::FConstantQResult>();
164 Если (!ConstantQResults.IsValid())
166   Завершает вызов без значения
169 Объявляет — const int32 NumChannels = ConstantQResults->GetNumChannels();
171 Если (NumChannels <= 0)
173   Завершает вызов без значения
176 Объявляет — bool bIsOnConstantQResultsBound = OnConstantQResults.IsBound() || OnConstantQResultsNative.IsBound();
177 Объявляет — bool bIsOnLatestConstantQResultsBound = OnLatestConstantQResults.IsBound() || OnLatestConstantQResultsNative.IsBound();
179 Если (bIsOnConstantQResultsBound || bIsOnLatestConstantQResultsBound)
181   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
183     Объявляет — const TArray<Audio::FConstantQFrame>& ConstantQFrameArray = ConstantQResults->GetFramesForChannel(ChannelIndex);
184     Если (ConstantQFrameArray.Num() > 0)
187       Объявляет — TArray<FConstantQResults> Results = ConvertToBlueprintResults(Settings, ConstantQFrameArray);
188       Вызывает ensure(Results.Num() > 0)
190       Вызывает OnConstantQResults.Broadcast(ChannelIndex, Results)
191       Вызывает OnConstantQResultsNative.Broadcast(this, ChannelIndex, Results)
193       Вызывает OnLatestConstantQResults.Broadcast(ChannelIndex, Results[Results.Num() - 1])
194       Вызывает OnLatestConstantQResultsNative.Broadcast(this, ChannelIndex, Results[Results.Num() - 1])
```

<a id="sym-594814"></a>

## UConstantQAnalyzer::GetCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 200 · function

```
void UConstantQAnalyzer::GetCenterFrequencies(TArray<float> & OutCenterFrequencies)
```

AST · строки 200–214

```
202 Объявляет — const int32 NumFrequencies = GetNumCenterFrequencies();
203 Если (NumFrequencies == OutCenterFrequencies.Num())
205   Объявляет — const float PitchStep = FMath::Pow(2.0f, 1.0f / Settings->NumBandsPerOctave);
207   Объявляет — float CurrentFrequency = Settings->StartingFrequencyHz;
208   Цикл — for (int32 i = 0; i < NumFrequencies; ++i)
210     Записывает в OutCenterFrequencies[i] значение CurrentFrequency
211     Обновляет CurrentFrequency операцией *= с PitchStep
```

<a id="sym-594815"></a>

## UConstantQAnalyzer::GetNumCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 216 · function

```
const int32 UConstantQAnalyzer::GetNumCenterFrequencies() const
```

AST · строки 216–219

```
218 Возвращает Settings->NumBands
```

<a id="sym-594816"></a>

## UConstantQAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQ.cpp, строка 221 · function

```
FName UConstantQAnalyzer::GetAnalyzerFactoryName() const
```

AST · строки 221–225

```
223 Объявляет — static const FName FactoryName(TEXT("ConstantQFactory"));
224 Возвращает FactoryName
```

<a id="sym-594817"></a>

## __anon3457ded50111::ConvertType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 17 · function

```
OutType __anon3457ded50111::ConvertType(const TMap<InType,OutType> & InMap,const InType & InValue,const OutType & InDefaultValue)
```

AST · строки 17–27

```
19 Вызывает checkf(InMap.Contains(InValue), TEXT("Unhandled value conversion"))
21 Если (InMap.Contains(InValue))
23   Возвращает InMap[InValue]
26 Возвращает InDefaultValue
```

<a id="sym-594818"></a>

## __anon3457ded50111::BPConstantQFFTSizeEnumToInt

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 31 · function

```
int32 __anon3457ded50111::BPConstantQFFTSizeEnumToInt(EConstantQFFTSizeEnum InFFTSizeEnum)
```

AST · строки 31–47

```
33 Объявляет — static const TMap<EConstantQFFTSizeEnum, int32> FFTSizeMap = { {EConstantQFFTSizeEnum::Min, 64}, {EConstantQFFTSizeEnum::XXSmall, 128}, {EConstantQFFTSizeEnum::XSmall, 256}, {EConstantQFFTSizeEnum::Small, 512}, {EConstantQFFTSizeEnum::Medium, 1024}, {EConstantQFFTSizeEnum::Large, 2048}, {EConstantQFFTSizeEnum::XLarge, 4096}, {EConstantQFFTSizeEnum::XXLarge, 8192}, {EConstantQFFTSizeEnum::Max, 16384} };
45 Возвращает ConvertType(FFTSizeMap, InFFTSizeEnum, 2048)
```

<a id="sym-594819"></a>

## __anon3457ded50111::BPWindowTypeToAudioWindowType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 50 · function

```
Audio::EWindowType __anon3457ded50111::BPWindowTypeToAudioWindowType(EFFTWindowType InWindowType)
```

AST · строки 50–60

```
52 Объявляет — static const TMap<EFFTWindowType, Audio::EWindowType> WindowTypeMap = { {EFFTWindowType::None, Audio::EWindowType::None}, {EFFTWindowType::Hamming, Audio::EWindowType::Hamming}, {EFFTWindowType::Hann, Audio::EWindowType::Hann}, {EFFTWindowType::Blackman, Audio::EWindowType::Blackman} };
59 Возвращает ConvertType(WindowTypeMap, InWindowType, Audio::EWindowType::None)
```

<a id="sym-594820"></a>

## __anon3457ded50111::BPSpectrumTypeToAudioSpectrumType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 63 · function

```
Audio::ESpectrumType __anon3457ded50111::BPSpectrumTypeToAudioSpectrumType(EAudioSpectrumType InSpectrumType)
```

AST · строки 63–71

```
65 Объявляет — static const TMap<EAudioSpectrumType, Audio::ESpectrumType> SpectrumTypeMap = { {EAudioSpectrumType::MagnitudeSpectrum, Audio::ESpectrumType::MagnitudeSpectrum}, {EAudioSpectrumType::PowerSpectrum, Audio::ESpectrumType::PowerSpectrum} };
70 Возвращает ConvertType(SpectrumTypeMap, InSpectrumType, Audio::ESpectrumType::PowerSpectrum)
```

<a id="sym-594821"></a>

## __anon3457ded50111::BPCQTNormalizationToAudioCQTNormalization

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 74 · function

```
Audio::EPseudoConstantQNormalization __anon3457ded50111::BPCQTNormalizationToAudioCQTNormalization(EConstantQNormalizationEnum InNormalization)
```

AST · строки 74–83

```
76 Объявляет — static const TMap<EConstantQNormalizationEnum, Audio::EPseudoConstantQNormalization> NormalizationMap = { {EConstantQNormalizationEnum::EqualAmplitude, Audio::EPseudoConstantQNormalization::EqualAmplitude}, {EConstantQNormalizationEnum::EqualEuclideanNorm, Audio::EPseudoConstantQNormalization::EqualEuclideanNorm}, {EConstantQNormalizationEnum::EqualEnergy, Audio::EPseudoConstantQNormalization::EqualEnergy} };
82 Возвращает ConvertType(NormalizationMap, InNormalization, Audio::EPseudoConstantQNormalization::EqualEnergy)
```

<a id="sym-594822"></a>

## __anon3457ded50111::InterpolateSpectrumAtTimestamp

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 86 · function

```
void __anon3457ded50111::InterpolateSpectrumAtTimestamp(TArrayView<const Audio::FConstantQFrame> InFrames,float InTimestamp,TArray<float> & OutSpectrum)
```

AST · строки 86–119

```
88 Вызывает OutSpectrum.Reset()
90 Объявляет — int32 LowerIndex = INDEX_NONE;
91 Объявляет — int32 UpperIndex = INDEX_NONE;
92 Объявляет — float Alpha = 0.f;
95 Вызывает GetInterpolationParametersAtTimestamp(InFrames, InTimestamp, LowerIndex, UpperIndex, Alpha)
97 Если ((INDEX_NONE == LowerIndex) || (INDEX_NONE == UpperIndex))
100   Завершает вызов без значения
103 Объявляет — const Audio::FConstantQFrame& LowerFrame = InFrames[LowerIndex];
104 Объявляет — const Audio::FConstantQFrame& UpperFrame = InFrames[UpperIndex];
106 Объявляет — const int32 Num = LowerFrame.Spectrum.Num();
108 Вызывает OutSpectrum.AddUninitialized(Num)
111 Объявляет — const float* LowerSpectrumData = LowerFrame.Spectrum.GetData();
112 Объявляет — const float* UpperSpectrumData = UpperFrame.Spectrum.GetData();
113 Объявляет — float* OutSpectrumData = OutSpectrum.GetData();
115 Цикл — for (int32 i = 0; i < Num; i++)
117   Записывает в OutSpectrumData[i] значение FMath::Lerp(LowerSpectrumData[i], UpperSpectrumData[i], Alpha)
```

<a id="sym-594823"></a>

## UConstantQNRTSettings::UConstantQNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 126 · function

```
UConstantQNRTSettings::UConstantQNRTSettings()
```

AST · строки 126–138

```
127 Инициализирует — : StartingFrequency(40.f) , NumBands(48) , NumBandsPerOctave(12.f) , AnalysisPeriod(0.01f) , bDownmixToMono(false) , FFTSize(EConstantQFFTSizeEnum::XLarge) , WindowType(EFFTWindowType::Blackman) , SpectrumType(EAudioSpectrumType::PowerSpectrum) , BandWidthStretch(1.f) , CQTNormalization(EConstantQNormalizationEnum::EqualEnergy) , NoiseFloorDb(-60.f)
138 Пустое тело функции.
```

<a id="sym-594824"></a>

## UConstantQNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 141 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UConstantQNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 141–158

```
143 Объявляет — TUniquePtr<Audio::FConstantQNRTSettings> Settings = MakeUnique<Audio::FConstantQNRTSettings>();
145 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
146 Записывает в Settings->bDownmixToMono значение bDownmixToMono
147 Записывает в Settings->FFTSize значение BPConstantQFFTSizeEnumToInt(FFTSize)
148 Записывает в Settings->WindowType значение BPWindowTypeToAudioWindowType(WindowType)
149 Записывает в Settings->SpectrumType значение BPSpectrumTypeToAudioSpectrumType(SpectrumType)
150 Записывает в Settings->NumBands значение NumBands
151 Записывает в Settings->NumBandsPerOctave значение NumBandsPerOctave
152 Записывает в Settings->KernelLowestCenterFreq значение StartingFrequency
153 Записывает в Settings->BandWidthStretch значение BandWidthStretch
154 Записывает в Settings->Normalization значение BPCQTNormalizationToAudioCQTNormalization(CQTNormalization)
155 Записывает в Settings->Scaling значение Audio::EConstantQScaling::Decibel
157 Возвращает Settings
```

<a id="sym-594825"></a>

## UConstantQNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 161 · function

```
FText UConstantQNRTSettings::GetAssetActionName() const
```

AST · строки 161–164

```
163 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaConstantQNRTSettings", "Synesthesia NRT Settings (ConstantQ)")
```

<a id="sym-594826"></a>

## UConstantQNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 166 · function

```
UClass * UConstantQNRTSettings::GetSupportedClass() const
```

Возвращает результат UConstantQNRTSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает UConstantQNRTSettings::StaticClass()
```

<a id="sym-594827"></a>

## UConstantQNRT::UConstantQNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 176 · function

```
UConstantQNRT::UConstantQNRT()
```

AST · строки 176–184

```
178 Записывает в Settings значение CreateDefaultSubobject<UConstantQNRTSettings>(TEXT("DefaultConstantQNRTSettings"))
180 Ветка препроцессора — #if WITH_EDITOR
182   Вызывает SetSettingsDelegate(Settings)
```

<a id="sym-594828"></a>

## UConstantQNRT::GetChannelConstantQAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 187 · function

```
void UConstantQNRT::GetChannelConstantQAtTime(const float InSeconds,const int32 InChannel,TArray<float> & OutConstantQ) const
```

AST · строки 187–208

```
189 Вызывает OutConstantQ.Reset()
191 Объявляет — TSharedPtr<const Audio::FConstantQNRTResult, ESPMode::ThreadSafe> ConstantQResult = GetResult<Audio::FConstantQNRTResult>();
193 Если (ConstantQResult.IsValid())
196   Вызывает check(ConstantQResult->IsSortedChronologically())
198   Если (!ConstantQResult->ContainsChannel(InChannel))
200     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "ConstantQNRT does not contain channel %d", InChannel)
201     Завершает вызов без значения
204   Объявляет — const TArray<Audio::FConstantQFrame>& ConstantQArray = ConstantQResult->GetFramesForChannel(InChannel);
206   Вызывает InterpolateSpectrumAtTimestamp(ConstantQArray, InSeconds, OutConstantQ)
```

<a id="sym-594829"></a>

## UConstantQNRT::GetNormalizedChannelConstantQAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 210 · function

```
void UConstantQNRT::GetNormalizedChannelConstantQAtTime(const float InSeconds,const int32 InChannelIdx,TArray<float> & OutConstantQ) const
```

AST · строки 210–254

```
212 Вызывает OutConstantQ.Reset()
214 Объявляет — TSharedPtr<const Audio::FConstantQNRTResult, ESPMode::ThreadSafe> ConstantQResult = GetResult<Audio::FConstantQNRTResult>();
216 Если (ConstantQResult.IsValid())
219   Вызывает check(ConstantQResult->IsSortedChronologically())
221   Если (!ConstantQResult->ContainsChannel(InChannelIdx))
223     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "ConstantQNRT does not contain channel %d", InChannelIdx)
224     Завершает вызов без значения
227   Объявляет — const TArray<Audio::FConstantQFrame>& ConstantQArray = ConstantQResult->GetFramesForChannel(InChannelIdx);
229   Вызывает InterpolateSpectrumAtTimestamp(ConstantQArray, InSeconds, OutConstantQ)
232   Вызывает Audio::ArraySubtractByConstantInPlace(OutConstantQ, Settings->NoiseFloorDb)
234   Объявляет — FFloatInterval ConstantQInterval = ConstantQResult->GetChannelConstantQInterval(InChannelIdx);
236   Объявляет — const float ConstantQRange = ConstantQInterval.Max - Settings->NoiseFloorDb;
238   Если (ConstantQRange > SMALL_NUMBER)
240     Объявляет — const float Scaling = 1.f / ConstantQRange;
241     Вызывает Audio::ArrayMultiplyByConstantInPlace(OutConstantQ, Scaling)
243   Иначе
246     Если (OutConstantQ.Num() > 0)
248       Вызывает FMemory::Memset(OutConstantQ.GetData(), 0, sizeof(float) * OutConstantQ.Num())
252   Вызывает Audio::ArrayClampInPlace(OutConstantQ, 0.f, 1.f)
```

<a id="sym-594830"></a>

## UConstantQNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 256 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UConstantQNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 256–266

```
258 Объявляет — TUniquePtr<Audio::IAnalyzerNRTSettings> AnalyzerSettings;
260 Если (Settings)
262   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
265 Возвращает AnalyzerSettings
```

<a id="sym-594831"></a>

## UConstantQNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 269 · function

```
FText UConstantQNRT::GetAssetActionName() const
```

AST · строки 269–272

```
271 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaConstantQNRT", "Synesthesia NRT (ConstantQ)")
```

<a id="sym-594832"></a>

## UConstantQNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 274 · function

```
UClass * UConstantQNRT::GetSupportedClass() const
```

Возвращает результат UConstantQNRT::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает UConstantQNRT::StaticClass()
```

<a id="sym-594833"></a>

## UConstantQNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 279 · function

```
bool UConstantQNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

AST · строки 279–282

```
281 Возвращает Settings != nullptr && Super::ShouldEventTriggerAnalysis(PropertyChangeEvent)
```

<a id="sym-594834"></a>

## UConstantQNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/ConstantQNRT.cpp, строка 285 · function

```
FName UConstantQNRT::GetAnalyzerNRTFactoryName() const
```

AST · строки 285–289

```
287 Объявляет — static const FName FactoryName(TEXT("ConstantQNRTFactory"));
288 Возвращает FactoryName
```

<a id="sym-594835"></a>

## ULKFSSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 8 · function

```
TUniquePtr<Audio::IAnalyzerSettings> ULKFSSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 8–21

```
10 Объявляет — TUniquePtr<Audio::FLKFSSettings> Settings = MakeUnique<Audio::FLKFSSettings>();
12 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
13 Записывает в Settings->AnalysisWindowDuration значение AnalysisWindowDuration
14 Записывает в Settings->ShortTermLoudnessDuration значение ShortTermLoudnessDuration
15 Записывает в Settings->IntegratedLoudnessAnalysisPeriod значение IntegratedLoudnessAnalysisPeriod
16 Записывает в Settings->IntegratedLoudnessDuration значение IntegratedLoudnessDuration
17 Записывает в Settings->bCalculatePerChannelLoudnessRange значение bCalculatePerChannelLoudnessRange
18 Записывает в Settings->bCalculateOverallLoudnessRange значение bCalculateOverallLoudnessRange
20 Возвращает Settings
```

<a id="sym-594836"></a>

## ULKFSSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 24 · function

```
FText ULKFSSettings::GetAssetActionName() const
```

AST · строки 24–27

```
26 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLKFSSettings", "Synesthesia Real-Time Settings (LKFS)")
```

<a id="sym-594837"></a>

## ULKFSSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 29 · function

```
UClass * ULKFSSettings::GetSupportedClass() const
```

Возвращает результат ULKFSSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ULKFSSettings::StaticClass()
```

<a id="sym-594838"></a>

## ULKFSAnalyzer::ULKFSAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 35 · function

```
ULKFSAnalyzer::ULKFSAnalyzer()
```

AST · строки 35–38

```
37 Записывает в Settings значение CreateDefaultSubobject<ULKFSSettings>(TEXT("DefaultLKFSSettings"))
```

<a id="sym-594839"></a>

## ULKFSAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 40 · function

```
TUniquePtr<Audio::IAnalyzerSettings> ULKFSAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 40–50

```
42 Объявляет — TUniquePtr<Audio::IAnalyzerSettings> AnalyzerSettings;
44 Если (Settings)
46   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
49 Возвращает AnalyzerSettings
```

<a id="sym-594840"></a>

## ULKFSAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 52 · function

```
void ULKFSAnalyzer::BroadcastResults()
```

AST · строки 52–102

```
54 Объявляет — TUniquePtr<const Audio::FLKFSAnalyzerResult> AnalyzerResults = GetResults<Audio::FLKFSAnalyzerResult>();
55 Если (!AnalyzerResults.IsValid())
57   Завершает вызов без значения
60 Объявляет — int32 NumChannels = AnalyzerResults->GetNumChannels();
62 Если (NumChannels > 0)
65   Объявляет — bool bIsOnOverallLKFSResultsBound = OnOverallLKFSResults.IsBound() || OnOverallLKFSResultsNative.IsBound();
66   Объявляет — bool bIsOnLatestOverallLKFSResultsBound = OnLatestOverallLKFSResults.IsBound() || OnLatestOverallLKFSResultsNative.IsBound();
67   Если (bIsOnOverallLKFSResultsBound || bIsOnLatestOverallLKFSResultsBound)
69     Объявляет — const TArray<FLKFSResults>& OverallLKFSArray = AnalyzerResults->GetLoudnessResults();
70     Если (OverallLKFSArray.Num() > 0)
72       Вызывает OnOverallLKFSResults.Broadcast(OverallLKFSArray)
73       Вызывает OnOverallLKFSResultsNative.Broadcast(this, OverallLKFSArray)
75       Объявляет — const FLKFSResults& Latest = OverallLKFSArray[OverallLKFSArray.Num() - 1];
76       Вызывает OnLatestOverallLKFSResults.Broadcast(Latest)
77       Вызывает OnLatestOverallLKFSResultsNative.Broadcast(this, Latest)
82   Объявляет — bool bIsOnPerChannelLKFSResultsBound = OnPerChannelLKFSResults.IsBound() || OnPerChannelLKFSResultsNative.IsBound();
83   Объявляет — bool bIsOnLatestPerChannelLKFSResultsBound = OnLatestPerChannelLKFSResults.IsBound() || OnLatestPerChannelLKFSResultsNative.IsBound();
85   Если (bIsOnPerChannelLKFSResultsBound || bIsOnLatestPerChannelLKFSResultsBound)
87     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
89       Объявляет — const TArray<FLKFSResults>& LKFSArray = AnalyzerResults->GetChannelLoudnessResults(ChannelIndex);
90       Если (LKFSArray.Num() > 0)
92         Вызывает OnPerChannelLKFSResults.Broadcast(ChannelIndex, LKFSArray)
93         Вызывает OnPerChannelLKFSResultsNative.Broadcast(this, ChannelIndex, LKFSArray)
95         Объявляет — const FLKFSResults& Latest = LKFSArray[LKFSArray.Num() - 1];
96         Вызывает OnLatestPerChannelLKFSResults.Broadcast(ChannelIndex, Latest)
97         Вызывает OnLatestPerChannelLKFSResultsNative.Broadcast(this, ChannelIndex, Latest)
```

<a id="sym-594841"></a>

## ULKFSAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFS.cpp, строка 104 · function

```
FName ULKFSAnalyzer::GetAnalyzerFactoryName() const
```

AST · строки 104–108

```
106 Объявляет — static const FName FactoryName(TEXT("LKFSFactory"));
107 Возвращает FactoryName
```

<a id="sym-594842"></a>

## LKFSNRTPrivate::InterpolateLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 14 · function

```
float LKFSNRTPrivate::InterpolateLoudness(TArrayView<const FLKFSNRTResults> InLoudnessArray,const float InTimestamp)
```

AST · строки 14–28

```
16 Объявляет — int32 LowerIndex = INDEX_NONE;
17 Объявляет — int32 UpperIndex = INDEX_NONE;
18 Объявляет — float Alpha = 0.f;
20 Вызывает Audio::GetInterpolationParametersAtTimestamp(InLoudnessArray, InTimestamp, LowerIndex, UpperIndex, Alpha)
22 Если ((INDEX_NONE != LowerIndex) && (INDEX_NONE != UpperIndex))
24   Возвращает FMath::Lerp(InLoudnessArray[LowerIndex].Loudness, InLoudnessArray[UpperIndex].Loudness, Alpha)
27 Возвращает 0.f
```

<a id="sym-594843"></a>

## ULKFSNRTSettings::ULKFSNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 36 · function

```
ULKFSNRTSettings::ULKFSNRTSettings()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-594844"></a>

## ULKFSNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 39 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> ULKFSNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 39–64

```
41 Объявляет — using namespace Audio;
43 Объявляет — TUniquePtr<FLKFSNRTSettings> OutSettings = MakeUnique<FLKFSNRTSettings>();
50 Записывает в OutSettings->LoudnessAnalyzerSettings.FFTSize значение 2048
51 Записывает в OutSettings->LoudnessAnalyzerSettings.WindowType значение Audio::EWindowType::Blackman
52 Записывает в OutSettings->LoudnessAnalyzerSettings.MinAnalysisFrequency значение 20.f
53 Записывает в OutSettings->LoudnessAnalyzerSettings.MaxAnalysisFrequency значение 20000.f
54 Записывает в OutSettings->LoudnessAnalyzerSettings.WindowSize значение -1
56 Записывает в OutSettings->LoudnessAnalyzerSettings.ScalingMethod значение ELoudnessAnalyzerScalingMethod::Corrected
57 Операция — OutSettings->LoudnessAnalyzerSettings.LoudnessCurveType = ELoudnessCurveType::K, OutSettings->AnalysisPeriod = AnalysisPeriod
60 Записывает в OutSettings->AnalysisWindowDuration значение AnalysisWindowDuration
61 Записывает в OutSettings->ShortTermLoudnessDuration значение ShortTermLoudnessDuration
63 Возвращает OutSettings
```

<a id="sym-594845"></a>

## ULKFSNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 67 · function

```
FText ULKFSNRTSettings::GetAssetActionName() const
```

AST · строки 67–70

```
69 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLKFSNRTSettings", "Synesthesia NRT Settings (LKFS / LUFS)")
```

<a id="sym-594846"></a>

## ULKFSNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 72 · function

```
UClass * ULKFSNRTSettings::GetSupportedClass() const
```

Возвращает результат ULKFSNRTSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ULKFSNRTSettings::StaticClass()
```

<a id="sym-594847"></a>

## ULKFSNRT::ULKFSNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 82 · function

```
ULKFSNRT::ULKFSNRT()
```

AST · строки 82–89

```
84 Записывает в Settings значение CreateDefaultSubobject<ULKFSNRTSettings>(TEXT("DefaultLKFSNRTSettings"))
85 Ветка препроцессора — #if WITH_EDITOR
87   Вызывает SetSettingsDelegate(Settings)
```

<a id="sym-594848"></a>

## ULKFSNRT::GetLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 91 · function

```
void ULKFSNRT::GetLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

Передаёт управление GetChannelLoudnessAtTime с аргументами InSeconds, Audio::FLKFSNRTResult::ChannelIndexOverall, OutLoudness. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает GetChannelLoudnessAtTime(InSeconds, Audio::FLKFSNRTResult::ChannelIndexOverall, OutLoudness)
```

<a id="sym-594849"></a>

## ULKFSNRT::GetChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 96 · function

```
void ULKFSNRT::GetChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

AST · строки 96–117

```
98 Записывает в OutLoudness значение 0.0f
100 Объявляет — TSharedPtr<const Audio::FLKFSNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLKFSNRTResult>();
102 Если (LoudnessResult.IsValid())
105   Вызывает check(LoudnessResult->IsSortedChronologically())
107   Если (!LoudnessResult->ContainsChannel(InChannel))
109     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LKFSNRT does not contain channel %d", InChannel)
110     Завершает вызов без значения
113   Объявляет — TArrayView<const FLKFSNRTResults> LoudnessArray = LoudnessResult->GetChannelLoudnessArray(InChannel);
115   Записывает в OutLoudness значение LKFSNRTPrivate::InterpolateLoudness(LoudnessArray, InSeconds)
```

<a id="sym-594850"></a>

## ULKFSNRT::GetLoudnessDataForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 119 · function

```
TArray<FLKFSNRTResults> ULKFSNRT::GetLoudnessDataForChannel(int32 InChannel) const
```

AST · строки 119–136

```
121 Объявляет — TSharedPtr<const Audio::FLKFSNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLKFSNRTResult>();
122 Если (LoudnessResult.IsValid())
125   Вызывает check(LoudnessResult->IsSortedChronologically())
127   Если (!LoudnessResult->ContainsChannel(InChannel))
129     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LKFSNRT does not contain channel %d", InChannel)
130     Возвращает {}
133   Возвращает TArray<FLKFSNRTResults>(LoudnessResult->GetChannelLoudnessArray(InChannel))
135 Возвращает {}
```

<a id="sym-594851"></a>

## ULKFSNRT::GetLoudnessData

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 138 · function

```
TArray<FLKFSNRTResults> ULKFSNRT::GetLoudnessData() const
```

Возвращает результат GetLoudnessDataForChannel с аргументами Audio::FLKFSNRTResult::ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetLoudnessDataForChannel(Audio::FLKFSNRTResult::ChannelIndexOverall)
```

<a id="sym-594852"></a>

## ULKFSNRT::GetLoudnessDataForChannelAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 143 · function

```
FLKFSNRTResults ULKFSNRT::GetLoudnessDataForChannelAtTime(const float InSeconds,int32 InChannel) const
```

AST · строки 143–164

```
145 Объявляет — TSharedPtr<const Audio::FLKFSNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLKFSNRTResult>();
146 Если (LoudnessResult.IsValid())
149   Вызывает check(LoudnessResult->IsSortedChronologically())
151   Если (!LoudnessResult->ContainsChannel(InChannel))
153     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LKFSNRT does not contain channel %d", InChannel)
154     Возвращает {}
157   Объявляет — TArrayView<const FLKFSNRTResults> LoudnessArray = LoudnessResult->GetChannelLoudnessArray(InChannel);
158   Если (const FLKFSNRTResults* Datum = Audio::FindNearestByTimestamp<const FLKFSNRTResults>(LoudnessArray, InSeconds))
160     Возвращает *Datum
163 Возвращает {}
```

<a id="sym-594853"></a>

## ULKFSNRT::GetLoudnessDataAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 166 · function

```
FLKFSNRTResults ULKFSNRT::GetLoudnessDataAtTime(const float InSeconds) const
```

Возвращает результат GetLoudnessDataForChannelAtTime с аргументами InSeconds, Audio::FLKFSNRTResult::ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает GetLoudnessDataForChannelAtTime(InSeconds, Audio::FLKFSNRTResult::ChannelIndexOverall)
```

<a id="sym-594854"></a>

## ULKFSNRT::GetIntegratedLoudnessForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 171 · function

```
float ULKFSNRT::GetIntegratedLoudnessForChannel(int32 InChannel) const
```

AST · строки 171–186

```
173 Объявляет — TSharedPtr<const Audio::FLKFSNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLKFSNRTResult>();
174 Если (LoudnessResult.IsValid())
176   Если (const FLKFSNRTAggregateStats* Stats = LoudnessResult->FindAggregateLoudnessStats(InChannel))
178     Возвращает Stats->IntegratedLoudness
180   Иначе
182     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LKFSNRT does not contain integrated loudness for channel %d", InChannel)
185 Возвращает FLKFSNRTAggregateStats::InvalidLoudness
```

<a id="sym-594855"></a>

## ULKFSNRT::GetIntegratedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 188 · function

```
float ULKFSNRT::GetIntegratedLoudness() const
```

Возвращает результат GetIntegratedLoudnessForChannel с аргументами Audio::FLKFSNRTResult::ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetIntegratedLoudnessForChannel(Audio::FLKFSNRTResult::ChannelIndexOverall)
```

<a id="sym-594856"></a>

## ULKFSNRT::GetGatedLoudnessForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 193 · function

```
float ULKFSNRT::GetGatedLoudnessForChannel(int32 InChannel) const
```

AST · строки 193–208

```
195 Объявляет — TSharedPtr<const Audio::FLKFSNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLKFSNRTResult>();
196 Если (LoudnessResult.IsValid())
198   Если (const FLKFSNRTAggregateStats* Stats = LoudnessResult->FindAggregateLoudnessStats(InChannel))
200     Возвращает Stats->GatedLoudness
202   Иначе
204     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LKFSNRT does not contain gated loudness for channel %d", InChannel)
207 Возвращает FLKFSNRTAggregateStats::InvalidLoudness
```

<a id="sym-594857"></a>

## ULKFSNRT::GetGatedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 210 · function

```
float ULKFSNRT::GetGatedLoudness() const
```

Возвращает результат GetGatedLoudnessForChannel с аргументами Audio::FLKFSNRTResult::ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает GetGatedLoudnessForChannel(Audio::FLKFSNRTResult::ChannelIndexOverall)
```

<a id="sym-594858"></a>

## ULKFSNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 215 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> ULKFSNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 215–225

```
217 Объявляет — TUniquePtr<Audio::IAnalyzerNRTSettings> AnalyzerSettings;
219 Если (Settings)
221   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
224 Возвращает AnalyzerSettings
```

<a id="sym-594859"></a>

## ULKFSNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 228 · function

```
FText ULKFSNRT::GetAssetActionName() const
```

AST · строки 228–231

```
230 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLKFSNRT", "Synesthesia NRT (LKFS / LUFS)")
```

<a id="sym-594860"></a>

## ULKFSNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 233 · function

```
UClass * ULKFSNRT::GetSupportedClass() const
```

Возвращает результат ULKFSNRT::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает ULKFSNRT::StaticClass()
```

<a id="sym-594861"></a>

## ULKFSNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 238 · function

```
bool ULKFSNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

AST · строки 238–241

```
240 Возвращает Settings != nullptr && Super::ShouldEventTriggerAnalysis(PropertyChangeEvent)
```

<a id="sym-594862"></a>

## ULKFSNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LKFSNRT.cpp, строка 244 · function

```
FName ULKFSNRT::GetAnalyzerNRTFactoryName() const
```

AST · строки 244–248

```
246 Объявляет — static const FName FactoryName(TEXT("LKFSNRTFactory"));
247 Возвращает FactoryName
```

<a id="sym-594863"></a>

## ULoudnessSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 8 · function

```
TUniquePtr<Audio::IAnalyzerSettings> ULoudnessSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 8–45

```
10 Объявляет — TUniquePtr<Audio::FLoudnessSettings> Settings = MakeUnique<Audio::FLoudnessSettings>();
12 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
13 Записывает в Settings->MinAnalysisFrequency значение MinimumFrequency
14 Записывает в Settings->MaxAnalysisFrequency значение MaximumFrequency
16 Выбор ветви — switch (CurveType)
18   Ветка ELoudnessCurveTypeEnum::A
19     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::A
20     Выходит из ближайшего цикла или switch — break;
22   Ветка ELoudnessCurveTypeEnum::B
23     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::B
24     Выходит из ближайшего цикла или switch — break;
26   Ветка ELoudnessCurveTypeEnum::C
27     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::C
28     Выходит из ближайшего цикла или switch — break;
30   Ветка ELoudnessCurveTypeEnum::D
31     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::D
32     Выходит из ближайшего цикла или switch — break;
34   Ветка ELoudnessCurveTypeEnum::K
35     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::K
36     Выходит из ближайшего цикла или switch — break;
38   Ветка ELoudnessCurveTypeEnum::None
39   Ветка default
40     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::None
41     Выходит из ближайшего цикла или switch — break;
44 Возвращает Settings
```

<a id="sym-594864"></a>

## ULoudnessSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 48 · function

```
FText ULoudnessSettings::GetAssetActionName() const
```

AST · строки 48–51

```
50 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLoudnessSettings", "Synesthesia Real-Time Settings (Loudness)")
```

<a id="sym-594865"></a>

## ULoudnessSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 53 · function

```
UClass * ULoudnessSettings::GetSupportedClass() const
```

Возвращает результат ULoudnessSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ULoudnessSettings::StaticClass()
```

<a id="sym-594866"></a>

## ULoudnessAnalyzer::ULoudnessAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 59 · function

```
ULoudnessAnalyzer::ULoudnessAnalyzer()
```

AST · строки 59–65

```
61 Если (!Settings)
63   Записывает в Settings значение CreateDefaultSubobject<ULoudnessSettings>(TEXT("DefaultLoudnessSettings"))
```

<a id="sym-594867"></a>

## ULoudnessAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 67 · function

```
TUniquePtr<Audio::IAnalyzerSettings> ULoudnessAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 67–77

```
69 Объявляет — TUniquePtr<Audio::IAnalyzerSettings> AnalyzerSettings;
71 Если (Settings)
73   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
76 Возвращает AnalyzerSettings
```

<a id="sym-594868"></a>

## ConvertToBlueprintResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 79 · function

```
TArray<FLoudnessResults> ConvertToBlueprintResults(ULoudnessSettings * Settings,const TArray<Audio::FLoudnessEntry> & InLoudnessArray)
```

AST с фрагментами · строки 79–108

```
82 Операция — struct FCompareLoudnessResults { FORCEINLINE bool operator()(const FLoudnessResults& A, const FLoudnessResults& B) const { return A.TimeSeconds < B.TimeSeconds; } }
90 Объявляет — TArray<FLoudnessResults> ResultsArray;
92 Объявляет — float LoudnessRange = FMath::Max(Settings->ExpectedMaxLoudness - Settings->NoiseFloorDb, 0.001f);
94 Перебор — for (const Audio::FLoudnessEntry& LoudnessEntry : InLoudnessArray)
96   Объявляет — FLoudnessResults NewResults;
97   Записывает в NewResults.Loudness значение LoudnessEntry.Loudness
98   Записывает в NewResults.NormalizedLoudness значение FMath::Clamp((LoudnessEntry.Loudness - Settings->NoiseFloorDb) / LoudnessRange, 0.0f, 1.0f)
99   Записывает в NewResults.PerceptualEnergy значение LoudnessEntry.Energy
100   Записывает в NewResults.TimeSeconds значение LoudnessEntry.Timestamp
102   Вызывает ResultsArray.Add(NewResults)
106 Вызывает ResultsArray.Sort(FCompareLoudnessResults())
107 Возвращает MoveTemp(ResultsArray)
```

<a id="sym-594869"></a>

## ConvertToBlueprintResults::FCompareLoudnessResults::operator ()

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 84 · function

```
bool ConvertToBlueprintResults::FCompareLoudnessResults::operator ()(const FLoudnessResults & A,const FLoudnessResults & B) const
```

Результат определяет оператор < для левого операнда A.TimeSeconds и правого операнда B.TimeSeconds.

AST · строки 84–87

```
86 Возвращает A.TimeSeconds < B.TimeSeconds
```

<a id="sym-594870"></a>

## ULoudnessAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 110 · function

```
void ULoudnessAnalyzer::BroadcastResults()
```

AST · строки 110–166

```
112 Объявляет — TUniquePtr<const Audio::FLoudnessResult> LoudnessResults = GetResults<Audio::FLoudnessResult>();
114 Объявляет — int32 NumChannels = LoudnessResults->GetNumChannels();
116 Если (NumChannels > 0)
118   Объявляет — bool bIsOnOverallLoudnessResultsBound = OnOverallLoudnessResults.IsBound();
119   Объявляет — bool bIsOnLatestOverallLoudnessResultsBound = OnLatestOverallLoudnessResults.IsBound();
120   Если (bIsOnOverallLoudnessResultsBound || bIsOnLatestOverallLoudnessResultsBound)
122     Объявляет — const TArray<Audio::FLoudnessEntry>& OverallLoudnessArray = LoudnessResults->GetLoudnessArray();
123     Если (OverallLoudnessArray.Num() > 0)
125       Объявляет — TArray<FLoudnessResults> Results = ConvertToBlueprintResults(Settings, OverallLoudnessArray);
126       Вызывает check(Results.Num() > 0)
128       Если (bIsOnOverallLoudnessResultsBound)
130         Вызывает OnOverallLoudnessResults.Broadcast(Results)
132       Если (bIsOnLatestOverallLoudnessResultsBound)
134         Объявляет — FLoudnessResults& Latest = Results[Results.Num() - 1];
135         Вызывает OnLatestOverallLoudnessResults.Broadcast(Latest)
140   Объявляет — bool bIsOnPerChannelLoudnessResultsBound = OnPerChannelLoudnessResults.IsBound();
141   Объявляет — bool bIsOnLatestPerChannelLoudnessResultsBound = OnLatestPerChannelLoudnessResults.IsBound();
143   Если (bIsOnPerChannelLoudnessResultsBound || bIsOnLatestPerChannelLoudnessResultsBound)
145     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
147       Объявляет — const TArray<Audio::FLoudnessEntry>& LoudnessArray = LoudnessResults->GetChannelLoudnessArray(ChannelIndex);
148       Если (LoudnessArray.Num() > 0)
150         Объявляет — TArray<FLoudnessResults> Results = ConvertToBlueprintResults(Settings, LoudnessArray);
151         Вызывает check(Results.Num() > 0)
153         Если (bIsOnPerChannelLoudnessResultsBound)
155           Вызывает OnPerChannelLoudnessResults.Broadcast(ChannelIndex, Results)
158         Если (bIsOnLatestPerChannelLoudnessResultsBound)
160           Вызывает OnLatestPerChannelLoudnessResults.Broadcast(ChannelIndex, Results[Results.Num() - 1])
```

<a id="sym-594871"></a>

## ULoudnessAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Loudness.cpp, строка 168 · function

```
FName ULoudnessAnalyzer::GetAnalyzerFactoryName() const
```

AST · строки 168–172

```
170 Объявляет — static const FName FactoryName(TEXT("LoudnessFactory"));
171 Возвращает FactoryName
```

<a id="sym-594872"></a>

## LoudnessNRTPrivate::InterpolateLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 12 · function

```
float LoudnessNRTPrivate::InterpolateLoudness(TArrayView<const Audio::FLoudnessDatum> InLoudnessArray,const float InTimestamp)
```

AST · строки 12–26

```
14 Объявляет — int32 LowerIndex = INDEX_NONE;
15 Объявляет — int32 UpperIndex = INDEX_NONE;
16 Объявляет — float Alpha = 0.f;
18 Вызывает Audio::GetInterpolationParametersAtTimestamp(InLoudnessArray, InTimestamp, LowerIndex, UpperIndex, Alpha)
20 Если ((INDEX_NONE != LowerIndex) && (INDEX_NONE != UpperIndex))
22   Возвращает FMath::Lerp(InLoudnessArray[LowerIndex].Loudness, InLoudnessArray[UpperIndex].Loudness, Alpha)
25 Возвращает 0.f
```

<a id="sym-594873"></a>

## ULoudnessNRTSettings::ULoudnessNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 34 · function

```
ULoudnessNRTSettings::ULoudnessNRTSettings()
```

AST · строки 34–40

```
35 Инициализирует — : AnalysisPeriod(0.01f) , MinimumFrequency(20.f) , MaximumFrequency(20000.f) , CurveType(ELoudnessNRTCurveTypeEnum::D) , NoiseFloorDb(-60.f)
40 Пустое тело функции.
```

<a id="sym-594874"></a>

## ULoudnessNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 42 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> ULoudnessNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 42–81

```
44 Объявляет — TUniquePtr<Audio::FLoudnessNRTSettings> Settings = MakeUnique<Audio::FLoudnessNRTSettings>();
46 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
47 Записывает в Settings->MinAnalysisFrequency значение MinimumFrequency
48 Записывает в Settings->MaxAnalysisFrequency значение MaximumFrequency
49 Записывает в Settings->WindowType значение Audio::EWindowType::Blackman
50 Записывает в Settings->ScalingMethod значение Audio::ELoudnessAnalyzerScalingMethod::BackCompatible
52 Выбор ветви — switch (CurveType)
54   Ветка ELoudnessNRTCurveTypeEnum::A
55     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::A
56     Выходит из ближайшего цикла или switch — break;
58   Ветка ELoudnessNRTCurveTypeEnum::B
59     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::B
60     Выходит из ближайшего цикла или switch — break;
62   Ветка ELoudnessNRTCurveTypeEnum::C
63     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::C
64     Выходит из ближайшего цикла или switch — break;
66   Ветка ELoudnessNRTCurveTypeEnum::D
67     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::D
68     Выходит из ближайшего цикла или switch — break;
70   Ветка ELoudnessNRTCurveTypeEnum::K
71     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::K
72     Выходит из ближайшего цикла или switch — break;
74   Ветка ELoudnessNRTCurveTypeEnum::None
75   Ветка default
76     Записывает в Settings->LoudnessCurveType значение Audio::ELoudnessCurveType::None
77     Выходит из ближайшего цикла или switch — break;
80 Возвращает Settings
```

<a id="sym-594875"></a>

## ULoudnessNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 84 · function

```
FText ULoudnessNRTSettings::GetAssetActionName() const
```

AST · строки 84–87

```
86 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLoudnessNRTSettings", "Synesthesia NRT Settings (Loudness)")
```

<a id="sym-594876"></a>

## ULoudnessNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 89 · function

```
UClass * ULoudnessNRTSettings::GetSupportedClass() const
```

Возвращает результат ULoudnessNRTSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ULoudnessNRTSettings::StaticClass()
```

<a id="sym-594877"></a>

## ULoudnessNRT::ULoudnessNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 99 · function

```
ULoudnessNRT::ULoudnessNRT()
```

AST · строки 99–106

```
101 Записывает в Settings значение CreateDefaultSubobject<ULoudnessNRTSettings>(TEXT("DefaultLoudnessNRTSettings"))
102 Ветка препроцессора — #if WITH_EDITOR
104   Вызывает SetSettingsDelegate(Settings)
```

<a id="sym-594878"></a>

## ULoudnessNRT::GetLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 108 · function

```
void ULoudnessNRT::GetLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

Передаёт управление GetChannelLoudnessAtTime с аргументами InSeconds, Audio::FLoudnessNRTResult::ChannelIndexOverall, OutLoudness. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает GetChannelLoudnessAtTime(InSeconds, Audio::FLoudnessNRTResult::ChannelIndexOverall, OutLoudness)
```

<a id="sym-594879"></a>

## ULoudnessNRT::GetChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 113 · function

```
void ULoudnessNRT::GetChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

AST · строки 113–134

```
115 Записывает в OutLoudness значение 0.0f
117 Объявляет — TSharedPtr<const Audio::FLoudnessNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLoudnessNRTResult>();
119 Если (LoudnessResult.IsValid())
122   Вызывает check(LoudnessResult->IsSortedChronologically())
124   Если (!LoudnessResult->ContainsChannel(InChannel))
126     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LoudnessNRT does not contain channel %d", InChannel)
127     Завершает вызов без значения
130   Объявляет — const TArray<Audio::FLoudnessDatum>& LoudnessArray = LoudnessResult->GetChannelLoudnessArray(InChannel);
132   Записывает в OutLoudness значение LoudnessNRTPrivate::InterpolateLoudness(LoudnessArray, InSeconds)
```

<a id="sym-594880"></a>

## ULoudnessNRT::GetNormalizedLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 136 · function

```
void ULoudnessNRT::GetNormalizedLoudnessAtTime(const float InSeconds,float & OutLoudness) const
```

Передаёт управление GetNormalizedChannelLoudnessAtTime с аргументами InSeconds, Audio::FLoudnessNRTResult::ChannelIndexOverall, OutLoudness. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает GetNormalizedChannelLoudnessAtTime(InSeconds, Audio::FLoudnessNRTResult::ChannelIndexOverall, OutLoudness)
```

<a id="sym-594881"></a>

## ULoudnessNRT::GetNormalizedChannelLoudnessAtTime

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 141 · function

```
void ULoudnessNRT::GetNormalizedChannelLoudnessAtTime(const float InSeconds,const int32 InChannel,float & OutLoudness) const
```

AST · строки 141–171

```
143 Записывает в OutLoudness значение 0.0f
145 Объявляет — TSharedPtr<const Audio::FLoudnessNRTResult, ESPMode::ThreadSafe> LoudnessResult = GetResult<Audio::FLoudnessNRTResult>();
147 Если (LoudnessResult.IsValid())
150   Вызывает check(LoudnessResult->IsSortedChronologically())
152   Если (!LoudnessResult->ContainsChannel(InChannel))
154     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "LoudnessNRT does not contain channel %d", InChannel)
155     Завершает вызов без значения
158   Объявляет — const TArray<Audio::FLoudnessDatum>& LoudnessArray = LoudnessResult->GetChannelLoudnessArray(InChannel);
160   Записывает в OutLoudness значение LoudnessNRTPrivate::InterpolateLoudness(LoudnessArray, InSeconds)
163   Обновляет OutLoudness операцией -= с Settings->NoiseFloorDb
166   Обновляет OutLoudness операцией /= с FMath::Max(LoudnessResult->GetChannelLoudnessRange(InChannel, Settings->NoiseFloorDb), SMALL_NUMBER)
169   Записывает в OutLoudness значение FMath::Clamp(OutLoudness, 0.f, 1.f)
```

<a id="sym-594882"></a>

## ULoudnessNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 173 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> ULoudnessNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 173–183

```
175 Объявляет — TUniquePtr<Audio::IAnalyzerNRTSettings> AnalyzerSettings;
177 Если (Settings)
179   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
182 Возвращает AnalyzerSettings
```

<a id="sym-594883"></a>

## ULoudnessNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 186 · function

```
FText ULoudnessNRT::GetAssetActionName() const
```

AST · строки 186–189

```
188 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaLoudnessNRT", "Synesthesia NRT (Loudness)")
```

<a id="sym-594884"></a>

## ULoudnessNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 191 · function

```
UClass * ULoudnessNRT::GetSupportedClass() const
```

Возвращает результат ULoudnessNRT::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает ULoudnessNRT::StaticClass()
```

<a id="sym-594885"></a>

## ULoudnessNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 196 · function

```
bool ULoudnessNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

AST · строки 196–199

```
198 Возвращает Settings != nullptr && Super::ShouldEventTriggerAnalysis(PropertyChangeEvent)
```

<a id="sym-594886"></a>

## ULoudnessNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/LoudnessNRT.cpp, строка 202 · function

```
FName ULoudnessNRT::GetAnalyzerNRTFactoryName() const
```

AST · строки 202–206

```
204 Объявляет — static const FName FactoryName(TEXT("LoudnessNRTFactory"));
205 Возвращает FactoryName
```

<a id="sym-594887"></a>

## UMeterSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 8 · function

```
TUniquePtr<Audio::IAnalyzerSettings> UMeterSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 8–41

```
10 Объявляет — TUniquePtr<Audio::FMeterSettings> Settings = MakeUnique<Audio::FMeterSettings>();
12 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
14 Выбор ветви — switch (PeakMode)
16   Ветка EMeterPeakType::MeanSquared
17     Записывает в Settings->MeterPeakMode значение Audio::EPeakMode::MeanSquared
18     Выходит из ближайшего цикла или switch — break;
20   Ветка EMeterPeakType::RootMeanSquared
21     Записывает в Settings->MeterPeakMode значение Audio::EPeakMode::RootMeanSquared
22     Выходит из ближайшего цикла или switch — break;
24   Ветка EMeterPeakType::TruePeak
25     Записывает в Settings->MeterPeakMode значение Audio::EPeakMode::TruePeak
26     Выходит из ближайшего цикла или switch — break;
28   Ветка default
29   Ветка EMeterPeakType::Peak
30     Записывает в Settings->MeterPeakMode значение Audio::EPeakMode::Peak
31     Выходит из ближайшего цикла или switch — break;
34 Записывает в Settings->MeterAttackTime значение MeterAttackTime
35 Записывает в Settings->MeterReleaseTime значение MeterReleaseTime
36 Записывает в Settings->PeakHoldTime значение PeakHoldTime
37 Записывает в Settings->ClippingThreshold значение ClippingThreshold
38 Записывает в Settings->bIsAnalog значение bIsAnalog
40 Возвращает Settings
```

<a id="sym-594888"></a>

## UMeterSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 44 · function

```
FText UMeterSettings::GetAssetActionName() const
```

AST · строки 44–47

```
46 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaMeterSettings", "Synesthesia Real-Time Settings (Meter)")
```

<a id="sym-594889"></a>

## UMeterSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 49 · function

```
UClass * UMeterSettings::GetSupportedClass() const
```

Возвращает результат UMeterSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает UMeterSettings::StaticClass()
```

<a id="sym-594890"></a>

## UMeterAnalyzer::UMeterAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 55 · function

```
UMeterAnalyzer::UMeterAnalyzer()
```

AST · строки 55–58

```
57 Записывает в Settings значение CreateDefaultSubobject<UMeterSettings>(TEXT("DefaultMeterSettings"))
```

<a id="sym-594891"></a>

## UMeterAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 60 · function

```
TUniquePtr<Audio::IAnalyzerSettings> UMeterAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 60–70

```
62 Объявляет — TUniquePtr<Audio::IAnalyzerSettings> AnalyzerSettings;
64 Если (Settings)
66   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
69 Возвращает AnalyzerSettings
```

<a id="sym-594892"></a>

## ConvertToBlueprintResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 72 · function

```
TArray<FMeterResults> ConvertToBlueprintResults(UMeterSettings * Settings,const TArray<Audio::FMeterEntry> & InMeterArray)
```

AST · строки 72–96

```
74 Объявляет — TArray<FMeterResults> ResultsArray;
76 Перебор — for (const Audio::FMeterEntry& MeterEntry : InMeterArray)
78   Объявляет — FMeterResults NewResults;
80   Записывает в NewResults.MeterValue значение Audio::ConvertToDecibels(MeterEntry.MeterValue)
81   Записывает в NewResults.PeakValue значение Audio::ConvertToDecibels(MeterEntry.PeakValue)
82   Записывает в NewResults.ClippingValue значение Audio::ConvertToDecibels(MeterEntry.ClippingValue)
83   Записывает в NewResults.NumSamplesClipping значение MeterEntry.NumSamplesClipping
84   Записывает в NewResults.TimeSeconds значение MeterEntry.Timestamp
86   Вызывает ResultsArray.Add(NewResults)
90 Вызывает ResultsArray.Sort([](const FMeterResults& A, const FMeterResults& B) { return A.TimeSeconds < B.TimeSeconds; })
95 Возвращает MoveTemp(ResultsArray)
```

<a id="sym-594893"></a>

## ConvertToBlueprintResults::__anonaefebc230102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 91 · function

```
ConvertToBlueprintResults::__anonaefebc230102(const FMeterResults& A, const FMeterResults& B)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Возвращает A.TimeSeconds < B.TimeSeconds
```

<a id="sym-594894"></a>

## UMeterAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 98 · function

```
void UMeterAnalyzer::BroadcastResults()
```

AST · строки 98–152

```
100 Объявляет — TUniquePtr<const Audio::FMeterResult> MeterResults = GetResults<Audio::FMeterResult>();
101 Если (!MeterResults.IsValid())
103   Завершает вызов без значения
106 Объявляет — int32 NumChannels = MeterResults->GetNumChannels();
108 Если (NumChannels > 0)
110   Объявляет — bool bIsOnOverallMeterResultsBound = OnOverallMeterResults.IsBound() || OnOverallMeterResultsNative.IsBound();
111   Объявляет — bool bIsOnLatestOverallMeterResultsBound = OnLatestOverallMeterResults.IsBound() || OnLatestOverallMeterResultsNative.IsBound();
112   Если (bIsOnOverallMeterResultsBound || bIsOnLatestOverallMeterResultsBound)
114     Объявляет — const TArray<Audio::FMeterEntry>& OverallMeterArray = MeterResults->GetMeterArray();
115     Если (OverallMeterArray.Num() > 0)
117       Объявляет — TArray<FMeterResults> Results = ConvertToBlueprintResults(Settings, OverallMeterArray);
118       Вызывает check(Results.Num() > 0)
120       Вызывает OnOverallMeterResults.Broadcast(Results)
121       Вызывает OnOverallMeterResultsNative.Broadcast(this, Results)
123       Объявляет — FMeterResults& Latest = Results[Results.Num() - 1];
124       Вызывает OnLatestOverallMeterResults.Broadcast(Latest)
125       Вызывает OnLatestOverallMeterResultsNative.Broadcast(this, Latest)
130   Объявляет — bool bIsOnPerChannelMeterResultsBound = OnPerChannelMeterResults.IsBound() || OnPerChannelMeterResultsNative.IsBound();
131   Объявляет — bool bIsOnLatestPerChannelMeterResultsBound = OnLatestPerChannelMeterResults.IsBound() || OnLatestPerChannelMeterResultsNative.IsBound();
133   Если (bIsOnPerChannelMeterResultsBound || bIsOnLatestPerChannelMeterResultsBound)
135     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
137       Объявляет — const TArray<Audio::FMeterEntry>& MeterArray = MeterResults->GetChannelMeterArray(ChannelIndex);
138       Если (MeterArray.Num() > 0)
140         Объявляет — TArray<FMeterResults> Results = ConvertToBlueprintResults(Settings, MeterArray);
141         Вызывает check(Results.Num() > 0)
143         Вызывает OnPerChannelMeterResults.Broadcast(ChannelIndex, Results)
144         Вызывает OnPerChannelMeterResultsNative.Broadcast(this, ChannelIndex, Results)
146         Вызывает OnLatestPerChannelMeterResults.Broadcast(ChannelIndex, Results[Results.Num() - 1])
147         Вызывает OnLatestPerChannelMeterResultsNative.Broadcast(this, ChannelIndex, Results[Results.Num() - 1])
```

<a id="sym-594895"></a>

## UMeterAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/Meter.cpp, строка 154 · function

```
FName UMeterAnalyzer::GetAnalyzerFactoryName() const
```

AST · строки 154–158

```
156 Объявляет — static const FName FactoryName(TEXT("MeterFactory"));
157 Возвращает FactoryName
```

<a id="sym-594896"></a>

## __anonf98d5a430111::AddOnsetsInRange

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 12 · function

```
void __anonf98d5a430111::AddOnsetsInRange(const Audio::FOnsetNRTResult & OnsetResult,const float InStartSeconds,const float InEndSeconds,const int32 InChannel,TArray<float> & OutOnsetTimestamps,TArray<float> & OutOnsetStrengths)
```

AST · строки 12–34

```
15 Вызывает check(OnsetResult.IsSortedChronologically())
17 Объявляет — const TArray<Audio::FOnset>& OnsetArray = OnsetResult.GetOnsetsForChannel(InChannel);
22 Объявляет — int32 StartTimestampIndex = Algo::UpperBoundBy(OnsetArray, InStartSeconds, [](const Audio::FOnset& Onset) { return Onset.Timestamp; });
24 Объявляет — int32 EndTimestampIndex = Algo::UpperBoundBy(OnsetArray, InEndSeconds, [](const Audio::FOnset& Onset) { return Onset.Timestamp; });
28 Цикл — for (int32 i = StartTimestampIndex; i < EndTimestampIndex; i++)
30   Объявляет — const Audio::FOnset& Onset = OnsetArray[i];
31   Вызывает OutOnsetTimestamps.Add(Onset.Timestamp)
32   Вызывает OutOnsetStrengths.Add(Onset.Strength)
```

<a id="sym-594897"></a>

## __anonf98d5a430111::AddOnsetsInRange::__anonf98d5a430202

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 22 · function

```
__anonf98d5a430111::AddOnsetsInRange::__anonf98d5a430202(const Audio::FOnset& Onset)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — []
22 Возвращает Onset.Timestamp
```

<a id="sym-594898"></a>

## __anonf98d5a430111::AddOnsetsInRange::__anonf98d5a430302

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 24 · function

```
__anonf98d5a430111::AddOnsetsInRange::__anonf98d5a430302(const Audio::FOnset& Onset)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает Onset.Timestamp
```

<a id="sym-594899"></a>

## UOnsetNRTSettings::UOnsetNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 42 · function

```
UOnsetNRTSettings::UOnsetNRTSettings()
```

AST · строки 42–48

```
43 Инициализирует — : bDownmixToMono(false) , GranularityInSeconds(0.01f) , Sensitivity(0.5f) , MinimumFrequency(20.f) , MaximumFrequency(16000.f)
48 Пустое тело функции.
```

<a id="sym-594900"></a>

## UOnsetNRTSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 50 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UOnsetNRTSettings::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 50–119

```
53 Объявляет — TUniquePtr<Audio::FOnsetNRTSettings> OnsetNRTSettings = MakeUnique<Audio::FOnsetNRTSettings>();
56 Записывает в OnsetNRTSettings->bDownmixToMono значение bDownmixToMono
60 Записывает в OnsetNRTSettings->OnsetStrengthSettings.NumHopFrames значение FMath::Max(FMath::RoundToInt(GranularityInSeconds * InSampleRate), 1)
61 Записывает в OnsetNRTSettings->OnsetStrengthSettings.NumWindowFrames значение 4 * OnsetNRTSettings->OnsetStrengthSettings.NumHopFrames
62 Записывает в OnsetNRTSettings->OnsetStrengthSettings.ComparisonLag значение 4
63 Записывает в OnsetNRTSettings->OnsetStrengthSettings.FFTSize значение FMath::RoundUpToPowerOfTwo(OnsetNRTSettings->OnsetStrengthSettings.NumWindowFrames)
64 Записывает в OnsetNRTSettings->OnsetStrengthSettings.WindowType значение Audio::EWindowType::Blackman
66 Записывает в OnsetNRTSettings->OnsetStrengthSettings.NoiseFloorDb значение -60
68 Записывает в OnsetNRTSettings->OnsetStrengthSettings.MelSettings.NumBands значение 26
69 Записывает в OnsetNRTSettings->OnsetStrengthSettings.MelSettings.KernelMinCenterFreq значение FMath::Max(MinimumFrequency * 1.1f, 20.f)
70 Записывает в OnsetNRTSettings->OnsetStrengthSettings.MelSettings.KernelMaxCenterFreq значение FMath::Min(MaximumFrequency * 0.9f, 20000.f)
71 Записывает в OnsetNRTSettings->OnsetStrengthSettings.MelSettings.Normalization значение Audio::EMelNormalization::EqualEnergy
72 Записывает в OnsetNRTSettings->OnsetStrengthSettings.MelSettings.BandWidthStretch значение 1.f
82 Объявляет — const float HopRate = InSampleRate / static_cast<float>(OnsetNRTSettings->OnsetStrengthSettings.NumHopFrames);
83 Объявляет — TFunction<int32 (float)> TimeToWindow = [HopRate](float InTime) { const int32 MinSample = 1; return FMath::Max(MinSample, FMath::RoundToInt(InTime * HopRate)); };
91 Объявляет — const float Alpha = 1.f - Sensitivity;
93 Объявляет — static const float MinPreMaxSeconds = 0.01f;
94 Объявляет — static const float MaxPreMaxSeconds = 0.3f;
95 Записывает в OnsetNRTSettings->PeakPickerSettings.NumPreMax значение TimeToWindow(FMath::InterpExpoIn(MinPreMaxSeconds, MaxPreMaxSeconds, Alpha))
97 Объявляет — static const float MinPostMaxSeconds = 0.01f;
98 Объявляет — static const float MaxPostMaxSeconds = 0.1f;
99 Записывает в OnsetNRTSettings->PeakPickerSettings.NumPostMax значение TimeToWindow(FMath::InterpExpoIn(MinPostMaxSeconds, MaxPostMaxSeconds, Alpha))
101 Объявляет — static const float MinPreMeanSeconds = 0.05f;
102 Объявляет — static const float MaxPreMeanSeconds = 0.5f;
103 Записывает в OnsetNRTSettings->PeakPickerSettings.NumPreMean значение TimeToWindow(FMath::InterpExpoIn(MinPreMeanSeconds, MaxPreMeanSeconds, Alpha))
105 Объявляет — static const float MinPostMeanSeconds = 0.05f;
106 Объявляет — static const float MaxPostMeanSeconds = 0.5f;
107 Записывает в OnsetNRTSettings->PeakPickerSettings.NumPostMean значение TimeToWindow(FMath::InterpExpoIn(MinPostMeanSeconds, MaxPostMeanSeconds, Alpha))
109 Объявляет — static const float MinWaitSeconds = 0.01f;
110 Объявляет — static const float MaxWaitSeconds = 0.25f;
111 Записывает в OnsetNRTSettings->PeakPickerSettings.NumWait значение TimeToWindow(FMath::InterpExpoIn(MinWaitSeconds, MaxWaitSeconds, Alpha))
113 Объявляет — static const float MinMeanDelta = 0.01f;
114 Объявляет — static const float MaxMeanDelta = 0.2f;
115 Записывает в OnsetNRTSettings->PeakPickerSettings.MeanDelta значение FMath::InterpExpoIn(MinMeanDelta, MaxMeanDelta, Alpha)
117 Возвращает OnsetNRTSettings
```

<a id="sym-594901"></a>

## UOnsetNRTSettings::GetSettings::__anonf98d5a430402

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 84 · function

```
UOnsetNRTSettings::GetSettings::__anonf98d5a430402(float InTime)
```

Лямбда AST · строки 84–88

```
83 Захват лямбды — [HopRate]
85 Объявляет — const int32 MinSample = 1;
87 Возвращает FMath::Max(MinSample, FMath::RoundToInt(InTime * HopRate))
```

<a id="sym-594902"></a>

## UOnsetNRTSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 122 · function

```
FText UOnsetNRTSettings::GetAssetActionName() const
```

AST · строки 122–125

```
124 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaOnsetNRTSettings", "Synesthesia NRT Settings (Onset)")
```

<a id="sym-594903"></a>

## UOnsetNRTSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 127 · function

```
UClass * UOnsetNRTSettings::GetSupportedClass() const
```

Возвращает результат UOnsetNRTSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает UOnsetNRTSettings::StaticClass()
```

<a id="sym-594904"></a>

## UOnsetNRT::UOnsetNRT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 136 · function

```
UOnsetNRT::UOnsetNRT()
```

AST · строки 136–144

```
138 Записывает в Settings значение CreateDefaultSubobject<UOnsetNRTSettings>(TEXT("DefaultOnsetNRTSettings"))
140 Ветка препроцессора — #if WITH_EDITOR
142   Вызывает SetSettingsDelegate(Settings)
```

<a id="sym-594905"></a>

## UOnsetNRT::GetChannelOnsetsBetweenTimes

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 147 · function

```
void UOnsetNRT::GetChannelOnsetsBetweenTimes(const float InStartSeconds,const float InEndSeconds,const int32 InChannel,TArray<float> & OutOnsetTimestamps,TArray<float> & OutOnsetStrengths) const
```

AST · строки 147–166

```
150 Вызывает OutOnsetTimestamps.Reset()
151 Вызывает OutOnsetStrengths.Reset()
153 Объявляет — TSharedPtr<const Audio::FOnsetNRTResult, ESPMode::ThreadSafe> OnsetResult = GetResult<Audio::FOnsetNRTResult>();
155 Если (OnsetResult.IsValid())
157   Если (!OnsetResult->ContainsChannel(InChannel))
160     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "OnsetNRT does not contain channel %d", InChannel)
161     Завершает вызов без значения
164   Вызывает AddOnsetsInRange(*OnsetResult, InStartSeconds, InEndSeconds, InChannel, OutOnsetTimestamps, OutOnsetStrengths)
```

<a id="sym-594906"></a>

## UOnsetNRT::GetNormalizedChannelOnsetsBetweenTimes

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 168 · function

```
void UOnsetNRT::GetNormalizedChannelOnsetsBetweenTimes(const float InStartSeconds,const float InEndSeconds,const int32 InChannel,TArray<float> & OutOnsetTimestamps,TArray<float> & OutOnsetStrengths) const
```

AST · строки 168–198

```
171 Вызывает OutOnsetTimestamps.Reset()
172 Вызывает OutOnsetStrengths.Reset()
174 Объявляет — TSharedPtr<const Audio::FOnsetNRTResult, ESPMode::ThreadSafe> OnsetResult = GetResult<Audio::FOnsetNRTResult>();
176 Если (OnsetResult.IsValid())
178   Если (!OnsetResult->ContainsChannel(InChannel))
181     Вызывает UE_LOGF(LogAudioSynesthesia, Warning, "OnsetNRT does not contain channel %d", InChannel)
182     Завершает вызов без значения
185   Вызывает AddOnsetsInRange(*OnsetResult, InStartSeconds, InEndSeconds, InChannel, OutOnsetTimestamps, OutOnsetStrengths)
188   Объявляет — const FFloatInterval OnsetStrengthInterval = OnsetResult->GetChannelOnsetInterval(InChannel);
190   Если (OnsetStrengthInterval.Max > 0.f)
192     Перебор — for (float& Strength : OutOnsetStrengths)
194       Обновляет Strength операцией /= с OnsetStrengthInterval.Max
```

<a id="sym-594907"></a>

## UOnsetNRT::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 200 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UOnsetNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST · строки 200–210

```
202 Объявляет — TUniquePtr<Audio::IAnalyzerNRTSettings> AnalyzerSettings;
204 Если (Settings)
206   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
209 Возвращает AnalyzerSettings
```

<a id="sym-594908"></a>

## UOnsetNRT::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 213 · function

```
FText UOnsetNRT::GetAssetActionName() const
```

AST · строки 213–216

```
215 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaOnset", "Synesthesia NRT (Onset)")
```

<a id="sym-594909"></a>

## UOnsetNRT::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 218 · function

```
UClass * UOnsetNRT::GetSupportedClass() const
```

Возвращает результат UOnsetNRT::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает UOnsetNRT::StaticClass()
```

<a id="sym-594910"></a>

## UOnsetNRT::ShouldEventTriggerAnalysis

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 223 · function

```
bool UOnsetNRT::ShouldEventTriggerAnalysis(FPropertyChangedEvent & PropertyChangeEvent)
```

AST · строки 223–226

```
225 Возвращает Settings != nullptr && Super::ShouldEventTriggerAnalysis(PropertyChangeEvent)
```

<a id="sym-594911"></a>

## UOnsetNRT::GetAnalyzerNRTFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/OnsetNRT.cpp, строка 229 · function

```
FName UOnsetNRT::GetAnalyzerNRTFactoryName() const
```

AST · строки 229–233

```
231 Объявляет — static const FName FactoryName(TEXT("OnsetNRTFactory"));
232 Возвращает FactoryName
```

<a id="sym-594912"></a>

## __anoncbbcbeed0111::BPFFTSizeEnumToInt

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 11 · function

```
const int32 __anoncbbcbeed0111::BPFFTSizeEnumToInt(EFFTSize InFFTSizeEnum)
```

AST · строки 11–32

```
13 Выбор ветви — switch (InFFTSizeEnum)
15   Ветка EFFTSize::Min
16     Возвращает 64
17   Ветка EFFTSize::Small
18     Возвращает 256
19   Ветка EFFTSize::Medium
20     Возвращает 512
21   Ветка EFFTSize::Large
22     Возвращает 1024
23   Ветка EFFTSize::VeryLarge
24     Возвращает 2048
25   Ветка EFFTSize::Max
26     Возвращает 4096
28   Ветка EFFTSize::DefaultSize
29   Ветка default
30     Возвращает 512
31 Операция — ;
```

<a id="sym-594913"></a>

## __anoncbbcbeed0111::BPSpectrumTypeToSynesthesiaSpectrumType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 35 · function

```
const Audio::ESynesthesiaSpectrumType __anoncbbcbeed0111::BPSpectrumTypeToSynesthesiaSpectrumType(EAudioSpectrumType InSpectrumType)
```

AST · строки 35–49

```
37 Выбор ветви — switch (InSpectrumType)
39   Ветка EAudioSpectrumType::MagnitudeSpectrum
40     Возвращает Audio::ESynesthesiaSpectrumType::MagnitudeSpectrum
42   Ветка EAudioSpectrumType::Decibel
43     Возвращает Audio::ESynesthesiaSpectrumType::Decibel
45   Ветка EAudioSpectrumType::PowerSpectrum
46   Ветка default
47     Возвращает Audio::ESynesthesiaSpectrumType::PowerSpectrum
48 Операция — ;
```

<a id="sym-594914"></a>

## __anoncbbcbeed0111::BPWindowTypeToWindowType

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 52 · function

```
const Audio::EWindowType __anoncbbcbeed0111::BPWindowTypeToWindowType(EFFTWindowType InSpectrumType)
```

AST · строки 52–69

```
54 Выбор ветви — switch (InSpectrumType)
56   Ветка EFFTWindowType::Hamming
57     Возвращает Audio::EWindowType::Hamming
59   Ветка EFFTWindowType::Hann
60     Возвращает Audio::EWindowType::Hann
62   Ветка EFFTWindowType::Blackman
63     Возвращает Audio::EWindowType::Blackman
65   Ветка EFFTWindowType::None
66   Ветка default
67     Возвращает Audio::EWindowType::None
68 Операция — ;
```

<a id="sym-594915"></a>

## USynesthesiaSpectrumAnalysisSettings::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 72 · function

```
TUniquePtr<Audio::IAnalyzerSettings> USynesthesiaSpectrumAnalysisSettings::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 72–82

```
74 Объявляет — TUniquePtr<Audio::FSynesthesiaSpectrumAnalysisSettings> Settings = MakeUnique<Audio::FSynesthesiaSpectrumAnalysisSettings>();
76 Записывает в Settings->AnalysisPeriod значение AnalysisPeriod
77 Записывает в Settings->FFTSize значение BPFFTSizeEnumToInt(FFTSize)
78 Записывает в Settings->SpectrumType значение BPSpectrumTypeToSynesthesiaSpectrumType(SpectrumType)
79 Записывает в Settings->WindowType значение BPWindowTypeToWindowType(WindowType)
80 Записывает в Settings->bDownmixToMono значение bDownmixToMono
81 Возвращает Settings
```

<a id="sym-594916"></a>

## USynesthesiaSpectrumAnalysisSettings::GetAssetActionName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 85 · function

```
FText USynesthesiaSpectrumAnalysisSettings::GetAssetActionName() const
```

AST · строки 85–88

```
87 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AssetSoundSynesthesiaSpectrumSettings", "Synesthesia Real-Time Settings (Spectrum)")
```

<a id="sym-594917"></a>

## USynesthesiaSpectrumAnalysisSettings::GetSupportedClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 90 · function

```
UClass * USynesthesiaSpectrumAnalysisSettings::GetSupportedClass() const
```

Возвращает результат USynesthesiaSpectrumAnalysisSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает USynesthesiaSpectrumAnalysisSettings::StaticClass()
```

<a id="sym-594918"></a>

## USynesthesiaSpectrumAnalyzer::USynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 96 · function

```
USynesthesiaSpectrumAnalyzer::USynesthesiaSpectrumAnalyzer()
```

AST · строки 96–99

```
98 Записывает в Settings значение CreateDefaultSubobject<USynesthesiaSpectrumAnalysisSettings>(TEXT("DefaultSynesthesiaSpectrumSettings"))
```

<a id="sym-594919"></a>

## USynesthesiaSpectrumAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 101 · function

```
TUniquePtr<Audio::IAnalyzerSettings> USynesthesiaSpectrumAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 101–111

```
103 Объявляет — TUniquePtr<Audio::IAnalyzerSettings> AnalyzerSettings;
105 Если (Settings)
107   Записывает в AnalyzerSettings значение Settings->GetSettings(InSampleRate, InNumChannels)
110 Возвращает AnalyzerSettings
```

<a id="sym-594920"></a>

## ConvertToBlueprintResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 113 · function

```
TArray<FSynesthesiaSpectrumResults> ConvertToBlueprintResults(USynesthesiaSpectrumAnalysisSettings * Settings,const TArray<Audio::FSynesthesiaSpectrumEntry> & InSynesthesiaSpectrumArray)
```

AST · строки 113–134

```
115 Объявляет — TArray<FSynesthesiaSpectrumResults> ResultsArray;
117 Перебор — for (const Audio::FSynesthesiaSpectrumEntry& SynesthesiaSpectrumEntry : InSynesthesiaSpectrumArray)
119   Объявляет — FSynesthesiaSpectrumResults NewResults;
121   Записывает в NewResults.SpectrumValues значение SynesthesiaSpectrumEntry.SpectrumValues
122   Записывает в NewResults.TimeSeconds значение SynesthesiaSpectrumEntry.Timestamp
124   Вызывает ResultsArray.Add(NewResults)
128 Вызывает ResultsArray.Sort([](const FSynesthesiaSpectrumResults& A, const FSynesthesiaSpectrumResults& B) { return A.TimeSeconds < B.TimeSeconds; })
133 Возвращает MoveTemp(ResultsArray)
```

<a id="sym-594921"></a>

## ConvertToBlueprintResults::__anoncbbcbeed0202

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 129 · function

```
ConvertToBlueprintResults::__anoncbbcbeed0202(const FSynesthesiaSpectrumResults& A, const FSynesthesiaSpectrumResults& B)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Возвращает A.TimeSeconds < B.TimeSeconds
```

<a id="sym-594922"></a>

## USynesthesiaSpectrumAnalyzer::BroadcastResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 136 · function

```
void USynesthesiaSpectrumAnalyzer::BroadcastResults()
```

AST · строки 136–173

```
138 Объявляет — TUniquePtr<const Audio::FSynesthesiaSpectrumResult> SynesthesiaSpectrumResults = GetResults<Audio::FSynesthesiaSpectrumResult>();
139 Если (!SynesthesiaSpectrumResults.IsValid())
141   Завершает вызов без значения
144 Объявляет — int32 NumChannels = SynesthesiaSpectrumResults->GetNumChannels();
146 Если (NumChannels <= 0)
148   Завершает вызов без значения
151 Объявляет — bool bIsOnSpectrumResultsBound = OnSpectrumResults.IsBound() || OnSpectrumResultsNative.IsBound();
152 Объявляет — bool bIsOnLatestSpectrumResultsBound = OnLatestSpectrumResults.IsBound() || OnLatestSpectrumResultsNative.IsBound();
154 Если (bIsOnSpectrumResultsBound || bIsOnLatestSpectrumResultsBound)
156   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
158     Объявляет — const TArray<Audio::FSynesthesiaSpectrumEntry>& SynesthesiaSpectrumArray = SynesthesiaSpectrumResults->GetChannelSpectrumArray(ChannelIndex);
159     Если (SynesthesiaSpectrumArray.Num() > 0)
162       Объявляет — TArray<FSynesthesiaSpectrumResults> Results = ConvertToBlueprintResults(Settings, SynesthesiaSpectrumArray);
163       Вызывает check(Results.Num() > 0)
165       Вызывает OnSpectrumResults.Broadcast(ChannelIndex, Results)
166       Вызывает OnSpectrumResultsNative.Broadcast(this, ChannelIndex, Results)
168       Вызывает OnLatestSpectrumResults.Broadcast(ChannelIndex, Results[Results.Num() - 1])
169       Вызывает OnLatestSpectrumResultsNative.Broadcast(this, ChannelIndex, Results[Results.Num() - 1])
```

<a id="sym-594923"></a>

## USynesthesiaSpectrumAnalyzer::GetCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 175 · function

```
void USynesthesiaSpectrumAnalyzer::GetCenterFrequencies(const float InSampleRate,TArray<float> & OutCenterFrequencies)
```

AST · строки 175–187

```
177 Объявляет — const int32 NumFrequencies = GetNumCenterFrequencies();
178 Если (NumFrequencies == OutCenterFrequencies.Num())
181   Объявляет — float BinSize = InSampleRate / BPFFTSizeEnumToInt(Settings->FFTSize);
182   Цикл — for (int i = 0; i < NumFrequencies; ++i)
184     Записывает в OutCenterFrequencies[i] значение i * BinSize
```

<a id="sym-594924"></a>

## USynesthesiaSpectrumAnalyzer::GetNumCenterFrequencies

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 189 · function

```
const int32 USynesthesiaSpectrumAnalyzer::GetNumCenterFrequencies() const
```

AST · строки 189–192

```
191 Возвращает BPFFTSizeEnumToInt(Settings->FFTSize) / 2 + 1
```

<a id="sym-594925"></a>

## USynesthesiaSpectrumAnalyzer::GetAnalyzerFactoryName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Private/SynesthesiaSpectrumAnalysis.cpp, строка 194 · function

```
FName USynesthesiaSpectrumAnalyzer::GetAnalyzerFactoryName() const
```

AST · строки 194–198

```
196 Объявляет — static const FName FactoryName(TEXT("SpectrumAnalysisFactory"));
197 Возвращает FactoryName
```

<a id="sym-594926"></a>

## Audio::FAudioSynesthesiaModule::StartupModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Public/AudioSynesthesiaModule.h, строка 19 · prototype

```
UE_API void Audio::FAudioSynesthesiaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594795)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-594927"></a>

## Audio::FAudioSynesthesiaModule::ShutdownModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/Public/AudioSynesthesiaModule.h, строка 20 · prototype

```
UE_API void Audio::FAudioSynesthesiaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0595.md#sym-594796)

<a id="sym-594928"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioSynesthesiaCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-594929"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCoreModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioSynesthesiaCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-594930"></a>

## Audio::FAudioSynesthesiaCoreModule::StartupModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCoreModule.cpp, строка 25 · function

```
void Audio::FAudioSynesthesiaCoreModule::StartupModule()
```

AST · строки 25–41

```
27 Вызывает LLM_SCOPE_BYNAME(TEXT("Audio/AudioAnalysis"))
28 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("SignalProcessing"))
31 Вызывает IModularFeatures::Get().RegisterModularFeature(FLoudnessNRTFactory::GetModularFeatureName(), &LoudnessNRTFactory)
32 Вызывает IModularFeatures::Get().RegisterModularFeature(FLKFSNRTFactory::GetModularFeatureName(), &LKFSNRTFactory)
33 Вызывает IModularFeatures::Get().RegisterModularFeature(FConstantQNRTFactory::GetModularFeatureName(), &ConstantQNRTFactory)
34 Вызывает IModularFeatures::Get().RegisterModularFeature(FOnsetNRTFactory::GetModularFeatureName(), &OnsetNRTFactory)
36 Вызывает IModularFeatures::Get().RegisterModularFeature(FLoudnessFactory::GetModularFeatureName(), &LoudnessFactory)
37 Вызывает IModularFeatures::Get().RegisterModularFeature(FConstantQFactory::GetModularFeatureName(), &ConstantQFactory)
38 Вызывает IModularFeatures::Get().RegisterModularFeature(FMeterFactory::GetModularFeatureName(), &MeterFactory)
39 Вызывает IModularFeatures::Get().RegisterModularFeature(FLKFSFactory::GetModularFeatureName(), &LKFSFactory)
40 Вызывает IModularFeatures::Get().RegisterModularFeature(FSynesthesiaSpectrumAnalysisFactory::GetModularFeatureName(), &SpectralAnalysisFactory)
```

<a id="sym-594931"></a>

## Audio::FAudioSynesthesiaCoreModule::ShutdownModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCoreModule.cpp, строка 43 · function

```
void Audio::FAudioSynesthesiaCoreModule::ShutdownModule()
```

AST · строки 43–57

```
45 Вызывает LLM_SCOPE_BYNAME(TEXT("Audio/AudioAnalysis"))
47 Вызывает IModularFeatures::Get().UnregisterModularFeature(FLoudnessNRTFactory::GetModularFeatureName(), &LoudnessNRTFactory)
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(FLKFSNRTFactory::GetModularFeatureName(), &LKFSNRTFactory)
49 Вызывает IModularFeatures::Get().UnregisterModularFeature(FConstantQNRTFactory::GetModularFeatureName(), &ConstantQNRTFactory)
50 Вызывает IModularFeatures::Get().UnregisterModularFeature(FOnsetNRTFactory::GetModularFeatureName(), &OnsetNRTFactory)
52 Вызывает IModularFeatures::Get().UnregisterModularFeature(FLoudnessFactory::GetModularFeatureName(), &LoudnessFactory)
53 Вызывает IModularFeatures::Get().UnregisterModularFeature(FConstantQFactory::GetModularFeatureName(), &ConstantQFactory)
54 Вызывает IModularFeatures::Get().UnregisterModularFeature(FMeterFactory::GetModularFeatureName(), &MeterFactory)
55 Вызывает IModularFeatures::Get().UnregisterModularFeature(FLKFSFactory::GetModularFeatureName(), &LKFSFactory)
56 Вызывает IModularFeatures::Get().UnregisterModularFeature(FSynesthesiaSpectrumAnalysisFactory::GetModularFeatureName(), &SpectralAnalysisFactory)
```

<a id="sym-594932"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCoreModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(Audio::FAudioSynesthesiaCoreModule,AudioSynesthesiaCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-594933"></a>

## FAudioSynesthesiaCustomVersion::FAudioSynesthesiaCustomVersion

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AudioSynesthesiaCustomVersion.h, строка 24 · prototype

```
FAudioSynesthesiaCustomVersion::FAudioSynesthesiaCustomVersion()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-594934"></a>

## Audio::AutoCorrelationPitchDetectorIntrinsics::PowerScalePeakPickerValue

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AutoCorrelationPitchDetector.cpp, строка 25 · function

```
int32 Audio::AutoCorrelationPitchDetectorIntrinsics::PowerScalePeakPickerValue(float InValue,int32 MinimumValue,int32 MaximumValue)
```

AST · строки 25–41

```
28 Записывает в MinimumValue значение FMath::Max(2, MinimumValue)
29 Записывает в MaximumValue значение FMath::Max(2, MaximumValue)
30 Записывает в InValue значение FMath::Clamp(InValue, 0.f, 1.f)
32 Объявляет — float Power = FMath::Max(SMALL_NUMBER, FMath::Loge(static_cast<float>(MaximumValue)) / FMath::Loge(static_cast<float>(MinimumValue)));
33 Объявляет — float Denom = FMath::Max(SMALL_NUMBER, Power - 1.f);
36 Объявляет — const float Scale = (FMath::Pow(Power, InValue) - 1.f) / Denom;
38 Объявляет — float Range = static_cast<float>(MaximumValue - MinimumValue);
40 Возвращает FMath::Clamp(MinimumValue + FMath::RoundToInt(Range * Scale), MinimumValue, MaximumValue)
```

<a id="sym-594935"></a>

## Audio::FAutoCorrelationPitchDetector::FAutoCorrelationPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AutoCorrelationPitchDetector.cpp, строка 44 · function

```
Audio::FAutoCorrelationPitchDetector::FAutoCorrelationPitchDetector(const FAutoCorrelationPitchDetectorSettings & InSettings,float InSampleRate)
```

AST · строки 44–122

```
45 Инициализирует — : Settings(InSettings) , SampleRate(InSampleRate) , MinAutoCorrBin(0) , MaxAutoCorrBin(0) , WindowCounter(0) , SlidingBuffer(1, 1)
52 Объявляет — using namespace AutoCorrelationPitchDetectorIntrinsics;
54 Если (!ensure(SampleRate > 0.f))
56   Записывает в SampleRate значение 1.f
59 Записывает в Settings.MinimumFrequency значение FMath::Max(Settings.MinimumFrequency, 1.f)
60 Записывает в Settings.MaximumFrequency значение FMath::Max(Settings.MaximumFrequency, 1.f)
63 Объявляет — int32 MinFreqNumSamples = FMath::RoundToInt(3.f * SampleRate / Settings.MinimumFrequency);
64 Записывает в MinFreqNumSamples значение FMath::Max(MinFreqNumSamples, MinimumWindowSize)
66 Если (MinFreqNumSamples > MaximumWindowSize)
68   Вызывает UE_LOGF(LogAudioSynesthesiaCore, Warning, "Pitches at minimum frequency (%f hz) may not be detected due to limit of internal window size", Settings.MinimumFrequency)
69   Записывает в MinFreqNumSamples значение MaximumWindowSize
72 Объявляет — int32 Log2WindowNumSamples = 1;
73 Цикл с условием — while ((1 << Log2WindowNumSamples) < MinFreqNumSamples)
75   Операция — Log2WindowNumSamples++
78 Объявляет — int32 HopNumSamples = FMath::Max(1, FMath::RoundToInt(SampleRate * Settings.AnalysisHopSeconds));
80 Объявляет — int32 WindowNumSamples = 1 << Log2WindowNumSamples;
82 Записывает в SlidingBuffer значение TSlidingBuffer<float>(WindowNumSamples, HopNumSamples)
83 Вызывает WindowBuffer.AddUninitialized(WindowNumSamples)
86 Записывает в MinAutoCorrBin значение FMath::Clamp(FMath::FloorToInt(SampleRate / Settings.MaximumFrequency), 1, WindowNumSamples)
87 Записывает в MaxAutoCorrBin значение FMath::Clamp(FMath::CeilToInt(SampleRate / Settings.MinimumFrequency), 1, WindowNumSamples)
91 Объявляет — float InverseSensitivity = 1.f - Settings.Sensitivity;
92 Объявляет — int32 AutoCorrRange = FMath::Max(PeakPickerMinSize, MaxAutoCorrBin - MinAutoCorrBin);
95 Объявляет — FPeakPickerSettings PeakPickerSettings;
96 Записывает в PeakPickerSettings.NumPreMax значение FMath::Max(1, PowerScalePeakPickerValue(InverseSensitivity, PeakPickerMinSize, AutoCorrRange / 2))
97 Записывает в PeakPickerSettings.NumPostMax значение PeakPickerSettings.NumPreMax
98 Записывает в PeakPickerSettings.NumPreMean значение FMath::Max(1, PowerScalePeakPickerValue(InverseSensitivity, PeakPickerMinSize, AutoCorrRange))
99 Записывает в PeakPickerSettings.NumPostMean значение PeakPickerSettings.NumPreMean
100 Записывает в PeakPickerSettings.NumWait значение 1
101 Записывает в PeakPickerSettings.MeanDelta значение 0.f
103 Записывает в PeakPicker значение MakeUnique<FPeakPicker>(PeakPickerSettings)
106 Объявляет — FBlockCorrelatorSettings BlockCorrelatorSettings;
108 Записывает в BlockCorrelatorSettings.Log2NumValuesInBlock значение Log2WindowNumSamples
109 Записывает в BlockCorrelatorSettings.WindowType значение EWindowType::Blackman
110 Записывает в BlockCorrelatorSettings.bDoNormalize значение true
112 Записывает в Correlator значение MakeUnique<FBlockCorrelator>(BlockCorrelatorSettings)
114 Если (Correlator.IsValid())
116   Объявляет — int32 AutoCorrNumSamples = Correlator->GetNumOutputValues();
117   Если (AutoCorrNumSamples > 0)
119     Вызывает AutoCorrBuffer.AddUninitialized(AutoCorrNumSamples)
```

<a id="sym-594936"></a>

## Audio::FAutoCorrelationPitchDetector::~FAutoCorrelationPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AutoCorrelationPitchDetector.cpp, строка 124 · function

```
Audio::FAutoCorrelationPitchDetector::~FAutoCorrelationPitchDetector()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-594937"></a>

## Audio::FAutoCorrelationPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AutoCorrelationPitchDetector.cpp, строка 128 · function

```
void Audio::FAutoCorrelationPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

AST · строки 128–201

```
130 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(SlidingBuffer, InMonoAudio, WindowBuffer);
132 Объявляет — const float InverseSampleRate = 1.f / SampleRate;
134 Перебор — for (FAlignedFloatBuffer& AnalysisBuffer : SlidingWindow)
136   Объявляет — int32 SampleCounter = (WindowCounter * SlidingBuffer.GetNumHopSamples()) + SlidingBuffer.GetNumWindowSamples() / 2;
137   Объявляет — const float Timestamp = SampleCounter * InverseSampleRate;
139   Обновляет WindowCounter операцией += с 1
141   Если (!Correlator.IsValid())
143     Переходит к следующей итерации — continue;
146   Вызывает Correlator->AutoCorrelate(AnalysisBuffer, AutoCorrBuffer)
149   Вызывает PeakIndices.Reset()
150   Объявляет — int32 MaxBin = 0;
152   Если (AutoCorrBuffer.Num() > MinAutoCorrBin)
154     Объявляет — float Energy = FMath::Max(SMALL_NUMBER, AutoCorrBuffer[0]);
156     Записывает в MaxBin значение FMath::Min(AutoCorrBuffer.Num() - MinAutoCorrBin - 1, MaxAutoCorrBin - MinAutoCorrBin)
157     Если (MaxBin < 1)
159       Переходит к следующей итерации — continue;
162     Объявляет — TArrayView<float> AutoCorrView(&AutoCorrBuffer.GetData()[MinAutoCorrBin], MaxBin + 1);
163     Вызывает PeakPicker->PickPeaks(AutoCorrView, PeakIndices)
165     Перебор — for (int32 Index : PeakIndices)
167       Если (Index > MaxBin)
169         Переходит к следующей итерации — continue;
172       Объявляет — float PeakLocOffset = 0.f;
173       Объявляет — float PeakLocMaximum = 0.f;
175       Объявляет — const float* AutoCorrViewData = AutoCorrView.GetData();
179       Если (QuadraticPeakInterpolation(&AutoCorrViewData[Index - 1], PeakLocOffset, PeakLocMaximum))
182         Объявляет — float PeakLoc = static_cast<float>(Index + MinAutoCorrBin) + PeakLocOffset;
184         Если (PeakLoc < 2.f)
187           Переходит к следующей итерации — continue;
190         Объявляет — FPitchInfo Info;
192         Записывает в Info.Frequency значение SampleRate / PeakLoc
193         Записывает в Info.Strength значение FMath::Clamp(PeakLocMaximum / Energy, 0.0f, 1.f)
194         Записывает в Info.Timestamp значение Timestamp
196         Вызывает OutPitches.Add(MoveTemp(Info))
```

<a id="sym-594938"></a>

## Audio::FAutoCorrelationPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/AutoCorrelationPitchDetector.cpp, строка 203 · function

```
void Audio::FAutoCorrelationPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

AST · строки 203–207

```
205 Вызывает SlidingBuffer.Reset()
206 Записывает в WindowCounter значение 0
```

<a id="sym-594939"></a>

## Audio::FConstantQAnalyzer::FConstantQAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQAnalyzer.cpp, строка 9 · function

```
Audio::FConstantQAnalyzer::FConstantQAnalyzer(const FConstantQAnalyzerSettings & InSettings,const float InSampleRate)
```

AST · строки 9–43

```
10 Инициализирует — : Settings(InSettings) , SampleRate(InSampleRate) , ActualFFTSize(0) , NumUsefulFFTBins(0) , Window(Settings.WindowType, Settings.FFTSize, 1, false)
17 Вызывает check(Settings.FFTSize >= 8)
18 Вызывает check(SampleRate > 0.f)
21 Объявляет — FFFTSettings FFTSettings;
22 Записывает в FFTSettings.Log2Size значение CeilLog2(Settings.FFTSize)
23 Записывает в FFTSettings.bArrays128BitAligned значение true
24 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
26 Записывает в ActualFFTSize значение 1 << FFTSettings.Log2Size
27 Записывает в NumUsefulFFTBins значение (ActualFFTSize / 2) + 1
29 Вызывает checkf(FFFTFactory::AreFFTSettingsSupported(FFTSettings), TEXT("No fft algorithm supports fft settings."))
30 Записывает в FFT значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
33 Записывает в CQTTransform значение NewPseudoConstantQKernelTransform(Settings, ActualFFTSize, SampleRate)
35 Если (FFT.IsValid())
38   Вызывает WindowedSamples.AddZeroed(FFT->NumInputFloats())
40   Вызывает ComplexSpectrum.AddUninitialized(FFT->NumOutputFloats())
41   Вызывает RealSpectrum.AddUninitialized(ComplexSpectrum.Num() / 2)
```

<a id="sym-594940"></a>

## Audio::FConstantQAnalyzer::CalculateCQT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQAnalyzer.cpp, строка 45 · function

```
void Audio::FConstantQAnalyzer::CalculateCQT(const float * InSamples,TArray<float> & OutCQT)
```

AST · строки 45–95

```
48 Вызывает FMemory::Memcpy(WindowedSamples.GetData(), InSamples, sizeof(float) * Settings.FFTSize)
49 Вызывает Window.ApplyToBuffer(WindowedSamples.GetData())
51 Если (FFT.IsValid())
53   Вызывает FFT->ForwardRealToComplex(WindowedSamples.GetData(), ComplexSpectrum.GetData())
55   Вызывает ArrayComplexToPower(ComplexSpectrum, RealSpectrum)
57   Вызывает ScalePowerSpectrumInPlace(ActualFFTSize, FFT->ForwardScaling(), EFFTScaling::None, RealSpectrum)
59   Если (ESpectrumType::MagnitudeSpectrum == Settings.SpectrumType)
62     Вызывает ArraySqrtInPlace(RealSpectrum)
64   Иначе
68     Вызывает check(ESpectrumType::PowerSpectrum == Settings.SpectrumType)
72   Вызывает CQTTransform->TransformArray(RealSpectrum, OutCQT)
75   Если (EConstantQScaling::Decibel == Settings.Scaling)
78     Выбор ветви — switch (Settings.SpectrumType)
80       Ветка ESpectrumType::MagnitudeSpectrum
81         Вызывает ArrayMagnitudeToDecibelInPlace(OutCQT, -90.f)
82         Выходит из ближайшего цикла или switch — break;
84       Ветка ESpectrumType::PowerSpectrum
85         Вызывает ArrayPowerToDecibelInPlace(OutCQT, -90.f)
86         Выходит из ближайшего цикла или switch — break;
88       Ветка default
89         Вызывает check(false)
91         Вызывает ArrayPowerToDecibelInPlace(OutCQT, -90.f)
```

<a id="sym-594941"></a>

## Audio::FConstantQAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQAnalyzer.cpp, строка 97 · function

```
const FConstantQAnalyzerSettings & Audio::FConstantQAnalyzer::GetSettings() const
```

Границы Ctags · строки 97–100

```
99 Возвращает Settings
```

<a id="sym-594942"></a>

## Audio::FConstantQResult::AddFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 9 · function

```
void Audio::FConstantQResult::AddFrame(const int32 InChannelIndex,const float InTimestamp,TArrayView<const float> InSpectrum)
```

AST · строки 9–13

```
11 Объявляет — TArray<FConstantQFrame>& FrameArray = ChannelCQTFrames.FindOrAdd(InChannelIndex);
12 Вызывает FrameArray.Emplace(InChannelIndex, InTimestamp, InSpectrum)
```

<a id="sym-594943"></a>

## Audio::FConstantQResult::GetFramesForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 15 · function

```
const TArray<FConstantQFrame> & Audio::FConstantQResult::GetFramesForChannel(const int32 InChannelIndex) const
```

Возвращает результат индексирования ChannelCQTFrames значением InChannelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelCQTFrames.

Границы Ctags · строки 15–18

```
17 Возвращает ChannelCQTFrames[InChannelIndex]
```

<a id="sym-594944"></a>

## Audio::FConstantQResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 20 · function

```
int32 Audio::FConstantQResult::GetNumChannels() const
```

Возвращает результат ChannelCQTFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает ChannelCQTFrames.Num()
```

<a id="sym-594945"></a>

## Audio::FConstantQWorker::FConstantQWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 26 · function

```
Audio::FConstantQWorker::FConstantQWorker(const FAnalyzerParameters & InParams,const FConstantQSettings & InAnalyzerSettings)
```

AST · строки 26–54

```
27 Инициализирует — : NumChannels(InParams.NumChannels) , SampleRate(InParams.SampleRate) , NumWindowFrames(InAnalyzerSettings.FFTSize) , NumWindowSamples(InAnalyzerSettings.FFTSize * InParams.NumChannels) , bDownmixToMono(InAnalyzerSettings.bDownmixToMono)
33 Вызывает check(InParams.NumChannels > 0)
34 Вызывает check(InParams.SampleRate > 0.f)
36 Вызывает ensure(InAnalyzerSettings.AnalysisPeriodInSeconds > 0.f)
37 Вызывает ensure(FMath::IsPowerOfTwo(InAnalyzerSettings.FFTSize))
40 Записывает в NumHopFrames значение FMath::Max(1, FMath::RoundToInt(InAnalyzerSettings.AnalysisPeriodInSeconds * InParams.SampleRate))
41 Записывает в NumHopSamples значение NumHopFrames * NumChannels
43 Если (bDownmixToMono)
45   Вызывает MonoBuffer.Reset(NumWindowFrames)
46   Вызывает MonoBuffer.AddUninitialized(NumWindowFrames)
48   Записывает в MonoScaling значение 1.f / FMath::Sqrt(static_cast<float>(NumChannels))
51 Записывает в SlidingBuffer значение MakeUnique<TSlidingBuffer<float> >(NumWindowSamples, NumHopSamples)
53 Записывает в ConstantQAnalyzer значение MakeUnique<FConstantQAnalyzer>(InAnalyzerSettings, SampleRate)
```

<a id="sym-594946"></a>

## Audio::FConstantQWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 56 · function

```
void Audio::FConstantQWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

AST · строки 56–61

```
58 Объявляет — const bool bDoFlush = false;
60 Вызывает AnalyzeMultichannel(InAudio, OutResult, bDoFlush)
```

<a id="sym-594947"></a>

## Audio::FConstantQWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 63 · function

```
void Audio::FConstantQWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerResult * OutResult,const bool bDoFlush)
```

AST · строки 63–107

```
66 Объявляет — FConstantQResult* ConstantQResult = static_cast<FConstantQResult*>(OutResult);
68 Вызывает check(nullptr != ConstantQResult)
70 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(*SlidingBuffer, InAudio, HopBuffer, bDoFlush);
72 Если (bDownmixToMono)
74   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
76     Вызывает FMemory::Memset(MonoBuffer.GetData(), 0, sizeof(float) * NumWindowFrames)
79     Объявляет — TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator> DeinterleaveView(Window, ChannelBuffer, NumChannels);
80     Перебор — for(auto Channel : DeinterleaveView)
82       Вызывает ArrayMixIn(Channel.Values, MonoBuffer)
86     Вызывает ArrayMultiplyByConstantInPlace(MonoBuffer, 1.f / FMath::Sqrt(static_cast<float>(NumChannels)))
88     Вызывает AnalyzeWindow(MonoBuffer, 0, *ConstantQResult)
90     Операция — NumBuffers++
93 Иначе
96   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
99     Перебор — for (const TDeinterleaveView<float>::TChannel<FAudioBufferAlignedAllocator> Channel : TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator>(Window, ChannelBuffer, NumChannels))
101       Вызывает AnalyzeWindow(Channel.Values, Channel.ChannelIndex, *ConstantQResult)
104     Операция — NumBuffers++
```

<a id="sym-594948"></a>

## Audio::FConstantQWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 109 · function

```
void Audio::FConstantQWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,const int32 InChannelIndex,FConstantQResult & OutResult)
```

AST · строки 109–118

```
112 Вызывает ConstantQAnalyzer->CalculateCQT(InWindow.GetData(), CQTSpectrum)
115 Объявляет — const float Timestamp = ((NumBuffers * NumHopFrames) + (0.5f * ConstantQAnalyzer->GetSettings().FFTSize)) / SampleRate;
117 Вызывает OutResult.AddFrame(InChannelIndex, Timestamp, CQTSpectrum)
```

<a id="sym-594949"></a>

## Audio::FConstantQFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 121 · function

```
FName Audio::FConstantQFactory::GetName() const
```

AST · строки 121–125

```
123 Объявляет — static FName FactoryName(TEXT("ConstantQFactory"));
124 Возвращает FactoryName
```

<a id="sym-594950"></a>

## Audio::FConstantQFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 128 · function

```
FString Audio::FConstantQFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Real-Time Constant Q Analyzer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает TEXT("Real-Time Constant Q Analyzer")
```

<a id="sym-594951"></a>

## Audio::FConstantQFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 134 · function

```
TUniquePtr<IAnalyzerResult> Audio::FConstantQFactory::NewResult() const
```

AST · строки 134–137

```
136 Возвращает MakeUnique<FConstantQResult>()
```

<a id="sym-594952"></a>

## Audio::FConstantQFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQFactory.cpp, строка 140 · function

```
TUniquePtr<IAnalyzerWorker> Audio::FConstantQFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

AST · строки 140–147

```
142 Объявляет — const FConstantQSettings* ConstantQSettings = static_cast<const FConstantQSettings*>(InSettings);
144 Вызывает check(nullptr != ConstantQSettings)
146 Возвращает MakeUnique<FConstantQWorker>(InParams, *ConstantQSettings)
```

<a id="sym-594953"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 15 · function

```
FArchive & Audio::operator <<(FArchive & Ar,FConstantQFrame & Frame)
```

Границы Ctags · строки 15–24

```
17 Вызывает Ar.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
19 Операция — Ar << Frame.Channel
20 Операция — Ar << Frame.Timestamp
21 Операция — Ar << Frame.Spectrum
23 Возвращает Ar
```

<a id="sym-594954"></a>

## Audio::FConstantQNRTResult::FConstantQNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 26 · function

```
Audio::FConstantQNRTResult::FConstantQNRTResult()
```

AST · строки 26–29

```
27 Инициализирует — : DurationInSeconds(0.f) , bIsSortedChronologically(false)
29 Пустое тело функции.
```

<a id="sym-594955"></a>

## Audio::FConstantQNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 31 · function

```
void Audio::FConstantQNRTResult::Serialize(FArchive & Archive)
```

AST · строки 31–39

```
33 Вызывает Archive.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
35 Операция — Archive << DurationInSeconds
36 Операция — Archive << bIsSortedChronologically
37 Операция — Archive << ChannelCQTFrames
38 Операция — Archive << ChannelCQTIntervals
```

<a id="sym-594956"></a>

## Audio::FConstantQNRTResult::AddFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 41 · function

```
void Audio::FConstantQNRTResult::AddFrame(int32 InChannelIndex,float InTimestamp,TArrayView<const float> InSpectrum)
```

AST · строки 41–53

```
43 Объявляет — TArray<FConstantQFrame>& FrameArray = ChannelCQTFrames.FindOrAdd(InChannelIndex);
44 Вызывает FrameArray.Emplace(InChannelIndex, InTimestamp, InSpectrum)
46 Объявляет — FFloatInterval& Interval = ChannelCQTIntervals.FindOrAdd(InChannelIndex);
47 Перебор — for (float Value : InSpectrum)
49   Вызывает Interval.Include(Value)
52 Записывает в bIsSortedChronologically значение false
```

<a id="sym-594957"></a>

## Audio::FConstantQNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 55 · function

```
bool Audio::FConstantQNRTResult::ContainsChannel(int32 InChannelIndex) const
```

Возвращает результат ChannelCQTFrames.Contains с аргументами InChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ChannelCQTFrames.Contains(InChannelIndex)
```

<a id="sym-594958"></a>

## Audio::FConstantQNRTResult::GetFramesForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 60 · function

```
const TArray<FConstantQFrame> & Audio::FConstantQNRTResult::GetFramesForChannel(int32 InChannelIndex) const
```

Возвращает результат индексирования ChannelCQTFrames значением InChannelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelCQTFrames.

Границы Ctags · строки 60–63

```
62 Возвращает ChannelCQTFrames[InChannelIndex]
```

<a id="sym-594959"></a>

## Audio::FConstantQNRTResult::GetChannelConstantQInterval

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 65 · function

```
FFloatInterval Audio::FConstantQNRTResult::GetChannelConstantQInterval(int32 InChannelIdx) const
```

Возвращает результат индексирования ChannelCQTIntervals значением InChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelCQTIntervals.

AST · строки 65–68

```
67 Возвращает ChannelCQTIntervals[InChannelIdx]
```

<a id="sym-594960"></a>

## Audio::FConstantQNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 70 · function

```
void Audio::FConstantQNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

Передаёт управление ChannelCQTFrames.GetKeys с аргументами OutChannels. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ChannelCQTFrames.GetKeys(OutChannels)
```

<a id="sym-594961"></a>

## Audio::FConstantQNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 75 · function

```
float Audio::FConstantQNRTResult::GetDurationInSeconds() const
```

AST · строки 75–78

```
77 Возвращает DurationInSeconds
```

<a id="sym-594962"></a>

## Audio::FConstantQNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 80 · function

```
void Audio::FConstantQNRTResult::SetDurationInSeconds(float InDuration)
```

Выполняет присваивание DurationInSeconds из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в DurationInSeconds значение InDuration
```

<a id="sym-594963"></a>

## Audio::FConstantQNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 87 · function

```
bool Audio::FConstantQNRTResult::IsSortedChronologically() const
```

AST · строки 87–90

```
89 Возвращает bIsSortedChronologically
```

<a id="sym-594964"></a>

## Audio::FConstantQNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 95 · function

```
void Audio::FConstantQNRTResult::SortChronologically()
```

AST · строки 95–103

```
97 Перебор — for (auto& KeyValue : ChannelCQTFrames)
99   Вызывает KeyValue.Value.Sort([](const FConstantQFrame& A, const FConstantQFrame& B) { return A.Timestamp < B.Timestamp; })
102 Записывает в bIsSortedChronologically значение true
```

<a id="sym-594965"></a>

## Audio::FConstantQNRTResult::SortChronologically::__anonaf15a7f60102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 99 · function

```
Audio::FConstantQNRTResult::SortChronologically::__anonaf15a7f60102(const FConstantQFrame& A, const FConstantQFrame& B)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-594966"></a>

## Audio::FConstantQNRTWorker::FConstantQNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 109 · function

```
Audio::FConstantQNRTWorker::FConstantQNRTWorker(const FAnalyzerNRTParameters & InParams,const FConstantQNRTSettings & InAnalyzerSettings)
```

AST · строки 109–142

```
110 Инициализирует — : NumFrames(0) , NumChannels(InParams.NumChannels) , NumBuffers(0) , SampleRate(InParams.SampleRate) , NumHopFrames(0) , NumHopSamples(0) , NumWindowFrames(InAnalyzerSettings.FFTSize) , NumWindowSamples(InAnalyzerSettings.FFTSize * InParams.NumChannels) , MonoScaling(1.f) , bDownmixToMono(InAnalyzerSettings.bDownmixToMono)
121 Вызывает check(InParams.NumChannels > 0)
122 Вызывает check(InParams.SampleRate > 0.f)
124 Вызывает check(InAnalyzerSettings.AnalysisPeriod > 0.f)
125 Вызывает check(FMath::IsPowerOfTwo(InAnalyzerSettings.FFTSize))
128 Записывает в NumHopFrames значение FMath::Max(1, FMath::RoundToInt(InAnalyzerSettings.AnalysisPeriod * InParams.SampleRate))
129 Записывает в NumHopSamples значение NumHopFrames * NumChannels
131 Если (bDownmixToMono)
133   Вызывает MonoBuffer.Reset(NumWindowFrames)
134   Вызывает MonoBuffer.AddUninitialized(NumWindowFrames)
136   Записывает в MonoScaling значение 1.f / FMath::Sqrt(static_cast<float>(NumChannels))
139 Записывает в SlidingBuffer значение MakeUnique<TSlidingBuffer<float> >(NumWindowSamples, NumHopSamples)
141 Записывает в ConstantQAnalyzer значение MakeUnique<FConstantQAnalyzer>(InAnalyzerSettings, SampleRate)
```

<a id="sym-594967"></a>

## Audio::FConstantQNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 145 · function

```
void Audio::FConstantQNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

AST · строки 145–150

```
147 Объявляет — bool bDoFlush = false;
149 Вызывает AnalyzeMultichannel(InAudio, OutResult, bDoFlush)
```

<a id="sym-594968"></a>

## Audio::FConstantQNRTWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 152 · function

```
void Audio::FConstantQNRTWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult,bool bDoFlush)
```

AST · строки 152–198

```
154 Обновляет NumFrames операцией += с InAudio.Num() / NumChannels
157 Объявляет — FConstantQNRTResult* ConstantQResult = static_cast<FConstantQNRTResult*>(OutResult);
159 Вызывает check(nullptr != ConstantQResult)
161 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(*SlidingBuffer, InAudio, HopBuffer, bDoFlush);
163 Если (bDownmixToMono)
165   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
167     Вызывает FMemory::Memset(MonoBuffer.GetData(), 0, sizeof(float) * NumWindowFrames)
170     Объявляет — TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator> DeinterleaveView(Window, ChannelBuffer, NumChannels);
171     Перебор — for(auto Channel : DeinterleaveView)
173       Вызывает ArrayMixIn(Channel.Values, MonoBuffer)
177     Вызывает ArrayMultiplyByConstantInPlace(MonoBuffer, 1.f / FMath::Sqrt(static_cast<float>(NumChannels)))
179     Вызывает AnalyzeWindow(MonoBuffer, 0, *ConstantQResult)
181     Операция — NumBuffers++
184 Иначе
187   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
190     Перебор — for(const TDeinterleaveView<float>::TChannel<FAudioBufferAlignedAllocator> Channel : TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator>(Window, ChannelBuffer, NumChannels))
192       Вызывает AnalyzeWindow(Channel.Values, Channel.ChannelIndex, *ConstantQResult)
195     Операция — NumBuffers++
```

<a id="sym-594969"></a>

## Audio::FConstantQNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 201 · function

```
void Audio::FConstantQNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

AST · строки 201–230

```
203 Объявляет — FAlignedFloatBuffer EmptyArray;
204 Объявляет — bool bDoFlush = true;
206 Вызывает AnalyzeMultichannel(EmptyArray, OutResult, bDoFlush)
209 Объявляет — FConstantQNRTResult* ConstantQResult = static_cast<FConstantQNRTResult*>(OutResult);
211 Вызывает check(nullptr != ConstantQResult)
214 Если (nullptr != OutResult)
216   Вызывает check(SampleRate > 0.f)
218   Объявляет — float DurationInSeconds = static_cast<float>(NumFrames) / SampleRate;
220   Вызывает ConstantQResult->SetDurationInSeconds(DurationInSeconds)
222   Вызывает ConstantQResult->SortChronologically()
226 Записывает в NumBuffers значение 0
227 Записывает в NumFrames значение 0
229 Вызывает SlidingBuffer.Reset()
```

<a id="sym-594970"></a>

## Audio::FConstantQNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 232 · function

```
void Audio::FConstantQNRTWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,int32 InChannelIndex,FConstantQNRTResult & OutResult)
```

AST · строки 232–241

```
235 Вызывает ConstantQAnalyzer->CalculateCQT(InWindow.GetData(), CQTSpectrum)
238 Объявляет — float Timestamp = ((NumBuffers * NumHopFrames) + (0.5f * ConstantQAnalyzer->GetSettings().FFTSize)) / SampleRate;
240 Вызывает OutResult.AddFrame(InChannelIndex, Timestamp, CQTSpectrum)
```

<a id="sym-594971"></a>

## Audio::FConstantQNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 244 · function

```
FName Audio::FConstantQNRTFactory::GetName() const
```

AST · строки 244–248

```
246 Объявляет — static FName FactoryName(TEXT("ConstantQNRTFactory"));
247 Возвращает FactoryName
```

<a id="sym-594972"></a>

## Audio::FConstantQNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 251 · function

```
FString Audio::FConstantQNRTFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Constant Q Analyzer Non-Real-Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает TEXT("Constant Q Analyzer Non-Real-Time")
```

<a id="sym-594973"></a>

## Audio::FConstantQNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 257 · function

```
TUniquePtr<IAnalyzerNRTResult> Audio::FConstantQNRTFactory::NewResult() const
```

AST · строки 257–260

```
259 Возвращает MakeUnique<FConstantQNRTResult>()
```

<a id="sym-594974"></a>

## Audio::FConstantQNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/ConstantQNRTFactory.cpp, строка 263 · function

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FConstantQNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

AST · строки 263–270

```
265 Объявляет — const FConstantQNRTSettings* ConstantQSettings = static_cast<const FConstantQNRTSettings*>(InSettings);
267 Вызывает check(nullptr != ConstantQSettings)
269 Возвращает MakeUnique<FConstantQNRTWorker>(InParams, *ConstantQSettings)
```

<a id="sym-594975"></a>

## Audio::FFTPeakPitchDetectorIntrinsics::PowerScalePeakPickerValue

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 17 · function

```
int32 Audio::FFTPeakPitchDetectorIntrinsics::PowerScalePeakPickerValue(float InValue,int32 MinimumValue,int32 MaximumValue)
```

AST · строки 17–32

```
19 Записывает в MinimumValue значение FMath::Max(2, MinimumValue)
20 Записывает в MaximumValue значение FMath::Max(2, MaximumValue)
21 Записывает в InValue значение FMath::Clamp(InValue, 0.f, 1.f)
23 Объявляет — float Power = FMath::Max(SMALL_NUMBER, FMath::Loge(static_cast<float>(MaximumValue)) / FMath::Loge(static_cast<float>(MinimumValue)));
24 Объявляет — float Denom = FMath::Max(SMALL_NUMBER, Power - 1.f);
27 Объявляет — const float Scale = (FMath::Pow(Power, InValue) - 1.f) / Denom;
29 Объявляет — float Range = static_cast<float>(MaximumValue - MinimumValue);
31 Возвращает FMath::Clamp(MinimumValue + FMath::RoundToInt(Range * Scale), MinimumValue, MaximumValue)
```

<a id="sym-594976"></a>

## Audio::FFFTPeakPitchDetector::FFFTPeakPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 35 · function

```
Audio::FFFTPeakPitchDetector::FFFTPeakPitchDetector(const FFFTPeakPitchDetectorSettings & InSettings,float InSampleRate)
```

AST · строки 35–130

```
36 Инициализирует — : Settings(InSettings) , SampleRate(InSampleRate) , FFTSize(1 << InSettings.Log2FFTSize) , MinFFTBin(1) , MaxFFTBin(1) , FFTScaling(1.f) , WindowCounter(0) , SlidingBuffer(1, 1)
45 Объявляет — using namespace FFTPeakPitchDetectorIntrinsics;
47 Если (!ensure(SampleRate > 0.f))
49   Записывает в SampleRate значение 1.f
52 Объявляет — int32 AnalysisWindowNumSamples = FMath::RoundToInt(Settings.AnalysisWindowSeconds * SampleRate);
53 Объявляет — int32 AnalysisHopNumSamples = FMath::RoundToInt(Settings.AnalysisHopSeconds * SampleRate);
55 Если (AnalysisWindowNumSamples > FFTSize)
57   Вызывает UE_LOGF(LogAudioSynesthesiaCore, Log, "The analysis window size [%d] is being reduced to the FFT size [%d]", AnalysisWindowNumSamples, FFTSize)
58   Записывает в AnalysisWindowNumSamples значение FFTSize
61 Вызывает UE_CLOGF(AnalysisHopNumSamples > AnalysisWindowNumSamples, LogAudioSynesthesiaCore, Log, "Some samples will not be anlayzed because the hop size [%d] is larger than the analysis window [%d]", AnalysisHopNumSamples, AnalysisWindowNumSamples)
63 Записывает в SlidingBuffer значение TSlidingBuffer<float>(AnalysisWindowNumSamples, AnalysisHopNumSamples)
66 Объявляет — FFFTSettings FFTSettings;
67 Записывает в FFTSettings.Log2Size значение Settings.Log2FFTSize
68 Записывает в FFTSettings.bArrays128BitAligned значение true
69 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
71 Записывает в FFTAlgorithm значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
72 Вызывает check(FFTAlgorithm.IsValid())
74 Выбор ветви — switch (FFTAlgorithm->ForwardScaling())
77   Ветка EFFTScaling::MultipliedByFFTSize
78     Записывает в FFTScaling значение 1.f / FFTAlgorithm->Size()
79     Выходит из ближайшего цикла или switch — break;
81   Ветка EFFTScaling::MultipliedBySqrtFFTSize
82     Записывает в FFTScaling значение 1.f / FMath::Sqrt(static_cast<float>(FFTAlgorithm->Size()))
83     Выходит из ближайшего цикла или switch — break;
85   Ветка EFFTScaling::DividedByFFTSize
86     Записывает в FFTScaling значение FFTAlgorithm->Size()
87     Выходит из ближайшего цикла или switch — break;
89   Ветка EFFTScaling::DividedBySqrtFFTSize
90     Записывает в FFTScaling значение FMath::Sqrt(static_cast<float>(FFTAlgorithm->Size()))
91     Выходит из ближайшего цикла или switch — break;
93   Ветка EFFTScaling::None
94   Ветка default
95     Записывает в FFTScaling значение 1.f
96     Выходит из ближайшего цикла или switch — break;
99 Объявляет — float HzPerBin = SampleRate / FFTSize;
100 Записывает в MinFFTBin значение FMath::Max(1, FMath::FloorToInt(Settings.MinimumFrequency / HzPerBin))
101 Записывает в MaxFFTBin значение FMath::Max(1, FMath::CeilToInt(Settings.MaximumFrequency / HzPerBin))
102 Объявляет — int32 FFTRange = MaxFFTBin - MinFFTBin + 1;
105 Объявляет — float InverseSensitivity = 1.f - Settings.Sensitivity;
107 Объявляет — FPeakPickerSettings PeakPickerSettings;
108 Записывает в PeakPickerSettings.NumPreMax значение FMath::Max(1, PowerScalePeakPickerValue(InverseSensitivity, PeakPickerMinSize, FFTRange / 2))
109 Записывает в PeakPickerSettings.NumPostMax значение PeakPickerSettings.NumPreMax
110 Записывает в PeakPickerSettings.NumPreMean значение FMath::Max(1, PowerScalePeakPickerValue(InverseSensitivity, PeakPickerMinSize, FFTRange))
112 Записывает в PeakPickerSettings.NumPostMean значение PeakPickerSettings.NumPreMean
113 Записывает в PeakPickerSettings.NumWait значение 1
114 Записывает в PeakPickerSettings.MeanDelta значение 0.f
116 Записывает в PeakPicker значение MakeUnique<FPeakPicker>(PeakPickerSettings)
119 Если (FFTAlgorithm->NumInputFloats() > 0)
121   Вызывает ZeroPaddedAnalysisBuffer.AddZeroed(FFTAlgorithm->NumInputFloats())
124 Если (FFTAlgorithm->NumOutputFloats() > 0)
126   Вызывает ComplexSpectrumBuffer.AddZeroed(FFTAlgorithm->NumOutputFloats())
128   Вызывает PowerSpectrumBuffer.AddZeroed(FMath::Max(1, FFTAlgorithm->NumOutputFloats() / 2))
```

<a id="sym-594977"></a>

## Audio::FFFTPeakPitchDetector::~FFFTPeakPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 132 · function

```
Audio::FFFTPeakPitchDetector::~FFFTPeakPitchDetector()
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-594978"></a>

## Audio::FFFTPeakPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 136 · function

```
void Audio::FFFTPeakPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

AST · строки 136–205

```
138 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(SlidingBuffer, InMonoAudio, WindowBuffer);
140 Объявляет — const float InverseMultiply = 1.f / SampleRate;
142 Перебор — for (FAlignedFloatBuffer& AnalysisBuffer : SlidingWindow)
144   Объявляет — int32 SampleCounter = (WindowCounter * SlidingBuffer.GetNumHopSamples()) + SlidingBuffer.GetNumWindowSamples() / 2;
145   Объявляет — float Timestamp = SampleCounter * InverseMultiply;
147   Обновляет WindowCounter операцией += с 1
150   Вызывает FMemory::Memcpy(ZeroPaddedAnalysisBuffer.GetData(), AnalysisBuffer.GetData(), AnalysisBuffer.Num() * sizeof(float))
151   Вызывает FFTAlgorithm->ForwardRealToComplex(ZeroPaddedAnalysisBuffer.GetData(), ComplexSpectrumBuffer.GetData())
152   Вызывает ArrayMultiplyByConstantInPlace(ComplexSpectrumBuffer, FFTScaling)
154   Вызывает ArrayComplexToPower(ComplexSpectrumBuffer, PowerSpectrumBuffer)
157   Объявляет — TArray<int32> PeakIndices;
158   Вызывает PeakPicker->PickPeaks(PowerSpectrumBuffer, PeakIndices)
160   Записывает в PeakIndices значение PeakIndices.FilterByPredicate([&](int32 Index){ return (Index >= MinFFTBin) && (Index <= MaxFFTBin); })
165   Перебор — for (int32 Index : PeakIndices)
167     Объявляет — float PeakLocOffset = 0.f;
168     Объявляет — float PeakLocMaximum = 0.f;
170     Объявляет — const float* PowerSpectrumData = PowerSpectrumBuffer.GetData();
174     Если (QuadraticPeakInterpolation(&PowerSpectrumData[Index - 1], PeakLocOffset, PeakLocMaximum))
176       Объявляет — FPitchInfo Info;
178       Записывает в Info.Frequency значение (static_cast<float>(Index) + PeakLocOffset) * SampleRate / static_cast<float>(FFTAlgorithm->Size())
179       Записывает в Info.Strength значение PeakLocMaximum
180       Записывает в Info.Timestamp значение Timestamp
182       Вызывает OutPitches.Add(MoveTemp(Info))
187   Если (PowerSpectrumBuffer.Num() > 0)
191     Вызывает PowerSpectrumBuffer.Sort()
193     Объявляет — float MedianValue = FMath::Max(SMALL_NUMBER, PowerSpectrumBuffer[PowerSpectrumBuffer.Num() / 2]);
195     Перебор — for (FPitchInfo& Info : OutPitches)
197       Объявляет — float DecibelAboveMedian = 10.f * FMath::LogX(10.f, FMath::Max(Info.Strength / MedianValue, SMALL_NUMBER));
199       Записывает в Info.Strength значение FMath::Clamp(DecibelAboveMedian / Settings.MaxStrengthSNRDecibels, 0.0f, 1.f)
```

<a id="sym-594979"></a>

## Audio::FFFTPeakPitchDetector::DetectPitches::__anone9f090220102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 160 · function

```
Audio::FFFTPeakPitchDetector::DetectPitches::__anone9f090220102(int32 Index)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [&]
161 Возвращает (Index >= MinFFTBin) && (Index <= MaxFFTBin)
```

<a id="sym-594980"></a>

## Audio::FFFTPeakPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/FFTPeakPitchDetector.cpp, строка 207 · function

```
void Audio::FFFTPeakPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

AST · строки 207–211

```
209 Вызывает SlidingBuffer.Reset()
210 Записывает в WindowCounter значение 0
```

<a id="sym-594981"></a>

## Audio::LKFSFactoryPrivate::MakeLKFSAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 11 · function

```
FLKFSAnalyzer Audio::LKFSFactoryPrivate::MakeLKFSAnalyzer(const FAnalyzerParameters & InParams,const FLKFSSettings & InAnalyzerSettings)
```

AST · строки 11–26

```
13 Объявляет — const FLKFSAnalyzerSettings LKFSAnalyzerSettings { .LoudnessAnalyzerSettings = InAnalyzerSettings.LoudnessAnalyzerSettings, .AnalysisPeriod = InAnalyzerSettings.AnalysisPeriod, .AnalysisWindowDuration = InAnalyzerSettings.AnalysisWindowDuration, .ShortTermLoudnessDuration = InAnalyzerSettings.ShortTermLoudnessDuration, .IntegratedLoudnessAnalysisPeriod = InAnalyzerSettings.IntegratedLoudnessAnalysisPeriod, .IntegratedLoudnessDuration = InAnalyzerSettings.IntegratedLoudnessDuration, .bCalculatePerChannelLoudnessRange = InAnalyzerSettings.bCalculatePerChannelLoudnessRange, .bCalculateOverallLoudnessRange = InAnalyzerSettings.bCalculateOverallLoudnessRange };
25 Возвращает FLKFSAnalyzer(InParams.NumChannels, static_cast<float>(InParams.SampleRate), LKFSAnalyzerSettings)
```

<a id="sym-594982"></a>

## Audio::FLKFSAnalyzerResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 33 · function

```
int32 Audio::FLKFSAnalyzerResult::GetNumChannels() const
```

AST · строки 33–41

```
35 Объявляет — int32 Num = ChannelResults.Num();
36 Если (Num > 0)
38   Возвращает Num - 1
40 Возвращает 0
```

<a id="sym-594983"></a>

## Audio::FLKFSAnalyzerResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 43 · function

```
void Audio::FLKFSAnalyzerResult::Add(FLKFSResults InDatum)
```

AST · строки 43–47

```
45 Объявляет — TArray<FLKFSResults>& ChannelData = ChannelResults.FindOrAdd(InDatum.Channel);
46 Вызывает ChannelData.Add(MoveTemp(InDatum))
```

<a id="sym-594984"></a>

## Audio::FLKFSAnalyzerResult::GetChannelLoudnessResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 49 · function

```
const TArray<FLKFSResults> & Audio::FLKFSAnalyzerResult::GetChannelLoudnessResults(int32 ChannelIdx) const
```

Границы Ctags · строки 49–60

```
51 Если (const TArray<FLKFSResults>* ChannelData = ChannelResults.Find(ChannelIdx))
53   Возвращает *ChannelData
55 Иначе
57   Объявляет — static const TArray<FLKFSResults> EmptyArray;
58   Возвращает EmptyArray
```

<a id="sym-594985"></a>

## Audio::FLKFSAnalyzerResult::GetLoudnessResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 62 · function

```
const TArray<FLKFSResults> & Audio::FLKFSAnalyzerResult::GetLoudnessResults() const
```

Возвращает результат GetChannelLoudnessResults с аргументами ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает GetChannelLoudnessResults(ChannelIndexOverall)
```

<a id="sym-594986"></a>

## Audio::FLKFSWorker::FLKFSWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 71 · function

```
Audio::FLKFSWorker::FLKFSWorker(const FAnalyzerParameters & InParams,const FLKFSSettings & InAnalyzerSettings)
```

AST · строки 71–75

```
72 Инициализирует — : NumChannels(InParams.NumChannels) , LKFSAnalyzer(LKFSFactoryPrivate::MakeLKFSAnalyzer(InParams, InAnalyzerSettings))
74 Пустое тело функции.
```

<a id="sym-594987"></a>

## Audio::FLKFSWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 77 · function

```
void Audio::FLKFSWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

AST · строки 77–122

```
80 Объявляет — FLKFSAnalyzerResult* LoudnessResult = static_cast<FLKFSAnalyzerResult*>(OutResult);
81 Вызывает check(LoudnessResult != nullptr)
83 Объявляет — FLKFSAnalyzerResults LKFSAnalyzerResults;
84 Вызывает LKFSAnalyzer.Analyze(InAudio, LKFSAnalyzerResults)
87 Цикл — for (int32 Index = 0; Index < NumChannels; ++Index)
89   Перебор — for (const FLKFSResult& ChannelLoudnessResult : LKFSAnalyzerResults.GetChannelLoudnessResults(Index))
91     Вызывает LoudnessResult->Add( { .Channel = ChannelLoudnessResult.Channel, .Timestamp = ChannelLoudnessResult.Timestamp, .Energy = ChannelLoudnessResult.Energy, .Loudness = ChannelLoudnessResult.Loudness, .ShortTermLoudness = ChannelLoudnessResult.ShortTermLoudness, .IntegratedLoudness = ChannelLoudnessResult.IntegratedLoudness, .GatedLoudness = ChannelLoudnessResult.GatedLoudness, .LoudnessRange = ChannelLoudnessResult.LoudnessRange } )
107 Перебор — for (const FLKFSResult& OverallLoudnessResult : LKFSAnalyzerResults.GetLoudnessResults())
109   Вызывает LoudnessResult->Add( { .Channel = OverallLoudnessResult.Channel, .Timestamp = OverallLoudnessResult.Timestamp, .Energy = OverallLoudnessResult.Energy, .Loudness = OverallLoudnessResult.Loudness, .ShortTermLoudness = OverallLoudnessResult.ShortTermLoudness, .IntegratedLoudness = OverallLoudnessResult.IntegratedLoudness, .GatedLoudness = OverallLoudnessResult.GatedLoudness, .LoudnessRange = OverallLoudnessResult.LoudnessRange } )
```

<a id="sym-594988"></a>

## Audio::FLKFSFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 124 · function

```
FName Audio::FLKFSFactory::GetName() const
```

AST · строки 124–128

```
126 Объявляет — static FName FactoryName(TEXT("LKFSFactory"));
127 Возвращает FactoryName
```

<a id="sym-594989"></a>

## Audio::FLKFSFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 130 · function

```
FString Audio::FLKFSFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "LKFS Analyzer Real-Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает TEXT("LKFS Analyzer Real-Time")
```

<a id="sym-594990"></a>

## Audio::FLKFSFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 135 · function

```
TUniquePtr<IAnalyzerResult> Audio::FLKFSFactory::NewResult() const
```

AST · строки 135–139

```
137 Объявляет — TUniquePtr<FLKFSAnalyzerResult> Result = MakeUnique<FLKFSAnalyzerResult>();
138 Возвращает Result
```

<a id="sym-594991"></a>

## Audio::FLKFSFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSFactory.cpp, строка 141 · function

```
TUniquePtr<IAnalyzerWorker> Audio::FLKFSFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

AST · строки 141–148

```
143 Объявляет — const FLKFSSettings* LoudnessSettings = static_cast<const FLKFSSettings*>(InSettings);
145 Вызывает check(nullptr != LoudnessSettings)
147 Возвращает MakeUnique<FLKFSWorker>(InParams, *LoudnessSettings)
```

<a id="sym-594992"></a>

## Audio::LKFSNRTFactoryPrivate::CalculateGatedLoudnessPass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 16 · function

```
float Audio::LKFSNRTFactoryPrivate::CalculateGatedLoudnessPass(TArrayView<const FLKFSNRTResults> InLoudnessData,float InLoudnessThreshold)
```

AST · строки 16–42

```
19 Объявляет — double AccumEnergy = 0.f;
20 Объявляет — int32 AccumNum = 0;
22 Перебор — for (const FLKFSNRTResults& Datum : InLoudnessData)
24   Если (Datum.Loudness > InLoudnessThreshold)
26     Обновляет AccumEnergy операцией += с Datum.Energy
27     Операция — AccumNum++
31 Если (AccumNum > 0)
33   Объявляет — float AverageEnergy = (float)(AccumEnergy / (double)AccumNum);
34   Возвращает FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(AverageEnergy)
36 Иначе
40   Возвращает InLoudnessThreshold
```

<a id="sym-594993"></a>

## Audio::LKFSNRTFactoryPrivate::CalculateGatedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 44 · function

```
float Audio::LKFSNRTFactoryPrivate::CalculateGatedLoudness(TArrayView<const FLKFSNRTResults> InLoudnessData)
```

AST · строки 44–60

```
46 Если (InLoudnessData.Num() < 1)
48   Возвращает FLKFSNRTAggregateStats::InvalidLoudness
48   Операция — ;
55 Объявляет — constexpr float InitLoudnessThreshold = -70.f;
57 Объявляет — const float GatedLoudnessPass1 = CalculateGatedLoudnessPass(InLoudnessData, InitLoudnessThreshold);
58 Объявляет — const float NewThreshold = GatedLoudnessPass1 - 10.f;
59 Возвращает CalculateGatedLoudnessPass(InLoudnessData, NewThreshold)
```

<a id="sym-594994"></a>

## Audio::LKFSNRTFactoryPrivate::CalculateShortTermAndIntegratedLoudness

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 62 · function

```
void Audio::LKFSNRTFactoryPrivate::CalculateShortTermAndIntegratedLoudness(float InShortTermLoudnessDuration,TArrayView<FLKFSNRTResults> InOutSortedLoudnessData,FLKFSNRTAggregateStats & InOutStats)
```

AST · строки 62–116

```
64 Вызывает check(InShortTermLoudnessDuration > 0.f)
65 Вызывает checkSlow(Algo::IsSortedBy(InOutSortedLoudnessData, [](const FLKFSNRTResults& InDatum) { return InDatum.Timestamp; }))
67 Если (InOutSortedLoudnessData.Num() < 1)
69   Записывает в InOutStats.IntegratedLoudness значение FLKFSNRTAggregateStats::InvalidLoudness
70   Завершает вызов без значения
79 Объявляет — double HeadAccumEnergy = 0;
80 Объявляет — double ShortTermTailAccumEnergy = 0;
81 Объявляет — const float FirstTimestamp = InOutSortedLoudnessData[0].Timestamp;
82 Объявляет — double ShortTermLoudnessNum = 0;
84 Объявляет — const FLKFSNRTResults* ShortTermLoudnessDatumBegin = &InOutSortedLoudnessData[0];
86 Цикл — for (int32 Index = 0; Index < InOutSortedLoudnessData.Num(); Index++)
88   Объявляет — FLKFSNRTResults& LoudnessDatum = InOutSortedLoudnessData[Index];
90   Обновляет HeadAccumEnergy операцией += с LoudnessDatum.Energy
93   Объявляет — float MinTimestamp = LoudnessDatum.Timestamp - InShortTermLoudnessDuration;
94   Если (MinTimestamp < FirstTimestamp)
98     Записывает в ShortTermLoudnessNum значение (float)(Index + 1)
100   Иначе
102     Обновляет ShortTermTailAccumEnergy операцией += с ShortTermLoudnessDatumBegin->Energy
103     Операция — ShortTermLoudnessDatumBegin++
106   Вызывает checkf((LoudnessDatum.Timestamp - ShortTermLoudnessDatumBegin->Timestamp) <= (InShortTermLoudnessDuration + UE_KINDA_SMALL_NUMBER), TEXT("Invalid short term loudness window. The algorithm for integrated and short term loudness assumes a data to be regularly spaced in time"))
109   Объявляет — float ShortTermEnergy = (float)((HeadAccumEnergy - ShortTermTailAccumEnergy) / ShortTermLoudnessNum);
110   Записывает в LoudnessDatum.ShortTermLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(ShortTermEnergy)
114 Объявляет — float IntegratedEnergy = (float)(HeadAccumEnergy / (double)InOutSortedLoudnessData.Num());
115 Записывает в InOutStats.IntegratedLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(IntegratedEnergy)
```

<a id="sym-594995"></a>

## Audio::LKFSNRTFactoryPrivate::CalculateShortTermAndIntegratedLoudness::__anon561710ab0102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 65 · function

```
Audio::LKFSNRTFactoryPrivate::CalculateShortTermAndIntegratedLoudness::__anon561710ab0102(const FLKFSNRTResults& InDatum)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает InDatum.Timestamp
```

<a id="sym-594996"></a>

## Audio::LKFSNRTFactoryPrivate::CalculateAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 120 · function

```
void Audio::LKFSNRTFactoryPrivate::CalculateAggregateLoudnessStats(float InShortTermLoudnessDuration,TArrayView<FLKFSNRTResults> InOutSortedLoudnessData,FLKFSNRTAggregateStats & InOutStats)
```

AST · строки 120–124

```
122 Вызывает CalculateShortTermAndIntegratedLoudness(InShortTermLoudnessDuration, InOutSortedLoudnessData, InOutStats)
123 Записывает в InOutStats.GatedLoudness значение CalculateGatedLoudness(InOutSortedLoudnessData)
```

<a id="sym-594997"></a>

## Audio::FLKFSNRTResult::FLKFSNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 137 · function

```
Audio::FLKFSNRTResult::FLKFSNRTResult()
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-594998"></a>

## Audio::FLKFSNRTResult::AddChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 141 · function

```
void Audio::FLKFSNRTResult::AddChannel(int32 InChannelIndex)
```

AST · строки 141–147

```
143 Если (!Data.ChannelData.Contains(InChannelIndex))
145   Вызывает Data.ChannelData.Add(InChannelIndex)
```

<a id="sym-594999"></a>

## Audio::FLKFSNRTResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 149 · function

```
void Audio::FLKFSNRTResult::Add(const FLKFSNRTResults & InDatum)
```

AST · строки 149–157

```
151 Объявляет — FLKFSNRTChannelData& ChannelDatum = Data.ChannelData.FindOrAdd(InDatum.Channel);
153 Вызывает ChannelDatum.LoudnessArray.Add(InDatum)
156 Записывает в Data.bIsSortedChronologically значение false
```

<a id="sym-595000"></a>

## Audio::FLKFSNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 159 · function

```
bool Audio::FLKFSNRTResult::ContainsChannel(int32 InChannelIndex) const
```

Возвращает результат Data.ChannelData.Contains с аргументами InChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Data.ChannelData.Contains(InChannelIndex)
```

