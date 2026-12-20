# Записи 1179001–1180000

[По модулям](README.md) · [Предыдущий том](symbols-1179.md) · [Следующий том](symbols-1181.md)

<a id="sym-1179001"></a>

## IAudioDecoderOverride::WantToOverrideDecoder

Source/Runtime/AudioExtensions/Public/IAudioDecoderOverride.h, строка 19 · prototype

```
bool IAudioDecoderOverride::WantToOverrideDecoder(const FName SoundAssetName)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179002"></a>

## IAudioDecoderOverride::~IAudioDecoderOverride

Source/Runtime/AudioExtensions/Public/IAudioDecoderOverride.h, строка 22 · prototype

```
IAudioDecoderOverride::~IAudioDecoderOverride()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179003"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioEndpoints,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1179004"></a>

## IAudioEndpointSettingsProxy::~IAudioEndpointSettingsProxy

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 45 · prototype

```
IAudioEndpointSettingsProxy::~IAudioEndpointSettingsProxy()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179005"></a>

## UAudioEndpointSettingsBase::GetProxy

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 58 · prototype

```
TUniquePtr<IAudioEndpointSettingsProxy> UAudioEndpointSettingsBase::GetProxy() const
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179006"></a>

## UDummyEndpointSettings::GetProxy

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 72 · prototype

```
TUniquePtr<IAudioEndpointSettingsProxy> UDummyEndpointSettings::GetProxy() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178799)

<a id="sym-1179007"></a>

## IAudioEndpoint::~IAudioEndpoint

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 83 · prototype

```
IAudioEndpoint::~IAudioEndpoint()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179008"></a>

## IAudioEndpoint::PatchNewInput

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 97 · prototype

```
Audio::FPatchInput IAudioEndpoint::PatchNewInput(float ExpectedDurationPerRender,float & OutSampleRate,int32 & OutNumChannels)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178800)

Комментарий исходника

```
Create a new patch point for this endpoint. Please see MultithreadedPatching.h to see how to use the FPatchInput class.
@param [in] ExpectedDurationPerRender The worst-case amount of time expected between render callbacks. This is used to determined how much to allocate for this input.
@param [out] OutSampleRate. The sample rate expected to be pushed to the returned FPatchInput.
                            If you need to resample your input, please see Audio::FResampler.
@param [out] OutNumChannels. The number of channels expected to be pushed to the returned FPatchInput.
                             If you need to downmix or upmix your input, try using the following:
                             TArray<float> MixdownGainsMap;
                             Audio::FMixerDevice::Get2DChannelMap(false, NumInputChannels, NumOutputChannels, false, MixdownGainsMap);
                            	Audio::DownmixBuffer(NumInputChannels, NumOutputChannels, InputAudio, OutputAudio, MixdownGainsMap.GetData());
@returns a new Audio::FPatchInput. The FPatchInput may be disconnected if this endpoint's sample rate or channel count changes, in which case you will need to reconnect by calling this again.
```

<a id="sym-1179009"></a>

## IAudioEndpoint::SetNewSettings

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 104 · prototype

```
void IAudioEndpoint::SetNewSettings(TUniquePtr<IAudioEndpointSettingsProxy> && InNewSettings)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178801)

Комментарий исходника

```
Post new settings for this endpoint.
There is no type safety on this call, so make sure that you are using the correct implementation
of IAudioEndpointSettingsProxy for this implementation of IAudioEndpoint.
```

<a id="sym-1179010"></a>

## IAudioEndpoint::ProcessAudioIfNeccessary

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 109 · prototype

```
void IAudioEndpoint::ProcessAudioIfNeccessary()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178802)

Комментарий исходника

```
If this audio endpoint hasn't spawned a seperate callback thread but requires a callback, this should be executed somewhere.
```

<a id="sym-1179011"></a>

## IAudioEndpoint::IsImplemented

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 114 · prototype

```
bool IAudioEndpoint::IsImplemented()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178803)

Комментарий исходника

```
Whether this endpoint is of an implemented type
```

<a id="sym-1179012"></a>

## IAudioEndpoint::GetSampleRate

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 121 · prototype

```
float IAudioEndpoint::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178804)

Комментарий исходника

```
This should return the sample rate we should be sending to this endpoint. If the sample rate changes, please call DisconnectAllInputs().
```

<a id="sym-1179013"></a>

## IAudioEndpoint::GetNumChannels

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 124 · prototype

```
int32 IAudioEndpoint::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178805)

Комментарий исходника

```
This should return the number of channels we should be sending to this endpoint. If the number of channels changes, please call DisconnectAllInputs.
```

<a id="sym-1179014"></a>

## IAudioEndpoint::EndpointRequiresCallback

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 132 · function

```
bool IAudioEndpoint::EndpointRequiresCallback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1179015"></a>

## IAudioEndpoint::GetDesiredNumFrames

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 133 · function

```
int32 IAudioEndpoint::GetDesiredNumFrames() const
```

AST · строки 133–133

```
133 Возвращает 0
```

<a id="sym-1179016"></a>

## IAudioEndpoint::OnAudioCallback

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 140 · function

```
bool IAudioEndpoint::OnAudioCallback(const TArrayView<const float> & InAudio,const int32 & NumChannels,const IAudioEndpointSettingsProxy * InSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-1179017"></a>

## IAudioEndpoint::PopAudio

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 152 · prototype

```
int32 IAudioEndpoint::PopAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178806)

Комментарий исходника

```
This is used by the IAudioEndpoint implementation to poll buffered audio to process or send to the endpoint.
Note that this is NOT thread safe if EndpointRequiresCallback() is overridden to return true. If that is the case, use an override of OnAudioCallback instead.

@param [in] OutAudio: Pointer to already allocated buffer of floats, at least NumSamples long. This will be filled with interleaved audio based on GetNumChannels().
@param [in] NumSamples: The number of samples to fill OutAudio with.
@returns [out] the number of samples polled from this thing.
```

<a id="sym-1179018"></a>

## IAudioEndpoint::PollSettings

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 160 · prototype

```
void IAudioEndpoint::PollSettings(TFunctionRef<void (const IAudioEndpointSettingsProxy *)> NewSettingsRetrieved)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178807)

Комментарий исходника

```
Use this as a thread safe way to use the current settings posted to this IAudioEndpoint. Locks with IAudioEndpoint::SetSettings.
@param[in] NewSettingsRetrieved lambda used to work with the retrieved settings.
                                This lambda is called immediately and synchronously, but is used
                                to safely scope usage of the IAudioEndpointSettingsProxy pointer.
```

<a id="sym-1179019"></a>

## IAudioEndpoint::DisconnectAllInputs

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 166 · prototype

```
void IAudioEndpoint::DisconnectAllInputs()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178808)

Комментарий исходника

```
Thread safe function to disconnect everything from this endpoint. 
Anything that owns an Audio::FPatchInput will be notified and will have to call PatchNewInput() again to reconnect.
```

<a id="sym-1179020"></a>

## IAudioEndpoint::StartRunningAsyncCallback

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 171 · prototype

```
void IAudioEndpoint::StartRunningAsyncCallback()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178809)

Комментарий исходника

```
If EndpointRequiresCallback() returns true, this can be used to spawn an async thread and begin calling OnAudioCallback.
```

<a id="sym-1179021"></a>

## IAudioEndpoint::StopRunningAsyncCallback

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 172 · prototype

```
void IAudioEndpoint::StopRunningAsyncCallback()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178811)

<a id="sym-1179022"></a>

## IAudioEndpoint::RunCallbackSynchronously

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 177 · prototype

```
void IAudioEndpoint::RunCallbackSynchronously()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178812)

Комментарий исходника

```
If EndpointRequiresCallback() returns true, this can be used to manually run the callback.
```

<a id="sym-1179023"></a>

## IAudioEndpointFactory::~IAudioEndpointFactory

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 205 · prototype

```
IAudioEndpointFactory::~IAudioEndpointFactory()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179024"></a>

## IAudioEndpointFactory::GetEndpointTypeName

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 208 · prototype

```
FName IAudioEndpointFactory::GetEndpointTypeName()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178814)

Комментарий исходника

```
Get the name for the endpoint type that this factory produces.
```

<a id="sym-1179025"></a>

## IAudioEndpointFactory::GetTypeNameForDefaultEndpoint

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 211 · prototype

```
FName IAudioEndpointFactory::GetTypeNameForDefaultEndpoint()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178815)

Комментарий исходника

```
This is a special cased name for endpoint submixes that render directly to the default audio device in Audio::FMixerDevice::OnProcessAudioStream.
```

<a id="sym-1179026"></a>

## IAudioEndpointFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 217 · prototype

```
FName IAudioEndpointFactory::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178816)

Комментарий исходника

```
This is used when calling IModularFeatures::Get().RegisterModularFeature for IAudioEndpointFactory implementations. 
It's not needed if one uses RegisterEndpointType() to register IAudioEndpointFactory implementations.
```

<a id="sym-1179027"></a>

## IAudioEndpointFactory::RegisterEndpointType

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 223 · prototype

```
void IAudioEndpointFactory::RegisterEndpointType(IAudioEndpointFactory * InFactory)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178817)

Комментарий исходника

```
This needs to be called to make a soundfield format usable by the engine.
It can be called from a ISoundfieldFactory subclass' constructor
```

<a id="sym-1179028"></a>

## IAudioEndpointFactory::UnregisterEndpointType

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 229 · prototype

```
void IAudioEndpointFactory::UnregisterEndpointType(IAudioEndpointFactory * InFactory)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178818)

Комментарий исходника

```
This needs to be called it an implementation of ISoundfieldFactory is about to be destroyed.
It can be called from the destructor of an implementation of ISoundfieldFactory.
```

<a id="sym-1179029"></a>

## IAudioEndpointFactory::Get

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 234 · prototype

```
IAudioEndpointFactory * IAudioEndpointFactory::Get(const FName & InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178819)

Комментарий исходника

```
Get a registered endpoint factory by name.
```

<a id="sym-1179030"></a>

## IAudioEndpointFactory::GetAvailableEndpointTypes

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 236 · prototype

```
TArray<FName> IAudioEndpointFactory::GetAvailableEndpointTypes()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178820)

<a id="sym-1179031"></a>

## IAudioEndpointFactory::CreateNewEndpointInstance

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 239 · prototype

```
TUniquePtr<IAudioEndpoint> IAudioEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const IAudioEndpointSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178821)

Комментарий исходника

```
Called for every new endpoint submix created with this factory's endpoint type.
```

<a id="sym-1179032"></a>

## IAudioEndpointFactory::GetCustomSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 244 · prototype

```
UClass * IAudioEndpointFactory::GetCustomSettingsClass() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178822)

Комментарий исходника

```
Should return the StaticClass of this factory's implementation of UAudioEndpointSettingsBase.
```

<a id="sym-1179033"></a>

## IAudioEndpointFactory::GetDefaultSettings

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 249 · prototype

```
const UAudioEndpointSettingsBase * IAudioEndpointFactory::GetDefaultSettings() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178823)

Комментарий исходника

```
return the settings an endpoint should use
```

<a id="sym-1179034"></a>

## IAudioEndpointFactory::GetDummyFactory

Source/Runtime/AudioExtensions/Public/IAudioEndpoint.h, строка 253 · prototype

```
IAudioEndpointFactory * IAudioEndpointFactory::GetDummyFactory()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178824)

<a id="sym-1179035"></a>

## FSpatializationParams::FSpatializationParams

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 109 · function

```
FSpatializationParams::FSpatializationParams()
```

AST · строки 109–123

```
110 Инициализирует — : ListenerPosition(FVector::ZeroVector) , ListenerOrientation(FQuat::Identity) , EmitterPosition(FVector::ZeroVector) , EmitterWorldPosition(FVector::ZeroVector) , EmitterWorldRotation(FQuat::Identity) , LastEmitterWorldRotation(FQuat::Identity) , LeftChannelPosition(FVector::ZeroVector) , RightChannelPosition(FVector::ZeroVector) , Distance(0.0f) , AttenuationDistance(0.0f) , NormalizedOmniRadius(0.0f) , NonSpatializedAmount(0.0f) , AudioClock(0.0)
123 Пустое тело функции.
```

<a id="sym-1179036"></a>

## FAudioPluginInitializationParams::FAudioPluginInitializationParams

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 145 · function

```
FAudioPluginInitializationParams::FAudioPluginInitializationParams()
```

AST · строки 145–151

```
146 Инициализирует — : NumSources(0) , NumOutputChannels(0) , SampleRate(0) , BufferLength(0) , AudioDevicePtr(nullptr)
151 Пустое тело функции.
```

<a id="sym-1179037"></a>

## IAudioPluginFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 206 · function

```
FString IAudioPluginFactory::GetDisplayName()
```

AST · строки 206–210

```
208 Объявляет — static FString DisplayName = FString("Generic Audio Plugin");
209 Возвращает DisplayName
```

<a id="sym-1179038"></a>

## IAudioPluginFactory::SupportsPlatform

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 217 · prototype

```
bool IAudioPluginFactory::SupportsPlatform(const FString & PlatformName)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179039"></a>

## IAudioPluginFactory::IsExternalSend

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 226 · function

```
bool IAudioPluginFactory::IsExternalSend()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–229

```
228 Возвращает false
```

<a id="sym-1179040"></a>

## IAudioPluginFactory::ReturnsToSubmixGraph

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 234 · function

```
bool IAudioPluginFactory::ReturnsToSubmixGraph() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–237

```
236 Возвращает false
```

<a id="sym-1179041"></a>

## IAudioSpatializationFactory::~IAudioSpatializationFactory

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 249 · prototype

```
IAudioSpatializationFactory::~IAudioSpatializationFactory()
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179042"></a>

## IAudioSpatializationFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 252 · function

```
FName IAudioSpatializationFactory::GetModularFeatureName()
```

AST · строки 252–256

```
254 Объявляет — static FName AudioExtFeatureName = FName("AudioSpatializationPlugin");
255 Возвращает AudioExtFeatureName
```

<a id="sym-1179043"></a>

## IAudioSpatializationFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 259 · function

```
FString IAudioSpatializationFactory::GetDisplayName()
```

AST · строки 259–263

```
261 Объявляет — static FString DisplayName = FString("Generic Audio Spatialization Plugin");
262 Возвращает DisplayName
```

<a id="sym-1179044"></a>

## IAudioSpatializationFactory::GetMaxSupportedChannels

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 270 · function

```
int32 IAudioSpatializationFactory::GetMaxSupportedChannels()
```

AST · строки 270–273

```
272 Возвращает 1
```

<a id="sym-1179045"></a>

## IAudioSpatializationFactory::CreateNewSpatializationPlugin

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 278 · prototype

```
TAudioSpatializationPtr IAudioSpatializationFactory::CreateNewSpatializationPlugin(FAudioDevice * OwningDevice)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179046"></a>

## IAudioSpatializationFactory::GetCustomSpatializationSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 283 · function

```
UClass * IAudioSpatializationFactory::GetCustomSpatializationSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 283–286

```
285 Возвращает nullptr
```

<a id="sym-1179047"></a>

## IAudioSpatialization::~IAudioSpatialization

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 302 · prototype

```
IAudioSpatialization::~IAudioSpatialization()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179048"></a>

## IAudioSpatialization::Shutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 308 · function

```
void IAudioSpatialization::Shutdown()
```

AST · строки 308–310

```
309 Пустое тело функции.
```

<a id="sym-1179049"></a>

## IAudioSpatialization::OnDeviceShutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 312 · function

```
void IAudioSpatialization::OnDeviceShutdown(FAudioDevice * AudioDevice)
```

AST · строки 312–314

```
313 Пустое тело функции.
```

<a id="sym-1179050"></a>

## IAudioSpatialization::SetSpatializationParameters

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 317 · function

```
void IAudioSpatialization::SetSpatializationParameters(uint32 SourceId,const FSpatializationParams & Params)
```

AST · строки 317–319

```
318 Пустое тело функции.
```

<a id="sym-1179051"></a>

## IAudioSpatialization::GetSpatializationParameters

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 322 · function

```
void IAudioSpatialization::GetSpatializationParameters(uint32 SourceId,FSpatializationParams & OutParams)
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-1179052"></a>

## IAudioSpatialization::InitializeSpatializationEffect

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 327 · function

```
void IAudioSpatialization::InitializeSpatializationEffect(uint32 BufferLength)
```

AST · строки 327–329

```
328 Пустое тело функции.
```

<a id="sym-1179053"></a>

## IAudioSpatialization::ProcessSpatializationForVoice

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 332 · function

```
void IAudioSpatialization::ProcessSpatializationForVoice(uint32 SourceId,float * InSamples,float * OutSamples,const FVector & Position)
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-1179054"></a>

## IAudioSpatialization::ProcessSpatializationForVoice

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 337 · function

```
void IAudioSpatialization::ProcessSpatializationForVoice(uint32 SourceId,float * InSamples,float * OutSamples)
```

AST · строки 337–339

```
338 Пустое тело функции.
```

<a id="sym-1179055"></a>

## IAudioSpatialization::OnInitSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 342 · function

```
void IAudioSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USpatializationPluginSourceSettingsBase * InSettings)
```

AST · строки 342–344

```
343 Пустое тело функции.
```

<a id="sym-1179056"></a>

## IAudioSpatialization::OnInitSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 346 · function

```
void IAudioSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,const uint32 NumChannels,USpatializationPluginSourceSettingsBase * InSettings)
```

Передаёт управление OnInitSource с аргументами SourceId, AudioComponentUserId, InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает OnInitSource(SourceId, AudioComponentUserId, InSettings)
```

<a id="sym-1179057"></a>

## IAudioSpatialization::OnReleaseSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 352 · function

```
void IAudioSpatialization::OnReleaseSource(const uint32 SourceId)
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-1179058"></a>

## IAudioSpatialization::ProcessAudio

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 357 · function

```
void IAudioSpatialization::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-1179059"></a>

## IAudioSpatialization::OnAllSourcesProcessed

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 362 · function

```
void IAudioSpatialization::OnAllSourcesProcessed()
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-1179060"></a>

## IAudioSpatialization::IsSpatializationEffectInitialized

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 367 · function

```
bool IAudioSpatialization::IsSpatializationEffectInitialized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 367–370

```
369 Возвращает false
```

<a id="sym-1179061"></a>

## IAudioSpatialization::Initialize

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 373 · function

```
void IAudioSpatialization::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 373–375

```
374 Пустое тело функции.
```

<a id="sym-1179062"></a>

## IAudioSpatialization::CreateSpatializationEffect

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 378 · function

```
bool IAudioSpatialization::CreateSpatializationEffect(uint32 SourceId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–381

```
380 Возвращает true
```

<a id="sym-1179063"></a>

## IAudioSpatialization::GetSpatializationEffect

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 384 · function

```
void * IAudioSpatialization::GetSpatializationEffect(uint32 SourceId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 384–387

```
386 Возвращает nullptr
```

<a id="sym-1179064"></a>

## IAudioSourceDataOverrideFactory::~IAudioSourceDataOverrideFactory

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 407 · prototype

```
IAudioSourceDataOverrideFactory::~IAudioSourceDataOverrideFactory()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179065"></a>

## IAudioSourceDataOverrideFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 410 · function

```
FName IAudioSourceDataOverrideFactory::GetModularFeatureName()
```

AST · строки 410–414

```
412 Объявляет — static FName AudioExtFeatureName = FName("AudioSourceDataOverridePlugin");
413 Возвращает AudioExtFeatureName
```

<a id="sym-1179066"></a>

## IAudioSourceDataOverrideFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 417 · function

```
FString IAudioSourceDataOverrideFactory::GetDisplayName()
```

AST · строки 417–421

```
419 Объявляет — static FString DisplayName = FString("Generic Audio Source Data Override Plugin");
420 Возвращает DisplayName
```

<a id="sym-1179067"></a>

## IAudioSourceDataOverrideFactory::GetCustomSourceDataOverrideSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 427 · function

```
UClass * IAudioSourceDataOverrideFactory::GetCustomSourceDataOverrideSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 427–430

```
429 Возвращает nullptr
```

<a id="sym-1179068"></a>

## IAudioSourceDataOverrideFactory::CreateNewSourceDataOverridePlugin

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 435 · prototype

```
TAudioSourceDataOverridePtr IAudioSourceDataOverrideFactory::CreateNewSourceDataOverridePlugin(FAudioDevice * OwningDevice)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179069"></a>

## IAudioSourceDataOverride::~IAudioSourceDataOverride

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 444 · prototype

```
IAudioSourceDataOverride::~IAudioSourceDataOverride()
```

Явное объявление · строки 444–444

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179070"></a>

## IAudioSourceDataOverride::Initialize

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 447 · function

```
void IAudioSourceDataOverride::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 447–449

```
448 Пустое тело функции.
```

<a id="sym-1179071"></a>

## IAudioSourceDataOverride::OnInitSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 452 · function

```
void IAudioSourceDataOverride::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USourceDataOverridePluginSourceSettingsBase * InSettings)
```

AST · строки 452–454

```
453 Пустое тело функции.
```

<a id="sym-1179072"></a>

## IAudioSourceDataOverride::OnReleaseSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 457 · function

```
void IAudioSourceDataOverride::OnReleaseSource(const uint32 SourceId)
```

AST · строки 457–459

```
458 Пустое тело функции.
```

<a id="sym-1179073"></a>

## IAudioSourceDataOverride::GetSourceDataOverrides

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 462 · function

```
void IAudioSourceDataOverride::GetSourceDataOverrides(const uint32 SourceId,const FTransform & InListenerTransform,FWaveInstance * InOutWaveInstance)
```

AST · строки 462–464

```
463 Пустое тело функции.
```

<a id="sym-1179074"></a>

## IAudioSourceDataOverride::OnAllSourcesProcessed

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 467 · function

```
void IAudioSourceDataOverride::OnAllSourcesProcessed()
```

AST · строки 467–469

```
468 Пустое тело функции.
```

<a id="sym-1179075"></a>

## IAudioOcclusionFactory::~IAudioOcclusionFactory

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 487 · prototype

```
IAudioOcclusionFactory::~IAudioOcclusionFactory()
```

Явное объявление · строки 487–487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179076"></a>

## IAudioOcclusionFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 490 · function

```
FName IAudioOcclusionFactory::GetModularFeatureName()
```

AST · строки 490–494

```
492 Объявляет — static FName AudioExtFeatureName = FName("AudioOcclusionPlugin");
493 Возвращает AudioExtFeatureName
```

<a id="sym-1179077"></a>

## IAudioOcclusionFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 497 · function

```
FString IAudioOcclusionFactory::GetDisplayName()
```

AST · строки 497–501

```
499 Объявляет — static FString DisplayName = FString("Generic Audio Occlusion Plugin");
500 Возвращает DisplayName
```

<a id="sym-1179078"></a>

## IAudioOcclusionFactory::CreateNewOcclusionPlugin

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 504 · prototype

```
TAudioOcclusionPtr IAudioOcclusionFactory::CreateNewOcclusionPlugin(FAudioDevice * OwningDevice)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179079"></a>

## IAudioOcclusionFactory::GetCustomOcclusionSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 509 · function

```
UClass * IAudioOcclusionFactory::GetCustomOcclusionSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 509–512

```
511 Возвращает nullptr
```

<a id="sym-1179080"></a>

## IAudioOcclusion::~IAudioOcclusion

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 519 · prototype

```
IAudioOcclusion::~IAudioOcclusion()
```

Явное объявление · строки 519–519

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179081"></a>

## IAudioOcclusion::Initialize

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 522 · function

```
void IAudioOcclusion::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 522–524

```
523 Пустое тело функции.
```

<a id="sym-1179082"></a>

## IAudioOcclusion::Shutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 530 · function

```
void IAudioOcclusion::Shutdown()
```

AST · строки 530–532

```
531 Пустое тело функции.
```

<a id="sym-1179083"></a>

## IAudioOcclusion::OnInitSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 535 · function

```
void IAudioOcclusion::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,const uint32 NumChannels,UOcclusionPluginSourceSettingsBase * InSettings)
```

AST · строки 535–537

```
536 Пустое тело функции.
```

<a id="sym-1179084"></a>

## IAudioOcclusion::OnReleaseSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 540 · function

```
void IAudioOcclusion::OnReleaseSource(const uint32 SourceId)
```

AST · строки 540–542

```
541 Пустое тело функции.
```

<a id="sym-1179085"></a>

## IAudioOcclusion::ProcessAudio

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 545 · function

```
void IAudioOcclusion::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-1179086"></a>

## IAudioModulationFactory::~IAudioModulationFactory

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 558 · prototype

```
IAudioModulationFactory::~IAudioModulationFactory()
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179087"></a>

## IAudioModulationFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 561 · function

```
FName IAudioModulationFactory::GetModularFeatureName()
```

AST · строки 561–565

```
563 Объявляет — static FName AudioExtFeatureName = FName("AudioModulationPlugin");
564 Возвращает AudioExtFeatureName
```

<a id="sym-1179088"></a>

## IAudioModulationFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 567 · prototype

```
const FName & IAudioModulationFactory::GetDisplayName() const
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179089"></a>

## IAudioModulationFactory::CreateNewModulationPlugin

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 569 · prototype

```
TAudioModulationPtr IAudioModulationFactory::CreateNewModulationPlugin(FAudioDevice * OwningDevice)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179090"></a>

## IAudioModulationFactory::GetCustomModulationSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 574 · function

```
UClass * IAudioModulationFactory::GetCustomModulationSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 574–577

```
576 Возвращает nullptr
```

<a id="sym-1179091"></a>

## IAudioReverbFactory::~IAudioReverbFactory

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 592 · prototype

```
IAudioReverbFactory::~IAudioReverbFactory()
```

Явное объявление · строки 592–592

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179092"></a>

## IAudioReverbFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 595 · function

```
FName IAudioReverbFactory::GetModularFeatureName()
```

AST · строки 595–599

```
597 Объявляет — static FName AudioExtFeatureName = FName("AudioReverbPlugin");
598 Возвращает AudioExtFeatureName
```

<a id="sym-1179093"></a>

## IAudioReverbFactory::GetDisplayName

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 602 · function

```
FString IAudioReverbFactory::GetDisplayName()
```

AST · строки 602–606

```
604 Объявляет — static FString DisplayName = FString("Generic Audio Reverb Plugin");
605 Возвращает DisplayName
```

<a id="sym-1179094"></a>

## IAudioReverbFactory::CreateNewReverbPlugin

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 609 · prototype

```
TAudioReverbPtr IAudioReverbFactory::CreateNewReverbPlugin(FAudioDevice * OwningDevice)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179095"></a>

## IAudioReverbFactory::GetCustomReverbSettingsClass

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 614 · function

```
UClass * IAudioReverbFactory::GetCustomReverbSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 614–617

```
616 Возвращает nullptr
```

<a id="sym-1179096"></a>

## IAudioReverb::~IAudioReverb

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 624 · prototype

```
IAudioReverb::~IAudioReverb()
```

Явное объявление · строки 624–624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179097"></a>

## IAudioReverb::Initialize

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 627 · function

```
void IAudioReverb::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-1179098"></a>

## IAudioReverb::Shutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 635 · function

```
void IAudioReverb::Shutdown()
```

AST · строки 635–637

```
636 Пустое тело функции.
```

<a id="sym-1179099"></a>

## IAudioReverb::OnDeviceShutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 639 · function

```
void IAudioReverb::OnDeviceShutdown(FAudioDevice * AudioDevice)
```

AST · строки 639–641

```
640 Пустое тело функции.
```

<a id="sym-1179100"></a>

## IAudioReverb::OnInitSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 644 · prototype

```
void IAudioReverb::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,const uint32 NumChannels,UReverbPluginSourceSettingsBase * InSettings)
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179101"></a>

## IAudioReverb::OnReleaseSource

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 647 · prototype

```
void IAudioReverb::OnReleaseSource(const uint32 SourceId)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179102"></a>

## IAudioReverb::GetEffectSubmix

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 650 · prototype

```
FSoundEffectSubmixPtr IAudioReverb::GetEffectSubmix()
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179103"></a>

## IAudioReverb::LoadSubmix

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 652 · function

```
USoundSubmix * IAudioReverb::LoadSubmix()
```

Возвращает результат GetSubmix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает GetSubmix()
```

<a id="sym-1179104"></a>

## IAudioReverb::GetSubmix

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 658 · prototype

```
USoundSubmix * IAudioReverb::GetSubmix()
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179105"></a>

## IAudioReverb::ProcessSourceAudio

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 661 · function

```
void IAudioReverb::ProcessSourceAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 661–663

```
662 Пустое тело функции.
```

<a id="sym-1179106"></a>

## IAudioPluginListener::~IAudioPluginListener

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 676 · prototype

```
IAudioPluginListener::~IAudioPluginListener()
```

Явное объявление · строки 676–676

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179107"></a>

## IAudioPluginListener::OnDeviceShutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 678 · function

```
void IAudioPluginListener::OnDeviceShutdown(FAudioDevice * AudioDevice)
```

AST · строки 678–680

```
679 Пустое тело функции.
```

<a id="sym-1179108"></a>

## IAudioPluginListener::OnListenerInitialize

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 685 · function

```
void IAudioPluginListener::OnListenerInitialize(FAudioDevice * AudioDevice,UWorld * ListenerWorld)
```

AST · строки 685–687

```
686 Пустое тело функции.
```

<a id="sym-1179109"></a>

## IAudioPluginListener::OnTick

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 690 · function

```
void IAudioPluginListener::OnTick(UWorld * InWorld,const int32 ViewportIndex,const FTransform & ListenerTransform,const float InDeltaSeconds)
```

AST · строки 690–692

```
691 Пустое тело функции.
```

<a id="sym-1179110"></a>

## IAudioPluginListener::OnWorldChanged

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 695 · function

```
void IAudioPluginListener::OnWorldChanged(FAudioDevice * AudioDevice,UWorld * InWorld)
```

AST · строки 695–697

```
696 Пустое тело функции.
```

<a id="sym-1179111"></a>

## IAudioPluginListener::OnListenerUpdated

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 700 · function

```
void IAudioPluginListener::OnListenerUpdated(FAudioDevice * AudioDevice,const int32 ViewportIndex,const FTransform & ListenerTransform,const float InDeltaSeconds)
```

AST · строки 700–702

```
701 Пустое тело функции.
```

<a id="sym-1179112"></a>

## IAudioPluginListener::OnListenerShutdown

Source/Runtime/AudioExtensions/Public/IAudioExtensionPlugin.h, строка 705 · function

```
void IAudioPluginListener::OnListenerShutdown(FAudioDevice * AudioDevice)
```

AST · строки 705–707

```
706 Пустое тело функции.
```

<a id="sym-1179113"></a>

## Audio::FModulationParameter::FModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 53 · prototype

```
Audio::FModulationParameter::FModulationParameter()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178835)

<a id="sym-1179114"></a>

## Audio::FModulationParameter::FModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 54 · prototype

```
Audio::FModulationParameter::FModulationParameter(const FModulationParameter & InParam)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179115"></a>

## Audio::FModulationParameter::FModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 55 · prototype

```
Audio::FModulationParameter::FModulationParameter(FModulationParameter && InParam)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179116"></a>

## Audio::FModulationParameter::operator =

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 57 · prototype

```
FModulationParameter & Audio::FModulationParameter::operator =(FModulationParameter && InParam)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1179117"></a>

## Audio::FModulationParameter::operator =

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 58 · prototype

```
FModulationParameter & Audio::FModulationParameter::operator =(const FModulationParameter & InParam)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1179118"></a>

## Audio::FModulationParameter::GetDefaultMixFunction

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 94 · prototype

```
const FModulationMixFunction & Audio::FModulationParameter::GetDefaultMixFunction()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178836)

<a id="sym-1179119"></a>

## Audio::FModulationParameter::GetDefaultUnitConversionFunction

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 95 · prototype

```
const FModulationUnitConversionFunction & Audio::FModulationParameter::GetDefaultUnitConversionFunction()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178838)

<a id="sym-1179120"></a>

## Audio::FModulationParameter::GetDefaultNormalizedConversionFunction

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 96 · prototype

```
const FModulationNormalizedConversionFunction & Audio::FModulationParameter::GetDefaultNormalizedConversionFunction()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178840)

<a id="sym-1179121"></a>

## Audio::GetTypeHash

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 98 · function

```
uint32 Audio::GetTypeHash(const FModulationParameter & InModulationParameter)
```

AST · строки 98–101

```
100 Возвращает InModulationParameter.TypeHash
```

<a id="sym-1179122"></a>

## Audio::IsModulationParameterRegistered

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 104 · prototype

```
bool Audio::IsModulationParameterRegistered(FName InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178845)

<a id="sym-1179123"></a>

## Audio::RegisterModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 105 · prototype

```
void Audio::RegisterModulationParameter(FName InName,FModulationParameter && InParameter)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178842)

<a id="sym-1179124"></a>

## Audio::UnregisterModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 106 · prototype

```
bool Audio::UnregisterModulationParameter(FName InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178843)

<a id="sym-1179125"></a>

## Audio::UnregisterAllModulationParameters

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 107 · prototype

```
void Audio::UnregisterAllModulationParameters()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178844)

<a id="sym-1179126"></a>

## Audio::GetModulationParameterPtr

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 108 · prototype

```
const FModulationParameter * Audio::GetModulationParameterPtr(FName InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178846)

<a id="sym-1179127"></a>

## Audio::GetDefaultModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 109 · prototype

```
const FModulationParameter & Audio::GetDefaultModulationParameter()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178847)

<a id="sym-1179128"></a>

## Audio::SetModulationParameterClampOverride

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 112 · prototype

```
UE_INTERNAL void Audio::SetModulationParameterClampOverride(FName InName,bool bClamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1179129"></a>

## Audio::ClearModulationParameterClampOverride

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 115 · prototype

```
UE_INTERNAL void Audio::ClearModulationParameterClampOverride(FName InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1179130"></a>

## Audio::ClearAllModulationParameterClampOverrides

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 118 · prototype

```
UE_INTERNAL void Audio::ClearAllModulationParameterClampOverrides()
```

Реализация для этой записи пока не установлена.

<a id="sym-1179131"></a>

## Audio::GetModulationParameterClampValue

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 122 · prototype

```
UE_INTERNAL bool Audio::GetModulationParameterClampValue(const FName & ParameterName,bool & bClampOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1179132"></a>

## Audio::GetModulationParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 125 · prototype

```
const FModulationParameter & Audio::GetModulationParameter(FName InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178852)

<a id="sym-1179133"></a>

## Audio::IModulatorSettings::~IModulatorSettings

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 135 · prototype

```
Audio::IModulatorSettings::~IModulatorSettings()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179134"></a>

## Audio::IModulatorSettings::Clone

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 136 · prototype

```
TUniquePtr<IModulatorSettings> Audio::IModulatorSettings::Clone() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179135"></a>

## Audio::IModulatorSettings::GetModulatorId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 137 · prototype

```
FModulatorId Audio::IModulatorSettings::GetModulatorId() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179136"></a>

## Audio::IModulatorSettings::GetOutputParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 138 · prototype

```
const Audio::FModulationParameter & Audio::IModulatorSettings::GetOutputParameter() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179137"></a>

## Audio::IModulatorSettings::Register

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 139 · prototype

```
Audio::FModulatorTypeId Audio::IModulatorSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179138"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 149 · prototype

```
Audio::FModulatorHandle::FModulatorHandle()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179139"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 150 · prototype

```
Audio::FModulatorHandle::FModulatorHandle(Audio::FModulationParameter && InParameter)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178853)

<a id="sym-1179140"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 151 · prototype

```
Audio::FModulatorHandle::FModulatorHandle(IAudioModulationManager & InModulation,const Audio::IModulatorSettings & InModulatorSettings,Audio::FModulationParameter && InParameter)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178854)

<a id="sym-1179141"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 152 · prototype

```
Audio::FModulatorHandle::FModulatorHandle(const FModulatorHandle & InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178855)

<a id="sym-1179142"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 153 · prototype

```
Audio::FModulatorHandle::FModulatorHandle(FModulatorHandle && InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178856)

<a id="sym-1179143"></a>

## Audio::FModulatorHandle::~FModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 155 · prototype

```
Audio::FModulatorHandle::~FModulatorHandle()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178857)

<a id="sym-1179144"></a>

## Audio::FModulatorHandle::operator =

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 157 · prototype

```
FModulatorHandle & Audio::FModulatorHandle::operator =(const FModulatorHandle & InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178858)

<a id="sym-1179145"></a>

## Audio::FModulatorHandle::operator =

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 158 · prototype

```
FModulatorHandle & Audio::FModulatorHandle::operator =(FModulatorHandle && InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178859)

<a id="sym-1179146"></a>

## Audio::FModulatorHandle::GetModulatorId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 160 · prototype

```
FModulatorId Audio::FModulatorHandle::GetModulatorId() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178860)

<a id="sym-1179147"></a>

## Audio::FModulatorHandle::GetParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 161 · prototype

```
const FModulationParameter & Audio::FModulatorHandle::GetParameter() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178861)

<a id="sym-1179148"></a>

## Audio::FModulatorHandle::GetTypeId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 162 · prototype

```
FModulatorTypeId Audio::FModulatorHandle::GetTypeId() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178862)

<a id="sym-1179149"></a>

## Audio::FModulatorHandle::GetHandleId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 163 · prototype

```
FModulatorHandleId Audio::FModulatorHandle::GetHandleId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1179150"></a>

## Audio::FModulatorHandle::GetValue

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 164 · prototype

```
bool Audio::FModulatorHandle::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178864)

<a id="sym-1179151"></a>

## Audio::FModulatorHandle::GetValueThreadSafe

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 165 · prototype

```
bool Audio::FModulatorHandle::GetValueThreadSafe(float & OutValue) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178865)

<a id="sym-1179152"></a>

## Audio::FModulatorHandle::IsValid

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 166 · prototype

```
bool Audio::FModulatorHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178866)

<a id="sym-1179153"></a>

## Audio::GetTypeHash

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 168 · function

```
uint32 Audio::GetTypeHash(const FModulatorHandle & InModulatorHandle)
```

Возвращает результат HashCombineFast с аргументами InModulatorHandle.HandleId, InModulatorHandle.ModulatorId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает HashCombineFast(InModulatorHandle.HandleId, InModulatorHandle.ModulatorId)
```

<a id="sym-1179154"></a>

## Audio::FModulatorHandle::operator ==

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 173 · function

```
bool Audio::FModulatorHandle::operator ==(const FModulatorHandle & Other) const
```

AST · строки 173–176

```
175 Возвращает HandleId == Other.HandleId && ModulatorId == Other.ModulatorId
```

<a id="sym-1179155"></a>

## Audio::FModulatorHandle::operator !=

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 178 · function

```
bool Audio::FModulatorHandle::operator !=(const FModulatorHandle & Other) const
```

AST · строки 178–181

```
180 Возвращает !(*this == Other)
```

<a id="sym-1179156"></a>

## IAudioModulationManager::~IAudioModulationManager

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 196 · prototype

```
IAudioModulationManager::~IAudioModulationManager()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179157"></a>

## IAudioModulationManager::Initialize

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 199 · prototype

```
void IAudioModulationManager::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179158"></a>

## IAudioModulationManager::OnAuditionEnd

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 201 · prototype

```
void IAudioModulationManager::OnAuditionEnd()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179159"></a>

## IAudioModulationManager::GetControlBusAssetPath

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 203 · prototype

```
void IAudioModulationManager::GetControlBusAssetPath(TArray<FTopLevelAssetPath> & OutClassNames)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179160"></a>

## IAudioModulationManager::OnPostHelp

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 207 · prototype

```
bool IAudioModulationManager::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179161"></a>

## IAudioModulationManager::OnRenderStat

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 210 · prototype

```
int32 IAudioModulationManager::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179162"></a>

## IAudioModulationManager::OnToggleStat

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 213 · prototype

```
bool IAudioModulationManager::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179163"></a>

## IAudioModulationManager::ProcessModulators

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 217 · prototype

```
void IAudioModulationManager::ProcessModulators(const double InElapsed)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179164"></a>

## IAudioModulationManager::UpdateModulator

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 220 · prototype

```
void IAudioModulationManager::UpdateModulator(const USoundModulatorBase & InModulator)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179165"></a>

## IAudioModulationManager::RegisterModulator

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 223 · prototype

```
void IAudioModulationManager::RegisterModulator(uint32 InHandleId,Audio::FModulatorId InModulatorId)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179166"></a>

## IAudioModulationManager::GetModulatorValue

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 226 · prototype

```
bool IAudioModulationManager::GetModulatorValue(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179167"></a>

## IAudioModulationManager::GetModulatorValueThreadSafe

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 229 · prototype

```
bool IAudioModulationManager::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179168"></a>

## IAudioModulationManager::UnregisterModulator

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 231 · prototype

```
void IAudioModulationManager::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179169"></a>

## USoundModulatorBase::GetOutputParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 245 · prototype

```
const Audio::FModulationParameter & USoundModulatorBase::GetOutputParameter() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178867)

<a id="sym-1179170"></a>

## USoundModulatorBase::CreateProxyData

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 247 · prototype

```
TSharedPtr<Audio::IProxyData> USoundModulatorBase::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178868)

<a id="sym-1179171"></a>

## USoundModulatorBase::CreateProxySettings

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 249 · prototype

```
TUniquePtr<Audio::IModulatorSettings> USoundModulatorBase::CreateProxySettings() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178869)

<a id="sym-1179172"></a>

## FSoundModulatorAssetProxy::IMPL_AUDIOPROXY_CLASS

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 258 · prototype

```
FSoundModulatorAssetProxy::IMPL_AUDIOPROXY_CLASS(FSoundModulatorAssetProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-1179173"></a>

## FSoundModulatorAssetProxy::FSoundModulatorAssetProxy

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 260 · function

```
FSoundModulatorAssetProxy::FSoundModulatorAssetProxy(const FSoundModulatorAssetProxy & InAssetProxy)
```

AST · строки 260–264

```
261 Инициализирует — : Parameter(InAssetProxy.Parameter) , ModulatorSettings(InAssetProxy.ModulatorSettings.IsValid() ? InAssetProxy.ModulatorSettings->Clone() : nullptr)
263 Пустое тело функции.
```

<a id="sym-1179174"></a>

## FSoundModulatorAssetProxy::FSoundModulatorAssetProxy

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 266 · function

```
FSoundModulatorAssetProxy::FSoundModulatorAssetProxy(const USoundModulatorBase & InModulatorBase)
```

AST · строки 266–270

```
267 Инициализирует — : Parameter(InModulatorBase.GetOutputParameter()) , ModulatorSettings(InModulatorBase.CreateProxySettings())
269 Пустое тело функции.
```

<a id="sym-1179175"></a>

## FSoundModulatorAssetProxy::CreateModulatorHandle

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 272 · function

```
Audio::FModulatorHandle FSoundModulatorAssetProxy::CreateModulatorHandle(IAudioModulationManager & InModulation) const
```

AST · строки 272–278

```
274 Вызывает check(ModulatorSettings.IsValid())
276 Объявляет — Audio::FModulationParameter HandleParameter = Parameter;
277 Возвращает Audio::FModulatorHandle(InModulation, *ModulatorSettings.Get(), MoveTemp(HandleParameter))
```

<a id="sym-1179176"></a>

## FSoundModulatorAssetProxy::GetModulatorId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 280 · function

```
Audio::FModulatorId FSoundModulatorAssetProxy::GetModulatorId() const
```

AST с фрагментами · строки 280–284

```
282 Вызывает check(ModulatorSettings.IsValid())
283 Возвращает ModulatorSettings->GetModulatorId()
```

<a id="sym-1179177"></a>

## FSoundModulationParameterAssetProxy::IMPL_AUDIOPROXY_CLASS

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 298 · prototype

```
FSoundModulationParameterAssetProxy::IMPL_AUDIOPROXY_CLASS(FSoundModulationParameterAssetProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-1179178"></a>

## FSoundModulationParameterAssetProxy::GetParameter

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 300 · function

```
const Audio::FModulationParameter & FSoundModulationParameterAssetProxy::GetParameter() const
```

Границы Ctags · строки 300–303

```
302 Возвращает Parameter
```

<a id="sym-1179179"></a>

## ISoundModulatable::~ISoundModulatable

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 316 · prototype

```
ISoundModulatable::~ISoundModulatable()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179180"></a>

## ISoundModulatable::GetObjectId

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 321 · prototype

```
uint32 ISoundModulatable::GetObjectId() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179181"></a>

## ISoundModulatable::GetPlayCount

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 326 · prototype

```
int32 ISoundModulatable::GetPlayCount() const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179182"></a>

## ISoundModulatable::IsPreviewSound

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 331 · prototype

```
bool ISoundModulatable::IsPreviewSound() const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179183"></a>

## ISoundModulatable::Stop

Source/Runtime/AudioExtensions/Public/IAudioModulation.h, строка 336 · prototype

```
void ISoundModulatable::Stop()
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179184"></a>

## Audio::FParameterInterface::FParameterInterface

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 137 · prototype

```
Audio::FParameterInterface::FParameterInterface()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179185"></a>

## Audio::FParameterInterface::FParameterInterface

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 140 · prototype

```
Audio::FParameterInterface::FParameterInterface(FName InName,const FVersion & InVersion)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178874)

Комментарий исходника

```
Constructor used for parameter interface not limited to any particular UClass types
```

<a id="sym-1179186"></a>

## Audio::FParameterInterface::FParameterInterface

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 143 · prototype

```
Audio::FParameterInterface::FParameterInterface(FName InName,const FVersion & InVersion,const UClass & InClass)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178873)

<a id="sym-1179187"></a>

## Audio::FParameterInterface::GetName

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 146 · prototype

```
FName Audio::FParameterInterface::GetName() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178875)

Комментарий исходника

```
Returns name of interface
```

<a id="sym-1179188"></a>

## Audio::FParameterInterface::GetVersion

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 149 · prototype

```
const FVersion & Audio::FParameterInterface::GetVersion() const
```

Комментарий исходника

```
Returns version of interface
```

<a id="sym-1179189"></a>

## Audio::FParameterInterface::GetType

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 152 · prototype

```
const UClass & Audio::FParameterInterface::GetType() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178877)

<a id="sym-1179190"></a>

## Audio::FParameterInterface::FindSupportedUClasses

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 154 · prototype

```
TArray<const UClass * > Audio::FParameterInterface::FindSupportedUClasses() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178883)

<a id="sym-1179191"></a>

## Audio::FParameterInterface::GetUClassOptions

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 158 · prototype

```
const TArray<FClassOptions> & Audio::FParameterInterface::GetUClassOptions() const
```

Комментарий исходника

```
If specified, options used to restrict a corresponding UClass that interface may be
applied to.  If unspecified, interface is assumed to be applicable to any arbitrary UClass.
```

<a id="sym-1179192"></a>

## Audio::FParameterInterface::GetInputs

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 161 · prototype

```
const TArray<FInput> & Audio::FParameterInterface::GetInputs() const
```

Комментарий исходника

```
Returns read-only array of inputs
```

<a id="sym-1179193"></a>

## Audio::FParameterInterface::GetOutputs

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 164 · prototype

```
const TArray<FOutput> & Audio::FParameterInterface::GetOutputs() const
```

Комментарий исходника

```
Returns read-only array of outputs
```

<a id="sym-1179194"></a>

## Audio::FParameterInterface::GetEnvironment

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 167 · prototype

```
const TArray<FEnvironmentVariable> & Audio::FParameterInterface::GetEnvironment() const
```

Комментарий исходника

```
Returns read-only array of environment variables
```

<a id="sym-1179195"></a>

## Audio::FParameterInterface::GetDescription

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 171 · prototype

```
const FText & Audio::FParameterInterface::GetDescription() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178882)

Комментарий исходника

```
Description to be displayed in editor or tools
```

<a id="sym-1179196"></a>

## Audio::IAudioParameterInterfaceRegistry::Get

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 198 · prototype

```
IAudioParameterInterfaceRegistry & Audio::IAudioParameterInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178884)

<a id="sym-1179197"></a>

## Audio::IAudioParameterInterfaceRegistry::~IAudioParameterInterfaceRegistry

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 200 · prototype

```
Audio::IAudioParameterInterfaceRegistry::~IAudioParameterInterfaceRegistry()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179198"></a>

## Audio::IAudioParameterInterfaceRegistry::IterateInterfaces

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 203 · prototype

```
void Audio::IAudioParameterInterfaceRegistry::IterateInterfaces(TFunction<void (FParameterInterfacePtr)> InFunction) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179199"></a>

## Audio::IAudioParameterInterfaceRegistry::OnRegistration

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 206 · prototype

```
void Audio::IAudioParameterInterfaceRegistry::OnRegistration(TUniqueFunction<void (FParameterInterfacePtr)> && InFunction)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179200"></a>

## Audio::IAudioParameterInterfaceRegistry::RegisterInterface

Source/Runtime/AudioExtensions/Public/IAudioParameterInterfaceRegistry.h, строка 209 · prototype

```
void Audio::IAudioParameterInterfaceRegistry::RegisterInterface(FParameterInterfacePtr InInterface)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179201"></a>

## Audio::ILegacyParameterTransmitter::~ILegacyParameterTransmitter

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 45 · prototype

```
Audio::ILegacyParameterTransmitter::~ILegacyParameterTransmitter()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179202"></a>

## Audio::ILegacyParameterTransmitter::GetReferencedObjects

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 48 · prototype

```
TArray<const TObjectPtr<UObject> * > Audio::ILegacyParameterTransmitter::GetReferencedObjects() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178885)

<a id="sym-1179203"></a>

## Audio::ILegacyParameterTransmitter::AddReferencedObjects

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 50 · prototype

```
void Audio::ILegacyParameterTransmitter::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178886)

<a id="sym-1179204"></a>

## Audio::IParameterTransmitter::~IParameterTransmitter

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 62 · prototype

```
Audio::IParameterTransmitter::~IParameterTransmitter()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179205"></a>

## Audio::IParameterTransmitter::ResetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 65 · function

```
void Audio::IParameterTransmitter::ResetParameters()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1179206"></a>

## Audio::IParameterTransmitter::OnDeleteActiveSound

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 69 · function

```
void Audio::IParameterTransmitter::OnDeleteActiveSound()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1179207"></a>

## Audio::IParameterTransmitter::GetParameter

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 73 · prototype

```
bool Audio::IParameterTransmitter::GetParameter(FName InName,FAudioParameter & OutParam) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179208"></a>

## Audio::IParameterTransmitter::GetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 77 · prototype

```
const TArray<FAudioParameter> & Audio::IParameterTransmitter::GetParameters() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179209"></a>

## Audio::IParameterTransmitter::CopyParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 79 · prototype

```
void Audio::IParameterTransmitter::CopyParameters(TArray<FAudioParameter> & OutParameters) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179210"></a>

## Audio::IParameterTransmitter::SetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 82 · prototype

```
bool Audio::IParameterTransmitter::SetParameters(TArray<FAudioParameter> && InParameters)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179211"></a>

## Audio::IParameterTransmitter::OnVirtualizeActiveSound

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 85 · function

```
void Audio::IParameterTransmitter::OnVirtualizeActiveSound()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1179212"></a>

## Audio::IParameterTransmitter::OnRealizeVirtualizedActiveSound

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 89 · function

```
void Audio::IParameterTransmitter::OnRealizeVirtualizedActiveSound(TArray<FAudioParameter> && InParameters)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1179213"></a>

## Audio::FParameterTransmitterBase::FParameterTransmitterBase

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 98 · prototype

```
Audio::FParameterTransmitterBase::FParameterTransmitterBase(TArray<FAudioParameter> InDefaultParams)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178887)

<a id="sym-1179214"></a>

## Audio::FParameterTransmitterBase::~FParameterTransmitterBase

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 99 · prototype

```
Audio::FParameterTransmitterBase::~FParameterTransmitterBase()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178888)

<a id="sym-1179215"></a>

## Audio::FParameterTransmitterBase::GetParameter

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 101 · prototype

```
bool Audio::FParameterTransmitterBase::GetParameter(FName InName,FAudioParameter & OutParam) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178889)

<a id="sym-1179216"></a>

## Audio::FParameterTransmitterBase::ResetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 102 · prototype

```
void Audio::FParameterTransmitterBase::ResetParameters()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178890)

<a id="sym-1179217"></a>

## Audio::FParameterTransmitterBase::GetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 105 · prototype

```
const TArray<FAudioParameter> & Audio::FParameterTransmitterBase::GetParameters() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178891)

<a id="sym-1179218"></a>

## Audio::FParameterTransmitterBase::CopyParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 107 · prototype

```
void Audio::FParameterTransmitterBase::CopyParameters(TArray<FAudioParameter> & OutParameters) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178892)

<a id="sym-1179219"></a>

## Audio::FParameterTransmitterBase::SetParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 109 · prototype

```
bool Audio::FParameterTransmitterBase::SetParameters(TArray<FAudioParameter> && InParameters)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178893)

<a id="sym-1179220"></a>

## Audio::FParameterTransmitterBase::AddReferencedObjects

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 111 · prototype

```
void Audio::FParameterTransmitterBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178894)

<a id="sym-1179221"></a>

## Audio::FParameterTransmitterBase::OnVirtualizeActiveSound

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 113 · prototype

```
void Audio::FParameterTransmitterBase::OnVirtualizeActiveSound()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178895)

<a id="sym-1179222"></a>

## Audio::FParameterTransmitterBase::OnRealizeVirtualizedActiveSound

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 114 · prototype

```
void Audio::FParameterTransmitterBase::OnRealizeVirtualizedActiveSound(TArray<FAudioParameter> && InParameters)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178896)

<a id="sym-1179223"></a>

## Audio::FParameterTransmitterBase::IsVirtualized

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 115 · prototype

```
bool Audio::FParameterTransmitterBase::IsVirtualized() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178897)

<a id="sym-1179224"></a>

## Audio::FParameterTransmitterBase::AddReferencedObjectsFromParameters

Source/Runtime/AudioExtensions/Public/IAudioParameterTransmitter.h, строка 119 · prototype

```
void Audio::FParameterTransmitterBase::AddReferencedObjectsFromParameters(FReferenceCollector & InCollector,TArrayView<FAudioParameter> InParameters) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178898)

<a id="sym-1179225"></a>

## IAudioPropertiesDetailsInjector::~IAudioPropertiesDetailsInjector

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 22 · prototype

```
UE_API IAudioPropertiesDetailsInjector::~IAudioPropertiesDetailsInjector()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178899)

<a id="sym-1179226"></a>

## IAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 24 · prototype

```
void IAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179227"></a>

## IAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 25 · prototype

```
void IAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179228"></a>

## IAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 26 · prototype

```
void IAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179229"></a>

## IAudioPropertiesDetailsInjectorBuilder::~IAudioPropertiesDetailsInjectorBuilder

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 32 · prototype

```
UE_API IAudioPropertiesDetailsInjectorBuilder::~IAudioPropertiesDetailsInjectorBuilder()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178900)

<a id="sym-1179230"></a>

## IAudioPropertiesDetailsInjectorBuilder::CreateAudioPropertiesDetailsInjector

Source/Runtime/AudioExtensions/Public/IAudioPropertiesDetailsInjector.h, строка 34 · prototype

```
IAudioPropertiesDetailsInjector * IAudioPropertiesDetailsInjectorBuilder::CreateAudioPropertiesDetailsInjector()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179231"></a>

## TDataSnapshot::TDataSnapshot

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 24 · prototype

```
TDataSnapshot::TDataSnapshot()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1179232"></a>

## TDataSnapshot::TDataSnapshot

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 26 · function

```
TDataSnapshot::TDataSnapshot(TWeakPtr<const TDataSnapshotProducer<T>> InWeakProducer,TSharedPtr<T> InPublishedData)
```

AST · строки 26–29

```
27 Инициализирует — : WeakProducer(InWeakProducer) , DataSnapshot(InPublishedData)
29 Пустое тело функции.
```

<a id="sym-1179233"></a>

## TDataSnapshot::operator TSharedPtr<T>

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 31 · function

```
TDataSnapshot::operator TSharedPtr<T>() const
```

Границы Ctags · строки 31–34

```
33 Возвращает DataSnapshot
```

<a id="sym-1179234"></a>

## TDataSnapshot::IsValid

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 36 · function

```
bool TDataSnapshot::IsValid() const
```

Возвращает результат DataSnapshot.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает DataSnapshot.IsValid()
```

<a id="sym-1179235"></a>

## TDataSnapshot::operator bool

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 41 · function

```
TDataSnapshot::operator bool() const
```

Возвращает результат DataSnapshot.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–44

```
43 Возвращает DataSnapshot.IsValid()
```

<a id="sym-1179236"></a>

## TDataSnapshot::operator ->

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 46 · function

```
T * TDataSnapshot::operator ->() const
```

Возвращает результат DataSnapshot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает DataSnapshot.Get()
```

<a id="sym-1179237"></a>

## TDataSnapshot::IsUpdateAvailable

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 51 · function

```
bool TDataSnapshot::IsUpdateAvailable() const
```

AST · строки 51–59

```
53 Если (TSharedPtr<const TDataSnapshotProducer<T>> PinnedProducer = WeakProducer.Pin())
55   Возвращает PinnedProducer->IsSnapshotUpdateAvailable(DataSnapshot)
58 Возвращает false
```

<a id="sym-1179238"></a>

## TDataSnapshot::GetLatest

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 61 · function

```
bool TDataSnapshot::GetLatest()
```

AST · строки 61–80

```
63 Объявляет — TSharedPtr<const TDataSnapshotProducer<T>> PinnedProducer = WeakProducer.Pin();
65 Если (!PinnedProducer)
68   Возвращает false
71 Если (PinnedProducer->IsSnapshotUpdateAvailable(DataSnapshot))
74   Записывает в DataSnapshot значение PinnedProducer->GetData()
76   Возвращает true
79 Возвращает false
```

<a id="sym-1179239"></a>

## TDataSnapshotProducer::operator TSharedPtr<T>

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 91 · function

```
TDataSnapshotProducer::operator TSharedPtr<T>() const
```

Границы Ctags · строки 91–94

```
93 Возвращает WorkingData
```

<a id="sym-1179240"></a>

## TDataSnapshotProducer::IsValid

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 96 · function

```
bool TDataSnapshotProducer::IsValid() const
```

Возвращает результат WorkingData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает WorkingData.IsValid()
```

<a id="sym-1179241"></a>

## TDataSnapshotProducer::operator bool

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 101 · function

```
TDataSnapshotProducer::operator bool() const
```

Возвращает результат WorkingData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–104

```
103 Возвращает WorkingData.IsValid()
```

<a id="sym-1179242"></a>

## TDataSnapshotProducer::operator ->

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 106 · function

```
T * TDataSnapshotProducer::operator ->() const
```

Возвращает результат WorkingData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает WorkingData.Get()
```

<a id="sym-1179243"></a>

## TDataSnapshotProducer::Fork

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 111 · function

```
void TDataSnapshotProducer::Fork()
```

AST · строки 111–115

```
113 Объявляет — FWriteScopeLock Lock(DataLock);
114 Записывает в WorkingData значение MakeShared<T>()
```

<a id="sym-1179244"></a>

## TDataSnapshotProducer::Publish

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 120 · function

```
void TDataSnapshotProducer::Publish()
```

AST · строки 120–124

```
122 Объявляет — FWriteScopeLock Lock(DataLock);
123 Записывает в PublishedData значение WorkingData
```

<a id="sym-1179245"></a>

## TDataSnapshotProducer::GetSnapshot

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 126 · function

```
TDataSnapshot<T> TDataSnapshotProducer::GetSnapshot() const
```

AST · строки 126–129

```
128 Возвращает TDataSnapshot<T>(this->AsWeak(), GetData())
```

<a id="sym-1179246"></a>

## TDataSnapshotProducer::IsSnapshotUpdateAvailable

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 131 · function

```
bool TDataSnapshotProducer::IsSnapshotUpdateAvailable(const TSharedPtr<T> & InSnapshot) const
```

AST · строки 131–142

```
133 Если (DataLock.TryReadLock())
135   Объявляет — const bool bIsUpdateAvailable = PublishedData.IsValid() && (PublishedData != InSnapshot);
137   Вызывает DataLock.ReadUnlock()
138   Возвращает bIsUpdateAvailable
141 Возвращает false
```

<a id="sym-1179247"></a>

## TDataSnapshotProducer::GetData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 145 · function

```
TSharedPtr<T> TDataSnapshotProducer::GetData() const
```

AST · строки 145–149

```
147 Объявляет — FReadScopeLock Lock(DataLock);
148 Возвращает PublishedData
```

<a id="sym-1179248"></a>

## Audio::IProxyData::~IProxyData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 200 · prototype

```
Audio::IProxyData::~IProxyData()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179249"></a>

## Audio::IProxyData::QueryInterface

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 204 · function

```
void * Audio::IProxyData::QueryInterface(const FName InterfaceId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–207

```
206 Возвращает nullptr
```

<a id="sym-1179250"></a>

## Audio::IProxyData::GetProxyTypeName

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 209 · function

```
FName Audio::IProxyData::GetProxyTypeName() const
```

AST · строки 209–212

```
211 Возвращает ProxyTypeName
```

<a id="sym-1179251"></a>

## Audio::IProxyData::GetAs

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 215 · function

```
ProxyType & Audio::IProxyData::GetAs()
```

Границы Ctags · строки 215–221

```
217 Операция — static_assert(std::is_base_of_v<IProxyData, ProxyType>, "Tried to downcast IProxyInitData to an unrelated type!");
218 Объявляет — ProxyType* Result = static_cast<ProxyType*>(QueryInterface(ProxyType::GetAudioProxyTypeName()));
219 Вызывает checkf(Result, TEXT("Tried to downcast type %s to %s!"), *GetProxyTypeName().ToString(), *ProxyType::GetAudioProxyTypeName().ToString())
220 Возвращает *Result
```

<a id="sym-1179252"></a>

## Audio::IProxyData::GetAs

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 224 · function

```
const ProxyType & Audio::IProxyData::GetAs() const
```

Границы Ctags · строки 224–230

```
226 Операция — static_assert(std::is_base_of_v<IProxyData, ProxyType>, "Tried to downcast IProxyInitData to an unrelated type!");
227 Объявляет — const ProxyType* Result = static_cast<const ProxyType*>(QueryInterface(ProxyType::GetAudioProxyTypeName()));
228 Вызывает checkf(Result, TEXT("Tried to downcast type %s to %s!"), *GetProxyTypeName().ToString(), *ProxyType::GetAudioProxyTypeName().ToString())
229 Возвращает *Result
```

<a id="sym-1179253"></a>

## Audio::IProxyData::CheckTypeCast

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 233 · function

```
bool Audio::IProxyData::CheckTypeCast() const
```

AST · строки 233–236

```
235 Возвращает QueryInterface(ProxyType::GetAudioProxyTypeName()) != nullptr
```

<a id="sym-1179254"></a>

## Audio::IProxyData::IProxyData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 238 · function

```
Audio::IProxyData::IProxyData(FName InProxyTypeName)
```

AST · строки 238–240

```
239 Инициализирует — : ProxyTypeName(InProxyTypeName)
240 Пустое тело функции.
```

<a id="sym-1179255"></a>

## Audio::IProxyData::Clone

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 243 · function

```
TUniquePtr<IProxyData> Audio::IProxyData::Clone() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 243–243

```
243 Возвращает nullptr
```

<a id="sym-1179256"></a>

## Audio::TProxyData::TProxyData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 257 · function

```
Audio::TProxyData::TProxyData()
```

AST · строки 257–261

```
258 Инициализирует — : IProxyData(Type::GetAudioProxyTypeName())
260 Операция — static_assert(Type::bWasAudioProxyClassImplemented, "Make sure to include IMPL_AUDIOPROXY_CLASS(ClassName) in your implementation of TProxyData.");
```

<a id="sym-1179257"></a>

## IAudioProxyDataFactory::CreateNewProxyData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 277 · prototype

```
TUniquePtr<Audio::IProxyData> IAudioProxyDataFactory::CreateNewProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178901)

<a id="sym-1179258"></a>

## IAudioProxyDataFactory::CreateProxyData

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 279 · prototype

```
TSharedPtr<Audio::IProxyData> IAudioProxyDataFactory::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178902)

<a id="sym-1179259"></a>

## Audio::CastToProxyDataFactory

Source/Runtime/AudioExtensions/Public/IAudioProxyInitializer.h, строка 285 · function

```
IAudioProxyDataFactory * Audio::CastToProxyDataFactory(UObject * InObject)
```

AST · строки 285–300

```
287 Если (std::is_base_of_v<IAudioProxyDataFactory, UClassToUse>)
289   Если (InObject)
291     Объявляет — UClassToUse* DowncastObject = Cast<UClassToUse>(InObject);
292     Если (ensureAlways(DowncastObject))
294       Возвращает static_cast<IAudioProxyDataFactory*>(DowncastObject)
299 Возвращает nullptr
```

<a id="sym-1179260"></a>

## Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 24 · function

```
FName Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "SoundWaveCloudStreaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("SoundWaveCloudStreaming")
```

<a id="sym-1179261"></a>

## Audio::ISoundWaveCloudStreamingFeature::~ISoundWaveCloudStreamingFeature

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 25 · prototype

```
Audio::ISoundWaveCloudStreamingFeature::~ISoundWaveCloudStreamingFeature()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179262"></a>

## Audio::ISoundWaveCloudStreamingFeature::GetPluginGUID

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 28 · prototype

```
FGuid Audio::ISoundWaveCloudStreamingFeature::GetPluginGUID() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179263"></a>

## Audio::ISoundWaveCloudStreamingFeature::CanOverrideFormat

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 31 · prototype

```
bool Audio::ISoundWaveCloudStreamingFeature::CanOverrideFormat(const USoundWave * InWaveToOverride)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179264"></a>

## Audio::ISoundWaveCloudStreamingFeature::GetOverrideFormatName

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 34 · prototype

```
FName Audio::ISoundWaveCloudStreamingFeature::GetOverrideFormatName(const USoundWave * InWaveToOverride)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179265"></a>

## Audio::ISoundWaveCloudStreamingFeature::GetOverrideParameterDDCHash

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 37 · prototype

```
FString Audio::ISoundWaveCloudStreamingFeature::GetOverrideParameterDDCHash(const USoundWave * InWaveToOverride)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179266"></a>

## Audio::ISoundWaveCloudStreamingFeature::AddCustomizationCloudStreamingPlatformDetails

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 40 · prototype

```
bool Audio::ISoundWaveCloudStreamingFeature::AddCustomizationCloudStreamingPlatformDetails(IDetailLayoutBuilder & InDetailLayoutBuilder)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179267"></a>

## FSoundWaveCloudStreamingPlatformProjectSettings::FSoundWaveCloudStreamingPlatformProjectSettings

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 64 · function

```
GENERATED_USTRUCT_BODY () FSoundWaveCloudStreamingPlatformProjectSettings::FSoundWaveCloudStreamingPlatformProjectSettings()
```

Выполняет присваивание EnablementSetting из ESoundWaveCloudStreamingPlatformProjectEnableType::Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в EnablementSetting значение ESoundWaveCloudStreamingPlatformProjectEnableType::Disabled
```

<a id="sym-1179268"></a>

## FSoundWaveCloudStreamingPlatformProjectSettings::IsDefault

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 69 · function

```
bool FSoundWaveCloudStreamingPlatformProjectSettings::IsDefault() const
```

Результат определяет оператор == для левого операнда EnablementSetting и правого операнда ESoundWaveCloudStreamingPlatformProjectEnableType::Disabled.

AST · строки 69–72

```
71 Возвращает EnablementSetting == ESoundWaveCloudStreamingPlatformProjectEnableType::Disabled
```

<a id="sym-1179269"></a>

## FSoundWaveCloudStreamingPlatformSettings::FSoundWaveCloudStreamingPlatformSettings

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 101 · function

```
GENERATED_USTRUCT_BODY () FSoundWaveCloudStreamingPlatformSettings::FSoundWaveCloudStreamingPlatformSettings()
```

Выполняет присваивание EnablementSetting из ESoundWaveCloudStreamingPlatformEnableType::Inherited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в EnablementSetting значение ESoundWaveCloudStreamingPlatformEnableType::Inherited
```

<a id="sym-1179270"></a>

## FSoundWaveCloudStreamingPlatformSettings::IsDefault

Source/Runtime/AudioExtensions/Public/ISoundWaveCloudStreaming.h, строка 106 · function

```
bool FSoundWaveCloudStreamingPlatformSettings::IsDefault() const
```

Результат определяет оператор == для левого операнда EnablementSetting и правого операнда ESoundWaveCloudStreamingPlatformEnableType::Inherited.

AST · строки 106–109

```
108 Возвращает EnablementSetting == ESoundWaveCloudStreamingPlatformEnableType::Inherited
```

<a id="sym-1179271"></a>

## ISoundfieldEndpointSettingsProxy::~ISoundfieldEndpointSettingsProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 43 · prototype

```
ISoundfieldEndpointSettingsProxy::~ISoundfieldEndpointSettingsProxy()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179272"></a>

## USoundfieldEndpointSettingsBase::GetProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 56 · prototype

```
TUniquePtr<ISoundfieldEndpointSettingsProxy> USoundfieldEndpointSettingsBase::GetProxy() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179273"></a>

## ISoundfieldEndpoint::ISoundfieldEndpoint

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 69 · prototype

```
ISoundfieldEndpoint::ISoundfieldEndpoint(int32 NumRenderCallbacksToBuffer)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178903)

Комментарий исходника

```
@param [NumRenderCallbacksToBuffer] Maximum number of ISoundfieldPackets that should be buffered.
```

<a id="sym-1179274"></a>

## ISoundfieldEndpoint::~ISoundfieldEndpoint

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 71 · prototype

```
ISoundfieldEndpoint::~ISoundfieldEndpoint()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179275"></a>

## ISoundfieldEndpoint::PushAudio

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 76 · prototype

```
bool ISoundfieldEndpoint::PushAudio(TUniquePtr<ISoundfieldAudioPacket> && InPacket)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178904)

Комментарий исходника

```
Push a soundfield packet to the buffer.
```

<a id="sym-1179276"></a>

## ISoundfieldEndpoint::SetNewSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 83 · prototype

```
void ISoundfieldEndpoint::SetNewSettings(TUniquePtr<ISoundfieldEndpointSettingsProxy> && InNewSettings)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178905)

Комментарий исходника

```
Post new settings for this endpoint.
There is no type safety on this call, so make sure that you are using the correct implementation
of IAudioEndpointSettingsProxy for this implementation of IAudioEndpoint.
```

<a id="sym-1179277"></a>

## ISoundfieldEndpoint::GetNumPacketsBuffer

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 86 · prototype

```
int32 ISoundfieldEndpoint::GetNumPacketsBuffer()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178906)

Комментарий исходника

```
Returns the amount of ISoundfieldAudioPackets currently buffered for this endpoint.
```

<a id="sym-1179278"></a>

## ISoundfieldEndpoint::GetRemainderInPacketBuffer

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 89 · prototype

```
int32 ISoundfieldEndpoint::GetRemainderInPacketBuffer()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178907)

Комментарий исходника

```
Returns the amount of ISoundfieldAudioPackets that can be buffered for this endpoint before reaching capacity.
```

<a id="sym-1179279"></a>

## ISoundfieldEndpoint::ProcessAudioIfNecessary

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 94 · prototype

```
void ISoundfieldEndpoint::ProcessAudioIfNecessary()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178908)

Комментарий исходника

```
If this endpoint hasn't created it's own async callback thread but still requires an explicit callback, this should be called.
```

<a id="sym-1179280"></a>

## ISoundfieldEndpoint::EndpointRequiresCallback

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 104 · function

```
bool ISoundfieldEndpoint::EndpointRequiresCallback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1179281"></a>

## ISoundfieldEndpoint::GetDesiredCallbackPeriodicity

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 109 · function

```
float ISoundfieldEndpoint::GetDesiredCallbackPeriodicity() const
```

AST · строки 109–109

```
109 Возвращает 0
```

<a id="sym-1179282"></a>

## ISoundfieldEndpoint::OnAudioCallback

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 117 · function

```
void ISoundfieldEndpoint::OnAudioCallback(TUniquePtr<ISoundfieldAudioPacket> && InPacket,const ISoundfieldEndpointSettingsProxy * InSettings)
```

AST · строки 117–117

```
117 Завершает вызов без значения
```

<a id="sym-1179283"></a>

## ISoundfieldEndpoint::PopAudio

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 127 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> ISoundfieldEndpoint::PopAudio()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178909)

Комментарий исходника

```
This is used by the IAudioEndpoint implementation to poll buffered audio to process or send to the endpoint.
Note that this is NOT thread safe if EndpointRequiresCallback() is overridden to return true. If that is the case, use an override of OnAudioCallback instead.
```

<a id="sym-1179284"></a>

## ISoundfieldEndpoint::PollSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 136 · prototype

```
void ISoundfieldEndpoint::PollSettings(TFunctionRef<void (const ISoundfieldEndpointSettingsProxy *)> SettingsCallback)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178910)

Комментарий исходника

```
Use this as a thread safe way to use the current settings posted to this IAudioEndpoint. Locks with IAudioEndpoint::SetSettings.
@param[in] NewSettingsRetrieved lambda used to work with the retrieved settings.
                                This lambda is called immediately and synchronously, but is used
                                to safely scope usage of the IAudioEndpointSettingsProxy pointer.
                                Note that the resulting ISoundfieldEndpointSettingsProxy can be null.
```

<a id="sym-1179285"></a>

## ISoundfieldEndpoint::StartRunningCallback

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 141 · prototype

```
void ISoundfieldEndpoint::StartRunningCallback()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178911)

Комментарий исходника

```
If EndpointRequiresCallback() returns true, this will be used to spawn an async thread and begin calling OnAudioCallback.
```

<a id="sym-1179286"></a>

## ISoundfieldEndpoint::StopRunningCallback

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 142 · prototype

```
void ISoundfieldEndpoint::StopRunningCallback()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178913)

<a id="sym-1179287"></a>

## ISoundfieldEndpoint::RunCallbackSynchronously

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 144 · prototype

```
void ISoundfieldEndpoint::RunCallbackSynchronously()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178914)

<a id="sym-1179288"></a>

## ISoundfieldEndpointFactory::~ISoundfieldEndpointFactory

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 171 · prototype

```
ISoundfieldEndpointFactory::~ISoundfieldEndpointFactory()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179289"></a>

## ISoundfieldEndpointFactory::GetEndpointTypeName

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 174 · prototype

```
FName ISoundfieldEndpointFactory::GetEndpointTypeName()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179290"></a>

## ISoundfieldEndpointFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 177 · function

```
FName ISoundfieldEndpointFactory::GetModularFeatureName()
```

AST · строки 177–181

```
179 Объявляет — static FName SoundfieldEndpointName = FName("Soundfield Endpoint");
180 Возвращает SoundfieldEndpointName
```

<a id="sym-1179291"></a>

## ISoundfieldEndpointFactory::RegisterEndpointType

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 187 · function

```
void ISoundfieldEndpointFactory::RegisterEndpointType(ISoundfieldEndpointFactory * InFactory)
```

AST · строки 187–190

```
189 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1179292"></a>

## ISoundfieldEndpointFactory::UnregisterEndpointType

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 196 · function

```
void ISoundfieldEndpointFactory::UnregisterEndpointType(ISoundfieldEndpointFactory * InFactory)
```

AST · строки 196–199

```
198 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1179293"></a>

## ISoundfieldEndpointFactory::Get

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 204 · prototype

```
ISoundfieldEndpointFactory * ISoundfieldEndpointFactory::Get(const FName & InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178916)

Комментарий исходника

```
Get a registered endpoint factory by name.
```

<a id="sym-1179294"></a>

## ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 206 · prototype

```
TArray<FName> ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178917)

<a id="sym-1179295"></a>

## ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 213 · prototype

```
FName ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178918)

Комментарий исходника

```
This is the default name used when a user creates a soundfield endpoint submix.
Soundfied Endpoint submixes with this type will send their audio to the default output
with no encoding.
```

<a id="sym-1179296"></a>

## ISoundfieldEndpointFactory::CreateDecoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 216 · prototype

```
TUniquePtr<ISoundfieldDecoderStream> ISoundfieldEndpointFactory::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178919)

Комментарий исходника

```
This function is not necessary to override, since audio sent to an endpoint does not need to be decoded to interleaved audio buffers.
```

<a id="sym-1179297"></a>

## ISoundfieldEndpointFactory::CreateNewEndpointInstance

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 232 · prototype

```
TUniquePtr<ISoundfieldEndpoint> ISoundfieldEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEndpointSettingsProxy & InitialSettings)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179298"></a>

## ISoundfieldEndpointFactory::GetCustomEndpointSettingsClass

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 238 · function

```
UClass * ISoundfieldEndpointFactory::GetCustomEndpointSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 238–241

```
240 Возвращает nullptr
```

<a id="sym-1179299"></a>

## ISoundfieldEndpointFactory::GetDefaultEndpointSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 246 · prototype

```
USoundfieldEndpointSettingsBase * ISoundfieldEndpointFactory::GetDefaultEndpointSettings()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179300"></a>

## ISoundfieldEndpointFactory::IsEndpointFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 248 · function

```
bool ISoundfieldEndpointFactory::IsEndpointFormat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–248

```
248 Возвращает true
```

<a id="sym-1179301"></a>

## ISoundfieldEndpointFactory::GetSoundfieldFormatName

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 250 · prototype

```
FName ISoundfieldEndpointFactory::GetSoundfieldFormatName()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178920)

<a id="sym-1179302"></a>

## ISoundfieldEndpointFactory::CanTranscodeToSoundfieldFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldEndpoint.h, строка 251 · prototype

```
bool ISoundfieldEndpointFactory::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178921)

<a id="sym-1179303"></a>

## DowncastSoundfieldRef

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 85 · function

```
ToType & DowncastSoundfieldRef(FromType & InRef)
```

Границы Ctags · строки 85–95

```
87 Ветка препроцессора — #if PLATFORM_WINDOWS
88   Объявляет — constexpr bool bIsToTypeChildClass = std::is_base_of<FromType, ToType>::value;
89   Операция — static_assert(bIsToTypeChildClass, "Tried to cast a reference to an unrelated type.");
92 Вызывает check(&InRef != nullptr)
94 Возвращает *static_cast<ToType*>(&InRef)
```

<a id="sym-1179304"></a>

## ISoundfieldEncodingSettingsProxy::~ISoundfieldEncodingSettingsProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 106 · prototype

```
ISoundfieldEncodingSettingsProxy::~ISoundfieldEncodingSettingsProxy()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179305"></a>

## ISoundfieldEncodingSettingsProxy::GetUniqueId

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 112 · prototype

```
uint32 ISoundfieldEncodingSettingsProxy::GetUniqueId() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179306"></a>

## ISoundfieldEncodingSettingsProxy::Duplicate

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 115 · prototype

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> ISoundfieldEncodingSettingsProxy::Duplicate() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179307"></a>

## USoundfieldEncodingSettingsBase::GetProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 128 · prototype

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> USoundfieldEncodingSettingsBase::GetProxy() const
```

Явное объявление · строки 128–128

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179308"></a>

## ISoundfieldAudioPacket::~ISoundfieldAudioPacket

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 139 · prototype

```
ISoundfieldAudioPacket::~ISoundfieldAudioPacket()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179309"></a>

## ISoundfieldAudioPacket::Serialize

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 144 · prototype

```
void ISoundfieldAudioPacket::Serialize(FArchive & Ar)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179310"></a>

## ISoundfieldAudioPacket::Duplicate

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 149 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> ISoundfieldAudioPacket::Duplicate() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179311"></a>

## ISoundfieldAudioPacket::Reset

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 154 · prototype

```
void ISoundfieldAudioPacket::Reset()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179312"></a>

## ISoundfieldEncoderStream::~ISoundfieldEncoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 195 · prototype

```
ISoundfieldEncoderStream::~ISoundfieldEncoderStream()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179313"></a>

## ISoundfieldEncoderStream::Encode

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 197 · prototype

```
void ISoundfieldEncoderStream::Encode(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179314"></a>

## ISoundfieldEncoderStream::EncodeAndMixIn

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 198 · prototype

```
void ISoundfieldEncoderStream::EncodeAndMixIn(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179315"></a>

## ISoundfieldDecoderStream::~ISoundfieldDecoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 220 · prototype

```
ISoundfieldDecoderStream::~ISoundfieldDecoderStream()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179316"></a>

## ISoundfieldDecoderStream::Decode

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 222 · prototype

```
void ISoundfieldDecoderStream::Decode(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179317"></a>

## ISoundfieldDecoderStream::DecodeAndMixIn

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 223 · prototype

```
void ISoundfieldDecoderStream::DecodeAndMixIn(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179318"></a>

## ISoundfieldTranscodeStream::~ISoundfieldTranscodeStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 229 · prototype

```
ISoundfieldTranscodeStream::~ISoundfieldTranscodeStream()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179319"></a>

## ISoundfieldTranscodeStream::Transcode

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 231 · prototype

```
void ISoundfieldTranscodeStream::Transcode(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & OutputData,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179320"></a>

## ISoundfieldTranscodeStream::TranscodeAndMixIn

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 232 · prototype

```
void ISoundfieldTranscodeStream::TranscodeAndMixIn(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & PacketToMixTo,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179321"></a>

## ISoundfieldMixerStream::~ISoundfieldMixerStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 248 · prototype

```
ISoundfieldMixerStream::~ISoundfieldMixerStream()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179322"></a>

## ISoundfieldMixerStream::MixTogether

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 250 · prototype

```
void ISoundfieldMixerStream::MixTogether(const FSoundfieldMixerInputData & InputData,ISoundfieldAudioPacket & PacketToMixInto)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179323"></a>

## ISoundfieldFactory::~ISoundfieldFactory

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 257 · prototype

```
ISoundfieldFactory::~ISoundfieldFactory()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179324"></a>

## ISoundfieldFactory::GetFormatNameForNoEncoding

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 260 · prototype

```
FName ISoundfieldFactory::GetFormatNameForNoEncoding()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178922)

Комментарий исходника

```
When a submix has this format name, it is using interleaved, floating point audio with no metadata.
```

<a id="sym-1179325"></a>

## ISoundfieldFactory::GetFormatNameForInheritedEncoding

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 263 · prototype

```
FName ISoundfieldFactory::GetFormatNameForInheritedEncoding()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178923)

Комментарий исходника

```
When a submix has this format name, it derives its format from the submix it sends audio to.
```

<a id="sym-1179326"></a>

## ISoundfieldFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 266 · prototype

```
FName ISoundfieldFactory::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178924)

Комментарий исходника

```
This is the FName used to register Soundfield Format factories with the modular feature system.
```

<a id="sym-1179327"></a>

## ISoundfieldFactory::RegisterSoundfieldFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 272 · prototype

```
void ISoundfieldFactory::RegisterSoundfieldFormat(ISoundfieldFactory * InFactory)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178925)

Комментарий исходника

```
This needs to be called to make a soundfield format usable by the engine.
It can be called from a ISoundfieldFactory subclass' constructor
```

<a id="sym-1179328"></a>

## ISoundfieldFactory::UnregisterSoundfieldFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 278 · prototype

```
void ISoundfieldFactory::UnregisterSoundfieldFormat(ISoundfieldFactory * InFactory)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178926)

Комментарий исходника

```
This needs to be called it an implementation of ISoundfieldFactory is about to be destroyed.
It can be called from the destructor of an implementation of ISoundfieldFactory.
```

<a id="sym-1179329"></a>

## ISoundfieldFactory::Get

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 283 · prototype

```
ISoundfieldFactory * ISoundfieldFactory::Get(const FName & InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178927)

Комментарий исходника

```
Get a registered soundfield format factory by name.
```

<a id="sym-1179330"></a>

## ISoundfieldFactory::GetAvailableSoundfieldFormats

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 285 · prototype

```
TArray<FName> ISoundfieldFactory::GetAvailableSoundfieldFormats()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178928)

<a id="sym-1179331"></a>

## ISoundfieldFactory::GetSoundfieldFormatName

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 288 · prototype

```
FName ISoundfieldFactory::GetSoundfieldFormatName()
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179332"></a>

## ISoundfieldFactory::CreateEncoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 291 · prototype

```
TUniquePtr<ISoundfieldEncoderStream> ISoundfieldFactory::CreateEncoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179333"></a>

## ISoundfieldFactory::CreateDecoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 292 · prototype

```
TUniquePtr<ISoundfieldDecoderStream> ISoundfieldFactory::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179334"></a>

## ISoundfieldFactory::CreateTranscoderStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 296 · prototype

```
TUniquePtr<ISoundfieldTranscodeStream> ISoundfieldFactory::CreateTranscoderStream(const FName SourceFormat,const ISoundfieldEncodingSettingsProxy & InitialSourceSettings,const FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & InitialDestinationSettings,const FAudioPluginInitializationParams & InitInfo)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179335"></a>

## ISoundfieldFactory::CreateMixerStream

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 297 · prototype

```
TUniquePtr<ISoundfieldMixerStream> ISoundfieldFactory::CreateMixerStream(const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179336"></a>

## ISoundfieldFactory::CreateEmptyPacket

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 298 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> ISoundfieldFactory::CreateEmptyPacket()
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179337"></a>

## ISoundfieldFactory::IsTranscodeRequiredBetweenSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 305 · function

```
bool ISoundfieldFactory::IsTranscodeRequiredBetweenSettings(const ISoundfieldEncodingSettingsProxy & SourceSettings,const ISoundfieldEncodingSettingsProxy & DestinationSettings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–308

```
307 Возвращает true
```

<a id="sym-1179338"></a>

## ISoundfieldFactory::CanTranscodeFromSoundfieldFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 313 · prototype

```
bool ISoundfieldFactory::CanTranscodeFromSoundfieldFormat(FName SourceFormat,const ISoundfieldEncodingSettingsProxy & SourceEncodingSettings)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179339"></a>

## ISoundfieldFactory::CanTranscodeToSoundfieldFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 314 · prototype

```
bool ISoundfieldFactory::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179340"></a>

## ISoundfieldFactory::ShouldEncodeAllStreamsIndependently

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 320 · function

```
bool ISoundfieldFactory::ShouldEncodeAllStreamsIndependently(const ISoundfieldEncodingSettingsProxy & EncodingSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 320–323

```
322 Возвращает false
```

<a id="sym-1179341"></a>

## ISoundfieldFactory::GetCustomEncodingSettingsClass

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 328 · function

```
UClass * ISoundfieldFactory::GetCustomEncodingSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 328–331

```
330 Возвращает nullptr
```

<a id="sym-1179342"></a>

## ISoundfieldFactory::GetDefaultEncodingSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 333 · prototype

```
const USoundfieldEncodingSettingsBase * ISoundfieldFactory::GetDefaultEncodingSettings()
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179343"></a>

## ISoundfieldFactory::IsEndpointFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 339 · function

```
bool ISoundfieldFactory::IsEndpointFormat()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–339

```
339 Возвращает false
```

<a id="sym-1179344"></a>

## ISoundfieldEffectSettingsProxy::~ISoundfieldEffectSettingsProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 345 · prototype

```
ISoundfieldEffectSettingsProxy::~ISoundfieldEffectSettingsProxy()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179345"></a>

## USoundfieldEffectSettingsBase::GetNewProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 354 · prototype

```
TUniquePtr<ISoundfieldEffectSettingsProxy> USoundfieldEffectSettingsBase::GetNewProxy() const
```

Явное объявление · строки 354–354

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179346"></a>

## USoundfieldEffectSettingsBase::PrivateGetProxy

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 358 · function

```
TUniquePtr<ISoundfieldEffectSettingsProxy> USoundfieldEffectSettingsBase::PrivateGetProxy() const
```

Возвращает результат GetNewProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает GetNewProxy()
```

<a id="sym-1179347"></a>

## ISoundfieldEffectInstance::~ISoundfieldEffectInstance

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 371 · prototype

```
ISoundfieldEffectInstance::~ISoundfieldEffectInstance()
```

Явное объявление · строки 371–371

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179348"></a>

## ISoundfieldEffectInstance::ProcessAudio

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 373 · prototype

```
void ISoundfieldEffectInstance::ProcessAudio(ISoundfieldAudioPacket & InOutPacket,const ISoundfieldEncodingSettingsProxy & EncodingSettings,const ISoundfieldEffectSettingsProxy & ProcessorSettings)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179349"></a>

## USoundfieldEffectBase::SupportsFormat

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 397 · prototype

```
bool USoundfieldEffectBase::SupportsFormat(const FName & InFormat) const
```

Явное объявление · строки 397–397

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179350"></a>

## USoundfieldEffectBase::GetSettingsClass

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 402 · prototype

```
const UClass * USoundfieldEffectBase::GetSettingsClass() const
```

Явное объявление · строки 402–402

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179351"></a>

## USoundfieldEffectBase::GetDefaultSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 407 · prototype

```
const USoundfieldEffectSettingsBase * USoundfieldEffectBase::GetDefaultSettings() const
```

Явное объявление · строки 407–407

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179352"></a>

## USoundfieldEffectBase::GetNewProcessor

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 412 · prototype

```
TUniquePtr<ISoundfieldEffectInstance> USoundfieldEffectBase::GetNewProcessor(const ISoundfieldEncodingSettingsProxy & EncodingSettings) const
```

Явное объявление · строки 412–412

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179353"></a>

## USoundfieldEffectBase::PrivateGetDefaultSettings

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 416 · function

```
const USoundfieldEffectSettingsBase * USoundfieldEffectBase::PrivateGetDefaultSettings() const
```

Возвращает результат GetDefaultSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает GetDefaultSettings()
```

<a id="sym-1179354"></a>

## USoundfieldEffectBase::PrivateGetNewProcessor

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 417 · function

```
TUniquePtr<ISoundfieldEffectInstance> USoundfieldEffectBase::PrivateGetNewProcessor(const ISoundfieldEncodingSettingsProxy & EncodingSettings) const
```

Возвращает результат GetNewProcessor с аргументами EncodingSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает GetNewProcessor(EncodingSettings)
```

<a id="sym-1179355"></a>

## FSoundfieldEncodingKey::FSoundfieldEncodingKey

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 431 · function

```
FSoundfieldEncodingKey::FSoundfieldEncodingKey()
```

AST · строки 431–435

```
432 Инициализирует — : SoundfieldFormat(ISoundfieldFactory::GetFormatNameForNoEncoding()) , EncodingSettingsID(0)
434 Пустое тело функции.
```

<a id="sym-1179356"></a>

## FSoundfieldEncodingKey::FSoundfieldEncodingKey

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 437 · function

```
FSoundfieldEncodingKey::FSoundfieldEncodingKey(ISoundfieldFactory * Factory,ISoundfieldEncodingSettingsProxy & InSettings)
```

AST · строки 437–441

```
438 Инициализирует — : SoundfieldFormat(Factory ? Factory->GetSoundfieldFormatName() : ISoundfieldFactory::GetFormatNameForNoEncoding()) , EncodingSettingsID(InSettings.GetUniqueId())
440 Пустое тело функции.
```

<a id="sym-1179357"></a>

## FSoundfieldEncodingKey::operator ==

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 443 · function

```
bool FSoundfieldEncodingKey::operator ==(const FSoundfieldEncodingKey & Other) const
```

AST · строки 443–446

```
445 Возвращает (SoundfieldFormat == Other.SoundfieldFormat) && (EncodingSettingsID == Other.EncodingSettingsID)
```

<a id="sym-1179358"></a>

## GetTypeHash

Source/Runtime/AudioExtensions/Public/ISoundfieldFormat.h, строка 448 · function

```
uint32 GetTypeHash(const FSoundfieldEncodingKey & Value)
```

AST · строки 448–451

```
450 Возвращает HashCombine(Value.EncodingSettingsID, Value.SoundfieldFormat.GetNumber())
```

<a id="sym-1179359"></a>

## Audio::IWaveTransformation::ProcessAudio

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 49 · function

```
void Audio::IWaveTransformation::ProcessAudio(FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1179360"></a>

## Audio::IWaveTransformation::SupportsRealtimePreview

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 51 · function

```
bool Audio::IWaveTransformation::SupportsRealtimePreview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1179361"></a>

## Audio::IWaveTransformation::FileChangeLengthPriority

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 52 · function

```
ETransformationPriority Audio::IWaveTransformation::FileChangeLengthPriority() const
```

AST · строки 52–52

```
52 Возвращает ETransformationPriority::None
```

<a id="sym-1179362"></a>

## Audio::IWaveTransformation::CanChangeChannelCount

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 53 · function

```
bool Audio::IWaveTransformation::CanChangeChannelCount() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1179363"></a>

## Audio::IWaveTransformation::~IWaveTransformation

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 55 · prototype

```
Audio::IWaveTransformation::~IWaveTransformation()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179364"></a>

## FSoundWaveCuePoint::GENERATED_USTRUCT_BODY

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 65 · prototype

```
FSoundWaveCuePoint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179365"></a>

## FSoundWaveCuePoint::IsLoopRegion

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 83 · function

```
bool FSoundWaveCuePoint::IsLoopRegion() const
```

AST · строки 83–83

```
83 Возвращает bIsLoopRegion
```

<a id="sym-1179366"></a>

## FSoundWaveCuePoint::SetLoopRegion

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 84 · function

```
void FSoundWaveCuePoint::SetLoopRegion(bool value)
```

Выполняет присваивание bIsLoopRegion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в bIsLoopRegion значение value
```

<a id="sym-1179367"></a>

## FSoundWaveCuePoint::operator ==

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 86 · function

```
const bool FSoundWaveCuePoint::operator ==(const FSoundWaveCuePoint & Other) const
```

AST · строки 86–93

```
88 Возвращает CuePointID == Other.CuePointID && FrameLength == Other.FrameLength && FramePosition == Other.FramePosition && Label == Other.Label && IsLoopRegion() == Other.IsLoopRegion()
```

<a id="sym-1179368"></a>

## FSoundWaveCuePoint::operator !=

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 95 · function

```
const bool FSoundWaveCuePoint::operator !=(const FSoundWaveCuePoint & Other) const
```

AST · строки 95–95

```
95 Возвращает !(*this == Other)
```

<a id="sym-1179369"></a>

## FSoundWaveCuePoint::ScaleFrameValues

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 98 · function

```
void FSoundWaveCuePoint::ScaleFrameValues(float Factor)
```

AST · строки 98–102

```
100 Записывает в FramePosition значение FMath::FloorToInt64((float)FramePosition * Factor)
101 Записывает в FrameLength значение FMath::FloorToInt64((float)FrameLength * Factor)
```

<a id="sym-1179370"></a>

## FWaveTransformUObjectConfiguration::SetOriginalNumFrames

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 130 · function

```
void FWaveTransformUObjectConfiguration::SetOriginalNumFrames(const int64 InOriginalNumFrames)
```

Выполняет присваивание OriginalNumFrames из InOriginalNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в OriginalNumFrames значение InOriginalNumFrames
```

<a id="sym-1179371"></a>

## FWaveTransformUObjectConfiguration::GetOriginalNumFrames

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 131 · function

```
const int64 FWaveTransformUObjectConfiguration::GetOriginalNumFrames() const
```

AST · строки 131–131

```
131 Возвращает OriginalNumFrames
```

<a id="sym-1179372"></a>

## FWaveTransformUObjectConfiguration::GetStartFrameOffset

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 133 · function

```
int64 FWaveTransformUObjectConfiguration::GetStartFrameOffset() const
```

Возвращает результат FMath::RoundToInt64 с аргументами StartTime * SampleRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FMath::RoundToInt64(StartTime * SampleRate)
```

<a id="sym-1179373"></a>

## FWaveTransformUObjectConfiguration::GetEndFrameOffset

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 134 · prototype

```
int64 FWaveTransformUObjectConfiguration::GetEndFrameOffset() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178933)

<a id="sym-1179374"></a>

## UWaveformTransformationBase::CreateTransformation

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 153 · function

```
Audio::FTransformationPtr UWaveformTransformationBase::CreateTransformation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 153–153

```
153 Возвращает nullptr
```

<a id="sym-1179375"></a>

## UWaveformTransformationBase::UpdateConfiguration

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 154 · function

```
void UWaveformTransformationBase::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

Границы Ctags · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1179376"></a>

## UWaveformTransformationBase::OverwriteTransformation

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 155 · function

```
void UWaveformTransformationBase::OverwriteTransformation()
```

Границы Ctags · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1179377"></a>

## UWaveformTransformationBase::GetTransformationPriority

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 156 · function

```
Audio::ETransformationPriority UWaveformTransformationBase::GetTransformationPriority() const
```

AST · строки 156–156

```
156 Возвращает Audio::ETransformationPriority::None
```

<a id="sym-1179378"></a>

## UWaveformTransformationBase::SortTransformationsArray

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 159 · function

```
void UWaveformTransformationBase::SortTransformationsArray(TArray<TObjectPtr<UWaveformTransformationBase>> & InOutTransformations)
```

AST · строки 159–174

```
161 Вызывает Algo::StableSort(InOutTransformations, [](const TObjectPtr<UWaveformTransformationBase>& TransformationA, const TObjectPtr<UWaveformTransformationBase>& TransformationB) { if ((!TransformationA && TransformationB) || (!TransformationA && !TransformationB)) { return false; } else if (TransformationA && !TransformationB) { return true; } return TransformationA->GetTransformationPriority() > TransformationB->GetTransformationPriority(); })
```

<a id="sym-1179379"></a>

## UWaveformTransformationBase::SortTransformationsArray::__anone35461740102

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 162 · function

```
UWaveformTransformationBase::SortTransformationsArray::__anone35461740102(const TObjectPtr<UWaveformTransformationBase>& TransformationA, const TObjectPtr<UWaveformTransformationBase>& TransformationB)
```

Лямбда AST · строки 162–173

```
161 Захват лямбды — []
163 Если ((!TransformationA && TransformationB) || (!TransformationA && !TransformationB))
165   Возвращает false
167 Иначе
167   Если (TransformationA && !TransformationB)
169     Возвращает true
172 Возвращает TransformationA->GetTransformationPriority() > TransformationB->GetTransformationPriority()
```

<a id="sym-1179380"></a>

## UWaveformTransformationBase::OverwriteSoundWaveData

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 177 · function

```
void UWaveformTransformationBase::OverwriteSoundWaveData(USoundWave & InOutSoundWave)
```

Границы Ctags · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1179381"></a>

## UWaveformTransformationBase::GetTransformationInfo

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 178 · function

```
void UWaveformTransformationBase::GetTransformationInfo(FWaveformTransformationInfo & InOutTransformationInfo) const
```

Границы Ctags · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1179382"></a>

## UWaveformTransformationBase::GetTransformationHash

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 179 · prototype

```
FString UWaveformTransformationBase::GetTransformationHash() const
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179383"></a>

## UWaveformTransformationBase::PostEditUndo

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 181 · prototype

```
void UWaveformTransformationBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178930)

<a id="sym-1179384"></a>

## UWaveformTransformationBase::PostEditChangeProperty

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 182 · prototype

```
void UWaveformTransformationBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178931)

<a id="sym-1179385"></a>

## UWaveformTransformationBase::NotifyPropertyChange

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 184 · prototype

```
void UWaveformTransformationBase::NotifyPropertyChange(FProperty * Property)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178932)

<a id="sym-1179386"></a>

## UWaveformTransformationBase::IsEditorOnly

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 187 · function

```
bool UWaveformTransformationBase::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-1179387"></a>

## UWaveformTransformationBase::DECLARE_DELEGATE_OneParam

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 191 · prototype

```
UWaveformTransformationBase::DECLARE_DELEGATE_OneParam(FOnTransformationChanged,bool)
```

Явное объявление · строки 191–191

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTransformationChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179388"></a>

## UWaveformTransformationBase::DECLARE_DELEGATE

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 195 · prototype

```
UWaveformTransformationBase::DECLARE_DELEGATE(FOnTransformationRenderChanged)
```

Явное объявление · строки 195–195

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTransformationRenderChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1179389"></a>

## UWaveformTransformationChain::IsEditorOnly

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 209 · function

```
bool UWaveformTransformationChain::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–209

```
209 Возвращает true
```

<a id="sym-1179390"></a>

## UWaveformTransformationChain::CreateTransformations

Source/Runtime/AudioExtensions/Public/IWaveformTransformation.h, строка 211 · prototype

```
TArray<Audio::FTransformationPtr> UWaveformTransformationChain::CreateTransformations() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178929)

<a id="sym-1179391"></a>

## IAudioLinkSettingsProxy::~IAudioLinkSettingsProxy

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 18 · prototype

```
IAudioLinkSettingsProxy::~IAudioLinkSettingsProxy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179392"></a>

## IAudioLinkSettingsProxy::RefreshFromSettings

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 22 · prototype

```
void IAudioLinkSettingsProxy::RefreshFromSettings(UAudioLinkSettingsAbstract * InSettings,FPropertyChangedEvent & InPropertyChangedEvent)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179393"></a>

## UAudioLinkSettingsAbstract::GetFactoryName

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 38 · prototype

```
FName UAudioLinkSettingsAbstract::GetFactoryName() const
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179394"></a>

## UAudioLinkSettingsAbstract::GetProxy

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 40 · function

```
const FSharedSettingsProxyPtr & UAudioLinkSettingsAbstract::GetProxy() const
```

Границы Ctags · строки 40–47

```
42 Если (!ProxyInstance.IsValid())
44   Записывает в ProxyInstance значение MakeProxy()
46 Возвращает ProxyInstance
```

<a id="sym-1179395"></a>

## UAudioLinkSettingsAbstract::GetCastProxy

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 50 · function

```
auto UAudioLinkSettingsAbstract::GetCastProxy() const
```

AST · строки 50–53

```
52 Возвращает StaticCastSharedPtr<T>(GetProxy())
```

<a id="sym-1179396"></a>

## UAudioLinkSettingsAbstract::PostEditChangeProperty

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 57 · function

```
void UAudioLinkSettingsAbstract::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 57–60

```
59 Вызывает GetProxy()->RefreshFromSettings(this, PropertyChangedEvent)
```

<a id="sym-1179397"></a>

## UAudioLinkSettingsAbstract::MakeProxy

Source/Runtime/AudioLink/AudioLinkCore/Public/AudioLinkSettingsAbstract.h, строка 63 · prototype

```
FSharedSettingsProxyPtr UAudioLinkSettingsAbstract::MakeProxy() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1179398"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioLink/AudioLinkEngine/Private/AudioLinkModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioLink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1179399"></a>

## FAudioLinkModule::StartupModule

Source/Runtime/AudioLink/AudioLinkEngine/Private/AudioLinkModule.cpp, строка 13 · function

```
void FAudioLinkModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1179400"></a>

## FAudioLinkModule::ShutdownModule

Source/Runtime/AudioLink/AudioLinkEngine/Private/AudioLinkModule.cpp, строка 16 · function

```
void FAudioLinkModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1179401"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioLink/AudioLinkEngine/Private/AudioLinkModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FAudioLinkModule,AudioLinkEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1179402"></a>

## FBufferedListenerBase::FBufferedListenerBase

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 6 · function

```
FBufferedListenerBase::FBufferedListenerBase(int32 InDefaultCircularBufferSize)
```

AST · строки 6–10

```
7 Инициализирует — : CircularBuffer(InDefaultCircularBufferSize)
9 Вызывает CircularBuffer.SetCapacity(InDefaultCircularBufferSize)
```

<a id="sym-1179403"></a>

## FBufferedListenerBase::PopBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 13 · function

```
bool FBufferedListenerBase::PopBuffer(float * InBuffer,int32 InBufferSizeInSamples,int32 & OutSamplesWritten)
```

AST · строки 13–22

```
15 Объявляет — FScopeLock Lock(&CircularBuffer.GetCriticialSection());
16 Записывает в OutSamplesWritten значение CircularBuffer.Pop(InBuffer, InBufferSizeInSamples)
17 Объявляет — int32 NumSamplesRemaining = CircularBuffer.Num();
21 Возвращает (bStopping && NumSamplesRemaining > 0) || bStarted
```

<a id="sym-1179404"></a>

## FBufferedListenerBase::GetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 25 · function

```
bool FBufferedListenerBase::GetFormat(IBufferedAudioOutput::FBufferFormat & OutFormat) const
```

AST · строки 25–34

```
27 Объявляет — FReadScopeLock ReadLock(FormatKnownRwLock);
28 Если (KnownFormat)
30   Записывает в OutFormat значение *KnownFormat
31   Возвращает true
33 Возвращает false
```

<a id="sym-1179405"></a>

## FBufferedListenerBase::SetFormatKnownDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 36 · function

```
void FBufferedListenerBase::SetFormatKnownDelegate(FOnFormatKnown InFormatKnownDelegate)
```

Выполняет присваивание OnFormatKnown из InFormatKnownDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в OnFormatKnown значение InFormatKnownDelegate
```

<a id="sym-1179406"></a>

## FBufferedListenerBase::OnBufferReceived

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 42 · function

```
void FBufferedListenerBase::OnBufferReceived(const FBufferFormat & InFormat,TArrayView<const float> InBuffer)
```

AST · строки 42–105

```
45 Объявляет — bool bFireFormatKnownDelegate = false;
50 Объявляет — FRWScopeLock Lock(FormatKnownRwLock, SLT_ReadOnly);
53 Если (!KnownFormat)
57   Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
60   Записывает в KnownFormat значение InFormat
63   Записывает в bFireFormatKnownDelegate значение true
66 Иначе
70   Вызывает ensure(InFormat.NumChannels == KnownFormat->NumChannels && FMath::Abs(InFormat.NumSamplesPerBlock - KnownFormat->NumSamplesPerBlock) <= InFormat.NumChannels && InFormat.NumSamplesPerSec == KnownFormat->NumSamplesPerSec)
77 Если (bFireFormatKnownDelegate)
80   Вызывает OnFormatKnown.ExecuteIfBound(InFormat)
83 Объявляет — int32 SamplesPushed = 0;
86 Объявляет — FScopeLock Lock(&CircularBuffer.GetCriticialSection());
89 Записывает в SamplesPushed значение CircularBuffer.Push(InBuffer.GetData(), InBuffer.Num())
91 Вызывает UE_LOGF(LogAudioLink, VeryVerbose, "FBufferedListenerBase::OnBufferReceived()(post-push), SamplesPushed=%d, InBuffer.Num()=%d, LocklessCircularBuffer.Num()=%d, LocklessCircularBuffer.Remainder()=%d, LocklessCircularBuffer.Capacity()=%d, This=0x%p", SamplesPushed, InBuffer.Num(), CircularBuffer.Num(), CircularBuffer.Remainder(), CircularBuffer.GetCapacity(), this)
97 Если (SamplesPushed < InBuffer.Num())
100   Объявляет — static const int32 NumLogMessagesToSkip = 100;
101   Объявляет — static int32 LogPacifier = 0;
102   Вызывает UE_CLOGF(LogPacifier++ % NumLogMessagesToSkip == 0, LogAudioLink, Verbose, "FBufferedListenerBase: Overflow by '%d' Samples in Buffer Listener", InBuffer.Num() - SamplesPushed)
```

<a id="sym-1179407"></a>

## FBufferedListenerBase::ResetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 107 · function

```
void FBufferedListenerBase::ResetFormat()
```

AST · строки 107–111

```
109 Объявляет — FWriteScopeLock WriteLock(FormatKnownRwLock);
110 Вызывает KnownFormat.Reset()
```

<a id="sym-1179408"></a>

## FBufferedListenerBase::SetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 113 · function

```
void FBufferedListenerBase::SetFormat(const FBufferFormat & InFormat)
```

AST · строки 113–117

```
115 Объявляет — FWriteScopeLock WriteLock(FormatKnownRwLock);
116 Записывает в KnownFormat значение InFormat
```

<a id="sym-1179409"></a>

## FBufferedListenerBase::IsStartedNonAtomic

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 119 · function

```
bool FBufferedListenerBase::IsStartedNonAtomic() const
```

AST · строки 119–122

```
121 Возвращает bStarted
```

<a id="sym-1179410"></a>

## FBufferedListenerBase::TrySetStartedFlag

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 124 · function

```
bool FBufferedListenerBase::TrySetStartedFlag()
```

AST · строки 124–130

```
127 Объявляет — bool bExpected = false;
128 Объявляет — bool bDesired = true;
129 Возвращает bStarted.compare_exchange_strong(bExpected, bDesired)
```

<a id="sym-1179411"></a>

## FBufferedListenerBase::TryUnsetStartedFlag

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 132 · function

```
bool FBufferedListenerBase::TryUnsetStartedFlag()
```

AST · строки 132–138

```
135 Объявляет — bool bExpected = true;
136 Объявляет — bool bDesired = false;
137 Возвращает bStarted.compare_exchange_strong(bExpected, bDesired)
```

<a id="sym-1179412"></a>

## FBufferedListenerBase::TrySetStoppingFlag

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 140 · function

```
bool FBufferedListenerBase::TrySetStoppingFlag()
```

AST · строки 140–145

```
142 Объявляет — bool bExpected = false;
143 Объявляет — bool bDesired = true;
144 Возвращает bStopping.compare_exchange_strong(bExpected, bDesired)
```

<a id="sym-1179413"></a>

## FBufferedListenerBase::PushSilence

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 147 · function

```
void FBufferedListenerBase::PushSilence(int32 InNumSamplesOfSilence)
```

Передаёт управление CircularBuffer.PushZeros с аргументами InNumSamplesOfSilence. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает CircularBuffer.PushZeros(InNumSamplesOfSilence)
```

<a id="sym-1179414"></a>

## FBufferedListenerBase::Reserve

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 152 · function

```
void FBufferedListenerBase::Reserve(int32 InNumSamplesToReserve,int32 InNumSamplesOfSilence)
```

AST · строки 152–162

```
155 Вызывает CircularBuffer.SetCapacity(InNumSamplesToReserve)
158 Если (InNumSamplesOfSilence > 0)
160   Вызывает PushSilence(InNumSamplesOfSilence)
```

<a id="sym-1179415"></a>

## FBufferedListenerBase::GetNumBufferedSamples

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 164 · function

```
int32 FBufferedListenerBase::GetNumBufferedSamples()
```

AST · строки 164–169

```
167 Объявляет — FScopeLock Lock(&CircularBuffer.GetCriticialSection());
168 Возвращает CircularBuffer.Num()
```

<a id="sym-1179416"></a>

## FBufferedListenerBase::FlushAndResetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 171 · function

```
void FBufferedListenerBase::FlushAndResetFormat()
```

AST · строки 171–175

```
173 Вызывает CircularBuffer.Flush()
174 Вызывает ResetFormat()
```

<a id="sym-1179417"></a>

## FBufferedListenerBase::FlushAndEnsureCapacity

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedListenerBase.cpp, строка 177 · function

```
void FBufferedListenerBase::FlushAndEnsureCapacity(int32 InMinCapacity)
```

AST · строки 177–181

```
179 Вызывает CircularBuffer.EnsureCapacity(InMinCapacity)
180 Вызывает ResetFormat()
```

<a id="sym-1179418"></a>

## FBufferedSourceListener::FBufferedSourceListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 6 · function

```
FBufferedSourceListener::FBufferedSourceListener(int32 InDefaultCircularBufferSize)
```

AST · строки 6–9

```
7 Инициализирует — : FBufferedListenerBase{ InDefaultCircularBufferSize }
8 Пустое тело функции.
```

<a id="sym-1179419"></a>

## FBufferedSourceListener::~FBufferedSourceListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 11 · function

```
FBufferedSourceListener::~FBufferedSourceListener()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-1179420"></a>

## FBufferedSourceListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 16 · function

```
bool FBufferedSourceListener::Start(FAudioDevice *)
```

Возвращает результат TrySetStartedFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TrySetStartedFlag()
```

<a id="sym-1179421"></a>

## FBufferedSourceListener::Stop

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 21 · function

```
void FBufferedSourceListener::Stop(FAudioDevice *)
```

AST · строки 21–25

```
23 Вызывает TrySetStoppingFlag()
24 Вызывает TryUnsetStartedFlag()
```

<a id="sym-1179422"></a>

## FBufferedSourceListener::OnSourceReleased

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 28 · function

```
void FBufferedSourceListener::OnSourceReleased(const int32 InSourceId)
```

AST · строки 28–44

```
30 Если (InSourceId == CurrentSourceId)
33   Объявляет — IBufferedAudioOutput::FBufferStreamEnd Params;
34   Записывает в Params.Id значение CurrentSourceId
35   Вызывает OnBufferStreamEndDelegate.ExecuteIfBound(Params)
38   Записывает в CurrentSourceId значение INDEX_NONE
41   Вызывает Stop(nullptr)
```

<a id="sym-1179423"></a>

## FBufferedSourceListener::SetBufferStreamEndDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 46 · function

```
void FBufferedSourceListener::SetBufferStreamEndDelegate(FOnBufferStreamEnd InBufferStreamEndDelegate)
```

Выполняет присваивание OnBufferStreamEndDelegate из InBufferStreamEndDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в OnBufferStreamEndDelegate значение InBufferStreamEndDelegate
```

<a id="sym-1179424"></a>

## FBufferedSourceListener::OnNewBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSourceListener.cpp, строка 52 · function

```
void FBufferedSourceListener::OnNewBuffer(const ISourceBufferListener::FOnNewBufferParams & InParams)
```

AST · строки 52–82

```
54 Если (IsStartedNonAtomic())
57   Вызывает check(InParams.AudioData)
58   Вызывает check(InParams.NumChannels > 0)
59   Вызывает check(InParams.NumSamples > 0)
60   Вызывает check(InParams.SampleRate > 0)
61   Вызывает check(InParams.SourceId >= 0)
64   Объявляет — int32 OriginalCurrentSourceId = CurrentSourceId.load(std::memory_order_relaxed);
65   Если (OriginalCurrentSourceId == INDEX_NONE)
68     Объявляет — int32 NotSetSourceId = INDEX_NONE;
69     Если (!CurrentSourceId.compare_exchange_strong(/* expected */ NotSetSourceId, /* desired */ InParams.SourceId, std::memory_order_relaxed))
71       Завершает вызов без значения
76   Объявляет — FBufferFormat NewFormat;
77   Записывает в NewFormat.NumChannels значение InParams.NumChannels
78   Записывает в NewFormat.NumSamplesPerBlock значение InParams.NumSamples
79   Записывает в NewFormat.NumSamplesPerSec значение InParams.SampleRate
80   Вызывает OnBufferReceived(NewFormat, MakeArrayView(InParams.AudioData, InParams.NumSamples))
```

<a id="sym-1179425"></a>

## FBufferedSubmixListener::FBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 12 · function

```
FBufferedSubmixListener::FBufferedSubmixListener(int32 InDefaultCircularBufferSize,bool bInZeroInputBuffer,const FString * InName)
```

AST · строки 12–21

```
13 Инициализирует — : FBufferedListenerBase{ InDefaultCircularBufferSize } , bZeroInputBuffer{ bInZeroInputBuffer } , DeviceId{ BufferedSubmixListenerPrivate::InvalidAudioDeviceId }
17 Если (InName)
19   Записывает в Name значение *InName
```

<a id="sym-1179426"></a>

## FBufferedSubmixListener::~FBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 23 · function

```
FBufferedSubmixListener::~FBufferedSubmixListener()
```

AST · строки 23–28

```
26 Вызывает check(DeviceId == BufferedSubmixListenerPrivate::InvalidAudioDeviceId)
27 Вызывает check(!IsStartedNonAtomic())
```

<a id="sym-1179427"></a>

## FBufferedSubmixListener::GetListenerName

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 30 · function

```
const FString & FBufferedSubmixListener::GetListenerName() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Name
```

<a id="sym-1179428"></a>

## FBufferedSubmixListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 35 · function

```
bool FBufferedSubmixListener::Start(FAudioDevice * InAudioDevice,USoundSubmix * InSubmix)
```

AST · строки 35–55

```
37 Если (ensure(InAudioDevice))
39   Если (TrySetStartedFlag())
41     Объявляет — USoundSubmix* QualifiedSubmix = InSubmix ? TObjectPtr<USoundSubmix>(InSubmix) : TObjectPtr<USoundSubmix>(&InAudioDevice->GetMainSubmixObject());
43     Вызывает check(IsInAudioThread() || IsInGameThread())
44     Если (ensure(IsValid(QualifiedSubmix)))
46       Вызывает InAudioDevice->RegisterSubmixBufferListener(AsShared(), *QualifiedSubmix)
47       Записывает в DeviceId значение InAudioDevice->DeviceID
48       Записывает в Submix значение QualifiedSubmix
49       Возвращает true
54 Возвращает false
```

<a id="sym-1179429"></a>

## FBufferedSubmixListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 57 · function

```
bool FBufferedSubmixListener::Start(FAudioDevice * InAudioDevice)
```

AST · строки 57–64

```
59 Если (ensure(InAudioDevice))
61   Возвращает Start(InAudioDevice, &InAudioDevice->GetMainSubmixObject())
63 Возвращает false
```

<a id="sym-1179430"></a>

## FBufferedSubmixListener::Stop

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 66 · function

```
void FBufferedSubmixListener::Stop(FAudioDevice * InAudioDevice)
```

AST · строки 66–87

```
68 Если (ensure(InAudioDevice))
70   Если (ensure(InAudioDevice->DeviceID == DeviceId))
72     Если (TryUnsetStartedFlag())
74       Вызывает check(IsInAudioThread() || IsInGameThread())
77       Если (USoundSubmix* QualifiedSubmix = Submix.Get())
79         Вызывает InAudioDevice->UnregisterSubmixBufferListener(AsShared(), *QualifiedSubmix)
82       Записывает в DeviceId значение BufferedSubmixListenerPrivate::InvalidAudioDeviceId
83       Записывает в Submix значение nullptr
```

<a id="sym-1179431"></a>

## FBufferedSubmixListener::OnNewSubmixBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/BufferedSubmixListener.cpp, строка 89 · function

```
void FBufferedSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double)
```

AST · строки 89–109

```
91 Если (IsStartedNonAtomic())
94   Объявляет — FBufferFormat NewFormat;
95   Записывает в NewFormat.NumChannels значение InNumChannels
96   Записывает в NewFormat.NumSamplesPerBlock значение InNumSamples
97   Записывает в NewFormat.NumSamplesPerSec значение InSampleRate
98   Вызывает OnBufferReceived(NewFormat, MakeArrayView(AudioData, InNumSamples))
104   Если (bZeroInputBuffer)
106     Вызывает FMemory::Memzero(AudioData, sizeof(float) * InNumSamples)
```

<a id="sym-1179432"></a>

## FDownmixedBufferedSubmixListener::FDownmixedBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 17 · function

```
FDownmixedBufferedSubmixListener::FDownmixedBufferedSubmixListener(int32 InNumOutputChannels,int32 InSampleRate,const FString * InName)
```

AST · строки 17–26

```
18 Инициализирует — : FBufferedSubmixListener{ InNumOutputChannels * InSampleRate, false, InName } , NumOutputChannels(InNumOutputChannels) , OutputSampleRate(InSampleRate) , Resampler(InNumOutputChannels)
23 Вызывает ChannelGainMap.Reserve(InNumOutputChannels * DownmixedBufferedSubmixListenerPrivate::MaxInputChannels)
24 Вызывает DownMixBuffer.Reserve(InNumOutputChannels * DownmixedBufferedSubmixListenerPrivate::MaxNumFramesPerBuffer)
25 Вызывает RateConvertedBuffer.Reserve(InNumOutputChannels * DownmixedBufferedSubmixListenerPrivate::MaxNumFramesPerBuffer)
```

<a id="sym-1179433"></a>

## FDownmixedBufferedSubmixListener::GetNumAvailableSamples

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 28 · function

```
int32 FDownmixedBufferedSubmixListener::GetNumAvailableSamples()
```

Возвращает результат GetNumBufferedSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetNumBufferedSamples()
```

<a id="sym-1179434"></a>

## FDownmixedBufferedSubmixListener::GetBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 33 · function

```
bool FDownmixedBufferedSubmixListener::GetBuffer(float * InBuffer,int32 InBufferSizeInSamples,int32 & OutSamplesWritten)
```

Возвращает результат PopBuffer с аргументами InBuffer, InBufferSizeInSamples, OutSamplesWritten. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает PopBuffer(InBuffer, InBufferSizeInSamples, OutSamplesWritten)
```

<a id="sym-1179435"></a>

## FDownmixedBufferedSubmixListener::EnableZeroInputBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 38 · function

```
void FDownmixedBufferedSubmixListener::EnableZeroInputBuffer(bool bInZeroInputBuffer)
```

Выполняет присваивание bZeroInputBuffer из bInZeroInputBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в bZeroInputBuffer значение bInZeroInputBuffer
```

<a id="sym-1179436"></a>

## FDownmixedBufferedSubmixListener::EnableSkipSilentBuffers

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 43 · function

```
void FDownmixedBufferedSubmixListener::EnableSkipSilentBuffers(bool bInSkipSilentBuffers)
```

Выполняет присваивание bSkipSilentBuffers из bInSkipSilentBuffers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bSkipSilentBuffers значение bInSkipSilentBuffers
```

<a id="sym-1179437"></a>

## FDownmixedBufferedSubmixListener::SetOutputFormat

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 48 · function

```
void FDownmixedBufferedSubmixListener::SetOutputFormat(int32 InNumOutputChannels,int32 InSampleRate)
```

AST · строки 48–63

```
50 Вызывает check(InNumOutputChannels > 0 && InNumOutputChannels <= DownmixedBufferedSubmixListenerPrivate::MaxInputChannels)
51 Вызывает check(InSampleRate > 0)
56 Вызывает PendingOutputChannels.store(InNumOutputChannels, std::memory_order_relaxed)
57 Вызывает PendingOutputSampleRate.store(InSampleRate, std::memory_order_release)
61 Объявляет — const int32 RequiredCapacity = InNumOutputChannels * InSampleRate;
62 Вызывает FlushAndEnsureCapacity(RequiredCapacity)
```

<a id="sym-1179438"></a>

## FDownmixedBufferedSubmixListener::OnNewSubmixBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/DownmixedBufferedSubmixListener.cpp, строка 65 · function

```
void FDownmixedBufferedSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double)
```

AST · строки 65–174

```
68 Объявляет — using namespace Audio;
70 Если (InNumSamples <= 0 || InNumChannels <= 0 || OutputSampleRate <= 0)
72   Завершает вызов без значения
75 Если (bSkipSilentBuffers && IsAudioBufferSilent(AudioData, InNumSamples))
77   Завершает вызов без значения
80 Если (IsStartedNonAtomic())
83   Объявляет — const int32 NewOutputSampleRate = PendingOutputSampleRate.exchange(0, std::memory_order_acquire);
84   Если (NewOutputSampleRate > 0)
86     Объявляет — const int32 NewOutputChannels = PendingOutputChannels.load(std::memory_order_relaxed);
88     Если (NewOutputChannels != NumOutputChannels)
90       Вызывает Resampler.Reset(NewOutputChannels)
93     Записывает в NumOutputChannels значение NewOutputChannels
94     Записывает в OutputSampleRate значение NewOutputSampleRate
97     Записывает в InputSampleRate значение 0
98     Записывает в NumInputChannels значение 0
102   Если (InSampleRate != InputSampleRate)
104     Вызывает Resampler.SetFrameRatio((float)InSampleRate / OutputSampleRate)
105     Записывает в InputSampleRate значение InSampleRate
109   Если (InNumChannels != NumInputChannels)
111     Вызывает check(InNumChannels <= DownmixedBufferedSubmixListenerPrivate::MaxInputChannels)
113     Объявляет — FChannelMapParams GainMapParams;
114     Записывает в GainMapParams.NumInputChannels значение InNumChannels
115     Записывает в GainMapParams.NumOutputChannels значение NumOutputChannels
116     Записывает в GainMapParams.Order значение EChannelMapOrder::OutputMajorOrder
117     Записывает в GainMapParams.MonoUpmixMethod значение EChannelMapMonoUpmixMethod::EqualPower
118     Записывает в GainMapParams.bIsCenterChannelOnly значение false
120     Вызывает Create2DChannelMap(GainMapParams, ChannelGainMap)
121     Записывает в NumInputChannels значение InNumChannels
124   Объявляет — int32 NumInputFrames = InNumSamples / InNumChannels;
125   Вызывает check(NumInputFrames <= DownmixedBufferedSubmixListenerPrivate::MaxNumFramesPerBuffer)
127   Объявляет — const float* DownmixerOutputBuffer = AudioData;
130   Если (InNumChannels != NumOutputChannels)
132     Вызывает DownMixBuffer.SetNumUninitialized(NumInputFrames * NumOutputChannels)
133     Вызывает DownmixBuffer(InNumChannels, NumOutputChannels, AudioData, DownMixBuffer.GetData(), NumInputFrames, ChannelGainMap.GetData())
134     Записывает в DownmixerOutputBuffer значение DownMixBuffer.GetData()
138   Объявляет — int32 NumOutputFrames = NumInputFrames;
139   Объявляет — const float* OutputBuffer = DownmixerOutputBuffer;
140   Если (OutputSampleRate != InSampleRate)
142     Записывает в NumOutputFrames значение Resampler.GetNumOutputFramesProducedByInputFrames(NumInputFrames)
143     Вызывает RateConvertedBuffer.SetNumUninitialized(NumOutputFrames * NumOutputChannels)
145     Объявляет — int32 NumFramesConsumed = -1;
146     Объявляет — int32 NumFramesProduced = -1;
148     Вызывает Resampler.ProcessInterleaved(TArrayView<const float>{DownmixerOutputBuffer, NumInputFrames * NumOutputChannels}, TArrayView<float>{RateConvertedBuffer.GetData(), NumOutputFrames * NumOutputChannels}, NumFramesConsumed, NumFramesProduced)
152     Записывает в OutputBuffer значение RateConvertedBuffer.GetData()
153     Записывает в NumOutputFrames значение NumFramesProduced
157   Объявляет — FBufferFormat NewFormat;
158   Записывает в NewFormat.NumChannels значение NumOutputChannels
159   Записывает в NewFormat.NumSamplesPerBlock значение NumOutputFrames * NumOutputChannels
160   Записывает в NewFormat.NumSamplesPerSec значение OutputSampleRate
161   Вызывает OnBufferReceived(NewFormat, MakeArrayView(OutputBuffer, NumOutputFrames * NumOutputChannels))
164   Вызывает OnSubmixBufferWritten.ExecuteIfBound(OutputBuffer, NumOutputFrames, NumOutputChannels)
169   Если (bZeroInputBuffer)
171     Вызывает FMemory::Memzero(AudioData, sizeof(float) * InNumSamples)
```

<a id="sym-1179439"></a>

## IAudioLink::IAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLink.cpp, строка 7 · function

```
IAudioLink::IAudioLink()
```

AST · строки 7–10

```
9 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioLink.InstanceCreated"))
```

<a id="sym-1179440"></a>

## UAudioLinkBlueprintInterface::UAudioLinkBlueprintInterface

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkBlueprintInterface.cpp, строка 7 · function

```
UAudioLinkBlueprintInterface::UAudioLinkBlueprintInterface(FObjectInitializer const & InObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : UInterface(InObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1179441"></a>

## AudioLinkFactory_Private::IsEnabled

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 13 · function

```
bool AudioLinkFactory_Private::IsEnabled()
```

AST · строки 13–18

```
15 Объявляет — static bool bAudioLinkEnabled = true;
16 Объявляет — static FAutoConsoleVariableRef CVarAudioLinkEnabled(TEXT("au.audiolink.enabled"), bAudioLinkEnabled, TEXT("Enable AudioLink"), ECVF_Default);
17 Возвращает bAudioLinkEnabled
```

<a id="sym-1179442"></a>

## IAudioLinkFactory::IAudioLinkFactory

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 21 · function

```
IAudioLinkFactory::IAudioLinkFactory()
```

AST · строки 21–31

```
23 Если (AudioLinkFactory_Private::IsEnabled())
25   Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
27 Иначе
29   Вызывает UE_LOGF(LogAudioLink, Warning, "AudioLink is disabled, au.audiolink.enabled=0. Not registering factory.")
```

<a id="sym-1179443"></a>

## IAudioLinkFactory::~IAudioLinkFactory

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 33 · function

```
IAudioLinkFactory::~IAudioLinkFactory()
```

AST · строки 33–36

```
35 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1179444"></a>

## IAudioLinkFactory::CreateSourceBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 38 · function

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreateSourceBufferListener(const FSourceBufferListenerCreateParams & InSourceCreateParams)
```

AST · строки 38–47

```
40 Объявляет — auto SourceBufferListenerSP = MakeShared<FBufferedSourceListener, ESPMode::ThreadSafe>(InSourceCreateParams.SizeOfBufferInFrames);
41 Если (!InSourceCreateParams.AudioComponent.IsExplicitlyNull())
43   Вызывает check(IsInGameThread())
44   Вызывает InSourceCreateParams.AudioComponent->SetSourceBufferListener(SourceBufferListenerSP, InSourceCreateParams.bShouldZeroBuffer)
46 Возвращает SourceBufferListenerSP
```

<a id="sym-1179445"></a>

## IAudioLinkFactory::CreatePushableBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 49 · function

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreatePushableBufferListener(const FPushedBufferListenerCreateParams & InPushableCreateParams)
```

AST · строки 49–79

```
52 Операция — struct FPushableSourceBufferListener : FBufferedSourceListener, IPushableAudioOutput { using FBufferedSourceListener::FBufferedSourceListener; IPushableAudioOutput* GetPushableInterface() override { return this; } const IPushableAudioOutput* GetPushableInterface() const { return this; } void PushNewBuffer(const IPushableAudioOutput::FOnNewBufferParams& InNewBuffer) override { ISourceBufferListener::FOnNewBufferParams Params; Params.AudioData = InNewBuffer.AudioData; Params.NumChannels = InNewBuffer.NumChannels; Params.NumSamples = InNewBuffer.NumSamples; Params.SourceId = InNewBuffer.Id; Params.SampleRate = InNewBuffer.SampleRate; static_cast<ISourceBufferListener*>(this)->OnNewBuffer(Params); } void LastBuffer(int32 InId) override { static_cast<ISourceBufferListener*>(this)->OnSourceReleased(InId); } }
76 Объявляет — auto SourceBufferListenerSP = MakeShared<FPushableSourceBufferListener, ESPMode::ThreadSafe>(InPushableCreateParams.SizeOfBufferInFrames);
78 Возвращает SourceBufferListenerSP
```

<a id="sym-1179446"></a>

## IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::GetPushableInterface

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 56 · function

```
IPushableAudioOutput * IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::GetPushableInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 56–56

```
56 Возвращает this
```

<a id="sym-1179447"></a>

## IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::GetPushableInterface

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 57 · function

```
const IPushableAudioOutput * IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::GetPushableInterface() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 57–57

```
57 Возвращает this
```

<a id="sym-1179448"></a>

## IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::PushNewBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 59 · function

```
void IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::PushNewBuffer(const IPushableAudioOutput::FOnNewBufferParams & InNewBuffer)
```

AST · строки 59–68

```
61 Объявляет — ISourceBufferListener::FOnNewBufferParams Params;
62 Записывает в Params.AudioData значение InNewBuffer.AudioData
63 Записывает в Params.NumChannels значение InNewBuffer.NumChannels
64 Записывает в Params.NumSamples значение InNewBuffer.NumSamples
65 Записывает в Params.SourceId значение InNewBuffer.Id
66 Записывает в Params.SampleRate значение InNewBuffer.SampleRate
67 Вызывает static_cast<ISourceBufferListener*>(this)->OnNewBuffer(Params)
```

<a id="sym-1179449"></a>

## IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::LastBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 70 · function

```
void IAudioLinkFactory::CreatePushableBufferListener::FPushableSourceBufferListener::LastBuffer(int32 InId)
```

AST · строки 70–73

```
72 Вызывает static_cast<ISourceBufferListener*>(this)->OnSourceReleased(InId)
```

<a id="sym-1179450"></a>

## IAudioLinkFactory::CreateSubmixBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 81 · function

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreateSubmixBufferListener(const FSubmixBufferListenerCreateParams & InSubmixCreateParams)
```

AST · строки 81–85

```
83 Объявляет — const FString ListenerName = FString::Format(TEXT("IAudioLinkFactory:{0}"), { *GetFactoryName().ToString() });
84 Возвращает MakeShared<FBufferedSubmixListener, ESPMode::ThreadSafe>(InSubmixCreateParams.SizeOfBufferInFrames, InSubmixCreateParams.bShouldZeroBuffer, &ListenerName)
```

<a id="sym-1179451"></a>

## IAudioLinkFactory::GetAllRegisteredFactories

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 87 · function

```
TArray<IAudioLinkFactory * > IAudioLinkFactory::GetAllRegisteredFactories()
```

AST · строки 87–91

```
89 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
90 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<IAudioLinkFactory>(GetModularFeatureName())
```

<a id="sym-1179452"></a>

## IAudioLinkFactory::GetAllRegisteredFactoryNames

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 93 · function

```
TArray<FName> IAudioLinkFactory::GetAllRegisteredFactoryNames()
```

AST · строки 93–98

```
95 Объявляет — TArray<FName> Names;
96 Вызывает Algo::Transform(GetAllRegisteredFactories(), Names, [](IAudioLinkFactory* Factory) { return Factory->GetFactoryName(); })
97 Возвращает Names
```

<a id="sym-1179453"></a>

## IAudioLinkFactory::GetAllRegisteredFactoryNames::__anon16e89aa80102

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 96 · function

```
IAudioLinkFactory::GetAllRegisteredFactoryNames::__anon16e89aa80102(IAudioLinkFactory* Factory)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает Factory->GetFactoryName()
```

<a id="sym-1179454"></a>

## IAudioLinkFactory::FindFactory

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 100 · function

```
IAudioLinkFactory * IAudioLinkFactory::FindFactory(const FName InFactoryImplName)
```

AST · строки 100–108

```
102 Объявляет — TArray<IAudioLinkFactory*> Factories = GetAllRegisteredFactories();
103 Если (IAudioLinkFactory** Found = Factories.FindByPredicate([InFactoryImplName](IAudioLinkFactory* Factory) { return Factory->GetFactoryName() == InFactoryImplName; }))
105   Возвращает *Found
107 Возвращает nullptr
```

<a id="sym-1179455"></a>

## IAudioLinkFactory::FindFactory::__anon16e89aa80202

Source/Runtime/AudioLink/AudioLinkEngine/Private/IAudioLinkFactory.cpp, строка 103 · function

```
IAudioLinkFactory::FindFactory::__anon16e89aa80202(IAudioLinkFactory* Factory)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [InFactoryImplName]
103 Возвращает Factory->GetFactoryName() == InFactoryImplName
```

<a id="sym-1179456"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioLink/AudioLinkEngine/Public/AudioLinkLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioLink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1179457"></a>

## FLockingCircularSampleBuffer::FLockingCircularSampleBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 18 · function

```
FLockingCircularSampleBuffer::FLockingCircularSampleBuffer(int32 InInitialCapacity)
```

Передаёт управление SetCapacity с аргументами InInitialCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает SetCapacity(InInitialCapacity)
```

<a id="sym-1179458"></a>

## FLockingCircularSampleBuffer::GetCriticialSection

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 24 · function

```
FCriticalSection & FLockingCircularSampleBuffer::GetCriticialSection()
```

Границы Ctags · строки 24–24

```
24 Возвращает CS
```

<a id="sym-1179459"></a>

## FLockingCircularSampleBuffer::GetCriticialSection

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 25 · function

```
const FCriticalSection & FLockingCircularSampleBuffer::GetCriticialSection() const
```

Границы Ctags · строки 25–25

```
25 Возвращает CS
```

<a id="sym-1179460"></a>

## FLockingCircularSampleBuffer::SetCapacity

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 28 · function

```
void FLockingCircularSampleBuffer::SetCapacity(int32 InCapacity)
```

AST · строки 28–44

```
30 Вызывает check(InCapacity > 1)
32 Если (!FMath::IsPowerOfTwo(InCapacity))
34   Записывает в InCapacity значение FMath::RoundUpToPowerOfTwo(InCapacity)
37 Объявляет — FScopeLock Lock(&CS);
38 Вызывает Buffer.SetNumZeroed(InCapacity, EAllowShrinking::Yes)
39 Записывает в Mask значение InCapacity - 1
40 Записывает в Read значение 0
41 Записывает в Write значение 0
43 Вызывает check(Mask != 0)
```

<a id="sym-1179461"></a>

## FLockingCircularSampleBuffer::GetCapacity

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 45 · function

```
int32 FLockingCircularSampleBuffer::GetCapacity() const
```

AST · строки 45–49

```
47 Объявляет — FScopeLock Lock(&CS);
48 Возвращает Buffer.Num()
```

<a id="sym-1179462"></a>

## FLockingCircularSampleBuffer::Num

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 50 · function

```
int32 FLockingCircularSampleBuffer::Num() const
```

AST · строки 50–54

```
52 Объявляет — FScopeLock Lock(&CS);
53 Возвращает Write - Read
```

<a id="sym-1179463"></a>

## FLockingCircularSampleBuffer::Remainder

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 57 · function

```
int32 FLockingCircularSampleBuffer::Remainder() const
```

AST · строки 57–61

```
59 Объявляет — FScopeLock Lock(&CS);
60 Возвращает Buffer.Num() - Num()
```

<a id="sym-1179464"></a>

## FLockingCircularSampleBuffer::Push

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 63 · function

```
int32 FLockingCircularSampleBuffer::Push(const float * InBuffer,int32 InSize)
```

AST · строки 63–72

```
65 Объявляет — int32 CanPush = FMath::Min(Remainder(), InSize);
66 Объявляет — FScopeLock Lock(&CS);
67 Цикл — for (int32 i = 0; i < CanPush; ++i)
69   Вызывает Enqueue(InBuffer[i])
71 Возвращает CanPush
```

<a id="sym-1179465"></a>

## FLockingCircularSampleBuffer::Pop

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 73 · function

```
int32 FLockingCircularSampleBuffer::Pop(float * OutBuffer,int32 InNumSamples)
```

AST · строки 73–82

```
75 Объявляет — int32 CanPop = FMath::Min(Num(), InNumSamples);
76 Объявляет — FScopeLock Lock(&CS);
77 Цикл — for (int32 i = 0; i < CanPop; ++i)
79   Записывает в OutBuffer[i] значение Dequeue()
81 Возвращает CanPop
```

<a id="sym-1179466"></a>

## FLockingCircularSampleBuffer::PushZeros

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 84 · function

```
int32 FLockingCircularSampleBuffer::PushZeros(int32 InNumSamplesOfSilence)
```

AST · строки 84–93

```
86 Объявляет — int32 CanPush = FMath::Min(Remainder(), InNumSamplesOfSilence);
87 Объявляет — FScopeLock Lock(&CS);
88 Цикл — for (int32 i = 0; i < CanPush; ++i)
90   Вызывает Enqueue(0.f)
92 Возвращает CanPush
```

<a id="sym-1179467"></a>

## FLockingCircularSampleBuffer::Flush

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 96 · function

```
void FLockingCircularSampleBuffer::Flush()
```

AST · строки 96–101

```
98 Объявляет — FScopeLock Lock(&CS);
99 Записывает в Read значение 0
100 Записывает в Write значение 0
```

<a id="sym-1179468"></a>

## FLockingCircularSampleBuffer::EnsureCapacity

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 105 · function

```
void FLockingCircularSampleBuffer::EnsureCapacity(int32 InMinCapacity)
```

AST · строки 105–122

```
107 Вызывает check(InMinCapacity > 1)
109 Если (!FMath::IsPowerOfTwo(InMinCapacity))
111   Записывает в InMinCapacity значение FMath::RoundUpToPowerOfTwo(InMinCapacity)
114 Объявляет — FScopeLock Lock(&CS);
115 Если (InMinCapacity > Buffer.Num())
117   Вызывает Buffer.SetNumZeroed(InMinCapacity, EAllowShrinking::No)
118   Записывает в Mask значение InMinCapacity - 1
120 Записывает в Read значение 0
121 Записывает в Write значение 0
```

<a id="sym-1179469"></a>

## FLockingCircularSampleBuffer::Enqueue

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 132 · function

```
void FLockingCircularSampleBuffer::Enqueue(const float InFloat)
```

AST · строки 132–135

```
134 Записывает в Buffer[Write++ & Mask] значение InFloat
```

<a id="sym-1179470"></a>

## FLockingCircularSampleBuffer::Dequeue

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 136 · function

```
float FLockingCircularSampleBuffer::Dequeue()
```

AST · строки 136–139

```
138 Возвращает Buffer[Read++ & Mask]
```

<a id="sym-1179471"></a>

## FBufferedListenerBase::FBufferedListenerBase

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 147 · prototype

```
FBufferedListenerBase::FBufferedListenerBase(int32 InDefaultCircularBufferSize)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179402)

<a id="sym-1179472"></a>

## FBufferedListenerBase::~FBufferedListenerBase

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 148 · prototype

```
FBufferedListenerBase::~FBufferedListenerBase()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179473"></a>

## FBufferedListenerBase::PopBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 151 · prototype

```
bool FBufferedListenerBase::PopBuffer(float * InBuffer,int32 InBufferSizeInSamples,int32 & OutSamplesWritten)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179403)

Комментарий исходника

```
~ Begin IBufferedAudioOutput
```

<a id="sym-1179474"></a>

## FBufferedListenerBase::GetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 152 · prototype

```
bool FBufferedListenerBase::GetFormat(IBufferedAudioOutput::FBufferFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179404)

<a id="sym-1179475"></a>

## FBufferedListenerBase::Reserve

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 153 · prototype

```
void FBufferedListenerBase::Reserve(int32 InNumSamplesToReserve,int32 InNumSamplesOfSilence)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179414)

<a id="sym-1179476"></a>

## FBufferedListenerBase::SetFormatKnownDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 154 · prototype

```
void FBufferedListenerBase::SetFormatKnownDelegate(FOnFormatKnown InFormatKnownDelegate)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179405)

<a id="sym-1179477"></a>

## FBufferedListenerBase::SetBufferStreamEndDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 155 · function

```
void FBufferedListenerBase::SetBufferStreamEndDelegate(FOnBufferStreamEnd)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1179478"></a>

## FBufferedListenerBase::OnBufferReceived

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 159 · prototype

```
void FBufferedListenerBase::OnBufferReceived(const FBufferFormat & InFormat,TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179406)

Комментарий исходника

```
* Common path to receive a new buffer, call from derived classes */
```

<a id="sym-1179479"></a>

## FBufferedListenerBase::ResetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 162 · prototype

```
void FBufferedListenerBase::ResetFormat()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179407)

Комментарий исходника

```
* Reset the format of the buffer */
```

<a id="sym-1179480"></a>

## FBufferedListenerBase::SetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 165 · prototype

```
void FBufferedListenerBase::SetFormat(const FBufferFormat & InFormat)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179408)

Комментарий исходника

```
* Set the format of the buffer */
```

<a id="sym-1179481"></a>

## FBufferedListenerBase::IsStartedNonAtomic

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 168 · prototype

```
bool FBufferedListenerBase::IsStartedNonAtomic() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179409)

Комментарий исходника

```
* Ask if the started flag has been set. Note this is non-atomic, as it could change during the call */
```

<a id="sym-1179482"></a>

## FBufferedListenerBase::TrySetStartedFlag

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 171 · prototype

```
bool FBufferedListenerBase::TrySetStartedFlag()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179410)

Комментарий исходника

```
* Attempt to set our state to started. Not this can fail if we're already started. */
```

<a id="sym-1179483"></a>

## FBufferedListenerBase::TryUnsetStartedFlag

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 174 · prototype

```
bool FBufferedListenerBase::TryUnsetStartedFlag()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179411)

Комментарий исходника

```
* Attempt to set started to false. This can fail if we're already stopped. */
```

<a id="sym-1179484"></a>

## FBufferedListenerBase::TrySetStoppingFlag

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 176 · prototype

```
bool FBufferedListenerBase::TrySetStoppingFlag()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179412)

<a id="sym-1179485"></a>

## FBufferedListenerBase::GetNumBufferedSamples

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 179 · prototype

```
int32 FBufferedListenerBase::GetNumBufferedSamples()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179415)

Комментарий исходника

```
* Return the number of samples able to be popped off the queue */
```

<a id="sym-1179486"></a>

## FBufferedListenerBase::FlushAndResetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 182 · prototype

```
void FBufferedListenerBase::FlushAndResetFormat()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179416)

Комментарий исходника

```
* Flush the circular buffer and reset the known format so OnFormatKnown re-fires on the next buffer */
```

<a id="sym-1179487"></a>

## FBufferedListenerBase::FlushAndEnsureCapacity

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 185 · prototype

```
void FBufferedListenerBase::FlushAndEnsureCapacity(int32 InMinCapacity)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179417)

Комментарий исходника

```
* Flush the circular buffer, grow capacity if needed (never shrinks), and reset format */
```

<a id="sym-1179488"></a>

## FBufferedListenerBase::PushSilence

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedListenerBase.h, строка 188 · prototype

```
void FBufferedListenerBase::PushSilence(int32 InNumSamplesOfSilence)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179413)

<a id="sym-1179489"></a>

## FBufferedSourceListener::FBufferedSourceListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 15 · prototype

```
FBufferedSourceListener::FBufferedSourceListener(int32 InDefaultCircularBufferSize)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179418)

<a id="sym-1179490"></a>

## FBufferedSourceListener::~FBufferedSourceListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 16 · prototype

```
FBufferedSourceListener::~FBufferedSourceListener()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179419)

<a id="sym-1179491"></a>

## FBufferedSourceListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 23 · prototype

```
bool FBufferedSourceListener::Start(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179420)

Комментарий исходника

```
@param  InDevice Audio Device to register this listener with.

@return  success true, false otherwise.
```

<a id="sym-1179492"></a>

## FBufferedSourceListener::Stop

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 26 · prototype

```
void FBufferedSourceListener::Stop(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179421)

Комментарий исходника

```
Stop the buffer by unregistering the buffer listener
```

<a id="sym-1179493"></a>

## FBufferedSourceListener::OnNewBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 30 · prototype

```
void FBufferedSourceListener::OnNewBuffer(const ISourceBufferListener::FOnNewBufferParams & InParams)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179424)

Комментарий исходника

```
~ Begin ISourceBufferListener
```

<a id="sym-1179494"></a>

## FBufferedSourceListener::OnSourceReleased

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 31 · prototype

```
void FBufferedSourceListener::OnSourceReleased(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179422)

<a id="sym-1179495"></a>

## FBufferedSourceListener::SetBufferStreamEndDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSourceListener.h, строка 35 · prototype

```
void FBufferedSourceListener::SetBufferStreamEndDelegate(FOnBufferStreamEnd InBufferStreamEndDelegate)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179423)

Комментарий исходника

```
~ Begin IBufferedAudioOutput
```

<a id="sym-1179496"></a>

## FBufferedSubmixListener::FBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 19 · prototype

```
FBufferedSubmixListener::FBufferedSubmixListener(int32 InDefaultCircularBufferSize,bool bInZeroInputBuffer,const FString * InName)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179425)

Комментарий исходника

```
Constructor
@param  InDefaultCircularBufferSize: Size of the circular buffer in samples by default.
@param  bInZeroInputBuffer: If set, AudioData input buffer will be zeroed out after data is queued
@param  InName(Optional): Optional name to track listener lifetime with.
```

<a id="sym-1179497"></a>

## FBufferedSubmixListener::~FBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 21 · prototype

```
FBufferedSubmixListener::~FBufferedSubmixListener()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179426)

<a id="sym-1179498"></a>

## FBufferedSubmixListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 30 · prototype

```
bool FBufferedSubmixListener::Start(FAudioDevice * InDevice,USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179428)

Комментарий исходника

```
Starts the Submix buffer listener by registering it with the passed in Audio Device.
@param  InDevice: Audio Device to register this submix listener with.
@param  InSubmix: The submix being listened to (default is main output)

@return  success true, false otherwise.
```

<a id="sym-1179499"></a>

## FBufferedSubmixListener::Start

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 32 · prototype

```
bool FBufferedSubmixListener::Start(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179429)

Комментарий исходника

```
~ Begin IBufferedAudioOutput
```

<a id="sym-1179500"></a>

## FBufferedSubmixListener::Stop

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 33 · prototype

```
void FBufferedSubmixListener::Stop(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179430)

<a id="sym-1179501"></a>

## FBufferedSubmixListener::OnNewSubmixBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 38 · prototype

```
void FBufferedSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179431)

Комментарий исходника

```
~ Begin ISubmixBufferListener
```

<a id="sym-1179502"></a>

## FBufferedSubmixListener::GetListenerName

Source/Runtime/AudioLink/AudioLinkEngine/Public/BufferedSubmixListener.h, строка 39 · prototype

```
const FString & FBufferedSubmixListener::GetListenerName() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179427)

<a id="sym-1179503"></a>

## FDownmixedBufferedSubmixListener::FDownmixedBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 21 · prototype

```
FDownmixedBufferedSubmixListener::FDownmixedBufferedSubmixListener(int32 InNumOutputChannels,int32 InSampleRate,const FString * InName)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179432)

Комментарий исходника

```
Constructor
@param  InNumOutputChannels: channel config for output
@param  InSampleRate: Desired sample rate
@param  InName(Optional): Optional name to track listener lifetime with.
```

<a id="sym-1179504"></a>

## FDownmixedBufferedSubmixListener::~FDownmixedBufferedSubmixListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 23 · function

```
FDownmixedBufferedSubmixListener::~FDownmixedBufferedSubmixListener()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1179505"></a>

## FDownmixedBufferedSubmixListener::DECLARE_DELEGATE_ThreeParams

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 26 · prototype

```
FDownmixedBufferedSubmixListener::DECLARE_DELEGATE_ThreeParams(FOnSubmixBufferWritten,const float *,int32,int32)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubmixBufferWritten,const float *,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1179506"></a>

## FDownmixedBufferedSubmixListener::GetNumAvailableSamples

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 32 · prototype

```
int32 FDownmixedBufferedSubmixListener::GetNumAvailableSamples()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179433)

Комментарий исходника

```
Query the number of samples waiting in the queue
@return total number of samples, e.g. for 480 frames of 2 channels, would return 960
```

<a id="sym-1179507"></a>

## FDownmixedBufferedSubmixListener::GetBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 41 · prototype

```
bool FDownmixedBufferedSubmixListener::GetBuffer(float * InBuffer,int32 InBufferSizeInSamples,int32 & OutSamplesWritten)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179434)

Комментарий исходника

```
Retrieve samples from the queue
@param  InBuffer: memory provided by the caller to copy samples into
@param  InBufferSizeInSamples: total number of samples to be retrieved, frame count * channel count
@param  OutSamplesWritten: total number of samples written into the provided buffer

@return if the queue is still active, it will return true, otherwise, return indicates if there are more samples in the queue
```

<a id="sym-1179508"></a>

## FDownmixedBufferedSubmixListener::EnableZeroInputBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 48 · prototype

```
void FDownmixedBufferedSubmixListener::EnableZeroInputBuffer(bool bInZeroInputBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179435)

Комментарий исходника

```
If set to true, AudioData input buffer will be zeroed out after data is queued.
NOTE: Only set this to true if you can be sure that this is the only listener registered on this Submix.
As such, listeners after this will have a silent buffer and the Submix may be considered disabled if bAutoDisable is on for that Submix. Use with caution. 
@param  bInZeroInputBuffer: bool value to set bZeroInputBuffer to
```

<a id="sym-1179509"></a>

## FDownmixedBufferedSubmixListener::EnableSkipSilentBuffers

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 53 · prototype

```
void FDownmixedBufferedSubmixListener::EnableSkipSilentBuffers(bool bInSkipSilentBuffers)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179436)

Комментарий исходника

```
If set to true, only buffers that contain at least one non-silent sample will be written to the circular buffer.
@param  bInSkipSilentBuffers: bool value to set bSkipSilentBuffers to
```

<a id="sym-1179510"></a>

## FDownmixedBufferedSubmixListener::SetOutputFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 65 · prototype

```
void FDownmixedBufferedSubmixListener::SetOutputFormat(int32 InNumOutputChannels,int32 InSampleRate)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179437)

Комментарий исходника

```
Change the output format of the listener. Safe to call from any thread.
Flushes the circular buffer immediately so that subsequent PopBuffer()
calls will not return stale data in the old format.
The audio render thread will pick up the new format on the next
OnNewSubmixBuffer() callback and rebuild internal DSP state accordingly.
Callers should expect up to one buffer period of silence after the transition.

@param  InNumOutputChannels: New output channel count (max 8)
@param  InSampleRate: New output sample rate
```

<a id="sym-1179511"></a>

## FDownmixedBufferedSubmixListener::OnNewSubmixBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/DownmixedBufferedSubmixListener.h, строка 69 · prototype

```
void FDownmixedBufferedSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179438)

Комментарий исходника

```
~ Begin ISubmixBufferListener
```

<a id="sym-1179512"></a>

## IAudioLink::IAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 16 · prototype

```
IAudioLink::IAudioLink()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179439)

<a id="sym-1179513"></a>

## IAudioLink::~IAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 18 · prototype

```
IAudioLink::~IAudioLink()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179514"></a>

## IAudioLinkSourcePushed::IAudioLinkSourcePushed

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 27 · prototype

```
IAudioLinkSourcePushed::IAudioLinkSourcePushed()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179515"></a>

## IAudioLinkSourcePushed::~IAudioLinkSourcePushed

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 29 · prototype

```
IAudioLinkSourcePushed::~IAudioLinkSourcePushed()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179516"></a>

## IAudioLinkSourcePushed::OnUpdateWorldState

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 35 · prototype

```
void IAudioLinkSourcePushed::OnUpdateWorldState(const FOnUpdateWorldStateParams &)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179517"></a>

## IAudioLinkSourcePushed::OnNewBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 42 · prototype

```
void IAudioLinkSourcePushed::OnNewBuffer(const FOnNewBufferParams &)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179518"></a>

## IAudioLinkSourcePushed::OnSourceDone

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 44 · prototype

```
void IAudioLinkSourcePushed::OnSourceDone(const int32 SourceId)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179519"></a>

## IAudioLinkSourcePushed::OnSourceReleased

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 46 · prototype

```
void IAudioLinkSourcePushed::OnSourceReleased(const int32 SourceId)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179520"></a>

## IAudioLinkSynchronizer::IAudioLinkSynchronizer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 57 · prototype

```
IAudioLinkSynchronizer::IAudioLinkSynchronizer()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179521"></a>

## IAudioLinkSynchronizer::~IAudioLinkSynchronizer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 59 · prototype

```
IAudioLinkSynchronizer::~IAudioLinkSynchronizer()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179522"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 61 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE(FOnSuspend)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSuspend). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1179523"></a>

## IAudioLinkSynchronizer::RegisterSuspendDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 62 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterSuspendDelegate(const FOnSuspend::FDelegate &)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179524"></a>

## IAudioLinkSynchronizer::RemoveSuspendDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 63 · prototype

```
bool IAudioLinkSynchronizer::RemoveSuspendDelegate(const FDelegateHandle &)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179525"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 65 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE(FOnResume)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnResume). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1179526"></a>

## IAudioLinkSynchronizer::RegisterResumeDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 66 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterResumeDelegate(const FOnResume::FDelegate &)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179527"></a>

## IAudioLinkSynchronizer::RemoveResumeDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 67 · prototype

```
bool IAudioLinkSynchronizer::RemoveResumeDelegate(const FDelegateHandle &)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179528"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 97 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOpenStream,const FOnOpenStreamParams &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpenStream,const FOnOpenStreamParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179529"></a>

## IAudioLinkSynchronizer::RegisterOpenStreamDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 98 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterOpenStreamDelegate(const FOnOpenStream::FDelegate &)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179530"></a>

## IAudioLinkSynchronizer::RemoveOpenStreamDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 99 · prototype

```
bool IAudioLinkSynchronizer::RemoveOpenStreamDelegate(const FDelegateHandle &)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179531"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 101 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE(FOnCloseStream)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCloseStream). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1179532"></a>

## IAudioLinkSynchronizer::RegisterCloseStreamDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 102 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterCloseStreamDelegate(const FOnCloseStream::FDelegate &)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179533"></a>

## IAudioLinkSynchronizer::RemoveCloseStreamDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 103 · prototype

```
bool IAudioLinkSynchronizer::RemoveCloseStreamDelegate(const FDelegateHandle &)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179534"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 111 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBeginRender,const FOnRenderParams &)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeginRender,const FOnRenderParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179535"></a>

## IAudioLinkSynchronizer::RegisterBeginRenderDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 112 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterBeginRenderDelegate(const FOnBeginRender::FDelegate &)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179536"></a>

## IAudioLinkSynchronizer::RemoveBeginRenderDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 113 · prototype

```
bool IAudioLinkSynchronizer::RemoveBeginRenderDelegate(const FDelegateHandle &)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179537"></a>

## IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 115 · prototype

```
IAudioLinkSynchronizer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEndRender,const FOnRenderParams &)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndRender,const FOnRenderParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179538"></a>

## IAudioLinkSynchronizer::RegisterEndRenderDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 116 · prototype

```
FDelegateHandle IAudioLinkSynchronizer::RegisterEndRenderDelegate(const FOnEndRender::FDelegate &)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179539"></a>

## IAudioLinkSynchronizer::RemoveEndRenderDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 117 · prototype

```
bool IAudioLinkSynchronizer::RemoveEndRenderDelegate(const FDelegateHandle &)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179540"></a>

## IAudioLinkSynchronizer::GetCachedOpenStreamParams

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLink.h, строка 123 · function

```
TOptional<FOnOpenStreamParams> IAudioLinkSynchronizer::GetCachedOpenStreamParams() const
```

AST · строки 123–123

```
123 Возвращает {}
```

<a id="sym-1179541"></a>

## IAudioLinkBlueprintInterface::SetLinkSound

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkBlueprintInterface.h, строка 27 · prototype

```
void IAudioLinkBlueprintInterface::SetLinkSound(USoundBase * NewSound)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179542"></a>

## IAudioLinkBlueprintInterface::PlayLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkBlueprintInterface.h, строка 30 · prototype

```
void IAudioLinkBlueprintInterface::PlayLink(float StartTime=0.0f)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179543"></a>

## IAudioLinkBlueprintInterface::StopLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkBlueprintInterface.h, строка 34 · prototype

```
void IAudioLinkBlueprintInterface::StopLink()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179544"></a>

## IAudioLinkBlueprintInterface::IsLinkPlaying

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkBlueprintInterface.h, строка 37 · prototype

```
bool IAudioLinkBlueprintInterface::IsLinkPlaying() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179545"></a>

## IAudioLinkFactory::IAudioLinkFactory

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 24 · prototype

```
IAudioLinkFactory::IAudioLinkFactory()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179442)

Комментарий исходника

```
Constructor will auto register this instance.
```

<a id="sym-1179546"></a>

## IAudioLinkFactory::~IAudioLinkFactory

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 27 · prototype

```
IAudioLinkFactory::~IAudioLinkFactory()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179443)

Комментарий исходника

```
Destructor will auto unregister this instance.
```

<a id="sym-1179547"></a>

## IAudioLinkFactory::GetFactoryName

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 33 · prototype

```
FName IAudioLinkFactory::GetFactoryName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179548"></a>

## IAudioLinkFactory::GetSettingsClass

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 40 · prototype

```
TSubclassOf<UAudioLinkSettingsAbstract> IAudioLinkFactory::GetSettingsClass() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179549"></a>

## IAudioLinkFactory::CreateSourceBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 49 · prototype

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreateSourceBufferListener(const FSourceBufferListenerCreateParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179444)

<a id="sym-1179550"></a>

## IAudioLinkFactory::CreatePushableBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 56 · prototype

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreatePushableBufferListener(const FPushedBufferListenerCreateParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179445)

<a id="sym-1179551"></a>

## IAudioLinkFactory::CreateSubmixBufferListener

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 63 · prototype

```
FSharedBufferedOutputPtr IAudioLinkFactory::CreateSubmixBufferListener(const FSubmixBufferListenerCreateParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179450)

<a id="sym-1179552"></a>

## IAudioLinkFactory::CreateSubmixAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 80 · prototype

```
TUniquePtr<IAudioLink> IAudioLinkFactory::CreateSubmixAudioLink(const FAudioLinkSubmixCreateArgs & InCreateArgs)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179553"></a>

## IAudioLinkFactory::CreateSourceAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 97 · prototype

```
TUniquePtr<IAudioLink> IAudioLinkFactory::CreateSourceAudioLink(const FAudioLinkSourceCreateArgs &)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179554"></a>

## IAudioLinkFactory::CreateSourcePushedAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 109 · prototype

```
FAudioLinkSourcePushedSharedPtr IAudioLinkFactory::CreateSourcePushedAudioLink(const FAudioLinkSourcePushedCreateArgs &)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179555"></a>

## IAudioLinkFactory::CreateSynchronizerAudioLink

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 116 · prototype

```
FAudioLinkSynchronizerSharedPtr IAudioLinkFactory::CreateSynchronizerAudioLink()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179556"></a>

## IAudioLinkFactory::GetModularFeatureName

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 123 · function

```
FName IAudioLinkFactory::GetModularFeatureName()
```

AST · строки 123–127

```
125 Объявляет — static FName FeatureName = FName("AudioLink Factory");
126 Возвращает FeatureName
```

<a id="sym-1179557"></a>

## IAudioLinkFactory::GetAllRegisteredFactories

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 133 · prototype

```
TArray<IAudioLinkFactory * > IAudioLinkFactory::GetAllRegisteredFactories()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179451)

Комментарий исходника

```
Gets all registered factory instances.
@return Array of all factories.
```

<a id="sym-1179558"></a>

## IAudioLinkFactory::GetAllRegisteredFactoryNames

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 139 · prototype

```
TArray<FName> IAudioLinkFactory::GetAllRegisteredFactoryNames()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179452)

Комментарий исходника

```
Gets all registered factory names
@return Array of all factory names
```

<a id="sym-1179559"></a>

## IAudioLinkFactory::FindFactory

Source/Runtime/AudioLink/AudioLinkEngine/Public/IAudioLinkFactory.h, строка 145 · prototype

```
IAudioLinkFactory * IAudioLinkFactory::FindFactory(const FName InFactoryName)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179454)

Комментарий исходника

```
Gets all registered factory names
@return Array of all factory names
```

<a id="sym-1179560"></a>

## IPushableAudioOutput::PushNewBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 21 · prototype

```
void IPushableAudioOutput::PushNewBuffer(const FOnNewBufferParams &)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179561"></a>

## IPushableAudioOutput::LastBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 22 · prototype

```
void IPushableAudioOutput::LastBuffer(int32 InId)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179562"></a>

## IBufferedAudioOutput::IBufferedAudioOutput

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 33 · prototype

```
IBufferedAudioOutput::IBufferedAudioOutput()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179563"></a>

## IBufferedAudioOutput::~IBufferedAudioOutput

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 36 · prototype

```
IBufferedAudioOutput::~IBufferedAudioOutput()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179564"></a>

## IBufferedAudioOutput::FBufferFormat::operator ==

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 47 · function

```
bool IBufferedAudioOutput::FBufferFormat::operator ==(const FBufferFormat & InRhs) const
```

AST · строки 47–52

```
49 Возвращает InRhs.NumChannels == NumChannels && InRhs.NumSamplesPerBlock == NumSamplesPerBlock && InRhs.NumSamplesPerSec == NumSamplesPerSec
```

<a id="sym-1179565"></a>

## IBufferedAudioOutput::DECLARE_DELEGATE_OneParam

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 56 · prototype

```
IBufferedAudioOutput::DECLARE_DELEGATE_OneParam(FOnFormatKnown,FBufferFormat)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFormatKnown,FBufferFormat). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179566"></a>

## IBufferedAudioOutput::SetFormatKnownDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 57 · prototype

```
void IBufferedAudioOutput::SetFormatKnownDelegate(FOnFormatKnown InFormatKnownDelegate)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179567"></a>

## IBufferedAudioOutput::DECLARE_DELEGATE_OneParam

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 68 · prototype

```
IBufferedAudioOutput::DECLARE_DELEGATE_OneParam(FOnBufferStreamEnd,FBufferStreamEnd)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBufferStreamEnd,FBufferStreamEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1179568"></a>

## IBufferedAudioOutput::SetBufferStreamEndDelegate

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 69 · prototype

```
void IBufferedAudioOutput::SetBufferStreamEndDelegate(FOnBufferStreamEnd InBufferStreamEndDelegate)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179569"></a>

## IBufferedAudioOutput::Start

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 71 · prototype

```
bool IBufferedAudioOutput::Start(FAudioDevice * InAudioDevice)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179570"></a>

## IBufferedAudioOutput::Stop

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 72 · prototype

```
void IBufferedAudioOutput::Stop(FAudioDevice * InAudioDevice)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179571"></a>

## IBufferedAudioOutput::PopBuffer

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 83 · prototype

```
bool IBufferedAudioOutput::PopBuffer(float * InBuffer,int32 InBufferSizeInSamples,int32 & OutSamplesWritten)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179572"></a>

## IBufferedAudioOutput::GetFormat

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 90 · prototype

```
bool IBufferedAudioOutput::GetFormat(FBufferFormat & OutFormat) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179573"></a>

## IBufferedAudioOutput::Reserve

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 97 · prototype

```
void IBufferedAudioOutput::Reserve(int32 InNumSamplesToReserve,int32 InNumSamplesOfSilence=0)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1179574"></a>

## IBufferedAudioOutput::GetPushableInterface

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 99 · function

```
IPushableAudioOutput * IBufferedAudioOutput::GetPushableInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–99

```
99 Возвращает nullptr
```

<a id="sym-1179575"></a>

## IBufferedAudioOutput::GetPushableInterface

Source/Runtime/AudioLink/AudioLinkEngine/Public/IBufferedAudioOutput.h, строка 100 · function

```
const IPushableAudioOutput * IBufferedAudioOutput::GetPushableInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–100

```
100 Возвращает nullptr
```

<a id="sym-1179576"></a>

## Audio::GetAudioLinkFactory

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 18 · function

```
IAudioLinkFactory * Audio::GetAudioLinkFactory()
```

AST · строки 18–26

```
20 Объявляет — TArray<FName> Names = IAudioLinkFactory::GetAllRegisteredFactoryNames();
21 Если (Names.Num())
23   Возвращает IAudioLinkFactory::FindFactory(Names[0])
25 Возвращает nullptr
```

<a id="sym-1179577"></a>

## Audio::FAudioMixerPlatformAudioLink::FAudioMixerPlatformAudioLink

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 28 · function

```
Audio::FAudioMixerPlatformAudioLink::FAudioMixerPlatformAudioLink()
```

AST · строки 28–36

```
29 Инициализирует — : Factory(GetAudioLinkFactory())
31 Вызывает MakeDeviceInfo( 8, 48000, TEXT("AudioLink AudioMixer") )
```

<a id="sym-1179578"></a>

## Audio::FAudioMixerPlatformAudioLink::InitializeHardware

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 38 · function

```
bool Audio::FAudioMixerPlatformAudioLink::InitializeHardware()
```

AST · строки 38–65

```
40 Если (IAudioMixer::ShouldRecycleThreads())
44   Вызывает CreateNullDeviceThread([] {}, 1.0f, true)
47 Если (IAudioLinkSynchronizer* Synchronizer = GetOrCreateSynchronizer())
49   Операция — using FThisType = FAudioMixerPlatformAudioLink;
50   Операция — using FSync = IAudioLinkSynchronizer;
53   Записывает в RenderBeginHandle значение Synchronizer->RegisterBeginRenderDelegate(FSync::FOnBeginRender::FDelegate::CreateRaw(this, &FThisType::OnLinkRenderBegin))
54   Записывает в RenderEndHandle значение Synchronizer->RegisterEndRenderDelegate(FSync::FOnEndRender::FDelegate::CreateRaw(this, &FThisType::OnLinkRenderEnd))
55   Записывает в OpenStreamHandle значение Synchronizer->RegisterOpenStreamDelegate(FSync::FOnOpenStream::FDelegate::CreateRaw(this, &FThisType::OnLinkOpenStream))
57   Если (const TOptional Params = Synchronizer->GetCachedOpenStreamParams(); Params.IsSet())
59     Вызывает OnLinkOpenStream(*Params)
63 Записывает в bInitialized значение true
64 Возвращает true
```

<a id="sym-1179579"></a>

## Audio::FAudioMixerPlatformAudioLink::InitializeHardware::__anon9879db890102

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 44 · function

```
Audio::FAudioMixerPlatformAudioLink::InitializeHardware::__anon9879db890102
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Пустое тело функции.
```

<a id="sym-1179580"></a>

## Audio::FAudioMixerPlatformAudioLink::TeardownHardware

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 67 · function

```
bool Audio::FAudioMixerPlatformAudioLink::TeardownHardware()
```

AST · строки 67–84

```
69 Вызывает StopAudioStream()
70 Вызывает CloseAudioStream()
73 Если (SynchronizeLink.IsValid())
75   Вызывает SynchronizeLink->RemoveBeginRenderDelegate(RenderBeginHandle)
76   Вызывает SynchronizeLink->RemoveEndRenderDelegate(RenderEndHandle)
77   Вызывает SynchronizeLink->RemoveOpenStreamDelegate(OpenStreamHandle)
78   Вызывает RenderBeginHandle.Reset()
79   Вызывает RenderEndHandle.Reset()
80   Вызывает OpenStreamHandle.Reset()
82 Вызывает SynchronizeLink.Reset()
83 Возвращает true
```

<a id="sym-1179581"></a>

## Audio::FAudioMixerPlatformAudioLink::IsInitialized

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 86 · function

```
bool Audio::FAudioMixerPlatformAudioLink::IsInitialized() const
```

AST · строки 86–89

```
88 Возвращает bInitialized
```

<a id="sym-1179582"></a>

## Audio::FAudioMixerPlatformAudioLink::GetNumOutputDevices

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 91 · function

```
bool Audio::FAudioMixerPlatformAudioLink::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 91–95

```
93 Записывает в OutNumOutputDevices значение 1
94 Возвращает true
```

<a id="sym-1179583"></a>

## Audio::FAudioMixerPlatformAudioLink::GetOutputDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 97 · function

```
bool Audio::FAudioMixerPlatformAudioLink::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 97–101

```
99 Записывает в OutInfo значение DeviceInfo
100 Возвращает true
```

<a id="sym-1179584"></a>

## Audio::FAudioMixerPlatformAudioLink::GetDefaultOutputDeviceIndex

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 103 · function

```
bool Audio::FAudioMixerPlatformAudioLink::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 103–108

```
106 Записывает в OutDefaultDeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
107 Возвращает true
```

<a id="sym-1179585"></a>

## Audio::FAudioMixerPlatformAudioLink::OpenAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 110 · function

```
bool Audio::FAudioMixerPlatformAudioLink::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 110–131

```
112 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
114   Возвращает false
117 Вызывает AudioStreamInfo.Reset()
118 Если (!GetOutputDeviceInfo(Params.OutputDeviceIndex, AudioStreamInfo.DeviceInfo))
120   Возвращает false
123 Записывает в OpenStreamParams значение Params
125 Записывает в AudioStreamInfo.AudioMixer значение Params.AudioMixer
126 Записывает в AudioStreamInfo.NumBuffers значение Params.NumBuffers
127 Записывает в AudioStreamInfo.NumOutputFrames значение Params.NumFrames
128 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
130 Возвращает true
```

<a id="sym-1179586"></a>

## Audio::FAudioMixerPlatformAudioLink::CloseAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 133 · function

```
bool Audio::FAudioMixerPlatformAudioLink::CloseAudioStream()
```

AST · строки 133–147

```
135 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
137   Возвращает false
140 Если (!StopAudioStream())
142   Возвращает false
145 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
146 Возвращает true
```

<a id="sym-1179587"></a>

## Audio::FAudioMixerPlatformAudioLink::StartAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 149 · function

```
bool Audio::FAudioMixerPlatformAudioLink::StartAudioStream()
```

AST · строки 149–169

```
151 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
153   Возвращает false
157 Вызывает BeginGeneratingAudio()
159 Если (!SynchronizeLink.IsValid())
161   Вызывает StartRunningNullDevice()
164 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Running
166 Записывает в bAtomicStreamRunning значение true
168 Возвращает true
```

<a id="sym-1179588"></a>

## Audio::FAudioMixerPlatformAudioLink::StopAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 171 · function

```
bool Audio::FAudioMixerPlatformAudioLink::StopAudioStream()
```

AST · строки 171–191

```
173 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
175   Если (bIsUsingNullDevice)
177     Вызывает StopRunningNullDevice()
180   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
182     Вызывает StopGeneratingAudio()
185   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
188 Записывает в bAtomicStreamRunning значение false
190 Возвращает true
```

<a id="sym-1179589"></a>

## Audio::FAudioMixerPlatformAudioLink::GetPlatformDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 193 · function

```
FAudioPlatformDeviceInfo Audio::FAudioMixerPlatformAudioLink::GetPlatformDeviceInfo() const
```

AST · строки 193–196

```
195 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1179590"></a>

## Audio::FAudioMixerPlatformAudioLink::GetDefaultDeviceName

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 198 · function

```
FString Audio::FAudioMixerPlatformAudioLink::GetDefaultDeviceName()
```

AST · строки 198–201

```
200 Возвращает DeviceInfo.Name
```

<a id="sym-1179591"></a>

## Audio::FAudioMixerPlatformAudioLink::GetOrCreateSynchronizer

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 203 · function

```
IAudioLinkSynchronizer * Audio::FAudioMixerPlatformAudioLink::GetOrCreateSynchronizer() const
```

AST · строки 203–211

```
205 Если (!SynchronizeLink.IsValid())
207   Вызывает check(Factory)
208   Записывает в SynchronizeLink значение Factory->CreateSynchronizerAudioLink()
210 Возвращает SynchronizeLink.Get()
```

<a id="sym-1179592"></a>

## Audio::FAudioMixerPlatformAudioLink::GetPlatformSettings

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 213 · function

```
FAudioPlatformSettings Audio::FAudioMixerPlatformAudioLink::GetPlatformSettings() const
```

AST · строки 213–252

```
215 Ветка препроцессора — #if WITH_ENGINE
216   Объявляет — FAudioPlatformSettings Settings = FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName());
218   Если (const IAudioLinkSynchronizer* Synchronizer = GetOrCreateSynchronizer())
220     Если (TOptional<IAudioLinkSynchronizer::FOnOpenStreamParams> Params = Synchronizer->GetCachedOpenStreamParams(); Params.IsSet())
226       Если (Params->NumSources != INDEX_NONE)
228         Записывает в Settings.MaxChannels значение Params->NumSources
230       Если (Params->SampleRate != INDEX_NONE)
232         Записывает в Settings.SampleRate значение Params->SampleRate
234       Если (Params->NumFrames != INDEX_NONE)
236         Записывает в Settings.CallbackBufferFrameSize значение Params->NumFrames
239     Иначе
241       Вызывает UE_LOGF(LogAudioLink, Warning, "%s - OpenStreamParams has not been set, all settings will be from the Default Engine settings, not the host.", __func__)
244   Иначе
246     Вызывает UE_LOGF(LogAudioLink, Warning, "%s - Synchronizer does not exist yet.", __func__)
248   Возвращает Settings
248   Операция — ;
249   Ветка препроцессора — #else
250     Возвращает {}
```

<a id="sym-1179593"></a>

## Audio::FAudioMixerPlatformAudioLink::MakeDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 254 · function

```
void Audio::FAudioMixerPlatformAudioLink::MakeDeviceInfo(int32 InNumChannels,int32 InSampleRate,const FString & InName)
```

AST · строки 254–269

```
256 Вызывает DeviceInfo.Reset()
257 Записывает в DeviceInfo.Name значение InName
258 Записывает в DeviceInfo.DeviceId значение InName
259 Записывает в DeviceInfo.SampleRate значение InSampleRate
260 Записывает в DeviceInfo.NumChannels значение InNumChannels
261 Записывает в DeviceInfo.bIsSystemDefault значение true
262 Записывает в DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
264 Вызывает DeviceInfo.OutputChannelArray.SetNum(InNumChannels)
265 Цикл — for (int32 i = 0; i < InNumChannels; ++i)
267   Вызывает DeviceInfo.OutputChannelArray.Add(EAudioMixerChannel::Type(i))
```

<a id="sym-1179594"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkOpenStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 271 · function

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkOpenStream(const IAudioLinkSynchronizer::FOnOpenStreamParams & InParams)
```

AST · строки 271–278

```
273 Вызывает MakeDeviceInfo( InParams.NumChannels, InParams.SampleRate, TEXT("AudioLink AudioMixer"))
```

<a id="sym-1179595"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkRenderBegin

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 280 · function

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkRenderBegin(const IAudioLinkSynchronizer::FOnRenderParams & InParams)
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-1179596"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkRenderEnd

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.cpp, строка 283 · function

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkRenderEnd(const IAudioLinkSynchronizer::FOnRenderParams & InParams)
```

AST · строки 283–303

```
285 Вызывает UE_LOGF(LogAudioLink, VeryVerbose, "FAudioMixerPlatformAudioLink::OnLinkRenderEnd, TickID=%llu, FramesMade=%d, LastBufferTickID=%d, FrameRemainder=%d, AudioMixer.NumFrames=%d, AudioMixer.NumBuffers=%dm This=0x%p", InParams.BufferTickID, InParams.NumFrames, LastBufferTickID, FrameRemainder, AudioStreamInfo.NumOutputFrames, AudioStreamInfo.NumBuffers, this)
288 Если (bAtomicStreamRunning)
290   Если (LastBufferTickID < InParams.BufferTickID)
292     Записывает в LastBufferTickID значение InParams.BufferTickID
294     Обновляет FrameRemainder операцией += с InParams.NumFrames
296     Если (FrameRemainder >= AudioStreamInfo.NumOutputFrames)
298       Записывает в FrameRemainder значение 0
299       Вызывает ReadNextBuffer()
```

<a id="sym-1179597"></a>

## Audio::FAudioMixerPlatformAudioLink::FAudioMixerPlatformAudioLink

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 14 · prototype

```
Audio::FAudioMixerPlatformAudioLink::FAudioMixerPlatformAudioLink()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179577)

<a id="sym-1179598"></a>

## Audio::FAudioMixerPlatformAudioLink::~FAudioMixerPlatformAudioLink

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 15 · prototype

```
Audio::FAudioMixerPlatformAudioLink::~FAudioMixerPlatformAudioLink()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1179599"></a>

## Audio::FAudioMixerPlatformAudioLink::GetPlatformApi

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 19 · function

```
FString Audio::FAudioMixerPlatformAudioLink::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "AudioLink". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("AudioLink")
```

<a id="sym-1179600"></a>

## Audio::FAudioMixerPlatformAudioLink::InitializeHardware

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 20 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::InitializeHardware()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179578)

<a id="sym-1179601"></a>

## Audio::FAudioMixerPlatformAudioLink::TeardownHardware

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 21 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::TeardownHardware()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179580)

<a id="sym-1179602"></a>

## Audio::FAudioMixerPlatformAudioLink::IsInitialized

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 22 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::IsInitialized() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179581)

<a id="sym-1179603"></a>

## Audio::FAudioMixerPlatformAudioLink::GetNumOutputDevices

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 23 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179582)

<a id="sym-1179604"></a>

## Audio::FAudioMixerPlatformAudioLink::GetOutputDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 24 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179583)

<a id="sym-1179605"></a>

## Audio::FAudioMixerPlatformAudioLink::GetDefaultOutputDeviceIndex

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 25 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179584)

<a id="sym-1179606"></a>

## Audio::FAudioMixerPlatformAudioLink::OpenAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 26 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179585)

<a id="sym-1179607"></a>

## Audio::FAudioMixerPlatformAudioLink::CloseAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 27 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179586)

<a id="sym-1179608"></a>

## Audio::FAudioMixerPlatformAudioLink::StartAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 28 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::StartAudioStream()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179587)

<a id="sym-1179609"></a>

## Audio::FAudioMixerPlatformAudioLink::StopAudioStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 29 · prototype

```
bool Audio::FAudioMixerPlatformAudioLink::StopAudioStream()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179588)

<a id="sym-1179610"></a>

## Audio::FAudioMixerPlatformAudioLink::GetPlatformDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 30 · prototype

```
FAudioPlatformDeviceInfo Audio::FAudioMixerPlatformAudioLink::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179589)

<a id="sym-1179611"></a>

## Audio::FAudioMixerPlatformAudioLink::GetDefaultDeviceName

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 31 · prototype

```
FString Audio::FAudioMixerPlatformAudioLink::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179590)

<a id="sym-1179612"></a>

## Audio::FAudioMixerPlatformAudioLink::GetPlatformSettings

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 32 · prototype

```
FAudioPlatformSettings Audio::FAudioMixerPlatformAudioLink::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179592)

<a id="sym-1179613"></a>

## Audio::FAudioMixerPlatformAudioLink::MakeDeviceInfo

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 36 · prototype

```
void Audio::FAudioMixerPlatformAudioLink::MakeDeviceInfo(int32 InNumChannels,int32 InSampleRate,const FString & InName)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179593)

<a id="sym-1179614"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkOpenStream

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 38 · prototype

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkOpenStream(const IAudioLinkSynchronizer::FOnOpenStreamParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179594)

<a id="sym-1179615"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkRenderBegin

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 39 · prototype

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkRenderBegin(const IAudioLinkSynchronizer::FOnRenderParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179595)

<a id="sym-1179616"></a>

## Audio::FAudioMixerPlatformAudioLink::OnLinkRenderEnd

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 40 · prototype

```
void Audio::FAudioMixerPlatformAudioLink::OnLinkRenderEnd(const IAudioLinkSynchronizer::FOnRenderParams &)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179596)

<a id="sym-1179617"></a>

## Audio::FAudioMixerPlatformAudioLink::GetOrCreateSynchronizer

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLink.h, строка 42 · prototype

```
IAudioLinkSynchronizer * Audio::FAudioMixerPlatformAudioLink::GetOrCreateSynchronizer() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179591)

<a id="sym-1179618"></a>

## FAudioMixerPlatformAudioLinkModule::IsAudioMixerModule

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLinkModule.cpp, строка 11 · function

```
bool FAudioMixerPlatformAudioLinkModule::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–11

```
11 Возвращает true
```

<a id="sym-1179619"></a>

## FAudioMixerPlatformAudioLinkModule::StartupModule

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLinkModule.cpp, строка 13 · function

```
void FAudioMixerPlatformAudioLinkModule::StartupModule()
```

AST · строки 13–18

```
15 Вызывает IAudioDeviceModule::StartupModule()
17 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1179620"></a>

## FAudioMixerPlatformAudioLinkModule::CreateAudioDevice

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLinkModule.cpp, строка 20 · function

```
FAudioDevice * FAudioMixerPlatformAudioLinkModule::CreateAudioDevice()
```

AST · строки 20–23

```
22 Возвращает new Audio::FMixerDevice(CreateAudioMixerPlatformInterface())
```

<a id="sym-1179621"></a>

## FAudioMixerPlatformAudioLinkModule::CreateAudioMixerPlatformInterface

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLinkModule.cpp, строка 25 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerPlatformAudioLinkModule::CreateAudioMixerPlatformInterface()
```

AST · строки 25–28

```
27 Возвращает new Audio::FAudioMixerPlatformAudioLink()
```

<a id="sym-1179622"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/Private/AudioMixerPlatformAudioLinkModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAudioMixerPlatformAudioLinkModule,AudioMixerPlatformAudioLink)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1179623"></a>

## FAudioGeneratorHandle::FAudioGeneratorHandle

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 15 · function

```
FAudioGeneratorHandle::FAudioGeneratorHandle()
```

AST · строки 15–17

```
16 Инициализирует — : Id(INDEX_NONE)
17 Пустое тело функции.
```

<a id="sym-1179624"></a>

## UAudioGenerator::UAudioGenerator

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 28 · prototype

```
UAudioGenerator::UAudioGenerator()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181106)

<a id="sym-1179625"></a>

## UAudioGenerator::~UAudioGenerator

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 29 · prototype

```
UAudioGenerator::~UAudioGenerator()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181107)

<a id="sym-1179626"></a>

## UAudioGenerator::GetSampleRate

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 32 · function

```
int32 UAudioGenerator::GetSampleRate() const
```

AST · строки 32–32

```
32 Возвращает SampleRate
```

<a id="sym-1179627"></a>

## UAudioGenerator::GetNumChannels

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 35 · function

```
int32 UAudioGenerator::GetNumChannels() const
```

AST · строки 35–35

```
35 Возвращает NumChannels
```

<a id="sym-1179628"></a>

## UAudioGenerator::AddGeneratorDelegate

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 38 · prototype

```
FAudioGeneratorHandle UAudioGenerator::AddGeneratorDelegate(FOnAudioGenerate InFunction)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181108)

Комментарий исходника

```
Adds a generator delegate. Returns a handle for the generator delegate, so it can be removed.
```

<a id="sym-1179629"></a>

## UAudioGenerator::RemoveGeneratorDelegate

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 41 · prototype

```
void UAudioGenerator::RemoveGeneratorDelegate(FAudioGeneratorHandle InHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181109)

Комментарий исходника

```
Removes the given audio generator delegate handle
```

<a id="sym-1179630"></a>

## UAudioGenerator::Init

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 46 · prototype

```
void UAudioGenerator::Init(int32 InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181110)

Комментарий исходника

```
Called by derived classes to initialize the sample rate and num channels of the generator
```

<a id="sym-1179631"></a>

## UAudioGenerator::OnGeneratedAudio

Source/Runtime/AudioMixer/Classes/Generators/AudioGenerator.h, строка 49 · prototype

```
void UAudioGenerator::OnGeneratedAudio(const float * InAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181111)

Комментарий исходника

```
Called by derived classes when new audio is generated
```

<a id="sym-1179632"></a>

## Audio::FSoundWaveScrubber::FSoundWaveScrubber

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 27 · prototype

```
UE_API Audio::FSoundWaveScrubber::FSoundWaveScrubber()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181112)

<a id="sym-1179633"></a>

## Audio::FSoundWaveScrubber::~FSoundWaveScrubber

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 28 · prototype

```
UE_API Audio::FSoundWaveScrubber::~FSoundWaveScrubber()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181113)

<a id="sym-1179634"></a>

## Audio::FSoundWaveScrubber::Init

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 31 · prototype

```
UE_API void Audio::FSoundWaveScrubber::Init(TSharedRef<const FSoundWaveProxy> InSoundWaveProxyRef,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181114)

Комментарий исходника

```
Initialize the sound wave scrubber
```

<a id="sym-1179635"></a>

## Audio::FSoundWaveScrubber::Init

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 34 · prototype

```
UE_API void Audio::FSoundWaveScrubber::Init(FSoundWaveProxyPtr InSoundWaveProxyPtr,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181115)

<a id="sym-1179636"></a>

## Audio::FSoundWaveScrubber::SetIsScrubbing

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 37 · prototype

```
UE_API void Audio::FSoundWaveScrubber::SetIsScrubbing(bool bInIsScrubbing)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181120)

Комментарий исходника

```
Sets whether or not to scrub the audio file. If false, then the output of the scrubber will be silence.
```

<a id="sym-1179637"></a>

## Audio::FSoundWaveScrubber::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 40 · prototype

```
UE_API void Audio::FSoundWaveScrubber::SetIsScrubbingWhileStationary(bool bInIsScrubWhileStationary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181121)

Комментарий исходника

```
Sets if the scrubber should scrub while playhead is stationary (after it hits it's target playhead)
```

<a id="sym-1179638"></a>

## Audio::FSoundWaveScrubber::SetPlayheadTime

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 43 · prototype

```
UE_API void Audio::FSoundWaveScrubber::SetPlayheadTime(float InPlayheadTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181122)

Комментарий исходника

```
Sets the scrubbing location in seconds
```

<a id="sym-1179639"></a>

## Audio::FSoundWaveScrubber::SetGrainDurationRange

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 47 · prototype

```
UE_API void Audio::FSoundWaveScrubber::SetGrainDurationRange(const FVector2D & InGrainDurationRange)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181123)

Комментарий исходника

```
Sets the grain duration range in seconds (clamped in range of of 0.01 to 0.5 seconds)
The grain duration used during grain spawn is based the scrubbing speed. Sloweer the speed, the longer the grain.
```

<a id="sym-1179640"></a>

## Audio::FSoundWaveScrubber::RenderAudio

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 50 · prototype

```
UE_API int32 Audio::FSoundWaveScrubber::RenderAudio(TArrayView<float> & OutAudio)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181124)

Комментарий исходника

```
Renders the audio from the sound wave scrubber into the output audio buffer.
```

<a id="sym-1179641"></a>

## Audio::FSoundWaveScrubber::DecodeToDataChunk

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 100 · prototype

```
void Audio::FSoundWaveScrubber::DecodeToDataChunk(FDecodedDataChunk & InOutDataChunk,float InDecoderSeekTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181118)

Комментарий исходника

```
Function utility to decode audio from the current sate to the given decoded data chunk
```

<a id="sym-1179642"></a>

## Audio::FSoundWaveScrubber::GetDecodedDataChunkIndexForCurrentReadIndex

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 104 · prototype

```
int32 Audio::FSoundWaveScrubber::GetDecodedDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181116)

Комментарий исходника

```
This retrieves decoded data for the given read frame index.
Returns INDEX_NONE if no decoded data was available for the given read index
```

<a id="sym-1179643"></a>

## Audio::FSoundWaveScrubber::DecodeDataChunkIndexForCurrentReadIndex

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 108 · prototype

```
int32 Audio::FSoundWaveScrubber::DecodeDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181117)

Комментарий исходника

```
This function will decode the audio and cache it.
Returns the index for the decoded chunk
```

<a id="sym-1179644"></a>

## Audio::FSoundWaveScrubber::SpawnGrain

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 154 · prototype

```
FGrain Audio::FSoundWaveScrubber::SpawnGrain()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181119)

Комментарий исходника

```
Spawns a new grain at the value of the current playhead
```

<a id="sym-1179645"></a>

## Audio::FSoundWaveScrubber::UpdateGrainDecodeData

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 157 · prototype

```
void Audio::FSoundWaveScrubber::UpdateGrainDecodeData(FGrain & InGrain)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181125)

Комментарий исходника

```
Makes sure the grain is referencing valid decoded data
```

<a id="sym-1179646"></a>

## Audio::FSoundWaveScrubber::RenderActiveGrains

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 160 · prototype

```
void Audio::FSoundWaveScrubber::RenderActiveGrains(TArrayView<float> & OutAudio,int32 InStartFrame,int32 InNumFramesToRender)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181126)

Комментарий исходника

```
Renders the grain, mixing it into the output buffer. Returns the frame index that is half
```

<a id="sym-1179647"></a>

## Audio::FSoundWaveScrubberGenerator::Init

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 180 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::Init(TSharedRef<const FSoundWaveProxy> InSoundWaveProxyRef,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181127)

<a id="sym-1179648"></a>

## Audio::FSoundWaveScrubberGenerator::Init

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 183 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::Init(FSoundWaveProxyPtr InSoundWaveProxyPtr,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181128)

<a id="sym-1179649"></a>

## Audio::FSoundWaveScrubberGenerator::OnGenerateAudio

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 186 · prototype

```
UE_API int32 Audio::FSoundWaveScrubberGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181133)

Комментарий исходника

```
~ISoundGenerator Begin
```

<a id="sym-1179650"></a>

## Audio::FSoundWaveScrubberGenerator::GetDesiredNumSamplesToRenderPerCallback

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 187 · prototype

```
UE_API int32 Audio::FSoundWaveScrubberGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181134)

<a id="sym-1179651"></a>

## Audio::FSoundWaveScrubberGenerator::IsFinished

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 188 · prototype

```
UE_API bool Audio::FSoundWaveScrubberGenerator::IsFinished() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181135)

<a id="sym-1179652"></a>

## Audio::FSoundWaveScrubberGenerator::SetIsScrubbing

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 192 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::SetIsScrubbing(bool bInIsScrubbing)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181129)

Комментарий исходника

```
Sets whether or not to scrub the audio file. If false, then the output of the scrubber will be silence.
```

<a id="sym-1179653"></a>

## Audio::FSoundWaveScrubberGenerator::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 195 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::SetIsScrubbingWhileStationary(bool bInScrubWhileStationary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181130)

Комментарий исходника

```
Sets if the scrubber should scrub while playhead is stationary (after it hits it's target playhead)
```

<a id="sym-1179654"></a>

## Audio::FSoundWaveScrubberGenerator::SetPlayheadTime

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 198 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::SetPlayheadTime(float InPlayheadTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181131)

Комментарий исходника

```
Sets the scrubbing location in seconds
```

<a id="sym-1179655"></a>

## Audio::FSoundWaveScrubberGenerator::SetGrainDurationRange

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 202 · prototype

```
UE_API void Audio::FSoundWaveScrubberGenerator::SetGrainDurationRange(const FVector2D & InGrainDurationRange)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181132)

Комментарий исходника

```
Sets the grain duration range in seconds (clamped in range of of 0.01 to 0.5 seconds)
The grain duration used during grain spawn is based the scrubbing speed. Sloweer the speed, the longer the grain.
```

<a id="sym-1179656"></a>

## UScrubbedSound::CreateSoundGenerator

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 220 · prototype

```
ISoundGeneratorPtr UScrubbedSound::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181137)

Комментарий исходника

```
~USoundBase
```

<a id="sym-1179657"></a>

## UScrubbedSound::GetSoundGenerator

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 223 · function

```
ISoundGeneratorPtr UScrubbedSound::GetSoundGenerator()
```

AST · строки 223–223

```
223 Возвращает SoundWaveScrubber
```

<a id="sym-1179658"></a>

## UScrubbedSound::SetSoundWave

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 227 · prototype

```
void UScrubbedSound::SetSoundWave(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181138)

Комментарий исходника

```
Sets the sound wave to scrub
```

<a id="sym-1179659"></a>

## UScrubbedSound::SetPlayheadTime

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 231 · prototype

```
void UScrubbedSound::SetPlayheadTime(float InPlayheadTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181141)

Комментарий исходника

```
Sets the scrub time in seconds
```

<a id="sym-1179660"></a>

## UScrubbedSound::GetPlayheadTime

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 235 · function

```
float UScrubbedSound::GetPlayheadTime() const
```

AST · строки 235–235

```
235 Возвращает PlayheadTimeSeconds
```

<a id="sym-1179661"></a>

## UScrubbedSound::SetGrainDurationRange

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 239 · prototype

```
void UScrubbedSound::SetGrainDurationRange(const FVector2D & InGrainDurationRangeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181142)

Комментарий исходника

```
Sets the scrub grain duration range.
```

<a id="sym-1179662"></a>

## UScrubbedSound::SetIsScrubbing

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 243 · prototype

```
void UScrubbedSound::SetIsScrubbing(bool bInIsScrubbing)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181139)

Комментарий исходника

```
Sets if the scrubber is actively scrubbing or not
```

<a id="sym-1179663"></a>

## UScrubbedSound::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Classes/Generators/SoundWaveScrubber.h, строка 247 · prototype

```
void UScrubbedSound::SetIsScrubbingWhileStationary(bool bInScrubWhileStationary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181140)

Комментарий исходника

```
Sets if the scrubber should scrub while playhead is stationary (after it hits it's target playhead)
```

<a id="sym-1179664"></a>

## FKeySource::Reset

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 80 · function

```
void FKeySource::Reset()
```

AST · строки 80–90

```
82 Вызывает Patch.Reset()
85 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
86 Записывает в NumChannels значение 0
87 Записывает в ObjectId значение INDEX_NONE
88 Записывает в Type значение ESubmixEffectDynamicsKeySource::Default
```

<a id="sym-1179665"></a>

## FKeySource::GetObjectId

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 92 · function

```
uint32 FKeySource::GetObjectId() const
```

AST · строки 92–96

```
94 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
95 Возвращает ObjectId
```

<a id="sym-1179666"></a>

## FKeySource::GetNumChannels

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 98 · function

```
int32 FKeySource::GetNumChannels() const
```

AST · строки 98–102

```
100 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
101 Возвращает NumChannels
```

<a id="sym-1179667"></a>

## FKeySource::GetType

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 104 · function

```
ESubmixEffectDynamicsKeySource FKeySource::GetType() const
```

AST · строки 104–108

```
106 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
107 Возвращает Type
```

<a id="sym-1179668"></a>

## FKeySource::SetNumChannels

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 110 · function

```
void FKeySource::SetNumChannels(const int32 InNumChannels)
```

AST · строки 110–114

```
112 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
113 Записывает в NumChannels значение InNumChannels
```

<a id="sym-1179669"></a>

## FKeySource::Update

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 116 · function

```
void FKeySource::Update(ESubmixEffectDynamicsKeySource InType,uint32 InObjectId,int32 InNumChannels=0)
```

AST · строки 116–136

```
118 Объявляет — bool bResetPatch = false;
121 Объявляет — const FScopeLock ScopeLock(&MutateSourceCritSection);
122 Если (Type != InType || ObjectId != InObjectId || NumChannels != InNumChannels)
124   Записывает в Type значение InType
125   Записывает в ObjectId значение InObjectId
126   Записывает в NumChannels значение InNumChannels
128   Записывает в bResetPatch значение true
132 Если (bResetPatch)
134   Вызывает Patch.Reset()
```

<a id="sym-1179670"></a>

## FSubmixEffectDynamicProcessorFilterSettings::GENERATED_USTRUCT_BODY

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 142 · prototype

```
FSubmixEffectDynamicProcessorFilterSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179671"></a>

## FSubmixEffectDynamicProcessorFilterSettings::FSubmixEffectDynamicProcessorFilterSettings

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 156 · function

```
FSubmixEffectDynamicProcessorFilterSettings::FSubmixEffectDynamicProcessorFilterSettings()
```

AST · строки 156–161

```
157 Инициализирует — : bEnabled(false) , Cutoff(20.0f) , GainDb(0.0f)
160 Пустое тело функции.
```

<a id="sym-1179672"></a>

## FSubmixEffectDynamicsProcessorSettings::GENERATED_USTRUCT_BODY

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 168 · prototype

```
FSubmixEffectDynamicsProcessorSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179673"></a>

## FSubmixEffectDynamicsProcessorSettings::FSubmixEffectDynamicsProcessorSettings

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 258 · function

```
FSubmixEffectDynamicsProcessorSettings::FSubmixEffectDynamicsProcessorSettings()
```

AST · строки 258–265

```
259 Инициализирует — : bChannelLinked_DEPRECATED(true) , bAnalogMode(true) , bBypass(false) , bKeyAudition(false)
264 Записывает в KeyLowshelf.Cutoff значение 20000.0f
```

<a id="sym-1179674"></a>

## FSubmixEffectDynamicsProcessor::FSubmixEffectDynamicsProcessor

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 272 · prototype

```
FSubmixEffectDynamicsProcessor::FSubmixEffectDynamicsProcessor()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181056)

<a id="sym-1179675"></a>

## FSubmixEffectDynamicsProcessor::~FSubmixEffectDynamicsProcessor

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 274 · prototype

```
FSubmixEffectDynamicsProcessor::~FSubmixEffectDynamicsProcessor()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181057)

<a id="sym-1179676"></a>

## FSubmixEffectDynamicsProcessor::GetDeviceId

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 277 · prototype

```
Audio::FDeviceId FSubmixEffectDynamicsProcessor::GetDeviceId() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181058)

Комментарий исходника

```
Gets the effect's deviceId that owns it
```

<a id="sym-1179677"></a>

## FSubmixEffectDynamicsProcessor::Init

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 280 · prototype

```
void FSubmixEffectDynamicsProcessor::Init(const FSoundEffectSubmixInitData & InInitData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181059)

Комментарий исходника

```
Called on an audio effect at initialization on audio thread before audio processing begins.
```

<a id="sym-1179678"></a>

## FSubmixEffectDynamicsProcessor::OnProcessAudio

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 283 · prototype

```
void FSubmixEffectDynamicsProcessor::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181064)

Комментарий исходника

```
Process the input block of audio. Called on audio render thread.
```

<a id="sym-1179679"></a>

## FSubmixEffectDynamicsProcessor::OnPresetChanged

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 286 · prototype

```
void FSubmixEffectDynamicsProcessor::OnPresetChanged()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181061)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-1179680"></a>

## FSubmixEffectDynamicsProcessor::GetMixerDevice

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 290 · prototype

```
Audio::FMixerDevice * FSubmixEffectDynamicsProcessor::GetMixerDevice()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181062)

<a id="sym-1179681"></a>

## FSubmixEffectDynamicsProcessor::ResetKey

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 292 · prototype

```
void FSubmixEffectDynamicsProcessor::ResetKey()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181060)

<a id="sym-1179682"></a>

## FSubmixEffectDynamicsProcessor::UpdateKeyFromSettings

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 293 · prototype

```
void FSubmixEffectDynamicsProcessor::UpdateKeyFromSettings(const FSubmixEffectDynamicsProcessorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181065)

<a id="sym-1179683"></a>

## FSubmixEffectDynamicsProcessor::UpdateKeySourcePatch

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 294 · prototype

```
bool FSubmixEffectDynamicsProcessor::UpdateKeySourcePatch()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181063)

<a id="sym-1179684"></a>

## FSubmixEffectDynamicsProcessor::OnDeviceCreated

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 296 · prototype

```
void FSubmixEffectDynamicsProcessor::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181066)

<a id="sym-1179685"></a>

## FSubmixEffectDynamicsProcessor::OnDeviceDestroyed

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 297 · prototype

```
void FSubmixEffectDynamicsProcessor::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181067)

<a id="sym-1179686"></a>

## USubmixEffectDynamicsProcessorPreset::EFFECT_PRESET_METHODS

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 321 · prototype

```
USubmixEffectDynamicsProcessorPreset::EFFECT_PRESET_METHODS(SubmixEffectDynamicsProcessor)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-1179687"></a>

## USubmixEffectDynamicsProcessorPreset::Serialize

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 325 · prototype

```
void USubmixEffectDynamicsProcessorPreset::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181070)

<a id="sym-1179688"></a>

## USubmixEffectDynamicsProcessorPreset::PostEditChangeChainProperty

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 328 · prototype

```
void USubmixEffectDynamicsProcessorPreset::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InChainEvent)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181069)

<a id="sym-1179689"></a>

## USubmixEffectDynamicsProcessorPreset::ResetKey

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 332 · prototype

```
void USubmixEffectDynamicsProcessorPreset::ResetKey()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181071)

<a id="sym-1179690"></a>

## USubmixEffectDynamicsProcessorPreset::SetAudioBus

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 337 · prototype

```
void USubmixEffectDynamicsProcessorPreset::SetAudioBus(UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181073)

Комментарий исходника

```
Sets the source key input as the provided AudioBus' output.  If no object is provided, key is set
to effect's input.
```

<a id="sym-1179691"></a>

## USubmixEffectDynamicsProcessorPreset::SetExternalSubmix

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 342 · prototype

```
void USubmixEffectDynamicsProcessorPreset::SetExternalSubmix(USoundSubmix * Submix)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181074)

Комментарий исходника

```
Sets the source key input as the provided Submix's output.  If no object is provided, key is set
to effect's input.
```

<a id="sym-1179692"></a>

## USubmixEffectDynamicsProcessorPreset::SetSettings

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 345 · prototype

```
void USubmixEffectDynamicsProcessorPreset::SetSettings(const FSubmixEffectDynamicsProcessorSettings & Settings)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181077)

<a id="sym-1179693"></a>

## USubmixEffectDynamicsProcessorPreset::SetKey

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectDynamicsProcessor.h, строка 351 · prototype

```
void USubmixEffectDynamicsProcessorPreset::SetKey(ESubmixEffectDynamicsKeySource InKeySource,UObject * InObject,int32 InNumChannels=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181075)

<a id="sym-1179694"></a>

## FSubmixEffectEQBand::GENERATED_USTRUCT_BODY

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 19 · prototype

```
FSubmixEffectEQBand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179695"></a>

## FSubmixEffectEQBand::FSubmixEffectEQBand

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 37 · function

```
FSubmixEffectEQBand::FSubmixEffectEQBand()
```

AST · строки 37–40

```
38 Инициализирует — : bEnabled(false)
39 Пустое тело функции.
```

<a id="sym-1179696"></a>

## FSubmixEffectSubmixEQSettings::GENERATED_USTRUCT_BODY

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 47 · prototype

```
FSubmixEffectSubmixEQSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179697"></a>

## FSubmixEffectSubmixEQ::FSubmixEffectSubmixEQ

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 57 · prototype

```
FSubmixEffectSubmixEQ::FSubmixEffectSubmixEQ()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181081)

<a id="sym-1179698"></a>

## FSubmixEffectSubmixEQ::Init

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 60 · prototype

```
void FSubmixEffectSubmixEQ::Init(const FSoundEffectSubmixInitData & InSampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181082)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-1179699"></a>

## FSubmixEffectSubmixEQ::OnProcessAudio

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 63 · prototype

```
void FSubmixEffectSubmixEQ::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181084)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-1179700"></a>

## FSubmixEffectSubmixEQ::SetParameters

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 66 · prototype

```
bool FSubmixEffectSubmixEQ::SetParameters(const FAudioEffectParameters & InParameters)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181088)

Комментарий исходника

```
Sets the effect parameters using the old audio engine preset setting object
```

<a id="sym-1179701"></a>

## FSubmixEffectSubmixEQ::SupportsDefaultEQ

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 68 · function

```
bool FSubmixEffectSubmixEQ::SupportsDefaultEQ() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-1179702"></a>

## FSubmixEffectSubmixEQ::OnPresetChanged

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 74 · prototype

```
void FSubmixEffectSubmixEQ::OnPresetChanged()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181083)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-1179703"></a>

## FSubmixEffectSubmixEQ::UpdateParameters

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 77 · prototype

```
void FSubmixEffectSubmixEQ::UpdateParameters(const int32 NumOutputChannels)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181089)

<a id="sym-1179704"></a>

## FSubmixEffectSubmixEQ::FEQ::FEQ

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 85 · function

```
FSubmixEffectSubmixEQ::FEQ::FEQ()
```

AST · строки 85–87

```
86 Инициализирует — : bEnabled(true)
87 Пустое тело функции.
```

<a id="sym-1179705"></a>

## USubmixEffectSubmixEQPreset::EFFECT_PRESET_METHODS

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectEQ.h, строка 116 · prototype

```
USubmixEffectSubmixEQPreset::EFFECT_PRESET_METHODS(SubmixEffectSubmixEQ)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-1179706"></a>

## FSubmixEffectReverbSettings::GENERATED_USTRUCT_BODY

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 25 · prototype

```
FSubmixEffectReverbSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1179707"></a>

## FSubmixEffectReverb::FSubmixEffectReverb

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 95 · prototype

```
FSubmixEffectReverb::FSubmixEffectReverb()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181092)

<a id="sym-1179708"></a>

## FSubmixEffectReverb::Init

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 98 · prototype

```
void FSubmixEffectReverb::Init(const FSoundEffectSubmixInitData & InSampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181093)

Комментарий исходника

```
Called on an audio effect at initialization on main thread before audio processing begins.
```

<a id="sym-1179709"></a>

## FSubmixEffectReverb::OnPresetChanged

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 101 · prototype

```
void FSubmixEffectReverb::OnPresetChanged()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181094)

Комментарий исходника

```
Called when an audio effect preset is changed
```

<a id="sym-1179710"></a>

## FSubmixEffectReverb::GetDesiredInputChannelCountOverride

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 104 · function

```
uint32 FSubmixEffectReverb::GetDesiredInputChannelCountOverride() const
```

AST · строки 104–104

```
104 Возвращает 2
```

<a id="sym-1179711"></a>

## FSubmixEffectReverb::OnProcessAudio

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 107 · prototype

```
void FSubmixEffectReverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181095)

Комментарий исходника

```
Process the input block of audio. Called on audio thread.
```

<a id="sym-1179712"></a>

## FSubmixEffectReverb::SetParameters

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 110 · prototype

```
bool FSubmixEffectReverb::SetParameters(const FAudioEffectParameters & InParameters)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181096)

Комментарий исходника

```
Sets the reverb effect parameters based from audio thread code
```

<a id="sym-1179713"></a>

## FSubmixEffectReverb::SupportsDefaultReverb

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 113 · function

```
bool FSubmixEffectReverb::SupportsDefaultReverb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-1179714"></a>

## FSubmixEffectReverb::GetDryLevel

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 119 · function

```
float FSubmixEffectReverb::GetDryLevel() const
```

AST · строки 119–119

```
119 Возвращает CurrentWetDry.DryLevel
```

<a id="sym-1179715"></a>

## FSubmixEffectReverb::UpdateParameters

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 126 · prototype

```
void FSubmixEffectReverb::UpdateParameters()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181097)

<a id="sym-1179716"></a>

## USubmixEffectReverbPreset::EFFECT_PRESET_METHODS

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 154 · prototype

```
USubmixEffectReverbPreset::EFFECT_PRESET_METHODS(SubmixEffectReverb)
```

[Одноимённые определения макроса](macros.md#macro-493)

<a id="sym-1179717"></a>

## USubmixEffectReverbPreset::SetSettings

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 159 · prototype

```
void USubmixEffectReverbPreset::SetSettings(const FSubmixEffectReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181100)

<a id="sym-1179718"></a>

## USubmixEffectReverbPreset::SetSettingsWithReverbEffect

Source/Runtime/AudioMixer/Classes/SubmixEffects/AudioMixerSubmixEffectReverb.h, строка 162 · prototype

```
void USubmixEffectReverbPreset::SetSettingsWithReverbEffect(const UReverbEffect * InReverbEffect,const float WetLevel,const float DryLevel=0.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181099)

<a id="sym-1179719"></a>

## UAudioBusSubsystem::UAudioBusSubsystem

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 13 · function

```
UAudioBusSubsystem::UAudioBusSubsystem()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1179720"></a>

## UAudioBusSubsystem::ShouldCreateSubsystem

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 17 · function

```
bool UAudioBusSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 17–20

```
19 Возвращает !IsRunningDedicatedServer()
```

<a id="sym-1179721"></a>

## UAudioBusSubsystem::Initialize

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 22 · function

```
void UAudioBusSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 22–26

```
24 Вызывает UE_LOGF(LogAudioMixer, Log, "Initializing Audio Bus Subsystem for audio device with ID %d", GetMixerDevice()->DeviceID)
25 Вызывает InitDefaultAudioBuses()
```

<a id="sym-1179722"></a>

## UAudioBusSubsystem::Deinitialize

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 28 · function

```
void UAudioBusSubsystem::Deinitialize()
```

AST · строки 28–32

```
30 Вызывает UE_LOGF(LogAudioMixer, Log, "Deinitializing Audio Bus Subsystem for audio device with ID %d", GetMixerDevice() ? GetMixerDevice()->DeviceID : -1)
31 Вызывает ShutdownDefaultAudioBuses()
```

<a id="sym-1179723"></a>

## UAudioBusSubsystem::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 34 · function

```
void UAudioBusSubsystem::StartAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InNumChannels,bool bInIsAutomatic)
```

AST · строки 34–37

```
36 Вызывает StartAudioBus(InAudioBusKey, FString(), InNumChannels, bInIsAutomatic)
```

<a id="sym-1179724"></a>

## UAudioBusSubsystem::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 39 · function

```
void UAudioBusSubsystem::StartAudioBus(Audio::FAudioBusKey InAudioBusKey,const FString & InAudioBusName,int32 InNumChannels,bool bInIsAutomatic)
```

AST · строки 39–74

```
41 Если (IsInGameThread())
43   Если (ActiveAudioBuses_GameThread.Contains(InAudioBusKey))
45     Завершает вызов без значения
48   Объявляет — FActiveBusData BusData;
49   Записывает в BusData.BusKey значение InAudioBusKey
50   Записывает в BusData.NumChannels значение InNumChannels
51   Записывает в BusData.bIsAutomatic значение bInIsAutomatic
53   Вызывает ActiveAudioBuses_GameThread.Add(InAudioBusKey, BusData)
55   Вызывает FAudioThread::RunCommandOnAudioThread([this, InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic]() { if (Audio::FMixerSourceManager* MixerSourceManager = GetMutableSourceManager()) { MixerSourceManager->StartAudioBus(InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic); } })
63 Иначе
66   Если (Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice())
68     Вызывает MixerDevice->GameThreadMPSCCommand([this, InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic] { StartAudioBus(InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic); })
```

<a id="sym-1179725"></a>

## UAudioBusSubsystem::StartAudioBus::__anon856b88040102

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 56 · function

```
UAudioBusSubsystem::StartAudioBus::__anon856b88040102()
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [this, InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic]
57 Если (Audio::FMixerSourceManager* MixerSourceManager = GetMutableSourceManager())
59   Вызывает MixerSourceManager->StartAudioBus(InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic)
```

<a id="sym-1179726"></a>

## UAudioBusSubsystem::StartAudioBus::__anon856b88040202

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 69 · function

```
UAudioBusSubsystem::StartAudioBus::__anon856b88040202
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this, InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic]
70 Вызывает StartAudioBus(InAudioBusKey, InAudioBusName, InNumChannels, bInIsAutomatic)
```

<a id="sym-1179727"></a>

## UAudioBusSubsystem::StopAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 76 · function

```
void UAudioBusSubsystem::StopAudioBus(Audio::FAudioBusKey InAudioBusKey)
```

AST · строки 76–106

```
78 Если (IsInGameThread())
80   Если (!ActiveAudioBuses_GameThread.Contains(InAudioBusKey))
82     Завершает вызов без значения
85   Вызывает ActiveAudioBuses_GameThread.Remove(InAudioBusKey)
87   Вызывает FAudioThread::RunCommandOnAudioThread([this, InAudioBusKey]() { if (Audio::FMixerSourceManager* MixerSourceManager = GetMutableSourceManager()) { MixerSourceManager->StopAudioBus(InAudioBusKey); } })
95 Иначе
98   Если (Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice())
100     Вызывает MixerDevice->GameThreadMPSCCommand([this, InAudioBusKey] { StopAudioBus(InAudioBusKey); })
```

<a id="sym-1179728"></a>

## UAudioBusSubsystem::StopAudioBus::__anon856b88040302

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 88 · function

```
UAudioBusSubsystem::StopAudioBus::__anon856b88040302()
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [this, InAudioBusKey]
89 Если (Audio::FMixerSourceManager* MixerSourceManager = GetMutableSourceManager())
91   Вызывает MixerSourceManager->StopAudioBus(InAudioBusKey)
```

<a id="sym-1179729"></a>

## UAudioBusSubsystem::StopAudioBus::__anon856b88040402

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 101 · function

```
UAudioBusSubsystem::StopAudioBus::__anon856b88040402
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this, InAudioBusKey]
102 Вызывает StopAudioBus(InAudioBusKey)
```

<a id="sym-1179730"></a>

## UAudioBusSubsystem::IsAudioBusActive

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 108 · function

```
bool UAudioBusSubsystem::IsAudioBusActive(Audio::FAudioBusKey InAudioBusKey) const
```

AST · строки 108–121

```
110 Если (IsInGameThread())
112   Возвращает ActiveAudioBuses_GameThread.Contains(InAudioBusKey)
115 Вызывает check(IsInAudioThread())
116 Если (const Audio::FMixerSourceManager* MixerSourceManager = GetSourceManager())
118   Возвращает MixerSourceManager->IsAudioBusActive(InAudioBusKey)
120 Возвращает false
```

<a id="sym-1179731"></a>

## UAudioBusSubsystem::AddPatchInputForAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 123 · function

```
Audio::FPatchInput UAudioBusSubsystem::AddPatchInputForAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InFrames,int32 InChannels,float InGain)
```

AST · строки 123–137

```
125 Объявляет — Audio::FMixerSourceManager* SourceManager = GetMutableSourceManager();
126 Вызывает check(SourceManager)
128 Объявляет — Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice();
129 Если (!MixerDevice)
131   Возвращает Audio::FPatchInput()
134 Объявляет — Audio::FPatchInput PatchInput = MixerDevice->MakePatch(InFrames, InChannels, InGain);
135 Вызывает SourceManager->AddPendingAudioBusConnection(InAudioBusKey, InChannels, false, PatchInput)
136 Возвращает PatchInput
```

<a id="sym-1179732"></a>

## UAudioBusSubsystem::AddPatchOutputForAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 139 · function

```
Audio::FPatchOutputStrongPtr UAudioBusSubsystem::AddPatchOutputForAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InFrames,int32 InChannels,float InGain)
```

AST · строки 139–153

```
141 Объявляет — Audio::FMixerSourceManager* SourceManager = GetMutableSourceManager();
142 Вызывает check(SourceManager)
144 Объявляет — Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice();
145 Если (!MixerDevice)
147   Возвращает nullptr
150 Объявляет — Audio::FPatchOutputStrongPtr PatchOutput = MixerDevice->MakePatch(InFrames, InChannels, InGain);
151 Вызывает SourceManager->AddPendingAudioBusConnection(InAudioBusKey, InChannels, false, PatchOutput)
152 Возвращает PatchOutput
```

<a id="sym-1179733"></a>

## UAudioBusSubsystem::AddPatchInputForSoundAndAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 155 · function

```
Audio::FPatchInput UAudioBusSubsystem::AddPatchInputForSoundAndAudioBus(uint64 SoundInstanceID,Audio::FAudioBusKey AudioBusKey,int32 InFrames,int32 NumChannels,float InGain)
```

AST с фрагментами · строки 155–179

```
157 Объявляет — Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice();
158 Если (!MixerDevice)
160   Возвращает {}
163 Если (Audio::FPatchOutputStrongPtr PatchOutput = MixerDevice->MakePatch(InFrames, NumChannels, InGain))
165   Объявляет — Audio::FPatchInput PatchInput = MoveTemp(PatchOutput);
166   Вызывает AddPendingConnection(SoundInstanceID, FPendingConnection{ .PatchVariant = FPendingConnection::FPatchVariant(TInPlaceType<Audio::FPatchInput>(), PatchInput), .AudioBusKey = MoveTemp(AudioBusKey), .BlockSizeFrames = InFrames, .NumChannels = NumChannels, #if UE_AUDIO_PROFILERTRACE_ENABLED .InstanceID = SoundInstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED })
175   Возвращает PatchInput
178 Возвращает {}
```

<a id="sym-1179734"></a>

## UAudioBusSubsystem::AddPatchOutputForSoundAndAudioBus

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 181 · function

```
Audio::FPatchOutputStrongPtr UAudioBusSubsystem::AddPatchOutputForSoundAndAudioBus(uint64 SoundInstanceID,Audio::FAudioBusKey AudioBusKey,int32 InFrames,int32 NumChannels,float InGain)
```

AST с фрагментами · строки 181–204

```
183 Объявляет — Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice();
184 Если (!MixerDevice)
186   Возвращает {}
189 Если (Audio::FPatchOutputStrongPtr PatchOutput = MixerDevice->MakePatch(InFrames, NumChannels, InGain))
191   Вызывает AddPendingConnection(SoundInstanceID, FPendingConnection{ .PatchVariant = FPendingConnection::FPatchVariant(TInPlaceType<Audio::FPatchOutputStrongPtr>(), PatchOutput), .AudioBusKey = MoveTemp(AudioBusKey), .BlockSizeFrames = InFrames, .NumChannels = NumChannels, #if UE_AUDIO_PROFILERTRACE_ENABLED .InstanceID = SoundInstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED })
200   Возвращает PatchOutput
203 Возвращает {}
```

<a id="sym-1179735"></a>

## UAudioBusSubsystem::AddPendingConnection

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 206 · function

```
void UAudioBusSubsystem::AddPendingConnection(uint64 SoundInstanceID,FPendingConnection && PendingConnection)
```

AST · строки 206–211

```
208 Объявляет — FScopeLock ScopeLock(&Mutex);
209 Объявляет — FSoundInstanceConnections& SoundInstanceConnections = SoundInstanceConnectionMap.FindOrAdd(SoundInstanceID);
210 Вызывает SoundInstanceConnections.PendingConnections.Add(MoveTemp(PendingConnection))
```

<a id="sym-1179736"></a>

## UAudioBusSubsystem::ConnectPatches

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 213 · function

```
void UAudioBusSubsystem::ConnectPatches(uint64 SoundInstanceID)
```

AST с фрагментами · строки 213–251

```
215 Объявляет — TArray<FPendingConnection> PendingConnections = ExtractPendingConnectionsIfReady(SoundInstanceID);
216 Если (!PendingConnections.IsEmpty())
218   Объявляет — Audio::FMixerSourceManager* SourceManager = GetMutableSourceManager();
219   Вызывает check(SourceManager)
220   Перебор — for (FPendingConnection& PendingConnection : PendingConnections)
222     Выбор ветви — switch (PendingConnection.PatchVariant.GetIndex())
224       Ветка FPendingConnection::FPatchVariant::IndexOfType<Audio::FPatchInput>()
225         Вызывает SourceManager->AddPendingAudioBusConnection(MoveTemp(PendingConnection.AudioBusKey) , PendingConnection.NumChannels , PendingConnection.bIsAutomatic , MoveTemp(PendingConnection.PatchVariant.Get<Audio::FPatchInput>()) , INDEX_NONE #if UE_AUDIO_PROFILERTRACE_ENABLED , PendingConnection.InstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED )
235         Выходит из ближайшего цикла или switch — break;
236       Ветка FPendingConnection::FPatchVariant::IndexOfType<Audio::FPatchOutputStrongPtr>()
237         Вызывает SourceManager->AddPendingAudioBusConnection(MoveTemp(PendingConnection.AudioBusKey) , PendingConnection.NumChannels , PendingConnection.bIsAutomatic , MoveTemp(PendingConnection.PatchVariant.Get<Audio::FPatchOutputStrongPtr>()) , INDEX_NONE #if UE_AUDIO_PROFILERTRACE_ENABLED , PendingConnection.InstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED )
247         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1179737"></a>

## UAudioBusSubsystem::RemoveSound

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 253 · function

```
void UAudioBusSubsystem::RemoveSound(uint64 SoundInstanceID)
```

AST · строки 253–257

```
255 Объявляет — FScopeLock ScopeLock(&Mutex);
256 Вызывает SoundInstanceConnectionMap.Remove(SoundInstanceID)
```

<a id="sym-1179738"></a>

## UAudioBusSubsystem::ExtractPendingConnectionsIfReady

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 259 · function

```
TArray<UAudioBusSubsystem::FPendingConnection> UAudioBusSubsystem::ExtractPendingConnectionsIfReady(uint64 SoundInstanceID)
```

AST · строки 259–269

```
261 Объявляет — FScopeLock ScopeLock(&Mutex);
262 Если (FSoundInstanceConnections* SoundInstanceConnections = SoundInstanceConnectionMap.Find(SoundInstanceID))
264   Объявляет — TArray<FPendingConnection> PendingConnections = MoveTemp(SoundInstanceConnections->PendingConnections);
265   Вызывает SoundInstanceConnections->PendingConnections.Empty()
266   Возвращает PendingConnections
268 Возвращает {}
```

<a id="sym-1179739"></a>

## UAudioBusSubsystem::InitDefaultAudioBuses

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 271 · function

```
void UAudioBusSubsystem::InitDefaultAudioBuses()
```

AST · строки 271–311

```
273 Если (!ensure(IsInGameThread()))
275   Завершает вызов без значения
278 Если (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>())
280   Объявляет — TArray<TStrongObjectPtr<UAudioBus>> StaleBuses = DefaultAudioBuses;
281   Вызывает DefaultAudioBuses.Reset()
283   Перебор — for (const FDefaultAudioBusSettings& BusSettings : AudioSettings->DefaultAudioBuses)
285     Если (UObject* BusObject = BusSettings.AudioBus.TryLoad())
287       Если (UAudioBus* AudioBus = Cast<UAudioBus>(BusObject))
289         Объявляет — const int32 NumChannels = static_cast<int32>(AudioBus->AudioBusChannels) + 1;
290         Вызывает StartAudioBus(Audio::FAudioBusKey(AudioBus->GetUniqueID()), AudioBus->GetPathName(), NumChannels, false /* bInIsAutomatic */)
292         Объявляет — TStrongObjectPtr<UAudioBus>AddedBus(AudioBus);
293         Вызывает DefaultAudioBuses.AddUnique(AddedBus)
294         Вызывает StaleBuses.Remove(AddedBus)
299   Перебор — for (TStrongObjectPtr<UAudioBus>& Bus : StaleBuses)
301     Если (Bus.IsValid())
303       Вызывает StopAudioBus(Audio::FAudioBusKey(Bus->GetUniqueID()))
307 Иначе
309   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to initialize Default Audio Buses. Audio Settings not found.")
```

<a id="sym-1179740"></a>

## UAudioBusSubsystem::ShutdownDefaultAudioBuses

Source/Runtime/AudioMixer/Private/AudioBusSubsystem.cpp, строка 313 · function

```
void UAudioBusSubsystem::ShutdownDefaultAudioBuses()
```

AST · строки 313–330

```
315 Если (!ensure(IsInGameThread()))
317   Завершает вызов без значения
320 Цикл — for (TObjectIterator<UAudioBus> It; It; ++It)
322   Объявляет — UAudioBus* AudioBus = *It;
323   Если (AudioBus)
325     Вызывает StopAudioBus(Audio::FAudioBusKey(AudioBus->GetUniqueID()))
329 Вызывает DefaultAudioBuses.Reset()
```

<a id="sym-1179741"></a>

## UAudioDeviceNotificationSubsystem::Initialize

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 10 · function

```
void UAudioDeviceNotificationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1179742"></a>

## UAudioDeviceNotificationSubsystem::Deinitialize

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 14 · function

```
void UAudioDeviceNotificationSubsystem::Deinitialize()
```

AST · строки 14–27

```
16 Вызывает DefaultCaptureDeviceChanged.Clear()
17 Вызывает DefaultRenderDeviceChanged.Clear()
18 Вызывает DeviceAdded.Clear()
19 Вызывает DeviceRemoved.Clear()
20 Вызывает DeviceStateChanged.Clear()
22 Вызывает DefaultCaptureDeviceChangedNative.Clear()
23 Вызывает DefaultRenderDeviceChangedNative.Clear()
24 Вызывает DeviceAddedNative.Clear()
25 Вызывает DeviceRemovedNative.Clear()
26 Вызывает DeviceStateChangedNative.Clear()
```

<a id="sym-1179743"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 29 · function

```
void UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged(const Audio::EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 29–41

```
31 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
32 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, InAudioDeviceRole, DeviceId]() { if (WeakThis.IsValid()) { EAudioDeviceChangedRole NewRole = WeakThis->GetDeviceChangedRole(InAudioDeviceRole); WeakThis->DefaultCaptureDeviceChanged.Broadcast(NewRole, DeviceId); WeakThis->DefaultCaptureDeviceChangedNative.Broadcast(NewRole, DeviceId); } })
```

<a id="sym-1179744"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged::__anon0f3544310102

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 33 · function

```
UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged::__anon0f3544310102()
```

Лямбда AST · строки 33–40

```
32 Захват лямбды — [WeakThis, InAudioDeviceRole, DeviceId]
34 Если (WeakThis.IsValid())
36   Объявляет — EAudioDeviceChangedRole NewRole = WeakThis->GetDeviceChangedRole(InAudioDeviceRole);
37   Вызывает WeakThis->DefaultCaptureDeviceChanged.Broadcast(NewRole, DeviceId)
38   Вызывает WeakThis->DefaultCaptureDeviceChangedNative.Broadcast(NewRole, DeviceId)
```

<a id="sym-1179745"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 43 · function

```
void UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged(const Audio::EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 43–55

```
45 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
46 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, InAudioDeviceRole, DeviceId]() { if (WeakThis.IsValid()) { EAudioDeviceChangedRole NewRole = WeakThis->GetDeviceChangedRole(InAudioDeviceRole); WeakThis->DefaultRenderDeviceChanged.Broadcast(NewRole, DeviceId); WeakThis->DefaultRenderDeviceChangedNative.Broadcast(NewRole, DeviceId); } })
```

<a id="sym-1179746"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged::__anon0f3544310202

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 47 · function

```
UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged::__anon0f3544310202()
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [WeakThis, InAudioDeviceRole, DeviceId]
48 Если (WeakThis.IsValid())
50   Объявляет — EAudioDeviceChangedRole NewRole = WeakThis->GetDeviceChangedRole(InAudioDeviceRole);
51   Вызывает WeakThis->DefaultRenderDeviceChanged.Broadcast(NewRole, DeviceId)
52   Вызывает WeakThis->DefaultRenderDeviceChangedNative.Broadcast(NewRole, DeviceId)
```

<a id="sym-1179747"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceAdded

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 57 · function

```
void UAudioDeviceNotificationSubsystem::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 57–74

```
60 Если (!bIsRenderDevice)
62   Завершает вызов без значения
65 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
66 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, DeviceId]() { if (WeakThis.IsValid()) { WeakThis->DeviceAdded.Broadcast(DeviceId); WeakThis->DeviceAddedNative.Broadcast(DeviceId); } })
```

<a id="sym-1179748"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceAdded::__anon0f3544310302

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 67 · function

```
UAudioDeviceNotificationSubsystem::OnDeviceAdded::__anon0f3544310302()
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [WeakThis, DeviceId]
68 Если (WeakThis.IsValid())
70   Вызывает WeakThis->DeviceAdded.Broadcast(DeviceId)
71   Вызывает WeakThis->DeviceAddedNative.Broadcast(DeviceId)
```

<a id="sym-1179749"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceRemoved

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 76 · function

```
void UAudioDeviceNotificationSubsystem::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 76–93

```
79 Если (!bIsRenderDevice)
81   Завершает вызов без значения
84 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
85 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, DeviceId]() { if (WeakThis.IsValid()) { WeakThis->DeviceRemoved.Broadcast(DeviceId); WeakThis->DeviceRemovedNative.Broadcast(DeviceId); } })
```

<a id="sym-1179750"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceRemoved::__anon0f3544310402

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 86 · function

```
UAudioDeviceNotificationSubsystem::OnDeviceRemoved::__anon0f3544310402()
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [WeakThis, DeviceId]
87 Если (WeakThis.IsValid())
89   Вызывает WeakThis->DeviceRemoved.Broadcast(DeviceId)
90   Вызывает WeakThis->DeviceRemovedNative.Broadcast(DeviceId)
```

<a id="sym-1179751"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceStateChanged

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 95 · function

```
void UAudioDeviceNotificationSubsystem::OnDeviceStateChanged(const FString & DeviceId,const Audio::EAudioDeviceState InState,bool bIsRenderDevice)
```

AST · строки 95–113

```
98 Если (!bIsRenderDevice)
100   Завершает вызов без значения
103 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
104 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, DeviceId, InState]() { if (WeakThis.IsValid()) { EAudioDeviceChangedState NewState = WeakThis->GetDeviceChangedState(InState); WeakThis->DeviceStateChanged.Broadcast(DeviceId, NewState); WeakThis->DeviceStateChangedNative.Broadcast(DeviceId, NewState); } })
```

<a id="sym-1179752"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceStateChanged::__anon0f3544310502

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 105 · function

```
UAudioDeviceNotificationSubsystem::OnDeviceStateChanged::__anon0f3544310502()
```

Лямбда AST · строки 105–112

```
104 Захват лямбды — [WeakThis, DeviceId, InState]
106 Если (WeakThis.IsValid())
108   Объявляет — EAudioDeviceChangedState NewState = WeakThis->GetDeviceChangedState(InState);
109   Вызывает WeakThis->DeviceStateChanged.Broadcast(DeviceId, NewState)
110   Вызывает WeakThis->DeviceStateChangedNative.Broadcast(DeviceId, NewState)
```

<a id="sym-1179753"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceSwitched

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 115 · function

```
void UAudioDeviceNotificationSubsystem::OnDeviceSwitched(const FString & DeviceId)
```

AST · строки 115–126

```
117 Объявляет — TWeakObjectPtr<UAudioDeviceNotificationSubsystem> WeakThis(this);
118 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, DeviceId]() { if (WeakThis.IsValid()) { WeakThis->DeviceSwitched.Broadcast(DeviceId); WeakThis->DeviceSwitchedNative.Broadcast(DeviceId); } })
```

<a id="sym-1179754"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceSwitched::__anon0f3544310602

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 119 · function

```
UAudioDeviceNotificationSubsystem::OnDeviceSwitched::__anon0f3544310602()
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — [WeakThis, DeviceId]
120 Если (WeakThis.IsValid())
122   Вызывает WeakThis->DeviceSwitched.Broadcast(DeviceId)
123   Вызывает WeakThis->DeviceSwitchedNative.Broadcast(DeviceId)
```

<a id="sym-1179755"></a>

## UAudioDeviceNotificationSubsystem::GetDeviceChangedRole

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 128 · function

```
EAudioDeviceChangedRole UAudioDeviceNotificationSubsystem::GetDeviceChangedRole(Audio::EAudioDeviceRole InRole) const
```

AST · строки 128–151

```
130 Объявляет — EAudioDeviceChangedRole Role;
131 Выбор ветви — switch (InRole)
133   Ветка Audio::EAudioDeviceRole::Console
134     Записывает в Role значение EAudioDeviceChangedRole::Console
135     Выходит из ближайшего цикла или switch — break;
137   Ветка Audio::EAudioDeviceRole::Multimedia
138     Записывает в Role значение EAudioDeviceChangedRole::Multimedia
139     Выходит из ближайшего цикла или switch — break;
141   Ветка Audio::EAudioDeviceRole::Communications
142     Записывает в Role значение EAudioDeviceChangedRole::Communications
143     Выходит из ближайшего цикла или switch — break;
145   Ветка default
146     Записывает в Role значение EAudioDeviceChangedRole::Invalid
147     Выходит из ближайшего цикла или switch — break;
150 Возвращает Role
```

<a id="sym-1179756"></a>

## UAudioDeviceNotificationSubsystem::GetDeviceChangedState

Source/Runtime/AudioMixer/Private/AudioDeviceNotificationSubsystem.cpp, строка 153 · function

```
EAudioDeviceChangedState UAudioDeviceNotificationSubsystem::GetDeviceChangedState(Audio::EAudioDeviceState InState) const
```

AST · строки 153–180

```
155 Объявляет — EAudioDeviceChangedState OutState;
156 Выбор ветви — switch (InState)
158   Ветка Audio::EAudioDeviceState::Active
159     Записывает в OutState значение EAudioDeviceChangedState::Active
160     Выходит из ближайшего цикла или switch — break;
162   Ветка Audio::EAudioDeviceState::Disabled
163     Записывает в OutState значение EAudioDeviceChangedState::Disabled
164     Выходит из ближайшего цикла или switch — break;
166   Ветка Audio::EAudioDeviceState::NotPresent
167     Записывает в OutState значение EAudioDeviceChangedState::NotPresent
168     Выходит из ближайшего цикла или switch — break;
170   Ветка Audio::EAudioDeviceState::Unplugged
171     Записывает в OutState значение EAudioDeviceChangedState::Unplugged
172     Выходит из ближайшего цикла или switch — break;
174   Ветка default
175     Записывает в OutState значение EAudioDeviceChangedState::Invalid
176     Выходит из ближайшего цикла или switch — break;
179 Возвращает OutState
```

<a id="sym-1179757"></a>

## FAudioOutputDeviceInfo::FAudioOutputDeviceInfo

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 25 · function

```
FAudioOutputDeviceInfo::FAudioOutputDeviceInfo(const Audio::FAudioPlatformDeviceInfo & InDeviceInfo)
```

AST · строки 25–39

```
26 Инициализирует — : Name(InDeviceInfo.Name) , DeviceId(InDeviceInfo.DeviceId) , NumChannels(InDeviceInfo.NumChannels) , SampleRate(InDeviceInfo.SampleRate) , Format(EAudioMixerStreamDataFormatType(InDeviceInfo.Format)) , bIsSystemDefault(InDeviceInfo.bIsSystemDefault) , bIsCurrentDevice(false)
34 Перебор — for (EAudioMixerChannel::Type i : InDeviceInfo.OutputChannelArray)
36   Вызывает OutputChannelArray.Emplace(EAudioMixerChannelType(i))
```

<a id="sym-1179758"></a>

## UAudioMixerBlueprintLibrary::Conv_AudioOutputDeviceInfoToString

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 41 · function

```
FString UAudioMixerBlueprintLibrary::Conv_AudioOutputDeviceInfoToString(const FAudioOutputDeviceInfo & InDeviceInfo)
```

AST · строки 41–58

```
43 Объявляет — FString output = FString::Printf(TEXT("Device Name: %s, \nDevice Id: %s, \nNum Channels: %u, \nSample Rate: %u, \nFormat: %s,  \nIs System Default: %u, \n"), *InDeviceInfo.Name, *InDeviceInfo.DeviceId, InDeviceInfo.NumChannels, InDeviceInfo.SampleRate, *DataFormatAsString(EAudioMixerStreamDataFormatType(InDeviceInfo.Format)), InDeviceInfo.bIsSystemDefault);
47 Вызывает output.Append("Output Channel Array: \n")
49 Цикл — for (int32 i = 0; i < InDeviceInfo.NumChannels; ++i)
51   Если (i < InDeviceInfo.OutputChannelArray.Num())
53     Обновляет output операцией += с FString::Printf(TEXT("	%d: %s \n"), i, ToString(InDeviceInfo.OutputChannelArray[i]))
57 Возвращает output
```

<a id="sym-1179759"></a>

## DataFormatAsString

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 60 · function

```
FString DataFormatAsString(EAudioMixerStreamDataFormatType type)
```

AST · строки 60–75

```
62 Выбор ветви — switch (type)
64   Ветка EAudioMixerStreamDataFormatType::Unknown
65     Возвращает FString("Unknown")
66   Ветка EAudioMixerStreamDataFormatType::Float
67     Возвращает FString("Float")
68   Ветка EAudioMixerStreamDataFormatType::Int16
69     Возвращает FString("Int16")
70   Ветка EAudioMixerStreamDataFormatType::Unsupported
71     Возвращает FString("Unsupported")
72   Ветка default
73     Возвращает FString("Invalid Format Type")
```

<a id="sym-1179760"></a>

## UAudioMixerBlueprintLibrary::AddMasterSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 78 · function

```
void UAudioMixerBlueprintLibrary::AddMasterSubmixEffect(const UObject * WorldContextObject,USoundEffectSubmixPreset * SubmixEffectPreset)
```

AST · строки 78–100

```
80 Если (!SubmixEffectPreset)
82   Вызывает UE_LOGF(LogAudioMixer, Warning, "AddMasterSubmixEffect was passed invalid submix effect preset")
83   Завершает вызов без значения
86 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
88   Объявляет — FSoundEffectSubmixInitData InitData;
89   Записывает в InitData.SampleRate значение MixerDevice->GetSampleRate()
90   Записывает в InitData.DeviceID значение MixerDevice->DeviceID
91   Записывает в InitData.PresetSettings значение nullptr
92   Записывает в InitData.ParentPresetUniqueId значение SubmixEffectPreset->GetUniqueID()
95   Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
96   Вызывает SoundEffectSubmix->SetEnabled(true)
98   Вызывает MixerDevice->AddMasterSubmixEffect(SoundEffectSubmix)
```

<a id="sym-1179761"></a>

## UAudioMixerBlueprintLibrary::RemoveMasterSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 102 · function

```
void UAudioMixerBlueprintLibrary::RemoveMasterSubmixEffect(const UObject * WorldContextObject,USoundEffectSubmixPreset * SubmixEffectPreset)
```

AST · строки 102–117

```
104 Если (!SubmixEffectPreset)
106   Вызывает UE_LOGF(LogAudioMixer, Warning, "RemoveMasterSubmixEffect was passed invalid submix effect preset")
107   Завершает вызов без значения
110 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
113   Объявляет — uint32 SubmixPresetUniqueId = SubmixEffectPreset->GetUniqueID();
115   Вызывает MixerDevice->RemoveMasterSubmixEffect(SubmixPresetUniqueId)
```

<a id="sym-1179762"></a>

## UAudioMixerBlueprintLibrary::ClearMasterSubmixEffects

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 119 · function

```
void UAudioMixerBlueprintLibrary::ClearMasterSubmixEffects(const UObject * WorldContextObject)
```

AST · строки 119–125

```
121 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
123   Вызывает MixerDevice->ClearMasterSubmixEffects()
```

<a id="sym-1179763"></a>

## UAudioMixerBlueprintLibrary::AddSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 127 · function

```
int32 UAudioMixerBlueprintLibrary::AddSubmixEffect(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,USoundEffectSubmixPreset * SubmixEffectPreset)
```

AST · строки 127–148

```
129 Если (!SubmixEffectPreset || !InSoundSubmix)
131   Возвращает 0
134 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
136   Объявляет — FSoundEffectSubmixInitData InitData;
137   Записывает в InitData.DeviceID значение MixerDevice->DeviceID
138   Записывает в InitData.SampleRate значение MixerDevice->GetSampleRate()
139   Записывает в InitData.ParentPresetUniqueId значение SubmixEffectPreset->GetUniqueID()
141   Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
142   Вызывает SoundEffectSubmix->SetEnabled(true)
144   Возвращает MixerDevice->AddSubmixEffect(InSoundSubmix, SoundEffectSubmix)
147 Возвращает 0
```

<a id="sym-1179764"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectPreset

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 150 · function

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectPreset(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,USoundEffectSubmixPreset * InSubmixEffectPreset)
```

Передаёт управление RemoveSubmixEffect с аргументами WorldContextObject, InSoundSubmix, InSubmixEffectPreset. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает RemoveSubmixEffect(WorldContextObject, InSoundSubmix, InSubmixEffectPreset)
```

<a id="sym-1179765"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 155 · function

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffect(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,USoundEffectSubmixPreset * InSubmixEffectPreset)
```

AST · строки 155–162

```
157 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
159   Объявляет — uint32 SubmixPresetUniqueId = InSubmixEffectPreset->GetUniqueID();
160   Вызывает MixerDevice->RemoveSubmixEffect(InSoundSubmix, SubmixPresetUniqueId)
```

<a id="sym-1179766"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectPresetAtIndex

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 164 · function

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectPresetAtIndex(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex)
```

Передаёт управление RemoveSubmixEffectAtIndex с аргументами WorldContextObject, InSoundSubmix, SubmixChainIndex. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает RemoveSubmixEffectAtIndex(WorldContextObject, InSoundSubmix, SubmixChainIndex)
```

<a id="sym-1179767"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectAtIndex

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 169 · function

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectAtIndex(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex)
```

AST · строки 169–175

```
171 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
173   Вызывает MixerDevice->RemoveSubmixEffectAtIndex(InSoundSubmix, SubmixChainIndex)
```

<a id="sym-1179768"></a>

## UAudioMixerBlueprintLibrary::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 177 · function

```
void UAudioMixerBlueprintLibrary::ReplaceSoundEffectSubmix(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex,USoundEffectSubmixPreset * SubmixEffectPreset)
```

Передаёт управление ReplaceSubmixEffect с аргументами WorldContextObject, InSoundSubmix, SubmixChainIndex, SubmixEffectPreset. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает ReplaceSubmixEffect(WorldContextObject, InSoundSubmix, SubmixChainIndex, SubmixEffectPreset)
```

<a id="sym-1179769"></a>

## UAudioMixerBlueprintLibrary::ReplaceSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 182 · function

```
void UAudioMixerBlueprintLibrary::ReplaceSubmixEffect(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex,USoundEffectSubmixPreset * SubmixEffectPreset)
```

AST · строки 182–199

```
184 Если (!SubmixEffectPreset || !InSoundSubmix)
186   Завершает вызов без значения
189 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
191   Объявляет — FSoundEffectSubmixInitData InitData;
192   Записывает в InitData.SampleRate значение MixerDevice->GetSampleRate()
194   Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
195   Вызывает SoundEffectSubmix->SetEnabled(true)
197   Вызывает MixerDevice->ReplaceSoundEffectSubmix(InSoundSubmix, SubmixChainIndex, SoundEffectSubmix)
```

<a id="sym-1179770"></a>

## UAudioMixerBlueprintLibrary::ClearSubmixEffects

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 201 · function

```
void UAudioMixerBlueprintLibrary::ClearSubmixEffects(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix)
```

AST · строки 201–207

```
203 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
205   Вызывает MixerDevice->ClearSubmixEffects(InSoundSubmix)
```

<a id="sym-1179771"></a>

## UAudioMixerBlueprintLibrary::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 209 · function

```
void UAudioMixerBlueprintLibrary::SetSubmixEffectChainOverride(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,TArray<USoundEffectSubmixPreset * > InSubmixEffectPresetChain,float InFadeTimeSec)
```

AST · строки 209–236

```
211 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
213   Объявляет — TArray<FSoundEffectSubmixPtr> NewSubmixEffectPresetChain;
215   Перебор — for (USoundEffectSubmixPreset* SubmixEffectPreset : InSubmixEffectPresetChain)
217     Если (SubmixEffectPreset)
219       Объявляет — FSoundEffectSubmixInitData InitData;
220       Записывает в InitData.DeviceID значение MixerDevice->DeviceID
221       Записывает в InitData.SampleRate значение MixerDevice->GetSampleRate()
222       Записывает в InitData.ParentPresetUniqueId значение SubmixEffectPreset->GetUniqueID()
224       Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
225       Вызывает SoundEffectSubmix->SetEnabled(true)
227       Вызывает NewSubmixEffectPresetChain.Add(SoundEffectSubmix)
231   Если (NewSubmixEffectPresetChain.Num() > 0)
233     Вызывает MixerDevice->SetSubmixEffectChainOverride(InSoundSubmix, NewSubmixEffectPresetChain, InFadeTimeSec)
```

<a id="sym-1179772"></a>

## UAudioMixerBlueprintLibrary::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 238 · function

```
void UAudioMixerBlueprintLibrary::ClearSubmixEffectChainOverride(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,float InFadeTimeSec)
```

AST · строки 238–244

```
240 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
242   Вызывает MixerDevice->ClearSubmixEffectChainOverride(InSoundSubmix, InFadeTimeSec)
```

<a id="sym-1179773"></a>

## UAudioMixerBlueprintLibrary::StartRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 246 · function

```
void UAudioMixerBlueprintLibrary::StartRecordingOutput(const UObject * WorldContextObject,float ExpectedDuration,USoundSubmix * SubmixToRecord)
```

AST · строки 246–256

```
248 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
250   Вызывает MixerDevice->StartRecording(SubmixToRecord, ExpectedDuration)
252 Иначе
254   Вызывает UE_LOGF(LogAudioMixer, Error, "Output recording is an audio mixer only feature.")
```

<a id="sym-1179774"></a>

## UAudioMixerBlueprintLibrary::StopRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 258 · function

```
USoundWave * UAudioMixerBlueprintLibrary::StopRecordingOutput(const UObject * WorldContextObject,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundSubmix * SubmixToRecord,USoundWave * ExistingSoundWaveToOverwrite)
```

AST · строки 258–315

```
260 Если (RecordingData.IsValid())
262   Вызывает UE_LOGF(LogAudioMixer, Warning, "Abandoning existing write operation. If you'd like to export multiple submix recordings at the same time, use Start/Finish Recording Submix Output instead.")
265 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
267   Объявляет — float SampleRate;
268   Объявляет — float ChannelCount;
271   Объявляет — Audio::FAlignedFloatBuffer& RecordedBuffer = MixerDevice->StopRecording(SubmixToRecord, ChannelCount, SampleRate);
273   Если (RecordedBuffer.Num() == 0)
275     Вызывает UE_LOGF(LogAudioMixer, Warning, "No audio data. Did you call Start Recording Output?")
276     Возвращает nullptr
280   Вызывает RecordingData.Reset(new Audio::FAudioRecordingData())
281   Записывает в RecordingData->InputBuffer значение Audio::TSampleBuffer<int16>(RecordedBuffer, ChannelCount, SampleRate)
283   Выбор ветви — switch (ExportType)
285     Ветка EAudioRecordingExportType::SoundWave
287       Объявляет — USoundWave* ResultingSoundWave = RecordingData->Writer.SynchronouslyWriteSoundWave(RecordingData->InputBuffer, &Name, &Path);
288       Вызывает RecordingData.Reset()
289       Возвращает ResultingSoundWave
291     Ветка EAudioRecordingExportType::WavFile
293       Вызывает RecordingData->Writer.BeginWriteToWavFile(RecordingData->InputBuffer, Name, Path, [SubmixToRecord]() { if (SubmixToRecord && SubmixToRecord->OnSubmixRecordedFileDone.IsBound()) { SubmixToRecord->OnSubmixRecordedFileDone.Broadcast(nullptr); } // I'm gonna try this, but I do not feel great about it. RecordingData.Reset(); })
303       Выходит из ближайшего цикла или switch — break;
305     Ветка default
306       Выходит из ближайшего цикла или switch — break;
309 Иначе
311   Вызывает UE_LOGF(LogAudioMixer, Error, "Output recording is an audio mixer only feature.")
314 Возвращает nullptr
```

<a id="sym-1179775"></a>

## UAudioMixerBlueprintLibrary::StopRecordingOutput::__anon89c6995a0102

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 294 · function

```
UAudioMixerBlueprintLibrary::StopRecordingOutput::__anon89c6995a0102()
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — [SubmixToRecord]
295 Если (SubmixToRecord && SubmixToRecord->OnSubmixRecordedFileDone.IsBound())
297   Вызывает SubmixToRecord->OnSubmixRecordedFileDone.Broadcast(nullptr)
301 Вызывает RecordingData.Reset()
```

<a id="sym-1179776"></a>

## UAudioMixerBlueprintLibrary::PauseRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 317 · function

```
void UAudioMixerBlueprintLibrary::PauseRecordingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToPause)
```

AST · строки 317–327

```
319 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
321   Вызывает MixerDevice->PauseRecording(SubmixToPause)
323 Иначе
325   Вызывает UE_LOGF(LogAudioMixer, Error, "Output recording is an audio mixer only feature.")
```

<a id="sym-1179777"></a>

## UAudioMixerBlueprintLibrary::ResumeRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 329 · function

```
void UAudioMixerBlueprintLibrary::ResumeRecordingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToResume)
```

AST · строки 329–339

```
331 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
333   Вызывает MixerDevice->ResumeRecording(SubmixToResume)
335 Иначе
337   Вызывает UE_LOGF(LogAudioMixer, Error, "Output recording is an audio mixer only feature.")
```

<a id="sym-1179778"></a>

## UAudioMixerBlueprintLibrary::StartAnalyzingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 341 · function

```
void UAudioMixerBlueprintLibrary::StartAnalyzingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToAnalyze,EFFTSize FFTSize,EFFTPeakInterpolationMethod InterpolationMethod,EFFTWindowType WindowType,float HopSize,EAudioSpectrumType AudioSpectrumType)
```

AST · строки 341–352

```
343 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
345   Объявляет — FSoundSpectrumAnalyzerSettings Settings = USoundSubmix::GetSpectrumAnalyzerSettings(FFTSize, InterpolationMethod, WindowType, HopSize, AudioSpectrumType);
346   Вызывает MixerDevice->StartSpectrumAnalysis(SubmixToAnalyze, Settings)
348 Иначе
350   Вызывает UE_LOGF(LogAudioMixer, Error, "Spectrum Analysis is an audio mixer only feature.")
```

<a id="sym-1179779"></a>

## UAudioMixerBlueprintLibrary::StopAnalyzingOutput

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 354 · function

```
void UAudioMixerBlueprintLibrary::StopAnalyzingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToStopAnalyzing)
```

AST · строки 354–364

```
356 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
358   Вызывает MixerDevice->StopSpectrumAnalysis(SubmixToStopAnalyzing)
360 Иначе
362   Вызывает UE_LOGF(LogAudioMixer, Error, "Spectrum Analysis is an audio mixer only feature.")
```

<a id="sym-1179780"></a>

## UAudioMixerBlueprintLibrary::MakeMusicalSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 366 · function

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakeMusicalSpectralAnalysisBandSettings(int32 InNumNotes,EMusicalNoteName InStartingMusicalNote,int32 InStartingOctave,int32 InAttackTimeMsec,int32 InReleaseTimeMsec)
```

AST · строки 366–403

```
369 Записывает в InNumNotes значение FMath::Clamp(InNumNotes, 0, 10000)
370 Записывает в InStartingOctave значение FMath::Clamp(InStartingOctave, -1, 10)
371 Записывает в InAttackTimeMsec значение FMath::Clamp(InAttackTimeMsec, 0, 10000)
372 Записывает в InReleaseTimeMsec значение FMath::Clamp(InReleaseTimeMsec, 0, 10000)
375 Объявляет — const float BandsPerOctave = 12.f;
377 Объявляет — const float QFactor = 1.f / (FMath::Pow(2.f, 1.f / BandsPerOctave) - 1.f);
381 Объявляет — int32 NoteIndex = static_cast<int32>(InStartingMusicalNote) - static_cast<int32>(EMusicalNoteName::A);
383 Обновляет NoteIndex операцией += с 12 * (InStartingOctave - 4)
385 Объявляет — const float StartingFrequency = 440.f * FMath::Pow(2.f, static_cast<float>(NoteIndex) / 12.f);
388 Объявляет — TArray<FSoundSubmixSpectralAnalysisBandSettings> BandSettingsArray;
389 Цикл — for (int32 i = 0; i < InNumNotes; i++)
391   Объявляет — FSoundSubmixSpectralAnalysisBandSettings BandSettings;
393   Записывает в BandSettings.BandFrequency значение Audio::FPseudoConstantQ::GetConstantQCenterFrequency(i, StartingFrequency, BandsPerOctave)
395   Записывает в BandSettings.QFactor значение QFactor
396   Записывает в BandSettings.AttackTimeMsec значение InAttackTimeMsec
397   Записывает в BandSettings.ReleaseTimeMsec значение InReleaseTimeMsec
399   Вызывает BandSettingsArray.Add(BandSettings)
402 Возвращает BandSettingsArray
```

<a id="sym-1179781"></a>

## UAudioMixerBlueprintLibrary::MakeFullSpectrumSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 405 · function

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakeFullSpectrumSpectralAnalysisBandSettings(int32 InNumBands,float InMinimumFrequency,float InMaximumFrequency,int32 InAttackTimeMsec,int32 InReleaseTimeMsec)
```

AST · строки 405–434

```
408 Записывает в InNumBands значение FMath::Clamp(InNumBands, 0, 10000)
409 Записывает в InMinimumFrequency значение FMath::Clamp(InMinimumFrequency, 20.0f, 20000.0f)
410 Записывает в InMaximumFrequency значение FMath::Clamp(InMaximumFrequency, InMinimumFrequency, 20000.0f)
411 Записывает в InAttackTimeMsec значение FMath::Clamp(InAttackTimeMsec, 0, 10000)
412 Записывает в InReleaseTimeMsec значение FMath::Clamp(InReleaseTimeMsec, 0, 10000)
415 Объявляет — const float NumOctaves = FMath::Loge(InMaximumFrequency / InMinimumFrequency) / FMath::Loge(2.f);
416 Объявляет — const float BandsPerOctave = static_cast<float>(InNumBands) / FMath::Max(NumOctaves, 0.01f);
417 Объявляет — const float QFactor = 1.f / (FMath::Pow(2.f, 1.f / FMath::Max(BandsPerOctave, 0.01f)) - 1.f);
419 Объявляет — TArray<FSoundSubmixSpectralAnalysisBandSettings> BandSettingsArray;
420 Цикл — for (int32 i = 0; i < InNumBands; i++)
422   Объявляет — FSoundSubmixSpectralAnalysisBandSettings BandSettings;
424   Записывает в BandSettings.BandFrequency значение Audio::FPseudoConstantQ::GetConstantQCenterFrequency(i, InMinimumFrequency, BandsPerOctave)
426   Записывает в BandSettings.QFactor значение QFactor
427   Записывает в BandSettings.AttackTimeMsec значение InAttackTimeMsec
428   Записывает в BandSettings.ReleaseTimeMsec значение InReleaseTimeMsec
430   Вызывает BandSettingsArray.Add(BandSettings)
433 Возвращает BandSettingsArray
```

<a id="sym-1179782"></a>

## UAudioMixerBlueprintLibrary::MakePresetSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 436 · function

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakePresetSpectralAnalysisBandSettings(EAudioSpectrumBandPresetType InBandPresetType,int32 InNumBands,int32 InAttackTimeMsec,int32 InReleaseTimeMsec)
```

AST · строки 436–470

```
438 Объявляет — float MinimumFrequency = 20.f;
439 Объявляет — float MaximumFrequency = 20000.f;
444 Выбор ветви — switch (InBandPresetType)
446   Ветка EAudioSpectrumBandPresetType::KickDrum
447     Записывает в MinimumFrequency значение 40.f
448     Записывает в MaximumFrequency значение 100.f
449     Выходит из ближайшего цикла или switch — break;
451   Ветка EAudioSpectrumBandPresetType::SnareDrum
452     Записывает в MinimumFrequency значение 150.f
453     Записывает в MaximumFrequency значение 4500.f
454     Выходит из ближайшего цикла или switch — break;
456   Ветка EAudioSpectrumBandPresetType::Voice
457     Записывает в MinimumFrequency значение 300.f
458     Записывает в MaximumFrequency значение 3000.f
459     Выходит из ближайшего цикла или switch — break;
461   Ветка EAudioSpectrumBandPresetType::Cymbals
462     Записывает в MinimumFrequency значение 6000.f
463     Записывает в MaximumFrequency значение 16000.f
464     Выходит из ближайшего цикла или switch — break;
469 Возвращает MakeFullSpectrumSpectralAnalysisBandSettings(InNumBands, MinimumFrequency, MaximumFrequency, InAttackTimeMsec, InReleaseTimeMsec)
```

<a id="sym-1179783"></a>

## UAudioMixerBlueprintLibrary::GetMagnitudeForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 472 · function

```
void UAudioMixerBlueprintLibrary::GetMagnitudeForFrequencies(const UObject * WorldContextObject,const TArray<float> & Frequencies,TArray<float> & Magnitudes,USoundSubmix * SubmixToAnalyze)
```

AST · строки 472–482

```
474 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
476   Вызывает MixerDevice->GetMagnitudesForFrequencies(SubmixToAnalyze, Frequencies, Magnitudes)
478 Иначе
480   Вызывает UE_LOGF(LogAudioMixer, Error, "Getting magnitude for frequencies is an audio mixer only feature.")
```

<a id="sym-1179784"></a>

## UAudioMixerBlueprintLibrary::GetPhaseForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 484 · function

```
void UAudioMixerBlueprintLibrary::GetPhaseForFrequencies(const UObject * WorldContextObject,const TArray<float> & Frequencies,TArray<float> & Phases,USoundSubmix * SubmixToAnalyze)
```

AST · строки 484–494

```
486 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
488   Вызывает MixerDevice->GetPhasesForFrequencies(SubmixToAnalyze, Frequencies, Phases)
490 Иначе
492   Вызывает UE_LOGF(LogAudioMixer, Error, "Output recording is an audio mixer only feature.")
```

<a id="sym-1179785"></a>

## UAudioMixerBlueprintLibrary::AddSourceEffectToPresetChain

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 496 · function

```
void UAudioMixerBlueprintLibrary::AddSourceEffectToPresetChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,FSourceEffectChainEntry Entry)
```

AST · строки 496–518

```
498 Если (!PresetChain)
500   Вызывает UE_LOGF(LogAudioMixer, Warning, "AddSourceEffectToPresetChain was passed invalid preset chain")
501   Завершает вызов без значения
504 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
506   Объявляет — TArray<FSourceEffectChainEntry> Chain;
508   Объявляет — uint32 PresetChainId = PresetChain->GetUniqueID();
510   Если (!MixerDevice->GetCurrentSourceEffectChain(PresetChainId, Chain))
512     Записывает в Chain значение PresetChain->Chain
515   Вызывает Chain.Add(Entry)
516   Вызывает MixerDevice->UpdateSourceEffectChain(PresetChainId, Chain, PresetChain->bPlayEffectChainTails)
```

<a id="sym-1179786"></a>

## UAudioMixerBlueprintLibrary::RemoveSourceEffectFromPresetChain

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 520 · function

```
void UAudioMixerBlueprintLibrary::RemoveSourceEffectFromPresetChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,int32 EntryIndex)
```

AST · строки 520–546

```
522 Если (!PresetChain)
524   Вызывает UE_LOGF(LogAudioMixer, Warning, "RemoveSourceEffectFromPresetChain was passed invalid preset chain")
525   Завершает вызов без значения
528 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
530   Объявляет — TArray<FSourceEffectChainEntry> Chain;
532   Объявляет — uint32 PresetChainId = PresetChain->GetUniqueID();
534   Если (!MixerDevice->GetCurrentSourceEffectChain(PresetChainId, Chain))
536     Записывает в Chain значение PresetChain->Chain
539   Если (EntryIndex >= 0 && EntryIndex < Chain.Num())
541     Вызывает Chain.RemoveAt(EntryIndex)
542     Вызывает MixerDevice->UpdateSourceEffectChain(PresetChainId, Chain, PresetChain->bPlayEffectChainTails)
```

<a id="sym-1179787"></a>

## UAudioMixerBlueprintLibrary::SetBypassSourceEffectChainEntry

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 548 · function

```
void UAudioMixerBlueprintLibrary::SetBypassSourceEffectChainEntry(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,int32 EntryIndex,bool bBypassed)
```

AST · строки 548–573

```
550 Если (!PresetChain)
552   Вызывает UE_LOGF(LogAudioMixer, Warning, "SetBypassSourceEffectChainEntry was passed invalid preset chain")
553   Завершает вызов без значения
556 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
558   Объявляет — TArray<FSourceEffectChainEntry> Chain;
560   Объявляет — uint32 PresetChainId = PresetChain->GetUniqueID();
562   Если (!MixerDevice->GetCurrentSourceEffectChain(PresetChainId, Chain))
564     Записывает в Chain значение PresetChain->Chain
567   Если (EntryIndex >= 0 && EntryIndex < Chain.Num())
569     Записывает в Chain[EntryIndex].bBypass значение bBypassed
570     Вызывает MixerDevice->UpdateSourceEffectChain(PresetChainId, Chain, PresetChain->bPlayEffectChainTails)
```

<a id="sym-1179788"></a>

## UAudioMixerBlueprintLibrary::GetNumberOfEntriesInSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 575 · function

```
int32 UAudioMixerBlueprintLibrary::GetNumberOfEntriesInSourceEffectChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain)
```

AST · строки 575–598

```
577 Если (!PresetChain)
579   Вызывает UE_LOGF(LogAudioMixer, Warning, "GetNumberOfEntriesInSourceEffectChain was passed invalid preset chain")
580   Возвращает 0
583 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
585   Объявляет — TArray<FSourceEffectChainEntry> Chain;
587   Объявляет — uint32 PresetChainId = PresetChain->GetUniqueID();
589   Если (!MixerDevice->GetCurrentSourceEffectChain(PresetChainId, Chain))
591     Возвращает PresetChain->Chain.Num()
594   Возвращает Chain.Num()
597 Возвращает 0
```

<a id="sym-1179789"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundForPlayback

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 600 · function

```
void UAudioMixerBlueprintLibrary::PrimeSoundForPlayback(USoundWave * SoundWave,const FOnSoundLoadComplete OnLoadCompletion)
```

AST · строки 600–625

```
602 Если (!SoundWave)
604   Вызывает UE_LOGF(LogAudioMixer, Warning, "Prime Sound For Playback called with a null SoundWave pointer.")
605   Вызывает OnLoadCompletion.ExecuteIfBound(SoundWave, true)
607   Завершает вызов без значения
610 Объявляет — TSharedRef<const FSoundWaveProxy> SoundWaveProxy = SoundWave->GetSoundWaveProxy();
612 Вызывает IStreamingManager::Get().GetAudioStreamingManager().RequestChunk(SoundWaveProxy->GetSoundWaveDataRef(), 1, [OnLoadCompletion, SoundWave](EAudioChunkLoadResult InResult) { AsyncTask(ENamedThreads::GameThread, [OnLoadCompletion, SoundWave, InResult]() { if (InResult == EAudioChunkLoadResult::Completed || InResult == EAudioChunkLoadResult::AlreadyLoaded) { OnLoadCompletion.ExecuteIfBound(SoundWave, false); } else { OnLoadCompletion.ExecuteIfBound(SoundWave, true); } }); })
```

<a id="sym-1179790"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundForPlayback::__anon89c6995a0202

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 613 · function

```
UAudioMixerBlueprintLibrary::PrimeSoundForPlayback::__anon89c6995a0202(EAudioChunkLoadResult InResult)
```

Лямбда AST · строки 613–624

```
612 Захват лямбды — [OnLoadCompletion, SoundWave]
614 Вызывает AsyncTask(ENamedThreads::GameThread, [OnLoadCompletion, SoundWave, InResult]() { if (InResult == EAudioChunkLoadResult::Completed || InResult == EAudioChunkLoadResult::AlreadyLoaded) { OnLoadCompletion.ExecuteIfBound(SoundWave, false); } else { OnLoadCompletion.ExecuteIfBound(SoundWave, true); } })
```

<a id="sym-1179791"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundForPlayback::__anon89c6995a0202::__anon89c6995a0302

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 614 · function

```
UAudioMixerBlueprintLibrary::PrimeSoundForPlayback::__anon89c6995a0202::__anon89c6995a0302()
```

Лямбда AST · строки 614–623

```
614 Захват лямбды — [OnLoadCompletion, SoundWave, InResult]
615 Если (InResult == EAudioChunkLoadResult::Completed || InResult == EAudioChunkLoadResult::AlreadyLoaded)
617   Вызывает OnLoadCompletion.ExecuteIfBound(SoundWave, false)
619 Иначе
621   Вызывает OnLoadCompletion.ExecuteIfBound(SoundWave, true)
```

<a id="sym-1179792"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundCueForPlayback

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 627 · function

```
void UAudioMixerBlueprintLibrary::PrimeSoundCueForPlayback(USoundCue * SoundCue)
```

AST · строки 627–633

```
629 Если (SoundCue)
631   Вызывает SoundCue->PrimeSoundCue()
```

<a id="sym-1179793"></a>

## UAudioMixerBlueprintLibrary::TrimAudioCache

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 635 · function

```
float UAudioMixerBlueprintLibrary::TrimAudioCache(float InMegabytesToFree)
```

AST · строки 635–640

```
637 Объявляет — uint64 NumBytesToFree = (uint64) (((double)InMegabytesToFree) * 1024.0 * 1024.0);
638 Объявляет — uint64 NumBytesFreed = IStreamingManager::Get().GetAudioStreamingManager().TrimMemory(NumBytesToFree);
639 Возвращает (float)(((double) NumBytesFreed / 1024) / 1024.0)
```

<a id="sym-1179794"></a>

## UAudioMixerBlueprintLibrary::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 642 · function

```
void UAudioMixerBlueprintLibrary::StartAudioBus(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

AST · строки 642–662

```
644 Если (!AudioBus)
646   Вызывает UE_LOGF(LogAudioMixer, Error, "Start Audio Bus called with an invalid Audio Bus.")
647   Завершает вызов без значения
649 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
651   Объявляет — uint32 AudioBusId = AudioBus->GetUniqueID();
652   Объявляет — int32 NumChannels = (int32)AudioBus->AudioBusChannels + 1;
654   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
655   Вызывает check(AudioBusSubsystem)
656   Вызывает AudioBusSubsystem->StartAudioBus(Audio::FAudioBusKey(AudioBusId), AudioBus->GetPathName(), NumChannels, false)
658 Иначе
660   Вызывает UE_LOGF(LogAudioMixer, Error, "Audio buses are an audio mixer only feature. Please run the game with audio mixer enabled for this feature.")
```

<a id="sym-1179795"></a>

## UAudioMixerBlueprintLibrary::StopAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 664 · function

```
void UAudioMixerBlueprintLibrary::StopAudioBus(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

AST · строки 664–682

```
666 Если (!AudioBus)
668   Вызывает UE_LOGF(LogAudioMixer, Error, "Stop Audio Bus called with an invalid Audio Bus.")
669   Завершает вызов без значения
671 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
673   Объявляет — uint32 AudioBusId = AudioBus->GetUniqueID();
674   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
675   Вызывает check(AudioBusSubsystem)
676   Вызывает AudioBusSubsystem->StopAudioBus(Audio::FAudioBusKey(AudioBusId))
678 Иначе
680   Вызывает UE_LOGF(LogAudioMixer, Error, "Audio buses are an audio mixer only feature. Please run the game with audio mixer enabled for this feature.")
```

<a id="sym-1179796"></a>

## UAudioMixerBlueprintLibrary::IsAudioBusActive

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 684 · function

```
bool UAudioMixerBlueprintLibrary::IsAudioBusActive(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

AST · строки 684–703

```
686 Если (!AudioBus)
688   Вызывает UE_LOGF(LogAudioMixer, Error, "Is Audio Bus Active called with an invalid Audio Bus.")
689   Возвращает false
691 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
693   Объявляет — uint32 AudioBusId = AudioBus->GetUniqueID();
694   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
695   Вызывает check(AudioBusSubsystem)
696   Возвращает AudioBusSubsystem->IsAudioBusActive(Audio::FAudioBusKey(AudioBusId))
698 Иначе
700   Вызывает UE_LOGF(LogAudioMixer, Error, "Audio buses are an audio mixer only feature. Please run the game with audio mixer enabled for this feature.")
701   Возвращает false
```

<a id="sym-1179797"></a>

## UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 705 · function

```
void UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,UAudioBus * AudioBus)
```

AST · строки 705–751

```
707 Если (!SoundSubmix)
709   Вызывает UE_LOGF(LogAudioMixer, Error, "RegisterAudioBusToSubmix called with an invalid Submix.")
710   Завершает вызов без значения
713 Если (!AudioBus)
715   Вызывает UE_LOGF(LogAudioMixer, Error, "RegisterAudioBusToSubmix called with an invalid Audio Bus.")
716   Завершает вызов без значения
719 Если (!IsInAudioThread())
722   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, SoundSubmix, AudioBus]() { RegisterAudioBusToSubmix(WorldContextObject, SoundSubmix, AudioBus); })
727   Завершает вызов без значения
730 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
732   Объявляет — Audio::FMixerSubmixPtr MixerSubmixPtr = MixerDevice->GetSubmixInstance(SoundSubmix).Pin();
734   Если (MixerSubmixPtr.IsValid())
736     Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
737     Вызывает check(AudioBusSubsystem)
739     Объявляет — const Audio::FAudioBusKey AudioBusKey = Audio::FAudioBusKey(AudioBus->GetUniqueID());
740     Вызывает MixerSubmixPtr->RegisterAudioBus(AudioBusKey, AudioBusSubsystem->AddPatchInputForAudioBus(AudioBusKey, MixerDevice->GetNumOutputFrames(), AudioBus->GetNumChannels()))
742   Иначе
744     Вызывает UE_LOGF(LogAudioMixer, Error, "Submix not found in audio mixer.")
747 Иначе
749   Вызывает UE_LOGF(LogAudioMixer, Error, "Audio mixer device not found.")
```

<a id="sym-1179798"></a>

## UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix::__anon89c6995a0402

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 723 · function

```
UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix::__anon89c6995a0402()
```

Лямбда AST · строки 723–725

```
722 Захват лямбды — [WorldContextObject, SoundSubmix, AudioBus]
724 Вызывает RegisterAudioBusToSubmix(WorldContextObject, SoundSubmix, AudioBus)
```

<a id="sym-1179799"></a>

## UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 753 · function

```
void UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,UAudioBus * AudioBus)
```

AST · строки 753–796

```
755 Если (!SoundSubmix)
757   Вызывает UE_LOGF(LogAudioMixer, Error, "UnregisterAudioBusToSubmix called with an invalid Submix.")
758   Завершает вызов без значения
761 Если (!AudioBus)
763   Вызывает UE_LOGF(LogAudioMixer, Error, "UnregisterAudioBusToSubmix called with an invalid Audio Bus.")
764   Завершает вызов без значения
767 Если (!IsInAudioThread())
770   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, SoundSubmix, AudioBus]() { UnregisterAudioBusFromSubmix(WorldContextObject, SoundSubmix, AudioBus); })
775   Завершает вызов без значения
778 Если (Audio::FMixerDevice* MixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject))
780   Объявляет — Audio::FMixerSubmixPtr MixerSubmixPtr = MixerDevice->GetSubmixInstance(SoundSubmix).Pin();
782   Если (MixerSubmixPtr.IsValid())
784     Объявляет — const Audio::FAudioBusKey AudioBusKey(AudioBus->GetUniqueID());
785     Вызывает MixerSubmixPtr->UnregisterAudioBus(AudioBusKey)
787   Иначе
789     Вызывает UE_LOGF(LogAudioMixer, Error, "Submix not found in audio mixer.")
792 Иначе
794   Вызывает UE_LOGF(LogAudioMixer, Error, "Audio mixer device not found.")
```

<a id="sym-1179800"></a>

## UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix::__anon89c6995a0502

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 771 · function

```
UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix::__anon89c6995a0502()
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [WorldContextObject, SoundSubmix, AudioBus]
772 Вызывает UnregisterAudioBusFromSubmix(WorldContextObject, SoundSubmix, AudioBus)
```

<a id="sym-1179801"></a>

## UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 798 · function

```
void UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices(const UObject * WorldContextObject,const FOnAudioOutputDevicesObtained & OnObtainDevicesEvent)
```

AST · строки 798–855

```
800 Если (!OnObtainDevicesEvent.IsBound())
802   Завершает вызов без значения
805 Если (!IsInAudioThread())
808   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, OnObtainDevicesEvent]() { GetAvailableAudioOutputDevices(WorldContextObject, OnObtainDevicesEvent); })
813   Завершает вызов без значения
816 Объявляет — TArray<FAudioOutputDeviceInfo> OutputDeviceInfos;
819 Объявляет — Audio::FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject);
820 Если (AudioMixerDevice)
822   Если (Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
824     Если (Audio::IAudioPlatformDeviceInfoCache* DeviceInfoCache = MixerPlatform->GetDeviceInfoCache())
826       Объявляет — TArray<Audio::FAudioPlatformDeviceInfo> AllDevices = DeviceInfoCache->GetAllActiveOutputDevices();
827       Вызывает Algo::Transform(AllDevices, OutputDeviceInfos, [](auto& i) -> FAudioOutputDeviceInfo { return { i }; })
829     Иначе
831       Объявляет — uint32 NumOutputDevices = 0;
832       Вызывает MixerPlatform->GetNumOutputDevices(NumOutputDevices)
833       Вызывает OutputDeviceInfos.Reserve(NumOutputDevices)
834       Объявляет — FAudioOutputDeviceInfo CurrentOutputDevice = MixerPlatform->GetPlatformDeviceInfo();
836       Цикл — for (uint32 i = 0; i < NumOutputDevices; ++i)
838         Объявляет — Audio::FAudioPlatformDeviceInfo DeviceInfo;
839         Вызывает MixerPlatform->GetOutputDeviceInfo(i, DeviceInfo)
841         Объявляет — FAudioOutputDeviceInfo NewInfo(DeviceInfo);
842         Записывает в NewInfo.bIsCurrentDevice значение (NewInfo.DeviceId == CurrentOutputDevice.DeviceId)
844         Вызывает OutputDeviceInfos.Emplace(MoveTemp(NewInfo))
851 Вызывает FAudioThread::RunCommandOnGameThread([OnObtainDevicesEvent, OutputDeviceInfos]() { OnObtainDevicesEvent.ExecuteIfBound(OutputDeviceInfos); })
```

<a id="sym-1179802"></a>

## UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0602

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 809 · function

```
UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0602()
```

Лямбда AST · строки 809–811

```
808 Захват лямбды — [WorldContextObject, OnObtainDevicesEvent]
810 Вызывает GetAvailableAudioOutputDevices(WorldContextObject, OnObtainDevicesEvent)
```

<a id="sym-1179803"></a>

## UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0702

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 827 · function

```
FAudioOutputDeviceInfo UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0702(auto& i)
```

Лямбда AST · строки 827–827

```
827 Захват лямбды — []
827 Возвращает { i }
```

<a id="sym-1179804"></a>

## UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0802

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 852 · function

```
UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices::__anon89c6995a0802()
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — [OnObtainDevicesEvent, OutputDeviceInfos]
853 Вызывает OnObtainDevicesEvent.ExecuteIfBound(OutputDeviceInfos)
```

<a id="sym-1179805"></a>

## UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 857 · function

```
void UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName(const UObject * WorldContextObject,const FOnMainAudioOutputDeviceObtained & OnObtainCurrentDeviceEvent)
```

AST · строки 857–893

```
859 Если (!OnObtainCurrentDeviceEvent.IsBound())
861   Завершает вызов без значения
864 Если (!IsInAudioThread())
867   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, OnObtainCurrentDeviceEvent]() { GetCurrentAudioOutputDeviceName(WorldContextObject, OnObtainCurrentDeviceEvent); })
872   Завершает вызов без значения
875 Объявляет — TArray<FAudioOutputDeviceInfo> toReturn;
878 Объявляет — Audio::FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject);
879 Если (AudioMixerDevice)
881   Объявляет — Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform();
882   Если (MixerPlatform)
885     Объявляет — FString CurrentDeviceName = MixerPlatform->GetCurrentDeviceName();
886     Вызывает FAudioThread::RunCommandOnGameThread([OnObtainCurrentDeviceEvent, CurrentDeviceName]() { OnObtainCurrentDeviceEvent.ExecuteIfBound(CurrentDeviceName); })
```

<a id="sym-1179806"></a>

## UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName::__anon89c6995a0902

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 868 · function

```
UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName::__anon89c6995a0902()
```

Лямбда AST · строки 868–870

```
867 Захват лямбды — [WorldContextObject, OnObtainCurrentDeviceEvent]
869 Вызывает GetCurrentAudioOutputDeviceName(WorldContextObject, OnObtainCurrentDeviceEvent)
```

<a id="sym-1179807"></a>

## UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName::__anon89c6995a0a02

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 887 · function

```
UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName::__anon89c6995a0a02()
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [OnObtainCurrentDeviceEvent, CurrentDeviceName]
888 Вызывает OnObtainCurrentDeviceEvent.ExecuteIfBound(CurrentDeviceName)
```

<a id="sym-1179808"></a>

## UAudioMixerBlueprintLibrary::SwapAudioOutputDevice

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 895 · function

```
void UAudioMixerBlueprintLibrary::SwapAudioOutputDevice(const UObject * WorldContextObject,const FString & NewDeviceId,const FOnCompletedDeviceSwap & OnCompletedDeviceSwap)
```

AST · строки 895–936

```
897 Если (!OnCompletedDeviceSwap.IsBound())
899   Завершает вызов без значения
902 Если (!IsInAudioThread())
905   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, NewDeviceId, OnCompletedDeviceSwap]() { SwapAudioOutputDevice(WorldContextObject, NewDeviceId, OnCompletedDeviceSwap); })
910   Завершает вызов без значения
914 Объявляет — Audio::FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(WorldContextObject);
915 Если (AudioMixerDevice)
917   Объявляет — Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform();
920   Если (MixerPlatform)
922     Объявляет — bool result = MixerPlatform->RequestDeviceSwap(NewDeviceId, /*force*/ false, TEXT("UAudioMixerBlueprintLibrary::SwapAudioOutputDevice"));
923     Объявляет — FAudioOutputDeviceInfo CurrentOutputDevice = MixerPlatform->GetPlatformDeviceInfo();
926     Объявляет — FSwapAudioOutputResult SwapResult;
927     Записывает в SwapResult.CurrentDeviceId значение CurrentOutputDevice.DeviceId
928     Записывает в SwapResult.RequestedDeviceId значение NewDeviceId
929     Записывает в SwapResult.Result значение result ? ESwapAudioOutputDeviceResultState::Success : ESwapAudioOutputDeviceResultState::Failure
930     Вызывает FAudioThread::RunCommandOnGameThread([OnCompletedDeviceSwap, SwapResult]() { OnCompletedDeviceSwap.ExecuteIfBound(SwapResult); })
```

<a id="sym-1179809"></a>

## UAudioMixerBlueprintLibrary::SwapAudioOutputDevice::__anon89c6995a0b02

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 906 · function

```
UAudioMixerBlueprintLibrary::SwapAudioOutputDevice::__anon89c6995a0b02()
```

Лямбда AST · строки 906–908

```
905 Захват лямбды — [WorldContextObject, NewDeviceId, OnCompletedDeviceSwap]
907 Вызывает SwapAudioOutputDevice(WorldContextObject, NewDeviceId, OnCompletedDeviceSwap)
```

<a id="sym-1179810"></a>

## UAudioMixerBlueprintLibrary::SwapAudioOutputDevice::__anon89c6995a0c02

Source/Runtime/AudioMixer/Private/AudioMixerBlueprintLibrary.cpp, строка 931 · function

```
UAudioMixerBlueprintLibrary::SwapAudioOutputDevice::__anon89c6995a0c02()
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [OnCompletedDeviceSwap, SwapResult]
932 Вызывает OnCompletedDeviceSwap.ExecuteIfBound(SwapResult)
```

<a id="sym-1179811"></a>

## Audio::FMixerBuffer::FMixerBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 14 · function

```
Audio::FMixerBuffer::FMixerBuffer(FAudioDevice * InAudioDevice,USoundWave * InWave,EBufferType::Type InBufferType)
```

AST · строки 14–29

```
15 Инициализирует — : FSoundBuffer(InAudioDevice) , RealtimeAsyncHeaderParseTask(nullptr) , DecompressionState(nullptr) , BufferType(InBufferType) , SampleRate(InWave->GetSampleRateForCurrentPlatform()) , NumFrames(0) , BitsPerSample(16) // TODO: support more bits, currently hard-coded to 16 , Data(nullptr) , DataSize(0) , bIsRealTimeSourceReady(false) , bIsDynamicResource(false)
28 Записывает в NumChannels значение InWave->NumChannels
```

<a id="sym-1179812"></a>

## Audio::FMixerBuffer::~FMixerBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 31 · function

```
Audio::FMixerBuffer::~FMixerBuffer()
```

AST · строки 31–73

```
33 Если (bAllocationInPermanentPool)
35   Вызывает UE_LOGF(LogAudioMixer, Fatal, "Can't free resource '%ls' as it was allocated in permanent pool.", *ResourceName)
38 Если (DecompressionState)
40   Операция — delete DecompressionState
41   Записывает в DecompressionState значение nullptr
44 Выбор ветви — switch (BufferType)
46   Ветка EBufferType::PCM
48     Если (Data)
50       Вызывает FMemory::Free((void*)Data)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EBufferType::PCMPreview
57     Если (bIsDynamicResource && Data)
59       Вызывает FMemory::Free((void*)Data)
62     Выходит из ближайшего цикла или switch — break;
64   Ветка EBufferType::PCMRealTime
65   Ветка EBufferType::Streaming
67     Выходит из ближайшего цикла или switch — break;
69   Ветка EBufferType::Invalid
71     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1179813"></a>

## Audio::FMixerBuffer::GetSize

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 75 · function

```
int32 Audio::FMixerBuffer::GetSize()
```

AST · строки 75–94

```
77 Выбор ветви — switch (BufferType)
79   Ветка EBufferType::PCM
80   Ветка EBufferType::PCMPreview
81     Возвращает DataSize
83   Ветка EBufferType::PCMRealTime
84     Возвращает (DecompressionState ? DecompressionState->GetSourceBufferSize() : 0) + (MONO_PCM_BUFFER_SIZE * NumChannels)
86   Ветка EBufferType::Streaming
87     Возвращает MONO_PCM_BUFFER_SIZE * NumChannels
89   Ветка EBufferType::Invalid
90     Выходит из ближайшего цикла или switch — break;
93 Возвращает 0
```

<a id="sym-1179814"></a>

## Audio::FMixerBuffer::GetCurrentChunkIndex

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 96 · function

```
int32 Audio::FMixerBuffer::GetCurrentChunkIndex() const
```

AST · строки 96–104

```
98 Если (DecompressionState)
100   Возвращает DecompressionState->GetCurrentChunkIndex()
103 Возвращает 0
```

<a id="sym-1179815"></a>

## Audio::FMixerBuffer::GetCurrentChunkOffset

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 106 · function

```
int32 Audio::FMixerBuffer::GetCurrentChunkOffset() const
```

AST · строки 106–113

```
108 Если (DecompressionState)
110   Возвращает DecompressionState->GetCurrentChunkOffset()
112 Возвращает 0
```

<a id="sym-1179816"></a>

## Audio::FMixerBuffer::IsRealTimeSourceReady

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 115 · function

```
bool Audio::FMixerBuffer::IsRealTimeSourceReady()
```

AST · строки 115–131

```
118 Если (RealtimeAsyncHeaderParseTask)
120   Объявляет — bool bIsDone = RealtimeAsyncHeaderParseTask->IsDone();
121   Если (bIsDone)
123     Операция — delete RealtimeAsyncHeaderParseTask
124     Записывает в RealtimeAsyncHeaderParseTask значение nullptr
126   Возвращает bIsDone
130 Возвращает true
```

<a id="sym-1179817"></a>

## Audio::FMixerBuffer::ReadCompressedInfo

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 133 · function

```
bool Audio::FMixerBuffer::ReadCompressedInfo(USoundWave * SoundWave)
```

AST · строки 133–161

```
135 Если (!DecompressionState)
137   Вызывает UE_LOGF(LogAudioMixer, Warning, "Attempting to read compressed info without a compression state instance for resource '%ls'", *ResourceName)
138   Возвращает false
141 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FMixerBuffer::ReadCompressedInfo)
143 Объявляет — FSoundQualityInfo QualityInfo;
145 Если (!SoundWave->GetResourceData() || !SoundWave->GetResourceSize())
147   Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to read compressed info of '%ls' because there was no resource data or invalid resource size.", *ResourceName)
148   Возвращает false
151 Если (DecompressionState->ReadCompressedInfo(SoundWave->GetResourceData(), SoundWave->GetResourceSize(), &QualityInfo))
153   Записывает в NumFrames значение QualityInfo.SampleDataSize / (QualityInfo.NumChannels * sizeof(int16))
154   Возвращает true
156 Иначе
158   Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to read compressed info of '%ls'.", *ResourceName)
160 Возвращает false
```

<a id="sym-1179818"></a>

## Audio::FMixerBuffer::Seek

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 163 · function

```
void Audio::FMixerBuffer::Seek(const float SeekTime)
```

AST · строки 163–171

```
165 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FMixerBuffer::Seek)
167 Если (ensure(DecompressionState))
169   Вызывает DecompressionState->SeekToTime(SeekTime)
```

<a id="sym-1179819"></a>

## Audio::FMixerBuffer::Init

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 173 · function

```
FMixerBuffer * Audio::FMixerBuffer::Init(FAudioDevice * InAudioDevice,USoundWave * InWave,bool bForceRealtime)
```

AST · строки 173–239

```
176 Если (InWave == nullptr || InWave->NumChannels == 0)
178   Возвращает nullptr
181 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FMixerBuffer::Init)
183 Ветка препроцессора — #if WITH_EDITOR
184   Вызывает InWave->InvalidateSoundWaveIfNeccessary()
187 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDevice::GetAudioDeviceManager();
189 Объявляет — FMixerBuffer* Buffer = nullptr;
191 Объявляет — EDecompressionType DecompressionType = InWave->DecompressionType;
193 Если (bForceRealtime && DecompressionType != DTYPE_Setup && DecompressionType != DTYPE_Streaming && DecompressionType != DTYPE_Procedural)
195   Записывает в DecompressionType значение DTYPE_RealTime
198 Выбор ветви — switch (DecompressionType)
200   Ветка DTYPE_Setup
203     Объявляет — const bool bSynchronous = true;
204     Вызывает InAudioDevice->Precache(InWave, bSynchronous, false)
205     Вызывает check(InWave->DecompressionType != DTYPE_Setup)
206     Записывает в Buffer значение Init(InAudioDevice, InWave, bForceRealtime)
208     Выходит из ближайшего цикла или switch — break;
210   Ветка DTYPE_Procedural
213     Записывает в Buffer значение FMixerBuffer::CreateProceduralBuffer(InAudioDevice, InWave)
215     Выходит из ближайшего цикла или switch — break;
217   Ветка DTYPE_RealTime
220     Записывает в Buffer значение FMixerBuffer::CreateRealTimeBuffer(InAudioDevice, InWave)
222     Выходит из ближайшего цикла или switch — break;
224   Ветка DTYPE_Streaming
226     Записывает в Buffer значение FMixerBuffer::CreateStreamingBuffer(InAudioDevice, InWave)
228     Выходит из ближайшего цикла или switch — break;
230   Ветка DTYPE_Invalid
231   Ветка default
235     Выходит из ближайшего цикла или switch — break;
238 Возвращает Buffer
```

<a id="sym-1179820"></a>

## Audio::FMixerBuffer::CreatePreviewBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 241 · function

```
FMixerBuffer * Audio::FMixerBuffer::CreatePreviewBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

AST · строки 241–248

```
244 Объявляет — FMixerBuffer* Buffer = new FMixerBuffer(AudioDevice, InWave, EBufferType::PCMPreview);
246 Записывает в Buffer->bIsDynamicResource значение InWave->bDynamicResource
247 Возвращает Buffer
```

<a id="sym-1179821"></a>

## Audio::FMixerBuffer::CreateProceduralBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 250 · function

```
FMixerBuffer * Audio::FMixerBuffer::CreateProceduralBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

AST · строки 250–259

```
252 Объявляет — FMixerBuffer* Buffer = new FMixerBuffer(AudioDevice, InWave, EBufferType::PCMRealTime);
255 Записывает в Buffer->ResourceID значение 0
256 Записывает в InWave->ResourceID значение 0
258 Возвращает Buffer
```

<a id="sym-1179822"></a>

## Audio::FMixerBuffer::CreateNativeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 261 · function

```
FMixerBuffer * Audio::FMixerBuffer::CreateNativeBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

AST · строки 261–267

```
263 Вызывает check(InWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
265 Объявляет — FMixerBuffer* Buffer = new FMixerBuffer(AudioDevice, InWave, EBufferType::PCM);
266 Возвращает Buffer
```

<a id="sym-1179823"></a>

## Audio::FMixerBuffer::CreateStreamingBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 269 · function

```
FMixerBuffer * Audio::FMixerBuffer::CreateStreamingBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

AST · строки 269–347

```
271 Если (!InWave)
273   Возвращает nullptr
277 Если (InWave->HasError())
279   Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "FMixerBuffer::CreateStreamingBuffer, ignoring '%ls' as it contains previously seen errors", *InWave->GetName() )
280   Возвращает nullptr
283 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FMixerBuffer::CreateStreamingBuffer)
285 Объявляет — FMixerBuffer* Buffer = new FMixerBuffer(AudioDevice, InWave, EBufferType::Streaming);
287 Объявляет — FSoundQualityInfo QualityInfo = { 0 };
289 Записывает в Buffer->DecompressionState значение IAudioInfoFactoryRegistry::Get().Create(InWave->GetRuntimeFormat(), InWave->GetFName())
292 Если (Buffer->DecompressionState && Buffer->DecompressionState->StreamCompressedInfo(InWave, &QualityInfo))
295   Если (QualityInfo.SampleRate != 0)
297     Вызывает InWave->SetSampleRate(QualityInfo.SampleRate, /* bFromDecoders */ true)
299   Если (QualityInfo.NumChannels != 0)
301     Вызывает ensure(QualityInfo.NumChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
302     Записывает в InWave->NumChannels значение QualityInfo.NumChannels
304   Если (QualityInfo.SampleDataSize != 0)
306     Если (QualityInfo.NumChannels > 0)
310       Объявляет — const int64 NumFrames = QualityInfo.SampleDataSize / sizeof(int16) / QualityInfo.NumChannels;
311       Вызывает InWave->SetNumFrames(IntCastChecked<uint32>(NumFrames))
313     Записывает в InWave->RawPCMDataSize значение QualityInfo.SampleDataSize
315   Если (QualityInfo.Duration != 0.0f)
317     Вызывает ensure(QualityInfo.Duration > 0.0f)
318     Записывает в InWave->Duration значение QualityInfo.Duration
321 Иначе
324   Если (Buffer->DecompressionState)
326     Вызывает InWave->SetError(TEXT("ICompressedAudioInfo::StreamCompressedInfo failed"))
331   Если (InWave && !InWave->IsSeekable())
333     Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerBuffer::CreateStreamingBuffer failed to StreamCompressedInfo on SoundWave '%ls'.  Invalidating wave resource data (asset now requires re-cook).", *InWave->GetName())
337     Записывает в InWave->DecompressionType значение DTYPE_Invalid
338     Записывает в InWave->NumChannels значение 0
339     Вызывает InWave->RemoveAudioResource()
342   Операция — delete Buffer
343   Записывает в Buffer значение nullptr
346 Возвращает Buffer
```

<a id="sym-1179824"></a>

## Audio::FMixerBuffer::CreateRealTimeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 349 · function

```
FMixerBuffer * Audio::FMixerBuffer::CreateRealTimeBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

AST · строки 349–390

```
351 Вызывает check(AudioDevice)
352 Вызывает check(InWave)
353 Вызывает check(InWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
356 Объявляет — FMixerBuffer* Buffer = new FMixerBuffer(AudioDevice, InWave, EBufferType::PCMRealTime);
358 Объявляет — FName FormatName = InWave->GetRuntimeFormat();
359 Если (InWave->GetResourceData() == nullptr)
361   Вызывает InWave->InitAudioResource(FormatName)
364 Записывает в Buffer->DecompressionState значение IAudioInfoFactoryRegistry::Get().Create(FormatName)
365 Вызывает check(Buffer->DecompressionState)
367 Если (Buffer->DecompressionState)
369   Объявляет — FHeaderParseAudioTaskData NewTaskData;
370   Записывает в NewTaskData.MixerBuffer значение Buffer
371   Записывает в NewTaskData.SoundWave значение InWave
373   Вызывает check(Buffer->RealtimeAsyncHeaderParseTask == nullptr)
374   Записывает в Buffer->RealtimeAsyncHeaderParseTask значение CreateAudioTask(AudioDevice->DeviceID, NewTaskData)
376   Записывает в Buffer->NumChannels значение InWave->NumChannels
378 Иначе
380   Записывает в InWave->DecompressionType значение DTYPE_Invalid
381   Записывает в InWave->NumChannels значение 0
383   Вызывает InWave->RemoveAudioResource()
385   Операция — delete Buffer
386   Записывает в Buffer значение nullptr
389 Возвращает Buffer
```

<a id="sym-1179825"></a>

## Audio::FMixerBuffer::GetType

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 392 · function

```
EBufferType::Type Audio::FMixerBuffer::GetType() const
```

AST · строки 392–395

```
394 Возвращает BufferType
```

<a id="sym-1179826"></a>

## Audio::FMixerBuffer::IsRealTimeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 397 · function

```
bool Audio::FMixerBuffer::IsRealTimeBuffer() const
```

AST · строки 397–400

```
399 Возвращает BufferType == EBufferType::PCMRealTime || BufferType == EBufferType::Streaming
```

<a id="sym-1179827"></a>

## Audio::FMixerBuffer::GetDecompressionState

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 402 · function

```
ICompressedAudioInfo * Audio::FMixerBuffer::GetDecompressionState(bool bTakesOwnership)
```

AST · строки 402–410

```
404 Объявляет — ICompressedAudioInfo* Output = DecompressionState;
405 Если (bTakesOwnership)
407   Записывает в DecompressionState значение nullptr
409 Возвращает Output
```

<a id="sym-1179828"></a>

## Audio::FMixerBuffer::GetPCMData

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 412 · function

```
void Audio::FMixerBuffer::GetPCMData(uint8 ** OutData,uint32 * OutDataSize)
```

AST · строки 412–416

```
414 Записывает в *OutData значение Data
415 Записывает в *OutDataSize значение DataSize
```

<a id="sym-1179829"></a>

## Audio::FMixerBuffer::EnsureHeaderParseTaskFinished

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.cpp, строка 418 · function

```
void Audio::FMixerBuffer::EnsureHeaderParseTaskFinished()
```

AST · строки 418–426

```
420 Если (RealtimeAsyncHeaderParseTask)
422   Вызывает RealtimeAsyncHeaderParseTask->EnsureCompletion()
423   Операция — delete RealtimeAsyncHeaderParseTask
424   Записывает в RealtimeAsyncHeaderParseTask значение nullptr
```

<a id="sym-1179830"></a>

## Audio::FMixerBuffer::FMixerBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 30 · prototype

```
Audio::FMixerBuffer::FMixerBuffer(FAudioDevice * InAudioDevice,USoundWave * InWave,EBufferType::Type InBufferType)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179811)

<a id="sym-1179831"></a>

## Audio::FMixerBuffer::~FMixerBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 31 · prototype

```
Audio::FMixerBuffer::~FMixerBuffer()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179812)

<a id="sym-1179832"></a>

## Audio::FMixerBuffer::GetSize

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 34 · prototype

```
int32 Audio::FMixerBuffer::GetSize()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179813)

Комментарий исходника

```
~ Begin FSoundBuffer Interface
```

<a id="sym-1179833"></a>

## Audio::FMixerBuffer::GetCurrentChunkIndex

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 35 · prototype

```
int32 Audio::FMixerBuffer::GetCurrentChunkIndex() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179814)

<a id="sym-1179834"></a>

## Audio::FMixerBuffer::GetCurrentChunkOffset

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 36 · prototype

```
int32 Audio::FMixerBuffer::GetCurrentChunkOffset() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179815)

<a id="sym-1179835"></a>

## Audio::FMixerBuffer::IsRealTimeSourceReady

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 37 · prototype

```
bool Audio::FMixerBuffer::IsRealTimeSourceReady()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179816)

<a id="sym-1179836"></a>

## Audio::FMixerBuffer::ReadCompressedInfo

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 38 · prototype

```
bool Audio::FMixerBuffer::ReadCompressedInfo(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179817)

<a id="sym-1179837"></a>

## Audio::FMixerBuffer::Seek

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 39 · prototype

```
void Audio::FMixerBuffer::Seek(const float SeekTime)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179818)

<a id="sym-1179838"></a>

## Audio::FMixerBuffer::Init

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 42 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::Init(FAudioDevice * AudioDevice,USoundWave * InWave,bool bForceRealtime)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179819)

<a id="sym-1179839"></a>

## Audio::FMixerBuffer::CreatePreviewBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 43 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::CreatePreviewBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179820)

<a id="sym-1179840"></a>

## Audio::FMixerBuffer::CreateProceduralBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 44 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::CreateProceduralBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179821)

<a id="sym-1179841"></a>

## Audio::FMixerBuffer::CreateNativeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 45 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::CreateNativeBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179822)

<a id="sym-1179842"></a>

## Audio::FMixerBuffer::CreateStreamingBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 46 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::CreateStreamingBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179823)

<a id="sym-1179843"></a>

## Audio::FMixerBuffer::CreateRealTimeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 47 · prototype

```
FMixerBuffer * Audio::FMixerBuffer::CreateRealTimeBuffer(FAudioDevice * AudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179824)

<a id="sym-1179844"></a>

## Audio::FMixerBuffer::GetType

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 50 · prototype

```
EBufferType::Type Audio::FMixerBuffer::GetType() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179825)

Комментарий исходника

```
Returns the buffer's format
```

<a id="sym-1179845"></a>

## Audio::FMixerBuffer::IsRealTimeBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 51 · prototype

```
bool Audio::FMixerBuffer::IsRealTimeBuffer() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179826)

<a id="sym-1179846"></a>

## Audio::FMixerBuffer::GetDecompressionState

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 54 · prototype

```
ICompressedAudioInfo * Audio::FMixerBuffer::GetDecompressionState(bool bTakesOwnership=false)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179827)

Комментарий исходника

```
Retrieve the compressed audio info pointer. This transfers ownership of the decompression state.
```

<a id="sym-1179847"></a>

## Audio::FMixerBuffer::GetPCMData

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 57 · prototype

```
void Audio::FMixerBuffer::GetPCMData(uint8 ** OutData,uint32 * OutDataSize)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179828)

Комментарий исходника

```
Returns the contained raw PCM data and data size
```

<a id="sym-1179848"></a>

## Audio::FMixerBuffer::EnsureHeaderParseTaskFinished

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 59 · prototype

```
void Audio::FMixerBuffer::EnsureHeaderParseTaskFinished()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179829)

<a id="sym-1179849"></a>

## Audio::FMixerBuffer::GetSampleRate

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 61 · function

```
float Audio::FMixerBuffer::GetSampleRate() const
```

AST · строки 61–61

```
61 Возвращает SampleRate
```

<a id="sym-1179850"></a>

## Audio::FMixerBuffer::GetNumChannels

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 62 · function

```
int32 Audio::FMixerBuffer::GetNumChannels() const
```

AST · строки 62–62

```
62 Возвращает NumChannels
```

<a id="sym-1179851"></a>

## Audio::FMixerBuffer::GetNumFrames

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 63 · function

```
uint32 Audio::FMixerBuffer::GetNumFrames() const
```

AST · строки 63–63

```
63 Возвращает NumFrames
```

<a id="sym-1179852"></a>

## Audio::FMixerBuffer::InitSampleRate

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 64 · function

```
void Audio::FMixerBuffer::InitSampleRate(const float InSampleRate)
```

Выполняет присваивание SampleRate из InSampleRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в SampleRate значение InSampleRate
```

<a id="sym-1179853"></a>

## Audio::FMixerBuffer::InitNumFrames

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 65 · function

```
void Audio::FMixerBuffer::InitNumFrames(const uint32 InNumFrames)
```

Выполняет присваивание NumFrames из InNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в NumFrames значение InNumFrames
```

<a id="sym-1179854"></a>

## LexToString

Source/Runtime/AudioMixer/Private/AudioMixerBuffer.h, строка 101 · function

```
const TCHAR * LexToString(const Audio::EBufferType::Type In)
```

AST с фрагментами · строки 101–114

```
103 Операция — #define CASE_TO_STRING(X) case X: return TEXT(#X);
104 Объявляет — using namespace Audio::EBufferType;
105 Выбор ветви — switch(In)
107   Вызывает CASE_TO_STRING(Invalid)
108   Вызывает CASE_TO_STRING(PCMPreview)
109   Вызывает CASE_TO_STRING(PCMRealTime)
110   Вызывает CASE_TO_STRING(Streaming)
111   Ветка default
111     Возвращает TEXT("Unknown")
113 Операция — #undef CASE_TO_STRING
```

<a id="sym-1179855"></a>

## Audio::FMixerAudioBus::FMixerAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 14 · function

```
Audio::FMixerAudioBus::FMixerAudioBus(FMixerSourceManager * InSourceManager,bool bInIsAutomatic,int32 InNumChannels,const FAudioBusKey InBusKey)
```

AST · строки 14–28

```
15 Инициализирует — : CurrentBufferIndex(1) , NumChannels(InNumChannels) , NumFrames(InSourceManager->GetNumOutputFrames()) , SourceManager(InSourceManager) , BusKey(InBusKey) , bIsAutomatic(bInIsAutomatic)
22 Вызывает SetNumOutputChannels(NumChannels)
24 Если (SourceManager->UseRenderScheduler())
26   Вызывает SourceManager->GetRenderScheduler().AddStep(FAudioRenderStepId::FromAudioBusKey(BusKey), this)
```

<a id="sym-1179856"></a>

## Audio::FMixerAudioBus::~FMixerAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 30 · function

```
Audio::FMixerAudioBus::~FMixerAudioBus()
```

AST · строки 30–36

```
32 Если (SourceManager->UseRenderScheduler())
34   Вызывает SourceManager->GetRenderScheduler().RemoveStep(FAudioRenderStepId::FromAudioBusKey(BusKey))
```

<a id="sym-1179857"></a>

## Audio::FMixerAudioBus::SetNumOutputChannels

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 38 · function

```
void Audio::FMixerAudioBus::SetNumOutputChannels(int32 InNumOutputChannels)
```

AST · строки 38–47

```
40 Записывает в NumChannels значение InNumOutputChannels
41 Объявляет — const int32 NumSamples = NumChannels * NumFrames;
42 Цикл — for (int32 i = 0; i < 2; ++i)
44   Вызывает MixedSourceData[i].Reset()
45   Вызывает MixedSourceData[i].AddZeroed(NumSamples)
```

<a id="sym-1179858"></a>

## Audio::FMixerAudioBus::Update

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 49 · function

```
void Audio::FMixerAudioBus::Update()
```

AST · строки 49–54

```
52 Вызывает check(!SourceManager->UseRenderScheduler())
53 Записывает в CurrentBufferIndex значение 1 - CurrentBufferIndex
```

<a id="sym-1179859"></a>

## Audio::FMixerAudioBus::AddInstanceId

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 56 · function

```
void Audio::FMixerAudioBus::AddInstanceId(const int32 InSourceId,const uint32 WaveInstancePlayOrder,int32 InNumOutputChannels)
```

AST · строки 56–66

```
58 Вызывает InstanceIds.Add(InSourceId)
59 Если (SourceManager->UseRenderScheduler())
62   Объявляет — const FAudioRenderStepId SourceStepId = FAudioRenderStepId::FromWaveInstancePlayOrder(WaveInstancePlayOrder);
63   Объявляет — const FAudioRenderStepId BusStepId = FAudioRenderStepId::FromAudioBusKey(BusKey);
64   Вызывает SourceManager->GetRenderScheduler().AddDependency(BusStepId, SourceStepId)
```

<a id="sym-1179860"></a>

## Audio::FMixerAudioBus::RemoveInstanceId

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 68 · function

```
bool Audio::FMixerAudioBus::RemoveInstanceId(const int32 InSourceId,const uint32 WaveInstancePlayOrder)
```

AST · строки 68–79

```
70 Если (InstanceIds.Remove(InSourceId) > 0 && SourceManager->UseRenderScheduler())
72   Объявляет — const FAudioRenderStepId SourceStepId = FAudioRenderStepId::FromWaveInstancePlayOrder(WaveInstancePlayOrder);
73   Объявляет — const FAudioRenderStepId BusStepId = FAudioRenderStepId::FromAudioBusKey(BusKey);
74   Вызывает SourceManager->GetRenderScheduler().RemoveDependency(BusStepId, SourceStepId)
78 Возвращает bIsAutomatic && !InstanceIds.Num() && !AudioBusSends[(int32)EBusSendType::PreEffect].Num() && !AudioBusSends[(int32)EBusSendType::PostEffect].Num() && !AudioBusSends[(int32)EBusSendType::PostAttenuation].Num()
```

<a id="sym-1179861"></a>

## Audio::FMixerAudioBus::AddSend

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 81 · function

```
void Audio::FMixerAudioBus::AddSend(EBusSendType BusSendType,const FAudioBusSend & InAudioBusSend)
```

AST · строки 81–124

```
84 Перебор — for (FAudioBusSend& BusSend : AudioBusSends[(int32)BusSendType])
87   Если (BusSend.SourceId == InAudioBusSend.SourceId)
89     Записывает в BusSend.SendLevel значение InAudioBusSend.SendLevel
90     Если (InAudioBusSend.Filter.bEnableLPF)
92       Записывает в BusSend.Filter.LpfCutoff значение InAudioBusSend.Filter.LpfCutoff
94       Если (!BusSend.Filter.bEnableLPF)
96         Записывает в BusSend.Lpf значение InAudioBusSend.Lpf
99     Если (InAudioBusSend.Filter.bEnableHPF)
101       Записывает в BusSend.Filter.HpfCutoff значение InAudioBusSend.Filter.HpfCutoff
103       Если (!BusSend.Filter.bEnableHPF)
105         Записывает в BusSend.Hpf значение InAudioBusSend.Hpf
108     Записывает в BusSend.Filter.bEnableLPF значение InAudioBusSend.Filter.bEnableLPF
109     Записывает в BusSend.Filter.bEnableHPF значение InAudioBusSend.Filter.bEnableHPF
110     Завершает вызов без значения
115 Вызывает AudioBusSends[(int32)BusSendType].Add(InAudioBusSend)
117 Если (SourceManager->UseRenderScheduler())
120   Объявляет — const FAudioRenderStepId SourceStepId = FAudioRenderStepId::FromWaveInstancePlayOrder(InAudioBusSend.WaveInstancePlayOrder);
121   Объявляет — const FAudioRenderStepId BusStepId = FAudioRenderStepId::FromAudioBusKey(BusKey);
122   Вызывает SourceManager->GetRenderScheduler().AddDependency(SourceStepId, BusStepId)
```

<a id="sym-1179862"></a>

## Audio::FMixerAudioBus::RemoveSend

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 126 · function

```
bool Audio::FMixerAudioBus::RemoveSend(EBusSendType BusSendType,const int32 InSourceId)
```

AST · строки 126–151

```
128 Объявляет — TArray<FAudioBusSend>& Sends = AudioBusSends[(int32)BusSendType];
130 Цикл — for (int32 i = Sends.Num() - 1; i >= 0; --i)
133   Если (Sends[i].SourceId == InSourceId)
135     Если (SourceManager->UseRenderScheduler())
137       Объявляет — const FAudioRenderStepId SourceStepId = FAudioRenderStepId::FromWaveInstancePlayOrder(Sends[i].WaveInstancePlayOrder);
138       Объявляет — const FAudioRenderStepId BusStepId = FAudioRenderStepId::FromAudioBusKey(BusKey);
139       Вызывает SourceManager->GetRenderScheduler().RemoveDependency(SourceStepId, BusStepId)
142     Вызывает Sends.RemoveAtSwap(i, EAllowShrinking::No)
145     Выходит из ближайшего цикла или switch — break;
150 Возвращает bIsAutomatic && !InstanceIds.Num() && !AudioBusSends[(int32)EBusSendType::PreEffect].Num() && !AudioBusSends[(int32)EBusSendType::PostEffect].Num()
```

<a id="sym-1179863"></a>

## Audio::FMixerAudioBus::MixBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 153 · function

```
void Audio::FMixerAudioBus::MixBuffer()
```

AST · строки 153–282

```
156 Объявляет — const int32 NumSamples = NumFrames * NumChannels;
157 Объявляет — const int32 NumOutputFrames = SourceManager->GetNumOutputFrames();
159 Если (SourceManager->UseRenderScheduler())
161   Записывает в CurrentBufferIndex значение 1 - CurrentBufferIndex
164 Объявляет — FAlignedFloatBuffer& MixBuffer = MixedSourceData[CurrentBufferIndex];
165 Объявляет — float* BusDataBufferPtr = MixBuffer.GetData();
167 Вызывает PatchMixer.PopAudio(BusDataBufferPtr, NumSamples, false)
172 Вызывает FilterScratchBuffer.Reset()
174 Цикл — for (int32 BusSendType = 0; BusSendType < (int32)EBusSendType::Count; ++BusSendType)
177   Перебор — for (FAudioBusSend& AudioBusSend : AudioBusSends[BusSendType])
179     Объявляет — const float* SourceBufferPtr = nullptr;
184     Если (!SourceManager->UseRenderScheduler() && SourceManager->IsSourceBus(AudioBusSend.SourceId))
186       Записывает в SourceBufferPtr значение SourceManager->GetPreviousSourceBusBuffer(AudioBusSend.SourceId)
190     Иначе
190       Если (BusSendType == (int32)EBusSendType::PostEffect)
192         Записывает в SourceBufferPtr значение SourceManager->GetPreDistanceAttenuationBuffer(AudioBusSend.SourceId)
194       Иначе
194         Если (BusSendType == (int32)EBusSendType::PreEffect)
196           Записывает в SourceBufferPtr значение SourceManager->GetPreEffectBuffer(AudioBusSend.SourceId)
198         Иначе
200           Записывает в SourceBufferPtr значение SourceManager->GetPostDistanceAttenuationBuffer(AudioBusSend.SourceId)
204     Если (SourceBufferPtr)
206       Объявляет — const int32 NumSourceChannels = SourceManager->GetNumChannels(AudioBusSend.SourceId);
207       Объявляет — const int32 NumSourceSamples = NumSourceChannels * NumOutputFrames;
210       Если (NumSourceChannels != NumChannels)
212         Объявляет — const float* FilteredSourcePtr = SourceBufferPtr;
218         Если (AudioBusSend.Filter.IsFiltering())
220           Объявляет — const bool bBypassLPF = !AudioBusSend.Filter.bEnableLPF;
221           Объявляет — const bool bBypassHPF = !AudioBusSend.Filter.bEnableHPF;
223           Вызывает FilterScratchBuffer.SetNumUninitialized(NumSourceSamples)
225           Если (!bBypassLPF)
227             Вызывает AudioBusSend.Lpf.StartFrequencyInterpolation(AudioBusSend.Filter.LpfCutoff, NumOutputFrames)
228             Вызывает AudioBusSend.Lpf.ProcessAudioBuffer(SourceBufferPtr, FilterScratchBuffer.GetData(), NumSourceSamples)
229             Вызывает AudioBusSend.Lpf.StopFrequencyInterpolation()
230             Записывает в FilteredSourcePtr значение FilterScratchBuffer.GetData()
233           Если (!bBypassHPF)
235             Вызывает AudioBusSend.Hpf.StartFrequencyInterpolation(AudioBusSend.Filter.HpfCutoff, NumOutputFrames)
236             Если (FilteredSourcePtr == FilterScratchBuffer.GetData())
239               Вызывает AudioBusSend.Hpf.ProcessBufferInPlace(FilterScratchBuffer.GetData(), NumSourceSamples)
241             Иначе
243               Вызывает AudioBusSend.Hpf.ProcessAudioBuffer(FilteredSourcePtr, FilterScratchBuffer.GetData(), NumSourceSamples)
245             Вызывает AudioBusSend.Hpf.StopFrequencyInterpolation()
246             Записывает в FilteredSourcePtr значение FilterScratchBuffer.GetData()
250         Объявляет — FAlignedFloatBuffer ChannelMap;
251         Вызывает SourceManager->Get2DChannelMap(AudioBusSend.SourceId, NumChannels, ChannelMap)
252         Вызывает Algo::ForEach(ChannelMap, [SendLevel = AudioBusSend.SendLevel](float& ChannelValue) { ChannelValue *= SendLevel; })
253         Вызывает DownmixAndSumIntoBuffer(NumSourceChannels, NumChannels, FilteredSourcePtr, BusDataBufferPtr, NumOutputFrames, ChannelMap.GetData())
255       Иначе
257         Объявляет — TArrayView<const float> SourceBufferView(SourceBufferPtr, NumOutputFrames * NumChannels);
258         Объявляет — TArrayView<float> BusDataBufferView(BusDataBufferPtr, NumOutputFrames * NumChannels);
260         Если (AudioBusSend.Filter.IsFiltering())
262           Вызывает ArrayFilterAndMixIn(SourceBufferView, BusDataBufferView, AudioBusSend.SendLevel, NumChannels, AudioBusSend.Filter.bEnableLPF, AudioBusSend.Filter.LpfCutoff, AudioBusSend.Filter.bEnableHPF, AudioBusSend.Filter.HpfCutoff, AudioBusSend.Lpf, AudioBusSend.Hpf, FilterScratchBuffer)
264         Иначе
266           Вызывает ArrayMixIn(SourceBufferView, BusDataBufferView, AudioBusSend.SendLevel)
274 Вызывает PatchSplitter.PushAudio(BusDataBufferPtr, NumSamples)
276 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
277   Если (bIsEnvelopeFollowing)
279     Вызывает ProcessEnvelopeFollower(BusDataBufferPtr)
```

<a id="sym-1179864"></a>

## Audio::FMixerAudioBus::MixBuffer::__anonfc181f5a0102

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 252 · function

```
Audio::FMixerAudioBus::MixBuffer::__anonfc181f5a0102(float& ChannelValue)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [SendLevel = AudioBusSend.SendLevel]
252 Обновляет ChannelValue операцией *= с SendLevel
```

<a id="sym-1179865"></a>

## Audio::FMixerAudioBus::CopyCurrentBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 284 · function

```
void Audio::FMixerAudioBus::CopyCurrentBuffer(Audio::FAlignedFloatBuffer & InChannelMap,int32 InNumOutputChannels,FAlignedFloatBuffer & OutBuffer,int32 NumOutputFrames) const
```

AST · строки 284–288

```
286 Вызывает check(NumChannels != InNumOutputChannels)
287 Вызывает DownmixAndSumIntoBuffer(NumChannels, InNumOutputChannels, MixedSourceData[CurrentBufferIndex], OutBuffer, InChannelMap.GetData())
```

<a id="sym-1179866"></a>

## Audio::FMixerAudioBus::CopyCurrentBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 290 · function

```
void Audio::FMixerAudioBus::CopyCurrentBuffer(int32 InNumOutputChannels,FAlignedFloatBuffer & OutBuffer,int32 NumOutputFrames) const
```

AST с фрагментами · строки 290–297

```
292 Объявляет — const float* RESTRICT CurrentBuffer = GetCurrentBusBuffer();
294 Вызывает check(NumChannels == InNumOutputChannels)
296 Вызывает FMemory::Memcpy(OutBuffer.GetData(), CurrentBuffer, sizeof(float) * NumOutputFrames * InNumOutputChannels)
```

<a id="sym-1179867"></a>

## Audio::FMixerAudioBus::GetCurrentBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 299 · function

```
const float * Audio::FMixerAudioBus::GetCurrentBusBuffer() const
```

AST · строки 299–302

```
301 Возвращает MixedSourceData[CurrentBufferIndex].GetData()
```

<a id="sym-1179868"></a>

## Audio::FMixerAudioBus::GetPreviousBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 304 · function

```
const float * Audio::FMixerAudioBus::GetPreviousBusBuffer() const
```

AST · строки 304–307

```
306 Возвращает MixedSourceData[1 - CurrentBufferIndex].GetData()
```

<a id="sym-1179869"></a>

## Audio::FMixerAudioBus::AddNewPatchOutput

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 309 · function

```
void Audio::FMixerAudioBus::AddNewPatchOutput(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

Передаёт управление PatchSplitter.AddNewPatch с аргументами InPatchOutputStrongPtr. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает PatchSplitter.AddNewPatch(InPatchOutputStrongPtr)
```

<a id="sym-1179870"></a>

## Audio::FMixerAudioBus::AddNewPatchInput

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 314 · function

```
void Audio::FMixerAudioBus::AddNewPatchInput(const FPatchInput & InPatchInput)
```

Возвращает результат PatchMixer.AddNewInput с аргументами InPatchInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает PatchMixer.AddNewInput(InPatchInput)
```

<a id="sym-1179871"></a>

## Audio::FMixerAudioBus::RemovePatchInput

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 319 · function

```
void Audio::FMixerAudioBus::RemovePatchInput(const FPatchInput & PatchInput)
```

Возвращает результат PatchMixer.RemovePatch с аргументами PatchInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает PatchMixer.RemovePatch(PatchInput)
```

<a id="sym-1179872"></a>

## Audio::FMixerAudioBus::DoRenderStep

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 325 · function

```
void Audio::FMixerAudioBus::DoRenderStep()
```

Передаёт управление MixBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает MixBuffer()
```

<a id="sym-1179873"></a>

## Audio::FMixerAudioBus::GetRenderStepName

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 330 · function

```
const TCHAR * Audio::FMixerAudioBus::GetRenderStepName()
```

AST · строки 330–337

```
332 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
333   Возвращает *BusName
334   Ветка препроцессора — #else
335     Возвращает TEXT("FMixerAudioBus mixing")
```

<a id="sym-1179874"></a>

## Audio::FMixerAudioBus::StartEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 340 · function

```
bool Audio::FMixerAudioBus::StartEnvelopeFollower(const float InAttackTime,const float InReleaseTime,const float InSampleRate)
```

AST · строки 340–366

```
342 Операция — ++EnvelopeFollowerRequestsRefCount
344 Если (!bIsEnvelopeFollowing)
346   Объявляет — FEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
348   Записывает в EnvelopeFollowerInitParams.SampleRate значение InSampleRate
349   Записывает в EnvelopeFollowerInitParams.NumChannels значение NumChannels
350   Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение InAttackTime
351   Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение InReleaseTime
353   Вызывает EnvelopeFollower.Init(EnvelopeFollowerInitParams)
356   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++ChannelIndex)
358     Записывает в EnvelopeValues[ChannelIndex] значение 0.0f
361   Записывает в bIsEnvelopeFollowing значение true
362   Возвращает true
365 Возвращает false
```

<a id="sym-1179875"></a>

## Audio::FMixerAudioBus::StopEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 368 · function

```
bool Audio::FMixerAudioBus::StopEnvelopeFollower()
```

AST · строки 368–385

```
370 Если (!bIsEnvelopeFollowing)
372   Возвращает false
375 Операция — --EnvelopeFollowerRequestsRefCount
377 Если (EnvelopeFollowerRequestsRefCount <= 0)
379   Записывает в EnvelopeFollowerRequestsRefCount значение 0
380   Записывает в bIsEnvelopeFollowing значение false
381   Возвращает true
384 Возвращает false
```

<a id="sym-1179876"></a>

## Audio::FMixerAudioBus::ProcessEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerBus.cpp, строка 387 · function

```
void Audio::FMixerAudioBus::ProcessEnvelopeFollower(const float * InBuffer)
```

AST · строки 387–410

```
389 Вызывает FMemory::Memset(EnvelopeValues, sizeof(float) * AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
391 Если (NumChannels > 0)
393   Если (EnvelopeFollower.GetNumChannels() != NumChannels)
395     Вызывает EnvelopeFollower.SetNumChannels(NumChannels)
398   Вызывает EnvelopeFollower.ProcessAudio(InBuffer, NumFrames)
400   Объявляет — const TArray<float>& EnvValues = EnvelopeFollower.GetEnvelopeValues();
402   Вызывает check(EnvValues.Num() == NumChannels)
404   Вызывает FMemory::Memcpy(EnvelopeValues, EnvValues.GetData(), sizeof(float) * NumChannels)
406   Вызывает Audio::ArrayClampInPlace(MakeArrayView(EnvelopeValues, NumChannels), 0.0f, 1.0f)
409 Записывает в EnvelopeNumChannels значение NumChannels
```

<a id="sym-1179877"></a>

## AudioMixerCVars::__anon7124bb6f0102

Source/Runtime/AudioMixer/Private/AudioMixerCVars.cpp, строка 26 · function

```
AudioMixerCVars::__anon7124bb6f0102()
```

Лямбда AST · строки 26–34

```
25 Захват лямбды — []
27 Объявляет — using namespace Audio;
28 Объявляет — FAudioDevice* AudioDevice = GEngine != nullptr ? GEngine->GetMainAudioDeviceRaw() : nullptr;
29 Если (AudioDevice != nullptr)
31   Объявляет — FMixerDevice* MixerDevice = static_cast<FMixerDevice*>(AudioDevice);
32   Вызывает MixerDevice->GetRenderScheduler().DumpSteps()
```

<a id="sym-1179878"></a>

## Audio::FMixerDevice::GetChannelMapCacheId

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 15 · function

```
int32 Audio::FMixerDevice::GetChannelMapCacheId(const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly)
```

AST · строки 15–30

```
17 Если (ensure(NumSourceChannels > 0) && ensure(NumOutputChannels > 0) && ensure(NumSourceChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS) && ensure(NumOutputChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS) )
22   Объявляет — int32 Index = (NumSourceChannels - 1) + AUDIO_MIXER_MAX_OUTPUT_CHANNELS * (NumOutputChannels - 1);
23   Если (bIsCenterChannelOnly)
25     Обновляет Index операцией += с AUDIO_MIXER_MAX_OUTPUT_CHANNELS * AUDIO_MIXER_MAX_OUTPUT_CHANNELS
27   Возвращает Index
29 Возвращает 0
```

<a id="sym-1179879"></a>

## Audio::FMixerDevice::Get2DChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 32 · function

```
void Audio::FMixerDevice::Get2DChannelMap(bool bIsVorbis,const int32 NumSourceChannels,const bool bIsCenterChannelOnly,Audio::FAlignedFloatBuffer & OutChannelMap) const
```

Передаёт управление Get2DChannelMap с аргументами bIsVorbis, NumSourceChannels, PlatformInfo.NumChannels, bIsCenterChannelOnly, OutChannelMap. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Get2DChannelMap(bIsVorbis, NumSourceChannels, PlatformInfo.NumChannels, bIsCenterChannelOnly, OutChannelMap)
```

<a id="sym-1179880"></a>

## Audio::FMixerDevice::Get2DChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 37 · function

```
void Audio::FMixerDevice::Get2DChannelMap(bool bIsVorbis,const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly,Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 37–75

```
39 Если (NumSourceChannels <= 0 || NumOutputChannels <= 0 || NumSourceChannels > AUDIO_MIXER_MAX_OUTPUT_CHANNELS || NumOutputChannels > AUDIO_MIXER_MAX_OUTPUT_CHANNELS )
46   Вызывает OutChannelMap.AddZeroed(AUDIO_MIXER_MAX_OUTPUT_CHANNELS * AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
48   Ветка препроцессора — #if !NO_LOGGING
50     Объявляет — static uint64 TimeOfLastLogMsgInCycles = 0;
51     Объявляет — constexpr double MinTimeBetweenWarningsInMs = 5000.f;
52     Объявляет — double ElapsedTimeInMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - TimeOfLastLogMsgInCycles);
54     Если (ElapsedTimeInMs > MinTimeBetweenWarningsInMs)
56       Записывает в TimeOfLastLogMsgInCycles значение FPlatformTime::Cycles64()
57       Вызывает UE_LOGF(LogAudioMixer, Warning, "Unsupported source channel (%d) count or output channels (%d)", NumSourceChannels, NumOutputChannels)
62   Завершает вызов без значения
66 Если (bIsVorbis && NumSourceChannels == 6)
68   Записывает в OutChannelMap значение VorbisChannelMapCache[NumOutputChannels - 1]
70 Иначе
72   Объявляет — const int32 CacheID = GetChannelMapCacheId(NumSourceChannels, NumOutputChannels, bIsCenterChannelOnly);
73   Записывает в OutChannelMap значение ChannelMapCache[CacheID]
```

<a id="sym-1179881"></a>

## Audio::FMixerDevice::CacheChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 77 · function

```
void Audio::FMixerDevice::CacheChannelMap(const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly)
```

AST · строки 77–118

```
79 Если (NumSourceChannels <= 0 || NumOutputChannels <= 0 || NumSourceChannels > AUDIO_MIXER_MAX_OUTPUT_CHANNELS || NumOutputChannels > AUDIO_MIXER_MAX_OUTPUT_CHANNELS )
85   Завершает вызов без значения
88 Объявляет — const int32 CacheID = GetChannelMapCacheId(NumSourceChannels, NumOutputChannels, bIsCenterChannelOnly);
91 Объявляет — FChannelMapParams Params;
92 Записывает в Params.NumInputChannels значение NumSourceChannels
93 Записывает в Params.NumOutputChannels значение NumOutputChannels
94 Записывает в Params.Order значение EChannelMapOrder::OutputMajorOrder
95 Записывает в Params.bIsCenterChannelOnly значение bIsCenterChannelOnly
97 Выбор ветви — switch (MonoChannelUpmixMethod)
99   Ветка EMonoChannelUpmixMethod::Linear
100     Записывает в Params.MonoUpmixMethod значение EChannelMapMonoUpmixMethod::Linear
101     Выходит из ближайшего цикла или switch — break;
103   Ветка EMonoChannelUpmixMethod::EqualPower
104     Записывает в Params.MonoUpmixMethod значение EChannelMapMonoUpmixMethod::EqualPower
105     Выходит из ближайшего цикла или switch — break;
107   Ветка EMonoChannelUpmixMethod::FullVolume
108     Записывает в Params.MonoUpmixMethod значение EChannelMapMonoUpmixMethod::FullVolume
109     Выходит из ближайшего цикла или switch — break;
111   Ветка default
112     Записывает в Params.MonoUpmixMethod значение EChannelMapMonoUpmixMethod::EqualPower
113     Вызывает checkNoEntry()
116 Объявляет — bool bSuccess = Create2DChannelMap(Params, ChannelMapCache[CacheID]);
117 Вызывает check(bSuccess)
```

<a id="sym-1179882"></a>

## Audio::FMixerDevice::InitializeChannelMaps

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 120 · function

```
void Audio::FMixerDevice::InitializeChannelMaps()
```

AST · строки 120–145

```
123 Если (!ChannelMapCache.Num())
126   Вызывает ChannelMapCache.AddZeroed(AUDIO_MIXER_MAX_OUTPUT_CHANNELS * AUDIO_MIXER_MAX_OUTPUT_CHANNELS * 2)
129   Вызывает VorbisChannelMapCache.AddZeroed(AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
132   Цикл — for (int32 OutputChannelCount = 1; OutputChannelCount < AUDIO_MIXER_MAX_OUTPUT_CHANNELS + 1; ++OutputChannelCount)
134     Цикл — for (int32 InputChannelCount = 1; InputChannelCount < AUDIO_MIXER_MAX_OUTPUT_CHANNELS + 1; ++InputChannelCount)
137       Вызывает CacheChannelMap(InputChannelCount, OutputChannelCount, true /* bIsCenterChannelOnly */)
138       Вызывает CacheChannelMap(InputChannelCount, OutputChannelCount, false /* bIsCenterChannelOnly */)
141     Объявляет — bool bSuccess = CreateVorbis2DChannelMap(OutputChannelCount, EChannelMapOrder::OutputMajorOrder, VorbisChannelMapCache[OutputChannelCount - 1]);
142     Вызывает check(bSuccess)
```

<a id="sym-1179883"></a>

## Audio::FMixerDevice::InitializeChannelAzimuthMap

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 147 · function

```
void Audio::FMixerDevice::InitializeChannelAzimuthMap(const int32 NumChannels)
```

AST с фрагментами · строки 147–258

```
150 Вызывает InitializeChannelMaps()
153 Если (NumChannels == 2)
155   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontLeft] значение { EAudioMixerChannel::FrontLeft, 270 }
156   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontRight] значение { EAudioMixerChannel::FrontRight, 90 }
158 Иначе
160   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontLeft] значение { EAudioMixerChannel::FrontLeft, 330 }
161   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontRight] значение { EAudioMixerChannel::FrontRight, 30 }
164 Если (bAllowCenterChannel3DPanning)
167   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontCenter] значение { EAudioMixerChannel::FrontCenter, 0 }
169 Иначе
172   Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontCenter] значение { EAudioMixerChannel::FrontCenter, INDEX_NONE }
176 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::LowFrequency] значение { EAudioMixerChannel::LowFrequency, INDEX_NONE }
178 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::BackLeft] значение { EAudioMixerChannel::BackLeft, 210 }
179 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::BackRight] значение { EAudioMixerChannel::BackRight, 150 }
180 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontLeftOfCenter] значение { EAudioMixerChannel::FrontLeftOfCenter, 15 }
181 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::FrontRightOfCenter] значение { EAudioMixerChannel::FrontRightOfCenter, 345 }
182 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::BackCenter] значение { EAudioMixerChannel::BackCenter, 180 }
183 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::SideLeft] значение { EAudioMixerChannel::SideLeft, 250 }
184 Записывает в DefaultChannelAzimuthPositions[EAudioMixerChannel::SideRight] значение { EAudioMixerChannel::SideRight, 110 }
187 Если (NumChannels != 2)
189   Объявляет — int32 AzimuthPositionOverride = 0;
190   Цикл — for (int32 ChannelOverrideIndex = 0; ChannelOverrideIndex < EAudioMixerChannel::MaxSupportedChannel; ++ChannelOverrideIndex)
192     Объявляет — EAudioMixerChannel::Type MixerChannelType = EAudioMixerChannel::Type(ChannelOverrideIndex);
195     Если (MixerChannelType != EAudioMixerChannel::FrontCenter || bAllowCenterChannel3DPanning)
197       Объявляет — const TCHAR* ChannelName = EAudioMixerChannel::ToString(MixerChannelType);
198       Если (GConfig->GetInt(TEXT("AudioChannelAzimuthMap"), ChannelName, AzimuthPositionOverride, GEngineIni))
200         Если (AzimuthPositionOverride >= 0 && AzimuthPositionOverride < 360)
203           Объявляет — bool bIsUnique = true;
204           Цикл — for (int32 ExistingChannelIndex = 0; ExistingChannelIndex < EAudioMixerChannel::MaxSupportedChannel; ++ExistingChannelIndex)
206             Если (DefaultChannelAzimuthPositions[ExistingChannelIndex].Azimuth == AzimuthPositionOverride)
208               Записывает в bIsUnique значение false
211               Если (ExistingChannelIndex != ChannelOverrideIndex)
213                 Объявляет — const TCHAR* ExistingChannelName = EAudioMixerChannel::ToString(EAudioMixerChannel::Type(ExistingChannelIndex));
214                 Вызывает UE_LOGF(LogAudioMixer, Warning, "Azimuth value '%d' for audio mixer channel '%ls' is already used by '%ls'. Azimuth values must be unique.", AzimuthPositionOverride, ChannelName, ExistingChannelName)
217               Выходит из ближайшего цикла или switch — break;
221           Если (bIsUnique)
223             Записывает в DefaultChannelAzimuthPositions[MixerChannelType].Azimuth значение AzimuthPositionOverride
226         Иначе
228           Вызывает UE_LOGF(LogAudioMixer, Warning, "Azimuth value, %d, for audio mixer channel %ls out of range. Must be [0, 360).", AzimuthPositionOverride, ChannelName)
236 Операция — struct FCompareByAzimuth { FORCEINLINE bool operator()(const FChannelPositionInfo& A, const FChannelPositionInfo& B) const { return A.Azimuth < B.Azimuth; } }
245 Вызывает DeviceChannelAzimuthPositions.Reset()
248 Объявляет — TArray<FChannelPositionInfo> DevicePositions;
249 Перебор — for (EAudioMixerChannel::Type Channel : PlatformInfo.OutputChannelArray)
252   Если (Channel != EAudioMixerChannel::LowFrequency && DefaultChannelAzimuthPositions[Channel].Azimuth >= 0)
254     Вызывает DeviceChannelAzimuthPositions.Add(DefaultChannelAzimuthPositions[Channel])
257 Вызывает DeviceChannelAzimuthPositions.Sort(FCompareByAzimuth())
```

<a id="sym-1179884"></a>

## Audio::FMixerDevice::InitializeChannelAzimuthMap::FCompareByAzimuth::operator ()

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 238 · function

```
bool Audio::FMixerDevice::InitializeChannelAzimuthMap::FCompareByAzimuth::operator ()(const FChannelPositionInfo & A,const FChannelPositionInfo & B) const
```

Результат определяет оператор < для левого операнда A.Azimuth и правого операнда B.Azimuth.

AST · строки 238–241

```
240 Возвращает A.Azimuth < B.Azimuth
```

<a id="sym-1179885"></a>

## Audio::FMixerDevice::GetChannelArray

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 260 · function

```
const TArray<EAudioMixerChannel::Type> & Audio::FMixerDevice::GetChannelArray() const
```

Границы Ctags · строки 260–263

```
262 Возвращает PlatformInfo.OutputChannelArray
```

<a id="sym-1179886"></a>

## Audio::FMixerDevice::GetDefaultChannelPositions

Source/Runtime/AudioMixer/Private/AudioMixerChannelMaps.cpp, строка 264 · function

```
const FChannelPositionInfo * Audio::FMixerDevice::GetDefaultChannelPositions() const
```

AST · строки 264–267

```
266 Возвращает DefaultChannelAzimuthPositions
```

<a id="sym-1179887"></a>

## LexToString

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 52 · function

```
const TCHAR * LexToString(const ERequiredSubmixes InType)
```

AST с фрагментами · строки 52–59

```
54 Выбор ветви — switch (InType)
56   Вызывает FOREACH_ENUM_EREQUIREDSUBMIXES(CASE_ENUM_TO_TEXT)
58 Возвращает TEXT("Unknown")
```

<a id="sym-1179888"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 148 · prototype

```
UE_TRACE_EVENT_BEGIN(Audio,MainSubmixLoaded)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1179889"></a>

## Audio::FSubmixMap::Add

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 211 · function

```
void Audio::FSubmixMap::Add(const FSubmixMap::FObjectId InObjectId,FMixerSubmixPtr InMixerSubmix)
```

AST · строки 211–222

```
213 Если (DisableSubmixMutationLockCVar)
215   Вызывает SubmixMap.Add(InObjectId, InMixerSubmix)
217 Иначе
219   Объявляет — FScopeLock ScopeLock(&MutationLock);
220   Вызывает SubmixMap.Add(InObjectId, InMixerSubmix)
```

<a id="sym-1179890"></a>

## Audio::FSubmixMap::Iterate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 224 · function

```
void Audio::FSubmixMap::Iterate(FIterFunc InFunction)
```

AST · строки 224–241

```
226 Если (DisableSubmixMutationLockCVar)
228   Перебор — for (const FPair& Pair : SubmixMap)
230     Вызывает InFunction(Pair)
233 Иначе
235   Объявляет — FScopeLock ScopeLock(&MutationLock);
236   Перебор — for (const FPair& Pair : SubmixMap)
238     Вызывает InFunction(Pair)
```

<a id="sym-1179891"></a>

## Audio::FSubmixMap::FindRef

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 243 · function

```
FMixerSubmixPtr Audio::FSubmixMap::FindRef(const FSubmixMap::FObjectId InObjectId) const
```

AST · строки 243–254

```
245 Если (DisableSubmixMutationLockCVar)
247   Возвращает SubmixMap.FindRef(InObjectId)
249 Иначе
251   Объявляет — FScopeLock ScopeLock(&MutationLock);
252   Возвращает SubmixMap.FindRef(InObjectId)
```

<a id="sym-1179892"></a>

## Audio::FSubmixMap::Remove

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 256 · function

```
int32 Audio::FSubmixMap::Remove(const FSubmixMap::FObjectId InObjectId)
```

AST · строки 256–267

```
258 Если (DisableSubmixMutationLockCVar)
260   Возвращает SubmixMap.Remove(InObjectId)
262 Иначе
264   Объявляет — FScopeLock ScopeLock(&MutationLock);
265   Возвращает SubmixMap.Remove(InObjectId)
```

<a id="sym-1179893"></a>

## Audio::FSubmixMap::Reset

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 269 · function

```
void Audio::FSubmixMap::Reset()
```

AST · строки 269–280

```
271 Если (DisableSubmixMutationLockCVar)
273   Вызывает SubmixMap.Reset()
275 Иначе
277   Объявляет — FScopeLock ScopeLock(&MutationLock);
278   Вызывает SubmixMap.Reset()
```

<a id="sym-1179894"></a>

## Audio::FSubmixMap::GetKeys

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 282 · function

```
TSet<FSubmixMap::FObjectId> Audio::FSubmixMap::GetKeys() const
```

AST · строки 282–288

```
284 Объявляет — FScopeLock ScopeLock(&MutationLock);
285 Объявляет — TArray<FObjectId> Keys;
286 Вызывает SubmixMap.GenerateKeyArray(Keys)
287 Возвращает TSet<FObjectId>(Keys)
```

<a id="sym-1179895"></a>

## Audio::__anonf81f1fe00102

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 294 · function

```
Audio::__anonf81f1fe00102(const TArray<FString>& InArgs, UWorld* InWorld, FOutputDevice& OutLog)
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — []
295 Если (InWorld)
297   Если (const FMixerDevice* MixerDevice = static_cast<FMixerDevice*>(InWorld->GetAudioDeviceRaw()))
299     Вызывает MixerDevice->DrawSubmixes(OutLog, InArgs)
```

<a id="sym-1179896"></a>

## Audio::DrawSubmixHierarchy

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 305 · function

```
void Audio::DrawSubmixHierarchy(USoundSubmixBase * InSubmix,const TSharedPtr<Audio::FMixerSubmix,ESPMode::ThreadSafe> InInstance,const FMixerDevice * InDevice,int32 InIdent,FOutputDevice & Ar,const TCHAR * GroupingText)
```

AST · строки 305–369

```
307 Если (!InSubmix)
309   Завершает вызов без значения
312 Объявляет — FString Indent = FCString::Spc(InIdent*3);
313 Объявляет — FString FxChain;
318 Если (InInstance.IsValid())
320   Объявляет — const int32 NumEffects = InInstance->GetNumChainEffects();
321   Цикл — for (int32 EffectIdx = 0; EffectIdx < NumEffects; ++EffectIdx)
323     Объявляет — FSoundEffectSubmixPtr EffectPtr = InInstance->GetSubmixEffect(EffectIdx);
324     Объявляет — const USoundEffectPreset* Preset = EffectPtr.IsValid() ? EffectPtr->GetPreset() : nullptr;
325     Обновляет FxChain операцией += с FString::Printf(TEXT("[%s]"), *GetNameSafe(Preset))
328 Иначе
328   Если (USoundSubmix* Submix = Cast<USoundSubmix>(InSubmix))
330     Перебор — for (const TObjectPtr<USoundEffectSubmixPreset>& i: Submix->SubmixEffectChain)
332       Обновляет FxChain операцией += с FString::Printf(TEXT("[%s]"), *GetNameSafe(i))
337 Объявляет — FString MuteSoloStateString = FCString::Spc(3);
339 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
340   Если (FAudioDeviceManager* Manager = FAudioDeviceManager::Get())
342     Объявляет — FAudioDebugger& Debugger = Manager->GetDebugger();
343     Объявляет — bool bIsSoloed = false;
344     Объявляет — bool bIsMuted = false;
345     Объявляет — FString SoloMuteStateReason;
346     Вызывает Debugger.QuerySoloMuteSubmix(InSubmix->GetName(), bIsSoloed, bIsMuted, SoloMuteStateReason)
348     Если (bIsSoloed)
350       Записывает в MuteSoloStateString значение "[S]"
352     Иначе
352       Если (bIsMuted)
354         Записывает в MuteSoloStateString значение "[M]"
359 Вызывает Ar.Logf(TEXT("%s%sName=%s,Instance=0x%p,Id=%u,Fx=%s,[%s]"), *MuteSoloStateString, *Indent, *InSubmix->GetName(), InInstance.Get(), InInstance ? InInstance->GetId() : 0, *FxChain, GroupingText)
360 Перебор — for (const auto& i : InSubmix->ChildSubmixes)
362   Вызывает DrawSubmixHierarchy(i, InDevice->GetSubmixInstance(i).Pin(), InDevice, InIdent+1, Ar, TEXT("Static"))
364 Объявляет — const auto& DynamicSubmixes = InSubmix->DynamicChildSubmixes.FindOrAdd(InDevice->DeviceID);
365 Перебор — for (const auto& i : DynamicSubmixes.ChildSubmixes)
367   Вызывает DrawSubmixHierarchy(i, InDevice->GetSubmixInstance(i).Pin(), InDevice, InIdent+1, Ar, TEXT("Dynamic"))
```

<a id="sym-1179897"></a>

## Audio::DrawSubmixInstances

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 371 · function

```
void Audio::DrawSubmixInstances(const FMixerSubmix * InRoot,const int32 InIdent,FOutputDevice & InOutput)
```

AST · строки 371–391

```
373 Если (!InRoot)
375   Завершает вызов без значения
378 Объявляет — const FString Indent = FCString::Spc(InIdent*3);
379 Вызывает InOutput.Logf(TEXT("%sName=%s,Instance=0x%p,Id=%u"), *Indent, *InRoot->GetName(), InRoot, InRoot->GetId())
383 Объявляет — const TMap<uint32, FChildSubmixInfo>& Children = InRoot->GetChildren();
384 Перебор — for (const auto& i : Children)
386   Если (FMixerSubmixPtr Child = i.Value.SubmixPtr.Pin())
388     Вызывает DrawSubmixInstances(Child.Get(), InIdent+1, InOutput)
```

<a id="sym-1179898"></a>

## Audio::FMixerDevice::DrawSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 393 · function

```
void Audio::FMixerDevice::DrawSubmixes(FOutputDevice & InOutput,const TArray<FString> & InArgs) const
```

AST · строки 393–431

```
395 Вызывает InOutput.Logf(TEXT("AudioDevice=%d, Device Instance=0x%p"), DeviceID, this)
398 Если (Algo::FindByPredicate(InArgs, [](const FString& InStr){ return FParse::Param(*InStr, TEXT("Instances")); }) != nullptr)
400   Вызывает InOutput.Logf(TEXT("[Instance Hierarchy]"))
401   Цикл — for (int32 i = 0; i < RequiredSubmixes.Num(); i++)
403     Вызывает InOutput.Logf(TEXT("SlotName=[%s]"), ToCStr(LexToString(static_cast<ERequiredSubmixes>(i))))
404     Вызывает DrawSubmixInstances(RequiredSubmixInstances[i].Get(), 1, InOutput)
407 Если (Algo::FindByPredicate(InArgs, [](const FString& InStr){ return FParse::Param(*InStr, TEXT("Map")); }) != nullptr)
409   Вызывает InOutput.Logf(TEXT("[Map of UObject -> SubmixPtrs]"))
412   Объявляет — TMap<uint32, USoundSubmixBase*> AllSubmixes;
413   Цикл — for (TObjectIterator<USoundSubmixBase> It; It; ++It)
415     Вызывает AllSubmixes.Add(It->GetUniqueID(),*It)
417   Перебор — for (const auto i : Submixes.GetKeys())
419     Объявляет — const auto pFound = AllSubmixes.Find(i);
420     Вызывает InOutput.Logf(TEXT("%u -> %s"), i, pFound ? *GetNameSafe(*pFound) : TEXT("Not found"))
425 Вызывает InOutput.Logf(TEXT("[Map of UObject Hierarchy]"))
426 Цикл — for (int32 i = 0; i < RequiredSubmixes.Num(); i++)
428   Вызывает InOutput.Logf(TEXT("SlotName=[%s]"), ToCStr(LexToString(static_cast<ERequiredSubmixes>(i))))
429   Вызывает DrawSubmixHierarchy(RequiredSubmixes[i], RequiredSubmixInstances[i], this, 1, InOutput, TEXT("In Slot"))
```

<a id="sym-1179899"></a>

## Audio::FMixerDevice::DrawSubmixes::__anonf81f1fe00202

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 398 · function

```
Audio::FMixerDevice::DrawSubmixes::__anonf81f1fe00202(const FString& InStr)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает FParse::Param(*InStr, TEXT("Instances"))
```

<a id="sym-1179900"></a>

## Audio::FMixerDevice::DrawSubmixes::__anonf81f1fe00302

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 407 · function

```
Audio::FMixerDevice::DrawSubmixes::__anonf81f1fe00302(const FString& InStr)
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — []
407 Возвращает FParse::Param(*InStr, TEXT("Map"))
```

<a id="sym-1179901"></a>

## Audio::FMixerDevice::UpdateSubmixDebugVolumes

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 434 · function

```
void Audio::FMixerDevice::UpdateSubmixDebugVolumes()
```

AST · строки 434–452

```
436 Вызывает Submixes.Iterate([](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid()) { Submix->UpdateDebugVolume(); } })
445 Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
447   Если (RequiredSubmix.IsValid())
449     Вызывает RequiredSubmix->UpdateDebugVolume()
```

<a id="sym-1179902"></a>

## Audio::FMixerDevice::UpdateSubmixDebugVolumes::__anonf81f1fe00402

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 437 · function

```
Audio::FMixerDevice::UpdateSubmixDebugVolumes::__anonf81f1fe00402(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 437–443

```
436 Захват лямбды — []
438 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
439 Если (Submix.IsValid())
441   Вызывает Submix->UpdateDebugVolume()
```

<a id="sym-1179903"></a>

## Audio::__anonf81f1fe00502

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 458 · function

```
Audio::__anonf81f1fe00502(const TArray<FString>& InArgs)
```

Лямбда AST · строки 458–474

```
457 Захват лямбды — []
459 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
460 Если (AudioDeviceManager == nullptr)
462   Завершает вызов без значения
465 Объявляет — Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
467 Если (InArgs.Num() < 1 || InArgs[0].IsEmpty())
469   Вызывает Debugger.ClearSubmixMuteSoloState()
470   Завершает вызов без значения
473 Вызывает Debugger.ToggleSoloSubmixChain(FName(InArgs[0]))
```

<a id="sym-1179904"></a>

## Audio::__anonf81f1fe00602

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 480 · function

```
Audio::__anonf81f1fe00602(const TArray<FString>& InArgs)
```

Лямбда AST · строки 480–496

```
479 Захват лямбды — []
481 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
482 Если (AudioDeviceManager == nullptr)
484   Завершает вызов без значения
487 Объявляет — Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
489 Если (InArgs.Num() < 1 || InArgs[0].IsEmpty())
491   Вызывает Debugger.ClearSubmixMuteSoloState()
492   Завершает вызов без значения
495 Вызывает Debugger.ToggleMuteSubmix(FName(InArgs[0]))
```

<a id="sym-1179905"></a>

## Audio::FMixerDevice::FMixerDevice

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 500 · function

```
Audio::FMixerDevice::FMixerDevice(IAudioMixerPlatformInterface * InAudioMixerPlatform)
```

AST · строки 500–532

```
501 Инициализирует — : QuantizedEventClockManager(this) , AudioMixerPlatform(InAudioMixerPlatform) , AudioClockDelta(0.0) , PreviousPrimaryVolume((float)INDEX_NONE) , GameOrAudioThreadId(INDEX_NONE) , AudioPlatformThreadId(INDEX_NONE) , bDebugOutputEnabled(false) , bSubmixRegistrationDisabled(true)
511 Записывает в bAudioMixerModuleLoaded значение true
513 Записывает в SourceManager значение MakeUnique<FMixerSourceManager>(this)
515 Записывает в RenderScheduler значение MakeUnique<FAudioRenderScheduler>(this)
516 Записывает в bUseRenderScheduler значение AudioMixerCVars::UseRenderScheduler != 0
517 Вызывает UE_LOGFMT(LogAudioMixer, Display, "bUseRenderScheduler set to {UseRenderScheduler}.", ("UseRenderScheduler", bUseRenderScheduler))
520 Объявляет — TArray<FName> Factories = IAudioLinkFactory::GetAllRegisteredFactoryNames();
521 Если (Factories.Num() > 0)
524   Вызывает check(Factories.Num()==1)
525   Записывает в AudioLinkFactory значение IAudioLinkFactory::FindFactory(Factories[0])
528 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
529   Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &FMixerDevice::OnTraceStarted)
530   Вызывает FTraceAuxiliary::OnTraceStopped.AddRaw(this, &FMixerDevice::OnTraceStopped)
```

<a id="sym-1179906"></a>

## Audio::FMixerDevice::~FMixerDevice

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 534 · function

```
Audio::FMixerDevice::~FMixerDevice()
```

AST · строки 534–555

```
536 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(this)
538 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
539   Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
540   Вызывает FTraceAuxiliary::OnTraceStopped.RemoveAll(this)
545 Вызывает QuantizedEventClockManager.Shutdown()
547 Если (AudioMixerPlatform != nullptr)
549   Операция — delete AudioMixerPlatform
554 Вызывает ResetAudioRenderingThreadId()
```

<a id="sym-1179907"></a>

## Audio::FMixerDevice::OnTraceStarted

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 558 · function

```
void Audio::FMixerDevice::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

AST · строки 558–562

```
560 Вызывает SendSubmixesAlivePing()
561 Вызывает SendMainSubmixAlivePingMessage()
```

<a id="sym-1179908"></a>

## Audio::FMixerDevice::OnTraceStopped

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 564 · function

```
void Audio::FMixerDevice::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

AST · строки 564–591

```
567 Вызывает Submixes.Iterate([this](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid() && Submix->bIsEnvelopeFollowing && SubmixesWithAutoEnvelopeFollowers.Contains(Submix->GetId())) { FAudioThread::RunCommandOnAudioThread([this, Submix]() { StopSubmixEnvelopeFollowing(Submix); }); } })
579 Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
581   Если (RequiredSubmix.IsValid() && RequiredSubmix->bIsEnvelopeFollowing && SubmixesWithAutoEnvelopeFollowers.Contains(RequiredSubmix->GetId()))
583     Вызывает FAudioThread::RunCommandOnAudioThread([this, RequiredSubmix]() { StopSubmixEnvelopeFollowing(RequiredSubmix); })
590 Вызывает SubmixesWithAutoEnvelopeFollowers.Reset()
```

<a id="sym-1179909"></a>

## Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00702

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 568 · function

```
Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00702(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 568–577

```
567 Захват лямбды — [this]
569 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
570 Если (Submix.IsValid() && Submix->bIsEnvelopeFollowing && SubmixesWithAutoEnvelopeFollowers.Contains(Submix->GetId()))
572   Вызывает FAudioThread::RunCommandOnAudioThread([this, Submix]() { StopSubmixEnvelopeFollowing(Submix); })
```

<a id="sym-1179910"></a>

## Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00702::__anonf81f1fe00802

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 573 · function

```
Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00702::__anonf81f1fe00802()
```

Лямбда AST · строки 573–575

```
572 Захват лямбды — [this, Submix]
574 Вызывает StopSubmixEnvelopeFollowing(Submix)
```

<a id="sym-1179911"></a>

## Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00902

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 584 · function

```
Audio::FMixerDevice::OnTraceStopped::__anonf81f1fe00902()
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — [this, RequiredSubmix]
585 Вызывает StopSubmixEnvelopeFollowing(RequiredSubmix)
```

<a id="sym-1179912"></a>

## Audio::FMixerDevice::InitializeMainSubmixTruePeakEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 593 · function

```
void Audio::FMixerDevice::InitializeMainSubmixTruePeakEnvelopeFollower(int32 InSampleRate,int32 InNumChannels,int32 InNumSamples)
```

AST · строки 593–606

```
595 Записывает в MainSubmixTruePeakEnvelopeFollower значение MakeUnique<FEnvelopeFollower>( FEnvelopeFollowerInitParams{ .SampleRate = static_cast<float>(InSampleRate), .NumChannels = InNumChannels, .AttackTimeMsec = 0.0f, .ReleaseTimeMsec = 0.0f, .Mode = EPeakMode::TruePeak, .bIsAnalog = false, })
605 Вызывает MainSubmixTruePeakOutputEnvelope.SetNumUninitialized(InNumSamples)
```

<a id="sym-1179913"></a>

## Audio::FMixerDevice::InitializeMainSubmixLKFSAnalyzer

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 608 · function

```
void Audio::FMixerDevice::InitializeMainSubmixLKFSAnalyzer(int32 InSampleRate,int32 InNumChannels)
```

AST · строки 608–615

```
610 Объявляет — FLKFSAnalyzerSettings LKFSAnalyzerSettings;
611 Записывает в LKFSAnalyzerSettings.IntegratedLoudnessDuration значение 1800.0f
612 Записывает в LKFSAnalyzerSettings.bCalculateOverallLoudnessRange значение true
614 Записывает в MainSubmixLKFSAnalyzer значение MakeUnique<FLKFSAnalyzer>(InNumChannels, static_cast<float>(InSampleRate), LKFSAnalyzerSettings)
```

<a id="sym-1179914"></a>

## Audio::FMixerDevice::SendMainSubmixLoadedMessage

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 617 · function

```
void Audio::FMixerDevice::SendMainSubmixLoadedMessage()
```

AST · строки 617–635

```
619 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
620 Если (!bChannelEnabled)
622   Завершает вызов без значения
625 Объявляет — const FMixerSubmixPtr MainSubmixPtr = GetMainSubmix().Pin();
626 Если (!MainSubmixPtr.IsValid())
628   Завершает вызов без значения
631 Операция — UE_TRACE_LOG(Audio, MainSubmixLoaded, AudioMixerChannel) << MainSubmixLoaded.DeviceId(DeviceID) << MainSubmixLoaded.SubmixId(GetTypeHash(MainSubmixPtr->GetPathName())) << MainSubmixLoaded.Timestamp(FPlatformTime::Cycles64())
```

<a id="sym-1179915"></a>

## Audio::FMixerDevice::SendMainSubmixAlivePingMessage

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 637 · function

```
void Audio::FMixerDevice::SendMainSubmixAlivePingMessage()
```

AST · строки 637–655

```
639 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
640 Если (!bChannelEnabled)
642   Завершает вызов без значения
645 Объявляет — const FMixerSubmixPtr MainSubmixPtr = GetMainSubmix().Pin();
646 Если (!MainSubmixPtr.IsValid())
648   Завершает вызов без значения
651 Операция — UE_TRACE_LOG(Audio, MainSubmixAlivePing, AudioMixerChannel) << MainSubmixAlivePing.DeviceId(DeviceID) << MainSubmixAlivePing.SubmixId(GetTypeHash(MainSubmixPtr->GetPathName())) << MainSubmixAlivePing.Timestamp(FPlatformTime::Cycles64())
```

<a id="sym-1179916"></a>

## Audio::FMixerDevice::UpdateAndSendMainSubmixTruePeakMaxValueMessage

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 657 · function

```
void Audio::FMixerDevice::UpdateAndSendMainSubmixTruePeakMaxValueMessage(const FAlignedFloatBuffer & InMainSubmixAudioBuffer)
```

AST · строки 657–686

```
659 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
660 Если (!bChannelEnabled)
662   Завершает вызов без значения
665 Объявляет — const FMixerSubmixPtr MainSubmixPtr = GetMainSubmix().Pin();
666 Если (!MainSubmixPtr.IsValid())
668   Завершает вызов без значения
671 Если (!MainSubmixTruePeakEnvelopeFollower.IsValid())
673   Завершает вызов без значения
676 Вызывает MainSubmixTruePeakEnvelopeFollower->ProcessAudio(InMainSubmixAudioBuffer.GetData(), PlatformSettings.CallbackBufferFrameSize, MainSubmixTruePeakOutputEnvelope.GetData())
678 Объявляет — const float* MainSubmixTruePeakMaxValuePtr = Algo::MaxElement(MainSubmixTruePeakOutputEnvelope);
679 Объявляет — const float MainSubmixTruePeakMaxValueDb = MainSubmixTruePeakMaxValuePtr ? ConvertToDecibels(*MainSubmixTruePeakMaxValuePtr) : MIN_VOLUME_DECIBELS;
681 Операция — UE_TRACE_LOG(Audio, MainSubmixTruePeakMaxValue, AudioMixerChannel) << MainSubmixTruePeakMaxValue.DeviceId(DeviceID) << MainSubmixTruePeakMaxValue.SubmixId(GetTypeHash(MainSubmixPtr->GetPathName())) << MainSubmixTruePeakMaxValue.Timestamp(FPlatformTime::Cycles64()) << MainSubmixTruePeakMaxValue.TruePeakMaxValueDb(MainSubmixTruePeakMaxValueDb)
```

<a id="sym-1179917"></a>

## Audio::FMixerDevice::UpdateAndSendMainSubmixLKFSValuesMessage

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 688 · function

```
void Audio::FMixerDevice::UpdateAndSendMainSubmixLKFSValuesMessage(const FAlignedFloatBuffer & InMainSubmixAudioBuffer)
```

AST · строки 688–734

```
690 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
691 Если (!bChannelEnabled)
693   Завершает вызов без значения
696 Объявляет — const FMixerSubmixPtr MainSubmixPtr = GetMainSubmix().Pin();
697 Если (!MainSubmixPtr.IsValid())
699   Завершает вызов без значения
702 Если (!MainSubmixLKFSAnalyzer.IsValid())
704   Завершает вызов без значения
707 Объявляет — FLKFSAnalyzerResults MainSubmixLKFSAnalyzerResults;
708 Вызывает MainSubmixLKFSAnalyzer->Analyze(InMainSubmixAudioBuffer, MainSubmixLKFSAnalyzerResults)
710 Объявляет — const TArray<FLKFSResult>& OverallLKFSArray = MainSubmixLKFSAnalyzerResults.GetLoudnessResults();
711 Если (OverallLKFSArray.Num() > 0)
713   Объявляет — const FLKFSResult& LatestLKFSResult = OverallLKFSArray[OverallLKFSArray.Num() - 1];
715   Объявляет — float LoudnessRangeLowerBound = 0.0f;
716   Объявляет — float LoudnessRangeUpperBound = 0.0f;
718   Если (LatestLKFSResult.LoudnessRange.IsSet())
720     Записывает в LoudnessRangeLowerBound значение LatestLKFSResult.LoudnessRange.GetValue().Min
721     Записывает в LoudnessRangeUpperBound значение LatestLKFSResult.LoudnessRange.GetValue().Max
724   Операция — UE_TRACE_LOG(Audio, MainSubmixLKFSValues, AudioMixerChannel) << MainSubmixLKFSValues.DeviceId(DeviceID) << MainSubmixLKFSValues.SubmixId(GetTypeHash(MainSubmixPtr->GetPathName())) << MainSubmixLKFSValues.Timestamp(FPlatformTime::Cycles64()) << MainSubmixLKFSValues.LongTermLoudness(LatestLKFSResult.GatedLoudness) << MainSubmixLKFSValues.ShortTermLoudness(LatestLKFSResult.ShortTermLoudness) << MainSubmixLKFSValues.MomentaryLoudness(LatestLKFSResult.Loudness) << MainSubmixLKFSValues.LoudnessRangeLowerBound(LoudnessRangeLowerBound) << MainSubmixLKFSValues.LoudnessRangeUpperBound(LoudnessRangeUpperBound)
```

<a id="sym-1179918"></a>

## Audio::FMixerDevice::SendSubmixesAlivePing

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 736 · function

```
void Audio::FMixerDevice::SendSubmixesAlivePing()
```

AST · строки 736–771

```
738 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
739 Если (bChannelEnabled)
741   Объявляет — auto TraceSubmixLoadedMessage = [this](const FMixerSubmixPtr& InSubmix) { UE_TRACE_LOG(Audio, SubmixAlivePing, AudioChannel) << SubmixAlivePing.DeviceId(DeviceID) << SubmixAlivePing.SubmixId(GetTypeHash(InSubmix->GetPathName())) << SubmixAlivePing.Timestamp(FPlatformTime::Cycles64()) << SubmixAlivePing.Name(*InSubmix->GetPathName()) << SubmixAlivePing.NumChannels(InSubmix->NumChannels) << SubmixAlivePing.IsMainSubmix(InSubmix == GetMainSubmix()); };
752   Вызывает Submixes.Iterate([this, &TraceSubmixLoadedMessage](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid()) { TraceSubmixLoadedMessage(Submix); } })
761   Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
763     Если (RequiredSubmix.IsValid())
765       Вызывает TraceSubmixLoadedMessage(RequiredSubmix)
770 Вызывает AutomaticallyStartSubmixEnvelopeFollowers()
```

<a id="sym-1179919"></a>

## Audio::FMixerDevice::SendSubmixesAlivePing::__anonf81f1fe00a02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 742 · function

```
Audio::FMixerDevice::SendSubmixesAlivePing::__anonf81f1fe00a02(const FMixerSubmixPtr& InSubmix)
```

Лямбда AST · строки 742–750

```
741 Захват лямбды — [this]
743 Операция — UE_TRACE_LOG(Audio, SubmixAlivePing, AudioChannel) << SubmixAlivePing.DeviceId(DeviceID) << SubmixAlivePing.SubmixId(GetTypeHash(InSubmix->GetPathName())) << SubmixAlivePing.Timestamp(FPlatformTime::Cycles64()) << SubmixAlivePing.Name(*InSubmix->GetPathName()) << SubmixAlivePing.NumChannels(InSubmix->NumChannels) << SubmixAlivePing.IsMainSubmix(InSubmix == GetMainSubmix())
```

<a id="sym-1179920"></a>

## Audio::FMixerDevice::SendSubmixesAlivePing::__anonf81f1fe00b02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 753 · function

```
Audio::FMixerDevice::SendSubmixesAlivePing::__anonf81f1fe00b02(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 753–759

```
752 Захват лямбды — [this, &TraceSubmixLoadedMessage]
754 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
755 Если (Submix.IsValid())
757   Вызывает TraceSubmixLoadedMessage(Submix)
```

<a id="sym-1179921"></a>

## Audio::FMixerDevice::UpdateSubmixesAlivePingTime

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 773 · function

```
void Audio::FMixerDevice::UpdateSubmixesAlivePingTime()
```

AST · строки 773–784

```
775 Обновляет SubmixesAlivePingTimeSec операцией += с AudioClockDelta
777 Если (SubmixesAlivePingTimeSec > SubmixesAlivePingWaitTimeSec)
779   Вызывает SendSubmixesAlivePing()
780   Вызывает SendMainSubmixAlivePingMessage()
782   Записывает в SubmixesAlivePingTimeSec значение 0.0
```

<a id="sym-1179922"></a>

## Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 786 · function

```
void Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages()
```

AST · строки 786–823

```
788 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
789 Если (bChannelEnabled)
791   Объявляет — auto TraceSubmixToSubmixSendMessage = [this](const FMixerSubmixPtr& InSubmix) { if (!InSubmix.IsValid()) { return; } const Audio::FMixerSubmixPtr OutputSubmix = InSubmix->GetParentSubmix().Pin(); // If this submix has no parent, send the Audio Device as the receiver ID and mark as a final stage of the chain const bool bIsFinalStage = !OutputSubmix.IsValid(); const uint32 ReceiverID = bIsFinalStage ? DeviceID : GetTypeHash(OutputSubmix->GetPathName()); UE_TRACE_LOG(Audio, SubmixToSubmixSend, AudioMixerChannel) << SubmixToSubmixSend.DeviceId(DeviceID) << SubmixToSubmixSend.Timestamp(FPlatformTime::Cycles64()) << SubmixToSubmixSend.SenderID(GetTypeHash(InSubmix->GetPathName())) << SubmixToSubmixSend.ReceiverID(ReceiverID) << SubmixToSubmixSend.SendLevel(InSubmix->CurrentOutputVolume) << SubmixToSubmixSend.IsFinalStage(bIsFinalStage); };
813   Вызывает Submixes.Iterate([&TraceSubmixToSubmixSendMessage](const FSubmixMap::FPair& SubmixPair) { TraceSubmixToSubmixSendMessage(SubmixPair.Value); })
818   Перебор — for (const FMixerSubmixPtr& RequiredSubmixInstance : RequiredSubmixInstances)
820     Вызывает TraceSubmixToSubmixSendMessage(RequiredSubmixInstance)
```

<a id="sym-1179923"></a>

## Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages::__anonf81f1fe00c02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 792 · function

```
Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages::__anonf81f1fe00c02(const FMixerSubmixPtr& InSubmix)
```

Лямбда AST · строки 792–811

```
791 Захват лямбды — [this]
793 Если (!InSubmix.IsValid())
795   Завершает вызов без значения
798 Объявляет — const Audio::FMixerSubmixPtr OutputSubmix = InSubmix->GetParentSubmix().Pin();
801 Объявляет — const bool bIsFinalStage = !OutputSubmix.IsValid();
802 Объявляет — const uint32 ReceiverID = bIsFinalStage ? DeviceID : GetTypeHash(OutputSubmix->GetPathName());
804 Операция — UE_TRACE_LOG(Audio, SubmixToSubmixSend, AudioMixerChannel) << SubmixToSubmixSend.DeviceId(DeviceID) << SubmixToSubmixSend.Timestamp(FPlatformTime::Cycles64()) << SubmixToSubmixSend.SenderID(GetTypeHash(InSubmix->GetPathName())) << SubmixToSubmixSend.ReceiverID(ReceiverID) << SubmixToSubmixSend.SendLevel(InSubmix->CurrentOutputVolume) << SubmixToSubmixSend.IsFinalStage(bIsFinalStage)
```

<a id="sym-1179924"></a>

## Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages::__anonf81f1fe00d02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 814 · function

```
Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages::__anonf81f1fe00d02(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [&TraceSubmixToSubmixSendMessage]
815 Вызывает TraceSubmixToSubmixSendMessage(SubmixPair.Value)
```

<a id="sym-1179925"></a>

## Audio::FMixerDevice::RegisterSubmixEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 825 · function

```
void Audio::FMixerDevice::RegisterSubmixEnvelopeFollowerCVars()
```

AST · строки 825–852

```
828 Записывает в StartSubmixEnvelopeFollowerCVar значение IConsoleManager::Get().RegisterConsoleVariable( *FString::Printf(TEXT("au.StartSubmixEnvelopeFollower_AD%d"), DeviceID), FString(), TEXT("Starts a submix envelope follower (args= submix name)\n"), ECVF_Default )
835 Если (StartSubmixEnvelopeFollowerCVar)
837   Вызывает StartSubmixEnvelopeFollowerCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged))
841 Записывает в StopSubmixEnvelopeFollowerCVar значение IConsoleManager::Get().RegisterConsoleVariable( *FString::Printf(TEXT("au.StopSubmixEnvelopeFollower_AD%d"), DeviceID), FString(), TEXT("Stops a submix envelope follower (args= submix name)\n"), ECVF_Default )
848 Если (StopSubmixEnvelopeFollowerCVar)
850   Вызывает StopSubmixEnvelopeFollowerCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged))
```

<a id="sym-1179926"></a>

## Audio::FMixerDevice::UnregisterSubmixEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 854 · function

```
void Audio::FMixerDevice::UnregisterSubmixEnvelopeFollowerCVars()
```

AST · строки 854–861

```
856 Вызывает IConsoleManager::Get().UnregisterConsoleObject(StartSubmixEnvelopeFollowerCVar)
857 Вызывает IConsoleManager::Get().UnregisterConsoleObject(StopSubmixEnvelopeFollowerCVar)
859 Записывает в StartSubmixEnvelopeFollowerCVar значение nullptr
860 Записывает в StopSubmixEnvelopeFollowerCVar значение nullptr
```

<a id="sym-1179927"></a>

## Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 863 · function

```
void Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged(IConsoleVariable * InStartSubmixEnvelopeFollowerCVar)
```

AST · строки 863–904

```
865 Вызывает ensure(IsInGameThread())
867 Если (InStartSubmixEnvelopeFollowerCVar)
869   Объявляет — const FString SubmixName = InStartSubmixEnvelopeFollowerCVar->GetString();
870   Если (!SubmixesWithCVarEnvelopeFollowers.Contains(SubmixName))
872     Вызывает Submixes.Iterate([this, &SubmixName](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid() && Submix->GetName() == SubmixName) { FAudioThread::RunCommandOnAudioThread([this, Submix]() { StartSubmixEnvelopeFollowing(Submix); }); SubmixesWithCVarEnvelopeFollowers.Add(SubmixName); } })
887     Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
889       Если (RequiredSubmix.IsValid() && RequiredSubmix->GetName() == SubmixName)
891         Вызывает FAudioThread::RunCommandOnAudioThread([this, RequiredSubmix]() { StartSubmixEnvelopeFollowing(RequiredSubmix); })
896         Вызывает SubmixesWithCVarEnvelopeFollowers.Add(SubmixName)
900     Вызывает SubmixesWithCVarEnvelopeFollowers.Add(SubmixName)
```

<a id="sym-1179928"></a>

## Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe00e02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 873 · function

```
Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe00e02(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 873–885

```
872 Захват лямбды — [this, &SubmixName]
874 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
876 Если (Submix.IsValid() && Submix->GetName() == SubmixName)
878   Вызывает FAudioThread::RunCommandOnAudioThread([this, Submix]() { StartSubmixEnvelopeFollowing(Submix); })
883   Вызывает SubmixesWithCVarEnvelopeFollowers.Add(SubmixName)
```

<a id="sym-1179929"></a>

## Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe00e02::__anonf81f1fe00f02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 879 · function

```
Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe00e02::__anonf81f1fe00f02()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [this, Submix]
880 Вызывает StartSubmixEnvelopeFollowing(Submix)
```

<a id="sym-1179930"></a>

## Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01002

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 892 · function

```
Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01002()
```

Лямбда AST · строки 892–894

```
891 Захват лямбды — [this, RequiredSubmix]
893 Вызывает StartSubmixEnvelopeFollowing(RequiredSubmix)
```

<a id="sym-1179931"></a>

## Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 906 · function

```
void Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged(IConsoleVariable * InStopSubmixEnvelopeFollowerCVar)
```

AST · строки 906–944

```
908 Вызывает ensure(IsInGameThread())
910 Если (InStopSubmixEnvelopeFollowerCVar)
912   Объявляет — const FString SubmixName = InStopSubmixEnvelopeFollowerCVar->GetString();
913   Если (SubmixesWithCVarEnvelopeFollowers.Contains(SubmixName))
915     Вызывает Submixes.Iterate([this, &SubmixName](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid() && Submix->GetName() == SubmixName) { FAudioThread::RunCommandOnAudioThread([this, Submix]() { StopSubmixEnvelopeFollowing(Submix); }); SubmixesWithCVarEnvelopeFollowers.Remove(SubmixName); } })
930     Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
932       Если (RequiredSubmix.IsValid() && RequiredSubmix->GetName() == SubmixName)
934         Вызывает FAudioThread::RunCommandOnAudioThread([this, RequiredSubmix]() { StopSubmixEnvelopeFollowing(RequiredSubmix); })
939         Вызывает SubmixesWithCVarEnvelopeFollowers.Remove(SubmixName)
```

<a id="sym-1179932"></a>

## Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01102

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 916 · function

```
Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01102(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 916–928

```
915 Захват лямбды — [this, &SubmixName]
917 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
919 Если (Submix.IsValid() && Submix->GetName() == SubmixName)
921   Вызывает FAudioThread::RunCommandOnAudioThread([this, Submix]() { StopSubmixEnvelopeFollowing(Submix); })
926   Вызывает SubmixesWithCVarEnvelopeFollowers.Remove(SubmixName)
```

<a id="sym-1179933"></a>

## Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01102::__anonf81f1fe01202

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 922 · function

```
Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01102::__anonf81f1fe01202()
```

Лямбда AST · строки 922–924

```
921 Захват лямбды — [this, Submix]
923 Вызывает StopSubmixEnvelopeFollowing(Submix)
```

<a id="sym-1179934"></a>

## Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01302

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 935 · function

```
Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged::__anonf81f1fe01302()
```

Лямбда AST · строки 935–937

```
934 Захват лямбды — [this, RequiredSubmix]
936 Вызывает StopSubmixEnvelopeFollowing(RequiredSubmix)
```

<a id="sym-1179935"></a>

## Audio::FMixerDevice::StartSubmixEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 946 · function

```
void Audio::FMixerDevice::StartSubmixEnvelopeFollowing(const FMixerSubmixPtr & InSubmix)
```

AST · строки 946–960

```
948 Вызывает ensure(IsInAudioThread())
950 Если (!InSubmix || !InSubmix->IsOwnerValid())
952   Завершает вызов без значения
956 Объявляет — constexpr int32 AttackTime = 10;
957 Объявляет — constexpr int32 ReleaseTime = 500;
959 Вызывает InSubmix->StartEnvelopeFollowing(AttackTime, ReleaseTime)
```

<a id="sym-1179936"></a>

## Audio::FMixerDevice::StopSubmixEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 962 · function

```
void Audio::FMixerDevice::StopSubmixEnvelopeFollowing(const FMixerSubmixPtr & InSubmix)
```

AST · строки 962–972

```
964 Вызывает ensure(IsInAudioThread())
966 Если (!InSubmix || !InSubmix->IsOwnerValid() || !InSubmix->bIsEnvelopeFollowing)
968   Завершает вызов без значения
971 Вызывает InSubmix->StopEnvelopeFollowing()
```

<a id="sym-1179937"></a>

## Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 974 · function

```
void Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers()
```

AST · строки 974–1014

```
976 Объявляет — const bool bAudioMixerChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
977 Если (bAudioMixerChannelEnabled)
980   Вызывает Submixes.Iterate([this](const FSubmixMap::FPair& SubmixPair) { const FMixerSubmixPtr& Submix = SubmixPair.Value; if (Submix.IsValid()) { const uint32 SubmixID = Submix->GetId(); if (!SubmixesWithAutoEnvelopeFollowers.Contains(SubmixID)) { SubmixesWithAutoEnvelopeFollowers.Add(SubmixID); FAudioThread::RunCommandOnAudioThread([this, Submix]() { StartSubmixEnvelopeFollowing(Submix); }); } } })
998   Перебор — for (const FMixerSubmixPtr& RequiredSubmix : RequiredSubmixInstances)
1000     Если (RequiredSubmix.IsValid())
1002       Объявляет — const uint32 SubmixID = RequiredSubmix->GetId();
1003       Если (!SubmixesWithAutoEnvelopeFollowers.Contains(SubmixID))
1005         Вызывает SubmixesWithAutoEnvelopeFollowers.Add(SubmixID)
1006         Вызывает FAudioThread::RunCommandOnAudioThread([this, RequiredSubmix]() { StartSubmixEnvelopeFollowing(RequiredSubmix); })
```

<a id="sym-1179938"></a>

## Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01402

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 981 · function

```
Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01402(const FSubmixMap::FPair& SubmixPair)
```

Лямбда AST · строки 981–996

```
980 Захват лямбды — [this]
982 Объявляет — const FMixerSubmixPtr& Submix = SubmixPair.Value;
983 Если (Submix.IsValid())
985   Объявляет — const uint32 SubmixID = Submix->GetId();
986   Если (!SubmixesWithAutoEnvelopeFollowers.Contains(SubmixID))
988     Вызывает SubmixesWithAutoEnvelopeFollowers.Add(SubmixID)
990     Вызывает FAudioThread::RunCommandOnAudioThread([this, Submix]() { StartSubmixEnvelopeFollowing(Submix); })
```

<a id="sym-1179939"></a>

## Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01402::__anonf81f1fe01502

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 991 · function

```
Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01402::__anonf81f1fe01502()
```

Лямбда AST · строки 991–993

```
990 Захват лямбды — [this, Submix]
992 Вызывает StartSubmixEnvelopeFollowing(Submix)
```

<a id="sym-1179940"></a>

## Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01602

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1007 · function

```
Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers::__anonf81f1fe01602()
```

Лямбда AST · строки 1007–1009

```
1006 Захват лямбды — [this, RequiredSubmix]
1008 Вызывает StartSubmixEnvelopeFollowing(RequiredSubmix)
```

<a id="sym-1179941"></a>

## Audio::FMixerDevice::RegisterResetMainSubmixAnalyzersCmd

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1016 · function

```
void Audio::FMixerDevice::RegisterResetMainSubmixAnalyzersCmd()
```

AST · строки 1016–1027

```
1018 Если (ResetMainSubmixAnalyzersCmd == nullptr)
1020   Записывает в ResetMainSubmixAnalyzersCmd значение IConsoleManager::Get().RegisterConsoleCommand( *FString::Printf(TEXT("au.ResetMainSubmixAnalyzers_AD%d"), DeviceID), TEXT("Resets the main submix LKFS and TruePeak analyzers"), FConsoleCommandDelegate::CreateRaw(this, &FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked), ECVF_Default )
```

<a id="sym-1179942"></a>

## Audio::FMixerDevice::UnregisterResetMainSubmixAnalyzersCmd

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1029 · function

```
void Audio::FMixerDevice::UnregisterResetMainSubmixAnalyzersCmd()
```

AST · строки 1029–1033

```
1031 Вызывает IConsoleManager::Get().UnregisterConsoleObject(ResetMainSubmixAnalyzersCmd)
1032 Записывает в ResetMainSubmixAnalyzersCmd значение nullptr
```

<a id="sym-1179943"></a>

## Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1035 · function

```
void Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked()
```

AST · строки 1035–1043

```
1037 Вызывает ensure(IsInGameThread())
1039 Вызывает FAudioThread::RunCommandOnAudioThread([this]() { ResetMainSubmixAnalyzers(); })
```

<a id="sym-1179944"></a>

## Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked::__anonf81f1fe01702

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1040 · function

```
Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked::__anonf81f1fe01702()
```

Лямбда AST · строки 1040–1042

```
1039 Захват лямбды — [this]
1041 Вызывает ResetMainSubmixAnalyzers()
```

<a id="sym-1179945"></a>

## Audio::FMixerDevice::ResetMainSubmixAnalyzers

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1045 · function

```
void Audio::FMixerDevice::ResetMainSubmixAnalyzers()
```

AST · строки 1045–1056

```
1047 Вызывает ensure(IsInAudioThread())
1049 Объявляет — const int32 NumSamples = PlatformInfo.NumChannels * PlatformSettings.CallbackBufferFrameSize;
1051 Вызывает MainSubmixLKFSAnalyzer.Reset()
1052 Вызывает InitializeMainSubmixLKFSAnalyzer(PlatformSettings.SampleRate, PlatformInfo.NumChannels)
1054 Вызывает MainSubmixTruePeakEnvelopeFollower.Reset()
1055 Вызывает InitializeMainSubmixTruePeakEnvelopeFollower(PlatformSettings.SampleRate, PlatformInfo.NumChannels, NumSamples)
```

<a id="sym-1179946"></a>

## Audio::FMixerDevice::AddReferencedObjects

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1059 · function

```
void Audio::FMixerDevice::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1059–1061

```
1060 Пустое тело функции.
```

<a id="sym-1179947"></a>

## Audio::FMixerDevice::CheckAudioThread

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1063 · function

```
void Audio::FMixerDevice::CheckAudioThread() const
```

AST · строки 1063–1069

```
1065 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1067   Вызывает AUDIO_MIXER_CHECK(IsInAudioThread())
```

<a id="sym-1179948"></a>

## Audio::FMixerDevice::OnListenerUpdated

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1071 · function

```
void Audio::FMixerDevice::OnListenerUpdated(const TArray<FListener> & InListeners)
```

AST · строки 1071–1083

```
1073 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1075 Вызывает ListenerTransforms.Reset(InListeners.Num())
1077 Перебор — for (const FListener& Listener : InListeners)
1079   Вызывает ListenerTransforms.Add(Listener.Transform)
1082 Вызывает SourceManager->SetListenerTransforms(ListenerTransforms)
```

<a id="sym-1179949"></a>

## Audio::FMixerDevice::ResetAudioRenderingThreadId

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1085 · function

```
void Audio::FMixerDevice::ResetAudioRenderingThreadId()
```

AST · строки 1085–1089

```
1087 Записывает в AudioPlatformThreadId значение INDEX_NONE
1088 Вызывает CheckAudioRenderingThread()
```

<a id="sym-1179950"></a>

## Audio::FMixerDevice::CheckAudioRenderingThread

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1091 · function

```
void Audio::FMixerDevice::CheckAudioRenderingThread() const
```

AST · строки 1091–1099

```
1093 Если (AudioPlatformThreadId == INDEX_NONE)
1095   Записывает в AudioPlatformThreadId значение FPlatformTLS::GetCurrentThreadId()
1097 Объявляет — int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
1098 Вызывает AUDIO_MIXER_CHECK(CurrentThreadId == AudioPlatformThreadId)
```

<a id="sym-1179951"></a>

## Audio::FMixerDevice::IsAudioRenderingThread

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1101 · function

```
bool Audio::FMixerDevice::IsAudioRenderingThread() const
```

AST · строки 1101–1105

```
1103 Объявляет — int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
1104 Возвращает CurrentThreadId == AudioPlatformThreadId
```

<a id="sym-1179952"></a>

## Audio::FMixerDevice::IsNonRealtime

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1107 · function

```
bool Audio::FMixerDevice::IsNonRealtime() const
```

AST · строки 1107–1110

```
1109 Возвращает AudioMixerPlatform && AudioMixerPlatform->IsNonRealtime()
```

<a id="sym-1179953"></a>

## Audio::FMixerDevice::GetDefaultPositionMap

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1112 · function

```
TArray<Audio::FChannelPositionInfo> * Audio::FMixerDevice::GetDefaultPositionMap(int32 NumChannels)
```

AST · строки 1112–1188

```
1114 Объявляет — const Audio::FChannelPositionInfo* SpeakerPositions = GetDefaultChannelPositions();
1116 Если (!SpeakerPositions)
1118   Возвращает nullptr
1121 Выбор ветви — switch (NumChannels)
1124   Ветка 1
1127     Объявляет — static TArray<Audio::FChannelPositionInfo> MonoMap = { {EAudioMixerChannel::FrontCenter, 0, 0} };
1128     Возвращает &MonoMap
1132   Ветка 2
1134     Объявляет — static TArray<Audio::FChannelPositionInfo> StereoMap = { SpeakerPositions[EAudioMixerChannel::FrontLeft], SpeakerPositions[EAudioMixerChannel::FrontRight] };
1135     Возвращает &StereoMap
1139   Ветка 4
1141     Объявляет — static TArray<Audio::FChannelPositionInfo> QuadMap = { SpeakerPositions[EAudioMixerChannel::FrontLeft] //left ,SpeakerPositions[EAudioMixerChannel::FrontRight] // right ,SpeakerPositions[EAudioMixerChannel::SideLeft] //Left Surround ,SpeakerPositions[EAudioMixerChannel::SideRight] //Right Surround };
1147     Возвращает &QuadMap
1151   Ветка 6
1153     Объявляет — static TArray<Audio::FChannelPositionInfo> FiveDotOneMap = { SpeakerPositions[EAudioMixerChannel::FrontLeft] //left ,SpeakerPositions[EAudioMixerChannel::FrontRight] // right ,SpeakerPositions[EAudioMixerChannel::FrontCenter] //center ,SpeakerPositions[EAudioMixerChannel::LowFrequency] //LFE ,SpeakerPositions[EAudioMixerChannel::SideLeft] //Left Rear ,SpeakerPositions[EAudioMixerChannel::SideRight] //Right Rear };
1161     Возвращает &FiveDotOneMap
1165   Ветка 8
1167     Объявляет — static TArray<Audio::FChannelPositionInfo> SevenDotOneMap = { SpeakerPositions[EAudioMixerChannel::FrontLeft] // left ,SpeakerPositions[EAudioMixerChannel::FrontRight] // right ,SpeakerPositions[EAudioMixerChannel::FrontCenter] //center ,SpeakerPositions[EAudioMixerChannel::LowFrequency] //LFE ,SpeakerPositions[EAudioMixerChannel::BackLeft] // Left Rear ,SpeakerPositions[EAudioMixerChannel::BackRight] // Right Rear ,SpeakerPositions[EAudioMixerChannel::SideLeft] // Left Surround ,SpeakerPositions[EAudioMixerChannel::SideRight] // Right Surround };
1179     Возвращает &SevenDotOneMap
1182   Ветка 0
1183   Ветка default
1185     Возвращает nullptr
```

<a id="sym-1179954"></a>

## Audio::FMixerDevice::IsEndpointSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1190 · function

```
bool Audio::FMixerDevice::IsEndpointSubmix(const USoundSubmixBase * InSubmix)
```

AST · строки 1190–1193

```
1192 Возвращает InSubmix && (InSubmix->IsA<UEndpointSubmix>() || InSubmix->IsA<USoundfieldEndpointSubmix>())
```

<a id="sym-1179955"></a>

## Audio::FMixerDevice::UpdateDeviceDeltaTime

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1195 · function

```
void Audio::FMixerDevice::UpdateDeviceDeltaTime()
```

AST · строки 1195–1198

```
1197 Записывает в DeviceDeltaTime значение GetGameDeltaTime()
```

<a id="sym-1179956"></a>

## Audio::FMixerDevice::GetAudioDeviceList

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1200 · function

```
void Audio::FMixerDevice::GetAudioDeviceList(TArray<FString> & OutAudioDeviceNames) const
```

AST · строки 1200–1217

```
1202 Если (AudioMixerPlatform && AudioMixerPlatform->IsInitialized())
1204   Объявляет — uint32 NumOutputDevices;
1205   Если (AudioMixerPlatform->GetNumOutputDevices(NumOutputDevices))
1207     Цикл — for (uint32 i = 0; i < NumOutputDevices; ++i)
1209       Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
1210       Если (AudioMixerPlatform->GetOutputDeviceInfo(i, DeviceInfo))
1212         Вызывает OutAudioDeviceNames.Add(DeviceInfo.Name)
```

<a id="sym-1179957"></a>

## Audio::FMixerDevice::InitializeHardware

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1219 · function

```
bool Audio::FMixerDevice::InitializeHardware()
```

AST · строки 1219–1395

```
1221 Вызывает ensure(IsInGameThread())
1223 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1226 Если (AudioMixerPlatform && AudioMixerPlatform->InitializeHardware())
1228   Вызывает UE_LOGF(LogAudioMixer, Display, "Initializing audio mixer using platform API: '%ls'", *AudioMixerPlatform->GetPlatformApi())
1231   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1232     Если (bMuteAudioCVar || FApp::IsAudioMuted())
1234       Вызывает UE_LOGF(LogAudioMixer, Display, "Audio output will be muted. If this not intentional, check for au.MuteAudio cvar or -muteaudio command line.")
1238   Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
1239   Записывает в MonoChannelUpmixMethod значение AudioSettings->MonoChannelUpmixMethod
1240   Записывает в PanningMethod значение AudioSettings->PanningMethod
1243   Записывает в bIsMainAudioMixer значение IsMainAudioDevice()
1245   Вызывает AUDIO_MIXER_CHECK(SampleRate != 0.0f)
1247   Вызывает AudioMixerPlatform->RegisterDeviceChangedListener()
1250   Записывает в PlatformSettings.CallbackBufferFrameSize значение AudioMixerPlatform->GetNumFrames(PlatformSettings.CallbackBufferFrameSize)
1252   Записывает в OpenStreamParams.NumBuffers значение PlatformSettings.NumBuffers
1253   Записывает в OpenStreamParams.NumFrames значение PlatformSettings.CallbackBufferFrameSize
1254   Записывает в OpenStreamParams.OutputDeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
1255   Записывает в OpenStreamParams.SampleRate значение SampleRate
1256   Записывает в OpenStreamParams.AudioMixer значение this
1257   Записывает в OpenStreamParams.MaxSources значение GetMaxSources()
1258   Ветка препроцессора — #if WITH_EDITOR
1260     Объявляет — IAudioEditorModule& AudioEditorModule = FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
1261     Объявляет — TOptional<FAudioEditorDeviceSettings> DeviceSettings = AudioEditorModule.GetAudioEditorDeviceSettings();
1262     Если (DeviceSettings.IsSet())
1264       Записывает в OpenStreamParams.bUseSystemAudioDevice значение DeviceSettings->bUseSystemDevice
1265       Записывает в OpenStreamParams.AudioDeviceId значение DeviceSettings->DeviceId
1270   Объявляет — FString DefaultDeviceName = AudioMixerPlatform->GetDefaultDeviceName();
1273   Если (DefaultDeviceName.IsEmpty() && FAudioDevice::CanUseVRAudioDevice() && IHeadMountedDisplayModule::IsAvailable())
1275     Записывает в DefaultDeviceName значение IHeadMountedDisplayModule::Get().GetAudioOutputDevice()
1278   Объявляет — FString DeviceToOpen = DefaultDeviceName;
1279   Если (!OpenStreamParams.bUseSystemAudioDevice)
1281     Записывает в DeviceToOpen значение OpenStreamParams.AudioDeviceId
1284   Если (!DeviceToOpen.IsEmpty())
1286     Объявляет — uint32 NumOutputDevices = 0;
1287     Вызывает AudioMixerPlatform->GetNumOutputDevices(NumOutputDevices)
1289     Цикл — for (uint32 i = 0; i < NumOutputDevices; ++i)
1291       Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
1292       Вызывает AudioMixerPlatform->GetOutputDeviceInfo(i, DeviceInfo)
1294       Если (DeviceInfo.Name == DeviceToOpen || DeviceInfo.DeviceId == DeviceToOpen)
1296         Записывает в OpenStreamParams.OutputDeviceIndex значение i
1300         Записывает в OpenStreamParams.bRestoreIfRemoved значение true
1301         Выходит из ближайшего цикла или switch — break;
1306   Если (AudioMixerPlatform->OpenAudioStream(OpenStreamParams))
1309     Записывает в PlatformInfo значение AudioMixerPlatform->GetPlatformDeviceInfo()
1310     Вызывает UE_LOGF(LogAudioMixer, Display, "Using Audio Hardware Device %ls", *PlatformInfo.Name)
1313     Вызывает InitializeChannelAzimuthMap(PlatformInfo.NumChannels)
1315     Объявляет — FSourceManagerInitParams SourceManagerInitParams;
1316     Записывает в SourceManagerInitParams.NumSources значение GetMaxSources()
1317     Записывает в SourceManagerInitParams.NumGeneratorSources значение AudioMixerGeneratorSourcesCVar
1319     Записывает в AudioClock значение 0.0
1320     Записывает в AudioClockDelta значение (double)OpenStreamParams.NumFrames / OpenStreamParams.SampleRate
1321     Записывает в AudioClockTimingData.UpdateTime значение 0.0
1323     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1324       Записывает в SubmixesAlivePingTimeSec значение 0.0
1327     Записывает в PluginInitializationParams.NumSources значение SourceManagerInitParams.NumSources
1328     Записывает в PluginInitializationParams.SampleRate значение SampleRate
1329     Записывает в PluginInitializationParams.BufferLength значение OpenStreamParams.NumFrames
1330     Записывает в PluginInitializationParams.AudioDevicePtr значение this
1333     Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
1337     Вызывает SetCurrentSpatializationPlugin(AudioPluginUtilities::GetDesiredSpatializationPluginName())
1339     Если (OcclusionInterface.IsValid())
1341       Вызывает OcclusionInterface->Initialize(PluginInitializationParams)
1344     Если (ReverbPluginInterface.IsValid())
1346       Вызывает ReverbPluginInterface->Initialize(PluginInitializationParams)
1349     Если (SourceDataOverridePluginInterface.IsValid())
1351       Вызывает SourceDataOverridePluginInterface->Initialize(PluginInitializationParams)
1356     Вызывает SourceManager->Init(SourceManagerInitParams)
1359     Вызывает InitSoundSubmixes()
1361     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1362       Объявляет — const int32 NumSamples = PlatformInfo.NumChannels * PlatformSettings.CallbackBufferFrameSize;
1364       Вызывает InitializeMainSubmixTruePeakEnvelopeFollower(PlatformSettings.SampleRate, PlatformInfo.NumChannels, NumSamples)
1365       Вызывает InitializeMainSubmixLKFSAnalyzer(PlatformSettings.SampleRate, PlatformInfo.NumChannels)
1367       Вызывает RegisterSubmixEnvelopeFollowerCVars()
1368       Вызывает RegisterResetMainSubmixAnalyzersCmd()
1371     Вызывает AudioMixerPlatform->PostInitializeHardware()
1374     Записывает в AudioThreadTimingData.StartTime значение FPlatformTime::Seconds()
1375     Записывает в AudioThreadTimingData.AudioThreadTime значение 0.0
1376     Записывает в AudioThreadTimingData.AudioRenderThreadTime значение 0.0
1378     Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("ProjectSettings"), MakeAnalyticsEventAttributeArray( TEXT("SampleRate"), PlatformSettings.SampleRate, TEXT("BufferSize"), PlatformSettings.CallbackBufferFrameSize, TEXT("NumBuffers"), PlatformSettings.NumBuffers, TEXT("NumSources"), PlatformSettings.MaxChannels, TEXT("NumOutputChannels"), PlatformInfo.NumChannels))
1386     Возвращает AudioMixerPlatform->StartAudioStream()
1389 Иначе
1389   Если (AudioMixerPlatform)
1391     Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to initialize audio mixer for platform API: '%ls'", *AudioMixerPlatform->GetPlatformApi())
1394 Возвращает false
```

<a id="sym-1179958"></a>

## Audio::FMixerDevice::FadeIn

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1397 · function

```
void Audio::FMixerDevice::FadeIn()
```

Передаёт управление AudioMixerPlatform->FadeIn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1397–1400

```
1399 Вызывает AudioMixerPlatform->FadeIn()
```

<a id="sym-1179959"></a>

## Audio::FMixerDevice::FadeOut

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1402 · function

```
void Audio::FMixerDevice::FadeOut()
```

AST с фрагментами · строки 1402–1411

```
1405 Ветка препроцессора — #if WITH_EDITOR
1406   Если (!IsMainAudioDevice())
1406     Операция — 
1409 Вызывает AudioMixerPlatform->FadeOut()
```

<a id="sym-1179960"></a>

## Audio::FMixerDevice::TeardownHardware

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1413 · function

```
void Audio::FMixerDevice::TeardownHardware()
```

AST · строки 1413–1458

```
1415 Вызывает ensure(IsInGameThread())
1417 Если (IsInitialized())
1419   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1420     Вызывает UnregisterSubmixEnvelopeFollowerCVars()
1421     Вызывает UnregisterResetMainSubmixAnalyzersCmd()
1424   Цикл — for (TObjectIterator<USoundSubmix> It; It; ++It)
1426     Вызывает UnregisterSoundSubmix(*It, true)
1432 Ветка препроцессора — #if WITH_EDITOR
1433   Цикл — for (TObjectIterator<USoundEffectPreset> It; It; ++It)
1435     Объявляет — USoundEffectPreset* SoundEffectPreset = *It;
1436     Вызывает SoundEffectPreset->Init()
1440 Если (AudioMixerPlatform)
1442   Вызывает SourceManager->Update()
1444   Вызывает AudioMixerPlatform->UnregisterDeviceChangedListener()
1445   Вызывает AudioMixerPlatform->StopAudioStream()
1446   Вызывает AudioMixerPlatform->CloseAudioStream()
1447   Вызывает AudioMixerPlatform->TeardownHardware()
1450 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1451   Вызывает MainSubmixTruePeakEnvelopeFollower.Reset()
1452   Вызывает MainSubmixLKFSAnalyzer.Reset()
1456 Вызывает RequiredSubmixInstances.Reset()
1457 Вызывает Submixes.Reset()
```

<a id="sym-1179961"></a>

## Audio::FMixerDevice::UpdateHardwareTiming

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1460 · function

```
void Audio::FMixerDevice::UpdateHardwareTiming()
```

AST · строки 1460–1466

```
1464 Объявляет — const double AudioThreadJitterDelta = AudioClockDelta;
1465 Записывает в AudioThreadTimingData.AudioThreadTime значение FPlatformTime::Seconds() - AudioThreadTimingData.StartTime + AudioThreadJitterDelta
```

<a id="sym-1179962"></a>

## Audio::FMixerDevice::UpdateGameThread

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1468 · function

```
void Audio::FMixerDevice::UpdateGameThread()
```

AST · строки 1468–1474

```
1470 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1473 Вызывает PumpGameThreadCommandQueue()
```

<a id="sym-1179963"></a>

## Audio::FMixerDevice::UpdateHardware

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1476 · function

```
void Audio::FMixerDevice::UpdateHardware()
```

AST · строки 1476–1594

```
1478 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1481 Ветка препроцессора — #if WITH_EDITOR
1483   Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
1484   Записывает в PanningMethod значение AudioSettings->PanningMethod
1488 Вызывает SourceManager->Update()
1490 Если (SourceManager->CheckAndResetHardwareCallbackStallFlag())
1493   Вызывает AudioMixerPlatform->RequestDeviceSwap(TEXT(""), /* force */true, TEXT("FMixerDevice::UpdateHardware(). Force device swap because hardware has stalled."))
1496 Вызывает AudioMixerPlatform->OnHardwareUpdate()
1501 Если (AudioMixerPlatform->CheckAudioDeviceChange())
1503   Объявляет — FScopedDeviceSwapLock Lock(AudioMixerPlatform);
1506   Записывает в PlatformInfo значение AudioMixerPlatform->GetPlatformDeviceInfo()
1509   Вызывает InitializeChannelAzimuthMap(PlatformInfo.NumChannels)
1512   Вызывает SourceManager->UpdateDeviceChannelCount(PlatformInfo.NumChannels)
1517   Вызывает ResetAudioRenderingThreadId()
1526   Объявляет — std::atomic<int32> CurrentAudioPlatformThreadId = AudioPlatformThreadId.load();
1531   Вызывает FlushAudioRenderingCommands(true /* bPumpSynchronously */, true /* bRenderThreadStopped */)
1533   Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
1535     Вызывает AudioDeviceNotifSubsystem->OnDeviceSwitched(PlatformInfo.DeviceId)
1539   Вызывает UE_CLOGF(CurrentAudioPlatformThreadId != AudioPlatformThreadId, LogAudioMixer, Error, "Platform audio thread id changed while flushing render commands. Expected %d, found %d. May result in corrupt internal audio source state.", CurrentAudioPlatformThreadId.load(), AudioPlatformThreadId.load())
1542   Вызывает AudioMixerPlatform->ResumePlaybackOnNewDevice()
1546 Если (IsInitialized())
1549   Объявляет — TArray<float> SubmixEnvelopeData;
1550   Перебор — for (USoundSubmix* SoundSubmix : DelegateBoundSubmixes)
1552     Если (SoundSubmix)
1555       Объявляет — Audio::FMixerSubmixWeakPtr SubmixPtr = GetSubmixInstance(SoundSubmix);
1556       Если (SubmixPtr.IsValid())
1558         Вызывает FAudioThread::RunCommandOnGameThread([this, SubmixPtr]() { Audio::FMixerSubmixPtr ThisSubmixPtr = SubmixPtr.Pin(); if (ThisSubmixPtr.IsValid()) { ThisSubmixPtr->BroadcastDelegates(); } })
1571   Объявляет — const float CurrentPrimaryVolume = GetPrimaryVolume();
1572   Если (!FMath::IsNearlyEqual(PreviousPrimaryVolume, CurrentPrimaryVolume))
1574     Записывает в PreviousPrimaryVolume значение CurrentPrimaryVolume
1575     Объявляет — bool IsMuted = FMath::IsNearlyZero(CurrentPrimaryVolume);
1577     Цикл — for (TObjectIterator<USoundSubmix> It; It; ++It)
1579       Если (It->bMuteWhenBackgrounded)
1581         Объявляет — FMixerSubmixPtr SubmixInstance = GetSubmixInstance(*It).Pin();
1582         Если (SubmixInstance.IsValid())
1584           Вызывает SubmixInstance->SetBackgroundMuted(IsMuted)
1591 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1592   Вызывает UpdateSubmixDebugVolumes()
```

<a id="sym-1179964"></a>

## Audio::FMixerDevice::UpdateHardware::__anonf81f1fe01802

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1559 · function

```
Audio::FMixerDevice::UpdateHardware::__anonf81f1fe01802()
```

Лямбда AST · строки 1559–1565

```
1558 Захват лямбды — [this, SubmixPtr]
1560 Объявляет — Audio::FMixerSubmixPtr ThisSubmixPtr = SubmixPtr.Pin();
1561 Если (ThisSubmixPtr.IsValid())
1563   Вызывает ThisSubmixPtr->BroadcastDelegates()
```

<a id="sym-1179965"></a>

## Audio::FMixerDevice::GetAudioTime

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1596 · function

```
double Audio::FMixerDevice::GetAudioTime() const
```

AST · строки 1596–1599

```
1598 Возвращает AudioClock
```

<a id="sym-1179966"></a>

## Audio::FMixerDevice::GetInterpolatedAudioClock

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1601 · function

```
double Audio::FMixerDevice::GetInterpolatedAudioClock() const
```

Возвращает результат AudioClockTimingData.GetInterpolatedAudioClock с аргументами AudioClock, AudioClockDelta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1601–1604

```
1603 Возвращает AudioClockTimingData.GetInterpolatedAudioClock(AudioClock, AudioClockDelta)
```

<a id="sym-1179967"></a>

## Audio::FMixerDevice::CreateEffectsManager

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1606 · function

```
FAudioEffectsManager * Audio::FMixerDevice::CreateEffectsManager()
```

AST · строки 1606–1609

```
1608 Возвращает new FAudioMixerEffectsManager(this)
```

<a id="sym-1179968"></a>

## Audio::FMixerDevice::CreateSoundSource

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1611 · function

```
FSoundSource * Audio::FMixerDevice::CreateSoundSource()
```

AST · строки 1611–1614

```
1613 Возвращает new FMixerSource(this)
```

<a id="sym-1179969"></a>

## Audio::FMixerDevice::HasCompressedAudioInfoClass

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1616 · function

```
bool Audio::FMixerDevice::HasCompressedAudioInfoClass(USoundWave * InSoundWave)
```

AST · строки 1616–1622

```
1618 Вызывает check(InSoundWave)
1619 Вызывает check(AudioMixerPlatform)
1621 Возвращает true
```

<a id="sym-1179970"></a>

## Audio::FMixerDevice::ValidateAPICall

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1624 · function

```
bool Audio::FMixerDevice::ValidateAPICall(const TCHAR * Function,uint32 ErrorCode)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1624–1627

```
1626 Возвращает false
```

<a id="sym-1179971"></a>

## Audio::FMixerDevice::Exec

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1630 · function

```
bool Audio::FMixerDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1630–1638

```
1632 Если (FAudioDevice::Exec(InWorld, Cmd, Ar))
1634   Возвращает true
1637 Возвращает false
```

<a id="sym-1179972"></a>

## Audio::FMixerDevice::CountBytes

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1641 · function

```
void Audio::FMixerDevice::CountBytes(FArchive & InArchive)
```

Передаёт управление FAudioDevice::CountBytes с аргументами InArchive. Сам вызов записан как отдельная инструкция.

AST · строки 1641–1644

```
1643 Вызывает FAudioDevice::CountBytes(InArchive)
```

<a id="sym-1179973"></a>

## Audio::FMixerDevice::IsExernalBackgroundSoundActive

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1646 · function

```
bool Audio::FMixerDevice::IsExernalBackgroundSoundActive()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1646–1649

```
1648 Возвращает false
```

<a id="sym-1179974"></a>

## Audio::FMixerDevice::ResumeContext

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1651 · function

```
void Audio::FMixerDevice::ResumeContext()
```

Передаёт управление AudioMixerPlatform->ResumeContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1651–1654

```
1653 Вызывает AudioMixerPlatform->ResumeContext()
```

<a id="sym-1179975"></a>

## Audio::FMixerDevice::SuspendContext

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1656 · function

```
void Audio::FMixerDevice::SuspendContext()
```

Передаёт управление AudioMixerPlatform->SuspendContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает AudioMixerPlatform->SuspendContext()
```

<a id="sym-1179976"></a>

## Audio::FMixerDevice::EnableDebugAudioOutput

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1661 · function

```
void Audio::FMixerDevice::EnableDebugAudioOutput()
```

Выполняет присваивание bDebugOutputEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1661–1664

```
1663 Записывает в bDebugOutputEnabled значение true
```

<a id="sym-1179977"></a>

## Audio::FMixerDevice::OnProcessAudioStream

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1666 · function

```
bool Audio::FMixerDevice::OnProcessAudioStream(FAlignedFloatBuffer & Output)
```

AST · строки 1666–1789

```
1668 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1671 Вызывает ResetAudioRenderingThreadId()
1680 Объявляет — std::atomic<int32> CurrentAudioPlatformThreadId = AudioPlatformThreadId.load();
1683 Записывает в AudioThreadTimingData.AudioRenderThreadTime значение FPlatformTime::Seconds() - AudioThreadTimingData.StartTime
1686 Объявляет — FAudioDeviceRenderInfo RenderInfo;
1687 Записывает в RenderInfo.NumFrames значение SourceManager->GetNumOutputFrames()
1688 Вызывает NotifyAudioDevicePreRender(RenderInfo)
1691 Вызывает PumpCommandQueue()
1694 Вызывает QuantizedEventClockManager.Update(SourceManager->GetNumOutputFrames())
1697 Вызывает SourceManager->ComputeNextBlockOfSamples()
1699 Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
1701 Вызывает CSV_SCOPED_TIMING_STAT(Audio, Submixes)
1702 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixes)
1704 Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
1705 Если (MainSubmixPtr.IsValid())
1708   Вызывает MainSubmixPtr->ProcessAudio(Output)
1710   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1712     Если ((bMuteAudioCVar || FApp::IsAudioMuted()))
1714       Вызывает FMemory::Memzero((void*)Output.GetData(), sizeof(float) * Output.Num())
1721 Вызывает SourceManager->UpdateSourceState()
1724 Вызывает CSV_SCOPED_TIMING_STAT(Audio, EndpointSubmixes)
1725 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerEndpointSubmixes)
1727 Объявляет — FScopeLock ScopeLock(&EndpointSubmixesMutationLock);
1728 Если (EnableAudibleDefaultEndpointSubmixesCVar !=0 )
1730   Перебор — for (const FMixerSubmixPtr& Submix : DefaultEndpointSubmixes)
1735     Вызывает ensure(Submix->IsDefaultEndpointSubmix())
1739     Вызывает Submix->ProcessAudio(Output)
1743 Перебор — for (FMixerSubmixPtr& Submix : ExternalEndpointSubmixes)
1748   Вызывает ensure(Submix->IsExternalEndpointSubmix())
1750   Вызывает Submix->ProcessAudioAndSendToEndpoint()
1755 Вызывает SourceManager->ClearStoppingSounds()
1758 Если (bDebugOutputEnabled || DebugGeneratorEnableCVar > 0)
1760   Если (DebugGeneratorEnableCVar < 2)
1762     Вызывает SineOscTest(Output)
1764   Иначе
1766     Вызывает WhiteNoiseTest(Output)
1771 Вызывает UpdateAudioClock()
1773 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1774   Вызывает UpdateAndSendMainSubmixTruePeakMaxValueMessage(Output)
1775   Вызывает UpdateAndSendMainSubmixLKFSValuesMessage(Output)
1777   Вызывает UpdateSubmixesAlivePingTime()
1778   Вызывает SendSubmixesSendLevelTraceMessages()
1782 Вызывает NotifyAudioDevicePostRender(RenderInfo)
1785 Вызывает UE_CLOGF(CurrentAudioPlatformThreadId != AudioPlatformThreadId, LogAudioMixer, Error, "Platform audio thread id changed while flushing render commands. Expected %d, found %d. May result in corrupt internal audio source state.", CurrentAudioPlatformThreadId.load(), AudioPlatformThreadId.load())
1788 Возвращает true
```

<a id="sym-1179978"></a>

## Audio::FMixerDevice::UpdateAudioClock

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1791 · function

```
void Audio::FMixerDevice::UpdateAudioClock()
```

AST · строки 1791–1795

```
1793 Обновляет AudioClock операцией += с AudioClockDelta
1794 Записывает в AudioClockTimingData.UpdateTime значение FPlatformTime::Seconds()
```

<a id="sym-1179979"></a>

## Audio::FMixerDevice::OnAudioStreamShutdown

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1797 · function

```
void Audio::FMixerDevice::OnAudioStreamShutdown()
```

AST · строки 1797–1806

```
1801 Вызывает SourceManager->PumpCommandQueue()
1802 Вызывает SourceManager->PumpCommandQueue()
1805 Вызывает SourceManager->UpdatePendingReleaseData(true)
```

<a id="sym-1179980"></a>

## Audio::FMixerDevice::LoadRequiredSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1808 · function

```
void Audio::FMixerDevice::LoadRequiredSubmix(ERequiredSubmixes InType,const FString & InDefaultName,bool bInDefaultMuteWhenBackgrounded,FSoftObjectPath & InObjectPath)
```

AST · строки 1808–1901

```
1810 Вызывает check(IsInGameThread())
1812 Объявляет — const int32 RequiredSubmixCount = static_cast<int32>(ERequiredSubmixes::Count);
1813 Если (RequiredSubmixes.Num() < RequiredSubmixCount)
1815   Вызывает RequiredSubmixes.AddZeroed(RequiredSubmixCount - RequiredSubmixes.Num())
1818 Если (RequiredSubmixInstances.Num() < RequiredSubmixCount)
1820   Вызывает RequiredSubmixInstances.AddZeroed(RequiredSubmixCount - RequiredSubmixInstances.Num())
1823 Объявляет — const int32 TypeIndex = static_cast<int32>(InType);
1824 Если (USoundSubmix* OldSubmix = RequiredSubmixes[TypeIndex])
1827   Если (!InObjectPath.IsValid())
1829     Завершает вызов без значения
1833   Если (InObjectPath.GetAssetPathString() == OldSubmix->GetPathName())
1835     Завершает вызов без значения
1837   Вызывает OldSubmix->RemoveFromRoot()
1838   Объявляет — FMixerSubmixPtr OldSubmixPtr = RequiredSubmixInstances[TypeIndex];
1839   Если (OldSubmixPtr.IsValid())
1841     Объявляет — FMixerSubmixPtr ParentSubmixPtr = RequiredSubmixInstances[TypeIndex]->GetParentSubmix().Pin();
1842     Если (ParentSubmixPtr.IsValid())
1844       Вызывает ParentSubmixPtr->RemoveChildSubmix(RequiredSubmixInstances[TypeIndex])
1850 Объявляет — USoundSubmix* NewSubmix = Cast<USoundSubmix>(InObjectPath.TryLoad());
1853 Если (!NewSubmix)
1855   Объявляет — static const FString EngineSubmixDir = "/Engine/EngineSounds/Submixes";
1857   Записывает в InObjectPath значение FString::Printf(TEXT("%s/%s.%s"), *EngineSubmixDir, *InDefaultName, *InDefaultName)
1858   Записывает в NewSubmix значение Cast<USoundSubmix>(InObjectPath.TryLoad())
1859   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix unset or invalid in 'AudioSettings': Using engine asset '%ls'", *InObjectPath.GetAssetPathString())
1864 Если (!NewSubmix)
1866   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to load submix from engine asset path '%ls'. Creating '%ls' as a stub.", *InObjectPath.GetAssetPathString(), *InDefaultName)
1870   Записывает в NewSubmix значение NewObject<USoundSubmix>(USoundSubmix::StaticClass(), *InDefaultName)
1872   Записывает в NewSubmix->bMuteWhenBackgrounded значение bInDefaultMuteWhenBackgrounded
1875 Вызывает check(NewSubmix)
1876 Вызывает NewSubmix->AddToRoot()
1881 Объявляет — FMixerSubmixPtr NewMixerSubmix = GetRequiredSubmixInstance(NewSubmix);
1882 Если (!NewMixerSubmix.IsValid())
1884   Вызывает UE_LOGF(LogAudioMixer, Display, "Creating Master Submix '%ls'", *NewSubmix->GetName())
1885   Записывает в NewMixerSubmix значение MakeShared<FMixerSubmix, ESPMode::ThreadSafe>(this)
1890 Если (Submixes.Remove(NewSubmix->GetUniqueID()) > 0)
1892   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix '%ls' has been promoted to master array.", *NewSubmix->GetName())
1896 Записывает в RequiredSubmixes[TypeIndex] значение NewSubmix
1897 Записывает в RequiredSubmixInstances[TypeIndex] значение NewMixerSubmix
1900 Вызывает NewMixerSubmix->Init(NewSubmix, false /* bAllowReInit */)
```

<a id="sym-1179981"></a>

## Audio::FMixerDevice::LoadPluginSoundSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1903 · function

```
void Audio::FMixerDevice::LoadPluginSoundSubmixes()
```

AST · строки 1903–1950

```
1905 Вызывает check(IsInGameThread())
1907 Если (IsReverbPluginEnabled() && ReverbPluginInterface)
1909   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
1910   Объявляет — USoundSubmix* ReverbPluginSubmix = ReverbPluginInterface->LoadSubmix();
1911   Вызывает check(ReverbPluginSubmix)
1914   Если (!GRemoveSubmixesFromRoot)
1916     Вызывает ReverbPluginSubmix->AddToRoot()
1919   Вызывает LoadSoundSubmix(*ReverbPluginSubmix)
1920   Вызывает InitSoundfieldAndEndpointDataForSubmix(*ReverbPluginSubmix, GetSubmixInstance(ReverbPluginSubmix).Pin(), false)
1923   Объявляет — FSoundEffectSubmixPtr ReverbPluginEffectSubmix = ReverbPluginInterface->GetEffectSubmix();
1926   Если (ReverbPluginEffectSubmix.IsValid())
1928     Если (USoundEffectPreset* Preset = ReverbPluginEffectSubmix->GetPreset())
1930       Объявляет — FMixerSubmixPtr ReverbPluginMixerSubmixPtr = GetSubmixInstance(ReverbPluginSubmix).Pin();
1931       Вызывает check(ReverbPluginMixerSubmixPtr.IsValid())
1933       Объявляет — const TWeakObjectPtr<USoundSubmix> ReverbPluginSubmixPtr = ReverbPluginSubmix;
1934       Объявляет — FMixerSubmixWeakPtr ReverbPluginMixerSubmixWeakPtr = ReverbPluginMixerSubmixPtr;
1935       Вызывает AudioRenderThreadCommand([ReverbPluginMixerSubmixWeakPtr, ReverbPluginSubmixPtr, ReverbPluginEffectSubmix]() { FMixerSubmixPtr PluginSubmixPtr = ReverbPluginMixerSubmixWeakPtr.Pin(); if (PluginSubmixPtr.IsValid() && ReverbPluginSubmixPtr.IsValid()) { PluginSubmixPtr->ReplaceSoundEffectSubmix(0, ReverbPluginEffectSubmix); } })
1945   Иначе
1947     Вызывает UE_LOGF(LogAudioMixer, Error, "Reverb plugin failed to provide valid effect submix.  Plugin audio processing disabled.")
```

<a id="sym-1179982"></a>

## Audio::FMixerDevice::LoadPluginSoundSubmixes::__anonf81f1fe01902

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1936 · function

```
Audio::FMixerDevice::LoadPluginSoundSubmixes::__anonf81f1fe01902()
```

Лямбда AST · строки 1936–1942

```
1935 Захват лямбды — [ReverbPluginMixerSubmixWeakPtr, ReverbPluginSubmixPtr, ReverbPluginEffectSubmix]
1937 Объявляет — FMixerSubmixPtr PluginSubmixPtr = ReverbPluginMixerSubmixWeakPtr.Pin();
1938 Если (PluginSubmixPtr.IsValid() && ReverbPluginSubmixPtr.IsValid())
1940   Вызывает PluginSubmixPtr->ReplaceSoundEffectSubmix(0, ReverbPluginEffectSubmix)
```

<a id="sym-1179983"></a>

## Audio::GetRequiredSubmixName

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1952 · function

```
FString Audio::GetRequiredSubmixName(const ERequiredSubmixes InRequiredSubmix)
```

AST · строки 1952–1965

```
1954 Выбор ветви — switch (InRequiredSubmix)
1956   Ветка ERequiredSubmixes::Main
1956     Возвращает TEXT("MasterSubmixDefault")
1957   Ветка ERequiredSubmixes::BaseDefault
1957     Возвращает TEXT("BaseDefault")
1958   Ветка ERequiredSubmixes::Reverb
1958     Возвращает TEXT("MasterReverbSubmixDefault")
1959   Ветка ERequiredSubmixes::EQ
1959     Возвращает TEXT("MasterEQSubmixDefault")
1960   Ветка ERequiredSubmixes::Count
1960     Выходит из ближайшего цикла или switch — break;
1963 Вызывает UE_LOGF(LogAudioMixer, Warning, "Unsupported submix name for provided ERequiredSubmix")
1964 Возвращает ""
```

<a id="sym-1179984"></a>

## Audio::FMixerDevice::InitSoundSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 1967 · function

```
void Audio::FMixerDevice::InitSoundSubmixes()
```

AST · строки 1967–2065

```
1969 Если (IsInGameThread())
1971   Записывает в bSubmixRegistrationDisabled значение true
1973   Объявляет — UAudioSettings* AudioSettings = GetMutableDefault<UAudioSettings>();
1974   Вызывает check(AudioSettings)
1976   Если (RequiredSubmixes.Num() > 0)
1978     Вызывает UE_LOGF(LogAudioMixer, Display, "Re-initializing Sound Submixes...")
1980   Иначе
1982     Вызывает UE_LOGF(LogAudioMixer, Display, "Initializing Sound Submixes...")
1986   Вызывает LoadRequiredSubmix(ERequiredSubmixes::Main, GetRequiredSubmixName(ERequiredSubmixes::Main), false /* DefaultMuteWhenBackgrounded */, AudioSettings->MasterSubmix)
1988   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1989     Вызывает SendMainSubmixLoadedMessage()
1993   Если (AudioSettings->BaseDefaultSubmix.IsValid())
1995     Вызывает LoadRequiredSubmix(ERequiredSubmixes::BaseDefault, GetRequiredSubmixName(ERequiredSubmixes::BaseDefault), false /* DefaultMuteWhenBackgrounded */, AudioSettings->BaseDefaultSubmix)
1998   Вызывает LoadRequiredSubmix(ERequiredSubmixes::Reverb, GetRequiredSubmixName(ERequiredSubmixes::Reverb), true /* DefaultMuteWhenBackgrounded */, AudioSettings->ReverbSubmix)
2000   Если (!DisableSubmixEffectEQCvar)
2002     Вызывает LoadRequiredSubmix(ERequiredSubmixes::EQ, GetRequiredSubmixName(ERequiredSubmixes::EQ), false /* DefaultMuteWhenBackgrounded */, AudioSettings->EQSubmix)
2005   Вызывает LoadPluginSoundSubmixes()
2007   Цикл — for (TObjectIterator<USoundSubmixBase> It; It; ++It)
2009     Объявляет — USoundSubmixBase* SubmixToLoad = *It;
2010     Вызывает check(SubmixToLoad)
2012     Если (!IsRequiredSubmixType(SubmixToLoad) && !SubmixToLoad->IsDynamic( true /* bIncludeAncestors */) )
2014       Вызывает LoadSoundSubmix(*SubmixToLoad)
2015       Вызывает InitSoundfieldAndEndpointDataForSubmix(*SubmixToLoad, GetSubmixInstance(SubmixToLoad).Pin(), false)
2018   Записывает в bSubmixRegistrationDisabled значение false
2021 Если (!IsInAudioThread())
2023   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.InitSoundSubmixes"), STAT_InitSoundSubmixes, STATGROUP_AudioThreadCommands)
2025   Вызывает FAudioThread::RunCommandOnAudioThread([this]() { CSV_SCOPED_TIMING_STAT(Audio, InitSubmix); InitSoundSubmixes(); }, GET_STATID(STAT_InitSoundSubmixes))
2030   Завершает вызов без значения
2033 Цикл — for (int32 i = 0; i < static_cast<int32>(ERequiredSubmixes::Count); ++i)
2035   Если (DisableSubmixEffectEQCvar && i == static_cast<int32>(ERequiredSubmixes::EQ))
2037     Переходит к следующей итерации — continue;
2040   Объявляет — USoundSubmixBase* SoundSubmix = RequiredSubmixes[i];
2041   Если (SoundSubmix && SoundSubmix != RequiredSubmixes[static_cast<int32>(ERequiredSubmixes::Main)])
2043     Объявляет — FMixerSubmixPtr& MainSubmixInstance = RequiredSubmixInstances[i];
2045     Вызывает RebuildSubmixLinks(*SoundSubmix, MainSubmixInstance)
2049 Цикл — for (TObjectIterator<const USoundSubmixBase> It; It; ++It)
2051   Если (const USoundSubmixBase* SubmixBase = *It)
2053     Если (IsRequiredSubmixType(SubmixBase))
2055       Переходит к следующей итерации — continue;
2058     Объявляет — FMixerSubmixPtr SubmixPtr = Submixes.FindRef(SubmixBase->GetUniqueID());
2059     Если (SubmixPtr.IsValid())
2061       Вызывает RebuildSubmixLinks(*SubmixBase, SubmixPtr)
```

<a id="sym-1179985"></a>

## Audio::FMixerDevice::InitSoundSubmixes::__anonf81f1fe01a02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2026 · function

```
Audio::FMixerDevice::InitSoundSubmixes::__anonf81f1fe01a02()
```

Лямбда AST · строки 2026–2029

```
2025 Захват лямбды — [this]
2027 Вызывает CSV_SCOPED_TIMING_STAT(Audio, InitSubmix)
2028 Вызывает InitSoundSubmixes()
```

<a id="sym-1179986"></a>

## Audio::FMixerDevice::RebuildSubmixLinks

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2067 · function

```
void Audio::FMixerDevice::RebuildSubmixLinks(const USoundSubmixBase & SoundSubmix,FMixerSubmixPtr & SubmixInstance)
```

AST · строки 2067–2096

```
2070 Объявляет — FMixerSubmixPtr ParentSubmixInstance;
2071 Если (const USoundSubmixWithParentBase* SubmixWithParent = Cast<const USoundSubmixWithParentBase>(&SoundSubmix))
2073   Если (TObjectPtr<USoundSubmixBase> Parent = SubmixWithParent->GetParent(DeviceID); Parent)
2075     Записывает в ParentSubmixInstance значение GetSubmixInstance(Parent).Pin()
2077   Иначе
2077     Если (!SubmixWithParent->IsDynamic( true /*bIncludeAncestors*/ ))
2080       Если (SubmixInstance == RequiredSubmixInstances[static_cast<int32>(ERequiredSubmixes::BaseDefault)])
2082         Записывает в ParentSubmixInstance значение GetMasterSubmix().Pin()
2084       Иначе
2086         Записывает в ParentSubmixInstance значение GetBaseDefaultSubmix().Pin()
2091 Если (ParentSubmixInstance.IsValid())
2093   Вызывает SubmixInstance->SetParentSubmix(ParentSubmixInstance)
2094   Вызывает ParentSubmixInstance->AddChildSubmix(SubmixInstance)
```

<a id="sym-1179987"></a>

## Audio::FMixerDevice::GetPlatformSettings

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2098 · function

```
FAudioPlatformSettings Audio::FMixerDevice::GetPlatformSettings() const
```

AST · строки 2098–2118

```
2100 Объявляет — FAudioPlatformSettings Settings;
2103 Если (AudioMixerPlatform)
2105   Записывает в Settings значение AudioMixerPlatform->GetPlatformSettings()
2107   Объявляет — const int32 DefaultMaxChannels = GetDefault<UAudioSettings>()->GetHighestMaxChannels();
2108   Вызывает UE_LOGF(LogAudioMixer, Display, "Audio Mixer Platform Settings:")
2109   Вызывает UE_LOGF(LogAudioMixer, Display, "	Sample Rate:						  %d", Settings.SampleRate)
2110   Вызывает UE_LOGF(LogAudioMixer, Display, "	Callback Buffer Frame Size Requested: %d", Settings.CallbackBufferFrameSize)
2111   Вызывает UE_LOGF(LogAudioMixer, Display, "	Callback Buffer Frame Size To Use:	  %d", AudioMixerPlatform->GetNumFrames(Settings.CallbackBufferFrameSize))
2112   Вызывает UE_LOGF(LogAudioMixer, Display, "	Number of buffers to queue:			  %d", Settings.NumBuffers)
2113   Вызывает UE_LOGF(LogAudioMixer, Display, "	Max Channels (voices):				  %d", (Settings.MaxChannels > 0) ? Settings.MaxChannels : DefaultMaxChannels)
2114   Вызывает UE_LOGF(LogAudioMixer, Display, "	Number of Async Source Workers:		  %d", Settings.NumSourceWorkers)
2117 Возвращает Settings
```

<a id="sym-1179988"></a>

## Audio::FMixerDevice::GetMasterSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2120 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterSubmix()
```

Возвращает результат GetMainSubmix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2120–2123

```
2122 Возвращает GetMainSubmix()
```

<a id="sym-1179989"></a>

## Audio::FMixerDevice::GetMainSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2125 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMainSubmix()
```

AST · строки 2125–2128

```
2127 Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]
```

<a id="sym-1179990"></a>

## Audio::FMixerDevice::GetBaseDefaultSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2130 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetBaseDefaultSubmix()
```

AST · строки 2130–2137

```
2132 Если (RequiredSubmixInstances[(int32)ERequiredSubmixes::BaseDefault].IsValid())
2134   Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::BaseDefault]
2136 Возвращает GetMasterSubmix()
```

<a id="sym-1179991"></a>

## Audio::FMixerDevice::GetReverbSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2139 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetReverbSubmix()
```

AST · строки 2139–2142

```
2141 Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::Reverb]
```

<a id="sym-1179992"></a>

## Audio::FMixerDevice::GetEQSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2144 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetEQSubmix()
```

AST · строки 2144–2147

```
2146 Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::EQ]
```

<a id="sym-1179993"></a>

## Audio::FMixerDevice::GetMasterReverbSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2149 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterReverbSubmix()
```

AST · строки 2149–2152

```
2151 Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::Reverb]
```

<a id="sym-1179994"></a>

## Audio::FMixerDevice::GetMasterEQSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2154 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterEQSubmix()
```

AST · строки 2154–2157

```
2156 Возвращает RequiredSubmixInstances[(int32)ERequiredSubmixes::EQ]
```

<a id="sym-1179995"></a>

## Audio::FMixerDevice::AddMainSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2159 · function

```
void Audio::FMixerDevice::AddMainSubmixEffect(FSoundEffectSubmixPtr SoundEffectSubmix)
```

AST · строки 2159–2165

```
2161 Вызывает AudioRenderThreadCommand([this, SoundEffectSubmix]() { RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->AddSoundEffectSubmix(SoundEffectSubmix); })
```

<a id="sym-1179996"></a>

## Audio::FMixerDevice::AddMainSubmixEffect::__anonf81f1fe01b02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2162 · function

```
Audio::FMixerDevice::AddMainSubmixEffect::__anonf81f1fe01b02()
```

Лямбда AST · строки 2162–2164

```
2161 Захват лямбды — [this, SoundEffectSubmix]
2163 Вызывает RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->AddSoundEffectSubmix(SoundEffectSubmix)
```

<a id="sym-1179997"></a>

## Audio::FMixerDevice::AddMasterSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2167 · function

```
void Audio::FMixerDevice::AddMasterSubmixEffect(FSoundEffectSubmixPtr SoundEffectSubmix)
```

Передаёт управление AddMainSubmixEffect с аргументами SoundEffectSubmix. Сам вызов записан как отдельная инструкция.

AST · строки 2167–2170

```
2169 Вызывает AddMainSubmixEffect(SoundEffectSubmix)
```

<a id="sym-1179998"></a>

## Audio::FMixerDevice::RemoveMainSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2172 · function

```
void Audio::FMixerDevice::RemoveMainSubmixEffect(uint32 SubmixEffectId)
```

AST · строки 2172–2178

```
2174 Вызывает AudioRenderThreadCommand([this, SubmixEffectId]() { RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->RemoveSoundEffectSubmix(SubmixEffectId); })
```

<a id="sym-1179999"></a>

## Audio::FMixerDevice::RemoveMainSubmixEffect::__anonf81f1fe01c02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2175 · function

```
Audio::FMixerDevice::RemoveMainSubmixEffect::__anonf81f1fe01c02()
```

Лямбда AST · строки 2175–2177

```
2174 Захват лямбды — [this, SubmixEffectId]
2176 Вызывает RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->RemoveSoundEffectSubmix(SubmixEffectId)
```

<a id="sym-1180000"></a>

## Audio::FMixerDevice::RemoveMasterSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2180 · function

```
void Audio::FMixerDevice::RemoveMasterSubmixEffect(uint32 SubmixEffectId)
```

Передаёт управление RemoveMainSubmixEffect с аргументами SubmixEffectId. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2183

```
2182 Вызывает RemoveMainSubmixEffect(SubmixEffectId)
```

