# Записи 593001–594000

[По модулям](README.md) · [Предыдущий том](symbols-0593.md) · [Следующий том](symbols-0595.md)

<a id="sym-593001"></a>

## UAudioCapture::OpenDefaultAudioStream::__anon6f44f2340102

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 27 · function

```
UAudioCapture::OpenDefaultAudioStream::__anon6f44f2340102(const void* AudioData, int32 NumFrames, int32 InNumChannels, int32 InSampleRate, double StreamTime, bool bOverFlow)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this]
28 Вызывает OnGeneratedAudio((const float*)AudioData, NumFrames * InNumChannels)
```

<a id="sym-593002"></a>

## UAudioCapture::GetAudioCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 47 · function

```
bool UAudioCapture::GetAudioCaptureDeviceInfo(FAudioCaptureDeviceInfo & OutInfo)
```

AST · строки 47–58

```
49 Объявляет — Audio::FCaptureDeviceInfo Info;
50 Если (AudioCapture.GetCaptureDeviceInfo(Info))
52   Записывает в OutInfo.DeviceName значение FName(*Info.DeviceName)
53   Записывает в OutInfo.NumInputChannels значение Info.InputChannels
54   Записывает в OutInfo.SampleRate значение Info.PreferredSampleRate
55   Возвращает true
57 Возвращает false
```

<a id="sym-593003"></a>

## UAudioCapture::StartCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 60 · function

```
void UAudioCapture::StartCapturingAudio()
```

AST · строки 60–66

```
62 Если (AudioCapture.IsStreamOpen())
64   Вызывает AudioCapture.StartStream()
```

<a id="sym-593004"></a>

## UAudioCapture::StopCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 68 · function

```
void UAudioCapture::StopCapturingAudio()
```

AST · строки 68–75

```
70 Если (AudioCapture.IsStreamOpen())
72   Вызывает AudioCapture.StopStream()
```

<a id="sym-593005"></a>

## UAudioCapture::IsCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 77 · function

```
bool UAudioCapture::IsCapturingAudio()
```

Возвращает результат AudioCapture.IsCapturing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AudioCapture.IsCapturing()
```

<a id="sym-593006"></a>

## UAudioCaptureFunctionLibrary::CreateAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 82 · function

```
UAudioCapture * UAudioCaptureFunctionLibrary::CreateAudioCapture()
```

AST · строки 82–93

```
84 Вызывает LLM_SCOPE(ELLMTag::Audio)
85 Объявляет — UAudioCapture* NewAudioCapture = NewObject<UAudioCapture>();
86 Если (NewAudioCapture->OpenDefaultAudioStream())
88   Возвращает NewAudioCapture
91 Вызывает UE_LOGF(LogAudioCapture, Error, "Failed to open a default audio stream to the audio capture device.")
92 Возвращает nullptr
```

<a id="sym-593007"></a>

## FAudioCaptureModule::StartupModule

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 95 · function

```
void FAudioCaptureModule::StartupModule()
```

AST · строки 95–104

```
97 Вызывает LLM_SCOPE(ELLMTag::Audio)
99 Объявляет — FString AudioCaptureModuleName;
100 Если (GConfig->GetString(TEXT("Audio"), TEXT("AudioCaptureModuleName"), AudioCaptureModuleName, GEngineIni))
102   Вызывает FModuleManager::Get().LoadModule(*AudioCaptureModuleName)
```

<a id="sym-593008"></a>

## FAudioCaptureModule::ShutdownModule

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 106 · function

```
void FAudioCaptureModule::ShutdownModule()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-593009"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 111 · prototype

```
IMPLEMENT_MODULE(FAudioCaptureModule,AudioCapture)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-593010"></a>

## FAudioInputDeviceInfo::FAudioInputDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureBlueprintLibrary.cpp, строка 9 · function

```
FAudioInputDeviceInfo::FAudioInputDeviceInfo(const Audio::FCaptureDeviceInfo & InDeviceInfo)
```

AST · строки 9–16

```
9 Инициализирует — : DeviceName(InDeviceInfo.DeviceName), DeviceId(InDeviceInfo.DeviceId), InputChannels(InDeviceInfo.InputChannels), PreferredSampleRate(InDeviceInfo.PreferredSampleRate), bSupportsHardwareAEC(InDeviceInfo.bSupportsHardwareAEC)
15 Пустое тело функции.
```

<a id="sym-593011"></a>

## UAudioCaptureBlueprintLibrary::Conv_AudioInputDeviceInfoToString

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureBlueprintLibrary.cpp, строка 18 · function

```
FString UAudioCaptureBlueprintLibrary::Conv_AudioInputDeviceInfoToString(const FAudioInputDeviceInfo & InDeviceInfo)
```

AST · строки 18–24

```
20 Объявляет — FString output = FString::Printf(TEXT("Device Name: %s, \nDevice Id: %s, \nNum Channels: %u, \nSample Rate: %u, \nSupports Hardware AEC: %u, \n"), *InDeviceInfo.DeviceName, *InDeviceInfo.DeviceId, InDeviceInfo.InputChannels, InDeviceInfo.PreferredSampleRate, InDeviceInfo.bSupportsHardwareAEC);
23 Возвращает output
```

<a id="sym-593012"></a>

## UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureBlueprintLibrary.cpp, строка 27 · function

```
void UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices(const UObject * WorldContextObject,const FOnAudioInputDevicesObtained & OnObtainDevicesEvent)
```

AST · строки 27–54

```
29 Если (!IsInAudioThread())
32   Вызывает FAudioThread::RunCommandOnAudioThread([WorldContextObject, OnObtainDevicesEvent]() { GetAvailableAudioInputDevices(WorldContextObject, OnObtainDevicesEvent); })
37   Завершает вызов без значения
40 Объявляет — TArray<FAudioInputDeviceInfo> AvailableDeviceInfos;
42 Объявляет — Audio::FAudioCapture AudioCapture;
43 Объявляет — TArray<Audio::FCaptureDeviceInfo> InputDevices;
45 Вызывает AudioCapture.GetCaptureDevicesAvailable(InputDevices)
47 Цикл — for (auto Iter = InputDevices.CreateConstIterator(); Iter; ++Iter)
49   Вызывает AvailableDeviceInfos.Add(FAudioInputDeviceInfo(*Iter))
53 Вызывает OnObtainDevicesEvent.Execute(AvailableDeviceInfos)
```

<a id="sym-593013"></a>

## UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices::__anonb2b2851e0102

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureBlueprintLibrary.cpp, строка 33 · function

```
UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices::__anonb2b2851e0102()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [WorldContextObject, OnObtainDevicesEvent]
34 Вызывает GetAvailableAudioInputDevices(WorldContextObject, OnObtainDevicesEvent)
```

<a id="sym-593014"></a>

## UAudioCaptureComponent::UAudioCaptureComponent

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 11 · function

```
UAudioCaptureComponent::UAudioCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–25

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bSuccessfullyInitialized значение false
15 Записывает в bIsCapturing значение false
16 Записывает в CapturedAudioDataSamples значение 0
17 Записывает в ReadSampleIndex значение 0
18 Записывает в bIsDestroying значение false
19 Записывает в bIsNotReadyForForFinishDestroy значение false
20 Записывает в bIsStreamOpen значение false
21 Если (!HasAnyFlags(RF_ClassDefaultObject))
23   Вызывает CaptureAudioData.Reserve(2 * 48000 * 5)
```

<a id="sym-593015"></a>

## UAudioCaptureComponent::Init

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 27 · function

```
bool UAudioCaptureComponent::Init(int32 & SampleRate)
```

AST · строки 27–58

```
29 Объявляет — Audio::FCaptureDeviceInfo DeviceInfo;
30 Если (CaptureSynth.GetDefaultCaptureDeviceInfo(DeviceInfo))
32   Если (DeviceInfo.PreferredSampleRate > 0)
34     Записывает в SampleRate значение DeviceInfo.PreferredSampleRate
36   Иначе
38     Вызывает UE_LOGF(LogAudio, Warning, "Attempted to open a capture device with the invalid SampleRate value of %i", DeviceInfo.PreferredSampleRate)
40   Записывает в NumChannels значение DeviceInfo.InputChannels
42   Если (NumChannels > 0 && NumChannels <= 8)
45     Записывает в bIsStreamOpen значение CaptureSynth.OpenDefaultStream()
47     Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioCapture.AudioCaptureComponentInitialized"))
49     Возвращает true
51   Иначе
53     Вызывает UE_LOGF(LogAudio, Warning, "Attempted to open a device with the invalid NumChannels value of %i", NumChannels)
57 Возвращает false
```

<a id="sym-593016"></a>

## UAudioCaptureComponent::BeginDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 60 · function

```
void UAudioCaptureComponent::BeginDestroy()
```

AST · строки 60–70

```
62 Вызывает Super::BeginDestroy()
66 Записывает в bIsDestroying значение true
69 Вызывает Stop()
```

<a id="sym-593017"></a>

## UAudioCaptureComponent::IsReadyForFinishDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 72 · function

```
bool UAudioCaptureComponent::IsReadyForFinishDestroy()
```

AST · строки 72–78

```
75 Вызывает OnEndGenerate()
77 Возвращает !bIsNotReadyForForFinishDestroy
```

<a id="sym-593018"></a>

## UAudioCaptureComponent::FinishDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 80 · function

```
void UAudioCaptureComponent::FinishDestroy()
```

AST · строки 80–94

```
82 Если (CaptureSynth.IsStreamOpen())
84   Вызывает CaptureSynth.AbortCapturing()
87 Вызывает check(!CaptureSynth.IsStreamOpen())
89 Вызывает Super::FinishDestroy()
90 Записывает в bSuccessfullyInitialized значение false
91 Записывает в bIsCapturing значение false
92 Записывает в bIsDestroying значение false
93 Записывает в bIsStreamOpen значение false
```

<a id="sym-593019"></a>

## UAudioCaptureComponent::GetResourceSizeEx

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 96 · function

```
void UAudioCaptureComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 96–99

```
98 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CaptureAudioData.GetAllocatedSize())
```

<a id="sym-593020"></a>

## UAudioCaptureComponent::OnBeginGenerate

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 101 · function

```
void UAudioCaptureComponent::OnBeginGenerate()
```

AST · строки 101–123

```
103 Записывает в CapturedAudioDataSamples значение 0
104 Записывает в ReadSampleIndex значение 0
105 Вызывает CaptureAudioData.Reset()
107 Если (!bIsStreamOpen)
109   Записывает в bIsStreamOpen значение CaptureSynth.OpenDefaultStream()
112 Если (bIsStreamOpen)
114   Вызывает CaptureSynth.StartCapturing()
115   Вызывает check(CaptureSynth.IsCapturing())
118   Записывает в bIsNotReadyForForFinishDestroy значение true
119   Записывает в FramesSinceStarting значение 0
120   Записывает в ReadSampleIndex значение 0
```

<a id="sym-593021"></a>

## UAudioCaptureComponent::OnEndGenerate

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 125 · function

```
void UAudioCaptureComponent::OnEndGenerate()
```

AST · строки 125–135

```
127 Если (bIsStreamOpen)
129   Вызывает check(CaptureSynth.IsStreamOpen())
130   Вызывает CaptureSynth.StopCapturing()
131   Записывает в bIsStreamOpen значение false
133   Записывает в bIsNotReadyForForFinishDestroy значение false
```

<a id="sym-593022"></a>

## UAudioCaptureComponent::OnGenerateAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCaptureComponent.cpp, строка 137 · function

```
int32 UAudioCaptureComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 137–216

```
140 Если (!bIsStreamOpen || !CaptureSynth.IsStreamOpen() || !CaptureSynth.IsCapturing())
143   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
144   Возвращает NumSamples
146 Объявляет — int32 OutputSamplesGenerated = 0;
148 Если (CaptureAudioData.Num() > MaxBufferSize)
151   Вызывает CaptureSynth.GetAudioData(CaptureAudioData)
152   Вызывает CaptureAudioData.Reset()
153   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
154   Возвращает NumSamples
156 Если (CapturedAudioDataSamples > 0 || CaptureSynth.GetNumSamplesEnqueued() > 1024)
159   Если (ReadSampleIndex + NumSamples > CaptureAudioData.Num())
162     Объявляет — int32 SamplesLeft = FMath::Max(0, CaptureAudioData.Num() - ReadSampleIndex);
163     Если (SamplesLeft > 0)
165       Объявляет — float* CaptureDataPtr = CaptureAudioData.GetData();
166       Если (!(ReadSampleIndex + NumSamples > MaxBufferSize - 1))
168         Вызывает FMemory::Memcpy(OutAudio, &CaptureDataPtr[ReadSampleIndex], SamplesLeft * sizeof(float))
170       Иначе
172         Вызывает UE_LOGF(LogAudio, Warning, "Attempt to write past end of buffer in OnGenerateAudio, when we got more data from the synth")
173         Возвращает NumSamples
176       Обновляет OutputSamplesGenerated операцией += с SamplesLeft
179     Вызывает CaptureAudioData.Reset()
180     Вызывает CaptureSynth.GetAudioData(CaptureAudioData)
182     Записывает в ReadSampleIndex значение 0
185   Если (CaptureAudioData.Num() > 0)
188     Объявляет — int32 NumSamplesToCopy = FMath::Min(NumSamples - OutputSamplesGenerated, CaptureAudioData.Num() - ReadSampleIndex);
189     Объявляет — float* CaptureDataPtr = CaptureAudioData.GetData();
190     Если (!(ReadSampleIndex + NumSamplesToCopy > MaxBufferSize - 1))
192       Вызывает FMemory::Memcpy(&OutAudio[OutputSamplesGenerated], &CaptureDataPtr[ReadSampleIndex], NumSamplesToCopy * sizeof(float))
194     Иначе
196       Вызывает UE_LOGF(LogAudio, Warning, "Attempt to read past end of buffer in OnGenerateAudio, when we did not get more data from the synth")
197       Возвращает NumSamples
199     Обновляет ReadSampleIndex операцией += с NumSamplesToCopy
200     Обновляет OutputSamplesGenerated операцией += с NumSamplesToCopy
202   Обновляет CapturedAudioDataSamples операцией += с OutputSamplesGenerated
204 Иначе
207   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
208   Записывает в OutputSamplesGenerated значение NumSamples
211 Если (OutputSamplesGenerated < NumSamples)
213   Вызывает FMemory::Memzero(&OutAudio[OutputSamplesGenerated], (NumSamples - OutputSamplesGenerated) * sizeof(float))
215 Возвращает OutputSamplesGenerated
```

<a id="sym-593023"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-593024"></a>

## FAudioCaptureModule::StartupModule

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 25 · prototype

```
void FAudioCaptureModule::StartupModule()
```

[Разбор связанной реализации](symbols-0594.md#sym-593007)

<a id="sym-593025"></a>

## FAudioCaptureModule::ShutdownModule

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 26 · prototype

```
void FAudioCaptureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0594.md#sym-593008)

<a id="sym-593026"></a>

## FAudioCaptureDeviceInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 33 · prototype

```
FAudioCaptureDeviceInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-593027"></a>

## UAudioCapture::UAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 56 · prototype

```
UE_API UAudioCapture::UAudioCapture()
```

[Разбор связанной реализации](symbols-0593.md#sym-592998)

<a id="sym-593028"></a>

## UAudioCapture::~UAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 57 · prototype

```
UE_API UAudioCapture::~UAudioCapture()
```

[Разбор связанной реализации](symbols-0593.md#sym-592999)

<a id="sym-593029"></a>

## UAudioCapture::OpenDefaultAudioStream

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 59 · prototype

```
UE_API bool UAudioCapture::OpenDefaultAudioStream()
```

[Разбор связанной реализации](symbols-0593.md#sym-593000)

<a id="sym-593030"></a>

## UAudioCapture::GetAudioCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 63 · prototype

```
UE_API bool UAudioCapture::GetAudioCaptureDeviceInfo(FAudioCaptureDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593002)

Комментарий исходника

```
Returns the audio capture device info
```

<a id="sym-593031"></a>

## UAudioCapture::StartCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 67 · prototype

```
UE_API void UAudioCapture::StartCapturingAudio()
```

[Разбор связанной реализации](symbols-0594.md#sym-593003)

Комментарий исходника

```
Starts capturing audio
```

<a id="sym-593032"></a>

## UAudioCapture::StopCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 71 · prototype

```
UE_API void UAudioCapture::StopCapturingAudio()
```

[Разбор связанной реализации](symbols-0594.md#sym-593004)

Комментарий исходника

```
Stops capturing audio
```

<a id="sym-593033"></a>

## UAudioCapture::IsCapturingAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 75 · prototype

```
UE_API bool UAudioCapture::IsCapturingAudio()
```

[Разбор связанной реализации](symbols-0594.md#sym-593005)

Комментарий исходника

```
Returns true if capturing audio
```

<a id="sym-593034"></a>

## UAudioCaptureFunctionLibrary::CreateAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCapture.h, строка 89 · prototype

```
UE_API class UAudioCapture * UAudioCaptureFunctionLibrary::CreateAudioCapture()
```

[Разбор связанной реализации](symbols-0594.md#sym-593006)

<a id="sym-593035"></a>

## FAudioInputDeviceInfo::FAudioInputDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureBlueprintLibrary.h, строка 30 · function

```
GENERATED_USTRUCT_BODY () FAudioInputDeviceInfo::FAudioInputDeviceInfo()
```

AST · строки 30–36

```
30 Инициализирует — : DeviceName(""), DeviceId(""), InputChannels(0), PreferredSampleRate(0), bSupportsHardwareAEC(true)
36 Пустое тело функции.
```

<a id="sym-593036"></a>

## FAudioInputDeviceInfo::FAudioInputDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureBlueprintLibrary.h, строка 38 · prototype

```
UE_API FAudioInputDeviceInfo::FAudioInputDeviceInfo(const Audio::FCaptureDeviceInfo & InDeviceInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593010)

<a id="sym-593037"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureBlueprintLibrary.h, строка 64 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnAudioInputDevicesObtained,const TArray<FAudioInputDeviceInfo> &,AvailableDevices)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioInputDevicesObtained,const TArray<FAudioInputDeviceInfo> &,AvailableDevices). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-593038"></a>

## UAudioCaptureBlueprintLibrary::Conv_AudioInputDeviceInfoToString

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureBlueprintLibrary.h, строка 79 · prototype

```
UE_API FString UAudioCaptureBlueprintLibrary::Conv_AudioInputDeviceInfoToString(const FAudioInputDeviceInfo & info)
```

[Разбор связанной реализации](symbols-0594.md#sym-593011)

Комментарий исходника

```
Returns the device info in a human readable format
@param info - The audio device data to print
@return The data in a string format
```

<a id="sym-593039"></a>

## UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureBlueprintLibrary.h, строка 86 · prototype

```
UE_API void UAudioCaptureBlueprintLibrary::GetAvailableAudioInputDevices(const UObject * WorldContextObject,const FOnAudioInputDevicesObtained & OnObtainDevicesEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593012)

Комментарий исходника

```
Gets information about all audio output devices available in the system
@param OnObtainDevicesEvent - the event to fire when the audio endpoint devices have been retrieved
```

<a id="sym-593040"></a>

## UAudioCaptureComponent::UAudioCaptureComponent

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 19 · prototype

```
UE_API UAudioCaptureComponent::UAudioCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0594.md#sym-593014)

<a id="sym-593041"></a>

## UAudioCaptureComponent::Init

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 22 · prototype

```
UE_API bool UAudioCaptureComponent::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-0594.md#sym-593015)

Комментарий исходника

```
~ Begin USynthComponent interface
```

<a id="sym-593042"></a>

## UAudioCaptureComponent::OnGenerateAudio

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 23 · prototype

```
UE_API int32 UAudioCaptureComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0594.md#sym-593022)

<a id="sym-593043"></a>

## UAudioCaptureComponent::OnBeginGenerate

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 24 · prototype

```
UE_API void UAudioCaptureComponent::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-0594.md#sym-593020)

<a id="sym-593044"></a>

## UAudioCaptureComponent::OnEndGenerate

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 25 · prototype

```
UE_API void UAudioCaptureComponent::OnEndGenerate()
```

[Разбор связанной реализации](symbols-0594.md#sym-593021)

<a id="sym-593045"></a>

## UAudioCaptureComponent::BeginDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 29 · prototype

```
UE_API void UAudioCaptureComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593016)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-593046"></a>

## UAudioCaptureComponent::IsReadyForFinishDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 30 · prototype

```
UE_API bool UAudioCaptureComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593017)

<a id="sym-593047"></a>

## UAudioCaptureComponent::FinishDestroy

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 31 · prototype

```
UE_API void UAudioCaptureComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593018)

<a id="sym-593048"></a>

## UAudioCaptureComponent::GetResourceSizeEx

Plugins/Runtime/AudioCapture/Source/AudioCapture/Public/AudioCaptureComponent.h, строка 32 · prototype

```
UE_API void UAudioCaptureComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0594.md#sym-593019)

<a id="sym-593049"></a>

## Audio::FAudioCaptureEditor::IsReadyToRecord

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 11 · function

```
bool Audio::FAudioCaptureEditor::IsReadyToRecord()
```

Возвращает результат AudioRecordingManager.IsReadyToRecord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает AudioRecordingManager.IsReadyToRecord()
```

<a id="sym-593050"></a>

## Audio::FAudioCaptureEditor::IsRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 16 · function

```
bool Audio::FAudioCaptureEditor::IsRecording()
```

Возвращает результат AudioRecordingManager.IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает AudioRecordingManager.IsRecording()
```

<a id="sym-593051"></a>

## Audio::FAudioCaptureEditor::IsStopped

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 21 · function

```
bool Audio::FAudioCaptureEditor::IsStopped()
```

Возвращает результат AudioRecordingManager.IsStopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает AudioRecordingManager.IsStopped()
```

<a id="sym-593052"></a>

## Audio::FAudioCaptureEditor::Start

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 26 · function

```
void Audio::FAudioCaptureEditor::Start(const FTakeRecorderAudioSettings & InSettings)
```

AST · строки 26–35

```
28 Объявляет — FRecordingSettings RecordSettings;
29 Записывает в RecordSettings.AudioCaptureDeviceId значение InSettings.AudioCaptureDeviceId
30 Записывает в RecordSettings.AudioInputBufferSize значение InSettings.AudioInputBufferSize
31 Записывает в RecordSettings.RecordingDuration значение InSettings.RecordingDuration
32 Записывает в RecordSettings.NumRecordChannels значение InSettings.NumRecordChannels
34 Вызывает AudioRecordingManager.StartRecording(RecordSettings)
```

<a id="sym-593053"></a>

## Audio::FAudioCaptureEditor::Stop

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 37 · function

```
void Audio::FAudioCaptureEditor::Stop()
```

Передаёт управление AudioRecordingManager.StopRecording без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает AudioRecordingManager.StopRecording()
```

<a id="sym-593054"></a>

## Audio::FAudioCaptureEditor::GetRecordedSoundWave

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 42 · function

```
TObjectPtr<USoundWave> Audio::FAudioCaptureEditor::GetRecordedSoundWave(const FTakeRecorderAudioSourceSettings & InSourceSettings)
```

AST · строки 42–53

```
44 Объявляет — FRecordingManagerSourceSettings RecorderSettings;
45 Записывает в RecorderSettings.AssetName значение InSourceSettings.AssetName
46 Записывает в RecorderSettings.Directory значение InSourceSettings.Directory
47 Записывает в RecorderSettings.GainDb значение InSourceSettings.GainDb
48 Записывает в RecorderSettings.InputChannelNumber значение InSourceSettings.InputChannelNumber
49 Записывает в RecorderSettings.StartTimecode значение InSourceSettings.StartTimecode
50 Записывает в RecorderSettings.VideoFrameRate значение InSourceSettings.VideoFrameRate
52 Возвращает AudioRecordingManager.GetRecordedSoundWave(RecorderSettings)
```

<a id="sym-593055"></a>

## Audio::FAudioCaptureEditor::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 55 · function

```
bool Audio::FAudioCaptureEditor::GetCaptureDeviceInfo(FTakeRecorderAudioDeviceInfo & OutInfo,int32 InDeviceIndex)
```

AST · строки 55–65

```
57 Объявляет — FCaptureDeviceInfo DeviceInfo;
58 Объявляет — bool bFoundDevice = AudioRecordingManager.GetCaptureDeviceInfo(DeviceInfo, InDeviceIndex);
59 Если (bFoundDevice)
61   Вызывает CopyDeviceInfo(DeviceInfo, OutInfo)
64 Возвращает bFoundDevice
```

<a id="sym-593056"></a>

## Audio::FAudioCaptureEditor::GetCaptureDevicesAvailable

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 67 · function

```
bool Audio::FAudioCaptureEditor::GetCaptureDevicesAvailable(TArray<FTakeRecorderAudioDeviceInfo> & OutDevices)
```

AST · строки 67–83

```
69 Объявляет — TArray<FCaptureDeviceInfo> DeviceArray;
70 Объявляет — bool bFoundDevice = AudioRecordingManager.GetCaptureDevicesAvailable(DeviceArray);
71 Если (bFoundDevice)
73   Перебор — for (const FCaptureDeviceInfo& DeviceInfo : DeviceArray)
75     Объявляет — FTakeRecorderAudioDeviceInfo TempInfo;
76     Вызывает CopyDeviceInfo(DeviceInfo, TempInfo)
78     Вызывает OutDevices.Add(MoveTemp(TempInfo))
82 Возвращает bFoundDevice
```

<a id="sym-593057"></a>

## Audio::FAudioCaptureEditor::CopyDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.cpp, строка 85 · function

```
void Audio::FAudioCaptureEditor::CopyDeviceInfo(const FCaptureDeviceInfo & InDeviceInfo,FTakeRecorderAudioDeviceInfo & OutDeviceInfo)
```

AST · строки 85–91

```
87 Записывает в OutDeviceInfo.DeviceId значение InDeviceInfo.DeviceId
88 Записывает в OutDeviceInfo.DeviceName значение InDeviceInfo.DeviceName
89 Записывает в OutDeviceInfo.InputChannels значение InDeviceInfo.InputChannels
90 Записывает в OutDeviceInfo.PreferredSampleRate значение InDeviceInfo.PreferredSampleRate
```

<a id="sym-593058"></a>

## Audio::FAudioCaptureEditor::~FAudioCaptureEditor

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 16 · prototype

```
Audio::FAudioCaptureEditor::~FAudioCaptureEditor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593059"></a>

## Audio::FAudioCaptureEditor::IsReadyToRecord

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 19 · prototype

```
bool Audio::FAudioCaptureEditor::IsReadyToRecord()
```

[Разбор связанной реализации](symbols-0594.md#sym-593049)

Комментарий исходника

```
Begin IAudioCaptureEditor overrides
```

<a id="sym-593060"></a>

## Audio::FAudioCaptureEditor::IsRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 20 · prototype

```
bool Audio::FAudioCaptureEditor::IsRecording()
```

[Разбор связанной реализации](symbols-0594.md#sym-593050)

<a id="sym-593061"></a>

## Audio::FAudioCaptureEditor::IsStopped

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 21 · prototype

```
bool Audio::FAudioCaptureEditor::IsStopped()
```

[Разбор связанной реализации](symbols-0594.md#sym-593051)

<a id="sym-593062"></a>

## Audio::FAudioCaptureEditor::Start

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 22 · prototype

```
void Audio::FAudioCaptureEditor::Start(const FTakeRecorderAudioSettings & InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593052)

<a id="sym-593063"></a>

## Audio::FAudioCaptureEditor::Stop

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 23 · prototype

```
void Audio::FAudioCaptureEditor::Stop()
```

[Разбор связанной реализации](symbols-0594.md#sym-593053)

<a id="sym-593064"></a>

## Audio::FAudioCaptureEditor::GetRecordedSoundWave

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 24 · prototype

```
TObjectPtr<USoundWave> Audio::FAudioCaptureEditor::GetRecordedSoundWave(const FTakeRecorderAudioSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593054)

<a id="sym-593065"></a>

## Audio::FAudioCaptureEditor::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 25 · prototype

```
bool Audio::FAudioCaptureEditor::GetCaptureDeviceInfo(FTakeRecorderAudioDeviceInfo & OutInfo,int32 InDeviceIndex)
```

[Разбор связанной реализации](symbols-0594.md#sym-593055)

<a id="sym-593066"></a>

## Audio::FAudioCaptureEditor::GetCaptureDevicesAvailable

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 26 · prototype

```
bool Audio::FAudioCaptureEditor::GetCaptureDevicesAvailable(TArray<FTakeRecorderAudioDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-0594.md#sym-593056)

<a id="sym-593067"></a>

## Audio::FAudioCaptureEditor::CopyDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditor.h, строка 31 · prototype

```
void Audio::FAudioCaptureEditor::CopyDeviceInfo(const Audio::FCaptureDeviceInfo & InDeviceInfo,FTakeRecorderAudioDeviceInfo & OutDeviceInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-0594.md#sym-593055) · [строка 76](symbols-0594.md#sym-593056)

<a id="sym-593068"></a>

## FAudioCaptureEditorModule::StartupModule

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 12 · function

```
void FAudioCaptureEditorModule::StartupModule()
```

AST · строки 12–19

```
14 Записывает в FactoryDelegate значение RegisterAudioRecorder( []() { return TUniquePtr<IAudioCaptureEditor>(new Audio::FAudioCaptureEditor()); } )
```

<a id="sym-593069"></a>

## FAudioCaptureEditorModule::StartupModule::__anonb433c3a80102

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 15 · function

```
FAudioCaptureEditorModule::StartupModule::__anonb433c3a80102()
```

Лямбда AST · строки 15–17

```
15 Захват лямбды — []
16 Возвращает TUniquePtr<IAudioCaptureEditor>(new Audio::FAudioCaptureEditor())
```

<a id="sym-593070"></a>

## FAudioCaptureEditorModule::ShutdownModule

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 21 · function

```
void FAudioCaptureEditorModule::ShutdownModule()
```

Передаёт управление UnregisterAudioRecorder с аргументами FactoryDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UnregisterAudioRecorder(FactoryDelegate)
```

<a id="sym-593071"></a>

## FAudioCaptureEditorModule::RegisterAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 26 · function

```
FDelegateHandle FAudioCaptureEditorModule::RegisterAudioRecorder(const TFunction<TUniquePtr<IAudioCaptureEditor> ()> & FactoryFunction)
```

AST · строки 26–33

```
28 Вызывает ensureMsgf(!AudioFactory, TEXT("Audio recorder already registered."))
30 Записывает в AudioFactory значение FactoryFunction
31 Записывает в AudioFactoryHandle значение FDelegateHandle(FDelegateHandle::GenerateNewHandle)
32 Возвращает AudioFactoryHandle
```

<a id="sym-593072"></a>

## FAudioCaptureEditorModule::UnregisterAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 35 · function

```
void FAudioCaptureEditorModule::UnregisterAudioRecorder(FDelegateHandle Handle)
```

AST · строки 35–42

```
37 Если (Handle == AudioFactoryHandle)
39   Записывает в AudioFactory значение nullptr
40   Записывает в AudioFactoryHandle значение FDelegateHandle()
```

<a id="sym-593073"></a>

## FAudioCaptureEditorModule::HasAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 44 · function

```
bool FAudioCaptureEditorModule::HasAudioRecorder() const
```

Возвращает результат AudioFactoryHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает AudioFactoryHandle.IsValid()
```

<a id="sym-593074"></a>

## FAudioCaptureEditorModule::CreateAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 49 · function

```
TUniquePtr<IAudioCaptureEditor> FAudioCaptureEditorModule::CreateAudioRecorder() const
```

AST · строки 49–52

```
51 Возвращает AudioFactory ? AudioFactory() : TUniquePtr<IAudioCaptureEditor>()
```

<a id="sym-593075"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioCaptureEditorModule.cpp, строка 60 · prototype

```
IMPLEMENT_MODULE(FAudioCaptureEditorModule,AudioCaptureEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-593076"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogMicManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-593077"></a>

## Audio::FAudioRecordingManager::FAudioRecordingManager

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 28 · function

```
Audio::FAudioRecordingManager::FAudioRecordingManager()
```

AST · строки 28–36

```
29 Инициализирует — : RecorderState(EAudioRecorderState::PreRecord) , NumRecordedSamples(0) , NumFramesToRecord() , RecordingBlockSize(0) , RecordingSampleRate(44100.0f) , NumInputChannels(1)
35 Пустое тело функции.
```

<a id="sym-593078"></a>

## Audio::FAudioRecordingManager::~FAudioRecordingManager

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 38 · function

```
Audio::FAudioRecordingManager::~FAudioRecordingManager()
```

AST · строки 38–44

```
40 Если (AudioCapture.IsStreamOpen())
42   Вызывает AudioCapture.AbortStream()
```

<a id="sym-593079"></a>

## Audio::FAudioRecordingManager::StartRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 46 · function

```
void Audio::FAudioRecordingManager::StartRecording(const FRecordingSettings & InSettings)
```

AST · строки 46–138

```
48 Объявляет — EAudioRecorderState CurrentState = RecorderState.load();
50 Если (ensure(CurrentState == EAudioRecorderState::PreRecord))
52   Записывает в RecorderState значение EAudioRecorderState::Recording
55   Записывает в RecordingBlockSize значение InSettings.AudioInputBufferSize
58   Если (AudioCapture.IsStreamOpen())
60     Вызывает AudioCapture.StopStream()
61     Вызывает AudioCapture.CloseStream()
64   Вызывает UE_LOGF(LogMicManager, Log, "Starting mic recording.")
67   Записывает в Settings значение InSettings
69   Объявляет — FCaptureDeviceInfo DeviceInfo;
70   Объявляет — int32 DeviceIndex = INDEX_NONE;
71   Если (!GetCaptureDeviceInfo(DeviceInfo, DeviceIndex, Settings.AudioCaptureDeviceId))
73     Вызывает UE_LOGF(LogMicManager, Error, "Unable to get audio capture device.")
74     Завершает вызов без значения
77   Записывает в RecordingSampleRate значение DeviceInfo.PreferredSampleRate
78   Записывает в NumInputChannels значение DeviceInfo.InputChannels
80   Если (NumInputChannels == 0)
82     Вызывает UE_LOGF(LogMicManager, Warning, "No audio channels to record.")
83     Завершает вызов без значения
87   Вызывает RecordedSoundWaves.Init(nullptr, NumInputChannels)
90   Если (Settings.RecordingDuration > 0.0f)
92     Объявляет — int32 NumSamplesToReserve = Settings.RecordingDuration * RecordingSampleRate * NumInputChannels;
93     Вызывает CurrentRecordedPCMData.Reset(NumSamplesToReserve)
96     Записывает в NumFramesToRecord значение RecordingSampleRate * Settings.RecordingDuration
98   Иначе
101     Объявляет — int32 NumSamplesToReserve = 60 * RecordingSampleRate * NumInputChannels;
102     Вызывает CurrentRecordedPCMData.Reset(NumSamplesToReserve)
105     Записывает в NumFramesToRecord значение INDEX_NONE
108   Записывает в NumRecordedSamples значение 0
109   Записывает в NumOverflowsDetected значение 0
111   Объявляет — FAudioCaptureDeviceParams StreamParams;
112   Записывает в StreamParams.NumInputChannels значение NumInputChannels
113   Записывает в StreamParams.SampleRate значение RecordingSampleRate
114   Записывает в StreamParams.PCMAudioEncoding значение EPCMAudioEncoding::PCM_16
115   Записывает в StreamParams.DeviceIndex значение DeviceIndex
117   Объявляет — uint32 BufferFrames = FMath::Max(RecordingBlockSize, 256);
119   Вызывает UE_LOGF(LogMicManager, Log, "Initialized mic recording manager at %.4f hz sample rate, %d channels, and %d Recording Block Size", RecordingSampleRate, StreamParams.NumInputChannels, BufferFrames)
121   Объявляет — FOnAudioCaptureFunction OnAudioCaptureCallback = [this](const void* InBuffer, int32 InNumFrames, int32 InNumChannels, int32 InSampleRate, double InStreamTime, bool bInOverflow) { OnAudioCapture(InBuffer, InNumFrames, InStreamTime, bInOverflow); };
127   Объявляет — bool bSuccess = AudioCapture.OpenAudioCaptureStream(StreamParams, OnAudioCaptureCallback, BufferFrames);
129   Если (bSuccess)
131     Вызывает AudioCapture.StartStream()
133   Иначе
135     Записывает в RecorderState значение EAudioRecorderState::ErrorDetected
```

<a id="sym-593080"></a>

## Audio::FAudioRecordingManager::StartRecording::__anonb85f933f0102

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 122 · function

```
Audio::FAudioRecordingManager::StartRecording::__anonb85f933f0102(const void* InBuffer, int32 InNumFrames, int32 InNumChannels, int32 InSampleRate, double InStreamTime, bool bInOverflow)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Вызывает OnAudioCapture(InBuffer, InNumFrames, InStreamTime, bInOverflow)
```

<a id="sym-593081"></a>

## Audio::SampleRateConvert

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 140 · function

```
void Audio::SampleRateConvert(float CurrentSR,float TargetSR,int32 NumChannels,const TArray<int16> & CurrentRecordedPCMData,int32 NumSamplesToConvert,TArray<int16> & OutConverted)
```

AST · строки 140–185

```
142 Объявляет — int32 NumInputSamples = CurrentRecordedPCMData.Num();
143 Объявляет — int32 NumOutputSamples = NumInputSamples * TargetSR / CurrentSR;
145 Вызывает OutConverted.Reset(NumOutputSamples)
147 Объявляет — float SrFactor = (double)CurrentSR / TargetSR;
148 Объявляет — float CurrentFrameIndexInterpolated = 0.0f;
149 Вызывает check(NumSamplesToConvert <= CurrentRecordedPCMData.Num())
150 Объявляет — int32 NumFramesToConvert = NumSamplesToConvert / NumChannels;
151 Объявляет — int32 CurrentFrameIndex = 0;
153 Цикл — for (;;)
155   Объявляет — int32 NextFrameIndex = CurrentFrameIndex + 1;
156   Если (CurrentFrameIndex >= NumFramesToConvert || NextFrameIndex >= NumFramesToConvert)
158     Выходит из ближайшего цикла или switch — break;
161   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
163     Объявляет — int32 CurrentSampleIndex = CurrentFrameIndex * NumChannels + Channel;
164     Объявляет — int32 NextSampleIndex = CurrentSampleIndex + NumChannels;
166     Объявляет — int16 CurrentSampleValue = CurrentRecordedPCMData[CurrentSampleIndex];
167     Объявляет — int16 NextSampleValue = CurrentRecordedPCMData[NextSampleIndex];
169     Объявляет — int16 NewSampleValue = FMath::Lerp(CurrentSampleValue, NextSampleValue, CurrentFrameIndexInterpolated);
171     Вызывает OutConverted.Add(NewSampleValue)
174   Обновляет CurrentFrameIndexInterpolated операцией += с SrFactor
177   Цикл с условием — while (CurrentFrameIndexInterpolated >= 1.0f)
179     Обновляет CurrentFrameIndexInterpolated операцией -= с 1.0f
182     Операция — ++CurrentFrameIndex
```

<a id="sym-593082"></a>

## Audio::FAudioRecordingManager::StopRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 187 · function

```
void Audio::FAudioRecordingManager::StopRecording()
```

AST · строки 187–215

```
189 Объявляет — EAudioRecorderState CurrentState = RecorderState.load();
191 Если (ensure(CurrentState == EAudioRecorderState::Recording))
193   Записывает в RecorderState значение EAudioRecorderState::Stopped
195   Вызывает AudioCapture.StopStream()
196   Вызывает AudioCapture.CloseStream()
198   Если (CurrentRecordedPCMData.Num() > 0)
200     Если (NumFramesToRecord != INDEX_NONE)
202       Записывает в NumRecordedSamples значение FMath::Min(NumFramesToRecord * NumInputChannels, CurrentRecordedPCMData.Num())
204     Иначе
206       Записывает в NumRecordedSamples значение CurrentRecordedPCMData.Num()
209     Вызывает UE_LOGF(LogMicManager, Log, "Stopping mic recording. Recorded %d frames of audio (%.4f seconds). Detected %d buffer overflows.", NumRecordedSamples, ((float)NumRecordedSamples / RecordingSampleRate) / (float)NumInputChannels, NumOverflowsDetected)
```

<a id="sym-593083"></a>

## Audio::FAudioRecordingManager::GetRecordedSoundWave

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 217 · function

```
TObjectPtr<USoundWave> Audio::FAudioRecordingManager::GetRecordedSoundWave(const FRecordingManagerSourceSettings & InSourceSettings)
```

AST · строки 217–240

```
219 Объявляет — EAudioRecorderState CurrentState = RecorderState.load();
221 Если (ensure(CurrentState == EAudioRecorderState::Stopped))
223   Если (PCMDataToSerialize == nullptr)
225     Вызывает ProcessRecordedData(InSourceSettings)
228   Объявляет — const int32 ChannelIndex = InSourceSettings.InputChannelNumber - 1;
229   Если (RecordedSoundWaves.IsValidIndex(ChannelIndex) && RecordedSoundWaves[ChannelIndex] != nullptr)
231     Возвращает RecordedSoundWaves[ChannelIndex]
233   Иначе
233     Если (NumRecordedSamples > 0 && ChannelIndex < NumInputChannels)
235       Возвращает CreateSoundWaveAsset(InSourceSettings)
239 Возвращает nullptr
```

<a id="sym-593084"></a>

## Audio::FAudioRecordingManager::ProcessRecordedData

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 242 · function

```
void Audio::FAudioRecordingManager::ProcessRecordedData(const FRecordingManagerSourceSettings & InSourceSettings)
```

AST · строки 242–262

```
245 Если (RecordingSampleRate != 44100.0f)
247   Вызывает UE_LOGF(LogMicManager, Log, "Converting sample rate from %d hz to 44100 hz.", (int32)RecordingSampleRate)
249   Вызывает SampleRateConvert(RecordingSampleRate, (float)WAVE_FILE_SAMPLERATE, NumInputChannels, CurrentRecordedPCMData, NumRecordedSamples, ConvertedPCMData)
252   Записывает в NumRecordedSamples значение ConvertedPCMData.Num()
253   Записывает в PCMDataToSerialize значение &ConvertedPCMData
255 Иначе
258   Записывает в PCMDataToSerialize значение &CurrentRecordedPCMData
261 Вызывает DeinterleaveRecordedData()
```

<a id="sym-593085"></a>

## Audio::FAudioRecordingManager::DeinterleaveRecordedData

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 264 · function

```
void Audio::FAudioRecordingManager::DeinterleaveRecordedData()
```

AST · строки 264–299

```
267 Объявляет — int32 NumFrames = NumRecordedSamples / NumInputChannels;
270 Вызывает DeinterleavedAudio.Reset(NumInputChannels)
273 Объявляет — int16* InterleavedBufferPtr = PCMDataToSerialize->GetData();
276 Цикл — for (int32 Channel = 0; Channel < NumInputChannels; ++Channel)
279   Вызывает DeinterleavedAudio.Add(FDeinterleavedAudio())
280   Объявляет — FDeinterleavedAudio& DeinterleavedChannelAudio = DeinterleavedAudio[Channel];
282   Вызывает DeinterleavedChannelAudio.PCMData.Reset()
283   Вызывает DeinterleavedChannelAudio.PCMData.AddUninitialized(NumFrames)
286   Объявляет — int16* DeinterleavedBufferPtr = DeinterleavedChannelAudio.PCMData.GetData();
289   Объявляет — int32 CurrentSample = Channel;
290   Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
293     Записывает в DeinterleavedBufferPtr[Frame] значение InterleavedBufferPtr[CurrentSample]
296     Обновляет CurrentSample операцией += с NumInputChannels
```

<a id="sym-593086"></a>

## Audio::FAudioRecordingManager::ApplyGain

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 301 · function

```
void Audio::FAudioRecordingManager::ApplyGain(const FRecordingManagerSourceSettings & InSourceSettings,const int32 InNumFrames)
```

AST · строки 301–320

```
304 Объявляет — float InputGain = Audio::ConvertToLinear(InSourceSettings.GainDb);
307 Если (InputGain != 1.0f)
309   Вызывает UE_LOGF(LogMicManager, Log, "Scaling gain of recording by %.2f linear gain.", InputGain)
311   Объявляет — int32 ChannelIndex = InSourceSettings.InputChannelNumber - 1;
312   Объявляет — int16* RawData = DeinterleavedAudio[ChannelIndex].PCMData.GetData();
314   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumFrames; ++SampleIndex)
317     Записывает в RawData[SampleIndex] значение (int16)FMath::Clamp(InputGain * (float)RawData[SampleIndex], -32767.0f, 32767.0f)
```

<a id="sym-593087"></a>

## Audio::FAudioRecordingManager::CreateSoundWaveAsset

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 322 · function

```
TObjectPtr<USoundWave> Audio::FAudioRecordingManager::CreateSoundWaveAsset(const FRecordingManagerSourceSettings & InSourceSettings)
```

AST · строки 322–430

```
324 Объявляет — uint8* RawData = nullptr;
325 Объявляет — int32 NumChannelsToSerialize = 1;
326 Объявляет — int32 NumWavesToSerialize = NumInputChannels;
328 Объявляет — TObjectPtr<USoundWave> NewSoundWave = nullptr;
329 Объявляет — USoundWave* ExistingSoundWave = nullptr;
331 Объявляет — TArray<UAudioComponent*> ComponentsToRestart;
332 Объявляет — bool bCreatedPackage = false;
334 Объявляет — int32 NumBytes = 0;
337 Объявляет — int32 NumFrames = NumRecordedSamples / NumInputChannels;
340 Записывает в NumBytes значение NumFrames * sizeof(int16)
342 Вызывает ApplyGain(InSourceSettings, NumFrames)
344 Если (InSourceSettings.Directory.Path.IsEmpty() || InSourceSettings.AssetName.IsEmpty())
347   Записывает в NewSoundWave значение NewObject<USoundWave>(GetTransientPackage(), *InSourceSettings.AssetName)
349 Иначе
351   Объявляет — FString PackageName;
352   Объявляет — FString AssetName = InSourceSettings.AssetName;
353   Записывает в PackageName значение InSourceSettings.Directory.Path / AssetName
355   Объявляет — int32 ChannelIndex = InSourceSettings.InputChannelNumber - 1;
357   Записывает в RawData значение (uint8*)DeinterleavedAudio[ChannelIndex].PCMData.GetData()
359   Объявляет — UPackage* Package = CreatePackage(*PackageName);
362   Вызывает check(RawData != nullptr)
363   Вызывает SerializeWaveFile(RawWaveData, RawData, NumBytes, NumChannelsToSerialize, WAVE_FILE_SAMPLERATE)
366   Записывает в ExistingSoundWave значение FindObject<USoundWave>(Package, *AssetName)
369   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
370   Если (AudioDeviceManager && ExistingSoundWave)
372     Вызывает AudioDeviceManager->StopSoundsUsingResource(ExistingSoundWave, &ComponentsToRestart)
376   Если (ExistingSoundWave)
378     Записывает в NewSoundWave значение ExistingSoundWave
379     Вызывает NewSoundWave->FreeResources()
381   Иначе
383     Записывает в NewSoundWave значение NewObject<USoundWave>(Package, *AssetName, RF_Public | RF_Standalone)
387   Вызывает NewSoundWave->InvalidateCompressedData(true, false)
390   Объявляет — FSharedBuffer UpdatedBuffed = FSharedBuffer::Clone(RawWaveData.GetData(), RawWaveData.Num());
391   Вызывает NewSoundWave->RawData.UpdatePayload(UpdatedBuffed)
393   Записывает в bCreatedPackage значение true
396 Если (NewSoundWave)
399   Записывает в NewSoundWave->RawPCMDataSize значение NumBytes
400   Записывает в NewSoundWave->RawPCMData значение (uint8*)FMemory::Malloc(NewSoundWave->RawPCMDataSize)
401   Вызывает FMemory::Memcpy(NewSoundWave->RawPCMData, RawData, NumBytes)
405   Записывает в NewSoundWave->Duration значение (float)(NumRecordedSamples / NumInputChannels) / WAVE_FILE_SAMPLERATE
406   Вызывает NewSoundWave->SetSampleRate(WAVE_FILE_SAMPLERATE)
407   Записывает в NewSoundWave->NumChannels значение NumChannelsToSerialize
408   Вызывает NewSoundWave->SetSoundAssetCompressionType(ESoundAssetCompressionType::BinkAudio)
409   Вызывает NewSoundWave->SetTimecodeInfo(GetTimecodeInfo(InSourceSettings))
412   Вызывает NewSoundWave->PostImport()
414   Если (bCreatedPackage)
416     Вызывает FAssetRegistryModule::AssetCreated(NewSoundWave)
417     Вызывает NewSoundWave->MarkPackageDirty()
420     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentsToRestart.Num(); ++ComponentIndex)
422       Вызывает ComponentsToRestart[ComponentIndex]->Play()
426   Записывает в RecordedSoundWaves[InSourceSettings.InputChannelNumber - 1] значение NewSoundWave
429 Возвращает NewSoundWave
```

<a id="sym-593088"></a>

## Audio::FAudioRecordingManager::GetTimecodeInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 432 · function

```
FSoundWaveTimecodeInfo Audio::FAudioRecordingManager::GetTimecodeInfo(const FRecordingManagerSourceSettings & InSourceSettings)
```

AST · строки 432–456

```
434 Объявляет — FSoundWaveTimecodeInfo TimecodeInfo;
436 Объявляет — double SecondsFromMidnight = InSourceSettings.StartTimecode.ToTimespan(InSourceSettings.VideoFrameRate).GetTotalSeconds();
437 Если (!ensureAlwaysMsgf(SecondsFromMidnight >= 0, TEXT("Invalid SecondsFromMidnight value: %f, defaulting to 0"), SecondsFromMidnight))
439   Записывает в SecondsFromMidnight значение 0.0
442 Записывает в TimecodeInfo.NumSamplesSinceMidnight значение static_cast<uint64>(SecondsFromMidnight * WAVE_FILE_SAMPLERATE)
443 Записывает в TimecodeInfo.NumSamplesPerSecond значение WAVE_FILE_SAMPLERATE
444 Записывает в TimecodeInfo.Description значение InSourceSettings.AssetName
445 Записывает в TimecodeInfo.OriginatorDate значение FDateTime::Now().ToString(TEXT("%Y-%m-%d"))
446 Записывает в TimecodeInfo.OriginatorTime значение FDateTime::Now().ToString(TEXT("%H:%M:%S"))
449 Записывает в TimecodeInfo.OriginatorDescription значение FString(TEXT("Unreal Editor"))
450 Записывает в TimecodeInfo.OriginatorReference значение FEngineVersion::Current().ToString()
451 Записывает в TimecodeInfo.TimecodeRate значение InSourceSettings.VideoFrameRate
452 Записывает в TimecodeInfo.bTimecodeIsDropFrame значение InSourceSettings.StartTimecode.bDropFrameFormat
455 Возвращает TimecodeInfo
```

<a id="sym-593089"></a>

## Audio::FAudioRecordingManager::OnAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 458 · function

```
int32 Audio::FAudioRecordingManager::OnAudioCapture(const void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

AST · строки 458–472

```
460 Если (RecorderState == EAudioRecorderState::Recording && InBufferFrames > 0)
462   Если (bOverflow)
464     Операция — ++NumOverflowsDetected
467   Вызывает CurrentRecordedPCMData.Append((const int16*)InBuffer, InBufferFrames * NumInputChannels)
468   Возвращает 0
471 Возвращает 1
```

<a id="sym-593090"></a>

## Audio::FAudioRecordingManager::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 474 · function

```
bool Audio::FAudioRecordingManager::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 InDeviceIndex)
```

Возвращает результат AudioCapture.GetCaptureDeviceInfo с аргументами OutInfo, InDeviceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает AudioCapture.GetCaptureDeviceInfo(OutInfo, InDeviceIndex)
```

<a id="sym-593091"></a>

## Audio::FAudioRecordingManager::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 479 · function

```
bool Audio::FAudioRecordingManager::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 & OutDeviceIndex,FString InDeviceId)
```

AST · строки 479–498

```
481 Объявляет — TArray<FCaptureDeviceInfo> DeviceInfoArray;
482 Если (GetCaptureDevicesAvailable(DeviceInfoArray))
484   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < DeviceInfoArray.Num(); ++DeviceIndex)
486     Объявляет — FCaptureDeviceInfo& DeviceInfo = DeviceInfoArray[DeviceIndex];
487     Если (DeviceInfo.DeviceId == InDeviceId)
489       Записывает в OutInfo значение DeviceInfo
490       Записывает в OutDeviceIndex значение DeviceIndex
492       Возвращает true
497 Возвращает false
```

<a id="sym-593092"></a>

## Audio::FAudioRecordingManager::GetCaptureDevicesAvailable

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.cpp, строка 500 · function

```
bool Audio::FAudioRecordingManager::GetCaptureDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

AST · строки 500–503

```
502 Возвращает AudioCapture.GetCaptureDevicesAvailable(OutDevices) != 0
```

<a id="sym-593093"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMicManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-593094"></a>

## Audio::FAudioRecordingManager::FAudioRecordingManager

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 64 · prototype

```
Audio::FAudioRecordingManager::FAudioRecordingManager()
```

[Разбор связанной реализации](symbols-0594.md#sym-593077)

<a id="sym-593095"></a>

## Audio::FAudioRecordingManager::~FAudioRecordingManager

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 66 · prototype

```
Audio::FAudioRecordingManager::~FAudioRecordingManager()
```

[Разбор связанной реализации](symbols-0594.md#sym-593078)

<a id="sym-593096"></a>

## Audio::FAudioRecordingManager::IsReadyToRecord

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 69 · function

```
bool Audio::FAudioRecordingManager::IsReadyToRecord()
```

Результат определяет оператор == для левого операнда RecorderState и правого операнда EAudioRecorderState::PreRecord.

AST · строки 69–69

```
69 Возвращает RecorderState == EAudioRecorderState::PreRecord
```

<a id="sym-593097"></a>

## Audio::FAudioRecordingManager::IsRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 72 · function

```
bool Audio::FAudioRecordingManager::IsRecording()
```

Результат определяет оператор == для левого операнда RecorderState и правого операнда EAudioRecorderState::Recording.

AST · строки 72–72

```
72 Возвращает RecorderState == EAudioRecorderState::Recording
```

<a id="sym-593098"></a>

## Audio::FAudioRecordingManager::IsStopped

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 75 · function

```
bool Audio::FAudioRecordingManager::IsStopped()
```

Результат определяет оператор == для левого операнда RecorderState и правого операнда EAudioRecorderState::Stopped.

AST · строки 75–75

```
75 Возвращает RecorderState == EAudioRecorderState::Stopped
```

<a id="sym-593099"></a>

## Audio::FAudioRecordingManager::StartRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 79 · prototype

```
void Audio::FAudioRecordingManager::StartRecording(const FRecordingSettings & Settings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593079)

Комментарий исходника

```
Starts a new recording with the given name and optional duration.
If set to -1.0f, a duration won't be used and the recording length will be determined by StopRecording().
```

<a id="sym-593100"></a>

## Audio::FAudioRecordingManager::StopRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 82 · prototype

```
void Audio::FAudioRecordingManager::StopRecording()
```

[Разбор связанной реализации](symbols-0594.md#sym-593082)

Комментарий исходника

```
Stops recording if the recording manager is recording. If not recording but has recorded data (due to set duration), it will just return the generated USoundWave.
```

<a id="sym-593101"></a>

## Audio::FAudioRecordingManager::OnAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 85 · prototype

```
int32 Audio::FAudioRecordingManager::OnAudioCapture(const void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

[Разбор связанной реализации](symbols-0594.md#sym-593089)

Комментарий исходника

```
Called by RtAudio when a new audio buffer is ready to be supplied.
```

<a id="sym-593102"></a>

## Audio::FAudioRecordingManager::GetRecordedSoundWave

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 87 · prototype

```
TObjectPtr<USoundWave> Audio::FAudioRecordingManager::GetRecordedSoundWave(const FRecordingManagerSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593083)

<a id="sym-593103"></a>

## Audio::FAudioRecordingManager::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 90 · prototype

```
bool Audio::FAudioRecordingManager::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 InDeviceIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0594.md#sym-593090)

Комментарий исходника

```
Returns the audio capture device information at the given index.
```

<a id="sym-593104"></a>

## Audio::FAudioRecordingManager::GetCaptureDevicesAvailable

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 93 · prototype

```
bool Audio::FAudioRecordingManager::GetCaptureDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-0594.md#sym-593092)

Комментарий исходника

```
Returns the total amount of audio devices.
```

<a id="sym-593105"></a>

## Audio::FAudioRecordingManager::ProcessRecordedData

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 107 · prototype

```
void Audio::FAudioRecordingManager::ProcessRecordedData(const FRecordingManagerSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593084)

Комментарий исходника

```
Called after recording to handle processing of recorded data (SRC, de-interleaving, apply gain, etc.)
```

<a id="sym-593106"></a>

## Audio::FAudioRecordingManager::DeinterleaveRecordedData

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 110 · prototype

```
void Audio::FAudioRecordingManager::DeinterleaveRecordedData()
```

[Разбор связанной реализации](symbols-0594.md#sym-593085)

Комментарий исходника

```
Deinterleave recorded data into discreet channels
```

<a id="sym-593107"></a>

## Audio::FAudioRecordingManager::ApplyGain

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 113 · prototype

```
void Audio::FAudioRecordingManager::ApplyGain(const FRecordingManagerSourceSettings & InSourceSettings,const int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0594.md#sym-593086)

Комментарий исходника

```
Applies the user supplied gain parameter if neccessary to a single channel of audio
```

<a id="sym-593108"></a>

## Audio::FAudioRecordingManager::CreateSoundWaveAsset

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 116 · prototype

```
TObjectPtr<USoundWave> Audio::FAudioRecordingManager::CreateSoundWaveAsset(const FRecordingManagerSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593087)

Комментарий исходника

```
Creates a wave asset for a single channel of audio data
```

<a id="sym-593109"></a>

## Audio::FAudioRecordingManager::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 119 · prototype

```
bool Audio::FAudioRecordingManager::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 & OutDeviceIndex,FString InDeviceId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593091)

Комментарий исходника

```
Returns the device info and index for a given device id
```

<a id="sym-593110"></a>

## Audio::FAudioRecordingManager::GetTimecodeInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Private/AudioRecordingManager.h, строка 122 · prototype

```
FSoundWaveTimecodeInfo Audio::FAudioRecordingManager::GetTimecodeInfo(const FRecordingManagerSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593088)

Комментарий исходника

```
Returns the timecode info for this recording
```

<a id="sym-593111"></a>

## IAudioCaptureEditor::~IAudioCaptureEditor

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 16 · prototype

```
IAudioCaptureEditor::~IAudioCaptureEditor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593112"></a>

## IAudioCaptureEditor::IsReadyToRecord

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 19 · prototype

```
bool IAudioCaptureEditor::IsReadyToRecord()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593113"></a>

## IAudioCaptureEditor::IsRecording

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 22 · prototype

```
bool IAudioCaptureEditor::IsRecording()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593114"></a>

## IAudioCaptureEditor::IsStopped

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 25 · prototype

```
bool IAudioCaptureEditor::IsStopped()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593115"></a>

## IAudioCaptureEditor::Start

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 28 · prototype

```
void IAudioCaptureEditor::Start(const FTakeRecorderAudioSettings & InSettings)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593116"></a>

## IAudioCaptureEditor::Stop

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 31 · prototype

```
void IAudioCaptureEditor::Stop()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593117"></a>

## IAudioCaptureEditor::GetRecordedSoundWave

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 34 · prototype

```
TObjectPtr<USoundWave> IAudioCaptureEditor::GetRecordedSoundWave(const FTakeRecorderAudioSourceSettings & InSourceSettings)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593118"></a>

## IAudioCaptureEditor::GetCaptureDeviceInfo

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 37 · prototype

```
bool IAudioCaptureEditor::GetCaptureDeviceInfo(FTakeRecorderAudioDeviceInfo & OutInfo,int32 DeviceIndex=INDEX_NONE)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593119"></a>

## IAudioCaptureEditor::GetCaptureDevicesAvailable

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditor.h, строка 40 · prototype

```
bool IAudioCaptureEditor::GetCaptureDevicesAvailable(TArray<FTakeRecorderAudioDeviceInfo> & OutDevices)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593120"></a>

## IAudioCaptureEditorModule::RegisterAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditorModule.h, строка 22 · prototype

```
FDelegateHandle IAudioCaptureEditorModule::RegisterAudioRecorder(const TFunction<TUniquePtr<IAudioCaptureEditor> ()> & FactoryFunction)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593121"></a>

## IAudioCaptureEditorModule::UnregisterAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditorModule.h, строка 28 · prototype

```
void IAudioCaptureEditorModule::UnregisterAudioRecorder(FDelegateHandle RegisteredHandle)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593122"></a>

## IAudioCaptureEditorModule::HasAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditorModule.h, строка 34 · prototype

```
bool IAudioCaptureEditorModule::HasAudioRecorder() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593123"></a>

## IAudioCaptureEditorModule::CreateAudioRecorder

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/Public/IAudioCaptureEditorModule.h, строка 41 · prototype

```
TUniquePtr<IAudioCaptureEditor> IAudioCaptureEditorModule::CreateAudioRecorder() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-593124"></a>

## AudioModulation::FAudioModulationManager::FAudioModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 43 · function

```
AudioModulation::FAudioModulationManager::FAudioModulationManager()
```

AST · строки 43–46

```
44 Инициализирует — : ModSystem(new FAudioModulationSystem())
45 Пустое тело функции.
```

<a id="sym-593125"></a>

## AudioModulation::FAudioModulationManager::~FAudioModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 48 · function

```
AudioModulation::FAudioModulationManager::~FAudioModulationManager()
```

AST · строки 48–51

```
50 Операция — delete ModSystem
```

<a id="sym-593126"></a>

## AudioModulation::FAudioModulationManager::Initialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 53 · function

```
void AudioModulation::FAudioModulationManager::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

Передаёт управление ModSystem->Initialize с аргументами InitializationParams. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ModSystem->Initialize(InitializationParams)
```

<a id="sym-593127"></a>

## AudioModulation::FAudioModulationManager::OnAuditionEnd

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 58 · function

```
void AudioModulation::FAudioModulationManager::OnAuditionEnd()
```

Передаёт управление ModSystem->OnAuditionEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ModSystem->OnAuditionEnd()
```

<a id="sym-593128"></a>

## AudioModulation::FAudioModulationManager::GetControlBusAssetPath

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 63 · function

```
void AudioModulation::FAudioModulationManager::GetControlBusAssetPath(TArray<FTopLevelAssetPath> & OutClassNames)
```

AST · строки 63–66

```
65 Вызывает OutClassNames.Add(USoundControlBus::StaticClass()->GetClassPathName())
```

<a id="sym-593129"></a>

## AudioModulation::FAudioModulationManager::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 68 · function

```
void AudioModulation::FAudioModulationManager::ActivateBus(const USoundControlBus & InBus)
```

AST с фрагментами · строки 68–75

```
70 Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "FAudioModulationManager::ActivateBus is deprecated. Use UAudioModulationDestination API (see SetModulator) instead to enforce bus lifetime")
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->ActivateBus(InBus);
74 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593130"></a>

## AudioModulation::FAudioModulationManager::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 77 · function

```
void AudioModulation::FAudioModulationManager::ActivateBusMix(const USoundControlBusMix & InBusMix)
```

Передаёт управление ModSystem->ActivateBusMix с аргументами InBusMix. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ModSystem->ActivateBusMix(InBusMix)
```

<a id="sym-593131"></a>

## AudioModulation::FAudioModulationManager::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 82 · function

```
void AudioModulation::FAudioModulationManager::ActivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST с фрагментами · строки 82–89

```
84 Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "FAudioModulationManager::ActivateGenerator is deprecated. Use UAudioModulationDestination API (see SetModulator) instead to enforce generator lifetime")
86 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->ActivateGenerator(InGenerator);
88 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593132"></a>

## AudioModulation::FAudioModulationManager::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 91 · function

```
USoundControlBusMix * AudioModulation::FAudioModulationManager::CreateBusMixFromValue(FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime,float ReleaseTime,UObject * InOuter)
```

Возвращает результат ModSystem->CreateBusMixFromValue с аргументами Name, Buses, Value, AttackTime, ReleaseTime, InOuter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает ModSystem->CreateBusMixFromValue(Name, Buses, Value, AttackTime, ReleaseTime, InOuter)
```

<a id="sym-593133"></a>

## AudioModulation::FAudioModulationManager::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 96 · function

```
void AudioModulation::FAudioModulationManager::DeactivateBus(const USoundControlBus & InBus)
```

AST с фрагментами · строки 96–103

```
98 Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "FAudioModulationManager::DeactivateBus is deprecated. Use UAudioModulationDestination API (see ClearModulator) instead to enforce bus lifetime.")
100 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->DeactivateBus(InBus);
102 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593134"></a>

## AudioModulation::FAudioModulationManager::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 105 · function

```
void AudioModulation::FAudioModulationManager::DeactivateBusMix(const USoundControlBusMix & InBusMix)
```

Передаёт управление ModSystem->DeactivateBusMix с аргументами InBusMix. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает ModSystem->DeactivateBusMix(InBusMix)
```

<a id="sym-593135"></a>

## AudioModulation::FAudioModulationManager::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 110 · function

```
void AudioModulation::FAudioModulationManager::DeactivateBusMixByID(const uint32 ID)
```

Передаёт управление ModSystem->DeactivateBusMixByID с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает ModSystem->DeactivateBusMixByID(ID)
```

<a id="sym-593136"></a>

## AudioModulation::FAudioModulationManager::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 115 · function

```
void AudioModulation::FAudioModulationManager::DeactivateAllBusMixes()
```

Передаёт управление ModSystem->DeactivateAllBusMixes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает ModSystem->DeactivateAllBusMixes()
```

<a id="sym-593137"></a>

## AudioModulation::FAudioModulationManager::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 120 · function

```
void AudioModulation::FAudioModulationManager::DeactivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST с фрагментами · строки 120–127

```
122 Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "FAudioModulationManager::DeactivateGenerator is deprecated. Use UAudioModulationDestination API (see ClearModulator) instead to enforce generator lifetime")
124 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->DeactivateGenerator(InGenerator);
126 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593138"></a>

## AudioModulation::FAudioModulationManager::IsBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 129 · function

```
bool AudioModulation::FAudioModulationManager::IsBusMixActive(const USoundControlBusMix & InBusMix)
```

Возвращает результат ModSystem->IsControlBusMixActive с аргументами InBusMix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает ModSystem->IsControlBusMixActive(InBusMix)
```

<a id="sym-593139"></a>

## AudioModulation::FAudioModulationManager::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 135 · function

```
void AudioModulation::FAudioModulationManager::SetDebugBusFilter(const FString * InNameFilter)
```

Передаёт управление ModSystem->SetDebugBusFilter с аргументами InNameFilter. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает ModSystem->SetDebugBusFilter(InNameFilter)
```

<a id="sym-593140"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 140 · function

```
void AudioModulation::FAudioModulationManager::SetDebugGeneratorFilter(const FString * InFilter)
```

Передаёт управление ModSystem->SetDebugGeneratorFilter с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает ModSystem->SetDebugGeneratorFilter(InFilter)
```

<a id="sym-593141"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 145 · function

```
void AudioModulation::FAudioModulationManager::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

Передаёт управление ModSystem->SetDebugGeneratorTypeFilter с аргументами InFilter, bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ModSystem->SetDebugGeneratorTypeFilter(InFilter, bInIsEnabled)
```

<a id="sym-593142"></a>

## AudioModulation::FAudioModulationManager::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 150 · function

```
void AudioModulation::FAudioModulationManager::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

Передаёт управление ModSystem->SetDebugActiveMixesEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает ModSystem->SetDebugActiveMixesEnabled(bInIsEnabled)
```

<a id="sym-593143"></a>

## AudioModulation::FAudioModulationManager::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 155 · function

```
void AudioModulation::FAudioModulationManager::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

Передаёт управление ModSystem->SetDebugActiveGlobalMixesEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает ModSystem->SetDebugActiveGlobalMixesEnabled(bInIsEnabled)
```

<a id="sym-593144"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 160 · function

```
void AudioModulation::FAudioModulationManager::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

Передаёт управление ModSystem->SetDebugGeneratorsEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает ModSystem->SetDebugGeneratorsEnabled(bInIsEnabled)
```

<a id="sym-593145"></a>

## AudioModulation::FAudioModulationManager::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 165 · function

```
void AudioModulation::FAudioModulationManager::SetDebugMatrixEnabled(bool bInIsEnabled)
```

Передаёт управление ModSystem->SetDebugMatrixEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает ModSystem->SetDebugMatrixEnabled(bInIsEnabled)
```

<a id="sym-593146"></a>

## AudioModulation::FAudioModulationManager::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 170 · function

```
void AudioModulation::FAudioModulationManager::SetDebugMixFilter(const FString * InNameFilter)
```

Передаёт управление ModSystem->SetDebugMixFilter с аргументами InNameFilter. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает ModSystem->SetDebugMixFilter(InNameFilter)
```

<a id="sym-593147"></a>

## AudioModulation::FAudioModulationManager::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 177 · function

```
void AudioModulation::FAudioModulationManager::SaveMixToProfile(const USoundControlBusMix & InBusMix,const int32 InProfileIndex)
```

Передаёт управление ModSystem->SaveMixToProfile с аргументами InBusMix, InProfileIndex. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает ModSystem->SaveMixToProfile(InBusMix, InProfileIndex)
```

<a id="sym-593148"></a>

## AudioModulation::FAudioModulationManager::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 182 · function

```
TArray<FSoundControlBusMixStage> AudioModulation::FAudioModulationManager::LoadMixFromProfile(const int32 InProfileIndex,USoundControlBusMix & OutBusMix)
```

Возвращает результат ModSystem->LoadMixFromProfile с аргументами InProfileIndex, OutBusMix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает ModSystem->LoadMixFromProfile(InProfileIndex, OutBusMix)
```

<a id="sym-593149"></a>

## AudioModulation::FAudioModulationManager::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 187 · function

```
void AudioModulation::FAudioModulationManager::UpdateMix(const TArray<FSoundControlBusMixStage> & InStages,USoundControlBusMix & InOutMix,bool bInUpdateObject,float InFadeTime,double Duration,bool bRetriggerOnActivation)
```

Передаёт управление ModSystem->UpdateMix с аргументами InStages, InOutMix, bInUpdateObject, InFadeTime, Duration, bRetriggerOnActivation. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает ModSystem->UpdateMix(InStages, InOutMix, bInUpdateObject, InFadeTime, Duration, bRetriggerOnActivation)
```

<a id="sym-593150"></a>

## AudioModulation::FAudioModulationManager::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 192 · function

```
void AudioModulation::FAudioModulationManager::UpdateMix(const USoundControlBusMix & InMix,float InFadeTime)
```

Передаёт управление ModSystem->UpdateMix с аргументами InMix, InFadeTime. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает ModSystem->UpdateMix(InMix, InFadeTime)
```

<a id="sym-593151"></a>

## AudioModulation::FAudioModulationManager::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 197 · function

```
void AudioModulation::FAudioModulationManager::UpdateMixByFilter(const FString & InAddressFilter,const TSubclassOf<USoundModulationParameter> & InParamClassFilter,USoundModulationParameter * InParamFilter,float Value,float FadeTime,USoundControlBusMix & InOutMix,bool bInUpdateObject)
```

Передаёт управление ModSystem->UpdateMixByFilter с аргументами InAddressFilter, InParamClassFilter, InParamFilter, Value, FadeTime, InOutMix, bInUpdateObject. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает ModSystem->UpdateMixByFilter(InAddressFilter, InParamClassFilter, InParamFilter, Value, FadeTime, InOutMix, bInUpdateObject)
```

<a id="sym-593152"></a>

## AudioModulation::FAudioModulationManager::SoloBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 202 · function

```
void AudioModulation::FAudioModulationManager::SoloBusMix(const USoundControlBusMix & InBusMix)
```

Передаёт управление ModSystem->SoloBusMix с аргументами InBusMix. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает ModSystem->SoloBusMix(InBusMix)
```

<a id="sym-593153"></a>

## AudioModulation::FAudioModulationManager::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 207 · function

```
void AudioModulation::FAudioModulationManager::SetGlobalBusMixValue(USoundControlBus & InBus,float InValue,float InFadeTime)
```

Передаёт управление ModSystem->SetGlobalBusMixValue с аргументами InBus, InValue, InFadeTime. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает ModSystem->SetGlobalBusMixValue(InBus, InValue, InFadeTime)
```

<a id="sym-593154"></a>

## AudioModulation::FAudioModulationManager::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 212 · function

```
void AudioModulation::FAudioModulationManager::ClearGlobalBusMixValue(const USoundControlBus & InBus,float InFadeTime)
```

Передаёт управление ModSystem->ClearGlobalBusMixValue с аргументами InBus, InFadeTime. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает ModSystem->ClearGlobalBusMixValue(InBus, InFadeTime)
```

<a id="sym-593155"></a>

## AudioModulation::FAudioModulationManager::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 217 · function

```
void AudioModulation::FAudioModulationManager::ClearAllGlobalBusMixValues(float InFadeTime)
```

Передаёт управление ModSystem->ClearAllGlobalBusMixValues с аргументами InFadeTime. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает ModSystem->ClearAllGlobalBusMixValues(InFadeTime)
```

<a id="sym-593156"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 222 · function

```
float AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe(uint32 ModulationID)
```

AST · строки 222–227

```
224 Объявляет — float OutValue = 1.0f;
225 Вызывает ModSystem->GetModulatorValueThreadSafe(ModulationID, OutValue)
226 Возвращает OutValue
```

<a id="sym-593157"></a>

## AudioModulation::FAudioModulationManager::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 230 · function

```
bool AudioModulation::FAudioModulationManager::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Возвращает результат ModSystem->OnPostHelp с аргументами ViewportClient, Stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает ModSystem->OnPostHelp(ViewportClient, Stream)
```

<a id="sym-593158"></a>

## AudioModulation::FAudioModulationManager::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 235 · function

```
int32 AudioModulation::FAudioModulationManager::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

Возвращает результат ModSystem->OnRenderStat с аргументами Viewport, Canvas, X, Y, Font, ViewLocation, ViewRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает ModSystem->OnRenderStat(Viewport, Canvas, X, Y, Font, ViewLocation, ViewRotation)
```

<a id="sym-593159"></a>

## AudioModulation::FAudioModulationManager::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 240 · function

```
bool AudioModulation::FAudioModulationManager::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Возвращает результат ModSystem->OnToggleStat с аргументами ViewportClient, Stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает ModSystem->OnToggleStat(ViewportClient, Stream)
```

<a id="sym-593160"></a>

## AudioModulation::FAudioModulationManager::ProcessModulators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 246 · function

```
void AudioModulation::FAudioModulationManager::ProcessModulators(const double InElapsed)
```

AST · строки 246–253

```
248 Если (!AudioModulationCVars::bAudioModulationEnabledCVar)
250   Завершает вызов без значения
252 Вызывает ModSystem->ProcessModulators(InElapsed)
```

<a id="sym-593161"></a>

## AudioModulation::FAudioModulationManager::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 255 · function

```
void AudioModulation::FAudioModulationManager::RegisterModulator(Audio::FModulatorHandleId InHandleId,Audio::FModulatorId InModulatorId)
```

Передаёт управление ModSystem->RegisterModulator с аргументами InHandleId, InModulatorId. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает ModSystem->RegisterModulator(InHandleId, InModulatorId)
```

<a id="sym-593162"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 260 · function

```
bool AudioModulation::FAudioModulationManager::GetModulatorValue(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Возвращает результат ModSystem->GetModulatorValue с аргументами ModulatorHandle, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает ModSystem->GetModulatorValue(ModulatorHandle, OutValue)
```

<a id="sym-593163"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 265 · function

```
bool AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Возвращает результат ModSystem->GetModulatorValueThreadSafe с аргументами ModulatorHandle, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает ModSystem->GetModulatorValueThreadSafe(ModulatorHandle, OutValue)
```

<a id="sym-593164"></a>

## AudioModulation::FAudioModulationManager::GetSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 270 · function

```
FAudioModulationSystem & AudioModulation::FAudioModulationManager::GetSystem()
```

Границы Ctags · строки 270–274

```
272 Вызывает check(ModSystem)
273 Возвращает *ModSystem
```

<a id="sym-593165"></a>

## AudioModulation::FAudioModulationManager::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 276 · function

```
void AudioModulation::FAudioModulationManager::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

Передаёт управление ModSystem->UnregisterModulator с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает ModSystem->UnregisterModulator(InHandle)
```

<a id="sym-593166"></a>

## AudioModulation::FAudioModulationManager::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 281 · function

```
void AudioModulation::FAudioModulationManager::UpdateModulator(const USoundModulatorBase & InModulator)
```

Передаёт управление ModSystem->UpdateModulator с аргументами InModulator. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает ModSystem->UpdateModulator(InModulator)
```

<a id="sym-593167"></a>

## AudioModulation::GetDeviceModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 286 · function

```
FAudioModulationManager * AudioModulation::GetDeviceModulationManager(Audio::FDeviceId InDeviceId)
```

AST · строки 286–305

```
288 Объявляет — FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get();
289 Если (ensure(DeviceManager))
291   Объявляет — FAudioDevice* AudioDevice = DeviceManager->GetAudioDeviceRaw(InDeviceId);
292   Если (ensure(AudioDevice))
294     Если (AudioDevice->IsModulationPluginEnabled())
296       Если (IAudioModulationManager* Modulation = AudioDevice->ModulationInterface.Get())
298         Возвращает static_cast<FAudioModulationManager*>(Modulation)
304 Возвращает nullptr
```

<a id="sym-593168"></a>

## AudioModulation::IterateModulationManagers

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 307 · function

```
void AudioModulation::IterateModulationManagers(TFunctionRef<void (FAudioModulationManager &)> InFunction)
```

AST · строки 307–321

```
309 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
311   Объявляет — TArray<FAudioDevice*> Devices = DeviceManager->GetAudioDevices();
312   Вызывает DeviceManager->IterateOverAllDevices([ModFunction = MoveTemp(InFunction)](Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice) { if (AudioDevice && AudioDevice->IsModulationPluginEnabled() && AudioDevice->ModulationInterface.IsValid()) { auto ModulationInterface = static_cast<AudioModulation::FAudioModulationManager*>(AudioDevice->ModulationInterface.Get()); ModFunction(*ModulationInterface); } })
```

<a id="sym-593169"></a>

## AudioModulation::IterateModulationManagers::__anonf94f8eac0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 313 · function

```
AudioModulation::IterateModulationManagers::__anonf94f8eac0102(Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 313–319

```
312 Захват лямбды — [ModFunction = MoveTemp(InFunction)]
314 Если (AudioDevice && AudioDevice->IsModulationPluginEnabled() && AudioDevice->ModulationInterface.IsValid())
316   Объявляет — auto ModulationInterface = static_cast<AudioModulation::FAudioModulationManager*>(AudioDevice->ModulationInterface.Get());
317   Вызывает ModFunction(*ModulationInterface)
```

<a id="sym-593170"></a>

## FAudioModulationPluginFactory::CreateNewModulationPlugin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 324 · function

```
TAudioModulationPtr FAudioModulationPluginFactory::CreateNewModulationPlugin(FAudioDevice * OwningDevice)
```

AST · строки 324–327

```
326 Возвращает TAudioModulationPtr(new AudioModulation::FAudioModulationManager())
```

<a id="sym-593171"></a>

## FAudioModulationModule::StartupModule

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 329 · function

```
void FAudioModulationModule::StartupModule()
```

AST с фрагментами · строки 329–350

```
331 Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
332 Вызывает IModularFeatures::Get().RegisterModularFeature(FAudioModulationPluginFactory::GetModularFeatureName(), &ModulationPluginFactory)
334 Если (const UAudioModulationSettings* ModulationSettings = GetDefault<UAudioModulationSettings>())
336   Вызывает ModulationSettings->RegisterParameters()
339 Ветка препроцессора — #if WITH_AUDIOMODULATION_METASOUND_SUPPORT
340   Вызывает UE_LOGF(LogAudioModulation, Log, "Registering Modulation MetaSound Nodes...")
344   Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundEngine")
346   Операция — METASOUND_REGISTER_ITEMS_IN_MODULE
349 Вызывает UE_LOGF(LogAudioModulation, Log, "Audio Modulation Initialized")
```

<a id="sym-593172"></a>

## FAudioModulationModule::ShutdownModule

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 352 · function

```
void FAudioModulationModule::ShutdownModule()
```

AST с фрагментами · строки 352–363

```
354 Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
355 Вызывает IModularFeatures::Get().UnregisterModularFeature(FAudioModulationPluginFactory::GetModularFeatureName(), &ModulationPluginFactory)
357 Ветка препроцессора — #if WITH_AUDIOMODULATION_METASOUND_SUPPORT
358   Вызывает UE_LOGF(LogAudioModulation, Log, "Unregistering Modulation MetaSound Nodes...")
359   Операция — METASOUND_UNREGISTER_ITEMS_IN_MODULE
362 Вызывает UE_LOGF(LogAudioModulation, Log, "Audio Modulation Shutdown")
```

<a id="sym-593173"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulation.cpp, строка 368 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(FAudioModulationModule,AudioModulation)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-593174"></a>

## AudioModulation::Debug::UpdateObjectFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 29 · function

```
void AudioModulation::Debug::UpdateObjectFilter(const TArray<FString> & Args,UWorld * World,FDebugViewUpdateFunction InUpdateViewFunc)
```

AST · строки 29–56

```
31 Если (!World)
33   Завершает вызов без значения
36 Объявляет — const FString* FilterString = nullptr;
37 Если (Args.Num() > 0)
39   Записывает в FilterString значение &Args[0]
42 Объявляет — FAudioDeviceHandle DeviceHandle = World->GetAudioDevice();
43 Если (DeviceHandle.IsValid())
45   Если (GEngine)
47     Вызывает GEngine->Exec(World, TEXT("au.Debug.Modulation 1"))
50   Если (IAudioModulationManager* Modulation = DeviceHandle->ModulationInterface.Get())
52     Объявляет — FAudioModulationManager& ModulationImpl = *static_cast<FAudioModulationManager*>(Modulation);
53     Вызывает InUpdateViewFunc(ModulationImpl, FilterString)
```

<a id="sym-593175"></a>

## __anon6b0527510102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 74 · function

```
__anon6b0527510102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — []
75 Объявляет — using namespace AudioModulation;
76 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { InModulation.SetDebugBusFilter(InFilter); })
```

<a id="sym-593176"></a>

## __anon6b0527510102::__anon6b0527510202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 77 · function

```
__anon6b0527510102::__anon6b0527510202(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Вызывает InModulation.SetDebugBusFilter(InFilter)
```

<a id="sym-593177"></a>

## __anon6b0527510302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 87 · function

```
__anon6b0527510302(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 87–93

```
86 Захват лямбды — []
88 Объявляет — using namespace AudioModulation;
89 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { InModulation.SetDebugMixFilter(InFilter); })
```

<a id="sym-593178"></a>

## __anon6b0527510302::__anon6b0527510402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 90 · function

```
__anon6b0527510302::__anon6b0527510402(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Вызывает InModulation.SetDebugMixFilter(InFilter)
```

<a id="sym-593179"></a>

## __anon6b0527510502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 100 · function

```
__anon6b0527510502(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 100–110

```
99 Захват лямбды — []
101 Объявляет — using namespace AudioModulation;
102 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { if (InFilter) { const bool bEnabled = InFilter->ToBool(); InModulation.SetDebugMatrixEnabled(bEnabled); } })
```

<a id="sym-593180"></a>

## __anon6b0527510502::__anon6b0527510602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 103 · function

```
__anon6b0527510502::__anon6b0527510602(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 103–109

```
102 Захват лямбды — []
104 Если (InFilter)
106   Объявляет — const bool bEnabled = InFilter->ToBool();
107   Вызывает InModulation.SetDebugMatrixEnabled(bEnabled)
```

<a id="sym-593181"></a>

## __anon6b0527510702

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 117 · function

```
__anon6b0527510702(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — []
118 Объявляет — using namespace AudioModulation;
120 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { InModulation.SetDebugGeneratorFilter(InFilter); })
```

<a id="sym-593182"></a>

## __anon6b0527510702::__anon6b0527510802

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 121 · function

```
__anon6b0527510702::__anon6b0527510802(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Вызывает InModulation.SetDebugGeneratorFilter(InFilter)
```

<a id="sym-593183"></a>

## __anon6b0527510902

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 132 · function

```
__anon6b0527510902(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 132–144

```
131 Захват лямбды — []
133 Объявляет — using namespace AudioModulation;
135 Объявляет — bool bEnabled = true;
136 Если (Args.Num() > 1)
138   Записывает в bEnabled значение Args[1].ToBool()
140 Вызывает Debug::UpdateObjectFilter(Args, World, [bEnabled](FAudioModulationManager& InModulation, const FString* InFilter) { InModulation.SetDebugGeneratorTypeFilter(InFilter, bEnabled); })
```

<a id="sym-593184"></a>

## __anon6b0527510902::__anon6b0527510a02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 141 · function

```
__anon6b0527510902::__anon6b0527510a02(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [bEnabled]
142 Вызывает InModulation.SetDebugGeneratorTypeFilter(InFilter, bEnabled)
```

<a id="sym-593185"></a>

## __anon6b0527510b02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 151 · function

```
__anon6b0527510b02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 151–161

```
150 Захват лямбды — []
152 Объявляет — using namespace AudioModulation;
153 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { if (InFilter) { const bool bEnabled = InFilter->ToBool(); InModulation.SetDebugGeneratorsEnabled(bEnabled); } })
```

<a id="sym-593186"></a>

## __anon6b0527510b02::__anon6b0527510c02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 154 · function

```
__anon6b0527510b02::__anon6b0527510c02(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — []
155 Если (InFilter)
157   Объявляет — const bool bEnabled = InFilter->ToBool();
158   Вызывает InModulation.SetDebugGeneratorsEnabled(bEnabled)
```

<a id="sym-593187"></a>

## __anon6b0527510d02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 169 · function

```
__anon6b0527510d02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 169–179

```
168 Захват лямбды — []
170 Объявляет — using namespace AudioModulation;
171 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { if (InFilter) { const bool bEnabled = InFilter->ToBool(); InModulation.SetDebugActiveMixesEnabled(bEnabled); } })
```

<a id="sym-593188"></a>

## __anon6b0527510d02::__anon6b0527510e02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 172 · function

```
__anon6b0527510d02::__anon6b0527510e02(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 172–178

```
171 Захват лямбды — []
173 Если (InFilter)
175   Объявляет — const bool bEnabled = InFilter->ToBool();
176   Вызывает InModulation.SetDebugActiveMixesEnabled(bEnabled)
```

<a id="sym-593189"></a>

## __anon6b0527510f02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 186 · function

```
__anon6b0527510f02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 186–196

```
185 Захват лямбды — []
187 Объявляет — using namespace AudioModulation;
188 Вызывает Debug::UpdateObjectFilter(Args, World, [](FAudioModulationManager& InModulation, const FString* InFilter) { if (InFilter) { const bool bEnabled = InFilter->ToBool(); InModulation.SetDebugActiveGlobalMixesEnabled(bEnabled); } })
```

<a id="sym-593190"></a>

## __anon6b0527510f02::__anon6b0527511002

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 189 · function

```
__anon6b0527510f02::__anon6b0527511002(FAudioModulationManager& InModulation, const FString* InFilter)
```

Лямбда AST · строки 189–195

```
188 Захват лямбды — []
190 Если (InFilter)
192   Объявляет — const bool bEnabled = InFilter->ToBool();
193   Вызывает InModulation.SetDebugActiveGlobalMixesEnabled(bEnabled)
```

<a id="sym-593191"></a>

## AudioModulation::Debug::GetUnitRenderColor

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 205 · function

```
FColor AudioModulation::Debug::GetUnitRenderColor(const float Value)
```

AST · строки 205–210

```
207 Возвращает Value > 1.0f || Value < 0.0f ? FColor::Red : FColor::Green
```

<a id="sym-593192"></a>

## AudioModulation::Debug::RenderStatGenerators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 212 · function

```
int32 AudioModulation::Debug::RenderStatGenerators(const FString & Name,const FGeneratorDebugInfo & GeneratorDebugInfo,int32 CellWidth,FCanvas & Canvas,int32 X,int32 Y,const UFont & Font)
```

AST · строки 212–261

```
214 Объявляет — int32 Height = 12;
215 Объявляет — int32 Width = 12;
216 Вызывает Font.GetStringHeightAndWidth(TEXT("@"), Height, Width)
218 Обновляет Y операцией += с Height
219 Обновляет X операцией += с XIndent
221 Вызывает Canvas.DrawShadowedString(X, Y, *(Name + TEXT(":")), &Font, FColor::Red)
222 Обновляет Y операцией += с Height
226 Объявляет — int32 RowX = X;
227 Перебор — for (const FString& Category : GeneratorDebugInfo.Categories)
229   Вызывает Canvas.DrawShadowedString(RowX, Y, *Category, &Font, FColor::White)
230   Обновляет RowX операцией += с Width * CellWidth
235 Перебор — for (const FGeneratorDebugInfo::FInstanceValues& InstanceValues : GeneratorDebugInfo.FilteredInstances)
237   Обновляет Y операцией += с Height
239   Объявляет — int32 RowX = X;
242   Вызывает ensure(InstanceValues.Num() == GeneratorDebugInfo.Categories.Num())
244   Перебор — for (const FString& Value : InstanceValues)
246     Объявляет — FString DisplayValue = Value.Left(MaxNameLength);
247     Если (DisplayValue.Len() < MaxNameLength)
249       Записывает в DisplayValue значение DisplayValue.RightPad(MaxNameLength - DisplayValue.Len())
252     Вызывает Canvas.DrawShadowedString(RowX, Y, *DisplayValue, &Font, FColor::Green)
253     Обновляет RowX операцией += с Width * CellWidth
258 Обновляет Y операцией += с Height * 2
260 Возвращает Y
```

<a id="sym-593193"></a>

## AudioModulation::Debug::RenderStatMixMatrix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 263 · function

```
int32 AudioModulation::Debug::RenderStatMixMatrix(const TArray<FControlBusMixDebugInfo> & FilteredMixes,const TArray<FControlBusDebugInfo> & FilteredBuses,FCanvas & Canvas,int32 X,int32 Y,const UFont & Font)
```

AST · строки 263–402

```
265 Объявляет — int32 Height = 12;
266 Объявляет — int32 Width = 12;
267 Вызывает Font.GetStringHeightAndWidth(TEXT("@"), Height, Width)
268 Обновляет X операцией += с XIndent
270 Вызывает Canvas.DrawShadowedString(X, Y, TEXT("Bus Mix Matrix:"), &Font, FColor::Red)
271 Обновляет Y операцией += с Height
274 Объявляет — static const FString MixSubTotalHeader = TEXT("Mix");
275 Объявляет — static const FString GeneratorsSubTotalHeader = TEXT("Generators");
276 Объявляет — static const FString TotalHeader = TEXT("Final");
277 Объявляет — static const TArray<int32> StaticCellWidths = { GeneratorsSubTotalHeader.Len(), MixSubTotalHeader.Len(), TotalHeader.Len(), 14 /* Minimum width due to value strings X.XXXX(X.XXXX) */ };
285 Объявляет — int32 CellWidth = FMath::Max(StaticCellWidths);
286 Перебор — for (const FControlBusMixDebugInfo& BusMix : FilteredMixes)
288   Записывает в CellWidth значение FMath::Max(CellWidth, BusMix.Name.Len())
290 Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
292   Записывает в CellWidth значение FMath::Max(CellWidth, Bus.Name.Len())
296 Объявляет — int32 RowX = X;
297 Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
299   Объявляет — FString Name = Bus.Name.Left(MaxNameLength);
300   Обновляет Name операцией += с FString::Printf(TEXT(" (%u)"), Bus.RefCount)
302   Если (Name.Len() < MaxNameLength)
304     Записывает в Name значение Name.RightPad(MaxNameLength - Name.Len())
307   Обновляет RowX операцией += с Width * CellWidth
308   Вызывает Canvas.DrawShadowedString(RowX, Y, *Name, &Font, FColor::White)
312 Объявляет — int32 ColumnY = Y;
313 Перебор — for (const FControlBusMixDebugInfo& BusMix : FilteredMixes)
315   Объявляет — FString Name = BusMix.Name.Left(MaxNameLength);
316   Обновляет Name операцией += с FString::Printf(TEXT(" (%u)"), BusMix.RefCount)
318   Если (Name.Len() < MaxNameLength)
320     Записывает в Name значение Name.RightPad(MaxNameLength - Name.Len())
323   Обновляет ColumnY операцией += с Height
324   Вызывает Canvas.DrawShadowedString(X, ColumnY, *Name, &Font, FColor::White)
328 Записывает в RowX значение X
329 Записывает в ColumnY значение Y
330 Перебор — for (const FControlBusMixDebugInfo& BusMix : FilteredMixes)
332   Обновляет ColumnY операцией += с Height
333   Записывает в RowX значение X
335   Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
337     Обновляет RowX операцией += с Width * CellWidth
339     Объявляет — float Target = Bus.DefaultValue;
340     Объявляет — float Value = Bus.DefaultValue;
341     Если (const FControlBusMixStageDebugInfo* Stage = BusMix.Stages.Find(Bus.Id))
343       Записывает в Target значение Stage->TargetValue
344       Записывает в Value значение Stage->CurrentValue
347     Если (Target != Value)
349       Вызывает Canvas.DrawShadowedString(RowX, ColumnY, *FString::Printf(TEXT("%.4f(%.4f)"), Value, Target), &Font, FColor::Green)
351     Иначе
353       Вызывает Canvas.DrawShadowedString(RowX, ColumnY, *FString::Printf(TEXT("%.4f"), Value), &Font, FColor::Green)
358 Обновляет Y операцией += с (FilteredMixes.Num() + 2) * Height
361 Вызывает Canvas.DrawShadowedString(X, Y, *MixSubTotalHeader, &Font, FColor::Yellow)
362 Записывает в RowX значение X
363 Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
365   Обновляет RowX операцией += с Width * CellWidth
367   Объявляет — const float Value = Bus.MixValue;
368   Если (FMath::IsNaN(Value))
370     Вызывает Canvas.DrawShadowedString(RowX, Y, TEXT("N/A"), &Font, FColor::Green)
372   Иначе
374     Объявляет — const FColor Color = Debug::GetUnitRenderColor(Value);
375     Вызывает Canvas.DrawShadowedString(RowX, Y, *FString::Printf(TEXT("%.4f"), Value), &Font, Color)
378 Обновляет Y операцией += с Height
380 Вызывает Canvas.DrawShadowedString(X, Y, *GeneratorsSubTotalHeader, &Font, FColor::Yellow)
381 Записывает в RowX значение X
382 Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
384   Обновляет RowX операцией += с Width * CellWidth
385   Объявляет — const float Value = Bus.GeneratorValue;
386   Объявляет — const FColor Color = Debug::GetUnitRenderColor(Value);
387   Вызывает Canvas.DrawShadowedString(RowX, Y, *FString::Printf(TEXT("%.4f"), Value), &Font, Color)
390 Обновляет Y операцией += с Height
391 Вызывает Canvas.DrawShadowedString(X, Y, *TotalHeader, &Font, FColor::Yellow)
392 Записывает в RowX значение X
393 Перебор — for (const FControlBusDebugInfo& Bus : FilteredBuses)
395   Обновляет RowX операцией += с Width * CellWidth
396   Объявляет — const FColor Color = Debug::GetUnitRenderColor(Bus.Value);
397   Вызывает Canvas.DrawShadowedString(RowX, Y, *FString::Printf(TEXT("%.4f"), Bus.Value), &Font, Color)
399 Обновляет Y операцией += с Height
401 Возвращает Y + Height
```

<a id="sym-593194"></a>

## AudioModulation::Debug::RenderStatActiveMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 404 · function

```
int32 AudioModulation::Debug::RenderStatActiveMixes(const TArray<FControlBusMixDebugInfo> & FilteredMixes,bool bShowGlobalMixes,FCanvas & Canvas,int32 X,int32 Y,const UFont & Font)
```

AST · строки 404–443

```
406 Объявляет — FAudioDevice* AudioDevice = nullptr;
408 Объявляет — int32 Height = 12;
409 Объявляет — int32 Width = 12;
410 Вызывает Font.GetStringHeightAndWidth(TEXT("@"), Height, Width)
411 Вызывает Canvas.DrawShadowedString(X, Y, TEXT("Active Control Bus Mixes:"), &Font, FColor::Green)
412 Обновляет Y операцией += с Height
413 Обновляет X операцией += с XIndent
415 Объявляет — bool bDisplayedBusMixes = false;
417 Если (FilteredMixes.Num() > 0)
419   Записывает в bDisplayedBusMixes значение true
421   Перебор — for (const FControlBusMixDebugInfo& DebugMix : FilteredMixes)
423     Если (!bShowGlobalMixes && DebugMix.bIsGlobal)
425       Переходит к следующей итерации — continue;
428     Объявляет — const FString BusMixInfo = FString::Printf(TEXT("%s - Timer: %.3f - Total Ref Count: %i"), *DebugMix.Name, DebugMix.Timer, DebugMix.RefCount);
429     Объявляет — const FColor& TextColor = (FColor::White);
430     Вызывает Canvas.DrawShadowedString(X, Y, *BusMixInfo, &Font, TextColor)
431     Обновляет Y операцией += с Height
435 Если (!bDisplayedBusMixes)
437   Вызывает Canvas.DrawShadowedString(X, Y, TEXT("None"), &Font, FColor::White)
438   Обновляет Y операцией += с Height
441 Обновляет Y операцией += с Height
442 Возвращает Y
```

<a id="sym-593195"></a>

## AudioModulation::Debug::CompareNames

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 446 · function

```
bool AudioModulation::Debug::CompareNames(const T & A,const T & B)
```

Результат определяет оператор < для левого операнда A.Name и правого операнда B.Name.

AST · строки 446–449

```
448 Возвращает A.Name < B.Name
```

<a id="sym-593196"></a>

## AudioModulation::Debug::FilterDebugInfoArray

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 452 · function

```
void AudioModulation::Debug::FilterDebugInfoArray(const TArray<T> & InArray,const FString & FilterString,int32 MaxCount,TArray<T> & FilteredArray)
```

AST · строки 452–467

```
454 Объявляет — int32 FilteredItemCount = 0;
455 Перебор — for (const T& Item : InArray)
457   Объявляет — const bool Filtered = !FilterString.IsEmpty() && !Item.Name.Contains(FilterString);
458   Если (!Filtered)
460     Вызывает FilteredArray.Add(Item)
461     Если (++FilteredItemCount >= MaxCount)
463       Завершает вызов без значения
```

<a id="sym-593197"></a>

## AudioModulation::Debug::FilterDebugArray

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 470 · function

```
void AudioModulation::Debug::FilterDebugArray(const T & Map,const FString & FilterString,int32 MaxCount,TArray<const U * > & FilteredArray)
```

AST · строки 470–487

```
472 Объявляет — int32 FilteredItemCount = 0;
473 Перебор — for (const auto& IdItemPair : Map)
475   Объявляет — const U& Item = IdItemPair.Value;
476   Объявляет — const bool Filtered = !FilterString.IsEmpty() && !Item.GetName().ToString().Contains(FilterString);
478   Если (!Filtered)
480     Вызывает FilteredArray.Add(&Item)
481     Если (++FilteredItemCount >= MaxCount)
483       Завершает вызов без значения
```

<a id="sym-593198"></a>

## AudioModulation::Debug::FilterDebugMap

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 490 · function

```
void AudioModulation::Debug::FilterDebugMap(const T & Map,const FString & FilterString,int32 MaxCount,TMap<K,const U * > & OutFilteredMap)
```

AST · строки 490–507

```
492 Объявляет — int32 FilteredItemCount = 0;
493 Перебор — for (const TPair<K, U>& IdItemPair : Map)
495   Объявляет — const U& Item = IdItemPair.Value;
496   Объявляет — const bool Filtered = !FilterString.IsEmpty() && !Item.GetName().ToString().Contains(FilterString);
498   Если (!Filtered)
500     Вызывает OutFilteredMap.Add(IdItemPair.Key, &Item)
501     Если (++FilteredItemCount >= MaxCount)
503       Завершает вызов без значения
```

<a id="sym-593199"></a>

## AudioModulation::FAudioModulationDebugger::FAudioModulationDebugger

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 510 · function

```
AudioModulation::FAudioModulationDebugger::FAudioModulationDebugger()
```

AST · строки 510–521

```
511 Инициализирует — : bActive(0) , bShowRenderStatMix(1) , bShowGenerators(0) , bEnableAllGenerators(0) , bShowActiveMixes(0) , bShowGlobalMixes(1) , ElapsedSinceLastUpdate(0.0f)
519 Объявляет — IModularFeatures::FScopedLockModularFeatureList ModularFeatureListLock;
520 Вызывает IModularFeatures::Get().RegisterModularFeature(DebugDataModularFeatureName, this)
```

<a id="sym-593200"></a>

## AudioModulation::FAudioModulationDebugger::~FAudioModulationDebugger

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 523 · function

```
AudioModulation::FAudioModulationDebugger::~FAudioModulationDebugger()
```

AST · строки 523–527

```
525 Объявляет — IModularFeatures::FScopedLockModularFeatureList ModularFeatureListLock;
526 Вызывает IModularFeatures::Get().UnregisterModularFeature(DebugDataModularFeatureName, this)
```

<a id="sym-593201"></a>

## AudioModulation::FAudioModulationDebugger::UpdateDebugData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 529 · function

```
void AudioModulation::FAudioModulationDebugger::UpdateDebugData(double InElapsed,const FReferencedProxies & InRefProxies,Audio::FDeviceId DeviceId)
```

AST · строки 529–677

```
531 Если (!bActive)
533   Записывает в ElapsedSinceLastUpdate значение 0.0f
534   Завершает вызов без значения
537 Обновляет ElapsedSinceLastUpdate операцией += с InElapsed
538 Если (AudioModulationDebugUpdateRateCVar > ElapsedSinceLastUpdate)
540   Завершает вызов без значения
542 Записывает в ElapsedSinceLastUpdate значение 0.0f
545 Объявляет — TArray<FControlBusDebugInfo> RefreshedUnfilteredBuses;
546 Перебор — for (const TTuple<FBusId, FControlBusProxy>& BusProxyMap : InRefProxies.Buses)
548   Объявляет — const FControlBusProxy& Proxy = BusProxyMap.Value;
549   Объявляет — FControlBusDebugInfo DebugInfo;
550   Записывает в DebugInfo.DefaultValue значение Proxy.GetDefaultValue()
551   Записывает в DebugInfo.Id значение Proxy.GetId()
552   Записывает в DebugInfo.GeneratorValue значение Proxy.GetGeneratorValue()
553   Записывает в DebugInfo.MixValue значение Proxy.GetMixValue()
554   Записывает в DebugInfo.Name значение Proxy.GetName().ToString()
555   Записывает в DebugInfo.ParameterName значение Proxy.GetParameterName().ToString()
556   Записывает в DebugInfo.RefCount значение Proxy.GetRefCount()
557   Записывает в DebugInfo.Value значение Proxy.GetValue()
558   Вызывает RefreshedUnfilteredBuses.Add(DebugInfo)
561 Вызывает RefreshedUnfilteredBuses.Sort(&Debug::CompareNames<FControlBusDebugInfo>)
563 Объявляет — TArray<FControlBusDebugInfo> RefreshedFilteredBuses;
564 Объявляет — static const int32 MaxFilteredBuses = 8;
565 Вызывает Debug::FilterDebugInfoArray<FControlBusDebugInfo>(RefreshedUnfilteredBuses, BusStringFilter, MaxFilteredBuses,RefreshedFilteredBuses)
568 Объявляет — FAudioModulationSystem* ModulationSystem = nullptr;
569 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
571   Если (FAudioDeviceHandle DeviceHandle = DeviceManager->GetAudioDevice(DeviceId))
573     Если (IAudioModulationManager* Modulation = DeviceHandle->ModulationInterface.Get())
575       Если (FAudioModulationManager* ModulationManager = static_cast<FAudioModulationManager*>(Modulation))
577         Записывает в ModulationSystem значение &ModulationManager->GetSystem()
584 Объявляет — TArray<FControlBusMixDebugInfo> RefreshedUnfilteredMixes;
585 Объявляет — TArray<FControlBusMixDebugInfo> RefreshedFilteredMixes;
587 Если (ModulationSystem)
589   Объявляет — TMap<FBusMixId, const FModulatorBusMixProxy*> UnfilteredMixProxies;
590   Перебор — for (const TTuple<FBusMixId, FModulatorBusMixProxy>& Pair : InRefProxies.BusMixes)
592     Объявляет — const FModulatorBusMixProxy& Proxy = Pair.Value;
594     Объявляет — FControlBusMixDebugInfo DebugInfo;
595     Записывает в DebugInfo.Name значение Proxy.GetName().ToString()
596     Записывает в DebugInfo.RefCount значение Proxy.GetRefCount()
597     Записывает в DebugInfo.Id значение Pair.Key
598     Записывает в DebugInfo.Timer значение Proxy.GetTimeRemaining()
600     Если (Proxy.Stages.Num() == 1)
602       Объявляет — uint32 BusId = Proxy.Stages.FindArbitraryElement()->Key;
603       Записывает в DebugInfo.bIsGlobal значение ModulationSystem->IsBusMixGlobal(BusId)
606     Перебор — for (const TPair<FBusId, FModulatorBusMixStageProxy>& Stage : Proxy.Stages)
608       Объявляет — FControlBusMixStageDebugInfo StageDebugInfo;
609       Записывает в StageDebugInfo.CurrentValue значение Stage.Value.Value.GetCurrentValue()
610       Записывает в StageDebugInfo.TargetValue значение Stage.Value.Value.TargetValue
611       Вызывает DebugInfo.Stages.Add(Stage.Key, StageDebugInfo)
613     Вызывает RefreshedUnfilteredMixes.Add(DebugInfo)
616   Вызывает RefreshedUnfilteredMixes.Sort(&Debug::CompareNames<FControlBusMixDebugInfo>)
617   Объявляет — static const int32 MaxFilteredMixes = 16;
618   Вызывает Debug::FilterDebugInfoArray<FControlBusMixDebugInfo>(RefreshedUnfilteredMixes, MixStringFilter, MaxFilteredMixes,RefreshedFilteredMixes)
622 Объявляет — static const int32 MaxFilteredGenerators = 8;
623 Объявляет — TArray<const FModulatorGeneratorProxy*> FilteredGeneratorProxies;
624 Вызывает Debug::FilterDebugArray<FGeneratorProxyMap, FModulatorGeneratorProxy>(InRefProxies.Generators, GeneratorStringFilter, MaxFilteredGenerators, FilteredGeneratorProxies)
626 Объявляет — FGeneratorSortMap RefreshedFilteredGenerators;
627 Перебор — for (const FModulatorGeneratorProxy* Proxy : FilteredGeneratorProxies)
629   Объявляет — FGeneratorDebugInfo::FInstanceValues Values = Proxy->GetDebugValues();
630   Объявляет — FGeneratorDebugInfo& DebugInfo = RefreshedFilteredGenerators.FindOrAdd(Proxy->GetDebugName());
631   Вызывает DebugInfo.FilteredInstances.Emplace(MoveTemp(Values))
632   Записывает в DebugInfo.Categories значение Proxy->GetDebugCategories()
635 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([DebuggerPtr = AsWeak(), RefreshedUnfilteredBuses, RefreshedUnfilteredMixes, RefreshedFilteredBuses, RefreshedFilteredMixes, RefreshedFilteredGenerators, DeviceId]() { TSharedPtr<FAudioModulationDebugger> ThisDebugger = DebuggerPtr.Pin(); if (!ThisDebugger.IsValid()) { return; } ThisDebugger->AssociatedDeviceId = DeviceId; ThisDebugger->FilteredBuses = RefreshedFilteredBuses; ThisDebugger->UnfilteredBuses = RefreshedUnfilteredBuses; ThisDebugger->FilteredMixes = RefreshedFilteredMixes; ThisDebugger->UnfilteredMixes = RefreshedUnfilteredMixes; FGeneratorSortMap NewFilteredMap; if (ThisDebugger->bShowGenerators) { NewFilteredMap = RefreshedFilteredGenerators; for (TPair<FString, FGeneratorDebugInfo>& NewInfoPair : NewFilteredMap) { FGeneratorDebugInfo* LastDebugInfo = ThisDebugger->FilteredGeneratorsMap.Find(NewInfoPair.Key); NewInfoPair.Value.bEnabled = ThisDebugger->bEnableAllGenerators || (LastDebugInfo && LastDebugInfo->bEnabled); if (bool* Value = ThisDebugger->RequestedGeneratorUpdate.Find(NewInfoPair.Key)) { NewInfoPair.Value.bEnabled = *Value; } if (!NewInfoPair.Value.bEnabled) { NewInfoPair.Value.FilteredInstances.Reset(); } } ThisDebugger->bEnableAllGenerators = 0; ThisDebugger->RequestedGeneratorUpdate.Reset(); } ThisDebugger->FilteredGeneratorsMap = MoveTemp(NewFilteredMap); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-593202"></a>

## AudioModulation::FAudioModulationDebugger::UpdateDebugData::__anon6b0527511102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 636 · function

```
AudioModulation::FAudioModulationDebugger::UpdateDebugData::__anon6b0527511102()
```

Лямбда AST · строки 636–676

```
635 Захват лямбды — [DebuggerPtr = AsWeak(), RefreshedUnfilteredBuses, RefreshedUnfilteredMixes, RefreshedFilteredBuses, RefreshedFilteredMixes, RefreshedFilteredGenerators, DeviceId]
637 Объявляет — TSharedPtr<FAudioModulationDebugger> ThisDebugger = DebuggerPtr.Pin();
638 Если (!ThisDebugger.IsValid())
640   Завершает вызов без значения
643 Записывает в ThisDebugger->AssociatedDeviceId значение DeviceId
645 Записывает в ThisDebugger->FilteredBuses значение RefreshedFilteredBuses
646 Записывает в ThisDebugger->UnfilteredBuses значение RefreshedUnfilteredBuses
648 Записывает в ThisDebugger->FilteredMixes значение RefreshedFilteredMixes
649 Записывает в ThisDebugger->UnfilteredMixes значение RefreshedUnfilteredMixes
651 Объявляет — FGeneratorSortMap NewFilteredMap;
652 Если (ThisDebugger->bShowGenerators)
654   Записывает в NewFilteredMap значение RefreshedFilteredGenerators
655   Перебор — for (TPair<FString, FGeneratorDebugInfo>& NewInfoPair : NewFilteredMap)
657     Объявляет — FGeneratorDebugInfo* LastDebugInfo = ThisDebugger->FilteredGeneratorsMap.Find(NewInfoPair.Key);
658     Записывает в NewInfoPair.Value.bEnabled значение ThisDebugger->bEnableAllGenerators || (LastDebugInfo && LastDebugInfo->bEnabled)
661     Если (bool* Value = ThisDebugger->RequestedGeneratorUpdate.Find(NewInfoPair.Key))
663       Записывает в NewInfoPair.Value.bEnabled значение *Value
666     Если (!NewInfoPair.Value.bEnabled)
668       Вызывает NewInfoPair.Value.FilteredInstances.Reset()
671   Записывает в ThisDebugger->bEnableAllGenerators значение 0
672   Вызывает ThisDebugger->RequestedGeneratorUpdate.Reset()
675 Записывает в ThisDebugger->FilteredGeneratorsMap значение MoveTemp(NewFilteredMap)
```

<a id="sym-593203"></a>

## AudioModulation::FAudioModulationDebugger::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 679 · function

```
bool AudioModulation::FAudioModulationDebugger::OnPostHelp(FCommonViewportClient & ViewportClient,const TCHAR * Stream)
```

AST · строки 679–693

```
681 Если (GEngine)
683   Объявляет — static const float TimeShowHelp = 10.0f;
684   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("-MixFilter: Substring that filters mixes shown in matrix view"))
685   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("-BusFilter: Substring that filters buses shown in matrix view"))
686   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("-Matrix: Show bus matrix"))
687   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("-GeneratorFilter: Substring that filters Generator types listed"))
688   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("-Generator: Show Generator debug data"))
689   Вызывает GEngine->AddOnScreenDebugMessage(-1, TimeShowHelp, FColor::Yellow, TEXT("stat SoundModulators:"))
692 Возвращает true
```

<a id="sym-593204"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 695 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugBusFilter(const FString * InNameFilter)
```

AST · строки 695–707

```
697 Вызывает check(IsInGameThread())
699 Если (InNameFilter)
701   Записывает в BusStringFilter значение *InNameFilter
703 Иначе
705   Вызывает BusStringFilter.Reset()
```

<a id="sym-593205"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 709 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugMatrixEnabled(bool bInIsEnabled)
```

Выполняет присваивание bShowRenderStatMix из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 709–712

```
711 Записывает в bShowRenderStatMix значение bInIsEnabled
```

<a id="sym-593206"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 714 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugMixFilter(const FString * InNameFilter)
```

AST · строки 714–726

```
716 Вызывает check(IsInGameThread())
718 Если (InNameFilter)
720   Записывает в MixStringFilter значение *InNameFilter
722 Иначе
724   Вызывает MixStringFilter.Reset()
```

<a id="sym-593207"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 728 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

AST · строки 728–734

```
730 Вызывает check(IsInGameThread())
732 Записывает в bShowGenerators значение bInIsEnabled
733 Записывает в bEnableAllGenerators значение 1
```

<a id="sym-593208"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 736 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorFilter(const FString * InFilter)
```

AST · строки 736–749

```
738 Вызывает check(IsInGameThread())
740 Если (InFilter)
742   Записывает в bShowGenerators значение 1
743   Записывает в GeneratorStringFilter значение *InFilter
745 Иначе
747   Вызывает GeneratorStringFilter.Reset()
```

<a id="sym-593209"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 751 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

AST · строки 751–768

```
753 Вызывает check(IsInGameThread())
755 Если (InFilter)
757   Обновляет bShowGenerators операцией |= с bInIsEnabled
758   Вызывает RequestedGeneratorUpdate.Add(*InFilter, bInIsEnabled)
760 Иначе
762   Записывает в bShowGenerators значение bInIsEnabled
763   Если (bInIsEnabled)
765     Записывает в bEnableAllGenerators значение 1
```

<a id="sym-593210"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 770 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

Выполняет присваивание bShowActiveMixes из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–773

```
772 Записывает в bShowActiveMixes значение bInIsEnabled
```

<a id="sym-593211"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 775 · function

```
void AudioModulation::FAudioModulationDebugger::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

AST · строки 775–779

```
777 Записывает в bShowGlobalMixes значение bInIsEnabled
778 Записывает в bShowActiveMixes значение 1
```

<a id="sym-593212"></a>

## AudioModulation::FAudioModulationDebugger::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 781 · function

```
int32 AudioModulation::FAudioModulationDebugger::OnRenderStat(FCanvas & Canvas,int32 X,int32 Y,const UFont & Font)
```

AST · строки 781–831

```
783 Вызывает check(IsInGameThread())
787 Если (!bActive)
789   Записывает в bActive значение true
792 Если (bShowRenderStatMix)
794   Записывает в Y значение Debug::RenderStatMixMatrix(FilteredMixes, FilteredBuses, Canvas, X, Y, Font)
797 Объявляет — int32 CellWidth = 0;
798 Перебор — for (const TPair<FString, FGeneratorDebugInfo>& GeneratorStatPair : FilteredGeneratorsMap)
800   Перебор — for (const FString& Category : GeneratorStatPair.Value.Categories)
802     Записывает в CellWidth значение FMath::Max(CellWidth, Category.Len())
805   Перебор — for (const FGeneratorDebugInfo::FInstanceValues& InstanceInfo : GeneratorStatPair.Value.FilteredInstances)
807     Перебор — for (const FString& Value : InstanceInfo)
809       Записывает в CellWidth значение FMath::Max(CellWidth, Value.Len())
814 Если (bShowGenerators)
816   Перебор — for (const TPair<FString, FGeneratorDebugInfo>& GeneratorStatPair : FilteredGeneratorsMap)
818     Если (GeneratorStatPair.Value.bEnabled)
820       Записывает в Y значение Debug::RenderStatGenerators(GeneratorStatPair.Key, GeneratorStatPair.Value, CellWidth, Canvas, X, Y, Font)
825 Если (bShowActiveMixes)
827   Записывает в Y значение Debug::RenderStatActiveMixes(FilteredMixes, bShowGlobalMixes, Canvas, X, Y, Font)
830 Возвращает Y
```

<a id="sym-593213"></a>

## AudioModulation::FAudioModulationDebugger::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 833 · function

```
bool AudioModulation::FAudioModulationDebugger::OnToggleStat(FCommonViewportClient & ViewportClient,const TCHAR * Stream)
```

AST · строки 833–892

```
835 Вызывает check(IsInGameThread())
837 Если (bActive == ViewportClient.IsStatEnabled(TEXT("SoundModulators")))
839   Возвращает true
842 Если (!bActive)
844   Если (Stream && Stream[0] != '\0')
846     Объявляет — bool bGeneratorsUpdated = false;
847     Перебор — for (TPair<FString, FGeneratorDebugInfo>& GeneratorStatPair : FilteredGeneratorsMap)
849       Объявляет — const bool bGeneratorEnabled = FParse::Param(Stream, *GeneratorStatPair.Key);
850       Если (bGeneratorEnabled)
852         Записывает в bGeneratorsUpdated значение true
853         Записывает в GeneratorStatPair.Value.bEnabled значение bGeneratorEnabled
855       Иначе
857         Записывает в GeneratorStatPair.Value.bEnabled значение false
861     Объявляет — const bool bUpdateMix = FParse::Param(Stream, TEXT("Matrix"));
862     Если (bGeneratorsUpdated || bUpdateMix)
864       Записывает в bShowRenderStatMix значение bUpdateMix
866     Иначе
869       Вызывает ResetGeneratorStats()
870       Записывает в bShowRenderStatMix значение 1
873     Вызывает FParse::Value(Stream, TEXT("BusFilter"), BusStringFilter)
874     Вызывает FParse::Value(Stream, TEXT("GeneratorFilter"), GeneratorStringFilter)
875     Вызывает FParse::Value(Stream, TEXT("MixFilter"), MixStringFilter)
877   Иначе
879     Записывает в bShowRenderStatMix значение 1
882     Вызывает ResetGeneratorStats()
884     Вызывает BusStringFilter.Reset()
885     Вызывает GeneratorStringFilter.Reset()
886     Вызывает MixStringFilter.Reset()
890 Записывает в bActive значение !bActive
891 Возвращает true
```

<a id="sym-593214"></a>

## AudioModulation::FAudioModulationDebugger::ResetGeneratorStats

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 894 · function

```
void AudioModulation::FAudioModulationDebugger::ResetGeneratorStats()
```

AST · строки 894–900

```
896 Перебор — for (TPair<FString, FGeneratorDebugInfo>& GeneratorStatPair : FilteredGeneratorsMap)
898   Записывает в GeneratorStatPair.Value.bEnabled значение false
```

<a id="sym-593215"></a>

## AudioModulation::FAudioModulationDebugger::GetAssociatedDeviceID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 902 · function

```
Audio::FDeviceId AudioModulation::FAudioModulationDebugger::GetAssociatedDeviceID()
```

AST · строки 902–912

```
904 Вызывает check(IsInGameThread())
906 Если (!bActive)
908   Записывает в bActive значение true
911 Возвращает AssociatedDeviceId
```

<a id="sym-593216"></a>

## AudioModulation::FAudioModulationDebugger::GetControlBusDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 914 · function

```
void AudioModulation::FAudioModulationDebugger::GetControlBusDebugInfo(TArray<FControlBusDebugInfo> & OutDebugInfo)
```

AST · строки 914–925

```
916 Вызывает check(IsInGameThread())
918 Если (!bActive)
920   Записывает в bActive значение true
921   Завершает вызов без значения
924 Записывает в OutDebugInfo значение UnfilteredBuses
```

<a id="sym-593217"></a>

## AudioModulation::FAudioModulationDebugger::GetControlBusMixDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.cpp, строка 927 · function

```
void AudioModulation::FAudioModulationDebugger::GetControlBusMixDebugInfo(TArray<FControlBusMixDebugInfo> & OutDebugInfo)
```

AST · строки 927–938

```
929 Вызывает check(IsInGameThread())
931 Если (!bActive)
933   Записывает в bActive значение true
934   Завершает вызов без значения
937 Записывает в OutDebugInfo значение UnfilteredMixes
```

<a id="sym-593218"></a>

## AudioModulation::FGeneratorSort::operator ()

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 23 · function

```
bool AudioModulation::FGeneratorSort::operator ()(const FString & A,const FString & B) const
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 23–26

```
25 Возвращает A < B
```

<a id="sym-593219"></a>

## AudioModulation::FGeneratorDebugInfo::FGeneratorDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 31 · function

```
AudioModulation::FGeneratorDebugInfo::FGeneratorDebugInfo()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-593220"></a>

## AudioModulation::FGeneratorDebugInfo::FGeneratorDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 35 · function

```
AudioModulation::FGeneratorDebugInfo::FGeneratorDebugInfo(const TArray<FString> & InCategories)
```

AST · строки 35–38

```
36 Инициализирует — : Categories(InCategories)
37 Пустое тело функции.
```

<a id="sym-593221"></a>

## AudioModulation::FAudioModulationDebugger::FAudioModulationDebugger

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 52 · prototype

```
AudioModulation::FAudioModulationDebugger::FAudioModulationDebugger()
```

[Разбор связанной реализации](symbols-0594.md#sym-593199)

<a id="sym-593222"></a>

## AudioModulation::FAudioModulationDebugger::~FAudioModulationDebugger

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 53 · prototype

```
AudioModulation::FAudioModulationDebugger::~FAudioModulationDebugger()
```

[Разбор связанной реализации](symbols-0594.md#sym-593200)

<a id="sym-593223"></a>

## AudioModulation::FAudioModulationDebugger::UpdateDebugData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 55 · prototype

```
void AudioModulation::FAudioModulationDebugger::UpdateDebugData(double InElapsed,const FReferencedProxies & InRefProxies,Audio::FDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593201)

<a id="sym-593224"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 56 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugBusFilter(const FString * InNameFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593204)

<a id="sym-593225"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 57 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugMatrixEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593205)

<a id="sym-593226"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 58 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugMixFilter(const FString * InNameFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593206)

<a id="sym-593227"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 59 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593207)

<a id="sym-593228"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 60 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593208)

<a id="sym-593229"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 61 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593209)

<a id="sym-593230"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 62 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593210)

<a id="sym-593231"></a>

## AudioModulation::FAudioModulationDebugger::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 63 · prototype

```
void AudioModulation::FAudioModulationDebugger::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593211)

<a id="sym-593232"></a>

## AudioModulation::FAudioModulationDebugger::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 64 · prototype

```
bool AudioModulation::FAudioModulationDebugger::OnPostHelp(FCommonViewportClient & ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593203)

<a id="sym-593233"></a>

## AudioModulation::FAudioModulationDebugger::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 65 · prototype

```
int32 AudioModulation::FAudioModulationDebugger::OnRenderStat(FCanvas & Canvas,int32 X,int32 Y,const UFont & Font)
```

[Разбор связанной реализации](symbols-0594.md#sym-593212)

<a id="sym-593234"></a>

## AudioModulation::FAudioModulationDebugger::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 66 · prototype

```
bool AudioModulation::FAudioModulationDebugger::OnToggleStat(FCommonViewportClient & ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593213)

<a id="sym-593235"></a>

## AudioModulation::FAudioModulationDebugger::ResetGeneratorStats

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 68 · prototype

```
void AudioModulation::FAudioModulationDebugger::ResetGeneratorStats()
```

[Разбор связанной реализации](symbols-0594.md#sym-593214)

<a id="sym-593236"></a>

## AudioModulation::FAudioModulationDebugger::GetAssociatedDeviceID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 71 · prototype

```
Audio::FDeviceId AudioModulation::FAudioModulationDebugger::GetAssociatedDeviceID()
```

[Разбор связанной реализации](symbols-0594.md#sym-593215)

Комментарий исходника

```
IdebugDataProviderInterface
```

<a id="sym-593237"></a>

## AudioModulation::FAudioModulationDebugger::GetControlBusDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 72 · prototype

```
void AudioModulation::FAudioModulationDebugger::GetControlBusDebugInfo(TArray<FControlBusDebugInfo> & OutDebugInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593216)

<a id="sym-593238"></a>

## AudioModulation::FAudioModulationDebugger::GetControlBusMixDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDebugger.h, строка 73 · prototype

```
void AudioModulation::FAudioModulationDebugger::GetControlBusMixDebugInfo(TArray<FControlBusMixDebugInfo> & OutDebugInfo)
```

[Разбор связанной реализации](symbols-0594.md#sym-593217)

<a id="sym-593239"></a>

## AudioModulation::DestinationPrivate::GetAudioDevice

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 15 · function

```
FAudioDeviceHandle AudioModulation::DestinationPrivate::GetAudioDevice(const UAudioModulationDestination & InDestination)
```

AST · строки 15–34

```
17 Если (GEngine)
19   Если (GEngine->UseSound())
21     Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(&InDestination, EGetWorldErrorMode::ReturnNull);
22     Если (World && World->bAllowAudioPlayback && !World->IsNetMode(NM_DedicatedServer))
24       Возвращает World->GetAudioDevice()
26     Иначе
28       Возвращает GEngine->GetMainAudioDevice()
33 Возвращает { }
```

<a id="sym-593240"></a>

## AudioModulation::DestinationPrivate::GetModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 36 · function

```
FAudioModulationManager * AudioModulation::DestinationPrivate::GetModulationManager(const UAudioModulationDestination & InDestination)
```

AST · строки 36–48

```
38 Объявляет — FAudioDeviceHandle AudioDevice = DestinationPrivate::GetAudioDevice(InDestination);
39 Если (AudioDevice.IsValid() && AudioDevice->IsModulationPluginEnabled())
41   Если (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get())
43     Возвращает static_cast<FAudioModulationManager*>(ModulationInterface)
47 Возвращает nullptr
```

<a id="sym-593241"></a>

## UAudioModulationDestination::ClearModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 51 · function

```
bool UAudioModulationDestination::ClearModulator()
```

AST · строки 51–61

```
53 Если (Modulator)
55   Записывает в Modulator значение nullptr
56   Вызывает Destination.SetModulators(TSet<const USoundModulatorBase*>{ })
57   Возвращает true
60 Возвращает false
```

<a id="sym-593242"></a>

## UAudioModulationDestination::GetModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 63 · function

```
const USoundModulatorBase * UAudioModulationDestination::GetModulator() const
```

AST · строки 63–66

```
65 Возвращает Modulator
```

<a id="sym-593243"></a>

## UAudioModulationDestination::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 68 · function

```
float UAudioModulationDestination::GetValue() const
```

AST · строки 68–81

```
70 Объявляет — using namespace AudioModulation;
72 Если (Modulator)
74   Если (FAudioModulationManager* Modulation = DestinationPrivate::GetModulationManager(*this))
76     Возвращает Modulation->GetModulatorValueThreadSafe(Modulator->GetUniqueID())
80 Возвращает 1.0f
```

<a id="sym-593244"></a>

## UAudioModulationDestination::PostInitProperties

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 83 · function

```
void UAudioModulationDestination::PostInitProperties()
```

AST · строки 83–100

```
85 Объявляет — using namespace AudioModulation;
87 Вызывает Super::PostInitProperties()
89 Если (UAudioModulationDestination::StaticClass()->GetDefaultObject() == this)
91   Завершает вызов без значения
94 Объявляет — FAudioDeviceHandle AudioDevice = DestinationPrivate::GetAudioDevice(*this);
95 Если (AudioDevice.IsValid())
97   Объявляет — constexpr bool bIsBuffered = false;
98   Вызывает Destination.Init(AudioDevice.GetDeviceID(), bIsBuffered)
```

<a id="sym-593245"></a>

## UAudioModulationDestination::SetModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationDestination.cpp, строка 102 · function

```
bool UAudioModulationDestination::SetModulator(const USoundModulatorBase * InModulator)
```

AST · строки 102–117

```
104 Если (InModulator == Modulator)
106   Возвращает true
109 Если (InModulator)
111   Записывает в Modulator значение InModulator
112   Вызывает Destination.SetModulators(TSet<const USoundModulatorBase*>{ InModulator })
113   Возвращает true
116 Возвращает ClearModulator()
```

<a id="sym-593246"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationLogging.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioModulation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-593247"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioModulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-593248"></a>

## AudioModulation::FProfileSerializer::StageValueToFloat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 21 · function

```
bool AudioModulation::FProfileSerializer::StageValueToFloat(const FConfigSection & InSection,const FName & InMember,float & OutValue)
```

AST · строки 21–30

```
23 Если (const FConfigValue* Value = InSection.Find(InMember))
25   Записывает в OutValue значение FCString::Atof(*Value->GetValue())
26   Возвращает true
29 Возвращает false
```

<a id="sym-593249"></a>

## AudioModulation::FProfileSerializer::GetConfigDir

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 32 · function

```
FString AudioModulation::FProfileSerializer::GetConfigDir()
```

AST · строки 32–35

```
34 Возвращает FPaths::GeneratedConfigDir() + TEXT("AudioModulation")
```

<a id="sym-593250"></a>

## AudioModulation::FProfileSerializer::GetConfigDirectory

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 37 · function

```
bool AudioModulation::FProfileSerializer::GetConfigDirectory(const FString & InDir,bool bCreateDirIfMissing)
```

AST · строки 37–65

```
39 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
40 Если (!bCreateDirIfMissing && PlatformFile.DirectoryExists(*InDir))
42   Возвращает false
45 Объявляет — TArray<FString> DirArray;
46 Вызывает InDir.ParseIntoArray(DirArray, TEXT("/"))
48 Объявляет — FString SubPath = GetConfigDir();
50 Если (!PlatformFile.CreateDirectory(*SubPath))
52   Возвращает false
55 Перебор — for (FString& Dir : DirArray)
57   Обновляет SubPath операцией /= с Dir
58   Если (!PlatformFile.CreateDirectory(*SubPath))
60     Возвращает false
64 Возвращает true
```

<a id="sym-593251"></a>

## AudioModulation::FProfileSerializer::GetMixProfileConfigPath

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 67 · function

```
bool AudioModulation::FProfileSerializer::GetMixProfileConfigPath(const FString & Name,const FString & Path,const int32 InProfileIndex,bool bInCreateDirIfMissing,FString & OutMixProfileConfig)
```

AST · строки 67–94

```
69 Объявляет — FString ConfigDir = FPaths::GetPath(Path);
70 Объявляет — FString ConfigPath = GetConfigDir() + ConfigDir / Name;
72 Обновляет ConfigPath операцией += с InProfileIndex > 0 ? FString::Printf(TEXT("%i.ini"), InProfileIndex) : FString(TEXT(".ini"))
76 Если (!GConfig)
78   Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to find mix profile '%ls' config file. Config cache not initialized.", *Path)
81   Возвращает false
84 Если (!GetConfigDirectory(ConfigDir, bInCreateDirIfMissing))
86   Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to %ls mix profile '%ls' config directory.", bInCreateDirIfMissing ? TEXT("create") : TEXT("find"), *Path)
89   Возвращает false
92 Записывает в OutMixProfileConfig значение ConfigPath
93 Возвращает true
```

<a id="sym-593252"></a>

## AudioModulation::FProfileSerializer::Serialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 97 · function

```
bool AudioModulation::FProfileSerializer::Serialize(const USoundControlBusMix & InBusMix,const int32 InProfileIndex,const FString * InMixPathOverride=nullptr)
```

AST · строки 97–135

```
99 Вызывает check(IsInGameThread())
101 Объявляет — const FString Name = InMixPathOverride ? FPaths::GetBaseFilename(*InMixPathOverride) : InBusMix.GetName();
102 Объявляет — const FString Path = InMixPathOverride ? *InMixPathOverride : InBusMix.GetPathName();
104 Объявляет — FString ConfigPath;
105 Если (!GetMixProfileConfigPath(Name, Path, InProfileIndex, true /* bCreateDir */, ConfigPath))
107   Возвращает false
111 Объявляет — FConfigFile* ConfigFile = GConfig->Find(ConfigPath);
112 Если (!ConfigFile)
114   Записывает в ConfigFile значение &(GConfig->Add(ConfigPath, FConfigFile()))
117 Вызывает ConfigFile->Reset()
119 Перебор — for (const FSoundControlBusMixStage& Stage : InBusMix.MixStages)
121   Если (Stage.Bus)
123     Объявляет — FString SectionName = Stage.Bus->GetPathName();
124     Вызывает ConfigFile->SetFloat(*SectionName, *GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, AttackTime).ToString(), Stage.Value.AttackTime)
125     Вызывает ConfigFile->SetFloat(*SectionName, *GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, ReleaseTime).ToString(), Stage.Value.ReleaseTime)
126     Вызывает ConfigFile->SetFloat(*SectionName, *GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetValue).ToString(), Stage.Value.TargetValue)
129 Записывает в ConfigFile->Dirty значение true
131 Вызывает UE_LOGF(LogAudioModulation, Display, "Serialized mix to '%ls'", *Path)
132 Вызывает GConfig->Flush(false, ConfigPath)
134 Возвращает true
```

<a id="sym-593253"></a>

## AudioModulation::FProfileSerializer::Deserialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationProfileSerializer.h, строка 137 · function

```
bool AudioModulation::FProfileSerializer::Deserialize(int32 InProfileIndex,USoundControlBusMix & InOutBusMix,const FString * InMixPathOverride=nullptr)
```

AST · строки 137–237

```
139 Вызывает check(IsInGameThread())
141 Объявляет — const FString Name = InMixPathOverride ? FPaths::GetBaseFilename(*InMixPathOverride) : InOutBusMix.GetName();
142 Объявляет — const FString Path = InMixPathOverride ? *InMixPathOverride : InOutBusMix.GetPathName();
144 Объявляет — FString ConfigPath;
145 Если (!GetMixProfileConfigPath(Name, Path, InProfileIndex, false /* bCreateDir */, ConfigPath))
147   Возвращает false
150 Объявляет — FConfigFile* ConfigFile = GConfig->Find(ConfigPath);
151 Если (!ConfigFile)
153   Вызывает UE_LOGF(LogAudioModulation, Warning, "Config '%ls' not found. Mix '%ls' not loaded from config profile.", *ConfigPath , *Name)
154   Возвращает false
157 Объявляет — bool bMarkDirty = false;
158 Объявляет — TSet<FString> SectionsProcessed;
159 Объявляет — TArray<FSoundControlBusMixStage>& Stages = InOutBusMix.MixStages;
160 Цикл — for (int32 i = Stages.Num() - 1; i >= 0; --i)
162   Объявляет — FSoundControlBusMixStage& Stage = Stages[i];
163   Если (Stage.Bus)
165     Объявляет — FString PathName = Stage.Bus->GetPathName();
166     Если (const FConfigSection* ConfigSection = ConfigFile->FindSection(PathName))
168       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, AttackTime), Stage.Value.AttackTime)
169       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, ReleaseTime), Stage.Value.ReleaseTime)
170       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetValue), Stage.Value.TargetValue)
172       Ветка препроцессора — #if WITH_EDITORONLY_DATA
173         Если (USoundModulationParameter* Parameter = Stage.Bus->Parameter)
175           Объявляет — const float UnitValue = Parameter->ConvertNormalizedToUnit(Stage.Value.TargetValue);
176           Записывает в Stage.Value.TargetUnitValue значение UnitValue
178         Иначе
180           Записывает в Stage.Value.TargetUnitValue значение Stage.Value.TargetValue
184       Вызывает SectionsProcessed.Emplace(MoveTemp(PathName))
185       Записывает в bMarkDirty значение true
187     Иначе
189       Вызывает Stages.RemoveAt(i)
192   Иначе
194     Вызывает Stages.RemoveAt(i)
198 Объявляет — TArray<FString> ConfigSectionNames;
199 Вызывает ConfigFile->GetKeys(ConfigSectionNames)
200 Перебор — for (FString& SectionName : ConfigSectionNames)
202   Если (!SectionsProcessed.Contains(SectionName))
204     Объявляет — const FConfigSection* ConfigSection = ConfigFile->FindSection(SectionName);
205     Объявляет — UObject* BusObj = FSoftObjectPath(SectionName).TryLoad();
206     Если (USoundControlBus* Bus = Cast<USoundControlBus>(BusObj))
208       Объявляет — FSoundControlBusMixStage Stage;
209       Записывает в Stage.Bus значение Bus
211       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, AttackTime), Stage.Value.AttackTime)
212       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, ReleaseTime), Stage.Value.ReleaseTime)
213       Вызывает StageValueToFloat(*ConfigSection, GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetValue), Stage.Value.TargetValue)
215       Вызывает Stages.Emplace(MoveTemp(Stage))
217       Записывает в bMarkDirty значение true
219     Иначе
221       Вызывает UE_LOGF(LogAudioModulation, Warning, "Bus missing or invalid type at '%ls'. Profile '%ls' stage not added/updated for mix '%ls'", *SectionName, *ConfigPath, *Path)
230 Если (bMarkDirty)
232   Вызывает InOutBusMix.MarkPackageDirty()
235 Вызывает UE_LOGF(LogAudioModulation, Display, "Deserialized mix from '%ls'", *ConfigPath)
236 Возвращает true
```

<a id="sym-593254"></a>

## UAudioModulationSettings::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSettings.cpp, строка 11 · function

```
void UAudioModulationSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 11–23

```
13 Если (PropertyChangedEvent.Property)
15   Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
17   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioModulationSettings, Parameters))
19     Вызывает UE_LOGF(LogAudioModulation, Display, "Reloading Parameters From Modulation Developer Settings...")
20     Вызывает RegisterParameters()
```

<a id="sym-593255"></a>

## UAudioModulationSettings::RegisterParameters

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSettings.cpp, строка 26 · function

```
void UAudioModulationSettings::RegisterParameters() const
```

AST · строки 26–76

```
28 Вызывает Audio::UnregisterAllModulationParameters()
30 Перебор — for (const FSoftObjectPath& Path : Parameters)
32   Если (USoundModulationParameter* Param = Cast<USoundModulationParameter>(Path.TryLoad()))
34     Объявляет — Audio::FModulationParameter NewParam = Param->CreateParameter();
35     Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
36     Вызывает UE_LOGF(LogAudioModulation, Display, "Initialized Audio Modulation Parameter '%ls'", *NewParam.ParameterName.ToString())
38   Иначе
40     Объявляет — const FString& ParamName = Path.GetAssetName();
41     Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to load parameter at '%ls': Missing asset or invalid type.", *ParamName)
44     Если (ParamName == "HPFCutoffFrequency")
46       Объявляет — Audio::FModulationParameter NewParam = USoundModulationParameterHPFFrequency::CreateDefaultParameter();
47       Записывает в NewParam.ParameterName значение "HPFCutoffFrequency"
48       Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
49       Вызывает UE_LOGF(LogAudioModulation, Error, "Created temporary HPFCutoffFrequency parameter to use instead.")
51     Иначе
51       Если (ParamName == "LPFCutoffFrequency")
53         Объявляет — Audio::FModulationParameter NewParam = USoundModulationParameterLPFFrequency::CreateDefaultParameter();
54         Записывает в NewParam.ParameterName значение "LPFCutoffFrequency"
55         Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
56         Вызывает UE_LOGF(LogAudioModulation, Error, "Created temporary LPFCutoffFrequency parameter to use instead.")
58       Иначе
58         Если (ParamName == "Pitch")
61           Объявляет — Audio::FModulationParameter NewParam = USoundModulationParameterBipolar::CreateDefaultParameter(24.0f);
62           Записывает в NewParam.ParameterName значение "Pitch"
63           Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
64           Вызывает UE_LOGF(LogAudioModulation, Error, "Created temporary Pitch parameter to use instead.")
66         Иначе
66           Если (ParamName == "Volume")
69             Объявляет — Audio::FModulationParameter NewParam = USoundModulationParameterVolume::CreateDefaultParameter(-60.0f);
70             Записывает в NewParam.ParameterName значение "Volume"
71             Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
72             Вызывает UE_LOGF(LogAudioModulation, Error, "Created temporary Volume parameter to use instead.")
```

<a id="sym-593256"></a>

## UAudioModulationSettings::GetModulationParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSettings.cpp, строка 78 · function

```
TObjectPtr<USoundModulationParameter> UAudioModulationSettings::GetModulationParameter(const FString & InName) const
```

AST · строки 78–92

```
80 Перебор — for (const FSoftObjectPath& Path : Parameters)
82   Если (USoundModulationParameter* Param = Cast<USoundModulationParameter>(Path.TryLoad()))
84     Если (Param->GetName() == InName)
86       Возвращает Param
91 Возвращает nullptr
```

<a id="sym-593257"></a>

## __anonb562f0070102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 32 · function

```
__anonb562f0070102(const TArray<FString>& Args)
```

Лямбда AST · строки 32–57

```
31 Захват лямбды — []
33 Если (Args.Num() < 1)
35   Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to save mix profile: Path not provided")
36   Завершает вызов без значения
39 Объявляет — const FString& Path = Args[0];
40 Объявляет — int32 ProfileIndex = 0;
41 Если (Args.Num() > 1)
43   Записывает в ProfileIndex значение FCString::Atoi(*Args[1])
46 Объявляет — FSoftObjectPath ObjPath = Path;
47 Если (UObject* MixObj = ObjPath.TryLoad())
49   Если (USoundControlBusMix* Mix = Cast<USoundControlBusMix>(MixObj))
51     Вызывает UAudioModulationStatics::SaveMixToProfile(Mix, Mix, ProfileIndex)
52     Завершает вызов без значения
56 Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to save mix '%ls' to profile index '%i'", *Path, ProfileIndex)
```

<a id="sym-593258"></a>

## __anonb562f0070202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 69 · function

```
__anonb562f0070202(const TArray<FString>& Args)
```

Лямбда AST · строки 69–105

```
68 Захват лямбды — []
70 Если (Args.Num() < 1)
72   Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to load mix profile: Object path not provided")
73   Завершает вызов без значения
76 Объявляет — const FString& Path = Args[0];
77 Объявляет — int32 ProfileIndex = 0;
78 Если (Args.Num() > 1)
80   Записывает в ProfileIndex значение FCString::Atoi(*Args[1])
83 Объявляет — bool bActivateUpdate = true;
84 Если (Args.Num() > 2)
86   Записывает в bActivateUpdate значение FCString::ToBool(*Args[2])
89 Объявляет — FSoftObjectPath ObjPath = Path;
90 Если (UObject* MixObj = ObjPath.TryLoad())
92   Если (USoundControlBusMix* Mix = Cast<USoundControlBusMix>(MixObj))
94     Вызывает UAudioModulationStatics::LoadMixFromProfile(Mix, Mix, bActivateUpdate, ProfileIndex)
96     Если (bActivateUpdate)
98       Вызывает UAudioModulationStatics::UpdateMixFromObject(Mix, Mix)
100     Завершает вызов без значения
104 Вызывает UE_LOGF(LogAudioModulation, Error, "Failed to load mix '%ls' from profile index '%i'", *Path, ProfileIndex)
```

<a id="sym-593259"></a>

## UAudioModulationStatics::UAudioModulationStatics

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 110 · function

```
UAudioModulationStatics::UAudioModulationStatics(const FObjectInitializer & ObjectInitializer)
```

AST · строки 110–113

```
111 Инициализирует — : Super(ObjectInitializer)
112 Пустое тело функции.
```

<a id="sym-593260"></a>

## UAudioModulationStatics::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 115 · function

```
void UAudioModulationStatics::ActivateBus(const UObject * WorldContextObject,USoundControlBus * Bus)
```

AST с фрагментами · строки 115–129

```
117 Если (!Bus)
119   Завершает вызов без значения
122 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
123 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
125   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->ActivateBus(*Bus);
127   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593261"></a>

## UAudioModulationStatics::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 131 · function

```
void UAudioModulationStatics::ActivateBusMix(const UObject * WorldContextObject,USoundControlBusMix * BusMix)
```

AST · строки 131–141

```
133 Если (BusMix)
135   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
136   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
138     Вызывает ModSystem->ActivateBusMix(*BusMix)
```

<a id="sym-593262"></a>

## UAudioModulationStatics::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 143 · function

```
void UAudioModulationStatics::ActivateGenerator(const UObject * WorldContextObject,USoundModulationGenerator * Generator)
```

AST с фрагментами · строки 143–155

```
145 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
146 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
148   Если (Generator)
150     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->ActivateGenerator(*Generator);
152     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593263"></a>

## UAudioModulationStatics::GetAudioWorld

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 157 · function

```
UWorld * UAudioModulationStatics::GetAudioWorld(const UObject * WorldContextObject)
```

AST · строки 157–171

```
159 Если (!GEngine || !GEngine->UseSound())
161   Возвращает nullptr
164 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
165 Если (!World || !World->bAllowAudioPlayback || World->IsNetMode(NM_DedicatedServer))
167   Возвращает nullptr
170 Возвращает World
```

<a id="sym-593264"></a>

## UAudioModulationStatics::GetModulation

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 173 · function

```
AudioModulation::FAudioModulationManager * UAudioModulationStatics::GetModulation(UWorld * World)
```

AST · строки 173–197

```
175 Объявляет — FAudioDeviceHandle AudioDevice;
176 Если (World)
178   Записывает в AudioDevice значение World->GetAudioDevice()
180 Иначе
182   Если (GEngine)
184     Записывает в AudioDevice значение GEngine->GetMainAudioDevice()
188 Если (AudioDevice.IsValid() && AudioDevice->IsModulationPluginEnabled())
190   Если (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get())
192     Возвращает static_cast<AudioModulation::FAudioModulationManager*>(ModulationInterface)
196 Возвращает nullptr
```

<a id="sym-593265"></a>

## UAudioModulationStatics::CreateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 199 · function

```
USoundControlBus * UAudioModulationStatics::CreateBus(UObject * WorldContextObject,FName Name,USoundModulationParameter * Parameter,bool Activate)
```

AST с фрагментами · строки 199–223

```
201 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
202 Если (!World)
204   Возвращает nullptr
207 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundControlBus::StaticClass(), Name);
208 Объявляет — USoundControlBus* NewBus = NewObject<USoundControlBus>(WorldContextObject, UniqueName);
209 Записывает в NewBus->Parameter значение Parameter
210 Записывает в NewBus->Address значение Name.ToString()
212 Если (Activate)
214   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
216     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->ActivateBus(*NewBus);
218     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
222 Возвращает NewBus
```

<a id="sym-593266"></a>

## UAudioModulationStatics::CreateBusMixStage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 225 · function

```
FSoundControlBusMixStage UAudioModulationStatics::CreateBusMixStage(const UObject * WorldContextObject,USoundControlBus * Bus,float Value,float AttackTime,float ReleaseTime)
```

AST · строки 225–231

```
227 Объявляет — FSoundControlBusMixStage MixStage;
228 Записывает в MixStage.Bus значение Bus
229 Записывает в MixStage.Value значение FSoundModulationMixValue(Value, AttackTime, ReleaseTime)
230 Возвращает MixStage
```

<a id="sym-593267"></a>

## UAudioModulationStatics::CreateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 233 · function

```
USoundControlBusMix * UAudioModulationStatics::CreateBusMix(UObject * WorldContextObject,FName Name,TArray<FSoundControlBusMixStage> Stages,bool Activate,double Duration,bool bRetriggerOnActivation)
```

AST · строки 233–269

```
235 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
236 Если (!World)
238   Возвращает nullptr
241 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundControlBusMix::StaticClass(), Name);
242 Объявляет — USoundControlBusMix* NewBusMix = NewObject<USoundControlBusMix>(WorldContextObject, UniqueName);
243 Перебор — for (FSoundControlBusMixStage& Stage : Stages)
245   Если (Stage.Bus)
247     Вызывает NewBusMix->MixStages.Emplace(Stage)
249   Иначе
251     Вызывает UE_LOGF(LogAudioModulation, Warning, "USoundControlBusMix '%ls' was created but bus provided is null. Stage not added to mix.", *Name.ToString())
257 Записывает в NewBusMix->Duration значение Duration
258 Записывает в NewBusMix->bRetriggerOnActivation значение bRetriggerOnActivation
260 Если (Activate)
262   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
264     Вызывает ModSystem->ActivateBusMix(*NewBusMix)
268 Возвращает NewBusMix
```

<a id="sym-593268"></a>

## UAudioModulationStatics::CreateModulationParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 271 · function

```
USoundModulationParameter * UAudioModulationStatics::CreateModulationParameter(UObject * WorldContextObject,FName Name,TSubclassOf<USoundModulationParameter> ParamClass,float DefaultValue)
```

AST · строки 271–288

```
273 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
274 Если (!World)
276   Возвращает nullptr
279 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundModulationParameter::StaticClass(), Name);
280 Объявляет — USoundModulationParameter* NewParam = NewObject<USoundModulationParameter>(WorldContextObject, ParamClass, UniqueName);
282 Если (NewParam)
284   Записывает в NewParam->Settings.ValueNormalized значение DefaultValue
287 Возвращает NewParam
```

<a id="sym-593269"></a>

## UAudioModulationStatics::CreateEnvelopeFollowerGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 290 · function

```
USoundModulationGeneratorEnvelopeFollower * UAudioModulationStatics::CreateEnvelopeFollowerGenerator(UObject * WorldContextObject,FName Name,FEnvelopeFollowerGeneratorParams Params)
```

AST · строки 290–307

```
292 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
293 Если (!World)
295   Возвращает nullptr
298 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundModulationGeneratorEnvelopeFollower::StaticClass(), Name);
299 Объявляет — USoundModulationGeneratorEnvelopeFollower* NewGenerator = NewObject<USoundModulationGeneratorEnvelopeFollower>(WorldContextObject, USoundModulationGeneratorEnvelopeFollower::StaticClass(), UniqueName);
301 Если (NewGenerator)
303   Записывает в NewGenerator->Params значение Params
306 Возвращает NewGenerator
```

<a id="sym-593270"></a>

## UAudioModulationStatics::CreateLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 309 · function

```
USoundModulationGeneratorLFO * UAudioModulationStatics::CreateLFOGenerator(UObject * WorldContextObject,FName Name,FSoundModulationLFOParams Params)
```

AST · строки 309–326

```
311 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
312 Если (!World)
314   Возвращает nullptr
317 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundModulationGeneratorLFO::StaticClass(), Name);
318 Объявляет — USoundModulationGeneratorLFO* NewGenerator = NewObject<USoundModulationGeneratorLFO>(WorldContextObject, USoundModulationGeneratorLFO::StaticClass(), UniqueName);
320 Если (NewGenerator)
322   Записывает в NewGenerator->Params значение Params
325 Возвращает NewGenerator
```

<a id="sym-593271"></a>

## UAudioModulationStatics::CreateADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 328 · function

```
USoundModulationGeneratorADEnvelope * UAudioModulationStatics::CreateADEnvelopeGenerator(UObject * WorldContextObject,FName Name,const FSoundModulationADEnvelopeParams & Params)
```

AST · строки 328–345

```
330 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
331 Если (!World)
333   Возвращает nullptr
336 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, USoundModulationGeneratorADEnvelope::StaticClass(), Name);
337 Объявляет — USoundModulationGeneratorADEnvelope* NewGenerator = NewObject<USoundModulationGeneratorADEnvelope>(WorldContextObject, USoundModulationGeneratorADEnvelope::StaticClass(), UniqueName);
339 Если (NewGenerator)
341   Записывает в NewGenerator->Params значение Params
344 Возвращает NewGenerator
```

<a id="sym-593272"></a>

## UAudioModulationStatics::CreateModulationDestination

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 347 · function

```
UAudioModulationDestination * UAudioModulationStatics::CreateModulationDestination(UObject * WorldContextObject,FName Name,USoundModulatorBase * Modulator)
```

AST · строки 347–364

```
349 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
350 Если (!World)
352   Возвращает nullptr
355 Объявляет — FName UniqueName = MakeUniqueObjectName(WorldContextObject, UAudioModulationDestination::StaticClass(), Name);
356 Объявляет — UAudioModulationDestination* NewDestination = NewObject<UAudioModulationDestination>(WorldContextObject, UAudioModulationDestination::StaticClass(), UniqueName);
357 Если (NewDestination)
359   Вызывает NewDestination->SetModulator(Modulator)
360   Возвращает NewDestination
363 Возвращает nullptr
```

<a id="sym-593273"></a>

## UAudioModulationStatics::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 366 · function

```
void UAudioModulationStatics::DeactivateBus(const UObject * WorldContextObject,USoundControlBus * Bus)
```

AST с фрагментами · строки 366–378

```
368 Если (Bus)
370   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
371   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
373     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->DeactivateBus(*Bus);
375     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593274"></a>

## UAudioModulationStatics::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 380 · function

```
void UAudioModulationStatics::DeactivateBusMix(const UObject * WorldContextObject,USoundControlBusMix * BusMix)
```

AST · строки 380–390

```
382 Если (BusMix)
384   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
385   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
387     Вызывает ModSystem->DeactivateBusMix(*BusMix)
```

<a id="sym-593275"></a>

## UAudioModulationStatics::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 392 · function

```
void UAudioModulationStatics::DeactivateBusMixByID(const UObject * WorldContextObject,uint32 MixID)
```

AST · строки 392–399

```
394 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
395 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
397   Вызывает ModSystem->DeactivateBusMixByID(MixID)
```

<a id="sym-593276"></a>

## UAudioModulationStatics::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 401 · function

```
void UAudioModulationStatics::DeactivateGenerator(const UObject * WorldContextObject,USoundModulationGenerator * Generator)
```

AST с фрагментами · строки 401–413

```
403 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
404 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
406   Если (Generator)
408     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModSystem->DeactivateGenerator(*Generator);
410     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-593277"></a>

## UAudioModulationStatics::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 415 · function

```
bool UAudioModulationStatics::IsControlBusMixActive(const UObject * WorldContextObject,USoundControlBusMix * Mix)
```

AST · строки 415–426

```
417 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
418 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
420   Если (Mix)
422     Возвращает ModSystem->IsBusMixActive(*Mix)
425 Возвращает false
```

<a id="sym-593278"></a>

## UAudioModulationStatics::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 428 · function

```
void UAudioModulationStatics::SaveMixToProfile(const UObject * WorldContextObject,USoundControlBusMix * BusMix,int32 ProfileIndex)
```

AST · строки 428–438

```
430 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
431 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
433   Если (BusMix)
435     Возвращает ModSystem->SaveMixToProfile(*BusMix, ProfileIndex)
```

<a id="sym-593279"></a>

## UAudioModulationStatics::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 440 · function

```
TArray<FSoundControlBusMixStage> UAudioModulationStatics::LoadMixFromProfile(const UObject * WorldContextObject,USoundControlBusMix * BusMix,bool bActivate,int32 ProfileIndex)
```

AST · строки 440–456

```
442 Если (BusMix)
444   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
445   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
447     Если (bActivate)
449       Вызывает ActivateBusMix(WorldContextObject, BusMix)
451     Возвращает ModSystem->LoadMixFromProfile(ProfileIndex, *BusMix)
455 Возвращает TArray<FSoundControlBusMixStage>()
```

<a id="sym-593280"></a>

## UAudioModulationStatics::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 458 · function

```
void UAudioModulationStatics::UpdateMix(const UObject * WorldContextObject,USoundControlBusMix * Mix,TArray<FSoundControlBusMixStage> Stages,float InFadeTime,double Duration,bool bRetriggerOnActivation)
```

AST · строки 458–470

```
460 Если (Mix)
462   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
463   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
467     Вызывает ModSystem->UpdateMix(Stages, *Mix, false /* bUpdateObject */, InFadeTime, Duration, bRetriggerOnActivation)
```

<a id="sym-593281"></a>

## UAudioModulationStatics::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 472 · function

```
USoundControlBusMix * UAudioModulationStatics::CreateBusMixFromValue(const UObject * WorldContextObject,FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime,float ReleaseTime,bool bActivate)
```

AST · строки 472–493

```
474 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
476 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
481   Если (USoundControlBusMix* NewMix = ModSystem->CreateBusMixFromValue(Name, Buses, Value, AttackTime, ReleaseTime, World))
483     Если (bActivate)
485       Вызывает ModSystem->ActivateBusMix(*NewMix)
488     Возвращает NewMix
492 Возвращает nullptr
```

<a id="sym-593282"></a>

## UAudioModulationStatics::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 495 · function

```
void UAudioModulationStatics::SetGlobalBusMixValue(const UObject * WorldContextObject,USoundControlBus * Bus,float Value,float FadeTime)
```

AST · строки 495–505

```
497 Если (Bus)
499   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
500   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
502     Вызывает ModSystem->SetGlobalBusMixValue(*Bus, Value, FadeTime)
```

<a id="sym-593283"></a>

## UAudioModulationStatics::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 507 · function

```
void UAudioModulationStatics::ClearGlobalBusMixValue(const UObject * WorldContextObject,USoundControlBus * Bus,float FadeTime)
```

AST · строки 507–517

```
509 Если (Bus)
511   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
512   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
514     Вызывает ModSystem->ClearGlobalBusMixValue(*Bus, FadeTime)
```

<a id="sym-593284"></a>

## UAudioModulationStatics::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 519 · function

```
void UAudioModulationStatics::ClearAllGlobalBusMixValues(const UObject * WorldContextObject,float FadeTime)
```

AST · строки 519–526

```
521 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
522 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
524   Вызывает ModSystem->ClearAllGlobalBusMixValues(FadeTime)
```

<a id="sym-593285"></a>

## UAudioModulationStatics::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 528 · function

```
void UAudioModulationStatics::DeactivateAllBusMixes(const UObject * WorldContextObject)
```

AST · строки 528–535

```
530 Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
531 Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
533   Вызывает ModSystem->DeactivateAllBusMixes()
```

<a id="sym-593286"></a>

## UAudioModulationStatics::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 537 · function

```
void UAudioModulationStatics::UpdateMixByFilter(const UObject * WorldContextObject,USoundControlBusMix * Mix,FString AddressFilter,TSubclassOf<USoundModulationParameter> ParamClassFilter,USoundModulationParameter * ParamFilter,float Value,float FadeTime)
```

AST · строки 537–556

```
546 Если (Mix)
548   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
549   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
553     Вызывает ModSystem->UpdateMixByFilter(AddressFilter, ParamClassFilter, ParamFilter, Value, FadeTime, *Mix, false /* bUpdateObject */)
```

<a id="sym-593287"></a>

## UAudioModulationStatics::UpdateMixFromObject

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 558 · function

```
void UAudioModulationStatics::UpdateMixFromObject(const UObject * WorldContextObject,USoundControlBusMix * Mix,float InFadeTime)
```

AST · строки 558–568

```
560 Если (Mix)
562   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
563   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
565     Вызывает ModSystem->UpdateMix(*Mix, InFadeTime)
```

<a id="sym-593288"></a>

## UAudioModulationStatics::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 570 · function

```
void UAudioModulationStatics::UpdateModulator(const UObject * WorldContextObject,USoundModulatorBase * Modulator)
```

AST · строки 570–580

```
572 Если (Modulator)
574   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
575   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
577     Вызывает ModSystem->UpdateModulator(*Modulator)
```

<a id="sym-593289"></a>

## UAudioModulationStatics::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 582 · function

```
float UAudioModulationStatics::GetModulatorValue(const UObject * WorldContextObject,USoundModulatorBase * Modulator)
```

AST · строки 582–594

```
584 Если (Modulator)
586   Объявляет — UWorld* World = GetAudioWorld(WorldContextObject);
587   Если (AudioModulation::FAudioModulationManager* ModSystem = GetModulation(World))
589     Возвращает ModSystem->GetModulatorValueThreadSafe(Modulator->GetUniqueID())
593 Возвращает 1.0f
```

<a id="sym-593290"></a>

## UAudioModulationStatics::GetModulatorsFromDestination

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationStatics.cpp, строка 596 · function

```
TSet<USoundModulatorBase * > UAudioModulationStatics::GetModulatorsFromDestination(const FSoundModulationDestinationSettings & Destination)
```

AST · строки 596–605

```
598 Объявляет — TSet<USoundModulatorBase*> Modulators;
599 Перебор — for (const TObjectPtr<USoundModulatorBase>& Modulator : Destination.Modulators)
601   Вызывает Modulators.Add(Modulator.Get())
604 Возвращает Modulators
```

<a id="sym-593291"></a>

## __anon25df805b0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 14 · function

```
__anon25df805b0102(const TArray<FString>& Args)
```

Лямбда AST · строки 14–44

```
13 Захват лямбды — []
15 Если (Args.Num() < 1)
17   Завершает вызов без значения
20 Объявляет — bool bShouldClamp = true;
21 Если (Args.Num() > 1)
23   Если (FCString::IsNumeric(*Args[1]))
25     Записывает в bShouldClamp значение static_cast<bool>(FCString::Atoi(*Args[1]))
29 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
31   Вызывает AudioDeviceManager->IterateOverAllDevices([ParamName = Args[0], bShouldClamp](Audio::FDeviceId Id, FAudioDevice* AudioDevice ) { if (!AudioDevice) { return; } if (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>()) { Subsystem->SetModulationParameterClampOverride(ParamName, bShouldClamp); } })
```

<a id="sym-593292"></a>

## __anon25df805b0102::__anon25df805b0202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 32 · function

```
__anon25df805b0102::__anon25df805b0202(Audio::FDeviceId Id, FAudioDevice* AudioDevice )
```

Лямбда AST · строки 32–42

```
31 Захват лямбды — [ParamName = Args[0], bShouldClamp]
33 Если (!AudioDevice)
35   Завершает вызов без значения
38 Если (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>())
40   Вызывает Subsystem->SetModulationParameterClampOverride(ParamName, bShouldClamp)
```

<a id="sym-593293"></a>

## __anon25df805b0302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 51 · function

```
__anon25df805b0302(const TArray<FString>& Args)
```

Лямбда AST · строки 51–73

```
50 Захват лямбды — []
52 Если (Args.Num() < 1)
54   Завершает вызов без значения
58 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
60   Вызывает AudioDeviceManager->IterateOverAllDevices([ParamName = Args[0]](Audio::FDeviceId Id, FAudioDevice* AudioDevice ) { if (!AudioDevice) { return; } if (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>()) { Subsystem->ClearModulationParameterClampOverride(ParamName); } })
```

<a id="sym-593294"></a>

## __anon25df805b0302::__anon25df805b0402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 61 · function

```
__anon25df805b0302::__anon25df805b0402(Audio::FDeviceId Id, FAudioDevice* AudioDevice )
```

Лямбда AST · строки 61–71

```
60 Захват лямбды — [ParamName = Args[0]]
62 Если (!AudioDevice)
64   Завершает вызов без значения
67 Если (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>())
69   Вызывает Subsystem->ClearModulationParameterClampOverride(ParamName)
```

<a id="sym-593295"></a>

## __anon25df805b0502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 79 · function

```
__anon25df805b0502()
```

Лямбда AST · строки 79–95

```
78 Захват лямбды — []
80 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
82   Вызывает AudioDeviceManager->IterateOverAllDevices([](Audio::FDeviceId Id, FAudioDevice* AudioDevice ) { if (!AudioDevice) { return; } if (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>()) { Subsystem->ClearAllModulationParameterClampOverrides(); } })
```

<a id="sym-593296"></a>

## __anon25df805b0502::__anon25df805b0602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 83 · function

```
__anon25df805b0502::__anon25df805b0602(Audio::FDeviceId Id, FAudioDevice* AudioDevice )
```

Лямбда AST · строки 83–93

```
82 Захват лямбды — []
84 Если (!AudioDevice)
86   Завершает вызов без значения
89 Если (UAudioModulationSubsystem* Subsystem = AudioDevice->GetSubsystem<UAudioModulationSubsystem>())
91   Вызывает Subsystem->ClearAllModulationParameterClampOverrides()
```

<a id="sym-593297"></a>

## UAudioModulationSubsystem::ShouldCreateSubsystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 97 · function

```
bool UAudioModulationSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 97–100

```
99 Возвращает Super::ShouldCreateSubsystem(Outer) && FApp::CanEverRenderAudio()
```

<a id="sym-593298"></a>

## UAudioModulationSubsystem::Deinitialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 102 · function

```
void UAudioModulationSubsystem::Deinitialize()
```

Передаёт управление ModulationParameterClampOverrides.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает ModulationParameterClampOverrides.Empty()
```

<a id="sym-593299"></a>

## UAudioModulationSubsystem::SetModulationParameterClampOverride

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 107 · function

```
void UAudioModulationSubsystem::SetModulationParameterClampOverride(const FString & ParameterName,bool bClamp) const
```

AST с фрагментами · строки 107–112

```
109 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS Audio::SetModulationParameterClampOverride(FName(*ParameterName), bClamp);
111 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-593300"></a>

## UAudioModulationSubsystem::ClearModulationParameterClampOverride

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 114 · function

```
void UAudioModulationSubsystem::ClearModulationParameterClampOverride(const FString & ParameterName) const
```

AST с фрагментами · строки 114–119

```
116 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS Audio::ClearModulationParameterClampOverride(FName(*ParameterName));
118 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-593301"></a>

## UAudioModulationSubsystem::ClearAllModulationParameterClampOverrides

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSubsystem.cpp, строка 121 · function

```
void UAudioModulationSubsystem::ClearAllModulationParameterClampOverrides() const
```

AST с фрагментами · строки 121–126

```
123 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS Audio::ClearAllModulationParameterClampOverrides();
125 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-593302"></a>

## AudioModulation::FAudioModulationSystem::~FAudioModulationSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 87 · function

```
AudioModulation::FAudioModulationSystem::~FAudioModulationSystem()
```

AST · строки 87–92

```
89 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
90   Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
```

<a id="sym-593303"></a>

## AudioModulation::FAudioModulationSystem::Initialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 94 · function

```
void AudioModulation::FAudioModulationSystem::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

AST · строки 94–109

```
96 Ветка препроцессора — #if !UE_BUILD_SHIPPING
97   Записывает в Debugger значение MakeShared<FAudioModulationDebugger>()
100 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
101   Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &FAudioModulationSystem::OnTraceStarted)
104   Объявляет — const TSharedPtr<const IPlugin> AudioModulationInsightsPlugin = IPluginManager::Get().FindPlugin("AudioModulationInsights");
105   Записывает в bIsAudioModulationInsightsPluginEnabled значение (AudioModulationInsightsPlugin.IsValid() && AudioModulationInsightsPlugin->IsEnabled())
108 Записывает в AudioDeviceId значение InitializationParams.AudioDevicePtr->DeviceID
```

<a id="sym-593304"></a>

## AudioModulation::FAudioModulationSystem::OnAuditionEnd

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 111 · function

```
void AudioModulation::FAudioModulationSystem::OnAuditionEnd()
```

Передаёт управление DeactivateAllBusMixes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает DeactivateAllBusMixes()
```

<a id="sym-593305"></a>

## AudioModulation::FAudioModulationSystem::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 117 · function

```
bool AudioModulation::FAudioModulationSystem::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 117–121

```
119 Вызывает check(IsInGameThread())
120 Возвращает ViewportClient ? Debugger->OnPostHelp(*ViewportClient, Stream) : true
```

<a id="sym-593306"></a>

## AudioModulation::FAudioModulationSystem::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 123 · function

```
int32 AudioModulation::FAudioModulationSystem::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 123–127

```
125 Вызывает check(IsInGameThread())
126 Возвращает Canvas ? Debugger->OnRenderStat(*Canvas, X, Y, Font) : Y
```

<a id="sym-593307"></a>

## AudioModulation::FAudioModulationSystem::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 129 · function

```
bool AudioModulation::FAudioModulationSystem::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 129–133

```
131 Вызывает check(IsInGameThread())
132 Возвращает ViewportClient ? Debugger->OnToggleStat(*ViewportClient, Stream) : true
```

<a id="sym-593308"></a>

## AudioModulation::FAudioModulationSystem::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 136 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBus(const USoundControlBus & InBus)
```

AST · строки 136–143

```
138 Вызывает RunCommandOnProcessingThread([this, Settings = FControlBusSettings(InBus)]() mutable { FBusHandle BusHandle = FBusHandle::Create(MoveTemp(Settings), RefProxies.Buses, *this); ManuallyActivatedBuses.Add(MoveTemp(BusHandle)); })
```

<a id="sym-593309"></a>

## AudioModulation::FAudioModulationSystem::ActivateBus::__anon82b265110102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 139 · function

```
AudioModulation::FAudioModulationSystem::ActivateBus::__anon82b265110102()
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — [this, Settings = FControlBusSettings(InBus)]
140 Объявляет — FBusHandle BusHandle = FBusHandle::Create(MoveTemp(Settings), RefProxies.Buses, *this);
141 Вызывает ManuallyActivatedBuses.Add(MoveTemp(BusHandle))
```

<a id="sym-593310"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 145 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(FModulatorBusMixSettings && InSettings)
```

AST · строки 145–163

```
147 Вызывает ActiveBusMixIds.Add(InSettings.GetId())
149 Вызывает RunCommandOnProcessingThread([this, Settings = MoveTemp(InSettings)]() mutable { FBusMixHandle BusMixHandle = FBusMixHandle::Get(Settings.GetId(), RefProxies.BusMixes); if (BusMixHandle.IsValid()) { BusMixHandle.FindProxy().SetMixDataAndEnable(MoveTemp(Settings)); } else { BusMixHandle = FBusMixHandle::Create(MoveTemp(Settings), RefProxies.BusMixes, *this); } ManuallyActivatedBusMixes.Add(MoveTemp(BusMixHandle)); })
```

<a id="sym-593311"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix::__anon82b265110202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 150 · function

```
AudioModulation::FAudioModulationSystem::ActivateBusMix::__anon82b265110202()
```

Лямбда AST · строки 150–162

```
149 Захват лямбды — [this, Settings = MoveTemp(InSettings)]
151 Объявляет — FBusMixHandle BusMixHandle = FBusMixHandle::Get(Settings.GetId(), RefProxies.BusMixes);
152 Если (BusMixHandle.IsValid())
154   Вызывает BusMixHandle.FindProxy().SetMixDataAndEnable(MoveTemp(Settings))
156 Иначе
158   Записывает в BusMixHandle значение FBusMixHandle::Create(MoveTemp(Settings), RefProxies.BusMixes, *this)
161 Вызывает ManuallyActivatedBusMixes.Add(MoveTemp(BusMixHandle))
```

<a id="sym-593312"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 165 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 165–168

```
167 Вызывает ActivateBusMix(FModulatorBusMixSettings(InBusMix))
```

<a id="sym-593313"></a>

## AudioModulation::FAudioModulationSystem::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 170 · function

```
void AudioModulation::FAudioModulationSystem::ActivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST · строки 170–185

```
172 Вызывает RunCommandOnProcessingThread([this, Settings = FModulationGeneratorSettings(InGenerator)]() mutable { FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(Settings.GetId(), RefProxies.Generators); if (GeneratorHandle.IsValid()) { ManuallyActivatedGenerators.Add(MoveTemp(GeneratorHandle)); } else { GeneratorHandle = FGeneratorHandle::Create(MoveTemp(Settings), RefProxies.Generators, *this); GeneratorHandle.FindProxy().Init(AudioDeviceId); } })
```

<a id="sym-593314"></a>

## AudioModulation::FAudioModulationSystem::ActivateGenerator::__anon82b265110302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 173 · function

```
AudioModulation::FAudioModulationSystem::ActivateGenerator::__anon82b265110302()
```

Лямбда AST · строки 173–184

```
172 Захват лямбды — [this, Settings = FModulationGeneratorSettings(InGenerator)]
174 Объявляет — FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(Settings.GetId(), RefProxies.Generators);
175 Если (GeneratorHandle.IsValid())
177   Вызывает ManuallyActivatedGenerators.Add(MoveTemp(GeneratorHandle))
179 Иначе
181   Записывает в GeneratorHandle значение FGeneratorHandle::Create(MoveTemp(Settings), RefProxies.Generators, *this)
182   Вызывает GeneratorHandle.FindProxy().Init(AudioDeviceId)
```

<a id="sym-593315"></a>

## AudioModulation::FAudioModulationSystem::AddReferencedObjects

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 187 · function

```
void AudioModulation::FAudioModulationSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 187–192

```
189 Объявляет — TArray<TObjectPtr<USoundControlBusMix>> GlobalBusMixes;
190 Вызывает ActiveGlobalBusValueMixes.GenerateValueArray(GlobalBusMixes)
191 Вызывает Collector.AddReferencedObjects(GlobalBusMixes)
```

<a id="sym-593316"></a>

## AudioModulation::FAudioModulationSystem::GetReferencerName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 194 · function

```
FString AudioModulation::FAudioModulationSystem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAudioModulationSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает TEXT("FAudioModulationSystem")
```

<a id="sym-593317"></a>

## AudioModulation::FAudioModulationSystem::CalculateModulationValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 199 · function

```
bool AudioModulation::FAudioModulationSystem::CalculateModulationValue(FModulationPatchProxy & OutProxy,float & OutValue) const
```

AST · строки 199–211

```
201 Вызывает check(IsInProcessingThread())
202 Если (OutProxy.IsBypassed())
204   Возвращает false
207 Объявляет — const float InitValue = OutValue;
208 Вызывает OutProxy.Update()
209 Записывает в OutValue значение OutProxy.GetValue()
210 Возвращает !FMath::IsNearlyEqual(InitValue, OutValue)
```

<a id="sym-593318"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 213 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBus(const USoundControlBus & InBus)
```

AST · строки 213–225

```
215 Вызывает ClearGlobalBusMixValue(InBus)
217 Вызывает RunCommandOnProcessingThread([this, BusId = static_cast<FBusId>(InBus.GetUniqueID())]() { FBusHandle BusHandle = FBusHandle::Get(BusId, RefProxies.Buses); if (BusHandle.IsValid()) { ManuallyActivatedBuses.Remove(BusHandle); } })
```

<a id="sym-593319"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBus::__anon82b265110402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 218 · function

```
AudioModulation::FAudioModulationSystem::DeactivateBus::__anon82b265110402()
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — [this, BusId = static_cast<FBusId>(InBus.GetUniqueID())]
219 Объявляет — FBusHandle BusHandle = FBusHandle::Get(BusId, RefProxies.Buses);
220 Если (BusHandle.IsValid())
222   Вызывает ManuallyActivatedBuses.Remove(BusHandle)
```

<a id="sym-593320"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 227 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 227–240

```
229 Вызывает ActiveBusMixIds.Remove(InBusMix.GetUniqueID())
231 Вызывает RunCommandOnProcessingThread([this, BusMixId = static_cast<FBusMixId>(InBusMix.GetUniqueID())]() { FBusMixHandle MixHandle = FBusMixHandle::Get(BusMixId, RefProxies.BusMixes); if (MixHandle.IsValid()) { FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy(); MixProxy.SetStopping(); } })
```

<a id="sym-593321"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMix::__anon82b265110502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 232 · function

```
AudioModulation::FAudioModulationSystem::DeactivateBusMix::__anon82b265110502()
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [this, BusMixId = static_cast<FBusMixId>(InBusMix.GetUniqueID())]
233 Объявляет — FBusMixHandle MixHandle = FBusMixHandle::Get(BusMixId, RefProxies.BusMixes);
234 Если (MixHandle.IsValid())
236   Объявляет — FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy();
237   Вызывает MixProxy.SetStopping()
```

<a id="sym-593322"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 242 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMixByID(const uint32 ID)
```

AST · строки 242–255

```
244 Вызывает ActiveBusMixIds.Remove(ID)
246 Вызывает RunCommandOnProcessingThread([this, BusMixId = static_cast<FBusMixId>(ID)]() { FBusMixHandle MixHandle = FBusMixHandle::Get(BusMixId, RefProxies.BusMixes); if (MixHandle.IsValid()) { FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy(); MixProxy.SetStopping(); } })
```

<a id="sym-593323"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMixByID::__anon82b265110602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 247 · function

```
AudioModulation::FAudioModulationSystem::DeactivateBusMixByID::__anon82b265110602()
```

Лямбда AST · строки 247–254

```
246 Захват лямбды — [this, BusMixId = static_cast<FBusMixId>(ID)]
248 Объявляет — FBusMixHandle MixHandle = FBusMixHandle::Get(BusMixId, RefProxies.BusMixes);
249 Если (MixHandle.IsValid())
251   Объявляет — FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy();
252   Вызывает MixProxy.SetStopping()
```

<a id="sym-593324"></a>

## AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 257 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes()
```

AST · строки 257–270

```
259 Вызывает ClearAllGlobalBusMixValues()
261 Вызывает ActiveBusMixIds.Empty()
263 Вызывает RunCommandOnProcessingThread([this]() { for (auto& [BusMixId, MixProxy] : RefProxies.BusMixes) { MixProxy.SetStopping(); } })
```

<a id="sym-593325"></a>

## AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes::__anon82b265110702

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 264 · function

```
AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes::__anon82b265110702()
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [this]
265 Перебор — for (auto& [BusMixId, MixProxy] : RefProxies.BusMixes)
267   Вызывает MixProxy.SetStopping()
```

<a id="sym-593326"></a>

## AudioModulation::FAudioModulationSystem::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 272 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST · строки 272–282

```
274 Вызывает RunCommandOnProcessingThread([this, GeneratorId = static_cast<FGeneratorId>(InGenerator.GetUniqueID())]() { FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(GeneratorId, RefProxies.Generators); if (GeneratorHandle.IsValid()) { ManuallyActivatedGenerators.Remove(GeneratorHandle); } })
```

<a id="sym-593327"></a>

## AudioModulation::FAudioModulationSystem::DeactivateGenerator::__anon82b265110802

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 275 · function

```
AudioModulation::FAudioModulationSystem::DeactivateGenerator::__anon82b265110802()
```

Лямбда AST · строки 275–281

```
274 Захват лямбды — [this, GeneratorId = static_cast<FGeneratorId>(InGenerator.GetUniqueID())]
276 Объявляет — FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(GeneratorId, RefProxies.Generators);
277 Если (GeneratorHandle.IsValid())
279   Вызывает ManuallyActivatedGenerators.Remove(GeneratorHandle)
```

<a id="sym-593328"></a>

## AudioModulation::FAudioModulationSystem::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 285 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugBusFilter(const FString * InFilter)
```

Передаёт управление Debugger->SetDebugBusFilter с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает Debugger->SetDebugBusFilter(InFilter)
```

<a id="sym-593329"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 290 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

Передаёт управление Debugger->SetDebugGeneratorsEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Debugger->SetDebugGeneratorsEnabled(bInIsEnabled)
```

<a id="sym-593330"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 295 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter(const FString * InFilter)
```

Передаёт управление Debugger->SetDebugGeneratorFilter с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает Debugger->SetDebugGeneratorFilter(InFilter)
```

<a id="sym-593331"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 300 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInEnabled)
```

Передаёт управление Debugger->SetDebugGeneratorTypeFilter с аргументами InFilter, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает Debugger->SetDebugGeneratorTypeFilter(InFilter, bInEnabled)
```

<a id="sym-593332"></a>

## AudioModulation::FAudioModulationSystem::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 305 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

Передаёт управление Debugger->SetDebugActiveMixesEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает Debugger->SetDebugActiveMixesEnabled(bInIsEnabled)
```

<a id="sym-593333"></a>

## AudioModulation::FAudioModulationSystem::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 310 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

Передаёт управление Debugger->SetDebugActiveGlobalMixesEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает Debugger->SetDebugActiveGlobalMixesEnabled(bInIsEnabled)
```

<a id="sym-593334"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 315 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled(bool bInIsEnabled)
```

Передаёт управление Debugger->SetDebugMatrixEnabled с аргументами bInIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает Debugger->SetDebugMatrixEnabled(bInIsEnabled)
```

<a id="sym-593335"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 320 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugMixFilter(const FString * InNameFilter)
```

Передаёт управление Debugger->SetDebugMixFilter с аргументами InNameFilter. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает Debugger->SetDebugMixFilter(InNameFilter)
```

<a id="sym-593336"></a>

## AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 326 · function

```
void AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue(USoundControlBus & InBus,float InValue,float InFadeTime)
```

AST · строки 326–355

```
328 Если (ActiveGlobalBusValueMixes.Contains(InBus.GetUniqueID()))
330   Объявляет — TObjectPtr<USoundControlBusMix> GlobalMix = ActiveGlobalBusValueMixes.FindRef(InBus.GetUniqueID());
332   Если (ensure(!GlobalMix->MixStages.IsEmpty()))
334     Записывает в GlobalMix->MixStages[0].Value.TargetValue значение InValue
335     Вызывает UpdateMix(*GlobalMix, InFadeTime)
337     Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "GlobalBusMix for ControlBus '%ls' updated, target set to '%0.4f'.", *InBus.GetName(), InValue)
340 Иначе
342   Объявляет — const FName MixName(*FString::Printf(TEXT("%s_GlobalMix"), *InBus.GetName()));
343   Если (TObjectPtr<USoundControlBusMix> NewGlobalMix = CreateBusMixFromValue(MixName, { &InBus }, InValue, InFadeTime))
345     Вызывает ActiveGlobalBusValueMixes.Add(InBus.GetUniqueID(), NewGlobalMix)
346     Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "GlobalBusMix for ControlBus '%ls' activated, target set to '%0.4f'.", *InBus.GetName(), InValue)
347     Вызывает ActivateBusMix(*NewGlobalMix)
349   Иначе
351     Вызывает UE_LOGF(LogAudioModulation, Warning, "Could not set Global Bus Mix value: failed to allocate new Global Bus Mix for bus %ls.", *InBus.GetName())
```

<a id="sym-593337"></a>

## AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 357 · function

```
void AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue(const USoundControlBus & InBus,float InFadeTime)
```

AST · строки 357–374

```
359 Объявляет — const uint32 BusID = InBus.GetUniqueID();
360 Если (TObjectPtr<USoundControlBusMix> GlobalMix = ActiveGlobalBusValueMixes.FindRef(BusID))
362   Если (ensure(!GlobalMix->MixStages.IsEmpty()))
364     Записывает в GlobalMix->MixStages[0].Value.ReleaseTime значение InFadeTime
365     Вызывает DeactivateBusMix(*GlobalMix)
366     Вызывает ActiveGlobalBusValueMixes.Remove(BusID)
367     Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "GlobalBusMix for ControlBus '%ls' cleared.", *InBus.GetName())
370 Иначе
372   Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "GlobalBusMix for ControlBus '%ls' not active, ignoring clear request.", *InBus.GetName())
```

<a id="sym-593338"></a>

## AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 376 · function

```
void AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues(float InFadeTime)
```

AST · строки 376–389

```
378 Объявляет — TArray<TObjectPtr<USoundControlBusMix>> GlobalBusMixes;
379 Вызывает ActiveGlobalBusValueMixes.GenerateValueArray(GlobalBusMixes)
380 Перебор — for (const TObjectPtr<USoundControlBusMix>& BusMix : GlobalBusMixes)
382   Если (ensure(!BusMix->MixStages.IsEmpty()))
384     Вызывает ClearGlobalBusMixValue(*BusMix->MixStages[0].Bus, InFadeTime)
388 Вызывает ActiveGlobalBusValueMixes.Reset()
```

<a id="sym-593339"></a>

## AudioModulation::FAudioModulationSystem::IsBusMixGlobal

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 391 · function

```
bool AudioModulation::FAudioModulationSystem::IsBusMixGlobal(FBusMixId InBusMixId) const
```

Возвращает результат ActiveGlobalBusValueMixes.Contains с аргументами InBusMixId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–395

```
394 Возвращает ActiveGlobalBusValueMixes.Contains(InBusMixId)
```

<a id="sym-593340"></a>

## AudioModulation::FAudioModulationSystem::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 397 · function

```
USoundControlBusMix * AudioModulation::FAudioModulationSystem::CreateBusMixFromValue(FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime,float ReleaseTime,UObject * InOuter)
```

AST · строки 397–434

```
403 Объявляет — UObject* Outer = InOuter ? InOuter : static_cast<UObject*>(GetTransientPackage());
404 Если (TObjectPtr<USoundControlBusMix> NewGlobalMix = NewObject<USoundControlBusMix>(Outer, Name))
406   Перебор — for (USoundControlBus* Bus : Buses)
408     Если (Bus)
410       Объявляет — FSoundModulationMixValue MixValue;
411       Записывает в MixValue.TargetValue значение Value
413       Если (AttackTime >= 0.0f)
415         Записывает в MixValue.AttackTime значение AttackTime
418       Если (ReleaseTime >= 0.0f)
420         Записывает в MixValue.ReleaseTime значение ReleaseTime
423       Объявляет — FSoundControlBusMixStage MixStage;
424       Записывает в MixStage.Bus значение Bus
425       Записывает в MixStage.Value значение MixValue
427       Вызывает NewGlobalMix->MixStages.Emplace(MoveTemp(MixStage))
430   Возвращает NewGlobalMix
433 Возвращает nullptr
```

<a id="sym-593341"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 436 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValue(const Audio::FModulatorHandle & InModulatorHandle,float & OutValue) const
```

AST · строки 436–491

```
438 Объявляет — const EModulatorType ModulatorType = static_cast<EModulatorType>(InModulatorHandle.GetTypeId());
440 Выбор ветви — switch (ModulatorType)
442   Ветка EModulatorType::Patch
446     Если (const FModulationPatchRefProxy* PatchProxy = RefProxies.Patches.Find(static_cast<FPatchId>(InModulatorHandle.GetModulatorId())))
448       Если (!PatchProxy->IsBypassed())
450         Записывает в OutValue значение PatchProxy->GetValue()
451         Возвращает true
455     Выходит из ближайшего цикла или switch — break;
457   Ветка EModulatorType::Bus
459     Если (const FControlBusProxy* BusProxy = RefProxies.Buses.Find(static_cast<FBusId>(InModulatorHandle.GetModulatorId())))
461       Если (!BusProxy->IsBypassed())
463         Записывает в OutValue значение BusProxy->GetValue()
464         Возвращает true
468     Выходит из ближайшего цикла или switch — break;
470   Ветка EModulatorType::Generator
472     Если (const FModulatorGeneratorProxy* GeneratorProxy = RefProxies.Generators.Find(static_cast<FGeneratorId>(InModulatorHandle.GetModulatorId())))
474       Если (!GeneratorProxy->IsBypassed())
476         Записывает в OutValue значение GeneratorProxy->GetValue()
477         Возвращает true
481     Выходит из ближайшего цикла или switch — break;
483   Ветка default
485     Операция — static_assert(static_cast<uint32>(EModulatorType::COUNT) == 3, "Possible missing modulator type coverage in switch statement");
487     Выходит из ближайшего цикла или switch — break;
490 Возвращает false
```

<a id="sym-593342"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 493 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & InModulatorHandle,float & OutValue) const
```

AST · строки 493–504

```
495 Объявляет — FScopeLock Lock(&ThreadSafeModValueCritSection);
497 Если (const float* Value = ThreadSafeModValueMap.Find(InModulatorHandle.GetModulatorId()))
499   Записывает в OutValue значение *Value
500   Возвращает true
503 Возвращает false
```

<a id="sym-593343"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 506 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(uint32 ModulatorID,float & OutValue) const
```

AST · строки 506–517

```
508 Объявляет — FScopeLock Lock(&ThreadSafeModValueCritSection);
510 Если (const float* Value = ThreadSafeModValueMap.Find(ModulatorID))
512   Записывает в OutValue значение *Value
513   Возвращает true
516 Возвращает false
```

<a id="sym-593344"></a>

## AudioModulation::FAudioModulationSystem::GetAudioDeviceId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 519 · function

```
Audio::FDeviceId AudioModulation::FAudioModulationSystem::GetAudioDeviceId() const
```

AST · строки 519–522

```
521 Возвращает AudioDeviceId
```

<a id="sym-593345"></a>

## AudioModulation::FAudioModulationSystem::IsInProcessingThread

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 524 · function

```
bool AudioModulation::FAudioModulationSystem::IsInProcessingThread() const
```

AST · строки 524–527

```
526 Возвращает ProcessingThreadId == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-593346"></a>

## AudioModulation::FAudioModulationSystem::ProcessModulators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 529 · function

```
void AudioModulation::FAudioModulationSystem::ProcessModulators(const double InElapsed)
```

AST · строки 529–646

```
531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioModulationSystem::ProcessModulators)
535 Записывает в ProcessingThreadId значение FPlatformTLS::GetCurrentThreadId()
537 Объявляет — int32 CommandsProcessed = 0;
538 Объявляет — TUniqueFunction<void()> Command;
539 Цикл с условием — while (ProcessingThreadCommandQueue.Dequeue(Command))
541   Вызывает Command()
542   Операция — ++CommandsProcessed
545 Объявляет — TMap<Audio::FModulatorId, float> NewModulatorValues;
548 Перебор — for (TPair<FGeneratorId, FModulatorGeneratorProxy>& Pair : RefProxies.Generators)
550   Вызывает Pair.Value.PumpCommands()
551   Вызывает Pair.Value.Update(InElapsed)
552   Вызывает NewModulatorValues.Add(static_cast<Audio::FModulatorId>(Pair.Key), Pair.Value.GetValue())
556 Перебор — for (TPair<FBusId, FControlBusProxy>& Pair : RefProxies.Buses)
558   Вызывает Pair.Value.Reset()
559   Вызывает Pair.Value.MixGenerators()
564 Объявляет — TSet<FBusMixId> StoppedMixIds;
565 Перебор — for (TPair<FBusMixId, FModulatorBusMixProxy>& Pair : RefProxies.BusMixes)
567   Объявляет — const FModulatorBusMixProxy::EStatus LastStatus = Pair.Value.GetStatus();
568   Вызывает Pair.Value.Update(InElapsed, RefProxies.Buses)
569   Объявляет — const FModulatorBusMixProxy::EStatus CurrentStatus = Pair.Value.GetStatus();
571   Выбор ветви — switch (CurrentStatus)
573     Ветка FModulatorBusMixProxy::EStatus::Enabled
574     Ветка FModulatorBusMixProxy::EStatus::Stopping
575       Выходит из ближайшего цикла или switch — break;
577     Ветка FModulatorBusMixProxy::EStatus::Stopped
579       Если (LastStatus != CurrentStatus)
581         Вызывает UE_LOGF(LogAudioModulation, Verbose, "Audio modulation mix '%ls' stopped.", *Pair.Value.GetName().ToString())
583       Вызывает StoppedMixIds.Add(Pair.Key)
585       Выходит из ближайшего цикла или switch — break;
587     Ветка default
589       Вызывает checkf(false, TEXT("Invalid or unsupported BusMix EStatus state advancement."))
591       Выходит из ближайшего цикла или switch — break;
598 Перебор — for (const FBusMixId& MixId : StoppedMixIds)
600   Объявляет — FBusMixHandle MixHandle = FBusMixHandle::Get(MixId, RefProxies.BusMixes);
603   Вызывает check(MixHandle.IsValid())
607   Вызывает check(MixHandle.FindProxy().GetRefCount() == 2)
609   Вызывает ManuallyActivatedBusMixes.Remove(MoveTemp(MixHandle))
612 Перебор — for (TPair<FPatchId, FModulationPatchRefProxy>& Pair : RefProxies.Patches)
614   Объявляет — FModulationPatchRefProxy& PatchProxy = Pair.Value;
615   Если (!PatchProxy.IsBypassed())
617     Вызывает PatchProxy.Update()
618     Вызывает NewModulatorValues.Add(static_cast<Audio::FModulatorId>(Pair.Key), PatchProxy.GetValue())
622 Перебор — for (const TPair<FBusId, FControlBusProxy>& Pair : RefProxies.Buses)
624   Вызывает NewModulatorValues.Add(static_cast<Audio::FModulatorId>(Pair.Key), Pair.Value.GetValue())
628 Объявляет — FScopeLock Lock(&ThreadSafeModValueCritSection);
629 Записывает в ThreadSafeModValueMap значение MoveTemp(NewModulatorValues)
633 Вызывает SET_DWORD_STAT(STAT_AudioModulationBusCount, RefProxies.Buses.Num())
634 Вызывает SET_DWORD_STAT(STAT_AudioModulationMixCount, RefProxies.BusMixes.Num())
635 Вызывает SET_DWORD_STAT(STAT_AudioModulationGeneratorCount, RefProxies.Generators.Num())
636 Вызывает SET_DWORD_STAT(STAT_AudioModulationPatchCount, RefProxies.Patches.Num())
637 Вызывает SET_DWORD_STAT(STAT_AudioModulationProcQueueCount, CommandsProcessed)
639 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
640   Вызывает UpdateAudioInsightsTraceMessages(InElapsed)
643 Ветка препроцессора — #if !UE_BUILD_SHIPPING
644   Вызывает Debugger->UpdateDebugData(InElapsed, RefProxies, AudioDeviceId)
```

<a id="sym-593347"></a>

## AudioModulation::FAudioModulationSystem::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 648 · function

```
bool AudioModulation::FAudioModulationSystem::IsControlBusMixActive(const USoundControlBusMix & InBusMix)
```

AST · строки 648–652

```
650 Объявляет — FBusMixId BusMixId = static_cast<FBusMixId>(InBusMix.GetUniqueID());
651 Возвращает ActiveBusMixIds.Contains(BusMixId)
```

<a id="sym-593348"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 654 · function

```
void AudioModulation::FAudioModulationSystem::SaveMixToProfile(const USoundControlBusMix & InBusMix,const int32 InProfileIndex)
```

AST · строки 654–720

```
656 Вызывает check(IsInGameThread())
658 Вызывает RunCommandOnProcessingThread([this, MixToSerialize = TWeakObjectPtr<const USoundControlBusMix>(&InBusMix), InProfileIndex]() { if (!MixToSerialize.IsValid()) { return; } const FBusMixId MixId = static_cast<FBusMixId>(MixToSerialize->GetUniqueID()); const FString MixName = MixToSerialize->GetName(); FBusMixHandle MixHandle = FBusMixHandle::Get(MixId, RefProxies.BusMixes); const bool bIsActive = MixHandle.IsValid(); if (!MixHandle.IsValid()) { UE_LOGF(LogAudioModulation, Display, "Mix '%ls' is inactive, saving default object to profile '%i'.", *MixName, InProfileIndex); AsyncTask(ENamedThreads::GameThread, [this, MixToSerialize, InProfileIndex]() { AudioModulation::FProfileSerializer::Serialize(*MixToSerialize.Get(), InProfileIndex); }); return; } UE_LOGF(LogAudioModulation, Display, "Mix '%ls' is active, saving current mix proxy state to profile '%i'.", *MixName, InProfileIndex); AudioModulation::FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy(); TMap<FBusId, FSoundModulationMixValue> PassedStageInfo; for (TPair<FBusId, FModulatorBusMixStageProxy>& Pair : MixProxy.Stages) { FModulatorBusMixStageProxy& Stage = Pair.Value; PassedStageInfo.Add(Pair.Key, Stage.Value); } AsyncTask(ENamedThreads::GameThread, [this, PassedStageInfo, MixToSerialize, InProfileIndex]() { if (!MixToSerialize.IsValid()) { return; } TMap<FBusId, FSoundModulationMixValue> StageInfo = PassedStageInfo; USoundControlBusMix* TempMix = NewObject<USoundControlBusMix>(GetTransientPackage(), *FGuid::NewGuid().ToString(EGuidFormats::Short)); // Buses on proxy may differ than those on uobject definition, so iterate and find by cached ids // and add to temp mix to be serialized. for (TObjectIterator<USoundControlBus> Itr; Itr; ++Itr) { if (USoundControlBus* Bus = *Itr) { FBusId ItrBusId = static_cast<FBusId>(Bus->GetUniqueID()); if (FSoundModulationMixValue* Value = StageInfo.Find(ItrBusId)) { FSoundControlBusMixStage BusMixStage; BusMixStage.Bus = Bus; BusMixStage.Value = *Value; TempMix->MixStages.Add(MoveTemp(BusMixStage)); } } } const FString MixPath = MixToSerialize->GetPathName(); AudioModulation::FProfileSerializer::Serialize(*TempMix, InProfileIndex, &MixPath); }); })
```

<a id="sym-593349"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 659 · function

```
AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902()
```

Лямбда AST · строки 659–719

```
658 Захват лямбды — [this, MixToSerialize = TWeakObjectPtr<const USoundControlBusMix>(&InBusMix), InProfileIndex]
660 Если (!MixToSerialize.IsValid())
662   Завершает вызов без значения
665 Объявляет — const FBusMixId MixId = static_cast<FBusMixId>(MixToSerialize->GetUniqueID());
666 Объявляет — const FString MixName = MixToSerialize->GetName();
668 Объявляет — FBusMixHandle MixHandle = FBusMixHandle::Get(MixId, RefProxies.BusMixes);
669 Объявляет — const bool bIsActive = MixHandle.IsValid();
670 Если (!MixHandle.IsValid())
672   Вызывает UE_LOGF(LogAudioModulation, Display, "Mix '%ls' is inactive, saving default object to profile '%i'.", *MixName, InProfileIndex)
673   Вызывает AsyncTask(ENamedThreads::GameThread, [this, MixToSerialize, InProfileIndex]() { AudioModulation::FProfileSerializer::Serialize(*MixToSerialize.Get(), InProfileIndex); })
677   Завершает вызов без значения
680 Вызывает UE_LOGF(LogAudioModulation, Display, "Mix '%ls' is active, saving current mix proxy state to profile '%i'.", *MixName, InProfileIndex)
681 Объявляет — AudioModulation::FModulatorBusMixProxy& MixProxy = MixHandle.FindProxy();
682 Объявляет — TMap<FBusId, FSoundModulationMixValue> PassedStageInfo;
683 Перебор — for (TPair<FBusId, FModulatorBusMixStageProxy>& Pair : MixProxy.Stages)
685   Объявляет — FModulatorBusMixStageProxy& Stage = Pair.Value;
686   Вызывает PassedStageInfo.Add(Pair.Key, Stage.Value)
689 Вызывает AsyncTask(ENamedThreads::GameThread, [this, PassedStageInfo, MixToSerialize, InProfileIndex]() { if (!MixToSerialize.IsValid()) { return; } TMap<FBusId, FSoundModulationMixValue> StageInfo = PassedStageInfo; USoundControlBusMix* TempMix = NewObject<USoundControlBusMix>(GetTransientPackage(), *FGuid::NewGuid().ToString(EGuidFormats::Short)); // Buses on proxy may differ than those on uobject definition, so iterate and find by cached ids // and add to temp mix to be serialized. for (TObjectIterator<USoundControlBus> Itr; Itr; ++Itr) { if (USoundControlBus* Bus = *Itr) { FBusId ItrBusId = static_cast<FBusId>(Bus->GetUniqueID()); if (FSoundModulationMixValue* Value = StageInfo.Find(ItrBusId)) { FSoundControlBusMixStage BusMixStage; BusMixStage.Bus = Bus; BusMixStage.Value = *Value; TempMix->MixStages.Add(MoveTemp(BusMixStage)); } } } const FString MixPath = MixToSerialize->GetPathName(); AudioModulation::FProfileSerializer::Serialize(*TempMix, InProfileIndex, &MixPath); })
```

<a id="sym-593350"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902::__anon82b265110a02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 674 · function

```
AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902::__anon82b265110a02()
```

Лямбда AST · строки 674–676

```
673 Захват лямбды — [this, MixToSerialize, InProfileIndex]
675 Вызывает AudioModulation::FProfileSerializer::Serialize(*MixToSerialize.Get(), InProfileIndex)
```

<a id="sym-593351"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902::__anon82b265110b02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 690 · function

```
AudioModulation::FAudioModulationSystem::SaveMixToProfile::__anon82b265110902::__anon82b265110b02()
```

Лямбда AST · строки 690–718

```
689 Захват лямбды — [this, PassedStageInfo, MixToSerialize, InProfileIndex]
691 Если (!MixToSerialize.IsValid())
693   Завершает вызов без значения
696 Объявляет — TMap<FBusId, FSoundModulationMixValue> StageInfo = PassedStageInfo;
697 Объявляет — USoundControlBusMix* TempMix = NewObject<USoundControlBusMix>(GetTransientPackage(), *FGuid::NewGuid().ToString(EGuidFormats::Short));
701 Цикл — for (TObjectIterator<USoundControlBus> Itr; Itr; ++Itr)
703   Если (USoundControlBus* Bus = *Itr)
705     Объявляет — FBusId ItrBusId = static_cast<FBusId>(Bus->GetUniqueID());
706     Если (FSoundModulationMixValue* Value = StageInfo.Find(ItrBusId))
708       Объявляет — FSoundControlBusMixStage BusMixStage;
709       Записывает в BusMixStage.Bus значение Bus
710       Записывает в BusMixStage.Value значение *Value
711       Вызывает TempMix->MixStages.Add(MoveTemp(BusMixStage))
716 Объявляет — const FString MixPath = MixToSerialize->GetPathName();
717 Вызывает AudioModulation::FProfileSerializer::Serialize(*TempMix, InProfileIndex, &MixPath)
```

<a id="sym-593352"></a>

## AudioModulation::FAudioModulationSystem::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 722 · function

```
TArray<FSoundControlBusMixStage> AudioModulation::FAudioModulationSystem::LoadMixFromProfile(const int32 InProfileIndex,USoundControlBusMix & OutBusMix)
```

AST · строки 722–734

```
724 Объявляет — const FString TempName = FGuid::NewGuid().ToString(EGuidFormats::Short);
725 Если (USoundControlBusMix* TempMix = NewObject<USoundControlBusMix>(GetTransientPackage(), *TempName))
727   Объявляет — const FString MixPath = OutBusMix.GetPathName();
728   Вызывает AudioModulation::FProfileSerializer::Deserialize(InProfileIndex, *TempMix, &MixPath)
729   Вызывает UpdateMix(TempMix->MixStages, OutBusMix)
730   Возвращает TempMix->MixStages
733 Возвращает TArray<FSoundControlBusMixStage>()
```

<a id="sym-593353"></a>

## AudioModulation::FAudioModulationSystem::RunCommandOnProcessingThread

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 736 · function

```
void AudioModulation::FAudioModulationSystem::RunCommandOnProcessingThread(TUniqueFunction<void ()> Cmd)
```

AST · строки 736–746

```
738 Если (IsInProcessingThread())
740   Вызывает Cmd()
742 Иначе
744   Вызывает ProcessingThreadCommandQueue.Enqueue(MoveTemp(Cmd))
```

<a id="sym-593354"></a>

## AudioModulation::FAudioModulationSystem::OnTraceStarted

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 749 · function

```
void AudioModulation::FAudioModulationSystem::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

Выполняет присваивание ModulatorActivePingTimeSec из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 749–753

```
752 Записывает в ModulatorActivePingTimeSec значение 0.0f
```

<a id="sym-593355"></a>

## AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 755 · function

```
void AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages(const double InElapsed)
```

AST · строки 755–867

```
757 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
758 Если (!bIsAudioModulationInsightsPluginEnabled || !bChannelEnabled)
760   Завершает вызов без значения
763 Вызывает RunCommandOnProcessingThread([this, InElapsed]() { ModulatorActivePingTimeSec -= InElapsed; CurrentlyActiveModulatorIds.Reset(); for (const auto& [GeneratorId, GeneratorProxy] : RefProxies.Generators) { TraceUpdateModulatorMessage<FModulatorGeneratorProxy>(GeneratorId, GeneratorProxy, EModulatorTraceType::Generator); CurrentlyActiveModulatorIds.Emplace(GeneratorId); } for (const auto& [PatchId, ParamaterPatchProxy] : RefProxies.Patches) { const int32 NumStages = ParamaterPatchProxy.InputProxies.Num(); ContributingModulatorIds.Reset(); ContributingModulatorValues.Reset(); for (const FModulationInputProxy& Input : ParamaterPatchProxy.InputProxies) { ContributingModulatorIds.Emplace(Input.BusHandle.GetId()); ContributingModulatorValues.Emplace(Input.ModStageValue); } TraceUpdateModulatorMessage<FModulationPatchRefProxy>(PatchId, ParamaterPatchProxy, EModulatorTraceType::ParameterPatch, ContributingModulatorIds, ContributingModulatorValues); CurrentlyActiveModulatorIds.Emplace(PatchId); } // For keeping track of the relationship between ControlBusMix (Id, value) and a ControlBus. Allowing ControlBuses to send through ControlBusMixes as contributors. ControlBusMixContributingDataContainer.Reset(); for (const auto& [BusMixId, ModulatorBusMixProxy] : RefProxies.BusMixes) { const FModulatorBusMixProxy::EStatus CurrentStatus = ModulatorBusMixProxy.GetStatus(); switch (CurrentStatus) { case FModulatorBusMixProxy::EStatus::Enabled: case FModulatorBusMixProxy::EStatus::Stopping: { const int32 NumStages = ModulatorBusMixProxy.Stages.Num(); ContributingModulatorIds.Reset(); ContributingModulatorValues.Reset(); for (const auto& [BusId, BusMixStageProxy] : ModulatorBusMixProxy.Stages) { ContributingModulatorIds.Emplace(BusId); ContributingModulatorValues.Emplace(BusMixStageProxy.Value.GetCurrentValue()); // Note: Intentionally do not empty this each BusMix iteration, as we require all data to be available for ControlBus contributing logic below ControlBusMixContributingDataContainer.Emplace(AudioInsightsControlBusMixData{BusMixId, BusId, BusMixStageProxy.Value.GetCurrentValue()}); } TraceUpdateModulatorMessage<FModulatorBusMixProxy>(BusMixId, ModulatorBusMixProxy, EModulatorTraceType::ControlBusMix, ContributingModulatorIds, ContributingModulatorValues); CurrentlyActiveModulatorIds.Emplace(BusMixId); } break; default: break; } } for (const auto& [BusId, ControlBusProxy] : RefProxies.Buses) { ContributingModulatorIds.Reset(); ContributingModulatorValues.Reset(); for (const FGeneratorHandle& GeneratorHandle : ControlBusProxy.GetGeneratorHandles()) { ContributingModulatorIds.Emplace(GeneratorHandle.GetId()); ContributingModulatorValues.Emplace(GeneratorHandle.FindProxy().GetValue()); } // Note: Multiple ControlBusMixes can contain the same ControlBus, therefore we must iterate over all ControlBusMixContributingDataContainer for (const AudioInsightsControlBusMixData& AudioInsightsControlBusMixData : ControlBusMixContributingDataContainer) { if (BusId == AudioInsightsControlBusMixData.ControlBusId) { ContributingModulatorIds.Emplace(AudioInsightsControlBusMixData.ControlBusMixId); ContributingModulatorValues.Emplace(AudioInsightsControlBusMixData.Value); } } TraceUpdateModulatorMessage<FControlBusProxy>(BusId, ControlBusProxy, EModulatorTraceType::ControlBus, ContributingModulatorIds, ContributingModulatorValues); CurrentlyActiveModulatorIds.Emplace(BusId); } for (const Audio::FModulatorId PreviouslyActiveModulatorId : PreviouslyActiveModulatorIds) { if (!CurrentlyActiveModulatorIds.Contains(PreviouslyActiveModulatorId)) { TraceDeactivateModulatorMessage(PreviouslyActiveModulatorId); } } PreviouslyActiveModulatorIds = CurrentlyActiveModulatorIds; if (ModulatorActivePingTimeSec <= 0.0f) { ModulatorActivePingTimeSec = ModulatorActivePingIntervalTimeSec; } })
```

<a id="sym-593356"></a>

## AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages::__anon82b265110c02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 764 · function

```
AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages::__anon82b265110c02()
```

Лямбда AST · строки 764–866

```
763 Захват лямбды — [this, InElapsed]
765 Обновляет ModulatorActivePingTimeSec операцией -= с InElapsed
767 Вызывает CurrentlyActiveModulatorIds.Reset()
769 Перебор — for (const auto& [GeneratorId, GeneratorProxy] : RefProxies.Generators)
771   Вызывает TraceUpdateModulatorMessage<FModulatorGeneratorProxy>(GeneratorId, GeneratorProxy, EModulatorTraceType::Generator)
772   Вызывает CurrentlyActiveModulatorIds.Emplace(GeneratorId)
775 Перебор — for (const auto& [PatchId, ParamaterPatchProxy] : RefProxies.Patches)
777   Объявляет — const int32 NumStages = ParamaterPatchProxy.InputProxies.Num();
779   Вызывает ContributingModulatorIds.Reset()
780   Вызывает ContributingModulatorValues.Reset()
782   Перебор — for (const FModulationInputProxy& Input : ParamaterPatchProxy.InputProxies)
784     Вызывает ContributingModulatorIds.Emplace(Input.BusHandle.GetId())
785     Вызывает ContributingModulatorValues.Emplace(Input.ModStageValue)
788   Вызывает TraceUpdateModulatorMessage<FModulationPatchRefProxy>(PatchId, ParamaterPatchProxy, EModulatorTraceType::ParameterPatch, ContributingModulatorIds, ContributingModulatorValues)
789   Вызывает CurrentlyActiveModulatorIds.Emplace(PatchId)
793 Вызывает ControlBusMixContributingDataContainer.Reset()
795 Перебор — for (const auto& [BusMixId, ModulatorBusMixProxy] : RefProxies.BusMixes)
797   Объявляет — const FModulatorBusMixProxy::EStatus CurrentStatus = ModulatorBusMixProxy.GetStatus();
799   Выбор ветви — switch (CurrentStatus)
801     Ветка FModulatorBusMixProxy::EStatus::Enabled
802     Ветка FModulatorBusMixProxy::EStatus::Stopping
804       Объявляет — const int32 NumStages = ModulatorBusMixProxy.Stages.Num();
806       Вызывает ContributingModulatorIds.Reset()
807       Вызывает ContributingModulatorValues.Reset()
809       Перебор — for (const auto& [BusId, BusMixStageProxy] : ModulatorBusMixProxy.Stages)
811         Вызывает ContributingModulatorIds.Emplace(BusId)
812         Вызывает ContributingModulatorValues.Emplace(BusMixStageProxy.Value.GetCurrentValue())
815         Вызывает ControlBusMixContributingDataContainer.Emplace(AudioInsightsControlBusMixData{BusMixId, BusId, BusMixStageProxy.Value.GetCurrentValue()})
818       Вызывает TraceUpdateModulatorMessage<FModulatorBusMixProxy>(BusMixId, ModulatorBusMixProxy, EModulatorTraceType::ControlBusMix, ContributingModulatorIds, ContributingModulatorValues)
819       Вызывает CurrentlyActiveModulatorIds.Emplace(BusMixId)
821       Выходит из ближайшего цикла или switch — break;
823     Ветка default
823       Выходит из ближайшего цикла или switch — break;
827 Перебор — for (const auto& [BusId, ControlBusProxy] : RefProxies.Buses)
829   Вызывает ContributingModulatorIds.Reset()
830   Вызывает ContributingModulatorValues.Reset()
832   Перебор — for (const FGeneratorHandle& GeneratorHandle : ControlBusProxy.GetGeneratorHandles())
834     Вызывает ContributingModulatorIds.Emplace(GeneratorHandle.GetId())
835     Вызывает ContributingModulatorValues.Emplace(GeneratorHandle.FindProxy().GetValue())
839   Перебор — for (const AudioInsightsControlBusMixData& AudioInsightsControlBusMixData : ControlBusMixContributingDataContainer)
841     Если (BusId == AudioInsightsControlBusMixData.ControlBusId)
843       Вызывает ContributingModulatorIds.Emplace(AudioInsightsControlBusMixData.ControlBusMixId)
844       Вызывает ContributingModulatorValues.Emplace(AudioInsightsControlBusMixData.Value)
848   Вызывает TraceUpdateModulatorMessage<FControlBusProxy>(BusId, ControlBusProxy, EModulatorTraceType::ControlBus, ContributingModulatorIds, ContributingModulatorValues)
849   Вызывает CurrentlyActiveModulatorIds.Emplace(BusId)
852 Перебор — for (const Audio::FModulatorId PreviouslyActiveModulatorId : PreviouslyActiveModulatorIds)
854   Если (!CurrentlyActiveModulatorIds.Contains(PreviouslyActiveModulatorId))
856     Вызывает TraceDeactivateModulatorMessage(PreviouslyActiveModulatorId)
860 Записывает в PreviouslyActiveModulatorIds значение CurrentlyActiveModulatorIds
862 Если (ModulatorActivePingTimeSec <= 0.0f)
864   Записывает в ModulatorActivePingTimeSec значение ModulatorActivePingIntervalTimeSec
```

<a id="sym-593357"></a>

## AudioModulation::FAudioModulationSystem::TraceActivateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 869 · function

```
void AudioModulation::FAudioModulationSystem::TraceActivateModulatorMessage(const Audio::FModulatorId InModulatorId,const EModulatorTraceType InModulatorTraceType,const FString & InModulatorName)
```

AST · строки 869–881

```
873 Вызывает ensure(IsInProcessingThread())
875 Операция — UE_TRACE_LOG(Audio, ActivateModulatorTraceMessage, AudioMixerChannel) << ActivateModulatorTraceMessage.DeviceId(GetAudioDeviceId()) << ActivateModulatorTraceMessage.Timestamp(FPlatformTime::Cycles64()) << ActivateModulatorTraceMessage.ModulatorId(InModulatorId) << ActivateModulatorTraceMessage.ModulatorType(static_cast<Audio::FModulatorTypeId>(InModulatorTraceType)) << ActivateModulatorTraceMessage.Name(*InModulatorName)
```

<a id="sym-593358"></a>

## AudioModulation::FAudioModulationSystem::TraceUpdateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 884 · function

```
void AudioModulation::FAudioModulationSystem::TraceUpdateModulatorMessage(const Audio::FModulatorId InModulatorId,const TModulatorProxy & InModulatorProxy,const EModulatorTraceType InModulatorTraceType,TArrayView<const Audio::FModulatorId> InContributingModulatorIds,TArrayView<const float> InContributingModulatorValues)
```

AST · строки 884–928

```
890 Вызывает ensure(IsInProcessingThread())
891 Вызывает ensure(InModulatorTraceType != EModulatorTraceType::COUNT)
893 Если (ModulatorActivePingTimeSec <= 0.0f)
895   Вызывает TraceActivateModulatorMessage(InModulatorId, InModulatorTraceType, *(InModulatorProxy.GetPath().ToString()))
899 Если (std::is_same_v<TModulatorProxy, FModulatorBusMixProxy>)
901   Операция — UE_TRACE_LOG(Audio, UpdateModulatorTraceMessage, AudioMixerChannel) << UpdateModulatorTraceMessage.DeviceId(GetAudioDeviceId()) << UpdateModulatorTraceMessage.Timestamp(FPlatformTime::Cycles64()) << UpdateModulatorTraceMessage.ModulatorId(InModulatorId) << UpdateModulatorTraceMessage.ModulatorValue(0) // Note: BusMixes do not output a single value << UpdateModulatorTraceMessage.IsBypassed(false) // Note: BusMixes can not be bypassed << UpdateModulatorTraceMessage.ContributingModulatorIds(InContributingModulatorIds.GetData(), InContributingModulatorIds.Num()) << UpdateModulatorTraceMessage.ContributingModulatorValues(InContributingModulatorValues.GetData(), InContributingModulatorValues.Num())
910 Иначе
912   Операция — UE_TRACE_LOG(Audio, UpdateModulatorTraceMessage, AudioMixerChannel) << UpdateModulatorTraceMessage.DeviceId(GetAudioDeviceId()) << UpdateModulatorTraceMessage.Timestamp(FPlatformTime::Cycles64()) << UpdateModulatorTraceMessage.ModulatorId(InModulatorId) << UpdateModulatorTraceMessage.ModulatorValue(InModulatorProxy.GetValue()) << UpdateModulatorTraceMessage.IsBypassed(InModulatorProxy.IsBypassed()) << UpdateModulatorTraceMessage.ContributingModulatorIds(InContributingModulatorIds.GetData(), InContributingModulatorIds.Num()) << UpdateModulatorTraceMessage.ContributingModulatorValues(InContributingModulatorValues.GetData(), InContributingModulatorValues.Num())
922 Если (!PreviouslyActiveModulatorIds.Contains(InModulatorId))
924   Объявляет — const FString AssetPath = InModulatorProxy.GetPath().ToString();
925   Вызывает ActiveModulatorPaths.Emplace(InModulatorId, AssetPath)
926   Вызывает Audio::Trace::EventLog::SendEvent(GetAudioDeviceId(), Audio::Modulation::Trace::EventLog::ID::ModulatorActivated, InModulatorId, AssetPath)
```

<a id="sym-593359"></a>

## AudioModulation::FAudioModulationSystem::TraceDeactivateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 930 · function

```
void AudioModulation::FAudioModulationSystem::TraceDeactivateModulatorMessage(const Audio::FModulatorId InModulatorId)
```

AST · строки 930–942

```
932 Вызывает ensure(IsInProcessingThread())
934 Операция — UE_TRACE_LOG(Audio, DeactivateModulatorTraceMessage, AudioMixerChannel) << DeactivateModulatorTraceMessage.DeviceId(GetAudioDeviceId()) << DeactivateModulatorTraceMessage.Timestamp(FPlatformTime::Cycles64()) << DeactivateModulatorTraceMessage.ModulatorId(InModulatorId)
939 Объявляет — FString RemovedPath;
940 Вызывает ActiveModulatorPaths.RemoveAndCopyValue(InModulatorId, RemovedPath)
941 Вызывает Audio::Trace::EventLog::SendEvent(GetAudioDeviceId(), Audio::Modulation::Trace::EventLog::ID::ModulatorDeactivated, InModulatorId, RemovedPath)
```

<a id="sym-593360"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 945 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FControlBusSettings & InSettings)
```

AST · строки 945–951

```
947 Объявляет — FControlBusSettings CachedSettings = InSettings;
948 Вызывает RegisterModulator(InHandleId, MoveTemp(CachedSettings), RefProxies.Buses, RefModulators.BusMap)
950 Возвращает static_cast<Audio::FModulatorTypeId>(EModulatorType::Bus)
```

<a id="sym-593361"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 953 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationGeneratorSettings & InSettings)
```

AST · строки 953–961

```
955 Объявляет — FModulationGeneratorSettings CachedSettings = InSettings;
956 Вызывает RegisterModulator(InHandleId, MoveTemp(CachedSettings), RefProxies.Generators, RefModulators.GeneratorMap, [this](FGeneratorHandle& NewHandle) { NewHandle.FindProxy().Init(AudioDeviceId); })
960 Возвращает static_cast<Audio::FModulatorTypeId>(EModulatorType::Generator)
```

<a id="sym-593362"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator::__anon82b265110d02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 957 · function

```
AudioModulation::FAudioModulationSystem::RegisterModulator::__anon82b265110d02(FGeneratorHandle& NewHandle)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — [this]
958 Вызывает NewHandle.FindProxy().Init(AudioDeviceId)
```

<a id="sym-593363"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 963 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationPatchSettings & InSettings)
```

AST · строки 963–969

```
965 Объявляет — FModulationPatchSettings CachedSettings = InSettings;
966 Вызывает RegisterModulator(InHandleId, MoveTemp(CachedSettings), RefProxies.Patches, RefModulators.PatchMap)
968 Возвращает static_cast<Audio::FModulatorTypeId>(EModulatorType::Patch)
```

<a id="sym-593364"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 971 · function

```
void AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,Audio::FModulatorId InModulatorId)
```

AST · строки 971–1008

```
973 Вызывает RunCommandOnProcessingThread([this, InHandleId, InModulatorId]() { TRACE_CPUPROFILER_EVENT_SCOPE(FAudioModulationSystem::RegisterModulator); FPatchHandle PatchHandle = FPatchHandle::Get(static_cast<FPatchId>(InModulatorId), RefProxies.Patches); if (PatchHandle.IsValid()) { if (FModulatorHandleSet* HandleSet = RefModulators.PatchMap.Find(PatchHandle)) { HandleSet->Add(InHandleId); } return; } FBusHandle BusHandle = FBusHandle::Get(static_cast<FBusId>(InModulatorId), RefProxies.Buses); if (BusHandle.IsValid()) { if (FModulatorHandleSet* HandleSet = RefModulators.BusMap.Find(BusHandle)) { HandleSet->Add(InHandleId); } return; } FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(static_cast<FGeneratorId>(InModulatorId), RefProxies.Generators); if (GeneratorHandle.IsValid()) { if (FModulatorHandleSet* HandleSet = RefModulators.GeneratorMap.Find(GeneratorHandle)) { HandleSet->Add(InHandleId); } return; } ensureAlwaysMsgf(false, TEXT("Failed to register modulator handle '%i' with pre-existing modulator '%i'"), static_cast<int32>(InHandleId), static_cast<int32>(InModulatorId)); })
```

<a id="sym-593365"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator::__anon82b265110e02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 974 · function

```
AudioModulation::FAudioModulationSystem::RegisterModulator::__anon82b265110e02()
```

Лямбда AST · строки 974–1007

```
973 Захват лямбды — [this, InHandleId, InModulatorId]
975 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioModulationSystem::RegisterModulator)
976 Объявляет — FPatchHandle PatchHandle = FPatchHandle::Get(static_cast<FPatchId>(InModulatorId), RefProxies.Patches);
977 Если (PatchHandle.IsValid())
979   Если (FModulatorHandleSet* HandleSet = RefModulators.PatchMap.Find(PatchHandle))
981     Вызывает HandleSet->Add(InHandleId)
983   Завершает вызов без значения
986 Объявляет — FBusHandle BusHandle = FBusHandle::Get(static_cast<FBusId>(InModulatorId), RefProxies.Buses);
987 Если (BusHandle.IsValid())
989   Если (FModulatorHandleSet* HandleSet = RefModulators.BusMap.Find(BusHandle))
991     Вызывает HandleSet->Add(InHandleId)
993   Завершает вызов без значения
996 Объявляет — FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(static_cast<FGeneratorId>(InModulatorId), RefProxies.Generators);
997 Если (GeneratorHandle.IsValid())
999   Если (FModulatorHandleSet* HandleSet = RefModulators.GeneratorMap.Find(GeneratorHandle))
1001     Вызывает HandleSet->Add(InHandleId)
1003   Завершает вызов без значения
1006 Вызывает ensureAlwaysMsgf(false, TEXT("Failed to register modulator handle '%i' with pre-existing modulator '%i'"), static_cast<int32>(InHandleId), static_cast<int32>(InModulatorId))
```

<a id="sym-593366"></a>

## AudioModulation::FAudioModulationSystem::SoloBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1010 · function

```
void AudioModulation::FAudioModulationSystem::SoloBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 1010–1032

```
1012 Вызывает RunCommandOnProcessingThread([this, BusMixSettings = FModulatorBusMixSettings(InBusMix)]() mutable { bool bMixActive = false; for (TPair<FBusMixId, FModulatorBusMixProxy>& Pair : RefProxies.BusMixes) { if (Pair.Key == BusMixSettings.GetId()) { bMixActive = true; } else { Pair.Value.SetStopping(); } } if (!bMixActive) { ActivateBusMix(MoveTemp(BusMixSettings)); } })
```

<a id="sym-593367"></a>

## AudioModulation::FAudioModulationSystem::SoloBusMix::__anon82b265110f02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1013 · function

```
AudioModulation::FAudioModulationSystem::SoloBusMix::__anon82b265110f02()
```

Лямбда AST · строки 1013–1031

```
1012 Захват лямбды — [this, BusMixSettings = FModulatorBusMixSettings(InBusMix)]
1014 Объявляет — bool bMixActive = false;
1015 Перебор — for (TPair<FBusMixId, FModulatorBusMixProxy>& Pair : RefProxies.BusMixes)
1017   Если (Pair.Key == BusMixSettings.GetId())
1019     Записывает в bMixActive значение true
1021   Иначе
1023     Вызывает Pair.Value.SetStopping()
1027 Если (!bMixActive)
1029   Вызывает ActivateBusMix(MoveTemp(BusMixSettings))
```

<a id="sym-593368"></a>

## AudioModulation::FAudioModulationSystem::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1034 · function

```
void AudioModulation::FAudioModulationSystem::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

AST · строки 1034–1065

```
1036 Вызывает RunCommandOnProcessingThread([this, ModId = InHandle.GetModulatorId(), HandleId = InHandle.GetHandleId()]() { TRACE_CPUPROFILER_EVENT_SCOPE(FAudioModulationSystem::UnregisterModulator); FPatchHandle PatchHandle = FPatchHandle::Get(static_cast<FPatchId>(ModId), RefProxies.Patches); if (UnregisterModulator<FPatchHandle>(PatchHandle, RefModulators.PatchMap, HandleId)) { return; } FBusHandle BusHandle = FBusHandle::Get(static_cast<FBusId>(ModId), RefProxies.Buses); if (UnregisterModulator<FBusHandle>(BusHandle, RefModulators.BusMap, HandleId)) { #if UE_AUDIO_PROFILERTRACE_ENABLED if (RefModulators.BusMap.Find(BusHandle) == nullptr) { FControlBusProxy& ControlBusProxy = BusHandle.FindProxy(); } #endif return; } FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(static_cast<FGeneratorId>(ModId), RefProxies.Generators); if (UnregisterModulator<FGeneratorHandle>(GeneratorHandle, RefModulators.GeneratorMap, HandleId)) { return; } })
```

<a id="sym-593369"></a>

## AudioModulation::FAudioModulationSystem::UnregisterModulator::__anon82b265111002

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1037 · function

```
AudioModulation::FAudioModulationSystem::UnregisterModulator::__anon82b265111002()
```

Лямбда AST · строки 1037–1064

```
1036 Захват лямбды — [this, ModId = InHandle.GetModulatorId(), HandleId = InHandle.GetHandleId()]
1038 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioModulationSystem::UnregisterModulator)
1040 Объявляет — FPatchHandle PatchHandle = FPatchHandle::Get(static_cast<FPatchId>(ModId), RefProxies.Patches);
1041 Если (UnregisterModulator<FPatchHandle>(PatchHandle, RefModulators.PatchMap, HandleId))
1043   Завершает вызов без значения
1046 Объявляет — FBusHandle BusHandle = FBusHandle::Get(static_cast<FBusId>(ModId), RefProxies.Buses);
1047 Если (UnregisterModulator<FBusHandle>(BusHandle, RefModulators.BusMap, HandleId))
1049   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1050     Если (RefModulators.BusMap.Find(BusHandle) == nullptr)
1052       Объявляет — FControlBusProxy& ControlBusProxy = BusHandle.FindProxy();
1056   Завершает вызов без значения
1059 Объявляет — FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(static_cast<FGeneratorId>(ModId), RefProxies.Generators);
1060 Если (UnregisterModulator<FGeneratorHandle>(GeneratorHandle, RefModulators.GeneratorMap, HandleId))
1062   Завершает вызов без значения
```

<a id="sym-593370"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1067 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const TArray<FSoundControlBusMixStage> & InStages,USoundControlBusMix & InOutMix,bool bInUpdateObject,float InFadeTime,double Duration,bool bRetriggerOnActivation)
```

AST · строки 1067–1120

```
1069 Если (bInUpdateObject)
1071   Объявляет — TMap<uint32, const FSoundControlBusMixStage*> UpdatedStageBuses;
1072   Перебор — for (const FSoundControlBusMixStage& Stage : InStages)
1074     Если (Stage.Bus)
1076       Вызывает UpdatedStageBuses.Add(Stage.Bus->GetUniqueID(), &Stage)
1080   Объявляет — bool bMarkDirty = false;
1081   Перебор — for (FSoundControlBusMixStage& Stage : InOutMix.MixStages)
1083     Если (!Stage.Bus)
1085       Переходит к следующей итерации — continue;
1088     Если (const FSoundControlBusMixStage* BusStage = UpdatedStageBuses.FindRef(Stage.Bus->GetUniqueID()))
1090       Записывает в Stage значение *BusStage
1091       Записывает в bMarkDirty значение true
1094   Вызывает InOutMix.MarkPackageDirty()
1097 Объявляет — const FBusMixId MixId = static_cast<FBusMixId>(InOutMix.GetUniqueID());
1099 Объявляет — TArray<FModulatorBusMixStageSettings> StageSettings;
1100 Перебор — for (const FSoundControlBusMixStage& Stage : InStages)
1102   Если (Stage.Bus)
1104     Вызывает StageSettings.Emplace(Stage)
1108 Объявляет — const FString BusMixName = InOutMix.GetName();
1109 Вызывает RunCommandOnProcessingThread([this, MixId, StageSettings, InFadeTime, BusMixName, Duration, bRetriggerOnActivation]() { if (FModulatorBusMixProxy* BusMixes = RefProxies.BusMixes.Find(MixId)) { BusMixes->SetMixData(StageSettings, InFadeTime, BusMixName, Duration, bRetriggerOnActivation); } else { UE_LOGF(LogAudioModulation, Display, "Could not update mix '%ls' because the mix is not currently active.", *BusMixName); } })
```

<a id="sym-593371"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix::__anon82b265111102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1110 · function

```
AudioModulation::FAudioModulationSystem::UpdateMix::__anon82b265111102()
```

Лямбда AST · строки 1110–1119

```
1109 Захват лямбды — [this, MixId, StageSettings, InFadeTime, BusMixName, Duration, bRetriggerOnActivation]
1111 Если (FModulatorBusMixProxy* BusMixes = RefProxies.BusMixes.Find(MixId))
1113   Вызывает BusMixes->SetMixData(StageSettings, InFadeTime, BusMixName, Duration, bRetriggerOnActivation)
1115 Иначе
1117   Вызывает UE_LOGF(LogAudioModulation, Display, "Could not update mix '%ls' because the mix is not currently active.", *BusMixName)
```

<a id="sym-593372"></a>

## AudioModulation::FAudioModulationSystem::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1122 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMixByFilter(const FString & InAddressFilter,const TSubclassOf<USoundModulationParameter> & InParamClassFilter,USoundModulationParameter * InParamFilter,float InValue,float InFadeTime,USoundControlBusMix & InOutMix,bool bInUpdateObject)
```

AST · строки 1122–1185

```
1131 Объявляет — const uint32 ParamClassId = InParamClassFilter ? InParamClassFilter->GetUniqueID() : INDEX_NONE;
1132 Объявляет — const uint32 ParamId = InParamFilter ? InParamFilter->GetUniqueID() : INDEX_NONE;
1134 Если (bInUpdateObject)
1136   Объявляет — bool bMarkDirty = false;
1137   Перебор — for (FSoundControlBusMixStage& Stage : InOutMix.MixStages)
1139     Если (!Stage.Bus)
1141       Переходит к следующей итерации — continue;
1144     Если (USoundModulationParameter* Parameter = Stage.Bus->Parameter)
1146       Если (ParamId != INDEX_NONE && ParamId != Parameter->GetUniqueID())
1148         Переходит к следующей итерации — continue;
1151       Если (UClass* Class = Parameter->GetClass())
1153         Если (ParamClassId != INDEX_NONE && ParamClassId != Class->GetUniqueID())
1155           Переходит к следующей итерации — continue;
1160     Если (!FAudioAddressPattern::PartsMatch(InAddressFilter, Stage.Bus->Address))
1162       Переходит к следующей итерации — continue;
1165     Записывает в Stage.Value.TargetValue значение InValue
1166     Вызывает Stage.Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Override, InFadeTime)
1167     Записывает в bMarkDirty значение true
1170   Если (bMarkDirty)
1172     Вызывает InOutMix.MarkPackageDirty()
1176 Объявляет — const FString AddressFilter = InAddressFilter;
1177 Объявляет — const FBusMixId MixId = static_cast<FBusMixId>(InOutMix.GetUniqueID());
1178 Вызывает RunCommandOnProcessingThread([this, ParamClassId, ParamId, MixId, AddressFilter, InValue, InFadeTime]() { if (FModulatorBusMixProxy* MixProxy = RefProxies.BusMixes.Find(MixId)) { MixProxy->SetMixByFilter(AddressFilter, ParamClassId, ParamId, InValue, InFadeTime); } })
```

<a id="sym-593373"></a>

## AudioModulation::FAudioModulationSystem::UpdateMixByFilter::__anon82b265111202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1179 · function

```
AudioModulation::FAudioModulationSystem::UpdateMixByFilter::__anon82b265111202()
```

Лямбда AST · строки 1179–1184

```
1178 Захват лямбды — [this, ParamClassId, ParamId, MixId, AddressFilter, InValue, InFadeTime]
1180 Если (FModulatorBusMixProxy* MixProxy = RefProxies.BusMixes.Find(MixId))
1182   Вызывает MixProxy->SetMixByFilter(AddressFilter, ParamClassId, ParamId, InValue, InFadeTime)
```

<a id="sym-593374"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1187 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const USoundControlBusMix & InMix,float InFadeTime)
```

AST с фрагментами · строки 1187–1211

```
1189 Вызывает RunCommandOnProcessingThread([this, MixSettings = FModulatorBusMixSettings(InMix), InFadeTime]() mutable { FBusMixHandle BusMixHandle = FBusMixHandle::Get(MixSettings.GetId(), RefProxies.BusMixes); if (BusMixHandle.IsValid()) { FModulatorBusMixProxy& MixProxy = BusMixHandle.FindProxy(); if (MixProxy.GetStatus() == FModulatorBusMixProxy::EStatus::Enabled) { MixProxy = MoveTemp(MixSettings); for (TPair<FBusId, FModulatorBusMixStageProxy>& Stage : MixProxy.Stages) { Stage.Value.Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Override, InFadeTime); } } } #if !UE_BUILD_SHIPPING else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Control Bus Mix is inactive.", *MixSettings.GetName().ToString()); } #endif // !UE_BUILD_SHIPPING })
```

<a id="sym-593375"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix::__anon82b265111302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1190 · function

```
AudioModulation::FAudioModulationSystem::UpdateMix::__anon82b265111302()
```

Лямбда AST с фрагментами · строки 1190–1210

```
1189 Захват лямбды — [this, MixSettings = FModulatorBusMixSettings(InMix), InFadeTime]
1191 Объявляет — FBusMixHandle BusMixHandle = FBusMixHandle::Get(MixSettings.GetId(), RefProxies.BusMixes);
1192 Если (BusMixHandle.IsValid())
1194   Объявляет — FModulatorBusMixProxy& MixProxy = BusMixHandle.FindProxy();
1195   Если (MixProxy.GetStatus() == FModulatorBusMixProxy::EStatus::Enabled)
1197     Записывает в MixProxy значение MoveTemp(MixSettings)
1198     Перебор — for (TPair<FBusId, FModulatorBusMixStageProxy>& Stage : MixProxy.Stages)
1200       Вызывает Stage.Value.Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Override, InFadeTime)
1204 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1205   Операция — else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Control Bus Mix is inactive.", *MixSettings.GetName().ToString()); }
```

<a id="sym-593376"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1213 · function

```
void AudioModulation::FAudioModulationSystem::UpdateModulator(const USoundModulatorBase & InModulator)
```

AST с фрагментами · строки 1213–1270

```
1215 Если (const USoundModulationGenerator* InGenerator = Cast<USoundModulationGenerator>(&InModulator))
1217   Вызывает RunCommandOnProcessingThread([this, GeneratorSettings = FModulationGeneratorSettings(*InGenerator)]() mutable { FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(GeneratorSettings.GetId(), RefProxies.Generators); if (GeneratorHandle.IsValid()) { GeneratorHandle.FindProxy() = MoveTemp(GeneratorSettings); } #if !UE_BUILD_SHIPPING else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Generator is inactive.", *GeneratorSettings.GetName().ToString()); } #endif // !UE_BUILD_SHIPPING })
1233 Если (const USoundControlBus* InBus = Cast<USoundControlBus>(&InModulator))
1235   Вызывает RunCommandOnProcessingThread([this, BusSettings = FControlBusSettings(*InBus)]() mutable { FBusHandle BusHandle = FBusHandle::Get(BusSettings.GetId(), RefProxies.Buses); if (BusHandle.IsValid()) { FControlBusProxy& BusProxy = BusHandle.FindProxy(); BusProxy = MoveTemp(BusSettings); } #if !UE_BUILD_SHIPPING else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Control Bus is inactive.", *BusSettings.GetName().ToString()); } #endif // !UE_BUILD_SHIPPING })
1252 Если (const USoundModulationPatch* InPatch = Cast<USoundModulationPatch>(&InModulator))
1254   Вызывает RunCommandOnProcessingThread([this, PatchSettings = FModulationPatchSettings(*InPatch)]() mutable { FPatchHandle PatchHandle = FPatchHandle::Get(PatchSettings.GetId(), RefProxies.Patches); if (PatchHandle.IsValid()) { FModulationPatchRefProxy& PatchProxy = PatchHandle.FindProxy(); PatchProxy = MoveTemp(PatchSettings); } #if !UE_BUILD_SHIPPING else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Patch is inactive.", *PatchSettings.GetName().ToString()); } #endif // !UE_BUILD_SHIPPING })
```

<a id="sym-593377"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1218 · function

```
AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111402()
```

Лямбда AST с фрагментами · строки 1218–1230

```
1217 Захват лямбды — [this, GeneratorSettings = FModulationGeneratorSettings(*InGenerator)]
1219 Объявляет — FGeneratorHandle GeneratorHandle = FGeneratorHandle::Get(GeneratorSettings.GetId(), RefProxies.Generators);
1220 Если (GeneratorHandle.IsValid())
1222   Записывает в GeneratorHandle.FindProxy() значение MoveTemp(GeneratorSettings)
1224 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1225   Операция — else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Generator is inactive.", *GeneratorSettings.GetName().ToString()); }
```

<a id="sym-593378"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1236 · function

```
AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111502()
```

Лямбда AST с фрагментами · строки 1236–1249

```
1235 Захват лямбды — [this, BusSettings = FControlBusSettings(*InBus)]
1237 Объявляет — FBusHandle BusHandle = FBusHandle::Get(BusSettings.GetId(), RefProxies.Buses);
1238 Если (BusHandle.IsValid())
1240   Объявляет — FControlBusProxy& BusProxy = BusHandle.FindProxy();
1241   Записывает в BusProxy значение MoveTemp(BusSettings)
1243 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1244   Операция — else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Control Bus is inactive.", *BusSettings.GetName().ToString()); }
```

<a id="sym-593379"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.cpp, строка 1255 · function

```
AudioModulation::FAudioModulationSystem::UpdateModulator::__anon82b265111602()
```

Лямбда AST с фрагментами · строки 1255–1268

```
1254 Захват лямбды — [this, PatchSettings = FModulationPatchSettings(*InPatch)]
1256 Объявляет — FPatchHandle PatchHandle = FPatchHandle::Get(PatchSettings.GetId(), RefProxies.Patches);
1257 Если (PatchHandle.IsValid())
1259   Объявляет — FModulationPatchRefProxy& PatchProxy = PatchHandle.FindProxy();
1260   Записывает в PatchProxy значение MoveTemp(PatchSettings)
1262 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1263   Операция — else { UE_LOGF(LogAudioModulation, Verbose, "Update to '%ls' Ignored: Patch is inactive.", *PatchSettings.GetName().ToString()); }
```

<a id="sym-593380"></a>

## AudioModulation::FAudioModulationSystem::~FAudioModulationSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 69 · prototype

```
AudioModulation::FAudioModulationSystem::~FAudioModulationSystem()
```

[Разбор связанной реализации](symbols-0594.md#sym-593302)

<a id="sym-593381"></a>

## AudioModulation::FAudioModulationSystem::Initialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 71 · prototype

```
void AudioModulation::FAudioModulationSystem::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593303)

<a id="sym-593382"></a>

## AudioModulation::FAudioModulationSystem::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 74 · prototype

```
void AudioModulation::FAudioModulationSystem::ActivateBus(const USoundControlBus & InBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593308)

<a id="sym-593383"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 76 · prototype

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(FModulatorBusMixSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593310)

<a id="sym-593384"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 77 · prototype

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593312)

<a id="sym-593385"></a>

## AudioModulation::FAudioModulationSystem::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 80 · prototype

```
void AudioModulation::FAudioModulationSystem::ActivateGenerator(const USoundModulationGenerator & InGenerator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593313)

<a id="sym-593386"></a>

## AudioModulation::FAudioModulationSystem::AddReferencedObjects

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 83 · prototype

```
void AudioModulation::FAudioModulationSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0594.md#sym-593315)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-593387"></a>

## AudioModulation::FAudioModulationSystem::GetReferencerName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 84 · prototype

```
FString AudioModulation::FAudioModulationSystem::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593316)

<a id="sym-593388"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 88 · prototype

```
void AudioModulation::FAudioModulationSystem::DeactivateBus(const USoundControlBus & InBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593318)

<a id="sym-593389"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 91 · prototype

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593320)

Комментарий исходника

```
Deactivates given bus mix
```

<a id="sym-593390"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 92 · prototype

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMixByID(const uint32 ID)
```

[Разбор связанной реализации](symbols-0594.md#sym-593322)

<a id="sym-593391"></a>

## AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 95 · prototype

```
void AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593324)

Комментарий исходника

```
Deactivates all bus mixes
```

<a id="sym-593392"></a>

## AudioModulation::FAudioModulationSystem::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 98 · prototype

```
void AudioModulation::FAudioModulationSystem::DeactivateGenerator(const USoundModulationGenerator & InGenerator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593326)

<a id="sym-593393"></a>

## AudioModulation::FAudioModulationSystem::ProcessModulators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 100 · prototype

```
void AudioModulation::FAudioModulationSystem::ProcessModulators(const double InElapsed)
```

[Разбор связанной реализации](symbols-0594.md#sym-593346)

<a id="sym-593394"></a>

## AudioModulation::FAudioModulationSystem::SoloBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 101 · prototype

```
void AudioModulation::FAudioModulationSystem::SoloBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593366)

<a id="sym-593395"></a>

## AudioModulation::FAudioModulationSystem::GetAudioDeviceId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 103 · prototype

```
Audio::FDeviceId AudioModulation::FAudioModulationSystem::GetAudioDeviceId() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593344)

<a id="sym-593396"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 108 · prototype

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FControlBusSettings & InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593360)

Комментарий исходника

```
Register new handle with given a given modulator that may or may not already be active (i.e. registered).
If already registered, depending on modulator type, may or may not refresh proxy based on provided settings.
```

<a id="sym-593397"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 109 · prototype

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationGeneratorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593361)

<a id="sym-593398"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 110 · prototype

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationPatchSettings & InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593363)

<a id="sym-593399"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 113 · prototype

```
void AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,Audio::FModulatorId InModulatorId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593364)

Комментарий исходника

```
Register new handle with given Id with a modulator that is already active (i.e. registered). Used primarily for copying modulation handles.
```

<a id="sym-593400"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 116 · prototype

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValue(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593475)

Комментарий исходника

```
Attempts to get the modulator value from the AudioRender Thread.
```

<a id="sym-593401"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 119 · prototype

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593476)

Комментарий исходника

```
Attempts to get the modulator value from any thread (lock contentious).
```

<a id="sym-593402"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 122 · prototype

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(uint32 ModulatorID,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593343)

Комментарий исходника

```
Attempts to get the modulator value from any thread (lock contentious).
```

<a id="sym-593403"></a>

## AudioModulation::FAudioModulationSystem::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 124 · prototype

```
void AudioModulation::FAudioModulationSystem::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

[Разбор связанной реализации](symbols-0594.md#sym-593368)

<a id="sym-593404"></a>

## AudioModulation::FAudioModulationSystem::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 126 · prototype

```
bool AudioModulation::FAudioModulationSystem::IsControlBusMixActive(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593347)

<a id="sym-593405"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 129 · prototype

```
void AudioModulation::FAudioModulationSystem::SaveMixToProfile(const USoundControlBusMix & InBusMix,const int32 InProfileIndex)
```

[Разбор связанной реализации](symbols-0594.md#sym-593348)

Комментарий исходника

```
Saves mix to .ini profile for fast iterative development that does not require re-cooking a mix
```

<a id="sym-593406"></a>

## AudioModulation::FAudioModulationSystem::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 133 · prototype

```
TArray<FSoundControlBusMixStage> AudioModulation::FAudioModulationSystem::LoadMixFromProfile(const int32 InProfileIndex,USoundControlBusMix & OutBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593352)

Комментарий исходника

```
Loads mix from .ini profile for iterative development that does not require re-cooking a mix. Returns copy
of mix stage values saved in profile.
```

<a id="sym-593407"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 139 · prototype

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const TArray<FSoundControlBusMixStage> & InStages,USoundControlBusMix & InOutMix,bool bInUpdateObject=false,float InFadeTime=-1.0f,double Duration=-1.0,bool bRetriggerOnActivation=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593370)

Комментарий исходника

```
Updates mix/mix by filter, modifying the mix instance if it is active. If bInUpdateObject is true,
updates UObject definition in addition to proxy.
```

<a id="sym-593408"></a>

## AudioModulation::FAudioModulationSystem::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 140 · prototype

```
void AudioModulation::FAudioModulationSystem::UpdateMixByFilter(const FString & InAddressFilter,const TSubclassOf<USoundModulationParameter> & InParamClassFilter,USoundModulationParameter * InParamFilter,float Value,float FadeTime,USoundControlBusMix & InOutMix,bool bInUpdateObject=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593372)

<a id="sym-593409"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 145 · prototype

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const USoundControlBusMix & InMix,float InFadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593480)

Комментарий исходника

```
Commits any changes from a mix applied to a UObject definition to mix instance if active.
```

<a id="sym-593410"></a>

## AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 148 · prototype

```
void AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue(USoundControlBus & Bus,float Value,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593336)

Комментарий исходника

```
Sets the global bus mix value if over the prescribed time. If FadeTime is non-positive, applies the value immediately.
```

<a id="sym-593411"></a>

## AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 151 · prototype

```
void AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue(const USoundControlBus & InBus,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593337)

Комментарий исходника

```
Clears the global bus mix value over the prescribed FadeTime. If FadeTime is non-positive, returns to the bus's respective parameter default immediately.
```

<a id="sym-593412"></a>

## AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 154 · prototype

```
void AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues(float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593338)

Комментарий исходника

```
Clears all global bus mix values over the prescribed FadeTime. If FadeTime is non-positive, returns to the bus's respective parameter default immediately.
```

<a id="sym-593413"></a>

## AudioModulation::FAudioModulationSystem::IsBusMixGlobal

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 157 · prototype

```
bool AudioModulation::FAudioModulationSystem::IsBusMixGlobal(FBusMixId InBusMixId) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593339)

Комментарий исходника

```
Returns whether the given bus Mix is a Global Bus Mix, created using the SetGlobalBusMixValue function.
```

<a id="sym-593414"></a>

## AudioModulation::FAudioModulationSystem::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 163 · prototype

```
USoundControlBusMix * AudioModulation::FAudioModulationSystem::CreateBusMixFromValue(FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime=-1.0f,float ReleaseTime=-1.0f,UObject * InOuter=nullptr)
```

[Разбор связанной реализации](symbols-0594.md#sym-593468)

Комментарий исходника

```
Create a mix from an array of buses where a supplied default value and associated timing parameters are applied for each bus's stage.
InOuter, when supplied, is used as the new mix's outer object so its lifetime tracks the caller's scope (typically the supplied world);
the transient package is used otherwise.
```

<a id="sym-593415"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 169 · prototype

```
void AudioModulation::FAudioModulationSystem::UpdateModulator(const USoundModulatorBase & InModulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593376)

Комментарий исходника

```
Commits any changes from a modulator type applied to a UObject definition
to modulator instance if active (i.e. Control Bus, Control Bus Modulator)
```

<a id="sym-593416"></a>

## AudioModulation::FAudioModulationSystem::OnAuditionEnd

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 171 · prototype

```
void AudioModulation::FAudioModulationSystem::OnAuditionEnd()
```

[Разбор связанной реализации](symbols-0594.md#sym-593304)

<a id="sym-593417"></a>

## AudioModulation::FAudioModulationSystem::CalculateModulationValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 175 · prototype

```
bool AudioModulation::FAudioModulationSystem::CalculateModulationValue(FModulationPatchProxy & OutProxy,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593317)

Комментарий исходника

```
Calculates modulation value, storing it in the provided float reference and returns if value changed
```

<a id="sym-593418"></a>

## AudioModulation::FAudioModulationSystem::IsInProcessingThread

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 178 · prototype

```
bool AudioModulation::FAudioModulationSystem::IsInProcessingThread() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593345)

Комментарий исходника

```
Whether or not caller is in processing thread or not
```

<a id="sym-593419"></a>

## AudioModulation::FAudioModulationSystem::RunCommandOnProcessingThread

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 181 · prototype

```
void AudioModulation::FAudioModulationSystem::RunCommandOnProcessingThread(TUniqueFunction<void ()> Cmd)
```

[Разбор связанной реализации](symbols-0594.md#sym-593353)

Комментарий исходника

```
Runs the provided command on the audio render thread (at the beginning of the ProcessModulators call)
```

<a id="sym-593420"></a>

## AudioModulation::FAudioModulationSystem::__anone91515f60102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 196 · function

```
AudioModulation::FAudioModulationSystem::__anone91515f60102(THandleType)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Пустое тело функции.
```

<a id="sym-593421"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 196 · function

```
void AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,TModSettings && InModSettings,TMapType & OutProxyMap,TMap<THandleType,FModulatorHandleSet> & OutModMap,TInitFunction InInitFunction=[](THandleType){})
```

AST · строки 196–217

```
198 Вызывает check(InHandleId != INDEX_NONE)
200 Вызывает RunCommandOnProcessingThread([ this, InHandleId, ModSettings = MoveTemp(InModSettings), InitFunction = MoveTemp(InInitFunction), PassedProxyMap = &OutProxyMap, PassedModMap = &OutModMap ]() mutable { check(PassedProxyMap); check(PassedModMap); THandleType Handle = THandleType::Create(MoveTemp(ModSettings), *PassedProxyMap, *this); PassedModMap->FindOrAdd(Handle).Add(InHandleId); InitFunction(Handle); })
```

<a id="sym-593422"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator::__anone91515f60202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 208 · function

```
AudioModulation::FAudioModulationSystem::RegisterModulator::__anone91515f60202()
```

Лямбда AST · строки 208–216

```
200 Захват лямбды — [ this, InHandleId, ModSettings = MoveTemp(InModSettings), InitFunction = MoveTemp(InInitFunction), PassedProxyMap = &OutProxyMap, PassedModMap = &OutModMap ]
209 Вызывает check(PassedProxyMap)
210 Вызывает check(PassedModMap)
212 Объявляет — THandleType Handle = THandleType::Create(MoveTemp(ModSettings), *PassedProxyMap, *this);
213 Вызывает PassedModMap->FindOrAdd(Handle).Add(InHandleId)
215 Вызывает InitFunction(Handle)
```

<a id="sym-593423"></a>

## AudioModulation::FAudioModulationSystem::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 220 · function

```
bool AudioModulation::FAudioModulationSystem::UnregisterModulator(THandleType InModHandle,TMap<THandleType,FModulatorHandleSet> & OutHandleMap,const Audio::FModulatorHandleId InHandleId)
```

AST · строки 220–239

```
222 Объявляет — bool bHandleRemoved = false;
224 Если (!InModHandle.IsValid())
226   Возвращает bHandleRemoved
229 Если (FModulatorHandleSet* HandleSet = OutHandleMap.Find(InModHandle))
231   Записывает в bHandleRemoved значение HandleSet->Remove(InHandleId) > 0
232   Если (HandleSet->IsEmpty())
234     Вызывает OutHandleMap.Remove(InModHandle)
238 Возвращает bHandleRemoved
```

<a id="sym-593424"></a>

## AudioModulation::FAudioModulationSystem::OnTraceStarted

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 297 · prototype

```
void AudioModulation::FAudioModulationSystem::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-0594.md#sym-593354)

<a id="sym-593425"></a>

## AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 299 · prototype

```
void AudioModulation::FAudioModulationSystem::UpdateAudioInsightsTraceMessages(const double InElapsed)
```

[Разбор связанной реализации](symbols-0594.md#sym-593355)

<a id="sym-593426"></a>

## AudioModulation::FAudioModulationSystem::TraceActivateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 301 · prototype

```
void AudioModulation::FAudioModulationSystem::TraceActivateModulatorMessage(const Audio::FModulatorId InModulatorId,const EModulatorTraceType InModulatorTraceType,const FString & InModulatorName)
```

[Разбор связанной реализации](symbols-0594.md#sym-593357)

<a id="sym-593427"></a>

## AudioModulation::FAudioModulationSystem::TraceUpdateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 306 · prototype

```
void AudioModulation::FAudioModulationSystem::TraceUpdateModulatorMessage(const Audio::FModulatorId InModulatorId,const TModulatorProxy & InModulatorProxy,const EModulatorTraceType InModulatorTraceType,TArrayView<const Audio::FModulatorId> InContributingModulatorIds=TArrayView<const Audio::FModulatorId> (),TArrayView<const float> InContributingModulatorValues=TArrayView<const float> ())
```

[Разбор связанной реализации](symbols-0594.md#sym-593358)

<a id="sym-593428"></a>

## AudioModulation::FAudioModulationSystem::TraceDeactivateModulatorMessage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 312 · prototype

```
void AudioModulation::FAudioModulationSystem::TraceDeactivateModulatorMessage(const Audio::FModulatorId InModulatorId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593359)

<a id="sym-593429"></a>

## AudioModulation::FAudioModulationSystem::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 337 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugBusFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593328)

<a id="sym-593430"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 338 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugMixFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593444)

<a id="sym-593431"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 339 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593334)

<a id="sym-593432"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 340 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593329)

<a id="sym-593433"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 341 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593330)

<a id="sym-593434"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 342 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593448)

<a id="sym-593435"></a>

## AudioModulation::FAudioModulationSystem::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 343 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593332)

<a id="sym-593436"></a>

## AudioModulation::FAudioModulationSystem::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 344 · prototype

```
void AudioModulation::FAudioModulationSystem::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593333)

<a id="sym-593437"></a>

## AudioModulation::FAudioModulationSystem::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 345 · prototype

```
bool AudioModulation::FAudioModulationSystem::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593305)

<a id="sym-593438"></a>

## AudioModulation::FAudioModulationSystem::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 346 · prototype

```
int AudioModulation::FAudioModulationSystem::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0594.md#sym-593450)

<a id="sym-593439"></a>

## AudioModulation::FAudioModulationSystem::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 347 · prototype

```
bool AudioModulation::FAudioModulationSystem::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593307)

<a id="sym-593440"></a>

## AudioModulation::FAudioModulationSystem::~FAudioModulationSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 369 · prototype

```
AudioModulation::FAudioModulationSystem::~FAudioModulationSystem()
```

[Разбор связанной реализации](symbols-0594.md#sym-593302)

<a id="sym-593441"></a>

## AudioModulation::FAudioModulationSystem::Initialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 371 · function

```
void AudioModulation::FAudioModulationSystem::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-593442"></a>

## AudioModulation::FAudioModulationSystem::OnAuditionEnd

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 373 · function

```
void AudioModulation::FAudioModulationSystem::OnAuditionEnd()
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-593443"></a>

## AudioModulation::FAudioModulationSystem::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 376 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugBusFilter(const FString * InFilter)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-593444"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 377 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugMixFilter(const FString * InFilter)
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-593445"></a>

## AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 378 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugMatrixEnabled(bool bInIsEnabled)
```

AST · строки 378–378

```
378 Пустое тело функции.
```

<a id="sym-593446"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 379 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-593447"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 380 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorFilter(const FString * InFilter)
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-593448"></a>

## AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 381 · function

```
void AudioModulation::FAudioModulationSystem::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-593449"></a>

## AudioModulation::FAudioModulationSystem::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 382 · function

```
bool AudioModulation::FAudioModulationSystem::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 382–382

```
382 Возвращает false
```

<a id="sym-593450"></a>

## AudioModulation::FAudioModulationSystem::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 383 · function

```
int AudioModulation::FAudioModulationSystem::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 383–383

```
383 Возвращает Y
```

<a id="sym-593451"></a>

## AudioModulation::FAudioModulationSystem::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 384 · function

```
bool AudioModulation::FAudioModulationSystem::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 384–384

```
384 Возвращает false
```

<a id="sym-593452"></a>

## AudioModulation::FAudioModulationSystem::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 387 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBus(const USoundControlBus & InBus)
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-593453"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 388 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(FModulatorBusMixSettings && InSettings)
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-593454"></a>

## AudioModulation::FAudioModulationSystem::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 389 · function

```
void AudioModulation::FAudioModulationSystem::ActivateBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-593455"></a>

## AudioModulation::FAudioModulationSystem::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 390 · function

```
void AudioModulation::FAudioModulationSystem::ActivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-593456"></a>

## AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 392 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateAllBusMixes()
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-593457"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 393 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBus(const USoundControlBus & InBus)
```

AST · строки 393–393

```
393 Пустое тело функции.
```

<a id="sym-593458"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 394 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-593459"></a>

## AudioModulation::FAudioModulationSystem::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 395 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateBusMixByID(const uint32 ID)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-593460"></a>

## AudioModulation::FAudioModulationSystem::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 396 · function

```
void AudioModulation::FAudioModulationSystem::DeactivateGenerator(const USoundModulationGenerator & InGenerator)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-593461"></a>

## AudioModulation::FAudioModulationSystem::GetAudioDeviceId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 398 · function

```
Audio::FDeviceId AudioModulation::FAudioModulationSystem::GetAudioDeviceId() const
```

AST · строки 398–398

```
398 Возвращает 0
```

<a id="sym-593462"></a>

## AudioModulation::FAudioModulationSystem::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 400 · function

```
bool AudioModulation::FAudioModulationSystem::IsControlBusMixActive(const USoundControlBusMix & InBusMix)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 400–400

```
400 Возвращает false
```

<a id="sym-593463"></a>

## AudioModulation::FAudioModulationSystem::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 402 · function

```
void AudioModulation::FAudioModulationSystem::SaveMixToProfile(const USoundControlBusMix & InBusMix,const int32 InProfileIndex)
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-593464"></a>

## AudioModulation::FAudioModulationSystem::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 403 · function

```
TArray<FSoundControlBusMixStage> AudioModulation::FAudioModulationSystem::LoadMixFromProfile(const int32 InProfileIndex,USoundControlBusMix & OutBusMix)
```

AST · строки 403–403

```
403 Возвращает { }
```

<a id="sym-593465"></a>

## AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 405 · function

```
void AudioModulation::FAudioModulationSystem::SetGlobalBusMixValue(USoundControlBus & Bus,float Value,float FadeTime)
```

AST · строки 405–405

```
405 Пустое тело функции.
```

<a id="sym-593466"></a>

## AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 406 · function

```
void AudioModulation::FAudioModulationSystem::ClearGlobalBusMixValue(const USoundControlBus & InBus,float FadeTime)
```

AST · строки 406–406

```
406 Пустое тело функции.
```

<a id="sym-593467"></a>

## AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 407 · function

```
void AudioModulation::FAudioModulationSystem::ClearAllGlobalBusMixValues(float FadeTime)
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-593468"></a>

## AudioModulation::FAudioModulationSystem::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 409 · function

```
USoundControlBusMix * AudioModulation::FAudioModulationSystem::CreateBusMixFromValue(FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime=-1.0f,float ReleaseTime=-1.0f,UObject * InOuter=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 409–409

```
409 Возвращает nullptr
```

<a id="sym-593469"></a>

## AudioModulation::FAudioModulationSystem::ProcessModulators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 411 · function

```
void AudioModulation::FAudioModulationSystem::ProcessModulators(const double InElapsed)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-593470"></a>

## AudioModulation::FAudioModulationSystem::SoloBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 412 · function

```
void AudioModulation::FAudioModulationSystem::SoloBusMix(const USoundControlBusMix & InBusMix)
```

AST · строки 412–412

```
412 Пустое тело функции.
```

<a id="sym-593471"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 414 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FControlBusSettings & InSettings)
```

AST · строки 414–414

```
414 Возвращает 0
```

<a id="sym-593472"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 415 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationGeneratorSettings & InSettings)
```

AST · строки 415–415

```
415 Возвращает 0
```

<a id="sym-593473"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 416 · function

```
Audio::FModulatorTypeId AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,const FModulationPatchSettings & InSettings)
```

AST · строки 416–416

```
416 Возвращает 0
```

<a id="sym-593474"></a>

## AudioModulation::FAudioModulationSystem::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 418 · function

```
void AudioModulation::FAudioModulationSystem::RegisterModulator(Audio::FModulatorHandleId InHandleId,Audio::FModulatorId InModulatorId)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-593475"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 419 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValue(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–419

```
419 Возвращает false
```

<a id="sym-593476"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 420 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 420–420

```
420 Возвращает false
```

<a id="sym-593477"></a>

## AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 421 · function

```
bool AudioModulation::FAudioModulationSystem::GetModulatorValueThreadSafe(uint32 ModulatorID,float & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 421–421

```
421 Возвращает false
```

<a id="sym-593478"></a>

## AudioModulation::FAudioModulationSystem::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 422 · function

```
void AudioModulation::FAudioModulationSystem::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

AST · строки 422–422

```
422 Пустое тело функции.
```

<a id="sym-593479"></a>

## AudioModulation::FAudioModulationSystem::FAudioModulationSystem::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 424 · function

```
bool AudioModulation::FAudioModulationSystem::FAudioModulationSystem::IsControlBusMixActive(const USoundControlBusMix * InBusMix)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 424–427

```
426 Возвращает false
```

<a id="sym-593480"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 429 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const USoundControlBusMix & InMix,float InFadeTime=-1.0f)
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-593481"></a>

## AudioModulation::FAudioModulationSystem::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 430 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMix(const TArray<FSoundControlBusMixStage> & InStages,USoundControlBusMix & InOutMix,bool bUpdateObject=false,float InFadeTime=-1.0f)
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-593482"></a>

## AudioModulation::FAudioModulationSystem::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 431 · function

```
void AudioModulation::FAudioModulationSystem::UpdateMixByFilter(const FString & InAddressFilter,const TSubclassOf<USoundModulationParameter> & InParamClassFilter,USoundModulationParameter * InParamFilter,float InValue,float InFadeTime,USoundControlBusMix & InOutMix,bool bUpdateObject=false)
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-593483"></a>

## AudioModulation::FAudioModulationSystem::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/AudioModulationSystem.h, строка 432 · function

```
void AudioModulation::FAudioModulationSystem::UpdateModulator(const USoundModulatorBase & InModulator)
```

AST · строки 432–432

```
432 Пустое тело функции.
```

<a id="sym-593484"></a>

## AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 33 · prototype

```
AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593485"></a>

## AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 35 · function

```
AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator(const FADEnvelopeGenerator & InGenerator)
```

AST · строки 35–40

```
36 Инициализирует — : Envelope(InGenerator.Envelope) , Value(InGenerator.Value) , Params(InGenerator.Params)
39 Пустое тело функции.
```

<a id="sym-593486"></a>

## AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 42 · function

```
AudioModulation::FADEnvelopeGenerator::FADEnvelopeGenerator(const FSoundModulationADEnvelopeParams & InParams)
```

AST · строки 42–51

```
43 Инициализирует — : Params(InParams)
45 Вызывает Envelope.SetAttackTimeSeconds(InParams.AttackTime)
46 Вызывает Envelope.SetDecayTimeSeconds(InParams.DecayTime)
47 Вызывает Envelope.SetAttackCurveFactor(InParams.AttackCurve)
48 Вызывает Envelope.SetDecayCurveFactor(InParams.DecayCurve)
49 Вызывает Envelope.SetLooping(InParams.bLooping)
50 Вызывает Envelope.Attack()
```

<a id="sym-593487"></a>

## AudioModulation::FADEnvelopeGenerator::~FADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 53 · prototype

```
AudioModulation::FADEnvelopeGenerator::~FADEnvelopeGenerator()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593488"></a>

## AudioModulation::FADEnvelopeGenerator::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 55 · function

```
float AudioModulation::FADEnvelopeGenerator::GetValue() const
```

AST · строки 55–58

```
57 Возвращает Value
```

<a id="sym-593489"></a>

## AudioModulation::FADEnvelopeGenerator::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 60 · function

```
bool AudioModulation::FADEnvelopeGenerator::IsBypassed() const
```

AST · строки 60–63

```
62 Возвращает Params.bBypass
```

<a id="sym-593490"></a>

## AudioModulation::FADEnvelopeGenerator::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 65 · function

```
void AudioModulation::FADEnvelopeGenerator::Update(double InElapsed)
```

AST · строки 65–73

```
67 Если (InElapsed > 0.0f)
69   Объявляет — const float SampleRate = static_cast<float>(1.0 / InElapsed);
70   Вызывает Envelope.Init(SampleRate)
71   Вызывает Envelope.GetNextEnvelopeOut(Value)
```

<a id="sym-593491"></a>

## AudioModulation::FADEnvelopeGenerator::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 75 · function

```
FGeneratorPtr AudioModulation::FADEnvelopeGenerator::Clone() const
```

AST · строки 75–78

```
77 Возвращает FGeneratorPtr(new FADEnvelopeGenerator(*this))
```

<a id="sym-593492"></a>

## AudioModulation::FADEnvelopeGenerator::UpdateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 80 · function

```
void AudioModulation::FADEnvelopeGenerator::UpdateGenerator(FGeneratorPtr && InGenerator)
```

AST · строки 80–98

```
82 Если (!ensure(InGenerator.IsValid()))
84   Завершает вызов без значения
87 Вызывает AudioRenderThreadCommand([this, NewGenerator = MoveTemp(InGenerator)]() { const FADEnvelopeGenerator* Generator = static_cast<const FADEnvelopeGenerator*>(NewGenerator.Get()); Params = Generator->Params; Envelope.SetAttackTimeSeconds(Params.AttackTime); Envelope.SetDecayTimeSeconds(Params.DecayTime); Envelope.SetAttackCurveFactor(Params.AttackCurve); Envelope.SetDecayCurveFactor(Params.DecayCurve); Envelope.SetLooping(Params.bLooping); })
```

<a id="sym-593493"></a>

## AudioModulation::FADEnvelopeGenerator::UpdateGenerator::__anon6bec290f0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 88 · function

```
AudioModulation::FADEnvelopeGenerator::UpdateGenerator::__anon6bec290f0102()
```

Лямбда AST · строки 88–97

```
87 Захват лямбды — [this, NewGenerator = MoveTemp(InGenerator)]
89 Объявляет — const FADEnvelopeGenerator* Generator = static_cast<const FADEnvelopeGenerator*>(NewGenerator.Get());
90 Записывает в Params значение Generator->Params
92 Вызывает Envelope.SetAttackTimeSeconds(Params.AttackTime)
93 Вызывает Envelope.SetDecayTimeSeconds(Params.DecayTime)
94 Вызывает Envelope.SetAttackCurveFactor(Params.AttackCurve)
95 Вызывает Envelope.SetDecayCurveFactor(Params.DecayCurve)
96 Вызывает Envelope.SetLooping(Params.bLooping)
```

<a id="sym-593494"></a>

## AudioModulation::FADEnvelopeGenerator::GetDebugCategories

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 101 · function

```
void AudioModulation::FADEnvelopeGenerator::GetDebugCategories(TArray<FString> & OutDebugCategories) const
```

Выполняет присваивание OutDebugCategories из GeneratorADEnvelopePrivate::DebugCategories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в OutDebugCategories значение GeneratorADEnvelopePrivate::DebugCategories
```

<a id="sym-593495"></a>

## AudioModulation::FADEnvelopeGenerator::GetDebugName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 106 · function

```
const FString & AudioModulation::FADEnvelopeGenerator::GetDebugName() const
```

Границы Ctags · строки 106–109

```
108 Возвращает GeneratorADEnvelopePrivate::DebugName
```

<a id="sym-593496"></a>

## AudioModulation::FADEnvelopeGenerator::GetDebugValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 111 · function

```
void AudioModulation::FADEnvelopeGenerator::GetDebugValues(TArray<FString> & OutDebugValues) const
```

AST · строки 111–119

```
113 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), GetValue()))
114 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Params.AttackTime))
115 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Params.DecayTime))
116 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Params.AttackCurve))
117 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Params.DecayCurve))
118 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%i"), Envelope.IsLooping()))
```

<a id="sym-593497"></a>

## USoundModulationGeneratorADEnvelope::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationADEnvelope.cpp, строка 129 · function

```
AudioModulation::FGeneratorPtr USoundModulationGeneratorADEnvelope::CreateInstance() const
```

AST · строки 129–134

```
131 Объявляет — using namespace AudioModulation;
133 Возвращает FGeneratorPtr(new FADEnvelopeGenerator(Params))
```

<a id="sym-593498"></a>

## AudioModulation::FEnvelopeFollowerGenerator::FEnvelopeFollowerGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 33 · function

```
AudioModulation::FEnvelopeFollowerGenerator::FEnvelopeFollowerGenerator(const FEnvelopeFollowerGenerator & InGenerator)
```

AST · строки 33–46

```
34 Инициализирует — : AudioBusPatch(InGenerator.AudioBusPatch) , TempBuffer(InGenerator.TempBuffer) , EnvelopeFollower(InGenerator.EnvelopeFollower) , InitParams(InGenerator.InitParams) , BusId(InGenerator.BusId) , CurrentValue(InGenerator.CurrentValue) , Gain(InGenerator.Gain) , bBypass(InGenerator.bBypass) , bInvert(InGenerator.bInvert) , bBusRequiresPatch(InGenerator.bBusRequiresPatch)
45 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &FEnvelopeFollowerGenerator::OnDeviceDestroyed)
```

<a id="sym-593499"></a>

## AudioModulation::FEnvelopeFollowerGenerator::FEnvelopeFollowerGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 48 · function

```
AudioModulation::FEnvelopeFollowerGenerator::FEnvelopeFollowerGenerator(const FEnvelopeFollowerGeneratorParams & InGeneratorParams)
```

AST · строки 48–70

```
49 Инициализирует — : Gain(InGeneratorParams.Gain) , bBypass(InGeneratorParams.bBypass ? 1 : 0) , bInvert(InGeneratorParams.bInvert ? 1 : 0) , bBusRequiresPatch(1)
54 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &FEnvelopeFollowerGenerator::OnDeviceDestroyed)
56 Если (UAudioBus* AudioBus = InGeneratorParams.AudioBus)
58   Записывает в BusId значение AudioBus->GetUniqueID()
59   Записывает в InitParams.NumChannels значение AudioBus->GetNumChannels()
62 Записывает в InitParams.AttackTimeMsec значение InGeneratorParams.AttackTime * 1000.0f
63 Записывает в InitParams.ReleaseTimeMsec значение InGeneratorParams.ReleaseTime * 1000.0f
64 Записывает в InitParams.Mode значение Audio::EPeakMode::Peak
66 Если (bInvert)
68   Записывает в CurrentValue значение 1.0f
```

<a id="sym-593500"></a>

## AudioModulation::FEnvelopeFollowerGenerator::~FEnvelopeFollowerGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 72 · function

```
AudioModulation::FEnvelopeFollowerGenerator::~FEnvelopeFollowerGenerator()
```

AST · строки 72–77

```
74 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
76 Вызывает AudioBusPatch.Reset()
```

<a id="sym-593501"></a>

## AudioModulation::FEnvelopeFollowerGenerator::GetDebugCategories

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 80 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::GetDebugCategories(TArray<FString> & OutDebugCategories) const
```

Выполняет присваивание OutDebugCategories из GeneratorEnvelopeFollowerPrivate::DebugCategories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в OutDebugCategories значение GeneratorEnvelopeFollowerPrivate::DebugCategories
```

<a id="sym-593502"></a>

## AudioModulation::FEnvelopeFollowerGenerator::GetDebugName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 85 · function

```
const FString & AudioModulation::FEnvelopeFollowerGenerator::GetDebugName() const
```

Границы Ctags · строки 85–88

```
87 Возвращает GeneratorEnvelopeFollowerPrivate::DebugName
```

<a id="sym-593503"></a>

## AudioModulation::FEnvelopeFollowerGenerator::GetDebugValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 90 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::GetDebugValues(TArray<FString> & OutDebugValues) const
```

AST · строки 90–99

```
92 Объявляет — const float AttackTime = EnvelopeFollower.GetAttackTimeMsec() / 1000.f;
93 Объявляет — const float ReleaseTime = EnvelopeFollower.GetReleaseTimeMsec() / 1000.f;
95 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), GetValue()))
96 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Gain))
97 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), AttackTime))
98 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), ReleaseTime))
```

<a id="sym-593504"></a>

## AudioModulation::FEnvelopeFollowerGenerator::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 103 · function

```
FGeneratorPtr AudioModulation::FEnvelopeFollowerGenerator::Clone() const
```

AST · строки 103–106

```
105 Возвращает FGeneratorPtr(new FEnvelopeFollowerGenerator(*this))
```

<a id="sym-593505"></a>

## AudioModulation::FEnvelopeFollowerGenerator::UpdateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 108 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::UpdateGenerator(FGeneratorPtr && InGenerator)
```

AST · строки 108–135

```
110 Если (!ensure(InGenerator.IsValid()))
112   Завершает вызов без значения
115 Вызывает AudioRenderThreadCommand([this, NewGenerator = MoveTemp(InGenerator)]() { const FEnvelopeFollowerGenerator* Generator = static_cast<const FEnvelopeFollowerGenerator*>(NewGenerator.Get()); bBypass = Generator->bBypass; bInvert = Generator->bInvert; EnvelopeFollower.SetAnalog(Generator->InitParams.bIsAnalog); EnvelopeFollower.SetAttackTime(Generator->InitParams.AttackTimeMsec); EnvelopeFollower.SetMode(Generator->InitParams.Mode); EnvelopeFollower.SetNumChannels(Generator->InitParams.NumChannels); EnvelopeFollower.SetReleaseTime(Generator->InitParams.ReleaseTimeMsec); if (Generator->BusId != BusId || !FMath::IsNearlyEqual(Gain, Generator->Gain)) { BusId = Generator->BusId; Gain = Generator->Gain; bBusRequiresPatch = true; } })
```

<a id="sym-593506"></a>

## AudioModulation::FEnvelopeFollowerGenerator::UpdateGenerator::__anonfd5079740102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 116 · function

```
AudioModulation::FEnvelopeFollowerGenerator::UpdateGenerator::__anonfd5079740102()
```

Лямбда AST · строки 116–134

```
115 Захват лямбды — [this, NewGenerator = MoveTemp(InGenerator)]
117 Объявляет — const FEnvelopeFollowerGenerator* Generator = static_cast<const FEnvelopeFollowerGenerator*>(NewGenerator.Get());
119 Записывает в bBypass значение Generator->bBypass
120 Записывает в bInvert значение Generator->bInvert
122 Вызывает EnvelopeFollower.SetAnalog(Generator->InitParams.bIsAnalog)
123 Вызывает EnvelopeFollower.SetAttackTime(Generator->InitParams.AttackTimeMsec)
124 Вызывает EnvelopeFollower.SetMode(Generator->InitParams.Mode)
125 Вызывает EnvelopeFollower.SetNumChannels(Generator->InitParams.NumChannels)
126 Вызывает EnvelopeFollower.SetReleaseTime(Generator->InitParams.ReleaseTimeMsec)
128 Если (Generator->BusId != BusId || !FMath::IsNearlyEqual(Gain, Generator->Gain))
130   Записывает в BusId значение Generator->BusId
131   Записывает в Gain значение Generator->Gain
132   Записывает в bBusRequiresPatch значение true
```

<a id="sym-593507"></a>

## AudioModulation::FEnvelopeFollowerGenerator::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 137 · function

```
float AudioModulation::FEnvelopeFollowerGenerator::GetValue() const
```

AST · строки 137–140

```
139 Возвращает CurrentValue
```

<a id="sym-593508"></a>

## AudioModulation::FEnvelopeFollowerGenerator::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 142 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::Init(Audio::FDeviceId InDeviceId)
```

AST · строки 142–158

```
144 Если (AudioDeviceId == INDEX_NONE)
146   Записывает в AudioDeviceId значение InDeviceId
147   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
149     Объявляет — FAudioDevice* AudioDevice = DeviceManager->GetAudioDeviceRaw(InDeviceId);
150     Если (Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(AudioDevice))
152       Записывает в InitParams.SampleRate значение MixerDevice->SampleRate
156   Записывает в EnvelopeFollower значение Audio::FEnvelopeFollower(InitParams)
```

<a id="sym-593509"></a>

## AudioModulation::FEnvelopeFollowerGenerator::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 160 · function

```
bool AudioModulation::FEnvelopeFollowerGenerator::IsBypassed() const
```

AST · строки 160–163

```
162 Возвращает bBypass
```

<a id="sym-593510"></a>

## AudioModulation::FEnvelopeFollowerGenerator::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 165 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::Update(double InElapsed)
```

AST · строки 165–201

```
167 Если (bBusRequiresPatch)
169   Вызывает CreatePatchForBus()
172 Если (AudioBusPatch.IsValid())
174   Объявляет — const int32 NumSamples = AudioBusPatch->GetNumSamplesAvailable();
175   Объявляет — const int32 NumFrames = NumSamples / EnvelopeFollower.GetNumChannels();
177   Если (NumSamples > 0)
179     Вызывает TempBuffer.Reset()
180     Вызывает TempBuffer.AddZeroed(NumSamples)
182     Вызывает AudioBusPatch->PopAudio(TempBuffer.GetData(), NumSamples, true /* bUseLatestAudio */)
184     Вызывает EnvelopeFollower.ProcessAudio(TempBuffer.GetData(), NumFrames)
187   Объявляет — float MaxValue = 0.f;
188   Если (const float* MaxEnvelopePtr = Algo::MaxElement(EnvelopeFollower.GetEnvelopeValues()))
190     Записывает в MaxValue значение FMath::Clamp(*MaxEnvelopePtr, 0.f, 1.f)
193   Записывает в CurrentValue значение bInvert ? 1.0f - MaxValue : MaxValue
195 Иначе
197   Записывает в bBusRequiresPatch значение true
198   Записывает в CurrentValue значение bInvert ? 1.f : 0.f
```

<a id="sym-593511"></a>

## AudioModulation::FEnvelopeFollowerGenerator::CreatePatchForBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 206 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::CreatePatchForBus()
```

AST · строки 206–223

```
208 Если (BusId != INDEX_NONE)
210   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
212     Объявляет — FAudioDevice* AudioDevice = DeviceManager->GetAudioDeviceRaw(AudioDeviceId);
213     Если (Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(AudioDevice))
215       Если (UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>())
217         Записывает в AudioBusPatch значение AudioBusSubsystem->AddPatchOutputForAudioBus(Audio::FAudioBusKey(BusId), MixerDevice->GetNumOutputFrames(), EnvelopeFollower.GetNumChannels(), Gain)
218         Записывает в bBusRequiresPatch значение false
```

<a id="sym-593512"></a>

## AudioModulation::FEnvelopeFollowerGenerator::OnDeviceDestroyed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 225 · function

```
void AudioModulation::FEnvelopeFollowerGenerator::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

AST · строки 225–234

```
227 Если (InDeviceId == AudioDeviceId)
231   Записывает в BusId значение INDEX_NONE
232   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-593513"></a>

## USoundModulationGeneratorEnvelopeFollower::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationEnvelopeFollower.cpp, строка 254 · function

```
AudioModulation::FGeneratorPtr USoundModulationGeneratorEnvelopeFollower::CreateInstance() const
```

AST · строки 254–259

```
256 Объявляет — using namespace AudioModulation;
258 Возвращает FGeneratorPtr(new FEnvelopeFollowerGenerator(Params))
```

<a id="sym-593514"></a>

## AudioModulation::FLFOGenerator::FLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 32 · prototype

```
AudioModulation::FLFOGenerator::FLFOGenerator()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593515"></a>

## AudioModulation::FLFOGenerator::FLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 34 · function

```
AudioModulation::FLFOGenerator::FLFOGenerator(const FLFOGenerator & InGenerator)
```

AST · строки 34–39

```
35 Инициализирует — : LFO(InGenerator.LFO) , Value(InGenerator.Value) , Params(InGenerator.Params)
38 Пустое тело функции.
```

<a id="sym-593516"></a>

## AudioModulation::FLFOGenerator::FLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 41 · function

```
AudioModulation::FLFOGenerator::FLFOGenerator(const FSoundModulationLFOParams & InParams)
```

AST · строки 41–55

```
42 Инициализирует — : Params(InParams)
44 Вызывает LFO.SetBipolar(false)
45 Вызывает LFO.SetExponentialFactor(Params.ExponentialFactor)
46 Вызывает LFO.SetFrequency(Params.Frequency)
47 Вызывает LFO.SetGain(Params.Amplitude)
48 Вызывает LFO.SetMode(Params.bLooping ? Audio::ELFOMode::Type::Sync : Audio::ELFOMode::OneShot)
49 Вызывает LFO.SetPulseWidth(Params.Width)
50 Вызывает LFO.SetPhaseOffset(Params.Phase)
51 Вызывает LFO.SetType(static_cast<Audio::ELFO::Type>(Params.Shape))
52 Вызывает LFO.Start()
54 Операция — static_assert(static_cast<int32>(ESoundModulationLFOShape::COUNT) == static_cast<int32>(Audio::ELFO::Type::NumLFOTypes), "LFOShape/ELFO Type mismatch");
```

<a id="sym-593517"></a>

## AudioModulation::FLFOGenerator::~FLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 57 · prototype

```
AudioModulation::FLFOGenerator::~FLFOGenerator()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593518"></a>

## AudioModulation::FLFOGenerator::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 59 · function

```
float AudioModulation::FLFOGenerator::GetValue() const
```

AST · строки 59–62

```
61 Возвращает Value
```

<a id="sym-593519"></a>

## AudioModulation::FLFOGenerator::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 64 · function

```
bool AudioModulation::FLFOGenerator::IsBypassed() const
```

AST · строки 64–67

```
66 Возвращает Params.bBypass
```

<a id="sym-593520"></a>

## AudioModulation::FLFOGenerator::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 69 · function

```
void AudioModulation::FLFOGenerator::Update(double InElapsed)
```

AST · строки 69–78

```
71 Если (InElapsed > 0.0f && LFO.GetFrequency() > 0.0f)
73   Объявляет — const float SampleRate = static_cast<float>(1.0 / InElapsed);
74   Вызывает LFO.SetSampleRate(SampleRate)
75   Вызывает LFO.Update()
76   Записывает в Value значение LFO.Generate() + Params.Offset
```

<a id="sym-593521"></a>

## AudioModulation::FLFOGenerator::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 80 · function

```
FGeneratorPtr AudioModulation::FLFOGenerator::Clone() const
```

AST · строки 80–83

```
82 Возвращает FGeneratorPtr(new FLFOGenerator(*this))
```

<a id="sym-593522"></a>

## AudioModulation::FLFOGenerator::UpdateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 85 · function

```
void AudioModulation::FLFOGenerator::UpdateGenerator(FGeneratorPtr && InGenerator)
```

AST · строки 85–118

```
87 Если (!ensure(InGenerator.IsValid()))
89   Завершает вызов без значения
92 Вызывает AudioRenderThreadCommand([this, NewGenerator = MoveTemp(InGenerator)]() { const FLFOGenerator* Generator = static_cast<const FLFOGenerator*>(NewGenerator.Get()); Params = Generator->Params; LFO.SetExponentialFactor(Params.ExponentialFactor); LFO.SetFrequency(Params.Frequency); LFO.SetGain(Params.Amplitude); LFO.SetPhaseOffset(Params.Phase); LFO.SetPulseWidth(Params.Width); static_assert(static_cast<int32>(ESoundModulationLFOShape::COUNT) == static_cast<int32>(Audio::ELFO::Type::NumLFOTypes), "LFOShape/ELFO Type mismatch"); LFO.SetType(static_cast<Audio::ELFO::Type>(Params.Shape)); Audio::ELFOMode::Type NewMode = Params.bLooping ? Audio::ELFOMode::Type::Sync : Audio::ELFOMode::OneShot; const bool bModeUpdated = NewMode != LFO.GetMode(); if (bModeUpdated) { LFO.SetMode(NewMode); } if (bModeUpdated) { LFO.Start(); } })
```

<a id="sym-593523"></a>

## AudioModulation::FLFOGenerator::UpdateGenerator::__anonc70306cd0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 93 · function

```
AudioModulation::FLFOGenerator::UpdateGenerator::__anonc70306cd0102()
```

Лямбда AST · строки 93–117

```
92 Захват лямбды — [this, NewGenerator = MoveTemp(InGenerator)]
94 Объявляет — const FLFOGenerator* Generator = static_cast<const FLFOGenerator*>(NewGenerator.Get());
95 Записывает в Params значение Generator->Params
97 Вызывает LFO.SetExponentialFactor(Params.ExponentialFactor)
98 Вызывает LFO.SetFrequency(Params.Frequency)
99 Вызывает LFO.SetGain(Params.Amplitude)
100 Вызывает LFO.SetPhaseOffset(Params.Phase)
101 Вызывает LFO.SetPulseWidth(Params.Width)
103 Операция — static_assert(static_cast<int32>(ESoundModulationLFOShape::COUNT) == static_cast<int32>(Audio::ELFO::Type::NumLFOTypes), "LFOShape/ELFO Type mismatch");
104 Вызывает LFO.SetType(static_cast<Audio::ELFO::Type>(Params.Shape))
106 Объявляет — Audio::ELFOMode::Type NewMode = Params.bLooping ? Audio::ELFOMode::Type::Sync : Audio::ELFOMode::OneShot;
107 Объявляет — const bool bModeUpdated = NewMode != LFO.GetMode();
108 Если (bModeUpdated)
110   Вызывает LFO.SetMode(NewMode)
113 Если (bModeUpdated)
115   Вызывает LFO.Start()
```

<a id="sym-593524"></a>

## AudioModulation::FLFOGenerator::GetDebugCategories

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 121 · function

```
void AudioModulation::FLFOGenerator::GetDebugCategories(TArray<FString> & OutDebugCategories) const
```

Выполняет присваивание OutDebugCategories из GeneratorLFOPrivate::DebugCategories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в OutDebugCategories значение GeneratorLFOPrivate::DebugCategories
```

<a id="sym-593525"></a>

## AudioModulation::FLFOGenerator::GetDebugName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 126 · function

```
const FString & AudioModulation::FLFOGenerator::GetDebugName() const
```

Границы Ctags · строки 126–129

```
128 Возвращает GeneratorLFOPrivate::DebugName
```

<a id="sym-593526"></a>

## AudioModulation::FLFOGenerator::GetDebugValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 131 · function

```
void AudioModulation::FLFOGenerator::GetDebugValues(TArray<FString> & OutDebugValues) const
```

AST · строки 131–172

```
133 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), GetValue()))
134 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), LFO.GetGain()))
135 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), LFO.GetFrequency()))
136 Вызывает OutDebugValues.Add(FString::Printf(TEXT("%.4f"), Params.Offset))
138 Выбор ветви — switch (LFO.GetType())
140   Ветка Audio::ELFO::DownSaw
141     Вызывает OutDebugValues.Add(TEXT("DownSaw"))
142     Выходит из ближайшего цикла или switch — break;
144   Ветка Audio::ELFO::Exponential
145     Вызывает OutDebugValues.Add(TEXT("Exponential"))
146     Выходит из ближайшего цикла или switch — break;
148   Ветка Audio::ELFO::RandomSampleHold
149     Вызывает OutDebugValues.Add(TEXT("Random (Sample & Hold)"))
150     Выходит из ближайшего цикла или switch — break;
152   Ветка Audio::ELFO::Sine
153     Вызывает OutDebugValues.Add(TEXT("Sine"))
154     Выходит из ближайшего цикла или switch — break;
156   Ветка Audio::ELFO::Square
157     Вызывает OutDebugValues.Add(TEXT("Square"))
158     Выходит из ближайшего цикла или switch — break;
160   Ветка Audio::ELFO::Triangle
161     Вызывает OutDebugValues.Add(TEXT("Triangle"))
162     Выходит из ближайшего цикла или switch — break;
164   Ветка Audio::ELFO::UpSaw
165     Вызывает OutDebugValues.Add(TEXT("Up Saw"))
166     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169   Операция — static_assert(static_cast<int32>(Audio::ELFO::NumLFOTypes) == 7, "Missing LFO type case coverage");
170   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-593527"></a>

## USoundModulationGeneratorLFO::CreateInstance

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Generators/SoundModulationLFO.cpp, строка 182 · function

```
AudioModulation::FGeneratorPtr USoundModulationGeneratorLFO::CreateInstance() const
```

AST · строки 182–187

```
184 Объявляет — using namespace AudioModulation;
186 Возвращает FGeneratorPtr(new FLFOGenerator(Params))
```

<a id="sym-593528"></a>

## AudioModulation::IDebugDataProvider::GetControlBusDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/IAudioModulationDebugDataProvider.cpp, строка 8 · function

```
void AudioModulation::IDebugDataProvider::GetControlBusDebugInfo(TArray<FControlBusDebugInfo> & OutDebugInfo)
```

Границы Ctags · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-593529"></a>

## AudioModulation::IDebugDataProvider::GetControlBusMixDebugInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/IAudioModulationDebugDataProvider.cpp, строка 9 · function

```
void AudioModulation::IDebugDataProvider::GetControlBusMixDebugInfo(TArray<FControlBusMixDebugInfo> & OutDebugInfo)
```

Границы Ctags · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-593530"></a>

## AudioModulation::FGetModulatorValueNodeOperator::GetDefaultInterface

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 21 · function

```
const Metasound::FVertexInterface & AudioModulation::FGetModulatorValueNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 21–36

```
23 Объявляет — using namespace Metasound;
25 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FSoundModulatorAsset>("Modulator", FDataVertexMetadata{ LOCTEXT("MetasoundValueNode_InputModulatorName", "Modulator") }), TInputDataVertex<bool>("Normalized", FDataVertexMetadata{LOCTEXT("MixModulatorsNode_InputNormalizedName", "Normalized")}, true ) ), FOutputVertexInterface( TOutputDataVertex<float>("Out", FDataVertexMetadata{LOCTEXT("MetasoundValueNode_OutputModulatorValue", "Out")}) ) );
35 Возвращает DefaultInterface
```

<a id="sym-593531"></a>

## AudioModulation::FGetModulatorValueNodeOperator::GetNodeInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 38 · function

```
const Metasound::FNodeClassMetadata & AudioModulation::FGetModulatorValueNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 38–62

```
40 Объявляет — auto CreateNodeClassMetadata = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Metadata { Metasound::FNodeClassName { "Modulation", "GetModulatorValue", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("GetModulatorValueNode_Name", "Get Modulator Value"), LOCTEXT("GetModulatorValueNode_Description", "Returns the current value of the given modulator. Converts value to unit space if 'Normalized' is false."), AudioModulation::PluginAuthor, AudioModulation::PluginNodeMissingPrompt, GetDefaultInterface(), { AudioModulation::PluginNodeCategory }, { }, { } }; return Metadata; };
60 Объявляет — static const Metasound::FNodeClassMetadata Metadata = CreateNodeClassMetadata();
61 Возвращает Metadata
```

<a id="sym-593532"></a>

## AudioModulation::FGetModulatorValueNodeOperator::GetNodeInfo::__anon51bb55900102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 41 · function

```
Metasound::FNodeClassMetadata AudioModulation::FGetModulatorValueNodeOperator::GetNodeInfo::__anon51bb55900102()
```

Лямбда AST · строки 41–58

```
40 Захват лямбды — []
42 Объявляет — Metasound::FNodeClassMetadata Metadata { Metasound::FNodeClassName { "Modulation", "GetModulatorValue", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("GetModulatorValueNode_Name", "Get Modulator Value"), LOCTEXT("GetModulatorValueNode_Description", "Returns the current value of the given modulator. Converts value to unit space if 'Normalized' is false."), AudioModulation::PluginAuthor, AudioModulation::PluginNodeMissingPrompt, GetDefaultInterface(), { AudioModulation::PluginNodeCategory }, { }, { } };
57 Возвращает Metadata
```

<a id="sym-593533"></a>

## AudioModulation::FGetModulatorValueNodeOperator::CreateOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 64 · function

```
TUniquePtr<Metasound::IOperator> AudioModulation::FGetModulatorValueNodeOperator::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 64–82

```
66 Объявляет — using namespace Metasound;
68 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
70 Если (InParams.Environment.Contains<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID))
72   Объявляет — FSoundModulatorAssetReadRef ModulatorReadRef = InputData.GetOrCreateDefaultDataReadReference<FSoundModulatorAsset>("Modulator", InParams.OperatorSettings);
73   Объявляет — FBoolReadRef NormalizedReadRef = InputData.GetOrCreateDefaultDataReadReference<bool>("Normalized", InParams.OperatorSettings);
75   Возвращает MakeUnique<FGetModulatorValueNodeOperator>(InParams, ModulatorReadRef, NormalizedReadRef)
77 Иначе
79   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot create GetModulatorValueNode when no audio device ID supplied. Expected metasound environment variable '%ls'", *Metasound::Frontend::SourceInterface::Environment::DeviceID.ToString())
80   Возвращает nullptr
```

<a id="sym-593534"></a>

## AudioModulation::FGetModulatorValueNodeOperator::FGetModulatorValueNodeOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 84 · function

```
AudioModulation::FGetModulatorValueNodeOperator::FGetModulatorValueNodeOperator(const Metasound::FBuildOperatorParams & InParams,const FSoundModulatorAssetReadRef & InModulator,const Metasound::FBoolReadRef & InNormalized)
```

AST · строки 84–91

```
85 Инициализирует — : DeviceId(InParams.Environment.GetValue<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID)) , Modulator(InModulator) , Normalized(InNormalized) , OutValue(Metasound::TDataWriteReferenceFactory<float>::CreateAny(InParams.OperatorSettings))
90 Вызывает Execute()
```

<a id="sym-593535"></a>

## AudioModulation::FGetModulatorValueNodeOperator::~FGetModulatorValueNodeOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 93 · prototype

```
AudioModulation::FGetModulatorValueNodeOperator::~FGetModulatorValueNodeOperator()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593536"></a>

## AudioModulation::FGetModulatorValueNodeOperator::BindInputs

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 95 · function

```
void AudioModulation::FGetModulatorValueNodeOperator::BindInputs(Metasound::FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 95–101

```
97 Объявляет — using namespace Metasound;
99 Вызывает InOutVertexData.BindReadVertex("Modulator", Modulator)
100 Вызывает InOutVertexData.BindReadVertex("Normalized", Normalized)
```

<a id="sym-593537"></a>

## AudioModulation::FGetModulatorValueNodeOperator::BindOutputs

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 103 · function

```
void AudioModulation::FGetModulatorValueNodeOperator::BindOutputs(Metasound::FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 103–108

```
105 Объявляет — using namespace Metasound;
107 Вызывает InOutVertexData.BindReadVertex("Out", OutValue)
```

<a id="sym-593538"></a>

## AudioModulation::FGetModulatorValueNodeOperator::Execute

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 110 · function

```
void AudioModulation::FGetModulatorValueNodeOperator::Execute()
```

AST · строки 110–139

```
112 Объявляет — const FSoundModulatorAsset& ModulatorAsset = *Modulator;
115 Если (ModulatorAsset.GetModulatorId() != ModHandle.GetModulatorId())
117   Если (IAudioModulationManager* InModulation = AudioModulation::GetDeviceModulationManager(DeviceId))
119     Записывает в ModHandle значение ModulatorAsset->CreateModulatorHandle(*InModulation)
123 Объявляет — float Value = 1.0f;
124 Если (ModHandle.IsValid())
126   Вызывает ModHandle.GetValueThreadSafe(Value)
129 Если (!*Normalized)
131   Объявляет — const Audio::FModulationParameter& Parameter = ModHandle.GetParameter();
132   Если (Parameter.bRequiresConversion)
134     Вызывает Parameter.UnitFunction(Value)
138 Записывает в *OutValue значение Value
```

<a id="sym-593539"></a>

## AudioModulation::FGetModulatorValueNodeOperator::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/GetModulatorValueNode.cpp, строка 141 · function

```
void AudioModulation::FGetModulatorValueNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 141–160

```
143 Если (InParams.Environment.Contains<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID))
145   Объявляет — Audio::FDeviceId PriorDeviceId = DeviceId;
146   Записывает в DeviceId значение InParams.Environment.GetValue<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID)
148   Если (PriorDeviceId != DeviceId)
152     Записывает в ModHandle значение Audio::FModulatorHandle()
155 Иначе
157   Вызывает UE_LOGF(LogMetaSound, Warning, "Missing audio device ID environment variable (%ls) required to properly configure node (Modulation.GetModulatorValue)", *Metasound::Frontend::SourceInterface::Environment::DeviceID.ToString())
159 Вызывает Execute()
```

<a id="sym-593540"></a>

## AudioModulation::FMixModulatorsNodeOperator::GetDefaultInterface

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 22 · function

```
const Metasound::FVertexInterface & AudioModulation::FMixModulatorsNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 22–39

```
24 Объявляет — using namespace Metasound;
26 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FSoundModulatorAsset>("In1", FDataVertexMetadata{ LOCTEXT("MixModulatorsNode_InputModulator1Description", "First modulator to mix together") }), TInputDataVertex<FSoundModulatorAsset>("In2", FDataVertexMetadata{ LOCTEXT("MixModulatorsNode_InputModulator2Description", "Second modulator to mix together") }), TInputDataVertex<FSoundModulationParameterAsset>("MixParameter", FDataVertexMetadata{ LOCTEXT("MixModulatorsNode_InputMixParameterDescription", "Parameter to use to mix parameters together") }), TInputDataVertex<bool>("Normalized", FDataVertexMetadata{ LOCTEXT("MixModulatorsNode_InputNormalizedDescription", "Whether the output value should be normalized [0.0, 1.0] or converted to the unit described by the parameter.") }, true) ), FOutputVertexInterface( TOutputDataVertex<float>("Out", FDataVertexMetadata{ LOCTEXT("MixModulatorsNode_OutputModulatorValue", "Out") }) ) );
38 Возвращает DefaultInterface
```

<a id="sym-593541"></a>

## AudioModulation::FMixModulatorsNodeOperator::GetNodeInfo

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 41 · function

```
const Metasound::FNodeClassMetadata & AudioModulation::FMixModulatorsNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 41–65

```
43 Объявляет — auto CreateNodeClassMetadata = []() -> Metasound::FNodeClassMetadata { Metasound::FNodeClassMetadata Metadata { Metasound::FNodeClassName { "Modulation", "MixModulators", "" }, 1, // Major Version 1, // Minor Version LOCTEXT("MixModulatorsNode_Name", "Mix Modulators"), LOCTEXT("MixModulatorsNode_Description", "Mixes two modulators using the parameterized mix function. Returns the 'Normalized' value (0-1) if true, or the value in unit space (dB, Frequency, etc.) if set to false."), AudioModulation::PluginAuthor, AudioModulation::PluginNodeMissingPrompt, GetDefaultInterface(), { AudioModulation::PluginNodeCategory }, { }, { } }; return Metadata; };
63 Объявляет — static const Metasound::FNodeClassMetadata Metadata = CreateNodeClassMetadata();
64 Возвращает Metadata
```

<a id="sym-593542"></a>

## AudioModulation::FMixModulatorsNodeOperator::GetNodeInfo::__anonf70aa8940102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 44 · function

```
Metasound::FNodeClassMetadata AudioModulation::FMixModulatorsNodeOperator::GetNodeInfo::__anonf70aa8940102()
```

Лямбда AST · строки 44–61

```
43 Захват лямбды — []
45 Объявляет — Metasound::FNodeClassMetadata Metadata { Metasound::FNodeClassName { "Modulation", "MixModulators", "" }, 1, // Major Version 1, // Minor Version LOCTEXT("MixModulatorsNode_Name", "Mix Modulators"), LOCTEXT("MixModulatorsNode_Description", "Mixes two modulators using the parameterized mix function. Returns the 'Normalized' value (0-1) if true, or the value in unit space (dB, Frequency, etc.) if set to false."), AudioModulation::PluginAuthor, AudioModulation::PluginNodeMissingPrompt, GetDefaultInterface(), { AudioModulation::PluginNodeCategory }, { }, { } };
60 Возвращает Metadata
```

<a id="sym-593543"></a>

## AudioModulation::FMixModulatorsNodeOperator::CreateOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 67 · function

```
TUniquePtr<Metasound::IOperator> AudioModulation::FMixModulatorsNodeOperator::CreateOperator(const Metasound::FBuildOperatorParams & InParams,Metasound::FBuildResults & OutResults)
```

AST · строки 67–86

```
69 Объявляет — using namespace Metasound;
70 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
72 Если (InParams.Environment.Contains<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID))
74   Объявляет — FSoundModulatorAssetReadRef Modulator1ReadRef = InputData.GetOrCreateDefaultDataReadReference<FSoundModulatorAsset>("In1", InParams.OperatorSettings);
75   Объявляет — FSoundModulatorAssetReadRef Modulator2ReadRef = InputData.GetOrCreateDefaultDataReadReference<FSoundModulatorAsset>("In2", InParams.OperatorSettings);
76   Объявляет — FSoundModulationParameterAssetReadRef ParameterReadRef = InputData.GetOrCreateDefaultDataReadReference<FSoundModulationParameterAsset>("MixParameter", InParams.OperatorSettings);
77   Объявляет — FBoolReadRef NormalizedReadRef = InputData.GetOrCreateDefaultDataReadReference<bool>("Normalized", InParams.OperatorSettings);
79   Возвращает MakeUnique<FMixModulatorsNodeOperator>(InParams, Modulator1ReadRef, Modulator2ReadRef, ParameterReadRef, NormalizedReadRef)
81 Иначе
83   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot create mix modulators node when no audio device ID supplied. Expected metasound environment variable '%ls'", *Metasound::Frontend::SourceInterface::Environment::DeviceID.ToString())
84   Возвращает nullptr
```

<a id="sym-593544"></a>

## AudioModulation::FMixModulatorsNodeOperator::FMixModulatorsNodeOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 88 · function

```
AudioModulation::FMixModulatorsNodeOperator::FMixModulatorsNodeOperator(const Metasound::FBuildOperatorParams & InParams,const FSoundModulatorAssetReadRef & InModulator1,const FSoundModulatorAssetReadRef & InModulator2,const FSoundModulationParameterAssetReadRef & InParameter,const Metasound::FBoolReadRef & InNormalized)
```

AST · строки 88–102

```
94 Инициализирует — : DeviceId(InParams.Environment.GetValue<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID)) , Modulator1(InModulator1) , Modulator2(InModulator2) , Normalized(InNormalized) , Parameter(InParameter) , OutValue(Metasound::TDataWriteReferenceFactory<float>::CreateAny(InParams.OperatorSettings))
101 Вызывает Execute()
```

<a id="sym-593545"></a>

## AudioModulation::FMixModulatorsNodeOperator::~FMixModulatorsNodeOperator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 104 · prototype

```
AudioModulation::FMixModulatorsNodeOperator::~FMixModulatorsNodeOperator()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593546"></a>

## AudioModulation::FMixModulatorsNodeOperator::BindInputs

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 106 · function

```
void AudioModulation::FMixModulatorsNodeOperator::BindInputs(Metasound::FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 106–114

```
108 Объявляет — using namespace Metasound;
110 Вызывает InOutVertexData.BindReadVertex("In1", Modulator1)
111 Вызывает InOutVertexData.BindReadVertex("In2", Modulator2)
112 Вызывает InOutVertexData.BindReadVertex("MixParameter", Parameter)
113 Вызывает InOutVertexData.BindReadVertex("Normalized", Normalized)
```

<a id="sym-593547"></a>

## AudioModulation::FMixModulatorsNodeOperator::BindOutputs

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 116 · function

```
void AudioModulation::FMixModulatorsNodeOperator::BindOutputs(Metasound::FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–121

```
118 Объявляет — using namespace Metasound;
120 Вызывает InOutVertexData.BindReadVertex("Out", OutValue)
```

<a id="sym-593548"></a>

## AudioModulation::FMixModulatorsNodeOperator::Execute

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 123 · function

```
void AudioModulation::FMixModulatorsNodeOperator::Execute()
```

AST · строки 123–169

```
125 Объявляет — auto UpdateValue = [](const FSoundModulatorAssetReadRef& ReadRef, Audio::FDeviceId InDeviceId, Audio::FModulatorHandle& OutHandle) { float Value = 1.0f; const FSoundModulatorAsset& ModulatorAsset = *ReadRef; // Checks if handle needs refresh. This can happen if the incoming modulator is changed or nulled. if (ModulatorAsset.GetModulatorId() != OutHandle.GetModulatorId()) { if (IAudioModulationManager* InModulation = AudioModulation::GetDeviceModulationManager(InDeviceId)) { OutHandle = ModulatorAsset->CreateModulatorHandle(*InModulation); } } if (OutHandle.IsValid()) { OutHandle.GetValueThreadSafe(Value); } return Value; };
147 Объявляет — float Value1 = UpdateValue(Modulator1, DeviceId, ModHandle1);
148 Объявляет — const float Value2 = UpdateValue(Modulator2, DeviceId, ModHandle2);
150 Объявляет — const FSoundModulationParameterAsset& ParameterAsset = *Parameter;
151 Если (ParameterAsset.IsValid())
153   Объявляет — const Audio::FModulationParameter& ModParam = ParameterAsset->GetParameter();
154   Вызывает ModParam.MixFunction(Value1, Value2)
155   Если (!*Normalized)
157     Если (ModParam.bRequiresConversion)
159       Вызывает ModParam.UnitFunction(Value1)
163 Иначе
165   Вызывает Audio::FModulationParameter::GetDefaultMixFunction()(Value1, Value2)
168 Записывает в *OutValue значение Value1
```

<a id="sym-593549"></a>

## AudioModulation::FMixModulatorsNodeOperator::Execute::__anonf70aa8940202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 126 · function

```
AudioModulation::FMixModulatorsNodeOperator::Execute::__anonf70aa8940202(const FSoundModulatorAssetReadRef& ReadRef, Audio::FDeviceId InDeviceId, Audio::FModulatorHandle& OutHandle)
```

Лямбда AST · строки 126–145

```
125 Захват лямбды — []
127 Объявляет — float Value = 1.0f;
128 Объявляет — const FSoundModulatorAsset& ModulatorAsset = *ReadRef;
131 Если (ModulatorAsset.GetModulatorId() != OutHandle.GetModulatorId())
133   Если (IAudioModulationManager* InModulation = AudioModulation::GetDeviceModulationManager(InDeviceId))
135     Записывает в OutHandle значение ModulatorAsset->CreateModulatorHandle(*InModulation)
139 Если (OutHandle.IsValid())
141   Вызывает OutHandle.GetValueThreadSafe(Value)
144 Возвращает Value
```

<a id="sym-593550"></a>

## AudioModulation::FMixModulatorsNodeOperator::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MetaSoundNodes/MixModulatorsNode.cpp, строка 171 · function

```
void AudioModulation::FMixModulatorsNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 171–190

```
173 Если (InParams.Environment.Contains<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID))
175   Объявляет — Audio::FDeviceId PriorDeviceId = DeviceId;
176   Записывает в DeviceId значение InParams.Environment.GetValue<Audio::FDeviceId>(Metasound::Frontend::SourceInterface::Environment::DeviceID)
178   Если (PriorDeviceId != DeviceId)
181     Записывает в ModHandle1 значение Audio::FModulatorHandle{}
182     Записывает в ModHandle2 значение Audio::FModulatorHandle{}
185 Иначе
187   Вызывает UE_LOGF(LogMetaSound, Warning, "Missing audio device ID environment variable (%ls) required to properly configure node (Modulation.MixModulators)", *Metasound::Frontend::SourceInterface::Environment::DeviceID.ToString())
189 Вызывает Execute()
```

<a id="sym-593551"></a>

## UMovieSceneAudioControlBusMixSection::UMovieSceneAudioControlBusMixSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSection.cpp, строка 12 · function

```
UMovieSceneAudioControlBusMixSection::UMovieSceneAudioControlBusMixSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает BusValue.SetDefault(false)
16 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-593552"></a>

## UMovieSceneAudioControlBusMixSection::CacheChannelProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSection.cpp, строка 19 · function

```
EMovieSceneChannelProxyType UMovieSceneAudioControlBusMixSection::CacheChannelProxy()
```

AST · строки 19–37

```
22 Объявляет — FMovieSceneChannelProxyData Channels;
24 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — FMovieSceneChannelMetaData Data;
26   Вызывает Data.SetIdentifiers(TEXT("Control Bus Mix Value"), FText::FromName(MixBus == nullptr ? TEXT("Control Bus Mix Value") : MixBus->GetFName()))
28   Вызывает Channels.Add(BusValue, Data, TMovieSceneExternalValue<bool>::Make())
29   Ветка препроцессора — #else
30     Вызывает Channels.Add(BusValue)
34 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
36 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-593553"></a>

## UMovieSceneAudioControlBusMixSection::ImportEntityImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSection.cpp, строка 39 · function

```
void UMovieSceneAudioControlBusMixSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 39–57

```
41 Объявляет — using namespace UE::MovieScene;
42 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
43 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
45 Вызывает check(BuiltInComponents)
46 Вызывает check(TrackComponents)
48 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
50 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(TrackComponents->AudioControlBusMix, FMovieSceneAudioControlBusMixComponentData{ this }) .Add(BuiltInComponents->BoolChannel, &BusValue) )
```

<a id="sym-593554"></a>

## UMovieSceneAudioControlBusMixSection::SetMixBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSection.cpp, строка 59 · function

```
void UMovieSceneAudioControlBusMixSection::SetMixBus(USoundControlBusMix * NewMixBus)
```

AST · строки 59–63

```
61 Вызывает check(NewMixBus)
62 Записывает в MixBus значение NewMixBus
```

<a id="sym-593555"></a>

## UE::MovieScene::FPreAnimatedAudioControlBusMixStateTraits::CachePreAnimatedValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 37 · function

```
EPreAnimatedAudioControlBusMixStateType UE::MovieScene::FPreAnimatedAudioControlBusMixStateTraits::CachePreAnimatedValue(FObjectKey InKey)
```

AST · строки 37–40

```
39 Возвращает EPreAnimatedAudioControlBusMixStateType::EnableMixBus
```

<a id="sym-593556"></a>

## UE::MovieScene::FPreAnimatedAudioControlBusMixStateTraits::RestorePreAnimatedValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 42 · function

```
void UE::MovieScene::FPreAnimatedAudioControlBusMixStateTraits::RestorePreAnimatedValue(FObjectKey InKey,EPreAnimatedAudioControlBusMixStateType InStateType,const FRestoreStateParams & Params)
```

AST · строки 42–63

```
44 Если (USoundControlBusMix* MixBus = Cast<USoundControlBusMix>(InKey.ResolveObjectPtr()))
46   Объявляет — UWorld* World = UAudioModulationStatics::GetAudioWorld(MixBus);
48   Если (World != nullptr)
50     Выбор ветви — switch (InStateType)
52       Ветка UE::MovieScene::EPreAnimatedAudioControlBusMixStateType::EnableMixBus
53         Вызывает UAudioModulationStatics::ActivateBusMix(World, MixBus)
54         Выходит из ближайшего цикла или switch — break;
55       Ветка UE::MovieScene::EPreAnimatedAudioControlBusMixStateType::DisableMixBus
56         Вызывает UAudioModulationStatics::DeactivateBusMix(World, MixBus)
57         Выходит из ближайшего цикла или switch — break;
58       Ветка default
59         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-593557"></a>

## UE::MovieScene::FEvaluateAudioControlBusMix::FEvaluateAudioControlBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 79 · function

```
UE::MovieScene::FEvaluateAudioControlBusMix::FEvaluateAudioControlBusMix(UMovieSceneAudioControlBusMixSystem * InAudioSystem)
```

AST · строки 79–84

```
80 Инициализирует — : AudioSystem(InAudioSystem)
82 Вызывает check(AudioSystem != nullptr)
83 Записывает в InstanceRegistry значение AudioSystem->GetLinker()->GetInstanceRegistry()
```

<a id="sym-593558"></a>

## UE::MovieScene::FEvaluateAudioControlBusMix::ForEachAllocation

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 86 · function

```
void UE::MovieScene::FEvaluateAudioControlBusMix::ForEachAllocation(const FEntityAllocation * Allocation,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> RootInstanceHandles,TRead<FInstanceHandle> InstanceHandles,TRead<FMovieSceneAudioControlBusMixComponentData> AudioDatas,TRead<bool> BusValue) const
```

AST · строки 86–117

```
94 Вызывает check(Allocation != nullptr)
95 Вызывает check(EntityIDs != nullptr)
96 Вызывает check(RootInstanceHandles != nullptr)
97 Вызывает check(InstanceHandles != nullptr)
98 Вызывает check(AudioDatas != nullptr)
100 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
102 Объявляет — const int32 Num = Allocation->Num();
103 Объявляет — const bool bWantsRestoreState = Allocation->HasComponent(BuiltInComponents->Tags.RestoreState);
105 Цикл — for (int32 Index = 0; Index < Num; ++Index)
107   Объявляет — const FMovieSceneEntityID& EntityID = EntityIDs[Index];
108   Объявляет — const FRootInstanceHandle& RootInstanceHandle = RootInstanceHandles[Index];
109   Объявляет — const FInstanceHandle& InstanceHandle = InstanceHandles[Index];
111   Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
113   Объявляет — bool BusValueData = BusValue[Index];
115   Вызывает Evaluate(EntityID, AudioDatas[Index], Instance, RootInstanceHandle, BusValueData, bWantsRestoreState)
```

<a id="sym-593559"></a>

## UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 121 · function

```
void UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate(const FMovieSceneEntityID & EntityID,const FMovieSceneAudioControlBusMixComponentData & AudioData,const FSequenceInstance & Instance,const FRootInstanceHandle & RootInstanceHandle,bool BusValue,bool bWantsRestoreState) const
```

AST · строки 121–180

```
129 Объявляет — const UObject* PlaybackContext = Instance.GetSharedPlaybackState()->GetPlaybackContext();
130 Вызывает check(PlaybackContext)
131 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
132 Вызывает check(World)
134 Вызывает check(AudioData.Section)
135 Объявляет — USoundControlBusMix* MixBus = AudioData.Section->MixBus;
137 Вызывает check(MixBus)
139 Объявляет — AudioModulation::FAudioModulationManager* Manager = UAudioModulationStatics::GetModulation(World);
140 Вызывает check(Manager)
142 Объявляет — UMovieSceneAudioControlBusMixSection* BusMixSection = AudioData.Section;
143 Если (!ensureMsgf(BusMixSection, TEXT("No valid control bus mix section found in control bus track component data!")))
145   Завершает вызов без значения
147 Объявляет — FObjectKey SectionKey(BusMixSection);
148 Объявляет — const AudioControlBusMixSectionData* SectionData = AudioSystem->GetSectionData(SectionKey);
150 Объявляет — const bool IsBusMixActive = Manager->IsBusMixActive(*AudioData.Section->MixBus);
152 Если (!SectionData)
154   Вызывает AudioSystem->PreAnimatedStorage->BeginTrackingEntity(EntityID, bWantsRestoreState, RootInstanceHandle, MixBus)
156   Если (IsBusMixActive)
158     Вызывает AudioSystem->PreAnimatedStorage->CachePreAnimatedValue( FCachePreAnimatedValueParams(), MixBus, [](FObjectKey InKey) { return EPreAnimatedAudioControlBusMixStateType::EnableMixBus; })
162   Иначе
164     Вызывает AudioSystem->PreAnimatedStorage->CachePreAnimatedValue( FCachePreAnimatedValueParams(), MixBus, [](FObjectKey InKey) { return EPreAnimatedAudioControlBusMixStateType::DisableMixBus; })
169   Вызывает AudioSystem->AddSectionData(SectionKey, MixBus, IsBusMixActive)
172 Если (BusValue && !IsBusMixActive)
174   Вызывает UAudioModulationStatics::ActivateBusMix(World, MixBus)
176 Иначе
176   Если (!BusValue && IsBusMixActive)
178     Вызывает UAudioModulationStatics::DeactivateBusMix(World, MixBus)
```

<a id="sym-593560"></a>

## UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate::__anona6aa139c0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 160 · function

```
UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate::__anona6aa139c0102(FObjectKey InKey)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает EPreAnimatedAudioControlBusMixStateType::EnableMixBus
```

<a id="sym-593561"></a>

## UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate::__anona6aa139c0202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 166 · function

```
UE::MovieScene::FEvaluateAudioControlBusMix::Evaluate::__anona6aa139c0202(FObjectKey InKey)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает EPreAnimatedAudioControlBusMixStateType::DisableMixBus
```

<a id="sym-593562"></a>

## UMovieSceneAudioControlBusMixSystem::UMovieSceneAudioControlBusMixSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 186 · function

```
UMovieSceneAudioControlBusMixSystem::UMovieSceneAudioControlBusMixSystem(const FObjectInitializer & ObjInit)
```

AST · строки 186–201

```
187 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
189 Объявляет — using namespace UE::MovieScene;
191 Записывает в RelevantComponent значение FMovieSceneAudioModulationComponentTypes::Get()->AudioControlBusMix
192 Записывает в Phase значение ESystemPhase::Scheduling
194 Если (HasAnyFlags(RF_ClassDefaultObject))
196   Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
197   Вызывает check(BuiltInComponents != nullptr)
199   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoolChannel)
```

<a id="sym-593563"></a>

## UMovieSceneAudioControlBusMixSystem::OnSchedulePersistentTasks

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 203 · function

```
void UMovieSceneAudioControlBusMixSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 203–219

```
205 Объявляет — using namespace UE::MovieScene;
207 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
208 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
211 Объявляет — FTaskID EvaluateAudioTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(BuiltInComponents->InstanceHandle) .Read(TrackComponents->AudioControlBusMix) .Read(BuiltInComponents->BoolResult) // Bus Mix Toggle .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .Schedule_PerAllocation<FEvaluateAudioControlBusMix>(&Linker->EntityManager, TaskScheduler, this);
```

<a id="sym-593564"></a>

## UMovieSceneAudioControlBusMixSystem::OnRun

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 221 · function

```
void UMovieSceneAudioControlBusMixSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 221–238

```
223 Объявляет — using namespace UE::MovieScene;
225 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
226 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
228 Объявляет — FSystemTaskPrerequisites Prereqs;
230 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(BuiltInComponents->InstanceHandle) .Read(TrackComponents->AudioControlBusMix) .Read(BuiltInComponents->BoolResult) // Bus Value .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Dispatch_PerAllocation<FEvaluateAudioControlBusMix>(&Linker->EntityManager, Prereqs, &Subsequents, this)
```

<a id="sym-593565"></a>

## UMovieSceneAudioControlBusMixSystem::OnLink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 240 · function

```
void UMovieSceneAudioControlBusMixSystem::OnLink()
```

AST · строки 240–245

```
242 Объявляет — using namespace UE::MovieScene;
244 Записывает в PreAnimatedStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedAudioControlBusMixStorage>()
```

<a id="sym-593566"></a>

## UMovieSceneAudioControlBusMixSystem::OnUnlink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 247 · function

```
void UMovieSceneAudioControlBusMixSystem::OnUnlink()
```

Передаёт управление EvaluatedBusMixes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает EvaluatedBusMixes.Empty()
```

<a id="sym-593567"></a>

## UMovieSceneAudioControlBusMixSystem::GetSectionData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 252 · function

```
const AudioControlBusMixSectionData * UMovieSceneAudioControlBusMixSystem::GetSectionData(FObjectKey Key) const
```

AST · строки 252–257

```
254 Объявляет — const AudioControlBusMixSectionData* data = EvaluatedBusMixes.Find(Key);
256 Возвращает data
```

<a id="sym-593568"></a>

## UMovieSceneAudioControlBusMixSystem::AddSectionData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.cpp, строка 259 · function

```
AudioControlBusMixSectionData * UMovieSceneAudioControlBusMixSystem::AddSectionData(FObjectKey Key,TObjectPtr<USoundControlBusMix> ControlBusMix,bool bIsActive)
```

AST · строки 259–267

```
261 Объявляет — using namespace UE::MovieScene;
262 Вызывает check(ControlBusMix != nullptr)
264 Объявляет — AudioControlBusMixSectionData NewData = AudioControlBusMixSectionData(ControlBusMix, bIsActive);
266 Возвращает &EvaluatedBusMixes.Add(Key, NewData)
```

<a id="sym-593569"></a>

## UMovieSceneAudioControlBusMixSystem::UMovieSceneAudioControlBusMixSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 35 · prototype

```
UMovieSceneAudioControlBusMixSystem::UMovieSceneAudioControlBusMixSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0594.md#sym-593562)

<a id="sym-593570"></a>

## UMovieSceneAudioControlBusMixSystem::OnSchedulePersistentTasks

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 37 · prototype

```
void UMovieSceneAudioControlBusMixSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0594.md#sym-593563)

<a id="sym-593571"></a>

## UMovieSceneAudioControlBusMixSystem::OnRun

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 38 · prototype

```
void UMovieSceneAudioControlBusMixSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0594.md#sym-593564)

<a id="sym-593572"></a>

## UMovieSceneAudioControlBusMixSystem::OnLink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 40 · prototype

```
void UMovieSceneAudioControlBusMixSystem::OnLink()
```

[Разбор связанной реализации](symbols-0594.md#sym-593565)

<a id="sym-593573"></a>

## UMovieSceneAudioControlBusMixSystem::OnUnlink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 41 · prototype

```
void UMovieSceneAudioControlBusMixSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-0594.md#sym-593566)

<a id="sym-593574"></a>

## UMovieSceneAudioControlBusMixSystem::GetSectionData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 43 · prototype

```
const AudioControlBusMixSectionData * UMovieSceneAudioControlBusMixSystem::GetSectionData(FObjectKey Key) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593567)

<a id="sym-593575"></a>

## UMovieSceneAudioControlBusMixSystem::AddSectionData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixSystem.h, строка 44 · prototype

```
AudioControlBusMixSectionData * UMovieSceneAudioControlBusMixSystem::AddSectionData(FObjectKey Key,TObjectPtr<USoundControlBusMix> ControlBusMix,bool bIsActive)
```

[Разбор связанной реализации](symbols-0594.md#sym-593568)

<a id="sym-593576"></a>

## UMovieSceneAudioControlBusMixTrack::UMovieSceneAudioControlBusMixTrack

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 11 · function

```
UMovieSceneAudioControlBusMixTrack::UMovieSceneAudioControlBusMixTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-593577"></a>

## UMovieSceneAudioControlBusMixTrack::AddNewControlBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneAudioControlBusMixTrack::AddNewControlBusMix(USoundControlBusMix * BusMix)
```

AST · строки 16–33

```
18 Вызывает check(BusMix)
21 Объявляет — UMovieSceneAudioControlBusMixSection* NewSection = Cast<UMovieSceneAudioControlBusMixSection>(CreateNewSection());
23 Вызывает NewSection->SetMixBus(BusMix)
25 Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
26 Вызывает MixSections.Add(NewSection)
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Вызывает SetTrackRowDisplayName(FText::FromName(BusMix->GetFName()), NewSection->GetRowIndex())
32 Возвращает NewSection
```

<a id="sym-593578"></a>

## UMovieSceneAudioControlBusMixTrack::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 35 · function

```
bool UMovieSceneAudioControlBusMixTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 35–38

```
37 Возвращает SectionClass == UMovieSceneAudioControlBusMixSection::StaticClass()
```

<a id="sym-593579"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveAllAnimationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 40 · function

```
void UMovieSceneAudioControlBusMixTrack::RemoveAllAnimationData()
```

Передаёт управление MixSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает MixSections.Empty()
```

<a id="sym-593580"></a>

## UMovieSceneAudioControlBusMixTrack::HasSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 45 · function

```
bool UMovieSceneAudioControlBusMixTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат MixSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MixSections.Contains(&Section)
```

<a id="sym-593581"></a>

## UMovieSceneAudioControlBusMixTrack::AddSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 50 · function

```
void UMovieSceneAudioControlBusMixTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление MixSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает MixSections.Add(&Section)
```

<a id="sym-593582"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 55 · function

```
void UMovieSceneAudioControlBusMixTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление MixSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает MixSections.Remove(&Section)
```

<a id="sym-593583"></a>

## UMovieSceneAudioControlBusMixTrack::RemoveSectionAt

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 60 · function

```
void UMovieSceneAudioControlBusMixTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 60–66

```
62 Если (SectionIndex >= 0 && SectionIndex < MixSections.Num())
64   Вызывает MixSections.RemoveAt(SectionIndex)
```

<a id="sym-593584"></a>

## UMovieSceneAudioControlBusMixTrack::IsEmpty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 68 · function

```
bool UMovieSceneAudioControlBusMixTrack::IsEmpty() const
```

Возвращает результат MixSections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает MixSections.IsEmpty()
```

<a id="sym-593585"></a>

## UMovieSceneAudioControlBusMixTrack::GetAllSections

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 73 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioControlBusMixTrack::GetAllSections() const
```

Границы Ctags · строки 73–76

```
75 Возвращает MixSections
```

<a id="sym-593586"></a>

## UMovieSceneAudioControlBusMixTrack::SupportsMultipleRows

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 78 · function

```
bool UMovieSceneAudioControlBusMixTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-593587"></a>

## UMovieSceneAudioControlBusMixTrack::CreateNewSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 83 · function

```
UMovieSceneSection * UMovieSceneAudioControlBusMixTrack::CreateNewSection()
```

AST · строки 83–86

```
85 Возвращает NewObject<UMovieSceneAudioControlBusMixSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-593588"></a>

## UMovieSceneAudioControlBusMixTrack::GetCompatibleUserDecorationsImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 88 · function

```
void UMovieSceneAudioControlBusMixTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

AST · строки 88–91

```
90 Вызывает OutClasses.Add(UMovieSceneSectionAnchorsDecoration::StaticClass())
```

<a id="sym-593589"></a>

## UMovieSceneAudioControlBusMixTrack::GetDefaultDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 94 · function

```
FText UMovieSceneAudioControlBusMixTrack::GetDefaultDisplayName() const
```

AST · строки 94–102

```
96 Если (MixSections.Num() > 0)
98   Возвращает FText::FromString(Cast<UMovieSceneAudioControlBusMixSection>(MixSections[0])->MixBus->GetName())
101 Возвращает NSLOCTEXT("MovieSceneAudioControlBusMixTrack", "DefaultTrackName", "Control Bus Mix")
```

<a id="sym-593590"></a>

## UMovieSceneAudioControlBusMixTrack::PostLoad

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusMixTrack.cpp, строка 104 · function

```
void UMovieSceneAudioControlBusMixTrack::PostLoad()
```

AST · строки 104–113

```
106 Если (MixSections.Num() > 0 && GetDisplayName().EqualTo(FText::FromString(Cast<UMovieSceneAudioControlBusMixSection>(MixSections[0])->MixBus->GetName())))
108   Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
109   Вызывает UE_LOGF(LogMovieScene, Display, "Control Bus Mix Track: Removing display name %ls from %ls because it matches default asset name and will not update automatically with asset changes", *MixSections[0]->GetName(), *GetNameSafe(Sequence))
110   Вызывает SetDisplayName(FText::GetEmpty())
112 Вызывает Super::PostLoad()
```

<a id="sym-593591"></a>

## UMovieSceneAudioControlBusSection::UMovieSceneAudioControlBusSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSection.cpp, строка 14 · function

```
UMovieSceneAudioControlBusSection::UMovieSceneAudioControlBusSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Вызывает BusValue.SetDefault(1.f)
18 Записывает в ControlBus значение nullptr
20 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-593592"></a>

## UMovieSceneAudioControlBusSection::CacheChannelProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSection.cpp, строка 23 · function

```
EMovieSceneChannelProxyType UMovieSceneAudioControlBusSection::CacheChannelProxy()
```

AST · строки 23–58

```
26 Объявляет — FMovieSceneChannelProxyData Channels;
27 Вызывает check(ControlBus != nullptr)
29 Ветка препроцессора — #if WITH_EDITOR
30   Объявляет — FMovieSceneChannelMetaData Data;
31   Вызывает Data.SetIdentifiers(TEXT("Control Value"), FText::FromName(ControlBus == nullptr ? TEXT("Control Bus") : ControlBus->GetFName()))
33   Объявляет — float MinValue = 0.0f;
34   Объявляет — float MaxValue = 1.0f;
36   Если (ControlBus->Parameter)
38     Записывает в MinValue значение ControlBus->Parameter->GetUnitMin()
39     Записывает в MaxValue значение ControlBus->Parameter->GetUnitMax()
41   Иначе
43     Вызывает UE_LOG(LogMovieScene, Warning, TEXT("The control bus for section %s does not have a parameter."), *GetFName().ToString())
46   Вызывает Data.PropertyMetaData.Add(TEXT("ClampMin"), FString::SanitizeFloat(MinValue))
47   Вызывает Data.PropertyMetaData.Add(TEXT("ClampMax"), FString::SanitizeFloat(MaxValue))
49   Вызывает Channels.Add(BusValue, Data, TMovieSceneExternalValue<float>::Make())
50   Ветка препроцессора — #else
51     Вызывает Channels.Add(BusValue)
55 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
57 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-593593"></a>

## UMovieSceneAudioControlBusSection::ImportEntityImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSection.cpp, строка 60 · function

```
void UMovieSceneAudioControlBusSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 60–80

```
62 Объявляет — using namespace UE::MovieScene;
64 Вызывает check(OutImportedEntity)
65 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
66 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
68 Вызывает check(BuiltInComponents)
69 Вызывает check(TrackComponents)
71 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
73 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(TrackComponents->AudioControlBus, FMovieSceneAudioControlBusComponentData{ this }) .Add(BuiltInComponents->FloatChannel[0], &BusValue) // Float channels have 9 slots to store and send data, so since we have 1 float channel we send data through the initial float channel )
```

<a id="sym-593594"></a>

## UMovieSceneAudioControlBusSection::SetBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSection.cpp, строка 82 · function

```
void UMovieSceneAudioControlBusSection::SetBus(USoundControlBus * NewBus)
```

AST · строки 82–97

```
84 Вызывает check(NewBus)
85 Записывает в ControlBus значение NewBus
89 Если (NewBus->Parameter)
91   Вызывает BusValue.SetDefault(NewBus->Parameter->GetUnitMin())
93 Иначе
95   Вызывает BusValue.SetDefault(0)
```

<a id="sym-593595"></a>

## UE::MovieScene::FEvaluateAudioControlBus::FEvaluateAudioControlBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 32 · function

```
UE::MovieScene::FEvaluateAudioControlBus::FEvaluateAudioControlBus(UMovieSceneAudioControlBusSystem * InAudioSystem)
```

AST · строки 32–37

```
33 Инициализирует — : AudioSystem(InAudioSystem)
35 Вызывает check(AudioSystem != nullptr)
36 Записывает в InstanceRegistry значение AudioSystem->GetLinker()->GetInstanceRegistry()
```

<a id="sym-593596"></a>

## UE::MovieScene::FEvaluateAudioControlBus::ForEachAllocation

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 39 · function

```
void UE::MovieScene::FEvaluateAudioControlBus::ForEachAllocation(const FEntityAllocation * Allocation,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> RootInstanceHandles,TRead<FInstanceHandle> InstanceHandles,TRead<FMovieSceneAudioControlBusComponentData> AudioDatas,TRead<double> BusValue) const
```

AST · строки 39–67

```
47 Вызывает check(Allocation != nullptr)
48 Вызывает check(EntityIDs != nullptr)
49 Вызывает check(RootInstanceHandles != nullptr)
50 Вызывает check(InstanceHandles != nullptr)
51 Вызывает check(AudioDatas != nullptr)
53 Объявляет — const int32 Num = Allocation->Num();
55 Цикл — for (int32 Index = 0; Index < Num; ++Index)
57   Объявляет — const FMovieSceneEntityID& EntityID = EntityIDs[Index];
58   Объявляет — const FRootInstanceHandle& RootInstanceHandle = RootInstanceHandles[Index];
59   Объявляет — const FInstanceHandle& InstanceHandle = InstanceHandles[Index];
61   Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
63   Объявляет — double BusValueData = BusValue[Index];
65   Вызывает Evaluate(EntityID, AudioDatas[Index], Instance, RootInstanceHandle, BusValueData)
```

<a id="sym-593597"></a>

## UE::MovieScene::FEvaluateAudioControlBus::Evaluate

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 71 · function

```
void UE::MovieScene::FEvaluateAudioControlBus::Evaluate(const FMovieSceneEntityID & EntityID,const FMovieSceneAudioControlBusComponentData & AudioData,const FSequenceInstance & Instance,const FRootInstanceHandle & RootInstanceHandle,double BusValue) const
```

AST · строки 71–147

```
78 Объявляет — UMovieSceneAudioControlBusSection* AudioSection = AudioData.Section;
79 Если (!ensureMsgf(AudioSection, TEXT("No valid control bus section found in control bus track component data!")))
81   Завершает вызов без значения
84 Объявляет — FInstanceHandle InstanceHandle(Instance.GetInstanceHandle());
85 Объявляет — FObjectKey SectionKey(AudioSection);
88 Объявляет — const FAudioControlBusSectionData* EvaluationData = AudioSystem->GetAudioControlBusComponentEvaluationData(AudioSection);
90 Если (AudioData.Section->ControlBus == nullptr)
92   Завершает вызов без значения
95 Объявляет — FString MixBusID = FString::Printf(TEXT("%s_%d"), *AudioData.Section->ControlBus.GetFName().ToString(), Instance.GetSequenceID().GetInternalValue());
97 Объявляет — const UObject* PlaybackContext = Instance.GetSharedPlaybackState()->GetPlaybackContext();
98 Вызывает check(PlaybackContext)
99 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
100 Вызывает check(World)
102 Если (!UAudioModulationStatics::GetAudioWorld(World))
104   Завершает вызов без значения
107 Объявляет — USoundControlBus* Bus = CastChecked<USoundControlBus>(AudioData.Section->ControlBus);
111 Объявляет — const double NormalisedValue = Bus->Parameter ? Bus->Parameter->ConvertUnitToNormalized(BusValue) : BusValue;
114 Если (!EvaluationData || !EvaluationData->ControlBusMix->IsValidLowLevel() || EvaluationData->ControlBusMix == nullptr)
116   Если (EvaluationData)
118     Вызывает UAudioModulationStatics::DeactivateBusMixByID(World, EvaluationData->BusMixID)
120     Вызывает AudioSystem->RemoveAudioControlBusComponentEvaluationData(AudioSection)
123   Если (USoundControlBusMix* NewMix = UAudioModulationStatics::CreateBusMixFromValue(World, Bus->GetFName(), {Bus}, NormalisedValue))
125     Записывает в EvaluationData значение AudioSystem->AddAudioControlBusComponentEvaluationData(InstanceHandle, AudioSection, Bus, NewMix)
129 Вызывает ensure(EvaluationData)
131 Если (EvaluationData != nullptr)
133   Если (!UAudioModulationStatics::IsControlBusMixActive(World, EvaluationData->ControlBusMix.Get()))
135     Вызывает UAudioModulationStatics::ActivateBusMix(World, EvaluationData->ControlBusMix.Get())
138   Вызывает UAudioModulationStatics::UpdateMixByFilter(World, EvaluationData->ControlBusMix.Get(), Bus->Address, nullptr, Bus->Parameter, NormalisedValue, -1)
142 Если (Instance.GetContext().GetStatus() == EMovieScenePlayerStatus::Stopped)
145   Вызывает AudioSystem->ClearBusMixes()
```

<a id="sym-593598"></a>

## UMovieSceneAudioControlBusSystem::UMovieSceneAudioControlBusSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 151 · function

```
UMovieSceneAudioControlBusSystem::UMovieSceneAudioControlBusSystem(const FObjectInitializer & ObjInit)
```

AST · строки 151–169

```
152 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
154 Объявляет — using namespace UE::MovieScene;
156 Записывает в RelevantComponent значение FMovieSceneAudioModulationComponentTypes::Get()->AudioControlBus
157 Записывает в Phase значение ESystemPhase::Scheduling
159 Если (HasAnyFlags(RF_ClassDefaultObject))
161   Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
162   Объявляет — constexpr int FloatChannelCount = 9;
164   Цикл — for (int32 Index = 0; Index < FloatChannelCount; ++Index)
166     Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->DoubleResult[Index])
```

<a id="sym-593599"></a>

## UMovieSceneAudioControlBusSystem::OnSchedulePersistentTasks

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 171 · function

```
void UMovieSceneAudioControlBusSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 171–187

```
173 Объявляет — using namespace UE::MovieScene;
175 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
176 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
179 Объявляет — FTaskID EvaluateAudioTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(BuiltInComponents->InstanceHandle) .Read(TrackComponents->AudioControlBus) .Read(BuiltInComponents->DoubleResult[0]) // Bus Value .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .Schedule_PerAllocation<FEvaluateAudioControlBus>(&Linker->EntityManager, TaskScheduler, this);
```

<a id="sym-593600"></a>

## UMovieSceneAudioControlBusSystem::OnRun

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 189 · function

```
void UMovieSceneAudioControlBusSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 189–207

```
191 Объявляет — using namespace UE::MovieScene;
193 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
194 Объявляет — const FMovieSceneAudioModulationComponentTypes* TrackComponents = FMovieSceneAudioModulationComponentTypes::Get();
196 Объявляет — FSystemTaskPrerequisites Prereqs;
199 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(BuiltInComponents->InstanceHandle) .Read(TrackComponents->AudioControlBus) .Read(BuiltInComponents->DoubleResult[0]) // Bus Value .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Dispatch_PerAllocation<FEvaluateAudioControlBus>(&Linker->EntityManager, Prereqs, &Subsequents, this)
```

<a id="sym-593601"></a>

## UMovieSceneAudioControlBusSystem::OnLink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 209 · function

```
void UMovieSceneAudioControlBusSystem::OnLink()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-593602"></a>

## UMovieSceneAudioControlBusSystem::OnUnlink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 213 · function

```
void UMovieSceneAudioControlBusSystem::OnUnlink()
```

Передаёт управление ClearBusMixes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает ClearBusMixes()
```

<a id="sym-593603"></a>

## UMovieSceneAudioControlBusSystem::ClearBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 218 · function

```
void UMovieSceneAudioControlBusSystem::ClearBusMixes()
```

AST · строки 218–232

```
220 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
222   Если (FAudioDevice* AudioDevice = DeviceManager->GetAudioDeviceFromWorldContext(GetWorld()))
224     Перебор — for (const TPair<FObjectKey, FAudioControlBusSectionData> Modulator : ModulatorsByObjectKey)
226       Вызывает UAudioModulationStatics::DeactivateBusMix(GetWorld(), Modulator.Value.ControlBusMix.Get())
231 Вызывает ModulatorsByObjectKey.Reset()
```

<a id="sym-593604"></a>

## UMovieSceneAudioControlBusSystem::GetAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 234 · function

```
const FAudioControlBusSectionData * UMovieSceneAudioControlBusSystem::GetAudioControlBusComponentEvaluationData(const TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey) const
```

AST · строки 234–239

```
236 Объявляет — const FAudioControlBusSectionData* data = ModulatorsByObjectKey.Find(SectionKey);
238 Возвращает data
```

<a id="sym-593605"></a>

## UMovieSceneAudioControlBusSystem::AddAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 241 · function

```
FAudioControlBusSectionData * UMovieSceneAudioControlBusSystem::AddAudioControlBusComponentEvaluationData(FInstanceHandle InstanceHandle,TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey,USoundModulatorBase * SectionData,USoundControlBusMix * Mix)
```

AST · строки 241–251

```
243 Объявляет — using namespace UE::MovieScene;
244 Вызывает check(SectionData != nullptr)
246 Объявляет — FAudioControlBusSectionData NewData = FAudioControlBusSectionData(Mix, Mix->GetUniqueID());
248 Объявляет — FAudioControlBusSectionData* Result = &ModulatorsByObjectKey.Add(SectionKey, NewData);
250 Возвращает Result
```

<a id="sym-593606"></a>

## UMovieSceneAudioControlBusSystem::RemoveAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.cpp, строка 253 · function

```
void UMovieSceneAudioControlBusSystem::RemoveAudioControlBusComponentEvaluationData(TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey)
```

Передаёт управление ModulatorsByObjectKey.Remove с аргументами SectionKey. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает ModulatorsByObjectKey.Remove(SectionKey)
```

<a id="sym-593607"></a>

## UMovieSceneAudioControlBusSystem::UMovieSceneAudioControlBusSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 36 · prototype

```
UMovieSceneAudioControlBusSystem::UMovieSceneAudioControlBusSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0594.md#sym-593598)

<a id="sym-593608"></a>

## UMovieSceneAudioControlBusSystem::OnSchedulePersistentTasks

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 38 · prototype

```
void UMovieSceneAudioControlBusSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0594.md#sym-593599)

<a id="sym-593609"></a>

## UMovieSceneAudioControlBusSystem::OnRun

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 39 · prototype

```
void UMovieSceneAudioControlBusSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0594.md#sym-593600)

<a id="sym-593610"></a>

## UMovieSceneAudioControlBusSystem::OnLink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 41 · prototype

```
void UMovieSceneAudioControlBusSystem::OnLink()
```

[Разбор связанной реализации](symbols-0594.md#sym-593601)

<a id="sym-593611"></a>

## UMovieSceneAudioControlBusSystem::OnUnlink

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 42 · prototype

```
void UMovieSceneAudioControlBusSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-0594.md#sym-593602)

<a id="sym-593612"></a>

## UMovieSceneAudioControlBusSystem::ClearBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 44 · prototype

```
void UMovieSceneAudioControlBusSystem::ClearBusMixes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593603)

<a id="sym-593613"></a>

## UMovieSceneAudioControlBusSystem::GetAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 46 · prototype

```
const FAudioControlBusSectionData * UMovieSceneAudioControlBusSystem::GetAudioControlBusComponentEvaluationData(const TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593604)

<a id="sym-593614"></a>

## UMovieSceneAudioControlBusSystem::AddAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 47 · prototype

```
FAudioControlBusSectionData * UMovieSceneAudioControlBusSystem::AddAudioControlBusComponentEvaluationData(FInstanceHandle InstanceHandle,TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey,USoundModulatorBase * SectionData,USoundControlBusMix * Mix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593605)

<a id="sym-593615"></a>

## UMovieSceneAudioControlBusSystem::RemoveAudioControlBusComponentEvaluationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusSystem.h, строка 48 · prototype

```
void UMovieSceneAudioControlBusSystem::RemoveAudioControlBusComponentEvaluationData(TObjectPtr<UMovieSceneAudioControlBusSection> SectionKey)
```

[Разбор связанной реализации](symbols-0594.md#sym-593606)

<a id="sym-593616"></a>

## UMovieSceneAudioControlBusTrack::UMovieSceneAudioControlBusTrack

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 11 · function

```
UMovieSceneAudioControlBusTrack::UMovieSceneAudioControlBusTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-593617"></a>

## UMovieSceneAudioControlBusTrack::AddNewControlBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneAudioControlBusTrack::AddNewControlBus(USoundControlBus * Bus)
```

AST · строки 16–33

```
18 Вызывает check(Bus)
21 Объявляет — UMovieSceneAudioControlBusSection* NewSection = Cast<UMovieSceneAudioControlBusSection>(CreateNewSection());
23 Вызывает NewSection->SetBus(Bus)
25 Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
26 Вызывает AudioSections.Add(NewSection)
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Вызывает SetTrackRowDisplayName(FText::FromName(Bus->GetFName()), NewSection->GetRowIndex())
32 Возвращает NewSection
```

<a id="sym-593618"></a>

## UMovieSceneAudioControlBusTrack::SupportsType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 35 · function

```
bool UMovieSceneAudioControlBusTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 35–38

```
37 Возвращает SectionClass == UMovieSceneAudioControlBusSection::StaticClass()
```

<a id="sym-593619"></a>

## UMovieSceneAudioControlBusTrack::RemoveAllAnimationData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 40 · function

```
void UMovieSceneAudioControlBusTrack::RemoveAllAnimationData()
```

Передаёт управление AudioSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает AudioSections.Empty()
```

<a id="sym-593620"></a>

## UMovieSceneAudioControlBusTrack::HasSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 45 · function

```
bool UMovieSceneAudioControlBusTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AudioSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает AudioSections.Contains(&Section)
```

<a id="sym-593621"></a>

## UMovieSceneAudioControlBusTrack::AddSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 50 · function

```
void UMovieSceneAudioControlBusTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AudioSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает AudioSections.Add(&Section)
```

<a id="sym-593622"></a>

## UMovieSceneAudioControlBusTrack::RemoveSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 55 · function

```
void UMovieSceneAudioControlBusTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AudioSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает AudioSections.Remove(&Section)
```

<a id="sym-593623"></a>

## UMovieSceneAudioControlBusTrack::RemoveSectionAt

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 60 · function

```
void UMovieSceneAudioControlBusTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AudioSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает AudioSections.RemoveAt(SectionIndex)
```

<a id="sym-593624"></a>

## UMovieSceneAudioControlBusTrack::IsEmpty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 65 · function

```
bool UMovieSceneAudioControlBusTrack::IsEmpty() const
```

Возвращает результат AudioSections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает AudioSections.IsEmpty()
```

<a id="sym-593625"></a>

## UMovieSceneAudioControlBusTrack::GetAllSections

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 70 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioControlBusTrack::GetAllSections() const
```

Границы Ctags · строки 70–73

```
72 Возвращает AudioSections
```

<a id="sym-593626"></a>

## UMovieSceneAudioControlBusTrack::SupportsMultipleRows

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 75 · function

```
bool UMovieSceneAudioControlBusTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-593627"></a>

## UMovieSceneAudioControlBusTrack::CreateNewSection

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 80 · function

```
UMovieSceneSection * UMovieSceneAudioControlBusTrack::CreateNewSection()
```

AST · строки 80–83

```
82 Возвращает NewObject<UMovieSceneAudioControlBusSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-593628"></a>

## UMovieSceneAudioControlBusTrack::GetCompatibleUserDecorationsImpl

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 85 · function

```
void UMovieSceneAudioControlBusTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

AST · строки 85–88

```
87 Вызывает OutClasses.Add(UMovieSceneSectionAnchorsDecoration::StaticClass())
```

<a id="sym-593629"></a>

## UMovieSceneAudioControlBusTrack::GetDefaultDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 91 · function

```
FText UMovieSceneAudioControlBusTrack::GetDefaultDisplayName() const
```

AST · строки 91–108

```
93 Вызывает ensure(AudioSections.Num() > 0)
95 Если (AudioSections.Num() > 0)
97   Объявляет — const UMovieSceneAudioControlBusSection* Section = Cast<UMovieSceneAudioControlBusSection>(AudioSections[0]);
99   Вызывает check(Section)
101   Если (Section->ControlBus)
103     Возвращает FText::FromString(Section->ControlBus->GetName())
107 Возвращает NSLOCTEXT("MovieSceneAudioControlBusTrack","DefaultTrackName", "Control Bus")
```

<a id="sym-593630"></a>

## UMovieSceneAudioControlBusTrack::PostLoad

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioControlBusTrack.cpp, строка 110 · function

```
void UMovieSceneAudioControlBusTrack::PostLoad()
```

AST · строки 110–128

```
112 Вызывает ensure(AudioSections.Num() > 0)
114 Если (AudioSections.Num() > 0)
116   Объявляет — const UMovieSceneAudioControlBusSection* Section = Cast<UMovieSceneAudioControlBusSection>(AudioSections[0]);
118   Вызывает check(Section)
120   Если (Section->ControlBus && GetDisplayName().EqualTo(FText::FromString(Section->ControlBus->GetName())))
122     Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
123     Вызывает UE_LOGF(LogMovieScene, Display, "Control Bus Track: Removing display name %ls from %ls because it matches default asset name and will not update automatically with asset changes", *AudioSections[0]->GetName(), *GetNameSafe(Sequence))
124     Вызывает SetDisplayName(FText::GetEmpty())
127 Вызывает Super::PostLoad()
```

<a id="sym-593631"></a>

## FMovieSceneAudioModulationComponentTypes::FMovieSceneAudioModulationComponentTypes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioModulationComponentTypes.cpp, строка 13 · function

```
FMovieSceneAudioModulationComponentTypes::FMovieSceneAudioModulationComponentTypes()
```

AST · строки 13–21

```
15 Объявляет — using namespace UE::MovieScene;
17 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
19 Вызывает ComponentRegistry->NewComponentType(&AudioControlBus, TEXT("Audio Control Bus"), EComponentTypeFlags::CopyToChildren)
20 Вызывает ComponentRegistry->NewComponentType(&AudioControlBusMix, TEXT("Audio Control Bus Mix"), EComponentTypeFlags::CopyToChildren)
```

<a id="sym-593632"></a>

## FMovieSceneAudioModulationComponentTypes::~FMovieSceneAudioModulationComponentTypes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioModulationComponentTypes.cpp, строка 23 · function

```
FMovieSceneAudioModulationComponentTypes::~FMovieSceneAudioModulationComponentTypes()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-593633"></a>

## FMovieSceneAudioModulationComponentTypes::Get

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioModulationComponentTypes.cpp, строка 27 · function

```
FMovieSceneAudioModulationComponentTypes * FMovieSceneAudioModulationComponentTypes::Get()
```

AST · строки 27–35

```
29 Если (!GMovieSceneAudioModulationComponentTypes.IsValid())
31   Вызывает check(!GMovieSceneAudioModulationComponentTypesDestroyed)
32   Вызывает GMovieSceneAudioModulationComponentTypes.Reset(new FMovieSceneAudioModulationComponentTypes)
34 Возвращает GMovieSceneAudioModulationComponentTypes.Get()
```

<a id="sym-593634"></a>

## FMovieSceneAudioModulationComponentTypes::Destroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/MovieSceneAudioModulationComponentTypes.cpp, строка 37 · function

```
void FMovieSceneAudioModulationComponentTypes::Destroy()
```

AST · строки 37–41

```
39 Вызывает GMovieSceneAudioModulationComponentTypes.Reset()
40 Записывает в GMovieSceneAudioModulationComponentTypesDestroyed значение true
```

<a id="sym-593635"></a>

## USoundControlBus::USoundControlBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 19 · function

```
USoundControlBus::USoundControlBus(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–27

```
20 Инициализирует — : Super(ObjectInitializer) , bBypass(false) #if WITH_EDITORONLY_DATA , bOverrideAddress(false) #endif // WITH_EDITORONLY_DATA , Parameter(nullptr)
26 Пустое тело функции.
```

<a id="sym-593636"></a>

## USoundControlBus::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 29 · function

```
TUniquePtr<Audio::IModulatorSettings> USoundControlBus::CreateProxySettings() const
```

AST · строки 29–32

```
31 Возвращает TUniquePtr<Audio::IModulatorSettings>(new AudioModulation::FControlBusSettings(*this))
```

<a id="sym-593637"></a>

## USoundControlBus::PostDuplicate

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 35 · function

```
void USoundControlBus::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 35–43

```
37 Если (!bOverrideAddress)
39   Записывает в Address значение GetName()
42 Вызывает Super::PostDuplicate(DuplicateMode)
```

<a id="sym-593638"></a>

## USoundControlBus::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 45 · function

```
void USoundControlBus::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 45–87

```
47 Если (FProperty* Property = InPropertyChangedEvent.Property)
49   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(USoundControlBus, bOverrideAddress) && !bOverrideAddress)
51     Записывает в Address значение GetName()
54   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(USoundControlBus, Parameter))
56     Цикл — for (TObjectIterator<USoundControlBusMix> Iter; Iter; ++Iter)
58       Если (USoundControlBusMix* Mix = *Iter)
60         Перебор — for (FSoundControlBusMixStage& Stage : Mix->MixStages)
62           Если (Stage.Bus == this)
64             Объявляет — float UnitValue = Stage.Value.TargetValue;
65             Если (Parameter)
67               Записывает в UnitValue значение Parameter->ConvertNormalizedToUnit(Stage.Value.TargetValue)
70             Если (!FMath::IsNearlyEqual(Stage.Value.TargetUnitValue, UnitValue, KINDA_SMALL_NUMBER))
72               Записывает в Stage.Value.TargetUnitValue значение UnitValue
80   Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModSystem) { OutModSystem.UpdateModulator(*this); })
86 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-593639"></a>

## USoundControlBus::PostEditChangeProperty::__anon4a71c5920102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 81 · function

```
USoundControlBus::PostEditChangeProperty::__anon4a71c5920102(AudioModulation::FAudioModulationManager& OutModSystem)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Вызывает OutModSystem.UpdateModulator(*this)
```

<a id="sym-593640"></a>

## USoundControlBus::PostInitProperties

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 89 · function

```
void USoundControlBus::PostInitProperties()
```

AST · строки 89–97

```
91 Если (!bOverrideAddress)
93   Записывает в Address значение GetName()
96 Вызывает Super::PostInitProperties()
```

<a id="sym-593641"></a>

## USoundControlBus::PostRename

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 99 · function

```
void USoundControlBus::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 99–105

```
101 Если (!bOverrideAddress)
103   Записывает в Address значение GetName()
```

<a id="sym-593642"></a>

## USoundControlBus::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 108 · function

```
void USoundControlBus::BeginDestroy()
```

AST с фрагментами · строки 108–131

```
110 Объявляет — using namespace AudioModulation;
112 Если (UWorld* World = GetWorld())
114   Объявляет — FAudioDeviceHandle AudioDevice = World->GetAudioDevice();
115   Если (AudioDevice.IsValid())
117     Вызывает check(AudioDevice->IsModulationPluginEnabled())
118     Если (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get())
120       Объявляет — FAudioModulationManager* Modulation = static_cast<FAudioModulationManager*>(ModulationInterface);
121       Вызывает check(Modulation)
122       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Modulation->DeactivateBus(*this);
124       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
130 Вызывает Super::BeginDestroy()
```

<a id="sym-593643"></a>

## USoundControlBus::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 133 · function

```
const Audio::FModulationMixFunction USoundControlBus::GetMixFunction() const
```

AST · строки 133–141

```
135 Если (Parameter)
137   Возвращает Parameter->GetMixFunction()
140 Возвращает Audio::FModulationParameter::GetDefaultMixFunction()
```

<a id="sym-593644"></a>

## USoundControlBus::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 143 · function

```
TSharedPtr<Audio::IProxyData> USoundControlBus::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 143–147

```
145 Объявляет — using namespace AudioModulation;
146 Возвращает MakeShared<FSoundModulatorAssetProxy>(*this)
```

<a id="sym-593645"></a>

## USoundControlBus::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBus.cpp, строка 149 · function

```
const Audio::FModulationParameter & USoundControlBus::GetOutputParameter() const
```

Границы Ctags · строки 149–156

```
151 Ветка препроцессора — #if !UE_BUILD_SHIPPING
152   Возвращает AudioModulation::GetOrRegisterParameter(Parameter, GetName(), GetClass()->GetName())
153   Ветка препроцессора — #else
154     Возвращает AudioModulation::GetOrRegisterParameter(Parameter, FString(), FString())
```

<a id="sym-593646"></a>

## FSoundControlBusMixStage::FSoundControlBusMixStage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 23 · function

```
FSoundControlBusMixStage::FSoundControlBusMixStage()
```

AST · строки 23–26

```
24 Инициализирует — : Bus(nullptr)
25 Пустое тело функции.
```

<a id="sym-593647"></a>

## FSoundControlBusMixStage::FSoundControlBusMixStage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 28 · function

```
FSoundControlBusMixStage::FSoundControlBusMixStage(USoundControlBus * InBus,const float TargetValue)
```

AST · строки 28–32

```
29 Инициализирует — : Bus(InBus)
31 Записывает в Value.TargetValue значение TargetValue
```

<a id="sym-593648"></a>

## USoundControlBusMix::USoundControlBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 34 · function

```
USoundControlBusMix::USoundControlBusMix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–37

```
35 Инициализирует — : Super(ObjectInitializer)
36 Пустое тело функции.
```

<a id="sym-593649"></a>

## USoundControlBusMix::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 39 · function

```
void USoundControlBusMix::BeginDestroy()
```

AST · строки 39–61

```
41 Объявляет — using namespace AudioModulation;
43 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
45   Вызывает DeviceManager->IterateOverAllDevices([this](::Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice) { if (AudioDevice->IsModulationPluginEnabled()) { if (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get()) { FAudioModulationManager* Modulation = static_cast<FAudioModulationManager*>(ModulationInterface); check(Modulation); Modulation->DeactivateBusMix(*this); } } })
60 Вызывает Super::BeginDestroy()
```

<a id="sym-593650"></a>

## USoundControlBusMix::BeginDestroy::__anoncde24a800102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 46 · function

```
USoundControlBusMix::BeginDestroy::__anoncde24a800102(::Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 46–56

```
45 Захват лямбды — [this]
47 Если (AudioDevice->IsModulationPluginEnabled())
49   Если (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get())
51     Объявляет — FAudioModulationManager* Modulation = static_cast<FAudioModulationManager*>(ModulationInterface);
52     Вызывает check(Modulation)
53     Вызывает Modulation->DeactivateBusMix(*this)
```

<a id="sym-593651"></a>

## USoundControlBusMix::ActivateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 63 · function

```
void USoundControlBusMix::ActivateMix()
```

AST · строки 63–69

```
65 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.ActivateBusMix(*this); })
```

<a id="sym-593652"></a>

## USoundControlBusMix::ActivateMix::__anoncde24a800202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 66 · function

```
USoundControlBusMix::ActivateMix::__anoncde24a800202(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Вызывает OutModulation.ActivateBusMix(*this)
```

<a id="sym-593653"></a>

## USoundControlBusMix::DeactivateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 71 · function

```
void USoundControlBusMix::DeactivateMix()
```

AST · строки 71–77

```
73 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.DeactivateBusMix(*this); })
```

<a id="sym-593654"></a>

## USoundControlBusMix::DeactivateMix::__anoncde24a800302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 74 · function

```
USoundControlBusMix::DeactivateMix::__anoncde24a800302(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Вызывает OutModulation.DeactivateBusMix(*this)
```

<a id="sym-593655"></a>

## USoundControlBusMix::DeactivateAllMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 79 · function

```
void USoundControlBusMix::DeactivateAllMixes()
```

AST · строки 79–85

```
81 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.DeactivateAllBusMixes(); })
```

<a id="sym-593656"></a>

## USoundControlBusMix::DeactivateAllMixes::__anoncde24a800402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 82 · function

```
USoundControlBusMix::DeactivateAllMixes::__anoncde24a800402(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Вызывает OutModulation.DeactivateAllBusMixes()
```

<a id="sym-593657"></a>

## USoundControlBusMix::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 87 · function

```
void USoundControlBusMix::LoadMixFromProfile()
```

AST · строки 87–106

```
89 Объявляет — const bool bSucceeded = AudioModulation::FProfileSerializer::Deserialize(ProfileIndex, *this);
90 Ветка препроцессора — #if WITH_EDITOR
91   Если (bSucceeded)
93     Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("SoundControlBusMix_LoadSucceeded", "'Control Bus Mix '{0}' profile {1} loaded successfully."), FText::FromName(GetFName()), FText::AsNumber(ProfileIndex) ));
98     Записывает в Info.bFireAndForget значение true
99     Записывает в Info.ExpireDuration значение 2.0f
100     Записывает в Info.bUseThrobber значение true
101     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
105 Вызывает ActivateMix()
```

<a id="sym-593658"></a>

## USoundControlBusMix::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 109 · function

```
void USoundControlBusMix::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 109–113

```
111 Вызывает OnPropertyChanged(InPropertyChangedEvent.Property, InPropertyChangedEvent.ChangeType)
112 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-593659"></a>

## USoundControlBusMix::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 115 · function

```
void USoundControlBusMix::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 115–119

```
117 Вызывает OnPropertyChanged(InPropertyChangedEvent.Property, InPropertyChangedEvent.ChangeType)
118 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
```

<a id="sym-593660"></a>

## USoundControlBusMix::OnPropertyChanged

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 121 · function

```
void USoundControlBusMix::OnPropertyChanged(FProperty * Property,EPropertyChangeType::Type InChangeType)
```

AST · строки 121–166

```
123 Если (Property)
125   Если (InChangeType == EPropertyChangeType::Interactive || InChangeType == EPropertyChangeType::ValueSet)
127     Если ((Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundModulationMixValue, TargetValue)) || (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundControlBusMixStage, Bus)))
130       Перебор — for (FSoundControlBusMixStage& Stage : MixStages)
132         Если (Stage.Bus)
134           Объявляет — float UnitValue = Stage.Value.TargetValue;
135           Если (USoundModulationParameter* Parameter = Stage.Bus->Parameter)
139             Если (!Parameter->IsModulationParameterClamped())
141               Объявляет — const TRange<float> Range = Parameter->GetNormalizedLimits();
142               Записывает в Stage.Value.TargetValue значение FMath::Clamp(Stage.Value.TargetValue, Range.GetLowerBoundValue(), Range.GetUpperBoundValue())
144             Иначе
146               Записывает в Stage.Value.TargetValue значение FMath::Clamp(Stage.Value.TargetValue, 0.0f, 1.0f)
149             Записывает в UnitValue значение Parameter->ConvertNormalizedToUnit(Stage.Value.TargetValue)
152           Если (!FMath::IsNearlyEqual(Stage.Value.TargetUnitValue, UnitValue, KINDA_SMALL_NUMBER))
154             Записывает в Stage.Value.TargetUnitValue значение UnitValue
162 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.UpdateMix(*this); })
```

<a id="sym-593661"></a>

## USoundControlBusMix::OnPropertyChanged::__anoncde24a800502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 163 · function

```
USoundControlBusMix::OnPropertyChanged::__anoncde24a800502(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Вызывает OutModulation.UpdateMix(*this)
```

<a id="sym-593662"></a>

## USoundControlBusMix::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 169 · function

```
void USoundControlBusMix::SaveMixToProfile()
```

AST · строки 169–186

```
171 Объявляет — const bool bSucceeded = AudioModulation::FProfileSerializer::Serialize(*this, ProfileIndex);
172 Ветка препроцессора — #if WITH_EDITOR
173   Если (bSucceeded)
175     Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("SoundControlBusMix_SaveSucceeded", "'Control Bus Mix '{0}' profile {1} saved successfully."), FText::FromName(GetFName()), FText::AsNumber(ProfileIndex) ));
180     Записывает в Info.bFireAndForget значение true
181     Записывает в Info.ExpireDuration значение 2.0f
182     Записывает в Info.bUseThrobber значение true
183     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-593663"></a>

## USoundControlBusMix::SoloMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 188 · function

```
void USoundControlBusMix::SoloMix()
```

AST · строки 188–194

```
190 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.SoloBusMix(*this); })
```

<a id="sym-593664"></a>

## USoundControlBusMix::SoloMix::__anoncde24a800602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMix.cpp, строка 191 · function

```
USoundControlBusMix::SoloMix::__anoncde24a800602(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [this]
192 Вызывает OutModulation.SoloBusMix(*this)
```

<a id="sym-593665"></a>

## AudioModulation::FModulatorBusMixStageSettings::FModulatorBusMixStageSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 22 · function

```
AudioModulation::FModulatorBusMixStageSettings::FModulatorBusMixStageSettings(const FSoundControlBusMixStage & InStage)
```

AST · строки 22–40

```
23 Инициализирует — : TModulatorBase<FBusId>(InStage.Bus->GetPathName(), InStage.Bus->GetUniqueID()) , Address(InStage.Bus->Address) , ParamClassId(INDEX_NONE) , ParamId(INDEX_NONE) , Value(InStage.Value) , BusSettings(FControlBusSettings(*InStage.Bus))
30 Если (USoundModulationParameter* Parameter = InStage.Bus->Parameter)
32   Записывает в ParamId значение Parameter->GetUniqueID()
34   Объявляет — UClass* Class = Parameter->GetClass();
35   Вызывает check(Class)
36   Записывает в ParamClassId значение Class->GetUniqueID()
38   Вызывает Value.SetCurrentValue(Parameter->Settings.ValueNormalized)
```

<a id="sym-593666"></a>

## AudioModulation::FModulatorBusMixStageProxy::FModulatorBusMixStageProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 42 · function

```
AudioModulation::FModulatorBusMixStageProxy::FModulatorBusMixStageProxy(FModulatorBusMixStageSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 42–50

```
43 Инициализирует — : TModulatorBase<FBusId>(InSettings.BusSettings.GetPath(), InSettings.BusSettings.GetId()) , Address(MoveTemp(InSettings.Address)) , ParamClassId(InSettings.ParamClassId) , ParamId(InSettings.ParamId) , Value(InSettings.Value) , BusHandle(FBusHandle::Create(MoveTemp(InSettings.BusSettings), OutModSystem.RefProxies.Buses, OutModSystem))
49 Пустое тело функции.
```

<a id="sym-593667"></a>

## AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 52 · function

```
AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings(const USoundControlBusMix & InBusMix)
```

AST · строки 52–72

```
53 Инициализирует — : TModulatorBase<FBusMixId>(InBusMix.GetPathName() , InBusMix.GetUniqueID()) , Duration(InBusMix.Duration) , bRetriggerOnActivation(InBusMix.bRetriggerOnActivation)
58 Перебор — for (const FSoundControlBusMixStage& Stage : InBusMix.MixStages)
60   Если (Stage.Bus)
62     Вызывает Stages.Add(FModulatorBusMixStageSettings(Stage))
64   Иначе
66     Вызывает UE_LOGF(LogAudioModulation, VeryVerbose, "USoundControlBusMix '%ls' has stage with no bus specified. " "Mix instance initialized with stage ignored.", *InBusMix.GetFullName())
```

<a id="sym-593668"></a>

## AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 74 · function

```
AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings(FModulatorBusMixSettings && InBusMixSettings)
```

AST · строки 74–80

```
75 Инициализирует — : TModulatorBase<FBusMixId>(InBusMixSettings.GetPath(), InBusMixSettings.GetId()) , Stages(MoveTemp(InBusMixSettings.Stages)) , Duration(InBusMixSettings.Duration) , bRetriggerOnActivation(InBusMixSettings.bRetriggerOnActivation)
79 Пустое тело функции.
```

<a id="sym-593669"></a>

## AudioModulation::FModulatorBusMixProxy::FModulatorBusMixProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 82 · function

```
AudioModulation::FModulatorBusMixProxy::FModulatorBusMixProxy(FModulatorBusMixSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 82–89

```
83 Инициализирует — : TModulatorProxyRefType(InSettings.GetPath(), InSettings.GetId(), OutModSystem) , Duration(InSettings.Duration) , TimeRemaining(Duration) , bRetriggerOnActivation(InSettings.bRetriggerOnActivation)
88 Вызывает SetMixDataAndEnable(MoveTemp(InSettings))
```

<a id="sym-593670"></a>

## AudioModulation::FModulatorBusMixProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 91 · function

```
FModulatorBusMixProxy & AudioModulation::FModulatorBusMixProxy::operator =(FModulatorBusMixSettings && InSettings)
```

Границы Ctags · строки 91–96

```
93 Вызывает SetMixDataAndEnable(MoveTemp(InSettings))
95 Возвращает *this
```

<a id="sym-593671"></a>

## AudioModulation::FModulatorBusMixProxy::GetStatus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 98 · function

```
FModulatorBusMixProxy::EStatus AudioModulation::FModulatorBusMixProxy::GetStatus() const
```

AST · строки 98–101

```
100 Возвращает Status
```

<a id="sym-593672"></a>

## AudioModulation::FModulatorBusMixProxy::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 103 · function

```
void AudioModulation::FModulatorBusMixProxy::Reset()
```

Передаёт управление Stages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает Stages.Reset()
```

<a id="sym-593673"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixDataAndEnable

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 108 · function

```
void AudioModulation::FModulatorBusMixProxy::SetMixDataAndEnable(FModulatorBusMixSettings && InSettings)
```

AST · строки 108–112

```
110 Вызывает SetMixData(MoveTemp(InSettings))
111 Вызывает SetEnabled()
```

<a id="sym-593674"></a>

## AudioModulation::FModulatorBusMixProxy::SetEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 114 · function

```
void AudioModulation::FModulatorBusMixProxy::SetEnabled()
```

AST · строки 114–138

```
116 Вызывает check(ModSystem)
118 Записывает в Status значение EStatus::Enabled
120 Если (Duration >= 0.0f)
122   Записывает в TimeRemaining значение FMath::Max(Duration, 0)
125 Если (bRetriggerOnActivation)
127   Объявляет — int StageIndex = 0;
128   Перебор — for (TPair<FBusId, FModulatorBusMixStageProxy>& IdProxyPair : Stages)
130     Объявляет — FModulatorBusMixStageProxy& Stage = IdProxyPair.Value;
131     Объявляет — const float DefaultValue = Stage.BusHandle.FindProxy().GetDefaultValue();
132     Вызывает Stage.Value.SetCurrentValue(DefaultValue)
133     Вызывает Stage.Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Attack)
134     Записывает в Stage.Value.TargetValue значение StageValues[StageIndex]
135     Операция — ++StageIndex
```

<a id="sym-593675"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 140 · function

```
void AudioModulation::FModulatorBusMixProxy::SetMixData(FModulatorBusMixSettings && InSettings)
```

AST · строки 140–164

```
142 Вызывает check(ModSystem)
144 Записывает в Duration значение InSettings.Duration
145 Записывает в bRetriggerOnActivation значение InSettings.bRetriggerOnActivation
148 Объявляет — FStageMap CachedStages = Stages;
149 Вызывает Stages.Reset()
150 Вызывает StageValues.Reset()
151 Перебор — for (FModulatorBusMixStageSettings& StageSettings : InSettings.Stages)
153   Объявляет — const FBusId BusId = StageSettings.GetId();
154   Объявляет — FModulatorBusMixStageProxy StageProxy(MoveTemp(StageSettings), *ModSystem);
155   Если (const FModulatorBusMixStageProxy* CachedStage = CachedStages.Find(BusId))
157     Объявляет — const float StageValue = CachedStage->Value.GetCurrentValue();
158     Вызывает StageProxy.Value.SetCurrentValue(CachedStage->Value.GetCurrentValue())
161   Вызывает StageValues.Add(StageSettings.Value.TargetValue)
162   Вызывает Stages.Add(BusId, MoveTemp(StageProxy))
```

<a id="sym-593676"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 166 · function

```
void AudioModulation::FModulatorBusMixProxy::SetMixData(const TArray<FModulatorBusMixStageSettings> & InStages,float InFadeTime,const FString & BusMixName,double InDuration,bool bInRetriggerOnActivation)
```

AST · строки 166–194

```
169 Если (InDuration >= 0.0f)
171   Записывает в Duration значение InDuration
172   Записывает в TimeRemaining значение FMath::Max(Duration, 0)
175 Записывает в bRetriggerOnActivation значение bInRetriggerOnActivation
177 Перебор — for (const FModulatorBusMixStageSettings& NewStage : InStages)
179   Объявляет — const FBusId BusId = NewStage.GetId();
180   Если (FModulatorBusMixStageProxy* StageProxy = Stages.Find(BusId))
182     Записывает в StageProxy->Value.TargetValue значение NewStage.Value.TargetValue
183     Записывает в StageProxy->Value.AttackTime значение NewStage.Value.AttackTime
184     Записывает в StageProxy->Value.ReleaseTime значение NewStage.Value.ReleaseTime
187     Вызывает StageProxy->Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Override, InFadeTime)
189   Иначе
191     Вызывает UE_LOGF(LogAudioModulation, Warning, "Bus '%ls' Not currently applied to Bus Mix '%ls'. Please ensure that all your Mix Profiles have the same Control Buses.", *NewStage.Address, *BusMixName)
```

<a id="sym-593677"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 196 · function

```
void AudioModulation::FModulatorBusMixProxy::SetMixByFilter(const FString & InAddressFilter,uint32 InParamClassId,uint32 InParamId,float InValue,float InFadeTime)
```

AST · строки 196–219

```
198 Перебор — for (TPair<FBusId, FModulatorBusMixStageProxy>& IdProxyPair : Stages)
200   Объявляет — FModulatorBusMixStageProxy& StageProxy = IdProxyPair.Value;
201   Если (InParamId != INDEX_NONE && StageProxy.ParamId != InParamId)
203     Переходит к следующей итерации — continue;
206   Если (InParamClassId != INDEX_NONE && StageProxy.ParamClassId != InParamClassId)
208     Переходит к следующей итерации — continue;
211   Если (!FAudioAddressPattern::PartsMatch(InAddressFilter, StageProxy.Address))
213     Переходит к следующей итерации — continue;
216   Записывает в StageProxy.Value.TargetValue значение InValue
217   Вызывает StageProxy.Value.SetActiveFade(FSoundModulationMixValue::EActiveFade::Override, InFadeTime)
```

<a id="sym-593678"></a>

## AudioModulation::FModulatorBusMixProxy::SetStopping

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 221 · function

```
void AudioModulation::FModulatorBusMixProxy::SetStopping()
```

AST · строки 221–227

```
223 Если (Status == EStatus::Enabled)
225   Записывает в Status значение EStatus::Stopping
```

<a id="sym-593679"></a>

## AudioModulation::FModulatorBusMixProxy::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 229 · function

```
void AudioModulation::FModulatorBusMixProxy::Update(const double InElapsed,FBusProxyMap & OutProxyMap)
```

AST · строки 229–273

```
231 Если (Status == EStatus::Enabled && Duration >= 0)
233   Обновляет TimeRemaining операцией -= с InElapsed
234   Если (TimeRemaining <= 0.0)
236     Вызывает UE_LOGF(LogAudioModulation, Display, "Automatically deactivating mix after %.3f seconds", FMath::Max(Duration, 0))
237     Вызывает SetStopping()
241 Объявляет — bool bRequestStop = true;
242 Перебор — for (TPair<FBusId, FModulatorBusMixStageProxy>& Stage : Stages)
244   Объявляет — FModulatorBusMixStageProxy& StageProxy = Stage.Value;
245   Объявляет — FSoundModulationMixValue& MixStageValue = StageProxy.Value;
247   Если (FControlBusProxy* BusProxy = OutProxyMap.Find(StageProxy.GetId()))
249     Вызывает MixStageValue.Update(InElapsed)
251     Объявляет — const float CurrentValue = MixStageValue.GetCurrentValue();
252     Если (Status == EStatus::Stopping)
254       Записывает в MixStageValue.TargetValue значение BusProxy->GetDefaultValue()
255       Вызывает MixStageValue.SetActiveFade(FSoundModulationMixValue::EActiveFade::Release)
256       Если (!FMath::IsNearlyEqual(MixStageValue.TargetValue, CurrentValue))
258         Записывает в bRequestStop значение false
261     Иначе
263       Записывает в bRequestStop значение false
265     Вызывает BusProxy->MixIn(CurrentValue)
269 Если (bRequestStop)
271   Записывает в Status значение EStatus::Stopped
```

<a id="sym-593680"></a>

## AudioModulation::FModulatorBusMixProxy::GetTimeRemaining

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.cpp, строка 275 · function

```
double AudioModulation::FModulatorBusMixProxy::GetTimeRemaining() const
```

AST · строки 275–282

```
277 Если (Duration >= 0)
279   Возвращает TimeRemaining
281 Возвращает -1.0
```

<a id="sym-593681"></a>

## AudioModulation::FModulatorBusMixStageSettings::FModulatorBusMixStageSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 27 · prototype

```
AudioModulation::FModulatorBusMixStageSettings::FModulatorBusMixStageSettings(const FSoundControlBusMixStage & InStage)
```

[Разбор связанной реализации](symbols-0594.md#sym-593665)

<a id="sym-593682"></a>

## AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 39 · prototype

```
AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593667)

<a id="sym-593683"></a>

## AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 40 · prototype

```
AudioModulation::FModulatorBusMixSettings::FModulatorBusMixSettings(FModulatorBusMixSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593668)

<a id="sym-593684"></a>

## AudioModulation::FModulatorBusMixStageProxy::FModulatorBusMixStageProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 52 · prototype

```
AudioModulation::FModulatorBusMixStageProxy::FModulatorBusMixStageProxy(FModulatorBusMixStageSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593666)

<a id="sym-593685"></a>

## AudioModulation::FModulatorBusMixProxy::FModulatorBusMixProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 71 · prototype

```
AudioModulation::FModulatorBusMixProxy::FModulatorBusMixProxy(FModulatorBusMixSettings && InMix,FAudioModulationSystem & InModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593669)

<a id="sym-593686"></a>

## AudioModulation::FModulatorBusMixProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 73 · prototype

```
FModulatorBusMixProxy & AudioModulation::FModulatorBusMixProxy::operator =(FModulatorBusMixSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593670)

<a id="sym-593687"></a>

## AudioModulation::FModulatorBusMixProxy::GetStatus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 75 · prototype

```
EStatus AudioModulation::FModulatorBusMixProxy::GetStatus() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593671)

<a id="sym-593688"></a>

## AudioModulation::FModulatorBusMixProxy::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 78 · prototype

```
void AudioModulation::FModulatorBusMixProxy::Reset()
```

[Разбор связанной реализации](symbols-0594.md#sym-593672)

Комментарий исходника

```
Resets stage map
```

<a id="sym-593689"></a>

## AudioModulation::FModulatorBusMixProxy::SetEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 80 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetEnabled()
```

[Разбор связанной реализации](symbols-0594.md#sym-593674)

<a id="sym-593690"></a>

## AudioModulation::FModulatorBusMixProxy::SetStopping

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 81 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetStopping()
```

[Разбор связанной реализации](symbols-0594.md#sym-593678)

<a id="sym-593691"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 83 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetMixData(const TArray<FModulatorBusMixStageSettings> & InStages,float InFadeTime,const FString & BusMixName,double InDuration,bool bInRetriggerOnActivation)
```

[Разбор связанной реализации](symbols-0594.md#sym-593676)

Комментарий исходника

```
Set stage and Mix Config settings. This does not enable/activate the mix; for that, use SetEnabled
```

<a id="sym-593692"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixDataAndEnable

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 85 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetMixDataAndEnable(FModulatorBusMixSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593673)

<a id="sym-593693"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 88 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetMixByFilter(const FString & InAddressFilter,uint32 InParamClassId,uint32 InParamId,float InValue,float InFadeTime)
```

[Разбор связанной реализации](symbols-0594.md#sym-593677)

Комментарий исходника

```
Set the stage values of all buses which satisfy the input filter data. If any of the filters (Address, Parameter type, or specific parameter) are satisfied, that stage's value will be set
```

<a id="sym-593694"></a>

## AudioModulation::FModulatorBusMixProxy::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 90 · prototype

```
void AudioModulation::FModulatorBusMixProxy::Update(const double Elapsed,FBusProxyMap & ProxyMap)
```

[Разбор связанной реализации](symbols-0594.md#sym-593679)

<a id="sym-593695"></a>

## AudioModulation::FModulatorBusMixProxy::GetTimeRemaining

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 93 · prototype

```
double AudioModulation::FModulatorBusMixProxy::GetTimeRemaining() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593680)

Комментарий исходника

```
If the Control Bus Mix is using a timer, returns the amount of time left before deactivation (seconds). Otherwise returns -1.
```

<a id="sym-593696"></a>

## AudioModulation::FModulatorBusMixProxy::SetMixData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusMixProxy.h, строка 106 · prototype

```
void AudioModulation::FModulatorBusMixProxy::SetMixData(FModulatorBusMixSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593675)

<a id="sym-593697"></a>

## AudioModulation::FControlBusSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 23 · function

```
Audio::FModulatorTypeId AudioModulation::FControlBusSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

AST · строки 23–28

```
25 Объявляет — FAudioModulationSystem& ModSystem = static_cast<FAudioModulationManager&>(InModulation).GetSystem();
27 Возвращает ModSystem.RegisterModulator(HandleId, *this)
```

<a id="sym-593698"></a>

## AudioModulation::FControlBusProxy::FControlBusProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 30 · function

```
AudioModulation::FControlBusProxy::FControlBusProxy(FControlBusSettings && InSettings,FAudioModulationSystem & InModSystem)
```

AST · строки 30–34

```
31 Инициализирует — : TModulatorProxyRefType(InSettings.GetPath(), InSettings.GetId(), InModSystem)
33 Вызывает Init(MoveTemp(InSettings))
```

<a id="sym-593699"></a>

## AudioModulation::FControlBusProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 36 · function

```
FControlBusProxy & AudioModulation::FControlBusProxy::operator =(FControlBusSettings && InSettings)
```

Границы Ctags · строки 36–40

```
38 Вызывает Init(MoveTemp(InSettings))
39 Возвращает *this
```

<a id="sym-593700"></a>

## AudioModulation::FControlBusProxy::GetDefaultValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 42 · function

```
float AudioModulation::FControlBusProxy::GetDefaultValue() const
```

AST · строки 42–45

```
44 Возвращает DefaultValue
```

<a id="sym-593701"></a>

## AudioModulation::FControlBusProxy::GetGeneratorHandles

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 47 · function

```
const TArray<FGeneratorHandle> & AudioModulation::FControlBusProxy::GetGeneratorHandles() const
```

Границы Ctags · строки 47–50

```
49 Возвращает GeneratorHandles
```

<a id="sym-593702"></a>

## AudioModulation::FControlBusProxy::GetGeneratorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 52 · function

```
float AudioModulation::FControlBusProxy::GetGeneratorValue() const
```

AST · строки 52–55

```
54 Возвращает GeneratorValue
```

<a id="sym-593703"></a>

## AudioModulation::FControlBusProxy::GetMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 57 · function

```
float AudioModulation::FControlBusProxy::GetMixValue() const
```

AST · строки 57–60

```
59 Возвращает MixValue
```

<a id="sym-593704"></a>

## AudioModulation::FControlBusProxy::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 62 · function

```
float AudioModulation::FControlBusProxy::GetValue() const
```

AST · строки 62–72

```
64 Объявляет — float DefaultMixed = Mix(DefaultValue) * GeneratorValue;
66 Если (IsParameterClamped())
68   Возвращает FMath::Clamp(DefaultMixed, 0.0f, 1.0f)
71 Возвращает DefaultMixed
```

<a id="sym-593705"></a>

## AudioModulation::FControlBusProxy::GetParameterName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 74 · function

```
FName AudioModulation::FControlBusProxy::GetParameterName() const
```

AST · строки 74–81

```
76 Ветка препроцессора — #if UE_BUILD_SHIPPING
77   Объявляет — static FName ParameterName;
80 Возвращает ParameterName
```

<a id="sym-593706"></a>

## AudioModulation::FControlBusProxy::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 83 · function

```
void AudioModulation::FControlBusProxy::Init(FControlBusSettings && InSettings)
```

AST · строки 83–109

```
85 Вызывает check(ModSystem)
87 Записывает в GeneratorValue значение 1.0f
88 Записывает в MixValue значение NAN
89 Записывает в MixFunction значение MoveTemp(InSettings.MixFunction)
91 Ветка препроцессора — #if !UE_BUILD_SHIPPING
92   Записывает в ParameterName значение InSettings.OutputParameter.ParameterName
95 Записывает в DefaultValue значение FMath::Clamp(InSettings.DefaultValue, 0.0f, 1.0f)
96 Записывает в bBypass значение InSettings.bBypass
98 Записывает в bClampToNormalizedRange значение InSettings.OutputParameter.bClampToNormalizedRange
100 Объявляет — TArray<FGeneratorHandle> NewHandles;
101 Перебор — for (FModulationGeneratorSettings& GeneratorSettings : InSettings.GeneratorSettings)
103   Вызывает NewHandles.Add(FGeneratorHandle::Create(MoveTemp(GeneratorSettings), ModSystem->RefProxies.Generators, *ModSystem))
108 Записывает в GeneratorHandles значение MoveTemp(NewHandles)
```

<a id="sym-593707"></a>

## AudioModulation::FControlBusProxy::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 111 · function

```
bool AudioModulation::FControlBusProxy::IsBypassed() const
```

AST · строки 111–114

```
113 Возвращает bBypass
```

<a id="sym-593708"></a>

## AudioModulation::FControlBusProxy::Mix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 116 · function

```
float AudioModulation::FControlBusProxy::Mix(float ValueA) const
```

AST · строки 116–128

```
120 Если (FMath::IsNaN(MixValue))
122   Возвращает ValueA
125 Объявляет — float OutValue = MixValue;
126 Вызывает MixFunction(OutValue, ValueA)
127 Возвращает OutValue
```

<a id="sym-593709"></a>

## AudioModulation::FControlBusProxy::IsParameterClamped

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 130 · function

```
bool AudioModulation::FControlBusProxy::IsParameterClamped() const
```

AST · строки 130–140

```
133 Если (ForceClampNormalizedValuesCVar)
135   Возвращает true
139 Возвращает bClampToNormalizedRange
```

<a id="sym-593710"></a>

## AudioModulation::FControlBusProxy::MixIn

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 142 · function

```
void AudioModulation::FControlBusProxy::MixIn(const float InValue)
```

AST · строки 142–145

```
144 Записывает в MixValue значение Mix(InValue)
```

<a id="sym-593711"></a>

## AudioModulation::FControlBusProxy::MixGenerators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 147 · function

```
void AudioModulation::FControlBusProxy::MixGenerators()
```

AST · строки 147–160

```
149 Перебор — for (const FGeneratorHandle& Handle: GeneratorHandles)
151   Если (Handle.IsValid())
153     Объявляет — const FModulatorGeneratorProxy& GeneratorProxy = Handle.FindProxy();
154     Если (!GeneratorProxy.IsBypassed())
156       Обновляет GeneratorValue операцией *= с GeneratorProxy.GetValue()
```

<a id="sym-593712"></a>

## AudioModulation::FControlBusProxy::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.cpp, строка 162 · function

```
void AudioModulation::FControlBusProxy::Reset()
```

AST · строки 162–166

```
164 Записывает в GeneratorValue значение 1.0f
165 Записывает в MixValue значение NAN
```

<a id="sym-593713"></a>

## AudioModulation::FControlBusSettings::FControlBusSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 29 · function

```
AudioModulation::FControlBusSettings::FControlBusSettings(const USoundControlBus & InBus)
```

AST · строки 29–44

```
30 Инициализирует — : TModulatorBase<FBusId>(InBus.GetPathName(), InBus.GetUniqueID()) , bBypass(InBus.bBypass) , DefaultValue(InBus.GetDefaultNormalizedValue()) , MixFunction(InBus.GetMixFunction()) , OutputParameter(InBus.GetOutputParameter())
36 Перебор — for (const USoundModulationGenerator* Generator : InBus.Generators)
38   Если (Generator)
40     Объявляет — FModulationGeneratorSettings Settings(*Generator);
41     Вызывает GeneratorSettings.Add(MoveTemp(Settings))
```

<a id="sym-593714"></a>

## AudioModulation::FControlBusSettings::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 46 · function

```
TUniquePtr<IModulatorSettings> AudioModulation::FControlBusSettings::Clone() const
```

AST · строки 46–49

```
48 Возвращает TUniquePtr<IModulatorSettings>(new FControlBusSettings(*this))
```

<a id="sym-593715"></a>

## AudioModulation::FControlBusSettings::GetModulatorId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 51 · function

```
Audio::FModulatorId AudioModulation::FControlBusSettings::GetModulatorId() const
```

AST · строки 51–54

```
53 Возвращает static_cast<Audio::FModulatorId>(GetId())
```

<a id="sym-593716"></a>

## AudioModulation::FControlBusSettings::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 56 · function

```
const Audio::FModulationParameter & AudioModulation::FControlBusSettings::GetOutputParameter() const
```

Границы Ctags · строки 56–59

```
58 Возвращает OutputParameter
```

<a id="sym-593717"></a>

## AudioModulation::FControlBusSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 61 · prototype

```
Audio::FModulatorTypeId AudioModulation::FControlBusSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593697)

<a id="sym-593718"></a>

## AudioModulation::FControlBusProxy::FControlBusProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 67 · prototype

```
AudioModulation::FControlBusProxy::FControlBusProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-593719"></a>

## AudioModulation::FControlBusProxy::FControlBusProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 68 · prototype

```
AudioModulation::FControlBusProxy::FControlBusProxy(FControlBusSettings && InSettings,FAudioModulationSystem & InModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593698)

<a id="sym-593720"></a>

## AudioModulation::FControlBusProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 70 · prototype

```
FControlBusProxy & AudioModulation::FControlBusProxy::operator =(FControlBusSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593699)

<a id="sym-593721"></a>

## AudioModulation::FControlBusProxy::GetDefaultValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 72 · prototype

```
float AudioModulation::FControlBusProxy::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593700)

<a id="sym-593722"></a>

## AudioModulation::FControlBusProxy::GetGeneratorHandles

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 73 · prototype

```
const TArray<FGeneratorHandle> & AudioModulation::FControlBusProxy::GetGeneratorHandles() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593701)

<a id="sym-593723"></a>

## AudioModulation::FControlBusProxy::GetGeneratorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 74 · prototype

```
float AudioModulation::FControlBusProxy::GetGeneratorValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593702)

<a id="sym-593724"></a>

## AudioModulation::FControlBusProxy::GetMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 75 · prototype

```
float AudioModulation::FControlBusProxy::GetMixValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593703)

<a id="sym-593725"></a>

## AudioModulation::FControlBusProxy::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 76 · prototype

```
float AudioModulation::FControlBusProxy::GetValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593704)

<a id="sym-593726"></a>

## AudioModulation::FControlBusProxy::GetParameterName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 77 · prototype

```
FName AudioModulation::FControlBusProxy::GetParameterName() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593705)

<a id="sym-593727"></a>

## AudioModulation::FControlBusProxy::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 78 · prototype

```
bool AudioModulation::FControlBusProxy::IsBypassed() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593707)

<a id="sym-593728"></a>

## AudioModulation::FControlBusProxy::MixIn

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 79 · prototype

```
void AudioModulation::FControlBusProxy::MixIn(const float InValue)
```

[Разбор связанной реализации](symbols-0594.md#sym-593710)

<a id="sym-593729"></a>

## AudioModulation::FControlBusProxy::MixGenerators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 80 · prototype

```
void AudioModulation::FControlBusProxy::MixGenerators()
```

[Разбор связанной реализации](symbols-0594.md#sym-593711)

<a id="sym-593730"></a>

## AudioModulation::FControlBusProxy::Reset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 81 · prototype

```
void AudioModulation::FControlBusProxy::Reset()
```

[Разбор связанной реализации](symbols-0594.md#sym-593712)

<a id="sym-593731"></a>

## AudioModulation::FControlBusProxy::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 84 · prototype

```
void AudioModulation::FControlBusProxy::Init(FControlBusSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593706)

<a id="sym-593732"></a>

## AudioModulation::FControlBusProxy::Mix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 85 · prototype

```
float AudioModulation::FControlBusProxy::Mix(float ValueA) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593708)

<a id="sym-593733"></a>

## AudioModulation::FControlBusProxy::IsParameterClamped

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundControlBusProxy.h, строка 86 · prototype

```
bool AudioModulation::FControlBusProxy::IsParameterClamped() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593709)

<a id="sym-593734"></a>

## AudioModulation::IGenerator::AudioRenderThreadCommand

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 17 · function

```
void AudioModulation::IGenerator::AudioRenderThreadCommand(TUniqueFunction<void ()> && InCommand)
```

AST · строки 17–20

```
19 Вызывает CommandQueue.Enqueue(MoveTemp(InCommand))
```

<a id="sym-593735"></a>

## AudioModulation::IGenerator::PumpCommands

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 22 · function

```
void AudioModulation::IGenerator::PumpCommands()
```

AST · строки 22–30

```
24 Объявляет — TUniqueFunction<void()> Cmd;
25 Цикл с условием — while (!CommandQueue.IsEmpty())
27   Вызывает CommandQueue.Dequeue(Cmd)
28   Вызывает Cmd()
```

<a id="sym-593736"></a>

## USoundModulationGenerator::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 34 · function

```
void USoundModulationGenerator::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 34–46

```
37 Если (InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
39   Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.UpdateModulator(*this); })
45 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-593737"></a>

## USoundModulationGenerator::PostEditChangeProperty::__anon05809b4a0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 40 · function

```
USoundModulationGenerator::PostEditChangeProperty::__anon05809b4a0102(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [this]
41 Вызывает OutModulation.UpdateModulator(*this)
```

<a id="sym-593738"></a>

## USoundModulationGenerator::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 49 · function

```
TSharedPtr<Audio::IProxyData> USoundModulationGenerator::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 49–53

```
51 Объявляет — using namespace AudioModulation;
52 Возвращает MakeShared<FSoundModulatorAssetProxy>(*this)
```

<a id="sym-593739"></a>

## USoundModulationGenerator::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 55 · function

```
TUniquePtr<Audio::IModulatorSettings> USoundModulationGenerator::CreateProxySettings() const
```

AST · строки 55–59

```
57 Объявляет — using namespace AudioModulation;
58 Возвращает TUniquePtr<Audio::IModulatorSettings>(new FModulationGeneratorSettings(*this))
```

<a id="sym-593740"></a>

## USoundModulationGenerator::BeginDestroy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGenerator.cpp, строка 61 · function

```
void USoundModulationGenerator::BeginDestroy()
```

AST с фрагментами · строки 61–83

```
63 Объявляет — using namespace AudioModulation;
65 Если (UWorld* World = GetWorld())
67   Объявляет — FAudioDeviceHandle AudioDevice = World->GetAudioDevice();
68   Если (AudioDevice.IsValid())
70     Вызывает check(AudioDevice->IsModulationPluginEnabled())
71     Если (IAudioModulationManager* ModulationInterface = AudioDevice->ModulationInterface.Get())
73       Объявляет — FAudioModulationManager* Modulation = static_cast<FAudioModulationManager*>(ModulationInterface);
74       Вызывает check(Modulation)
75       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Modulation->DeactivateGenerator(*this);
77       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
82 Вызывает Super::BeginDestroy()
```

<a id="sym-593741"></a>

## AudioModulation::FModulationGeneratorSettings::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.cpp, строка 12 · function

```
const Audio::FModulationParameter & AudioModulation::FModulationGeneratorSettings::GetOutputParameter() const
```

Возвращает результат Audio::GetDefaultModulationParameter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–16

```
15 Возвращает Audio::GetDefaultModulationParameter()
```

<a id="sym-593742"></a>

## AudioModulation::FModulationGeneratorSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.cpp, строка 18 · function

```
Audio::FModulatorTypeId AudioModulation::FModulationGeneratorSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

AST · строки 18–22

```
20 Объявляет — FAudioModulationSystem& ModSystem = static_cast<FAudioModulationManager&>(InModulation).GetSystem();
21 Возвращает ModSystem.RegisterModulator(HandleId, *this)
```

<a id="sym-593743"></a>

## AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.cpp, строка 24 · function

```
AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy(FModulationGeneratorSettings && InSettings,FAudioModulationSystem & InModSystem)
```

AST · строки 24–29

```
25 Инициализирует — : TModulatorProxyRefType(InSettings.GetPath(), InSettings.GetId(), InModSystem) , Generator(MoveTemp(InSettings.Generator))
28 Вызывает Generator->Init(InModSystem.GetAudioDeviceId())
```

<a id="sym-593744"></a>

## AudioModulation::FModulatorGeneratorProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.cpp, строка 31 · function

```
FModulatorGeneratorProxy & AudioModulation::FModulatorGeneratorProxy::operator =(FModulationGeneratorSettings && InSettings)
```

Границы Ctags · строки 31–43

```
33 Если (ensure(InSettings.Generator.IsValid()))
35   Вызывает Generator->UpdateGenerator(MoveTemp(InSettings.Generator))
37 Иначе
39   Вызывает Generator.Reset()
42 Возвращает *this
```

<a id="sym-593745"></a>

## AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 30 · prototype

```
AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593746"></a>

## AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 32 · function

```
AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings(const USoundModulationGenerator & InGenerator)
```

AST · строки 32–36

```
33 Инициализирует — : TModulatorBase<FGeneratorId>(InGenerator.GetPathName(), InGenerator.GetUniqueID()) , Generator(InGenerator.CreateInstance())
35 Пустое тело функции.
```

<a id="sym-593747"></a>

## AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 38 · function

```
AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings(const FModulationGeneratorSettings & InSettings)
```

AST · строки 38–42

```
39 Инициализирует — : TModulatorBase<FGeneratorId>(InSettings.GetPath(), InSettings.GetId()) , Generator(InSettings.Generator.IsValid() ? InSettings.Generator->Clone() : nullptr)
41 Пустое тело функции.
```

<a id="sym-593748"></a>

## AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 44 · function

```
AudioModulation::FModulationGeneratorSettings::FModulationGeneratorSettings(FModulationGeneratorSettings && InSettings)
```

AST · строки 44–48

```
45 Инициализирует — : TModulatorBase<FGeneratorId>(InSettings.GetPath(), InSettings.GetId()) , Generator(MoveTemp(InSettings.Generator))
47 Пустое тело функции.
```

<a id="sym-593749"></a>

## AudioModulation::FModulationGeneratorSettings::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 50 · function

```
TUniquePtr<IModulatorSettings> AudioModulation::FModulationGeneratorSettings::Clone() const
```

AST · строки 50–53

```
52 Возвращает TUniquePtr<IModulatorSettings>(new FModulationGeneratorSettings(*this))
```

<a id="sym-593750"></a>

## AudioModulation::FModulationGeneratorSettings::GetModulatorId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 56 · function

```
Audio::FModulatorId AudioModulation::FModulationGeneratorSettings::GetModulatorId() const
```

AST · строки 56–59

```
58 Возвращает static_cast<Audio::FModulatorId>(GetId())
```

<a id="sym-593751"></a>

## AudioModulation::FModulationGeneratorSettings::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 61 · prototype

```
const Audio::FModulationParameter & AudioModulation::FModulationGeneratorSettings::GetOutputParameter() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593741)

<a id="sym-593752"></a>

## AudioModulation::FModulationGeneratorSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 62 · prototype

```
Audio::FModulatorTypeId AudioModulation::FModulationGeneratorSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593742)

<a id="sym-593753"></a>

## AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 70 · prototype

```
AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593754"></a>

## AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 71 · prototype

```
AudioModulation::FModulatorGeneratorProxy::FModulatorGeneratorProxy(FModulationGeneratorSettings && InSettings,FAudioModulationSystem & InModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593743)

<a id="sym-593755"></a>

## AudioModulation::FModulatorGeneratorProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 73 · prototype

```
FModulatorGeneratorProxy & AudioModulation::FModulatorGeneratorProxy::operator =(FModulationGeneratorSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593744)

<a id="sym-593756"></a>

## AudioModulation::FModulatorGeneratorProxy::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 75 · function

```
float AudioModulation::FModulatorGeneratorProxy::GetValue() const
```

Возвращает результат Generator->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Generator->GetValue()
```

<a id="sym-593757"></a>

## AudioModulation::FModulatorGeneratorProxy::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 80 · function

```
void AudioModulation::FModulatorGeneratorProxy::Init(Audio::FDeviceId InDeviceId)
```

Передаёт управление Generator->Init с аргументами InDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Generator->Init(InDeviceId)
```

<a id="sym-593758"></a>

## AudioModulation::FModulatorGeneratorProxy::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 85 · function

```
bool AudioModulation::FModulatorGeneratorProxy::IsBypassed() const
```

Возвращает результат Generator->IsBypassed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Generator->IsBypassed()
```

<a id="sym-593759"></a>

## AudioModulation::FModulatorGeneratorProxy::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 90 · function

```
void AudioModulation::FModulatorGeneratorProxy::Update(double InElapsed)
```

Передаёт управление Generator->Update с аргументами InElapsed. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Generator->Update(InElapsed)
```

<a id="sym-593760"></a>

## AudioModulation::FModulatorGeneratorProxy::PumpCommands

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 95 · function

```
void AudioModulation::FModulatorGeneratorProxy::PumpCommands()
```

Передаёт управление Generator->PumpCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Generator->PumpCommands()
```

<a id="sym-593761"></a>

## AudioModulation::FModulatorGeneratorProxy::GetDebugCategories

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 101 · function

```
TArray<FString> AudioModulation::FModulatorGeneratorProxy::GetDebugCategories() const
```

AST · строки 101–112

```
103 Объявляет — TArray<FString> DebugCategories;
104 Вызывает DebugCategories.Add(TEXT("Name"))
105 Вызывает DebugCategories.Add(TEXT("Ref Count"))
107 Объявляет — TArray<FString> GeneratorCategories;
108 Вызывает Generator->GetDebugCategories(GeneratorCategories)
109 Вызывает DebugCategories.Append(GeneratorCategories)
111 Возвращает DebugCategories
```

<a id="sym-593762"></a>

## AudioModulation::FModulatorGeneratorProxy::GetDebugValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 114 · function

```
TArray<FString> AudioModulation::FModulatorGeneratorProxy::GetDebugValues() const
```

AST · строки 114–123

```
116 Объявляет — TArray<FString> DebugValues;
117 Вызывает DebugValues.Add(GetName().ToString())
118 Вызывает DebugValues.Add(FString::FormatAsNumber(GetRefCount()))
120 Вызывает Generator->GetDebugValues(DebugValues)
122 Возвращает DebugValues
```

<a id="sym-593763"></a>

## AudioModulation::FModulatorGeneratorProxy::GetDebugName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationGeneratorProxy.h, строка 125 · function

```
const FString & AudioModulation::FModulatorGeneratorProxy::GetDebugName() const
```

Возвращает результат Generator->GetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–128

```
127 Возвращает Generator->GetDebugName()
```

<a id="sym-593764"></a>

## USoundModulationParameter::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 13 · function

```
TSharedPtr<Audio::IProxyData> USoundModulationParameter::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 13–17

```
15 Объявляет — using namespace AudioModulation;
16 Возвращает MakeShared<FSoundModulationPluginParameterAssetProxy>(this)
```

<a id="sym-593765"></a>

## USoundModulationParameter::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 20 · function

```
void USoundModulationParameter::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–31

```
22 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
24   Объявляет — const FName AssetName = GetFName();
25   Если (Audio::IsModulationParameterRegistered(AssetName))
27     Объявляет — Audio::FModulationParameter NewParam = CreateParameter();
28     Вызывает Audio::RegisterModulationParameter(NewParam.ParameterName, MoveTemp(NewParam))
```

<a id="sym-593766"></a>

## USoundModulationParameter::RefreshNormalizedValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 34 · function

```
void USoundModulationParameter::RefreshNormalizedValue()
```

AST · строки 34–45

```
36 Объявляет — float NewNormalizedValue = ConvertUnitToNormalized(Settings.ValueUnit);
37 Если (IsModulationParameterClamped())
39   Записывает в NewNormalizedValue значение FMath::Clamp(NewNormalizedValue, 0.0f, 1.0f)
41 Если (!FMath::IsNearlyEqual(NewNormalizedValue, Settings.ValueNormalized))
43   Записывает в Settings.ValueNormalized значение NewNormalizedValue
```

<a id="sym-593767"></a>

## USoundModulationParameter::RefreshUnitValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 47 · function

```
void USoundModulationParameter::RefreshUnitValue()
```

AST · строки 47–58

```
49 Объявляет — float NewUnitValue = ConvertNormalizedToUnit(Settings.ValueNormalized);
50 Если (IsModulationParameterClamped())
52   Записывает в NewUnitValue значение FMath::Clamp(NewUnitValue, GetUnitMin(), GetUnitMax())
54 Если (!FMath::IsNearlyEqual(NewUnitValue, Settings.ValueUnit))
56   Записывает в Settings.ValueUnit значение NewUnitValue
```

<a id="sym-593768"></a>

## USoundModulationParameter::CreateParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 61 · function

```
Audio::FModulationParameter USoundModulationParameter::CreateParameter() const
```

AST · строки 61–81

```
63 Объявляет — Audio::FModulationParameter Parameter;
64 Записывает в Parameter.ParameterName значение GetFName()
65 Записывает в Parameter.bRequiresConversion значение RequiresUnitConversion()
66 Записывает в Parameter.MixFunction значение GetMixFunction()
67 Записывает в Parameter.UnitFunction значение GetUnitConversionFunction()
68 Записывает в Parameter.NormalizedFunction значение GetNormalizedConversionFunction()
69 Записывает в Parameter.DefaultValue значение GetUnitDefault()
70 Записывает в Parameter.MinValue значение GetUnitMin()
71 Записывает в Parameter.MaxValue значение GetUnitMax()
72 Записывает в Parameter.bClampToNormalizedRange значение Settings.bClampToNormalizedRange
73 Записывает в Parameter.TypeHash значение GetTypeHash(this)
75 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Записывает в Parameter.UnitDisplayName значение Settings.UnitDisplayName
77   Записывает в Parameter.ClassName значение GetClass()->GetFName()
80 Возвращает Parameter
```

<a id="sym-593769"></a>

## USoundModulationParameter::IsModulationParameterClamped

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 83 · function

```
bool USoundModulationParameter::IsModulationParameterClamped() const
```

AST · строки 83–89

```
85 Объявляет — bool bClampToNormalizedRange = Settings.bClampToNormalizedRange;
86 Вызывает Audio::GetModulationParameterClampValue(GetFName(), bClampToNormalizedRange)
88 Возвращает bClampToNormalizedRange
```

<a id="sym-593770"></a>

## USoundModulationParameterFrequencyBase::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 91 · function

```
bool USoundModulationParameterFrequencyBase::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-593771"></a>

## USoundModulationParameterFrequencyBase::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 96 · function

```
Audio::FModulationUnitConversionFunction USoundModulationParameterFrequencyBase::GetUnitConversionFunction() const
```

AST · строки 96–104

```
98 Возвращает [InUnitMin = GetUnitMin(), InUnitMax = GetUnitMax()](float& InOutValue) { static const FVector2D Domain(0.0f, 1.0f); const FVector2D Range(InUnitMin, InUnitMax); InOutValue = Audio::GetLogFrequencyClamped(InOutValue, Domain, Range); }
```

<a id="sym-593772"></a>

## USoundModulationParameterFrequencyBase::GetUnitConversionFunction::__anon649894040102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 99 · function

```
USoundModulationParameterFrequencyBase::GetUnitConversionFunction::__anon649894040102(float& InOutValue)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [InUnitMin = GetUnitMin(), InUnitMax = GetUnitMax()]
100 Объявляет — static const FVector2D Domain(0.0f, 1.0f);
101 Объявляет — const FVector2D Range(InUnitMin, InUnitMax);
102 Записывает в InOutValue значение Audio::GetLogFrequencyClamped(InOutValue, Domain, Range)
```

<a id="sym-593773"></a>

## USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 106 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction() const
```

AST · строки 106–114

```
108 Возвращает [InUnitMin = GetUnitMin(), InUnitMax = GetUnitMax()](float& InOutValue) { static const FVector2D Domain(0.0f, 1.0f); const FVector2D Range(InUnitMin, InUnitMax); InOutValue = Audio::GetLinearFrequencyClamped(InOutValue, Domain, Range); }
```

<a id="sym-593774"></a>

## USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction::__anon649894040202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 109 · function

```
USoundModulationParameterFrequencyBase::GetNormalizedConversionFunction::__anon649894040202(float& InOutValue)
```

Лямбда AST · строки 109–113

```
108 Захват лямбды — [InUnitMin = GetUnitMin(), InUnitMax = GetUnitMax()]
110 Объявляет — static const FVector2D Domain(0.0f, 1.0f);
111 Объявляет — const FVector2D Range(InUnitMin, InUnitMax);
112 Записывает в InOutValue значение Audio::GetLinearFrequencyClamped(InOutValue, Domain, Range)
```

<a id="sym-593775"></a>

## USoundModulationParameterHPFFrequency::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 116 · function

```
Audio::FModulationMixFunction USoundModulationParameterHPFFrequency::GetMixFunction() const
```

AST · строки 116–122

```
118 Возвращает [](float& InOutValue, float InValue) { InOutValue = FMath::Max(InOutValue, InValue); }
```

<a id="sym-593776"></a>

## USoundModulationParameterHPFFrequency::GetMixFunction::__anon649894040302

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 119 · function

```
USoundModulationParameterHPFFrequency::GetMixFunction::__anon649894040302(float& InOutValue, float InValue)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Записывает в InOutValue значение FMath::Max(InOutValue, InValue)
```

<a id="sym-593777"></a>

## USoundModulationParameterHPFFrequency::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 124 · function

```
Audio::FModulationParameter USoundModulationParameterHPFFrequency::CreateDefaultParameter()
```

AST · строки 124–131

```
126 Объявляет — UClass* ThisClass = USoundModulationParameterHPFFrequency::StaticClass();
127 Вызывает check(ThisClass)
128 Объявляет — USoundModulationParameterHPFFrequency* ClassDefault = ThisClass->GetDefaultObject<USoundModulationParameterHPFFrequency>();
129 Вызывает check(ClassDefault)
130 Возвращает ClassDefault->CreateParameter()
```

<a id="sym-593778"></a>

## USoundModulationParameterHPFFrequency::USoundModulationParameterHPFFrequency

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 133 · function

```
USoundModulationParameterHPFFrequency::USoundModulationParameterHPFFrequency(const FObjectInitializer & ObjectInitializer)
```

AST · строки 133–141

```
134 Инициализирует — : Super(ObjectInitializer)
136 Записывает в Settings.ValueNormalized значение 0.0f
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
139   Записывает в Settings.ValueUnit значение GetUnitDefault()
```

<a id="sym-593779"></a>

## USoundModulationParameterLPFFrequency::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 143 · function

```
Audio::FModulationMixFunction USoundModulationParameterLPFFrequency::GetMixFunction() const
```

AST · строки 143–149

```
145 Возвращает [](float& InOutValueA, float InValueB) { InOutValueA = FMath::Min(InOutValueA, InValueB); }
```

<a id="sym-593780"></a>

## USoundModulationParameterLPFFrequency::GetMixFunction::__anon649894040402

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 146 · function

```
USoundModulationParameterLPFFrequency::GetMixFunction::__anon649894040402(float& InOutValueA, float InValueB)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Записывает в InOutValueA значение FMath::Min(InOutValueA, InValueB)
```

<a id="sym-593781"></a>

## USoundModulationParameterLPFFrequency::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 151 · function

```
Audio::FModulationParameter USoundModulationParameterLPFFrequency::CreateDefaultParameter()
```

AST · строки 151–158

```
153 Объявляет — UClass* ThisClass = USoundModulationParameterLPFFrequency::StaticClass();
154 Вызывает check(ThisClass)
155 Объявляет — USoundModulationParameterLPFFrequency* ClassDefault = ThisClass->GetDefaultObject<USoundModulationParameterLPFFrequency>();
156 Вызывает check(ClassDefault)
157 Возвращает ClassDefault->CreateParameter()
```

<a id="sym-593782"></a>

## USoundModulationParameterScaled::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 160 · function

```
bool USoundModulationParameterScaled::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–163

```
162 Возвращает true
```

<a id="sym-593783"></a>

## USoundModulationParameterScaled::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 165 · function

```
Audio::FModulationUnitConversionFunction USoundModulationParameterScaled::GetUnitConversionFunction() const
```

AST · строки 165–171

```
167 Возвращает [InUnitMin = UnitMin, InUnitMax = UnitMax](float& InOutValue) { InOutValue = FMath::Lerp(InUnitMin, InUnitMax, InOutValue); }
```

<a id="sym-593784"></a>

## USoundModulationParameterScaled::GetUnitConversionFunction::__anon649894040502

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 168 · function

```
USoundModulationParameterScaled::GetUnitConversionFunction::__anon649894040502(float& InOutValue)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [InUnitMin = UnitMin, InUnitMax = UnitMax]
169 Записывает в InOutValue значение FMath::Lerp(InUnitMin, InUnitMax, InOutValue)
```

<a id="sym-593785"></a>

## USoundModulationParameterScaled::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 173 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterScaled::GetNormalizedConversionFunction() const
```

AST · строки 173–180

```
175 Возвращает [InUnitMin = UnitMin, InUnitMax = UnitMax](float& InOutValue) { const float Denom = FMath::Max(SMALL_NUMBER, InUnitMax - InUnitMin); InOutValue = (InOutValue - InUnitMin) / Denom; }
```

<a id="sym-593786"></a>

## USoundModulationParameterScaled::GetNormalizedConversionFunction::__anon649894040602

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 176 · function

```
USoundModulationParameterScaled::GetNormalizedConversionFunction::__anon649894040602(float& InOutValue)
```

Лямбда AST · строки 176–179

```
175 Захват лямбды — [InUnitMin = UnitMin, InUnitMax = UnitMax]
177 Объявляет — const float Denom = FMath::Max(SMALL_NUMBER, InUnitMax - InUnitMin);
178 Записывает в InOutValue значение (InOutValue - InUnitMin) / Denom
```

<a id="sym-593787"></a>

## USoundModulationParameterScaled::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 182 · function

```
float USoundModulationParameterScaled::GetUnitMin() const
```

AST · строки 182–185

```
184 Возвращает UnitMin
```

<a id="sym-593788"></a>

## USoundModulationParameterScaled::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 187 · function

```
float USoundModulationParameterScaled::GetUnitMax() const
```

AST · строки 187–190

```
189 Возвращает UnitMax
```

<a id="sym-593789"></a>

## USoundModulationParameterBipolar::USoundModulationParameterBipolar

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 192 · function

```
USoundModulationParameterBipolar::USoundModulationParameterBipolar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 192–200

```
193 Инициализирует — : Super(ObjectInitializer)
195 Записывает в Settings.ValueNormalized значение 0.5f
197 Ветка препроцессора — #if WITH_EDITORONLY_DATA
198   Записывает в Settings.ValueUnit значение GetUnitDefault()
```

<a id="sym-593790"></a>

## USoundModulationParameterBipolar::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 202 · function

```
bool USoundModulationParameterBipolar::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–205

```
204 Возвращает true
```

<a id="sym-593791"></a>

## USoundModulationParameterBipolar::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 207 · function

```
Audio::FModulationMixFunction USoundModulationParameterBipolar::GetMixFunction() const
```

AST · строки 207–213

```
209 Возвращает [](float& InOutValueA, float InValueB) { InOutValueA += InValueB - 0.5f; }
```

<a id="sym-593792"></a>

## USoundModulationParameterBipolar::GetMixFunction::__anon649894040702

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 210 · function

```
USoundModulationParameterBipolar::GetMixFunction::__anon649894040702(float& InOutValueA, float InValueB)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — []
211 Обновляет InOutValueA операцией += с InValueB - 0.5f
```

<a id="sym-593793"></a>

## USoundModulationParameterBipolar::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 215 · function

```
Audio::FModulationUnitConversionFunction USoundModulationParameterBipolar::GetUnitConversionFunction() const
```

AST · строки 215–221

```
217 Возвращает [InUnitRange = UnitRange](float& InOutValue) { InOutValue = (InUnitRange * InOutValue) - (0.5f * InUnitRange); }
```

<a id="sym-593794"></a>

## USoundModulationParameterBipolar::GetUnitConversionFunction::__anon649894040802

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 218 · function

```
USoundModulationParameterBipolar::GetUnitConversionFunction::__anon649894040802(float& InOutValue)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [InUnitRange = UnitRange]
219 Записывает в InOutValue значение (InUnitRange * InOutValue) - (0.5f * InUnitRange)
```

<a id="sym-593795"></a>

## USoundModulationParameterBipolar::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 223 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterBipolar::GetNormalizedConversionFunction() const
```

AST · строки 223–229

```
225 Возвращает [InUnitRange = UnitRange](float& InOutValue) { InOutValue = 0.5f + (InOutValue / FMath::Max(InUnitRange, SMALL_NUMBER)); }
```

<a id="sym-593796"></a>

## USoundModulationParameterBipolar::GetNormalizedConversionFunction::__anon649894040902

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 226 · function

```
USoundModulationParameterBipolar::GetNormalizedConversionFunction::__anon649894040902(float& InOutValue)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [InUnitRange = UnitRange]
227 Записывает в InOutValue значение 0.5f + (InOutValue / FMath::Max(InUnitRange, SMALL_NUMBER))
```

<a id="sym-593797"></a>

## USoundModulationParameterBipolar::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 231 · function

```
float USoundModulationParameterBipolar::GetUnitMax() const
```

AST · строки 231–234

```
233 Возвращает UnitRange * 0.5f
```

<a id="sym-593798"></a>

## USoundModulationParameterBipolar::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 236 · function

```
float USoundModulationParameterBipolar::GetUnitMin() const
```

AST · строки 236–239

```
238 Возвращает UnitRange * -0.5f
```

<a id="sym-593799"></a>

## USoundModulationParameterBipolar::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 241 · function

```
Audio::FModulationParameter USoundModulationParameterBipolar::CreateDefaultParameter(float UnitRange)
```

AST · строки 241–258

```
243 Объявляет — UClass* ThisClass = USoundModulationParameterBipolar::StaticClass();
244 Вызывает check(ThisClass)
245 Объявляет — USoundModulationParameterBipolar* ClassDefault = ThisClass->GetDefaultObject<USoundModulationParameterBipolar>();
246 Вызывает check(ClassDefault)
249 Объявляет — const float DefaultRange = ClassDefault->UnitRange;
250 Записывает в ClassDefault->UnitRange значение UnitRange
252 Объявляет — Audio::FModulationParameter DefaultParam = ClassDefault->CreateParameter();
255 Записывает в ClassDefault->UnitRange значение DefaultRange
257 Возвращает DefaultParam
```

<a id="sym-593800"></a>

## USoundModulationParameterVolume::USoundModulationParameterVolume

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 260 · function

```
USoundModulationParameterVolume::USoundModulationParameterVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 260–266

```
261 Инициализирует — : Super(ObjectInitializer)
263 Ветка препроцессора — #if WITH_EDITORONLY_DATA
264   Записывает в Settings.bShowClampOption значение true
```

<a id="sym-593801"></a>

## USoundModulationParameterVolume::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 268 · function

```
bool USoundModulationParameterVolume::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 268–271

```
270 Возвращает true
```

<a id="sym-593802"></a>

## USoundModulationParameterVolume::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 273 · function

```
Audio::FModulationUnitConversionFunction USoundModulationParameterVolume::GetUnitConversionFunction() const
```

AST · строки 273–290

```
275 Возвращает [InUnitMin = GetUnitMin(), InUnitMax = VolumeLimit, bClampToNormalized = IsModulationParameterClamped()](float& InOutValue) { InOutValue = InOutValue > 0.0f ? Audio::ConvertToDecibels(InOutValue) : InUnitMin; if (bClampToNormalized) { InOutValue = FMath::Clamp(InOutValue, InUnitMin, 0.0f); } else { InOutValue = FMath::Clamp(InOutValue, InUnitMin, InUnitMax); } }
```

<a id="sym-593803"></a>

## USoundModulationParameterVolume::GetUnitConversionFunction::__anon649894040a02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 276 · function

```
USoundModulationParameterVolume::GetUnitConversionFunction::__anon649894040a02(float& InOutValue)
```

Лямбда AST · строки 276–289

```
275 Захват лямбды — [InUnitMin = GetUnitMin(), InUnitMax = VolumeLimit, bClampToNormalized = IsModulationParameterClamped()]
277 Записывает в InOutValue значение InOutValue > 0.0f ? Audio::ConvertToDecibels(InOutValue) : InUnitMin
281 Если (bClampToNormalized)
283   Записывает в InOutValue значение FMath::Clamp(InOutValue, InUnitMin, 0.0f)
285 Иначе
287   Записывает в InOutValue значение FMath::Clamp(InOutValue, InUnitMin, InUnitMax)
```

<a id="sym-593804"></a>

## USoundModulationParameterVolume::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 292 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterVolume::GetNormalizedConversionFunction() const
```

AST · строки 292–309

```
294 Возвращает [InUnitMin = GetUnitMin(), InUnitMax = VolumeLimit, bClampToNormalized = IsModulationParameterClamped()](float& InOutValue) { InOutValue = InOutValue < InUnitMin || FMath::IsNearlyEqual(InOutValue, InUnitMin) ? 0.0f : Audio::ConvertToLinear(InOutValue); if (bClampToNormalized) { InOutValue = FMath::Clamp(InOutValue, 0, 1.0f); } else { InOutValue = FMath::Clamp(InOutValue, 0, Audio::ConvertToLinear(InUnitMax)); } }
```

<a id="sym-593805"></a>

## USoundModulationParameterVolume::GetNormalizedConversionFunction::__anon649894040b02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 295 · function

```
USoundModulationParameterVolume::GetNormalizedConversionFunction::__anon649894040b02(float& InOutValue)
```

Лямбда AST · строки 295–308

```
294 Захват лямбды — [InUnitMin = GetUnitMin(), InUnitMax = VolumeLimit, bClampToNormalized = IsModulationParameterClamped()]
296 Записывает в InOutValue значение InOutValue < InUnitMin || FMath::IsNearlyEqual(InOutValue, InUnitMin) ? 0.0f : Audio::ConvertToLinear(InOutValue)
300 Если (bClampToNormalized)
302   Записывает в InOutValue значение FMath::Clamp(InOutValue, 0, 1.0f)
304 Иначе
306   Записывает в InOutValue значение FMath::Clamp(InOutValue, 0, Audio::ConvertToLinear(InUnitMax))
```

<a id="sym-593806"></a>

## USoundModulationParameterVolume::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 311 · function

```
float USoundModulationParameterVolume::GetUnitMin() const
```

AST · строки 311–314

```
313 Возвращает MinVolume
```

<a id="sym-593807"></a>

## USoundModulationParameterVolume::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 316 · function

```
float USoundModulationParameterVolume::GetUnitMax() const
```

AST · строки 316–319

```
318 Возвращает 0.0f
```

<a id="sym-593808"></a>

## USoundModulationParameterVolume::GetNormalizedLimits

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 321 · function

```
TRange<float> USoundModulationParameterVolume::GetNormalizedLimits() const
```

AST · строки 321–324

```
323 Возвращает TRange<float>(0.0f, Audio::ConvertToLinear(VolumeLimit))
```

<a id="sym-593809"></a>

## USoundModulationParameterVolume::CreateDefaultParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 326 · function

```
Audio::FModulationParameter USoundModulationParameterVolume::CreateDefaultParameter(float MinUnitVolume)
```

AST · строки 326–343

```
328 Объявляет — UClass* ThisClass = USoundModulationParameterVolume::StaticClass();
329 Вызывает check(ThisClass)
330 Объявляет — USoundModulationParameterVolume* ClassDefault = ThisClass->GetDefaultObject<USoundModulationParameterVolume>();
331 Вызывает check(ClassDefault)
334 Объявляет — const float DefaultMinVolume = ClassDefault->MinVolume;
335 Записывает в ClassDefault->MinVolume значение MinUnitVolume
337 Объявляет — Audio::FModulationParameter NewParam = ClassDefault->CreateParameter();
340 Записывает в ClassDefault->MinVolume значение DefaultMinVolume
342 Возвращает NewParam
```

<a id="sym-593810"></a>

## USoundModulationParameterVolume::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 346 · function

```
void USoundModulationParameterVolume::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 346–351

```
348 Записывает в VolumeLimit значение FMath::Max(VolumeLimit, MinVolume)
350 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-593811"></a>

## USoundModulationParameterAdditive::USoundModulationParameterAdditive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 354 · function

```
USoundModulationParameterAdditive::USoundModulationParameterAdditive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 354–358

```
355 Инициализирует — : Super(ObjectInitializer)
357 Записывает в Settings.ValueNormalized значение 0.0f
```

<a id="sym-593812"></a>

## USoundModulationParameterAdditive::RequiresUnitConversion

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 360 · function

```
bool USoundModulationParameterAdditive::RequiresUnitConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 360–363

```
362 Возвращает true
```

<a id="sym-593813"></a>

## USoundModulationParameterAdditive::GetMixFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 365 · function

```
Audio::FModulationMixFunction USoundModulationParameterAdditive::GetMixFunction() const
```

AST · строки 365–371

```
367 Возвращает [](float& InOutValueA, float InValueB) { InOutValueA += InValueB; }
```

<a id="sym-593814"></a>

## USoundModulationParameterAdditive::GetMixFunction::__anon649894040c02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 368 · function

```
USoundModulationParameterAdditive::GetMixFunction::__anon649894040c02(float& InOutValueA, float InValueB)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — []
369 Обновляет InOutValueA операцией += с InValueB
```

<a id="sym-593815"></a>

## USoundModulationParameterAdditive::GetUnitConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 373 · function

```
Audio::FModulationUnitConversionFunction USoundModulationParameterAdditive::GetUnitConversionFunction() const
```

AST · строки 373–379

```
375 Возвращает [InUnitMin = UnitMin, InUnitMax = UnitMax](float& InOutValue) { InOutValue = FMath::Lerp(InUnitMin, InUnitMax, InOutValue); }
```

<a id="sym-593816"></a>

## USoundModulationParameterAdditive::GetUnitConversionFunction::__anon649894040d02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 376 · function

```
USoundModulationParameterAdditive::GetUnitConversionFunction::__anon649894040d02(float& InOutValue)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [InUnitMin = UnitMin, InUnitMax = UnitMax]
377 Записывает в InOutValue значение FMath::Lerp(InUnitMin, InUnitMax, InOutValue)
```

<a id="sym-593817"></a>

## USoundModulationParameterAdditive::GetNormalizedConversionFunction

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 381 · function

```
Audio::FModulationNormalizedConversionFunction USoundModulationParameterAdditive::GetNormalizedConversionFunction() const
```

AST · строки 381–388

```
383 Возвращает [InUnitMin = UnitMin, InUnitMax = UnitMax](float& InOutValue) { const float Denom = FMath::Max(SMALL_NUMBER, InUnitMax - InUnitMin); InOutValue = (InOutValue - InUnitMin) / Denom; }
```

<a id="sym-593818"></a>

## USoundModulationParameterAdditive::GetNormalizedConversionFunction::__anon649894040e02

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 384 · function

```
USoundModulationParameterAdditive::GetNormalizedConversionFunction::__anon649894040e02(float& InOutValue)
```

Лямбда AST · строки 384–387

```
383 Захват лямбды — [InUnitMin = UnitMin, InUnitMax = UnitMax]
385 Объявляет — const float Denom = FMath::Max(SMALL_NUMBER, InUnitMax - InUnitMin);
386 Записывает в InOutValue значение (InOutValue - InUnitMin) / Denom
```

<a id="sym-593819"></a>

## USoundModulationParameterAdditive::GetUnitMax

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 390 · function

```
float USoundModulationParameterAdditive::GetUnitMax() const
```

AST · строки 390–393

```
392 Возвращает UnitMax
```

<a id="sym-593820"></a>

## USoundModulationParameterAdditive::GetUnitMin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 395 · function

```
float USoundModulationParameterAdditive::GetUnitMin() const
```

AST · строки 395–398

```
397 Возвращает UnitMin
```

<a id="sym-593821"></a>

## AudioModulation::GetOrRegisterParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 402 · function

```
const Audio::FModulationParameter & AudioModulation::GetOrRegisterParameter(const USoundModulationParameter * InParameter,const FString & InName,const FString & InClassName)
```

Границы Ctags · строки 402–435

```
404 Объявляет — FName ParamName;
405 Если (InParameter)
407   Записывает в ParamName значение InParameter->GetFName()
408   Если (!Audio::IsModulationParameterRegistered(ParamName))
410     Объявляет — TStringBuilder<128> Breadcrumb;
411     Если (InClassName.IsEmpty())
413       Вызывает Breadcrumb.Append(*InName)
415     Иначе
417       Вызывает Breadcrumb.Append(*InClassName).Append(" '").Append(*InName).Append("'")
420     Вызывает UE_LOGF(LogAudioModulation, Display, "Parameter '%ls' not registered.  Registration forced via '%ls'.", *ParamName.ToString(), *Breadcrumb)
425     Вызывает Audio::RegisterModulationParameter(ParamName, InParameter->CreateParameter())
430 Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName))
432   Возвращает *Parameter
434 Возвращает Audio::GetDefaultModulationParameter()
```

<a id="sym-593822"></a>

## AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationParameter.cpp, строка 437 · function

```
AudioModulation::FSoundModulationPluginParameterAssetProxy::FSoundModulationPluginParameterAssetProxy(USoundModulationParameter * InParameter)
```

AST · строки 437–440

```
439 Записывает в Parameter значение GetOrRegisterParameter(InParameter, TEXT("FSoundModulationPluginParameterAssetProxy construction"), FString())
```

<a id="sym-593823"></a>

## USoundModulationPatch::USoundModulationPatch

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 19 · function

```
USoundModulationPatch::USoundModulationPatch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-593824"></a>

## USoundModulationPatch::CreateProxyData

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 24 · function

```
TSharedPtr<Audio::IProxyData> USoundModulationPatch::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 24–28

```
26 Объявляет — using namespace AudioModulation;
27 Возвращает MakeShared<FSoundModulatorAssetProxy>(*this)
```

<a id="sym-593825"></a>

## USoundModulationPatch::CreateProxySettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 30 · function

```
TUniquePtr<Audio::IModulatorSettings> USoundModulationPatch::CreateProxySettings() const
```

AST · строки 30–34

```
32 Объявляет — using namespace AudioModulation;
33 Возвращает TUniquePtr<Audio::IModulatorSettings>(new FModulationPatchSettings(*this))
```

<a id="sym-593826"></a>

## USoundModulationPatch::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 36 · function

```
const Audio::FModulationParameter & USoundModulationPatch::GetOutputParameter() const
```

Границы Ctags · строки 36–39

```
38 Возвращает AudioModulation::GetOrRegisterParameter(PatchSettings.OutputParameter, GetName(), GetClass()->GetName())
```

<a id="sym-593827"></a>

## USoundModulationPatch::PostEditChangeProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 42 · function

```
void USoundModulationPatch::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 42–50

```
44 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.UpdateModulator(*this); })
49 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-593828"></a>

## USoundModulationPatch::PostEditChangeProperty::__anonf5a935930102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 45 · function

```
USoundModulationPatch::PostEditChangeProperty::__anonf5a935930102(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Вызывает OutModulation.UpdateModulator(*this)
```

<a id="sym-593829"></a>

## USoundModulationPatch::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 52 · function

```
void USoundModulationPatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 52–60

```
54 Вызывает AudioModulation::IterateModulationManagers([this](AudioModulation::FAudioModulationManager& OutModulation) { OutModulation.UpdateModulator(*this); })
59 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
```

<a id="sym-593830"></a>

## USoundModulationPatch::PostEditChangeChainProperty::__anonf5a935930202

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 55 · function

```
USoundModulationPatch::PostEditChangeChainProperty::__anonf5a935930202(AudioModulation::FAudioModulationManager& OutModulation)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает OutModulation.UpdateModulator(*this)
```

<a id="sym-593831"></a>

## USoundModulationPatch::Serialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 63 · function

```
void USoundModulationPatch::Serialize(FArchive & Ar)
```

AST · строки 63–74

```
65 Если (Ar.IsLoading())
67   Перебор — for (FSoundControlModulationInput& Input : PatchSettings.Inputs)
69     Вызывает Input.Transform.VersionTableData()
73 Вызывает Super::Serialize(Ar)
```

<a id="sym-593832"></a>

## USoundModulationPatch::PreSave

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 77 · function

```
void USoundModulationPatch::PreSave(FObjectPreSaveContext InSaveContext)
```

Передаёт управление Super::PreSave с аргументами InSaveContext. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Super::PreSave(InSaveContext)
```

<a id="sym-593833"></a>

## FSoundControlModulationInput::FSoundControlModulationInput

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 83 · function

```
FSoundControlModulationInput::FSoundControlModulationInput()
```

AST · строки 83–86

```
84 Инициализирует — : bSampleAndHold(0)
85 Пустое тело функции.
```

<a id="sym-593834"></a>

## FSoundControlModulationInput::GetBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 88 · function

```
const USoundControlBus * FSoundControlModulationInput::GetBus() const
```

AST · строки 88–91

```
90 Возвращает Bus
```

<a id="sym-593835"></a>

## FSoundControlModulationInput::GetBusChecked

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatch.cpp, строка 93 · function

```
const USoundControlBus & FSoundControlModulationInput::GetBusChecked() const
```

Границы Ctags · строки 93–97

```
95 Вызывает check(Bus)
96 Возвращает *Bus
```

<a id="sym-593836"></a>

## AudioModulation::FModulationPatchSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 19 · function

```
Audio::FModulatorTypeId AudioModulation::FModulationPatchSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InModulation) const
```

AST · строки 19–23

```
21 Объявляет — FAudioModulationSystem& ModSystem = static_cast<FAudioModulationManager&>(InModulation).GetSystem();
22 Возвращает ModSystem.RegisterModulator(HandleId, *this)
```

<a id="sym-593837"></a>

## AudioModulation::FModulationInputProxy::FModulationInputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 25 · function

```
AudioModulation::FModulationInputProxy::FModulationInputProxy(FModulationInputSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 25–35

```
26 Инициализирует — : BusHandle(FBusHandle::Create(MoveTemp(InSettings.BusSettings), OutModSystem.RefProxies.Buses, OutModSystem)) , Transform(MoveTemp(InSettings.Transform)) , bSampleAndHold(InSettings.bSampleAndHold)
30 Если (BusHandle.IsValid())
32   Объявляет — const FControlBusProxy& BusProxy = BusHandle.FindProxy();
33   Записывает в ModStageValue значение BusProxy.GetValue()
```

<a id="sym-593838"></a>

## AudioModulation::FModulationOutputProxy::FModulationOutputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 37 · function

```
AudioModulation::FModulationOutputProxy::FModulationOutputProxy(float InDefaultValue,const Audio::FModulationMixFunction & InMixFunction)
```

AST · строки 37–41

```
38 Инициализирует — : MixFunction(InMixFunction) , DefaultValue(InDefaultValue)
40 Пустое тело функции.
```

<a id="sym-593839"></a>

## AudioModulation::FModulationPatchProxy::FModulationPatchProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 43 · function

```
AudioModulation::FModulationPatchProxy::FModulationPatchProxy(FModulationPatchSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 43–46

```
45 Вызывает Init(MoveTemp(InSettings), OutModSystem)
```

<a id="sym-593840"></a>

## AudioModulation::FModulationPatchProxy::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 48 · function

```
void AudioModulation::FModulationPatchProxy::Init(FModulationPatchSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 48–69

```
50 Записывает в bBypass значение InSettings.bBypass
51 Записывает в DefaultValue значение InSettings.OutputParameter.DefaultValue
52 Если (InSettings.OutputParameter.bRequiresConversion)
54   Вызывает InSettings.OutputParameter.NormalizedFunction(DefaultValue)
57 Записывает в bClampOutputToNormalizedRange значение InSettings.OutputParameter.bClampToNormalizedRange
60 Объявляет — const TArray<FModulationInputProxy> CachedProxies = InputProxies;
62 Вызывает InputProxies.Reset()
63 Перебор — for (FModulationInputSettings& Input : InSettings.InputSettings)
65   Вызывает InputProxies.Emplace(MoveTemp(Input), OutModSystem)
68 Записывает в OutputProxy значение FModulationOutputProxy(DefaultValue, MoveTemp(InSettings.OutputParameter.MixFunction))
```

<a id="sym-593841"></a>

## AudioModulation::FModulationPatchProxy::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 71 · function

```
bool AudioModulation::FModulationPatchProxy::IsBypassed() const
```

AST · строки 71–74

```
73 Возвращает bBypass
```

<a id="sym-593842"></a>

## AudioModulation::FModulationPatchProxy::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 76 · function

```
float AudioModulation::FModulationPatchProxy::GetValue() const
```

AST · строки 76–84

```
78 Если (bBypass)
80   Возвращает OutputProxy.DefaultValue
83 Возвращает Value
```

<a id="sym-593843"></a>

## AudioModulation::FModulationPatchProxy::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 86 · function

```
void AudioModulation::FModulationPatchProxy::Update()
```

AST · строки 86–132

```
88 Записывает в Value значение DefaultValue
90 Объявляет — float& OutSampleHold = OutputProxy.SampleAndHoldValue;
91 Если (!OutputProxy.bInitialized)
93   Записывает в OutSampleHold значение DefaultValue
94   Записывает в OutputProxy.bInitialized значение true
97 Перебор — for (FModulationInputProxy& Input : InputProxies)
99   Если (Input.bSampleAndHold)
101     Если (!OutputProxy.bInitialized && Input.BusHandle.IsValid())
103       Объявляет — const FControlBusProxy& BusProxy = Input.BusHandle.FindProxy();
104       Если (!BusProxy.IsBypassed())
106         Записывает в Input.ModStageValue значение BusProxy.GetValue()
107         Вызывает Input.Transform.Apply(Input.ModStageValue)
108         Вызывает OutputProxy.MixFunction(OutSampleHold, Input.ModStageValue)
112   Иначе
114     Если (Input.BusHandle.IsValid())
116       Объявляет — const FControlBusProxy& BusProxy = Input.BusHandle.FindProxy();
117       Если (!BusProxy.IsBypassed())
119         Записывает в Input.ModStageValue значение BusProxy.GetValue()
120         Вызывает Input.Transform.Apply(Input.ModStageValue)
121         Вызывает OutputProxy.MixFunction(Value, Input.ModStageValue)
127 Вызывает OutputProxy.MixFunction(Value, OutSampleHold)
128 Если (bClampOutputToNormalizedRange)
130   Записывает в Value значение FMath::Clamp(Value, 0.0f, 1.0f)
```

<a id="sym-593844"></a>

## AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 134 · function

```
AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy()
```

AST · строки 134–138

```
135 Инициализирует — : TModulatorProxyRefType() , FModulationPatchProxy()
137 Пустое тело функции.
```

<a id="sym-593845"></a>

## AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 140 · function

```
AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy(FModulationPatchSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

AST · строки 140–144

```
141 Инициализирует — : TModulatorProxyRefType(InSettings.GetPath(), InSettings.GetId(), OutModSystem) , FModulationPatchProxy(MoveTemp(InSettings), OutModSystem)
143 Пустое тело функции.
```

<a id="sym-593846"></a>

## AudioModulation::FModulationPatchRefProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.cpp, строка 146 · function

```
FModulationPatchRefProxy & AudioModulation::FModulationPatchRefProxy::operator =(FModulationPatchSettings && InSettings)
```

Границы Ctags · строки 146–151

```
148 Вызывает check(ModSystem)
149 Вызывает Init(MoveTemp(InSettings), *ModSystem)
150 Возвращает *this
```

<a id="sym-593847"></a>

## AudioModulation::FModulationInputSettings::FModulationInputSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 28 · function

```
AudioModulation::FModulationInputSettings::FModulationInputSettings(const FSoundControlModulationInput & InInput)
```

AST · строки 28–33

```
29 Инициализирует — : BusSettings(InInput.GetBusChecked()) , Transform(InInput.Transform) , bSampleAndHold(InInput.bSampleAndHold)
32 Пустое тело функции.
```

<a id="sym-593848"></a>

## AudioModulation::FModulationInputSettings::FModulationInputSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 35 · function

```
AudioModulation::FModulationInputSettings::FModulationInputSettings(FSoundControlModulationInput && InInput)
```

AST · строки 35–40

```
36 Инициализирует — : BusSettings(InInput.GetBusChecked()) , Transform(MoveTemp(InInput.Transform)) , bSampleAndHold(InInput.bSampleAndHold)
39 Пустое тело функции.
```

<a id="sym-593849"></a>

## AudioModulation::FModulationInputProxy::FModulationInputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 47 · prototype

```
AudioModulation::FModulationInputProxy::FModulationInputProxy()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593850"></a>

## AudioModulation::FModulationInputProxy::FModulationInputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 48 · prototype

```
AudioModulation::FModulationInputProxy::FModulationInputProxy(FModulationInputSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593837)

<a id="sym-593851"></a>

## AudioModulation::FModulationOutputProxy::FModulationOutputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 62 · prototype

```
AudioModulation::FModulationOutputProxy::FModulationOutputProxy()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593852"></a>

## AudioModulation::FModulationOutputProxy::FModulationOutputProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 63 · prototype

```
AudioModulation::FModulationOutputProxy::FModulationOutputProxy(float InDefaultValue,const Audio::FModulationMixFunction & InMixFunction)
```

[Разбор связанной реализации](symbols-0594.md#sym-593838)

<a id="sym-593853"></a>

## AudioModulation::FModulationPatchSettings::FModulationPatchSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 85 · prototype

```
AudioModulation::FModulationPatchSettings::FModulationPatchSettings()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593854"></a>

## AudioModulation::FModulationPatchSettings::FModulationPatchSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 86 · prototype

```
AudioModulation::FModulationPatchSettings::FModulationPatchSettings(const FModulationPatchSettings & InPatchSettings)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593855"></a>

## AudioModulation::FModulationPatchSettings::FModulationPatchSettings

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 88 · function

```
AudioModulation::FModulationPatchSettings::FModulationPatchSettings(const USoundModulationPatch & InPatch)
```

AST · строки 88–105

```
89 Инициализирует — : TModulatorBase<FPatchId>(InPatch.GetPathName(), InPatch.GetUniqueID()) , bBypass(InPatch.PatchSettings.bBypass) , OutputParameter(InPatch.GetOutputParameter())
93 Перебор — for (const FSoundControlModulationInput& Input : InPatch.PatchSettings.Inputs)
95   Если (Input.Bus)
97     Объявляет — FModulationInputSettings NewInputSettings(Input);
100     Вызывает NewInputSettings.Transform.CacheCurve()
102     Вызывает InputSettings.Add(MoveTemp(NewInputSettings))
```

<a id="sym-593856"></a>

## AudioModulation::FModulationPatchSettings::Clone

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 107 · function

```
TUniquePtr<IModulatorSettings> AudioModulation::FModulationPatchSettings::Clone() const
```

AST · строки 107–110

```
109 Возвращает TUniquePtr<IModulatorSettings>(new FModulationPatchSettings(*this))
```

<a id="sym-593857"></a>

## AudioModulation::FModulationPatchSettings::GetModulatorId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 112 · function

```
Audio::FModulatorId AudioModulation::FModulationPatchSettings::GetModulatorId() const
```

AST · строки 112–115

```
114 Возвращает static_cast<Audio::FModulatorId>(GetId())
```

<a id="sym-593858"></a>

## AudioModulation::FModulationPatchSettings::GetOutputParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 117 · function

```
const Audio::FModulationParameter & AudioModulation::FModulationPatchSettings::GetOutputParameter() const
```

Границы Ctags · строки 117–120

```
119 Возвращает OutputParameter
```

<a id="sym-593859"></a>

## AudioModulation::FModulationPatchSettings::Register

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 122 · prototype

```
Audio::FModulatorTypeId AudioModulation::FModulationPatchSettings::Register(Audio::FModulatorHandleId HandleId,IAudioModulationManager & InAudioModulation) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593836)

<a id="sym-593860"></a>

## AudioModulation::FModulationPatchProxy::FModulationPatchProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 128 · prototype

```
AudioModulation::FModulationPatchProxy::FModulationPatchProxy()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593861"></a>

## AudioModulation::FModulationPatchProxy::FModulationPatchProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 129 · prototype

```
AudioModulation::FModulationPatchProxy::FModulationPatchProxy(FModulationPatchSettings && InSettings,FAudioModulationSystem & InModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593839)

<a id="sym-593862"></a>

## AudioModulation::FModulationPatchProxy::IsBypassed

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 132 · prototype

```
bool AudioModulation::FModulationPatchProxy::IsBypassed() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593841)

Комментарий исходника

```
Whether or not the patch is bypassed (effectively just returning the default value)
```

<a id="sym-593863"></a>

## AudioModulation::FModulationPatchProxy::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 135 · prototype

```
float AudioModulation::FModulationPatchProxy::GetValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593842)

Комментарий исходника

```
Returns the value of the patch
```

<a id="sym-593864"></a>

## AudioModulation::FModulationPatchProxy::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 138 · prototype

```
void AudioModulation::FModulationPatchProxy::Update()
```

[Разбор связанной реализации](symbols-0594.md#sym-593843)

Комментарий исходника

```
Updates the patch value
```

<a id="sym-593865"></a>

## AudioModulation::FModulationPatchProxy::Init

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 141 · prototype

```
void AudioModulation::FModulationPatchProxy::Init(FModulationPatchSettings && InSettings,FAudioModulationSystem & InModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593840)

<a id="sym-593866"></a>

## AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 168 · prototype

```
AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy()
```

[Разбор связанной реализации](symbols-0594.md#sym-593844)

<a id="sym-593867"></a>

## AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 169 · prototype

```
AudioModulation::FModulationPatchRefProxy::FModulationPatchRefProxy(FModulationPatchSettings && InSettings,FAudioModulationSystem & OutModSystem)
```

[Разбор связанной реализации](symbols-0594.md#sym-593845)

<a id="sym-593868"></a>

## AudioModulation::FModulationPatchRefProxy::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationPatchProxy.h, строка 171 · prototype

```
FModulationPatchRefProxy & AudioModulation::FModulationPatchRefProxy::operator =(FModulationPatchSettings && InSettings)
```

[Разбор связанной реализации](symbols-0594.md#sym-593846)

<a id="sym-593869"></a>

## AudioModulation::TProxyHandle::IsValid

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 24 · function

```
bool AudioModulation::TProxyHandle::IsValid() const
```

AST · строки 24–27

```
26 Возвращает static_cast<uint32>(Id) != INDEX_NONE
```

<a id="sym-593870"></a>

## AudioModulation::TProxyHandle::GetId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 29 · function

```
IdType AudioModulation::TProxyHandle::GetId() const
```

AST · строки 29–32

```
31 Возвращает Id
```

<a id="sym-593871"></a>

## AudioModulation::TProxyHandle::FindProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 34 · function

```
ProxyType & AudioModulation::TProxyHandle::FindProxy()
```

Границы Ctags · строки 34–40

```
36 Вызывает check(IsValid())
37 Вызывает check(ProxyMap)
39 Возвращает ProxyMap->FindChecked(Id)
```

<a id="sym-593872"></a>

## AudioModulation::TProxyHandle::FindProxy

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 42 · function

```
const ProxyType & AudioModulation::TProxyHandle::FindProxy() const
```

Границы Ctags · строки 42–48

```
44 Вызывает check(IsValid())
45 Вызывает check(ProxyMap)
47 Возвращает ProxyMap->FindChecked(Id)
```

<a id="sym-593873"></a>

## AudioModulation::GetTypeHash

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 50 · function

```
uint32 AudioModulation::GetTypeHash(const TProxyHandle<IdType,ProxyType,ProxySettings> & InHandle)
```

AST · строки 50–53

```
52 Возвращает static_cast<uint32>(InHandle.Id)
```

<a id="sym-593874"></a>

## AudioModulation::TProxyHandle::TProxyHandle

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 55 · function

```
AudioModulation::TProxyHandle::TProxyHandle()
```

AST · строки 55–59

```
56 Инициализирует — : Id(static_cast<IdType>(INDEX_NONE)) , ProxyMap(nullptr)
58 Пустое тело функции.
```

<a id="sym-593875"></a>

## AudioModulation::TProxyHandle::TProxyHandle

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 61 · function

```
AudioModulation::TProxyHandle::TProxyHandle(IdType InId,TMap<IdType,ProxyType> & InProxyMap)
```

AST · строки 61–70

```
62 Инициализирует — : Id(InId) , ProxyMap(&InProxyMap)
65 Если (IsValid())
67   Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(Id);
68   Вызывает Proxy.IncRef()
```

<a id="sym-593876"></a>

## AudioModulation::TProxyHandle::TProxyHandle

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 72 · function

```
AudioModulation::TProxyHandle::TProxyHandle(const TProxyHandle & InHandle)
```

AST · строки 72–81

```
73 Инициализирует — : Id(InHandle.Id) , ProxyMap(InHandle.ProxyMap)
76 Если (IsValid())
78   Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(Id);
79   Вызывает Proxy.IncRef()
```

<a id="sym-593877"></a>

## AudioModulation::TProxyHandle::TProxyHandle

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 83 · function

```
AudioModulation::TProxyHandle::TProxyHandle(TProxyHandle && InHandle)
```

AST · строки 83–90

```
84 Инициализирует — : Id(InHandle.Id) , ProxyMap(InHandle.ProxyMap)
88 Записывает в InHandle.Id значение static_cast<IdType>(INDEX_NONE)
89 Записывает в InHandle.ProxyMap значение nullptr
```

<a id="sym-593878"></a>

## AudioModulation::TProxyHandle::~TProxyHandle

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 92 · function

```
AudioModulation::TProxyHandle::~TProxyHandle()
```

AST · строки 92–110

```
94 Если (!ProxyMap || !IsValid())
96   Завершает вызов без значения
99 Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(Id);
100 Объявляет — const uint32 RefCount = Proxy.DecRef();
101 Если (RefCount == 0)
103   Ветка препроцессора — #if UE_BUILD_SHIPPING
104     Вызывает UE_LOGF(LogAudioModulation, Verbose, "Proxy released: Id '%u'.", Id)
105     Ветка препроцессора — #else // UE_BUILD_SHIPPING
106       Вызывает UE_LOGF(LogAudioModulation, Verbose, "Proxy '%ls' released: Id '%u'.", *Proxy.GetName().ToString(), Id)
108   Вызывает ProxyMap->Remove(Id)
```

<a id="sym-593879"></a>

## AudioModulation::TProxyHandle::Get

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 115 · function

```
TProxyHandle<IdType,ProxyType,ProxySettings> AudioModulation::TProxyHandle::Get(const IdType ObjectId,TMap<IdType,ProxyType> & OutProxyMap)
```

AST · строки 115–124

```
117 Если (ProxyType* Proxy = OutProxyMap.Find(ObjectId))
119   Вызывает check(Proxy->ModSystem)
120   Возвращает TProxyHandle<IdType, ProxyType, ProxySettings>(ObjectId, OutProxyMap)
123 Возвращает TProxyHandle<IdType, ProxyType, ProxySettings>()
```

<a id="sym-593880"></a>

## AudioModulation::TProxyHandle::Create

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 129 · function

```
TProxyHandle<IdType,ProxyType,ProxySettings> AudioModulation::TProxyHandle::Create(ProxySettings && InSettings,TMap<IdType,ProxyType> & OutProxyMap,FAudioModulationSystem & OutModSystem)
```

AST · строки 129–142

```
131 Объявляет — const IdType ObjectId = static_cast<IdType>(InSettings.GetId());
133 Объявляет — TProxyHandle<IdType, ProxyType, ProxySettings> NewHandle = Get(InSettings.GetId(), OutProxyMap);
134 Если (!NewHandle.IsValid())
136   Вызывает UE_LOGF(LogAudioModulation, Verbose, "Proxy created: Id '%u' for object '%ls'.", ObjectId, *InSettings.GetName().ToString())
137   Вызывает OutProxyMap.Add(ObjectId, ProxyType(MoveTemp(InSettings), OutModSystem))
138   Записывает в NewHandle значение TProxyHandle<IdType, ProxyType, ProxySettings>(ObjectId, OutProxyMap)
141 Возвращает NewHandle
```

<a id="sym-593881"></a>

## AudioModulation::TProxyHandle::Create

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 144 · function

```
TProxyHandle<IdType,ProxyType,ProxySettings> AudioModulation::TProxyHandle::Create(ProxySettings && InSettings,TMap<IdType,ProxyType> & OutProxyMap,FAudioModulationSystem & OutModSystem,TFunction<void (ProxyType &)> OnCreateProxy)
```

AST · строки 144–157

```
146 Объявляет — const IdType ObjectId = static_cast<IdType>(InSettings.GetId());
147 Объявляет — TProxyHandle<IdType, ProxyType, ProxySettings> NewHandle = Get(InSettings.GetId(), OutProxyMap);
148 Если (!NewHandle.IsValid())
150   Вызывает UE_LOGF(LogAudioModulation, Verbose, "Proxy created: Id '%u' for object '%ls'.", NewHandle.Id, *InSettings.GetName())
151   Вызывает OutProxyMap.Add(ObjectId, ProxyType(MoveTemp(InSettings), OutModSystem))
152   Записывает в NewHandle значение TProxyHandle<IdType, ProxyType, ProxySettings>(ObjectId, OutProxyMap)
153   Вызывает OnCreateProxy(NewHandle.FindProxy())
156 Возвращает NewHandle
```

<a id="sym-593882"></a>

## AudioModulation::TProxyHandle::operator ==

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 159 · function

```
bool AudioModulation::TProxyHandle::operator ==(const TProxyHandle<IdType,ProxyType,ProxySettings> & InHandle) const
```

Результат определяет оператор == для левого операнда InHandle.Id и правого операнда Id.

AST · строки 159–162

```
161 Возвращает InHandle.Id == Id
```

<a id="sym-593883"></a>

## AudioModulation::TProxyHandle::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 164 · function

```
TProxyHandle<IdType,ProxyType,ProxySettings> & AudioModulation::TProxyHandle::operator =(const TProxyHandle<IdType,ProxyType,ProxySettings> & InHandle)
```

Границы Ctags · строки 164–191

```
167 Объявляет — ProxyType* ProxyToDecRef = nullptr;
168 Если (IsValid())
170   Записывает в ProxyToDecRef значение &ProxyMap->FindChecked(Id)
174 Записывает в Id значение InHandle.Id
175 Записывает в ProxyMap значение InHandle.ProxyMap
178 Если (IsValid())
180   Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(Id);
181   Вызывает Proxy.IncRef()
185 Если (ProxyToDecRef)
187   Вызывает ProxyToDecRef->DecRef()
190 Возвращает *this
```

<a id="sym-593884"></a>

## AudioModulation::TProxyHandle::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 193 · function

```
TProxyHandle<IdType,ProxyType,ProxySettings> & AudioModulation::TProxyHandle::operator =(TProxyHandle<IdType,ProxyType,ProxySettings> && InHandle)
```

Границы Ctags · строки 193–229

```
196 Объявляет — ProxyType* ProxyToDecRef = nullptr;
197 Если (IsValid())
199   Записывает в ProxyToDecRef значение &ProxyMap->FindChecked(Id)
203 Записывает в Id значение InHandle.Id
204 Записывает в ProxyMap значение InHandle.ProxyMap
207 Если (IsValid())
209   Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(Id);
210   Вызывает Proxy.IncRef()
214 Если (ProxyToDecRef)
216   Вызывает ProxyToDecRef->DecRef()
220 Если (InHandle.IsValid())
222   Объявляет — ProxyType& Proxy = ProxyMap->FindChecked(InHandle.Id);
223   Вызывает Proxy.DecRef()
225 Записывает в InHandle.Id значение static_cast<IdType>(INDEX_NONE)
226 Записывает в InHandle.ProxyMap значение nullptr
228 Возвращает *this
```

<a id="sym-593885"></a>

## AudioModulation::TModulatorBase::ResolveName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 238 · function

```
FString AudioModulation::TModulatorBase::ResolveName(const FString & InNamePath)
```

AST · строки 238–257

```
240 Объявляет — const FSoftObjectPath SoftObjectPath = FSoftObjectPath(InNamePath);
242 Если (SoftObjectPath.IsAsset())
244   Возвращает SoftObjectPath.GetAssetName()
246 Иначе
246   Если (SoftObjectPath.IsSubobject())
248     Объявляет — FString Left;
249     Объявляет — FString Right;
250     Если (SoftObjectPath.GetSubPathString().Split(".", &Left, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
252       Возвращает Right
256 Возвращает InNamePath
```

<a id="sym-593886"></a>

## AudioModulation::TModulatorBase::TModulatorBase

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 268 · function

```
AudioModulation::TModulatorBase::TModulatorBase()
```

AST · строки 268–271

```
269 Инициализирует — : Id(static_cast<IdType>(INDEX_NONE))
270 Пустое тело функции.
```

<a id="sym-593887"></a>

## AudioModulation::TModulatorBase::TModulatorBase

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 273 · function

```
AudioModulation::TModulatorBase::TModulatorBase(const FName InPath,const uint32 InId)
```

Границы Ctags · строки 273–280

```
279 Пустое тело функции.
```

<a id="sym-593888"></a>

## AudioModulation::TModulatorBase::TModulatorBase

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 282 · function

```
AudioModulation::TModulatorBase::TModulatorBase(const FString & InPath,const uint32 InId)
```

AST · строки 282–289

```
283 Инициализирует — : Id(static_cast<IdType>(InId)) #if !UE_BUILD_SHIPPING , Name(ResolveName(InPath)) , Path(InPath)
288 Пустое тело функции.
```

<a id="sym-593889"></a>

## AudioModulation::TModulatorBase::~TModulatorBase

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 291 · prototype

```
AudioModulation::TModulatorBase::~TModulatorBase()
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-593890"></a>

## AudioModulation::TModulatorBase::GetId

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 293 · function

```
IdType AudioModulation::TModulatorBase::GetId() const
```

AST · строки 293–296

```
295 Возвращает Id
```

<a id="sym-593891"></a>

## AudioModulation::TModulatorBase::GetName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 300 · function

```
const FName & AudioModulation::TModulatorBase::GetName() const
```

Границы Ctags · строки 300–307

```
302 Ветка препроцессора — #if UE_BUILD_SHIPPING
303   Объявляет — static FName Name;
306 Возвращает Name
```

<a id="sym-593892"></a>

## AudioModulation::TModulatorBase::GetPath

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 311 · function

```
const FName & AudioModulation::TModulatorBase::GetPath() const
```

Границы Ctags · строки 311–318

```
313 Ветка препроцессора — #if UE_BUILD_SHIPPING
314   Объявляет — static FName Path;
317 Возвращает Path
```

<a id="sym-593893"></a>

## AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 329 · function

```
AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType()
```

AST · строки 329–334

```
330 Инициализирует — : TModulatorBase<IdType>() , RefCount(0) , ModSystem(nullptr)
333 Пустое тело функции.
```

<a id="sym-593894"></a>

## AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 336 · function

```
AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType(const FName & InPath,const uint32 InId,FAudioModulationSystem & OutModSystem)
```

AST · строки 336–341

```
337 Инициализирует — : TModulatorBase<IdType>(InPath, InId) , RefCount(0) , ModSystem(&OutModSystem)
340 Пустое тело функции.
```

<a id="sym-593895"></a>

## AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 343 · function

```
AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType(const TModulatorProxyRefType & InProxyRef)
```

AST · строки 343–348

```
344 Инициализирует — : TModulatorBase<IdType>(InProxyRef.GetPath(), InProxyRef.GetId()) , RefCount(InProxyRef.RefCount) , ModSystem(InProxyRef.ModSystem)
347 Пустое тело функции.
```

<a id="sym-593896"></a>

## AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 350 · function

```
AudioModulation::TModulatorProxyRefType::TModulatorProxyRefType(TModulatorProxyRefType && InProxyRef)
```

AST · строки 350–357

```
351 Инициализирует — : TModulatorBase<IdType>(InProxyRef.GetPath(), InProxyRef.GetId()) , RefCount(InProxyRef.RefCount) , ModSystem(InProxyRef.ModSystem)
355 Записывает в InProxyRef.RefCount значение 0
356 Записывает в InProxyRef.ModSystem значение nullptr
```

<a id="sym-593897"></a>

## AudioModulation::TModulatorProxyRefType::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 359 · function

```
TModulatorProxyRefType & AudioModulation::TModulatorProxyRefType::operator =(const TModulatorProxyRefType & InOther)
```

Границы Ctags · строки 359–364

```
361 Записывает в RefCount значение InOther.RefCount
362 Записывает в ModSystem значение InOther.ModSystem
363 Возвращает *this
```

<a id="sym-593898"></a>

## AudioModulation::TModulatorProxyRefType::operator =

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 366 · function

```
TModulatorProxyRefType & AudioModulation::TModulatorProxyRefType::operator =(TModulatorProxyRefType && InOther)
```

Границы Ctags · строки 366–375

```
368 Записывает в RefCount значение InOther.RefCount
369 Записывает в ModSystem значение InOther.ModSystem
371 Записывает в InOther.RefCount значение 0
372 Записывает в InOther.ModSystem значение nullptr
374 Возвращает *this
```

<a id="sym-593899"></a>

## AudioModulation::TModulatorProxyRefType::~TModulatorProxyRefType

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 377 · function

```
AudioModulation::TModulatorProxyRefType::~TModulatorProxyRefType()
```

Передаёт управление check с аргументами RefCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает check(RefCount == 0)
```

<a id="sym-593900"></a>

## AudioModulation::TModulatorProxyRefType::GetRefCount

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 382 · function

```
uint32 AudioModulation::TModulatorProxyRefType::GetRefCount() const
```

AST · строки 382–385

```
384 Возвращает RefCount
```

<a id="sym-593901"></a>

## AudioModulation::TModulatorProxyRefType::IncRef

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 388 · function

```
void AudioModulation::TModulatorProxyRefType::IncRef()
```

AST · строки 388–391

```
390 Операция — RefCount++
```

<a id="sym-593902"></a>

## AudioModulation::TModulatorProxyRefType::DecRef

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationProxy.h, строка 393 · function

```
uint32 AudioModulation::TModulatorProxyRefType::DecRef()
```

AST · строки 393–399

```
395 Вызывает check(RefCount != 0)
397 Операция — RefCount--
398 Возвращает RefCount
```

<a id="sym-593903"></a>

## FSoundModulationMixValue::FSoundModulationMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 9 · function

```
FSoundModulationMixValue::FSoundModulationMixValue(float InValue,float InAttackTime,float InReleaseTime)
```

AST · строки 9–16

```
10 Инициализирует — : TargetValue(InValue) , AttackTime(InAttackTime) , ReleaseTime(InReleaseTime) , Value(InValue) , ActiveFade(EActiveFade::Attack)
15 Пустое тело функции.
```

<a id="sym-593904"></a>

## FSoundModulationMixValue::SetActiveFade

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 18 · function

```
void FSoundModulationMixValue::SetActiveFade(EActiveFade InActiveFade,float InFadeTime)
```

AST · строки 18–76

```
21 Если (ActiveFade != EActiveFade::Override)
23   Если (InActiveFade == ActiveFade)
25     Завершает вызов без значения
29 Записывает в ActiveFade значение InActiveFade
30 Выбор ветви — switch (ActiveFade)
32   Ветка EActiveFade::Attack
34     Если (InFadeTime > 0.0f)
36       Записывает в AttackTime значение InFadeTime
38     Записывает в LerpTime значение AttackTime
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EActiveFade::Release
44     Если (InFadeTime > 0.0f)
46       Записывает в ReleaseTime значение InFadeTime
48     Записывает в LerpTime значение ReleaseTime
50     Выходит из ближайшего цикла или switch — break;
52   Ветка EActiveFade::Override
53   Ветка default
55     Если (InFadeTime > 0.0f || FMath::IsNearlyZero(InFadeTime))
57       Записывает в LerpTime значение InFadeTime
60     Иначе
60       Если (LerpTime < 0.0f)
62         Если (ensureAlwaysMsgf(AttackTime >= 0.0f, TEXT("Lerp time must be non-negative if attack time not set and overriding.")))
64           Записывает в LerpTime значение AttackTime
66         Иначе
68           Записывает в LerpTime значение 0.0f
71     Выходит из ближайшего цикла или switch — break;
75 Вызывает UpdateDelta()
```

<a id="sym-593905"></a>

## FSoundModulationMixValue::SetCurrentValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 78 · function

```
void FSoundModulationMixValue::SetCurrentValue(float InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в Value значение InValue
```

<a id="sym-593906"></a>

## FSoundModulationMixValue::GetCurrentValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 83 · function

```
float FSoundModulationMixValue::GetCurrentValue() const
```

AST · строки 83–94

```
85 Если (LerpTime > 0.0f)
87   Возвращает Value
93 Возвращает TargetValue
```

<a id="sym-593907"></a>

## FSoundModulationMixValue::Update

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 96 · function

```
void FSoundModulationMixValue::Update(double InElapsed)
```

AST · строки 96–114

```
98 Если (!FMath::IsNearlyEqual(LastTarget, TargetValue))
100   Вызывает UpdateDelta()
103 Если (Value < TargetValue)
105   Записывает в Value значение static_cast<float>(Value + (Delta * InElapsed))
106   Записывает в Value значение FMath::Min(Value, TargetValue)
108 Иначе
108   Если (Value > TargetValue)
110     Записывает в Value значение static_cast<float>(Value - (Delta * InElapsed))
111     Записывает в Value значение FMath::Max(Value, TargetValue)
```

<a id="sym-593908"></a>

## FSoundModulationMixValue::UpdateDelta

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulationValue.cpp, строка 116 · function

```
void FSoundModulationMixValue::UpdateDelta()
```

AST · строки 116–142

```
119 Если (LerpTime < 0.0f)
121   Если (ensureAlwaysMsgf(ActiveFade == EActiveFade::Attack, TEXT("Lerp time must be non-negative if not attacking.")))
123     Записывает в LerpTime значение AttackTime
125   Иначе
127     Записывает в LerpTime значение 0.0f
131 Если (LerpTime > 0.0f)
133   Записывает в Delta значение FMath::Abs(Value - TargetValue) / LerpTime
135 Иначе
137   Записывает в Delta значение 0.0f
138   Записывает в Value значение TargetValue
141 Записывает в LastTarget значение TargetValue
```

<a id="sym-593909"></a>

## AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulatorAsset.cpp, строка 13 · function

```
AudioModulation::FSoundModulatorAsset::FSoundModulatorAsset(const TSharedPtr<Audio::IProxyData> & InProxyPtr)
```

AST · строки 13–25

```
15 Если (!InProxyPtr.IsValid())
17   Завершает вызов без значения
20 Если (ensure(InProxyPtr->CheckTypeCast<FSoundModulatorAssetProxy>()))
22   Объявляет — FSoundModulatorAssetProxy* ModulatorProxy = static_cast<FSoundModulatorAssetProxy*>(InProxyPtr.Get());
23   Записывает в Proxy значение MakeShared<FSoundModulatorAssetProxy, ESPMode::ThreadSafe>(*ModulatorProxy)
```

<a id="sym-593910"></a>

## AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/SoundModulatorAsset.cpp, строка 27 · function

```
AudioModulation::FSoundModulationParameterAsset::FSoundModulationParameterAsset(const TSharedPtr<Audio::IProxyData> & InProxyPtr)
```

AST · строки 27–41

```
29 Если (!InProxyPtr.IsValid())
31   Завершает вызов без значения
34 Если (ensure(InProxyPtr->CheckTypeCast<FSoundModulationParameterAssetProxy>()))
36   Объявляет — FSoundModulationParameterAssetProxy* ParamProxy = static_cast<FSoundModulationParameterAssetProxy*>(InProxyPtr.Get());
37   Вызывает check(ParamProxy)
39   Записывает в Proxy значение MakeShared<FSoundModulationParameterAssetProxy, ESPMode::ThreadSafe>(*ParamProxy)
```

<a id="sym-593911"></a>

## UE::MovieScene::Tests::FMovieSceneControlBusSimpleTest::RunTest

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Tests/MovieSceneControlBusTests.cpp, строка 29 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneControlBusSimpleTest,"System.Engine.AudioModulation.ControlBusTrack.SimpleParameterUpdate",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::MovieScene::Tests::FMovieSceneControlBusSimpleTest::RunTest(const FString & Parameters)
```

AST · строки 29–152

```
32 Объявляет — ULevelSequence* Sequence = NewObject<ULevelSequence>(GetTransientPackage());
33 Вызывает UTEST_NOT_NULL(TEXT("Failed to create level sequence."), Sequence)
35 Вызывает Sequence->Initialize()
37 Объявляет — USoundModulationParameterVolume* Param = NewObject<USoundModulationParameterVolume>( GetTransientPackage(), NAME_None, RF_Transient);
39 Вызывает UTEST_NOT_NULL(TEXT("Failed to create modulation parameter."), Param)
41 Объявляет — USoundControlBus* ControlBus = NewObject<USoundControlBus>(Sequence, TEXT("TestControlBus"), RF_Transient);
42 Вызывает UTEST_NOT_NULL(TEXT("Failed to create control bus."), ControlBus)
44 Записывает в ControlBus->Parameter значение Param
46 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
47 Вызывает UTEST_NOT_NULL(TEXT("Failed to get MovieScene."), MovieScene)
49 Объявляет — ULevelSequencePlayer* Player = NewObject<ULevelSequencePlayer>(GetTransientPackage());
50 Вызывает UTEST_NOT_NULL(TEXT("Failed to create player."), Player)
53 Объявляет — int32 StartTick = 0;
54 Объявляет — int32 TickRes = 60000;
55 Объявляет — int32 DurationTicks = TickRes * 10;
56 Объявляет — int32 DisplayRate = 30;
58 Вызывает MovieScene->SetDisplayRate(FFrameRate(DisplayRate, 1))
59 Вызывает MovieScene->SetTickResolutionDirectly(FFrameRate(TickRes, 1))
60 Вызывает MovieScene->SetPlaybackRange(FFrameNumber(StartTick), DurationTicks)
62 Вызывает MovieScene->Modify()
65 Объявляет — UMovieSceneAudioControlBusTrack* BusTrack = Cast<UMovieSceneAudioControlBusTrack>(MovieScene->AddTrack(UMovieSceneAudioControlBusTrack::StaticClass()));
66 Вызывает UTEST_NOT_NULL(TEXT("Failed to add control bus track."), BusTrack)
68 Объявляет — UMovieSceneAudioControlBusSection* Section = Cast<UMovieSceneAudioControlBusSection>(BusTrack->AddNewControlBus(ControlBus));
69 Вызывает UTEST_NOT_NULL(TEXT("Failed to add control bus section."), Section)
71 Вызывает Section->BusValue.SetDefault(0.0f)
74 Объявляет — FPreviewScene PreviewScene(FPreviewScene::ConstructionValues().AllowAudioPlayback(true));
75 Объявляет — UWorld* TestWorld = PreviewScene.GetWorld();
78 Объявляет — FAudioDeviceParams Params = FAudioDeviceManager::Get()->GetDefaultParamsForNewWorld();
79 Записывает в Params.AssociatedWorld значение TestWorld
80 Объявляет — FAudioDeviceHandle Handle = FAudioDeviceManager::Get()->RequestAudioDevice(Params);
81 Вызывает TestWorld->SetAudioDevice(Handle)
84 Объявляет — AudioModulation::FAudioModulationManager* ModSystem = UAudioModulationStatics::GetModulation(TestWorld);
86 Вызывает UTEST_NOT_NULL(TEXT("ModSystem not created"), ModSystem)
89 Объявляет — TArray<FFrameNumber> FrameTimes = { FFrameNumber(0), FFrameNumber(DurationTicks) };
90 Объявляет — TArray<FMovieSceneFloatValue> FrameValues = { FMovieSceneFloatValue(0.0f), FMovieSceneFloatValue(-60.0f) };
91 Вызывает Section->BusValue.Set(FrameTimes, FrameValues)
94 Вызывает Player->InitializeForTick(TestWorld)
95 Вызывает Player->Initialize(Sequence, TestWorld->PersistentLevel, FLevelSequenceCameraSettings{})
97 Объявляет — FMovieSceneRootEvaluationTemplateInstance& EvalTemplate = Player->GetEvaluationTemplate();
99 Объявляет — FRootInstanceHandle RootHandle = EvalTemplate.GetRootInstanceHandle();
100 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = EvalTemplate.GetRunner();
103 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
104 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
107 Объявляет — auto EvaluateAtDisplayFrame = [&](int32 DisplayFrame) { FMovieScenePlaybackManager::FContexts Contexts; Manager.UpdateTo(FFrameTime(FFrameNumber(DisplayFrame)), Contexts); for (const FMovieSceneContext& Ctx : Contexts) { Runner->QueueUpdate(Ctx, RootHandle); } Runner->Flush(); };
125 Вызывает EvaluateAtDisplayFrame(0)
126 Вызывает ModSystem->ProcessModulators(1)
127 Объявляет — float ActualValue = UAudioModulationStatics::GetModulatorValue(TestWorld, ControlBus);
128 Вызывает UTEST_NEARLY_EQUAL("Starting control bus value", ActualValue, ControlBus->Parameter->ConvertUnitToNormalized(0), UE_SMALL_NUMBER)
131 Вызывает EvaluateAtDisplayFrame(DisplayRate * 5)
132 Вызывает ModSystem->ProcessModulators(1)
133 Записывает в ActualValue значение UAudioModulationStatics::GetModulatorValue(TestWorld, ControlBus)
134 Вызывает UTEST_NEARLY_EQUAL("Middle control bus value", ActualValue, ControlBus->Parameter->ConvertUnitToNormalized(-30), UE_SMALL_NUMBER)
137 Вызывает EvaluateAtDisplayFrame(DisplayRate * 10)
138 Вызывает ModSystem->ProcessModulators(1)
139 Записывает в ActualValue значение UAudioModulationStatics::GetModulatorValue(TestWorld, ControlBus)
140 Вызывает UTEST_NEARLY_EQUAL("Ending control bus value", ActualValue, ControlBus->Parameter->ConvertUnitToNormalized(-60), UE_SMALL_NUMBER)
143 Вызывает Player->Stop()
146 Вызывает EvalTemplate.TearDown()
149 Вызывает ModSystem->ProcessModulators(0)
151 Возвращает true
```

<a id="sym-593912"></a>

## UE::MovieScene::Tests::FMovieSceneControlBusSimpleTest::RunTest::__anon091ebdcc0102

Plugins/Runtime/AudioModulation/Source/AudioModulation/Private/Tests/MovieSceneControlBusTests.cpp, строка 108 · function

```
UE::MovieScene::Tests::FMovieSceneControlBusSimpleTest::RunTest::__anon091ebdcc0102(int32 DisplayFrame)
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — [&]
109 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
110 Вызывает Manager.UpdateTo(FFrameTime(FFrameNumber(DisplayFrame)), Contexts)
111 Перебор — for (const FMovieSceneContext& Ctx : Contexts)
113   Вызывает Runner->QueueUpdate(Ctx, RootHandle)
115 Вызывает Runner->Flush()
```

<a id="sym-593913"></a>

## AudioModulation::FAudioModulationManager::FAudioModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 34 · prototype

```
UE_API AudioModulation::FAudioModulationManager::FAudioModulationManager()
```

[Разбор связанной реализации](symbols-0594.md#sym-593124)

<a id="sym-593914"></a>

## AudioModulation::FAudioModulationManager::~FAudioModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 35 · prototype

```
UE_API AudioModulation::FAudioModulationManager::~FAudioModulationManager()
```

[Разбор связанной реализации](symbols-0594.md#sym-593125)

<a id="sym-593915"></a>

## AudioModulation::FAudioModulationManager::Initialize

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 38 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::Initialize(const FAudioPluginInitializationParams & InitializationParams)
```

[Разбор связанной реализации](symbols-0594.md#sym-593126)

Комментарий исходника

```
~ Begin IAudioModulationManager implementation
```

<a id="sym-593916"></a>

## AudioModulation::FAudioModulationManager::OnAuditionEnd

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 39 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::OnAuditionEnd()
```

[Разбор связанной реализации](symbols-0594.md#sym-593127)

<a id="sym-593917"></a>

## AudioModulation::FAudioModulationManager::GetControlBusAssetPath

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 41 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::GetControlBusAssetPath(TArray<FTopLevelAssetPath> & OutClassNames)
```

[Разбор связанной реализации](symbols-0594.md#sym-593128)

<a id="sym-593918"></a>

## AudioModulation::FAudioModulationManager::SetDebugBusFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 44 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugBusFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593139)

<a id="sym-593919"></a>

## AudioModulation::FAudioModulationManager::SetDebugMixFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 45 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugMixFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593146)

<a id="sym-593920"></a>

## AudioModulation::FAudioModulationManager::SetDebugMatrixEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 46 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugMatrixEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593145)

<a id="sym-593921"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorsEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 47 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugGeneratorsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593144)

<a id="sym-593922"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 48 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugGeneratorFilter(const FString * InFilter)
```

[Разбор связанной реализации](symbols-0594.md#sym-593140)

<a id="sym-593923"></a>

## AudioModulation::FAudioModulationManager::SetDebugGeneratorTypeFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 49 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugGeneratorTypeFilter(const FString * InFilter,bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593141)

<a id="sym-593924"></a>

## AudioModulation::FAudioModulationManager::SetDebugActiveMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 50 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugActiveMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593142)

<a id="sym-593925"></a>

## AudioModulation::FAudioModulationManager::SetDebugActiveGlobalMixesEnabled

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 51 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetDebugActiveGlobalMixesEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0594.md#sym-593143)

<a id="sym-593926"></a>

## AudioModulation::FAudioModulationManager::OnPostHelp

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 53 · prototype

```
UE_API bool AudioModulation::FAudioModulationManager::OnPostHelp(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593157)

<a id="sym-593927"></a>

## AudioModulation::FAudioModulationManager::OnRenderStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 54 · prototype

```
UE_API int32 AudioModulation::FAudioModulationManager::OnRenderStat(FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const UFont & Font,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0594.md#sym-593158)

<a id="sym-593928"></a>

## AudioModulation::FAudioModulationManager::OnToggleStat

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 55 · prototype

```
UE_API bool AudioModulation::FAudioModulationManager::OnToggleStat(FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0594.md#sym-593159)

<a id="sym-593929"></a>

## AudioModulation::FAudioModulationManager::ProcessModulators

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 58 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ProcessModulators(const double InElapsed)
```

[Разбор связанной реализации](symbols-0594.md#sym-593160)

<a id="sym-593930"></a>

## AudioModulation::FAudioModulationManager::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 59 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::UpdateModulator(const USoundModulatorBase & InModulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593166)

<a id="sym-593931"></a>

## AudioModulation::FAudioModulationManager::RegisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 62 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::RegisterModulator(Audio::FModulatorHandleId InHandleId,Audio::FModulatorId InModulatorId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593161)

<a id="sym-593932"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 63 · prototype

```
UE_API bool AudioModulation::FAudioModulationManager::GetModulatorValue(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593162)

<a id="sym-593933"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 64 · prototype

```
UE_API bool AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe(const Audio::FModulatorHandle & ModulatorHandle,float & OutValue) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593163)

<a id="sym-593934"></a>

## AudioModulation::FAudioModulationManager::UnregisterModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 65 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::UnregisterModulator(const Audio::FModulatorHandle & InHandle)
```

[Разбор связанной реализации](symbols-0594.md#sym-593165)

<a id="sym-593935"></a>

## AudioModulation::FAudioModulationManager::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 70 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ActivateBus(const USoundControlBus & InBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593129)

<a id="sym-593936"></a>

## AudioModulation::FAudioModulationManager::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 72 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ActivateBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593130)

<a id="sym-593937"></a>

## AudioModulation::FAudioModulationManager::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 75 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ActivateGenerator(const USoundModulationGenerator & InGenerator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593131)

<a id="sym-593938"></a>

## AudioModulation::FAudioModulationManager::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 77 · prototype

```
UE_API USoundControlBusMix * AudioModulation::FAudioModulationManager::CreateBusMixFromValue(FName Name,const TArray<USoundControlBus * > & Buses,float Value,float AttackTime=-1.0f,float ReleaseTime=-1.0f,UObject * InOuter=nullptr)
```

[Разбор связанной реализации](symbols-0594.md#sym-593132)

<a id="sym-593939"></a>

## AudioModulation::FAudioModulationManager::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 80 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::DeactivateBus(const USoundControlBus & InBus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593133)

<a id="sym-593940"></a>

## AudioModulation::FAudioModulationManager::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 82 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::DeactivateBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593134)

<a id="sym-593941"></a>

## AudioModulation::FAudioModulationManager::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 83 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::DeactivateBusMixByID(const uint32 ID)
```

[Разбор связанной реализации](symbols-0594.md#sym-593135)

<a id="sym-593942"></a>

## AudioModulation::FAudioModulationManager::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 84 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::DeactivateAllBusMixes()
```

[Разбор связанной реализации](symbols-0594.md#sym-593136)

<a id="sym-593943"></a>

## AudioModulation::FAudioModulationManager::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 87 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::DeactivateGenerator(const USoundModulationGenerator & InGenerator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593137)

<a id="sym-593944"></a>

## AudioModulation::FAudioModulationManager::IsBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 89 · prototype

```
UE_API bool AudioModulation::FAudioModulationManager::IsBusMixActive(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593138)

<a id="sym-593945"></a>

## AudioModulation::FAudioModulationManager::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 91 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SaveMixToProfile(const USoundControlBusMix & InBusMix,const int32 InProfileIndex)
```

[Разбор связанной реализации](symbols-0594.md#sym-593147)

<a id="sym-593946"></a>

## AudioModulation::FAudioModulationManager::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 92 · prototype

```
UE_API TArray<FSoundControlBusMixStage> AudioModulation::FAudioModulationManager::LoadMixFromProfile(const int32 InProfileIndex,USoundControlBusMix & OutBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593148)

<a id="sym-593947"></a>

## AudioModulation::FAudioModulationManager::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 94 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::UpdateMix(const TArray<FSoundControlBusMixStage> & InStages,USoundControlBusMix & InOutMix,bool bInUpdateObject=false,float InFadeTime=-1.0f,double Duration=-1.0,bool bRetriggerOnActivation=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593149)

<a id="sym-593948"></a>

## AudioModulation::FAudioModulationManager::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 95 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::UpdateMix(const USoundControlBusMix & InMix,float InFadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593150)

<a id="sym-593949"></a>

## AudioModulation::FAudioModulationManager::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 96 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::UpdateMixByFilter(const FString & InAddressFilter,const TSubclassOf<USoundModulationParameter> & InParamClassFilter,USoundModulationParameter * InParamFilter,float Value,float FadeTime,USoundControlBusMix & InOutMix,bool bInUpdateObject=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593151)

<a id="sym-593950"></a>

## AudioModulation::FAudioModulationManager::SoloBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 98 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SoloBusMix(const USoundControlBusMix & InBusMix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593152)

<a id="sym-593951"></a>

## AudioModulation::FAudioModulationManager::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 100 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::SetGlobalBusMixValue(USoundControlBus & InBus,float InValue,float InFadeTime)
```

[Разбор связанной реализации](symbols-0594.md#sym-593153)

<a id="sym-593952"></a>

## AudioModulation::FAudioModulationManager::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 101 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ClearGlobalBusMixValue(const USoundControlBus & InBus,float InFadeTime)
```

[Разбор связанной реализации](symbols-0594.md#sym-593154)

<a id="sym-593953"></a>

## AudioModulation::FAudioModulationManager::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 102 · prototype

```
UE_API void AudioModulation::FAudioModulationManager::ClearAllGlobalBusMixValues(float InFadeTime)
```

[Разбор связанной реализации](symbols-0594.md#sym-593155)

<a id="sym-593954"></a>

## AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 104 · prototype

```
UE_API float AudioModulation::FAudioModulationManager::GetModulatorValueThreadSafe(uint32 ModulationID)
```

[Разбор связанной реализации](symbols-0594.md#sym-593156)

<a id="sym-593955"></a>

## AudioModulation::FAudioModulationManager::GetSystem

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 106 · prototype

```
UE_API FAudioModulationSystem & AudioModulation::FAudioModulationManager::GetSystem()
```

[Разбор связанной реализации](symbols-0594.md#sym-593164)

<a id="sym-593956"></a>

## AudioModulation::GetDeviceModulationManager

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 112 · prototype

```
FAudioModulationManager * AudioModulation::GetDeviceModulationManager(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0594.md#sym-593167)

<a id="sym-593957"></a>

## AudioModulation::IterateModulationManagers

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 114 · prototype

```
void AudioModulation::IterateModulationManagers(TFunctionRef<void (FAudioModulationManager &)> InFunction)
```

[Разбор связанной реализации](symbols-0594.md#sym-593168)

<a id="sym-593958"></a>

## FAudioModulationPluginFactory::GetDisplayName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 120 · function

```
const FName & FAudioModulationPluginFactory::GetDisplayName() const
```

Границы Ctags · строки 120–124

```
122 Объявляет — static FName DisplayName = FName(TEXT("DefaultModulationPlugin"));
123 Возвращает DisplayName
```

<a id="sym-593959"></a>

## FAudioModulationPluginFactory::CreateNewModulationPlugin

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 126 · prototype

```
UE_API TAudioModulationPtr FAudioModulationPluginFactory::CreateNewModulationPlugin(FAudioDevice * OwningDevice)
```

[Разбор связанной реализации](symbols-0594.md#sym-593170)

<a id="sym-593960"></a>

## FAudioModulationModule::StartupModule

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 132 · prototype

```
UE_API void FAudioModulationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0594.md#sym-593171)

<a id="sym-593961"></a>

## FAudioModulationModule::ShutdownModule

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulation.h, строка 133 · prototype

```
UE_API void FAudioModulationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0594.md#sym-593172)

<a id="sym-593962"></a>

## UAudioModulationDestination::PostInitProperties

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationDestination.h, строка 26 · prototype

```
UE_API void UAudioModulationDestination::PostInitProperties()
```

[Разбор связанной реализации](symbols-0594.md#sym-593244)

<a id="sym-593963"></a>

## UAudioModulationDestination::ClearModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationDestination.h, строка 30 · prototype

```
UE_API bool UAudioModulationDestination::ClearModulator()
```

[Разбор связанной реализации](symbols-0594.md#sym-593241)

Комментарий исходника

```
Returns true if a modulator was set and has been cleared.
```

<a id="sym-593964"></a>

## UAudioModulationDestination::GetModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationDestination.h, строка 34 · prototype

```
UE_API const USoundModulatorBase * UAudioModulationDestination::GetModulator() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593242)

Комментарий исходника

```
Returns currently set modulator.
```

<a id="sym-593965"></a>

## UAudioModulationDestination::GetValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationDestination.h, строка 38 · prototype

```
UE_API float UAudioModulationDestination::GetValue() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593243)

Комментарий исходника

```
Returns the last calculated modulator value sampled from the thread controls are processed on.
```

<a id="sym-593966"></a>

## UAudioModulationDestination::SetModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationDestination.h, строка 42 · prototype

```
UE_API bool UAudioModulationDestination::SetModulator(const USoundModulatorBase * InModulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593245)

Комментарий исходника

```
Returns true if modulator was set to new value or was already set to provided value.
```

<a id="sym-593967"></a>

## UAudioModulationSettings::RegisterParameters

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSettings.h, строка 26 · prototype

```
UE_API void UAudioModulationSettings::RegisterParameters() const
```

[Разбор связанной реализации](symbols-0594.md#sym-593255)

<a id="sym-593968"></a>

## UAudioModulationSettings::GetModulationParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSettings.h, строка 28 · prototype

```
UE_API TObjectPtr<USoundModulationParameter> UAudioModulationSettings::GetModulationParameter(const FString & InName) const
```

[Разбор связанной реализации](symbols-0594.md#sym-593256)

<a id="sym-593969"></a>

## UAudioModulationSettings::GetCategoryName

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSettings.h, строка 30 · function

```
FName UAudioModulationSettings::GetCategoryName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-593970"></a>

## UAudioModulationSettings::PostEditChangeChainProperty

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationSettings.h, строка 33 · prototype

```
UE_API void UAudioModulationSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0594.md#sym-593254)

<a id="sym-593971"></a>

## UAudioModulationStatics::GetAudioWorld

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 37 · prototype

```
UE_API UWorld * UAudioModulationStatics::GetAudioWorld(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0594.md#sym-593263)

Комментарий исходника

```
Returns world associated with provided context object
```

<a id="sym-593972"></a>

## UAudioModulationStatics::GetModulation

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 42 · prototype

```
UE_API AudioModulation::FAudioModulationManager * UAudioModulationStatics::GetModulation(UWorld * World)
```

[Разбор связанной реализации](symbols-0594.md#sym-593264)

Комментарий исходника

```
Returns modulation implementation associated with the provided world
```

<a id="sym-593973"></a>

## UAudioModulationStatics::ActivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 53 · prototype

```
UE_API void UAudioModulationStatics::ActivateBus(const UObject * WorldContextObject,USoundControlBus * Bus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593260)

<a id="sym-593974"></a>

## UAudioModulationStatics::ActivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 64 · prototype

```
UE_API void UAudioModulationStatics::ActivateBusMix(const UObject * WorldContextObject,USoundControlBusMix * Mix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593261)

<a id="sym-593975"></a>

## UAudioModulationStatics::ActivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 76 · prototype

```
UE_API void UAudioModulationStatics::ActivateGenerator(const UObject * WorldContextObject,USoundModulationGenerator * Generator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593262)

<a id="sym-593976"></a>

## UAudioModulationStatics::CreateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 91 · prototype

```
UE_API USoundControlBus * UAudioModulationStatics::CreateBus(UObject * WorldContextObject,FName Name,USoundModulationParameter * Parameter,bool Activate=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593265)

<a id="sym-593977"></a>

## UAudioModulationStatics::CreateBusMixFromValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 104 · prototype

```
UE_API USoundControlBusMix * UAudioModulationStatics::CreateBusMixFromValue(const UObject * WorldContextObject,FName Name,const TArray<USoundControlBus * > & Buses,float Value=1.0f,float AttackTime=0.1f,float ReleaseTime=0.1f,bool bActivate=true)
```

[Разбор связанной реализации](symbols-0594.md#sym-593281)

<a id="sym-593978"></a>

## UAudioModulationStatics::CreateBusMixStage

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 124 · prototype

```
UE_API FSoundControlBusMixStage UAudioModulationStatics::CreateBusMixStage(const UObject * WorldContextObject,USoundControlBus * Bus,float Value,float AttackTime=0.1f,float ReleaseTime=0.1f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593266)

<a id="sym-593979"></a>

## UAudioModulationStatics::CreateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 148 · prototype

```
UE_API USoundControlBusMix * UAudioModulationStatics::CreateBusMix(UObject * WorldContextObject,FName Name,TArray<FSoundControlBusMixStage> Stages,bool Activate,double Duration=-1.0,bool bRetriggerOnActivation=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593267)

<a id="sym-593980"></a>

## UAudioModulationStatics::CreateModulationParameter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 166 · prototype

```
UE_API USoundModulationParameter * UAudioModulationStatics::CreateModulationParameter(UObject * WorldContextObject,FName Name,TSubclassOf<USoundModulationParameter> ParamClass,float DefaultValue)
```

[Разбор связанной реализации](symbols-0594.md#sym-593268)

<a id="sym-593981"></a>

## UAudioModulationStatics::CreateEnvelopeFollowerGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 181 · prototype

```
UE_API USoundModulationGeneratorEnvelopeFollower * UAudioModulationStatics::CreateEnvelopeFollowerGenerator(UObject * WorldContextObject,FName Name,FEnvelopeFollowerGeneratorParams Params)
```

[Разбор связанной реализации](symbols-0594.md#sym-593269)

<a id="sym-593982"></a>

## UAudioModulationStatics::CreateLFOGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 195 · prototype

```
UE_API USoundModulationGeneratorLFO * UAudioModulationStatics::CreateLFOGenerator(UObject * WorldContextObject,FName Name,FSoundModulationLFOParams Params)
```

[Разбор связанной реализации](symbols-0594.md#sym-593270)

<a id="sym-593983"></a>

## UAudioModulationStatics::CreateADEnvelopeGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 209 · prototype

```
UE_API USoundModulationGeneratorADEnvelope * UAudioModulationStatics::CreateADEnvelopeGenerator(UObject * WorldContextObject,FName Name,const FSoundModulationADEnvelopeParams & Params)
```

[Разбор связанной реализации](symbols-0594.md#sym-593271)

<a id="sym-593984"></a>

## UAudioModulationStatics::CreateModulationDestination

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 219 · prototype

```
UE_API UAudioModulationDestination * UAudioModulationStatics::CreateModulationDestination(UObject * WorldContextObject,FName Name,USoundModulatorBase * Modulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593272)

Комментарий исходника

```
Creates a modulation destination, which activates the given modulator (if not already active) 
and provides a function to retrieve the last value computed of the given modulator on the modulation
processing thread.
```

<a id="sym-593985"></a>

## UAudioModulationStatics::DeactivateBus

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 232 · prototype

```
UE_API void UAudioModulationStatics::DeactivateBus(const UObject * WorldContextObject,USoundControlBus * Bus)
```

[Разбор связанной реализации](symbols-0594.md#sym-593273)

<a id="sym-593986"></a>

## UAudioModulationStatics::DeactivateBusMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 241 · prototype

```
UE_API void UAudioModulationStatics::DeactivateBusMix(const UObject * WorldContextObject,USoundControlBusMix * Mix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593274)

<a id="sym-593987"></a>

## UAudioModulationStatics::DeactivateBusMixByID

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 246 · prototype

```
UE_API void UAudioModulationStatics::DeactivateBusMixByID(const UObject * WorldContextObject,uint32 MixID)
```

[Разбор связанной реализации](symbols-0594.md#sym-593275)

Комментарий исходника

```
** Deactivates a modulation bus mix. Does nothing if an instance of the provided bus mix is already inactive.
* @param MixID - Mix to deactivate
*/
```

<a id="sym-593988"></a>

## UAudioModulationStatics::DeactivateGenerator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 256 · prototype

```
UE_API void UAudioModulationStatics::DeactivateGenerator(const UObject * WorldContextObject,USoundModulationGenerator * Generator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593276)

<a id="sym-593989"></a>

## UAudioModulationStatics::IsControlBusMixActive

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 266 · prototype

```
UE_API bool UAudioModulationStatics::IsControlBusMixActive(const UObject * WorldContextObject,USoundControlBusMix * Mix)
```

[Разбор связанной реализации](symbols-0594.md#sym-593277)

<a id="sym-593990"></a>

## UAudioModulationStatics::SaveMixToProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 278 · prototype

```
UE_API void UAudioModulationStatics::SaveMixToProfile(const UObject * WorldContextObject,USoundControlBusMix * Mix,int32 ProfileIndex=0)
```

[Разбор связанной реализации](symbols-0594.md#sym-593278)

<a id="sym-593991"></a>

## UAudioModulationStatics::LoadMixFromProfile

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 291 · prototype

```
UE_API TArray<FSoundControlBusMixStage> UAudioModulationStatics::LoadMixFromProfile(const UObject * WorldContextObject,USoundControlBusMix * Mix,bool bActivate=true,int32 ProfileIndex=0)
```

[Разбор связанной реализации](symbols-0594.md#sym-593279)

<a id="sym-593992"></a>

## UAudioModulationStatics::UpdateMix

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 312 · prototype

```
UE_API void UAudioModulationStatics::UpdateMix(const UObject * WorldContextObject,USoundControlBusMix * Mix,TArray<FSoundControlBusMixStage> Stages,float FadeTime=-1.0f,double Duration=-1.0,bool bRetriggerOnActivation=false)
```

[Разбор связанной реализации](symbols-0594.md#sym-593280)

<a id="sym-593993"></a>

## UAudioModulationStatics::SetGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 326 · prototype

```
UE_API void UAudioModulationStatics::SetGlobalBusMixValue(const UObject * WorldContextObject,USoundControlBus * Bus,float Value,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593282)

<a id="sym-593994"></a>

## UAudioModulationStatics::ClearGlobalBusMixValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 337 · prototype

```
UE_API void UAudioModulationStatics::ClearGlobalBusMixValue(const UObject * WorldContextObject,USoundControlBus * Bus,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593283)

<a id="sym-593995"></a>

## UAudioModulationStatics::ClearAllGlobalBusMixValues

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 347 · prototype

```
UE_API void UAudioModulationStatics::ClearAllGlobalBusMixValues(const UObject * WorldContextObject,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593284)

<a id="sym-593996"></a>

## UAudioModulationStatics::DeactivateAllBusMixes

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 355 · prototype

```
UE_API void UAudioModulationStatics::DeactivateAllBusMixes(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0594.md#sym-593285)

<a id="sym-593997"></a>

## UAudioModulationStatics::UpdateMixByFilter

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 371 · prototype

```
UE_API void UAudioModulationStatics::UpdateMixByFilter(const UObject * WorldContextObject,USoundControlBusMix * Mix,FString AddressFilter,TSubclassOf<USoundModulationParameter> ParamClassFilter,USoundModulationParameter * ParamFilter,float Value=1.0f,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593286)

<a id="sym-593998"></a>

## UAudioModulationStatics::UpdateMixFromObject

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 391 · prototype

```
UE_API void UAudioModulationStatics::UpdateMixFromObject(const UObject * WorldContextObject,USoundControlBusMix * Mix,float FadeTime=-1.0f)
```

[Разбор связанной реализации](symbols-0594.md#sym-593287)

<a id="sym-593999"></a>

## UAudioModulationStatics::UpdateModulator

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 401 · prototype

```
UE_API void UAudioModulationStatics::UpdateModulator(const UObject * WorldContextObject,USoundModulatorBase * Modulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593288)

<a id="sym-594000"></a>

## UAudioModulationStatics::GetModulatorValue

Plugins/Runtime/AudioModulation/Source/AudioModulation/Public/AudioModulationStatics.h, строка 410 · prototype

```
UE_API float UAudioModulationStatics::GetModulatorValue(const UObject * WorldContextObject,USoundModulatorBase * Modulator)
```

[Разбор связанной реализации](symbols-0594.md#sym-593289)

