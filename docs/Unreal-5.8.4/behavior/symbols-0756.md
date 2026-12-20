# Записи 755001–756000

[По модулям](README.md) · [Предыдущий том](symbols-0755.md) · [Следующий том](symbols-0757.md)

<a id="sym-755001"></a>

## FSourceEffectFoldbackDistortion::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectFoldbackDistortion.h, строка 39 · prototype

```
UE_API void FSourceEffectFoldbackDistortion::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755865)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755002"></a>

## USourceEffectFoldbackDistortionPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectFoldbackDistortion.h, строка 51 · function

```
USourceEffectFoldbackDistortionPreset::EFFECT_PRESET_METHODS(SourceEffectFoldbackDistortion)
```

Возвращает результат FColor с аргументами 56.0f, 225.0f, 156.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–53

```
53 Возвращает FColor(56.0f, 225.0f, 156.0f)
```

<a id="sym-755003"></a>

## USourceEffectFoldbackDistortionPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectFoldbackDistortion.h, строка 56 · prototype

```
UE_API void USourceEffectFoldbackDistortionPreset::SetSettings(const FSourceEffectFoldbackDistortionSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755866)

<a id="sym-755004"></a>

## FSourceEffectMidSideSpreaderSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 27 · prototype

```
FSourceEffectMidSideSpreaderSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755005"></a>

## FSourceEffectMidSideSpreader::FSourceEffectMidSideSpreader

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 54 · prototype

```
UE_API FSourceEffectMidSideSpreader::FSourceEffectMidSideSpreader()
```

[Разбор связанной реализации](symbols-0756.md#sym-755867)

<a id="sym-755006"></a>

## FSourceEffectMidSideSpreader::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 57 · prototype

```
UE_API void FSourceEffectMidSideSpreader::Init(const FSoundEffectSourceInitData & InInitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755868)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755007"></a>

## FSourceEffectMidSideSpreader::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 60 · prototype

```
UE_API void FSourceEffectMidSideSpreader::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755869)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755008"></a>

## FSourceEffectMidSideSpreader::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 63 · prototype

```
UE_API void FSourceEffectMidSideSpreader::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755870)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755009"></a>

## USourceEffectMidSideSpreaderPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 89 · function

```
USourceEffectMidSideSpreaderPreset::EFFECT_PRESET_METHODS(SourceEffectMidSideSpreader)
```

Возвращает результат FColor с аргументами 126.0f, 180.0f, 255.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–92

```
92 Возвращает FColor(126.0f, 180.0f, 255.0f)
```

<a id="sym-755010"></a>

## USourceEffectMidSideSpreaderPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMidSideSpreader.h, строка 96 · prototype

```
UE_API void USourceEffectMidSideSpreaderPreset::SetSettings(const FSourceEffectMidSideSpreaderSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755871)

Комментарий исходника

```
Change settings of your effect from blueprints. Will broadcast changes to active instances.
```

<a id="sym-755011"></a>

## FSourceEffectIndividualFilterSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 89 · prototype

```
FSourceEffectIndividualFilterSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755012"></a>

## FSourceEffectMotionFilterModulationSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 112 · prototype

```
FSourceEffectMotionFilterModulationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755013"></a>

## FSourceEffectMotionFilterSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 143 · prototype

```
FSourceEffectMotionFilterSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755014"></a>

## FSourceEffectMotionFilterSettings::FSourceEffectMotionFilterSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 169 · function

```
FSourceEffectMotionFilterSettings::FSourceEffectMotionFilterSettings()
```

AST · строки 169–172

```
171 Вызывает ModulationMappings.Empty((uint8)ESourceEffectMotionFilterModDestination::Count)
```

<a id="sym-755015"></a>

## FMotionFilter::FMotionFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 200 · function

```
FMotionFilter::FMotionFilter()
```

AST · строки 200–206

```
201 Инициализирует — : CurrentFilter(nullptr) , CurrentFilterCircuit(ESourceEffectMotionFilterCircuit::OnePole) , FilterType(Audio::EFilter::LowPass) , FilterFrequency(800.0f) , FilterQ(2.0f)
206 Пустое тело функции.
```

<a id="sym-755016"></a>

## FSourceEffectMotionFilter::FSourceEffectMotionFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 218 · prototype

```
UE_API FSourceEffectMotionFilter::FSourceEffectMotionFilter()
```

[Разбор связанной реализации](symbols-0756.md#sym-755872)

<a id="sym-755017"></a>

## FSourceEffectMotionFilter::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 221 · prototype

```
UE_API void FSourceEffectMotionFilter::Init(const FSoundEffectSourceInitData & InInitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755873)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755018"></a>

## FSourceEffectMotionFilter::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 224 · prototype

```
UE_API void FSourceEffectMotionFilter::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755874)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755019"></a>

## FSourceEffectMotionFilter::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 227 · prototype

```
UE_API void FSourceEffectMotionFilter::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755875)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755020"></a>

## FSourceEffectMotionFilter::UpdateFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 294 · prototype

```
UE_API void FSourceEffectMotionFilter::UpdateFilter(FMotionFilter * MotionFilter,ESourceEffectMotionFilterCircuit FilterCircuitType,ESourceEffectMotionFilterType MotionFilterType,float FilterFrequency,float FilterQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-755876)

Комментарий исходника

```
Update Filter Parameters
```

<a id="sym-755021"></a>

## FSourceEffectMotionFilter::ApplyFilterModulation

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 297 · prototype

```
UE_API void FSourceEffectMotionFilter::ApplyFilterModulation(const TArray<float> & DestinationSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755877)

Комментарий исходника

```
Applies modulation changes to Filter based on Destination Input Values
```

<a id="sym-755022"></a>

## FSourceEffectMotionFilter::UpdateModulationSources

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 300 · prototype

```
UE_API void FSourceEffectMotionFilter::UpdateModulationSources(const FSoundEffectSourceInputData & InData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755878)

Комментарий исходника

```
Update Modulation Source Parameters
```

<a id="sym-755023"></a>

## FSourceEffectMotionFilter::UpdateModulationMatrix

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 303 · prototype

```
UE_API bool FSourceEffectMotionFilter::UpdateModulationMatrix(const float UpdateTime)
```

[Разбор связанной реализации](symbols-0756.md#sym-755879)

Комментарий исходника

```
Updates Modulated Parameters, returns true if parameters were updated
```

<a id="sym-755024"></a>

## FSourceEffectMotionFilter::UpdateModulationDestinations

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 306 · prototype

```
UE_API void FSourceEffectMotionFilter::UpdateModulationDestinations()
```

[Разбор связанной реализации](symbols-0756.md#sym-755880)

Комментарий исходника

```
Updates Modulation Destinations based on updated Matrix Values
```

<a id="sym-755025"></a>

## USourceEffectMotionFilterPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 331 · function

```
USourceEffectMotionFilterPreset::EFFECT_PRESET_METHODS(SourceEffectMotionFilter)
```

Возвращает результат FColor с аргументами 0.0f, 185.0f, 211.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 331–334

```
334 Возвращает FColor(0.0f, 185.0f, 211.0f)
```

<a id="sym-755026"></a>

## USourceEffectMotionFilterPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectMotionFilter.h, строка 338 · prototype

```
UE_API void USourceEffectMotionFilterPreset::SetSettings(const FSourceEffectMotionFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755881)

Комментарий исходника

```
Change settings of your effect from blueprints. Will broadcast changes to active instances.
```

<a id="sym-755027"></a>

## FSourceEffectPannerSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 13 · prototype

```
FSourceEffectPannerSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755028"></a>

## FSourceEffectPanner::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 28 · prototype

```
UE_API void FSourceEffectPanner::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755882)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755029"></a>

## FSourceEffectPanner::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 31 · prototype

```
UE_API void FSourceEffectPanner::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755883)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755030"></a>

## FSourceEffectPanner::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 34 · prototype

```
UE_API void FSourceEffectPanner::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755884)

Комментарий исходника

```
Process the input block of audio. Called on audio render thread.
```

<a id="sym-755031"></a>

## FSourceEffectPanner::FSourceEffectPanner

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 36 · function

```
FSourceEffectPanner::FSourceEffectPanner()
```

AST · строки 36–44

```
38 Цикл — for (int32 i = 0; i < 2; ++i)
40   Записывает в SpreadGains[i] значение 0.0f
41   Записывает в PanGains[i] значение 0.0f
43 Записывает в NumChannels значение 0
```

<a id="sym-755032"></a>

## USourceEffectPannerPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 60 · function

```
USourceEffectPannerPreset::EFFECT_PRESET_METHODS(SourceEffectPanner)
```

Возвращает результат FColor с аргументами 127.0f, 155.0f, 101.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–62

```
62 Возвращает FColor(127.0f, 155.0f, 101.0f)
```

<a id="sym-755033"></a>

## USourceEffectPannerPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPanner.h, строка 65 · prototype

```
UE_API void USourceEffectPannerPreset::SetSettings(const FSourceEffectPannerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755885)

<a id="sym-755034"></a>

## FSourceEffectPhaserSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 27 · prototype

```
FSourceEffectPhaserSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755035"></a>

## FSourceEffectPhaser::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 54 · prototype

```
UE_API void FSourceEffectPhaser::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755886)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755036"></a>

## FSourceEffectPhaser::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 57 · prototype

```
UE_API void FSourceEffectPhaser::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755887)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755037"></a>

## FSourceEffectPhaser::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 60 · prototype

```
UE_API void FSourceEffectPhaser::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755888)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755038"></a>

## USourceEffectPhaserPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 72 · function

```
USourceEffectPhaserPreset::EFFECT_PRESET_METHODS(SourceEffectPhaser)
```

Возвращает результат FColor с аргументами 140.0f, 4.0f, 4.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–74

```
74 Возвращает FColor(140.0f, 4.0f, 4.0f)
```

<a id="sym-755039"></a>

## USourceEffectPhaserPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectPhaser.h, строка 77 · prototype

```
UE_API void USourceEffectPhaserPreset::SetSettings(const FSourceEffectPhaserSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755889)

<a id="sym-755040"></a>

## FSourceEffectRingModulationSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 26 · prototype

```
FSourceEffectRingModulationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755041"></a>

## FSourceEffectRingModulation::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 57 · prototype

```
UE_API void FSourceEffectRingModulation::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755890)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755042"></a>

## FSourceEffectRingModulation::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 60 · prototype

```
UE_API void FSourceEffectRingModulation::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755891)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755043"></a>

## FSourceEffectRingModulation::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 63 · prototype

```
UE_API void FSourceEffectRingModulation::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755892)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755044"></a>

## USourceEffectRingModulationPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 77 · function

```
USourceEffectRingModulationPreset::EFFECT_PRESET_METHODS(SourceEffectRingModulation)
```

Возвращает результат FColor с аргументами 122.0f, 125.0f, 195.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–79

```
79 Возвращает FColor(122.0f, 125.0f, 195.0f)
```

<a id="sym-755045"></a>

## USourceEffectRingModulationPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectRingModulation.h, строка 82 · prototype

```
UE_API void USourceEffectRingModulationPreset::SetSettings(const FSourceEffectRingModulationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755893)

<a id="sym-755046"></a>

## FSourceEffectSimpleDelaySettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 14 · prototype

```
FSourceEffectSimpleDelaySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755047"></a>

## FSourceEffectSimpleDelaySettings::FSourceEffectSimpleDelaySettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 44 · function

```
FSourceEffectSimpleDelaySettings::FSourceEffectSimpleDelaySettings()
```

AST · строки 44–47

```
45 Инициализирует — : bDelayBasedOnDistance(true) , bUseDistanceOverride(true)
47 Пустое тело функции.
```

<a id="sym-755048"></a>

## FSourceEffectSimpleDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 54 · prototype

```
UE_API void FSourceEffectSimpleDelay::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755894)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755049"></a>

## FSourceEffectSimpleDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 57 · prototype

```
UE_API void FSourceEffectSimpleDelay::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755895)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755050"></a>

## FSourceEffectSimpleDelay::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 60 · prototype

```
UE_API void FSourceEffectSimpleDelay::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755896)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755051"></a>

## USourceEffectSimpleDelayPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 76 · function

```
USourceEffectSimpleDelayPreset::EFFECT_PRESET_METHODS(SourceEffectSimpleDelay)
```

Возвращает результат FColor с аргументами 100.0f, 165.0f, 85.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–78

```
78 Возвращает FColor(100.0f, 165.0f, 85.0f)
```

<a id="sym-755052"></a>

## USourceEffectSimpleDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectSimpleDelay.h, строка 81 · prototype

```
UE_API void USourceEffectSimpleDelayPreset::SetSettings(const FSourceEffectSimpleDelaySettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755897)

<a id="sym-755053"></a>

## FSourceEffectStereoDelaySettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 44 · prototype

```
FSourceEffectStereoDelaySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755054"></a>

## FSourceEffectStereoDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 91 · prototype

```
UE_API void FSourceEffectStereoDelay::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755898)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755055"></a>

## FSourceEffectStereoDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 94 · prototype

```
UE_API void FSourceEffectStereoDelay::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755899)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755056"></a>

## FSourceEffectStereoDelay::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 97 · prototype

```
UE_API void FSourceEffectStereoDelay::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755900)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755057"></a>

## USourceEffectStereoDelayPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 110 · function

```
USourceEffectStereoDelayPreset::EFFECT_PRESET_METHODS(SourceEffectStereoDelay)
```

Возвращает результат FColor с аргументами 23.0f, 121.0f, 225.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–112

```
112 Возвращает FColor(23.0f, 121.0f, 225.0f)
```

<a id="sym-755058"></a>

## USourceEffectStereoDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectStereoDelay.h, строка 115 · prototype

```
UE_API void USourceEffectStereoDelayPreset::SetSettings(const FSourceEffectStereoDelaySettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755901)

<a id="sym-755059"></a>

## FSourceEffectWaveShaperSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 14 · prototype

```
FSourceEffectWaveShaperSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755060"></a>

## FSourceEffectWaveShaper::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 29 · prototype

```
UE_API void FSourceEffectWaveShaper::Init(const FSoundEffectSourceInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755902)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755061"></a>

## FSourceEffectWaveShaper::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 32 · prototype

```
UE_API void FSourceEffectWaveShaper::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755903)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755062"></a>

## FSourceEffectWaveShaper::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 35 · prototype

```
UE_API void FSourceEffectWaveShaper::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755904)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755063"></a>

## USourceEffectWaveShaperPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 48 · function

```
USourceEffectWaveShaperPreset::EFFECT_PRESET_METHODS(SourceEffectWaveShaper)
```

Возвращает результат FColor с аргументами 218.0f, 248.0f, 78.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–50

```
50 Возвращает FColor(218.0f, 248.0f, 78.0f)
```

<a id="sym-755064"></a>

## USourceEffectWaveShaperPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SourceEffects/SourceEffectWaveShaper.h, строка 53 · prototype

```
UE_API void USourceEffectWaveShaperPreset::SetSettings(const FSourceEffectWaveShaperSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755905)

<a id="sym-755065"></a>

## FSubmixEffectConvolutionReverbSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 18 · prototype

```
FSubmixEffectConvolutionReverbSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755066"></a>

## FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 82 · prototype

```
FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb()
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-755067"></a>

## FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 84 · prototype

```
UE_API FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb(const USubmixEffectConvolutionReverbPreset * InPreset)
```

[Разбор связанной реализации](symbols-0756.md#sym-755945)

Комментарий исходника

```
Construct a convolution object with an existing preset.
```

<a id="sym-755068"></a>

## FSubmixEffectConvolutionReverb::~FSubmixEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 86 · prototype

```
UE_API FSubmixEffectConvolutionReverb::~FSubmixEffectConvolutionReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755946)

<a id="sym-755069"></a>

## FSubmixEffectConvolutionReverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 89 · prototype

```
UE_API void FSubmixEffectConvolutionReverb::Init(const FSoundEffectSubmixInitData & InitData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755947)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755070"></a>

## FSubmixEffectConvolutionReverb::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 92 · prototype

```
UE_API void FSubmixEffectConvolutionReverb::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755948)

Комментарий исходника

```
Called when an audio effect preset settings is changed.
```

<a id="sym-755071"></a>

## FSubmixEffectConvolutionReverb::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 95 · prototype

```
UE_API void FSubmixEffectConvolutionReverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755950)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755072"></a>

## FSubmixEffectConvolutionReverb::UpdateConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 99 · prototype

```
UE_API AudioConvReverbIntrinsics::FVersionData FSubmixEffectConvolutionReverb::UpdateConvolutionReverb(const USubmixEffectConvolutionReverbPreset * InPreset)
```

[Разбор связанной реализации](symbols-0756.md#sym-755951)

Комментарий исходника

```
Call on the game thread in order to update the impulse response and hardware acceleration
used in this submix effect.
```

<a id="sym-755073"></a>

## FSubmixEffectConvolutionReverb::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 101 · prototype

```
UE_API void FSubmixEffectConvolutionReverb::RebuildConvolutionReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755952)

<a id="sym-755074"></a>

## FSubmixEffectConvolutionReverb::SetConvolutionReverbParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 110 · prototype

```
UE_API void FSubmixEffectConvolutionReverb::SetConvolutionReverbParameters(const FSubmixEffectConvolutionReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755949)

Комментарий исходника

```
Sets current runtime settings for convolution reverb which do *not* trigger
a FConvolutionReverb rebuild.  These settings will be applied to FConvolutionReverb
at the next call to UpdateParameters()
```

<a id="sym-755075"></a>

## USubmixEffectConvolutionReverbPreset::USubmixEffectConvolutionReverbPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 123 · prototype

```
UE_API USubmixEffectConvolutionReverbPreset::USubmixEffectConvolutionReverbPreset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0756.md#sym-755953)

<a id="sym-755076"></a>

## USubmixEffectConvolutionReverbPreset::CanFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 130 · prototype

```
UE_API bool USubmixEffectConvolutionReverbPreset::CanFilter() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755954)

<a id="sym-755077"></a>

## USubmixEffectConvolutionReverbPreset::HasAssetActions

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 132 · prototype

```
UE_API bool USubmixEffectConvolutionReverbPreset::HasAssetActions() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755955)

<a id="sym-755078"></a>

## USubmixEffectConvolutionReverbPreset::GetAssetActionName

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 134 · prototype

```
UE_API FText USubmixEffectConvolutionReverbPreset::GetAssetActionName() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755956)

<a id="sym-755079"></a>

## USubmixEffectConvolutionReverbPreset::GetSupportedClass

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 136 · prototype

```
UE_API UClass * USubmixEffectConvolutionReverbPreset::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755957)

<a id="sym-755080"></a>

## USubmixEffectConvolutionReverbPreset::CreateNewEffect

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 138 · prototype

```
UE_API FSoundEffectBase * USubmixEffectConvolutionReverbPreset::CreateNewEffect() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755958)

<a id="sym-755081"></a>

## USubmixEffectConvolutionReverbPreset::CreateNewPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 140 · prototype

```
UE_API USoundEffectPreset * USubmixEffectConvolutionReverbPreset::CreateNewPreset(UObject * InParent,FName Name,EObjectFlags Flags) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755959)

<a id="sym-755082"></a>

## USubmixEffectConvolutionReverbPreset::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 142 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::Init()
```

[Разбор связанной реализации](symbols-0756.md#sym-755960)

<a id="sym-755083"></a>

## USubmixEffectConvolutionReverbPreset::GetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 145 · prototype

```
UE_API FSubmixEffectConvolutionReverbSettings USubmixEffectConvolutionReverbPreset::GetSettings() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755962)

<a id="sym-755084"></a>

## USubmixEffectConvolutionReverbPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 149 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::SetSettings(const FSubmixEffectConvolutionReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755963)

Комментарий исходника

```
Set the convolution reverb settings
```

<a id="sym-755085"></a>

## USubmixEffectConvolutionReverbPreset::SetImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 153 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::SetImpulseResponse(UAudioImpulseResponse * InImpulseResponse)
```

[Разбор связанной реализации](symbols-0756.md#sym-755964)

Комментарий исходника

```
Set the convolution reverb impulse response
```

<a id="sym-755086"></a>

## USubmixEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 179 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange()
```

[Разбор связанной реализации](symbols-0756.md#sym-755966)

Комментарий исходника

```
Binds to the UAudioImpulseRespont::OnObjectPropertyChanged delegate of the current ImpulseResponse
```

<a id="sym-755087"></a>

## USubmixEffectConvolutionReverbPreset::PreEditChange

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 181 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0756.md#sym-755967)

<a id="sym-755088"></a>

## USubmixEffectConvolutionReverbPreset::PostEditChangeProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 182 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0756.md#sym-755968)

<a id="sym-755089"></a>

## USubmixEffectConvolutionReverbPreset::PostEditChangeImpulseProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 185 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::PostEditChangeImpulseProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0756.md#sym-755969)

Комментарий исходника

```
Called when a property changes on the ImpulseResponse object
```

<a id="sym-755090"></a>

## USubmixEffectConvolutionReverbPreset::PostLoad

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 188 · prototype

```
UE_API void USubmixEffectConvolutionReverbPreset::PostLoad()
```

[Разбор связанной реализации](symbols-0756.md#sym-755972)

<a id="sym-755091"></a>

## USubmixEffectConvolutionReverbPreset::SetImpulseResponseSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 191 · prototype

```
void USubmixEffectConvolutionReverbPreset::SetImpulseResponseSettings(UAudioImpulseResponse * InImpulseResponse)
```

[Разбор связанной реализации](symbols-0756.md#sym-755970)

<a id="sym-755092"></a>

## USubmixEffectConvolutionReverbPreset::UpdateSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 193 · prototype

```
void USubmixEffectConvolutionReverbPreset::UpdateSettings()
```

[Разбор связанной реализации](symbols-0756.md#sym-755961)

<a id="sym-755093"></a>

## USubmixEffectConvolutionReverbPreset::UpdateDeprecatedProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 195 · prototype

```
void USubmixEffectConvolutionReverbPreset::UpdateDeprecatedProperties()
```

[Разбор связанной реализации](symbols-0756.md#sym-755971)

<a id="sym-755094"></a>

## USubmixEffectConvolutionReverbPreset::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectConvolutionReverb.h, строка 200 · prototype

```
void USubmixEffectConvolutionReverbPreset::RebuildConvolutionReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755965)

Комментарий исходника

```
This method requires that the submix effect is registered with a preset.  If this
submix effect is not registered with a preset, then this will not update the convolution
algorithm.
```

<a id="sym-755095"></a>

## FSubmixEffectDelaySettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 22 · prototype

```
FSubmixEffectDelaySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755096"></a>

## USubmixEffectDelayStatics::SetMaximumDelayLength

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 44 · function

```
FSubmixEffectDelaySettings & USubmixEffectDelayStatics::SetMaximumDelayLength(FSubmixEffectDelaySettings & DelaySettings,float MaximumDelayLength)
```

Границы Ctags · строки 44–49

```
46 Записывает в DelaySettings.MaximumDelayLength значение FMath::Max(0.0f, MaximumDelayLength)
47 Записывает в DelaySettings.DelayLength значение FMath::Min(DelaySettings.MaximumDelayLength, DelaySettings.DelayLength)
48 Возвращает DelaySettings
```

<a id="sym-755097"></a>

## USubmixEffectDelayStatics::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 52 · function

```
FSubmixEffectDelaySettings & USubmixEffectDelayStatics::SetInterpolationTime(FSubmixEffectDelaySettings & DelaySettings,float InterpolationTime)
```

Границы Ctags · строки 52–56

```
54 Записывает в DelaySettings.InterpolationTime значение FMath::Max(0.0f, InterpolationTime)
55 Возвращает DelaySettings
```

<a id="sym-755098"></a>

## USubmixEffectDelayStatics::SetDelayLength

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 59 · function

```
FSubmixEffectDelaySettings & USubmixEffectDelayStatics::SetDelayLength(FSubmixEffectDelaySettings & DelaySettings,float DelayLength)
```

Границы Ctags · строки 59–65

```
61 Записывает в DelaySettings.DelayLength значение FMath::Max(0.0f, DelayLength)
62 Записывает в DelaySettings.MaximumDelayLength значение FMath::Max(DelaySettings.MaximumDelayLength, DelaySettings.DelayLength)
64 Возвращает DelaySettings
```

<a id="sym-755099"></a>

## FSubmixEffectDelay::FSubmixEffectDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 71 · prototype

```
UE_API FSubmixEffectDelay::FSubmixEffectDelay()
```

[Разбор связанной реализации](symbols-0756.md#sym-755973)

<a id="sym-755100"></a>

## FSubmixEffectDelay::~FSubmixEffectDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 72 · prototype

```
UE_API FSubmixEffectDelay::~FSubmixEffectDelay()
```

[Разбор связанной реализации](symbols-0756.md#sym-755974)

<a id="sym-755101"></a>

## FSubmixEffectDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 75 · prototype

```
UE_API void FSubmixEffectDelay::Init(const FSoundEffectSubmixInitData & InData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755975)

Комментарий исходника

```
~ Begin FSoundEffectSubmix
```

<a id="sym-755102"></a>

## FSubmixEffectDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 76 · prototype

```
UE_API void FSubmixEffectDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755976)

<a id="sym-755103"></a>

## FSubmixEffectDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 80 · prototype

```
UE_API void FSubmixEffectDelay::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755977)

Комментарий исходника

```
~ Begin FSoundEffectBase
```

<a id="sym-755104"></a>

## FSubmixEffectDelay::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 84 · prototype

```
UE_API void FSubmixEffectDelay::SetEffectParameters(const FSubmixEffectDelaySettings & InTapEffectParameters)
```

[Разбор связанной реализации](symbols-0756.md#sym-755978)

Комментарий исходника

```
Sets the reverb effect parameters based from audio thread code
```

<a id="sym-755105"></a>

## FSubmixEffectDelay::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 87 · prototype

```
UE_API void FSubmixEffectDelay::SetInterpolationTime(float Time)
```

[Разбор связанной реализации](symbols-0756.md#sym-755979)

Комментарий исходника

```
Set the time it takes, in milliseconds, to arrive at a new parameter.
```

<a id="sym-755106"></a>

## FSubmixEffectDelay::SetDelayLineLength

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 90 · prototype

```
UE_API void FSubmixEffectDelay::SetDelayLineLength(float Length)
```

[Разбор связанной реализации](symbols-0756.md#sym-755980)

Комментарий исходника

```
Set how long the actually delay is, in milliseconds.
```

<a id="sym-755107"></a>

## FSubmixEffectDelay::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 96 · prototype

```
void FSubmixEffectDelay::UpdateParameters()
```

[Разбор связанной реализации](symbols-0756.md#sym-755981)

Комментарий исходника

```
This is called on the audio render thread to query the parameters.
```

<a id="sym-755108"></a>

## FSubmixEffectDelay::OnNumChannelsChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 99 · prototype

```
void FSubmixEffectDelay::OnNumChannelsChanged(int32 NumChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755982)

Комментарий исходника

```
Called on the audio render thread when the number of channels is changed
```

<a id="sym-755109"></a>

## USubmixEffectDelayPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 133 · prototype

```
USubmixEffectDelayPreset::EFFECT_PRESET_METHODS(SubmixEffectDelay)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755110"></a>

## USubmixEffectDelayPreset::SetDefaultSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 143 · prototype

```
UE_API void USubmixEffectDelayPreset::SetDefaultSettings(const FSubmixEffectDelaySettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755989)

Комментарий исходника

```
Sets object's default settings. This will update both the default UObject settings (and mark it as dirty),
as well as any dynamically set settings.
```

<a id="sym-755111"></a>

## USubmixEffectDelayPreset::GetMaxDelayInMilliseconds

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 147 · function

```
float USubmixEffectDelayPreset::GetMaxDelayInMilliseconds() const
```

AST · строки 147–150

```
149 Возвращает DynamicSettings.MaximumDelayLength
```

<a id="sym-755112"></a>

## USubmixEffectDelayPreset::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 154 · prototype

```
UE_API void USubmixEffectDelayPreset::SetInterpolationTime(float Time)
```

[Разбор связанной реализации](symbols-0756.md#sym-755983)

Комментарий исходника

```
Set the time it takes to interpolate between parameters, in milliseconds.
```

<a id="sym-755113"></a>

## USubmixEffectDelayPreset::SetDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 158 · prototype

```
UE_API void USubmixEffectDelayPreset::SetDelay(float Length)
```

[Разбор связанной реализации](symbols-0756.md#sym-755985)

Комментарий исходника

```
Set how long the delay actually is, in milliseconds.
```

<a id="sym-755114"></a>

## USubmixEffectDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectDelay.h, строка 161 · prototype

```
UE_API void USubmixEffectDelayPreset::OnInit()
```

[Разбор связанной реализации](symbols-0756.md#sym-755987)

<a id="sym-755115"></a>

## FSubmixEffectFilterSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 38 · prototype

```
FSubmixEffectFilterSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755116"></a>

## FSubmixEffectFilter::FSubmixEffectFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 60 · prototype

```
UE_API FSubmixEffectFilter::FSubmixEffectFilter()
```

[Разбор связанной реализации](symbols-0756.md#sym-755990)

<a id="sym-755117"></a>

## FSubmixEffectFilter::~FSubmixEffectFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 61 · prototype

```
FSubmixEffectFilter::~FSubmixEffectFilter()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755118"></a>

## FSubmixEffectFilter::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 64 · prototype

```
UE_API void FSubmixEffectFilter::Init(const FSoundEffectSubmixInitData & InData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755991)

Комментарий исходника

```
~ Begin FSoundEffectSubmix
```

<a id="sym-755119"></a>

## FSubmixEffectFilter::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 65 · prototype

```
UE_API void FSubmixEffectFilter::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755993)

<a id="sym-755120"></a>

## FSubmixEffectFilter::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 69 · prototype

```
UE_API void FSubmixEffectFilter::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0756.md#sym-755994)

Комментарий исходника

```
~ Begin FSoundEffectBase
```

<a id="sym-755121"></a>

## FSubmixEffectFilter::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 73 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterType(ESubmixFilterType InType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755995)

Комментарий исходника

```
Sets the filter type
```

<a id="sym-755122"></a>

## FSubmixEffectFilter::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 76 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterAlgorithm(ESubmixFilterAlgorithm InAlgorithm)
```

[Разбор связанной реализации](symbols-0756.md#sym-755996)

Комментарий исходника

```
Sets the filter algorithm
```

<a id="sym-755123"></a>

## FSubmixEffectFilter::SetFilterCutoffFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 79 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterCutoffFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755997)

Комментарий исходника

```
Sets the base filter cutoff frequency
```

<a id="sym-755124"></a>

## FSubmixEffectFilter::SetFilterCutoffFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 82 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterCutoffFrequencyMod(float InFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755998)

Комментарий исходника

```
Sets the mod filter cutoff frequency
```

<a id="sym-755125"></a>

## FSubmixEffectFilter::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 85 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterQ(float InQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-755999)

Комментарий исходника

```
Sets the filter Q
```

<a id="sym-755126"></a>

## FSubmixEffectFilter::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 88 · prototype

```
UE_API void FSubmixEffectFilter::SetFilterQMod(float InQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-756000)

Комментарий исходника

```
Sets the filter Q
```

<a id="sym-755127"></a>

## FSubmixEffectFilter::InitFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 92 · prototype

```
UE_API void FSubmixEffectFilter::InitFilter()
```

[Разбор связанной реализации](symbols-0756.md#sym-755992)

<a id="sym-755128"></a>

## USubmixEffectFilterPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 129 · prototype

```
USubmixEffectFilterPreset::EFFECT_PRESET_METHODS(SubmixEffectFilter)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755129"></a>

## USubmixEffectFilterPreset::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 137 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterType(ESubmixFilterType InType)
```

[Разбор связанной реализации](symbols-0757.md#sym-756002)

Комментарий исходника

```
Sets the filter type
```

<a id="sym-755130"></a>

## USubmixEffectFilterPreset::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 141 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterAlgorithm(ESubmixFilterAlgorithm InAlgorithm)
```

[Разбор связанной реализации](symbols-0757.md#sym-756004)

Комментарий исходника

```
Sets the filter algorithm
```

<a id="sym-755131"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 145 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterCutoffFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756006)

Комментарий исходника

```
Sets the base filter cutoff frequency
```

<a id="sym-755132"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 149 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod(float InFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756008)

Комментарий исходника

```
Sets the mod filter cutoff frequency
```

<a id="sym-755133"></a>

## USubmixEffectFilterPreset::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 153 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterQ(float InQ)
```

[Разбор связанной реализации](symbols-0757.md#sym-756010)

Комментарий исходника

```
Sets the filter Q
```

<a id="sym-755134"></a>

## USubmixEffectFilterPreset::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFilter.h, строка 157 · prototype

```
UE_API void USubmixEffectFilterPreset::SetFilterQMod(float InQ)
```

[Разбор связанной реализации](symbols-0757.md#sym-756012)

Комментарий исходника

```
Sets the filter Q
```

<a id="sym-755135"></a>

## FSubmixEffectFlexiverbSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 14 · prototype

```
FSubmixEffectFlexiverbSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755136"></a>

## FSubmixEffectFlexiverbSettings::FSubmixEffectFlexiverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 31 · function

```
FSubmixEffectFlexiverbSettings::FSubmixEffectFlexiverbSettings()
```

AST · строки 31–37

```
32 Инициализирует — : PreDelay(10.0f) , DecayTime(7.0f) , RoomDampening(220.0f) , Complexity(2)
36 Пустое тело функции.
```

<a id="sym-755137"></a>

## FSubmixEffectFlexiverb::FSubmixEffectFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 43 · prototype

```
UE_API FSubmixEffectFlexiverb::FSubmixEffectFlexiverb()
```

[Разбор связанной реализации](symbols-0757.md#sym-756014)

<a id="sym-755138"></a>

## FSubmixEffectFlexiverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 46 · prototype

```
UE_API void FSubmixEffectFlexiverb::Init(const FSoundEffectSubmixInitData & InSampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756015)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755139"></a>

## FSubmixEffectFlexiverb::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 49 · prototype

```
UE_API void FSubmixEffectFlexiverb::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0757.md#sym-756016)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755140"></a>

## FSubmixEffectFlexiverb::GetDesiredInputChannelCountOverride

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 52 · function

```
uint32 FSubmixEffectFlexiverb::GetDesiredInputChannelCountOverride() const
```

AST · строки 52–52

```
52 Возвращает 2
```

<a id="sym-755141"></a>

## FSubmixEffectFlexiverb::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 55 · prototype

```
UE_API void FSubmixEffectFlexiverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756018)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755142"></a>

## FSubmixEffectFlexiverb::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 58 · prototype

```
UE_API void FSubmixEffectFlexiverb::SetEffectParameters(const Audio::FFlexiverbSettings & InReverbEffectParameters)
```

[Разбор связанной реализации](symbols-0757.md#sym-756017)

Комментарий исходника

```
Sets the reverb effect parameters based from audio thread code
```

<a id="sym-755143"></a>

## FSubmixEffectFlexiverb::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 61 · prototype

```
UE_API void FSubmixEffectFlexiverb::UpdateParameters()
```

[Разбор связанной реализации](symbols-0757.md#sym-756019)

<a id="sym-755144"></a>

## USubmixEffectFlexiverbPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectFlexiverb.h, строка 78 · prototype

```
USubmixEffectFlexiverbPreset::EFFECT_PRESET_METHODS(SubmixEffectFlexiverb)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755145"></a>

## FSubmixEffectMultibandCompressor::FSubmixEffectMultibandCompressor

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 112 · prototype

```
UE_API FSubmixEffectMultibandCompressor::FSubmixEffectMultibandCompressor()
```

[Разбор связанной реализации](symbols-0757.md#sym-756021)

<a id="sym-755146"></a>

## FSubmixEffectMultibandCompressor::~FSubmixEffectMultibandCompressor

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 114 · prototype

```
UE_API FSubmixEffectMultibandCompressor::~FSubmixEffectMultibandCompressor()
```

[Разбор связанной реализации](symbols-0757.md#sym-756022)

<a id="sym-755147"></a>

## FSubmixEffectMultibandCompressor::GetDeviceId

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 117 · prototype

```
UE_API Audio::FDeviceId FSubmixEffectMultibandCompressor::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756023)

Комментарий исходника

```
Gets the effect's deviceId that owns it
```

<a id="sym-755148"></a>

## FSubmixEffectMultibandCompressor::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 120 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::Init(const FSoundEffectSubmixInitData & InSampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756024)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-755149"></a>

## FSubmixEffectMultibandCompressor::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 123 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756030)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-755150"></a>

## FSubmixEffectMultibandCompressor::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 126 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0757.md#sym-756027)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-755151"></a>

## FSubmixEffectMultibandCompressor::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 129 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::Initialize(FSubmixEffectMultibandCompressorSettings & Settings)
```

[Разбор связанной реализации](symbols-0757.md#sym-756029)

Комментарий исходника

```
called from OnPresetChanged when something is changed that needs extra attention
```

<a id="sym-755152"></a>

## FSubmixEffectMultibandCompressor::ResetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 133 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::ResetKey()
```

[Разбор связанной реализации](symbols-0757.md#sym-756025)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-755153"></a>

## FSubmixEffectMultibandCompressor::UpdateKeyFromSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 134 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::UpdateKeyFromSettings(const FSubmixEffectMultibandCompressorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0757.md#sym-756031)

<a id="sym-755154"></a>

## FSubmixEffectMultibandCompressor::UpdateKeySourcePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 135 · prototype

```
UE_API bool FSubmixEffectMultibandCompressor::UpdateKeySourcePatch()
```

[Разбор связанной реализации](symbols-0757.md#sym-756028)

<a id="sym-755155"></a>

## FSubmixEffectMultibandCompressor::OnDeviceCreated

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 137 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756032)

<a id="sym-755156"></a>

## FSubmixEffectMultibandCompressor::OnDeviceDestroyed

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 138 · prototype

```
UE_API void FSubmixEffectMultibandCompressor::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756033)

<a id="sym-755157"></a>

## FSubmixEffectMultibandCompressor::GetMixerDevice

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 140 · prototype

```
UE_API Audio::FMixerDevice * FSubmixEffectMultibandCompressor::GetMixerDevice()
```

[Разбор связанной реализации](symbols-0757.md#sym-756026)

<a id="sym-755158"></a>

## USubmixEffectMultibandCompressorPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 185 · prototype

```
USubmixEffectMultibandCompressorPreset::EFFECT_PRESET_METHODS(SubmixEffectMultibandCompressor)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755159"></a>

## USubmixEffectMultibandCompressorPreset::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 190 · prototype

```
UE_API void USubmixEffectMultibandCompressorPreset::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InChainEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756035)

<a id="sym-755160"></a>

## USubmixEffectMultibandCompressorPreset::ResetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 194 · prototype

```
UE_API void USubmixEffectMultibandCompressorPreset::ResetKey()
```

[Разбор связанной реализации](symbols-0757.md#sym-756036)

<a id="sym-755161"></a>

## USubmixEffectMultibandCompressorPreset::SetAudioBus

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 199 · prototype

```
UE_API void USubmixEffectMultibandCompressorPreset::SetAudioBus(UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-0757.md#sym-756038)

Комментарий исходника

```
Sets the source key input as the provided AudioBus' output.  If no object is provided, key is set
to effect's input.
```

<a id="sym-755162"></a>

## USubmixEffectMultibandCompressorPreset::SetExternalSubmix

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 204 · prototype

```
UE_API void USubmixEffectMultibandCompressorPreset::SetExternalSubmix(USoundSubmix * Submix)
```

[Разбор связанной реализации](symbols-0757.md#sym-756039)

Комментарий исходника

```
Sets the source key input as the provided Submix's output.  If no object is provided, key is set
to effect's input.
```

<a id="sym-755163"></a>

## USubmixEffectMultibandCompressorPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 207 · prototype

```
UE_API void USubmixEffectMultibandCompressorPreset::SetSettings(const FSubmixEffectMultibandCompressorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0757.md#sym-756042)

<a id="sym-755164"></a>

## USubmixEffectMultibandCompressorPreset::SetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectMultiBandCompressor.h, строка 213 · prototype

```
void USubmixEffectMultibandCompressorPreset::SetKey(ESubmixEffectDynamicsKeySource InKeySource,UObject * InObject,int32 InNumChannels=0)
```

[Разбор связанной реализации](symbols-0757.md#sym-756040)

<a id="sym-755165"></a>

## FSubmixEffectStereoDelaySettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 15 · prototype

```
FSubmixEffectStereoDelaySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755166"></a>

## FSubmixEffectStereoDelay::FSubmixEffectStereoDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 61 · prototype

```
UE_API FSubmixEffectStereoDelay::FSubmixEffectStereoDelay()
```

[Разбор связанной реализации](symbols-0757.md#sym-756044)

<a id="sym-755167"></a>

## FSubmixEffectStereoDelay::~FSubmixEffectStereoDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 62 · prototype

```
UE_API FSubmixEffectStereoDelay::~FSubmixEffectStereoDelay()
```

[Разбор связанной реализации](symbols-0757.md#sym-756045)

<a id="sym-755168"></a>

## FSubmixEffectStereoDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 65 · prototype

```
UE_API void FSubmixEffectStereoDelay::Init(const FSoundEffectSubmixInitData & InData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756046)

Комментарий исходника

```
~ Begin FSoundEffectSubmix
```

<a id="sym-755169"></a>

## FSubmixEffectStereoDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 66 · prototype

```
UE_API void FSubmixEffectStereoDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756047)

<a id="sym-755170"></a>

## FSubmixEffectStereoDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 70 · prototype

```
UE_API void FSubmixEffectStereoDelay::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0757.md#sym-756048)

Комментарий исходника

```
~ Begin FSoundEffectBase
```

<a id="sym-755171"></a>

## USubmixEffectStereoDelayPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 90 · prototype

```
USubmixEffectStereoDelayPreset::EFFECT_PRESET_METHODS(SubmixEffectStereoDelay)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755172"></a>

## USubmixEffectStereoDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoDelay.h, строка 98 · prototype

```
UE_API void USubmixEffectStereoDelayPreset::OnInit()
```

[Разбор связанной реализации](symbols-0757.md#sym-756049)

<a id="sym-755173"></a>

## FSubmixEffectStereoToQuadSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 14 · prototype

```
FSubmixEffectStereoToQuadSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755174"></a>

## FSubmixEffectStereoToQuad::FSubmixEffectStereoToQuad

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 29 · prototype

```
UE_API FSubmixEffectStereoToQuad::FSubmixEffectStereoToQuad()
```

[Разбор связанной реализации](symbols-0757.md#sym-756051)

<a id="sym-755175"></a>

## FSubmixEffectStereoToQuad::~FSubmixEffectStereoToQuad

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 30 · prototype

```
UE_API FSubmixEffectStereoToQuad::~FSubmixEffectStereoToQuad()
```

[Разбор связанной реализации](symbols-0757.md#sym-756052)

<a id="sym-755176"></a>

## FSubmixEffectStereoToQuad::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 33 · prototype

```
UE_API void FSubmixEffectStereoToQuad::Init(const FSoundEffectSubmixInitData & InData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756053)

Комментарий исходника

```
~ Begin FSoundEffectSubmix
```

<a id="sym-755177"></a>

## FSubmixEffectStereoToQuad::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 34 · prototype

```
UE_API void FSubmixEffectStereoToQuad::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756054)

<a id="sym-755178"></a>

## FSubmixEffectStereoToQuad::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 38 · prototype

```
UE_API void FSubmixEffectStereoToQuad::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0757.md#sym-756055)

Комментарий исходника

```
~ Begin FSoundEffectBase
```

<a id="sym-755179"></a>

## USubmixEffectStereoToQuadPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 55 · prototype

```
USubmixEffectStereoToQuadPreset::EFFECT_PRESET_METHODS(SubmixEffectStereoToQuad)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755180"></a>

## USubmixEffectStereoToQuadPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectStereoToQuad.h, строка 63 · prototype

```
UE_API void USubmixEffectStereoToQuadPreset::OnInit()
```

[Разбор связанной реализации](symbols-0757.md#sym-756056)

<a id="sym-755181"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTapDelay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-755182"></a>

## FTapDelayInterpolationInfo::FTapDelayInterpolationInfo

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 28 · function

```
FTapDelayInterpolationInfo::FTapDelayInterpolationInfo()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-755183"></a>

## FTapDelayInterpolationInfo::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 32 · prototype

```
UE_API void FTapDelayInterpolationInfo::Init(float SampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756084)

<a id="sym-755184"></a>

## FTapDelayInterpolationInfo::SetGainValue

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 34 · prototype

```
UE_API void FTapDelayInterpolationInfo::SetGainValue(float Value,float InterpolationTime)
```

[Разбор связанной реализации](symbols-0757.md#sym-756085)

<a id="sym-755185"></a>

## FTapDelayInterpolationInfo::GetGainValue

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 35 · prototype

```
UE_API float FTapDelayInterpolationInfo::GetGainValue()
```

[Разбор связанной реализации](symbols-0757.md#sym-756086)

<a id="sym-755186"></a>

## FTapDelayInterpolationInfo::SetLengthValue

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 37 · prototype

```
UE_API void FTapDelayInterpolationInfo::SetLengthValue(float Value,float InterpolationTime)
```

[Разбор связанной реализации](symbols-0757.md#sym-756087)

<a id="sym-755187"></a>

## FTapDelayInterpolationInfo::GetLengthValue

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 38 · prototype

```
UE_API float FTapDelayInterpolationInfo::GetLengthValue()
```

[Разбор связанной реализации](symbols-0757.md#sym-756088)

<a id="sym-755188"></a>

## FTapDelayInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 48 · prototype

```
FTapDelayInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755189"></a>

## FTapDelayInfo::FTapDelayInfo

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 77 · prototype

```
UE_API FTapDelayInfo::FTapDelayInfo()
```

[Разбор связанной реализации](symbols-0757.md#sym-756060)

<a id="sym-755190"></a>

## FSubmixEffectTapDelaySettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 88 · prototype

```
FSubmixEffectTapDelaySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755191"></a>

## FSubmixEffectTapDelay::FSubmixEffectTapDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 106 · prototype

```
UE_API FSubmixEffectTapDelay::FSubmixEffectTapDelay()
```

[Разбор связанной реализации](symbols-0757.md#sym-756061)

<a id="sym-755192"></a>

## FSubmixEffectTapDelay::~FSubmixEffectTapDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 108 · prototype

```
FSubmixEffectTapDelay::~FSubmixEffectTapDelay()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755193"></a>

## FSubmixEffectTapDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 111 · prototype

```
UE_API void FSubmixEffectTapDelay::Init(const FSoundEffectSubmixInitData & InData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756062)

Комментарий исходника

```
~ Begin FSoundEffectSubmix
```

<a id="sym-755194"></a>

## FSubmixEffectTapDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 112 · prototype

```
UE_API void FSubmixEffectTapDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-0757.md#sym-756063)

<a id="sym-755195"></a>

## FSubmixEffectTapDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 116 · prototype

```
UE_API void FSubmixEffectTapDelay::OnPresetChanged()
```

[Разбор связанной реализации](symbols-0757.md#sym-756064)

Комментарий исходника

```
~ Begin FSoundEffectBase
```

<a id="sym-755196"></a>

## FSubmixEffectTapDelay::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 120 · prototype

```
UE_API void FSubmixEffectTapDelay::SetEffectParameters(const FSubmixEffectTapDelaySettings & InTapEffectParameters)
```

[Разбор связанной реализации](symbols-0757.md#sym-756065)

Комментарий исходника

```
Sets the reverb effect parameters based from audio thread code
```

<a id="sym-755197"></a>

## FSubmixEffectTapDelay::AddTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 122 · prototype

```
UE_API void FSubmixEffectTapDelay::AddTap(int32 TapId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756066)

<a id="sym-755198"></a>

## FSubmixEffectTapDelay::RemoveTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 123 · prototype

```
UE_API void FSubmixEffectTapDelay::RemoveTap(int32 TapId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756067)

<a id="sym-755199"></a>

## FSubmixEffectTapDelay::SetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 124 · prototype

```
UE_API void FSubmixEffectTapDelay::SetTap(int32 TapId,const FTapDelayInfo & DelayInfo)
```

[Разбор связанной реализации](symbols-0757.md#sym-756068)

<a id="sym-755200"></a>

## FSubmixEffectTapDelay::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 127 · prototype

```
UE_API void FSubmixEffectTapDelay::SetInterpolationTime(float Time)
```

[Разбор связанной реализации](symbols-0757.md#sym-756069)

Комментарий исходника

```
Set the interpolation time
```

<a id="sym-755201"></a>

## FSubmixEffectTapDelay::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 132 · prototype

```
UE_API void FSubmixEffectTapDelay::UpdateParameters()
```

[Разбор связанной реализации](symbols-0757.md#sym-756070)

Комментарий исходника

```
This is called on the audio render thread to query the parameters.
```

<a id="sym-755202"></a>

## FSubmixEffectTapDelay::UpdateInterpolations

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 135 · prototype

```
UE_API void FSubmixEffectTapDelay::UpdateInterpolations()
```

[Разбор связанной реализации](symbols-0757.md#sym-756071)

Комментарий исходника

```
This is called in UpdateParameters to set up our per-sample parameter interpolation.
```

<a id="sym-755203"></a>

## USubmixEffectTapDelayPreset::EFFECT_PRESET_METHODS

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 175 · prototype

```
USubmixEffectTapDelayPreset::EFFECT_PRESET_METHODS(SubmixEffectTapDelay)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-755204"></a>

## USubmixEffectTapDelayPreset::AddTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 183 · prototype

```
UE_API void USubmixEffectTapDelayPreset::AddTap(int32 & TapId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756076)

Комментарий исходника

```
Adds a dynamic tap delay with the given settings. Returns the tap id.
```

<a id="sym-755205"></a>

## USubmixEffectTapDelayPreset::RemoveTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 187 · prototype

```
UE_API void USubmixEffectTapDelayPreset::RemoveTap(int32 TapId)
```

[Разбор связанной реализации](symbols-0757.md#sym-756078)

Комментарий исходника

```
Remove the tap from the preset.
```

<a id="sym-755206"></a>

## USubmixEffectTapDelayPreset::SetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 191 · prototype

```
UE_API void USubmixEffectTapDelayPreset::SetTap(int32 TapId,const FTapDelayInfo & TapInfo)
```

[Разбор связанной реализации](symbols-0757.md#sym-756080)

Комментарий исходника

```
Modify a specific tap.
```

<a id="sym-755207"></a>

## USubmixEffectTapDelayPreset::GetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 195 · prototype

```
UE_API void USubmixEffectTapDelayPreset::GetTap(int32 TapId,FTapDelayInfo & TapInfo)
```

[Разбор связанной реализации](symbols-0757.md#sym-756082)

Комментарий исходника

```
Get the current info about a specific tap.
```

<a id="sym-755208"></a>

## USubmixEffectTapDelayPreset::GetTapIds

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 199 · prototype

```
UE_API void USubmixEffectTapDelayPreset::GetTapIds(TArray<int32> & TapIds)
```

[Разбор связанной реализации](symbols-0757.md#sym-756083)

Комментарий исходника

```
Retrieve an array of all tap ids for the submix effect.
```

<a id="sym-755209"></a>

## USubmixEffectTapDelayPreset::GetMaxDelayInMilliseconds

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 203 · function

```
float USubmixEffectTapDelayPreset::GetMaxDelayInMilliseconds()
```

AST · строки 203–203

```
203 Возвращает DynamicSettings.MaximumDelayLength
```

<a id="sym-755210"></a>

## USubmixEffectTapDelayPreset::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 207 · prototype

```
UE_API void USubmixEffectTapDelayPreset::SetInterpolationTime(float Time)
```

[Разбор связанной реализации](symbols-0757.md#sym-756072)

Комментарий исходника

```
Set the time it takes to interpolate between parameters, in milliseconds.
```

<a id="sym-755211"></a>

## USubmixEffectTapDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SubmixEffects/SubmixEffectTapDelay.h, строка 211 · prototype

```
UE_API void USubmixEffectTapDelayPreset::OnInit()
```

[Разбор связанной реализации](symbols-0757.md#sym-756074)

<a id="sym-755212"></a>

## FEpicSynth1Patch::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 15 · prototype

```
FEpicSynth1Patch::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755213"></a>

## FModularSynthPreset::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 29 · prototype

```
FModularSynthPreset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755214"></a>

## FModularSynthPreset::FModularSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 267 · function

```
FModularSynthPreset::FModularSynthPreset()
```

AST · строки 267–326

```
268 Инициализирует — : bEnablePolyphony(false) , Osc1Type(ESynth1OscType::Saw) , Osc1Gain(1.0f) , Osc1Octave(0.0f) , Osc1Semitones(0.0f) , Osc1Cents(0.0f) , Osc1PulseWidth(0.5f) , Osc2Type(ESynth1OscType::Saw) , Osc2Gain(1.0f) , Osc2Octave(0.0f) , Osc2Semitones(0.0f) , Osc2Cents(2.5f) , Osc2PulseWidth(0.5f) , Portamento(0.0f) , bEnableUnison(false) , bEnableOscillatorSync(false) , Spread(0.5f) , Pan(0.0f) , LFO1Frequency(1.0f) , LFO1Gain(0.0f) , LFO1Type(ESynthLFOType::Sine) , LFO1Mode(ESynthLFOMode::Sync) , LFO1PatchType(ESynthLFOPatchType::PatchToNone) , LFO2Frequency(1.0f) , LFO2Gain(0.0f) , LFO2Type(ESynthLFOType::Sine) , LFO2Mode(ESynthLFOMode::Sync) , LFO2PatchType(ESynthLFOPatchType::PatchToNone) , GainDb(-3.0f) , AttackTime(10.0f) , DecayTime(100.0f) , SustainGain(0.707f) , ReleaseTime(5000.0f) , ModEnvPatchType(ESynthModEnvPatch::PatchToNone) , ModEnvBiasPatchType(ESynthModEnvBiasPatch::PatchToNone) , bInvertModulationEnvelope(false) , bInvertModulationEnvelopeBias(false) , ModulationEnvelopeDepth(1.0f) , ModulationEnvelopeAttackTime(10.0f) , ModulationEnvelopeDecayTime(100.0f) , ModulationEnvelopeSustainGain(0.707f) , ModulationEnvelopeReleaseTime(5000.0f) , bLegato(true) , bRetrigger(false) , FilterFrequency(8000.0f) , FilterQ(2.0f) , FilterType(ESynthFilterType::LowPass) , FilterAlgorithm(ESynthFilterAlgorithm::Ladder) , bStereoDelayEnabled(true) , StereoDelayMode(ESynthStereoDelayMode::PingPong) , StereoDelayTime(700.0f) , StereoDelayFeedback(0.7f) , StereoDelayWetlevel(0.3f) , StereoDelayRatio(0.2f) , bChorusEnabled(false) , ChorusDepth(0.2f) , ChorusFeedback(0.5f) , ChorusFrequency(2.0f)
326 Пустое тело функции.
```

<a id="sym-755215"></a>

## FModularSynthPresetBankEntry::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 332 · prototype

```
FModularSynthPresetBankEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-755216"></a>

## FModularSynthPresetBankEntry::FModularSynthPresetBankEntry

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 340 · function

```
FModularSynthPresetBankEntry::FModularSynthPresetBankEntry()
```

AST · строки 340–342

```
341 Инициализирует — : PresetName(TEXT("Init"))
342 Пустое тело функции.
```

<a id="sym-755217"></a>

## UModularSynthLibrary::AddModularSynthPresetToBankAsset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 364 · prototype

```
void UModularSynthLibrary::AddModularSynthPresetToBankAsset(UModularSynthPresetBank * InBank,const FModularSynthPreset & Preset,const FString & PresetName)
```

[Разбор связанной реализации](symbols-0756.md#sym-755663)

Комментарий исходника

```
Adds the modular synth preset to the bank asset in the content browser. Only call during editor.
```

<a id="sym-755218"></a>

## UModularSynthComponent::UModularSynthComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 377 · prototype

```
UModularSynthComponent::UModularSynthComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0756.md#sym-755660)

<a id="sym-755219"></a>

## UModularSynthComponent::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 380 · prototype

```
UE_API bool UModularSynthComponent::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-0756.md#sym-755661)

Комментарий исходника

```
Initialize the synth component
```

<a id="sym-755220"></a>

## UModularSynthComponent::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 383 · prototype

```
UE_API int32 UModularSynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0756.md#sym-755662)

Комментарий исходника

```
Called to generate more audio
```

<a id="sym-755221"></a>

## UModularSynthComponent::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 395 · prototype

```
UE_API void UModularSynthComponent::NoteOn(const float Note,const int32 Velocity,const float Duration=-1.0f)
```

[Разбор связанной реализации](symbols-0756.md#sym-755544)

Комментарий исходника

```
Play a new note. Optionally pass in a duration to automatically turn off the note.
```

<a id="sym-755222"></a>

## UModularSynthComponent::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 399 · prototype

```
UE_API void UModularSynthComponent::NoteOff(const float Note,const bool bAllNotesOff=false,const bool bKillAllNotes=false)
```

[Разбор связанной реализации](symbols-0756.md#sym-755546)

Комментарий исходника

```
Stop the note (will only do anything if a voice is playing with that note)
```

<a id="sym-755223"></a>

## UModularSynthComponent::SetEnablePolyphony

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 404 · prototype

```
UE_API void UModularSynthComponent::SetEnablePolyphony(bool bEnablePolyphony)
```

[Разбор связанной реализации](symbols-0756.md#sym-755548)

Комментарий исходника

```
Sets whether or not to use polyphony for the synthesizer.
@param bEnablePolyphony Whether or not to enable polyphony for the synth.
```

<a id="sym-755224"></a>

## UModularSynthComponent::SetOscGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 410 · prototype

```
UE_API void UModularSynthComponent::SetOscGain(int32 OscIndex,float OscGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755550)

Комментарий исходника

```
Set the oscillator gain.
@param OscIndex Which oscillator to set the type for.
@param OscGain The oscillator gain.
```

<a id="sym-755225"></a>

## UModularSynthComponent::SetOscGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 416 · prototype

```
UE_API void UModularSynthComponent::SetOscGainMod(int32 OscIndex,float OscGainMod)
```

[Разбор связанной реализации](symbols-0756.md#sym-755552)

Комментарий исходника

```
Set the oscillator gain modulation.
@param OscIndex Which oscillator to set the type for.
@param OscGainMod The oscillator gain modulation to use.
```

<a id="sym-755226"></a>

## UModularSynthComponent::SetOscFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 422 · prototype

```
UE_API void UModularSynthComponent::SetOscFrequencyMod(int32 OscIndex,float OscFreqMod)
```

[Разбор связанной реализации](symbols-0756.md#sym-755554)

Комментарий исходника

```
Set the oscillator frequency modulation
@param OscIndex Which oscillator to set the type for.
@param OscFreqMod The oscillator frequency modulation to use.
```

<a id="sym-755227"></a>

## UModularSynthComponent::SetOscType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 428 · prototype

```
UE_API void UModularSynthComponent::SetOscType(int32 OscIndex,ESynth1OscType OscType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755556)

Комментарий исходника

```
Set the oscillator type.
@param OscIndex Which oscillator to set the type for.
@param OscType The oscillator type to set.
```

<a id="sym-755228"></a>

## UModularSynthComponent::SetOscOctave

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 434 · prototype

```
UE_API void UModularSynthComponent::SetOscOctave(int32 OscIndex,float Octave)
```

[Разбор связанной реализации](symbols-0756.md#sym-755558)

Комментарий исходника

```
Sets the oscillator octaves
@param OscIndex Which oscillator to set the type for.
@param Octave Which octave to set the oscillator to (relative to base frequency/pitch).
```

<a id="sym-755229"></a>

## UModularSynthComponent::SetOscSemitones

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 440 · prototype

```
UE_API void UModularSynthComponent::SetOscSemitones(int32 OscIndex,float Semitones)
```

[Разбор связанной реализации](symbols-0756.md#sym-755560)

Комментарий исходника

```
Sets the oscillator semitones.
@param OscIndex Which oscillator to set the type for.
@param Semitones The amount of semitones to set the oscillator to (relative to base frequency/pitch).
```

<a id="sym-755230"></a>

## UModularSynthComponent::SetOscCents

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 446 · prototype

```
UE_API void UModularSynthComponent::SetOscCents(int32 OscIndex,float Cents)
```

[Разбор связанной реализации](symbols-0756.md#sym-755562)

Комментарий исходника

```
Sets the oscillator cents.
@param OscIndex Which oscillator to set the type for.
@param Cents The amount of cents to set the oscillator to (relative to base frequency/pitch)..
```

<a id="sym-755231"></a>

## UModularSynthComponent::SetPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 450 · prototype

```
UE_API void UModularSynthComponent::SetPitchBend(float PitchBend)
```

[Разбор связанной реализации](symbols-0756.md#sym-755564)

Комментарий исходника

```
Sets the synth pitch bend amount.
```

<a id="sym-755232"></a>

## UModularSynthComponent::SetPortamento

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 454 · prototype

```
UE_API void UModularSynthComponent::SetPortamento(float Portamento)
```

[Разбор связанной реализации](symbols-0756.md#sym-755566)

Комментарий исходника

```
Sets the synth portamento [0.0, 1.0]
```

<a id="sym-755233"></a>

## UModularSynthComponent::SetOscPulsewidth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 458 · prototype

```
UE_API void UModularSynthComponent::SetOscPulsewidth(int32 OscIndex,float Pulsewidth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755568)

Комментарий исходника

```
Sets the square wave pulsewidth [0.0, 1.0]
```

<a id="sym-755234"></a>

## UModularSynthComponent::SetEnableUnison

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 462 · prototype

```
UE_API void UModularSynthComponent::SetEnableUnison(bool EnableUnison)
```

[Разбор связанной реализации](symbols-0756.md#sym-755570)

Комментарий исходника

```
Sets whether or not the synth is in unison mode (i.e. no spread)
```

<a id="sym-755235"></a>

## UModularSynthComponent::SetOscSync

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 466 · prototype

```
UE_API void UModularSynthComponent::SetOscSync(const bool bIsSynced)
```

[Разбор связанной реализации](symbols-0756.md#sym-755572)

Комментарий исходника

```
Set whether or not to follow the phase of osc2 to osc1
```

<a id="sym-755236"></a>

## UModularSynthComponent::SetPan

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 470 · prototype

```
UE_API void UModularSynthComponent::SetPan(float Pan)
```

[Разбор связанной реализации](symbols-0756.md#sym-755574)

Комментарий исходника

```
Sets the pan of the synth [-1.0, 1.0].
```

<a id="sym-755237"></a>

## UModularSynthComponent::SetSpread

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 474 · prototype

```
UE_API void UModularSynthComponent::SetSpread(float Spread)
```

[Разбор связанной реализации](symbols-0756.md#sym-755576)

Комментарий исходника

```
Sets the amount of spread of the oscillators. [0.0, 1.0]
```

<a id="sym-755238"></a>

## UModularSynthComponent::SetLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 480 · prototype

```
UE_API void UModularSynthComponent::SetLFOFrequency(int32 LFOIndex,float FrequencyHz)
```

[Разбор связанной реализации](symbols-0756.md#sym-755578)

Комментарий исходника

```
Sets the LFO frequency in hz
@param LFOIndex Which LFO to set the frequency for.
@param FrequencyHz The LFO frequency to use.
```

<a id="sym-755239"></a>

## UModularSynthComponent::SetLFOFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 486 · prototype

```
UE_API void UModularSynthComponent::SetLFOFrequencyMod(int32 LFOIndex,float FrequencyModHz)
```

[Разбор связанной реализации](symbols-0756.md#sym-755580)

Комментарий исходника

```
Sets the LFO frequency modulation in hz
@param LFOIndex Which LFO to set the frequency for.
@param FrequencyModHz The LFO frequency to use.
```

<a id="sym-755240"></a>

## UModularSynthComponent::SetLFOGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 492 · prototype

```
UE_API void UModularSynthComponent::SetLFOGain(int32 LFOIndex,float Gain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755582)

Комментарий исходника

```
Sets the LFO gain factor
@param LFOIndex Which LFO to set the frequency for.
@param Gain The gain factor to use for the LFO.
```

<a id="sym-755241"></a>

## UModularSynthComponent::SetLFOGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 498 · prototype

```
UE_API void UModularSynthComponent::SetLFOGainMod(int32 LFOIndex,float GainMod)
```

[Разбор связанной реализации](symbols-0756.md#sym-755584)

Комментарий исходника

```
Sets the LFO gain mod factor (external modulation)
@param LFOIndex Which LFO to set the frequency for.
@param Gain The gain factor to use for the LFO.
```

<a id="sym-755242"></a>

## UModularSynthComponent::SetLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 504 · prototype

```
UE_API void UModularSynthComponent::SetLFOType(int32 LFOIndex,ESynthLFOType LFOType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755586)

Комментарий исходника

```
Sets the LFO type
@param LFOIndex Which LFO to set the frequency for.
@param LFOType The LFO type to use.
```

<a id="sym-755243"></a>

## UModularSynthComponent::SetLFOMode

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 510 · prototype

```
UE_API void UModularSynthComponent::SetLFOMode(int32 LFOIndex,ESynthLFOMode LFOMode)
```

[Разбор связанной реализации](symbols-0756.md#sym-755588)

Комментарий исходника

```
Sets the LFO type
@param LFOIndex Which LFO to set the frequency for.
@param LFOMode The LFO mode to use.
```

<a id="sym-755244"></a>

## UModularSynthComponent::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 516 · prototype

```
UE_API void UModularSynthComponent::SetLFOPatch(int32 LFOIndex,ESynthLFOPatchType LFOPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755590)

Комментарий исходника

```
Sets the LFO patch type. LFO patch determines what parameter is modulated by the LFO.
@param LFOIndex Which LFO to set the frequency for.
@param LFOPatchType The LFO patch type to use.
```

<a id="sym-755245"></a>

## UModularSynthComponent::SetGainDb

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 520 · prototype

```
UE_API void UModularSynthComponent::SetGainDb(float GainDb)
```

[Разбор связанной реализации](symbols-0756.md#sym-755592)

Комментарий исходника

```
Sets the synth gain in decibels.
```

<a id="sym-755246"></a>

## UModularSynthComponent::SetAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 524 · prototype

```
UE_API void UModularSynthComponent::SetAttackTime(float AttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755594)

Комментарий исходника

```
Sets the envelope attack time in msec.
```

<a id="sym-755247"></a>

## UModularSynthComponent::SetDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 528 · prototype

```
UE_API void UModularSynthComponent::SetDecayTime(float DecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755596)

Комментарий исходника

```
Sets the envelope decay time in msec.
```

<a id="sym-755248"></a>

## UModularSynthComponent::SetSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 532 · prototype

```
UE_API void UModularSynthComponent::SetSustainGain(float SustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755598)

Комментарий исходника

```
Sets the envelope sustain gain value.
```

<a id="sym-755249"></a>

## UModularSynthComponent::SetReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 536 · prototype

```
UE_API void UModularSynthComponent::SetReleaseTime(float ReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755600)

Комментарий исходника

```
Sets the envelope release time in msec.
```

<a id="sym-755250"></a>

## UModularSynthComponent::SetModEnvPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 540 · prototype

```
UE_API void UModularSynthComponent::SetModEnvPatch(const ESynthModEnvPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755602)

Комментарий исходника

```
Sets whether or not to modulate a param based on the envelope. Uses bias envelope output (offset from sustain gain).
```

<a id="sym-755251"></a>

## UModularSynthComponent::SetModEnvBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 544 · prototype

```
UE_API void UModularSynthComponent::SetModEnvBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755604)

Комментарий исходника

```
Sets whether or not to modulate a param based on the envelope. Uses bias envelope output (offset from sustain gain).
```

<a id="sym-755252"></a>

## UModularSynthComponent::SetModEnvInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 548 · prototype

```
UE_API void UModularSynthComponent::SetModEnvInvert(const bool bInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755606)

Комментарий исходника

```
Sets whether or not to invert the envelope modulator.
```

<a id="sym-755253"></a>

## UModularSynthComponent::SetModEnvBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 552 · prototype

```
UE_API void UModularSynthComponent::SetModEnvBiasInvert(const bool bInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755608)

Комментарий исходника

```
Sets whether or not to invert the bias output of the envelope modulator.
```

<a id="sym-755254"></a>

## UModularSynthComponent::SetModEnvDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 556 · prototype

```
UE_API void UModularSynthComponent::SetModEnvDepth(const float Depth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755610)

Комментарий исходника

```
Sets the envelope modulator depth (amount to apply the output modulation)
```

<a id="sym-755255"></a>

## UModularSynthComponent::SetModEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 560 · prototype

```
UE_API void UModularSynthComponent::SetModEnvAttackTime(const float AttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755612)

Комментарий исходника

```
Sets the envelope modulator attack time in msec
```

<a id="sym-755256"></a>

## UModularSynthComponent::SetModEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 564 · prototype

```
UE_API void UModularSynthComponent::SetModEnvDecayTime(const float DecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755614)

Комментарий исходника

```
Sets the envelope modulator attack time in msec
```

<a id="sym-755257"></a>

## UModularSynthComponent::SetModEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 568 · prototype

```
UE_API void UModularSynthComponent::SetModEnvSustainGain(const float SustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755616)

Комментарий исходника

```
Sets the envelope modulator sustain gain
```

<a id="sym-755258"></a>

## UModularSynthComponent::SetModEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 572 · prototype

```
UE_API void UModularSynthComponent::SetModEnvReleaseTime(const float Release)
```

[Разбор связанной реализации](symbols-0756.md#sym-755618)

Комментарий исходника

```
Sets the envelope modulator release
```

<a id="sym-755259"></a>

## UModularSynthComponent::SetEnableLegato

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 576 · prototype

```
UE_API void UModularSynthComponent::SetEnableLegato(bool LegatoEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755620)

Комментарий исходника

```
Sets whether or not to use legato for the synthesizer.
```

<a id="sym-755260"></a>

## UModularSynthComponent::SetEnableRetrigger

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 580 · prototype

```
UE_API void UModularSynthComponent::SetEnableRetrigger(bool RetriggerEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755622)

Комментарий исходника

```
Sets whether or not to retrigger envelope per note on.
```

<a id="sym-755261"></a>

## UModularSynthComponent::SetFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 584 · prototype

```
UE_API void UModularSynthComponent::SetFilterFrequency(float FilterFrequencyHz)
```

[Разбор связанной реализации](symbols-0756.md#sym-755624)

Комментарий исходника

```
Sets the filter cutoff frequency in hz.
```

<a id="sym-755262"></a>

## UModularSynthComponent::SetFilterFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 588 · prototype

```
UE_API void UModularSynthComponent::SetFilterFrequencyMod(float FilterFrequencyHz)
```

[Разбор связанной реализации](symbols-0756.md#sym-755626)

Комментарий исходника

```
Sets the filter cutoff frequency in hz.
```

<a id="sym-755263"></a>

## UModularSynthComponent::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 592 · prototype

```
UE_API void UModularSynthComponent::SetFilterQ(float FilterQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-755628)

Комментарий исходника

```
Sets the filter Q (resonance)
```

<a id="sym-755264"></a>

## UModularSynthComponent::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 596 · prototype

```
UE_API void UModularSynthComponent::SetFilterQMod(float FilterQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-755630)

Комментарий исходника

```
Sets a modulated filter Q (resonance)
```

<a id="sym-755265"></a>

## UModularSynthComponent::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 600 · prototype

```
UE_API void UModularSynthComponent::SetFilterType(ESynthFilterType FilterType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755632)

Комментарий исходника

```
Sets the filter type.
```

<a id="sym-755266"></a>

## UModularSynthComponent::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 604 · prototype

```
UE_API void UModularSynthComponent::SetFilterAlgorithm(ESynthFilterAlgorithm FilterAlgorithm)
```

[Разбор связанной реализации](symbols-0756.md#sym-755634)

Комментарий исходника

```
Sets the filter algorithm.
```

<a id="sym-755267"></a>

## UModularSynthComponent::SetStereoDelayIsEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 608 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayIsEnabled(bool StereoDelayEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755636)

Комментарий исходника

```
Sets whether not stereo delay is enabled.
```

<a id="sym-755268"></a>

## UModularSynthComponent::SetStereoDelayMode

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 612 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayMode(ESynthStereoDelayMode StereoDelayMode)
```

[Разбор связанной реализации](symbols-0756.md#sym-755638)

Комментарий исходника

```
Sets whether not stereo delay is enabled.
```

<a id="sym-755269"></a>

## UModularSynthComponent::SetStereoDelayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 616 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayTime(float DelayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755640)

Комментарий исходника

```
Sets the amount of stereo delay time in msec.
```

<a id="sym-755270"></a>

## UModularSynthComponent::SetStereoDelayFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 620 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayFeedback(float DelayFeedback)
```

[Разбор связанной реализации](symbols-0756.md#sym-755642)

Комментарий исходника

```
Sets the amount of stereo delay feedback [0.0, 1.0]
```

<a id="sym-755271"></a>

## UModularSynthComponent::SetStereoDelayWetlevel

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 624 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayWetlevel(float DelayWetlevel)
```

[Разбор связанной реализации](symbols-0756.md#sym-755644)

Комментарий исходника

```
Sets the amount of stereo delay wetlevel [0.0, 1.0]
```

<a id="sym-755272"></a>

## UModularSynthComponent::SetStereoDelayRatio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 628 · prototype

```
UE_API void UModularSynthComponent::SetStereoDelayRatio(float DelayRatio)
```

[Разбор связанной реализации](symbols-0756.md#sym-755646)

Комментарий исходника

```
Sets the amount of stereo delay ratio between left and right delay lines [0.0, 1.0]
```

<a id="sym-755273"></a>

## UModularSynthComponent::SetChorusEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 632 · prototype

```
UE_API void UModularSynthComponent::SetChorusEnabled(bool EnableChorus)
```

[Разбор связанной реализации](symbols-0756.md#sym-755648)

Комментарий исходника

```
Sets whether or not chorus is enabled.
```

<a id="sym-755274"></a>

## UModularSynthComponent::SetChorusDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 636 · prototype

```
UE_API void UModularSynthComponent::SetChorusDepth(float Depth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755650)

Комментарий исходника

```
Sets the chorus depth
```

<a id="sym-755275"></a>

## UModularSynthComponent::SetChorusFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 640 · prototype

```
UE_API void UModularSynthComponent::SetChorusFeedback(float Feedback)
```

[Разбор связанной реализации](symbols-0756.md#sym-755652)

Комментарий исходника

```
Sets the chorus feedback
```

<a id="sym-755276"></a>

## UModularSynthComponent::SetChorusFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 644 · prototype

```
UE_API void UModularSynthComponent::SetChorusFrequency(float Frequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755654)

Комментарий исходника

```
Sets the chorus frequency
```

<a id="sym-755277"></a>

## UModularSynthComponent::SetSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 648 · prototype

```
UE_API void UModularSynthComponent::SetSynthPreset(const FModularSynthPreset & SynthPreset)
```

[Разбор связанной реализации](symbols-0756.md#sym-755656)

Комментарий исходника

```
Sets the preset struct for the synth
```

<a id="sym-755278"></a>

## UModularSynthComponent::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 652 · prototype

```
UE_API FPatchId UModularSynthComponent::CreatePatch(const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnableByDefault)
```

[Разбор связанной реализации](symbols-0756.md#sym-755658)

Комментарий исходника

```
Creates a new modular synth patch between a modulation source and a set of modulation destinations
```

<a id="sym-755279"></a>

## UModularSynthComponent::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/EpicSynth1Component.h, строка 655 · prototype

```
UE_API bool UModularSynthComponent::SetEnablePatch(const FPatchId PatchId,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755659)

<a id="sym-755280"></a>

## UGranularSynth::UGranularSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 47 · prototype

```
UGranularSynth::UGranularSynth(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-0757.md#sym-756089)

<a id="sym-755281"></a>

## UGranularSynth::~UGranularSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 48 · prototype

```
UGranularSynth::~UGranularSynth()
```

[Разбор связанной реализации](symbols-0757.md#sym-756090)

<a id="sym-755282"></a>

## UGranularSynth::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 51 · prototype

```
UE_API bool UGranularSynth::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756091)

Комментарий исходника

```
Initialize the synth component
```

<a id="sym-755283"></a>

## UGranularSynth::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 54 · prototype

```
UE_API int32 UGranularSynth::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0757.md#sym-756092)

Комментарий исходника

```
Called to generate more audio
```

<a id="sym-755284"></a>

## UGranularSynth::OnRegister

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 57 · prototype

```
UE_API void UGranularSynth::OnRegister()
```

[Разбор связанной реализации](symbols-0757.md#sym-756093)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-755285"></a>

## UGranularSynth::OnUnregister

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 58 · prototype

```
UE_API void UGranularSynth::OnUnregister()
```

[Разбор связанной реализации](symbols-0757.md#sym-756094)

<a id="sym-755286"></a>

## UGranularSynth::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 59 · prototype

```
UE_API void UGranularSynth::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0757.md#sym-756107)

<a id="sym-755287"></a>

## UGranularSynth::SetSoundWave

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 66 · prototype

```
UE_API void UGranularSynth::SetSoundWave(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0757.md#sym-756108)

Комментарий исходника

```
This will override the current sound wave if one is set, stop audio, and reload the new sound wave
```

<a id="sym-755288"></a>

## UGranularSynth::SetAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 69 · prototype

```
UE_API void UGranularSynth::SetAttackTime(const float AttackTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756095)

<a id="sym-755289"></a>

## UGranularSynth::SetDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 72 · prototype

```
UE_API void UGranularSynth::SetDecayTime(const float DecayTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756097)

<a id="sym-755290"></a>

## UGranularSynth::SetSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 75 · prototype

```
UE_API void UGranularSynth::SetSustainGain(const float SustainGain)
```

[Разбор связанной реализации](symbols-0757.md#sym-756099)

<a id="sym-755291"></a>

## UGranularSynth::SetReleaseTimeMsec

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 78 · prototype

```
UE_API void UGranularSynth::SetReleaseTimeMsec(const float ReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756101)

<a id="sym-755292"></a>

## UGranularSynth::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 81 · prototype

```
UE_API void UGranularSynth::NoteOn(const float Note,const int32 Velocity,const float Duration=-1.0f)
```

[Разбор связанной реализации](symbols-0757.md#sym-756103)

<a id="sym-755293"></a>

## UGranularSynth::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 84 · prototype

```
UE_API void UGranularSynth::NoteOff(const float Note,const bool bKill=false)
```

[Разбор связанной реализации](symbols-0757.md#sym-756105)

<a id="sym-755294"></a>

## UGranularSynth::SetGrainsPerSecond

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 87 · prototype

```
UE_API void UGranularSynth::SetGrainsPerSecond(const float InGrainsPerSecond)
```

[Разбор связанной реализации](symbols-0757.md#sym-756111)

<a id="sym-755295"></a>

## UGranularSynth::SetGrainProbability

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 90 · prototype

```
UE_API void UGranularSynth::SetGrainProbability(const float InGrainProbability)
```

[Разбор связанной реализации](symbols-0757.md#sym-756113)

<a id="sym-755296"></a>

## UGranularSynth::SetGrainEnvelopeType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 93 · prototype

```
UE_API void UGranularSynth::SetGrainEnvelopeType(const EGranularSynthEnvelopeType EnvelopeType)
```

[Разбор связанной реализации](symbols-0757.md#sym-756115)

<a id="sym-755297"></a>

## UGranularSynth::SetPlaybackSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 96 · prototype

```
UE_API void UGranularSynth::SetPlaybackSpeed(const float InPlayheadRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756117)

<a id="sym-755298"></a>

## UGranularSynth::SetGrainPitch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 99 · prototype

```
UE_API void UGranularSynth::SetGrainPitch(const float BasePitch,const FVector2D PitchRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0757.md#sym-756119)

<a id="sym-755299"></a>

## UGranularSynth::SetGrainVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 102 · prototype

```
UE_API void UGranularSynth::SetGrainVolume(const float BaseVolume,const FVector2D VolumeRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0757.md#sym-756121)

<a id="sym-755300"></a>

## UGranularSynth::SetGrainPan

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 105 · prototype

```
UE_API void UGranularSynth::SetGrainPan(const float BasePan,const FVector2D PanRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0757.md#sym-756123)

<a id="sym-755301"></a>

## UGranularSynth::SetGrainDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 108 · prototype

```
UE_API void UGranularSynth::SetGrainDuration(const float BaseDurationMsec,const FVector2D DurationRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0757.md#sym-756125)

<a id="sym-755302"></a>

## UGranularSynth::GetSampleDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 111 · prototype

```
UE_API float UGranularSynth::GetSampleDuration() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756127)

<a id="sym-755303"></a>

## UGranularSynth::SetScrubMode

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 114 · prototype

```
UE_API void UGranularSynth::SetScrubMode(const bool bScrubMode)
```

[Разбор связанной реализации](symbols-0757.md#sym-756128)

<a id="sym-755304"></a>

## UGranularSynth::SetPlayheadTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 117 · prototype

```
UE_API void UGranularSynth::SetPlayheadTime(const float InPositionSec,const float LerpTimeSec=0.0f,EGranularSynthSeekType SeekType=EGranularSynthSeekType::FromBeginning)
```

[Разбор связанной реализации](symbols-0757.md#sym-756130)

<a id="sym-755305"></a>

## UGranularSynth::GetCurrentPlayheadTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 120 · prototype

```
UE_API float UGranularSynth::GetCurrentPlayheadTime() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756132)

<a id="sym-755306"></a>

## UGranularSynth::IsLoaded

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentGranulator.h, строка 123 · prototype

```
UE_API bool UGranularSynth::IsLoaded() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756133)

<a id="sym-755307"></a>

## AssetChangeInfo::FlagCurveAsAltered

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 24 · function

```
void AssetChangeInfo::FlagCurveAsAltered(const int32 CurveIndex)
```

AST · строки 24–34

```
26 Если (CurveThatWasAltered == -1)
28   Записывает в CurveThatWasAltered значение CurveIndex
30 Иначе
32   Записывает в bNeedsFullRebuild значение true
```

<a id="sym-755308"></a>

## AssetChangeInfo::AssetChangeInfo

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 36 · function

```
AssetChangeInfo::AssetChangeInfo()
```

AST · строки 36–36

```
36 Инициализирует — : bNeedsFullRebuild(false)
36 Пустое тело функции.
```

<a id="sym-755309"></a>

## UMonoWaveTableSynthPreset::UMonoWaveTableSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 48 · prototype

```
UE_API UMonoWaveTableSynthPreset::UMonoWaveTableSynthPreset()
```

[Разбор связанной реализации](symbols-0757.md#sym-756134)

Комментарий исходника

```
ctor
```

<a id="sym-755310"></a>

## UMonoWaveTableSynthPreset::RegisterWTComponentCallback

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 75 · prototype

```
UE_API void UMonoWaveTableSynthPreset::RegisterWTComponentCallback(uint32 ID,TFunction<void (const AssetChangeInfo & ChangeInfo)> Callback)
```

[Разбор связанной реализации](symbols-0757.md#sym-756135)

Комментарий исходника

```
function to register lambdas to call when a property is changed
```

<a id="sym-755311"></a>

## UMonoWaveTableSynthPreset::UnRegisterWTSynthComponentCallback

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 78 · prototype

```
UE_API void UMonoWaveTableSynthPreset::UnRegisterWTSynthComponentCallback(const uint32 ID)
```

[Разбор связанной реализации](symbols-0757.md#sym-756136)

Комментарий исходника

```
function to UNregister same lambdas
```

<a id="sym-755312"></a>

## UMonoWaveTableSynthPreset::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 83 · prototype

```
UE_API void UMonoWaveTableSynthPreset::PostEditChangeChainProperty(struct FPropertyChangedChainEvent &)
```

[Разбор связанной реализации](symbols-0757.md#sym-756137)

Комментарий исходника

```
Override on Post property change thing here (loop and call lambdas)
```

<a id="sym-755313"></a>

## UMonoWaveTableSynthPreset::EditChangeInternal

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 86 · prototype

```
UE_API void UMonoWaveTableSynthPreset::EditChangeInternal()
```

[Разбор связанной реализации](symbols-0757.md#sym-756138)

<a id="sym-755314"></a>

## UMonoWaveTableSynthPreset::SampleAllToGrid

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 88 · prototype

```
UE_API void UMonoWaveTableSynthPreset::SampleAllToGrid(uint32 InGridsize)
```

[Разбор связанной реализации](symbols-0757.md#sym-756139)

<a id="sym-755315"></a>

## UMonoWaveTableSynthPreset::SampleToGrid

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 90 · prototype

```
UE_API void UMonoWaveTableSynthPreset::SampleToGrid(uint32 InGridSize,uint32 InTableIndex)
```

[Разбор связанной реализации](symbols-0757.md#sym-756140)

<a id="sym-755316"></a>

## UMonoWaveTableSynthPreset::DuplicateCurveToEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 94 · prototype

```
UE_API void UMonoWaveTableSynthPreset::DuplicateCurveToEnd()
```

[Разбор связанной реализации](symbols-0757.md#sym-756141)

Комментарий исходника

```
Since wavetable synthesis sounds good when there are subtle changes between curves,
this helps work flow when adding a new curve by making it a duplicate of a the curve before it
```

<a id="sym-755317"></a>

## UMonoWaveTableSynthPreset::CacheAssetData

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 97 · prototype

```
UE_API void UMonoWaveTableSynthPreset::CacheAssetData()
```

[Разбор связанной реализации](symbols-0757.md#sym-756142)

Комментарий исходника

```
saves data from the asset to see what changed when
```

<a id="sym-755318"></a>

## UMonoWaveTableSynthPreset::IsCachedTableEntryStillValid

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 100 · prototype

```
UE_API bool UMonoWaveTableSynthPreset::IsCachedTableEntryStillValid(Audio::DefaultWaveTableIndexType Index)
```

[Разбор связанной реализации](symbols-0757.md#sym-756143)

Комментарий исходника

```
Compares Underlying rich curves to see if the Index(th) curve was changed in the editor
```

<a id="sym-755319"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 123 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnTableAltered,int32,TableIndex)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTableAltered,int32,TableIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-755320"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 124 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FNumTablesChanged)
```

Явное объявление · строки 124–124

```
Объявляет многоадресный делегат. Аргументы объявления — (FNumTablesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-755321"></a>

## USynthComponentMonoWaveTable::USynthComponentMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 140 · prototype

```
UE_API USynthComponentMonoWaveTable::USynthComponentMonoWaveTable(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0757.md#sym-756144)

<a id="sym-755322"></a>

## USynthComponentMonoWaveTable::~USynthComponentMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 143 · function

```
USynthComponentMonoWaveTable::~USynthComponentMonoWaveTable()
```

AST · строки 143–149

```
145 Если (CachedPreset)
147   Вызывает CachedPreset->UnRegisterWTSynthComponentCallback(GetUniqueID())
```

<a id="sym-755323"></a>

## USynthComponentMonoWaveTable::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 152 · prototype

```
UE_API bool USynthComponentMonoWaveTable::Init(int32 & InSampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756145)

Комментарий исходника

```
Called when synth is created
```

<a id="sym-755324"></a>

## USynthComponentMonoWaveTable::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 155 · prototype

```
UE_API Audio::DefaultWaveTableIndexType USynthComponentMonoWaveTable::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0757.md#sym-756147)

Комментарий исходника

```
Called to generate more audio
```

<a id="sym-755325"></a>

## USynthComponentMonoWaveTable::GetNumTableEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 162 · prototype

```
UE_API int32 USynthComponentMonoWaveTable::GetNumTableEntries()
```

[Разбор связанной реализации](symbols-0757.md#sym-756234)

Комментарий исходника

```
Get the number of table elements from Blueprint
```

<a id="sym-755326"></a>

## USynthComponentMonoWaveTable::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 166 · prototype

```
UE_API void USynthComponentMonoWaveTable::NoteOn(const float InMidiNote,const float InVelocity)
```

[Разбор связанной реализации](symbols-0757.md#sym-756211)

Комментарий исходника

```
Starts a new note (retrigs modulators, etc.)
```

<a id="sym-755327"></a>

## USynthComponentMonoWaveTable::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 170 · prototype

```
UE_API void USynthComponentMonoWaveTable::NoteOff(const float InMidiNote)
```

[Разбор связанной реализации](symbols-0757.md#sym-756213)

Комментарий исходника

```
Starts a new note (retrigs modulators, etc.)
```

<a id="sym-755328"></a>

## USynthComponentMonoWaveTable::SetSustainPedalState

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 174 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetSustainPedalState(bool InSustainPedalState)
```

[Разбор связанной реализации](symbols-0757.md#sym-756226)

Комментарий исходника

```
Inform the synth if the sustain pedal is pressed or not
```

<a id="sym-755329"></a>

## USynthComponentMonoWaveTable::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 178 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFrequency(const float FrequencyHz)
```

[Разбор связанной реализации](symbols-0757.md#sym-756215)

Комментарий исходника

```
Sets the oscillator's frequency
```

<a id="sym-755330"></a>

## USynthComponentMonoWaveTable::SetFrequencyPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 182 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFrequencyPitchBend(const float FrequencyOffsetCents)
```

[Разбор связанной реализации](symbols-0757.md#sym-756217)

Комментарий исходника

```
Set a frequency offset in cents (for pitch modulation such as the Pitch Bend Wheel)
```

<a id="sym-755331"></a>

## USynthComponentMonoWaveTable::SetFrequencyWithMidiNote

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 186 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFrequencyWithMidiNote(const float InMidiNote)
```

[Разбор связанной реализации](symbols-0757.md#sym-756219)

Комментарий исходника

```
Set the oscillator's frequency via midi note number
```

<a id="sym-755332"></a>

## USynthComponentMonoWaveTable::SetWaveTablePosition

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 190 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetWaveTablePosition(float InPosition)
```

[Разбор связанной реализации](symbols-0757.md#sym-756220)

Комментарий исходника

```
Sets the wavetable position. Expects a percentage between 0.0 and 1.0
```

<a id="sym-755333"></a>

## USynthComponentMonoWaveTable::RefreshWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 194 · prototype

```
UE_API void USynthComponentMonoWaveTable::RefreshWaveTable(int32 Index)
```

[Разбор связанной реализации](symbols-0757.md#sym-756148)

Комментарий исходника

```
Refresh a particular wavetable (from Game Thread data)
```

<a id="sym-755334"></a>

## USynthComponentMonoWaveTable::RefreshAllWaveTables

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 198 · prototype

```
UE_API void USynthComponentMonoWaveTable::RefreshAllWaveTables()
```

[Разбор связанной реализации](symbols-0757.md#sym-756150)

Комментарий исходника

```
Refresh all wavetables (from Game Thread data)
```

<a id="sym-755335"></a>

## USynthComponentMonoWaveTable::SetSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 202 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetSynthPreset(UMonoWaveTableSynthPreset * SynthPreset)
```

[Разбор связанной реализации](symbols-0757.md#sym-756151)

Комментарий исходника

```
Switch to another preset (STOPS SYNTH FROM PLAYING)
UFUNCTION(BlueprintCallable, Category = "Synth|Components|Audio")
```

<a id="sym-755336"></a>

## USynthComponentMonoWaveTable::SetPosLfoFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 206 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPosLfoFrequency(const float InLfoFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756173)

Комментарий исходника

```
Set frequency of LFO controlling Table Position (in Hz)
```

<a id="sym-755337"></a>

## USynthComponentMonoWaveTable::SetPosLfoDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 211 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPosLfoDepth(const float InLfoDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756175)

Комментарий исходника

```
Set the Modulation depth of the Lfo controlling the Table Position around the current position value
0.0 = no modulation, 1.0 = current position +/- 0.5 (Lfo + Position result will clamp [0.0, 1.0])
```

<a id="sym-755338"></a>

## USynthComponentMonoWaveTable::SetPosLfoType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 215 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPosLfoType(const ESynthLFOType InLfoType)
```

[Разбор связанной реализации](symbols-0757.md#sym-756177)

Комментарий исходника

```
Set the shape of the Lfo controlling the position
```

<a id="sym-755339"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 217 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetLowPassFilterFrequency(float InLowPassFilterFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756153)

<a id="sym-755340"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterResonance

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 221 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetLowPassFilterResonance(float InNewQ)
```

[Разбор связанной реализации](symbols-0757.md#sym-756155)

Комментарий исходника

```
Set the Cut-off frequency of the low-pass filter
```

<a id="sym-755341"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 225 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756157)

Комментарий исходника

```
Set Amp envelope attack time (msec)
```

<a id="sym-755342"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 229 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756159)

Комментарий исходника

```
Set Amp envelope decay time (msec)
```

<a id="sym-755343"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 233 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0757.md#sym-756161)

Комментарий исходника

```
Set Amp envelope sustain gain [0.0, 1.0]
```

<a id="sym-755344"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 237 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756163)

Комментарий исходника

```
Set Amp envelope release time (msec)
```

<a id="sym-755345"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 241 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756165)

Комментарий исходника

```
Set whether or not the Amp envelope is inverted
```

<a id="sym-755346"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 245 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756167)

Комментарий исходника

```
Set whether or not the Amp envelope's bias is inverted
```

<a id="sym-755347"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 249 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756169)

Комментарий исходника

```
Set the overall depth of the Amp envelope
```

<a id="sym-755348"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 253 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756171)

Комментарий исходника

```
Set the bias depth of the the Amp envelope
```

<a id="sym-755349"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 257 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756179)

Комментарий исходника

```
Set Low-Pass Filter envelope attack time (msec)
```

<a id="sym-755350"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 261 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756181)

Комментарий исходника

```
Set Low-Pass Filter envelope decay time (msec)
```

<a id="sym-755351"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 265 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0757.md#sym-756183)

Комментарий исходника

```
Set Low-Pass Filter envelope sustain gain
```

<a id="sym-755352"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 269 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756185)

Комментарий исходника

```
Set Low-Pass Filter envelope release time (msec)
```

<a id="sym-755353"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 273 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756187)

Комментарий исходника

```
Set Low-Pass Filter envelope inversion
```

<a id="sym-755354"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 277 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756189)

Комментарий исходника

```
Set Low-Pass Filter envelope bias inversion
```

<a id="sym-755355"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 281 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756191)

Комментарий исходника

```
Set Low-Pass Filter envelope depth
```

<a id="sym-755356"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 285 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756193)

Комментарий исходника

```
Set Low-Pass Filter envelope bias depth
```

<a id="sym-755357"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 289 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756195)

Комментарий исходника

```
Set Position envelope attack time (msec)
```

<a id="sym-755358"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 293 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756197)

Комментарий исходника

```
Set Position envelope decay time (msec)
```

<a id="sym-755359"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 297 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0757.md#sym-756199)

Комментарий исходника

```
Set Position envelope sustain gain
```

<a id="sym-755360"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 301 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756201)

Комментарий исходника

```
Set Position envelope release time (msec)
```

<a id="sym-755361"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 305 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756203)

Комментарий исходника

```
Set Position envelope envelope inversion
```

<a id="sym-755362"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 309 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0757.md#sym-756205)

Комментарий исходника

```
Set Position envelope bias inversion
```

<a id="sym-755363"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 313 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756207)

Комментарий исходника

```
Set Position envelope envelope depth
```

<a id="sym-755364"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 317 · prototype

```
UE_API void USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0757.md#sym-756209)

Комментарий исходника

```
Set Position envelope bias depth
```

<a id="sym-755365"></a>

## USynthComponentMonoWaveTable::GetMaxTableIndex

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 321 · function

```
int32 USynthComponentMonoWaveTable::GetMaxTableIndex() const
```

AST · строки 321–321

```
321 Возвращает CachedPreset? CachedPreset->WaveTable.Num() - 1 : -1
```

<a id="sym-755366"></a>

## USynthComponentMonoWaveTable::SetCurveValue

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 327 · prototype

```
UE_API bool USynthComponentMonoWaveTable::SetCurveValue(int32 TableIndex,int32 KeyframeIndex,const float NewValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756222)

Комментарий исходника

```
Set a Keyframe value given a Table number and Keyframe number.
Returns false if the request was invalid.
NewValue will be clamped from +/- 1.0
```

<a id="sym-755367"></a>

## USynthComponentMonoWaveTable::SetCurveInterpolationType

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 334 · prototype

```
UE_API bool USynthComponentMonoWaveTable::SetCurveInterpolationType(CurveInterpolationType InterpolationType,int32 TableIndex)
```

[Разбор связанной реализации](symbols-0757.md#sym-756223)

Комментарий исходника

```
Set the curve interpolation type (What the curve is doing between keyframes)
This should only be used for live-editing features! (changing the curves at runtime is expensive)
```

<a id="sym-755368"></a>

## USynthComponentMonoWaveTable::SetCurveTangent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 341 · prototype

```
UE_API bool USynthComponentMonoWaveTable::SetCurveTangent(int32 TableIndex,float InNewTangent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756224)

Комментарий исходника

```
Set the curve tangent ("Curve depth" between keyframes)
This should only be used for live-editing features! (changing the curves at runtime is expensive)
```

<a id="sym-755369"></a>

## USynthComponentMonoWaveTable::GetCurveTangent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 354 · prototype

```
UE_API float USynthComponentMonoWaveTable::GetCurveTangent(int32 TableIndex)
```

[Разбор связанной реализации](symbols-0757.md#sym-756225)

Комментарий исходника

```
Get the curve interpolation type (What the curve is doing between keyframes)
```

<a id="sym-755370"></a>

## USynthComponentMonoWaveTable::GetKeyFrameValuesForTable

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 358 · prototype

```
UE_API TArray<float> USynthComponentMonoWaveTable::GetKeyFrameValuesForTable(float TableIndex) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756228)

Комментарий исходника

```
Get an array of floats that represent the key frames in the requested curve
```

<a id="sym-755371"></a>

## USynthComponentMonoWaveTable::ResetCurve

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 371 · prototype

```
UE_API void USynthComponentMonoWaveTable::ResetCurve(int32 Index)
```

[Разбор связанной реализации](symbols-0757.md#sym-756229)

Комментарий исходника

```
Helper function that resets a curve to a default saw-tooth
(so a curve is always immediately audible without user effort)
```

<a id="sym-755372"></a>

## USynthComponentMonoWaveTable::InitSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 375 · prototype

```
UE_API void USynthComponentMonoWaveTable::InitSynth()
```

[Разбор связанной реализации](symbols-0757.md#sym-756230)

Комментарий исходника

```
Initializes the underlying synthesizer.
Called when underlying wave table containers in the Synth FObject need resizing.
```

<a id="sym-755373"></a>

## USynthComponentMonoWaveTable::ReactToAssetChange

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 379 · prototype

```
UE_API void USynthComponentMonoWaveTable::ReactToAssetChange(const AssetChangeInfo & ChangeInfo)
```

[Разбор связанной реализации](symbols-0757.md#sym-756232)

Комментарий исходника

```
Callback for the UAsset this synth component is subscribed to
Compares cached data to current UAsset data and makes updates
```

<a id="sym-755374"></a>

## USynthComponentMonoWaveTable::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentMonoWaveTable.h, строка 383 · prototype

```
UE_API void USynthComponentMonoWaveTable::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & Eevnt)
```

[Разбор связанной реализации](symbols-0757.md#sym-756233)

Комментарий исходника

```
Override on Post property change thing here (see if we got a new preset)
```

<a id="sym-755375"></a>

## FToneGenerator::FToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 18 · prototype

```
FToneGenerator::FToneGenerator(int32 InSampleRate,int32 InNumChannels,int32 InFrequency,float InVolume,const Audio::FAudioBufferDistanceAttenuationSettings & InAttenuationSettings)
```

[Разбор связанной реализации](symbols-0757.md#sym-756235)

<a id="sym-755376"></a>

## FToneGenerator::~FToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 19 · prototype

```
FToneGenerator::~FToneGenerator()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755377"></a>

## FToneGenerator::GetNumChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 22 · function

```
int32 FToneGenerator::GetNumChannels() const
```

AST · строки 22–22

```
22 Возвращает NumChannels
```

<a id="sym-755378"></a>

## FToneGenerator::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 23 · prototype

```
int32 FToneGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0757.md#sym-756242)

<a id="sym-755379"></a>

## FToneGenerator::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 26 · prototype

```
void FToneGenerator::SetFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756238)

<a id="sym-755380"></a>

## FToneGenerator::SetVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 27 · prototype

```
void FToneGenerator::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0757.md#sym-756240)

<a id="sym-755381"></a>

## FToneGenerator::SetDistance

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 28 · prototype

```
void FToneGenerator::SetDistance(float InDistance)
```

[Разбор связанной реализации](symbols-0757.md#sym-756236)

<a id="sym-755382"></a>

## USynthComponentToneGenerator::USynthComponentToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 45 · prototype

```
USynthComponentToneGenerator::USynthComponentToneGenerator(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-0757.md#sym-756243)

<a id="sym-755383"></a>

## USynthComponentToneGenerator::~USynthComponentToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 46 · prototype

```
UE_API USynthComponentToneGenerator::~USynthComponentToneGenerator()
```

[Разбор связанной реализации](symbols-0757.md#sym-756244)

<a id="sym-755384"></a>

## USynthComponentToneGenerator::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 71 · prototype

```
UE_API void USynthComponentToneGenerator::SetFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0757.md#sym-756245)

Комментарий исходника

```
Sets the frequency of the tone generator
```

<a id="sym-755385"></a>

## USynthComponentToneGenerator::SetVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 75 · prototype

```
UE_API void USynthComponentToneGenerator::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0757.md#sym-756246)

Комментарий исходника

```
Sets the volume of the tone generator
```

<a id="sym-755386"></a>

## USynthComponentToneGenerator::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 78 · prototype

```
UE_API void USynthComponentToneGenerator::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0757.md#sym-756247)

Комментарий исходника

```
Tick this component to get the current position of the component to pass to the attenuator
```

<a id="sym-755387"></a>

## USynthComponentToneGenerator::CreateSoundGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentToneGenerator.h, строка 80 · prototype

```
UE_API ISoundGeneratorPtr USynthComponentToneGenerator::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0757.md#sym-756248)

<a id="sym-755388"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSampleLoaded)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSampleLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-755389"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSamplePlaybackProgress,float,ProgressPercent,float,ProgressTimeSeconds)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSamplePlaybackProgress,float,ProgressPercent,float,ProgressTimeSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-755390"></a>

## USynthSamplePlayer::USynthSamplePlayer

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 34 · prototype

```
USynthSamplePlayer::USynthSamplePlayer(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-0757.md#sym-756249)

<a id="sym-755391"></a>

## USynthSamplePlayer::~USynthSamplePlayer

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 35 · prototype

```
USynthSamplePlayer::~USynthSamplePlayer()
```

[Разбор связанной реализации](symbols-0757.md#sym-756250)

<a id="sym-755392"></a>

## USynthSamplePlayer::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 38 · prototype

```
UE_API bool USynthSamplePlayer::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-0757.md#sym-756251)

Комментарий исходника

```
Initialize the synth component
```

<a id="sym-755393"></a>

## USynthSamplePlayer::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 41 · prototype

```
UE_API int32 USynthSamplePlayer::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0757.md#sym-756271)

Комментарий исходника

```
Called to generate more audio
```

<a id="sym-755394"></a>

## USynthSamplePlayer::OnRegister

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 44 · prototype

```
UE_API void USynthSamplePlayer::OnRegister()
```

[Разбор связанной реализации](symbols-0757.md#sym-756268)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-755395"></a>

## USynthSamplePlayer::OnUnregister

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 45 · prototype

```
UE_API void USynthSamplePlayer::OnUnregister()
```

[Разбор связанной реализации](symbols-0757.md#sym-756269)

<a id="sym-755396"></a>

## USynthSamplePlayer::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 46 · prototype

```
UE_API void USynthSamplePlayer::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0757.md#sym-756270)

<a id="sym-755397"></a>

## USynthSamplePlayer::SetSoundWave

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 62 · prototype

```
UE_API void USynthSamplePlayer::SetSoundWave(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0757.md#sym-756267)

Комментарий исходника

```
This will override the current sound wave if one is set, stop audio, and reload the new sound wave
```

<a id="sym-755398"></a>

## USynthSamplePlayer::SetPitch

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 65 · prototype

```
UE_API void USynthSamplePlayer::SetPitch(float InPitch,float TimeSec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756252)

<a id="sym-755399"></a>

## USynthSamplePlayer::SeekToTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 68 · prototype

```
UE_API void USynthSamplePlayer::SeekToTime(float TimeSec,ESamplePlayerSeekType SeekType,bool bWrap=true)
```

[Разбор связанной реализации](symbols-0757.md#sym-756254)

<a id="sym-755400"></a>

## USynthSamplePlayer::SetScrubMode

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 71 · prototype

```
UE_API void USynthSamplePlayer::SetScrubMode(bool bScrubMode)
```

[Разбор связанной реализации](symbols-0757.md#sym-756256)

<a id="sym-755401"></a>

## USynthSamplePlayer::SetScrubTimeWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 74 · prototype

```
UE_API void USynthSamplePlayer::SetScrubTimeWidth(float InScrubTimeWidthSec)
```

[Разбор связанной реализации](symbols-0757.md#sym-756258)

<a id="sym-755402"></a>

## USynthSamplePlayer::GetSampleDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 77 · prototype

```
UE_API float USynthSamplePlayer::GetSampleDuration() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756260)

<a id="sym-755403"></a>

## USynthSamplePlayer::GetCurrentPlaybackProgressTime

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 80 · prototype

```
UE_API float USynthSamplePlayer::GetCurrentPlaybackProgressTime() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756262)

<a id="sym-755404"></a>

## USynthSamplePlayer::GetCurrentPlaybackProgressPercent

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 83 · prototype

```
UE_API float USynthSamplePlayer::GetCurrentPlaybackProgressPercent() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756263)

<a id="sym-755405"></a>

## USynthSamplePlayer::IsLoaded

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 86 · prototype

```
UE_API bool USynthSamplePlayer::IsLoaded() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756261)

<a id="sym-755406"></a>

## USynthSamplePlayer::LoadSoundWaveInternal

Plugins/Runtime/Synthesis/Source/Synthesis/Classes/SynthComponents/SynthComponentWaveTable.h, строка 89 · prototype

```
UE_API void USynthSamplePlayer::LoadSoundWaveInternal()
```

[Разбор связанной реализации](symbols-0757.md#sym-756264)

<a id="sym-755407"></a>

## Audio::ConvolutionReverbIntrinsics::GetReverbOutputChannelTypesForNumChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 81 · function

```
bool Audio::ConvolutionReverbIntrinsics::GetReverbOutputChannelTypesForNumChannels(int32 InNumChannels,TArray<EAudioMixerChannel::Type> & OutChannelTypes)
```

AST · строки 81–93

```
83 Вызывает OutChannelTypes.Reset()
85 Если ((InNumChannels >= 0) && (InNumChannels < ReverbOutputFormats.Num()))
87   Записывает в OutChannelTypes значение ReverbOutputFormats[InNumChannels]
89   Возвращает true
92 Возвращает false
```

<a id="sym-755408"></a>

## Audio::ConvolutionReverbIntrinsics::SetImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 96 · function

```
bool Audio::ConvolutionReverbIntrinsics::SetImpulseResponse(IConvolutionAlgorithm & InAlgo,const TArray<float> & InSamples,int32 InNumImpulseResponses,float InImpulseSampleRate,float InTargetSampleRate)
```

AST · строки 96–147

```
98 Объявляет — const TArray<float>* TargetImpulseSamples = &InSamples;
100 Объявляет — TArray<float> ResampledImpulseSamples;
103 Если (InImpulseSampleRate != InTargetSampleRate)
106   Объявляет — float SampleRateRatio = InImpulseSampleRate / InTargetSampleRate;
108   Объявляет — TUniquePtr<ISampleRateConverter> Converter(ISampleRateConverter::CreateSampleRateConverter());
110   Если (!Converter.IsValid())
112     Вызывает UE_LOGF(LogSynthesis, Error, "ISampleRateConverter failed to create a sample rate converter")
113     Возвращает false
116   Вызывает Converter->Init(SampleRateRatio, InNumImpulseResponses)
117   Вызывает Converter->ProcessFullbuffer(InSamples.GetData(), InSamples.Num(), ResampledImpulseSamples)
119   Записывает в TargetImpulseSamples значение &ResampledImpulseSamples
122 Объявляет — const int32 NumFrames = TargetImpulseSamples->Num() / InNumImpulseResponses;
125 Объявляет — TArray<FAlignedFloatBuffer> DeinterleaveSamples;
126 Цикл с условием — while (DeinterleaveSamples.Num() < InNumImpulseResponses)
128   Объявляет — FAlignedFloatBuffer& Buffer = DeinterleaveSamples.Emplace_GetRef();
129   Если (NumFrames > 0)
131     Вызывает Buffer.AddUninitialized(NumFrames)
136 Вызывает FConvolutionReverb::DeinterleaveBuffer(DeinterleaveSamples, *TargetImpulseSamples, InNumImpulseResponses)
139 Цикл — for (int32 i = 0; i < DeinterleaveSamples.Num(); i++)
141   Объявляет — const FAlignedFloatBuffer& Buffer = DeinterleaveSamples[i];
143   Вызывает InAlgo.SetImpulseResponse(i, Buffer.GetData(), Buffer.Num())
146 Возвращает true
```

<a id="sym-755409"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 150 · function

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(TUniquePtr<FSimpleUpmixer> InConverter)
```

Границы Ctags · строки 150–158

```
155 Записывает в BaseConverter значение static_cast<IChannelFormatConverter*>(InConverter.Get())
156 Записывает в SimpleUpmixer значение InConverter.Get()
157 Записывает в Storage значение MoveTemp(InConverter)
```

<a id="sym-755410"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 160 · function

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(TUniquePtr<IChannelFormatConverter> InConverter)
```

Границы Ctags · строки 160–167

```
165 Записывает в BaseConverter значение static_cast<IChannelFormatConverter*>(InConverter.Get())
166 Записывает в Storage значение MoveTemp(InConverter)
```

<a id="sym-755411"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 169 · function

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(FChannelFormatConverterWrapper && InOther)
```

Границы Ctags · строки 169–172

```
171 Записывает в *this значение MoveTemp(InOther)
```

<a id="sym-755412"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 174 · function

```
FConvolutionReverb::FChannelFormatConverterWrapper & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =(FChannelFormatConverterWrapper && InOther)
```

Границы Ctags · строки 174–184

```
176 Записывает в Storage значение MoveTemp(InOther.Storage)
177 Записывает в BaseConverter значение InOther.BaseConverter
178 Записывает в SimpleUpmixer значение InOther.SimpleUpmixer
180 Записывает в InOther.BaseConverter значение nullptr
181 Записывает в InOther.SimpleUpmixer значение nullptr
183 Возвращает *this
```

<a id="sym-755413"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::IsValid

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 186 · function

```
bool Audio::FConvolutionReverb::FChannelFormatConverterWrapper::IsValid() const
```

Границы Ctags · строки 186–189

```
188 Возвращает (Storage.IsValid() && (nullptr != BaseConverter))
```

<a id="sym-755414"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetInputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 191 · function

```
const FConvolutionReverb::FInputFormat & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetInputFormat() const
```

Границы Ctags · строки 191–198

```
193 Если (nullptr != BaseConverter)
195   Возвращает BaseConverter->GetInputFormat()
197 Возвращает DefaultInputFormat
```

<a id="sym-755415"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetOutputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 200 · function

```
const FConvolutionReverb::FOutputFormat & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetOutputFormat() const
```

Границы Ctags · строки 200–207

```
202 Если (nullptr != BaseConverter)
204   Возвращает BaseConverter->GetOutputFormat()
206 Возвращает DefaultOutputFormat
```

<a id="sym-755416"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 209 · function

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

Границы Ctags · строки 209–215

```
211 Если (nullptr != BaseConverter)
213   Вызывает BaseConverter->ProcessAudio(InInputBuffers, OutOutputBuffers)
```

<a id="sym-755417"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelBleed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 217 · function

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelBleed(float InGain,bool bFadeToGain)
```

Границы Ctags · строки 217–223

```
219 Если (nullptr != SimpleUpmixer)
221   Вызывает SimpleUpmixer->SetRearChannelBleed(InGain, bFadeToGain)
```

<a id="sym-755418"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 225 · function

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelFlip(bool bInDoRearChannelFlip,bool bFadeFlip)
```

Границы Ctags · строки 225–231

```
227 Если (nullptr != SimpleUpmixer)
229   Вызывает SimpleUpmixer->SetRearChannelFlip(bInDoRearChannelFlip, bFadeFlip)
```

<a id="sym-755419"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 233 · function

```
bool Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetRearChannelFlip() const
```

Границы Ctags · строки 233–241

```
235 Если (nullptr != SimpleUpmixer)
237   Возвращает SimpleUpmixer->GetRearChannelFlip()
240 Возвращает false
```

<a id="sym-755420"></a>

## Audio::FConvolutionReverbSettings::FConvolutionReverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 247 · function

```
Audio::FConvolutionReverbSettings::FConvolutionReverbSettings()
```

AST · строки 247–251

```
248 Инициализирует — : NormalizationVolume(-24.f) , RearChannelBleed(0.f) , bRearChannelFlip(false)
251 Пустое тело функции.
```

<a id="sym-755421"></a>

## Audio::FConvolutionReverb::CreateConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 260 · function

```
TUniquePtr<FConvolutionReverb> Audio::FConvolutionReverb::CreateConvolutionReverb(const FConvolutionReverbInitData & InInitData,const FConvolutionReverbSettings & InSettings)
```

AST · строки 260–417

```
262 Объявляет — using namespace ConvolutionReverbIntrinsics;
265 Если (InInitData.ImpulseSampleRate <= 0.f)
267   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid impulse sample rate: %f.", InInitData.ImpulseSampleRate)
268   Возвращает TUniquePtr<FConvolutionReverb>()
271 Если (InInitData.TargetSampleRate <= 0.f)
273   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid target sample rate: %f.", InInitData.TargetSampleRate)
274   Возвращает TUniquePtr<FConvolutionReverb>()
277 Объявляет — const FConvolutionSettings& AlgoSettings = InInitData.AlgorithmSettings;
280 Если (AlgoSettings.NumInputChannels < 1)
282   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid num input channels: %d", AlgoSettings.NumInputChannels)
283   Возвращает TUniquePtr<FConvolutionReverb>()
286 Если (AlgoSettings.NumOutputChannels < 1)
288   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid num output channels: %d", AlgoSettings.NumOutputChannels)
289   Возвращает TUniquePtr<FConvolutionReverb>()
292 Если (AlgoSettings.NumImpulseResponses < 1)
294   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid num impulse responses: %d", AlgoSettings.NumImpulseResponses)
295   Возвращает TUniquePtr<FConvolutionReverb>()
299 Объявляет — const FInputFormat& InputAudioFormat = InInitData.InputAudioFormat;
301 Объявляет — const bool bValidInputFormat = (InputAudioFormat.NumChannels > 0);
303 Если (!bValidInputFormat)
305   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid input audio format. Channel count: %d", InputAudioFormat.NumChannels)
306   Возвращает TUniquePtr<FConvolutionReverb>()
309 Объявляет — const bool bMatchingInputFormat = InInitData.bMixInputChannelFormatToImpulseResponseFormat || (InputAudioFormat.NumChannels == AlgoSettings.NumInputChannels);
312 Если (!bMatchingInputFormat)
314   Вызывает UE_LOGF(LogSynthesis, Error, "Mismatched input format. Received %d input channels. Expected %d.", InputAudioFormat.NumChannels, AlgoSettings.NumInputChannels)
315   Возвращает TUniquePtr<FConvolutionReverb>()
319 Объявляет — const FOutputFormat& OutputAudioFormat = InInitData.OutputAudioFormat;
321 Объявляет — const bool bValidOutputFormat = (OutputAudioFormat.NumChannels > 0);
323 Если (!bValidOutputFormat)
325   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid output audio format. Channel count: %d", OutputAudioFormat.NumChannels)
326   Возвращает TUniquePtr<FConvolutionReverb>()
330 Объявляет — TUniquePtr<IConvolutionAlgorithm> ConvolutionAlgorithm = FConvolutionFactory::NewConvolutionAlgorithm(AlgoSettings);
332 Если (!ConvolutionAlgorithm.IsValid())
334   Вызывает UE_LOGF(LogSynthesis, Warning, "Failed to create convolution algorithm for convolution reverb.")
335   Возвращает TUniquePtr<FConvolutionReverb>()
339 Объявляет — bool bSuccess = SetImpulseResponse(*ConvolutionAlgorithm, InInitData.Samples, InInitData.AlgorithmSettings.NumImpulseResponses, InInitData.ImpulseSampleRate, InInitData.TargetSampleRate);
341 Если (!bSuccess)
343   Вызывает UE_LOGF(LogSynthesis, Warning, "Failed to set impulse responses on convolution algorithm.")
344   Возвращает TUniquePtr<FConvolutionReverb>()
348 Перебор — for (const FConvolutionReverbGainEntry& Entry : InInitData.GainMatrix)
350   Вызывает ConvolutionAlgorithm->SetMatrixGain(Entry.InputIndex, Entry.ImpulseIndex, Entry.OutputIndex, Entry.Gain)
353 Объявляет — TUniquePtr<IChannelFormatConverter> InputConverter;
356 Если (InInitData.bMixInputChannelFormatToImpulseResponseFormat && (InputAudioFormat.NumChannels != AlgoSettings.NumInputChannels))
358   Объявляет — FOutputFormat AlgoFormat;
359   Записывает в AlgoFormat.NumChannels значение AlgoSettings.NumInputChannels
361   Записывает в InputConverter значение FAC3DownmixerFactory::CreateAC3Downmixer(InputAudioFormat, AlgoFormat, AlgoSettings.BlockNumSamples)
363   Если (!InputConverter.IsValid())
365     Вызывает UE_LOGF(LogSynthesis, Warning, "Failed to convert input audio format to convolution reverb input format.")
366     Возвращает TUniquePtr<FConvolutionReverb>()
370 Объявляет — FChannelFormatConverterWrapper OutputConverter;
374 Объявляет — const bool bDownmixReverbToOutput = InInitData.bMixReverbOutputToOutputChannelFormat && (AlgoSettings.NumOutputChannels > OutputAudioFormat.NumChannels);
375 Объявляет — const bool bUpmixReverbToOutput = InInitData.bMixReverbOutputToOutputChannelFormat && (AlgoSettings.NumOutputChannels < OutputAudioFormat.NumChannels);
376 Объявляет — const bool bRouteReverbToOutput = !bDownmixReverbToOutput && !bUpmixReverbToOutput && (OutputAudioFormat.NumChannels != AlgoSettings.NumOutputChannels);
378 Если (bDownmixReverbToOutput)
380   Объявляет — FInputFormat AlgoFormat;
381   Записывает в AlgoFormat.NumChannels значение AlgoSettings.NumOutputChannels
382   Записывает в OutputConverter значение FChannelFormatConverterWrapper(FAC3DownmixerFactory::CreateAC3Downmixer(AlgoFormat, OutputAudioFormat, AlgoSettings.BlockNumSamples))
384 Иначе
384   Если (bUpmixReverbToOutput || bRouteReverbToOutput)
387     Объявляет — TArray<EAudioMixerChannel::Type> ReverbChannelTypes;
388     Если (!GetReverbOutputChannelTypesForNumChannels(AlgoSettings.NumOutputChannels, ReverbChannelTypes))
390       Вызывает UE_LOGF(LogSynthesis, Warning, "Failed to handle reverb output channel count [%d]", AlgoSettings.NumOutputChannels)
391       Возвращает TUniquePtr<FConvolutionReverb>()
395     Объявляет — TArray<EAudioMixerChannel::Type> OutputAudioChannelTypes;
396     Если (!GetSubmixChannelOrderForNumChannels(OutputAudioFormat.NumChannels, OutputAudioChannelTypes))
398       Вызывает UE_LOGF(LogSynthesis, Warning, "Failed to handle output audio channel count [%d]", OutputAudioFormat.NumChannels)
399       Возвращает TUniquePtr<FConvolutionReverb>()
402     Если (bUpmixReverbToOutput)
404       Записывает в OutputConverter значение FChannelFormatConverterWrapper(FSimpleUpmixer::CreateSimpleUpmixer(ReverbChannelTypes, OutputAudioChannelTypes, AlgoSettings.BlockNumSamples))
406     Иначе
406       Если (bRouteReverbToOutput)
408         Записывает в OutputConverter значение FChannelFormatConverterWrapper(FSimpleRouter::CreateSimpleRouter(ReverbChannelTypes, OutputAudioChannelTypes, AlgoSettings.BlockNumSamples))
413 Объявляет — FConvolutionReverbSettings UpdatedSettings = InSettings;
414 Записывает в UpdatedSettings.NormalizationVolume значение InInitData.NormalizationVolume
416 Возвращает TUniquePtr<FConvolutionReverb>(new FConvolutionReverb(MoveTemp(ConvolutionAlgorithm), MoveTemp(InputConverter), MoveTemp(OutputConverter), UpdatedSettings))
```

<a id="sym-755422"></a>

## Audio::FConvolutionReverb::FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 420 · function

```
Audio::FConvolutionReverb::FConvolutionReverb(TUniquePtr<IConvolutionAlgorithm> InAlgorithm,TUniquePtr<IChannelFormatConverter> InInputConverter,FChannelFormatConverterWrapper && InOutputConverter,const FConvolutionReverbSettings & InSettings)
```

AST · строки 420–441

```
421 Инициализирует — : Settings(InSettings) , ConvolutionAlgorithm(MoveTemp(InAlgorithm)) , InputChannelFormatConverter(MoveTemp(InInputConverter)) , OutputChannelFormatConverter(MoveTemp(InOutputConverter)) , ExpectedNumFramesPerCallback(256) , NumInputSamplesPerBlock(0) , NumOutputSamplesPerBlock(0) , OutputGain(1.f) , bIsConvertingInputChannelFormat(false) , bIsConvertingOutputChannelFormat(false)
432 Записывает в bIsConvertingInputChannelFormat значение InputChannelFormatConverter.IsValid()
433 Записывает в bIsConvertingOutputChannelFormat значение OutputChannelFormatConverter.IsValid()
435 Вызывает ResizeProcessingBuffers()
436 Вызывает ResizeBlockBuffers()
438 Объявляет — const bool bFadeUpdate = false;
439 Вызывает Update(bFadeUpdate)
```

<a id="sym-755423"></a>

## Audio::FConvolutionReverb::~FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 443 · prototype

```
Audio::FConvolutionReverb::~FConvolutionReverb()
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755424"></a>

## Audio::FConvolutionReverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 445 · function

```
void Audio::FConvolutionReverb::SetSettings(const FConvolutionReverbSettings & InSettings)
```

AST · строки 445–451

```
447 Записывает в Settings значение InSettings
449 Объявляет — const bool bFadeUpdate = true;
450 Вызывает Update(bFadeUpdate)
```

<a id="sym-755425"></a>

## Audio::FConvolutionReverb::GetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 453 · function

```
const FConvolutionReverbSettings & Audio::FConvolutionReverb::GetSettings() const
```

Границы Ctags · строки 453–456

```
455 Возвращает Settings
```

<a id="sym-755426"></a>

## Audio::FConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 458 · function

```
void Audio::FConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const FAlignedFloatBuffer & InputAudio,int32 InNumOutputChannels,FAlignedFloatBuffer & OutputAudio)
```

AST · строки 458–464

```
460 Вызывает check(InNumInputChannels != 0)
461 Вызывает check(InputAudio.Num() % InNumInputChannels == 0)
463 Вызывает ProcessAudio(InNumInputChannels, InputAudio.GetData(), InNumOutputChannels, OutputAudio.GetData(), InputAudio.Num() / InNumInputChannels)
```

<a id="sym-755427"></a>

## Audio::FConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 466 · function

```
void Audio::FConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const float * InputAudio,int32 InNumOutputChannels,float * OutputAudio,const int32 InNumFrames)
```

AST · строки 466–540

```
468 Вызывает check(InputBlockBuffer.IsValid())
469 Вызывает check(OutputBlockBuffer.IsValid())
471 Если (InNumFrames < 1)
473   Завершает вызов без значения
476 Объявляет — const int32 NumInputSamples = InNumFrames * InNumInputChannels;
477 Объявляет — const int32 NumOutputSamples = InNumFrames * InNumOutputChannels;
479 Если (InNumFrames != ExpectedNumFramesPerCallback)
481   Записывает в ExpectedNumFramesPerCallback значение InNumFrames
484   Вызывает ResizeBlockBuffers()
487 Если (NumOutputSamples > 0)
489   Вызывает FMemory::Memzero(OutputAudio, NumOutputSamples * sizeof(float))
493 Если (!ConvolutionAlgorithm.IsValid())
496   Завершает вызов без значения
500 Если (InNumInputChannels != GetNumInputChannels())
502   Вызывает UE_LOGF(LogSynthesis, Error, "Convolution num input channel mismatch. Expected %d, got %d", GetNumInputChannels(), InNumInputChannels)
503   Завершает вызов без значения
505 Иначе
505   Если (InNumOutputChannels != GetNumOutputChannels())
507     Вызывает UE_LOGF(LogSynthesis, Error, "Convolution num output channel mismatch. Expected %d, got %d", GetNumOutputChannels(), InNumOutputChannels)
508     Завершает вызов без значения
512 Вызывает InputBlockBuffer->AddSamples(InputAudio, NumInputSamples)
514 Цикл с условием — while (InputBlockBuffer->GetNumAvailable() >= NumInputSamplesPerBlock)
516   Объявляет — const float* InputBlock = InputBlockBuffer->InspectSamples(NumInputSamplesPerBlock);
518   Если (nullptr != InputBlock)
520     Вызывает ProcessAudioBlock(InputBlock, InNumInputChannels, InterleavedOutputBlock, InNumOutputChannels)
521     Вызывает OutputBlockBuffer->AddSamples(InterleavedOutputBlock.GetData(), InterleavedOutputBlock.Num())
524   Вызывает InputBlockBuffer->RemoveSamples(NumInputSamplesPerBlock)
528 Объявляет — int32 NumToPop = FMath::Min(OutputBlockBuffer->GetNumAvailable(), NumOutputSamples);
530 Если (NumToPop > 0)
532   Объявляет — int32 OutputCopyOffset = NumOutputSamples - NumToPop;
533   Объявляет — const float* OutputPtr = OutputBlockBuffer->InspectSamples(NumToPop);
534   Если (nullptr != OutputPtr)
536     Вызывает FMemory::Memcpy(&OutputAudio[OutputCopyOffset], OutputPtr, NumToPop * sizeof(float))
538   Вызывает OutputBlockBuffer->RemoveSamples(NumToPop)
```

<a id="sym-755428"></a>

## Audio::FConvolutionReverb::ProcessAudioBlock

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 542 · function

```
void Audio::FConvolutionReverb::ProcessAudioBlock(const float * InputAudio,int32 InNumInputChannels,FAlignedFloatBuffer & OutputAudio,int32 InNumOutputChannels)
```

AST · строки 542–610

```
544 Вызывает check(nullptr != InputAudio)
545 Вызывает check(ConvolutionAlgorithm.IsValid())
547 Объявляет — const int32 NumFrames = ConvolutionAlgorithm->GetNumSamplesInBlock();
548 Объявляет — const int32 NumInputSamples = InNumInputChannels * NumFrames;
549 Объявляет — const int32 NumOutputSamples = InNumOutputChannels * NumFrames;
551 Объявляет — TArrayView<const float> InputView(InputAudio, NumInputSamples);
554 Вызывает DeinterleaveBuffer(InputDeinterleaveBuffers, InputView, InNumInputChannels)
556 Если (bIsConvertingInputChannelFormat)
558   Объявляет — const int32 NumConvertedChannels = InputChannelFormatConverter->GetOutputFormat().NumChannels;
561   Вызывает InputChannelFormatConverter->ProcessAudio(InputDeinterleaveBuffers, InputChannelConverterBuffers)
564   Цикл — for (int32 i = 0; i < NumConvertedChannels; i++)
566     Записывает в InputBufferPtrs[i] значение InputChannelConverterBuffers[i].GetData()
569 Иначе
572   Цикл — for (int32 i = 0; i < InNumInputChannels; i++)
574     Записывает в InputBufferPtrs[i] значение InputDeinterleaveBuffers[i].GetData()
580 Если (bIsConvertingOutputChannelFormat)
582   Объявляет — const int32 NumUnconvertedChannels = OutputChannelFormatConverter.GetInputFormat().NumChannels;
583   Цикл — for (int32 i = 0; i < NumUnconvertedChannels; i++)
585     Записывает в OutputBufferPtrs[i] значение OutputChannelConverterBuffers[i].GetData()
588 Иначе
590   Цикл — for (int32 i = 0; i < InNumOutputChannels; i++)
592     Записывает в OutputBufferPtrs[i] значение OutputDeinterleaveBuffers[i].GetData()
597 Вызывает ConvolutionAlgorithm->ProcessAudioBlock(InputBufferPtrs.GetData(), OutputBufferPtrs.GetData())
600 Если (bIsConvertingOutputChannelFormat)
602   Вызывает OutputChannelFormatConverter.ProcessAudio(OutputChannelConverterBuffers, OutputDeinterleaveBuffers)
606 Вызывает InterleaveBuffer(OutputAudio, OutputDeinterleaveBuffers, InNumOutputChannels)
609 Вызывает ArrayMultiplyByConstantInPlace(OutputAudio, OutputGain)
```

<a id="sym-755429"></a>

## Audio::FConvolutionReverb::GetNumInputChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 612 · function

```
int32 Audio::FConvolutionReverb::GetNumInputChannels() const
```

AST · строки 612–629

```
614 Если (!ConvolutionAlgorithm.IsValid())
616   Возвращает 0
619 Если (InputChannelFormatConverter.IsValid())
622   Возвращает InputChannelFormatConverter->GetInputFormat().NumChannels
624 Иначе
627   Возвращает ConvolutionAlgorithm->GetNumAudioInputs()
```

<a id="sym-755430"></a>

## Audio::FConvolutionReverb::GetNumOutputChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 631 · function

```
int32 Audio::FConvolutionReverb::GetNumOutputChannels() const
```

AST · строки 631–646

```
633 Если (!ConvolutionAlgorithm.IsValid())
635   Возвращает 0
638 Если (bIsConvertingOutputChannelFormat)
641   Возвращает OutputChannelFormatConverter.GetOutputFormat().NumChannels
645 Возвращает ConvolutionAlgorithm->GetNumAudioOutputs()
```

<a id="sym-755431"></a>

## Audio::FConvolutionReverb::Update

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 648 · function

```
void Audio::FConvolutionReverb::Update(bool bFadeToParams)
```

AST · строки 648–655

```
650 Записывает в OutputGain значение Settings.NormalizationVolume
653 Вызывает OutputChannelFormatConverter.SetRearChannelBleed(Settings.RearChannelBleed, bFadeToParams)
654 Вызывает OutputChannelFormatConverter.SetRearChannelFlip(Settings.bRearChannelFlip, bFadeToParams)
```

<a id="sym-755432"></a>

## Audio::FConvolutionReverb::ResizeProcessingBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 657 · function

```
void Audio::FConvolutionReverb::ResizeProcessingBuffers()
```

AST · строки 657–701

```
659 Объявляет — int32 NumConvOutputChannels = 0;
660 Объявляет — int32 NumOutputChannels = GetNumOutputChannels();
662 Объявляет — int32 NumConvInputChannels = 0;
663 Объявляет — int32 NumInputChannels = GetNumInputChannels();
665 Объявляет — int32 NumFrames = 0;
667 Записывает в NumInputSamplesPerBlock значение 0
668 Записывает в NumOutputSamplesPerBlock значение 0
670 Если (ConvolutionAlgorithm.IsValid())
672   Записывает в NumConvOutputChannels значение ConvolutionAlgorithm->GetNumAudioOutputs()
673   Записывает в NumConvInputChannels значение ConvolutionAlgorithm->GetNumAudioInputs()
674   Записывает в NumFrames значение ConvolutionAlgorithm->GetNumSamplesInBlock()
676   Записывает в NumInputSamplesPerBlock значение NumInputChannels * NumFrames
677   Записывает в NumOutputSamplesPerBlock значение NumOutputChannels * NumFrames
680   Вызывает ResizeArrayOfBuffers(InputDeinterleaveBuffers, NumInputChannels, NumFrames)
683   Вызывает ResizeArrayOfBuffers(OutputDeinterleaveBuffers, NumOutputChannels, NumFrames)
686   Если (InputChannelFormatConverter.IsValid())
688     Вызывает ResizeArrayOfBuffers(InputChannelConverterBuffers, NumConvInputChannels, NumFrames)
692   Если (bIsConvertingOutputChannelFormat)
694     Вызывает ResizeArrayOfBuffers(OutputChannelConverterBuffers, NumConvOutputChannels, NumFrames)
698   Вызывает InputBufferPtrs.SetNumZeroed(NumConvInputChannels)
699   Вызывает OutputBufferPtrs.SetNumZeroed(NumConvOutputChannels)
```

<a id="sym-755433"></a>

## Audio::FConvolutionReverb::ResizeArrayOfBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 703 · function

```
void Audio::FConvolutionReverb::ResizeArrayOfBuffers(TArray<FAlignedFloatBuffer> & InArrayOfBuffers,int32 MinNumBuffers,int32 NumFrames) const
```

AST · строки 703–719

```
705 Цикл с условием — while (InArrayOfBuffers.Num() < MinNumBuffers)
707   Вызывает InArrayOfBuffers.Emplace()
710 Цикл — for (int32 i = 0; i < MinNumBuffers; i++)
712   Объявляет — FAlignedFloatBuffer& Buffer = InArrayOfBuffers[i];
713   Вызывает Buffer.Reset()
714   Если (NumFrames > 0)
716     Вызывает Buffer.AddUninitialized(NumFrames)
```

<a id="sym-755434"></a>

## Audio::FConvolutionReverb::ResizeBlockBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 721 · function

```
void Audio::FConvolutionReverb::ResizeBlockBuffers()
```

AST · строки 721–758

```
729 Объявляет — int32 AlgoBlockSize = 0;
730 Объявляет — int32 NumInputChannels = GetNumInputChannels();
731 Объявляет — int32 NumOutputChannels = GetNumOutputChannels();
733 Если (ConvolutionAlgorithm.IsValid())
735   Записывает в AlgoBlockSize значение ConvolutionAlgorithm->GetNumSamplesInBlock()
741 Объявляет — int32 ChunkSize = FMath::Max(ExpectedNumFramesPerCallback, AlgoBlockSize);
744 Записывает в ChunkSize значение FMath::Max(128, ChunkSize)
749 Объявляет — int32 InputCapacity = FMath::Max(8192, 2 * ChunkSize * NumInputChannels);
750 Объявляет — int32 InputMaxInspect = FMath::Max(1024, AlgoBlockSize * NumInputChannels);
752 Записывает в InputBlockBuffer значение MakeUnique<FAlignedBlockBuffer>(InputCapacity, InputMaxInspect)
754 Объявляет — int32 OutputCapacity = FMath::Max(8192, 2 * ChunkSize * NumOutputChannels);
755 Объявляет — int32 OutputMaxInspect = FMath::Max(1024, ExpectedNumFramesPerCallback * NumOutputChannels);
757 Записывает в OutputBlockBuffer значение MakeUnique<FAlignedBlockBuffer>(OutputCapacity, OutputMaxInspect)
```

<a id="sym-755435"></a>

## Audio::FConvolutionReverb::InterleaveBuffer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 760 · function

```
void Audio::FConvolutionReverb::InterleaveBuffer(FAlignedFloatBuffer & OutBuffer,const TArray<FAlignedFloatBuffer> & InputBuffers,const int32 NumChannels)
```

AST · строки 760–794

```
762 Вызывает check(InputBuffers.Num() >= NumChannels)
764 Вызывает OutBuffer.Reset()
766 Если (InputBuffers.Num() < 1)
768   Завершает вызов без значения
771 Объявляет — int32 NumFrames = InputBuffers[0].Num();
772 Объявляет — int32 NumOutputSamples = NumFrames * NumChannels;
774 Если (NumOutputSamples > 0)
776   Вызывает OutBuffer.AddUninitialized(NumOutputSamples)
779 Объявляет — float* OutData = OutBuffer.GetData();
780 Цикл — for (int32 i = 0; i < NumChannels; ++i)
782   Вызывает check(InputBuffers[i].Num() == NumFrames)
784   Объявляет — const float* InData = InputBuffers[i].GetData();
786   Объявляет — int32 OutPos = i;
788   Цикл — for (int32 j = 0; j < NumFrames; j++)
790     Записывает в OutData[OutPos] значение InData[j]
791     Обновляет OutPos операцией += с NumChannels
```

<a id="sym-755436"></a>

## Audio::FConvolutionReverb::DeinterleaveBuffer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/ConvolutionReverb.cpp, строка 796 · function

```
void Audio::FConvolutionReverb::DeinterleaveBuffer(TArray<FAlignedFloatBuffer> & OutputBuffers,TArrayView<const float> InputBuffer,const int32 NumChannels)
```

AST · строки 796–825

```
798 Вызывает check(OutputBuffers.Num() >= NumChannels)
800 Объявляет — int32 NumFrames = InputBuffer.Num();
802 Если (NumChannels > 0)
804   Обновляет NumFrames операцией /= с NumChannels
807 Объявляет — const float* InputData = InputBuffer.GetData();
809 Цикл — for (int32 i = 0; i < NumChannels; i++)
811   Объявляет — FAlignedFloatBuffer& OutBuffer = OutputBuffers[i];
813   Вызывает check(OutBuffer.Num() == NumFrames)
815   Объявляет — float* OutData = OutBuffer.GetData();
817   Объявляет — int32 InputPos = i;
819   Цикл — for (int32 j = 0; j < NumFrames; j++)
821     Записывает в OutData[j] значение InputData[InputPos]
822     Обновляет InputPos операцией += с NumChannels
```

<a id="sym-755437"></a>

## IsHardwareConvolutionDisabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 25 · function

```
bool IsHardwareConvolutionDisabled()
```

AST · строки 25–29

```
27 Объявляет — static bool bDisableConvolutionHardareAcceleration = FParse::Param(FCommandLine::Get(), TEXT("DisableHardwareConvolution"));
28 Возвращает bDisableConvolutionHardareAcceleration || bDisabledHardwareConvolution
```

<a id="sym-755438"></a>

## UAudioImpulseResponse::UAudioImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 32 · function

```
UAudioImpulseResponse::UAudioImpulseResponse()
```

AST · строки 32–37

```
33 Инициализирует — : NumChannels(0) , SampleRate(0) , NormalizationVolumeDb(-24.f)
36 Пустое тело функции.
```

<a id="sym-755439"></a>

## UAudioImpulseResponse::PostEditChangeProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 40 · function

```
void UAudioImpulseResponse::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–45

```
42 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Вызывает OnObjectPropertyChanged.Broadcast(PropertyChangedEvent)
```

<a id="sym-755440"></a>

## UAudioImpulseResponse::Serialize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 48 · function

```
void UAudioImpulseResponse::Serialize(FArchive & Ar)
```

AST · строки 48–58

```
50 Вызывает Super::Serialize(Ar)
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Если (Ar.IsLoading())
55     Записывает в bIsEvenChannelCount значение NumChannels % 2 == 0
```

<a id="sym-755441"></a>

## AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::FCreateConvolutionReverbTask

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 69 · function

```
AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::FCreateConvolutionReverbTask(TWeakPtr<Audio::FEffectConvolutionReverb,ESPMode::ThreadSafe> InEffectPtr,Audio::FConvolutionReverbInitData && InInitData,Audio::FConvolutionReverbSettings & InSettings,const FVersionData & InVersionData)
```

AST · строки 69–79

```
74 Инициализирует — : EffectPtr(InEffectPtr) , InitData(MoveTemp(InInitData)) , Settings(InSettings) , VersionData(InVersionData)
78 Пустое тело функции.
```

<a id="sym-755442"></a>

## AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::DoWork

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 81 · function

```
void AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::DoWork()
```

AST · строки 81–94

```
83 Объявляет — using namespace Audio;
86 Объявляет — TUniquePtr<FConvolutionReverb> ConvReverb = FConvolutionReverb::CreateConvolutionReverb(InitData, Settings);
88 Объявляет — TSharedPtr<FEffectConvolutionReverb, ESPMode::ThreadSafe> EffectSharedPtr = EffectPtr.Pin();
89 Если (EffectSharedPtr.IsValid())
92   Вызывает EffectSharedPtr->EnqueueNewReverb(MoveTemp(ConvReverb), VersionData)
```

<a id="sym-755443"></a>

## AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::GetStatId

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 96 · function

```
TStatId AudioConvReverbIntrinsics::FCreateConvolutionReverbTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами CreateConvolutionReverbTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(CreateConvolutionReverbTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-755444"></a>

## Audio::FEffectConvolutionReverb::CreateConvolutionReverbInitData

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 111 · function

```
FConvolutionReverbInitData Audio::FEffectConvolutionReverb::CreateConvolutionReverbInitData()
```

AST · строки 111–226

```
113 Объявляет — FScopeLock ConvReverbInitDataLock(&ConvReverbInitDataCriticalSection);
115 Объявляет — const int32 NumInputChannelsLocal = NumInputChannels.Load();
116 Объявляет — const int32 NumOutputChannelsLocal = NumOutputChannels.Load();
118 Записывает в ConvReverbInitData.InputAudioFormat.NumChannels значение NumInputChannelsLocal
119 Записывает в ConvReverbInitData.OutputAudioFormat.NumChannels значение NumOutputChannelsLocal
123 Объявляет — bool bIsMonoToTrueStereo = ConvReverbInitData.bIsImpulseTrueStereo && (ConvReverbInitData.AlgorithmSettings.NumImpulseResponses == 2);
126 Если (ConvReverbInitData.bMixInputChannelFormatToImpulseResponseFormat)
128   Если (bIsMonoToTrueStereo)
131     Записывает в ConvReverbInitData.AlgorithmSettings.NumInputChannels значение 1
133   Иначе
133     Если (ConvReverbInitData.bIsImpulseTrueStereo)
136       Записывает в ConvReverbInitData.AlgorithmSettings.NumInputChannels значение 2
138     Иначе
140       Записывает в ConvReverbInitData.AlgorithmSettings.NumInputChannels значение ConvReverbInitData.AlgorithmSettings.NumImpulseResponses
143 Иначе
145   Записывает в ConvReverbInitData.AlgorithmSettings.NumInputChannels значение NumInputChannelsLocal
150 Если (bIsMonoToTrueStereo)
152   Записывает в ConvReverbInitData.AlgorithmSettings.NumOutputChannels значение 2
154 Иначе
154   Если (ConvReverbInitData.bIsImpulseTrueStereo)
157     Записывает в ConvReverbInitData.AlgorithmSettings.NumOutputChannels значение ConvReverbInitData.AlgorithmSettings.NumImpulseResponses / 2
159   Иначе
161     Записывает в ConvReverbInitData.AlgorithmSettings.NumOutputChannels значение ConvReverbInitData.AlgorithmSettings.NumImpulseResponses
165 Записывает в ConvReverbInitData.AlgorithmSettings.MaxNumImpulseResponseSamples значение 0
167 Если (ConvReverbInitData.AlgorithmSettings.NumImpulseResponses > 0)
170   Объявляет — float SampleRateRatio = 1.f;
171   Если (ConvReverbInitData.ImpulseSampleRate > 0.f)
173     Записывает в SampleRateRatio значение ConvReverbInitData.TargetSampleRate / ConvReverbInitData.ImpulseSampleRate
176   Записывает в ConvReverbInitData.AlgorithmSettings.MaxNumImpulseResponseSamples значение FMath::CeilToInt(SampleRateRatio * ConvReverbInitData.Samples.Num() / ConvReverbInitData.AlgorithmSettings.NumImpulseResponses) + 256
180 Вызывает ConvReverbInitData.GainMatrix.Reset()
182 Если (NumInputChannelsLocal == 1)
184   Вызывает ConvReverbInitData.GainMatrix.Emplace(0, 0, 0, 1.f)
186 Иначе
186   Если (bIsMonoToTrueStereo)
188     Вызывает ConvReverbInitData.GainMatrix.Emplace(0, 0, 0, 1.f)
189     Вызывает ConvReverbInitData.GainMatrix.Emplace(0, 1, 1, 1.f)
191   Иначе
191     Если (ConvReverbInitData.bIsImpulseTrueStereo)
194       Объявляет — int32 NumPairs = ConvReverbInitData.AlgorithmSettings.NumImpulseResponses / 2;
196       Цикл — for (int32 PairIndex = 0; PairIndex < NumPairs; PairIndex++)
198         Объявляет — int32 LeftImpulseIndex = PairIndex;
199         Объявляет — int32 RightImpulseIndex = NumPairs + PairIndex;
201         Вызывает ConvReverbInitData.GainMatrix.Emplace(0, LeftImpulseIndex, PairIndex, 1.f)
202         Вызывает ConvReverbInitData.GainMatrix.Emplace(1, RightImpulseIndex, PairIndex, 1.f)
205     Иначе
208       Объявляет — int32 MinChannelCount = FMath::Min3(ConvReverbInitData.AlgorithmSettings.NumInputChannels, ConvReverbInitData.AlgorithmSettings.NumOutputChannels, ConvReverbInitData.AlgorithmSettings.NumImpulseResponses);
210       Цикл — for (int32 i = 0; i < MinChannelCount; i++)
212         Вызывает ConvReverbInitData.GainMatrix.Emplace(i, i, i, 1.f)
216 Если (IsHardwareConvolutionDisabled())
218   Если (ConvReverbInitData.AlgorithmSettings.bEnableHardwareAcceleration)
220     Вызывает UE_LOGF(LogSynthesis, Display, "Disabling hardware acceleration due to cvar or command line argument.")
221     Записывает в ConvReverbInitData.AlgorithmSettings.bEnableHardwareAcceleration значение false
225 Возвращает ConvReverbInitData
```

<a id="sym-755445"></a>

## Audio::FEffectConvolutionReverb::BuildReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 228 · function

```
void Audio::FEffectConvolutionReverb::BuildReverb()
```

AST · строки 228–239

```
230 Объявляет — using namespace AudioConvReverbIntrinsics;
231 Объявляет — FVersionData Version = UpdateVersion();
233 Объявляет — FConvolutionReverbSettings Settings;
234 Вызывает Params.CopyParams(Settings)
236 Объявляет — FConvolutionReverbInitData InitData = CreateConvolutionReverbInitData();
238 Вызывает (new FCreateReverbTask(AsWeak(), MoveTemp(InitData), Settings, VersionData))->StartBackgroundTask()
```

<a id="sym-755446"></a>

## Audio::FEffectConvolutionReverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 241 · function

```
void Audio::FEffectConvolutionReverb::Init()
```

AST · строки 241–250

```
243 Объявляет — FConvolutionReverbSettings Settings;
244 Вызывает Params.CopyParams(Settings)
247 Объявляет — FConvolutionReverbInitData ConvolutionInitData = CreateConvolutionReverbInitData();
249 Вызывает SetReverb(FConvolutionReverb::CreateConvolutionReverb(ConvolutionInitData, Settings))
```

<a id="sym-755447"></a>

## Audio::FEffectConvolutionReverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 252 · function

```
void Audio::FEffectConvolutionReverb::SetSettings(const FConvolutionReverbSettings & InSettings)
```

AST · строки 252–260

```
254 Вызывает Params.SetParams(InSettings)
256 Если (Reverb.IsValid())
258   Вызывает Reverb->SetSettings(InSettings)
```

<a id="sym-755448"></a>

## Audio::FEffectConvolutionReverb::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 262 · function

```
void Audio::FEffectConvolutionReverb::UpdateParameters()
```

AST · строки 262–269

```
264 Объявляет — Audio::FConvolutionReverbSettings NewSettings;
265 Если (Reverb.IsValid() && Params.GetParams(&NewSettings))
267   Вызывает Reverb->SetSettings(NewSettings)
```

<a id="sym-755449"></a>

## Audio::FEffectConvolutionReverb::SetSampleRate

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 271 · function

```
void Audio::FEffectConvolutionReverb::SetSampleRate(const float InSampleRate)
```

AST · строки 271–277

```
273 Объявляет — FScopeLock Lock(&ConvReverbInitDataCriticalSection);
275 Записывает в SampleRate значение InSampleRate
276 Записывает в ConvReverbInitData.TargetSampleRate значение SampleRate
```

<a id="sym-755450"></a>

## Audio::FEffectConvolutionReverb::SetInitData

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 279 · function

```
void Audio::FEffectConvolutionReverb::SetInitData(const FConvolutionReverbInitData & InData)
```

AST · строки 279–285

```
281 Объявляет — FScopeLock Lock(&ConvReverbInitDataCriticalSection);
283 Записывает в ConvReverbInitData значение InData
284 Записывает в ConvReverbInitData.TargetSampleRate значение SampleRate
```

<a id="sym-755451"></a>

## Audio::FEffectConvolutionReverb::SetReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 287 · function

```
void Audio::FEffectConvolutionReverb::SetReverb(TUniquePtr<Audio::FConvolutionReverb> InReverb)
```

AST · строки 287–290

```
289 Записывает в Reverb значение MoveTemp(InReverb)
```

<a id="sym-755452"></a>

## Audio::FEffectConvolutionReverb::SetBypass

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 292 · function

```
void Audio::FEffectConvolutionReverb::SetBypass(const bool InBypass)
```

Выполняет присваивание bBypass из InBypass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–295

```
294 Записывает в bBypass значение InBypass
```

<a id="sym-755453"></a>

## Audio::FEffectConvolutionReverb::UpdateChannelCount

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 297 · function

```
void Audio::FEffectConvolutionReverb::UpdateChannelCount(const int32 InNumInputChannels,const int32 InNumOutputChannels)
```

AST · строки 297–335

```
299 Объявляет — int32 ExpectedNumInputChannels = 0;
300 Объявляет — int32 ExpectedNumOutputChannels = 0;
302 Если (Reverb.IsValid())
304   Записывает в ExpectedNumInputChannels значение Reverb->GetNumInputChannels()
305   Записывает в ExpectedNumOutputChannels значение Reverb->GetNumOutputChannels()
309 Объявляет — const bool bNumChannelsMismatch = !IsChannelCountUpToDate(InNumInputChannels, InNumOutputChannels);
310 Объявляет — const bool bRequestedChannelCountIsValid = InNumInputChannels > 0 && InNumOutputChannels > 0;
312 Если (bNumChannelsMismatch && bRequestedChannelCountIsValid)
314   Объявляет — int32 NumInputChannelsTemp = NumInputChannels.Load();
315   Объявляет — int32 NumOutputChannelsTemp = NumOutputChannels.Load();
319   Объявляет — bool bShouldCreateNewAlgo = (NumInputChannelsTemp != InNumInputChannels) || (NumOutputChannelsTemp != InNumOutputChannels);
321   Если (bShouldCreateNewAlgo)
323     Вызывает UE_LOGF(LogSynthesis, Log, "Creating new convolution algorithm due to channel count update. Num Inputs %d -> %d. Num Outputs %d -> %d" , ExpectedNumInputChannels, InNumInputChannels, ExpectedNumOutputChannels, InNumOutputChannels)
328     Вызывает NumInputChannels.Store(InNumInputChannels)
329     Вызывает NumOutputChannels.Store(InNumOutputChannels)
332     Вызывает BuildReverb()
```

<a id="sym-755454"></a>

## Audio::FEffectConvolutionReverb::EnqueueNewReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 337 · function

```
void Audio::FEffectConvolutionReverb::EnqueueNewReverb(TUniquePtr<FConvolutionReverb> InReverb,const AudioConvReverbIntrinsics::FVersionData & InVersionData)
```

AST · строки 337–344

```
340 Объявляет — FScopeLock Lock(&VersionDataCriticalSection);
342 Записывает в QueuedVersionData значение InVersionData
343 Записывает в QueuedReverb значение MoveTemp(InReverb)
```

<a id="sym-755455"></a>

## Audio::FEffectConvolutionReverb::DequeueNewReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 346 · function

```
void Audio::FEffectConvolutionReverb::DequeueNewReverb()
```

AST · строки 346–354

```
348 Объявляет — FScopeLock Lock(&VersionDataCriticalSection);
350 Если (QueuedReverb.IsValid() && VersionData == QueuedVersionData)
352   Записывает в Reverb значение MoveTemp(QueuedReverb)
```

<a id="sym-755456"></a>

## Audio::FEffectConvolutionReverb::IsVersionCurrent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 356 · function

```
bool Audio::FEffectConvolutionReverb::IsVersionCurrent(const AudioConvReverbIntrinsics::FVersionData & InVersionData) const
```

AST · строки 356–361

```
358 Объявляет — FScopeLock VersionDataLock(&VersionDataCriticalSection);
360 Возвращает InVersionData == VersionData
```

<a id="sym-755457"></a>

## Audio::FEffectConvolutionReverb::UpdateVersion

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 363 · function

```
AudioConvReverbIntrinsics::FVersionData Audio::FEffectConvolutionReverb::UpdateVersion()
```

AST · строки 363–372

```
365 Объявляет — AudioConvReverbIntrinsics::FVersionData VersionDataCopy;
366 Объявляет — FScopeLock VersionDataLock(&VersionDataCriticalSection);
368 Операция — VersionData.ConvolutionID++
369 Записывает в VersionDataCopy значение VersionData
371 Возвращает VersionDataCopy
```

<a id="sym-755458"></a>

## Audio::FEffectConvolutionReverb::IsChannelCountUpToDate

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 374 · function

```
bool Audio::FEffectConvolutionReverb::IsChannelCountUpToDate(const int32 InNumInputChannels,const int32 InNumOutputChannels) const
```

AST · строки 374–385

```
376 Если (Reverb.IsValid() == false)
378   Возвращает false
381 Объявляет — const int32 ExpectedNumInputChannels = Reverb->GetNumInputChannels();
382 Объявляет — const int32 ExpectedNumOutputChannels = Reverb->GetNumOutputChannels();
384 Возвращает ExpectedNumInputChannels == InNumInputChannels && ExpectedNumOutputChannels == InNumOutputChannels
```

<a id="sym-755459"></a>

## Audio::FEffectConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EffectConvolutionReverb.cpp, строка 387 · function

```
void Audio::FEffectConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const float * InputAudio,int32 InNumOutputChannels,float * OutputAudio,const int32 InNumFrames)
```

AST · строки 387–410

```
389 Вызывает DequeueNewReverb()
391 Объявляет — const bool bShouldProcessConvReverb = !bBypass && Reverb.IsValid() && IsChannelCountUpToDate(InNumInputChannels, InNumOutputChannels);
393 Если (bShouldProcessConvReverb)
395   Вызывает UpdateParameters()
396   Вызывает Reverb->ProcessAudio(InNumInputChannels, InputAudio, InNumOutputChannels, OutputAudio, InNumFrames)
398 Иначе
398   Если (bBypass)
400     Вызывает FMemory::Memcpy(OutputAudio, InputAudio, InNumFrames * InNumOutputChannels * sizeof(float))
402   Иначе
405     Если (InNumFrames > 0)
407       Вызывает FMemory::Memzero(OutputAudio, InNumFrames * InNumOutputChannels * sizeof(float))
```

<a id="sym-755460"></a>

## Audio::FEpicSynth1Voice::FEpicSynth1Voice

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 10 · function

```
Audio::FEpicSynth1Voice::FEpicSynth1Voice()
```

AST · строки 10–27

```
11 Инициализирует — : CurrentFilter(nullptr) , MidiNote(INDEX_NONE) , VoiceId(INDEX_NONE) , ControlSampleCount(0) , DurationSampleCount(-1) , CurrentSampleCount(0) , VoiceGeneration(INDEX_NONE) , ParentSynth(nullptr) , bIsFinished(true) , bIsActive(false)
22 Записывает в CurrentPatchType[0] значение ESynthLFOPatchType::PatchToNone
23 Записывает в CurrentPatchType[1] значение ESynthLFOPatchType::PatchToNone
25 Записывает в CurrentModPatchType значение ESynthModEnvPatch::PatchToNone
26 Записывает в CurrentModBiasPatchType значение ESynthModEnvBiasPatch::PatchToNone
```

<a id="sym-755461"></a>

## Audio::FEpicSynth1Voice::~FEpicSynth1Voice

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 29 · function

```
Audio::FEpicSynth1Voice::~FEpicSynth1Voice()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-755462"></a>

## Audio::FEpicSynth1Voice::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 34 · function

```
void Audio::FEpicSynth1Voice::Init(FEpicSynth1 * InParentSynth,const int32 InVoiceId)
```

AST · строки 34–305

```
36 Записывает в ParentSynth значение InParentSynth
37 Записывает в VoiceId значение InVoiceId
38 Записывает в ControlSampleCount значение 0
40 Вызывает PortamentoFrequency.Init(ParentSynth->SampleRate)
42 Объявляет — const float SampleRate = ParentSynth->SampleRate;
43 Объявляет — const float ControlSampleRate = ParentSynth->ControlSampleRate;
44 Объявляет — const EFilter::Type FilterType = ParentSynth->FilterType;
45 Объявляет — const float BaseFilterFreq = ParentSynth->BaseFilterFreq;
47 Объявляет — FModulationMatrix* ModMatrix = &ParentSynth->ModMatrix;
49 Цикл — for (int32 i = 0; i < NumLFOs; ++i)
51   Вызывает LFO[i].Init(ControlSampleRate, VoiceId, ModMatrix)
52   Вызывает LFO[i].SetBipolar(false)
54 Вызывает GainEnv.Init(ControlSampleRate, VoiceId, ModMatrix)
55 Вызывает ModEnv.Init(ControlSampleRate, VoiceId, ModMatrix)
57 Цикл — for (int32 i = 0; i < NumOscillators; ++i)
59   Вызывает Oscil[i].Init(SampleRate, VoiceId, ModMatrix)
60   Вызывает OscilPan[i].Init(VoiceId, ModMatrix)
64 Вызывает Oscil[0].SetFollowerOsc(&Oscil[1])
66 Вызывает Amp.Init(VoiceId, ModMatrix)
68 Вызывает OnePoleFilter.Init(SampleRate, 2, VoiceId, ModMatrix)
69 Вызывает OnePoleFilter.SetFilterType(FilterType)
70 Вызывает OnePoleFilter.SetFrequency(BaseFilterFreq)
72 Вызывает StateVarFilter.Init(SampleRate, 2, VoiceId, ModMatrix)
73 Вызывает StateVarFilter.SetFilterType(FilterType)
74 Вызывает StateVarFilter.SetFrequency(BaseFilterFreq)
76 Вызывает LadderFilter.Init(SampleRate, 2, VoiceId, ModMatrix)
77 Вызывает LadderFilter.SetFilterType(FilterType)
78 Вызывает LadderFilter.SetFrequency(BaseFilterFreq)
80 Записывает в CurrentFilter значение &OnePoleFilter
84 Объявляет — FPatchDestination OscilFreqDest[NumOscillators];
85 Объявляет — FPatchDestination OscilPWDest[NumOscillators];
87 Цикл — for (int32 i = 0; i < NumOscillators; ++i)
89   Записывает в OscilFreqDest[i] значение Oscil[i].GetModDestFrequency()
90   Записывает в OscilPWDest[i] значение Oscil[i].GetModDestPulseWidth()
94 Объявляет — FPatchDestination Filter_OnePole_Freq = OnePoleFilter.GetModDestCutoffFrequency();
95 Объявляет — FPatchDestination Filter_StateVar_Freq = StateVarFilter.GetModDestCutoffFrequency();
96 Объявляет — FPatchDestination Filter_Ladder_Freq = LadderFilter.GetModDestCutoffFrequency();
97 Объявляет — FPatchDestination Filter_StateVar_Q = StateVarFilter.GetModDestQ();
98 Объявляет — FPatchDestination Filter_Ladder_Q = LadderFilter.GetModDestQ();
99 Объявляет — FPatchDestination Amp_GainEnv = Amp.GetModDestGainEnv();
100 Объявляет — FPatchDestination Amp_Gain = Amp.GetModDestGainScale();
101 Объявляет — FPatchDestination Amp_Pan = Amp.GetModDestPan();
103 Объявляет — FPatchDestination LFO1Freq = LFO[0].GetModDestFrequency();
104 Объявляет — FPatchDestination LFO2Freq = LFO[1].GetModDestFrequency();
105 Объявляет — FPatchDestination LFO1Gain = LFO[0].GetModDestGain();
106 Объявляет — FPatchDestination LFO2Gain = LFO[1].GetModDestGain();
108 Объявляет — FPatch* Patch = nullptr;
110 Объявляет — FPatchSource ModEnv_ModSourceEnv = ModEnv.GetModSourceEnv();
111 Объявляет — FPatchSource ModEnv_ModSourceBiasEnv = ModEnv.GetModSourceBiasEnv();
114 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToOscFreq]
115 Записывает в Patch->bEnabled значение false
116 Записывает в Patch->Source значение ModEnv_ModSourceEnv
117 Вызывает Patch->Destinations.Add(OscilFreqDest[0])
118 Вызывает Patch->Destinations.Add(OscilFreqDest[1])
119 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToOscFreq")
120 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
122 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToFilterFreq]
123 Записывает в Patch->bEnabled значение false
124 Записывает в Patch->Source значение ModEnv_ModSourceEnv
125 Вызывает Patch->Destinations.Add(Filter_OnePole_Freq)
126 Вызывает Patch->Destinations.Add(Filter_StateVar_Freq)
127 Вызывает Patch->Destinations.Add(Filter_Ladder_Freq)
128 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToFilterFreq")
129 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
131 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToFilterQ]
132 Записывает в Patch->bEnabled значение false
133 Записывает в Patch->Source значение ModEnv_ModSourceEnv
134 Вызывает Patch->Destinations.Add(Filter_StateVar_Q)
135 Вызывает Patch->Destinations.Add(Filter_Ladder_Q)
136 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToFilterQ")
137 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
139 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToLFO1Gain]
140 Записывает в Patch->bEnabled значение false
141 Записывает в Patch->Source значение ModEnv_ModSourceEnv
142 Вызывает Patch->Destinations.Add(LFO1Gain)
143 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToLFO1Gain")
144 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
146 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToLFO2Gain]
147 Записывает в Patch->bEnabled значение false
148 Записывает в Patch->Source значение ModEnv_ModSourceEnv
149 Вызывает Patch->Destinations.Add(LFO2Gain)
150 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToLFO2Gain")
151 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
153 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToLFO1Freq]
154 Записывает в Patch->bEnabled значение false
155 Записывает в Patch->Source значение ModEnv_ModSourceEnv
156 Вызывает Patch->Destinations.Add(LFO1Freq)
157 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToLFO1Freq")
158 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
160 Записывает в Patch значение &ModEnvPatches[(int32)ESynthModEnvPatch::PatchToLFO2Freq]
161 Записывает в Patch->bEnabled значение false
162 Записывает в Patch->Source значение ModEnv_ModSourceEnv
163 Вызывает Patch->Destinations.Add(LFO1Freq)
164 Вызывает Patch->SetName("ESynthModEnvPatch::PatchToLFO2Freq")
165 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
167 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToOscFreq]
168 Записывает в Patch->bEnabled значение false
169 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
170 Вызывает Patch->Destinations.Add(OscilFreqDest[0])
171 Вызывает Patch->Destinations.Add(OscilFreqDest[1])
172 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToOscFreq")
173 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
175 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToFilterFreq]
176 Записывает в Patch->bEnabled значение false
177 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
178 Вызывает Patch->Destinations.Add(Filter_OnePole_Freq)
179 Вызывает Patch->Destinations.Add(Filter_StateVar_Freq)
180 Вызывает Patch->Destinations.Add(Filter_Ladder_Freq)
181 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToFilterFreq")
182 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
184 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToFilterQ]
185 Записывает в Patch->bEnabled значение false
186 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
187 Вызывает Patch->Destinations.Add(Filter_StateVar_Q)
188 Вызывает Patch->Destinations.Add(Filter_Ladder_Q)
189 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToFilterQ")
190 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
192 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToLFO1Gain]
193 Записывает в Patch->bEnabled значение false
194 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
195 Вызывает Patch->Destinations.Add(LFO1Gain)
196 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToLFO1Gain")
197 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
199 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToLFO2Gain]
200 Записывает в Patch->bEnabled значение false
201 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
202 Вызывает Patch->Destinations.Add(LFO2Gain)
203 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToLFO2Gain")
204 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
206 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToLFO1Freq]
207 Записывает в Patch->bEnabled значение false
208 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
209 Вызывает Patch->Destinations.Add(LFO1Freq)
210 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToLFO1Freq")
211 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
213 Записывает в Patch значение &ModEnvBiasPatches[(int32)ESynthModEnvBiasPatch::PatchToLFO2Freq]
214 Записывает в Patch->bEnabled значение false
215 Записывает в Patch->Source значение ModEnv_ModSourceBiasEnv
216 Вызывает Patch->Destinations.Add(LFO1Freq)
217 Вызывает Patch->SetName("ESynthModEnvBiasPatch::PatchToLFO2Freq")
218 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
221 Цикл — for (int32 i = 0; i < NumLFOs; ++i)
223   Объявляет — FPatchSource NormalPhasePatchSource = LFO[i].GetModSourceNormalPhase();
225   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToGain]
226   Записывает в Patch->bEnabled значение false
227   Записывает в Patch->Source значение NormalPhasePatchSource
228   Вызывает Patch->Destinations.Add(Amp_Gain)
229   Вызывает Patch->SetName("ELFOPatch::PatchToGain")
231   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
233   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToOscFreq]
234   Записывает в Patch->bEnabled значение false
235   Записывает в Patch->Source значение NormalPhasePatchSource
236   Вызывает Patch->SetName("ELFOPatch::PatchToOscFreq")
238   Цикл — for (int32 OscIndex = 0; OscIndex < NumOscillators; ++OscIndex)
240     Вызывает Patch->Destinations.Add(OscilFreqDest[OscIndex])
242   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
244   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToOscPulseWidth]
245   Записывает в Patch->bEnabled значение false
246   Записывает в Patch->Source значение NormalPhasePatchSource
247   Вызывает Patch->SetName("ELFOPatch::PatchToOscPulseWidth")
249   Цикл — for (int32 OscIndex = 0; OscIndex < NumOscillators; ++OscIndex)
251     Вызывает Patch->Destinations.Add(OscilPWDest[OscIndex])
253   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
255   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToFilterFreq]
256   Записывает в Patch->bEnabled значение false
257   Записывает в Patch->Source значение NormalPhasePatchSource
258   Вызывает Patch->Destinations.Add(Filter_OnePole_Freq)
259   Вызывает Patch->Destinations.Add(Filter_StateVar_Freq)
260   Вызывает Patch->Destinations.Add(Filter_Ladder_Freq)
262   Вызывает Patch->SetName("ELFOPatch::PatchToFilterFreq")
263   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
265   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToFilterQ]
266   Записывает в Patch->bEnabled значение false
267   Записывает в Patch->Source значение NormalPhasePatchSource
268   Вызывает Patch->Destinations.Add(Filter_StateVar_Q)
269   Вызывает Patch->Destinations.Add(Filter_Ladder_Q)
271   Вызывает Patch->SetName("ELFOPatch::PatchToFilterQ")
272   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
275   Записывает в Patch значение &LFOPatches[i][(int32)ESynthLFOPatchType::PatchToOscPan]
276   Записывает в Patch->bEnabled значение false
277   Записывает в Patch->Source значение NormalPhasePatchSource
278   Вызывает Patch->Destinations.Add(Amp_Pan)
279   Вызывает Patch->SetName("ELFOPatch::PatchToOscPan")
280   Вызывает ModMatrix->AddPatch(VoiceId, Patch)
284 Записывает в Patch значение &LFOPatches[0][(int32)ESynthLFOPatchType::PatchLFO1ToLFO2Frequency]
285 Записывает в Patch->bEnabled значение false
286 Записывает в Patch->Source значение LFO[0].GetModSourceNormalPhase()
287 Вызывает Patch->Destinations.Add(LFO2Freq)
288 Вызывает Patch->SetName("ELFOPatch::PatchLFO1ToLFO2Frequency")
289 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
292 Записывает в Patch значение &LFOPatches[0][(int32)ESynthLFOPatchType::PatchLFO1ToLFO2Gain]
293 Записывает в Patch->bEnabled значение false
294 Записывает в Patch->Source значение LFO[0].GetModSourceNormalPhase()
295 Вызывает Patch->Destinations.Add(LFO2Gain)
296 Вызывает Patch->SetName("ELFOPatch::PatchLFO1ToLFO2Frequency")
297 Вызывает ModMatrix->AddPatch(VoiceId, Patch)
300 Записывает в Env_To_Amp.bEnabled значение true
301 Записывает в Env_To_Amp.Source значение GainEnv.GetModSourceEnv()
302 Вызывает Env_To_Amp.Destinations.Add(Amp_GainEnv)
303 Вызывает Env_To_Amp.SetName("PatchEnvToAmp")
304 Вызывает ModMatrix->AddPatch(VoiceId, &Env_To_Amp)
```

<a id="sym-755463"></a>

## Audio::FEpicSynth1Voice::GetPatchSource

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 307 · function

```
FPatchSource Audio::FEpicSynth1Voice::GetPatchSource(ESynth1PatchSource PatchSource)
```

AST · строки 307–326

```
309 Выбор ветви — switch (PatchSource)
311   Ветка ESynth1PatchSource::LFO1
312     Возвращает LFO[0].GetModSourceNormalPhase()
314   Ветка ESynth1PatchSource::LFO2
315     Возвращает LFO[1].GetModSourceNormalPhase()
317   Ветка ESynth1PatchSource::Envelope
318     Возвращает ModEnv.GetModSourceEnv()
320   Ветка ESynth1PatchSource::BiasEnvelope
321     Возвращает ModEnv.GetModSourceBiasEnv()
323   Ветка default
324     Возвращает FPatchSource()
```

<a id="sym-755464"></a>

## Audio::FEpicSynth1Voice::GetPatchDestinations

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 328 · function

```
void Audio::FEpicSynth1Voice::GetPatchDestinations(ESynth1PatchDestination PatchDestination,TArray<FPatchDestination> & Destinations)
```

AST · строки 328–395

```
330 Выбор ветви — switch (PatchDestination)
332   Ветка ESynth1PatchDestination::Osc1Gain
333     Вызывает Destinations.Add(Oscil[0].GetModDestGain())
334     Завершает вызов без значения
336   Ветка ESynth1PatchDestination::Osc1Frequency
337     Вызывает Destinations.Add(Oscil[0].GetModDestFrequency())
338     Завершает вызов без значения
340   Ветка ESynth1PatchDestination::Osc1Pulsewidth
341     Вызывает Destinations.Add(Oscil[0].GetModDestPulseWidth())
342     Завершает вызов без значения
344   Ветка ESynth1PatchDestination::Osc2Gain
345     Вызывает Destinations.Add(Oscil[1].GetModDestGain())
346     Завершает вызов без значения
348   Ветка ESynth1PatchDestination::Osc2Frequency
349     Вызывает Destinations.Add(Oscil[1].GetModDestFrequency())
350     Завершает вызов без значения
352   Ветка ESynth1PatchDestination::Osc2Pulsewidth
353     Вызывает Destinations.Add(Oscil[1].GetModDestPulseWidth())
354     Завершает вызов без значения
356   Ветка ESynth1PatchDestination::FilterFrequency
357     Вызывает Destinations.Add(OnePoleFilter.GetModDestCutoffFrequency())
358     Вызывает Destinations.Add(StateVarFilter.GetModDestCutoffFrequency())
359     Вызывает Destinations.Add(LadderFilter.GetModDestCutoffFrequency())
360     Завершает вызов без значения
362   Ветка ESynth1PatchDestination::FilterQ
363     Вызывает Destinations.Add(OnePoleFilter.GetModDestQ())
364     Вызывает Destinations.Add(StateVarFilter.GetModDestQ())
365     Вызывает Destinations.Add(LadderFilter.GetModDestQ())
366     Завершает вызов без значения
368   Ветка ESynth1PatchDestination::Gain
369     Вызывает Destinations.Add(Amp.GetModDestGainScale())
370     Завершает вызов без значения
372   Ветка ESynth1PatchDestination::Pan
373     Вызывает Destinations.Add(Amp.GetModDestPan())
374     Завершает вызов без значения
376   Ветка ESynth1PatchDestination::LFO1Frequency
377     Вызывает Destinations.Add(LFO[0].GetModDestFrequency())
378     Завершает вызов без значения
380   Ветка ESynth1PatchDestination::LFO1Gain
381     Вызывает Destinations.Add(LFO[0].GetModDestGain())
382     Завершает вызов без значения
384   Ветка ESynth1PatchDestination::LFO2Frequency
385     Вызывает Destinations.Add(LFO[1].GetModDestFrequency())
386     Завершает вызов без значения
388   Ветка ESynth1PatchDestination::LFO2Gain
389     Вызывает Destinations.Add(LFO[1].GetModDestGain())
390     Завершает вызов без значения
392   Ветка default
393     Завершает вызов без значения
```

<a id="sym-755465"></a>

## Audio::FEpicSynth1Voice::ClearPatches

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 397 · function

```
void Audio::FEpicSynth1Voice::ClearPatches()
```

AST · строки 397–408

```
400 Объявляет — FModulationMatrix* ModMatrix = &ParentSynth->ModMatrix;
401 Перебор — for (auto PatchEntry : DynamicPatches)
403   Объявляет — TSharedPtr<FPatch> NewPatch = PatchEntry.Value;
404   Вызывает ModMatrix->RemovePatch(VoiceId, NewPatch.Get())
407 Вызывает DynamicPatches.Reset()
```

<a id="sym-755466"></a>

## Audio::FEpicSynth1Voice::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 410 · function

```
bool Audio::FEpicSynth1Voice::CreatePatch(const FPatchId PatchId,const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnableByDefault)
```

AST · строки 410–438

```
412 Объявляет — FModulationMatrix& ModMatrix = ParentSynth->ModMatrix;
413 Если (DynamicPatches.Contains(PatchId.Id))
415   Возвращает false
418 Объявляет — TSharedPtr<FPatch> NewPatch = TSharedPtr<FPatch>(new FPatch);
419 Записывает в NewPatch->bEnabled значение bEnableByDefault
420 Записывает в NewPatch->Source значение GetPatchSource(PatchSource)
421 Цикл — for (int32 i = 0; i < PatchCables.Num(); ++i)
423   Объявляет — TArray<FPatchDestination> Destinations;
424   Вызывает GetPatchDestinations(PatchCables[i].Destination, Destinations)
426   Цикл — for (int32 j = 0; j < Destinations.Num(); ++j)
428     Записывает в Destinations[j].Depth значение PatchCables[i].Depth
431   Вызывает NewPatch->Destinations.Append(Destinations)
433 Вызывает DynamicPatches.Add(PatchId.Id, NewPatch)
435 Вызывает ModMatrix.AddPatch(VoiceId, NewPatch.Get())
437 Возвращает true
```

<a id="sym-755467"></a>

## Audio::FEpicSynth1Voice::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 440 · function

```
bool Audio::FEpicSynth1Voice::SetEnablePatch(const FPatchId PatchId,const bool bIsEnabled)
```

AST · строки 440–449

```
442 Объявляет — TSharedPtr<FPatch>* Patch = DynamicPatches.Find(PatchId.Id);
443 Если (Patch)
445   Записывает в (*Patch)->bEnabled значение bIsEnabled
446   Возвращает true
448 Возвращает false
```

<a id="sym-755468"></a>

## Audio::FEpicSynth1Voice::Reset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 451 · function

```
void Audio::FEpicSynth1Voice::Reset()
```

AST · строки 451–468

```
453 Записывает в bIsFinished значение true
454 Записывает в bIsActive значение false
455 Записывает в VoiceGeneration значение INDEX_NONE
457 Цикл — for (int32 i = 0; i < NumOscillators; ++i)
459   Вызывает Oscil[i].Reset()
460   Вызывает OscilPan[i].Reset()
463 Вызывает OnePoleFilter.Reset()
464 Вызывает StateVarFilter.Reset()
465 Вызывает LadderFilter.Reset()
467 Вызывает Amp.Reset()
```

<a id="sym-755469"></a>

## Audio::FEpicSynth1Voice::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 470 · function

```
void Audio::FEpicSynth1Voice::NoteOn(const uint32 InMidiNote,const float InVelocity,const float InDurationSec)
```

AST · строки 470–522

```
472 Записывает в bIsActive значение true
473 Записывает в bIsFinished значение false
474 Записывает в ControlSampleCount значение 0
475 Записывает в CurrentSampleCount значение 0
478 Записывает в DurationSampleCount значение -1
479 Если (InDurationSec > 0.0f)
481   Записывает в DurationSampleCount значение (int32)(InDurationSec * ParentSynth->SampleRate)
485 Записывает в VoiceGeneration значение ParentSynth->VoiceGeneration++
488 Объявляет — const float StartingFrequency = GetFrequencyFromMidi((float)ParentSynth->LastMidiNote);
489 Объявляет — const float EndingFrequency = GetFrequencyFromMidi((float)InMidiNote);
491 Вызывает PortamentoFrequency.SetValueRange(StartingFrequency, EndingFrequency, ParentSynth->Portamento)
494 Если (!Oscil[0].IsPlaying())
496   Вызывает Amp.Reset()
498   Вызывает Amp.SetVelocity(InVelocity)
500   Цикл — for (int32 i = 0; i < NumOscillators; ++i)
502     Вызывает Oscil[i].Start()
505 Иначе
505   Если (GainEnv.IsRetrigger())
507     Вызывает Amp.SetVelocity(InVelocity)
511 Цикл — for (int32 i = 0; i < NumLFOs; ++i)
513   Вызывает LFO[i].Start()
517 Вызывает GainEnv.Start()
518 Вызывает ModEnv.Start()
521 Записывает в MidiNote значение InMidiNote
```

<a id="sym-755470"></a>

## Audio::FEpicSynth1Voice::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 524 · function

```
void Audio::FEpicSynth1Voice::NoteOff(const uint32 InMidiNote,const bool bAllNotesOff)
```

AST · строки 524–540

```
527 Записывает в DurationSampleCount значение -1
529 Если (!IsFinished() && (MidiNote == InMidiNote || bAllNotesOff))
531   Вызывает GainEnv.Stop()
532   Вызывает ModEnv.Stop()
534   Если (GainEnv.IsDone())
536     Записывает в bIsFinished значение true
537     Вызывает Amp.Reset()
```

<a id="sym-755471"></a>

## Audio::FEpicSynth1Voice::Kill

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 542 · function

```
void Audio::FEpicSynth1Voice::Kill()
```

AST · строки 542–560

```
544 Цикл — for (int32 i = 0; i < NumOscillators; ++i)
546   Вызывает Oscil[i].Stop()
549 Цикл — for (int32 i = 0; i < NumLFOs; ++i)
551   Вызывает LFO[i].Stop()
554 Вызывает GainEnv.Kill()
555 Вызывает ModEnv.Kill()
556 Вызывает Amp.Reset()
557 Записывает в bIsActive значение false
558 Записывает в bIsFinished значение true
559 Записывает в VoiceGeneration значение INDEX_NONE
```

<a id="sym-755472"></a>

## Audio::FEpicSynth1Voice::Shutdown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 562 · function

```
void Audio::FEpicSynth1Voice::Shutdown()
```

AST · строки 562–568

```
564 Вызывает GainEnv.Shutdown()
565 Вызывает ModEnv.Shutdown()
566 Вызывает Amp.Reset()
567 Записывает в VoiceGeneration значение INDEX_NONE
```

<a id="sym-755473"></a>

## Audio::FEpicSynth1Voice::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 570 · function

```
void Audio::FEpicSynth1Voice::SetLFOPatch(const int32 InLFOIndex,const ESynthLFOPatchType InPatchType)
```

AST · строки 570–582

```
572 Цикл — for (int32 i = 0; i < (int32)ESynthLFOPatchType::Count; ++i)
574   Записывает в LFOPatches[InLFOIndex][i].bEnabled значение false
577 Если (InPatchType != ESynthLFOPatchType::PatchToNone)
579   Записывает в LFOPatches[InLFOIndex][(int32)InPatchType].bEnabled значение true
581 Записывает в CurrentPatchType[InLFOIndex] значение InPatchType
```

<a id="sym-755474"></a>

## Audio::FEpicSynth1Voice::SetEnvModPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 584 · function

```
void Audio::FEpicSynth1Voice::SetEnvModPatch(const ESynthModEnvPatch InPatchType)
```

AST · строки 584–596

```
586 Цикл — for (int32 i = 0; i < (int32)ESynthModEnvPatch::Count; ++i)
588   Записывает в ModEnvPatches[i].bEnabled значение false
591 Если (InPatchType != ESynthModEnvPatch::PatchToNone)
593   Записывает в ModEnvPatches[(int32)InPatchType].bEnabled значение true
595 Записывает в CurrentModPatchType значение InPatchType
```

<a id="sym-755475"></a>

## Audio::FEpicSynth1Voice::SetEnvModBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 598 · function

```
void Audio::FEpicSynth1Voice::SetEnvModBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

AST · строки 598–610

```
600 Цикл — for (int32 i = 0; i < (int32)ESynthModEnvBiasPatch::Count; ++i)
602   Записывает в ModEnvBiasPatches[i].bEnabled значение false
605 Если (InPatchType != ESynthModEnvBiasPatch::PatchToNone)
607   Записывает в ModEnvBiasPatches[(int32)InPatchType].bEnabled значение true
609 Записывает в CurrentModBiasPatchType значение InPatchType
```

<a id="sym-755476"></a>

## Audio::FEpicSynth1Voice::Generate

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 612 · function

```
void Audio::FEpicSynth1Voice::Generate(float OutSamples[2])
```

AST · строки 612–736

```
614 Если (GainEnv.IsDone())
616   Вызывает ModEnv.Kill()
617   Записывает в bIsFinished значение true
618   Завершает вызов без значения
621 Цикл — for (int32 i = 0; i < 2; ++i)
623   Вызывает Oscil[i].SetFrequency(PortamentoFrequency.GetNextValue())
626 Объявляет — FModulationMatrix* ModMatrix = &ParentSynth->ModMatrix;
629 Записывает в ControlSampleCount значение ControlSampleCount & (ParentSynth->ControlSamplePeriod - 1)
630 Если (ControlSampleCount == 0)
632   Вызывает GainEnv.Generate()
633   Вызывает ModEnv.Generate()
635   Вызывает ModMatrix->Update(VoiceId, 0)
637   Вызывает LFO[0].Update()
638   Вызывает LFO[0].Generate()
640   Вызывает LFO[1].Update()
641   Вызывает LFO[1].Generate()
643   Вызывает ModMatrix->Update(VoiceId, 1)
645   Вызывает Oscil[0].Update()
646   Вызывает Oscil[1].Update()
648   Вызывает OscilPan[0].Update()
649   Вызывает OscilPan[1].Update()
650   Вызывает Amp.Update()
653 Операция — ++ControlSampleCount
655 Ветка препроцессора — #if !SYNTH_DEBUG_MODE
656   Вызывает CurrentFilter->Update()
660 Ветка препроцессора — #if 0
661   Объявляет — float SampleInput = 0.0f;
662   Цикл — for (int32 i = 0; i < 2; ++i)
664     Обновляет SampleInput операцией += с 0.5f * Oscil[i].Generate()
667   Вызывает Amp.GetGain(SampleInput, &OutSamples[0], &OutSamples[1])
668   Ветка препроцессора — #else
669     Если (ParentSynth->bIsUnison)
671       Объявляет — float SampleInput = 0.0f;
672       Цикл — for (int32 i = 0; i < 2; ++i)
674         Обновляет SampleInput операцией += с 0.5f * Oscil[i].Generate()
677       Вызывает Amp.ProcessAudio(SampleInput, &OutSamples[0], &OutSamples[1])
679     Иначе
684       Объявляет — float LeftSampleInput = 0.5f * Oscil[0].Generate();
685       Объявляет — float RightSampleInput = 0.5f * Oscil[1].Generate();
688       Объявляет — float LeftOscLeftOut = 0.0f;
689       Объявляет — float LeftOscRightOut = 0.0f;
690       Вызывает OscilPan[0].ProcessAudio(LeftSampleInput, &LeftOscLeftOut, &LeftOscRightOut)
693       Объявляет — float RightOscLeftOut = 0.0f;
694       Объявляет — float RightOscRightOut = 0.0f;
695       Вызывает OscilPan[1].ProcessAudio(RightSampleInput, &RightOscLeftOut, &RightOscRightOut)
698       Записывает в LeftSampleInput значение LeftOscLeftOut + RightOscLeftOut
699       Записывает в RightSampleInput значение LeftOscRightOut + RightOscRightOut
702       Вызывает Amp.ProcessAudio(LeftSampleInput, RightSampleInput, &OutSamples[0], &OutSamples[1])
707 Ветка препроцессора — #if !SYNTH_DEBUG_MODE
708   Вызывает CurrentFilter->ProcessAudioFrame(OutSamples, OutSamples)
711 Если (GainEnv.IsDone())
713   Вызывает ModEnv.Kill()
715   Вызывает Oscil[0].Stop()
716   Вызывает Oscil[1].Stop()
718   Вызывает LFO[0].Stop()
719   Вызывает LFO[1].Stop()
722   Записывает в bIsFinished значение true
726 Если (DurationSampleCount > 0)
728   Операция — ++CurrentSampleCount
729   Если (CurrentSampleCount > DurationSampleCount)
732     Вызывает NoteOff(MidiNote)
733     Записывает в DurationSampleCount значение -1
```

<a id="sym-755477"></a>

## Audio::FEpicSynth1::FEpicSynth1

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 738 · function

```
Audio::FEpicSynth1::FEpicSynth1()
```

AST · строки 738–760

```
739 Инициализирует — : MaxNumVoices(1) , NumVoices(MaxNumVoices) , NumActiveVoices(0) , NumStoppingVoices(8) , LastVoice(nullptr) , SampleRate(44100.0f) , ControlSampleRate(0.0f) , ControlSamplePeriod(256) , Portamento(0.0f) , LastMidiNote(0) , VoiceGeneration(0) , BaseFilterFreq(0.5f*SampleRate) , FilterFreqMod(0.0f) , BaseFilterQ(1.5f) , FilterQMod(0.0f) , FilterType(EFilter::LowPass) , FilterAlgorithm(ESynthFilterAlgorithm::OnePole) , bIsUnison(false) , bIsStereoEnabled(true) , bIsChorusEnabled(true)
759 Пустое тело функции.
```

<a id="sym-755478"></a>

## Audio::FEpicSynth1::~FEpicSynth1

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 762 · function

```
Audio::FEpicSynth1::~FEpicSynth1()
```

AST · строки 762–769

```
764 Цикл — for (int32 i = 0; i < Voices.Num(); ++i)
766   Операция — delete Voices[i]
767   Записывает в Voices[i] значение nullptr
```

<a id="sym-755479"></a>

## Audio::FEpicSynth1::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 771 · function

```
void Audio::FEpicSynth1::Init(const float InSampleRate,const int32 InNumVoices)
```

AST · строки 771–798

```
774 Ветка препроцессора — #if SYNTH_DEBUG_MODE
775   Записывает в MaxNumVoices значение 4
776   Ветка препроцессора — #else
777     Записывает в MaxNumVoices значение FMath::Max(InNumVoices, 1)
780 Записывает в NumVoices значение 1
781 Записывает в SampleRate значение InSampleRate
783 Вызывает ModMatrix.Init(MaxNumVoices + NumStoppingVoices)
785 Записывает в ControlSampleRate значение SampleRate / ControlSamplePeriod
787 Цикл — for (int32 VoiceId = 0; VoiceId < MaxNumVoices + NumStoppingVoices; ++VoiceId)
789   Вызывает FreeVoices.Push(VoiceId)
791   Объявляет — const int32 Index = Voices.Add(new FEpicSynth1Voice());
792   Объявляет — FEpicSynth1Voice* NewVoice = Voices[Index];
793   Вызывает NewVoice->Init(this, VoiceId)
796 Вызывает StereoDelay.Init(SampleRate, 2.0f)
797 Вызывает Chorus.Init(InSampleRate, 2.0f)
```

<a id="sym-755480"></a>

## Audio::FEpicSynth1::SetMonoMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 800 · function

```
void Audio::FEpicSynth1::SetMonoMode(const bool bInIsMonoMode)
```

AST · строки 800–812

```
802 Если (bInIsMonoMode)
804   Записывает в NumVoices значение 1
806   Вызывает StopAllVoicesExceptNewest()
808 Иначе
810   Записывает в NumVoices значение MaxNumVoices
```

<a id="sym-755481"></a>

## Audio::FEpicSynth1::StopAllVoicesExceptNewest

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 814 · function

```
void Audio::FEpicSynth1::StopAllVoicesExceptNewest()
```

AST · строки 814–825

```
816 Объявляет — const uint32 LastGeneration = VoiceGeneration - 1;
817 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
819   Если (Voices[VoiceId]->IsActive() && Voices[VoiceId]->GetGeneration() != LastGeneration)
821     Вызывает Voices[VoiceId]->Kill()
822     Вызывает FreeVoices.Push(VoiceId)
```

<a id="sym-755482"></a>

## Audio::FEpicSynth1::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 827 · function

```
void Audio::FEpicSynth1::NoteOn(const uint32 InMidiNote,const float InVelocity,const float Duration)
```

AST · строки 827–903

```
829 Объявляет — FEpicSynth1Voice* Voice = nullptr;
832 Если (NumVoices == 1)
834   Если (LastVoice)
836     Записывает в Voice значение LastVoice
838   Иначе
840     Объявляет — const int32 VoiceIndex = FreeVoices.Pop();
841     Записывает в Voice значение Voices[VoiceIndex]
842     Записывает в LastVoice значение Voice
843     Операция — ++NumActiveVoices
846 Иначе
848   Объявляет — const int32 VoicesLeft = MaxNumVoices - NumActiveVoices;
849   Если (VoicesLeft >= FreeVoices.Num())
851     Вызывает UE_LOGF(LogSynthesis, Warning, "Not enough voices left.")
852     Завершает вызов без значения
855   Объявляет — int32 VoiceId = INDEX_NONE;
856   Если (VoicesLeft > 0)
858     Записывает в VoiceId значение FreeVoices.Pop()
859     Записывает в Voice значение Voices[VoiceId]
861   Иначе
861     Если (FreeVoices.Num() > 0)
863       Объявляет — uint32 OldestId = GetOldestPlayingId();
864       Если (OldestId < (uint32)Voices.Num())
866         Вызывает Voices[OldestId]->Shutdown()
868       Записывает в VoiceId значение FreeVoices.Pop()
869       Записывает в Voice значение Voices[VoiceId]
871     Иначе
873       Объявляет — uint32 OldestId = GetOldestPlayingId();
874       Если (OldestId < (uint32)Voices.Num())
876         Вызывает Voices[OldestId]->Kill()
877         Операция — --NumActiveVoices
879         Записывает в VoiceId значение OldestId
880         Записывает в Voice значение Voices[OldestId]
885   Если (VoiceId == INDEX_NONE && Voices.Num() > 0)
887     Вызывает Voices[0]->Kill()
888     Записывает в VoiceId значение 0
889     Записывает в Voice значение Voices[0]
892   Операция — ++NumActiveVoices
896 Ветка препроцессора — #if SYNTH_DEBUG_MODE
897   Вызывает Voice->NoteOn(InMidiNote, 100, Duration)
898   Ветка препроцессора — #else
899     Вызывает Voice->NoteOn(InMidiNote, InVelocity, Duration)
902 Записывает в LastMidiNote значение InMidiNote
```

<a id="sym-755483"></a>

## Audio::FEpicSynth1::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 905 · function

```
void Audio::FEpicSynth1::NoteOff(const uint32 InMidiNote,const bool bAllNotesOff,const bool bKillAllNotes)
```

AST · строки 905–923

```
908 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
910   Если (bKillAllNotes)
912     Вызывает Voices[VoiceId]->Kill()
914   Иначе
914     Если (bAllNotesOff)
916       Вызывает Voices[VoiceId]->NoteOff(InMidiNote, bAllNotesOff)
918     Иначе
920       Вызывает Voices[VoiceId]->NoteOff(InMidiNote)
```

<a id="sym-755484"></a>

## Audio::FEpicSynth1::SetOscType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 925 · function

```
void Audio::FEpicSynth1::SetOscType(const int32 InOscIndex,const EOsc::Type InOscType)
```

AST · строки 925–934

```
927 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
929   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
931     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetType(InOscType)
```

<a id="sym-755485"></a>

## Audio::FEpicSynth1::SetOscGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 936 · function

```
void Audio::FEpicSynth1::SetOscGain(const int32 InOscIndex,const float InGain)
```

AST · строки 936–945

```
938 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
940   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
942     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetGain(InGain)
```

<a id="sym-755486"></a>

## Audio::FEpicSynth1::SetOscGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 947 · function

```
void Audio::FEpicSynth1::SetOscGainMod(const int32 InOscIndex,const float InGainMod)
```

AST · строки 947–956

```
949 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
951   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
953     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetGainMod(InGainMod)
```

<a id="sym-755487"></a>

## Audio::FEpicSynth1::SetOscDetune

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 958 · function

```
void Audio::FEpicSynth1::SetOscDetune(const int32 InOscIndex,const float InDetuneFreq)
```

AST · строки 958–967

```
960 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
962   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
964     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetDetune(InDetuneFreq)
```

<a id="sym-755488"></a>

## Audio::FEpicSynth1::SetOscOctave

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 969 · function

```
void Audio::FEpicSynth1::SetOscOctave(const int32 InOscIndex,const float InOctave)
```

AST · строки 969–978

```
971 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
973   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
975     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetOctave(InOctave)
```

<a id="sym-755489"></a>

## Audio::FEpicSynth1::SetOscSemitones

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 980 · function

```
void Audio::FEpicSynth1::SetOscSemitones(const int32 InOscIndex,const float InSemitones)
```

AST · строки 980–989

```
982 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
984   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
986     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetSemitones(InSemitones)
```

<a id="sym-755490"></a>

## Audio::FEpicSynth1::SetOscCents

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 991 · function

```
void Audio::FEpicSynth1::SetOscCents(const int32 InOscIndex,const float InCents)
```

AST · строки 991–1000

```
993 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
995   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
997     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetCents(InCents)
```

<a id="sym-755491"></a>

## Audio::FEpicSynth1::SetOscPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1002 · function

```
void Audio::FEpicSynth1::SetOscPitchBend(const int32 InOscIndex,const float InPitchBend)
```

AST · строки 1002–1011

```
1004 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
1006   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1008     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetPitchBend(InPitchBend)
```

<a id="sym-755492"></a>

## Audio::FEpicSynth1::SetOscPortamento

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1013 · function

```
void Audio::FEpicSynth1::SetOscPortamento(const float InPortamento)
```

AST · строки 1013–1016

```
1015 Записывает в Portamento значение FMath::Clamp(InPortamento, 0.0f, 1.0f)
```

<a id="sym-755493"></a>

## Audio::FEpicSynth1::SetOscPulseWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1018 · function

```
void Audio::FEpicSynth1::SetOscPulseWidth(const int32 InOscIndex,const float InPulseWidth)
```

AST · строки 1018–1027

```
1020 Если (InOscIndex < FEpicSynth1Voice::NumOscillators)
1022   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1024     Вызывает Voices[VoiceId]->Oscil[InOscIndex].SetPulseWidth(FMath::Clamp(InPulseWidth, 0.0f, 1.0f))
```

<a id="sym-755494"></a>

## Audio::FEpicSynth1::SetOscSpread

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1029 · function

```
void Audio::FEpicSynth1::SetOscSpread(const float InSpread)
```

AST · строки 1029–1037

```
1031 Объявляет — const float Spread = FMath::Clamp(InSpread, -1.0f, 1.0f);
1032 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1034   Вызывает Voices[VoiceId]->OscilPan[0].SetPan(-InSpread)
1035   Вызывает Voices[VoiceId]->OscilPan[1].SetPan(InSpread)
```

<a id="sym-755495"></a>

## Audio::FEpicSynth1::SetOscUnison

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1039 · function

```
void Audio::FEpicSynth1::SetOscUnison(const bool bInUnison)
```

Выполняет присваивание bIsUnison из bInUnison. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1039–1042

```
1041 Записывает в bIsUnison значение bInUnison
```

<a id="sym-755496"></a>

## Audio::FEpicSynth1::SetOscSync

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1044 · function

```
void Audio::FEpicSynth1::SetOscSync(const bool bIsSync)
```

AST · строки 1044–1050

```
1046 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1048   Вызывает Voices[VoiceId]->Oscil[1].SetSync(bIsSync)
```

<a id="sym-755497"></a>

## Audio::FEpicSynth1::SetLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1052 · function

```
void Audio::FEpicSynth1::SetLFOType(const int32 LFOIndex,const ELFO::Type InLFOType)
```

AST · строки 1052–1061

```
1054 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1056   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1058     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetType(InLFOType)
```

<a id="sym-755498"></a>

## Audio::FEpicSynth1::SetLFOMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1063 · function

```
void Audio::FEpicSynth1::SetLFOMode(const int32 LFOIndex,const ELFOMode::Type InLFOMode)
```

AST · строки 1063–1072

```
1065 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1067   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1069     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetMode(InLFOMode)
```

<a id="sym-755499"></a>

## Audio::FEpicSynth1::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1074 · function

```
void Audio::FEpicSynth1::SetLFOPatch(const int32 LFOIndex,const ESynthLFOPatchType InPatchType)
```

AST · строки 1074–1099

```
1076 Объявляет — bool bSetPatch = false;
1077 Если ((InPatchType == ESynthLFOPatchType::PatchLFO1ToLFO2Frequency || InPatchType == ESynthLFOPatchType::PatchLFO1ToLFO2Gain))
1079   Если (LFOIndex == 0)
1081     Записывает в bSetPatch значение true
1084 Иначе
1086   Записывает в bSetPatch значение true
1089 Если (bSetPatch)
1091   Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1093     Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1095       Вызывает Voices[VoiceId]->SetLFOPatch(LFOIndex, InPatchType)
```

<a id="sym-755500"></a>

## Audio::FEpicSynth1::SetLFOGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1101 · function

```
void Audio::FEpicSynth1::SetLFOGain(const int32 LFOIndex,const float InLFOGain)
```

AST · строки 1101–1110

```
1103 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1105   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1107     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetGain(FMath::Clamp(InLFOGain, 0.0f, 1.0f))
```

<a id="sym-755501"></a>

## Audio::FEpicSynth1::SetLFOGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1112 · function

```
void Audio::FEpicSynth1::SetLFOGainMod(const int32 LFOIndex,const float InLFOGainMod)
```

AST · строки 1112–1121

```
1114 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1116   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1118     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetGainMod(FMath::Clamp(InLFOGainMod, 0.0f, 1.0f))
```

<a id="sym-755502"></a>

## Audio::FEpicSynth1::SetLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1123 · function

```
void Audio::FEpicSynth1::SetLFOFrequency(const int32 LFOIndex,const float InLFOFrequency)
```

AST · строки 1123–1132

```
1125 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1127   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1129     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetFrequency(InLFOFrequency)
```

<a id="sym-755503"></a>

## Audio::FEpicSynth1::SetLFOFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1134 · function

```
void Audio::FEpicSynth1::SetLFOFrequencyMod(const int32 LFOIndex,const float InLFOFrequencyMod)
```

AST · строки 1134–1143

```
1136 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1138   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1140     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetFrequencyMod(InLFOFrequencyMod)
```

<a id="sym-755504"></a>

## Audio::FEpicSynth1::SetLFOPulseWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1145 · function

```
void Audio::FEpicSynth1::SetLFOPulseWidth(const int32 LFOIndex,const float InPulseWidth)
```

AST · строки 1145–1154

```
1147 Если (LFOIndex < FEpicSynth1Voice::NumLFOs)
1149   Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1151     Вызывает Voices[VoiceId]->LFO[LFOIndex].SetPulseWidth(InPulseWidth)
```

<a id="sym-755505"></a>

## Audio::FEpicSynth1::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1156 · function

```
void Audio::FEpicSynth1::SetFilterAlgorithm(const ESynthFilterAlgorithm InFilterAlgorithm)
```

AST · строки 1156–1160

```
1158 Записывает в FilterAlgorithm значение InFilterAlgorithm
1159 Вызывает SwitchFilter()
```

<a id="sym-755506"></a>

## Audio::FEpicSynth1::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1162 · function

```
void Audio::FEpicSynth1::SetFilterType(const EFilter::Type InFilterType)
```

AST · строки 1162–1169

```
1164 Записывает в FilterType значение InFilterType
1165 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1167   Вызывает Voices[VoiceId]->CurrentFilter->SetFilterType(InFilterType)
```

<a id="sym-755507"></a>

## Audio::FEpicSynth1::SetFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1171 · function

```
void Audio::FEpicSynth1::SetFilterFrequency(const float InFilterFrequency)
```

AST · строки 1171–1178

```
1173 Записывает в BaseFilterFreq значение InFilterFrequency
1174 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1176   Вызывает Voices[VoiceId]->CurrentFilter->SetFrequency(InFilterFrequency)
```

<a id="sym-755508"></a>

## Audio::FEpicSynth1::SetFilterFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1180 · function

```
void Audio::FEpicSynth1::SetFilterFrequencyMod(const float InFilterFrequencyMod)
```

AST · строки 1180–1187

```
1182 Записывает в FilterFreqMod значение InFilterFrequencyMod
1183 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1185   Вызывает Voices[VoiceId]->CurrentFilter->SetFrequencyMod(InFilterFrequencyMod)
```

<a id="sym-755509"></a>

## Audio::FEpicSynth1::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1189 · function

```
void Audio::FEpicSynth1::SetFilterQ(const float InFilterQ)
```

AST · строки 1189–1196

```
1191 Записывает в BaseFilterQ значение InFilterQ
1192 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1194   Вызывает Voices[VoiceId]->CurrentFilter->SetQ(InFilterQ)
```

<a id="sym-755510"></a>

## Audio::FEpicSynth1::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1198 · function

```
void Audio::FEpicSynth1::SetFilterQMod(const float InFilterQMod)
```

AST · строки 1198–1205

```
1200 Записывает в FilterQMod значение InFilterQMod
1201 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1203   Вызывает Voices[VoiceId]->CurrentFilter->SetQ(InFilterQMod)
```

<a id="sym-755511"></a>

## Audio::FEpicSynth1::GetOldestPlayingId

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1207 · function

```
uint32 Audio::FEpicSynth1::GetOldestPlayingId()
```

AST · строки 1207–1223

```
1210 Объявляет — uint32 OldestId = INDEX_NONE;
1211 Объявляет — uint32 OldestGeneration = INDEX_NONE;
1212 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1214   Объявляет — uint32 ThisVoiceGeneration = Voices[VoiceId]->GetGeneration();
1215   Если (ThisVoiceGeneration < OldestGeneration)
1217     Записывает в OldestGeneration значение ThisVoiceGeneration
1218     Записывает в OldestId значение VoiceId
1219     Вызывает check(OldestId < (uint32)Voices.Num())
1222 Возвращает OldestId
```

<a id="sym-755512"></a>

## Audio::FEpicSynth1::SwitchFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1225 · function

```
void Audio::FEpicSynth1::SwitchFilter()
```

AST · строки 1225–1259

```
1227 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1229   Объявляет — IFilter* CurrentFilter = nullptr;
1231   Выбор ветви — switch (FilterAlgorithm)
1233     Ветка ESynthFilterAlgorithm::OnePole
1235       Записывает в CurrentFilter значение &Voices[VoiceId]->OnePoleFilter
1237       Выходит из ближайшего цикла или switch — break;
1239     Ветка ESynthFilterAlgorithm::StateVariable
1241       Записывает в CurrentFilter значение &Voices[VoiceId]->StateVarFilter
1243       Выходит из ближайшего цикла или switch — break;
1245     Ветка ESynthFilterAlgorithm::Ladder
1247       Записывает в CurrentFilter значение &Voices[VoiceId]->LadderFilter
1249       Выходит из ближайшего цикла или switch — break;
1252   Вызывает CurrentFilter->SetFilterType(FilterType)
1253   Вызывает CurrentFilter->SetFrequency(BaseFilterFreq)
1254   Вызывает CurrentFilter->SetFrequencyMod(FilterFreqMod)
1255   Вызывает CurrentFilter->SetQ(BaseFilterQ)
1256   Вызывает CurrentFilter->SetQMod(FilterQMod)
1257   Записывает в Voices[VoiceId]->CurrentFilter значение CurrentFilter
```

<a id="sym-755513"></a>

## Audio::FEpicSynth1::SetEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1261 · function

```
void Audio::FEpicSynth1::SetEnvAttackTime(const float InAttackTimeMsec)
```

AST · строки 1261–1267

```
1263 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1265   Вызывает Voices[VoiceId]->GainEnv.SetAttackTime(InAttackTimeMsec)
```

<a id="sym-755514"></a>

## Audio::FEpicSynth1::SetEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1269 · function

```
void Audio::FEpicSynth1::SetEnvDecayTime(const float InDecayTimeMsec)
```

AST · строки 1269–1275

```
1271 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1273   Вызывает Voices[VoiceId]->GainEnv.SetDecayTime(InDecayTimeMsec)
```

<a id="sym-755515"></a>

## Audio::FEpicSynth1::SetEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1277 · function

```
void Audio::FEpicSynth1::SetEnvSustainGain(const float InSustainGain)
```

AST · строки 1277–1283

```
1279 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1281   Вызывает Voices[VoiceId]->GainEnv.SetSustainGain(InSustainGain)
```

<a id="sym-755516"></a>

## Audio::FEpicSynth1::SetEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1285 · function

```
void Audio::FEpicSynth1::SetEnvReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 1285–1291

```
1287 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1289   Вызывает Voices[VoiceId]->GainEnv.SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-755517"></a>

## Audio::FEpicSynth1::SetEnvLegatoEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1293 · function

```
void Audio::FEpicSynth1::SetEnvLegatoEnabled(const bool bIsLegatoEnable)
```

AST · строки 1293–1300

```
1295 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1297   Вызывает Voices[VoiceId]->GainEnv.SetLegato(bIsLegatoEnable)
1298   Вызывает Voices[VoiceId]->ModEnv.SetLegato(bIsLegatoEnable)
```

<a id="sym-755518"></a>

## Audio::FEpicSynth1::SetEnvRetriggerMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1302 · function

```
void Audio::FEpicSynth1::SetEnvRetriggerMode(const bool bIsRetriggerMode)
```

AST · строки 1302–1309

```
1304 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1306   Вызывает Voices[VoiceId]->GainEnv.SetRetrigger(bIsRetriggerMode)
1307   Вызывает Voices[VoiceId]->ModEnv.SetRetrigger(bIsRetriggerMode)
```

<a id="sym-755519"></a>

## Audio::FEpicSynth1::SetModEnvPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1311 · function

```
void Audio::FEpicSynth1::SetModEnvPatch(const ESynthModEnvPatch InPatchType)
```

AST · строки 1311–1317

```
1313 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1315   Вызывает Voices[VoiceId]->SetEnvModPatch(InPatchType)
```

<a id="sym-755520"></a>

## Audio::FEpicSynth1::SetModEnvBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1319 · function

```
void Audio::FEpicSynth1::SetModEnvBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

AST · строки 1319–1325

```
1321 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1323   Вызывает Voices[VoiceId]->SetEnvModBiasPatch(InPatchType)
```

<a id="sym-755521"></a>

## Audio::FEpicSynth1::SetModEnvInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1327 · function

```
void Audio::FEpicSynth1::SetModEnvInvert(const bool bInInvert)
```

AST · строки 1327–1333

```
1329 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1331   Вызывает Voices[VoiceId]->ModEnv.SetInvert(bInInvert)
```

<a id="sym-755522"></a>

## Audio::FEpicSynth1::SetModEnvBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1335 · function

```
void Audio::FEpicSynth1::SetModEnvBiasInvert(const bool bInInvert)
```

AST · строки 1335–1341

```
1337 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1339   Вызывает Voices[VoiceId]->ModEnv.SetBiasInvert(bInInvert)
```

<a id="sym-755523"></a>

## Audio::FEpicSynth1::SetModEnvDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1343 · function

```
void Audio::FEpicSynth1::SetModEnvDepth(const float InDepth)
```

AST · строки 1343–1349

```
1345 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1347   Вызывает Voices[VoiceId]->ModEnv.SetDepth(InDepth)
```

<a id="sym-755524"></a>

## Audio::FEpicSynth1::SetModEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1351 · function

```
void Audio::FEpicSynth1::SetModEnvAttackTime(const float InAttackTimeMsec)
```

AST · строки 1351–1357

```
1353 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1355   Вызывает Voices[VoiceId]->ModEnv.SetAttackTime(InAttackTimeMsec)
```

<a id="sym-755525"></a>

## Audio::FEpicSynth1::SetModEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1359 · function

```
void Audio::FEpicSynth1::SetModEnvDecayTime(const float InDecayTimeMsec)
```

AST · строки 1359–1365

```
1361 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1363   Вызывает Voices[VoiceId]->ModEnv.SetDecayTime(InDecayTimeMsec)
```

<a id="sym-755526"></a>

## Audio::FEpicSynth1::SetModEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1367 · function

```
void Audio::FEpicSynth1::SetModEnvSustainGain(const float InSustainGain)
```

AST · строки 1367–1373

```
1369 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1371   Вызывает Voices[VoiceId]->ModEnv.SetSustainGain(InSustainGain)
```

<a id="sym-755527"></a>

## Audio::FEpicSynth1::SetModEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1375 · function

```
void Audio::FEpicSynth1::SetModEnvReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 1375–1381

```
1377 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1379   Вызывает Voices[VoiceId]->ModEnv.SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-755528"></a>

## Audio::FEpicSynth1::SetPan

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1384 · function

```
void Audio::FEpicSynth1::SetPan(const float InPan)
```

AST · строки 1384–1390

```
1386 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1388   Вызывает Voices[VoiceId]->Amp.SetPan(InPan)
```

<a id="sym-755529"></a>

## Audio::FEpicSynth1::SetGainDb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1392 · function

```
void Audio::FEpicSynth1::SetGainDb(const float InGainDb)
```

AST · строки 1392–1398

```
1394 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1396   Вызывает Voices[VoiceId]->Amp.SetGainDb(InGainDb)
```

<a id="sym-755530"></a>

## Audio::FEpicSynth1::SetStereoDelayIsEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1400 · function

```
void Audio::FEpicSynth1::SetStereoDelayIsEnabled(const bool bInIsStereoEnabled)
```

Выполняет присваивание bIsStereoEnabled из bInIsStereoEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1400–1403

```
1402 Записывает в bIsStereoEnabled значение bInIsStereoEnabled
```

<a id="sym-755531"></a>

## Audio::FEpicSynth1::SetStereoDelayMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1405 · function

```
void Audio::FEpicSynth1::SetStereoDelayMode(EStereoDelayMode::Type InStereoDelayMode)
```

Передаёт управление StereoDelay.SetMode с аргументами InStereoDelayMode. Сам вызов записан как отдельная инструкция.

AST · строки 1405–1408

```
1407 Вызывает StereoDelay.SetMode(InStereoDelayMode)
```

<a id="sym-755532"></a>

## Audio::FEpicSynth1::SetStereoDelayTimeMsec

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1410 · function

```
void Audio::FEpicSynth1::SetStereoDelayTimeMsec(const float InDelayTimeMsec)
```

Передаёт управление StereoDelay.SetDelayTimeMsec с аргументами InDelayTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1413

```
1412 Вызывает StereoDelay.SetDelayTimeMsec(InDelayTimeMsec)
```

<a id="sym-755533"></a>

## Audio::FEpicSynth1::SetStereoDelayFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1415 · function

```
void Audio::FEpicSynth1::SetStereoDelayFeedback(const float InDelayFeedback)
```

Передаёт управление StereoDelay.SetFeedback с аргументами InDelayFeedback. Сам вызов записан как отдельная инструкция.

AST · строки 1415–1418

```
1417 Вызывает StereoDelay.SetFeedback(InDelayFeedback)
```

<a id="sym-755534"></a>

## Audio::FEpicSynth1::SetStereoDelayRatio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1420 · function

```
void Audio::FEpicSynth1::SetStereoDelayRatio(const float InDelayRatio)
```

Передаёт управление StereoDelay.SetDelayRatio с аргументами InDelayRatio. Сам вызов записан как отдельная инструкция.

AST · строки 1420–1423

```
1422 Вызывает StereoDelay.SetDelayRatio(InDelayRatio)
```

<a id="sym-755535"></a>

## Audio::FEpicSynth1::SetStereoDelayWetLevel

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1425 · function

```
void Audio::FEpicSynth1::SetStereoDelayWetLevel(const float InDelayWetLevel)
```

Передаёт управление StereoDelay.SetWetLevel с аргументами InDelayWetLevel. Сам вызов записан как отдельная инструкция.

AST · строки 1425–1428

```
1427 Вызывает StereoDelay.SetWetLevel(InDelayWetLevel)
```

<a id="sym-755536"></a>

## Audio::FEpicSynth1::SetChorusEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1430 · function

```
void Audio::FEpicSynth1::SetChorusEnabled(const bool bInIsChorusEnabled)
```

Выполняет присваивание bIsChorusEnabled из bInIsChorusEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1430–1433

```
1432 Записывает в bIsChorusEnabled значение bInIsChorusEnabled
```

<a id="sym-755537"></a>

## Audio::FEpicSynth1::SetChorusDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1435 · function

```
void Audio::FEpicSynth1::SetChorusDepth(const EChorusDelays::Type InType,const float InDepth)
```

Передаёт управление Chorus.SetDepth с аргументами InType, InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1438

```
1437 Вызывает Chorus.SetDepth(InType, InDepth)
```

<a id="sym-755538"></a>

## Audio::FEpicSynth1::SetChorusFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1440 · function

```
void Audio::FEpicSynth1::SetChorusFeedback(const EChorusDelays::Type InType,const float InFeedback)
```

Передаёт управление Chorus.SetFeedback с аргументами InType, InFeedback. Сам вызов записан как отдельная инструкция.

AST · строки 1440–1443

```
1442 Вызывает Chorus.SetFeedback(InType, InFeedback)
```

<a id="sym-755539"></a>

## Audio::FEpicSynth1::SetChorusFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1445 · function

```
void Audio::FEpicSynth1::SetChorusFrequency(const EChorusDelays::Type InType,const float InFrequency)
```

Передаёт управление Chorus.SetFrequency с аргументами InType, InFrequency. Сам вызов записан как отдельная инструкция.

AST · строки 1445–1448

```
1447 Вызывает Chorus.SetFrequency(InType, InFrequency)
```

<a id="sym-755540"></a>

## Audio::FEpicSynth1::ClearPatches

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1450 · function

```
void Audio::FEpicSynth1::ClearPatches()
```

AST · строки 1450–1459

```
1452 Вызывает ModMatrix.ResetPatchSourceState()
1454 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1456   Вызывает Voices[VoiceId]->Reset()
1457   Вызывает Voices[VoiceId]->ClearPatches()
```

<a id="sym-755541"></a>

## Audio::FEpicSynth1::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1461 · function

```
FPatchId Audio::FEpicSynth1::CreatePatch(const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnableByDefault)
```

AST · строки 1461–1474

```
1463 Объявляет — static int32 PatchCount = 0;
1464 Объявляет — FPatchId NewPatchId;
1465 Записывает в NewPatchId.Id значение PatchCount++
1467 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1469   Объявляет — bool bSuccess = Voices[VoiceId]->CreatePatch(NewPatchId, PatchSource, PatchCables, bEnableByDefault);
1470   Вызывает ensure(bSuccess)
1473 Возвращает NewPatchId
```

<a id="sym-755542"></a>

## Audio::FEpicSynth1::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1476 · function

```
bool Audio::FEpicSynth1::SetEnablePatch(const FPatchId PatchId,bool bIsEnabled)
```

AST · строки 1476–1486

```
1478 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1480   Если (!Voices[VoiceId]->SetEnablePatch(PatchId, bIsEnabled))
1482     Возвращает false
1485 Возвращает true
```

<a id="sym-755543"></a>

## Audio::FEpicSynth1::GenerateFrame

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1.cpp, строка 1488 · function

```
void Audio::FEpicSynth1::GenerateFrame(float * OutFrame)
```

AST · строки 1488–1542

```
1490 Записывает в OutFrame[0] значение 0.0f
1491 Записывает в OutFrame[1] значение 0.0f
1493 Цикл — for (int32 VoiceId = 0; VoiceId < Voices.Num(); ++VoiceId)
1496   Если (Voices[VoiceId]->IsFinished())
1499     Если (Voices[VoiceId]->IsActive())
1501       Операция — --NumActiveVoices
1502       Вызывает Voices[VoiceId]->Reset()
1504       Если (NumVoices != 1)
1506         Ветка препроцессора — #if SYNTH_DEBUG_MODE
1507           Объявляет — bool bIsUnique = true;
1508           Цикл — for (int32 i = 0; i < FreeVoices.Num(); ++i)
1510             Если (FreeVoices[i] == VoiceId)
1512               Записывает в bIsUnique значение false
1515           Вызывает checkf(bIsUnique, TEXT("Freeing voice id is not unique"))
1517         Вызывает FreeVoices.Push(VoiceId)
1518         Вызывает checkf(FreeVoices.Num() <= MaxNumVoices + NumStoppingVoices, TEXT("Invalid free voice size."))
1522     Переходит к следующей итерации — continue;
1525   Объявляет — float VoiceSamples[2] = { 0.0f, 0.0f };
1526   Вызывает Voices[VoiceId]->Generate(VoiceSamples)
1529   Обновляет OutFrame[0] операцией += с VoiceSamples[0]
1530   Обновляет OutFrame[1] операцией += с VoiceSamples[1]
1533 Если (bIsChorusEnabled)
1535   Вызывает Chorus.ProcessAudioFrame(OutFrame, OutFrame)
1538 Если (bIsStereoEnabled)
1540   Вызывает StereoDelay.ProcessAudioFrame(OutFrame, OutFrame)
```

<a id="sym-755544"></a>

## UModularSynthComponent::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 7 · function

```
void UModularSynthComponent::NoteOn(const float Note,const int32 Velocity,const float Duration)
```

AST · строки 7–13

```
9 Вызывает SynthCommand([this, Note, Velocity, Duration]() { EpicSynth1.NoteOn((uint32)Note, (int32)Velocity, Duration); })
```

<a id="sym-755545"></a>

## UModularSynthComponent::NoteOn::__anone22a03910102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 10 · function

```
UModularSynthComponent::NoteOn::__anone22a03910102()
```

Лямбда AST · строки 10–12

```
9 Захват лямбды — [this, Note, Velocity, Duration]
11 Вызывает EpicSynth1.NoteOn((uint32)Note, (int32)Velocity, Duration)
```

<a id="sym-755546"></a>

## UModularSynthComponent::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 15 · function

```
void UModularSynthComponent::NoteOff(const float Note,const bool bAllNotesOff,const bool bKillAllNotes)
```

AST · строки 15–21

```
17 Вызывает SynthCommand([this, Note, bAllNotesOff, bKillAllNotes]() { EpicSynth1.NoteOff((int32)Note, bAllNotesOff, bKillAllNotes); })
```

<a id="sym-755547"></a>

## UModularSynthComponent::NoteOff::__anone22a03910202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 18 · function

```
UModularSynthComponent::NoteOff::__anone22a03910202()
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [this, Note, bAllNotesOff, bKillAllNotes]
19 Вызывает EpicSynth1.NoteOff((int32)Note, bAllNotesOff, bKillAllNotes)
```

<a id="sym-755548"></a>

## UModularSynthComponent::SetEnablePolyphony

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 23 · function

```
void UModularSynthComponent::SetEnablePolyphony(bool bEnablePolyphony)
```

AST · строки 23–29

```
25 Вызывает SynthCommand([this, bEnablePolyphony]() { EpicSynth1.SetMonoMode(!bEnablePolyphony); })
```

<a id="sym-755549"></a>

## UModularSynthComponent::SetEnablePolyphony::__anone22a03910302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 26 · function

```
UModularSynthComponent::SetEnablePolyphony::__anone22a03910302()
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this, bEnablePolyphony]
27 Вызывает EpicSynth1.SetMonoMode(!bEnablePolyphony)
```

<a id="sym-755550"></a>

## UModularSynthComponent::SetOscGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 31 · function

```
void UModularSynthComponent::SetOscGain(int32 OscIndex,float OscGain)
```

AST · строки 31–37

```
33 Вызывает SynthCommand([this, OscIndex, OscGain]() { EpicSynth1.SetOscGain(OscIndex, OscGain); })
```

<a id="sym-755551"></a>

## UModularSynthComponent::SetOscGain::__anone22a03910402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 34 · function

```
UModularSynthComponent::SetOscGain::__anone22a03910402()
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this, OscIndex, OscGain]
35 Вызывает EpicSynth1.SetOscGain(OscIndex, OscGain)
```

<a id="sym-755552"></a>

## UModularSynthComponent::SetOscGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 39 · function

```
void UModularSynthComponent::SetOscGainMod(int32 OscIndex,float OscGainMod)
```

AST · строки 39–45

```
41 Вызывает SynthCommand([this, OscIndex, OscGainMod]() { EpicSynth1.SetOscGainMod(OscIndex, OscGainMod); })
```

<a id="sym-755553"></a>

## UModularSynthComponent::SetOscGainMod::__anone22a03910502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 42 · function

```
UModularSynthComponent::SetOscGainMod::__anone22a03910502()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this, OscIndex, OscGainMod]
43 Вызывает EpicSynth1.SetOscGainMod(OscIndex, OscGainMod)
```

<a id="sym-755554"></a>

## UModularSynthComponent::SetOscFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 47 · function

```
void UModularSynthComponent::SetOscFrequencyMod(int32 OscIndex,float OscFreqMod)
```

AST · строки 47–53

```
49 Вызывает SynthCommand([this, OscIndex, OscFreqMod]() { EpicSynth1.SetOscDetune(OscIndex, OscFreqMod); })
```

<a id="sym-755555"></a>

## UModularSynthComponent::SetOscFrequencyMod::__anone22a03910602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 50 · function

```
UModularSynthComponent::SetOscFrequencyMod::__anone22a03910602()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this, OscIndex, OscFreqMod]
51 Вызывает EpicSynth1.SetOscDetune(OscIndex, OscFreqMod)
```

<a id="sym-755556"></a>

## UModularSynthComponent::SetOscType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 55 · function

```
void UModularSynthComponent::SetOscType(int32 OscIndex,ESynth1OscType OscType)
```

AST · строки 55–61

```
57 Вызывает SynthCommand([this, OscIndex, OscType]() { EpicSynth1.SetOscType(OscIndex, (Audio::EOsc::Type)OscType); })
```

<a id="sym-755557"></a>

## UModularSynthComponent::SetOscType::__anone22a03910702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 58 · function

```
UModularSynthComponent::SetOscType::__anone22a03910702()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this, OscIndex, OscType]
59 Вызывает EpicSynth1.SetOscType(OscIndex, (Audio::EOsc::Type)OscType)
```

<a id="sym-755558"></a>

## UModularSynthComponent::SetOscOctave

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 63 · function

```
void UModularSynthComponent::SetOscOctave(int32 OscIndex,float Octave)
```

AST · строки 63–69

```
65 Вызывает SynthCommand([this, OscIndex, Octave]() { EpicSynth1.SetOscOctave(OscIndex, Octave); })
```

<a id="sym-755559"></a>

## UModularSynthComponent::SetOscOctave::__anone22a03910802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 66 · function

```
UModularSynthComponent::SetOscOctave::__anone22a03910802()
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this, OscIndex, Octave]
67 Вызывает EpicSynth1.SetOscOctave(OscIndex, Octave)
```

<a id="sym-755560"></a>

## UModularSynthComponent::SetOscSemitones

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 71 · function

```
void UModularSynthComponent::SetOscSemitones(int32 OscIndex,float Semitones)
```

AST · строки 71–77

```
73 Вызывает SynthCommand([this, OscIndex, Semitones]() { EpicSynth1.SetOscSemitones(OscIndex, Semitones); })
```

<a id="sym-755561"></a>

## UModularSynthComponent::SetOscSemitones::__anone22a03910902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 74 · function

```
UModularSynthComponent::SetOscSemitones::__anone22a03910902()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this, OscIndex, Semitones]
75 Вызывает EpicSynth1.SetOscSemitones(OscIndex, Semitones)
```

<a id="sym-755562"></a>

## UModularSynthComponent::SetOscCents

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 79 · function

```
void UModularSynthComponent::SetOscCents(int32 OscIndex,float Cents)
```

AST · строки 79–85

```
81 Вызывает SynthCommand([this, OscIndex, Cents]() { EpicSynth1.SetOscCents(OscIndex, Cents); })
```

<a id="sym-755563"></a>

## UModularSynthComponent::SetOscCents::__anone22a03910a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 82 · function

```
UModularSynthComponent::SetOscCents::__anone22a03910a02()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this, OscIndex, Cents]
83 Вызывает EpicSynth1.SetOscCents(OscIndex, Cents)
```

<a id="sym-755564"></a>

## UModularSynthComponent::SetPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 87 · function

```
void UModularSynthComponent::SetPitchBend(float PitchBend)
```

AST · строки 87–94

```
89 Вызывает SynthCommand([this, PitchBend]() { EpicSynth1.SetOscPitchBend(0, PitchBend); EpicSynth1.SetOscPitchBend(1, PitchBend); })
```

<a id="sym-755565"></a>

## UModularSynthComponent::SetPitchBend::__anone22a03910b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 90 · function

```
UModularSynthComponent::SetPitchBend::__anone22a03910b02()
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [this, PitchBend]
91 Вызывает EpicSynth1.SetOscPitchBend(0, PitchBend)
92 Вызывает EpicSynth1.SetOscPitchBend(1, PitchBend)
```

<a id="sym-755566"></a>

## UModularSynthComponent::SetPortamento

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 96 · function

```
void UModularSynthComponent::SetPortamento(float Portamento)
```

AST · строки 96–102

```
98 Вызывает SynthCommand([this, Portamento]() { EpicSynth1.SetOscPortamento(Portamento); })
```

<a id="sym-755567"></a>

## UModularSynthComponent::SetPortamento::__anone22a03910c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 99 · function

```
UModularSynthComponent::SetPortamento::__anone22a03910c02()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this, Portamento]
100 Вызывает EpicSynth1.SetOscPortamento(Portamento)
```

<a id="sym-755568"></a>

## UModularSynthComponent::SetOscPulsewidth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 104 · function

```
void UModularSynthComponent::SetOscPulsewidth(int32 OscIndex,float Pulsewidth)
```

AST · строки 104–110

```
106 Вызывает SynthCommand([this, OscIndex, Pulsewidth]() { EpicSynth1.SetOscPulseWidth(OscIndex, Pulsewidth); })
```

<a id="sym-755569"></a>

## UModularSynthComponent::SetOscPulsewidth::__anone22a03910d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 107 · function

```
UModularSynthComponent::SetOscPulsewidth::__anone22a03910d02()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this, OscIndex, Pulsewidth]
108 Вызывает EpicSynth1.SetOscPulseWidth(OscIndex, Pulsewidth)
```

<a id="sym-755570"></a>

## UModularSynthComponent::SetEnableUnison

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 112 · function

```
void UModularSynthComponent::SetEnableUnison(bool EnableUnison)
```

AST · строки 112–118

```
114 Вызывает SynthCommand([this, EnableUnison]() { EpicSynth1.SetOscUnison(EnableUnison); })
```

<a id="sym-755571"></a>

## UModularSynthComponent::SetEnableUnison::__anone22a03910e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 115 · function

```
UModularSynthComponent::SetEnableUnison::__anone22a03910e02()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this, EnableUnison]
116 Вызывает EpicSynth1.SetOscUnison(EnableUnison)
```

<a id="sym-755572"></a>

## UModularSynthComponent::SetOscSync

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 120 · function

```
void UModularSynthComponent::SetOscSync(const bool bIsSynced)
```

AST · строки 120–126

```
122 Вызывает SynthCommand([this, bIsSynced]() { EpicSynth1.SetOscSync(bIsSynced); })
```

<a id="sym-755573"></a>

## UModularSynthComponent::SetOscSync::__anone22a03910f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 123 · function

```
UModularSynthComponent::SetOscSync::__anone22a03910f02()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this, bIsSynced]
124 Вызывает EpicSynth1.SetOscSync(bIsSynced)
```

<a id="sym-755574"></a>

## UModularSynthComponent::SetPan

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 128 · function

```
void UModularSynthComponent::SetPan(float Pan)
```

AST · строки 128–134

```
130 Вызывает SynthCommand([this, Pan]() { EpicSynth1.SetPan(Pan); })
```

<a id="sym-755575"></a>

## UModularSynthComponent::SetPan::__anone22a03911002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 131 · function

```
UModularSynthComponent::SetPan::__anone22a03911002()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this, Pan]
132 Вызывает EpicSynth1.SetPan(Pan)
```

<a id="sym-755576"></a>

## UModularSynthComponent::SetSpread

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 136 · function

```
void UModularSynthComponent::SetSpread(float Spread)
```

AST · строки 136–142

```
138 Вызывает SynthCommand([this, Spread]() { EpicSynth1.SetOscSpread(Spread); })
```

<a id="sym-755577"></a>

## UModularSynthComponent::SetSpread::__anone22a03911102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 139 · function

```
UModularSynthComponent::SetSpread::__anone22a03911102()
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [this, Spread]
140 Вызывает EpicSynth1.SetOscSpread(Spread)
```

<a id="sym-755578"></a>

## UModularSynthComponent::SetLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 144 · function

```
void UModularSynthComponent::SetLFOFrequency(int32 LFOIndex,float FrequencyHz)
```

AST · строки 144–150

```
146 Вызывает SynthCommand([this, LFOIndex, FrequencyHz]() { EpicSynth1.SetLFOFrequency(LFOIndex, FrequencyHz); })
```

<a id="sym-755579"></a>

## UModularSynthComponent::SetLFOFrequency::__anone22a03911202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 147 · function

```
UModularSynthComponent::SetLFOFrequency::__anone22a03911202()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this, LFOIndex, FrequencyHz]
148 Вызывает EpicSynth1.SetLFOFrequency(LFOIndex, FrequencyHz)
```

<a id="sym-755580"></a>

## UModularSynthComponent::SetLFOFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 152 · function

```
void UModularSynthComponent::SetLFOFrequencyMod(int32 LFOIndex,float FrequencyModHz)
```

AST · строки 152–158

```
154 Вызывает SynthCommand([this, LFOIndex, FrequencyModHz]() { EpicSynth1.SetLFOFrequencyMod(LFOIndex, FrequencyModHz); })
```

<a id="sym-755581"></a>

## UModularSynthComponent::SetLFOFrequencyMod::__anone22a03911302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 155 · function

```
UModularSynthComponent::SetLFOFrequencyMod::__anone22a03911302()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this, LFOIndex, FrequencyModHz]
156 Вызывает EpicSynth1.SetLFOFrequencyMod(LFOIndex, FrequencyModHz)
```

<a id="sym-755582"></a>

## UModularSynthComponent::SetLFOGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 160 · function

```
void UModularSynthComponent::SetLFOGain(int32 LFOIndex,float Gain)
```

AST · строки 160–166

```
162 Вызывает SynthCommand([this, LFOIndex, Gain]() { EpicSynth1.SetLFOGain(LFOIndex, Gain); })
```

<a id="sym-755583"></a>

## UModularSynthComponent::SetLFOGain::__anone22a03911402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 163 · function

```
UModularSynthComponent::SetLFOGain::__anone22a03911402()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this, LFOIndex, Gain]
164 Вызывает EpicSynth1.SetLFOGain(LFOIndex, Gain)
```

<a id="sym-755584"></a>

## UModularSynthComponent::SetLFOGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 168 · function

```
void UModularSynthComponent::SetLFOGainMod(int32 LFOIndex,float GainMod)
```

AST · строки 168–174

```
170 Вызывает SynthCommand([this, LFOIndex, GainMod]() { EpicSynth1.SetLFOGainMod(LFOIndex, GainMod); })
```

<a id="sym-755585"></a>

## UModularSynthComponent::SetLFOGainMod::__anone22a03911502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 171 · function

```
UModularSynthComponent::SetLFOGainMod::__anone22a03911502()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this, LFOIndex, GainMod]
172 Вызывает EpicSynth1.SetLFOGainMod(LFOIndex, GainMod)
```

<a id="sym-755586"></a>

## UModularSynthComponent::SetLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 176 · function

```
void UModularSynthComponent::SetLFOType(int32 LFOIndex,ESynthLFOType LFOType)
```

AST · строки 176–182

```
178 Вызывает SynthCommand([this, LFOIndex, LFOType]() { EpicSynth1.SetLFOType(LFOIndex, (Audio::ELFO::Type)LFOType); })
```

<a id="sym-755587"></a>

## UModularSynthComponent::SetLFOType::__anone22a03911602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 179 · function

```
UModularSynthComponent::SetLFOType::__anone22a03911602()
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [this, LFOIndex, LFOType]
180 Вызывает EpicSynth1.SetLFOType(LFOIndex, (Audio::ELFO::Type)LFOType)
```

<a id="sym-755588"></a>

## UModularSynthComponent::SetLFOMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 184 · function

```
void UModularSynthComponent::SetLFOMode(int32 LFOIndex,ESynthLFOMode LFOMode)
```

AST · строки 184–190

```
186 Вызывает SynthCommand([this, LFOIndex, LFOMode]() { EpicSynth1.SetLFOMode(LFOIndex, (Audio::ELFOMode::Type)LFOMode); })
```

<a id="sym-755589"></a>

## UModularSynthComponent::SetLFOMode::__anone22a03911702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 187 · function

```
UModularSynthComponent::SetLFOMode::__anone22a03911702()
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [this, LFOIndex, LFOMode]
188 Вызывает EpicSynth1.SetLFOMode(LFOIndex, (Audio::ELFOMode::Type)LFOMode)
```

<a id="sym-755590"></a>

## UModularSynthComponent::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 192 · function

```
void UModularSynthComponent::SetLFOPatch(int32 LFOIndex,ESynthLFOPatchType LFOPatchType)
```

AST · строки 192–198

```
194 Вызывает SynthCommand([this, LFOIndex, LFOPatchType]() { EpicSynth1.SetLFOPatch(LFOIndex, LFOPatchType); })
```

<a id="sym-755591"></a>

## UModularSynthComponent::SetLFOPatch::__anone22a03911802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 195 · function

```
UModularSynthComponent::SetLFOPatch::__anone22a03911802()
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [this, LFOIndex, LFOPatchType]
196 Вызывает EpicSynth1.SetLFOPatch(LFOIndex, LFOPatchType)
```

<a id="sym-755592"></a>

## UModularSynthComponent::SetGainDb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 200 · function

```
void UModularSynthComponent::SetGainDb(float GainDb)
```

AST · строки 200–206

```
202 Вызывает SynthCommand([this, GainDb]() { EpicSynth1.SetGainDb(GainDb); })
```

<a id="sym-755593"></a>

## UModularSynthComponent::SetGainDb::__anone22a03911902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 203 · function

```
UModularSynthComponent::SetGainDb::__anone22a03911902()
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [this, GainDb]
204 Вызывает EpicSynth1.SetGainDb(GainDb)
```

<a id="sym-755594"></a>

## UModularSynthComponent::SetAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 208 · function

```
void UModularSynthComponent::SetAttackTime(float AttackTimeMsec)
```

AST · строки 208–214

```
210 Вызывает SynthCommand([this, AttackTimeMsec]() { EpicSynth1.SetEnvAttackTime(AttackTimeMsec); })
```

<a id="sym-755595"></a>

## UModularSynthComponent::SetAttackTime::__anone22a03911a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 211 · function

```
UModularSynthComponent::SetAttackTime::__anone22a03911a02()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this, AttackTimeMsec]
212 Вызывает EpicSynth1.SetEnvAttackTime(AttackTimeMsec)
```

<a id="sym-755596"></a>

## UModularSynthComponent::SetDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 216 · function

```
void UModularSynthComponent::SetDecayTime(float DecayTimeMsec)
```

AST · строки 216–222

```
218 Вызывает SynthCommand([this, DecayTimeMsec]() { EpicSynth1.SetEnvDecayTime(DecayTimeMsec); })
```

<a id="sym-755597"></a>

## UModularSynthComponent::SetDecayTime::__anone22a03911b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 219 · function

```
UModularSynthComponent::SetDecayTime::__anone22a03911b02()
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this, DecayTimeMsec]
220 Вызывает EpicSynth1.SetEnvDecayTime(DecayTimeMsec)
```

<a id="sym-755598"></a>

## UModularSynthComponent::SetSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 224 · function

```
void UModularSynthComponent::SetSustainGain(float SustainGain)
```

AST · строки 224–230

```
226 Вызывает SynthCommand([this, SustainGain]() { EpicSynth1.SetEnvSustainGain(SustainGain); })
```

<a id="sym-755599"></a>

## UModularSynthComponent::SetSustainGain::__anone22a03911c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 227 · function

```
UModularSynthComponent::SetSustainGain::__anone22a03911c02()
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this, SustainGain]
228 Вызывает EpicSynth1.SetEnvSustainGain(SustainGain)
```

<a id="sym-755600"></a>

## UModularSynthComponent::SetReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 232 · function

```
void UModularSynthComponent::SetReleaseTime(float ReleaseTimeMsec)
```

AST · строки 232–238

```
234 Вызывает SynthCommand([this, ReleaseTimeMsec]() { EpicSynth1.SetEnvReleaseTime(ReleaseTimeMsec); })
```

<a id="sym-755601"></a>

## UModularSynthComponent::SetReleaseTime::__anone22a03911d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 235 · function

```
UModularSynthComponent::SetReleaseTime::__anone22a03911d02()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this, ReleaseTimeMsec]
236 Вызывает EpicSynth1.SetEnvReleaseTime(ReleaseTimeMsec)
```

<a id="sym-755602"></a>

## UModularSynthComponent::SetModEnvPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 240 · function

```
void UModularSynthComponent::SetModEnvPatch(const ESynthModEnvPatch InPatchType)
```

AST · строки 240–246

```
242 Вызывает SynthCommand([this, InPatchType]() { EpicSynth1.SetModEnvPatch(InPatchType); })
```

<a id="sym-755603"></a>

## UModularSynthComponent::SetModEnvPatch::__anone22a03911e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 243 · function

```
UModularSynthComponent::SetModEnvPatch::__anone22a03911e02()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [this, InPatchType]
244 Вызывает EpicSynth1.SetModEnvPatch(InPatchType)
```

<a id="sym-755604"></a>

## UModularSynthComponent::SetModEnvBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 248 · function

```
void UModularSynthComponent::SetModEnvBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

AST · строки 248–254

```
250 Вызывает SynthCommand([this, InPatchType]() { EpicSynth1.SetModEnvBiasPatch(InPatchType); })
```

<a id="sym-755605"></a>

## UModularSynthComponent::SetModEnvBiasPatch::__anone22a03911f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 251 · function

```
UModularSynthComponent::SetModEnvBiasPatch::__anone22a03911f02()
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [this, InPatchType]
252 Вызывает EpicSynth1.SetModEnvBiasPatch(InPatchType)
```

<a id="sym-755606"></a>

## UModularSynthComponent::SetModEnvInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 256 · function

```
void UModularSynthComponent::SetModEnvInvert(const bool bInInvert)
```

AST · строки 256–262

```
258 Вызывает SynthCommand([this, bInInvert]() { EpicSynth1.SetModEnvInvert(bInInvert); })
```

<a id="sym-755607"></a>

## UModularSynthComponent::SetModEnvInvert::__anone22a03912002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 259 · function

```
UModularSynthComponent::SetModEnvInvert::__anone22a03912002()
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [this, bInInvert]
260 Вызывает EpicSynth1.SetModEnvInvert(bInInvert)
```

<a id="sym-755608"></a>

## UModularSynthComponent::SetModEnvBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 264 · function

```
void UModularSynthComponent::SetModEnvBiasInvert(const bool bInInvert)
```

AST · строки 264–270

```
266 Вызывает SynthCommand([this, bInInvert]() { EpicSynth1.SetModEnvBiasInvert(bInInvert); })
```

<a id="sym-755609"></a>

## UModularSynthComponent::SetModEnvBiasInvert::__anone22a03912102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 267 · function

```
UModularSynthComponent::SetModEnvBiasInvert::__anone22a03912102()
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [this, bInInvert]
268 Вызывает EpicSynth1.SetModEnvBiasInvert(bInInvert)
```

<a id="sym-755610"></a>

## UModularSynthComponent::SetModEnvDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 272 · function

```
void UModularSynthComponent::SetModEnvDepth(const float Depth)
```

AST · строки 272–278

```
274 Вызывает SynthCommand([this, Depth]() { EpicSynth1.SetModEnvDepth(Depth); })
```

<a id="sym-755611"></a>

## UModularSynthComponent::SetModEnvDepth::__anone22a03912202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 275 · function

```
UModularSynthComponent::SetModEnvDepth::__anone22a03912202()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this, Depth]
276 Вызывает EpicSynth1.SetModEnvDepth(Depth)
```

<a id="sym-755612"></a>

## UModularSynthComponent::SetModEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 280 · function

```
void UModularSynthComponent::SetModEnvAttackTime(const float AttackTimeMsec)
```

AST · строки 280–286

```
282 Вызывает SynthCommand([this, AttackTimeMsec]() { EpicSynth1.SetModEnvAttackTime(AttackTimeMsec); })
```

<a id="sym-755613"></a>

## UModularSynthComponent::SetModEnvAttackTime::__anone22a03912302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 283 · function

```
UModularSynthComponent::SetModEnvAttackTime::__anone22a03912302()
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [this, AttackTimeMsec]
284 Вызывает EpicSynth1.SetModEnvAttackTime(AttackTimeMsec)
```

<a id="sym-755614"></a>

## UModularSynthComponent::SetModEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 288 · function

```
void UModularSynthComponent::SetModEnvDecayTime(const float DecayTimeMsec)
```

AST · строки 288–294

```
290 Вызывает SynthCommand([this, DecayTimeMsec]() { EpicSynth1.SetModEnvDecayTime(DecayTimeMsec); })
```

<a id="sym-755615"></a>

## UModularSynthComponent::SetModEnvDecayTime::__anone22a03912402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 291 · function

```
UModularSynthComponent::SetModEnvDecayTime::__anone22a03912402()
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this, DecayTimeMsec]
292 Вызывает EpicSynth1.SetModEnvDecayTime(DecayTimeMsec)
```

<a id="sym-755616"></a>

## UModularSynthComponent::SetModEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 296 · function

```
void UModularSynthComponent::SetModEnvSustainGain(const float SustainGain)
```

AST · строки 296–302

```
298 Вызывает SynthCommand([this, SustainGain]() { EpicSynth1.SetModEnvSustainGain(SustainGain); })
```

<a id="sym-755617"></a>

## UModularSynthComponent::SetModEnvSustainGain::__anone22a03912502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 299 · function

```
UModularSynthComponent::SetModEnvSustainGain::__anone22a03912502()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [this, SustainGain]
300 Вызывает EpicSynth1.SetModEnvSustainGain(SustainGain)
```

<a id="sym-755618"></a>

## UModularSynthComponent::SetModEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 304 · function

```
void UModularSynthComponent::SetModEnvReleaseTime(const float Release)
```

AST · строки 304–310

```
306 Вызывает SynthCommand([this, Release]() { EpicSynth1.SetModEnvReleaseTime(Release); })
```

<a id="sym-755619"></a>

## UModularSynthComponent::SetModEnvReleaseTime::__anone22a03912602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 307 · function

```
UModularSynthComponent::SetModEnvReleaseTime::__anone22a03912602()
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [this, Release]
308 Вызывает EpicSynth1.SetModEnvReleaseTime(Release)
```

<a id="sym-755620"></a>

## UModularSynthComponent::SetEnableLegato

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 312 · function

```
void UModularSynthComponent::SetEnableLegato(bool LegatoEnabled)
```

AST · строки 312–318

```
314 Вызывает SynthCommand([this, LegatoEnabled]() { EpicSynth1.SetEnvLegatoEnabled(LegatoEnabled); })
```

<a id="sym-755621"></a>

## UModularSynthComponent::SetEnableLegato::__anone22a03912702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 315 · function

```
UModularSynthComponent::SetEnableLegato::__anone22a03912702()
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [this, LegatoEnabled]
316 Вызывает EpicSynth1.SetEnvLegatoEnabled(LegatoEnabled)
```

<a id="sym-755622"></a>

## UModularSynthComponent::SetEnableRetrigger

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 320 · function

```
void UModularSynthComponent::SetEnableRetrigger(bool RetriggerEnabled)
```

AST · строки 320–326

```
322 Вызывает SynthCommand([this, RetriggerEnabled]() { EpicSynth1.SetEnvRetriggerMode(RetriggerEnabled); })
```

<a id="sym-755623"></a>

## UModularSynthComponent::SetEnableRetrigger::__anone22a03912802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 323 · function

```
UModularSynthComponent::SetEnableRetrigger::__anone22a03912802()
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [this, RetriggerEnabled]
324 Вызывает EpicSynth1.SetEnvRetriggerMode(RetriggerEnabled)
```

<a id="sym-755624"></a>

## UModularSynthComponent::SetFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 328 · function

```
void UModularSynthComponent::SetFilterFrequency(float FilterFrequencyHz)
```

AST · строки 328–334

```
330 Вызывает SynthCommand([this, FilterFrequencyHz]() { EpicSynth1.SetFilterFrequency(FilterFrequencyHz); })
```

<a id="sym-755625"></a>

## UModularSynthComponent::SetFilterFrequency::__anone22a03912902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 331 · function

```
UModularSynthComponent::SetFilterFrequency::__anone22a03912902()
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [this, FilterFrequencyHz]
332 Вызывает EpicSynth1.SetFilterFrequency(FilterFrequencyHz)
```

<a id="sym-755626"></a>

## UModularSynthComponent::SetFilterFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 336 · function

```
void UModularSynthComponent::SetFilterFrequencyMod(float FilterFrequencyHz)
```

AST · строки 336–342

```
338 Вызывает SynthCommand([this, FilterFrequencyHz]() { EpicSynth1.SetFilterFrequencyMod(FilterFrequencyHz); })
```

<a id="sym-755627"></a>

## UModularSynthComponent::SetFilterFrequencyMod::__anone22a03912a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 339 · function

```
UModularSynthComponent::SetFilterFrequencyMod::__anone22a03912a02()
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [this, FilterFrequencyHz]
340 Вызывает EpicSynth1.SetFilterFrequencyMod(FilterFrequencyHz)
```

<a id="sym-755628"></a>

## UModularSynthComponent::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 344 · function

```
void UModularSynthComponent::SetFilterQ(float FilterQ)
```

AST · строки 344–350

```
346 Вызывает SynthCommand([this, FilterQ]() { EpicSynth1.SetFilterQ(FilterQ); })
```

<a id="sym-755629"></a>

## UModularSynthComponent::SetFilterQ::__anone22a03912b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 347 · function

```
UModularSynthComponent::SetFilterQ::__anone22a03912b02()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this, FilterQ]
348 Вызывает EpicSynth1.SetFilterQ(FilterQ)
```

<a id="sym-755630"></a>

## UModularSynthComponent::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 352 · function

```
void UModularSynthComponent::SetFilterQMod(float FilterQMod)
```

AST · строки 352–358

```
354 Вызывает SynthCommand([this, FilterQMod]() { EpicSynth1.SetFilterQMod(FilterQMod); })
```

<a id="sym-755631"></a>

## UModularSynthComponent::SetFilterQMod::__anone22a03912c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 355 · function

```
UModularSynthComponent::SetFilterQMod::__anone22a03912c02()
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [this, FilterQMod]
356 Вызывает EpicSynth1.SetFilterQMod(FilterQMod)
```

<a id="sym-755632"></a>

## UModularSynthComponent::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 360 · function

```
void UModularSynthComponent::SetFilterType(ESynthFilterType FilterType)
```

AST · строки 360–366

```
362 Вызывает SynthCommand([this, FilterType]() { EpicSynth1.SetFilterType((Audio::EFilter::Type)FilterType); })
```

<a id="sym-755633"></a>

## UModularSynthComponent::SetFilterType::__anone22a03912d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 363 · function

```
UModularSynthComponent::SetFilterType::__anone22a03912d02()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this, FilterType]
364 Вызывает EpicSynth1.SetFilterType((Audio::EFilter::Type)FilterType)
```

<a id="sym-755634"></a>

## UModularSynthComponent::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 368 · function

```
void UModularSynthComponent::SetFilterAlgorithm(ESynthFilterAlgorithm FilterAlgorithm)
```

AST · строки 368–374

```
370 Вызывает SynthCommand([this, FilterAlgorithm]() { EpicSynth1.SetFilterAlgorithm(FilterAlgorithm); })
```

<a id="sym-755635"></a>

## UModularSynthComponent::SetFilterAlgorithm::__anone22a03912e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 371 · function

```
UModularSynthComponent::SetFilterAlgorithm::__anone22a03912e02()
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this, FilterAlgorithm]
372 Вызывает EpicSynth1.SetFilterAlgorithm(FilterAlgorithm)
```

<a id="sym-755636"></a>

## UModularSynthComponent::SetStereoDelayIsEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 376 · function

```
void UModularSynthComponent::SetStereoDelayIsEnabled(bool StereoDelayEnabled)
```

AST · строки 376–382

```
378 Вызывает SynthCommand([this, StereoDelayEnabled]() { EpicSynth1.SetStereoDelayIsEnabled(StereoDelayEnabled); })
```

<a id="sym-755637"></a>

## UModularSynthComponent::SetStereoDelayIsEnabled::__anone22a03912f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 379 · function

```
UModularSynthComponent::SetStereoDelayIsEnabled::__anone22a03912f02()
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [this, StereoDelayEnabled]
380 Вызывает EpicSynth1.SetStereoDelayIsEnabled(StereoDelayEnabled)
```

<a id="sym-755638"></a>

## UModularSynthComponent::SetStereoDelayMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 384 · function

```
void UModularSynthComponent::SetStereoDelayMode(ESynthStereoDelayMode StereoDelayMode)
```

AST · строки 384–390

```
386 Вызывает SynthCommand([this, StereoDelayMode]() { EpicSynth1.SetStereoDelayMode((Audio::EStereoDelayMode::Type)StereoDelayMode); })
```

<a id="sym-755639"></a>

## UModularSynthComponent::SetStereoDelayMode::__anone22a03913002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 387 · function

```
UModularSynthComponent::SetStereoDelayMode::__anone22a03913002()
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — [this, StereoDelayMode]
388 Вызывает EpicSynth1.SetStereoDelayMode((Audio::EStereoDelayMode::Type)StereoDelayMode)
```

<a id="sym-755640"></a>

## UModularSynthComponent::SetStereoDelayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 392 · function

```
void UModularSynthComponent::SetStereoDelayTime(float DelayTimeMsec)
```

AST · строки 392–398

```
394 Вызывает SynthCommand([this, DelayTimeMsec]() { EpicSynth1.SetStereoDelayTimeMsec(DelayTimeMsec); })
```

<a id="sym-755641"></a>

## UModularSynthComponent::SetStereoDelayTime::__anone22a03913102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 395 · function

```
UModularSynthComponent::SetStereoDelayTime::__anone22a03913102()
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [this, DelayTimeMsec]
396 Вызывает EpicSynth1.SetStereoDelayTimeMsec(DelayTimeMsec)
```

<a id="sym-755642"></a>

## UModularSynthComponent::SetStereoDelayFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 400 · function

```
void UModularSynthComponent::SetStereoDelayFeedback(float DelayFeedback)
```

AST · строки 400–406

```
402 Вызывает SynthCommand([this, DelayFeedback]() { EpicSynth1.SetStereoDelayFeedback(DelayFeedback); })
```

<a id="sym-755643"></a>

## UModularSynthComponent::SetStereoDelayFeedback::__anone22a03913202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 403 · function

```
UModularSynthComponent::SetStereoDelayFeedback::__anone22a03913202()
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this, DelayFeedback]
404 Вызывает EpicSynth1.SetStereoDelayFeedback(DelayFeedback)
```

<a id="sym-755644"></a>

## UModularSynthComponent::SetStereoDelayWetlevel

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 408 · function

```
void UModularSynthComponent::SetStereoDelayWetlevel(float DelayWetlevel)
```

AST · строки 408–414

```
410 Вызывает SynthCommand([this, DelayWetlevel]() { EpicSynth1.SetStereoDelayWetLevel(DelayWetlevel); })
```

<a id="sym-755645"></a>

## UModularSynthComponent::SetStereoDelayWetlevel::__anone22a03913302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 411 · function

```
UModularSynthComponent::SetStereoDelayWetlevel::__anone22a03913302()
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this, DelayWetlevel]
412 Вызывает EpicSynth1.SetStereoDelayWetLevel(DelayWetlevel)
```

<a id="sym-755646"></a>

## UModularSynthComponent::SetStereoDelayRatio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 416 · function

```
void UModularSynthComponent::SetStereoDelayRatio(float DelayRatio)
```

AST · строки 416–422

```
418 Вызывает SynthCommand([this, DelayRatio]() { EpicSynth1.SetStereoDelayRatio(DelayRatio); })
```

<a id="sym-755647"></a>

## UModularSynthComponent::SetStereoDelayRatio::__anone22a03913402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 419 · function

```
UModularSynthComponent::SetStereoDelayRatio::__anone22a03913402()
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [this, DelayRatio]
420 Вызывает EpicSynth1.SetStereoDelayRatio(DelayRatio)
```

<a id="sym-755648"></a>

## UModularSynthComponent::SetChorusEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 424 · function

```
void UModularSynthComponent::SetChorusEnabled(bool EnableChorus)
```

AST · строки 424–430

```
426 Вызывает SynthCommand([this, EnableChorus]() { EpicSynth1.SetChorusEnabled(EnableChorus); })
```

<a id="sym-755649"></a>

## UModularSynthComponent::SetChorusEnabled::__anone22a03913502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 427 · function

```
UModularSynthComponent::SetChorusEnabled::__anone22a03913502()
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [this, EnableChorus]
428 Вызывает EpicSynth1.SetChorusEnabled(EnableChorus)
```

<a id="sym-755650"></a>

## UModularSynthComponent::SetChorusDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 432 · function

```
void UModularSynthComponent::SetChorusDepth(float Depth)
```

AST · строки 432–440

```
434 Вызывает SynthCommand([this, Depth]() { EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Left, Depth); EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Center, Depth); EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Right, Depth); })
```

<a id="sym-755651"></a>

## UModularSynthComponent::SetChorusDepth::__anone22a03913602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 435 · function

```
UModularSynthComponent::SetChorusDepth::__anone22a03913602()
```

Лямбда AST · строки 435–439

```
434 Захват лямбды — [this, Depth]
436 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Left, Depth)
437 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Center, Depth)
438 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Right, Depth)
```

<a id="sym-755652"></a>

## UModularSynthComponent::SetChorusFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 442 · function

```
void UModularSynthComponent::SetChorusFeedback(float Feedback)
```

AST · строки 442–450

```
444 Вызывает SynthCommand([this, Feedback]() { EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Left, Feedback); EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Center, Feedback); EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Right, Feedback); })
```

<a id="sym-755653"></a>

## UModularSynthComponent::SetChorusFeedback::__anone22a03913702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 445 · function

```
UModularSynthComponent::SetChorusFeedback::__anone22a03913702()
```

Лямбда AST · строки 445–449

```
444 Захват лямбды — [this, Feedback]
446 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Left, Feedback)
447 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Center, Feedback)
448 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Right, Feedback)
```

<a id="sym-755654"></a>

## UModularSynthComponent::SetChorusFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 452 · function

```
void UModularSynthComponent::SetChorusFrequency(float Frequency)
```

AST · строки 452–460

```
454 Вызывает SynthCommand([this, Frequency]() { EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Left, Frequency); EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Center, Frequency); EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Right, Frequency); })
```

<a id="sym-755655"></a>

## UModularSynthComponent::SetChorusFrequency::__anone22a03913802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 455 · function

```
UModularSynthComponent::SetChorusFrequency::__anone22a03913802()
```

Лямбда AST · строки 455–459

```
454 Захват лямбды — [this, Frequency]
456 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Left, Frequency)
457 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Center, Frequency)
458 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Right, Frequency)
```

<a id="sym-755656"></a>

## UModularSynthComponent::SetSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 462 · function

```
void UModularSynthComponent::SetSynthPreset(const FModularSynthPreset & SynthPreset)
```

AST · строки 462–557

```
464 Вызывает SynthCommand([this, SynthPreset]() { EpicSynth1.SetMonoMode(!SynthPreset.bEnablePolyphony); EpicSynth1.SetOscType(0, (Audio::EOsc::Type)SynthPreset.Osc1Type); EpicSynth1.SetOscGain(0, SynthPreset.Osc1Gain); EpicSynth1.SetOscOctave(0, SynthPreset.Osc1Octave); EpicSynth1.SetOscSemitones(0, SynthPreset.Osc1Semitones); EpicSynth1.SetOscCents(0, SynthPreset.Osc1Cents); EpicSynth1.SetOscPulseWidth(0, SynthPreset.Osc1PulseWidth); EpicSynth1.SetOscType(1, (Audio::EOsc::Type)SynthPreset.Osc2Type); EpicSynth1.SetOscGain(1, SynthPreset.Osc2Gain); EpicSynth1.SetOscOctave(1, SynthPreset.Osc2Octave); EpicSynth1.SetOscSemitones(1, SynthPreset.Osc2Semitones); EpicSynth1.SetOscCents(1, SynthPreset.Osc2Cents); EpicSynth1.SetOscPulseWidth(1, SynthPreset.Osc2PulseWidth); EpicSynth1.SetOscPortamento(SynthPreset.Portamento); EpicSynth1.SetOscUnison(SynthPreset.bEnableUnison); EpicSynth1.SetOscSync(SynthPreset.bEnableOscillatorSync); EpicSynth1.SetOscSpread(SynthPreset.Spread); EpicSynth1.SetPan(SynthPreset.Pan); EpicSynth1.SetLFOFrequency(0, SynthPreset.LFO1Frequency); EpicSynth1.SetLFOGain(0, SynthPreset.LFO1Gain); EpicSynth1.SetLFOType(0, (Audio::ELFO::Type)SynthPreset.LFO1Type); EpicSynth1.SetLFOMode(0, (Audio::ELFOMode::Type)SynthPreset.LFO1Mode); EpicSynth1.SetLFOPatch(0, SynthPreset.LFO1PatchType); EpicSynth1.SetLFOFrequency(1, SynthPreset.LFO2Frequency); EpicSynth1.SetLFOGain(1, SynthPreset.LFO2Gain); EpicSynth1.SetLFOType(1, (Audio::ELFO::Type)SynthPreset.LFO2Type); EpicSynth1.SetLFOMode(1, (Audio::ELFOMode::Type)SynthPreset.LFO2Mode); EpicSynth1.SetLFOPatch(1, SynthPreset.LFO2PatchType); EpicSynth1.SetGainDb(SynthPreset.GainDb); EpicSynth1.SetEnvAttackTime(SynthPreset.AttackTime); EpicSynth1.SetEnvDecayTime(SynthPreset.DecayTime); EpicSynth1.SetEnvSustainGain(SynthPreset.SustainGain); EpicSynth1.SetEnvReleaseTime(SynthPreset.ReleaseTime); EpicSynth1.SetModEnvPatch(SynthPreset.ModEnvPatchType); EpicSynth1.SetModEnvBiasPatch(SynthPreset.ModEnvBiasPatchType); EpicSynth1.SetModEnvInvert(SynthPreset.bInvertModulationEnvelope); EpicSynth1.SetModEnvBiasInvert(SynthPreset.bInvertModulationEnvelopeBias); EpicSynth1.SetModEnvDepth(SynthPreset.ModulationEnvelopeDepth); EpicSynth1.SetModEnvAttackTime(SynthPreset.ModulationEnvelopeAttackTime); EpicSynth1.SetModEnvDecayTime(SynthPreset.ModulationEnvelopeDecayTime); EpicSynth1.SetModEnvSustainGain(SynthPreset.ModulationEnvelopeSustainGain); EpicSynth1.SetModEnvReleaseTime(SynthPreset.ModulationEnvelopeReleaseTime); EpicSynth1.SetEnvLegatoEnabled(SynthPreset.bLegato); EpicSynth1.SetEnvRetriggerMode(SynthPreset.bRetrigger); EpicSynth1.SetFilterFrequency(SynthPreset.FilterFrequency); EpicSynth1.SetFilterQ(SynthPreset.FilterQ); EpicSynth1.SetFilterType((Audio::EFilter::Type)SynthPreset.FilterType); EpicSynth1.SetFilterAlgorithm(SynthPreset.FilterAlgorithm); EpicSynth1.SetStereoDelayIsEnabled(SynthPreset.bStereoDelayEnabled); EpicSynth1.SetStereoDelayMode((Audio::EStereoDelayMode::Type)SynthPreset.StereoDelayMode); EpicSynth1.SetStereoDelayTimeMsec(SynthPreset.StereoDelayTime); EpicSynth1.SetStereoDelayFeedback(SynthPreset.StereoDelayFeedback); EpicSynth1.SetStereoDelayWetLevel(SynthPreset.StereoDelayWetlevel); EpicSynth1.SetStereoDelayRatio(SynthPreset.StereoDelayRatio); EpicSynth1.SetChorusEnabled(SynthPreset.bChorusEnabled); EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Left, SynthPreset.ChorusDepth); EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Center, SynthPreset.ChorusDepth); EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Right, SynthPreset.ChorusDepth); EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Left, SynthPreset.ChorusFeedback); EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Center, SynthPreset.ChorusFeedback); EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Right, SynthPreset.ChorusFeedback); EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Left, SynthPreset.ChorusFrequency); EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Center, SynthPreset.ChorusFrequency); EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Right, SynthPreset.ChorusFrequency); // Make sure we clear out any existing patches EpicSynth1.ClearPatches(); // Now loop through all the patches for (const FEpicSynth1Patch& Patch : SynthPreset.Patches) { if (Patch.PatchCables.Num() > 0) { EpicSynth1.CreatePatch(Patch.PatchSource, Patch.PatchCables, true); } } })
```

<a id="sym-755657"></a>

## UModularSynthComponent::SetSynthPreset::__anone22a03913902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 465 · function

```
UModularSynthComponent::SetSynthPreset::__anone22a03913902()
```

Лямбда AST · строки 465–556

```
464 Захват лямбды — [this, SynthPreset]
466 Вызывает EpicSynth1.SetMonoMode(!SynthPreset.bEnablePolyphony)
468 Вызывает EpicSynth1.SetOscType(0, (Audio::EOsc::Type)SynthPreset.Osc1Type)
469 Вызывает EpicSynth1.SetOscGain(0, SynthPreset.Osc1Gain)
470 Вызывает EpicSynth1.SetOscOctave(0, SynthPreset.Osc1Octave)
471 Вызывает EpicSynth1.SetOscSemitones(0, SynthPreset.Osc1Semitones)
472 Вызывает EpicSynth1.SetOscCents(0, SynthPreset.Osc1Cents)
473 Вызывает EpicSynth1.SetOscPulseWidth(0, SynthPreset.Osc1PulseWidth)
475 Вызывает EpicSynth1.SetOscType(1, (Audio::EOsc::Type)SynthPreset.Osc2Type)
476 Вызывает EpicSynth1.SetOscGain(1, SynthPreset.Osc2Gain)
477 Вызывает EpicSynth1.SetOscOctave(1, SynthPreset.Osc2Octave)
478 Вызывает EpicSynth1.SetOscSemitones(1, SynthPreset.Osc2Semitones)
479 Вызывает EpicSynth1.SetOscCents(1, SynthPreset.Osc2Cents)
480 Вызывает EpicSynth1.SetOscPulseWidth(1, SynthPreset.Osc2PulseWidth)
482 Вызывает EpicSynth1.SetOscPortamento(SynthPreset.Portamento)
483 Вызывает EpicSynth1.SetOscUnison(SynthPreset.bEnableUnison)
484 Вызывает EpicSynth1.SetOscSync(SynthPreset.bEnableOscillatorSync)
486 Вызывает EpicSynth1.SetOscSpread(SynthPreset.Spread)
487 Вызывает EpicSynth1.SetPan(SynthPreset.Pan)
489 Вызывает EpicSynth1.SetLFOFrequency(0, SynthPreset.LFO1Frequency)
490 Вызывает EpicSynth1.SetLFOGain(0, SynthPreset.LFO1Gain)
491 Вызывает EpicSynth1.SetLFOType(0, (Audio::ELFO::Type)SynthPreset.LFO1Type)
492 Вызывает EpicSynth1.SetLFOMode(0, (Audio::ELFOMode::Type)SynthPreset.LFO1Mode)
493 Вызывает EpicSynth1.SetLFOPatch(0, SynthPreset.LFO1PatchType)
495 Вызывает EpicSynth1.SetLFOFrequency(1, SynthPreset.LFO2Frequency)
496 Вызывает EpicSynth1.SetLFOGain(1, SynthPreset.LFO2Gain)
497 Вызывает EpicSynth1.SetLFOType(1, (Audio::ELFO::Type)SynthPreset.LFO2Type)
498 Вызывает EpicSynth1.SetLFOMode(1, (Audio::ELFOMode::Type)SynthPreset.LFO2Mode)
499 Вызывает EpicSynth1.SetLFOPatch(1, SynthPreset.LFO2PatchType)
501 Вызывает EpicSynth1.SetGainDb(SynthPreset.GainDb)
503 Вызывает EpicSynth1.SetEnvAttackTime(SynthPreset.AttackTime)
504 Вызывает EpicSynth1.SetEnvDecayTime(SynthPreset.DecayTime)
505 Вызывает EpicSynth1.SetEnvSustainGain(SynthPreset.SustainGain)
506 Вызывает EpicSynth1.SetEnvReleaseTime(SynthPreset.ReleaseTime)
508 Вызывает EpicSynth1.SetModEnvPatch(SynthPreset.ModEnvPatchType)
509 Вызывает EpicSynth1.SetModEnvBiasPatch(SynthPreset.ModEnvBiasPatchType)
510 Вызывает EpicSynth1.SetModEnvInvert(SynthPreset.bInvertModulationEnvelope)
511 Вызывает EpicSynth1.SetModEnvBiasInvert(SynthPreset.bInvertModulationEnvelopeBias)
512 Вызывает EpicSynth1.SetModEnvDepth(SynthPreset.ModulationEnvelopeDepth)
513 Вызывает EpicSynth1.SetModEnvAttackTime(SynthPreset.ModulationEnvelopeAttackTime)
514 Вызывает EpicSynth1.SetModEnvDecayTime(SynthPreset.ModulationEnvelopeDecayTime)
515 Вызывает EpicSynth1.SetModEnvSustainGain(SynthPreset.ModulationEnvelopeSustainGain)
516 Вызывает EpicSynth1.SetModEnvReleaseTime(SynthPreset.ModulationEnvelopeReleaseTime)
518 Вызывает EpicSynth1.SetEnvLegatoEnabled(SynthPreset.bLegato)
519 Вызывает EpicSynth1.SetEnvRetriggerMode(SynthPreset.bRetrigger)
521 Вызывает EpicSynth1.SetFilterFrequency(SynthPreset.FilterFrequency)
522 Вызывает EpicSynth1.SetFilterQ(SynthPreset.FilterQ)
523 Вызывает EpicSynth1.SetFilterType((Audio::EFilter::Type)SynthPreset.FilterType)
524 Вызывает EpicSynth1.SetFilterAlgorithm(SynthPreset.FilterAlgorithm)
526 Вызывает EpicSynth1.SetStereoDelayIsEnabled(SynthPreset.bStereoDelayEnabled)
527 Вызывает EpicSynth1.SetStereoDelayMode((Audio::EStereoDelayMode::Type)SynthPreset.StereoDelayMode)
528 Вызывает EpicSynth1.SetStereoDelayTimeMsec(SynthPreset.StereoDelayTime)
529 Вызывает EpicSynth1.SetStereoDelayFeedback(SynthPreset.StereoDelayFeedback)
530 Вызывает EpicSynth1.SetStereoDelayWetLevel(SynthPreset.StereoDelayWetlevel)
531 Вызывает EpicSynth1.SetStereoDelayRatio(SynthPreset.StereoDelayRatio)
533 Вызывает EpicSynth1.SetChorusEnabled(SynthPreset.bChorusEnabled)
534 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Left, SynthPreset.ChorusDepth)
535 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Center, SynthPreset.ChorusDepth)
536 Вызывает EpicSynth1.SetChorusDepth(Audio::EChorusDelays::Right, SynthPreset.ChorusDepth)
537 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Left, SynthPreset.ChorusFeedback)
538 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Center, SynthPreset.ChorusFeedback)
539 Вызывает EpicSynth1.SetChorusFeedback(Audio::EChorusDelays::Right, SynthPreset.ChorusFeedback)
540 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Left, SynthPreset.ChorusFrequency)
541 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Center, SynthPreset.ChorusFrequency)
542 Вызывает EpicSynth1.SetChorusFrequency(Audio::EChorusDelays::Right, SynthPreset.ChorusFrequency)
545 Вызывает EpicSynth1.ClearPatches()
548 Перебор — for (const FEpicSynth1Patch& Patch : SynthPreset.Patches)
550   Если (Patch.PatchCables.Num() > 0)
552     Вызывает EpicSynth1.CreatePatch(Patch.PatchSource, Patch.PatchCables, true)
```

<a id="sym-755658"></a>

## UModularSynthComponent::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 559 · function

```
FPatchId UModularSynthComponent::CreatePatch(const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnabledByDefault)
```

Возвращает результат EpicSynth1.CreatePatch с аргументами PatchSource, PatchCables, bEnabledByDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает EpicSynth1.CreatePatch(PatchSource, PatchCables, bEnabledByDefault)
```

<a id="sym-755659"></a>

## UModularSynthComponent::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 564 · function

```
bool UModularSynthComponent::SetEnablePatch(const FPatchId PatchId,const bool bIsEnabled)
```

Возвращает результат EpicSynth1.SetEnablePatch с аргументами PatchId, bIsEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает EpicSynth1.SetEnablePatch(PatchId, bIsEnabled)
```

<a id="sym-755660"></a>

## UModularSynthComponent::UModularSynthComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 569 · function

```
UModularSynthComponent::UModularSynthComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 569–573

```
570 Инициализирует — : Super(ObjectInitializer)
572 Записывает в VoiceCount значение 8
```

<a id="sym-755661"></a>

## UModularSynthComponent::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 575 · function

```
bool UModularSynthComponent::Init(int32 & SampleRate)
```

AST · строки 575–608

```
577 Записывает в NumChannels значение 2
579 Вызывает EpicSynth1.Init(SampleRate, VoiceCount)
582 Вызывает SetEnablePolyphony(false)
583 Вызывает SetOscType(0, ESynth1OscType::Saw)
584 Вызывает SetOscType(1, ESynth1OscType::Saw)
585 Вызывает SetOscCents(1, 2.5f)
586 Вызывает SetOscPulsewidth(0, 0.5f)
587 Вызывает SetOscPulsewidth(1, 0.5f)
588 Вызывает SetEnableUnison(false)
589 Вызывает SetSpread(0.5f)
590 Вызывает SetGainDb(-3.0f)
591 Вызывает SetAttackTime(10.0f)
592 Вызывает SetDecayTime(100.0f)
593 Вызывает SetSustainGain(0.707f)
594 Вызывает SetReleaseTime(5000.0f)
595 Вызывает SetEnableLegato(true)
596 Вызывает SetEnableRetrigger(false)
597 Вызывает SetFilterFrequency(1200.0f)
598 Вызывает SetFilterQ(2.0f)
599 Вызывает SetFilterAlgorithm(ESynthFilterAlgorithm::Ladder)
600 Вызывает SetStereoDelayIsEnabled(true)
601 Вызывает SetStereoDelayMode(ESynthStereoDelayMode::PingPong)
602 Вызывает SetStereoDelayRatio(0.2f)
603 Вызывает SetStereoDelayFeedback(0.7f)
604 Вызывает SetStereoDelayWetlevel(0.3f)
605 Вызывает SetChorusEnabled(false)
607 Возвращает true
```

<a id="sym-755662"></a>

## UModularSynthComponent::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 610 · function

```
int32 UModularSynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 610–617

```
612 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex += NumChannels)
614   Вызывает EpicSynth1.GenerateFrame(&OutAudio[SampleIndex])
616 Возвращает NumSamples
```

<a id="sym-755663"></a>

## UModularSynthLibrary::AddModularSynthPresetToBankAsset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/EpicSynth1Component.cpp, строка 620 · function

```
void UModularSynthLibrary::AddModularSynthPresetToBankAsset(UModularSynthPresetBank * InBank,const FModularSynthPreset & Preset,const FString & PresetName)
```

AST · строки 620–631

```
622 Если (GIsEditor)
624   Объявляет — FModularSynthPresetBankEntry NewBankEntry;
625   Записывает в NewBankEntry.PresetName значение PresetName
626   Записывает в NewBankEntry.Preset значение Preset
628   Вызывает InBank->Presets.Add(NewBankEntry)
629   Вызывает InBank->MarkPackageDirty()
```

<a id="sym-755664"></a>

## Audio::FFlexiverb::FFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 26 · function

```
Audio::FFlexiverb::FFlexiverb()
```

AST · строки 26–30

```
27 Инициализирует — : DecayFactor(0.0f) , ScatteringMatrixLength(0)
29 Пустое тело функции.
```

<a id="sym-755665"></a>

## Audio::FFlexiverb::~FFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 32 · function

```
Audio::FFlexiverb::~FFlexiverb()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-755666"></a>

## Audio::FFlexiverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 36 · function

```
void Audio::FFlexiverb::Init(const int32 InSampleRate,const FFlexiverbSettings Settings)
```

AST · строки 36–51

```
38 Записывает в SampleRate значение InSampleRate
39 Вызывает PreDelayLine.Init(SampleRate, 2.0f)
41 Вызывает SetSettings(Settings)
43 Вызывает APFArray.Init(FDelayAPF(), NumberOfAPFDiffusers)
44 Объявляет — int32 Index = 0;
45 Перебор — for (FDelayAPF& Filter : APFArray)
47   Вызывает Filter.Init(SampleRate)
48   Объявляет — float DelayTime = APFAmountFactor[Index++];
49   Вызывает Filter.SetDelaySamples(DelayTime)
```

<a id="sym-755667"></a>

## Audio::FFlexiverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 53 · function

```
void Audio::FFlexiverb::SetSettings(const FFlexiverbSettings & InSettings)
```

AST · строки 53–62

```
55 Если (InSettings.Complexity != ScatteringMatrixLength)
57   Вызывает UpdateComplexity(InSettings.Complexity)
60 Записывает в PrivateSettings значение InSettings
61 Вызывает Update()
```

<a id="sym-755668"></a>

## Audio::FFlexiverb::Update

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 64 · function

```
void Audio::FFlexiverb::Update()
```

AST · строки 64–83

```
67 Записывает в DecayFactor значение 0.49999f + (FMath::LogX(60.0f, PrivateSettings.DecayTime / 12.0f) + 1.0f) * 0.5f
70 Вызывает check(DecayFactor < 1.0f)
73 Вызывает PreDelayLine.SetDelayMsec(PrivateSettings.PreDelay)
75 Цикл — for (int32 Column = 0; Column < ScatteringMatrixLength; Column++)
78   Объявляет — float TransitionFrequencyHz = (FMath::FRand() - 0.5f) * DiffusenessFrequencyFactor + PrivateSettings.RoomDampening;
81   Вызывает DampeningArray[Column].SetFrequency(0.5f * TransitionFrequencyHz / SampleRate)
```

<a id="sym-755669"></a>

## Audio::FFlexiverb::UpdateComplexity

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 85 · function

```
void Audio::FFlexiverb::UpdateComplexity(const int32 Complexity)
```

AST · строки 85–99

```
87 Записывает в ScatteringMatrixLength значение Complexity * 2 + 1
88 Вызывает DelayLines.Init(FDelayAPF(), ScatteringMatrixLength)
89 Объявляет — int32 Index = 0;
90 Перебор — for (FDelayAPF& Delay : DelayLines)
92   Вызывает Delay.Init(SampleRate, 10.0f)
93   Вызывает Delay.SetDelaySamples(DelayLineSampleLengths[Index++])
96 Вызывает DampeningArray.Init(FOnePoleLPF(), ScatteringMatrixLength)
```

<a id="sym-755670"></a>

## Audio::FFlexiverb::ProcessAudioFrame

Plugins/Runtime/Synthesis/Source/Synthesis/Private/Flexiverb.cpp, строка 101 · function

```
void Audio::FFlexiverb::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

AST · строки 101–166

```
103 Объявляет — float DiffusedInput = 0.0f;
104 Объявляет — float DryInput = 0.0f;
105 Объявляет — float Temp;
106 Объявляет — float OutputAccumulator = 0.0f;
109 Цикл — for (int32 Channel = 0; Channel < InChannels; Channel++)
111   Обновляет DryInput операцией += с InBuffer[Channel]
114 Обновляет DryInput операцией /= с InChannels
117 Записывает в DryInput значение PreDelayLine.ProcessAudioSample(DryInput)
120 Объявляет — FDelayAPF* APFArrayPtr = APFArray.GetData();
121 Цикл — for (int32 APFIndex = 0; APFIndex < APFArray.Num(); ++APFIndex)
123   Записывает в DryInput значение APFArrayPtr[APFIndex].ProcessAudioSample(DryInput)
127 Объявляет — FDelayAPF* DelayLinesPtr = DelayLines.GetData();
128 Объявляет — FOnePoleLPF* DampeningArrayPtr = DampeningArray.GetData();
129 Цикл — for (int32 DelayColumn = 0; DelayColumn < ScatteringMatrixLength; DelayColumn++)
131   Записывает в Temp значение DryInput
134   Цикл — for (int32 DelayRow = 0; DelayRow < ScatteringMatrixLength; ++DelayRow)
136     Объявляет — const int32 NextIndex = (DelayColumn + 1) % ScatteringMatrixLength;
137     Обновляет Temp операцией += с DelayLinesPtr[NextIndex].Read()
141     Если (DelayRow != DelayColumn)
143       Обновляет Temp операцией *= с -1.0f
148   Обновляет Temp операцией *= с DecayFactor
151   Записывает в Temp значение DampeningArrayPtr[DelayColumn].ProcessAudioSample(Temp)
154   Записывает в Temp значение DelayLinesPtr[DelayColumn].ProcessAudioSample(Temp)
157   Обновляет OutputAccumulator операцией += с Temp
161 Обновляет OutputAccumulator операцией /= с OutChannels
162 Цикл — for (int32 Channel = 0; Channel < OutChannels; Channel++)
164   Записывает в OutBuffer[Channel] значение OutputAccumulator
```

<a id="sym-755671"></a>

## Audio::FMonoWaveTable::FMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 11 · function

```
Audio::FMonoWaveTable::FMonoWaveTable()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-755672"></a>

## Audio::FMonoWaveTable::~FMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 13 · function

```
Audio::FMonoWaveTable::~FMonoWaveTable()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-755673"></a>

## Audio::FMonoWaveTable::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 15 · function

```
void Audio::FMonoWaveTable::Init(int32 & InSampleRate,DefaultWaveTableIndexType InNumTableElements,float InWaveTableResolution)
```

AST · строки 15–71

```
20 Записывает в OutputSampleRate значение static_cast<float>(InSampleRate)
21 Записывает в WaveTableResolution значение InWaveTableResolution
24 Вызывает WaveTableMatrix.Init({}, InNumTableElements)
26 Если (!bInitialized)
29   Записывает в WaveTablePosition значение 0.5f
30   Записывает в LastWaveTablePosition значение WaveTablePosition
31   Записывает в FrequencyInHz значение 220.0f
32   Записывает в Phase значение 0.0f
35   Вызывает PosLfo.Init(OutputSampleRate)
36   Вызывает PosLfo.SetBipolar(false)
37   Вызывает PosLfo.SetType(Audio::ELFO::Sine)
38   Вызывает PosLfo.SetFrequency(0.0f)
39   Вызывает PosLfo.SetGainMod(0.0f)
40   Вызывает PosLfo.Start()
43   Вызывает AmpEnv.SetAttackTime(1)
44   Вызывает AmpEnv.SetSustainGain(1.0f)
45   Вызывает AmpEnv.SetReleaseTime(4000)
46   Вызывает AmpEnv.SetDepth(1.0f)
47   Вызывает AmpEnv.SetLegato(true)
48   Вызывает AmpEnv.SetRetrigger(true)
50   Вызывает LPFEnv.SetAttackTime(1)
51   Вызывает LPFEnv.SetSustainGain(1.0f)
52   Вызывает LPFEnv.SetReleaseTime(4000)
53   Вызывает LPFEnv.SetDepth(1.0f)
54   Вызывает LPFEnv.SetLegato(true)
55   Вызывает LPFEnv.SetRetrigger(true)
58   Записывает в LPFBaseFreqHz значение 1000
59   Записывает в LPFMaxModOffsetOctaves значение 9
60   Записывает в LPFCeilingHz значение 8000
61   Записывает в LastLPFFreqHz значение LPFBaseFreqHz
62   Вызывает LPF.Init(OutputSampleRate, 1)
63   Вызывает LPF.SetFrequency(LPFBaseFreqHz)
64   Вызывает LPF.SetQ(3.0f)
67   Записывает в PitchOffsetCents значение 0.0f
69   Записывает в bInitialized значение true
```

<a id="sym-755674"></a>

## Audio::FMonoWaveTable::UpdateWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 73 · function

```
void Audio::FMonoWaveTable::UpdateWaveTable(DefaultWaveTableIndexType Index,const TArray<float> & InTable)
```

AST · строки 73–84

```
75 Вызывает check(Index <= WaveTableMatrix.Num())
77 Если (Index == WaveTableMatrix.Num())
79   Объявляет — TSampleBuffer<float> TempBuffer(WaveTableMatrix[Index - 1]);
80   Вызывает WaveTableMatrix.Add(TempBuffer)
83 Вызывает WaveTableMatrix[Index].CopyFrom(InTable, 1, OutputSampleRate)
```

<a id="sym-755675"></a>

## Audio::FMonoWaveTable::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 86 · function

```
void Audio::FMonoWaveTable::NoteOn(float InFrequency,float Velocity)
```

AST · строки 86–103

```
88 Если (Velocity < SMALL_NUMBER)
90   Вызывает NoteOff(InFrequency)
92 Иначе
94   Записывает в FrequencyInHz значение InFrequency
96   Вызывает NoteStack.Push(InFrequency)
98   Вызывает AmpEnv.StartLegato(Velocity)
99   Вызывает LPFEnv.StartLegato()
101   Записывает в bIsPlaying значение true
```

<a id="sym-755676"></a>

## Audio::FMonoWaveTable::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 105 · function

```
void Audio::FMonoWaveTable::NoteOff(float InFrequency)
```

AST · строки 105–118

```
107 Вызывает NoteStack.Remove(InFrequency)
109 Если (!NoteStack.Num() && !bIsSustainPedalPressed)
111   Вызывает AmpEnv.Stop()
112   Вызывает LPFEnv.Stop()
114 Иначе
114   Если (NoteStack.Num())
116     Записывает в FrequencyInHz значение NoteStack.Top()
```

<a id="sym-755677"></a>

## Audio::FMonoWaveTable::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 120 · function

```
DefaultWaveTableIndexType Audio::FMonoWaveTable::OnGenerateAudio(float * OutAudio,DefaultWaveTableIndexType NumSamples)
```

AST · строки 120–201

```
123 Если (!WaveTableMatrix.Num())
125   Возвращает 0
128 Объявляет — const int32 NumTables = WaveTableMatrix.Num();
129 Цикл — for (int32 i = 0; i < NumTables; ++i)
131   Если (WaveTableMatrix[i].GetNumFrames() == 0)
133     Возвращает 0
139 Объявляет — const float TargetFrequency = (FrequencyInHz * Audio::GetFrequencyMultiplier(PitchOffsetCents / 100.0f));
140 Вызывает check(TargetFrequency >= SMALL_NUMBER)
142 Объявляет — const float TargetPeriod = OutputSampleRate / TargetFrequency;
143 Вызывает check(TargetPeriod >= SMALL_NUMBER)
145 Объявляет — const float TableStepSize = WaveTableResolution / TargetPeriod;
150 Объявляет — float EnvOut = LPFEnv.Generate();
151 Объявляет — float Exponent = EnvOut * LPFMaxModOffsetOctaves;
152 Объявляет — float PitchScalar = FMath::Pow(2.0f, Exponent);
153 Объявляет — const float NewLPFFreq = FMath::Clamp(LPFBaseFreqHz * PitchScalar, 0.0f, LPFCeilingHz);
156 Объявляет — const float LPFStepSize = (NewLPFFreq - LastLPFFreqHz) / static_cast<float>(NumSamples);
157 Объявляет — const float AmpSustainStepSize = (NewAmpSustain - LastAmpSustain) / static_cast<float>(NumSamples);
158 Объявляет — const float PosStep = (WaveTablePosition - LastWaveTablePosition) / static_cast<float>(NumSamples);
161 Цикл — for (DefaultWaveTableIndexType i = 0; i < NumSamples; ++i)
164   Объявляет — float WaveTableOutput, LPFOutput;
168   Вызывает LPF.SetFrequency(LastLPFFreqHz += LPFStepSize)
169   Вызывает LPF.Update()
172   Вызывает LPFEnv.Generate()
173   Вызывает PosLfo.Update()
176   Объявляет — const float CurrentModulatedPosition = (LastWaveTablePosition += PosStep) + PosLfo.Generate();
179   Записывает в Phase значение UpdateWaveTableLookupOutput(Phase)
180   Записывает в WaveTableOutput значение GetMonoSynthOutput(CurrentModulatedPosition)
183   Вызывает LPF.ProcessAudioFrame(&WaveTableOutput, &LPFOutput)
186   Вызывает AmpEnv.SetSustainGain(LastAmpSustain += AmpSustainStepSize)
187   Записывает в OutAudio[i] значение AmpEnv.Generate() * LPFOutput
189   Обновляет Phase операцией += с TableStepSize
193 Записывает в bIsPlaying значение !AmpEnv.IsDone()
196 Записывает в LastWaveTablePosition значение WaveTablePosition
197 Записывает в LastLPFFreqHz значение NewLPFFreq
198 Записывает в LastAmpSustain значение NewAmpSustain
200 Возвращает NumSamples
```

<a id="sym-755678"></a>

## Audio::FMonoWaveTable::UpdateWaveTableLookupOutput

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 203 · function

```
float Audio::FMonoWaveTable::UpdateWaveTableLookupOutput(float InPhaseIndex)
```

AST · строки 203–217

```
205 Объявляет — const int32 NumTables = WaveTableMatrix.Num();
206 Вызывает WaveTableLookupOutput.SetNumUninitialized(NumTables)
208 Объявляет — TArray<float> Temp;
210 Цикл — for (int32 i = 0; i < NumTables; ++i)
212   Записывает в InPhaseIndex значение WaveTableMatrix[i].GetAudioFrameAtFractionalIndex(InPhaseIndex, Temp)
213   Записывает в WaveTableLookupOutput[i] значение Temp[0]
216 Возвращает InPhaseIndex
```

<a id="sym-755679"></a>

## Audio::FMonoWaveTable::GetMonoSynthOutput

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 219 · function

```
float Audio::FMonoWaveTable::GetMonoSynthOutput(float InTablePosition)
```

AST · строки 219–241

```
221 Записывает в InTablePosition значение FMath::Clamp(InTablePosition, 0.0f, 1.0f)
224 Обновляет InTablePosition операцией *= с static_cast<float>(WaveTableMatrix.Num() - 1)
227 Объявляет — int32 WholeIndexA = FMath::FloorToInt(InTablePosition);
228 Объявляет — int32 WholeIndexB = WholeIndexA + 1;
230 Если (WholeIndexB == WaveTableMatrix.Num())
233   Записывает в WholeIndexB значение 0
236 Объявляет — const float Alpha = FMath::Fmod(InTablePosition, 1.0f);
237 Объявляет — const float SampleA = WaveTableLookupOutput[WholeIndexA];
238 Объявляет — const float SampleB = WaveTableLookupOutput[WholeIndexB];
240 Возвращает FMath::Lerp(SampleA, SampleB, Alpha)
```

<a id="sym-755680"></a>

## Audio::FMonoWaveTable::SetPosLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 243 · function

```
void Audio::FMonoWaveTable::SetPosLFOFrequency(const float InLFOFrequency)
```

Передаёт управление PosLfo.SetFrequency с аргументами InLFOFrequency. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает PosLfo.SetFrequency(InLFOFrequency)
```

<a id="sym-755681"></a>

## Audio::FMonoWaveTable::SetPosLFODepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 248 · function

```
void Audio::FMonoWaveTable::SetPosLFODepth(const float InLFODepth)
```

Передаёт управление PosLfo.SetGainMod с аргументами InLFODepth. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает PosLfo.SetGainMod(InLFODepth)
```

<a id="sym-755682"></a>

## Audio::FMonoWaveTable::SetPosLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 253 · function

```
void Audio::FMonoWaveTable::SetPosLFOType(const ELFO::Type InLFOType)
```

Передаёт управление PosLfo.SetType с аргументами InLFOType. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает PosLfo.SetType(InLFOType)
```

<a id="sym-755683"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 258 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeAttackTime(const float InAttackTimeMsec)
```

AST · строки 258–261

```
260 Вызывает AmpEnv.SetAttackTime(FMath::Max(InAttackTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755684"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 263 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeDecayTime(const float InDecayTimeMsec)
```

AST · строки 263–266

```
265 Вызывает AmpEnv.SetDecayTime(FMath::Max(InDecayTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755685"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 268 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeSustainGain(const float InSustainGain)
```

Выполняет присваивание NewAmpSustain из InSustainGain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–271

```
270 Записывает в NewAmpSustain значение InSustainGain
```

<a id="sym-755686"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 273 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 273–276

```
275 Вызывает AmpEnv.SetReleaseTime(FMath::Max(InReleaseTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755687"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 278 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeInvert(const bool bInInvert)
```

Передаёт управление AmpEnv.SetReleaseTime с аргументами bInInvert. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает AmpEnv.SetReleaseTime(bInInvert)
```

<a id="sym-755688"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 283 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeBiasInvert(const bool bInBiasInvert)
```

Передаёт управление AmpEnv.SetBiasInvert с аргументами bInBiasInvert. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает AmpEnv.SetBiasInvert(bInBiasInvert)
```

<a id="sym-755689"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 288 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeDepth(const float InDepth)
```

Передаёт управление AmpEnv.SetDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает AmpEnv.SetDepth(InDepth)
```

<a id="sym-755690"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 293 · function

```
void Audio::FMonoWaveTable::SetAmpEnvelopeBiasDepth(const float InDepth)
```

Передаёт управление AmpEnv.SetBiasDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает AmpEnv.SetBiasDepth(InDepth)
```

<a id="sym-755691"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 298 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeAttackTime(const float InAttackTimeMsec)
```

AST · строки 298–301

```
300 Вызывает LPFEnv.SetAttackTime(FMath::Max(InAttackTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755692"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopenDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 303 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopenDecayTime(const float InDecayTimeMsec)
```

AST · строки 303–306

```
305 Вызывает LPFEnv.SetDecayTime(FMath::Max(InDecayTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755693"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 308 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeSustainGain(const float InSustainGain)
```

Передаёт управление LPFEnv.SetSustainGain с аргументами InSustainGain. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает LPFEnv.SetSustainGain(InSustainGain)
```

<a id="sym-755694"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 313 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 313–316

```
315 Вызывает LPFEnv.SetReleaseTime(FMath::Max(InReleaseTimeMsec, MinimumEnvelopeTimeMSEC))
```

<a id="sym-755695"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 318 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeInvert(const bool bInInvert)
```

Передаёт управление LPFEnv.SetInvert с аргументами bInInvert. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает LPFEnv.SetInvert(bInInvert)
```

<a id="sym-755696"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 323 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeBiasInvert(const bool bInBiasInvert)
```

Передаёт управление LPFEnv.SetBiasInvert с аргументами bInBiasInvert. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает LPFEnv.SetBiasInvert(bInBiasInvert)
```

<a id="sym-755697"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 328 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeDepth(const float InDepth)
```

Передаёт управление LPFEnv.SetDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает LPFEnv.SetDepth(InDepth)
```

<a id="sym-755698"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 333 · function

```
void Audio::FMonoWaveTable::SetFilterEnvelopeBiasDepth(const float InDepth)
```

Передаёт управление LPFEnv.SetBiasDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает LPFEnv.SetBiasDepth(InDepth)
```

<a id="sym-755699"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 338 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeAttackTime(const float InAttackTimeMsec)
```

Передаёт управление PosEnv.SetAttackTime с аргументами InAttackTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает PosEnv.SetAttackTime(InAttackTimeMsec)
```

<a id="sym-755700"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 343 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeDecayTime(const float InDecayTimeMsec)
```

Передаёт управление PosEnv.SetDecayTime с аргументами InDecayTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает PosEnv.SetDecayTime(InDecayTimeMsec)
```

<a id="sym-755701"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 348 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeSustainGain(const float InSustainGain)
```

Передаёт управление PosEnv.SetSustainGain с аргументами InSustainGain. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает PosEnv.SetSustainGain(InSustainGain)
```

<a id="sym-755702"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 353 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

Передаёт управление PosEnv.SetReleaseTime с аргументами InReleaseTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает PosEnv.SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-755703"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 358 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeInvert(const bool bInInvert)
```

Передаёт управление PosEnv.SetInvert с аргументами bInInvert. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает PosEnv.SetInvert(bInInvert)
```

<a id="sym-755704"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 363 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeBiasInvert(const bool bInBiasInvert)
```

Передаёт управление PosEnv.SetBiasInvert с аргументами bInBiasInvert. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает PosEnv.SetBiasInvert(bInBiasInvert)
```

<a id="sym-755705"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 368 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeDepth(const float InDepth)
```

Передаёт управление PosEnv.SetDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает PosEnv.SetDepth(InDepth)
```

<a id="sym-755706"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 373 · function

```
void Audio::FMonoWaveTable::SetPositionEnvelopeBiasDepth(const float InDepth)
```

Передаёт управление PosEnv.SetBiasDepth с аргументами InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает PosEnv.SetBiasDepth(InDepth)
```

<a id="sym-755707"></a>

## Audio::FMonoWaveTable::SetSustainPedalPressed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/MonoWaveTable.cpp, строка 378 · function

```
void Audio::FMonoWaveTable::SetSustainPedalPressed(bool bInSustainPedalState)
```

AST · строки 378–388

```
381 Если (!bInSustainPedalState && !NoteStack.Num())
383   Вызывает AmpEnv.Stop()
384   Вызывает LPFEnv.Stop()
387 Записывает в bIsSustainPedalPressed значение bInSustainPedalState
```

<a id="sym-755708"></a>

## FSourceEffectBitCrusher::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 9 · function

```
void FSourceEffectBitCrusher::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 9–29

```
11 Записывает в bIsActive значение true
12 Вызывает BitCrusher.Init(InitData.SampleRate, InitData.NumSourceChannels)
14 Если (USourceEffectBitCrusherPreset* ProcPreset = Cast<USourceEffectBitCrusherPreset>(Preset.Get()))
16   Вызывает BitMod.Init(InitData.AudioDeviceId, FName("BitDepth"), false /* bInIsBuffered */)
17   Вызывает SampleRateMod.Init(InitData.AudioDeviceId, FName("SampleRate"), false /* bInIsBuffered */)
19   Объявляет — auto TransformObjectPtrSet = [](const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs) { TSet<USoundModulatorBase*> Objects; Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; }); return Objects; };
26   Вызывает SetBitModulators(TransformObjectPtrSet(ProcPreset->Settings.BitModulation.Modulators))
27   Вызывает SetSampleRateModulators(TransformObjectPtrSet(ProcPreset->Settings.SampleRateModulation.Modulators))
```

<a id="sym-755709"></a>

## FSourceEffectBitCrusher::Init::__anon8442708f0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 20 · function

```
FSourceEffectBitCrusher::Init::__anon8442708f0102(const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs)
```

Лямбда AST · строки 20–24

```
19 Захват лямбды — []
21 Объявляет — TSet<USoundModulatorBase*> Objects;
22 Вызывает Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; })
23 Возвращает Objects
```

<a id="sym-755710"></a>

## FSourceEffectBitCrusher::Init::__anon8442708f0102::__anon8442708f0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 22 · function

```
FSourceEffectBitCrusher::Init::__anon8442708f0102::__anon8442708f0202(const TObjectPtr<USoundModulatorBase>& Obj)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — []
22 Возвращает Obj
```

<a id="sym-755711"></a>

## FSourceEffectBitCrusher::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 31 · function

```
void FSourceEffectBitCrusher::OnPresetChanged()
```

AST · строки 31–36

```
33 Вызывает GET_EFFECT_SETTINGS(SourceEffectBitCrusher)
35 Записывает в SettingsCopy значение Settings
```

<a id="sym-755712"></a>

## FSourceEffectBitCrusher::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 38 · function

```
void FSourceEffectBitCrusher::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 38–51

```
40 Если (BitMod.ProcessControl(SettingsCopy.BitModulation.Value))
42   Вызывает BitCrusher.SetBitDepthCrush(BitMod.GetValue())
45 Если (SampleRateMod.ProcessControl(SettingsCopy.SampleRateModulation.Value))
47   Вызывает BitCrusher.SetSampleRateCrush(SampleRateMod.GetValue())
50 Вызывает BitCrusher.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755713"></a>

## FSourceEffectBitCrusher::SetBitModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 53 · function

```
void FSourceEffectBitCrusher::SetBitModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление BitMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает BitMod.SetModulators({ InModulator })
```

<a id="sym-755714"></a>

## FSourceEffectBitCrusher::SetBitModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 58 · function

```
void FSourceEffectBitCrusher::SetBitModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление BitMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает BitMod.SetModulators(InModulators)
```

<a id="sym-755715"></a>

## FSourceEffectBitCrusher::SetSampleRateModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 63 · function

```
void FSourceEffectBitCrusher::SetSampleRateModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление SampleRateMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает SampleRateMod.SetModulators({ InModulator })
```

<a id="sym-755716"></a>

## FSourceEffectBitCrusher::SetSampleRateModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 68 · function

```
void FSourceEffectBitCrusher::SetSampleRateModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление SampleRateMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает SampleRateMod.SetModulators(InModulators)
```

<a id="sym-755717"></a>

## USourceEffectBitCrusherPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 73 · function

```
void USourceEffectBitCrusherPreset::OnInit()
```

AST · строки 73–84

```
75 Объявляет — auto TransformObjectPtrSet = [](const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs) { TSet<USoundModulatorBase*> Objects; Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; }); return Objects; };
82 Вызывает SetBitModulators(TransformObjectPtrSet(Settings.BitModulation.Modulators))
83 Вызывает SetSampleRateModulators(TransformObjectPtrSet(Settings.SampleRateModulation.Modulators))
```

<a id="sym-755718"></a>

## USourceEffectBitCrusherPreset::OnInit::__anon8442708f0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 76 · function

```
USourceEffectBitCrusherPreset::OnInit::__anon8442708f0302(const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs)
```

Лямбда AST · строки 76–80

```
75 Захват лямбды — []
77 Объявляет — TSet<USoundModulatorBase*> Objects;
78 Вызывает Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; })
79 Возвращает Objects
```

<a id="sym-755719"></a>

## USourceEffectBitCrusherPreset::OnInit::__anon8442708f0302::__anon8442708f0402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 78 · function

```
USourceEffectBitCrusherPreset::OnInit::__anon8442708f0302::__anon8442708f0402(const TObjectPtr<USoundModulatorBase>& Obj)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает Obj
```

<a id="sym-755720"></a>

## USourceEffectBitCrusherPreset::SetBits

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 86 · function

```
void USourceEffectBitCrusherPreset::SetBits(float InBits)
```

AST · строки 86–92

```
88 Вызывает UpdateSettings([NewBits = InBits](FSourceEffectBitCrusherSettings& OutSettings) { OutSettings.BitModulation.Value = NewBits; })
```

<a id="sym-755721"></a>

## USourceEffectBitCrusherPreset::SetBits::__anon8442708f0502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 89 · function

```
USourceEffectBitCrusherPreset::SetBits::__anon8442708f0502(FSourceEffectBitCrusherSettings& OutSettings)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [NewBits = InBits]
90 Записывает в OutSettings.BitModulation.Value значение NewBits
```

<a id="sym-755722"></a>

## USourceEffectBitCrusherPreset::SetBitModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 94 · function

```
void USourceEffectBitCrusherPreset::SetBitModulator(const USoundModulatorBase * InModulator)
```

AST · строки 94–100

```
96 Вызывает IterateEffects<FSourceEffectBitCrusher>([InModulator](FSourceEffectBitCrusher& InCrusher) { InCrusher.SetBitModulator(InModulator); })
```

<a id="sym-755723"></a>

## USourceEffectBitCrusherPreset::SetBitModulator::__anon8442708f0602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 97 · function

```
USourceEffectBitCrusherPreset::SetBitModulator::__anon8442708f0602(FSourceEffectBitCrusher& InCrusher)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [InModulator]
98 Вызывает InCrusher.SetBitModulator(InModulator)
```

<a id="sym-755724"></a>

## USourceEffectBitCrusherPreset::SetBitModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 102 · function

```
void USourceEffectBitCrusherPreset::SetBitModulators(const TSet<USoundModulatorBase * > & InModulators)
```

AST · строки 102–108

```
104 Вызывает IterateEffects<FSourceEffectBitCrusher>([&InModulators](FSourceEffectBitCrusher& InCrusher) { InCrusher.SetBitModulators(InModulators); })
```

<a id="sym-755725"></a>

## USourceEffectBitCrusherPreset::SetBitModulators::__anon8442708f0702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 105 · function

```
USourceEffectBitCrusherPreset::SetBitModulators::__anon8442708f0702(FSourceEffectBitCrusher& InCrusher)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&InModulators]
106 Вызывает InCrusher.SetBitModulators(InModulators)
```

<a id="sym-755726"></a>

## USourceEffectBitCrusherPreset::SetSampleRate

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 110 · function

```
void USourceEffectBitCrusherPreset::SetSampleRate(float InSampleRate)
```

AST · строки 110–116

```
112 Вызывает UpdateSettings([NewSampleRate = InSampleRate](FSourceEffectBitCrusherSettings& OutSettings) { OutSettings.SampleRateModulation.Value = NewSampleRate; })
```

<a id="sym-755727"></a>

## USourceEffectBitCrusherPreset::SetSampleRate::__anon8442708f0802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 113 · function

```
USourceEffectBitCrusherPreset::SetSampleRate::__anon8442708f0802(FSourceEffectBitCrusherSettings& OutSettings)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [NewSampleRate = InSampleRate]
114 Записывает в OutSettings.SampleRateModulation.Value значение NewSampleRate
```

<a id="sym-755728"></a>

## USourceEffectBitCrusherPreset::SetSampleRateModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 118 · function

```
void USourceEffectBitCrusherPreset::SetSampleRateModulator(const USoundModulatorBase * InModulator)
```

AST · строки 118–124

```
120 Вызывает IterateEffects<FSourceEffectBitCrusher>([InModulator](FSourceEffectBitCrusher& InCrusher) { InCrusher.SetSampleRateModulator(InModulator); })
```

<a id="sym-755729"></a>

## USourceEffectBitCrusherPreset::SetSampleRateModulator::__anon8442708f0902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 121 · function

```
USourceEffectBitCrusherPreset::SetSampleRateModulator::__anon8442708f0902(FSourceEffectBitCrusher& InCrusher)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [InModulator]
122 Вызывает InCrusher.SetSampleRateModulator(InModulator)
```

<a id="sym-755730"></a>

## USourceEffectBitCrusherPreset::SetSampleRateModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 126 · function

```
void USourceEffectBitCrusherPreset::SetSampleRateModulators(const TSet<USoundModulatorBase * > & InModulators)
```

AST · строки 126–132

```
128 Вызывает IterateEffects<FSourceEffectBitCrusher>([&InModulators](FSourceEffectBitCrusher& InCrusher) { InCrusher.SetSampleRateModulators(InModulators); })
```

<a id="sym-755731"></a>

## USourceEffectBitCrusherPreset::SetSampleRateModulators::__anon8442708f0a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 129 · function

```
USourceEffectBitCrusherPreset::SetSampleRateModulators::__anon8442708f0a02(FSourceEffectBitCrusher& InCrusher)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [&InModulators]
130 Вызывает InCrusher.SetSampleRateModulators(InModulators)
```

<a id="sym-755732"></a>

## USourceEffectBitCrusherPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 134 · function

```
void USourceEffectBitCrusherPreset::SetSettings(const FSourceEffectBitCrusherBaseSettings & InSettings)
```

AST · строки 134–141

```
136 Вызывает UpdateSettings([NewBaseSettings = InSettings](FSourceEffectBitCrusherSettings& OutSettings) { OutSettings.BitModulation.Value = NewBaseSettings.BitDepth; OutSettings.SampleRateModulation.Value = NewBaseSettings.SampleRate; })
```

<a id="sym-755733"></a>

## USourceEffectBitCrusherPreset::SetSettings::__anon8442708f0b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 137 · function

```
USourceEffectBitCrusherPreset::SetSettings::__anon8442708f0b02(FSourceEffectBitCrusherSettings& OutSettings)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [NewBaseSettings = InSettings]
138 Записывает в OutSettings.BitModulation.Value значение NewBaseSettings.BitDepth
139 Записывает в OutSettings.SampleRateModulation.Value значение NewBaseSettings.SampleRate
```

<a id="sym-755734"></a>

## USourceEffectBitCrusherPreset::SetModulationSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectBitCrusher.cpp, строка 143 · function

```
void USourceEffectBitCrusherPreset::SetModulationSettings(const FSourceEffectBitCrusherSettings & InModulationSettings)
```

AST · строки 143–149

```
145 Вызывает UpdateSettings(InModulationSettings)
148 Вызывает OnInit()
```

<a id="sym-755735"></a>

## FSourceEffectChorus::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 8 · function

```
void FSourceEffectChorus::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 8–39

```
10 Записывает в bIsActive значение true
12 Если (USourceEffectChorusPreset* ProcPreset = Cast<USourceEffectChorusPreset>(Preset.Get()))
14   Объявляет — Audio::FDeviceId DeviceId = static_cast<Audio::FDeviceId>(InitData.AudioDeviceId);
15   Объявляет — const bool bIsBuffered = true;
16   Вызывает DepthMod.Init(DeviceId, bIsBuffered)
17   Вызывает FeedbackMod.Init(DeviceId, bIsBuffered)
18   Вызывает FrequencyMod.Init(DeviceId, FName("FilterFrequency"), bIsBuffered)
19   Вызывает WetMod.Init(DeviceId, bIsBuffered)
20   Вызывает DryMod.Init(DeviceId, bIsBuffered)
21   Вызывает SpreadMod.Init(DeviceId, bIsBuffered)
23   Объявляет — auto TransformObjectPtrSet = [](const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs) { TSet<USoundModulatorBase*> Objects; Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; }); return Objects; };
30   Вызывает SetDepthModulators(TransformObjectPtrSet(ProcPreset->Settings.DepthModulation.Modulators))
31   Вызывает SetFeedbackModulators(TransformObjectPtrSet(ProcPreset->Settings.FeedbackModulation.Modulators))
32   Вызывает SetFrequencyModulators(TransformObjectPtrSet(ProcPreset->Settings.FrequencyModulation.Modulators))
33   Вызывает SetWetModulators(TransformObjectPtrSet(ProcPreset->Settings.WetModulation.Modulators))
34   Вызывает SetDryModulators(TransformObjectPtrSet(ProcPreset->Settings.DryModulation.Modulators))
35   Вызывает SetSpreadModulators(TransformObjectPtrSet(ProcPreset->Settings.SpreadModulation.Modulators))
38 Вызывает Chorus.Init(InitData.SampleRate, InitData.NumSourceChannels, 2.0f, 64)
```

<a id="sym-755736"></a>

## FSourceEffectChorus::Init::__anon4a4222280102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 24 · function

```
FSourceEffectChorus::Init::__anon4a4222280102(const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs)
```

Лямбда AST · строки 24–28

```
23 Захват лямбды — []
25 Объявляет — TSet<USoundModulatorBase*> Objects;
26 Вызывает Algo::Transform(InPtrs, Objects, [](const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; })
27 Возвращает Objects
```

<a id="sym-755737"></a>

## FSourceEffectChorus::Init::__anon4a4222280102::__anon4a4222280202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 26 · function

```
FSourceEffectChorus::Init::__anon4a4222280102::__anon4a4222280202(const TObjectPtr<USoundModulatorBase>& Obj)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает Obj
```

<a id="sym-755738"></a>

## FSourceEffectChorus::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 41 · function

```
void FSourceEffectChorus::OnPresetChanged()
```

AST · строки 41–46

```
43 Вызывает GET_EFFECT_SETTINGS(SourceEffectChorus)
45 Записывает в SettingsCopy значение Settings
```

<a id="sym-755739"></a>

## FSourceEffectChorus::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 48 · function

```
void FSourceEffectChorus::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 48–90

```
50 Объявляет — bool bModulated = false;
52 Обновляет bModulated операцией |= с DepthMod.ProcessControl(SettingsCopy.DepthModulation.Value, InData.NumSamples)
53 Обновляет bModulated операцией |= с FeedbackMod.ProcessControl(SettingsCopy.FeedbackModulation.Value, InData.NumSamples)
54 Обновляет bModulated операцией |= с FrequencyMod.ProcessControl(SettingsCopy.FrequencyModulation.Value, InData.NumSamples)
55 Обновляет bModulated операцией |= с WetMod.ProcessControl(SettingsCopy.WetModulation.Value, InData.NumSamples)
56 Обновляет bModulated операцией |= с DryMod.ProcessControl(SettingsCopy.DryModulation.Value, InData.NumSamples)
57 Обновляет bModulated операцией |= с SpreadMod.ProcessControl(SettingsCopy.SpreadModulation.Value, InData.NumSamples)
59 Если (bModulated)
61   Объявляет — const int32 NumChannels = Chorus.GetNumChannels();
62   Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
64     Вызывает Chorus.SetWetLevel(WetMod.GetBuffer()[SampleIndex])
65     Вызывает Chorus.SetDryLevel(DryMod.GetBuffer()[SampleIndex])
66     Вызывает Chorus.SetSpread(SpreadMod.GetBuffer()[SampleIndex])
68     Объявляет — const float Depth = DepthMod.GetBuffer()[SampleIndex];
69     Вызывает Chorus.SetDepth(Audio::EChorusDelays::Left, Depth)
70     Вызывает Chorus.SetDepth(Audio::EChorusDelays::Center, Depth)
71     Вызывает Chorus.SetDepth(Audio::EChorusDelays::Right, Depth)
73     Объявляет — const float Feedback = FeedbackMod.GetBuffer()[SampleIndex];
74     Вызывает Chorus.SetFeedback(Audio::EChorusDelays::Left, Feedback)
75     Вызывает Chorus.SetFeedback(Audio::EChorusDelays::Center, Feedback)
76     Вызывает Chorus.SetFeedback(Audio::EChorusDelays::Right, Feedback)
78     Объявляет — const float Frequency = FrequencyMod.GetBuffer()[SampleIndex];
79     Вызывает Chorus.SetFrequency(Audio::EChorusDelays::Left, Frequency)
80     Вызывает Chorus.SetFrequency(Audio::EChorusDelays::Center, Frequency)
81     Вызывает Chorus.SetFrequency(Audio::EChorusDelays::Right, Frequency)
83     Вызывает Chorus.ProcessAudioFrame(&InData.InputSourceEffectBufferPtr[SampleIndex], &OutAudioBufferData[SampleIndex])
86 Иначе
88   Вызывает Chorus.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755740"></a>

## FSourceEffectChorus::SetDepthModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 92 · function

```
void FSourceEffectChorus::SetDepthModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление DepthMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает DepthMod.SetModulators({ InModulator })
```

<a id="sym-755741"></a>

## FSourceEffectChorus::SetFeedbackModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 97 · function

```
void FSourceEffectChorus::SetFeedbackModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление FeedbackMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает FeedbackMod.SetModulators({ InModulator })
```

<a id="sym-755742"></a>

## FSourceEffectChorus::SetSpreadModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 102 · function

```
void FSourceEffectChorus::SetSpreadModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление SpreadMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает SpreadMod.SetModulators({ InModulator })
```

<a id="sym-755743"></a>

## FSourceEffectChorus::SetDryModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 107 · function

```
void FSourceEffectChorus::SetDryModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление DryMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает DryMod.SetModulators({ InModulator })
```

<a id="sym-755744"></a>

## FSourceEffectChorus::SetWetModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 112 · function

```
void FSourceEffectChorus::SetWetModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление WetMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает WetMod.SetModulators({ InModulator })
```

<a id="sym-755745"></a>

## FSourceEffectChorus::SetFrequencyModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 117 · function

```
void FSourceEffectChorus::SetFrequencyModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление FrequencyMod.SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает FrequencyMod.SetModulators({ InModulator })
```

<a id="sym-755746"></a>

## FSourceEffectChorus::SetDepthModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 122 · function

```
void FSourceEffectChorus::SetDepthModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление DepthMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает DepthMod.SetModulators(InModulators)
```

<a id="sym-755747"></a>

## FSourceEffectChorus::SetFeedbackModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 127 · function

```
void FSourceEffectChorus::SetFeedbackModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление FeedbackMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает FeedbackMod.SetModulators(InModulators)
```

<a id="sym-755748"></a>

## FSourceEffectChorus::SetSpreadModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 132 · function

```
void FSourceEffectChorus::SetSpreadModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление SpreadMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает SpreadMod.SetModulators(InModulators)
```

<a id="sym-755749"></a>

## FSourceEffectChorus::SetDryModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 137 · function

```
void FSourceEffectChorus::SetDryModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление DryMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает DryMod.SetModulators(InModulators)
```

<a id="sym-755750"></a>

## FSourceEffectChorus::SetWetModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 142 · function

```
void FSourceEffectChorus::SetWetModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление WetMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает WetMod.SetModulators(InModulators)
```

<a id="sym-755751"></a>

## FSourceEffectChorus::SetFrequencyModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 147 · function

```
void FSourceEffectChorus::SetFrequencyModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление FrequencyMod.SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает FrequencyMod.SetModulators(InModulators)
```

<a id="sym-755752"></a>

## USourceEffectChorusPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 152 · function

```
void USourceEffectChorusPreset::OnInit()
```

AST · строки 152–167

```
154 Объявляет — auto TransformObjectPtrSet = [](const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs) { TSet<USoundModulatorBase*> Objects; Algo::Transform(InPtrs, Objects, [] (const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; }); return Objects; };
161 Вызывает SetDepthModulators(TransformObjectPtrSet(Settings.DepthModulation.Modulators))
162 Вызывает SetDryModulators(TransformObjectPtrSet(Settings.DryModulation.Modulators))
163 Вызывает SetWetModulators(TransformObjectPtrSet(Settings.WetModulation.Modulators))
164 Вызывает SetFeedbackModulators(TransformObjectPtrSet(Settings.FeedbackModulation.Modulators))
165 Вызывает SetFrequencyModulators(TransformObjectPtrSet(Settings.FrequencyModulation.Modulators))
166 Вызывает SetSpreadModulators(TransformObjectPtrSet(Settings.SpreadModulation.Modulators))
```

<a id="sym-755753"></a>

## USourceEffectChorusPreset::OnInit::__anon4a4222280302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 155 · function

```
USourceEffectChorusPreset::OnInit::__anon4a4222280302(const TSet<TObjectPtr<USoundModulatorBase>>& InPtrs)
```

Лямбда AST · строки 155–159

```
154 Захват лямбды — []
156 Объявляет — TSet<USoundModulatorBase*> Objects;
157 Вызывает Algo::Transform(InPtrs, Objects, [] (const TObjectPtr<USoundModulatorBase>& Obj) { return Obj; })
158 Возвращает Objects
```

<a id="sym-755754"></a>

## USourceEffectChorusPreset::OnInit::__anon4a4222280302::__anon4a4222280402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 157 · function

```
USourceEffectChorusPreset::OnInit::__anon4a4222280302::__anon4a4222280402(const TObjectPtr<USoundModulatorBase>& Obj)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает Obj
```

<a id="sym-755755"></a>

## USourceEffectChorusPreset::SetDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 169 · function

```
void USourceEffectChorusPreset::SetDepth(float InDepth)
```

AST · строки 169–175

```
171 Вызывает UpdateSettings([NewDepth = InDepth](FSourceEffectChorusSettings& OutSettings) { OutSettings.DepthModulation.Value = NewDepth; })
```

<a id="sym-755756"></a>

## USourceEffectChorusPreset::SetDepth::__anon4a4222280502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 172 · function

```
USourceEffectChorusPreset::SetDepth::__anon4a4222280502(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [NewDepth = InDepth]
173 Записывает в OutSettings.DepthModulation.Value значение NewDepth
```

<a id="sym-755757"></a>

## USourceEffectChorusPreset::SetDepthModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 177 · function

```
void USourceEffectChorusPreset::SetDepthModulator(const USoundModulatorBase * InModulator)
```

AST · строки 177–183

```
179 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetDepthModulator(InModulator); })
```

<a id="sym-755758"></a>

## USourceEffectChorusPreset::SetDepthModulator::__anon4a4222280602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 180 · function

```
USourceEffectChorusPreset::SetDepthModulator::__anon4a4222280602(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [InModulator]
181 Вызывает InDelay.SetDepthModulator(InModulator)
```

<a id="sym-755759"></a>

## USourceEffectChorusPreset::SetDepthModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 185 · function

```
void USourceEffectChorusPreset::SetDepthModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 185–191

```
187 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetDepthModulators(Modulators); })
```

<a id="sym-755760"></a>

## USourceEffectChorusPreset::SetDepthModulators::__anon4a4222280702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 188 · function

```
USourceEffectChorusPreset::SetDepthModulators::__anon4a4222280702(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&Modulators]
189 Вызывает InDelay.SetDepthModulators(Modulators)
```

<a id="sym-755761"></a>

## USourceEffectChorusPreset::SetFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 193 · function

```
void USourceEffectChorusPreset::SetFeedback(float InFeedback)
```

AST · строки 193–199

```
195 Вызывает UpdateSettings([NewFeedback = InFeedback](FSourceEffectChorusSettings& OutSettings) { OutSettings.FeedbackModulation.Value = NewFeedback; })
```

<a id="sym-755762"></a>

## USourceEffectChorusPreset::SetFeedback::__anon4a4222280802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 196 · function

```
USourceEffectChorusPreset::SetFeedback::__anon4a4222280802(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [NewFeedback = InFeedback]
197 Записывает в OutSettings.FeedbackModulation.Value значение NewFeedback
```

<a id="sym-755763"></a>

## USourceEffectChorusPreset::SetFeedbackModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 201 · function

```
void USourceEffectChorusPreset::SetFeedbackModulator(const USoundModulatorBase * InModulator)
```

AST · строки 201–207

```
203 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetFeedbackModulator(InModulator); })
```

<a id="sym-755764"></a>

## USourceEffectChorusPreset::SetFeedbackModulator::__anon4a4222280902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 204 · function

```
USourceEffectChorusPreset::SetFeedbackModulator::__anon4a4222280902(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [InModulator]
205 Вызывает InDelay.SetFeedbackModulator(InModulator)
```

<a id="sym-755765"></a>

## USourceEffectChorusPreset::SetFeedbackModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 209 · function

```
void USourceEffectChorusPreset::SetFeedbackModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 209–215

```
211 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetFeedbackModulators(Modulators); })
```

<a id="sym-755766"></a>

## USourceEffectChorusPreset::SetFeedbackModulators::__anon4a4222280a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 212 · function

```
USourceEffectChorusPreset::SetFeedbackModulators::__anon4a4222280a02(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [&Modulators]
213 Вызывает InDelay.SetFeedbackModulators(Modulators)
```

<a id="sym-755767"></a>

## USourceEffectChorusPreset::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 217 · function

```
void USourceEffectChorusPreset::SetFrequency(float InFrequency)
```

AST · строки 217–223

```
219 Вызывает UpdateSettings([NewFrequency = InFrequency](FSourceEffectChorusSettings& OutSettings) { OutSettings.FrequencyModulation.Value = NewFrequency; })
```

<a id="sym-755768"></a>

## USourceEffectChorusPreset::SetFrequency::__anon4a4222280b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 220 · function

```
USourceEffectChorusPreset::SetFrequency::__anon4a4222280b02(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [NewFrequency = InFrequency]
221 Записывает в OutSettings.FrequencyModulation.Value значение NewFrequency
```

<a id="sym-755769"></a>

## USourceEffectChorusPreset::SetFrequencyModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 225 · function

```
void USourceEffectChorusPreset::SetFrequencyModulator(const USoundModulatorBase * InModulator)
```

AST · строки 225–231

```
227 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetFrequencyModulator(InModulator); })
```

<a id="sym-755770"></a>

## USourceEffectChorusPreset::SetFrequencyModulator::__anon4a4222280c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 228 · function

```
USourceEffectChorusPreset::SetFrequencyModulator::__anon4a4222280c02(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [InModulator]
229 Вызывает InDelay.SetFrequencyModulator(InModulator)
```

<a id="sym-755771"></a>

## USourceEffectChorusPreset::SetFrequencyModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 233 · function

```
void USourceEffectChorusPreset::SetFrequencyModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 233–239

```
235 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetFrequencyModulators(Modulators); })
```

<a id="sym-755772"></a>

## USourceEffectChorusPreset::SetFrequencyModulators::__anon4a4222280d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 236 · function

```
USourceEffectChorusPreset::SetFrequencyModulators::__anon4a4222280d02(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&Modulators]
237 Вызывает InDelay.SetFrequencyModulators(Modulators)
```

<a id="sym-755773"></a>

## USourceEffectChorusPreset::SetWet

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 241 · function

```
void USourceEffectChorusPreset::SetWet(float InWet)
```

AST · строки 241–247

```
243 Вызывает UpdateSettings([NewWet = InWet](FSourceEffectChorusSettings& OutSettings) { OutSettings.WetModulation.Value = NewWet; })
```

<a id="sym-755774"></a>

## USourceEffectChorusPreset::SetWet::__anon4a4222280e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 244 · function

```
USourceEffectChorusPreset::SetWet::__anon4a4222280e02(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [NewWet = InWet]
245 Записывает в OutSettings.WetModulation.Value значение NewWet
```

<a id="sym-755775"></a>

## USourceEffectChorusPreset::SetWetModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 249 · function

```
void USourceEffectChorusPreset::SetWetModulator(const USoundModulatorBase * InModulator)
```

AST · строки 249–255

```
251 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetWetModulator(InModulator); })
```

<a id="sym-755776"></a>

## USourceEffectChorusPreset::SetWetModulator::__anon4a4222280f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 252 · function

```
USourceEffectChorusPreset::SetWetModulator::__anon4a4222280f02(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [InModulator]
253 Вызывает InDelay.SetWetModulator(InModulator)
```

<a id="sym-755777"></a>

## USourceEffectChorusPreset::SetWetModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 257 · function

```
void USourceEffectChorusPreset::SetWetModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 257–263

```
259 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetWetModulators(Modulators); })
```

<a id="sym-755778"></a>

## USourceEffectChorusPreset::SetWetModulators::__anon4a4222281002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 260 · function

```
USourceEffectChorusPreset::SetWetModulators::__anon4a4222281002(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&Modulators]
261 Вызывает InDelay.SetWetModulators(Modulators)
```

<a id="sym-755779"></a>

## USourceEffectChorusPreset::SetDry

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 265 · function

```
void USourceEffectChorusPreset::SetDry(float InDry)
```

AST · строки 265–271

```
267 Вызывает UpdateSettings([NewDry = InDry](FSourceEffectChorusSettings& OutSettings) { OutSettings.DryModulation.Value = NewDry; })
```

<a id="sym-755780"></a>

## USourceEffectChorusPreset::SetDry::__anon4a4222281102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 268 · function

```
USourceEffectChorusPreset::SetDry::__anon4a4222281102(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [NewDry = InDry]
269 Записывает в OutSettings.DryModulation.Value значение NewDry
```

<a id="sym-755781"></a>

## USourceEffectChorusPreset::SetDryModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 273 · function

```
void USourceEffectChorusPreset::SetDryModulator(const USoundModulatorBase * InModulator)
```

AST · строки 273–279

```
275 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetDryModulator(InModulator); })
```

<a id="sym-755782"></a>

## USourceEffectChorusPreset::SetDryModulator::__anon4a4222281202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 276 · function

```
USourceEffectChorusPreset::SetDryModulator::__anon4a4222281202(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [InModulator]
277 Вызывает InDelay.SetDryModulator(InModulator)
```

<a id="sym-755783"></a>

## USourceEffectChorusPreset::SetDryModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 281 · function

```
void USourceEffectChorusPreset::SetDryModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 281–287

```
283 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetDryModulators(Modulators); })
```

<a id="sym-755784"></a>

## USourceEffectChorusPreset::SetDryModulators::__anon4a4222281302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 284 · function

```
USourceEffectChorusPreset::SetDryModulators::__anon4a4222281302(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&Modulators]
285 Вызывает InDelay.SetDryModulators(Modulators)
```

<a id="sym-755785"></a>

## USourceEffectChorusPreset::SetSpread

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 289 · function

```
void USourceEffectChorusPreset::SetSpread(float InSpread)
```

AST · строки 289–295

```
291 Вызывает UpdateSettings([NewSpread = InSpread](FSourceEffectChorusSettings& OutSettings) { OutSettings.SpreadModulation.Value = NewSpread; })
```

<a id="sym-755786"></a>

## USourceEffectChorusPreset::SetSpread::__anon4a4222281402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 292 · function

```
USourceEffectChorusPreset::SetSpread::__anon4a4222281402(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [NewSpread = InSpread]
293 Записывает в OutSettings.SpreadModulation.Value значение NewSpread
```

<a id="sym-755787"></a>

## USourceEffectChorusPreset::SetSpreadModulator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 297 · function

```
void USourceEffectChorusPreset::SetSpreadModulator(const USoundModulatorBase * InModulator)
```

AST · строки 297–303

```
299 Вызывает IterateEffects<FSourceEffectChorus>([InModulator](FSourceEffectChorus& InDelay) { InDelay.SetSpreadModulator(InModulator); })
```

<a id="sym-755788"></a>

## USourceEffectChorusPreset::SetSpreadModulator::__anon4a4222281502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 300 · function

```
USourceEffectChorusPreset::SetSpreadModulator::__anon4a4222281502(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [InModulator]
301 Вызывает InDelay.SetSpreadModulator(InModulator)
```

<a id="sym-755789"></a>

## USourceEffectChorusPreset::SetSpreadModulators

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 305 · function

```
void USourceEffectChorusPreset::SetSpreadModulators(const TSet<USoundModulatorBase * > & Modulators)
```

AST · строки 305–311

```
307 Вызывает IterateEffects<FSourceEffectChorus>([&Modulators](FSourceEffectChorus& InDelay) { InDelay.SetSpreadModulators(Modulators); })
```

<a id="sym-755790"></a>

## USourceEffectChorusPreset::SetSpreadModulators::__anon4a4222281602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 308 · function

```
USourceEffectChorusPreset::SetSpreadModulators::__anon4a4222281602(FSourceEffectChorus& InDelay)
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [&Modulators]
309 Вызывает InDelay.SetSpreadModulators(Modulators)
```

<a id="sym-755791"></a>

## USourceEffectChorusPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 313 · function

```
void USourceEffectChorusPreset::SetSettings(const FSourceEffectChorusBaseSettings & InSettings)
```

AST · строки 313–324

```
315 Вызывает UpdateSettings([NewBaseSettings = InSettings](FSourceEffectChorusSettings& OutSettings) { OutSettings.DepthModulation.Value = NewBaseSettings.Depth; OutSettings.FrequencyModulation.Value = NewBaseSettings.Frequency; OutSettings.FeedbackModulation.Value = NewBaseSettings.Feedback; OutSettings.WetModulation.Value = NewBaseSettings.WetLevel; OutSettings.DryModulation.Value = NewBaseSettings.DryLevel; OutSettings.SpreadModulation.Value = NewBaseSettings.Spread; })
```

<a id="sym-755792"></a>

## USourceEffectChorusPreset::SetSettings::__anon4a4222281702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 316 · function

```
USourceEffectChorusPreset::SetSettings::__anon4a4222281702(FSourceEffectChorusSettings& OutSettings)
```

Лямбда AST · строки 316–323

```
315 Захват лямбды — [NewBaseSettings = InSettings]
317 Записывает в OutSettings.DepthModulation.Value значение NewBaseSettings.Depth
318 Записывает в OutSettings.FrequencyModulation.Value значение NewBaseSettings.Frequency
319 Записывает в OutSettings.FeedbackModulation.Value значение NewBaseSettings.Feedback
320 Записывает в OutSettings.WetModulation.Value значение NewBaseSettings.WetLevel
321 Записывает в OutSettings.DryModulation.Value значение NewBaseSettings.DryLevel
322 Записывает в OutSettings.SpreadModulation.Value значение NewBaseSettings.Spread
```

<a id="sym-755793"></a>

## USourceEffectChorusPreset::SetModulationSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectChorus.cpp, строка 326 · function

```
void USourceEffectChorusPreset::SetModulationSettings(const FSourceEffectChorusSettings & InModulationSettings)
```

AST · строки 326–332

```
328 Вызывает UpdateSettings(InModulationSettings)
331 Вызывает OnInit()
```

<a id="sym-755794"></a>

## FSourceEffectConvolutionReverbSettings::FSourceEffectConvolutionReverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 12 · function

```
FSourceEffectConvolutionReverbSettings::FSourceEffectConvolutionReverbSettings()
```

AST · строки 12–18

```
13 Инициализирует — : NormalizationVolumeDb(-24.f) , WetVolumeDb(0.f) , DryVolumeDb(-96.f) , bBypass(false)
17 Пустое тело функции.
```

<a id="sym-755795"></a>

## FSourceEffectConvolutionReverb::FSourceEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 20 · function

```
FSourceEffectConvolutionReverb::FSourceEffectConvolutionReverb(const USourceEffectConvolutionReverbPreset * InPreset)
```

AST · строки 20–29

```
21 Инициализирует — : Reverb(MakeShared<Audio::FEffectConvolutionReverb, ESPMode::ThreadSafe>())
23 Вызывает UpdateConvolutionReverb(InPreset)
25 Если (nullptr != InPreset)
27   Вызывает SetConvolutionReverbParameters(InPreset->GetSettings())
```

<a id="sym-755796"></a>

## FSourceEffectConvolutionReverb::~FSourceEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 31 · function

```
FSourceEffectConvolutionReverb::~FSourceEffectConvolutionReverb()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-755797"></a>

## FSourceEffectConvolutionReverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 35 · function

```
void FSourceEffectConvolutionReverb::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 35–45

```
37 Объявляет — using namespace Audio;
39 Записывает в NumChannels значение InitData.NumSourceChannels
41 Вызывает Reverb->SetSampleRate(InitData.SampleRate)
42 Вызывает Reverb->UpdateVersion()
43 Вызывает Reverb->Init()
44 Вызывает Reverb->UpdateChannelCount(NumChannels, NumChannels)
```

<a id="sym-755798"></a>

## FSourceEffectConvolutionReverb::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 48 · function

```
void FSourceEffectConvolutionReverb::OnPresetChanged()
```

AST · строки 48–58

```
50 Объявляет — USourceEffectConvolutionReverbPreset* ConvolutionPreset = CastChecked<USourceEffectConvolutionReverbPreset>(Preset);
51 Объявляет — FSourceEffectConvolutionReverbSettings Settings = ConvolutionPreset->GetSettings();
57 Вызывает SetConvolutionReverbParameters(Settings)
```

<a id="sym-755799"></a>

## FSourceEffectConvolutionReverb::SetConvolutionReverbParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 60 · function

```
void FSourceEffectConvolutionReverb::SetConvolutionReverbParameters(const FSourceEffectConvolutionReverbSettings & InSettings)
```

AST · строки 60–71

```
62 Объявляет — Audio::FConvolutionReverbSettings ReverbSettings;
64 Записывает в ReverbSettings.NormalizationVolume значение Audio::ConvertToLinear(InSettings.NormalizationVolumeDb)
66 Записывает в WetVolume значение Audio::ConvertToLinear(InSettings.WetVolumeDb)
67 Записывает в DryVolume значение Audio::ConvertToLinear(InSettings.DryVolumeDb)
69 Вызывает Reverb->SetSettings(ReverbSettings)
70 Вызывает Reverb->SetBypass(InSettings.bBypass)
```

<a id="sym-755800"></a>

## FSourceEffectConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 73 · function

```
void FSourceEffectConvolutionReverb::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 73–99

```
75 Объявляет — using namespace Audio;
77 Вызывает check(nullptr != InData.InputSourceEffectBufferPtr)
78 Вызывает check(nullptr != OutAudioBufferData)
79 Вызывает check(NumChannels != 0)
81 Объявляет — const int32 NumFrames = InData.NumSamples / NumChannels;
83 Вызывает Reverb->UpdateChannelCount(NumChannels, NumChannels)
85 Вызывает Reverb->ProcessAudio(NumChannels, InData.InputSourceEffectBufferPtr, NumChannels, OutAudioBufferData, NumFrames)
87 Объявляет — TArrayView<float> OutAudioBufferView(OutAudioBufferData, InData.NumSamples);
88 Объявляет — TArrayView<const float> InputSourceEffectBufferView(InData.InputSourceEffectBufferPtr, InData.NumSamples);
91 Если (FMath::IsNearlyEqual(WetVolume, 1.f) == false)
93   Вызывает Audio::ArrayMultiplyByConstantInPlace(OutAudioBufferView, WetVolume)
95 Если (DryVolume > KINDA_SMALL_NUMBER)
97   Вызывает Audio::ArrayMixIn(InputSourceEffectBufferView, OutAudioBufferView, DryVolume)
```

<a id="sym-755801"></a>

## FSourceEffectConvolutionReverb::UpdateConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 101 · function

```
AudioConvReverbIntrinsics::FVersionData FSourceEffectConvolutionReverb::UpdateConvolutionReverb(const USourceEffectConvolutionReverbPreset * InPreset)
```

AST · строки 101–143

```
103 Объявляет — using namespace Audio;
107 Объявляет — FConvolutionReverbInitData InitData = FConvolutionReverbInitData();
109 Если (nullptr != InPreset)
111   Если (InPreset->ImpulseResponse)
113     Объявляет — UAudioImpulseResponse* IR = InPreset->ImpulseResponse;
115     Записывает в InitData.Samples значение IR->ImpulseResponse
116     Записывает в InitData.AlgorithmSettings.NumImpulseResponses значение IR->NumChannels
117     Записывает в InitData.ImpulseSampleRate значение IR->SampleRate
118     Записывает в InitData.bIsImpulseTrueStereo значение IR->bTrueStereo && (IR->NumChannels % 2 == 0)
119     Записывает в InitData.NormalizationVolume значение ConvertToLinear(IR->NormalizationVolumeDb)
122   Выбор ветви — switch (InPreset->BlockSize)
124     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize256
125       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 256
126       Выходит из ближайшего цикла или switch — break;
128     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize512
129       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 512
130       Выходит из ближайшего цикла или switch — break;
132     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize1024
133     Ветка default
134       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 1024
135       Выходит из ближайшего цикла или switch — break;
138   Записывает в InitData.AlgorithmSettings.bEnableHardwareAcceleration значение InPreset->bEnableHardwareAcceleration
141 Вызывает Reverb->SetInitData(InitData)
142 Возвращает Reverb->UpdateVersion()
```

<a id="sym-755802"></a>

## FSourceEffectConvolutionReverb::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 145 · function

```
void FSourceEffectConvolutionReverb::RebuildConvolutionReverb()
```

Передаёт управление Reverb->BuildReverb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Reverb->BuildReverb()
```

<a id="sym-755803"></a>

## USourceEffectConvolutionReverbPreset::USourceEffectConvolutionReverbPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 154 · function

```
USourceEffectConvolutionReverbPreset::USourceEffectConvolutionReverbPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 154–159

```
155 Инициализирует — : Super(ObjectInitializer) , ImpulseResponse(nullptr) , BlockSize(ESubmixEffectConvolutionReverbBlockSize::BlockSize1024) , bEnableHardwareAcceleration(true)
159 Пустое тело функции.
```

<a id="sym-755804"></a>

## USourceEffectConvolutionReverbPreset::CanFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 161 · function

```
bool USourceEffectConvolutionReverbPreset::CanFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–164

```
163 Возвращает false
```

<a id="sym-755805"></a>

## USourceEffectConvolutionReverbPreset::HasAssetActions

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 166 · function

```
bool USourceEffectConvolutionReverbPreset::HasAssetActions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–169

```
168 Возвращает true
```

<a id="sym-755806"></a>

## USourceEffectConvolutionReverbPreset::GetAssetActionName

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 171 · function

```
FText USourceEffectConvolutionReverbPreset::GetAssetActionName() const
```

AST · строки 171–174

```
173 Возвращает FText::FromString(TEXT("SourceEffectConvolutionReverb"))
```

<a id="sym-755807"></a>

## USourceEffectConvolutionReverbPreset::GetSupportedClass

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 176 · function

```
UClass * USourceEffectConvolutionReverbPreset::GetSupportedClass() const
```

Возвращает результат USourceEffectConvolutionReverbPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает USourceEffectConvolutionReverbPreset::StaticClass()
```

<a id="sym-755808"></a>

## USourceEffectConvolutionReverbPreset::CreateNewEffect

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 181 · function

```
FSoundEffectBase * USourceEffectConvolutionReverbPreset::CreateNewEffect() const
```

AST · строки 181–187

```
186 Возвращает new FSourceEffectConvolutionReverb(this)
```

<a id="sym-755809"></a>

## USourceEffectConvolutionReverbPreset::CreateNewPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 189 · function

```
USoundEffectPreset * USourceEffectConvolutionReverbPreset::CreateNewPreset(UObject * InParent,FName Name,EObjectFlags Flags) const
```

AST · строки 189–194

```
191 Объявляет — USoundEffectPreset* NewPreset = NewObject<USourceEffectConvolutionReverbPreset>(InParent, GetSupportedClass(), Name, Flags);
192 Вызывает NewPreset->Init()
193 Возвращает NewPreset
```

<a id="sym-755810"></a>

## USourceEffectConvolutionReverbPreset::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 196 · function

```
void USourceEffectConvolutionReverbPreset::Init()
```

AST · строки 196–200

```
198 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
199 Записывает в SettingsCopy значение Settings
```

<a id="sym-755811"></a>

## USourceEffectConvolutionReverbPreset::UpdateSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 202 · function

```
void USourceEffectConvolutionReverbPreset::UpdateSettings()
```

AST · строки 202–212

```
206 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
207 Записывает в SettingsCopy значение Settings
211 Вызывает Update()
```

<a id="sym-755812"></a>

## USourceEffectConvolutionReverbPreset::GetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 214 · function

```
FSourceEffectConvolutionReverbSettings USourceEffectConvolutionReverbPreset::GetSettings() const
```

AST · строки 214–218

```
216 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
217 Возвращает SettingsCopy
```

<a id="sym-755813"></a>

## USourceEffectConvolutionReverbPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 220 · function

```
void USourceEffectConvolutionReverbPreset::SetSettings(const FSourceEffectConvolutionReverbSettings & InSettings)
```

AST · строки 220–230

```
222 Записывает в Settings значение InSettings
224 Если (nullptr != ImpulseResponse)
226   Вызывает SetImpulseResponseSettings(ImpulseResponse)
229 Вызывает UpdateSettings()
```

<a id="sym-755814"></a>

## USourceEffectConvolutionReverbPreset::SetImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 232 · function

```
void USourceEffectConvolutionReverbPreset::SetImpulseResponse(UAudioImpulseResponse * InImpulseResponse)
```

AST · строки 232–237

```
234 Записывает в ImpulseResponse значение InImpulseResponse
235 Вызывает SetImpulseResponseSettings(InImpulseResponse)
236 Вызывает RebuildConvolutionReverb()
```

<a id="sym-755815"></a>

## USourceEffectConvolutionReverbPreset::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 239 · function

```
void USourceEffectConvolutionReverbPreset::RebuildConvolutionReverb()
```

AST · строки 239–258

```
241 Объявляет — using namespace AudioConvReverbIntrinsics;
242 Операция — using FEffectWeakPtr = TWeakPtr<FSoundEffectBase, ESPMode::ThreadSafe>;
243 Операция — using FEffectSharedPtr = TSharedPtr<FSoundEffectBase, ESPMode::ThreadSafe>;
244 Операция — using FSourceEffectConvSharedPtr = TSharedPtr<FSourceEffectConvolutionReverb, ESPMode::ThreadSafe>;
247 Перебор — for (FEffectWeakPtr& InstanceWeakPtr : Instances)
249   Объявляет — FEffectSharedPtr InstanceSharedPtr = InstanceWeakPtr.Pin();
250   Если (InstanceSharedPtr.IsValid())
252     Объявляет — FSourceEffectConvSharedPtr ConvEffectSharedPtr = StaticCastSharedPtr<FSourceEffectConvolutionReverb>(InstanceSharedPtr);
254     Объявляет — FVersionData VersionData = ConvEffectSharedPtr->UpdateConvolutionReverb(this);
255     Вызывает ConvEffectSharedPtr->RebuildConvolutionReverb()
```

<a id="sym-755816"></a>

## USourceEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 261 · function

```
void USourceEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange()
```

AST · строки 261–274

```
263 Если (nullptr != ImpulseResponse)
265   Если (!DelegateHandles.Contains(ImpulseResponse))
267     Объявляет — FDelegateHandle Handle = ImpulseResponse->OnObjectPropertyChanged.AddUObject(this, &USourceEffectConvolutionReverbPreset::PostEditChangeImpulseProperty);
268     Если (Handle.IsValid())
270       Вызывает DelegateHandles.Add(ImpulseResponse, Handle)
```

<a id="sym-755817"></a>

## USourceEffectConvolutionReverbPreset::PreEditChange

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 276 · function

```
void USourceEffectConvolutionReverbPreset::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 276–306

```
278 Вызывает Super::PreEditChange(PropertyAboutToChange)
280 Если (nullptr == PropertyAboutToChange)
282   Завершает вызов без значения
285 Объявляет — const FName ImpulseResponseFName = GET_MEMBER_NAME_CHECKED(USourceEffectConvolutionReverbPreset, ImpulseResponse);
287 Если (PropertyAboutToChange->GetFName() == ImpulseResponseFName)
289   Если (nullptr == ImpulseResponse)
291     Завершает вызов без значения
294   Если (DelegateHandles.Contains(ImpulseResponse))
296     Объявляет — FDelegateHandle DelegateHandle = DelegateHandles[ImpulseResponse];
298     Если (DelegateHandle.IsValid())
300       Вызывает ImpulseResponse->OnObjectPropertyChanged.Remove(DelegateHandle)
303     Вызывает DelegateHandles.Remove(ImpulseResponse)
```

<a id="sym-755818"></a>

## USourceEffectConvolutionReverbPreset::PostEditChangeProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 310 · function

```
void USourceEffectConvolutionReverbPreset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 310–349

```
312 Объявляет — const FName ImpulseResponseFName = GET_MEMBER_NAME_CHECKED(USourceEffectConvolutionReverbPreset, ImpulseResponse);
316 Объявляет — const TArray<FName> ConvolutionReverbProperties( { ImpulseResponseFName, GET_MEMBER_NAME_CHECKED(USourceEffectConvolutionReverbPreset, bEnableHardwareAcceleration), GET_MEMBER_NAME_CHECKED(USourceEffectConvolutionReverbPreset, BlockSize), } );
324 Если (!HasAnyFlags(RF_ClassDefaultObject))
326   Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
328     Объявляет — const FName& Name = PropertyThatChanged->GetFName();
331     Если (Name == ImpulseResponseFName)
333       Вызывает BindToImpulseResponseObjectChange()
335       Если (nullptr != ImpulseResponse)
337         Вызывает SetImpulseResponseSettings(ImpulseResponse)
341     Если (ConvolutionReverbProperties.Contains(Name))
343       Вызывает RebuildConvolutionReverb()
348 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-755819"></a>

## USourceEffectConvolutionReverbPreset::PostEditChangeImpulseProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 351 · function

```
void USourceEffectConvolutionReverbPreset::PostEditChangeImpulseProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 351–376

```
353 Объявляет — const FName NormalizationVolumeFName = GET_MEMBER_NAME_CHECKED(UAudioImpulseResponse, NormalizationVolumeDb);
354 Объявляет — const FName TrueStereoFName = GET_MEMBER_NAME_CHECKED(UAudioImpulseResponse, bTrueStereo);
356 Если (!HasAnyFlags(RF_ClassDefaultObject))
358   Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
360     Объявляет — const FName& Name = PropertyThatChanged->GetFName();
362     Если (Name == NormalizationVolumeFName)
364       Если (nullptr != ImpulseResponse)
366         Записывает в Settings.NormalizationVolumeDb значение ImpulseResponse->NormalizationVolumeDb
367         Вызывает UpdateSettings()
370     Иначе
370       Если (Name == TrueStereoFName)
372         Вызывает RebuildConvolutionReverb()
```

<a id="sym-755820"></a>

## USourceEffectConvolutionReverbPreset::SetImpulseResponseSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 380 · function

```
void USourceEffectConvolutionReverbPreset::SetImpulseResponseSettings(UAudioImpulseResponse * InImpulseResponse)
```

AST · строки 380–387

```
382 Если (nullptr != InImpulseResponse)
385   Записывает в Settings.NormalizationVolumeDb значение InImpulseResponse->NormalizationVolumeDb
```

<a id="sym-755821"></a>

## USourceEffectConvolutionReverbPreset::PostLoad

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectConvolutionReverb.cpp, строка 389 · function

```
void USourceEffectConvolutionReverbPreset::PostLoad()
```

AST · строки 389–399

```
391 Вызывает Super::PostLoad()
393 Ветка препроцессора — #if WITH_EDITORONLY_DATA
395   Вызывает BindToImpulseResponseObjectChange()
398 Вызывает SetImpulseResponseSettings(ImpulseResponse)
```

<a id="sym-755822"></a>

## FSourceEffectDynamicsProcessor::FSourceEffectDynamicsProcessor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectDynamicsProcessor.cpp, строка 8 · function

```
FSourceEffectDynamicsProcessor::FSourceEffectDynamicsProcessor()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-755823"></a>

## FSourceEffectDynamicsProcessor::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectDynamicsProcessor.cpp, строка 12 · function

```
void FSourceEffectDynamicsProcessor::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 12–16

```
14 Записывает в bIsActive значение true
15 Вызывает DynamicsProcessor.Init(InitData.SampleRate, InitData.NumSourceChannels)
```

<a id="sym-755824"></a>

## FSourceEffectDynamicsProcessor::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectDynamicsProcessor.cpp, строка 18 · function

```
void FSourceEffectDynamicsProcessor::OnPresetChanged()
```

AST · строки 18–73

```
20 Вызывает GET_EFFECT_SETTINGS(SourceEffectDynamicsProcessor)
22 Выбор ветви — switch (Settings.DynamicsProcessorType)
24   Ветка default
25   Ветка ESourceEffectDynamicsProcessorType::Compressor
26     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
27     Выходит из ближайшего цикла или switch — break;
29   Ветка ESourceEffectDynamicsProcessorType::Limiter
30     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Limiter)
31     Выходит из ближайшего цикла или switch — break;
33   Ветка ESourceEffectDynamicsProcessorType::Expander
34     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Expander)
35     Выходит из ближайшего цикла или switch — break;
37   Ветка ESourceEffectDynamicsProcessorType::Gate
38     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Gate)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка ESourceEffectDynamicsProcessorType::UpwardsCompressor
42     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::UpwardsCompressor)
43     Выходит из ближайшего цикла или switch — break;
46 Выбор ветви — switch (Settings.PeakMode)
48   Ветка default
49   Ветка ESourceEffectDynamicsPeakMode::MeanSquared
50     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::MeanSquared)
51     Выходит из ближайшего цикла или switch — break;
53   Ветка ESourceEffectDynamicsPeakMode::RootMeanSquared
54     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::RootMeanSquared)
55     Выходит из ближайшего цикла или switch — break;
57   Ветка ESourceEffectDynamicsPeakMode::Peak
58     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::Peak)
59     Выходит из ближайшего цикла или switch — break;
62 Вызывает DynamicsProcessor.SetLookaheadMsec(Settings.LookAheadMsec)
63 Вызывает DynamicsProcessor.SetAttackTime(Settings.AttackTimeMsec)
64 Вызывает DynamicsProcessor.SetReleaseTime(Settings.ReleaseTimeMsec)
65 Вызывает DynamicsProcessor.SetThreshold(Settings.ThresholdDb)
66 Вызывает DynamicsProcessor.SetRatio(Settings.Ratio)
67 Вызывает DynamicsProcessor.SetKneeBandwidth(Settings.KneeBandwidthDb)
68 Вызывает DynamicsProcessor.SetInputGain(Settings.InputGainDb)
69 Вызывает DynamicsProcessor.SetOutputGain(Settings.OutputGainDb)
70 Вызывает DynamicsProcessor.SetAnalogMode(Settings.bAnalogMode)
72 Вызывает DynamicsProcessor.SetChannelLinkMode(Settings.bStereoLinked ? Audio::EDynamicsProcessorChannelLinkMode::Average : Audio::EDynamicsProcessorChannelLinkMode::Disabled)
```

<a id="sym-755825"></a>

## FSourceEffectDynamicsProcessor::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectDynamicsProcessor.cpp, строка 75 · function

```
void FSourceEffectDynamicsProcessor::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Передаёт управление DynamicsProcessor.ProcessAudio с аргументами InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает DynamicsProcessor.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755826"></a>

## USourceEffectDynamicsProcessorPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectDynamicsProcessor.cpp, строка 80 · function

```
void USourceEffectDynamicsProcessorPreset::SetSettings(const FSourceEffectDynamicsProcessorSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755827"></a>

## FSourceEffectEQ::FSourceEffectEQ

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEQ.cpp, строка 8 · function

```
FSourceEffectEQ::FSourceEffectEQ()
```

AST · строки 8–14

```
9 Инициализирует — : SampleRate(0) , NumChannels(0)
12 Вызывает FMemory::Memzero((void*)InAudioFrame, sizeof(float)*2)
13 Вызывает FMemory::Memzero((void*)OutAudioFrame, sizeof(float)*2)
```

<a id="sym-755828"></a>

## FSourceEffectEQ::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEQ.cpp, строка 16 · function

```
void FSourceEffectEQ::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 16–20

```
18 Записывает в SampleRate значение InitData.SampleRate
19 Записывает в NumChannels значение InitData.NumSourceChannels
```

<a id="sym-755829"></a>

## FSourceEffectEQ::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEQ.cpp, строка 22 · function

```
void FSourceEffectEQ::OnPresetChanged()
```

AST · строки 22–60

```
24 Вызывает GET_EFFECT_SETTINGS(SourceEffectEQ)
27 Объявляет — const int32 NumSettingBands = Settings.EQBands.Num();
28 Если (Filters.Num() < NumSettingBands)
30   Объявляет — const int32 Delta = NumSettingBands - Filters.Num();
33   Объявляет — int32 i = Filters.AddDefaulted(Delta);
36   Цикл — for (; i < Filters.Num(); ++i)
38     Вызывает Filters[i].Init(SampleRate, NumChannels, Audio::EBiquadFilter::ParametricEQ)
41 Иначе
44   Цикл — for (int32 i = NumSettingBands; i < Filters.Num(); ++i)
46     Вызывает Filters[i].SetEnabled(false)
50 Вызывает check(Settings.EQBands.Num() <= Filters.Num())
53 Цикл — for (int32 i = 0; i < NumSettingBands; ++i)
55   Объявляет — const FSourceEffectEQBand& EQBandSetting = Settings.EQBands[i];
57   Вызывает Filters[i].SetEnabled(EQBandSetting.bEnabled)
58   Вызывает Filters[i].SetParams(Audio::EBiquadFilter::ParametricEQ, FMath::Max(20.0f, EQBandSetting.Frequency), EQBandSetting.Bandwidth, EQBandSetting.GainDb)
```

<a id="sym-755830"></a>

## FSourceEffectEQ::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEQ.cpp, строка 62 · function

```
void FSourceEffectEQ::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 62–78

```
64 Объявляет — float* InAudioBufferData = InData.InputSourceEffectBufferPtr;
66 Если (Filters.Num() == 0)
68   Вызывает FMemory::Memcpy(OutAudioBufferData, InAudioBufferData, sizeof(float)*InData.NumSamples)
69   Завершает вызов без значения
72 Цикл — for (int32 FilterIndex = 0; FilterIndex < Filters.Num(); ++FilterIndex)
74   Вызывает Filters[FilterIndex].ProcessAudio(InAudioBufferData, InData.NumSamples, InAudioBufferData)
77 Вызывает FMemory::Memcpy(OutAudioBufferData, InAudioBufferData, sizeof(float)*InData.NumSamples)
```

<a id="sym-755831"></a>

## USourceEffectEQPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEQ.cpp, строка 80 · function

```
void USourceEffectEQPreset::SetSettings(const FSourceEffectEQSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755832"></a>

## FSourceEffectEnvFollowerNotifier::FSourceEffectEnvFollowerNotifier

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 11 · function

```
FSourceEffectEnvFollowerNotifier::FSourceEffectEnvFollowerNotifier()
```

AST · строки 11–14

```
12 Инициализирует — : NumListenersRegistered(0) , NumInstances(0)
14 Пустое тело функции.
```

<a id="sym-755833"></a>

## FSourceEffectEnvFollowerNotifier::GetStatId

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 16 · function

```
TStatId FSourceEffectEnvFollowerNotifier::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSourceEffectEnvFollowerNotifier, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSourceEffectEnvFollowerNotifier, STATGROUP_Tickables)
```

<a id="sym-755834"></a>

## FSourceEffectEnvFollowerNotifier::Tick

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 21 · function

```
void FSourceEffectEnvFollowerNotifier::Tick(float DeltaTime)
```

AST · строки 21–55

```
23 Вызывает PumpCommandQueue()
26 Перебор — for (auto DataEntry : EnvelopeFollowerData)
28   Объявляет — FEnvFollowListenerData& ListenerData = DataEntry.Value;
30   Если (ListenerData.Listeners.Num() > 0)
32     Объявляет — int32 NumListenerDataInstances = ListenerData.InstanceData.Num();
33     Если (NumListenerDataInstances > 0)
36       Объявляет — float AvgEnvValue = 0.0f;
38       Цикл — for (int32 i = 0; i < ListenerData.InstanceData.Num(); ++i)
40         Обновляет AvgEnvValue операцией += с ListenerData.InstanceData[i].EnvelopeValue
42       Обновляет AvgEnvValue операцией /= с (float)NumListenerDataInstances
44       Перебор — for (UEnvelopeFollowerListener* Listener : ListenerData.Listeners)
46         Если (IsValid(Listener) && Listener->OnEnvelopeFollowerUpdate.IsBound())
48           Вызывает Listener->OnEnvelopeFollowerUpdate.Broadcast(AvgEnvValue)
```

<a id="sym-755835"></a>

## FSourceEffectEnvFollowerNotifier::GetTickableTickType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 57 · function

```
ETickableTickType FSourceEffectEnvFollowerNotifier::GetTickableTickType() const
```

AST · строки 57–60

```
59 Возвращает ETickableTickType::Always
```

<a id="sym-755836"></a>

## FSourceEffectEnvFollowerNotifier::IsTickableWhenPaused

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 62 · function

```
bool FSourceEffectEnvFollowerNotifier::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-755837"></a>

## FSourceEffectEnvFollowerNotifier::RegisterEnvelopFollowerListener

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 67 · function

```
void FSourceEffectEnvFollowerNotifier::RegisterEnvelopFollowerListener(uint32 PresetUniqueId,UEnvelopeFollowerListener * EnvFollowerListener)
```

AST · строки 67–84

```
69 Операция — ++NumListenersRegistered
71 Вызывает EnvFollowerListener->Init(this, PresetUniqueId)
73 Объявляет — FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId);
74 Если (Entry)
76   Вызывает Entry->Listeners.Add(EnvFollowerListener)
78 Иначе
80   Объявляет — FEnvFollowListenerData NewEntry;
81   Вызывает NewEntry.Listeners.Add(EnvFollowerListener)
82   Вызывает EnvelopeFollowerData.Add(PresetUniqueId, NewEntry)
```

<a id="sym-755838"></a>

## FSourceEffectEnvFollowerNotifier::UnregisterEnvelopeFollowerListener

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 86 · function

```
void FSourceEffectEnvFollowerNotifier::UnregisterEnvelopeFollowerListener(uint32 PresetUniqueId,UEnvelopeFollowerListener * EnvFollowerListener)
```

AST · строки 86–95

```
88 Объявляет — FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId);
89 Если (Entry)
91   Операция — --NumListenersRegistered
93   Вызывает Entry->Listeners.Remove(EnvFollowerListener)
```

<a id="sym-755839"></a>

## FSourceEffectEnvFollowerNotifier::AddEnvFollowerInstance

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 97 · function

```
void FSourceEffectEnvFollowerNotifier::AddEnvFollowerInstance(uint32 PresetUniqueId,uint32 InstanceId)
```

AST · строки 97–114

```
99 Вызывает PushToCommandQueue([this, PresetUniqueId, InstanceId]() { ++NumInstances; FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId); if (Entry) { Entry->InstanceData.Add(FInstanceData(InstanceId)); } else { FEnvFollowListenerData NewEntry; NewEntry.InstanceData.Add(FInstanceData(InstanceId)); EnvelopeFollowerData.Add(PresetUniqueId, NewEntry); } })
```

<a id="sym-755840"></a>

## FSourceEffectEnvFollowerNotifier::AddEnvFollowerInstance::__anond8e456bc0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 100 · function

```
FSourceEffectEnvFollowerNotifier::AddEnvFollowerInstance::__anond8e456bc0102()
```

Лямбда AST · строки 100–113

```
99 Захват лямбды — [this, PresetUniqueId, InstanceId]
101 Операция — ++NumInstances
102 Объявляет — FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId);
103 Если (Entry)
105   Вызывает Entry->InstanceData.Add(FInstanceData(InstanceId))
107 Иначе
109   Объявляет — FEnvFollowListenerData NewEntry;
110   Вызывает NewEntry.InstanceData.Add(FInstanceData(InstanceId))
111   Вызывает EnvelopeFollowerData.Add(PresetUniqueId, NewEntry)
```

<a id="sym-755841"></a>

## FSourceEffectEnvFollowerNotifier::RemoveEnvFollowerInstance

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 116 · function

```
void FSourceEffectEnvFollowerNotifier::RemoveEnvFollowerInstance(uint32 PresetUniqueId,uint32 InstanceId)
```

AST · строки 116–135

```
118 Вызывает PushToCommandQueue([this, PresetUniqueId, InstanceId]() { ensure(NumInstances > 0); --NumInstances; FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId); if (Entry) { for (int32 i = 0; i < Entry->InstanceData.Num(); ++i) { if (Entry->InstanceData[i].InstanceId == InstanceId) { Entry->InstanceData.RemoveAtSwap(i); break; } } } })
```

<a id="sym-755842"></a>

## FSourceEffectEnvFollowerNotifier::RemoveEnvFollowerInstance::__anond8e456bc0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 119 · function

```
FSourceEffectEnvFollowerNotifier::RemoveEnvFollowerInstance::__anond8e456bc0202()
```

Лямбда AST · строки 119–134

```
118 Захват лямбды — [this, PresetUniqueId, InstanceId]
120 Вызывает ensure(NumInstances > 0)
121 Операция — --NumInstances
122 Объявляет — FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId);
123 Если (Entry)
125   Цикл — for (int32 i = 0; i < Entry->InstanceData.Num(); ++i)
127     Если (Entry->InstanceData[i].InstanceId == InstanceId)
129       Вызывает Entry->InstanceData.RemoveAtSwap(i)
130       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-755843"></a>

## FSourceEffectEnvFollowerNotifier::UpdateEnvFollowerInstance

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 137 · function

```
void FSourceEffectEnvFollowerNotifier::UpdateEnvFollowerInstance(uint32 PresetUniqueId,uint32 InstanceId,float EnvelopeValue)
```

AST · строки 137–158

```
139 Вызывает PushToCommandQueue([this, PresetUniqueId, InstanceId, EnvelopeValue]() { // Don't need to do anything if nobody is listening... if (NumListenersRegistered > 0) { FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId); if (Entry) { for (int32 i = 0; i < Entry->InstanceData.Num(); ++i) { if (Entry->InstanceData[i].InstanceId == InstanceId) { Entry->InstanceData[i].EnvelopeValue = EnvelopeValue; break; } } } } })
```

<a id="sym-755844"></a>

## FSourceEffectEnvFollowerNotifier::UpdateEnvFollowerInstance::__anond8e456bc0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 140 · function

```
FSourceEffectEnvFollowerNotifier::UpdateEnvFollowerInstance::__anond8e456bc0302()
```

Лямбда AST · строки 140–157

```
139 Захват лямбды — [this, PresetUniqueId, InstanceId, EnvelopeValue]
142 Если (NumListenersRegistered > 0)
144   Объявляет — FEnvFollowListenerData* Entry = EnvelopeFollowerData.Find(PresetUniqueId);
145   Если (Entry)
147     Цикл — for (int32 i = 0; i < Entry->InstanceData.Num(); ++i)
149       Если (Entry->InstanceData[i].InstanceId == InstanceId)
151         Записывает в Entry->InstanceData[i].EnvelopeValue значение EnvelopeValue
152         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-755845"></a>

## FSourceEffectEnvFollowerNotifier::PushToCommandQueue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 162 · function

```
void FSourceEffectEnvFollowerNotifier::PushToCommandQueue(TFunction<void ()> Command)
```

AST · строки 162–165

```
164 Вызывает CommandQueue.Enqueue(MoveTemp(Command))
```

<a id="sym-755846"></a>

## FSourceEffectEnvFollowerNotifier::PumpCommandQueue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 167 · function

```
void FSourceEffectEnvFollowerNotifier::PumpCommandQueue()
```

AST · строки 167–174

```
169 Объявляет — TFunction<void()> Func;
170 Цикл с условием — while (CommandQueue.Dequeue(Func))
172   Вызывает Func()
```

<a id="sym-755847"></a>

## FSourceEffectEnvFollowerNotifier::FInstanceData::FInstanceData

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 184 · function

```
FSourceEffectEnvFollowerNotifier::FInstanceData::FInstanceData(int32 Id)
```

AST · строки 184–186

```
185 Инициализирует — : InstanceId(Id)
186 Пустое тело функции.
```

<a id="sym-755848"></a>

## InitEnvelopeFollowerNotifier

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 202 · function

```
void InitEnvelopeFollowerNotifier()
```

AST · строки 202–208

```
204 Если (!SourceEffectEnvFollowerNotifier.IsValid())
206   Записывает в SourceEffectEnvFollowerNotifier значение TSharedPtr<FSourceEffectEnvFollowerNotifier>(new FSourceEffectEnvFollowerNotifier())
```

<a id="sym-755849"></a>

## FSourceEffectEnvelopeFollower::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 211 · function

```
void FSourceEffectEnvelopeFollower::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 211–232

```
213 Объявляет — static uint32 GInstanceId = 0;
215 Записывает в InstanceId значение GInstanceId++
217 Вызывает InitEnvelopeFollowerNotifier()
219 Записывает в OwningPresetUniqueId значение InitData.ParentPresetUniqueId
221 Вызывает SourceEffectEnvFollowerNotifier->AddEnvFollowerInstance(OwningPresetUniqueId, InstanceId)
223 Записывает в FramesToNotify значение 1024
224 Записывает в FrameCount значение 0
225 Записывает в bIsActive значение true
226 Записывает в CurrentEnvelopeValue значение 0.0f
227 Записывает в NumChannels значение InitData.NumSourceChannels
229 Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
230 Записывает в EnvelopeFollowerInitParams.SampleRate значение InitData.SampleRate
231 Вызывает EnvelopeFollower.Init(EnvelopeFollowerInitParams)
```

<a id="sym-755850"></a>

## FSourceEffectEnvelopeFollower::~FSourceEffectEnvelopeFollower

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 234 · function

```
FSourceEffectEnvelopeFollower::~FSourceEffectEnvelopeFollower()
```

Передаёт управление SourceEffectEnvFollowerNotifier->RemoveEnvFollowerInstance с аргументами OwningPresetUniqueId, InstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает SourceEffectEnvFollowerNotifier->RemoveEnvFollowerInstance(OwningPresetUniqueId, InstanceId)
```

<a id="sym-755851"></a>

## FSourceEffectEnvelopeFollower::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 239 · function

```
void FSourceEffectEnvelopeFollower::OnPresetChanged()
```

AST · строки 239–247

```
241 Вызывает GET_EFFECT_SETTINGS(SourceEffectEnvelopeFollower)
243 Вызывает EnvelopeFollower.SetAnalog(Settings.bIsAnalogMode)
244 Вызывает EnvelopeFollower.SetAttackTime(Settings.AttackTime)
245 Вызывает EnvelopeFollower.SetReleaseTime(Settings.ReleaseTime)
246 Вызывает EnvelopeFollower.SetMode((Audio::EPeakMode::Type)Settings.PeakMode)
```

<a id="sym-755852"></a>

## FSourceEffectEnvelopeFollower::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 249 · function

```
void FSourceEffectEnvelopeFollower::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 249–274

```
252 Вызывает FMemory::Memcpy(OutAudioBufferData, InData.InputSourceEffectBufferPtr, sizeof(float)*InData.NumSamples)
254 Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
256   Объявляет — float SampleValue = 0.0f;
257   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
259     Обновляет SampleValue операцией += с InData.InputSourceEffectBufferPtr[SampleIndex + ChannelIndex]
262   Если (NumChannels == 2)
264     Обновляет SampleValue операцией *= с 0.5f
267   Записывает в CurrentEnvelopeValue значение EnvelopeFollower.ProcessSample(SampleValue)
269   Если ((FrameCount++ & (FramesToNotify - 1)) == 0)
271     Вызывает SourceEffectEnvFollowerNotifier->UpdateEnvFollowerInstance(OwningPresetUniqueId, InstanceId, FMath::Clamp(CurrentEnvelopeValue, 0.f, 1.f))
```

<a id="sym-755853"></a>

## USourceEffectEnvelopeFollowerPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 276 · function

```
void USourceEffectEnvelopeFollowerPreset::SetSettings(const FSourceEffectEnvelopeFollowerSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755854"></a>

## USourceEffectEnvelopeFollowerPreset::RegisterEnvelopeFollowerListener

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 281 · function

```
void USourceEffectEnvelopeFollowerPreset::RegisterEnvelopeFollowerListener(UEnvelopeFollowerListener * EnvelopeFollowerListener)
```

AST · строки 281–286

```
283 Вызывает InitEnvelopeFollowerNotifier()
285 Вызывает SourceEffectEnvFollowerNotifier->RegisterEnvelopFollowerListener(this->GetUniqueID(), EnvelopeFollowerListener)
```

<a id="sym-755855"></a>

## USourceEffectEnvelopeFollowerPreset::UnregisterEnvelopeFollowerListener

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectEnvelopeFollower.cpp, строка 288 · function

```
void USourceEffectEnvelopeFollowerPreset::UnregisterEnvelopeFollowerListener(UEnvelopeFollowerListener * EnvelopeFollowerListener)
```

AST · строки 288–293

```
290 Вызывает InitEnvelopeFollowerNotifier()
292 Вызывает SourceEffectEnvFollowerNotifier->UnregisterEnvelopeFollowerListener(this->GetUniqueID(), EnvelopeFollowerListener)
```

<a id="sym-755856"></a>

## FSourceEffectFilter::FSourceEffectFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 13 · function

```
FSourceEffectFilter::FSourceEffectFilter()
```

AST · строки 13–25

```
14 Инициализирует — : CurrentFilter(nullptr) , SampleRate(0.0f) , CutoffFrequency(8000.0f) , BaseCutoffFrequency(8000.0f) , FilterQ(2.0f) , BaseFilterQ(2.0f) , CircuitType(ESourceEffectFilterCircuit::StateVariable) , FilterType(ESourceEffectFilterType::LowPass)
23 Вызывает FMemory::Memzero(AudioInput, 2 * sizeof(float))
24 Вызывает FMemory::Memzero(AudioOutput, 2 * sizeof(float))
```

<a id="sym-755857"></a>

## FSourceEffectFilter::~FSourceEffectFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 27 · function

```
FSourceEffectFilter::~FSourceEffectFilter()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-755858"></a>

## FSourceEffectFilter::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 32 · function

```
void FSourceEffectFilter::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 32–44

```
34 Записывает в bIsActive значение true
35 Записывает в NumChannels значение InitData.NumSourceChannels
36 Вызывает StateVariableFilter.Init(InitData.SampleRate, NumChannels)
37 Вызывает LadderFilter.Init(InitData.SampleRate, NumChannels)
38 Вызывает OnePoleFilter.Init(InitData.SampleRate, NumChannels)
40 Записывает в SampleRate значение InitData.SampleRate
41 Записывает в AudioDeviceId значение InitData.AudioDeviceId
43 Вызывает UpdateFilter()
```

<a id="sym-755859"></a>

## FSourceEffectFilter::UpdateFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 46 · function

```
void FSourceEffectFilter::UpdateFilter()
```

AST · строки 46–93

```
48 Выбор ветви — switch (CircuitType)
50   Ветка default
51   Ветка ESourceEffectFilterCircuit::OnePole
53     Записывает в CurrentFilter значение &OnePoleFilter
55     Выходит из ближайшего цикла или switch — break;
57   Ветка ESourceEffectFilterCircuit::StateVariable
59     Записывает в CurrentFilter значение &StateVariableFilter
61     Выходит из ближайшего цикла или switch — break;
63   Ветка ESourceEffectFilterCircuit::Ladder
65     Записывает в CurrentFilter значение &LadderFilter
67     Выходит из ближайшего цикла или switch — break;
70 Выбор ветви — switch (FilterType)
72   Ветка default
73   Ветка ESourceEffectFilterType::LowPass
74     Вызывает CurrentFilter->SetFilterType(Audio::EFilter::LowPass)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка ESourceEffectFilterType::HighPass
78     Вызывает CurrentFilter->SetFilterType(Audio::EFilter::HighPass)
79     Выходит из ближайшего цикла или switch — break;
81   Ветка ESourceEffectFilterType::BandPass
82     Вызывает CurrentFilter->SetFilterType(Audio::EFilter::BandPass)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка ESourceEffectFilterType::BandStop
86     Вызывает CurrentFilter->SetFilterType(Audio::EFilter::BandStop)
87     Выходит из ближайшего цикла или switch — break;
90 Вызывает CurrentFilter->SetFrequency(CutoffFrequency)
91 Вызывает CurrentFilter->SetQ(FilterQ)
92 Вызывает CurrentFilter->Update()
```

<a id="sym-755860"></a>

## FSourceEffectFilter::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 95 · function

```
void FSourceEffectFilter::OnPresetChanged()
```

AST · строки 95–143

```
97 Вызывает GET_EFFECT_SETTINGS(SourceEffectFilter)
99 Записывает в CircuitType значение Settings.FilterCircuit
100 Записывает в FilterType значение Settings.FilterType
101 Записывает в CutoffFrequency значение Settings.CutoffFrequency
102 Записывает в BaseCutoffFrequency значение CutoffFrequency
103 Записывает в FilterQ значение Settings.FilterQ
105 Вызывает ModData.Reset()
107 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
108 Если (AudioDeviceManager && Settings.AudioBusModulation.Num() > 0)
110   Объявляет — Audio::FMixerDevice* MixerDevice = (Audio::FMixerDevice*)AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId);
111   Если (MixerDevice)
113     Перебор — for (FSourceEffectFilterAudioBusModulationSettings& BusModulationSettings : Settings.AudioBusModulation)
115       Если (BusModulationSettings.AudioBus)
117         Объявляет — FAudioBusModulationData& NewModData = ModData.AddDefaulted_GetRef();
119         Объявляет — uint32 AudioBusId = BusModulationSettings.AudioBus->GetUniqueID();
120         Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
121         Вызывает check(AudioBusSubsystem)
122         Записывает в NewModData.AudioBusPatch значение AudioBusSubsystem->AddPatchOutputForAudioBus(Audio::FAudioBusKey(AudioBusId), MixerDevice->GetNumOutputFrames(), BusModulationSettings.AudioBus->GetNumChannels())
124         Записывает в NewModData.MinFreqModValue значение BusModulationSettings.MinFrequencyModulation
125         Записывает в NewModData.MaxFreqModValue значение BusModulationSettings.MaxFrequencyModulation
126         Записывает в NewModData.MinResModValue значение BusModulationSettings.MinResonanceModulation
127         Записывает в NewModData.MaxResModValue значение BusModulationSettings.MaxResonanceModulation
128         Записывает в NewModData.EnvelopeGain значение BusModulationSettings.EnvelopeGainMultiplier
130         Объявляет — Audio::FEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
131         Записывает в EnvelopeFollowerInitParams.SampleRate значение SampleRate
132         Записывает в EnvelopeFollowerInitParams.NumChannels значение 1
133         Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение BusModulationSettings.EnvelopeFollowerAttackTimeMsec
134         Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение BusModulationSettings.EnvelopeFollowerReleaseTimeMsec
136         Вызывает NewModData.AudioBusEnvelopeFollower.Init(EnvelopeFollowerInitParams)
142 Вызывает UpdateFilter()
```

<a id="sym-755861"></a>

## FSourceEffectFilter::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 145 · function

```
void FSourceEffectFilter::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 145–213

```
147 Объявляет — float ModFrequency = 0.0f;
148 Объявляет — float ModQ = 0.0f;
150 Перебор — for (FAudioBusModulationData& Mod : ModData)
152   Если (!Mod.AudioBusPatch)
154     Переходит к следующей итерации — continue;
157   Вызывает ScratchModBuffer.Reset()
158   Вызывает ScratchModBuffer.AddZeroed(InData.NumSamples * NumChannels)
160   Вызывает Mod.AudioBusPatch->PopAudio(ScratchModBuffer.GetData(), ScratchModBuffer.Num(), true)
162   Объявляет — float EnvelopeValue = 0.0f;
165   Если (NumChannels == 2)
167     Вызывает ScratchEnvFollowerBuffer.Reset()
168     Вызывает ScratchEnvFollowerBuffer.AddUninitialized(InData.NumSamples)
170     Вызывает Audio::BufferSum2ChannelToMonoFast(ScratchModBuffer, ScratchEnvFollowerBuffer)
171     Вызывает Audio::ArrayMultiplyByConstantInPlace(ScratchEnvFollowerBuffer, 0.5f)
173     Вызывает Mod.AudioBusEnvelopeFollower.ProcessAudio(ScratchEnvFollowerBuffer.GetData(), InData.NumSamples)
175   Иначе
175     Если (NumChannels == 1)
177       Вызывает Mod.AudioBusEnvelopeFollower.ProcessAudio(ScratchModBuffer.GetData(), InData.NumSamples)
179     Иначе
181       Вызывает checkNoEntry()
184   Объявляет — const TArray<float>& CurrentEnvelopeValues = Mod.AudioBusEnvelopeFollower.GetEnvelopeValues();
185   Если (ensure(CurrentEnvelopeValues.Num() == 1))
187     Записывает в EnvelopeValue значение FMath::Clamp(CurrentEnvelopeValues[0], 0.f, 1.f)
189   Иначе
191     Записывает в EnvelopeValue значение 0.f
195   Если (Mod.FilterParam == ESourceEffectFilterParam::FilterFrequency)
197     Обновляет ModFrequency операцией += с FMath::Lerp(Mod.MinFreqModValue, Mod.MaxFreqModValue, FMath::Clamp(EnvelopeValue * Mod.EnvelopeGain, 0.0f, 1.0f))
197     Операция — ;
199   Иначе
201     Обновляет ModQ операцией += с FMath::Lerp(Mod.MinResModValue, Mod.MaxResModValue, FMath::Clamp(EnvelopeValue * Mod.EnvelopeGain, 0.0f, 1.0f))
201     Операция — ;
204   Записывает в CutoffFrequency значение BaseCutoffFrequency * Audio::GetFrequencyMultiplier(ModFrequency)
205   Записывает в FilterQ значение FMath::Clamp(BaseFilterQ + ModQ, 0.1f, 10.0f)
209   Вызывает UpdateFilter()
212 Вызывает CurrentFilter->ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755862"></a>

## USourceEffectFilterPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFilter.cpp, строка 215 · function

```
void USourceEffectFilterPreset::SetSettings(const FSourceEffectFilterSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755863"></a>

## FSourceEffectFoldbackDistortion::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFoldbackDistortion.cpp, строка 7 · function

```
void FSourceEffectFoldbackDistortion::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–11

```
9 Записывает в bIsActive значение true
10 Вызывает FoldbackDistortion.Init(InitData.SampleRate, InitData.NumSourceChannels)
```

<a id="sym-755864"></a>

## FSourceEffectFoldbackDistortion::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFoldbackDistortion.cpp, строка 13 · function

```
void FSourceEffectFoldbackDistortion::OnPresetChanged()
```

AST · строки 13–20

```
15 Вызывает GET_EFFECT_SETTINGS(SourceEffectFoldbackDistortion)
17 Вызывает FoldbackDistortion.SetInputGainDb(Settings.InputGainDb)
18 Вызывает FoldbackDistortion.SetThresholdDb(Settings.ThresholdDb)
19 Вызывает FoldbackDistortion.SetOutputGainDb(Settings.OutputGainDb)
```

<a id="sym-755865"></a>

## FSourceEffectFoldbackDistortion::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFoldbackDistortion.cpp, строка 22 · function

```
void FSourceEffectFoldbackDistortion::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Передаёт управление FoldbackDistortion.ProcessAudio с аргументами InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FoldbackDistortion.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755866"></a>

## USourceEffectFoldbackDistortionPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectFoldbackDistortion.cpp, строка 27 · function

```
void USourceEffectFoldbackDistortionPreset::SetSettings(const FSourceEffectFoldbackDistortionSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755867"></a>

## FSourceEffectMidSideSpreader::FSourceEffectMidSideSpreader

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMidSideSpreader.cpp, строка 8 · function

```
FSourceEffectMidSideSpreader::FSourceEffectMidSideSpreader()
```

AST · строки 8–12

```
9 Инициализирует — : MidScale(1.0f) , SideScale(1.0f) , NumChannels(0)
12 Пустое тело функции.
```

<a id="sym-755868"></a>

## FSourceEffectMidSideSpreader::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMidSideSpreader.cpp, строка 14 · function

```
void FSourceEffectMidSideSpreader::Init(const FSoundEffectSourceInitData & InInitData)
```

AST · строки 14–19

```
17 Записывает в bIsActive значение true
18 Записывает в NumChannels значение InInitData.NumSourceChannels
```

<a id="sym-755869"></a>

## FSourceEffectMidSideSpreader::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMidSideSpreader.cpp, строка 21 · function

```
void FSourceEffectMidSideSpreader::OnPresetChanged()
```

AST · строки 21–46

```
24 Вызывает GET_EFFECT_SETTINGS(SourceEffectMidSideSpreader)
28 Записывает в SpreaderSettings значение Settings
31 Объявляет — float SpreadScale = Settings.SpreadAmount * 0.5f * PI;
34 Вызывает FMath::SinCos(&SideScale, &MidScale, SpreadScale)
37 Обновляет MidScale операцией *= с 1.414f
38 Обновляет SideScale операцией *= с 1.414f
41 Если (!SpreaderSettings.bEqualPower)
43   Записывает в MidScale значение FMath::Clamp(MidScale, 0.0f, 1.0f)
44   Записывает в SideScale значение FMath::Clamp(SideScale, 0.0f, 1.0f)
```

<a id="sym-755870"></a>

## FSourceEffectMidSideSpreader::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMidSideSpreader.cpp, строка 48 · function

```
void FSourceEffectMidSideSpreader::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 48–86

```
51 Вызывает FMemory::Memcpy(OutAudioBufferData, InData.InputSourceEffectBufferPtr, sizeof(float)*InData.NumSamples)
54 Если (NumChannels == 2)
57   Если (SpreaderSettings.InputMode == EStereoChannelMode::LeftRight)
59     Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
61       Вызывает Audio::EncodeMidSide(OutAudioBufferData[SampleIndex], OutAudioBufferData[SampleIndex + 1])
63       Обновляет OutAudioBufferData[SampleIndex] операцией *= с MidScale
64       Обновляет OutAudioBufferData[SampleIndex + 1] операцией *= с SideScale
67   Иначе
70     Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
72       Обновляет OutAudioBufferData[SampleIndex] операцией *= с MidScale
73       Обновляет OutAudioBufferData[SampleIndex + 1] операцией *= с SideScale
78   Если (SpreaderSettings.OutputMode == EStereoChannelMode::LeftRight)
80     Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
82       Вызывает Audio::DecodeMidSide(OutAudioBufferData[SampleIndex], OutAudioBufferData[SampleIndex + 1])
```

<a id="sym-755871"></a>

## USourceEffectMidSideSpreaderPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMidSideSpreader.cpp, строка 88 · function

```
void USourceEffectMidSideSpreaderPreset::SetSettings(const FSourceEffectMidSideSpreaderSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 88–92

```
91 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755872"></a>

## FSourceEffectMotionFilter::FSourceEffectMotionFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 9 · function

```
FSourceEffectMotionFilter::FSourceEffectMotionFilter()
```

AST · строки 9–26

```
10 Инициализирует — : Topology(ESourceEffectMotionFilterTopology::ParallelMode) , FilterMixAmount(0.0f) , DryVolumeScalar(1.0f) , ModSourceTimeStamp(0.0) , LastDistance(0.0f) , LastEmitterWorldPosition(0.0f, 0.0f, 0.0f) , LastListenerWorldPosition(0.0f, 0.0f, 0.0f) , LastEmitterNormalizedPosition(0.0f, 0.0f, 0.0f) , FilterAMixScale(0.0f) , FilterBMixScale(0.0f) , FilterAOutputScale(1.0f) , FilterBOutputScale(1.0f) , SampleRate(48000.0f) , NumChannels(2) , ChannelRate(96000.0f)
25 Пустое тело функции.
```

<a id="sym-755873"></a>

## FSourceEffectMotionFilter::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 28 · function

```
void FSourceEffectMotionFilter::Init(const FSoundEffectSourceInitData & InInitData)
```

AST · строки 28–117

```
31 Записывает в bIsActive значение true
32 Записывает в Topology значение ESourceEffectMotionFilterTopology::ParallelMode
35 Записывает в FilterMixAmount значение 0.0f
38 Вызывает ModMap.Empty((uint8)ESourceEffectMotionFilterModDestination::Count)
39 Вызывает ModMapOutputRange.Empty((uint8)ESourceEffectMotionFilterModDestination::Count)
42 Вызывает ModMatrix.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
43 Цикл — for (int32 i = 0; i < ModMatrix.Num(); i++)
45   Вызывает ModMatrix[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
49 Вызывает TargetMatrix.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
50 Цикл — for (int32 i = 0; i < TargetMatrix.Num(); i++)
52   Вызывает TargetMatrix[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
56 Вызывает LastTargetMatrix.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
57 Цикл — for (int32 i = 0; i < LastTargetMatrix.Num(); i++)
59   Вызывает LastTargetMatrix[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
63 Вызывает LinearEaseMatrix.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
64 Цикл — for (int32 i = 0; i < LinearEaseMatrix.Num(); i++)
66   Вызывает LinearEaseMatrix[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
70 Вызывает LinearEaseMatrixInit.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
71 Цикл — for (int32 i = 0; i < LinearEaseMatrixInit.Num(); i++)
73   Вызывает LinearEaseMatrixInit[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
76 Записывает в DryVolumeScalar значение 1.0f
79 Вызывает ModSources.SetNumZeroed((uint8)ESourceEffectMotionFilterModSource::Count)
82 Записывает в ModSourceTimeStamp значение InInitData.AudioClock
85 Записывает в LastDistance значение 0.0f
86 Вызывает LastEmitterWorldPosition.Set(0.0f, 0.0f, 0.0f)
87 Вызывает LastListenerWorldPosition.Set(0.0f, 0.0f, 0.0f)
90 Вызывает BaseDestinationValues.SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
91 Вызывает ModDestinationValues.SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
92 Вызывает ModDestinationUpdateTimeMS.SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count)
95 Записывает в FilterAMixScale значение 0.0f
96 Записывает в FilterBMixScale значение 0.0f
97 Записывает в FilterAOutputScale значение 1.0f
98 Записывает в FilterBOutputScale значение 1.0f
101 Записывает в SampleRate значение InInitData.SampleRate
102 Записывает в NumChannels значение InInitData.NumSourceChannels
105 Вызывает check(SampleRate > 0)
106 Вызывает check(NumChannels > 0)
108 Записывает в ChannelRate значение SampleRate * NumChannels
111 Вызывает MotionFilterA.StateVarFilter.Init(SampleRate, NumChannels)
112 Вызывает MotionFilterA.LadderFilter.Init(SampleRate, NumChannels)
113 Вызывает MotionFilterA.OnePoleFilter.Init(SampleRate, NumChannels)
114 Вызывает MotionFilterB.StateVarFilter.Init(SampleRate, NumChannels)
115 Вызывает MotionFilterB.LadderFilter.Init(SampleRate, NumChannels)
116 Вызывает MotionFilterB.OnePoleFilter.Init(SampleRate, NumChannels)
```

<a id="sym-755874"></a>

## FSourceEffectMotionFilter::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 119 · function

```
void FSourceEffectMotionFilter::OnPresetChanged()
```

AST · строки 119–191

```
122 Вызывает GET_EFFECT_SETTINGS(SourceEffectMotionFilter)
127 Записывает в Topology значение Settings.MotionFilterTopology
130 Вызывает UpdateFilter(&MotionFilterA, Settings.FilterASettings.FilterCircuit, Settings.FilterASettings.FilterType, Settings.FilterASettings.CutoffFrequency, Settings.FilterASettings.FilterQ)
137 Вызывает UpdateFilter(&MotionFilterB, Settings.FilterBSettings.FilterCircuit, Settings.FilterBSettings.FilterType, Settings.FilterBSettings.CutoffFrequency, Settings.FilterBSettings.FilterQ)
143 Записывает в FilterMixAmount значение Settings.MotionFilterMix
144 Записывает в FilterAOutputScale значение 1.0f
145 Записывает в FilterBOutputScale значение 1.0f
148 Объявляет — TArray<ESourceEffectMotionFilterModDestination> ModKeys;
149 Вызывает ModMap.Empty((uint8)ESourceEffectMotionFilterModDestination::Count)
150 Вызывает ModMapOutputRange.Empty((uint8)ESourceEffectMotionFilterModDestination::Count)
151 Вызывает Settings.ModulationMappings.GenerateKeyArray(ModKeys)
153 Перебор — for (const ESourceEffectMotionFilterModDestination& Key : ModKeys)
155   Если (Settings.ModulationMappings.Find(Key))
157     Объявляет — FSourceEffectMotionFilterModulationSettings Value = *Settings.ModulationMappings.Find(Key);
158     Вызывает ModMap.Add(Key, Value)
161     Объявляет — FVector2D ActualValueRange;
162     Записывает в ActualValueRange.X значение FMath::FRandRange(Value.ModulationOutputMinimumRange.X, Value.ModulationOutputMinimumRange.Y)
163     Записывает в ActualValueRange.Y значение FMath::FRandRange(Value.ModulationOutputMaximumRange.X, Value.ModulationOutputMaximumRange.Y)
165     Вызывает ModMapOutputRange.Add(Key, ActualValueRange)
170 Цикл — for (int32 i = 0; i < ModMatrix.Num(); i++)
172   Вызывает ModMatrix[i].SetNumZeroed((uint8)ESourceEffectMotionFilterModDestination::Count, EAllowShrinking::Yes)
175 Цикл — for (int32 i = 0; i < LinearEaseMatrixInit.Num(); i++)
177   Цикл — for (int32 j = 0; j < LinearEaseMatrixInit[i].Num(); j++)
179     Записывает в LinearEaseMatrixInit[i][j] значение false
183 Записывает в DryVolumeScalar значение FMath::Clamp(Audio::ConvertToLinear(Settings.DryVolumeDb), 0.0f, 3.0f)
186 Записывает в BaseDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterACutoffFrequency] значение FMath::Clamp(Settings.FilterASettings.CutoffFrequency, 20.0f, 15000.0f)
187 Записывает в BaseDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterAResonance] значение FMath::Clamp(Settings.FilterASettings.FilterQ, 0.5f, 10.0f)
188 Записывает в BaseDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterBCutoffFrequency] значение FMath::Clamp(Settings.FilterBSettings.CutoffFrequency, 20.0f, 15000.0f)
189 Записывает в BaseDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterBResonance] значение FMath::Clamp(Settings.FilterBSettings.FilterQ, 0.5f, 10.0f)
190 Записывает в BaseDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterMix] значение FMath::Clamp(Settings.MotionFilterMix, -1.0f, 1.0f)
```

<a id="sym-755875"></a>

## FSourceEffectMotionFilter::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 193 · function

```
void FSourceEffectMotionFilter::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 193–275

```
196 Вызывает UpdateModulationSources(InData)
199 Вызывает check(ChannelRate > 0)
202 Если (UpdateModulationMatrix(InData.NumSamples / ChannelRate))
205   Вызывает UpdateModulationDestinations()
208   Вызывает ApplyFilterModulation(ModDestinationValues)
210 Иначе
213   Вызывает ApplyFilterModulation(BaseDestinationValues)
217 Если (InData.NumSamples != ScratchBufferA.Num())
219   Вызывает ScratchBufferA.Reset()
220   Вызывает ScratchBufferA.AddUninitialized(InData.NumSamples)
221   Вызывает ScratchBufferB.Reset()
222   Вызывает ScratchBufferB.AddUninitialized(InData.NumSamples)
226 Объявляет — float MixScale = (FilterMixAmount + 1.0f) * 0.25f * PI;
227 Вызывает FMath::SinCos(&FilterBMixScale, &FilterAMixScale, MixScale)
229 Обновляет FilterAMixScale операцией *= с FilterAOutputScale
230 Обновляет FilterBMixScale операцией *= с FilterBOutputScale
232 Записывает в FilterAMixScale значение FMath::Clamp(FilterAMixScale, 0.0f, 2.0f)
233 Записывает в FilterBMixScale значение FMath::Clamp(FilterBMixScale, 0.0f, 2.0f)
235 Объявляет — TArrayView<float> ScratchBufferAView(ScratchBufferA.GetData(), InData.NumSamples);
236 Объявляет — TArrayView<float> ScratchBufferBView(ScratchBufferB.GetData(), InData.NumSamples);
237 Объявляет — TArrayView<float> OutAudioBufferDataView(OutAudioBufferData, InData.NumSamples);
238 Объявляет — TArrayView<float> InputSourceEffectBufferView(InData.InputSourceEffectBufferPtr, InData.NumSamples);
241 Если (Topology == ESourceEffectMotionFilterTopology::ParallelMode)
244   Вызывает MotionFilterA.CurrentFilter->ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, ScratchBufferA.GetData())
245   Вызывает MotionFilterB.CurrentFilter->ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, ScratchBufferB.GetData())
248   Вызывает Audio::ArrayMixIn(InputSourceEffectBufferView, OutAudioBufferDataView, DryVolumeScalar)
249   Вызывает Audio::ArrayMixIn(ScratchBufferAView, OutAudioBufferDataView, FilterAMixScale)
250   Вызывает Audio::ArrayMixIn(ScratchBufferBView, OutAudioBufferDataView, FilterBMixScale)
253 Иначе
253   Если (Topology == ESourceEffectMotionFilterTopology::SerialMode)
256     Вызывает MotionFilterA.CurrentFilter->ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, ScratchBufferA.GetData())
259     Вызывает Audio::ArrayMultiplyByConstantInPlace(ScratchBufferAView, FilterAMixScale)
260     Вызывает Audio::ArrayMixIn(InputSourceEffectBufferView, ScratchBufferAView, DryVolumeScalar)
263     Вызывает MotionFilterB.CurrentFilter->ProcessAudio(ScratchBufferA.GetData(), InData.NumSamples, ScratchBufferB.GetData())
266     Вызывает Audio::ArrayMixIn(InputSourceEffectBufferView, OutAudioBufferDataView, DryVolumeScalar)
267     Вызывает Audio::ArrayMixIn(ScratchBufferBView, OutAudioBufferDataView, FilterBMixScale)
269   Иначе
273     Вызывает FMemory::Memcpy(OutAudioBufferData, InData.InputSourceEffectBufferPtr, sizeof(float)*InData.NumSamples)
```

<a id="sym-755876"></a>

## FSourceEffectMotionFilter::UpdateFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 277 · function

```
void FSourceEffectMotionFilter::UpdateFilter(FMotionFilter * MotionFilter,ESourceEffectMotionFilterCircuit FilterCircuitType,ESourceEffectMotionFilterType MotionFilterType,float FilterFrequency,float FilterQ)
```

AST · строки 277–313

```
279 Объявляет — Audio::IFilter* CurrentFilter = nullptr;
281 Вызывает check(MotionFilter != nullptr)
283 Выбор ветви — switch (FilterCircuitType)
285   Ветка ESourceEffectMotionFilterCircuit::OnePole
287     Записывает в CurrentFilter значение &MotionFilter->OnePoleFilter
289     Выходит из ближайшего цикла или switch — break;
291   Ветка ESourceEffectMotionFilterCircuit::StateVariable
293     Записывает в CurrentFilter значение &MotionFilter->StateVarFilter
295     Выходит из ближайшего цикла или switch — break;
297   Ветка ESourceEffectMotionFilterCircuit::Ladder
299     Записывает в CurrentFilter значение &MotionFilter->LadderFilter
301     Выходит из ближайшего цикла или switch — break;
304 Вызывает CurrentFilter->SetFilterType((Audio::EFilter::Type)(uint8)MotionFilterType)
305 Вызывает CurrentFilter->SetFrequency(FilterFrequency)
306 Вызывает CurrentFilter->SetQ(FilterQ)
307 Вызывает CurrentFilter->Update()
308 Записывает в MotionFilter->CurrentFilter значение CurrentFilter
309 Записывает в MotionFilter->CurrentFilterCircuit значение FilterCircuitType
310 Записывает в MotionFilter->FilterType значение (Audio::EFilter::Type)(uint8)MotionFilterType
311 Записывает в MotionFilter->FilterFrequency значение FMath::Clamp(FilterFrequency, 20.0f, 15000.0f)
312 Записывает в MotionFilter->FilterQ значение FMath::Clamp(FilterQ, 0.5f, 10.0f)
```

<a id="sym-755877"></a>

## FSourceEffectMotionFilter::ApplyFilterModulation

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 315 · function

```
void FSourceEffectMotionFilter::ApplyFilterModulation(const TArray<float> & DestinationSettings)
```

AST · строки 315–335

```
318 Вызывает UpdateFilter(&MotionFilterA, MotionFilterA.CurrentFilterCircuit, (ESourceEffectMotionFilterType)(uint8)MotionFilterA.FilterType, DestinationSettings[(uint8)ESourceEffectMotionFilterModDestination::FilterACutoffFrequency], DestinationSettings[(uint8)ESourceEffectMotionFilterModDestination::FilterAResonance])
325 Вызывает UpdateFilter(&MotionFilterB, MotionFilterB.CurrentFilterCircuit, (ESourceEffectMotionFilterType)(uint8)MotionFilterB.FilterType, DestinationSettings[(uint8)ESourceEffectMotionFilterModDestination::FilterBCutoffFrequency], DestinationSettings[(uint8)ESourceEffectMotionFilterModDestination::FilterBResonance])
331 Записывает в FilterMixAmount значение DestinationSettings[(uint8)ESourceEffectMotionFilterModDestination::FilterMix]
332 Записывает в FilterAOutputScale значение Audio::ConvertToLinear(ModDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterAOutputVolumeDB])
333 Записывает в FilterBOutputScale значение Audio::ConvertToLinear(ModDestinationValues[(uint8)ESourceEffectMotionFilterModDestination::FilterBOutputVolumeDB])
```

<a id="sym-755878"></a>

## FSourceEffectMotionFilter::UpdateModulationSources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 338 · function

```
void FSourceEffectMotionFilter::UpdateModulationSources(const FSoundEffectSourceInputData & InData)
```

AST · строки 338–381

```
340 Если (!FMath::IsNearlyEqual(InData.SpatParams.AudioClock, ModSourceTimeStamp, 0.001))
343   Объявляет — float TimeDelta = (float)(InData.SpatParams.AudioClock - ModSourceTimeStamp);
346   Вызывает check(TimeDelta != 0.0f)
350   Записывает в ModSources[(uint8)ESourceEffectMotionFilterModSource::DistanceFromListener] значение InData.SpatParams.Distance
353   Записывает в ModSources[(uint8)ESourceEffectMotionFilterModSource::SpeedRelativeToListener] значение FMath::Abs(InData.SpatParams.Distance - LastDistance) / TimeDelta
356   Объявляет — FVector EmitterPositionDelta = InData.SpatParams.EmitterWorldPosition - LastEmitterWorldPosition;
357   Записывает в ModSources[(uint8)ESourceEffectMotionFilterModSource::SpeedOfSourceEmitter] значение EmitterPositionDelta.Size() / TimeDelta
360   Объявляет — FVector ListenerWorldPosition = InData.SpatParams.ListenerPosition;
361   Объявляет — FVector ListenerWorldPositionDelta = ListenerWorldPosition - LastListenerWorldPosition;
363   Записывает в ModSources[(uint8)ESourceEffectMotionFilterModSource::SpeedOfListener] значение ListenerWorldPositionDelta.Size() / TimeDelta
366   Объявляет — FVector CurrentEmitterPosition = InData.SpatParams.EmitterPosition;
367   Объявляет — float EmitterDotProduct = FVector::DotProduct(CurrentEmitterPosition, LastEmitterNormalizedPosition);
368   Объявляет — float ListenerEmitterAngle = FMath::Acos(EmitterDotProduct) * 180 / PI;
369   Записывает в ModSources[(uint8)ESourceEffectMotionFilterModSource::SpeedOfAngleDelta] значение FMath::Abs(ListenerEmitterAngle) / TimeDelta
373   Записывает в LastDistance значение InData.SpatParams.Distance
374   Записывает в LastEmitterWorldPosition значение InData.SpatParams.EmitterWorldPosition
375   Записывает в LastListenerWorldPosition значение ListenerWorldPosition
376   Записывает в LastEmitterNormalizedPosition значение InData.SpatParams.EmitterPosition
379   Записывает в ModSourceTimeStamp значение InData.SpatParams.AudioClock
```

<a id="sym-755879"></a>

## FSourceEffectMotionFilter::UpdateModulationMatrix

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 383 · function

```
bool FSourceEffectMotionFilter::UpdateModulationMatrix(const float UpdateTime)
```

AST · строки 383–439

```
385 Если (ModMap.Num())
391   Объявляет — TArray<ESourceEffectMotionFilterModDestination> ModKeys;
392   Вызывает ModMap.GenerateKeyArray(ModKeys)
395   Перебор — for (const ESourceEffectMotionFilterModDestination& Destination : ModKeys)
398     Объявляет — const FSourceEffectMotionFilterModulationSettings& Value = ModMap.FindRef(Destination);
399     Объявляет — ESourceEffectMotionFilterModSource Source = Value.ModulationSource;
401     Объявляет — FVector2D OutputRange = *ModMapOutputRange.Find(Destination);
403     Объявляет — float& ModMatrixIndex = ModMatrix[(uint8)Source][(uint8)Destination];
404     Объявляет — float& TargetMatrixIndex = TargetMatrix[(uint8)Source][(uint8)Destination];
405     Объявляет — float& LastTargetMatrixIndex = LastTargetMatrix[(uint8)Source][(uint8)Destination];
406     Объявляет — Audio::FLinearEase& LinearEaseMatrixIndex = LinearEaseMatrix[(uint8)Source][(uint8)Destination];
409     Если (!LinearEaseMatrixInit[(uint8)Source][(uint8)Destination])
412       Вызывает check(UpdateTime != 0.0f)
414       Вызывает LinearEaseMatrixIndex.Init(1.0f / UpdateTime)
416       Записывает в LinearEaseMatrixInit[(uint8)Source][(uint8)Destination] значение true
420     Записывает в TargetMatrixIndex значение FMath::GetMappedRangeValueClamped(Value.ModulationInputRange, OutputRange, FVector2D::FReal(ModSources[(uint8)Source]))
423     Если (!FMath::IsNearlyEqual(LastTargetMatrixIndex, TargetMatrixIndex, 0.001f))
425       Вызывает LinearEaseMatrixIndex.SetValue(TargetMatrixIndex, (Value.UpdateEaseMS / 1000.0f))
429     Записывает в ModMatrixIndex значение LinearEaseMatrixIndex.GetNextValue(1)
432     Записывает в LastTargetMatrixIndex значение TargetMatrixIndex
435   Возвращает true
438 Возвращает false
```

<a id="sym-755880"></a>

## FSourceEffectMotionFilter::UpdateModulationDestinations

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 441 · function

```
void FSourceEffectMotionFilter::UpdateModulationDestinations()
```

AST · строки 441–474

```
444 Цикл — for (uint8 i = 0; i < (uint8)ESourceEffectMotionFilterModDestination::Count; i++)
446   Записывает в ModDestinationValues[i] значение 0.0f
450 Цикл — for (uint8 i = 0; i < (uint8)ESourceEffectMotionFilterModDestination::Count; i++)
453   Если (ModMap.Contains((ESourceEffectMotionFilterModDestination)i))
456     Цикл — for (uint8 j = 0; j < (uint8)ESourceEffectMotionFilterModSource::Count; j++)
458       Если (FMath::Abs(ModDestinationValues[i]) > FMath::Abs(ModMatrix[j][i]))
460         Записывает в ModDestinationValues[i] значение FMath::Sign(ModDestinationValues[i]) * FMath::Max(FMath::Abs(ModDestinationValues[i]), FMath::Abs(ModMatrix[j][i]))
462       Иначе
464         Записывает в ModDestinationValues[i] значение FMath::Sign(ModMatrix[j][i]) * FMath::Max(FMath::Abs(ModDestinationValues[i]), FMath::Abs(ModMatrix[j][i]))
468   Иначе
471     Записывает в ModDestinationValues[i] значение BaseDestinationValues[i]
```

<a id="sym-755881"></a>

## USourceEffectMotionFilterPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectMotionFilter.cpp, строка 476 · function

```
void USourceEffectMotionFilterPreset::SetSettings(const FSourceEffectMotionFilterSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 476–480

```
479 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755882"></a>

## FSourceEffectPanner::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPanner.cpp, строка 7 · function

```
void FSourceEffectPanner::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–11

```
9 Записывает в bIsActive значение true
10 Записывает в NumChannels значение InitData.NumSourceChannels
```

<a id="sym-755883"></a>

## FSourceEffectPanner::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPanner.cpp, строка 13 · function

```
void FSourceEffectPanner::OnPresetChanged()
```

AST · строки 13–42

```
15 Вызывает GET_EFFECT_SETTINGS(SourceEffectPanner)
18 Объявляет — float SpreadValue = 0.5f * (1.0f + Settings.Spread);
21 Обновляет SpreadValue операцией *= с 0.5f * PI
24 Объявляет — float PanValue = 0.5f * (1.0f - Settings.Pan);
27 Обновляет PanValue операцией *= с 0.5f * PI
30 Вызывает FMath::SinCos(&SpreadGains[0], &SpreadGains[1], SpreadValue)
33 Вызывает FMath::SinCos(&PanGains[0], &PanGains[1], PanValue)
36 Цикл — for (int32 i = 0; i < 2; ++i)
38   Записывает в SpreadGains[i] значение FMath::Clamp(SpreadGains[i], 0.0f, 1.0f)
39   Записывает в PanGains[i] значение FMath::Clamp(PanGains[i], 0.0f, 1.0f)
```

<a id="sym-755884"></a>

## FSourceEffectPanner::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPanner.cpp, строка 44 · function

```
void FSourceEffectPanner::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 44–66

```
46 Если (NumChannels != 2)
48   Вызывает FMemory::Memcpy(OutAudioBufferData, InData.InputSourceEffectBufferPtr, sizeof(float)*InData.NumSamples)
50 Иначе
52   Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
54     Объявляет — const float LeftChannel = InData.InputSourceEffectBufferPtr[SampleIndex];
55     Объявляет — const float RightChannel = InData.InputSourceEffectBufferPtr[SampleIndex + 1];
62     Записывает в OutAudioBufferData[SampleIndex] значение PanGains[0] * ((SpreadGains[0] * LeftChannel) + (SpreadGains[1] * RightChannel))
63     Записывает в OutAudioBufferData[SampleIndex + 1] значение PanGains[1] * ((SpreadGains[1] * LeftChannel) + (SpreadGains[0] * RightChannel))
```

<a id="sym-755885"></a>

## USourceEffectPannerPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPanner.cpp, строка 68 · function

```
void USourceEffectPannerPreset::SetSettings(const FSourceEffectPannerSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755886"></a>

## FSourceEffectPhaser::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPhaser.cpp, строка 7 · function

```
void FSourceEffectPhaser::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–12

```
9 Записывает в bIsActive значение true
11 Вызывает Phaser.Init(InitData.SampleRate, InitData.NumSourceChannels)
```

<a id="sym-755887"></a>

## FSourceEffectPhaser::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPhaser.cpp, строка 14 · function

```
void FSourceEffectPhaser::OnPresetChanged()
```

AST · строки 14–24

```
16 Вызывает GET_EFFECT_SETTINGS(SourceEffectPhaser)
18 Вызывает Phaser.SetFrequency(Settings.Frequency)
19 Вызывает Phaser.SetWetLevel(Settings.WetLevel)
20 Вызывает Phaser.SetQuadPhase(Settings.UseQuadraturePhase)
21 Вызывает Phaser.SetFeedback(Settings.Feedback)
23 Вызывает Phaser.SetLFOType((Audio::ELFO::Type)Settings.LFOType)
```

<a id="sym-755888"></a>

## FSourceEffectPhaser::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPhaser.cpp, строка 26 · function

```
void FSourceEffectPhaser::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Передаёт управление Phaser.ProcessAudio с аргументами InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Phaser.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755889"></a>

## USourceEffectPhaserPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectPhaser.cpp, строка 31 · function

```
void USourceEffectPhaserPreset::SetSettings(const FSourceEffectPhaserSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755890"></a>

## FSourceEffectRingModulation::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectRingModulation.cpp, строка 10 · function

```
void FSourceEffectRingModulation::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 10–16

```
12 Записывает в bIsActive значение true
13 Записывает в NumChannels значение InitData.NumSourceChannels
14 Вызывает RingModulation.Init(InitData.SampleRate, NumChannels)
15 Записывает в AudioDeviceId значение InitData.AudioDeviceId
```

<a id="sym-755891"></a>

## FSourceEffectRingModulation::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectRingModulation.cpp, строка 18 · function

```
void FSourceEffectRingModulation::OnPresetChanged()
```

AST · строки 18–62

```
20 Вызывает GET_EFFECT_SETTINGS(SourceEffectRingModulation)
22 Выбор ветви — switch (Settings.ModulatorType)
24   Ветка default
25   Ветка ERingModulatorTypeSourceEffect::Sine
26     Вызывает RingModulation.SetModulatorWaveType(Audio::EOsc::Sine)
27     Выходит из ближайшего цикла или switch — break;
29   Ветка ERingModulatorTypeSourceEffect::Saw
30     Вызывает RingModulation.SetModulatorWaveType(Audio::EOsc::Saw)
31     Выходит из ближайшего цикла или switch — break;
33   Ветка ERingModulatorTypeSourceEffect::Triangle
34     Вызывает RingModulation.SetModulatorWaveType(Audio::EOsc::Triangle)
35     Выходит из ближайшего цикла или switch — break;
37   Ветка ERingModulatorTypeSourceEffect::Square
38     Вызывает RingModulation.SetModulatorWaveType(Audio::EOsc::Square)
39     Выходит из ближайшего цикла или switch — break;
42 Вызывает RingModulation.SetModulationDepth(Settings.Depth)
43 Вызывает RingModulation.SetModulationFrequency(Settings.Frequency)
44 Вызывает RingModulation.SetDryLevel(Settings.DryLevel)
45 Вызывает RingModulation.SetWetLevel(Settings.WetLevel)
48 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
49 Если (Settings.AudioBusModulator && AudioDeviceManager)
51   Объявляет — Audio::FMixerDevice* MixerDevice = (Audio::FMixerDevice*)AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId);
52   Объявляет — uint32 AudioBusId = Settings.AudioBusModulator->GetUniqueID();
53   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
54   Вызывает check(AudioBusSubsystem)
55   Объявляет — Audio::FPatchOutputStrongPtr AudioBusPatchOutputPtr = AudioBusSubsystem->AddPatchOutputForAudioBus(Audio::FAudioBusKey(AudioBusId), MixerDevice->GetNumOutputFrames(), Settings.AudioBusModulator->GetNumChannels());
56   Вызывает RingModulation.SetExternalPatchSource(AudioBusPatchOutputPtr)
58 Иначе
60   Вызывает RingModulation.SetExternalPatchSource(nullptr)
```

<a id="sym-755892"></a>

## FSourceEffectRingModulation::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectRingModulation.cpp, строка 64 · function

```
void FSourceEffectRingModulation::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Передаёт управление RingModulation.ProcessAudio с аргументами InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает RingModulation.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755893"></a>

## USourceEffectRingModulationPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectRingModulation.cpp, строка 69 · function

```
void USourceEffectRingModulationPreset::SetSettings(const FSourceEffectRingModulationSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755894"></a>

## FSourceEffectSimpleDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectSimpleDelay.cpp, строка 7 · function

```
void FSourceEffectSimpleDelay::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–19

```
9 Записывает в bIsActive значение true
10 Записывает в bIsInit значение true
12 Вызывает FeedbackSamples.AddZeroed(InitData.NumSourceChannels)
13 Вызывает Delays.AddDefaulted(InitData.NumSourceChannels)
15 Цикл — for (int32 i = 0; i < InitData.NumSourceChannels; ++i)
17   Вызывает Delays[i].Init(InitData.SampleRate, 2.0f)
```

<a id="sym-755895"></a>

## FSourceEffectSimpleDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectSimpleDelay.cpp, строка 21 · function

```
void FSourceEffectSimpleDelay::OnPresetChanged()
```

AST · строки 21–36

```
23 Вызывает GET_EFFECT_SETTINGS(SourceEffectSimpleDelay)
25 Записывает в SettingsCopy значение Settings
28 Если (!SettingsCopy.bDelayBasedOnDistance)
30   Перебор — for (Audio::FDelay& Delay : Delays)
32     Вызывает Delay.SetEasedDelayMsec(SettingsCopy.DelayAmount * 1000.0f, bIsInit)
34   Записывает в bIsInit значение false
```

<a id="sym-755896"></a>

## FSourceEffectSimpleDelay::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectSimpleDelay.cpp, строка 38 · function

```
void FSourceEffectSimpleDelay::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 38–70

```
40 Если (SettingsCopy.bDelayBasedOnDistance)
42   Объявляет — const float DistanceMeters = SettingsCopy.bUseDistanceOverride ? InData.SpatParams.AttenuationDistance * 0.1f : InData.SpatParams.Distance * 0.01f;
46   Объявляет — const float DelayAmountMsec = 1000.0f * DistanceMeters / SettingsCopy.SpeedOfSound;
48   Перебор — for (Audio::FDelay& Delay : Delays)
50     Вызывает Delay.SetEasedDelayMsec(DelayAmountMsec, bIsInit)
52   Записывает в bIsInit значение false
55 Объявляет — int32 NumChannels = Delays.Num();
56 Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
58   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
60     Объявляет — Audio::FDelay& Delay = Delays[ChannelIndex];
62     Объявляет — const float DrySample = InData.InputSourceEffectBufferPtr[SampleIndex + ChannelIndex] * SettingsCopy.DryAmount;
63     Объявляет — const float WetSample = SettingsCopy.WetAmount * Delay.ProcessAudioSample(InData.InputSourceEffectBufferPtr[SampleIndex + ChannelIndex] + FeedbackSamples[ChannelIndex] * SettingsCopy.Feedback);
65     Записывает в OutAudioBufferData[SampleIndex + ChannelIndex] значение DrySample + WetSample
66     Записывает в FeedbackSamples[ChannelIndex] значение OutAudioBufferData[SampleIndex + ChannelIndex]
```

<a id="sym-755897"></a>

## USourceEffectSimpleDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectSimpleDelay.cpp, строка 72 · function

```
void USourceEffectSimpleDelayPreset::SetSettings(const FSourceEffectSimpleDelaySettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755898"></a>

## FSourceEffectStereoDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectStereoDelay.cpp, строка 7 · function

```
void FSourceEffectStereoDelay::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–11

```
9 Записывает в bIsActive значение true
10 Вызывает DelayStereo.Init(InitData.SampleRate, InitData.NumSourceChannels)
```

<a id="sym-755899"></a>

## FSourceEffectStereoDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectStereoDelay.cpp, строка 13 · function

```
void FSourceEffectStereoDelay::OnPresetChanged()
```

AST · строки 13–24

```
15 Вызывает GET_EFFECT_SETTINGS(SourceEffectStereoDelay)
17 Вызывает DelayStereo.SetDelayTimeMsec(Settings.DelayTimeMsec)
18 Вызывает DelayStereo.SetFeedback(Settings.Feedback)
19 Вызывает DelayStereo.SetWetLevel(Settings.WetLevel)
20 Вызывает DelayStereo.SetDelayRatio(Settings.DelayRatio)
21 Вызывает DelayStereo.SetMode((Audio::EStereoDelayMode::Type)Settings.DelayMode)
22 Вызывает DelayStereo.SetFilterEnabled(Settings.bFilterEnabled)
23 Вызывает DelayStereo.SetFilterSettings((Audio::EBiquadFilter::Type)Settings.FilterType, Settings.FilterFrequency, Settings.FilterQ)
```

<a id="sym-755900"></a>

## FSourceEffectStereoDelay::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectStereoDelay.cpp, строка 26 · function

```
void FSourceEffectStereoDelay::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Передаёт управление DelayStereo.ProcessAudio с аргументами InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает DelayStereo.ProcessAudio(InData.InputSourceEffectBufferPtr, InData.NumSamples, OutAudioBufferData)
```

<a id="sym-755901"></a>

## USourceEffectStereoDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectStereoDelay.cpp, строка 31 · function

```
void USourceEffectStereoDelayPreset::SetSettings(const FSourceEffectStereoDelaySettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755902"></a>

## FSourceEffectWaveShaper::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectWaveShaper.cpp, строка 7 · function

```
void FSourceEffectWaveShaper::Init(const FSoundEffectSourceInitData & InitData)
```

AST · строки 7–12

```
9 Записывает в bIsActive значение true
10 Вызывает WaveShaper.Init(InitData.SampleRate)
11 Записывает в NumChannels значение InitData.NumSourceChannels
```

<a id="sym-755903"></a>

## FSourceEffectWaveShaper::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectWaveShaper.cpp, строка 14 · function

```
void FSourceEffectWaveShaper::OnPresetChanged()
```

AST · строки 14–20

```
16 Вызывает GET_EFFECT_SETTINGS(SourceEffectWaveShaper)
18 Вызывает WaveShaper.SetAmount(Settings.Amount)
19 Вызывает WaveShaper.SetOutputGainDb(Settings.OutputGainDb)
```

<a id="sym-755904"></a>

## FSourceEffectWaveShaper::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectWaveShaper.cpp, строка 22 · function

```
void FSourceEffectWaveShaper::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

AST · строки 22–31

```
24 Цикл — for (int32 SampleIndex = 0; SampleIndex < InData.NumSamples; SampleIndex += NumChannels)
26   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
28     Вызывает WaveShaper.ProcessAudio(InData.InputSourceEffectBufferPtr[SampleIndex + ChannelIndex], OutAudioBufferData[SampleIndex + ChannelIndex])
```

<a id="sym-755905"></a>

## USourceEffectWaveShaperPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SourceEffectWaveShaper.cpp, строка 33 · function

```
void USourceEffectWaveShaperPreset::SetSettings(const FSourceEffectWaveShaperSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UpdateSettings(InSettings)
```

<a id="sym-755906"></a>

## Audio::GetSubmixChannelOrderForNumChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 55 · function

```
bool Audio::GetSubmixChannelOrderForNumChannels(int32 InNumChannels,TArray<EAudioMixerChannel::Type> & OutChannelOrder)
```

AST · строки 55–125

```
57 Вызывает OutChannelOrder.Reset()
61 Выбор ветви — switch (InNumChannels)
63   Ветка 1
66     Вызывает OutChannelOrder.Append({EAudioMixerChannel::Type::FrontCenter})
67     Возвращает true
69   Ветка 2
72     Вызывает OutChannelOrder.Append({EAudioMixerChannel::Type::FrontLeft, EAudioMixerChannel::Type::FrontRight})
73     Возвращает true
75   Ветка 4
78     Вызывает OutChannelOrder.Append( { EAudioMixerChannel::Type::FrontLeft, EAudioMixerChannel::Type::FrontRight, EAudioMixerChannel::Type::SideLeft, EAudioMixerChannel::Type::SideRight } )
87     Возвращает true
89   Ветка 6
92     Вызывает OutChannelOrder.Append( { EAudioMixerChannel::Type::FrontLeft, EAudioMixerChannel::Type::FrontRight, EAudioMixerChannel::Type::FrontCenter, EAudioMixerChannel::Type::LowFrequency, EAudioMixerChannel::Type::SideLeft, EAudioMixerChannel::Type::SideRight } )
103     Возвращает true
105   Ветка 8
108     Вызывает OutChannelOrder.Append( { EAudioMixerChannel::Type::FrontLeft, EAudioMixerChannel::Type::FrontRight, EAudioMixerChannel::Type::FrontCenter, EAudioMixerChannel::Type::LowFrequency, EAudioMixerChannel::Type::BackLeft, EAudioMixerChannel::Type::BackRight, EAudioMixerChannel::Type::SideLeft, EAudioMixerChannel::Type::SideRight } )
121     Возвращает true
124 Возвращает false
```

<a id="sym-755907"></a>

## Audio::FAC3DownmixerFactory::GetAC3DownmixEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 128 · function

```
bool Audio::FAC3DownmixerFactory::GetAC3DownmixEntries(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArray<FChannelMixEntry> & OutMixEntries)
```

AST · строки 128–174

```
130 Вызывает OutMixEntries.Reset()
132 Если ((InInputFormat.NumChannels < 1) || (InOutputFormat.NumChannels < 1))
134   Возвращает false
137 Объявляет — static const bool bIsVorbis = false;
138 Объявляет — static const bool bIsCenterChannelOnly = false;
141 Объявляет — FAlignedFloatBuffer ChannelMap;
143 Вызывает FMixerDevice::Get2DChannelMap(bIsVorbis, InInputFormat.NumChannels, InOutputFormat.NumChannels, bIsCenterChannelOnly, ChannelMap)
145 Объявляет — const int32 ExpectedChannelMapSize = InInputFormat.NumChannels * InOutputFormat.NumChannels;
147 Если (ChannelMap.Num() != ExpectedChannelMapSize)
149   Вызывает UE_LOGF(LogSynthesis, Error, "Unexpected channel map size of %d. Expected %d", ChannelMap.Num(), ExpectedChannelMapSize)
150   Возвращает false
154 Объявляет — TArray<FChannelMixEntry> ChannelMixEntries;
156 Цикл — for (int32 InputIndex = 0; InputIndex < InInputFormat.NumChannels; InputIndex++)
158   Цикл — for (int32 OutputIndex = 0; OutputIndex < InOutputFormat.NumChannels; OutputIndex++)
160     Объявляет — int32 Index = InputIndex * InOutputFormat.NumChannels + OutputIndex;
162     Если (ChannelMap[Index] != 0.f)
164       Объявляет — FChannelMixEntry& Entry = OutMixEntries.AddDefaulted_GetRef();
166       Записывает в Entry.InputChannelIndex значение InputIndex
167       Записывает в Entry.OutputChannelIndex значение OutputIndex
168       Записывает в Entry.Gain значение ChannelMap[Index]
173 Возвращает true
```

<a id="sym-755908"></a>

## Audio::FAC3DownmixerFactory::CreateAC3Downmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 176 · function

```
TUniquePtr<FBaseChannelFormatConverter> Audio::FAC3DownmixerFactory::CreateAC3Downmixer(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,int32 InNumFramesPerCall)
```

AST · строки 176–188

```
178 Объявляет — TArray<FChannelMixEntry> ChannelMixEntries;
180 Объявляет — bool bSuccess = GetAC3DownmixEntries(InInputFormat, InOutputFormat, ChannelMixEntries);
182 Если (!bSuccess)
184   Возвращает TUniquePtr<FBaseChannelFormatConverter>(nullptr)
187 Возвращает FBaseChannelFormatConverter::CreateBaseFormatConverter(InInputFormat, InOutputFormat, ChannelMixEntries, InNumFramesPerCall)
```

<a id="sym-755909"></a>

## Audio::FSimpleRouter::GetInputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 190 · function

```
const FSimpleRouter::FInputFormat & Audio::FSimpleRouter::GetInputFormat() const
```

Границы Ctags · строки 190–193

```
192 Возвращает InputFormat
```

<a id="sym-755910"></a>

## Audio::FSimpleRouter::GetOutputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 195 · function

```
const FSimpleRouter::FOutputFormat & Audio::FSimpleRouter::GetOutputFormat() const
```

Границы Ctags · строки 195–198

```
197 Возвращает OutputFormat
```

<a id="sym-755911"></a>

## Audio::FSimpleRouter::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 200 · function

```
void Audio::FSimpleRouter::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

AST · строки 200–232

```
202 Вызывает check(InInputBuffers.Num() == InputFormat.NumChannels)
205 Цикл с условием — while (OutOutputBuffers.Num() < OutputFormat.NumChannels)
207   Вызывает OutOutputBuffers.Emplace()
210 Цикл — for (int32 i = 0; i < OutputFormat.NumChannels; i++)
213   Вызывает OutOutputBuffers[i].Reset()
214   Вызывает OutOutputBuffers[i].AddUninitialized(NumFramesPerCall)
217   Вызывает FMemory::Memset(OutOutputBuffers[i].GetData(), 0, sizeof(float) * NumFramesPerCall)
221 Перебор — for (const TPair<int32, int32>& ChannelPair : ChannelPairs)
223   Объявляет — const int32 InputIndex = ChannelPair.Get<0>();
224   Объявляет — const int32 OutputIndex = ChannelPair.Get<1>();
226   Если (ensure(InputIndex < InInputBuffers.Num()))
228     Вызывает FMemory::Memcpy(OutOutputBuffers[OutputIndex].GetData(), InInputBuffers[InputIndex].GetData(), sizeof(float) * NumFramesPerCall)
```

<a id="sym-755912"></a>

## Audio::FSimpleRouter::CreateSimpleRouter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 234 · function

```
TUniquePtr<FSimpleRouter> Audio::FSimpleRouter::CreateSimpleRouter(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

AST · строки 234–261

```
237 Если (InNumFramesPerCall < 1)
239   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid number of frames per call [%d]", InNumFramesPerCall)
240   Возвращает TUniquePtr<FSimpleRouter>()
244 Объявляет — TSet<EAudioMixerChannel::Type> InputChannelTypeSet(InInputChannelTypes);
246 Если (InputChannelTypeSet.Num() != InInputChannelTypes.Num())
248   Вызывает UE_LOGF(LogSynthesis, Error, "Input channel type contains duplicate values.")
249   Возвращает TUniquePtr<FSimpleRouter>()
252 Объявляет — TSet<EAudioMixerChannel::Type> OutputChannelTypeSet(InOutputChannelTypes);
254 Если (OutputChannelTypeSet.Num() != InOutputChannelTypes.Num())
256   Вызывает UE_LOGF(LogSynthesis, Error, "Output channel type contains duplicate values.")
257   Возвращает TUniquePtr<FSimpleRouter>()
260 Возвращает TUniquePtr<FSimpleRouter>(new FSimpleRouter(InInputChannelTypes, InOutputChannelTypes, InNumFramesPerCall))
```

<a id="sym-755913"></a>

## Audio::FSimpleRouter::FSimpleRouter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 264 · function

```
Audio::FSimpleRouter::FSimpleRouter(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

AST · строки 264–298

```
265 Инициализирует — : InputChannelTypes(InInputChannelTypes) , OutputChannelTypes(InOutputChannelTypes) , NumFramesPerCall(InNumFramesPerCall)
269 Записывает в InputFormat.NumChannels значение InputChannelTypes.Num()
270 Записывает в OutputFormat.NumChannels значение OutputChannelTypes.Num()
272 Вызывает check(NumFramesPerCall > 0)
275 Цикл — for (int32 InputIndex = 0; InputIndex < InputChannelTypes.Num(); InputIndex++)
277   Объявляет — EAudioMixerChannel::Type InputType = InputChannelTypes[InputIndex];
278   Объявляет — int32 OutputIndex = OutputChannelTypes.Find(InputType);
280   Если (OutputIndex != INDEX_NONE)
282     Вызывает ChannelPairs.Emplace(InputIndex, OutputIndex)
288 Объявляет — const bool bIsInputMono = (InInputChannelTypes.Num() == 1) && (InInputChannelTypes[0] == EAudioMixerChannel::FrontCenter);
289 Объявляет — const bool bIsFrontCenterInOutput = InOutputChannelTypes.Find(EAudioMixerChannel::FrontCenter) != INDEX_NONE;
290 Объявляет — const bool bIsFrontLeftInOutput = InOutputChannelTypes.Find(EAudioMixerChannel::FrontLeft) != INDEX_NONE;
292 Объявляет — const bool bMapInputFrontCenterToOutputFrontLeft = bIsInputMono && bIsFrontLeftInOutput && !bIsFrontCenterInOutput;
294 Если (bMapInputFrontCenterToOutputFrontLeft)
296   Вызывает ChannelPairs.Emplace(InInputChannelTypes.Find(EAudioMixerChannel::FrontCenter), InOutputChannelTypes.Find(EAudioMixerChannel::FrontLeft))
```

<a id="sym-755914"></a>

## Audio::FSimpleUpmixer::SetRearChannelBleed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 300 · function

```
void Audio::FSimpleUpmixer::SetRearChannelBleed(float InGain,bool bFadeToGain)
```

AST · строки 300–314

```
302 Перебор — for (int32 InputChannelIndex : FrontChannelIndices)
304   Объявляет — const TArray<int32>& RearChannelIndices = GetPairedRearChannelIndices(InputChannelIndex);
306   Перебор — for (int32 RearChannelIndex : RearChannelIndices)
308     Вызывает SetMixGain(InputChannelIndex, RearChannelIndex, InGain, bFadeToGain)
313 Вызывает UpdateOutputGain(bFadeToGain)
```

<a id="sym-755915"></a>

## Audio::FSimpleUpmixer::SetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 316 · function

```
void Audio::FSimpleUpmixer::SetRearChannelFlip(bool bInDoRearChannelFlip,bool bFadeFlip)
```

AST · строки 316–370

```
319 Если (bDoRearChannelFlip != bInDoRearChannelFlip)
325   Объявляет — TArray<TArray<float>> ExistingGains;
327   Перебор — for (int32 InputChannelIndex : FrontChannelIndices)
330     Объявляет — const TArray<int32>& RearChannelIndices = GetPairedRearChannelIndices(InputChannelIndex);
332     Объявляет — TArray<float> Gains;
334     Перебор — for (int32 RearChannelIndex : RearChannelIndices)
337       Вызывает Gains.Add(GetTargetMixGain(InputChannelIndex, RearChannelIndex))
340       Вызывает SetMixGain(InputChannelIndex, RearChannelIndex, 0.f, bFadeFlip)
343     Вызывает ExistingGains.Add(Gains)
347   Записывает в bDoRearChannelFlip значение bInDoRearChannelFlip
349   Цикл — for (int32 i = 0; i < ExistingGains.Num(); i++)
351     Объявляет — int32 InputChannelIndex = FrontChannelIndices[i];
354     Объявляет — const TArray<int32>& RearChannelIndices = GetPairedRearChannelIndices(InputChannelIndex);
356     Цикл — for (int32 j = 0; j < RearChannelIndices.Num(); j++)
358       Объявляет — int32 RearChannelIndex = RearChannelIndices[j];
359       Объявляет — float RearChannelGain = ExistingGains[i][j];
362       Вызывает SetMixGain(InputChannelIndex, RearChannelIndex, RearChannelGain, bFadeFlip)
368   Вызывает UpdateOutputGain(bFadeFlip)
```

<a id="sym-755916"></a>

## Audio::FSimpleUpmixer::GetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 372 · function

```
bool Audio::FSimpleUpmixer::GetRearChannelFlip() const
```

AST · строки 372–375

```
374 Возвращает bDoRearChannelFlip
```

<a id="sym-755917"></a>

## Audio::FSimpleUpmixer::GetSimpleUpmixerStaticMixEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 378 · function

```
bool Audio::FSimpleUpmixer::GetSimpleUpmixerStaticMixEntries(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,TArray<FChannelMixEntry> & OutEntries)
```

AST · строки 378–548

```
380 Вызывает OutEntries.Reset()
383 Объявляет — const int32 InputFrontLeftIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::FrontLeft);
384 Объявляет — const int32 InputFrontRightIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::FrontRight);
385 Объявляет — const int32 InputSideLeftIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::SideLeft);
386 Объявляет — const int32 InputSideRightIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::SideRight);
387 Объявляет — const int32 InputBackLeftIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::BackLeft);
388 Объявляет — const int32 InputBackRightIndex = InInputChannelTypes.Find(EAudioMixerChannel::Type::BackRight);
391 Объявляет — const int32 OutputFrontLeftIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontLeft);
392 Объявляет — const int32 OutputFrontRightIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontRight);
393 Объявляет — const int32 OutputSideLeftIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::SideLeft);
394 Объявляет — const int32 OutputSideRightIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::SideRight);
395 Объявляет — const int32 OutputBackLeftIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::BackLeft);
396 Объявляет — const int32 OutputBackRightIndex = InOutputChannelTypes.Find(EAudioMixerChannel::Type::BackRight);
399 Объявляет — const bool bInputIsMono = (1 == InInputChannelTypes.Num()) && (InInputChannelTypes[0] == EAudioMixerChannel::Type::FrontCenter);
400 Объявляет — const bool bOutputHasFrontLeft = (INDEX_NONE != OutputFrontLeftIndex);
401 Объявляет — const bool bOutputHasFrontRight = (INDEX_NONE != OutputFrontRightIndex);
403 Объявляет — const bool bUpmixMono = bInputIsMono && (bOutputHasFrontLeft || bOutputHasFrontRight);
407 Объявляет — const bool bInputHasSideLeft = (INDEX_NONE != InputSideLeftIndex);
408 Объявляет — const bool bInputHasSideRight = (INDEX_NONE != InputSideRightIndex);
409 Объявляет — const bool bInputHasSide = bInputHasSideLeft || bInputHasSideRight;
410 Объявляет — const bool bInputHasBackLeft = (INDEX_NONE != InputBackLeftIndex);
411 Объявляет — const bool bInputHasBackRight = (INDEX_NONE != InputBackRightIndex);
412 Объявляет — const bool bInputHasBack = bInputHasBackLeft || bInputHasBackRight;
414 Объявляет — const bool bOutputHasSideLeft = (INDEX_NONE != OutputSideLeftIndex);
415 Объявляет — const bool bOutputHasSideRight = (INDEX_NONE != OutputSideRightIndex);
416 Объявляет — const bool bOutputHasSide = bOutputHasSideLeft || bOutputHasSideRight;
417 Объявляет — const bool bOutputHasBackLeft = (INDEX_NONE != OutputBackLeftIndex);
418 Объявляет — const bool bOutputHasBackRight = (INDEX_NONE != OutputBackRightIndex);
419 Объявляет — const bool bOutputHasBack = bOutputHasBackLeft || bOutputHasBackRight;
421 Объявляет — const bool bUpmixSideToBack = bInputHasSide && !bInputHasBack && bOutputHasBack;
423 Если (!bUpmixMono)
427   Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < InInputChannelTypes.Num(); InputChannelIndex++)
429     Объявляет — int32 OutputChannelIndex = InOutputChannelTypes.Find(InInputChannelTypes[InputChannelIndex]);
431     Если (INDEX_NONE != OutputChannelIndex)
433       Объявляет — FChannelMixEntry& Entry = OutEntries.AddDefaulted_GetRef();
435       Записывает в Entry.InputChannelIndex значение InputChannelIndex
436       Записывает в Entry.OutputChannelIndex значение OutputChannelIndex
437       Записывает в Entry.Gain значение 1.f
439     Иначе
442       Вызывает UE_LOGF(LogSynthesis, Warning, "Unable to match input channel [%ls] to output channel", EAudioMixerChannel::ToString(InInputChannelTypes[InputChannelIndex]))
447   Если (bUpmixSideToBack)
453     Если (bInputHasSideLeft && bOutputHasBackLeft)
455       Объявляет — FChannelMixEntry& Entry = OutEntries.AddDefaulted_GetRef();
457       Записывает в Entry.InputChannelIndex значение InputSideLeftIndex
458       Записывает в Entry.OutputChannelIndex значение OutputBackLeftIndex
460       Если (bOutputHasSideLeft)
462         Записывает в Entry.Gain значение 0.5f
465         Перебор — for (FChannelMixEntry& ExistingEntry : OutEntries)
467           Если ((ExistingEntry.InputChannelIndex == InputSideLeftIndex) && (ExistingEntry.OutputChannelIndex == OutputSideLeftIndex))
469             Записывает в ExistingEntry.Gain значение 0.5
473       Иначе
475         Записывает в Entry.Gain значение 1.0f
480     Если (bInputHasSideRight && bOutputHasBackRight)
482       Объявляет — FChannelMixEntry& Entry = OutEntries.AddDefaulted_GetRef();
484       Записывает в Entry.InputChannelIndex значение InputSideRightIndex
485       Записывает в Entry.OutputChannelIndex значение OutputBackRightIndex
487       Если (bOutputHasSideRight)
489         Записывает в Entry.Gain значение 0.5f
492         Перебор — for (FChannelMixEntry& ExistingEntry : OutEntries)
494           Если ((ExistingEntry.InputChannelIndex == InputSideRightIndex) && (ExistingEntry.OutputChannelIndex == OutputSideRightIndex))
496             Записывает в ExistingEntry.Gain значение 0.5
500       Иначе
502         Записывает в Entry.Gain значение 1.0f
507 Иначе
510   Объявляет — const bool bUpmixMonoToStereo = bInputIsMono && bOutputHasFrontLeft && bOutputHasFrontRight;
512   Если (bUpmixMonoToStereo)
516     Объявляет — FChannelMixEntry& MonoToFrontLeft = OutEntries.AddDefaulted_GetRef();
518     Записывает в MonoToFrontLeft.InputChannelIndex значение 0
519     Записывает в MonoToFrontLeft.OutputChannelIndex значение InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontLeft)
520     Записывает в MonoToFrontLeft.Gain значение 0.707f
522     Объявляет — FChannelMixEntry& MonoToFrontRight = OutEntries.AddDefaulted_GetRef();
524     Записывает в MonoToFrontRight.InputChannelIndex значение 0
525     Записывает в MonoToFrontRight.OutputChannelIndex значение InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontRight)
526     Записывает в MonoToFrontRight.Gain значение 0.707f
528   Иначе
532     Объявляет — FChannelMixEntry& MonoToFront = OutEntries.AddDefaulted_GetRef();
533     Записывает в MonoToFront.InputChannelIndex значение 0
534     Записывает в MonoToFront.Gain значение 1.f
536     Если (bOutputHasFrontLeft)
538       Записывает в MonoToFront.OutputChannelIndex значение InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontLeft)
540     Иначе
542       Записывает в MonoToFront.OutputChannelIndex значение InOutputChannelTypes.Find(EAudioMixerChannel::Type::FrontRight)
547 Возвращает true
```

<a id="sym-755918"></a>

## Audio::FSimpleUpmixer::CreateSimpleUpmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 550 · function

```
TUniquePtr<FSimpleUpmixer> Audio::FSimpleUpmixer::CreateSimpleUpmixer(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

AST · строки 550–580

```
552 Если (InInputChannelTypes.Num() < 1)
554   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid input format channel count (%d). Must be greater than zero", InInputChannelTypes.Num())
555   Возвращает TUniquePtr<FSimpleUpmixer>(nullptr)
558 Если (InOutputChannelTypes.Num() < 1)
560   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid output format channel count (%d). Must be greater than zero", InOutputChannelTypes.Num())
561   Возвращает TUniquePtr<FSimpleUpmixer>(nullptr)
564 Если (InNumFramesPerCall < 1)
566   Вызывает UE_LOGF(LogSynthesis, Error, "Invalid num frames per call (%d). Must be greater than zero", InNumFramesPerCall)
567   Возвращает TUniquePtr<FSimpleUpmixer>(nullptr)
570 Объявляет — TArray<FChannelMixEntry> ChannelMixEntries;
572 Объявляет — bool bSuccess = GetSimpleUpmixerStaticMixEntries(InInputChannelTypes, InOutputChannelTypes, ChannelMixEntries);
574 Если (!bSuccess)
576   Возвращает TUniquePtr<FSimpleUpmixer>(nullptr)
579 Возвращает TUniquePtr<FSimpleUpmixer>(new FSimpleUpmixer(InInputChannelTypes, InOutputChannelTypes, ChannelMixEntries, InNumFramesPerCall))
```

<a id="sym-755919"></a>

## Audio::FSimpleUpmixer::FSimpleUpmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 582 · function

```
Audio::FSimpleUpmixer::FSimpleUpmixer(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

AST · строки 582–601

```
583 Инициализирует — : FBaseChannelFormatConverter({InInputChannelTypes.Num()}, {InOutputChannelTypes.Num()}, InMixEntries, InNumFramesPerCall) , InputChannelTypes(InInputChannelTypes) , OutputChannelTypes(InOutputChannelTypes)
588 Вызывает InitFrontChannelIndices(FrontChannelIndices)
591 Перебор — for (int32 FrontChannelIndex : FrontChannelIndices)
593   Объявляет — TArray<int32>& RearChannelIndices = PairedRearChannelIndices.Add(FrontChannelIndex);
595   Вызывает InitPairedRearChannelIndices(FrontChannelIndex, false /* bFlipped */, RearChannelIndices)
597   Объявляет — TArray<int32>& FlippedRearChannelIndices = PairedFlippedRearChannelIndices.Add(FrontChannelIndex);
599   Вызывает InitPairedRearChannelIndices(FrontChannelIndex, true /* bFlipped */, FlippedRearChannelIndices)
```

<a id="sym-755920"></a>

## Audio::FSimpleUpmixer::UpdateOutputGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 603 · function

```
void Audio::FSimpleUpmixer::UpdateOutputGain(bool bFadeToGain)
```

AST · строки 603–648

```
606 Объявляет — int32 NumRearChannelBleed = 0;
607 Объявляет — float SumRearChannelBleed = 0.f;
609 Перебор — for (int32 InputChannelIndex : FrontChannelIndices)
611   Объявляет — const TArray<int32>& RearChannelIndices = GetPairedRearChannelIndices(InputChannelIndex);
613   Перебор — for (int32 RearChannelIndex : RearChannelIndices)
615     Записывает в SumRearChannelBleed значение FMath::Abs(GetTargetMixGain(InputChannelIndex, RearChannelIndex))
616     Операция — NumRearChannelBleed++
620 Если (0 == NumRearChannelBleed)
622   Вызывает SetOutputGain(1.f, bFadeToGain)
624 Иначе
626   Объявляет — float AverageRearGain = SumRearChannelBleed / 2.f;
627   Объявляет — float OutputGain = 1.f;
629   Если (bDoRearChannelFlip)
633     Записывает в OutputGain значение 1.f / FMath::Sqrt(1.f + (0.707f * 0.707f * AverageRearGain * AverageRearGain))
635   Иначе
640     Записывает в OutputGain значение 1.f / FMath::Max(1.f, (1.f + 0.707f * AverageRearGain))
644   Записывает в OutputGain значение FMath::Min(1.f, OutputGain)
646   Вызывает SetOutputGain(OutputGain, bFadeToGain)
```

<a id="sym-755921"></a>

## Audio::FSimpleUpmixer::InitFrontChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 650 · function

```
void Audio::FSimpleUpmixer::InitFrontChannelIndices(TArray<int32> & OutFrontChannelIndices) const
```

AST · строки 650–663

```
652 Объявляет — using namespace SubmixChannelFormatConverterPrivate;
654 Вызывает OutFrontChannelIndices.Reset()
656 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InputChannelTypes.Num(); ChannelIndex++)
658   Если (FrontChannels.Contains(InputChannelTypes[ChannelIndex]))
660     Вызывает OutFrontChannelIndices.Add(ChannelIndex)
```

<a id="sym-755922"></a>

## Audio::FSimpleUpmixer::InitPairedRearChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 665 · function

```
void Audio::FSimpleUpmixer::InitPairedRearChannelIndices(int32 InInputChannelIndex,bool bInFlipped,TArray<int32> & OutRearChannelIndices) const
```

AST · строки 665–687

```
667 Объявляет — using namespace SubmixChannelFormatConverterPrivate;
669 Вызывает OutRearChannelIndices.Reset()
671 Объявляет — EAudioMixerChannel::Type InputChannelType = InputChannelTypes[InInputChannelIndex];
673 Объявляет — const TMap<EAudioMixerChannel::Type, TArray<EAudioMixerChannel::Type>>& ChannelTypeMap = bInFlipped ? PairedFlippedRearChannelTypes : PairedRearChannelTypes;
675 Если (ChannelTypeMap.Contains(InputChannelType))
677   Объявляет — const TArray<EAudioMixerChannel::Type>& PairedChannelTypes = ChannelTypeMap[InputChannelType];
679   Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < OutputChannelTypes.Num(); OutputChannelIndex++)
681     Если (PairedChannelTypes.Contains(OutputChannelTypes[OutputChannelIndex]))
683       Вызывает OutRearChannelIndices.Add(OutputChannelIndex)
```

<a id="sym-755923"></a>

## Audio::FSimpleUpmixer::GetPairedRearChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.cpp, строка 689 · function

```
const TArray<int32> & Audio::FSimpleUpmixer::GetPairedRearChannelIndices(int32 InInputChannelIndex) const
```

Границы Ctags · строки 689–709

```
691 Объявляет — static const TArray<int32> EmptyArray;
693 Если (bDoRearChannelFlip)
695   Если (const TArray<int32>* RearIndices = PairedFlippedRearChannelIndices.Find(InInputChannelIndex))
697     Возвращает *RearIndices
700 Иначе
702   Если (const TArray<int32>* RearIndices = PairedRearChannelIndices.Find(InInputChannelIndex))
704     Возвращает *RearIndices
708 Возвращает EmptyArray
```

<a id="sym-755924"></a>

## Audio::GetSubmixChannelOrderForNumChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 17 · prototype

```
bool Audio::GetSubmixChannelOrderForNumChannels(int32 InNumChannels,TArray<EAudioMixerChannel::Type> & OutChannelOrder)
```

[Разбор связанной реализации](symbols-0756.md#sym-755906)

Комментарий исходника

```
Returns the defualt channeel order for a given number of submix channels.

@param InNumChannels - The number of channels in the submix.
@param OutChannelOrder - An array of channel types denoting the channel order.

@return True on success, false on error.
```

<a id="sym-755925"></a>

## Audio::FAC3DownmixerFactory::GetAC3DownmixEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 34 · prototype

```
bool Audio::FAC3DownmixerFactory::GetAC3DownmixEntries(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArray<FChannelMixEntry> & OutMixEntries)
```

[Разбор связанной реализации](symbols-0756.md#sym-755907)

Комментарий исходника

```
Populate an array of mix entries to go from an input format to an output format using AC3 conforming gains. 

@param InInputFormat - The format of the input audio.
@param InOutputFormat - The desired output audio format.
@param OutMixEntries - An array of channel mix entries. 

@return True on success, false on failure.
```

<a id="sym-755926"></a>

## Audio::FAC3DownmixerFactory::CreateAC3Downmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 45 · prototype

```
TUniquePtr<FBaseChannelFormatConverter> Audio::FAC3DownmixerFactory::CreateAC3Downmixer(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-0756.md#sym-755908)

Комментарий исходника

```
Creates an FBaseChannelFormatConverter using AC3 downmixing weights
to convert the InInputFormat to the InOutputFormat.

@param InInputFormat - The format of the input audio.
@param InOutputFormat - The desired output audio format.
@param InNumFramesPerCall - The number of frames used for each call to ProcessAudio.

@return A TUniquePtr to a FBaseChannelFormatConverter.
```

<a id="sym-755927"></a>

## Audio::FSimpleRouter::~FSimpleRouter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 55 · prototype

```
Audio::FSimpleRouter::~FSimpleRouter()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755928"></a>

## Audio::FSimpleRouter::GetInputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 58 · prototype

```
const FInputFormat & Audio::FSimpleRouter::GetInputFormat() const
```

Комментарий исходника

```
Return the input format handled by this converter.
```

<a id="sym-755929"></a>

## Audio::FSimpleRouter::GetOutputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 61 · prototype

```
const FOutputFormat & Audio::FSimpleRouter::GetOutputFormat() const
```

Комментарий исходника

```
Return the output format handled by this converter.
```

<a id="sym-755930"></a>

## Audio::FSimpleRouter::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 72 · prototype

```
void Audio::FSimpleRouter::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

[Разбор связанной реализации](symbols-0756.md#sym-755911)

Комментарий исходника

```
Converter the audio format from the FInputFormat to the FOutputFormat. 

The input buffer array must have the same number of channels as the
FInputFormat return from GetInputFormat().  Each buffer within that 
array must have the same number of samples.

@param InInputBuffers - An array of input audio buffers.
@param OutOutputBuffers - An array of buffers where output audio is stored.
```

<a id="sym-755931"></a>

## Audio::FSimpleRouter::CreateSimpleRouter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 85 · prototype

```
TUniquePtr<FSimpleRouter> Audio::FSimpleRouter::CreateSimpleRouter(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-0756.md#sym-755912)

Комментарий исходника

```
Create a simple router.

The simple router copies input data to output data if the channel 
types match for the input and output channel types.

@param InInputChannelTypes - Array denoting input channel type order.
@param InOutputChannelTypes - Array denoting input channel type order.
@param InNumFramesPerCall - Number of frames used for each call to ProcessAudio.

@return A valid TUniquePtr<FSimpleRouter> on success. An invalid pointer on failure.
```

<a id="sym-755932"></a>

## Audio::FSimpleRouter::FSimpleRouter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 89 · prototype

```
Audio::FSimpleRouter::FSimpleRouter(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-0756.md#sym-755913)

<a id="sym-755933"></a>

## Audio::FSimpleUpmixer::~FSimpleUpmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 115 · prototype

```
Audio::FSimpleUpmixer::~FSimpleUpmixer()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-755934"></a>

## Audio::FSimpleUpmixer::SetRearChannelBleed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 124 · prototype

```
void Audio::FSimpleUpmixer::SetRearChannelBleed(float InGain,bool bFadeToGain=true)
```

[Разбор связанной реализации](symbols-0756.md#sym-755914)

Комментарий исходника

```
Sets amount of mixing from front channels to paired rear channels.

@param InGain - Scalar gain to apply front channels when adding them to rear channels. 
@param bFadeToGain - If true, gain values are linearly faded over 
                     the duration of a single buffer. If false,
                     gain values are applied immediately.
```

<a id="sym-755935"></a>

## Audio::FSimpleUpmixer::SetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 134 · prototype

```
void Audio::FSimpleUpmixer::SetRearChannelFlip(bool bInDoRearChannelFlip,bool bFadeFlip=true)
```

[Разбор связанной реализации](symbols-0756.md#sym-755915)

Комментарий исходника

```
Set whether left and right rear channels should be swapped.

@param bInDoRearChannelFlip - If true, front left is paired with rear right and vice-a-versa. 
                       		 If false, front left is paired with rear left and vice-a-versa.
@param bFadeToGain - If true, gain values are linearly faded over 
                     the duration of a single buffer. If false,
                     gain values are applied immediately.
```

<a id="sym-755936"></a>

## Audio::FSimpleUpmixer::GetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 137 · prototype

```
bool Audio::FSimpleUpmixer::GetRearChannelFlip() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755916)

Комментарий исходника

```
Returns whether the rear channel is flipped.
```

<a id="sym-755937"></a>

## Audio::FSimpleUpmixer::GetSimpleUpmixerStaticMixEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 149 · prototype

```
bool Audio::FSimpleUpmixer::GetSimpleUpmixerStaticMixEntries(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,TArray<FChannelMixEntry> & OutEntries)
```

[Разбор связанной реализации](symbols-0756.md#sym-755917)

Комментарий исходника

```
Gets the unchanging mix entries for the simple upmixer.  

These mix entries are generally unchanged during the lifetime of a simple upmixer.

@param InInputChannelTypes - An array of channels describing the input channel order.
@param InOutputChannelTypes - An array of channels describing the output channel order. 
@param OutEntries - An array of channel mix entries. 

@return True on success, false on failure.
```

<a id="sym-755938"></a>

## Audio::FSimpleUpmixer::CreateSimpleUpmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 158 · prototype

```
TUniquePtr<FSimpleUpmixer> Audio::FSimpleUpmixer::CreateSimpleUpmixer(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-0756.md#sym-755918)

Комментарий исходника

```
Creates an FSimpleUpmixer. 


@param InInputChannelTypes - An array of channels describing the input channel order.
@param InOutputChannelTypes - An array of channels describing the output channel order. 
@param InNumFramesPerCall - The number of frames used for each call to ProcessAudio.
```

<a id="sym-755939"></a>

## Audio::FSimpleUpmixer::FSimpleUpmixer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 162 · prototype

```
Audio::FSimpleUpmixer::FSimpleUpmixer(const TArray<EAudioMixerChannel::Type> & InInputChannelTypes,const TArray<EAudioMixerChannel::Type> & InOutputChannelTypes,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-0756.md#sym-755919)

<a id="sym-755940"></a>

## Audio::FSimpleUpmixer::UpdateOutputGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 166 · prototype

```
void Audio::FSimpleUpmixer::UpdateOutputGain(bool bFadeToGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755920)

<a id="sym-755941"></a>

## Audio::FSimpleUpmixer::InitFrontChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 168 · prototype

```
void Audio::FSimpleUpmixer::InitFrontChannelIndices(TArray<int32> & OutFrontChannelIndices) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755921)

<a id="sym-755942"></a>

## Audio::FSimpleUpmixer::InitPairedRearChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 171 · prototype

```
void Audio::FSimpleUpmixer::InitPairedRearChannelIndices(int32 InInputChannelIndex,bool bInFlipped,TArray<int32> & OutRearChannelIndices) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755922)

Комментарий исходника

```
Returns the channels associated with a rear channel indices.
```

<a id="sym-755943"></a>

## Audio::FSimpleUpmixer::GetPairedRearChannelIndices

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixChannelFormatConverter.h, строка 173 · prototype

```
const TArray<int32> & Audio::FSimpleUpmixer::GetPairedRearChannelIndices(int32 InInputChannelIndex) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755923)

<a id="sym-755944"></a>

## FSubmixEffectConvolutionReverbSettings::FSubmixEffectConvolutionReverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 12 · function

```
FSubmixEffectConvolutionReverbSettings::FSubmixEffectConvolutionReverbSettings()
```

AST · строки 12–26

```
13 Инициализирует — : NormalizationVolumeDb(-24.f) , WetVolumeDb(0.f) , DryVolumeDb(-96.f) , bBypass(false) , bMixInputChannelFormatToImpulseResponseFormat(true) , bMixReverbOutputToOutputChannelFormat(true) , SurroundRearChannelBleedDb(-60.f) , bInvertRearChannelBleedPhase(false) , bSurroundRearChannelFlip(false) , SurroundRearChannelBleedAmount_DEPRECATED(0.0f) , ImpulseResponse_DEPRECATED(nullptr) , AllowHardwareAcceleration_DEPRECATED(true)
25 Пустое тело функции.
```

<a id="sym-755945"></a>

## FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 28 · function

```
FSubmixEffectConvolutionReverb::FSubmixEffectConvolutionReverb(const USubmixEffectConvolutionReverbPreset * InPreset)
```

AST · строки 28–37

```
29 Инициализирует — : Reverb(MakeShared<Audio::FEffectConvolutionReverb, ESPMode::ThreadSafe>())
31 Вызывает UpdateConvolutionReverb(InPreset)
33 Если (nullptr != InPreset)
35   Вызывает SetConvolutionReverbParameters(InPreset->GetSettings())
```

<a id="sym-755946"></a>

## FSubmixEffectConvolutionReverb::~FSubmixEffectConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 39 · function

```
FSubmixEffectConvolutionReverb::~FSubmixEffectConvolutionReverb()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-755947"></a>

## FSubmixEffectConvolutionReverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 43 · function

```
void FSubmixEffectConvolutionReverb::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 43–51

```
45 Объявляет — using namespace Audio;
47 Вызывает Reverb->SetSampleRate(InitData.SampleRate)
49 Вызывает Reverb->UpdateVersion()
50 Вызывает Reverb->Init()
```

<a id="sym-755948"></a>

## FSubmixEffectConvolutionReverb::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 53 · function

```
void FSubmixEffectConvolutionReverb::OnPresetChanged()
```

AST · строки 53–63

```
55 Объявляет — USubmixEffectConvolutionReverbPreset* ConvolutionPreset = CastChecked<USubmixEffectConvolutionReverbPreset>(Preset);
56 Объявляет — FSubmixEffectConvolutionReverbSettings Settings = ConvolutionPreset->GetSettings();
56 Операция — ;
62 Вызывает SetConvolutionReverbParameters(Settings)
```

<a id="sym-755949"></a>

## FSubmixEffectConvolutionReverb::SetConvolutionReverbParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 65 · function

```
void FSubmixEffectConvolutionReverb::SetConvolutionReverbParameters(const FSubmixEffectConvolutionReverbSettings & InSettings)
```

AST · строки 65–86

```
67 Объявляет — Audio::FConvolutionReverbSettings ReverbSettings;
69 Объявляет — float NewRearChannelBleed = Audio::ConvertToLinear(InSettings.SurroundRearChannelBleedDb);
71 Если (InSettings.bInvertRearChannelBleedPhase)
73   Обновляет NewRearChannelBleed операцией *= с -1.f
76 Записывает в ReverbSettings.RearChannelBleed значение NewRearChannelBleed
78 Записывает в ReverbSettings.NormalizationVolume значение Audio::ConvertToLinear(InSettings.NormalizationVolumeDb)
79 Записывает в ReverbSettings.bRearChannelFlip значение InSettings.bSurroundRearChannelFlip
81 Записывает в WetVolume значение Audio::ConvertToLinear(InSettings.WetVolumeDb)
82 Записывает в DryVolume значение Audio::ConvertToLinear(InSettings.DryVolumeDb)
84 Вызывает Reverb->SetSettings(ReverbSettings)
85 Вызывает Reverb->SetBypass(InSettings.bBypass)
```

<a id="sym-755950"></a>

## FSubmixEffectConvolutionReverb::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 88 · function

```
void FSubmixEffectConvolutionReverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 88–109

```
90 Объявляет — using namespace Audio;
92 Вызывает check(nullptr != InData.AudioBuffer)
93 Вызывает check(nullptr != OutData.AudioBuffer)
94 Вызывает check(InData.NumChannels != 0)
96 Вызывает Reverb->UpdateChannelCount(InData.NumChannels, OutData.NumChannels)
98 Вызывает Reverb->ProcessAudio(InData.NumChannels, InData.AudioBuffer->GetData(), OutData.NumChannels, OutData.AudioBuffer->GetData(), InData.NumFrames)
101 Если (FMath::IsNearlyEqual(WetVolume, 1.f) == false)
103   Вызывает Audio::ArrayMultiplyByConstantInPlace(*OutData.AudioBuffer, WetVolume)
105 Если (DryVolume > KINDA_SMALL_NUMBER)
107   Вызывает Audio::ArrayMixIn(*InData.AudioBuffer, *OutData.AudioBuffer, DryVolume)
```

<a id="sym-755951"></a>

## FSubmixEffectConvolutionReverb::UpdateConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 111 · function

```
AudioConvReverbIntrinsics::FVersionData FSubmixEffectConvolutionReverb::UpdateConvolutionReverb(const USubmixEffectConvolutionReverbPreset * InPreset)
```

AST · строки 111–155

```
113 Объявляет — using namespace Audio;
117 Объявляет — FConvolutionReverbInitData InitData = FConvolutionReverbInitData();
119 Если (nullptr != InPreset)
121   Если (InPreset->ImpulseResponse)
123     Объявляет — UAudioImpulseResponse* IR = InPreset->ImpulseResponse;
125     Записывает в InitData.Samples значение IR->ImpulseResponse
126     Записывает в InitData.AlgorithmSettings.NumImpulseResponses значение IR->NumChannels
127     Записывает в InitData.ImpulseSampleRate значение IR->SampleRate
128     Записывает в InitData.bIsImpulseTrueStereo значение IR->bTrueStereo && (IR->NumChannels % 2 == 0)
129     Записывает в InitData.NormalizationVolume значение ConvertToLinear(IR->NormalizationVolumeDb)
132   Выбор ветви — switch (InPreset->BlockSize)
134     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize256
135       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 256
136       Выходит из ближайшего цикла или switch — break;
138     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize512
139       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 512
140       Выходит из ближайшего цикла или switch — break;
142     Ветка ESubmixEffectConvolutionReverbBlockSize::BlockSize1024
143     Ветка default
144       Записывает в InitData.AlgorithmSettings.BlockNumSamples значение 1024
145       Выходит из ближайшего цикла или switch — break;
148   Записывает в InitData.AlgorithmSettings.bEnableHardwareAcceleration значение InPreset->bEnableHardwareAcceleration
149   Записывает в InitData.bMixInputChannelFormatToImpulseResponseFormat значение InPreset->Settings.bMixInputChannelFormatToImpulseResponseFormat
150   Записывает в InitData.bMixReverbOutputToOutputChannelFormat значение InPreset->Settings.bMixReverbOutputToOutputChannelFormat
153 Вызывает Reverb->SetInitData(InitData)
154 Возвращает Reverb->UpdateVersion()
```

<a id="sym-755952"></a>

## FSubmixEffectConvolutionReverb::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 157 · function

```
void FSubmixEffectConvolutionReverb::RebuildConvolutionReverb()
```

Передаёт управление Reverb->BuildReverb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Reverb->BuildReverb()
```

<a id="sym-755953"></a>

## USubmixEffectConvolutionReverbPreset::USubmixEffectConvolutionReverbPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 166 · function

```
USubmixEffectConvolutionReverbPreset::USubmixEffectConvolutionReverbPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 166–171

```
167 Инициализирует — : Super(ObjectInitializer) , ImpulseResponse(nullptr) , BlockSize(ESubmixEffectConvolutionReverbBlockSize::BlockSize1024) , bEnableHardwareAcceleration(true)
171 Пустое тело функции.
```

<a id="sym-755954"></a>

## USubmixEffectConvolutionReverbPreset::CanFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 173 · function

```
bool USubmixEffectConvolutionReverbPreset::CanFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-755955"></a>

## USubmixEffectConvolutionReverbPreset::HasAssetActions

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 178 · function

```
bool USubmixEffectConvolutionReverbPreset::HasAssetActions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–181

```
180 Возвращает true
```

<a id="sym-755956"></a>

## USubmixEffectConvolutionReverbPreset::GetAssetActionName

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 183 · function

```
FText USubmixEffectConvolutionReverbPreset::GetAssetActionName() const
```

AST · строки 183–186

```
185 Возвращает FText::FromString(TEXT("SubmixEffectConvolutionReverb"))
```

<a id="sym-755957"></a>

## USubmixEffectConvolutionReverbPreset::GetSupportedClass

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 188 · function

```
UClass * USubmixEffectConvolutionReverbPreset::GetSupportedClass() const
```

Возвращает результат USubmixEffectConvolutionReverbPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает USubmixEffectConvolutionReverbPreset::StaticClass()
```

<a id="sym-755958"></a>

## USubmixEffectConvolutionReverbPreset::CreateNewEffect

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 193 · function

```
FSoundEffectBase * USubmixEffectConvolutionReverbPreset::CreateNewEffect() const
```

AST · строки 193–199

```
198 Возвращает new FSubmixEffectConvolutionReverb(this)
```

<a id="sym-755959"></a>

## USubmixEffectConvolutionReverbPreset::CreateNewPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 201 · function

```
USoundEffectPreset * USubmixEffectConvolutionReverbPreset::CreateNewPreset(UObject * InParent,FName Name,EObjectFlags Flags) const
```

AST · строки 201–206

```
203 Объявляет — USoundEffectPreset* NewPreset = NewObject<USubmixEffectConvolutionReverbPreset>(InParent, GetSupportedClass(), Name, Flags);
204 Вызывает NewPreset->Init()
205 Возвращает NewPreset
```

<a id="sym-755960"></a>

## USubmixEffectConvolutionReverbPreset::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 208 · function

```
void USubmixEffectConvolutionReverbPreset::Init()
```

AST · строки 208–212

```
210 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
211 Записывает в SettingsCopy значение Settings
```

<a id="sym-755961"></a>

## USubmixEffectConvolutionReverbPreset::UpdateSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 214 · function

```
void USubmixEffectConvolutionReverbPreset::UpdateSettings()
```

AST · строки 214–224

```
218 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
219 Записывает в SettingsCopy значение Settings
223 Вызывает Update()
```

<a id="sym-755962"></a>

## USubmixEffectConvolutionReverbPreset::GetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 226 · function

```
FSubmixEffectConvolutionReverbSettings USubmixEffectConvolutionReverbPreset::GetSettings() const
```

AST · строки 226–230

```
228 Объявляет — FScopeLock ScopeLock(&SettingsCritSect);
229 Возвращает SettingsCopy
```

<a id="sym-755963"></a>

## USubmixEffectConvolutionReverbPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 232 · function

```
void USubmixEffectConvolutionReverbPreset::SetSettings(const FSubmixEffectConvolutionReverbSettings & InSettings)
```

AST · строки 232–242

```
234 Записывает в Settings значение InSettings
236 Если (nullptr != ImpulseResponse)
238   Вызывает SetImpulseResponseSettings(ImpulseResponse)
241 Вызывает UpdateSettings()
```

<a id="sym-755964"></a>

## USubmixEffectConvolutionReverbPreset::SetImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 244 · function

```
void USubmixEffectConvolutionReverbPreset::SetImpulseResponse(UAudioImpulseResponse * InImpulseResponse)
```

AST · строки 244–249

```
246 Записывает в ImpulseResponse значение InImpulseResponse
247 Вызывает SetImpulseResponseSettings(InImpulseResponse)
248 Вызывает RebuildConvolutionReverb()
```

<a id="sym-755965"></a>

## USubmixEffectConvolutionReverbPreset::RebuildConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 251 · function

```
void USubmixEffectConvolutionReverbPreset::RebuildConvolutionReverb()
```

AST · строки 251–270

```
253 Объявляет — using namespace AudioConvReverbIntrinsics;
254 Операция — using FEffectWeakPtr = TWeakPtr<FSoundEffectBase, ESPMode::ThreadSafe>;
255 Операция — using FEffectSharedPtr = TSharedPtr<FSoundEffectBase, ESPMode::ThreadSafe>;
256 Операция — using FSubmixEffectConvSharedPtr = TSharedPtr<FSubmixEffectConvolutionReverb, ESPMode::ThreadSafe>;
259 Перебор — for (FEffectWeakPtr& InstanceWeakPtr : Instances)
261   Объявляет — FEffectSharedPtr InstanceSharedPtr = InstanceWeakPtr.Pin();
262   Если (InstanceSharedPtr.IsValid())
264     Объявляет — FSubmixEffectConvSharedPtr ConvEffectSharedPtr = StaticCastSharedPtr<FSubmixEffectConvolutionReverb>(InstanceSharedPtr);
266     Объявляет — FVersionData VersionData = ConvEffectSharedPtr->UpdateConvolutionReverb(this);
267     Вызывает ConvEffectSharedPtr->RebuildConvolutionReverb()
```

<a id="sym-755966"></a>

## USubmixEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 273 · function

```
void USubmixEffectConvolutionReverbPreset::BindToImpulseResponseObjectChange()
```

AST · строки 273–286

```
275 Если (nullptr != ImpulseResponse)
277   Если (!DelegateHandles.Contains(ImpulseResponse))
279     Объявляет — FDelegateHandle Handle = ImpulseResponse->OnObjectPropertyChanged.AddUObject(this, &USubmixEffectConvolutionReverbPreset::PostEditChangeImpulseProperty);
280     Если (Handle.IsValid())
282       Вызывает DelegateHandles.Add(ImpulseResponse, Handle)
```

<a id="sym-755967"></a>

## USubmixEffectConvolutionReverbPreset::PreEditChange

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 288 · function

```
void USubmixEffectConvolutionReverbPreset::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 288–318

```
290 Вызывает Super::PreEditChange(PropertyAboutToChange)
292 Если (nullptr == PropertyAboutToChange)
294   Завершает вызов без значения
297 Объявляет — const FName ImpulseResponseFName = GET_MEMBER_NAME_CHECKED(USubmixEffectConvolutionReverbPreset, ImpulseResponse);
299 Если (PropertyAboutToChange->GetFName() == ImpulseResponseFName)
301   Если (nullptr == ImpulseResponse)
303     Завершает вызов без значения
306   Если (DelegateHandles.Contains(ImpulseResponse))
308     Объявляет — FDelegateHandle DelegateHandle = DelegateHandles[ImpulseResponse];
310     Если (DelegateHandle.IsValid())
312       Вызывает ImpulseResponse->OnObjectPropertyChanged.Remove(DelegateHandle)
315     Вызывает DelegateHandles.Remove(ImpulseResponse)
```

<a id="sym-755968"></a>

## USubmixEffectConvolutionReverbPreset::PostEditChangeProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 322 · function

```
void USubmixEffectConvolutionReverbPreset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 322–363

```
324 Объявляет — const FName ImpulseResponseFName = GET_MEMBER_NAME_CHECKED(USubmixEffectConvolutionReverbPreset, ImpulseResponse);
328 Объявляет — const TArray<FName> ConvolutionReverbProperties( { ImpulseResponseFName, GET_MEMBER_NAME_CHECKED(USubmixEffectConvolutionReverbPreset, bEnableHardwareAcceleration), GET_MEMBER_NAME_CHECKED(USubmixEffectConvolutionReverbPreset, BlockSize), GET_MEMBER_NAME_CHECKED(FSubmixEffectConvolutionReverbSettings, bMixInputChannelFormatToImpulseResponseFormat), GET_MEMBER_NAME_CHECKED(FSubmixEffectConvolutionReverbSettings, bMixReverbOutputToOutputChannelFormat), } );
338 Если (!HasAnyFlags(RF_ClassDefaultObject))
340   Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
342     Объявляет — const FName& Name = PropertyThatChanged->GetFName();
345     Если (Name == ImpulseResponseFName)
347       Вызывает BindToImpulseResponseObjectChange()
349       Если (nullptr != ImpulseResponse)
351         Вызывает SetImpulseResponseSettings(ImpulseResponse)
355     Если (ConvolutionReverbProperties.Contains(Name))
357       Вызывает RebuildConvolutionReverb()
362 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-755969"></a>

## USubmixEffectConvolutionReverbPreset::PostEditChangeImpulseProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 365 · function

```
void USubmixEffectConvolutionReverbPreset::PostEditChangeImpulseProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 365–390

```
367 Объявляет — const FName NormalizationVolumeFName = GET_MEMBER_NAME_CHECKED(UAudioImpulseResponse, NormalizationVolumeDb);
368 Объявляет — const FName TrueStereoFName = GET_MEMBER_NAME_CHECKED(UAudioImpulseResponse, bTrueStereo);
370 Если (!HasAnyFlags(RF_ClassDefaultObject))
372   Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
374     Объявляет — const FName& Name = PropertyThatChanged->GetFName();
376     Если (Name == NormalizationVolumeFName)
378       Если (nullptr != ImpulseResponse)
380         Записывает в Settings.NormalizationVolumeDb значение ImpulseResponse->NormalizationVolumeDb
381         Вызывает UpdateSettings()
384     Иначе
384       Если (Name == TrueStereoFName)
386         Вызывает RebuildConvolutionReverb()
```

<a id="sym-755970"></a>

## USubmixEffectConvolutionReverbPreset::SetImpulseResponseSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 394 · function

```
void USubmixEffectConvolutionReverbPreset::SetImpulseResponseSettings(UAudioImpulseResponse * InImpulseResponse)
```

AST · строки 394–401

```
396 Если (nullptr != InImpulseResponse)
399   Записывает в Settings.NormalizationVolumeDb значение InImpulseResponse->NormalizationVolumeDb
```

<a id="sym-755971"></a>

## USubmixEffectConvolutionReverbPreset::UpdateDeprecatedProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 403 · function

```
void USubmixEffectConvolutionReverbPreset::UpdateDeprecatedProperties()
```

AST · строки 403–471

```
405 Если (Settings.SurroundRearChannelBleedAmount_DEPRECATED != 0.f)
407   Записывает в Settings.SurroundRearChannelBleedDb значение Audio::ConvertToDecibels(FMath::Abs(Settings.SurroundRearChannelBleedAmount_DEPRECATED))
408   Записывает в Settings.bInvertRearChannelBleedPhase значение Settings.SurroundRearChannelBleedAmount_DEPRECATED < 0.f
410   Записывает в Settings.SurroundRearChannelBleedAmount_DEPRECATED значение 0.f
411   Вызывает Modify()
414 Если (nullptr != Settings.ImpulseResponse_DEPRECATED)
416   Записывает в ImpulseResponse значение Settings.ImpulseResponse_DEPRECATED
424   Объявляет — int32 NumChannels = Settings.ImpulseResponse_DEPRECATED->NumChannels;
426   Если (NumChannels > 1)
428     Объявляет — const TArray<float>& IRData = Settings.ImpulseResponse_DEPRECATED->IRData_DEPRECATED;
429     Объявляет — int32 NumSamples = IRData.Num();
431     Если (NumSamples > 0)
433       Вызывает ImpulseResponse->ImpulseResponse.Reset()
434       Вызывает ImpulseResponse->ImpulseResponse.AddUninitialized(NumSamples)
436       Объявляет — int32 NumFrames = NumSamples / NumChannels;
438       Объявляет — const float* InputSamples = IRData.GetData();
439       Объявляет — float* OutputSamples = ImpulseResponse->ImpulseResponse.GetData();
441       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
443         Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
445           Записывает в OutputSamples[FrameIndex * NumChannels + ChannelIndex] значение InputSamples[ChannelIndex * NumFrames + FrameIndex]
450   Иначе
453     Записывает в ImpulseResponse->ImpulseResponse значение ImpulseResponse->IRData_DEPRECATED
457   Записывает в Settings.ImpulseResponse_DEPRECATED->IRData_DEPRECATED значение TArray<float>()
459   Записывает в Settings.ImpulseResponse_DEPRECATED значение nullptr
461   Вызывает Modify()
464 Если (!Settings.AllowHardwareAcceleration_DEPRECATED)
466   Записывает в bEnableHardwareAcceleration значение false
468   Записывает в Settings.AllowHardwareAcceleration_DEPRECATED значение true
469   Вызывает Modify()
```

<a id="sym-755972"></a>

## USubmixEffectConvolutionReverbPreset::PostLoad

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectConvolutionReverb.cpp, строка 473 · function

```
void USubmixEffectConvolutionReverbPreset::PostLoad()
```

AST · строки 473–486

```
475 Вызывает Super::PostLoad()
478 Вызывает UpdateDeprecatedProperties()
480 Ветка препроцессора — #if WITH_EDITORONLY_DATA
482   Вызывает BindToImpulseResponseObjectChange()
485 Вызывает SetImpulseResponseSettings(ImpulseResponse)
```

<a id="sym-755973"></a>

## FSubmixEffectDelay::FSubmixEffectDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 10 · function

```
FSubmixEffectDelay::FSubmixEffectDelay()
```

AST · строки 10–16

```
11 Инициализирует — : SampleRate(0.0f) , MaxDelayLineLength(10000.0f) , InterpolationTime(0.0f) , TargetDelayLineLength(5000.0f)
15 Пустое тело функции.
```

<a id="sym-755974"></a>

## FSubmixEffectDelay::~FSubmixEffectDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 18 · function

```
FSubmixEffectDelay::~FSubmixEffectDelay()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-755975"></a>

## FSubmixEffectDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 22 · function

```
void FSubmixEffectDelay::Init(const FSoundEffectSubmixInitData & InData)
```

AST · строки 22–26

```
24 Записывает в SampleRate значение InData.SampleRate
25 Вызывает InterpolationInfo.Init(SampleRate)
```

<a id="sym-755976"></a>

## FSubmixEffectDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 28 · function

```
void FSubmixEffectDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 28–60

```
30 Если (DelayLines.Num() != InData.NumChannels)
32   Вызывает OnNumChannelsChanged(InData.NumChannels)
35 Вызывает UpdateParameters()
38 Объявляет — const float* InBuffer = InData.AudioBuffer->GetData();
39 Объявляет — float* OutBuffer = OutData.AudioBuffer->GetData();
41 Объявляет — Audio::FDelay* DelaysPtr = DelayLines.GetData();
43 Объявляет — int32 NumDelays = DelayLines.Num();
46 Если (!NumDelays)
48   Завершает вызов без значения
51 Цикл — for (int32 OutputBufferIndex = 0; OutputBufferIndex < OutData.AudioBuffer->Num(); OutputBufferIndex += OutData.NumChannels)
53   Цикл — for (int32 DelayIndex = 0; DelayIndex < NumDelays; DelayIndex++)
55     Объявляет — const int32 SampleIndex = OutputBufferIndex + DelayIndex;
56     Записывает в OutBuffer[SampleIndex] значение DelaysPtr[DelayIndex].ProcessAudioSample(InBuffer[SampleIndex])
57     Вызывает DelayLines[DelayIndex].SetDelayMsec(InterpolationInfo.GetNextValue())
```

<a id="sym-755977"></a>

## FSubmixEffectDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 62 · function

```
void FSubmixEffectDelay::OnPresetChanged()
```

AST · строки 62–70

```
64 Вызывает GET_EFFECT_SETTINGS(SubmixEffectDelay)
66 Объявляет — FSubmixEffectDelaySettings NewSettings;
67 Записывает в NewSettings значение Settings
69 Вызывает SetEffectParameters(NewSettings)
```

<a id="sym-755978"></a>

## FSubmixEffectDelay::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 72 · function

```
void FSubmixEffectDelay::SetEffectParameters(const FSubmixEffectDelaySettings & InTapEffectParameters)
```

Передаёт управление Params.SetParams с аргументами InTapEffectParameters. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Params.SetParams(InTapEffectParameters)
```

<a id="sym-755979"></a>

## FSubmixEffectDelay::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 77 · function

```
void FSubmixEffectDelay::SetInterpolationTime(float Time)
```

AST · строки 77–81

```
79 Записывает в InterpolationTime значение Time / 1000.0f
80 Вызывает InterpolationInfo.SetValue(TargetDelayLineLength, InterpolationTime)
```

<a id="sym-755980"></a>

## FSubmixEffectDelay::SetDelayLineLength

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 83 · function

```
void FSubmixEffectDelay::SetDelayLineLength(float Length)
```

AST · строки 83–87

```
85 Записывает в TargetDelayLineLength значение FMath::Clamp(Length, MinLengthDelaySec, MaxDelayLineLength)
86 Вызывает InterpolationInfo.SetValue(TargetDelayLineLength, InterpolationTime)
```

<a id="sym-755981"></a>

## FSubmixEffectDelay::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 89 · function

```
void FSubmixEffectDelay::UpdateParameters()
```

AST · строки 89–113

```
92 Объявляет — FSubmixEffectDelaySettings NewSettings;
94 Если (Params.GetParams(&NewSettings))
96   Объявляет — Audio::FDelay* DelaysPtr = DelayLines.GetData();
98   Объявляет — const float LastLength = MaxDelayLineLength;
100   Записывает в MaxDelayLineLength значение FMath::Max(NewSettings.MaximumDelayLength, MinLengthDelaySec)
101   Записывает в InterpolationTime значение NewSettings.InterpolationTime / 1000.0f
103   Вызывает SetDelayLineLength(NewSettings.DelayLength)
105   Если (MaxDelayLineLength != LastLength)
107     Цикл — for (int32 DelayIndex = 0; DelayIndex < DelayLines.Num(); DelayIndex++)
109       Вызывает DelaysPtr[DelayIndex].Init(SampleRate, MaxDelayLineLength / 1000.0f)
```

<a id="sym-755982"></a>

## FSubmixEffectDelay::OnNumChannelsChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 115 · function

```
void FSubmixEffectDelay::OnNumChannelsChanged(int32 NumChannels)
```

AST · строки 115–132

```
117 Объявляет — const int32 PriorNumDelayLines = DelayLines.Num();
118 Объявляет — int32 NumAdditionalChannels = NumChannels - PriorNumDelayLines;
120 Вызывает DelayLines.SetNum(NumChannels)
123 Если (NumAdditionalChannels > 0)
125   Объявляет — Audio::FDelay* DelayLinesPtr = DelayLines.GetData();
127   Цикл — for (int32 DelayIndex = PriorNumDelayLines; DelayIndex < DelayLines.Num(); DelayIndex++)
129     Вызывает DelayLinesPtr[DelayIndex].Init(SampleRate, MaxDelayLineLength / 1000.0f)
```

<a id="sym-755983"></a>

## USubmixEffectDelayPreset::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 134 · function

```
void USubmixEffectDelayPreset::SetInterpolationTime(float Time)
```

AST · строки 134–143

```
136 Записывает в DynamicSettings.InterpolationTime значение Time
139 Вызывает EffectCommand<FSubmixEffectDelay>([Time](FSubmixEffectDelay& TapDelay) { TapDelay.SetInterpolationTime(Time); })
```

<a id="sym-755984"></a>

## USubmixEffectDelayPreset::SetInterpolationTime::__anona1c0b3aa0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 140 · function

```
USubmixEffectDelayPreset::SetInterpolationTime::__anona1c0b3aa0102(FSubmixEffectDelay& TapDelay)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [Time]
141 Вызывает TapDelay.SetInterpolationTime(Time)
```

<a id="sym-755985"></a>

## USubmixEffectDelayPreset::SetDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 145 · function

```
void USubmixEffectDelayPreset::SetDelay(float Length)
```

AST · строки 145–154

```
147 Записывает в DynamicSettings.DelayLength значение Length
150 Вызывает EffectCommand<FSubmixEffectDelay>([Length](FSubmixEffectDelay& TapDelay) { TapDelay.SetDelayLineLength(Length); })
```

<a id="sym-755986"></a>

## USubmixEffectDelayPreset::SetDelay::__anona1c0b3aa0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 151 · function

```
USubmixEffectDelayPreset::SetDelay::__anona1c0b3aa0202(FSubmixEffectDelay& TapDelay)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [Length]
152 Вызывает TapDelay.SetDelayLineLength(Length)
```

<a id="sym-755987"></a>

## USubmixEffectDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 156 · function

```
void USubmixEffectDelayPreset::OnInit()
```

Выполняет присваивание DynamicSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–160

```
159 Записывает в DynamicSettings значение Settings
```

<a id="sym-755988"></a>

## USubmixEffectDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 162 · function

```
void USubmixEffectDelayPreset::SetSettings(const FSubmixEffectDelaySettings & InSettings)
```

AST · строки 162–170

```
164 Записывает в DynamicSettings значение InSettings
169 Вызывает UpdateSettings(DynamicSettings)
```

<a id="sym-755989"></a>

## USubmixEffectDelayPreset::SetDefaultSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectDelay.cpp, строка 172 · function

```
void USubmixEffectDelayPreset::SetDefaultSettings(const FSubmixEffectDelaySettings & InSettings)
```

AST · строки 172–183

```
174 Записывает в Settings значение InSettings
179 Записывает в DynamicSettings значение Settings
180 Вызывает UpdateSettings(DynamicSettings)
182 Вызывает MarkPackageDirty()
```

<a id="sym-755990"></a>

## FSubmixEffectFilter::FSubmixEffectFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 8 · function

```
FSubmixEffectFilter::FSubmixEffectFilter()
```

AST · строки 8–19

```
9 Инициализирует — : SampleRate(0.0f) , CurrentFilter(nullptr) , FilterAlgorithm(ESubmixFilterAlgorithm::OnePole) , FilterType(ESubmixFilterType::LowPass) , FilterFrequency(0.0f) , FilterFrequencyMod(0.0f) , FilterQ(0.0f) , FilterQMod(0.0f) , NumChannels(0)
18 Пустое тело функции.
```

<a id="sym-755991"></a>

## FSubmixEffectFilter::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 21 · function

```
void FSubmixEffectFilter::Init(const FSoundEffectSubmixInitData & InData)
```

AST · строки 21–29

```
23 Записывает в SampleRate значение InData.SampleRate
24 Записывает в CurrentFilter значение &OnePoleFilter
25 Записывает в NumChannels значение 2
27 Вызывает InitFilter()
```

<a id="sym-755992"></a>

## FSubmixEffectFilter::InitFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 31 · function

```
void FSubmixEffectFilter::InitFilter()
```

AST · строки 31–43

```
33 Вызывает OnePoleFilter.Init(SampleRate, NumChannels)
34 Вызывает StateVariableFilter.Init(SampleRate, NumChannels)
35 Вызывает LadderFilter.Init(SampleRate, NumChannels)
38 Вызывает CurrentFilter->SetFilterType((Audio::EFilter::Type)FilterType)
39 Вызывает CurrentFilter->SetFrequency(FilterFrequency)
40 Вызывает CurrentFilter->SetQ(FilterQ)
41 Вызывает CurrentFilter->SetFrequencyMod(FilterFrequencyMod)
42 Вызывает CurrentFilter->SetQMod(FilterQMod)
```

<a id="sym-755993"></a>

## FSubmixEffectFilter::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 45 · function

```
void FSubmixEffectFilter::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 45–60

```
47 Вызывает CurrentFilter->Update()
49 Если (NumChannels != InData.NumChannels)
51   Записывает в NumChannels значение InData.NumChannels
52   Вызывает InitFilter()
55 Объявляет — float* InAudioBuffer = InData.AudioBuffer->GetData();
56 Объявляет — float* OutAudioBuffer = OutData.AudioBuffer->GetData();
57 Объявляет — const int32 NumSamples = InData.AudioBuffer->Num();
59 Вызывает CurrentFilter->ProcessAudio(InAudioBuffer, NumSamples, OutAudioBuffer)
```

<a id="sym-755994"></a>

## FSubmixEffectFilter::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 62 · function

```
void FSubmixEffectFilter::OnPresetChanged()
```

AST · строки 62–83

```
64 Вызывает GET_EFFECT_SETTINGS(SubmixEffectFilter)
66 Объявляет — FSubmixEffectFilterSettings NewSettings;
67 Записывает в NewSettings значение Settings
69 Если (NewSettings.FilterAlgorithm != FilterAlgorithm)
71   Записывает в FilterFrequency значение NewSettings.FilterFrequency
72   Записывает в FilterType значение NewSettings.FilterType
73   Записывает в FilterQ значение NewSettings.FilterQ
75   Вызывает SetFilterAlgorithm(NewSettings.FilterAlgorithm)
77 Иначе
79   Вызывает SetFilterCutoffFrequency(NewSettings.FilterFrequency)
80   Вызывает SetFilterQ(NewSettings.FilterQ)
81   Вызывает SetFilterType(NewSettings.FilterType)
```

<a id="sym-755995"></a>

## FSubmixEffectFilter::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 85 · function

```
void FSubmixEffectFilter::SetFilterType(ESubmixFilterType InType)
```

AST · строки 85–92

```
87 Если (FilterType != InType)
89   Записывает в FilterType значение InType
90   Вызывает CurrentFilter->SetFilterType((Audio::EFilter::Type)FilterType)
```

<a id="sym-755996"></a>

## FSubmixEffectFilter::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 94 · function

```
void FSubmixEffectFilter::SetFilterAlgorithm(ESubmixFilterAlgorithm InAlgorithm)
```

AST · строки 94–121

```
96 Если (InAlgorithm != FilterAlgorithm)
98   Записывает в FilterAlgorithm значение InAlgorithm
100   Выбор ветви — switch (FilterAlgorithm)
102     Ветка ESubmixFilterAlgorithm::OnePole
103       Записывает в CurrentFilter значение &OnePoleFilter
104       Выходит из ближайшего цикла или switch — break;
106     Ветка ESubmixFilterAlgorithm::StateVariable
107       Записывает в CurrentFilter значение &StateVariableFilter
108       Выходит из ближайшего цикла или switch — break;
110     Ветка ESubmixFilterAlgorithm::Ladder
111       Записывает в CurrentFilter значение &LadderFilter
112       Выходит из ближайшего цикла или switch — break;
115   Вызывает CurrentFilter->SetFilterType((Audio::EFilter::Type)FilterType)
116   Вызывает CurrentFilter->SetFrequency(FilterFrequency)
117   Вызывает CurrentFilter->SetQ(FilterQ)
118   Вызывает CurrentFilter->SetFrequencyMod(FilterFrequencyMod)
119   Вызывает CurrentFilter->SetQMod(FilterQMod)
```

<a id="sym-755997"></a>

## FSubmixEffectFilter::SetFilterCutoffFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 123 · function

```
void FSubmixEffectFilter::SetFilterCutoffFrequency(float InFrequency)
```

AST · строки 123–135

```
126 Объявляет — const float MaxCutoffFrequency = (SampleRate / 2.0f) * 0.99f;
128 Записывает в InFrequency значение FMath::Clamp(InFrequency, 0.0f, MaxCutoffFrequency)
130 Если (!FMath::IsNearlyEqual(InFrequency, FilterFrequency))
132   Записывает в FilterFrequency значение InFrequency
133   Вызывает CurrentFilter->SetFrequency(FilterFrequency)
```

<a id="sym-755998"></a>

## FSubmixEffectFilter::SetFilterCutoffFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 137 · function

```
void FSubmixEffectFilter::SetFilterCutoffFrequencyMod(float InFrequency)
```

AST · строки 137–144

```
139 Если (!FMath::IsNearlyEqual(InFrequency, FilterFrequencyMod))
141   Записывает в FilterFrequencyMod значение InFrequency
142   Вызывает CurrentFilter->SetFrequencyMod(FilterFrequencyMod)
```

<a id="sym-755999"></a>

## FSubmixEffectFilter::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 146 · function

```
void FSubmixEffectFilter::SetFilterQ(float InQ)
```

AST · строки 146–153

```
148 Если (!FMath::IsNearlyEqual(InQ, FilterQ))
150   Записывает в FilterQ значение InQ
151   Вызывает CurrentFilter->SetQ(FilterQ)
```

<a id="sym-756000"></a>

## FSubmixEffectFilter::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 155 · function

```
void FSubmixEffectFilter::SetFilterQMod(float InQ)
```

AST · строки 155–162

```
157 Если (!FMath::IsNearlyEqual(InQ, FilterQMod))
159   Записывает в FilterQMod значение InQ
160   Вызывает CurrentFilter->SetQMod(FilterQMod)
```

