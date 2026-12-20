# Записи 434001–435000

[По модулям](README.md) · [Предыдущий том](symbols-0434.md) · [Следующий том](symbols-0436.md)

<a id="sym-434001"></a>

## IDeckLinkOutput_v7_3::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 74 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434002"></a>

## IDeckLinkOutput_v7_3::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 76 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434003"></a>

## IDeckLinkOutput_v7_3::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 80 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434004"></a>

## IDeckLinkOutput_v7_3::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 81 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisableVideoOutput(void)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434005"></a>

## IDeckLinkOutput_v7_3::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 83 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434006"></a>

## IDeckLinkOutput_v7_3::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 84 · prototype

```
HRESULT IDeckLinkOutput_v7_3::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame_v7_6 ** outFrame)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434007"></a>

## IDeckLinkOutput_v7_3::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 85 · prototype

```
HRESULT IDeckLinkOutput_v7_3::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434008"></a>

## IDeckLinkOutput_v7_3::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 87 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisplayVideoFrameSync(IDeckLinkVideoFrame_v7_6 * theFrame)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434009"></a>

## IDeckLinkOutput_v7_3::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 88 · prototype

```
HRESULT IDeckLinkOutput_v7_3::ScheduleVideoFrame(IDeckLinkVideoFrame_v7_6 * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434010"></a>

## IDeckLinkOutput_v7_3::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 89 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434011"></a>

## IDeckLinkOutput_v7_3::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 90 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434012"></a>

## IDeckLinkOutput_v7_3::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 94 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434013"></a>

## IDeckLinkOutput_v7_3::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 95 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisableAudioOutput(void)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434014"></a>

## IDeckLinkOutput_v7_3::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 97 · prototype

```
HRESULT IDeckLinkOutput_v7_3::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434015"></a>

## IDeckLinkOutput_v7_3::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 99 · prototype

```
HRESULT IDeckLinkOutput_v7_3::BeginAudioPreroll(void)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434016"></a>

## IDeckLinkOutput_v7_3::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 100 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EndAudioPreroll(void)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434017"></a>

## IDeckLinkOutput_v7_3::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 101 · prototype

```
HRESULT IDeckLinkOutput_v7_3::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434018"></a>

## IDeckLinkOutput_v7_3::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 103 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434019"></a>

## IDeckLinkOutput_v7_3::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 104 · prototype

```
HRESULT IDeckLinkOutput_v7_3::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434020"></a>

## IDeckLinkOutput_v7_3::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 106 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434021"></a>

## IDeckLinkOutput_v7_3::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 110 · prototype

```
HRESULT IDeckLinkOutput_v7_3::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434022"></a>

## IDeckLinkOutput_v7_3::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 111 · prototype

```
HRESULT IDeckLinkOutput_v7_3::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434023"></a>

## IDeckLinkOutput_v7_3::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 112 · prototype

```
HRESULT IDeckLinkOutput_v7_3::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434024"></a>

## IDeckLinkOutput_v7_3::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 113 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * elapsedTimeSinceSchedulerBegan)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434025"></a>

## IDeckLinkOutput_v7_3::~IDeckLinkOutput_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 116 · function

```
IDeckLinkOutput_v7_3::~IDeckLinkOutput_v7_3()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-434026"></a>

## IDeckLinkInputCallback_v7_3::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 127 · prototype

```
HRESULT IDeckLinkInputCallback_v7_3::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode_v7_6 * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434027"></a>

## IDeckLinkInputCallback_v7_3::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 128 · prototype

```
HRESULT IDeckLinkInputCallback_v7_3::VideoInputFrameArrived(IDeckLinkVideoInputFrame_v7_3 * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434028"></a>

## IDeckLinkInputCallback_v7_3::~IDeckLinkInputCallback_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 131 · function

```
IDeckLinkInputCallback_v7_3::~IDeckLinkInputCallback_v7_3()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-434029"></a>

## IDeckLinkInput_v7_3::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 142 · prototype

```
HRESULT IDeckLinkInput_v7_3::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434030"></a>

## IDeckLinkInput_v7_3::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 143 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434031"></a>

## IDeckLinkInput_v7_3::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 145 · prototype

```
HRESULT IDeckLinkInput_v7_3::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434032"></a>

## IDeckLinkInput_v7_3::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 149 · prototype

```
HRESULT IDeckLinkInput_v7_3::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434033"></a>

## IDeckLinkInput_v7_3::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 150 · prototype

```
HRESULT IDeckLinkInput_v7_3::DisableVideoInput(void)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434034"></a>

## IDeckLinkInput_v7_3::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 151 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434035"></a>

## IDeckLinkInput_v7_3::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 155 · prototype

```
HRESULT IDeckLinkInput_v7_3::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434036"></a>

## IDeckLinkInput_v7_3::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 156 · prototype

```
HRESULT IDeckLinkInput_v7_3::DisableAudioInput(void)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434037"></a>

## IDeckLinkInput_v7_3::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 157 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434038"></a>

## IDeckLinkInput_v7_3::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 161 · prototype

```
HRESULT IDeckLinkInput_v7_3::StartStreams(void)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434039"></a>

## IDeckLinkInput_v7_3::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 162 · prototype

```
HRESULT IDeckLinkInput_v7_3::StopStreams(void)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434040"></a>

## IDeckLinkInput_v7_3::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 163 · prototype

```
HRESULT IDeckLinkInput_v7_3::PauseStreams(void)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434041"></a>

## IDeckLinkInput_v7_3::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 164 · prototype

```
HRESULT IDeckLinkInput_v7_3::FlushStreams(void)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434042"></a>

## IDeckLinkInput_v7_3::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 165 · prototype

```
HRESULT IDeckLinkInput_v7_3::SetCallback(IDeckLinkInputCallback_v7_3 * theCallback)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434043"></a>

## IDeckLinkInput_v7_3::~IDeckLinkInput_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 168 · function

```
IDeckLinkInput_v7_3::~IDeckLinkInput_v7_3()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-434044"></a>

## IDeckLinkVideoInputFrame_v7_3::GetStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 178 · prototype

```
HRESULT IDeckLinkVideoInputFrame_v7_3::GetStreamTime(BMDTimeValue * frameTime,BMDTimeValue * frameDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434045"></a>

## IDeckLinkVideoInputFrame_v7_3::~IDeckLinkVideoInputFrame_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_3.h, строка 181 · function

```
IDeckLinkVideoInputFrame_v7_3::~IDeckLinkVideoInputFrame_v7_3()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-434046"></a>

## IDeckLinkVideoOutputCallback_v7_6::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 103 · prototype

```
HRESULT IDeckLinkVideoOutputCallback_v7_6::ScheduledFrameCompleted(IDeckLinkVideoFrame_v7_6 * completedFrame,BMDOutputFrameCompletionResult result)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434047"></a>

## IDeckLinkVideoOutputCallback_v7_6::ScheduledPlaybackHasStopped

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 104 · prototype

```
HRESULT IDeckLinkVideoOutputCallback_v7_6::ScheduledPlaybackHasStopped(void)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434048"></a>

## IDeckLinkVideoOutputCallback_v7_6::~IDeckLinkVideoOutputCallback_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 107 · function

```
IDeckLinkVideoOutputCallback_v7_6::~IDeckLinkVideoOutputCallback_v7_6()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-434049"></a>

## IDeckLinkInputCallback_v7_6::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 116 · prototype

```
HRESULT IDeckLinkInputCallback_v7_6::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode_v7_6 * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434050"></a>

## IDeckLinkInputCallback_v7_6::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 117 · prototype

```
HRESULT IDeckLinkInputCallback_v7_6::VideoInputFrameArrived(IDeckLinkVideoInputFrame_v7_6 * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434051"></a>

## IDeckLinkInputCallback_v7_6::~IDeckLinkInputCallback_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 120 · function

```
IDeckLinkInputCallback_v7_6::~IDeckLinkInputCallback_v7_6()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-434052"></a>

## IDeckLinkDisplayModeIterator_v7_6::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 129 · prototype

```
HRESULT IDeckLinkDisplayModeIterator_v7_6::Next(IDeckLinkDisplayMode_v7_6 ** deckLinkDisplayMode)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434053"></a>

## IDeckLinkDisplayModeIterator_v7_6::~IDeckLinkDisplayModeIterator_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 132 · function

```
IDeckLinkDisplayModeIterator_v7_6::~IDeckLinkDisplayModeIterator_v7_6()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-434054"></a>

## IDeckLinkDisplayMode_v7_6::GetName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 141 · prototype

```
HRESULT IDeckLinkDisplayMode_v7_6::GetName(const char ** name)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434055"></a>

## IDeckLinkDisplayMode_v7_6::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 142 · prototype

```
BMDDisplayMode IDeckLinkDisplayMode_v7_6::GetDisplayMode(void)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434056"></a>

## IDeckLinkDisplayMode_v7_6::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 143 · prototype

```
long IDeckLinkDisplayMode_v7_6::GetWidth(void)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434057"></a>

## IDeckLinkDisplayMode_v7_6::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 144 · prototype

```
long IDeckLinkDisplayMode_v7_6::GetHeight(void)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434058"></a>

## IDeckLinkDisplayMode_v7_6::GetFrameRate

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 145 · prototype

```
HRESULT IDeckLinkDisplayMode_v7_6::GetFrameRate(BMDTimeValue * frameDuration,BMDTimeScale * timeScale)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434059"></a>

## IDeckLinkDisplayMode_v7_6::GetFieldDominance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 146 · prototype

```
BMDFieldDominance IDeckLinkDisplayMode_v7_6::GetFieldDominance(void)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434060"></a>

## IDeckLinkDisplayMode_v7_6::~IDeckLinkDisplayMode_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 149 · function

```
IDeckLinkDisplayMode_v7_6::~IDeckLinkDisplayMode_v7_6()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-434061"></a>

## IDeckLinkOutput_v7_6::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 158 · prototype

```
HRESULT IDeckLinkOutput_v7_6::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434062"></a>

## IDeckLinkOutput_v7_6::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 159 · prototype

```
HRESULT IDeckLinkOutput_v7_6::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434063"></a>

## IDeckLinkOutput_v7_6::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 161 · prototype

```
HRESULT IDeckLinkOutput_v7_6::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback_v7_6 * previewCallback)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434064"></a>

## IDeckLinkOutput_v7_6::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 165 · prototype

```
HRESULT IDeckLinkOutput_v7_6::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434065"></a>

## IDeckLinkOutput_v7_6::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 166 · prototype

```
HRESULT IDeckLinkOutput_v7_6::DisableVideoOutput(void)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434066"></a>

## IDeckLinkOutput_v7_6::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 168 · prototype

```
HRESULT IDeckLinkOutput_v7_6::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434067"></a>

## IDeckLinkOutput_v7_6::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 169 · prototype

```
HRESULT IDeckLinkOutput_v7_6::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame_v7_6 ** outFrame)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434068"></a>

## IDeckLinkOutput_v7_6::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 170 · prototype

```
HRESULT IDeckLinkOutput_v7_6::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434069"></a>

## IDeckLinkOutput_v7_6::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 172 · prototype

```
HRESULT IDeckLinkOutput_v7_6::DisplayVideoFrameSync(IDeckLinkVideoFrame_v7_6 * theFrame)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434070"></a>

## IDeckLinkOutput_v7_6::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 173 · prototype

```
HRESULT IDeckLinkOutput_v7_6::ScheduleVideoFrame(IDeckLinkVideoFrame_v7_6 * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434071"></a>

## IDeckLinkOutput_v7_6::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 174 · prototype

```
HRESULT IDeckLinkOutput_v7_6::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback_v7_6 * theCallback)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434072"></a>

## IDeckLinkOutput_v7_6::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 175 · prototype

```
HRESULT IDeckLinkOutput_v7_6::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434073"></a>

## IDeckLinkOutput_v7_6::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 179 · prototype

```
HRESULT IDeckLinkOutput_v7_6::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434074"></a>

## IDeckLinkOutput_v7_6::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 180 · prototype

```
HRESULT IDeckLinkOutput_v7_6::DisableAudioOutput(void)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434075"></a>

## IDeckLinkOutput_v7_6::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 182 · prototype

```
HRESULT IDeckLinkOutput_v7_6::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434076"></a>

## IDeckLinkOutput_v7_6::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 184 · prototype

```
HRESULT IDeckLinkOutput_v7_6::BeginAudioPreroll(void)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434077"></a>

## IDeckLinkOutput_v7_6::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 185 · prototype

```
HRESULT IDeckLinkOutput_v7_6::EndAudioPreroll(void)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434078"></a>

## IDeckLinkOutput_v7_6::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 186 · prototype

```
HRESULT IDeckLinkOutput_v7_6::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434079"></a>

## IDeckLinkOutput_v7_6::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 188 · prototype

```
HRESULT IDeckLinkOutput_v7_6::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434080"></a>

## IDeckLinkOutput_v7_6::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 189 · prototype

```
HRESULT IDeckLinkOutput_v7_6::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434081"></a>

## IDeckLinkOutput_v7_6::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 191 · prototype

```
HRESULT IDeckLinkOutput_v7_6::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434082"></a>

## IDeckLinkOutput_v7_6::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 195 · prototype

```
HRESULT IDeckLinkOutput_v7_6::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434083"></a>

## IDeckLinkOutput_v7_6::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 196 · prototype

```
HRESULT IDeckLinkOutput_v7_6::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434084"></a>

## IDeckLinkOutput_v7_6::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 197 · prototype

```
HRESULT IDeckLinkOutput_v7_6::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434085"></a>

## IDeckLinkOutput_v7_6::GetScheduledStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 198 · prototype

```
HRESULT IDeckLinkOutput_v7_6::GetScheduledStreamTime(BMDTimeScale desiredTimeScale,BMDTimeValue * streamTime,double * playbackSpeed)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434086"></a>

## IDeckLinkOutput_v7_6::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 202 · prototype

```
HRESULT IDeckLinkOutput_v7_6::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434087"></a>

## IDeckLinkOutput_v7_6::~IDeckLinkOutput_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 205 · function

```
IDeckLinkOutput_v7_6::~IDeckLinkOutput_v7_6()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-434088"></a>

## IDeckLinkInput_v7_6::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 214 · prototype

```
HRESULT IDeckLinkInput_v7_6::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434089"></a>

## IDeckLinkInput_v7_6::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 215 · prototype

```
HRESULT IDeckLinkInput_v7_6::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434090"></a>

## IDeckLinkInput_v7_6::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 217 · prototype

```
HRESULT IDeckLinkInput_v7_6::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback_v7_6 * previewCallback)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434091"></a>

## IDeckLinkInput_v7_6::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 221 · prototype

```
HRESULT IDeckLinkInput_v7_6::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434092"></a>

## IDeckLinkInput_v7_6::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 222 · prototype

```
HRESULT IDeckLinkInput_v7_6::DisableVideoInput(void)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434093"></a>

## IDeckLinkInput_v7_6::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 223 · prototype

```
HRESULT IDeckLinkInput_v7_6::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434094"></a>

## IDeckLinkInput_v7_6::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 227 · prototype

```
HRESULT IDeckLinkInput_v7_6::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434095"></a>

## IDeckLinkInput_v7_6::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 228 · prototype

```
HRESULT IDeckLinkInput_v7_6::DisableAudioInput(void)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434096"></a>

## IDeckLinkInput_v7_6::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 229 · prototype

```
HRESULT IDeckLinkInput_v7_6::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434097"></a>

## IDeckLinkInput_v7_6::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 233 · prototype

```
HRESULT IDeckLinkInput_v7_6::StartStreams(void)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434098"></a>

## IDeckLinkInput_v7_6::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 234 · prototype

```
HRESULT IDeckLinkInput_v7_6::StopStreams(void)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434099"></a>

## IDeckLinkInput_v7_6::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 235 · prototype

```
HRESULT IDeckLinkInput_v7_6::PauseStreams(void)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434100"></a>

## IDeckLinkInput_v7_6::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 236 · prototype

```
HRESULT IDeckLinkInput_v7_6::FlushStreams(void)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434101"></a>

## IDeckLinkInput_v7_6::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 237 · prototype

```
HRESULT IDeckLinkInput_v7_6::SetCallback(IDeckLinkInputCallback_v7_6 * theCallback)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434102"></a>

## IDeckLinkInput_v7_6::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 241 · prototype

```
HRESULT IDeckLinkInput_v7_6::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434103"></a>

## IDeckLinkInput_v7_6::~IDeckLinkInput_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 244 · function

```
IDeckLinkInput_v7_6::~IDeckLinkInput_v7_6()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-434104"></a>

## IDeckLinkTimecode_v7_6::GetBCD

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 253 · prototype

```
BMDTimecodeBCD IDeckLinkTimecode_v7_6::GetBCD(void)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434105"></a>

## IDeckLinkTimecode_v7_6::GetComponents

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 254 · prototype

```
HRESULT IDeckLinkTimecode_v7_6::GetComponents(uint8_t * hours,uint8_t * minutes,uint8_t * seconds,uint8_t * frames)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434106"></a>

## IDeckLinkTimecode_v7_6::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 255 · prototype

```
HRESULT IDeckLinkTimecode_v7_6::GetString(const char ** timecode)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434107"></a>

## IDeckLinkTimecode_v7_6::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 256 · prototype

```
BMDTimecodeFlags IDeckLinkTimecode_v7_6::GetFlags(void)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434108"></a>

## IDeckLinkTimecode_v7_6::~IDeckLinkTimecode_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 259 · function

```
IDeckLinkTimecode_v7_6::~IDeckLinkTimecode_v7_6()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-434109"></a>

## IDeckLinkVideoFrame_v7_6::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 268 · prototype

```
long IDeckLinkVideoFrame_v7_6::GetWidth(void)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434110"></a>

## IDeckLinkVideoFrame_v7_6::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 269 · prototype

```
long IDeckLinkVideoFrame_v7_6::GetHeight(void)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434111"></a>

## IDeckLinkVideoFrame_v7_6::GetRowBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 270 · prototype

```
long IDeckLinkVideoFrame_v7_6::GetRowBytes(void)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434112"></a>

## IDeckLinkVideoFrame_v7_6::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 271 · prototype

```
BMDPixelFormat IDeckLinkVideoFrame_v7_6::GetPixelFormat(void)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434113"></a>

## IDeckLinkVideoFrame_v7_6::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 272 · prototype

```
BMDFrameFlags IDeckLinkVideoFrame_v7_6::GetFlags(void)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434114"></a>

## IDeckLinkVideoFrame_v7_6::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 273 · prototype

```
HRESULT IDeckLinkVideoFrame_v7_6::GetBytes(void ** buffer)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434115"></a>

## IDeckLinkVideoFrame_v7_6::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 275 · prototype

```
HRESULT IDeckLinkVideoFrame_v7_6::GetTimecode(BMDTimecodeFormat format,IDeckLinkTimecode_v7_6 ** timecode)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434116"></a>

## IDeckLinkVideoFrame_v7_6::GetAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 276 · prototype

```
HRESULT IDeckLinkVideoFrame_v7_6::GetAncillaryData(IDeckLinkVideoFrameAncillary ** ancillary)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434117"></a>

## IDeckLinkVideoFrame_v7_6::~IDeckLinkVideoFrame_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 279 · function

```
IDeckLinkVideoFrame_v7_6::~IDeckLinkVideoFrame_v7_6()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-434118"></a>

## IDeckLinkMutableVideoFrame_v7_6::SetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 288 · prototype

```
HRESULT IDeckLinkMutableVideoFrame_v7_6::SetFlags(BMDFrameFlags newFlags)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434119"></a>

## IDeckLinkMutableVideoFrame_v7_6::SetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 290 · prototype

```
HRESULT IDeckLinkMutableVideoFrame_v7_6::SetTimecode(BMDTimecodeFormat format,IDeckLinkTimecode_v7_6 * timecode)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434120"></a>

## IDeckLinkMutableVideoFrame_v7_6::SetTimecodeFromComponents

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 291 · prototype

```
HRESULT IDeckLinkMutableVideoFrame_v7_6::SetTimecodeFromComponents(BMDTimecodeFormat format,uint8_t hours,uint8_t minutes,uint8_t seconds,uint8_t frames,BMDTimecodeFlags flags)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434121"></a>

## IDeckLinkMutableVideoFrame_v7_6::SetAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 292 · prototype

```
HRESULT IDeckLinkMutableVideoFrame_v7_6::SetAncillaryData(IDeckLinkVideoFrameAncillary * ancillary)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434122"></a>

## IDeckLinkMutableVideoFrame_v7_6::~IDeckLinkMutableVideoFrame_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 295 · function

```
IDeckLinkMutableVideoFrame_v7_6::~IDeckLinkMutableVideoFrame_v7_6()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-434123"></a>

## IDeckLinkVideoInputFrame_v7_6::GetStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 304 · prototype

```
HRESULT IDeckLinkVideoInputFrame_v7_6::GetStreamTime(BMDTimeValue * frameTime,BMDTimeValue * frameDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434124"></a>

## IDeckLinkVideoInputFrame_v7_6::GetHardwareReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 305 · prototype

```
HRESULT IDeckLinkVideoInputFrame_v7_6::GetHardwareReferenceTimestamp(BMDTimeScale timeScale,BMDTimeValue * frameTime,BMDTimeValue * frameDuration)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434125"></a>

## IDeckLinkVideoInputFrame_v7_6::~IDeckLinkVideoInputFrame_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 308 · function

```
IDeckLinkVideoInputFrame_v7_6::~IDeckLinkVideoInputFrame_v7_6()
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-434126"></a>

## IDeckLinkScreenPreviewCallback_v7_6::DrawFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 317 · prototype

```
HRESULT IDeckLinkScreenPreviewCallback_v7_6::DrawFrame(IDeckLinkVideoFrame_v7_6 * theFrame)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434127"></a>

## IDeckLinkScreenPreviewCallback_v7_6::~IDeckLinkScreenPreviewCallback_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 320 · function

```
IDeckLinkScreenPreviewCallback_v7_6::~IDeckLinkScreenPreviewCallback_v7_6()
```

AST · строки 320–320

```
320 Пустое тело функции.
```

<a id="sym-434128"></a>

## IDeckLinkGLScreenPreviewHelper_v7_6::InitializeGL

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 332 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper_v7_6::InitializeGL(void)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434129"></a>

## IDeckLinkGLScreenPreviewHelper_v7_6::PaintGL

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 333 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper_v7_6::PaintGL(void)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434130"></a>

## IDeckLinkGLScreenPreviewHelper_v7_6::SetFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 334 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper_v7_6::SetFrame(IDeckLinkVideoFrame_v7_6 * theFrame)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434131"></a>

## IDeckLinkGLScreenPreviewHelper_v7_6::~IDeckLinkGLScreenPreviewHelper_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 337 · function

```
IDeckLinkGLScreenPreviewHelper_v7_6::~IDeckLinkGLScreenPreviewHelper_v7_6()
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-434132"></a>

## IDeckLinkVideoConversion_v7_6::ConvertFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 346 · prototype

```
HRESULT IDeckLinkVideoConversion_v7_6::ConvertFrame(IDeckLinkVideoFrame_v7_6 * srcFrame,IDeckLinkVideoFrame_v7_6 * dstFrame)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434133"></a>

## IDeckLinkVideoConversion_v7_6::~IDeckLinkVideoConversion_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 349 · function

```
IDeckLinkVideoConversion_v7_6::~IDeckLinkVideoConversion_v7_6()
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-434134"></a>

## IDeckLinkConfiguration_v7_6::GetConfigurationValidator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 357 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetConfigurationValidator(IDeckLinkConfiguration_v7_6 ** configObject)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434135"></a>

## IDeckLinkConfiguration_v7_6::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 358 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434136"></a>

## IDeckLinkConfiguration_v7_6::SetVideoOutputFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 362 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetVideoOutputFormat(BMDVideoConnection_v7_6 videoOutputConnection)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434137"></a>

## IDeckLinkConfiguration_v7_6::IsVideoOutputActive

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 363 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::IsVideoOutputActive(BMDVideoConnection_v7_6 videoOutputConnection,bool * active)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434138"></a>

## IDeckLinkConfiguration_v7_6::SetAnalogVideoOutputFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 365 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetAnalogVideoOutputFlags(BMDAnalogVideoFlags analogVideoFlags)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434139"></a>

## IDeckLinkConfiguration_v7_6::GetAnalogVideoOutputFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 366 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetAnalogVideoOutputFlags(BMDAnalogVideoFlags * analogVideoFlags)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434140"></a>

## IDeckLinkConfiguration_v7_6::EnableFieldFlickerRemovalWhenPaused

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 368 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::EnableFieldFlickerRemovalWhenPaused(bool enable)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434141"></a>

## IDeckLinkConfiguration_v7_6::IsEnabledFieldFlickerRemovalWhenPaused

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 369 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::IsEnabledFieldFlickerRemovalWhenPaused(bool * enabled)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434142"></a>

## IDeckLinkConfiguration_v7_6::Set444And3GBpsVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 371 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Set444And3GBpsVideoOutput(bool enable444VideoOutput,bool enable3GbsOutput)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434143"></a>

## IDeckLinkConfiguration_v7_6::Get444And3GBpsVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 372 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Get444And3GBpsVideoOutput(bool * is444VideoOutputEnabled,bool * threeGbsOutputEnabled)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434144"></a>

## IDeckLinkConfiguration_v7_6::SetVideoOutputConversionMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 374 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetVideoOutputConversionMode(BMDVideoOutputConversionMode conversionMode)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434145"></a>

## IDeckLinkConfiguration_v7_6::GetVideoOutputConversionMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 375 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetVideoOutputConversionMode(BMDVideoOutputConversionMode * conversionMode)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434146"></a>

## IDeckLinkConfiguration_v7_6::Set_HD1080p24_to_HD1080i5994_Conversion

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 377 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Set_HD1080p24_to_HD1080i5994_Conversion(bool enable)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434147"></a>

## IDeckLinkConfiguration_v7_6::Get_HD1080p24_to_HD1080i5994_Conversion

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 378 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Get_HD1080p24_to_HD1080i5994_Conversion(bool * enabled)
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434148"></a>

## IDeckLinkConfiguration_v7_6::SetVideoInputFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 382 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetVideoInputFormat(BMDVideoConnection_v7_6 videoInputFormat)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434149"></a>

## IDeckLinkConfiguration_v7_6::GetVideoInputFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 383 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetVideoInputFormat(BMDVideoConnection_v7_6 * videoInputFormat)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434150"></a>

## IDeckLinkConfiguration_v7_6::SetAnalogVideoInputFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 385 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetAnalogVideoInputFlags(BMDAnalogVideoFlags analogVideoFlags)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434151"></a>

## IDeckLinkConfiguration_v7_6::GetAnalogVideoInputFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 386 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetAnalogVideoInputFlags(BMDAnalogVideoFlags * analogVideoFlags)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434152"></a>

## IDeckLinkConfiguration_v7_6::SetVideoInputConversionMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 388 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetVideoInputConversionMode(BMDVideoInputConversionMode conversionMode)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434153"></a>

## IDeckLinkConfiguration_v7_6::GetVideoInputConversionMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 389 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetVideoInputConversionMode(BMDVideoInputConversionMode * conversionMode)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434154"></a>

## IDeckLinkConfiguration_v7_6::SetBlackVideoOutputDuringCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 391 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetBlackVideoOutputDuringCapture(bool blackOutInCapture)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434155"></a>

## IDeckLinkConfiguration_v7_6::GetBlackVideoOutputDuringCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 392 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetBlackVideoOutputDuringCapture(bool * blackOutInCapture)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434156"></a>

## IDeckLinkConfiguration_v7_6::Set32PulldownSequenceInitialTimecodeFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 394 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Set32PulldownSequenceInitialTimecodeFrame(uint32_t aFrameTimecode)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434157"></a>

## IDeckLinkConfiguration_v7_6::Get32PulldownSequenceInitialTimecodeFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 395 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::Get32PulldownSequenceInitialTimecodeFrame(uint32_t * aFrameTimecode)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434158"></a>

## IDeckLinkConfiguration_v7_6::SetVancSourceLineMapping

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 397 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetVancSourceLineMapping(uint32_t activeLine1VANCsource,uint32_t activeLine2VANCsource,uint32_t activeLine3VANCsource)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434159"></a>

## IDeckLinkConfiguration_v7_6::GetVancSourceLineMapping

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 398 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetVancSourceLineMapping(uint32_t * activeLine1VANCsource,uint32_t * activeLine2VANCsource,uint32_t * activeLine3VANCsource)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434160"></a>

## IDeckLinkConfiguration_v7_6::SetAudioInputFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 402 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::SetAudioInputFormat(BMDAudioConnection audioInputFormat)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434161"></a>

## IDeckLinkConfiguration_v7_6::GetAudioInputFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 403 · prototype

```
HRESULT IDeckLinkConfiguration_v7_6::GetAudioInputFormat(BMDAudioConnection * audioInputFormat)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434162"></a>

## CreateDeckLinkIteratorInstance_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 410 · prototype

```
IDeckLinkIterator * BMD_PUBLIC CreateDeckLinkIteratorInstance_v7_6(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434163"></a>

## CreateOpenGLScreenPreviewHelper_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 411 · prototype

```
IDeckLinkGLScreenPreviewHelper_v7_6 * BMD_PUBLIC CreateOpenGLScreenPreviewHelper_v7_6(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434164"></a>

## CreateVideoConversionInstance_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_6.h, строка 412 · prototype

```
IDeckLinkVideoConversion_v7_6 * BMD_PUBLIC CreateVideoConversionInstance_v7_6(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434165"></a>

## IDeckLinkDeckControl_v7_9::Open

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 61 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Open(BMDTimeScale timeScale,BMDTimeValue timeValue,bool timecodeIsDropFrame,BMDDeckControlError * error)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434166"></a>

## IDeckLinkDeckControl_v7_9::Close

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 62 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Close(bool standbyOn)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434167"></a>

## IDeckLinkDeckControl_v7_9::GetCurrentState

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 63 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetCurrentState(BMDDeckControlMode * mode,BMDDeckControlVTRControlState * vtrControlState,BMDDeckControlStatusFlags * flags)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434168"></a>

## IDeckLinkDeckControl_v7_9::SetStandby

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 64 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::SetStandby(bool standbyOn)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434169"></a>

## IDeckLinkDeckControl_v7_9::Play

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 65 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Play(BMDDeckControlError * error)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434170"></a>

## IDeckLinkDeckControl_v7_9::Stop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 66 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Stop(BMDDeckControlError * error)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434171"></a>

## IDeckLinkDeckControl_v7_9::TogglePlayStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 67 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::TogglePlayStop(BMDDeckControlError * error)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434172"></a>

## IDeckLinkDeckControl_v7_9::Eject

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 68 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Eject(BMDDeckControlError * error)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434173"></a>

## IDeckLinkDeckControl_v7_9::GoToTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 69 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GoToTimecode(BMDTimecodeBCD timecode,BMDDeckControlError * error)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434174"></a>

## IDeckLinkDeckControl_v7_9::FastForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 70 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::FastForward(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434175"></a>

## IDeckLinkDeckControl_v7_9::Rewind

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 71 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Rewind(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434176"></a>

## IDeckLinkDeckControl_v7_9::StepForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 72 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::StepForward(BMDDeckControlError * error)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434177"></a>

## IDeckLinkDeckControl_v7_9::StepBack

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 73 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::StepBack(BMDDeckControlError * error)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434178"></a>

## IDeckLinkDeckControl_v7_9::Jog

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 74 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Jog(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434179"></a>

## IDeckLinkDeckControl_v7_9::Shuttle

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 75 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Shuttle(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434180"></a>

## IDeckLinkDeckControl_v7_9::GetTimecodeString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 76 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetTimecodeString(const char ** currentTimeCode,BMDDeckControlError * error)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434181"></a>

## IDeckLinkDeckControl_v7_9::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 77 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetTimecode(IDeckLinkTimecode ** currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434182"></a>

## IDeckLinkDeckControl_v7_9::GetTimecodeBCD

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 78 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetTimecodeBCD(BMDTimecodeBCD * currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434183"></a>

## IDeckLinkDeckControl_v7_9::SetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 79 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::SetPreroll(uint32_t prerollSeconds)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434184"></a>

## IDeckLinkDeckControl_v7_9::GetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 80 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetPreroll(uint32_t * prerollSeconds)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434185"></a>

## IDeckLinkDeckControl_v7_9::SetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 81 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::SetExportOffset(int32_t exportOffsetFields)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434186"></a>

## IDeckLinkDeckControl_v7_9::GetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 82 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetExportOffset(int32_t * exportOffsetFields)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434187"></a>

## IDeckLinkDeckControl_v7_9::GetManualExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 83 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetManualExportOffset(int32_t * deckManualExportOffsetFields)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434188"></a>

## IDeckLinkDeckControl_v7_9::SetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 84 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::SetCaptureOffset(int32_t captureOffsetFields)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434189"></a>

## IDeckLinkDeckControl_v7_9::GetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 85 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetCaptureOffset(int32_t * captureOffsetFields)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434190"></a>

## IDeckLinkDeckControl_v7_9::StartExport

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 86 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::StartExport(BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlExportModeOpsFlags exportModeOps,BMDDeckControlError * error)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434191"></a>

## IDeckLinkDeckControl_v7_9::StartCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 87 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::StartCapture(bool useVITC,BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434192"></a>

## IDeckLinkDeckControl_v7_9::GetDeviceID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 88 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::GetDeviceID(uint16_t * deviceId,BMDDeckControlError * error)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434193"></a>

## IDeckLinkDeckControl_v7_9::Abort

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 89 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::Abort(void)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434194"></a>

## IDeckLinkDeckControl_v7_9::CrashRecordStart

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 90 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::CrashRecordStart(BMDDeckControlError * error)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434195"></a>

## IDeckLinkDeckControl_v7_9::CrashRecordStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 91 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::CrashRecordStop(BMDDeckControlError * error)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434196"></a>

## IDeckLinkDeckControl_v7_9::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 92 · prototype

```
HRESULT IDeckLinkDeckControl_v7_9::SetCallback(IDeckLinkDeckControlStatusCallback * callback)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434197"></a>

## IDeckLinkDeckControl_v7_9::~IDeckLinkDeckControl_v7_9

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v7_9.h, строка 95 · function

```
IDeckLinkDeckControl_v7_9::~IDeckLinkDeckControl_v7_9()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-434198"></a>

## IDeckLink_v8_0::GetModelName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_0.h, строка 58 · prototype

```
HRESULT IDeckLink_v8_0::GetModelName(const char ** modelName)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434199"></a>

## IDeckLinkIterator_v8_0::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_0.h, строка 66 · prototype

```
HRESULT IDeckLinkIterator_v8_0::Next(IDeckLink_v8_0 ** deckLinkInstance)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434200"></a>

## CreateDeckLinkIteratorInstance_v8_0

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_0.h, строка 70 · prototype

```
IDeckLinkIterator_v8_0 * BMD_PUBLIC CreateDeckLinkIteratorInstance_v8_0(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434201"></a>

## IDeckLinkDeckControlStatusCallback_v8_1::TimecodeUpdate

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 71 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback_v8_1::TimecodeUpdate(BMDTimecodeBCD currentTimecode)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434202"></a>

## IDeckLinkDeckControlStatusCallback_v8_1::VTRControlStateChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 72 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback_v8_1::VTRControlStateChanged(BMDDeckControlVTRControlState_v8_1 newState,BMDDeckControlError error)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434203"></a>

## IDeckLinkDeckControlStatusCallback_v8_1::DeckControlEventReceived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 73 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback_v8_1::DeckControlEventReceived(BMDDeckControlEvent event,BMDDeckControlError error)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434204"></a>

## IDeckLinkDeckControlStatusCallback_v8_1::DeckControlStatusChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 74 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback_v8_1::DeckControlStatusChanged(BMDDeckControlStatusFlags flags,uint32_t mask)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434205"></a>

## IDeckLinkDeckControlStatusCallback_v8_1::~IDeckLinkDeckControlStatusCallback_v8_1

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 77 · function

```
IDeckLinkDeckControlStatusCallback_v8_1::~IDeckLinkDeckControlStatusCallback_v8_1()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-434206"></a>

## IDeckLinkDeckControl_v8_1::Open

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 85 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Open(BMDTimeScale timeScale,BMDTimeValue timeValue,bool timecodeIsDropFrame,BMDDeckControlError * error)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434207"></a>

## IDeckLinkDeckControl_v8_1::Close

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 86 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Close(bool standbyOn)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434208"></a>

## IDeckLinkDeckControl_v8_1::GetCurrentState

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 87 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetCurrentState(BMDDeckControlMode * mode,BMDDeckControlVTRControlState_v8_1 * vtrControlState,BMDDeckControlStatusFlags * flags)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434209"></a>

## IDeckLinkDeckControl_v8_1::SetStandby

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 88 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SetStandby(bool standbyOn)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434210"></a>

## IDeckLinkDeckControl_v8_1::SendCommand

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 89 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SendCommand(uint8_t * inBuffer,uint32_t inBufferSize,uint8_t * outBuffer,uint32_t * outDataSize,uint32_t outBufferSize,BMDDeckControlError * error)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434211"></a>

## IDeckLinkDeckControl_v8_1::Play

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 90 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Play(BMDDeckControlError * error)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434212"></a>

## IDeckLinkDeckControl_v8_1::Stop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 91 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Stop(BMDDeckControlError * error)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434213"></a>

## IDeckLinkDeckControl_v8_1::TogglePlayStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 92 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::TogglePlayStop(BMDDeckControlError * error)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434214"></a>

## IDeckLinkDeckControl_v8_1::Eject

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 93 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Eject(BMDDeckControlError * error)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434215"></a>

## IDeckLinkDeckControl_v8_1::GoToTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 94 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GoToTimecode(BMDTimecodeBCD timecode,BMDDeckControlError * error)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434216"></a>

## IDeckLinkDeckControl_v8_1::FastForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 95 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::FastForward(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434217"></a>

## IDeckLinkDeckControl_v8_1::Rewind

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 96 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Rewind(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434218"></a>

## IDeckLinkDeckControl_v8_1::StepForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 97 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::StepForward(BMDDeckControlError * error)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434219"></a>

## IDeckLinkDeckControl_v8_1::StepBack

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 98 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::StepBack(BMDDeckControlError * error)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434220"></a>

## IDeckLinkDeckControl_v8_1::Jog

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 99 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Jog(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434221"></a>

## IDeckLinkDeckControl_v8_1::Shuttle

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 100 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Shuttle(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434222"></a>

## IDeckLinkDeckControl_v8_1::GetTimecodeString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 101 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetTimecodeString(const char ** currentTimeCode,BMDDeckControlError * error)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434223"></a>

## IDeckLinkDeckControl_v8_1::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 102 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetTimecode(IDeckLinkTimecode ** currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434224"></a>

## IDeckLinkDeckControl_v8_1::GetTimecodeBCD

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 103 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetTimecodeBCD(BMDTimecodeBCD * currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434225"></a>

## IDeckLinkDeckControl_v8_1::SetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 104 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SetPreroll(uint32_t prerollSeconds)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434226"></a>

## IDeckLinkDeckControl_v8_1::GetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 105 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetPreroll(uint32_t * prerollSeconds)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434227"></a>

## IDeckLinkDeckControl_v8_1::SetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 106 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SetExportOffset(int32_t exportOffsetFields)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434228"></a>

## IDeckLinkDeckControl_v8_1::GetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 107 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetExportOffset(int32_t * exportOffsetFields)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434229"></a>

## IDeckLinkDeckControl_v8_1::GetManualExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 108 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetManualExportOffset(int32_t * deckManualExportOffsetFields)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434230"></a>

## IDeckLinkDeckControl_v8_1::SetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 109 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SetCaptureOffset(int32_t captureOffsetFields)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434231"></a>

## IDeckLinkDeckControl_v8_1::GetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 110 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetCaptureOffset(int32_t * captureOffsetFields)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434232"></a>

## IDeckLinkDeckControl_v8_1::StartExport

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 111 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::StartExport(BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlExportModeOpsFlags exportModeOps,BMDDeckControlError * error)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434233"></a>

## IDeckLinkDeckControl_v8_1::StartCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 112 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::StartCapture(bool useVITC,BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434234"></a>

## IDeckLinkDeckControl_v8_1::GetDeviceID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 113 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::GetDeviceID(uint16_t * deviceId,BMDDeckControlError * error)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434235"></a>

## IDeckLinkDeckControl_v8_1::Abort

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 114 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::Abort(void)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434236"></a>

## IDeckLinkDeckControl_v8_1::CrashRecordStart

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 115 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::CrashRecordStart(BMDDeckControlError * error)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434237"></a>

## IDeckLinkDeckControl_v8_1::CrashRecordStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 116 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::CrashRecordStop(BMDDeckControlError * error)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434238"></a>

## IDeckLinkDeckControl_v8_1::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 117 · prototype

```
HRESULT IDeckLinkDeckControl_v8_1::SetCallback(IDeckLinkDeckControlStatusCallback_v8_1 * callback)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434239"></a>

## IDeckLinkDeckControl_v8_1::~IDeckLinkDeckControl_v8_1

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v8_1.h, строка 120 · function

```
IDeckLinkDeckControl_v8_1::~IDeckLinkDeckControl_v8_1()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-434240"></a>

## IDeckLinkInput_v9_2::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 61 · prototype

```
HRESULT IDeckLinkInput_v9_2::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags,BMDDisplayModeSupport_v10_11 * result,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434241"></a>

## IDeckLinkInput_v9_2::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 62 · prototype

```
HRESULT IDeckLinkInput_v9_2::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434242"></a>

## IDeckLinkInput_v9_2::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 64 · prototype

```
HRESULT IDeckLinkInput_v9_2::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434243"></a>

## IDeckLinkInput_v9_2::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 68 · prototype

```
HRESULT IDeckLinkInput_v9_2::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434244"></a>

## IDeckLinkInput_v9_2::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 69 · prototype

```
HRESULT IDeckLinkInput_v9_2::DisableVideoInput(void)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434245"></a>

## IDeckLinkInput_v9_2::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 70 · prototype

```
HRESULT IDeckLinkInput_v9_2::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434246"></a>

## IDeckLinkInput_v9_2::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 74 · prototype

```
HRESULT IDeckLinkInput_v9_2::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434247"></a>

## IDeckLinkInput_v9_2::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 75 · prototype

```
HRESULT IDeckLinkInput_v9_2::DisableAudioInput(void)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434248"></a>

## IDeckLinkInput_v9_2::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 76 · prototype

```
HRESULT IDeckLinkInput_v9_2::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434249"></a>

## IDeckLinkInput_v9_2::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 80 · prototype

```
HRESULT IDeckLinkInput_v9_2::StartStreams(void)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434250"></a>

## IDeckLinkInput_v9_2::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 81 · prototype

```
HRESULT IDeckLinkInput_v9_2::StopStreams(void)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434251"></a>

## IDeckLinkInput_v9_2::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 82 · prototype

```
HRESULT IDeckLinkInput_v9_2::PauseStreams(void)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434252"></a>

## IDeckLinkInput_v9_2::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 83 · prototype

```
HRESULT IDeckLinkInput_v9_2::FlushStreams(void)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434253"></a>

## IDeckLinkInput_v9_2::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 84 · prototype

```
HRESULT IDeckLinkInput_v9_2::SetCallback(IDeckLinkInputCallback_v11_5_1 * theCallback)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434254"></a>

## IDeckLinkInput_v9_2::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 88 · prototype

```
HRESULT IDeckLinkInput_v9_2::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434255"></a>

## IDeckLinkInput_v9_2::~IDeckLinkInput_v9_2

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_2.h, строка 91 · function

```
IDeckLinkInput_v9_2::~IDeckLinkInput_v9_2()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-434256"></a>

## IDeckLinkOutput_v9_9::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 60 · prototype

```
HRESULT IDeckLinkOutput_v9_9::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoOutputFlags flags,BMDDisplayModeSupport_v10_11 * result,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434257"></a>

## IDeckLinkOutput_v9_9::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 61 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434258"></a>

## IDeckLinkOutput_v9_9::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 63 · prototype

```
HRESULT IDeckLinkOutput_v9_9::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434259"></a>

## IDeckLinkOutput_v9_9::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 67 · prototype

```
HRESULT IDeckLinkOutput_v9_9::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434260"></a>

## IDeckLinkOutput_v9_9::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 68 · prototype

```
HRESULT IDeckLinkOutput_v9_9::DisableVideoOutput(void)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434261"></a>

## IDeckLinkOutput_v9_9::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 70 · prototype

```
HRESULT IDeckLinkOutput_v9_9::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434262"></a>

## IDeckLinkOutput_v9_9::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 71 · prototype

```
HRESULT IDeckLinkOutput_v9_9::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame ** outFrame)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434263"></a>

## IDeckLinkOutput_v9_9::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 72 · prototype

```
HRESULT IDeckLinkOutput_v9_9::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434264"></a>

## IDeckLinkOutput_v9_9::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 74 · prototype

```
HRESULT IDeckLinkOutput_v9_9::DisplayVideoFrameSync(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434265"></a>

## IDeckLinkOutput_v9_9::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 75 · prototype

```
HRESULT IDeckLinkOutput_v9_9::ScheduleVideoFrame(IDeckLinkVideoFrame * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434266"></a>

## IDeckLinkOutput_v9_9::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 76 · prototype

```
HRESULT IDeckLinkOutput_v9_9::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434267"></a>

## IDeckLinkOutput_v9_9::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 77 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434268"></a>

## IDeckLinkOutput_v9_9::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 81 · prototype

```
HRESULT IDeckLinkOutput_v9_9::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434269"></a>

## IDeckLinkOutput_v9_9::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 82 · prototype

```
HRESULT IDeckLinkOutput_v9_9::DisableAudioOutput(void)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434270"></a>

## IDeckLinkOutput_v9_9::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 84 · prototype

```
HRESULT IDeckLinkOutput_v9_9::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434271"></a>

## IDeckLinkOutput_v9_9::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 86 · prototype

```
HRESULT IDeckLinkOutput_v9_9::BeginAudioPreroll(void)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434272"></a>

## IDeckLinkOutput_v9_9::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 87 · prototype

```
HRESULT IDeckLinkOutput_v9_9::EndAudioPreroll(void)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434273"></a>

## IDeckLinkOutput_v9_9::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 88 · prototype

```
HRESULT IDeckLinkOutput_v9_9::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434274"></a>

## IDeckLinkOutput_v9_9::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 90 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434275"></a>

## IDeckLinkOutput_v9_9::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 91 · prototype

```
HRESULT IDeckLinkOutput_v9_9::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434276"></a>

## IDeckLinkOutput_v9_9::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 93 · prototype

```
HRESULT IDeckLinkOutput_v9_9::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434277"></a>

## IDeckLinkOutput_v9_9::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 97 · prototype

```
HRESULT IDeckLinkOutput_v9_9::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434278"></a>

## IDeckLinkOutput_v9_9::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 98 · prototype

```
HRESULT IDeckLinkOutput_v9_9::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434279"></a>

## IDeckLinkOutput_v9_9::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 99 · prototype

```
HRESULT IDeckLinkOutput_v9_9::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434280"></a>

## IDeckLinkOutput_v9_9::GetScheduledStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 100 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetScheduledStreamTime(BMDTimeScale desiredTimeScale,BMDTimeValue * streamTime,double * playbackSpeed)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434281"></a>

## IDeckLinkOutput_v9_9::GetReferenceStatus

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 101 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetReferenceStatus(BMDReferenceStatus * referenceStatus)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434282"></a>

## IDeckLinkOutput_v9_9::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 105 · prototype

```
HRESULT IDeckLinkOutput_v9_9::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434283"></a>

## IDeckLinkOutput_v9_9::~IDeckLinkOutput_v9_9

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/DeckLinkAPI_v9_9.h, строка 108 · function

```
IDeckLinkOutput_v9_9::~IDeckLinkOutput_v9_9()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-434284"></a>

## IUnknown::QueryInterface

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/LinuxCOM.h, строка 109 · prototype

```
HRESULT STDMETHODCALLTYPE IUnknown::QueryInterface(REFIID iid,LPVOID * ppv)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434285"></a>

## IUnknown::AddRef

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/LinuxCOM.h, строка 110 · prototype

```
ULONG STDMETHODCALLTYPE IUnknown::AddRef(void)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434286"></a>

## IUnknown::Release

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Linux/LinuxCOM.h, строка 111 · prototype

```
ULONG STDMETHODCALLTYPE IUnknown::Release(void)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434287"></a>

## IDeckLinkVideoOutputCallback::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 706 · prototype

```
HRESULT IDeckLinkVideoOutputCallback::ScheduledFrameCompleted(IDeckLinkVideoFrame * completedFrame,BMDOutputFrameCompletionResult result)
```

Явное объявление · строки 706–706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434288"></a>

## IDeckLinkVideoOutputCallback::ScheduledPlaybackHasStopped

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 707 · prototype

```
HRESULT IDeckLinkVideoOutputCallback::ScheduledPlaybackHasStopped(void)
```

Явное объявление · строки 707–707

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434289"></a>

## IDeckLinkVideoOutputCallback::~IDeckLinkVideoOutputCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 710 · function

```
IDeckLinkVideoOutputCallback::~IDeckLinkVideoOutputCallback()
```

AST · строки 710–710

```
710 Пустое тело функции.
```

<a id="sym-434290"></a>

## IDeckLinkInputCallback::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 718 · prototype

```
HRESULT IDeckLinkInputCallback::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434291"></a>

## IDeckLinkInputCallback::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 719 · prototype

```
HRESULT IDeckLinkInputCallback::VideoInputFrameArrived(IDeckLinkVideoInputFrame * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434292"></a>

## IDeckLinkInputCallback::~IDeckLinkInputCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 722 · function

```
IDeckLinkInputCallback::~IDeckLinkInputCallback()
```

AST · строки 722–722

```
722 Пустое тело функции.
```

<a id="sym-434293"></a>

## IDeckLinkEncoderInputCallback::VideoInputSignalChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 730 · prototype

```
HRESULT IDeckLinkEncoderInputCallback::VideoInputSignalChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434294"></a>

## IDeckLinkEncoderInputCallback::VideoPacketArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 731 · prototype

```
HRESULT IDeckLinkEncoderInputCallback::VideoPacketArrived(IDeckLinkEncoderVideoPacket * videoPacket)
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434295"></a>

## IDeckLinkEncoderInputCallback::AudioPacketArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 732 · prototype

```
HRESULT IDeckLinkEncoderInputCallback::AudioPacketArrived(IDeckLinkEncoderAudioPacket * audioPacket)
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434296"></a>

## IDeckLinkEncoderInputCallback::~IDeckLinkEncoderInputCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 735 · function

```
IDeckLinkEncoderInputCallback::~IDeckLinkEncoderInputCallback()
```

AST · строки 735–735

```
735 Пустое тело функции.
```

<a id="sym-434297"></a>

## IDeckLinkMemoryAllocator::AllocateBuffer

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 743 · prototype

```
HRESULT IDeckLinkMemoryAllocator::AllocateBuffer(uint32_t bufferSize,void ** allocatedBuffer)
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434298"></a>

## IDeckLinkMemoryAllocator::ReleaseBuffer

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 744 · prototype

```
HRESULT IDeckLinkMemoryAllocator::ReleaseBuffer(void * buffer)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434299"></a>

## IDeckLinkMemoryAllocator::Commit

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 745 · prototype

```
HRESULT IDeckLinkMemoryAllocator::Commit(void)
```

Явное объявление · строки 745–745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434300"></a>

## IDeckLinkMemoryAllocator::Decommit

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 746 · prototype

```
HRESULT IDeckLinkMemoryAllocator::Decommit(void)
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434301"></a>

## IDeckLinkAudioOutputCallback::RenderAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 754 · prototype

```
HRESULT IDeckLinkAudioOutputCallback::RenderAudioSamples(bool preroll)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434302"></a>

## IDeckLinkIterator::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 762 · prototype

```
HRESULT IDeckLinkIterator::Next(IDeckLink ** deckLinkInstance)
```

Явное объявление · строки 762–762

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434303"></a>

## IDeckLinkAPIInformation::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 770 · prototype

```
HRESULT IDeckLinkAPIInformation::GetFlag(BMDDeckLinkAPIInformationID cfgID,bool * value)
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434304"></a>

## IDeckLinkAPIInformation::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 771 · prototype

```
HRESULT IDeckLinkAPIInformation::GetInt(BMDDeckLinkAPIInformationID cfgID,int64_t * value)
```

Явное объявление · строки 771–771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434305"></a>

## IDeckLinkAPIInformation::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 772 · prototype

```
HRESULT IDeckLinkAPIInformation::GetFloat(BMDDeckLinkAPIInformationID cfgID,double * value)
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434306"></a>

## IDeckLinkAPIInformation::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 773 · prototype

```
HRESULT IDeckLinkAPIInformation::GetString(BMDDeckLinkAPIInformationID cfgID,CFStringRef * value)
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434307"></a>

## IDeckLinkAPIInformation::~IDeckLinkAPIInformation

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 776 · function

```
IDeckLinkAPIInformation::~IDeckLinkAPIInformation()
```

AST · строки 776–776

```
776 Пустое тело функции.
```

<a id="sym-434308"></a>

## IDeckLinkOutput::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 784 · prototype

```
HRESULT IDeckLinkOutput::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedPixelFormat,BMDVideoOutputConversionMode conversionMode,BMDSupportedVideoModeFlags flags,BMDDisplayMode * actualMode,bool * supported)
```

Явное объявление · строки 784–784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434309"></a>

## IDeckLinkOutput::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 785 · prototype

```
HRESULT IDeckLinkOutput::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434310"></a>

## IDeckLinkOutput::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 786 · prototype

```
HRESULT IDeckLinkOutput::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 786–786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434311"></a>

## IDeckLinkOutput::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 787 · prototype

```
HRESULT IDeckLinkOutput::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434312"></a>

## IDeckLinkOutput::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 791 · prototype

```
HRESULT IDeckLinkOutput::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434313"></a>

## IDeckLinkOutput::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 792 · prototype

```
HRESULT IDeckLinkOutput::DisableVideoOutput(void)
```

Явное объявление · строки 792–792

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434314"></a>

## IDeckLinkOutput::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 793 · prototype

```
HRESULT IDeckLinkOutput::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434315"></a>

## IDeckLinkOutput::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 794 · prototype

```
HRESULT IDeckLinkOutput::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame ** outFrame)
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434316"></a>

## IDeckLinkOutput::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 795 · prototype

```
HRESULT IDeckLinkOutput::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434317"></a>

## IDeckLinkOutput::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 796 · prototype

```
HRESULT IDeckLinkOutput::DisplayVideoFrameSync(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434318"></a>

## IDeckLinkOutput::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 797 · prototype

```
HRESULT IDeckLinkOutput::ScheduleVideoFrame(IDeckLinkVideoFrame * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 797–797

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434319"></a>

## IDeckLinkOutput::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 798 · prototype

```
HRESULT IDeckLinkOutput::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 798–798

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434320"></a>

## IDeckLinkOutput::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 799 · prototype

```
HRESULT IDeckLinkOutput::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434321"></a>

## IDeckLinkOutput::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 803 · prototype

```
HRESULT IDeckLinkOutput::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 803–803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434322"></a>

## IDeckLinkOutput::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 804 · prototype

```
HRESULT IDeckLinkOutput::DisableAudioOutput(void)
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434323"></a>

## IDeckLinkOutput::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 805 · prototype

```
HRESULT IDeckLinkOutput::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434324"></a>

## IDeckLinkOutput::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 806 · prototype

```
HRESULT IDeckLinkOutput::BeginAudioPreroll(void)
```

Явное объявление · строки 806–806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434325"></a>

## IDeckLinkOutput::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 807 · prototype

```
HRESULT IDeckLinkOutput::EndAudioPreroll(void)
```

Явное объявление · строки 807–807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434326"></a>

## IDeckLinkOutput::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 808 · prototype

```
HRESULT IDeckLinkOutput::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 808–808

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434327"></a>

## IDeckLinkOutput::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 809 · prototype

```
HRESULT IDeckLinkOutput::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434328"></a>

## IDeckLinkOutput::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 810 · prototype

```
HRESULT IDeckLinkOutput::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434329"></a>

## IDeckLinkOutput::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 811 · prototype

```
HRESULT IDeckLinkOutput::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 811–811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434330"></a>

## IDeckLinkOutput::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 815 · prototype

```
HRESULT IDeckLinkOutput::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434331"></a>

## IDeckLinkOutput::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 816 · prototype

```
HRESULT IDeckLinkOutput::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434332"></a>

## IDeckLinkOutput::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 817 · prototype

```
HRESULT IDeckLinkOutput::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 817–817

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434333"></a>

## IDeckLinkOutput::GetScheduledStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 818 · prototype

```
HRESULT IDeckLinkOutput::GetScheduledStreamTime(BMDTimeScale desiredTimeScale,BMDTimeValue * streamTime,double * playbackSpeed)
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434334"></a>

## IDeckLinkOutput::GetReferenceStatus

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 819 · prototype

```
HRESULT IDeckLinkOutput::GetReferenceStatus(BMDReferenceStatus * referenceStatus)
```

Явное объявление · строки 819–819

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434335"></a>

## IDeckLinkOutput::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 823 · prototype

```
HRESULT IDeckLinkOutput::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 823–823

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434336"></a>

## IDeckLinkOutput::GetFrameCompletionReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 824 · prototype

```
HRESULT IDeckLinkOutput::GetFrameCompletionReferenceTimestamp(IDeckLinkVideoFrame * theFrame,BMDTimeScale desiredTimeScale,BMDTimeValue * frameCompletionTimestamp)
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434337"></a>

## IDeckLinkOutput::~IDeckLinkOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 827 · function

```
IDeckLinkOutput::~IDeckLinkOutput()
```

AST · строки 827–827

```
827 Пустое тело функции.
```

<a id="sym-434338"></a>

## IDeckLinkInput::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 835 · prototype

```
HRESULT IDeckLinkInput::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedPixelFormat,BMDVideoInputConversionMode conversionMode,BMDSupportedVideoModeFlags flags,BMDDisplayMode * actualMode,bool * supported)
```

Явное объявление · строки 835–835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434339"></a>

## IDeckLinkInput::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 836 · prototype

```
HRESULT IDeckLinkInput::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434340"></a>

## IDeckLinkInput::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 837 · prototype

```
HRESULT IDeckLinkInput::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 837–837

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434341"></a>

## IDeckLinkInput::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 838 · prototype

```
HRESULT IDeckLinkInput::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 838–838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434342"></a>

## IDeckLinkInput::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 842 · prototype

```
HRESULT IDeckLinkInput::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434343"></a>

## IDeckLinkInput::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 843 · prototype

```
HRESULT IDeckLinkInput::DisableVideoInput(void)
```

Явное объявление · строки 843–843

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434344"></a>

## IDeckLinkInput::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 844 · prototype

```
HRESULT IDeckLinkInput::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 844–844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434345"></a>

## IDeckLinkInput::SetVideoInputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 845 · prototype

```
HRESULT IDeckLinkInput::SetVideoInputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434346"></a>

## IDeckLinkInput::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 849 · prototype

```
HRESULT IDeckLinkInput::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434347"></a>

## IDeckLinkInput::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 850 · prototype

```
HRESULT IDeckLinkInput::DisableAudioInput(void)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434348"></a>

## IDeckLinkInput::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 851 · prototype

```
HRESULT IDeckLinkInput::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 851–851

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434349"></a>

## IDeckLinkInput::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 855 · prototype

```
HRESULT IDeckLinkInput::StartStreams(void)
```

Явное объявление · строки 855–855

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434350"></a>

## IDeckLinkInput::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 856 · prototype

```
HRESULT IDeckLinkInput::StopStreams(void)
```

Явное объявление · строки 856–856

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434351"></a>

## IDeckLinkInput::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 857 · prototype

```
HRESULT IDeckLinkInput::PauseStreams(void)
```

Явное объявление · строки 857–857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434352"></a>

## IDeckLinkInput::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 858 · prototype

```
HRESULT IDeckLinkInput::FlushStreams(void)
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434353"></a>

## IDeckLinkInput::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 859 · prototype

```
HRESULT IDeckLinkInput::SetCallback(IDeckLinkInputCallback * theCallback)
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434354"></a>

## IDeckLinkInput::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 863 · prototype

```
HRESULT IDeckLinkInput::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 863–863

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434355"></a>

## IDeckLinkInput::~IDeckLinkInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 866 · function

```
IDeckLinkInput::~IDeckLinkInput()
```

AST · строки 866–866

```
866 Пустое тело функции.
```

<a id="sym-434356"></a>

## IDeckLinkHDMIInputEDID::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 874 · prototype

```
HRESULT IDeckLinkHDMIInputEDID::SetInt(BMDDeckLinkHDMIInputEDIDID cfgID,int64_t value)
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434357"></a>

## IDeckLinkHDMIInputEDID::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 875 · prototype

```
HRESULT IDeckLinkHDMIInputEDID::GetInt(BMDDeckLinkHDMIInputEDIDID cfgID,int64_t * value)
```

Явное объявление · строки 875–875

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434358"></a>

## IDeckLinkHDMIInputEDID::WriteToEDID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 876 · prototype

```
HRESULT IDeckLinkHDMIInputEDID::WriteToEDID(void)
```

Явное объявление · строки 876–876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434359"></a>

## IDeckLinkHDMIInputEDID::~IDeckLinkHDMIInputEDID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 879 · function

```
IDeckLinkHDMIInputEDID::~IDeckLinkHDMIInputEDID()
```

AST · строки 879–879

```
879 Пустое тело функции.
```

<a id="sym-434360"></a>

## IDeckLinkEncoderInput::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 887 · prototype

```
HRESULT IDeckLinkEncoderInput::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedCodec,uint32_t requestedCodecProfile,BMDSupportedVideoModeFlags flags,bool * supported)
```

Явное объявление · строки 887–887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434361"></a>

## IDeckLinkEncoderInput::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 888 · prototype

```
HRESULT IDeckLinkEncoderInput::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 888–888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434362"></a>

## IDeckLinkEncoderInput::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 889 · prototype

```
HRESULT IDeckLinkEncoderInput::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 889–889

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434363"></a>

## IDeckLinkEncoderInput::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 893 · prototype

```
HRESULT IDeckLinkEncoderInput::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 893–893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434364"></a>

## IDeckLinkEncoderInput::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 894 · prototype

```
HRESULT IDeckLinkEncoderInput::DisableVideoInput(void)
```

Явное объявление · строки 894–894

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434365"></a>

## IDeckLinkEncoderInput::GetAvailablePacketsCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 895 · prototype

```
HRESULT IDeckLinkEncoderInput::GetAvailablePacketsCount(uint32_t * availablePacketsCount)
```

Явное объявление · строки 895–895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434366"></a>

## IDeckLinkEncoderInput::SetMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 896 · prototype

```
HRESULT IDeckLinkEncoderInput::SetMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 896–896

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434367"></a>

## IDeckLinkEncoderInput::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 900 · prototype

```
HRESULT IDeckLinkEncoderInput::EnableAudioInput(BMDAudioFormat audioFormat,BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434368"></a>

## IDeckLinkEncoderInput::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 901 · prototype

```
HRESULT IDeckLinkEncoderInput::DisableAudioInput(void)
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434369"></a>

## IDeckLinkEncoderInput::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 902 · prototype

```
HRESULT IDeckLinkEncoderInput::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 902–902

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434370"></a>

## IDeckLinkEncoderInput::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 906 · prototype

```
HRESULT IDeckLinkEncoderInput::StartStreams(void)
```

Явное объявление · строки 906–906

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434371"></a>

## IDeckLinkEncoderInput::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 907 · prototype

```
HRESULT IDeckLinkEncoderInput::StopStreams(void)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434372"></a>

## IDeckLinkEncoderInput::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 908 · prototype

```
HRESULT IDeckLinkEncoderInput::PauseStreams(void)
```

Явное объявление · строки 908–908

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434373"></a>

## IDeckLinkEncoderInput::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 909 · prototype

```
HRESULT IDeckLinkEncoderInput::FlushStreams(void)
```

Явное объявление · строки 909–909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434374"></a>

## IDeckLinkEncoderInput::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 910 · prototype

```
HRESULT IDeckLinkEncoderInput::SetCallback(IDeckLinkEncoderInputCallback * theCallback)
```

Явное объявление · строки 910–910

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434375"></a>

## IDeckLinkEncoderInput::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 914 · prototype

```
HRESULT IDeckLinkEncoderInput::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 914–914

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434376"></a>

## IDeckLinkEncoderInput::~IDeckLinkEncoderInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 917 · function

```
IDeckLinkEncoderInput::~IDeckLinkEncoderInput()
```

AST · строки 917–917

```
917 Пустое тело функции.
```

<a id="sym-434377"></a>

## IDeckLinkVideoFrame::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 925 · prototype

```
long IDeckLinkVideoFrame::GetWidth(void)
```

Явное объявление · строки 925–925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434378"></a>

## IDeckLinkVideoFrame::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 926 · prototype

```
long IDeckLinkVideoFrame::GetHeight(void)
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434379"></a>

## IDeckLinkVideoFrame::GetRowBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 927 · prototype

```
long IDeckLinkVideoFrame::GetRowBytes(void)
```

Явное объявление · строки 927–927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434380"></a>

## IDeckLinkVideoFrame::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 928 · prototype

```
BMDPixelFormat IDeckLinkVideoFrame::GetPixelFormat(void)
```

Явное объявление · строки 928–928

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434381"></a>

## IDeckLinkVideoFrame::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 929 · prototype

```
BMDFrameFlags IDeckLinkVideoFrame::GetFlags(void)
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434382"></a>

## IDeckLinkVideoFrame::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 930 · prototype

```
HRESULT IDeckLinkVideoFrame::GetBytes(void ** buffer)
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434383"></a>

## IDeckLinkVideoFrame::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 931 · prototype

```
HRESULT IDeckLinkVideoFrame::GetTimecode(BMDTimecodeFormat format,IDeckLinkTimecode ** timecode)
```

Явное объявление · строки 931–931

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434384"></a>

## IDeckLinkVideoFrame::GetAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 932 · prototype

```
HRESULT IDeckLinkVideoFrame::GetAncillaryData(IDeckLinkVideoFrameAncillary ** ancillary)
```

Явное объявление · строки 932–932

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434385"></a>

## IDeckLinkVideoFrame::~IDeckLinkVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 935 · function

```
IDeckLinkVideoFrame::~IDeckLinkVideoFrame()
```

AST · строки 935–935

```
935 Пустое тело функции.
```

<a id="sym-434386"></a>

## IDeckLinkMutableVideoFrame::SetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 943 · prototype

```
HRESULT IDeckLinkMutableVideoFrame::SetFlags(BMDFrameFlags newFlags)
```

Явное объявление · строки 943–943

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434387"></a>

## IDeckLinkMutableVideoFrame::SetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 944 · prototype

```
HRESULT IDeckLinkMutableVideoFrame::SetTimecode(BMDTimecodeFormat format,IDeckLinkTimecode * timecode)
```

Явное объявление · строки 944–944

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434388"></a>

## IDeckLinkMutableVideoFrame::SetTimecodeFromComponents

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 945 · prototype

```
HRESULT IDeckLinkMutableVideoFrame::SetTimecodeFromComponents(BMDTimecodeFormat format,uint8_t hours,uint8_t minutes,uint8_t seconds,uint8_t frames,BMDTimecodeFlags flags)
```

Явное объявление · строки 945–945

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434389"></a>

## IDeckLinkMutableVideoFrame::SetAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 946 · prototype

```
HRESULT IDeckLinkMutableVideoFrame::SetAncillaryData(IDeckLinkVideoFrameAncillary * ancillary)
```

Явное объявление · строки 946–946

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434390"></a>

## IDeckLinkMutableVideoFrame::SetTimecodeUserBits

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 947 · prototype

```
HRESULT IDeckLinkMutableVideoFrame::SetTimecodeUserBits(BMDTimecodeFormat format,BMDTimecodeUserBits userBits)
```

Явное объявление · строки 947–947

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434391"></a>

## IDeckLinkMutableVideoFrame::~IDeckLinkMutableVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 950 · function

```
IDeckLinkMutableVideoFrame::~IDeckLinkMutableVideoFrame()
```

AST · строки 950–950

```
950 Пустое тело функции.
```

<a id="sym-434392"></a>

## IDeckLinkVideoFrame3DExtensions::Get3DPackingFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 958 · prototype

```
BMDVideo3DPackingFormat IDeckLinkVideoFrame3DExtensions::Get3DPackingFormat(void)
```

Явное объявление · строки 958–958

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434393"></a>

## IDeckLinkVideoFrame3DExtensions::GetFrameForRightEye

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 959 · prototype

```
HRESULT IDeckLinkVideoFrame3DExtensions::GetFrameForRightEye(IDeckLinkVideoFrame ** rightEyeFrame)
```

Явное объявление · строки 959–959

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434394"></a>

## IDeckLinkVideoFrame3DExtensions::~IDeckLinkVideoFrame3DExtensions

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 962 · function

```
IDeckLinkVideoFrame3DExtensions::~IDeckLinkVideoFrame3DExtensions()
```

AST · строки 962–962

```
962 Пустое тело функции.
```

<a id="sym-434395"></a>

## IDeckLinkVideoFrameMetadataExtensions::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 970 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions::GetInt(BMDDeckLinkFrameMetadataID metadataID,int64_t * value)
```

Явное объявление · строки 970–970

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434396"></a>

## IDeckLinkVideoFrameMetadataExtensions::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 971 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions::GetFloat(BMDDeckLinkFrameMetadataID metadataID,double * value)
```

Явное объявление · строки 971–971

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434397"></a>

## IDeckLinkVideoFrameMetadataExtensions::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 972 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions::GetFlag(BMDDeckLinkFrameMetadataID metadataID,bool * value)
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434398"></a>

## IDeckLinkVideoFrameMetadataExtensions::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 973 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions::GetString(BMDDeckLinkFrameMetadataID metadataID,CFStringRef * value)
```

Явное объявление · строки 973–973

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434399"></a>

## IDeckLinkVideoFrameMetadataExtensions::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 974 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions::GetBytes(BMDDeckLinkFrameMetadataID metadataID,void * buffer,uint32_t * bufferSize)
```

Явное объявление · строки 974–974

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434400"></a>

## IDeckLinkVideoFrameMetadataExtensions::~IDeckLinkVideoFrameMetadataExtensions

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 977 · function

```
IDeckLinkVideoFrameMetadataExtensions::~IDeckLinkVideoFrameMetadataExtensions()
```

AST · строки 977–977

```
977 Пустое тело функции.
```

<a id="sym-434401"></a>

## IDeckLinkVideoInputFrame::GetStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 985 · prototype

```
HRESULT IDeckLinkVideoInputFrame::GetStreamTime(BMDTimeValue * frameTime,BMDTimeValue * frameDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434402"></a>

## IDeckLinkVideoInputFrame::GetHardwareReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 986 · prototype

```
HRESULT IDeckLinkVideoInputFrame::GetHardwareReferenceTimestamp(BMDTimeScale timeScale,BMDTimeValue * frameTime,BMDTimeValue * frameDuration)
```

Явное объявление · строки 986–986

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434403"></a>

## IDeckLinkVideoInputFrame::~IDeckLinkVideoInputFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 989 · function

```
IDeckLinkVideoInputFrame::~IDeckLinkVideoInputFrame()
```

AST · строки 989–989

```
989 Пустое тело функции.
```

<a id="sym-434404"></a>

## IDeckLinkAncillaryPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 997 · prototype

```
HRESULT IDeckLinkAncillaryPacket::GetBytes(BMDAncillaryPacketFormat format,const void ** data,uint32_t * size)
```

Явное объявление · строки 997–997

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434405"></a>

## IDeckLinkAncillaryPacket::GetDID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 998 · prototype

```
uint8_t IDeckLinkAncillaryPacket::GetDID(void)
```

Явное объявление · строки 998–998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434406"></a>

## IDeckLinkAncillaryPacket::GetSDID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 999 · prototype

```
uint8_t IDeckLinkAncillaryPacket::GetSDID(void)
```

Явное объявление · строки 999–999

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434407"></a>

## IDeckLinkAncillaryPacket::GetLineNumber

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1000 · prototype

```
uint32_t IDeckLinkAncillaryPacket::GetLineNumber(void)
```

Явное объявление · строки 1000–1000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434408"></a>

## IDeckLinkAncillaryPacket::GetDataStreamIndex

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1001 · prototype

```
uint8_t IDeckLinkAncillaryPacket::GetDataStreamIndex(void)
```

Явное объявление · строки 1001–1001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434409"></a>

## IDeckLinkAncillaryPacket::~IDeckLinkAncillaryPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1004 · function

```
IDeckLinkAncillaryPacket::~IDeckLinkAncillaryPacket()
```

AST · строки 1004–1004

```
1004 Пустое тело функции.
```

<a id="sym-434410"></a>

## IDeckLinkAncillaryPacketIterator::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1012 · prototype

```
HRESULT IDeckLinkAncillaryPacketIterator::Next(IDeckLinkAncillaryPacket ** packet)
```

Явное объявление · строки 1012–1012

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434411"></a>

## IDeckLinkAncillaryPacketIterator::~IDeckLinkAncillaryPacketIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1015 · function

```
IDeckLinkAncillaryPacketIterator::~IDeckLinkAncillaryPacketIterator()
```

AST · строки 1015–1015

```
1015 Пустое тело функции.
```

<a id="sym-434412"></a>

## IDeckLinkVideoFrameAncillaryPackets::GetPacketIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1023 · prototype

```
HRESULT IDeckLinkVideoFrameAncillaryPackets::GetPacketIterator(IDeckLinkAncillaryPacketIterator ** iterator)
```

Явное объявление · строки 1023–1023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434413"></a>

## IDeckLinkVideoFrameAncillaryPackets::GetFirstPacketByID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1024 · prototype

```
HRESULT IDeckLinkVideoFrameAncillaryPackets::GetFirstPacketByID(uint8_t DID,uint8_t SDID,IDeckLinkAncillaryPacket ** packet)
```

Явное объявление · строки 1024–1024

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434414"></a>

## IDeckLinkVideoFrameAncillaryPackets::AttachPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1025 · prototype

```
HRESULT IDeckLinkVideoFrameAncillaryPackets::AttachPacket(IDeckLinkAncillaryPacket * packet)
```

Явное объявление · строки 1025–1025

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434415"></a>

## IDeckLinkVideoFrameAncillaryPackets::DetachPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1026 · prototype

```
HRESULT IDeckLinkVideoFrameAncillaryPackets::DetachPacket(IDeckLinkAncillaryPacket * packet)
```

Явное объявление · строки 1026–1026

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434416"></a>

## IDeckLinkVideoFrameAncillaryPackets::DetachAllPackets

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1027 · prototype

```
HRESULT IDeckLinkVideoFrameAncillaryPackets::DetachAllPackets(void)
```

Явное объявление · строки 1027–1027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434417"></a>

## IDeckLinkVideoFrameAncillaryPackets::~IDeckLinkVideoFrameAncillaryPackets

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1030 · function

```
IDeckLinkVideoFrameAncillaryPackets::~IDeckLinkVideoFrameAncillaryPackets()
```

AST · строки 1030–1030

```
1030 Пустое тело функции.
```

<a id="sym-434418"></a>

## IDeckLinkVideoFrameAncillary::GetBufferForVerticalBlankingLine

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1038 · prototype

```
HRESULT IDeckLinkVideoFrameAncillary::GetBufferForVerticalBlankingLine(uint32_t lineNumber,void ** buffer)
```

Явное объявление · строки 1038–1038

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434419"></a>

## IDeckLinkVideoFrameAncillary::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1039 · prototype

```
BMDPixelFormat IDeckLinkVideoFrameAncillary::GetPixelFormat(void)
```

Явное объявление · строки 1039–1039

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434420"></a>

## IDeckLinkVideoFrameAncillary::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1040 · prototype

```
BMDDisplayMode IDeckLinkVideoFrameAncillary::GetDisplayMode(void)
```

Явное объявление · строки 1040–1040

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434421"></a>

## IDeckLinkVideoFrameAncillary::~IDeckLinkVideoFrameAncillary

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1043 · function

```
IDeckLinkVideoFrameAncillary::~IDeckLinkVideoFrameAncillary()
```

AST · строки 1043–1043

```
1043 Пустое тело функции.
```

<a id="sym-434422"></a>

## IDeckLinkEncoderPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1051 · prototype

```
HRESULT IDeckLinkEncoderPacket::GetBytes(void ** buffer)
```

Явное объявление · строки 1051–1051

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434423"></a>

## IDeckLinkEncoderPacket::GetSize

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1052 · prototype

```
long IDeckLinkEncoderPacket::GetSize(void)
```

Явное объявление · строки 1052–1052

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434424"></a>

## IDeckLinkEncoderPacket::GetStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1053 · prototype

```
HRESULT IDeckLinkEncoderPacket::GetStreamTime(BMDTimeValue * frameTime,BMDTimeScale timeScale)
```

Явное объявление · строки 1053–1053

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434425"></a>

## IDeckLinkEncoderPacket::GetPacketType

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1054 · prototype

```
BMDPacketType IDeckLinkEncoderPacket::GetPacketType(void)
```

Явное объявление · строки 1054–1054

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434426"></a>

## IDeckLinkEncoderPacket::~IDeckLinkEncoderPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1057 · function

```
IDeckLinkEncoderPacket::~IDeckLinkEncoderPacket()
```

AST · строки 1057–1057

```
1057 Пустое тело функции.
```

<a id="sym-434427"></a>

## IDeckLinkEncoderVideoPacket::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1065 · prototype

```
BMDPixelFormat IDeckLinkEncoderVideoPacket::GetPixelFormat(void)
```

Явное объявление · строки 1065–1065

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434428"></a>

## IDeckLinkEncoderVideoPacket::GetHardwareReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1066 · prototype

```
HRESULT IDeckLinkEncoderVideoPacket::GetHardwareReferenceTimestamp(BMDTimeScale timeScale,BMDTimeValue * frameTime,BMDTimeValue * frameDuration)
```

Явное объявление · строки 1066–1066

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434429"></a>

## IDeckLinkEncoderVideoPacket::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1067 · prototype

```
HRESULT IDeckLinkEncoderVideoPacket::GetTimecode(BMDTimecodeFormat format,IDeckLinkTimecode ** timecode)
```

Явное объявление · строки 1067–1067

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434430"></a>

## IDeckLinkEncoderVideoPacket::~IDeckLinkEncoderVideoPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1070 · function

```
IDeckLinkEncoderVideoPacket::~IDeckLinkEncoderVideoPacket()
```

AST · строки 1070–1070

```
1070 Пустое тело функции.
```

<a id="sym-434431"></a>

## IDeckLinkEncoderAudioPacket::GetAudioFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1078 · prototype

```
BMDAudioFormat IDeckLinkEncoderAudioPacket::GetAudioFormat(void)
```

Явное объявление · строки 1078–1078

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434432"></a>

## IDeckLinkEncoderAudioPacket::~IDeckLinkEncoderAudioPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1081 · function

```
IDeckLinkEncoderAudioPacket::~IDeckLinkEncoderAudioPacket()
```

AST · строки 1081–1081

```
1081 Пустое тело функции.
```

<a id="sym-434433"></a>

## IDeckLinkH265NALPacket::GetUnitType

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1089 · prototype

```
HRESULT IDeckLinkH265NALPacket::GetUnitType(uint8_t * unitType)
```

Явное объявление · строки 1089–1089

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434434"></a>

## IDeckLinkH265NALPacket::GetBytesNoPrefix

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1090 · prototype

```
HRESULT IDeckLinkH265NALPacket::GetBytesNoPrefix(void ** buffer)
```

Явное объявление · строки 1090–1090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434435"></a>

## IDeckLinkH265NALPacket::GetSizeNoPrefix

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1091 · prototype

```
long IDeckLinkH265NALPacket::GetSizeNoPrefix(void)
```

Явное объявление · строки 1091–1091

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434436"></a>

## IDeckLinkH265NALPacket::~IDeckLinkH265NALPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1094 · function

```
IDeckLinkH265NALPacket::~IDeckLinkH265NALPacket()
```

AST · строки 1094–1094

```
1094 Пустое тело функции.
```

<a id="sym-434437"></a>

## IDeckLinkAudioInputPacket::GetSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1102 · prototype

```
long IDeckLinkAudioInputPacket::GetSampleFrameCount(void)
```

Явное объявление · строки 1102–1102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434438"></a>

## IDeckLinkAudioInputPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1103 · prototype

```
HRESULT IDeckLinkAudioInputPacket::GetBytes(void ** buffer)
```

Явное объявление · строки 1103–1103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434439"></a>

## IDeckLinkAudioInputPacket::GetPacketTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1104 · prototype

```
HRESULT IDeckLinkAudioInputPacket::GetPacketTime(BMDTimeValue * packetTime,BMDTimeScale timeScale)
```

Явное объявление · строки 1104–1104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434440"></a>

## IDeckLinkAudioInputPacket::~IDeckLinkAudioInputPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1107 · function

```
IDeckLinkAudioInputPacket::~IDeckLinkAudioInputPacket()
```

AST · строки 1107–1107

```
1107 Пустое тело функции.
```

<a id="sym-434441"></a>

## IDeckLinkScreenPreviewCallback::DrawFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1115 · prototype

```
HRESULT IDeckLinkScreenPreviewCallback::DrawFrame(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 1115–1115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434442"></a>

## IDeckLinkScreenPreviewCallback::~IDeckLinkScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1118 · function

```
IDeckLinkScreenPreviewCallback::~IDeckLinkScreenPreviewCallback()
```

AST · строки 1118–1118

```
1118 Пустое тело функции.
```

<a id="sym-434443"></a>

## IDeckLinkCocoaScreenPreviewCallback::~IDeckLinkCocoaScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1128 · function

```
IDeckLinkCocoaScreenPreviewCallback::~IDeckLinkCocoaScreenPreviewCallback()
```

AST · строки 1128–1128

```
1128 Пустое тело функции.
```

<a id="sym-434444"></a>

## IDeckLinkGLScreenPreviewHelper::InitializeGL

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1139 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper::InitializeGL(void)
```

Явное объявление · строки 1139–1139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434445"></a>

## IDeckLinkGLScreenPreviewHelper::PaintGL

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1140 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper::PaintGL(void)
```

Явное объявление · строки 1140–1140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434446"></a>

## IDeckLinkGLScreenPreviewHelper::SetFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1141 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper::SetFrame(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 1141–1141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434447"></a>

## IDeckLinkGLScreenPreviewHelper::Set3DPreviewFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1142 · prototype

```
HRESULT IDeckLinkGLScreenPreviewHelper::Set3DPreviewFormat(BMD3DPreviewFormat previewFormat)
```

Явное объявление · строки 1142–1142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434448"></a>

## IDeckLinkGLScreenPreviewHelper::~IDeckLinkGLScreenPreviewHelper

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1145 · function

```
IDeckLinkGLScreenPreviewHelper::~IDeckLinkGLScreenPreviewHelper()
```

AST · строки 1145–1145

```
1145 Пустое тело функции.
```

<a id="sym-434449"></a>

## IDeckLinkNotificationCallback::Notify

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1153 · prototype

```
HRESULT IDeckLinkNotificationCallback::Notify(BMDNotifications topic,uint64_t param1,uint64_t param2)
```

Явное объявление · строки 1153–1153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434450"></a>

## IDeckLinkNotification::Subscribe

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1161 · prototype

```
HRESULT IDeckLinkNotification::Subscribe(BMDNotifications topic,IDeckLinkNotificationCallback * theCallback)
```

Явное объявление · строки 1161–1161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434451"></a>

## IDeckLinkNotification::Unsubscribe

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1162 · prototype

```
HRESULT IDeckLinkNotification::Unsubscribe(BMDNotifications topic,IDeckLinkNotificationCallback * theCallback)
```

Явное объявление · строки 1162–1162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434452"></a>

## IDeckLinkNotification::~IDeckLinkNotification

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1165 · function

```
IDeckLinkNotification::~IDeckLinkNotification()
```

AST · строки 1165–1165

```
1165 Пустое тело функции.
```

<a id="sym-434453"></a>

## IDeckLinkProfileAttributes::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1173 · prototype

```
HRESULT IDeckLinkProfileAttributes::GetFlag(BMDDeckLinkAttributeID cfgID,bool * value)
```

Явное объявление · строки 1173–1173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434454"></a>

## IDeckLinkProfileAttributes::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1174 · prototype

```
HRESULT IDeckLinkProfileAttributes::GetInt(BMDDeckLinkAttributeID cfgID,int64_t * value)
```

Явное объявление · строки 1174–1174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434455"></a>

## IDeckLinkProfileAttributes::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1175 · prototype

```
HRESULT IDeckLinkProfileAttributes::GetFloat(BMDDeckLinkAttributeID cfgID,double * value)
```

Явное объявление · строки 1175–1175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434456"></a>

## IDeckLinkProfileAttributes::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1176 · prototype

```
HRESULT IDeckLinkProfileAttributes::GetString(BMDDeckLinkAttributeID cfgID,CFStringRef * value)
```

Явное объявление · строки 1176–1176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434457"></a>

## IDeckLinkProfileAttributes::~IDeckLinkProfileAttributes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1179 · function

```
IDeckLinkProfileAttributes::~IDeckLinkProfileAttributes()
```

AST · строки 1179–1179

```
1179 Пустое тело функции.
```

<a id="sym-434458"></a>

## IDeckLinkProfileIterator::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1187 · prototype

```
HRESULT IDeckLinkProfileIterator::Next(IDeckLinkProfile ** profile)
```

Явное объявление · строки 1187–1187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434459"></a>

## IDeckLinkProfileIterator::~IDeckLinkProfileIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1190 · function

```
IDeckLinkProfileIterator::~IDeckLinkProfileIterator()
```

AST · строки 1190–1190

```
1190 Пустое тело функции.
```

<a id="sym-434460"></a>

## IDeckLinkProfile::GetDevice

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1198 · prototype

```
HRESULT IDeckLinkProfile::GetDevice(IDeckLink ** device)
```

Явное объявление · строки 1198–1198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434461"></a>

## IDeckLinkProfile::IsActive

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1199 · prototype

```
HRESULT IDeckLinkProfile::IsActive(bool * isActive)
```

Явное объявление · строки 1199–1199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434462"></a>

## IDeckLinkProfile::SetActive

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1200 · prototype

```
HRESULT IDeckLinkProfile::SetActive(void)
```

Явное объявление · строки 1200–1200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434463"></a>

## IDeckLinkProfile::GetPeers

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1201 · prototype

```
HRESULT IDeckLinkProfile::GetPeers(IDeckLinkProfileIterator ** profileIterator)
```

Явное объявление · строки 1201–1201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434464"></a>

## IDeckLinkProfile::~IDeckLinkProfile

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1204 · function

```
IDeckLinkProfile::~IDeckLinkProfile()
```

AST · строки 1204–1204

```
1204 Пустое тело функции.
```

<a id="sym-434465"></a>

## IDeckLinkProfileCallback::ProfileChanging

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1212 · prototype

```
HRESULT IDeckLinkProfileCallback::ProfileChanging(IDeckLinkProfile * profileToBeActivated,bool streamsWillBeForcedToStop)
```

Явное объявление · строки 1212–1212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434466"></a>

## IDeckLinkProfileCallback::ProfileActivated

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1213 · prototype

```
HRESULT IDeckLinkProfileCallback::ProfileActivated(IDeckLinkProfile * activatedProfile)
```

Явное объявление · строки 1213–1213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434467"></a>

## IDeckLinkProfileCallback::~IDeckLinkProfileCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1216 · function

```
IDeckLinkProfileCallback::~IDeckLinkProfileCallback()
```

AST · строки 1216–1216

```
1216 Пустое тело функции.
```

<a id="sym-434468"></a>

## IDeckLinkProfileManager::GetProfiles

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1224 · prototype

```
HRESULT IDeckLinkProfileManager::GetProfiles(IDeckLinkProfileIterator ** profileIterator)
```

Явное объявление · строки 1224–1224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434469"></a>

## IDeckLinkProfileManager::GetProfile

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1225 · prototype

```
HRESULT IDeckLinkProfileManager::GetProfile(BMDProfileID profileID,IDeckLinkProfile ** profile)
```

Явное объявление · строки 1225–1225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434470"></a>

## IDeckLinkProfileManager::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1226 · prototype

```
HRESULT IDeckLinkProfileManager::SetCallback(IDeckLinkProfileCallback * callback)
```

Явное объявление · строки 1226–1226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434471"></a>

## IDeckLinkProfileManager::~IDeckLinkProfileManager

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1229 · function

```
IDeckLinkProfileManager::~IDeckLinkProfileManager()
```

AST · строки 1229–1229

```
1229 Пустое тело функции.
```

<a id="sym-434472"></a>

## IDeckLinkStatus::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1237 · prototype

```
HRESULT IDeckLinkStatus::GetFlag(BMDDeckLinkStatusID statusID,bool * value)
```

Явное объявление · строки 1237–1237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434473"></a>

## IDeckLinkStatus::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1238 · prototype

```
HRESULT IDeckLinkStatus::GetInt(BMDDeckLinkStatusID statusID,int64_t * value)
```

Явное объявление · строки 1238–1238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434474"></a>

## IDeckLinkStatus::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1239 · prototype

```
HRESULT IDeckLinkStatus::GetFloat(BMDDeckLinkStatusID statusID,double * value)
```

Явное объявление · строки 1239–1239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434475"></a>

## IDeckLinkStatus::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1240 · prototype

```
HRESULT IDeckLinkStatus::GetString(BMDDeckLinkStatusID statusID,CFStringRef * value)
```

Явное объявление · строки 1240–1240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434476"></a>

## IDeckLinkStatus::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1241 · prototype

```
HRESULT IDeckLinkStatus::GetBytes(BMDDeckLinkStatusID statusID,void * buffer,uint32_t * bufferSize)
```

Явное объявление · строки 1241–1241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434477"></a>

## IDeckLinkStatus::~IDeckLinkStatus

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1244 · function

```
IDeckLinkStatus::~IDeckLinkStatus()
```

AST · строки 1244–1244

```
1244 Пустое тело функции.
```

<a id="sym-434478"></a>

## IDeckLinkKeyer::Enable

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1252 · prototype

```
HRESULT IDeckLinkKeyer::Enable(bool isExternal)
```

Явное объявление · строки 1252–1252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434479"></a>

## IDeckLinkKeyer::SetLevel

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1253 · prototype

```
HRESULT IDeckLinkKeyer::SetLevel(uint8_t level)
```

Явное объявление · строки 1253–1253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434480"></a>

## IDeckLinkKeyer::RampUp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1254 · prototype

```
HRESULT IDeckLinkKeyer::RampUp(uint32_t numberOfFrames)
```

Явное объявление · строки 1254–1254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434481"></a>

## IDeckLinkKeyer::RampDown

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1255 · prototype

```
HRESULT IDeckLinkKeyer::RampDown(uint32_t numberOfFrames)
```

Явное объявление · строки 1255–1255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434482"></a>

## IDeckLinkKeyer::Disable

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1256 · prototype

```
HRESULT IDeckLinkKeyer::Disable(void)
```

Явное объявление · строки 1256–1256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434483"></a>

## IDeckLinkKeyer::~IDeckLinkKeyer

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1259 · function

```
IDeckLinkKeyer::~IDeckLinkKeyer()
```

AST · строки 1259–1259

```
1259 Пустое тело функции.
```

<a id="sym-434484"></a>

## IDeckLinkVideoConversion::ConvertFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1267 · prototype

```
HRESULT IDeckLinkVideoConversion::ConvertFrame(IDeckLinkVideoFrame * srcFrame,IDeckLinkVideoFrame * dstFrame)
```

Явное объявление · строки 1267–1267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434485"></a>

## IDeckLinkVideoConversion::~IDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1270 · function

```
IDeckLinkVideoConversion::~IDeckLinkVideoConversion()
```

AST · строки 1270–1270

```
1270 Пустое тело функции.
```

<a id="sym-434486"></a>

## IDeckLinkDeviceNotificationCallback::DeckLinkDeviceArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1278 · prototype

```
HRESULT IDeckLinkDeviceNotificationCallback::DeckLinkDeviceArrived(IDeckLink * deckLinkDevice)
```

Явное объявление · строки 1278–1278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434487"></a>

## IDeckLinkDeviceNotificationCallback::DeckLinkDeviceRemoved

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1279 · prototype

```
HRESULT IDeckLinkDeviceNotificationCallback::DeckLinkDeviceRemoved(IDeckLink * deckLinkDevice)
```

Явное объявление · строки 1279–1279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434488"></a>

## IDeckLinkDeviceNotificationCallback::~IDeckLinkDeviceNotificationCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1282 · function

```
IDeckLinkDeviceNotificationCallback::~IDeckLinkDeviceNotificationCallback()
```

AST · строки 1282–1282

```
1282 Пустое тело функции.
```

<a id="sym-434489"></a>

## IDeckLinkDiscovery::InstallDeviceNotifications

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1290 · prototype

```
HRESULT IDeckLinkDiscovery::InstallDeviceNotifications(IDeckLinkDeviceNotificationCallback * deviceNotificationCallback)
```

Явное объявление · строки 1290–1290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434490"></a>

## IDeckLinkDiscovery::UninstallDeviceNotifications

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1291 · prototype

```
HRESULT IDeckLinkDiscovery::UninstallDeviceNotifications(void)
```

Явное объявление · строки 1291–1291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434491"></a>

## IDeckLinkDiscovery::~IDeckLinkDiscovery

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1294 · function

```
IDeckLinkDiscovery::~IDeckLinkDiscovery()
```

AST · строки 1294–1294

```
1294 Пустое тело функции.
```

<a id="sym-434492"></a>

## CreateDeckLinkIteratorInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1301 · prototype

```
IDeckLinkIterator * BMD_PUBLIC CreateDeckLinkIteratorInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434493"></a>

## CreateDeckLinkDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1302 · prototype

```
IDeckLinkDiscovery * BMD_PUBLIC CreateDeckLinkDiscoveryInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434494"></a>

## CreateDeckLinkAPIInformationInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1303 · prototype

```
IDeckLinkAPIInformation * BMD_PUBLIC CreateDeckLinkAPIInformationInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434495"></a>

## CreateOpenGLScreenPreviewHelper

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1304 · prototype

```
IDeckLinkGLScreenPreviewHelper * BMD_PUBLIC CreateOpenGLScreenPreviewHelper(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434496"></a>

## CreateCocoaScreenPreview

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1305 · prototype

```
IDeckLinkCocoaScreenPreviewCallback * BMD_PUBLIC CreateCocoaScreenPreview(void * parentView)
```

Реализация для этой записи пока не установлена.

<a id="sym-434497"></a>

## CreateVideoConversionInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1306 · prototype

```
IDeckLinkVideoConversion * BMD_PUBLIC CreateVideoConversionInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434498"></a>

## CreateVideoFrameAncillaryPacketsInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI.h, строка 1307 · prototype

```
IDeckLinkVideoFrameAncillaryPackets * BMD_PUBLIC CreateVideoFrameAncillaryPacketsInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434499"></a>

## IDeckLinkConfiguration::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 226 · prototype

```
HRESULT IDeckLinkConfiguration::SetFlag(BMDDeckLinkConfigurationID cfgID,bool value)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434500"></a>

## IDeckLinkConfiguration::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 227 · prototype

```
HRESULT IDeckLinkConfiguration::GetFlag(BMDDeckLinkConfigurationID cfgID,bool * value)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434501"></a>

## IDeckLinkConfiguration::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 228 · prototype

```
HRESULT IDeckLinkConfiguration::SetInt(BMDDeckLinkConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434502"></a>

## IDeckLinkConfiguration::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 229 · prototype

```
HRESULT IDeckLinkConfiguration::GetInt(BMDDeckLinkConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434503"></a>

## IDeckLinkConfiguration::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 230 · prototype

```
HRESULT IDeckLinkConfiguration::SetFloat(BMDDeckLinkConfigurationID cfgID,double value)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434504"></a>

## IDeckLinkConfiguration::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 231 · prototype

```
HRESULT IDeckLinkConfiguration::GetFloat(BMDDeckLinkConfigurationID cfgID,double * value)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434505"></a>

## IDeckLinkConfiguration::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 232 · prototype

```
HRESULT IDeckLinkConfiguration::SetString(BMDDeckLinkConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434506"></a>

## IDeckLinkConfiguration::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 233 · prototype

```
HRESULT IDeckLinkConfiguration::GetString(BMDDeckLinkConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434507"></a>

## IDeckLinkConfiguration::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 234 · prototype

```
HRESULT IDeckLinkConfiguration::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434508"></a>

## IDeckLinkConfiguration::~IDeckLinkConfiguration

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 237 · function

```
IDeckLinkConfiguration::~IDeckLinkConfiguration()
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-434509"></a>

## IDeckLinkEncoderConfiguration::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 245 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::SetFlag(BMDDeckLinkEncoderConfigurationID cfgID,bool value)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434510"></a>

## IDeckLinkEncoderConfiguration::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 246 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::GetFlag(BMDDeckLinkEncoderConfigurationID cfgID,bool * value)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434511"></a>

## IDeckLinkEncoderConfiguration::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 247 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::SetInt(BMDDeckLinkEncoderConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434512"></a>

## IDeckLinkEncoderConfiguration::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 248 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::GetInt(BMDDeckLinkEncoderConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434513"></a>

## IDeckLinkEncoderConfiguration::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 249 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::SetFloat(BMDDeckLinkEncoderConfigurationID cfgID,double value)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434514"></a>

## IDeckLinkEncoderConfiguration::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 250 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::GetFloat(BMDDeckLinkEncoderConfigurationID cfgID,double * value)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434515"></a>

## IDeckLinkEncoderConfiguration::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 251 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::SetString(BMDDeckLinkEncoderConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434516"></a>

## IDeckLinkEncoderConfiguration::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 252 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::GetString(BMDDeckLinkEncoderConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434517"></a>

## IDeckLinkEncoderConfiguration::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 253 · prototype

```
HRESULT IDeckLinkEncoderConfiguration::GetBytes(BMDDeckLinkEncoderConfigurationID cfgID,void * buffer,uint32_t * bufferSize)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434518"></a>

## IDeckLinkEncoderConfiguration::~IDeckLinkEncoderConfiguration

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration.h, строка 256 · function

```
IDeckLinkEncoderConfiguration::~IDeckLinkEncoderConfiguration()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-434519"></a>

## IDeckLinkConfiguration_v10_11::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 69 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::SetFlag(BMDDeckLinkConfigurationID cfgID,bool value)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434520"></a>

## IDeckLinkConfiguration_v10_11::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 70 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::GetFlag(BMDDeckLinkConfigurationID cfgID,bool * value)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434521"></a>

## IDeckLinkConfiguration_v10_11::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 71 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::SetInt(BMDDeckLinkConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434522"></a>

## IDeckLinkConfiguration_v10_11::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 72 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::GetInt(BMDDeckLinkConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434523"></a>

## IDeckLinkConfiguration_v10_11::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 73 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::SetFloat(BMDDeckLinkConfigurationID cfgID,double value)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434524"></a>

## IDeckLinkConfiguration_v10_11::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 74 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::GetFloat(BMDDeckLinkConfigurationID cfgID,double * value)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434525"></a>

## IDeckLinkConfiguration_v10_11::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 75 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::SetString(BMDDeckLinkConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434526"></a>

## IDeckLinkConfiguration_v10_11::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 76 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::GetString(BMDDeckLinkConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434527"></a>

## IDeckLinkConfiguration_v10_11::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 77 · prototype

```
HRESULT IDeckLinkConfiguration_v10_11::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434528"></a>

## IDeckLinkConfiguration_v10_11::~IDeckLinkConfiguration_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_11.h, строка 80 · function

```
IDeckLinkConfiguration_v10_11::~IDeckLinkConfiguration_v10_11()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-434529"></a>

## IDeckLinkConfiguration_v10_2::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 59 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::SetFlag(BMDDeckLinkConfigurationID cfgID,bool value)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434530"></a>

## IDeckLinkConfiguration_v10_2::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 60 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::GetFlag(BMDDeckLinkConfigurationID cfgID,bool * value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434531"></a>

## IDeckLinkConfiguration_v10_2::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 61 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::SetInt(BMDDeckLinkConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434532"></a>

## IDeckLinkConfiguration_v10_2::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 62 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::GetInt(BMDDeckLinkConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434533"></a>

## IDeckLinkConfiguration_v10_2::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 63 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::SetFloat(BMDDeckLinkConfigurationID cfgID,double value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434534"></a>

## IDeckLinkConfiguration_v10_2::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 64 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::GetFloat(BMDDeckLinkConfigurationID cfgID,double * value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434535"></a>

## IDeckLinkConfiguration_v10_2::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 65 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::SetString(BMDDeckLinkConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434536"></a>

## IDeckLinkConfiguration_v10_2::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 66 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::GetString(BMDDeckLinkConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434537"></a>

## IDeckLinkConfiguration_v10_2::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 67 · prototype

```
HRESULT IDeckLinkConfiguration_v10_2::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434538"></a>

## IDeckLinkConfiguration_v10_2::~IDeckLinkConfiguration_v10_2

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_2.h, строка 70 · function

```
IDeckLinkConfiguration_v10_2::~IDeckLinkConfiguration_v10_2()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-434539"></a>

## IDeckLinkConfiguration_v10_4::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 60 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::SetFlag(BMDDeckLinkConfigurationID cfgID,bool value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434540"></a>

## IDeckLinkConfiguration_v10_4::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 61 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::GetFlag(BMDDeckLinkConfigurationID cfgID,bool * value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434541"></a>

## IDeckLinkConfiguration_v10_4::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 62 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::SetInt(BMDDeckLinkConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434542"></a>

## IDeckLinkConfiguration_v10_4::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 63 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::GetInt(BMDDeckLinkConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434543"></a>

## IDeckLinkConfiguration_v10_4::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 64 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::SetFloat(BMDDeckLinkConfigurationID cfgID,double value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434544"></a>

## IDeckLinkConfiguration_v10_4::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 65 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::GetFloat(BMDDeckLinkConfigurationID cfgID,double * value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434545"></a>

## IDeckLinkConfiguration_v10_4::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 66 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::SetString(BMDDeckLinkConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434546"></a>

## IDeckLinkConfiguration_v10_4::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 67 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::GetString(BMDDeckLinkConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434547"></a>

## IDeckLinkConfiguration_v10_4::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 68 · prototype

```
HRESULT IDeckLinkConfiguration_v10_4::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434548"></a>

## IDeckLinkConfiguration_v10_4::~IDeckLinkConfiguration_v10_4

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_4.h, строка 71 · function

```
IDeckLinkConfiguration_v10_4::~IDeckLinkConfiguration_v10_4()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-434549"></a>

## IDeckLinkEncoderConfiguration_v10_5::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 59 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::SetFlag(BMDDeckLinkEncoderConfigurationID cfgID,bool value)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434550"></a>

## IDeckLinkEncoderConfiguration_v10_5::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 60 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::GetFlag(BMDDeckLinkEncoderConfigurationID cfgID,bool * value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434551"></a>

## IDeckLinkEncoderConfiguration_v10_5::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 61 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::SetInt(BMDDeckLinkEncoderConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434552"></a>

## IDeckLinkEncoderConfiguration_v10_5::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 62 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::GetInt(BMDDeckLinkEncoderConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434553"></a>

## IDeckLinkEncoderConfiguration_v10_5::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 63 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::SetFloat(BMDDeckLinkEncoderConfigurationID cfgID,double value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434554"></a>

## IDeckLinkEncoderConfiguration_v10_5::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 64 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::GetFloat(BMDDeckLinkEncoderConfigurationID cfgID,double * value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434555"></a>

## IDeckLinkEncoderConfiguration_v10_5::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 65 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::SetString(BMDDeckLinkEncoderConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434556"></a>

## IDeckLinkEncoderConfiguration_v10_5::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 66 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::GetString(BMDDeckLinkEncoderConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434557"></a>

## IDeckLinkEncoderConfiguration_v10_5::GetDecoderConfigurationInfo

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 67 · prototype

```
HRESULT IDeckLinkEncoderConfiguration_v10_5::GetDecoderConfigurationInfo(void * buffer,long bufferSize,long * returnedSize)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434558"></a>

## IDeckLinkEncoderConfiguration_v10_5::~IDeckLinkEncoderConfiguration_v10_5

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_5.h, строка 70 · function

```
IDeckLinkEncoderConfiguration_v10_5::~IDeckLinkEncoderConfiguration_v10_5()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-434559"></a>

## IDeckLinkConfiguration_v10_9::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 60 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::SetFlag(BMDDeckLinkConfigurationID cfgID,bool value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434560"></a>

## IDeckLinkConfiguration_v10_9::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 61 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::GetFlag(BMDDeckLinkConfigurationID cfgID,bool * value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434561"></a>

## IDeckLinkConfiguration_v10_9::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 62 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::SetInt(BMDDeckLinkConfigurationID cfgID,int64_t value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434562"></a>

## IDeckLinkConfiguration_v10_9::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 63 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::GetInt(BMDDeckLinkConfigurationID cfgID,int64_t * value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434563"></a>

## IDeckLinkConfiguration_v10_9::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 64 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::SetFloat(BMDDeckLinkConfigurationID cfgID,double value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434564"></a>

## IDeckLinkConfiguration_v10_9::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 65 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::GetFloat(BMDDeckLinkConfigurationID cfgID,double * value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434565"></a>

## IDeckLinkConfiguration_v10_9::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 66 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::SetString(BMDDeckLinkConfigurationID cfgID,CFStringRef value)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434566"></a>

## IDeckLinkConfiguration_v10_9::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 67 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::GetString(BMDDeckLinkConfigurationID cfgID,CFStringRef * value)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434567"></a>

## IDeckLinkConfiguration_v10_9::WriteConfigurationToPreferences

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 68 · prototype

```
HRESULT IDeckLinkConfiguration_v10_9::WriteConfigurationToPreferences(void)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434568"></a>

## IDeckLinkConfiguration_v10_9::~IDeckLinkConfiguration_v10_9

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIConfiguration_v10_9.h, строка 71 · function

```
IDeckLinkConfiguration_v10_9::~IDeckLinkConfiguration_v10_9()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-434569"></a>

## IDeckLinkDeckControlStatusCallback::TimecodeUpdate

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 161 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback::TimecodeUpdate(BMDTimecodeBCD currentTimecode)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434570"></a>

## IDeckLinkDeckControlStatusCallback::VTRControlStateChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 162 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback::VTRControlStateChanged(BMDDeckControlVTRControlState newState,BMDDeckControlError error)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434571"></a>

## IDeckLinkDeckControlStatusCallback::DeckControlEventReceived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 163 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback::DeckControlEventReceived(BMDDeckControlEvent event,BMDDeckControlError error)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434572"></a>

## IDeckLinkDeckControlStatusCallback::DeckControlStatusChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 164 · prototype

```
HRESULT IDeckLinkDeckControlStatusCallback::DeckControlStatusChanged(BMDDeckControlStatusFlags flags,uint32_t mask)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434573"></a>

## IDeckLinkDeckControlStatusCallback::~IDeckLinkDeckControlStatusCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 167 · function

```
IDeckLinkDeckControlStatusCallback::~IDeckLinkDeckControlStatusCallback()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-434574"></a>

## IDeckLinkDeckControl::Open

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 175 · prototype

```
HRESULT IDeckLinkDeckControl::Open(BMDTimeScale timeScale,BMDTimeValue timeValue,bool timecodeIsDropFrame,BMDDeckControlError * error)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434575"></a>

## IDeckLinkDeckControl::Close

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 176 · prototype

```
HRESULT IDeckLinkDeckControl::Close(bool standbyOn)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434576"></a>

## IDeckLinkDeckControl::GetCurrentState

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 177 · prototype

```
HRESULT IDeckLinkDeckControl::GetCurrentState(BMDDeckControlMode * mode,BMDDeckControlVTRControlState * vtrControlState,BMDDeckControlStatusFlags * flags)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434577"></a>

## IDeckLinkDeckControl::SetStandby

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 178 · prototype

```
HRESULT IDeckLinkDeckControl::SetStandby(bool standbyOn)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434578"></a>

## IDeckLinkDeckControl::SendCommand

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 179 · prototype

```
HRESULT IDeckLinkDeckControl::SendCommand(uint8_t * inBuffer,uint32_t inBufferSize,uint8_t * outBuffer,uint32_t * outDataSize,uint32_t outBufferSize,BMDDeckControlError * error)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434579"></a>

## IDeckLinkDeckControl::Play

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 180 · prototype

```
HRESULT IDeckLinkDeckControl::Play(BMDDeckControlError * error)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434580"></a>

## IDeckLinkDeckControl::Stop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 181 · prototype

```
HRESULT IDeckLinkDeckControl::Stop(BMDDeckControlError * error)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434581"></a>

## IDeckLinkDeckControl::TogglePlayStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 182 · prototype

```
HRESULT IDeckLinkDeckControl::TogglePlayStop(BMDDeckControlError * error)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434582"></a>

## IDeckLinkDeckControl::Eject

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 183 · prototype

```
HRESULT IDeckLinkDeckControl::Eject(BMDDeckControlError * error)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434583"></a>

## IDeckLinkDeckControl::GoToTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 184 · prototype

```
HRESULT IDeckLinkDeckControl::GoToTimecode(BMDTimecodeBCD timecode,BMDDeckControlError * error)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434584"></a>

## IDeckLinkDeckControl::FastForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 185 · prototype

```
HRESULT IDeckLinkDeckControl::FastForward(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434585"></a>

## IDeckLinkDeckControl::Rewind

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 186 · prototype

```
HRESULT IDeckLinkDeckControl::Rewind(bool viewTape,BMDDeckControlError * error)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434586"></a>

## IDeckLinkDeckControl::StepForward

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 187 · prototype

```
HRESULT IDeckLinkDeckControl::StepForward(BMDDeckControlError * error)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434587"></a>

## IDeckLinkDeckControl::StepBack

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 188 · prototype

```
HRESULT IDeckLinkDeckControl::StepBack(BMDDeckControlError * error)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434588"></a>

## IDeckLinkDeckControl::Jog

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 189 · prototype

```
HRESULT IDeckLinkDeckControl::Jog(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434589"></a>

## IDeckLinkDeckControl::Shuttle

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 190 · prototype

```
HRESULT IDeckLinkDeckControl::Shuttle(double rate,BMDDeckControlError * error)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434590"></a>

## IDeckLinkDeckControl::GetTimecodeString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 191 · prototype

```
HRESULT IDeckLinkDeckControl::GetTimecodeString(CFStringRef * currentTimeCode,BMDDeckControlError * error)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434591"></a>

## IDeckLinkDeckControl::GetTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 192 · prototype

```
HRESULT IDeckLinkDeckControl::GetTimecode(IDeckLinkTimecode ** currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434592"></a>

## IDeckLinkDeckControl::GetTimecodeBCD

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 193 · prototype

```
HRESULT IDeckLinkDeckControl::GetTimecodeBCD(BMDTimecodeBCD * currentTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434593"></a>

## IDeckLinkDeckControl::SetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 194 · prototype

```
HRESULT IDeckLinkDeckControl::SetPreroll(uint32_t prerollSeconds)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434594"></a>

## IDeckLinkDeckControl::GetPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 195 · prototype

```
HRESULT IDeckLinkDeckControl::GetPreroll(uint32_t * prerollSeconds)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434595"></a>

## IDeckLinkDeckControl::SetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 196 · prototype

```
HRESULT IDeckLinkDeckControl::SetExportOffset(int32_t exportOffsetFields)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434596"></a>

## IDeckLinkDeckControl::GetExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 197 · prototype

```
HRESULT IDeckLinkDeckControl::GetExportOffset(int32_t * exportOffsetFields)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434597"></a>

## IDeckLinkDeckControl::GetManualExportOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 198 · prototype

```
HRESULT IDeckLinkDeckControl::GetManualExportOffset(int32_t * deckManualExportOffsetFields)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434598"></a>

## IDeckLinkDeckControl::SetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 199 · prototype

```
HRESULT IDeckLinkDeckControl::SetCaptureOffset(int32_t captureOffsetFields)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434599"></a>

## IDeckLinkDeckControl::GetCaptureOffset

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 200 · prototype

```
HRESULT IDeckLinkDeckControl::GetCaptureOffset(int32_t * captureOffsetFields)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434600"></a>

## IDeckLinkDeckControl::StartExport

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 201 · prototype

```
HRESULT IDeckLinkDeckControl::StartExport(BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlExportModeOpsFlags exportModeOps,BMDDeckControlError * error)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434601"></a>

## IDeckLinkDeckControl::StartCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 202 · prototype

```
HRESULT IDeckLinkDeckControl::StartCapture(bool useVITC,BMDTimecodeBCD inTimecode,BMDTimecodeBCD outTimecode,BMDDeckControlError * error)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434602"></a>

## IDeckLinkDeckControl::GetDeviceID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 203 · prototype

```
HRESULT IDeckLinkDeckControl::GetDeviceID(uint16_t * deviceId,BMDDeckControlError * error)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434603"></a>

## IDeckLinkDeckControl::Abort

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 204 · prototype

```
HRESULT IDeckLinkDeckControl::Abort(void)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434604"></a>

## IDeckLinkDeckControl::CrashRecordStart

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 205 · prototype

```
HRESULT IDeckLinkDeckControl::CrashRecordStart(BMDDeckControlError * error)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434605"></a>

## IDeckLinkDeckControl::CrashRecordStop

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 206 · prototype

```
HRESULT IDeckLinkDeckControl::CrashRecordStop(BMDDeckControlError * error)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434606"></a>

## IDeckLinkDeckControl::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 207 · prototype

```
HRESULT IDeckLinkDeckControl::SetCallback(IDeckLinkDeckControlStatusCallback * callback)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434607"></a>

## IDeckLinkDeckControl::~IDeckLinkDeckControl

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDeckControl.h, строка 210 · function

```
IDeckLinkDeckControl::~IDeckLinkDeckControl()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-434608"></a>

## IDeckLink::GetModelName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDiscovery.h, строка 62 · prototype

```
HRESULT IDeckLink::GetModelName(CFStringRef * modelName)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434609"></a>

## IDeckLink::GetDisplayName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDiscovery.h, строка 63 · prototype

```
HRESULT IDeckLink::GetDisplayName(CFStringRef * displayName)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434610"></a>

## IDeckLink::~IDeckLink

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDiscovery.h, строка 66 · function

```
IDeckLink::~IDeckLink()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-434611"></a>

## InitDeckLinkAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 71 · function

```
void InitDeckLinkAPI(void)
```

AST · строки 71–91

```
73 Объявляет — CFURLRef bundleURL;
75 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kDeckLinkAPI_BundlePath), kCFURLPOSIXPathStyle, true)
76 Если (bundleURL != NULL)
78   Записывает в gDeckLinkAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
79   Если (gDeckLinkAPIBundleRef != NULL)
81     Записывает в gCreateIteratorFunc значение (CreateIteratorFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkIteratorInstance_0004"))
82     Записывает в gCreateAPIInformationFunc значение (CreateAPIInformationFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkAPIInformationInstance_0001"))
83     Записывает в gCreateOpenGLPreviewFunc значение (CreateOpenGLScreenPreviewHelperFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateOpenGLScreenPreviewHelper_0001"))
84     Записывает в gCreateCocoaPreviewFunc значение (CreateCocoaScreenPreviewFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateCocoaScreenPreview_0001"))
85     Записывает в gCreateVideoConversionFunc значение (CreateVideoConversionInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoConversionInstance_0001"))
86     Записывает в gCreateDeckLinkDiscoveryFunc значение (CreateDeckLinkDiscoveryInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkDiscoveryInstance_0003"))
87     Записывает в gCreateVideoFrameAncillaryPacketsFunc значение (CreateVideoFrameAncillaryPacketsInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoFrameAncillaryPacketsInstance_0001"))
89   Вызывает CFRelease(bundleURL)
```

<a id="sym-434612"></a>

## IsDeckLinkAPIPresent

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 93 · function

```
bool IsDeckLinkAPIPresent(void)
```

AST · строки 93–100

```
96 Если (gDeckLinkAPIBundleRef != NULL)
97   Возвращает true
99 Возвращает false
```

<a id="sym-434613"></a>

## CreateDeckLinkIteratorInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 102 · function

```
IDeckLinkIterator * CreateDeckLinkIteratorInstance(void)
```

AST · строки 102–110

```
104 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
106 Если (gCreateIteratorFunc == NULL)
107   Возвращает NULL
109 Возвращает gCreateIteratorFunc()
```

<a id="sym-434614"></a>

## CreateDeckLinkAPIInformationInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 112 · function

```
IDeckLinkAPIInformation * CreateDeckLinkAPIInformationInstance(void)
```

AST · строки 112–120

```
114 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
116 Если (gCreateAPIInformationFunc == NULL)
117   Возвращает NULL
119 Возвращает gCreateAPIInformationFunc()
```

<a id="sym-434615"></a>

## CreateOpenGLScreenPreviewHelper

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 122 · function

```
IDeckLinkGLScreenPreviewHelper * CreateOpenGLScreenPreviewHelper(void)
```

AST · строки 122–130

```
124 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
126 Если (gCreateOpenGLPreviewFunc == NULL)
127   Возвращает NULL
129 Возвращает gCreateOpenGLPreviewFunc()
```

<a id="sym-434616"></a>

## CreateCocoaScreenPreview

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 132 · function

```
IDeckLinkCocoaScreenPreviewCallback * CreateCocoaScreenPreview(void * parentView)
```

AST · строки 132–140

```
134 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
136 Если (gCreateCocoaPreviewFunc == NULL)
137   Возвращает NULL
139 Возвращает gCreateCocoaPreviewFunc(parentView)
```

<a id="sym-434617"></a>

## CreateVideoConversionInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 142 · function

```
IDeckLinkVideoConversion * CreateVideoConversionInstance(void)
```

AST · строки 142–150

```
144 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
146 Если (gCreateVideoConversionFunc == NULL)
147   Возвращает NULL
149 Возвращает gCreateVideoConversionFunc()
```

<a id="sym-434618"></a>

## CreateDeckLinkDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 152 · function

```
IDeckLinkDiscovery * CreateDeckLinkDiscoveryInstance(void)
```

AST · строки 152–160

```
154 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
156 Если (gCreateDeckLinkDiscoveryFunc == NULL)
157   Возвращает NULL
159 Возвращает gCreateDeckLinkDiscoveryFunc()
```

<a id="sym-434619"></a>

## CreateVideoFrameAncillaryPacketsInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 162 · function

```
IDeckLinkVideoFrameAncillaryPackets * CreateVideoFrameAncillaryPacketsInstance(void)
```

AST · строки 162–170

```
164 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
166 Если (gCreateVideoFrameAncillaryPacketsFunc == NULL)
167   Возвращает NULL
169 Возвращает gCreateVideoFrameAncillaryPacketsFunc()
```

<a id="sym-434620"></a>

## InitBMDStreamingAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 183 · function

```
void InitBMDStreamingAPI(void)
```

AST · строки 183–199

```
185 Объявляет — CFURLRef bundleURL;
187 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kBMDStreamingAPI_BundlePath), kCFURLPOSIXPathStyle, true)
188 Если (bundleURL != NULL)
190   Записывает в gBMDStreamingAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
191   Если (gBMDStreamingAPIBundleRef != NULL)
193     Записывает в gCreateDiscoveryFunc значение (CreateDiscoveryFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingDiscoveryInstance_0002"))
194     Записывает в gCreateNALParserFunc значение (CreateNALParserFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingH264NALParser_0001"))
197   Вызывает CFRelease(bundleURL)
```

<a id="sym-434621"></a>

## CreateBMDStreamingDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 201 · function

```
IBMDStreamingDiscovery * CreateBMDStreamingDiscoveryInstance()
```

AST · строки 201–209

```
203 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
205 Если (gCreateDiscoveryFunc == NULL)
206   Возвращает NULL
208 Возвращает gCreateDiscoveryFunc()
```

<a id="sym-434622"></a>

## CreateBMDStreamingH264NALParser

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch.cpp, строка 211 · function

```
IBMDStreamingH264NALParser * CreateBMDStreamingH264NALParser()
```

AST · строки 211–219

```
213 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
215 Если (gCreateNALParserFunc == NULL)
216   Возвращает NULL
218 Возвращает gCreateNALParserFunc()
```

<a id="sym-434623"></a>

## InitDeckLinkAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 71 · function

```
void InitDeckLinkAPI(void)
```

AST · строки 71–91

```
73 Объявляет — CFURLRef bundleURL;
75 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kDeckLinkAPI_BundlePath), kCFURLPOSIXPathStyle, true)
76 Если (bundleURL != NULL)
78   Записывает в gDeckLinkAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
79   Если (gDeckLinkAPIBundleRef != NULL)
81     Записывает в gCreateIteratorFunc значение (CreateIteratorFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkIteratorInstance_0003"))
82     Записывает в gCreateAPIInformationFunc значение (CreateAPIInformationFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkAPIInformationInstance_0001"))
83     Записывает в gCreateOpenGLPreviewFunc значение (CreateOpenGLScreenPreviewHelperFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateOpenGLScreenPreviewHelper_0001"))
84     Записывает в gCreateCocoaPreviewFunc значение (CreateCocoaScreenPreviewFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateCocoaScreenPreview_0001"))
85     Записывает в gCreateVideoConversionFunc значение (CreateVideoConversionInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoConversionInstance_0001"))
86     Записывает в gCreateDeckLinkDiscoveryFunc значение (CreateDeckLinkDiscoveryInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkDiscoveryInstance_0002"))
87     Записывает в gCreateVideoFrameAncillaryPacketsFunc значение (CreateVideoFrameAncillaryPacketsInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoFrameAncillaryPacketsInstance_0001"))
89   Вызывает CFRelease(bundleURL)
```

<a id="sym-434624"></a>

## IsDeckLinkAPIPresent_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 93 · function

```
bool IsDeckLinkAPIPresent_v10_11(void)
```

AST · строки 93–100

```
96 Если (gDeckLinkAPIBundleRef != NULL)
97   Возвращает true
99 Возвращает false
```

<a id="sym-434625"></a>

## CreateDeckLinkIteratorInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 102 · function

```
IDeckLinkIterator * CreateDeckLinkIteratorInstance_v10_11(void)
```

AST · строки 102–110

```
104 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
106 Если (gCreateIteratorFunc == NULL)
107   Возвращает NULL
109 Возвращает gCreateIteratorFunc()
```

<a id="sym-434626"></a>

## CreateDeckLinkAPIInformationInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 112 · function

```
IDeckLinkAPIInformation * CreateDeckLinkAPIInformationInstance_v10_11(void)
```

AST · строки 112–120

```
114 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
116 Если (gCreateAPIInformationFunc == NULL)
117   Возвращает NULL
119 Возвращает gCreateAPIInformationFunc()
```

<a id="sym-434627"></a>

## CreateOpenGLScreenPreviewHelper_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 122 · function

```
IDeckLinkGLScreenPreviewHelper * CreateOpenGLScreenPreviewHelper_v10_11(void)
```

AST · строки 122–130

```
124 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
126 Если (gCreateOpenGLPreviewFunc == NULL)
127   Возвращает NULL
129 Возвращает gCreateOpenGLPreviewFunc()
```

<a id="sym-434628"></a>

## CreateCocoaScreenPreview_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 132 · function

```
IDeckLinkCocoaScreenPreviewCallback * CreateCocoaScreenPreview_v10_11(void * parentView)
```

AST · строки 132–140

```
134 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
136 Если (gCreateCocoaPreviewFunc == NULL)
137   Возвращает NULL
139 Возвращает gCreateCocoaPreviewFunc(parentView)
```

<a id="sym-434629"></a>

## CreateVideoConversionInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 142 · function

```
IDeckLinkVideoConversion * CreateVideoConversionInstance_v10_11(void)
```

AST · строки 142–150

```
144 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
146 Если (gCreateVideoConversionFunc == NULL)
147   Возвращает NULL
149 Возвращает gCreateVideoConversionFunc()
```

<a id="sym-434630"></a>

## CreateDeckLinkDiscoveryInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 152 · function

```
IDeckLinkDiscovery * CreateDeckLinkDiscoveryInstance_v10_11(void)
```

AST · строки 152–160

```
154 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
156 Если (gCreateDeckLinkDiscoveryFunc == NULL)
157   Возвращает NULL
159 Возвращает gCreateDeckLinkDiscoveryFunc()
```

<a id="sym-434631"></a>

## CreateVideoFrameAncillaryPacketsInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 162 · function

```
IDeckLinkVideoFrameAncillaryPackets * CreateVideoFrameAncillaryPacketsInstance_v10_11(void)
```

AST · строки 162–170

```
164 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
166 Если (gCreateVideoFrameAncillaryPacketsFunc == NULL)
167   Возвращает NULL
169 Возвращает gCreateVideoFrameAncillaryPacketsFunc()
```

<a id="sym-434632"></a>

## InitBMDStreamingAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 183 · function

```
void InitBMDStreamingAPI(void)
```

AST · строки 183–199

```
185 Объявляет — CFURLRef bundleURL;
187 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kBMDStreamingAPI_BundlePath), kCFURLPOSIXPathStyle, true)
188 Если (bundleURL != NULL)
190   Записывает в gBMDStreamingAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
191   Если (gBMDStreamingAPIBundleRef != NULL)
193     Записывает в gCreateDiscoveryFunc значение (CreateDiscoveryFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingDiscoveryInstance_0002"))
194     Записывает в gCreateNALParserFunc значение (CreateNALParserFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingH264NALParser_0001"))
197   Вызывает CFRelease(bundleURL)
```

<a id="sym-434633"></a>

## CreateBMDStreamingDiscoveryInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 201 · function

```
IBMDStreamingDiscovery * CreateBMDStreamingDiscoveryInstance_v10_11()
```

AST · строки 201–209

```
203 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
205 Если (gCreateDiscoveryFunc == NULL)
206   Возвращает NULL
208 Возвращает gCreateDiscoveryFunc()
```

<a id="sym-434634"></a>

## CreateBMDStreamingH264NALParser_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_11.cpp, строка 211 · function

```
IBMDStreamingH264NALParser * CreateBMDStreamingH264NALParser_v10_11()
```

AST · строки 211–219

```
213 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
215 Если (gCreateNALParserFunc == NULL)
216   Возвращает NULL
218 Возвращает gCreateNALParserFunc()
```

<a id="sym-434635"></a>

## InitDeckLinkAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 69 · function

```
void InitDeckLinkAPI(void)
```

AST · строки 69–88

```
71 Объявляет — CFURLRef bundleURL;
73 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kDeckLinkAPI_BundlePath), kCFURLPOSIXPathStyle, true)
74 Если (bundleURL != NULL)
76   Записывает в gDeckLinkAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
77   Если (gDeckLinkAPIBundleRef != NULL)
79     Записывает в gCreateIteratorFunc значение (CreateIteratorFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkIteratorInstance_0002"))
80     Записывает в gCreateAPIInformationFunc значение (CreateAPIInformationFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkAPIInformationInstance_0001"))
81     Записывает в gCreateOpenGLPreviewFunc значение (CreateOpenGLScreenPreviewHelperFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateOpenGLScreenPreviewHelper_0001"))
82     Записывает в gCreateCocoaPreviewFunc значение (CreateCocoaScreenPreviewFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateCocoaScreenPreview_0001"))
83     Записывает в gCreateVideoConversionFunc значение (CreateVideoConversionInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoConversionInstance_0001"))
84     Записывает в gCreateDeckLinkDiscoveryFunc значение (CreateDeckLinkDiscoveryInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkDiscoveryInstance_0001"))
86   Вызывает CFRelease(bundleURL)
```

<a id="sym-434636"></a>

## IsDeckLinkAPIPresent

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 90 · function

```
bool IsDeckLinkAPIPresent(void)
```

AST · строки 90–97

```
93 Если (gDeckLinkAPIBundleRef != NULL)
94   Возвращает true
96 Возвращает false
```

<a id="sym-434637"></a>

## CreateDeckLinkIteratorInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 99 · function

```
IDeckLinkIterator * CreateDeckLinkIteratorInstance(void)
```

AST · строки 99–107

```
101 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
103 Если (gCreateIteratorFunc == NULL)
104   Возвращает NULL
106 Возвращает gCreateIteratorFunc()
```

<a id="sym-434638"></a>

## CreateDeckLinkAPIInformationInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 109 · function

```
IDeckLinkAPIInformation * CreateDeckLinkAPIInformationInstance(void)
```

AST · строки 109–117

```
111 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
113 Если (gCreateAPIInformationFunc == NULL)
114   Возвращает NULL
116 Возвращает gCreateAPIInformationFunc()
```

<a id="sym-434639"></a>

## CreateOpenGLScreenPreviewHelper

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 119 · function

```
IDeckLinkGLScreenPreviewHelper * CreateOpenGLScreenPreviewHelper(void)
```

AST · строки 119–127

```
121 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
123 Если (gCreateOpenGLPreviewFunc == NULL)
124   Возвращает NULL
126 Возвращает gCreateOpenGLPreviewFunc()
```

<a id="sym-434640"></a>

## CreateCocoaScreenPreview

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 129 · function

```
IDeckLinkCocoaScreenPreviewCallback * CreateCocoaScreenPreview(void * parentView)
```

AST · строки 129–137

```
131 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
133 Если (gCreateCocoaPreviewFunc == NULL)
134   Возвращает NULL
136 Возвращает gCreateCocoaPreviewFunc(parentView)
```

<a id="sym-434641"></a>

## CreateVideoConversionInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 139 · function

```
IDeckLinkVideoConversion * CreateVideoConversionInstance(void)
```

AST · строки 139–147

```
141 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
143 Если (gCreateVideoConversionFunc == NULL)
144   Возвращает NULL
146 Возвращает gCreateVideoConversionFunc()
```

<a id="sym-434642"></a>

## CreateDeckLinkDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 149 · function

```
IDeckLinkDiscovery * CreateDeckLinkDiscoveryInstance(void)
```

AST · строки 149–157

```
151 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
153 Если (gCreateDeckLinkDiscoveryFunc == NULL)
154   Возвращает NULL
156 Возвращает gCreateDeckLinkDiscoveryFunc()
```

<a id="sym-434643"></a>

## InitBMDStreamingAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 170 · function

```
void InitBMDStreamingAPI(void)
```

AST · строки 170–186

```
172 Объявляет — CFURLRef bundleURL;
174 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kBMDStreamingAPI_BundlePath), kCFURLPOSIXPathStyle, true)
175 Если (bundleURL != NULL)
177   Записывает в gBMDStreamingAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
178   Если (gBMDStreamingAPIBundleRef != NULL)
180     Записывает в gCreateDiscoveryFunc значение (CreateDiscoveryFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingDiscoveryInstance_0001"))
181     Записывает в gCreateNALParserFunc значение (CreateNALParserFunc)CFBundleGetFunctionPointerForName(gBMDStreamingAPIBundleRef, CFSTR("CreateBMDStreamingH264NALParser_0001"))
184   Вызывает CFRelease(bundleURL)
```

<a id="sym-434644"></a>

## CreateBMDStreamingDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 188 · function

```
IBMDStreamingDiscovery * CreateBMDStreamingDiscoveryInstance()
```

AST · строки 188–196

```
190 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
192 Если (gCreateDiscoveryFunc == NULL)
193   Возвращает NULL
195 Возвращает gCreateDiscoveryFunc()
```

<a id="sym-434645"></a>

## CreateBMDStreamingH264NALParser

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v10_8.cpp, строка 198 · function

```
IBMDStreamingH264NALParser * CreateBMDStreamingH264NALParser()
```

AST · строки 198–206

```
200 Вызывает pthread_once(&gBMDStreamingOnceControl, InitBMDStreamingAPI)
202 Если (gCreateNALParserFunc == NULL)
203   Возвращает NULL
205 Возвращает gCreateNALParserFunc()
```

<a id="sym-434646"></a>

## InitDeckLinkAPI_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v7_6.cpp, строка 60 · function

```
void InitDeckLinkAPI_v7_6(void)
```

AST · строки 60–77

```
62 Объявляет — CFURLRef bundleURL;
64 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kDeckLinkAPI_BundlePath), kCFURLPOSIXPathStyle, true)
65 Если (bundleURL != NULL)
67   Записывает в gBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
68   Если (gBundleRef != NULL)
70     Записывает в gCreateIteratorFunc значение (CreateIteratorFunc_v7_6)CFBundleGetFunctionPointerForName(gBundleRef, CFSTR("CreateDeckLinkIteratorInstance"))
71     Записывает в gCreateOpenGLPreviewFunc значение (CreateOpenGLScreenPreviewHelperFunc_v7_6)CFBundleGetFunctionPointerForName(gBundleRef, CFSTR("CreateOpenGLScreenPreviewHelper"))
72     Записывает в gCreateCocoaPreviewFunc значение (CreateCocoaScreenPreviewFunc_v7_6)CFBundleGetFunctionPointerForName(gBundleRef, CFSTR("CreateCocoaScreenPreview"))
73     Записывает в gCreateVideoConversionFunc значение (CreateVideoConversionInstanceFunc_v7_6)CFBundleGetFunctionPointerForName(gBundleRef, CFSTR("CreateVideoConversionInstance"))
75   Вызывает CFRelease(bundleURL)
```

<a id="sym-434647"></a>

## CreateDeckLinkIteratorInstance_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v7_6.cpp, строка 79 · function

```
IDeckLinkIterator * CreateDeckLinkIteratorInstance_v7_6(void)
```

AST · строки 79–87

```
81 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI_v7_6)
83 Если (gCreateIteratorFunc == NULL)
84   Возвращает NULL
86 Возвращает gCreateIteratorFunc()
```

<a id="sym-434648"></a>

## CreateOpenGLScreenPreviewHelper_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v7_6.cpp, строка 89 · function

```
IDeckLinkGLScreenPreviewHelper_v7_6 * CreateOpenGLScreenPreviewHelper_v7_6(void)
```

AST · строки 89–97

```
91 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI_v7_6)
93 Если (gCreateOpenGLPreviewFunc == NULL)
94   Возвращает NULL
96 Возвращает gCreateOpenGLPreviewFunc()
```

<a id="sym-434649"></a>

## CreateCocoaScreenPreview_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v7_6.cpp, строка 99 · function

```
IDeckLinkCocoaScreenPreviewCallback_v7_6 * CreateCocoaScreenPreview_v7_6(void * parentView)
```

AST · строки 99–107

```
101 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI_v7_6)
103 Если (gCreateCocoaPreviewFunc == NULL)
104   Возвращает NULL
106 Возвращает gCreateCocoaPreviewFunc(parentView)
```

<a id="sym-434650"></a>

## CreateVideoConversionInstance_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v7_6.cpp, строка 109 · function

```
IDeckLinkVideoConversion_v7_6 * CreateVideoConversionInstance_v7_6(void)
```

AST · строки 109–117

```
111 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI_v7_6)
113 Если (gCreateVideoConversionFunc == NULL)
114   Возвращает NULL
116 Возвращает gCreateVideoConversionFunc()
```

<a id="sym-434651"></a>

## InitDeckLinkAPI

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 66 · function

```
void InitDeckLinkAPI(void)
```

AST · строки 66–84

```
68 Объявляет — CFURLRef bundleURL;
70 Записывает в bundleURL значение CFURLCreateWithFileSystemPath(kCFAllocatorDefault, CFSTR(kDeckLinkAPI_BundlePath), kCFURLPOSIXPathStyle, true)
71 Если (bundleURL != NULL)
73   Записывает в gDeckLinkAPIBundleRef значение CFBundleCreate(kCFAllocatorDefault, bundleURL)
74   Если (gDeckLinkAPIBundleRef != NULL)
76     Записывает в gCreateIteratorFunc значение (CreateIteratorFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkIteratorInstance_0001"))
77     Записывает в gCreateAPIInformationFunc значение (CreateAPIInformationFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateDeckLinkAPIInformationInstance_0001"))
78     Записывает в gCreateOpenGLPreviewFunc значение (CreateOpenGLScreenPreviewHelperFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateOpenGLScreenPreviewHelper_0001"))
79     Записывает в gCreateCocoaPreviewFunc значение (CreateCocoaScreenPreviewFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateCocoaScreenPreview_0001"))
80     Записывает в gCreateVideoConversionFunc значение (CreateVideoConversionInstanceFunc)CFBundleGetFunctionPointerForName(gDeckLinkAPIBundleRef, CFSTR("CreateVideoConversionInstance_0001"))
82   Вызывает CFRelease(bundleURL)
```

<a id="sym-434652"></a>

## IsDeckLinkAPIPresent

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 86 · function

```
bool IsDeckLinkAPIPresent(void)
```

AST · строки 86–93

```
89 Если (gDeckLinkAPIBundleRef != NULL)
90   Возвращает true
92 Возвращает false
```

<a id="sym-434653"></a>

## CreateDeckLinkIteratorInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 95 · function

```
IDeckLinkIterator_v8_0 * CreateDeckLinkIteratorInstance(void)
```

AST · строки 95–103

```
97 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
99 Если (gCreateIteratorFunc == NULL)
100   Возвращает NULL
102 Возвращает gCreateIteratorFunc()
```

<a id="sym-434654"></a>

## CreateDeckLinkAPIInformationInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 105 · function

```
IDeckLinkAPIInformation * CreateDeckLinkAPIInformationInstance(void)
```

AST · строки 105–113

```
107 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
109 Если (gCreateAPIInformationFunc == NULL)
110   Возвращает NULL
112 Возвращает gCreateAPIInformationFunc()
```

<a id="sym-434655"></a>

## CreateOpenGLScreenPreviewHelper

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 115 · function

```
IDeckLinkGLScreenPreviewHelper * CreateOpenGLScreenPreviewHelper(void)
```

AST · строки 115–123

```
117 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
119 Если (gCreateOpenGLPreviewFunc == NULL)
120   Возвращает NULL
122 Возвращает gCreateOpenGLPreviewFunc()
```

<a id="sym-434656"></a>

## CreateCocoaScreenPreview

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 125 · function

```
IDeckLinkCocoaScreenPreviewCallback * CreateCocoaScreenPreview(void * parentView)
```

AST · строки 125–133

```
127 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
129 Если (gCreateCocoaPreviewFunc == NULL)
130   Возвращает NULL
132 Возвращает gCreateCocoaPreviewFunc(parentView)
```

<a id="sym-434657"></a>

## CreateVideoConversionInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIDispatch_v8_0.cpp, строка 135 · function

```
IDeckLinkVideoConversion * CreateVideoConversionInstance(void)
```

AST · строки 135–143

```
137 Вызывает pthread_once(&gDeckLinkOnceControl, InitDeckLinkAPI)
139 Если (gCreateVideoConversionFunc == NULL)
140   Возвращает NULL
142 Возвращает gCreateVideoConversionFunc()
```

<a id="sym-434658"></a>

## IDeckLinkDisplayModeIterator::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 256 · prototype

```
HRESULT IDeckLinkDisplayModeIterator::Next(IDeckLinkDisplayMode ** deckLinkDisplayMode)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434659"></a>

## IDeckLinkDisplayModeIterator::~IDeckLinkDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 259 · function

```
IDeckLinkDisplayModeIterator::~IDeckLinkDisplayModeIterator()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-434660"></a>

## IDeckLinkDisplayMode::GetName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 267 · prototype

```
HRESULT IDeckLinkDisplayMode::GetName(CFStringRef * name)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434661"></a>

## IDeckLinkDisplayMode::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 268 · prototype

```
BMDDisplayMode IDeckLinkDisplayMode::GetDisplayMode(void)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434662"></a>

## IDeckLinkDisplayMode::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 269 · prototype

```
long IDeckLinkDisplayMode::GetWidth(void)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434663"></a>

## IDeckLinkDisplayMode::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 270 · prototype

```
long IDeckLinkDisplayMode::GetHeight(void)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434664"></a>

## IDeckLinkDisplayMode::GetFrameRate

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 271 · prototype

```
HRESULT IDeckLinkDisplayMode::GetFrameRate(BMDTimeValue * frameDuration,BMDTimeScale * timeScale)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434665"></a>

## IDeckLinkDisplayMode::GetFieldDominance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 272 · prototype

```
BMDFieldDominance IDeckLinkDisplayMode::GetFieldDominance(void)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434666"></a>

## IDeckLinkDisplayMode::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 273 · prototype

```
BMDDisplayModeFlags IDeckLinkDisplayMode::GetFlags(void)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434667"></a>

## IDeckLinkDisplayMode::~IDeckLinkDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIModes.h, строка 276 · function

```
IDeckLinkDisplayMode::~IDeckLinkDisplayMode()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-434668"></a>

## IBMDStreamingDeviceNotificationCallback::StreamingDeviceArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 200 · prototype

```
HRESULT IBMDStreamingDeviceNotificationCallback::StreamingDeviceArrived(IDeckLink * device)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434669"></a>

## IBMDStreamingDeviceNotificationCallback::StreamingDeviceRemoved

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 201 · prototype

```
HRESULT IBMDStreamingDeviceNotificationCallback::StreamingDeviceRemoved(IDeckLink * device)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434670"></a>

## IBMDStreamingDeviceNotificationCallback::StreamingDeviceModeChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 202 · prototype

```
HRESULT IBMDStreamingDeviceNotificationCallback::StreamingDeviceModeChanged(IDeckLink * device,BMDStreamingDeviceMode mode)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434671"></a>

## IBMDStreamingDeviceNotificationCallback::~IBMDStreamingDeviceNotificationCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 205 · function

```
IBMDStreamingDeviceNotificationCallback::~IBMDStreamingDeviceNotificationCallback()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-434672"></a>

## IBMDStreamingH264InputCallback::H264NALPacketArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 213 · prototype

```
HRESULT IBMDStreamingH264InputCallback::H264NALPacketArrived(IBMDStreamingH264NALPacket * nalPacket)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434673"></a>

## IBMDStreamingH264InputCallback::H264AudioPacketArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 214 · prototype

```
HRESULT IBMDStreamingH264InputCallback::H264AudioPacketArrived(IBMDStreamingAudioPacket * audioPacket)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434674"></a>

## IBMDStreamingH264InputCallback::MPEG2TSPacketArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 215 · prototype

```
HRESULT IBMDStreamingH264InputCallback::MPEG2TSPacketArrived(IBMDStreamingMPEG2TSPacket * tsPacket)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434675"></a>

## IBMDStreamingH264InputCallback::H264VideoInputConnectorScanningChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 216 · prototype

```
HRESULT IBMDStreamingH264InputCallback::H264VideoInputConnectorScanningChanged(void)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434676"></a>

## IBMDStreamingH264InputCallback::H264VideoInputConnectorChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 217 · prototype

```
HRESULT IBMDStreamingH264InputCallback::H264VideoInputConnectorChanged(void)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434677"></a>

## IBMDStreamingH264InputCallback::H264VideoInputModeChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 218 · prototype

```
HRESULT IBMDStreamingH264InputCallback::H264VideoInputModeChanged(void)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434678"></a>

## IBMDStreamingH264InputCallback::~IBMDStreamingH264InputCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 221 · function

```
IBMDStreamingH264InputCallback::~IBMDStreamingH264InputCallback()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-434679"></a>

## IBMDStreamingDiscovery::InstallDeviceNotifications

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 229 · prototype

```
HRESULT IBMDStreamingDiscovery::InstallDeviceNotifications(IBMDStreamingDeviceNotificationCallback * theCallback)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434680"></a>

## IBMDStreamingDiscovery::UninstallDeviceNotifications

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 230 · prototype

```
HRESULT IBMDStreamingDiscovery::UninstallDeviceNotifications(void)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434681"></a>

## IBMDStreamingDiscovery::~IBMDStreamingDiscovery

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 233 · function

```
IBMDStreamingDiscovery::~IBMDStreamingDiscovery()
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-434682"></a>

## IBMDStreamingVideoEncodingMode::GetName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 241 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::GetName(CFStringRef * name)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434683"></a>

## IBMDStreamingVideoEncodingMode::GetPresetID

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 242 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetPresetID(void)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434684"></a>

## IBMDStreamingVideoEncodingMode::GetSourcePositionX

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 243 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetSourcePositionX(void)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434685"></a>

## IBMDStreamingVideoEncodingMode::GetSourcePositionY

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 244 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetSourcePositionY(void)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434686"></a>

## IBMDStreamingVideoEncodingMode::GetSourceWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 245 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetSourceWidth(void)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434687"></a>

## IBMDStreamingVideoEncodingMode::GetSourceHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 246 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetSourceHeight(void)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434688"></a>

## IBMDStreamingVideoEncodingMode::GetDestWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 247 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetDestWidth(void)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434689"></a>

## IBMDStreamingVideoEncodingMode::GetDestHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 248 · prototype

```
unsigned int IBMDStreamingVideoEncodingMode::GetDestHeight(void)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434690"></a>

## IBMDStreamingVideoEncodingMode::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 249 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::GetFlag(BMDStreamingEncodingModePropertyID cfgID,bool * value)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434691"></a>

## IBMDStreamingVideoEncodingMode::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 250 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::GetInt(BMDStreamingEncodingModePropertyID cfgID,int64_t * value)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434692"></a>

## IBMDStreamingVideoEncodingMode::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 251 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::GetFloat(BMDStreamingEncodingModePropertyID cfgID,double * value)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434693"></a>

## IBMDStreamingVideoEncodingMode::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 252 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::GetString(BMDStreamingEncodingModePropertyID cfgID,CFStringRef * value)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434694"></a>

## IBMDStreamingVideoEncodingMode::CreateMutableVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 253 · prototype

```
HRESULT IBMDStreamingVideoEncodingMode::CreateMutableVideoEncodingMode(IBMDStreamingMutableVideoEncodingMode ** newEncodingMode)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434695"></a>

## IBMDStreamingVideoEncodingMode::~IBMDStreamingVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 256 · function

```
IBMDStreamingVideoEncodingMode::~IBMDStreamingVideoEncodingMode()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-434696"></a>

## IBMDStreamingMutableVideoEncodingMode::SetSourceRect

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 264 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetSourceRect(uint32_t posX,uint32_t posY,uint32_t width,uint32_t height)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434697"></a>

## IBMDStreamingMutableVideoEncodingMode::SetDestSize

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 265 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetDestSize(uint32_t width,uint32_t height)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434698"></a>

## IBMDStreamingMutableVideoEncodingMode::SetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 266 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetFlag(BMDStreamingEncodingModePropertyID cfgID,bool value)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434699"></a>

## IBMDStreamingMutableVideoEncodingMode::SetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 267 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetInt(BMDStreamingEncodingModePropertyID cfgID,int64_t value)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434700"></a>

## IBMDStreamingMutableVideoEncodingMode::SetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 268 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetFloat(BMDStreamingEncodingModePropertyID cfgID,double value)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434701"></a>

## IBMDStreamingMutableVideoEncodingMode::SetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 269 · prototype

```
HRESULT IBMDStreamingMutableVideoEncodingMode::SetString(BMDStreamingEncodingModePropertyID cfgID,CFStringRef value)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434702"></a>

## IBMDStreamingMutableVideoEncodingMode::~IBMDStreamingMutableVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 272 · function

```
IBMDStreamingMutableVideoEncodingMode::~IBMDStreamingMutableVideoEncodingMode()
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-434703"></a>

## IBMDStreamingVideoEncodingModePresetIterator::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 280 · prototype

```
HRESULT IBMDStreamingVideoEncodingModePresetIterator::Next(IBMDStreamingVideoEncodingMode ** videoEncodingMode)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434704"></a>

## IBMDStreamingVideoEncodingModePresetIterator::~IBMDStreamingVideoEncodingModePresetIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 283 · function

```
IBMDStreamingVideoEncodingModePresetIterator::~IBMDStreamingVideoEncodingModePresetIterator()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-434705"></a>

## IBMDStreamingDeviceInput::DoesSupportVideoInputMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 294 · prototype

```
HRESULT IBMDStreamingDeviceInput::DoesSupportVideoInputMode(BMDDisplayMode inputMode,bool * result)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434706"></a>

## IBMDStreamingDeviceInput::GetVideoInputModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 295 · prototype

```
HRESULT IBMDStreamingDeviceInput::GetVideoInputModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434707"></a>

## IBMDStreamingDeviceInput::SetVideoInputMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 296 · prototype

```
HRESULT IBMDStreamingDeviceInput::SetVideoInputMode(BMDDisplayMode inputMode)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434708"></a>

## IBMDStreamingDeviceInput::GetCurrentDetectedVideoInputMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 297 · prototype

```
HRESULT IBMDStreamingDeviceInput::GetCurrentDetectedVideoInputMode(BMDDisplayMode * detectedMode)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434709"></a>

## IBMDStreamingDeviceInput::GetVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 301 · prototype

```
HRESULT IBMDStreamingDeviceInput::GetVideoEncodingMode(IBMDStreamingVideoEncodingMode ** encodingMode)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434710"></a>

## IBMDStreamingDeviceInput::GetVideoEncodingModePresetIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 302 · prototype

```
HRESULT IBMDStreamingDeviceInput::GetVideoEncodingModePresetIterator(BMDDisplayMode inputMode,IBMDStreamingVideoEncodingModePresetIterator ** iterator)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434711"></a>

## IBMDStreamingDeviceInput::DoesSupportVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 303 · prototype

```
HRESULT IBMDStreamingDeviceInput::DoesSupportVideoEncodingMode(BMDDisplayMode inputMode,IBMDStreamingVideoEncodingMode * encodingMode,BMDStreamingEncodingSupport * result,IBMDStreamingVideoEncodingMode ** changedEncodingMode)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434712"></a>

## IBMDStreamingDeviceInput::SetVideoEncodingMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 304 · prototype

```
HRESULT IBMDStreamingDeviceInput::SetVideoEncodingMode(IBMDStreamingVideoEncodingMode * encodingMode)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434713"></a>

## IBMDStreamingDeviceInput::StartCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 308 · prototype

```
HRESULT IBMDStreamingDeviceInput::StartCapture(void)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434714"></a>

## IBMDStreamingDeviceInput::StopCapture

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 309 · prototype

```
HRESULT IBMDStreamingDeviceInput::StopCapture(void)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434715"></a>

## IBMDStreamingDeviceInput::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 310 · prototype

```
HRESULT IBMDStreamingDeviceInput::SetCallback(IUnknown * theCallback)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434716"></a>

## IBMDStreamingDeviceInput::~IBMDStreamingDeviceInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 313 · function

```
IBMDStreamingDeviceInput::~IBMDStreamingDeviceInput()
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-434717"></a>

## IBMDStreamingH264NALPacket::GetPayloadSize

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 321 · prototype

```
long IBMDStreamingH264NALPacket::GetPayloadSize(void)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434718"></a>

## IBMDStreamingH264NALPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 322 · prototype

```
HRESULT IBMDStreamingH264NALPacket::GetBytes(void ** buffer)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434719"></a>

## IBMDStreamingH264NALPacket::GetBytesWithSizePrefix

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 323 · prototype

```
HRESULT IBMDStreamingH264NALPacket::GetBytesWithSizePrefix(void ** buffer)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434720"></a>

## IBMDStreamingH264NALPacket::GetDisplayTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 324 · prototype

```
HRESULT IBMDStreamingH264NALPacket::GetDisplayTime(uint64_t requestedTimeScale,uint64_t * displayTime)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434721"></a>

## IBMDStreamingH264NALPacket::GetPacketIndex

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 325 · prototype

```
HRESULT IBMDStreamingH264NALPacket::GetPacketIndex(uint32_t * packetIndex)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434722"></a>

## IBMDStreamingH264NALPacket::~IBMDStreamingH264NALPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 328 · function

```
IBMDStreamingH264NALPacket::~IBMDStreamingH264NALPacket()
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-434723"></a>

## IBMDStreamingAudioPacket::GetCodec

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 336 · prototype

```
BMDStreamingAudioCodec IBMDStreamingAudioPacket::GetCodec(void)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434724"></a>

## IBMDStreamingAudioPacket::GetPayloadSize

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 337 · prototype

```
long IBMDStreamingAudioPacket::GetPayloadSize(void)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434725"></a>

## IBMDStreamingAudioPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 338 · prototype

```
HRESULT IBMDStreamingAudioPacket::GetBytes(void ** buffer)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434726"></a>

## IBMDStreamingAudioPacket::GetPlayTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 339 · prototype

```
HRESULT IBMDStreamingAudioPacket::GetPlayTime(uint64_t requestedTimeScale,uint64_t * playTime)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434727"></a>

## IBMDStreamingAudioPacket::GetPacketIndex

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 340 · prototype

```
HRESULT IBMDStreamingAudioPacket::GetPacketIndex(uint32_t * packetIndex)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434728"></a>

## IBMDStreamingAudioPacket::~IBMDStreamingAudioPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 343 · function

```
IBMDStreamingAudioPacket::~IBMDStreamingAudioPacket()
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-434729"></a>

## IBMDStreamingMPEG2TSPacket::GetPayloadSize

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 351 · prototype

```
long IBMDStreamingMPEG2TSPacket::GetPayloadSize(void)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434730"></a>

## IBMDStreamingMPEG2TSPacket::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 352 · prototype

```
HRESULT IBMDStreamingMPEG2TSPacket::GetBytes(void ** buffer)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434731"></a>

## IBMDStreamingMPEG2TSPacket::~IBMDStreamingMPEG2TSPacket

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 355 · function

```
IBMDStreamingMPEG2TSPacket::~IBMDStreamingMPEG2TSPacket()
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-434732"></a>

## IBMDStreamingH264NALParser::IsNALSequenceParameterSet

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 363 · prototype

```
HRESULT IBMDStreamingH264NALParser::IsNALSequenceParameterSet(IBMDStreamingH264NALPacket * nal)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434733"></a>

## IBMDStreamingH264NALParser::IsNALPictureParameterSet

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 364 · prototype

```
HRESULT IBMDStreamingH264NALParser::IsNALPictureParameterSet(IBMDStreamingH264NALPacket * nal)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434734"></a>

## IBMDStreamingH264NALParser::GetProfileAndLevelFromSPS

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 365 · prototype

```
HRESULT IBMDStreamingH264NALParser::GetProfileAndLevelFromSPS(IBMDStreamingH264NALPacket * nal,uint32_t * profileIdc,uint32_t * profileCompatability,uint32_t * levelIdc)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434735"></a>

## IBMDStreamingH264NALParser::~IBMDStreamingH264NALParser

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 368 · function

```
IBMDStreamingH264NALParser::~IBMDStreamingH264NALParser()
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-434736"></a>

## CreateBMDStreamingDiscoveryInstance

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 375 · prototype

```
IBMDStreamingDiscovery * BMD_PUBLIC CreateBMDStreamingDiscoveryInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434737"></a>

## CreateBMDStreamingH264NALParser

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming.h, строка 376 · prototype

```
IBMDStreamingH264NALParser * BMD_PUBLIC CreateBMDStreamingH264NALParser(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434738"></a>

## CreateBMDStreamingDiscoveryInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming_v10_11.h, строка 53 · prototype

```
IBMDStreamingDiscovery * BMD_PUBLIC CreateBMDStreamingDiscoveryInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434739"></a>

## CreateBMDStreamingH264NALParser_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIStreaming_v10_11.h, строка 54 · prototype

```
IBMDStreamingH264NALParser * BMD_PUBLIC CreateBMDStreamingH264NALParser_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434740"></a>

## IDeckLinkTimecode::GetBCD

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 112 · prototype

```
BMDTimecodeBCD IDeckLinkTimecode::GetBCD(void)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434741"></a>

## IDeckLinkTimecode::GetComponents

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 113 · prototype

```
HRESULT IDeckLinkTimecode::GetComponents(uint8_t * hours,uint8_t * minutes,uint8_t * seconds,uint8_t * frames)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434742"></a>

## IDeckLinkTimecode::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 114 · prototype

```
HRESULT IDeckLinkTimecode::GetString(CFStringRef * timecode)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434743"></a>

## IDeckLinkTimecode::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 115 · prototype

```
BMDTimecodeFlags IDeckLinkTimecode::GetFlags(void)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434744"></a>

## IDeckLinkTimecode::GetTimecodeUserBits

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 116 · prototype

```
HRESULT IDeckLinkTimecode::GetTimecodeUserBits(BMDTimecodeUserBits * userBits)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434745"></a>

## IDeckLinkTimecode::~IDeckLinkTimecode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPITypes.h, строка 119 · function

```
IDeckLinkTimecode::~IDeckLinkTimecode()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-434746"></a>

## IDeckLinkEncoderInput_v10_11::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 56 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags,BMDDisplayModeSupport_v10_11 * result,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434747"></a>

## IDeckLinkEncoderInput_v10_11::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 57 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434748"></a>

## IDeckLinkEncoderInput_v10_11::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 61 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434749"></a>

## IDeckLinkEncoderInput_v10_11::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 62 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::DisableVideoInput(void)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434750"></a>

## IDeckLinkEncoderInput_v10_11::GetAvailablePacketsCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 63 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::GetAvailablePacketsCount(uint32_t * availablePacketsCount)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434751"></a>

## IDeckLinkEncoderInput_v10_11::SetMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 64 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::SetMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434752"></a>

## IDeckLinkEncoderInput_v10_11::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 68 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::EnableAudioInput(BMDAudioFormat audioFormat,BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434753"></a>

## IDeckLinkEncoderInput_v10_11::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 69 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::DisableAudioInput(void)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434754"></a>

## IDeckLinkEncoderInput_v10_11::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 70 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434755"></a>

## IDeckLinkEncoderInput_v10_11::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 74 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::StartStreams(void)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434756"></a>

## IDeckLinkEncoderInput_v10_11::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 75 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::StopStreams(void)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434757"></a>

## IDeckLinkEncoderInput_v10_11::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 76 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::PauseStreams(void)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434758"></a>

## IDeckLinkEncoderInput_v10_11::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 77 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::FlushStreams(void)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434759"></a>

## IDeckLinkEncoderInput_v10_11::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 78 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::SetCallback(IDeckLinkEncoderInputCallback * theCallback)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434760"></a>

## IDeckLinkEncoderInput_v10_11::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 82 · prototype

```
HRESULT IDeckLinkEncoderInput_v10_11::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434761"></a>

## IDeckLinkEncoderInput_v10_11::~IDeckLinkEncoderInput_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoEncoderInput_v10_11.h, строка 85 · function

```
IDeckLinkEncoderInput_v10_11::~IDeckLinkEncoderInput_v10_11()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-434762"></a>

## IDeckLinkInput_v10_11::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 57 · prototype

```
HRESULT IDeckLinkInput_v10_11::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags,BMDDisplayModeSupport_v10_11 * result,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434763"></a>

## IDeckLinkInput_v10_11::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 58 · prototype

```
HRESULT IDeckLinkInput_v10_11::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434764"></a>

## IDeckLinkInput_v10_11::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 60 · prototype

```
HRESULT IDeckLinkInput_v10_11::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434765"></a>

## IDeckLinkInput_v10_11::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 64 · prototype

```
HRESULT IDeckLinkInput_v10_11::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434766"></a>

## IDeckLinkInput_v10_11::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 65 · prototype

```
HRESULT IDeckLinkInput_v10_11::DisableVideoInput(void)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434767"></a>

## IDeckLinkInput_v10_11::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 66 · prototype

```
HRESULT IDeckLinkInput_v10_11::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434768"></a>

## IDeckLinkInput_v10_11::SetVideoInputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 67 · prototype

```
HRESULT IDeckLinkInput_v10_11::SetVideoInputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434769"></a>

## IDeckLinkInput_v10_11::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 71 · prototype

```
HRESULT IDeckLinkInput_v10_11::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434770"></a>

## IDeckLinkInput_v10_11::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 72 · prototype

```
HRESULT IDeckLinkInput_v10_11::DisableAudioInput(void)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434771"></a>

## IDeckLinkInput_v10_11::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 73 · prototype

```
HRESULT IDeckLinkInput_v10_11::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434772"></a>

## IDeckLinkInput_v10_11::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 77 · prototype

```
HRESULT IDeckLinkInput_v10_11::StartStreams(void)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434773"></a>

## IDeckLinkInput_v10_11::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 78 · prototype

```
HRESULT IDeckLinkInput_v10_11::StopStreams(void)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434774"></a>

## IDeckLinkInput_v10_11::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 79 · prototype

```
HRESULT IDeckLinkInput_v10_11::PauseStreams(void)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434775"></a>

## IDeckLinkInput_v10_11::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 80 · prototype

```
HRESULT IDeckLinkInput_v10_11::FlushStreams(void)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434776"></a>

## IDeckLinkInput_v10_11::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 81 · prototype

```
HRESULT IDeckLinkInput_v10_11::SetCallback(IDeckLinkInputCallback_v11_5_1 * theCallback)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434777"></a>

## IDeckLinkInput_v10_11::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 85 · prototype

```
HRESULT IDeckLinkInput_v10_11::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434778"></a>

## IDeckLinkInput_v10_11::~IDeckLinkInput_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v10_11.h, строка 88 · function

```
IDeckLinkInput_v10_11::~IDeckLinkInput_v10_11()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-434779"></a>

## IDeckLinkInput_v11_4::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 56 · prototype

```
HRESULT IDeckLinkInput_v11_4::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedPixelFormat,BMDSupportedVideoModeFlags flags,bool * supported)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434780"></a>

## IDeckLinkInput_v11_4::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 57 · prototype

```
HRESULT IDeckLinkInput_v11_4::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434781"></a>

## IDeckLinkInput_v11_4::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 58 · prototype

```
HRESULT IDeckLinkInput_v11_4::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434782"></a>

## IDeckLinkInput_v11_4::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 59 · prototype

```
HRESULT IDeckLinkInput_v11_4::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434783"></a>

## IDeckLinkInput_v11_4::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 63 · prototype

```
HRESULT IDeckLinkInput_v11_4::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434784"></a>

## IDeckLinkInput_v11_4::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 64 · prototype

```
HRESULT IDeckLinkInput_v11_4::DisableVideoInput(void)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434785"></a>

## IDeckLinkInput_v11_4::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 65 · prototype

```
HRESULT IDeckLinkInput_v11_4::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434786"></a>

## IDeckLinkInput_v11_4::SetVideoInputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 66 · prototype

```
HRESULT IDeckLinkInput_v11_4::SetVideoInputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434787"></a>

## IDeckLinkInput_v11_4::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 70 · prototype

```
HRESULT IDeckLinkInput_v11_4::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434788"></a>

## IDeckLinkInput_v11_4::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 71 · prototype

```
HRESULT IDeckLinkInput_v11_4::DisableAudioInput(void)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434789"></a>

## IDeckLinkInput_v11_4::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 72 · prototype

```
HRESULT IDeckLinkInput_v11_4::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434790"></a>

## IDeckLinkInput_v11_4::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 76 · prototype

```
HRESULT IDeckLinkInput_v11_4::StartStreams(void)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434791"></a>

## IDeckLinkInput_v11_4::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 77 · prototype

```
HRESULT IDeckLinkInput_v11_4::StopStreams(void)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434792"></a>

## IDeckLinkInput_v11_4::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 78 · prototype

```
HRESULT IDeckLinkInput_v11_4::PauseStreams(void)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434793"></a>

## IDeckLinkInput_v11_4::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 79 · prototype

```
HRESULT IDeckLinkInput_v11_4::FlushStreams(void)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434794"></a>

## IDeckLinkInput_v11_4::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 80 · prototype

```
HRESULT IDeckLinkInput_v11_4::SetCallback(IDeckLinkInputCallback_v11_5_1 * theCallback)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434795"></a>

## IDeckLinkInput_v11_4::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 84 · prototype

```
HRESULT IDeckLinkInput_v11_4::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434796"></a>

## IDeckLinkInput_v11_4::~IDeckLinkInput_v11_4

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_4.h, строка 87 · function

```
IDeckLinkInput_v11_4::~IDeckLinkInput_v11_4()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-434797"></a>

## IDeckLinkInputCallback_v11_5_1::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 56 · prototype

```
HRESULT IDeckLinkInputCallback_v11_5_1::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434798"></a>

## IDeckLinkInputCallback_v11_5_1::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 57 · prototype

```
HRESULT IDeckLinkInputCallback_v11_5_1::VideoInputFrameArrived(IDeckLinkVideoInputFrame * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434799"></a>

## IDeckLinkInputCallback_v11_5_1::~IDeckLinkInputCallback_v11_5_1

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 60 · function

```
IDeckLinkInputCallback_v11_5_1::~IDeckLinkInputCallback_v11_5_1()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-434800"></a>

## IDeckLinkInput_v11_5_1::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 68 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedPixelFormat,BMDVideoInputConversionMode conversionMode,BMDSupportedVideoModeFlags flags,BMDDisplayMode * actualMode,bool * supported)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434801"></a>

## IDeckLinkInput_v11_5_1::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 69 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434802"></a>

## IDeckLinkInput_v11_5_1::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 70 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434803"></a>

## IDeckLinkInput_v11_5_1::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 71 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434804"></a>

## IDeckLinkInput_v11_5_1::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 75 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434805"></a>

## IDeckLinkInput_v11_5_1::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 76 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::DisableVideoInput(void)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434806"></a>

## IDeckLinkInput_v11_5_1::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 77 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434807"></a>

## IDeckLinkInput_v11_5_1::SetVideoInputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 78 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::SetVideoInputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434808"></a>

## IDeckLinkInput_v11_5_1::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 82 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434809"></a>

## IDeckLinkInput_v11_5_1::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 83 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::DisableAudioInput(void)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434810"></a>

## IDeckLinkInput_v11_5_1::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 84 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434811"></a>

## IDeckLinkInput_v11_5_1::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 88 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::StartStreams(void)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434812"></a>

## IDeckLinkInput_v11_5_1::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 89 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::StopStreams(void)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434813"></a>

## IDeckLinkInput_v11_5_1::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 90 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::PauseStreams(void)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434814"></a>

## IDeckLinkInput_v11_5_1::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 91 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::FlushStreams(void)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434815"></a>

## IDeckLinkInput_v11_5_1::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 92 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::SetCallback(IDeckLinkInputCallback_v11_5_1 * theCallback)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434816"></a>

## IDeckLinkInput_v11_5_1::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 96 · prototype

```
HRESULT IDeckLinkInput_v11_5_1::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434817"></a>

## IDeckLinkInput_v11_5_1::~IDeckLinkInput_v11_5_1

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoInput_v11_5_1.h, строка 99 · function

```
IDeckLinkInput_v11_5_1::~IDeckLinkInput_v11_5_1()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-434818"></a>

## IDeckLinkOutput_v10_11::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 56 · prototype

```
HRESULT IDeckLinkOutput_v10_11::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoOutputFlags flags,BMDDisplayModeSupport_v10_11 * result,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434819"></a>

## IDeckLinkOutput_v10_11::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 57 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434820"></a>

## IDeckLinkOutput_v10_11::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 59 · prototype

```
HRESULT IDeckLinkOutput_v10_11::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434821"></a>

## IDeckLinkOutput_v10_11::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 63 · prototype

```
HRESULT IDeckLinkOutput_v10_11::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434822"></a>

## IDeckLinkOutput_v10_11::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 64 · prototype

```
HRESULT IDeckLinkOutput_v10_11::DisableVideoOutput(void)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434823"></a>

## IDeckLinkOutput_v10_11::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 66 · prototype

```
HRESULT IDeckLinkOutput_v10_11::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434824"></a>

## IDeckLinkOutput_v10_11::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 67 · prototype

```
HRESULT IDeckLinkOutput_v10_11::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame ** outFrame)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434825"></a>

## IDeckLinkOutput_v10_11::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 68 · prototype

```
HRESULT IDeckLinkOutput_v10_11::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434826"></a>

## IDeckLinkOutput_v10_11::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 70 · prototype

```
HRESULT IDeckLinkOutput_v10_11::DisplayVideoFrameSync(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434827"></a>

## IDeckLinkOutput_v10_11::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 71 · prototype

```
HRESULT IDeckLinkOutput_v10_11::ScheduleVideoFrame(IDeckLinkVideoFrame * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434828"></a>

## IDeckLinkOutput_v10_11::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 72 · prototype

```
HRESULT IDeckLinkOutput_v10_11::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434829"></a>

## IDeckLinkOutput_v10_11::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 73 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434830"></a>

## IDeckLinkOutput_v10_11::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 77 · prototype

```
HRESULT IDeckLinkOutput_v10_11::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434831"></a>

## IDeckLinkOutput_v10_11::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 78 · prototype

```
HRESULT IDeckLinkOutput_v10_11::DisableAudioOutput(void)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434832"></a>

## IDeckLinkOutput_v10_11::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 80 · prototype

```
HRESULT IDeckLinkOutput_v10_11::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434833"></a>

## IDeckLinkOutput_v10_11::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 82 · prototype

```
HRESULT IDeckLinkOutput_v10_11::BeginAudioPreroll(void)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434834"></a>

## IDeckLinkOutput_v10_11::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 83 · prototype

```
HRESULT IDeckLinkOutput_v10_11::EndAudioPreroll(void)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434835"></a>

## IDeckLinkOutput_v10_11::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 84 · prototype

```
HRESULT IDeckLinkOutput_v10_11::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434836"></a>

## IDeckLinkOutput_v10_11::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 86 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434837"></a>

## IDeckLinkOutput_v10_11::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 87 · prototype

```
HRESULT IDeckLinkOutput_v10_11::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434838"></a>

## IDeckLinkOutput_v10_11::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 89 · prototype

```
HRESULT IDeckLinkOutput_v10_11::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434839"></a>

## IDeckLinkOutput_v10_11::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 93 · prototype

```
HRESULT IDeckLinkOutput_v10_11::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434840"></a>

## IDeckLinkOutput_v10_11::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 94 · prototype

```
HRESULT IDeckLinkOutput_v10_11::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434841"></a>

## IDeckLinkOutput_v10_11::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 95 · prototype

```
HRESULT IDeckLinkOutput_v10_11::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434842"></a>

## IDeckLinkOutput_v10_11::GetScheduledStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 96 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetScheduledStreamTime(BMDTimeScale desiredTimeScale,BMDTimeValue * streamTime,double * playbackSpeed)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434843"></a>

## IDeckLinkOutput_v10_11::GetReferenceStatus

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 97 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetReferenceStatus(BMDReferenceStatus * referenceStatus)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434844"></a>

## IDeckLinkOutput_v10_11::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 101 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434845"></a>

## IDeckLinkOutput_v10_11::GetFrameCompletionReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 102 · prototype

```
HRESULT IDeckLinkOutput_v10_11::GetFrameCompletionReferenceTimestamp(IDeckLinkVideoFrame * theFrame,BMDTimeScale desiredTimeScale,BMDTimeValue * frameCompletionTimestamp)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434846"></a>

## IDeckLinkOutput_v10_11::~IDeckLinkOutput_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v10_11.h, строка 105 · function

```
IDeckLinkOutput_v10_11::~IDeckLinkOutput_v10_11()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-434847"></a>

## IDeckLinkOutput_v11_4::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 55 · prototype

```
HRESULT IDeckLinkOutput_v11_4::DoesSupportVideoMode(BMDVideoConnection connection,BMDDisplayMode requestedMode,BMDPixelFormat requestedPixelFormat,BMDSupportedVideoModeFlags flags,BMDDisplayMode * actualMode,bool * supported)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434848"></a>

## IDeckLinkOutput_v11_4::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 56 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetDisplayMode(BMDDisplayMode displayMode,IDeckLinkDisplayMode ** resultDisplayMode)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434849"></a>

## IDeckLinkOutput_v11_4::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 57 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetDisplayModeIterator(IDeckLinkDisplayModeIterator ** iterator)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434850"></a>

## IDeckLinkOutput_v11_4::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 58 · prototype

```
HRESULT IDeckLinkOutput_v11_4::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434851"></a>

## IDeckLinkOutput_v11_4::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 62 · prototype

```
HRESULT IDeckLinkOutput_v11_4::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434852"></a>

## IDeckLinkOutput_v11_4::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 63 · prototype

```
HRESULT IDeckLinkOutput_v11_4::DisableVideoOutput(void)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434853"></a>

## IDeckLinkOutput_v11_4::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 64 · prototype

```
HRESULT IDeckLinkOutput_v11_4::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434854"></a>

## IDeckLinkOutput_v11_4::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 65 · prototype

```
HRESULT IDeckLinkOutput_v11_4::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame ** outFrame)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434855"></a>

## IDeckLinkOutput_v11_4::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 66 · prototype

```
HRESULT IDeckLinkOutput_v11_4::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434856"></a>

## IDeckLinkOutput_v11_4::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 67 · prototype

```
HRESULT IDeckLinkOutput_v11_4::DisplayVideoFrameSync(IDeckLinkVideoFrame * theFrame)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434857"></a>

## IDeckLinkOutput_v11_4::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 68 · prototype

```
HRESULT IDeckLinkOutput_v11_4::ScheduleVideoFrame(IDeckLinkVideoFrame * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434858"></a>

## IDeckLinkOutput_v11_4::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 69 · prototype

```
HRESULT IDeckLinkOutput_v11_4::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434859"></a>

## IDeckLinkOutput_v11_4::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 70 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434860"></a>

## IDeckLinkOutput_v11_4::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 74 · prototype

```
HRESULT IDeckLinkOutput_v11_4::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434861"></a>

## IDeckLinkOutput_v11_4::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 75 · prototype

```
HRESULT IDeckLinkOutput_v11_4::DisableAudioOutput(void)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434862"></a>

## IDeckLinkOutput_v11_4::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 76 · prototype

```
HRESULT IDeckLinkOutput_v11_4::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434863"></a>

## IDeckLinkOutput_v11_4::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 77 · prototype

```
HRESULT IDeckLinkOutput_v11_4::BeginAudioPreroll(void)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434864"></a>

## IDeckLinkOutput_v11_4::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 78 · prototype

```
HRESULT IDeckLinkOutput_v11_4::EndAudioPreroll(void)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434865"></a>

## IDeckLinkOutput_v11_4::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 79 · prototype

```
HRESULT IDeckLinkOutput_v11_4::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434866"></a>

## IDeckLinkOutput_v11_4::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 80 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434867"></a>

## IDeckLinkOutput_v11_4::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 81 · prototype

```
HRESULT IDeckLinkOutput_v11_4::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434868"></a>

## IDeckLinkOutput_v11_4::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 82 · prototype

```
HRESULT IDeckLinkOutput_v11_4::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434869"></a>

## IDeckLinkOutput_v11_4::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 86 · prototype

```
HRESULT IDeckLinkOutput_v11_4::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434870"></a>

## IDeckLinkOutput_v11_4::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 87 · prototype

```
HRESULT IDeckLinkOutput_v11_4::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434871"></a>

## IDeckLinkOutput_v11_4::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 88 · prototype

```
HRESULT IDeckLinkOutput_v11_4::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434872"></a>

## IDeckLinkOutput_v11_4::GetScheduledStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 89 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetScheduledStreamTime(BMDTimeScale desiredTimeScale,BMDTimeValue * streamTime,double * playbackSpeed)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434873"></a>

## IDeckLinkOutput_v11_4::GetReferenceStatus

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 90 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetReferenceStatus(BMDReferenceStatus * referenceStatus)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434874"></a>

## IDeckLinkOutput_v11_4::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 94 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * hardwareTime,BMDTimeValue * timeInFrame,BMDTimeValue * ticksPerFrame)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434875"></a>

## IDeckLinkOutput_v11_4::GetFrameCompletionReferenceTimestamp

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 95 · prototype

```
HRESULT IDeckLinkOutput_v11_4::GetFrameCompletionReferenceTimestamp(IDeckLinkVideoFrame * theFrame,BMDTimeScale desiredTimeScale,BMDTimeValue * frameCompletionTimestamp)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434876"></a>

## IDeckLinkOutput_v11_4::~IDeckLinkOutput_v11_4

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPIVideoOutput_v11_4.h, строка 98 · function

```
IDeckLinkOutput_v11_4::~IDeckLinkOutput_v11_4()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-434877"></a>

## IDeckLinkAttributes_v10_11::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 102 · prototype

```
HRESULT IDeckLinkAttributes_v10_11::GetFlag(BMDDeckLinkAttributeID cfgID,bool * value)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434878"></a>

## IDeckLinkAttributes_v10_11::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 103 · prototype

```
HRESULT IDeckLinkAttributes_v10_11::GetInt(BMDDeckLinkAttributeID cfgID,int64_t * value)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434879"></a>

## IDeckLinkAttributes_v10_11::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 104 · prototype

```
HRESULT IDeckLinkAttributes_v10_11::GetFloat(BMDDeckLinkAttributeID cfgID,double * value)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434880"></a>

## IDeckLinkAttributes_v10_11::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 105 · prototype

```
HRESULT IDeckLinkAttributes_v10_11::GetString(BMDDeckLinkAttributeID cfgID,CFStringRef * value)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434881"></a>

## IDeckLinkAttributes_v10_11::~IDeckLinkAttributes_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 108 · function

```
IDeckLinkAttributes_v10_11::~IDeckLinkAttributes_v10_11()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-434882"></a>

## IDeckLinkNotification_v10_11::Subscribe

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 116 · prototype

```
HRESULT IDeckLinkNotification_v10_11::Subscribe(BMDNotifications topic,IDeckLinkNotificationCallback * theCallback)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434883"></a>

## IDeckLinkNotification_v10_11::Unsubscribe

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 117 · prototype

```
HRESULT IDeckLinkNotification_v10_11::Unsubscribe(BMDNotifications topic,IDeckLinkNotificationCallback * theCallback)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434884"></a>

## CreateDeckLinkIteratorInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 124 · prototype

```
IDeckLinkIterator * BMD_PUBLIC CreateDeckLinkIteratorInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434885"></a>

## CreateDeckLinkDiscoveryInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 125 · prototype

```
IDeckLinkDiscovery * BMD_PUBLIC CreateDeckLinkDiscoveryInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434886"></a>

## CreateDeckLinkAPIInformationInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 126 · prototype

```
IDeckLinkAPIInformation * BMD_PUBLIC CreateDeckLinkAPIInformationInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434887"></a>

## CreateOpenGLScreenPreviewHelper_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 127 · prototype

```
IDeckLinkGLScreenPreviewHelper * BMD_PUBLIC CreateOpenGLScreenPreviewHelper_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434888"></a>

## CreateCocoaScreenPreview_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 128 · prototype

```
IDeckLinkCocoaScreenPreviewCallback * BMD_PUBLIC CreateCocoaScreenPreview_v10_11(void * parentView)
```

Реализация для этой записи пока не установлена.

<a id="sym-434889"></a>

## CreateVideoConversionInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 129 · prototype

```
IDeckLinkVideoConversion * BMD_PUBLIC CreateVideoConversionInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434890"></a>

## CreateVideoFrameAncillaryPacketsInstance_v10_11

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v10_11.h, строка 130 · prototype

```
IDeckLinkVideoFrameAncillaryPackets * BMD_PUBLIC CreateVideoFrameAncillaryPacketsInstance_v10_11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-434891"></a>

## IDeckLinkVideoFrameMetadataExtensions_v11_5::GetInt

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v11_5.h, строка 104 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions_v11_5::GetInt(BMDDeckLinkFrameMetadataID_v11_5 metadataID,int64_t * value)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434892"></a>

## IDeckLinkVideoFrameMetadataExtensions_v11_5::GetFloat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v11_5.h, строка 105 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions_v11_5::GetFloat(BMDDeckLinkFrameMetadataID_v11_5 metadataID,double * value)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434893"></a>

## IDeckLinkVideoFrameMetadataExtensions_v11_5::GetFlag

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v11_5.h, строка 106 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions_v11_5::GetFlag(BMDDeckLinkFrameMetadataID_v11_5 metadataID,bool * value)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434894"></a>

## IDeckLinkVideoFrameMetadataExtensions_v11_5::GetString

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v11_5.h, строка 107 · prototype

```
HRESULT IDeckLinkVideoFrameMetadataExtensions_v11_5::GetString(BMDDeckLinkFrameMetadataID_v11_5 metadataID,CFStringRef * value)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434895"></a>

## IDeckLinkVideoFrameMetadataExtensions_v11_5::~IDeckLinkVideoFrameMetadataExtensions_v11_5

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v11_5.h, строка 110 · function

```
IDeckLinkVideoFrameMetadataExtensions_v11_5::~IDeckLinkVideoFrameMetadataExtensions_v11_5()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-434896"></a>

## IDeckLinkDisplayModeIterator_v7_1::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 86 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkDisplayModeIterator_v7_1::Next(IDeckLinkDisplayMode_v7_1 ** deckLinkDisplayMode)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434897"></a>

## IDeckLinkDisplayMode_v7_1::GetName

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 93 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkDisplayMode_v7_1::GetName(CFStringRef * name)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434898"></a>

## IDeckLinkDisplayMode_v7_1::GetDisplayMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 94 · prototype

```
BMDDisplayMode STDMETHODCALLTYPE IDeckLinkDisplayMode_v7_1::GetDisplayMode()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434899"></a>

## IDeckLinkDisplayMode_v7_1::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 95 · prototype

```
long STDMETHODCALLTYPE IDeckLinkDisplayMode_v7_1::GetWidth()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434900"></a>

## IDeckLinkDisplayMode_v7_1::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 96 · prototype

```
long STDMETHODCALLTYPE IDeckLinkDisplayMode_v7_1::GetHeight()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434901"></a>

## IDeckLinkDisplayMode_v7_1::GetFrameRate

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 97 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkDisplayMode_v7_1::GetFrameRate(BMDTimeValue * frameDuration,BMDTimeScale * timeScale)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434902"></a>

## IDeckLinkVideoOutputCallback_v7_1::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 103 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkVideoOutputCallback_v7_1::ScheduledFrameCompleted(IDeckLinkVideoFrame_v7_1 * completedFrame,BMDOutputFrameCompletionResult result)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434903"></a>

## IDeckLinkInputCallback_v7_1::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 109 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInputCallback_v7_1::VideoInputFrameArrived(IDeckLinkVideoInputFrame_v7_1 * videoFrame,IDeckLinkAudioInputPacket_v7_1 * audioPacket)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434904"></a>

## IDeckLinkOutput_v7_1::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 117 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434905"></a>

## IDeckLinkOutput_v7_1::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 118 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_1 ** iterator)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434906"></a>

## IDeckLinkOutput_v7_1::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 122 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::EnableVideoOutput(BMDDisplayMode displayMode)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434907"></a>

## IDeckLinkOutput_v7_1::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 123 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::DisableVideoOutput()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434908"></a>

## IDeckLinkOutput_v7_1::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 125 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434909"></a>

## IDeckLinkOutput_v7_1::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 126 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkVideoFrame_v7_1 ** outFrame)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434910"></a>

## IDeckLinkOutput_v7_1::CreateVideoFrameFromBuffer

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 127 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::CreateVideoFrameFromBuffer(void * buffer,int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkVideoFrame_v7_1 ** outFrame)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434911"></a>

## IDeckLinkOutput_v7_1::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 129 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::DisplayVideoFrameSync(IDeckLinkVideoFrame_v7_1 * theFrame)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434912"></a>

## IDeckLinkOutput_v7_1::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 130 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::ScheduleVideoFrame(IDeckLinkVideoFrame_v7_1 * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434913"></a>

## IDeckLinkOutput_v7_1::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 131 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback_v7_1 * theCallback)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434914"></a>

## IDeckLinkOutput_v7_1::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 135 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434915"></a>

## IDeckLinkOutput_v7_1::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 136 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::DisableAudioOutput()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434916"></a>

## IDeckLinkOutput_v7_1::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 138 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434917"></a>

## IDeckLinkOutput_v7_1::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 140 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::BeginAudioPreroll()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434918"></a>

## IDeckLinkOutput_v7_1::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 141 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::EndAudioPreroll()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434919"></a>

## IDeckLinkOutput_v7_1::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 142 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434920"></a>

## IDeckLinkOutput_v7_1::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 144 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleCount)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434921"></a>

## IDeckLinkOutput_v7_1::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 145 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::FlushBufferedAudioSamples()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434922"></a>

## IDeckLinkOutput_v7_1::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 147 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434923"></a>

## IDeckLinkOutput_v7_1::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 151 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434924"></a>

## IDeckLinkOutput_v7_1::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 152 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434925"></a>

## IDeckLinkOutput_v7_1::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 153 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkOutput_v7_1::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * elapsedTimeSinceSchedulerBegan)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434926"></a>

## IDeckLinkInput_v7_1::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 160 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434927"></a>

## IDeckLinkInput_v7_1::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 161 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_1 ** iterator)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434928"></a>

## IDeckLinkInput_v7_1::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 164 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434929"></a>

## IDeckLinkInput_v7_1::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 165 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::DisableVideoInput()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434930"></a>

## IDeckLinkInput_v7_1::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 168 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434931"></a>

## IDeckLinkInput_v7_1::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 169 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::DisableAudioInput()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434932"></a>

## IDeckLinkInput_v7_1::ReadAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 170 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::ReadAudioSamples(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesRead,BMDTimeValue * audioPacketTime,BMDTimeScale timeScale)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434933"></a>

## IDeckLinkInput_v7_1::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 171 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleCount)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434934"></a>

## IDeckLinkInput_v7_1::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 174 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::StartStreams()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434935"></a>

## IDeckLinkInput_v7_1::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 175 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::StopStreams()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434936"></a>

## IDeckLinkInput_v7_1::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 176 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::PauseStreams()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434937"></a>

## IDeckLinkInput_v7_1::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 177 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkInput_v7_1::SetCallback(IDeckLinkInputCallback_v7_1 * theCallback)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434938"></a>

## IDeckLinkVideoFrame_v7_1::GetWidth

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 184 · prototype

```
long STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetWidth()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434939"></a>

## IDeckLinkVideoFrame_v7_1::GetHeight

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 185 · prototype

```
long STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetHeight()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434940"></a>

## IDeckLinkVideoFrame_v7_1::GetRowBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 186 · prototype

```
long STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetRowBytes()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434941"></a>

## IDeckLinkVideoFrame_v7_1::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 187 · prototype

```
BMDPixelFormat STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetPixelFormat()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434942"></a>

## IDeckLinkVideoFrame_v7_1::GetFlags

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 188 · prototype

```
BMDFrameFlags STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetFlags()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434943"></a>

## IDeckLinkVideoFrame_v7_1::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 189 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkVideoFrame_v7_1::GetBytes(void ** buffer)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434944"></a>

## IDeckLinkVideoInputFrame_v7_1::GetFrameTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 196 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkVideoInputFrame_v7_1::GetFrameTime(BMDTimeValue * frameTime,BMDTimeValue * frameDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434945"></a>

## IDeckLinkAudioInputPacket_v7_1::GetSampleCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 203 · prototype

```
long STDMETHODCALLTYPE IDeckLinkAudioInputPacket_v7_1::GetSampleCount()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434946"></a>

## IDeckLinkAudioInputPacket_v7_1::GetBytes

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 204 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkAudioInputPacket_v7_1::GetBytes(void ** buffer)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434947"></a>

## IDeckLinkAudioInputPacket_v7_1::GetAudioPacketTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_1.h, строка 206 · prototype

```
HRESULT STDMETHODCALLTYPE IDeckLinkAudioInputPacket_v7_1::GetAudioPacketTime(BMDTimeValue * packetTime,BMDTimeScale timeScale)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434948"></a>

## IDeckLinkOutput_v7_3::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 72 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434949"></a>

## IDeckLinkOutput_v7_3::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 73 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434950"></a>

## IDeckLinkOutput_v7_3::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 75 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434951"></a>

## IDeckLinkOutput_v7_3::EnableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 79 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EnableVideoOutput(BMDDisplayMode displayMode,BMDVideoOutputFlags flags)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434952"></a>

## IDeckLinkOutput_v7_3::DisableVideoOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 80 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisableVideoOutput(void)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434953"></a>

## IDeckLinkOutput_v7_3::SetVideoOutputFrameMemoryAllocator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 82 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetVideoOutputFrameMemoryAllocator(IDeckLinkMemoryAllocator * theAllocator)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434954"></a>

## IDeckLinkOutput_v7_3::CreateVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 83 · prototype

```
HRESULT IDeckLinkOutput_v7_3::CreateVideoFrame(int32_t width,int32_t height,int32_t rowBytes,BMDPixelFormat pixelFormat,BMDFrameFlags flags,IDeckLinkMutableVideoFrame_v7_6 ** outFrame)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434955"></a>

## IDeckLinkOutput_v7_3::CreateAncillaryData

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 84 · prototype

```
HRESULT IDeckLinkOutput_v7_3::CreateAncillaryData(BMDPixelFormat pixelFormat,IDeckLinkVideoFrameAncillary ** outBuffer)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434956"></a>

## IDeckLinkOutput_v7_3::DisplayVideoFrameSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 86 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisplayVideoFrameSync(IDeckLinkVideoFrame_v7_6 * theFrame)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434957"></a>

## IDeckLinkOutput_v7_3::ScheduleVideoFrame

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 87 · prototype

```
HRESULT IDeckLinkOutput_v7_3::ScheduleVideoFrame(IDeckLinkVideoFrame_v7_6 * theFrame,BMDTimeValue displayTime,BMDTimeValue displayDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434958"></a>

## IDeckLinkOutput_v7_3::SetScheduledFrameCompletionCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 88 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetScheduledFrameCompletionCallback(IDeckLinkVideoOutputCallback * theCallback)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434959"></a>

## IDeckLinkOutput_v7_3::GetBufferedVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 89 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetBufferedVideoFrameCount(uint32_t * bufferedFrameCount)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434960"></a>

## IDeckLinkOutput_v7_3::EnableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 93 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EnableAudioOutput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount,BMDAudioOutputStreamType streamType)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434961"></a>

## IDeckLinkOutput_v7_3::DisableAudioOutput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 94 · prototype

```
HRESULT IDeckLinkOutput_v7_3::DisableAudioOutput(void)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434962"></a>

## IDeckLinkOutput_v7_3::WriteAudioSamplesSync

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 96 · prototype

```
HRESULT IDeckLinkOutput_v7_3::WriteAudioSamplesSync(void * buffer,uint32_t sampleFrameCount,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434963"></a>

## IDeckLinkOutput_v7_3::BeginAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 98 · prototype

```
HRESULT IDeckLinkOutput_v7_3::BeginAudioPreroll(void)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434964"></a>

## IDeckLinkOutput_v7_3::EndAudioPreroll

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 99 · prototype

```
HRESULT IDeckLinkOutput_v7_3::EndAudioPreroll(void)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434965"></a>

## IDeckLinkOutput_v7_3::ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 100 · prototype

```
HRESULT IDeckLinkOutput_v7_3::ScheduleAudioSamples(void * buffer,uint32_t sampleFrameCount,BMDTimeValue streamTime,BMDTimeScale timeScale,uint32_t * sampleFramesWritten)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434966"></a>

## IDeckLinkOutput_v7_3::GetBufferedAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 102 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetBufferedAudioSampleFrameCount(uint32_t * bufferedSampleFrameCount)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434967"></a>

## IDeckLinkOutput_v7_3::FlushBufferedAudioSamples

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 103 · prototype

```
HRESULT IDeckLinkOutput_v7_3::FlushBufferedAudioSamples(void)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434968"></a>

## IDeckLinkOutput_v7_3::SetAudioCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 105 · prototype

```
HRESULT IDeckLinkOutput_v7_3::SetAudioCallback(IDeckLinkAudioOutputCallback * theCallback)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434969"></a>

## IDeckLinkOutput_v7_3::StartScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 109 · prototype

```
HRESULT IDeckLinkOutput_v7_3::StartScheduledPlayback(BMDTimeValue playbackStartTime,BMDTimeScale timeScale,double playbackSpeed)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434970"></a>

## IDeckLinkOutput_v7_3::StopScheduledPlayback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 110 · prototype

```
HRESULT IDeckLinkOutput_v7_3::StopScheduledPlayback(BMDTimeValue stopPlaybackAtTime,BMDTimeValue * actualStopTime,BMDTimeScale timeScale)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434971"></a>

## IDeckLinkOutput_v7_3::IsScheduledPlaybackRunning

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 111 · prototype

```
HRESULT IDeckLinkOutput_v7_3::IsScheduledPlaybackRunning(bool * active)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434972"></a>

## IDeckLinkOutput_v7_3::GetHardwareReferenceClock

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 112 · prototype

```
HRESULT IDeckLinkOutput_v7_3::GetHardwareReferenceClock(BMDTimeScale desiredTimeScale,BMDTimeValue * elapsedTimeSinceSchedulerBegan)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434973"></a>

## IDeckLinkOutput_v7_3::~IDeckLinkOutput_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 115 · function

```
IDeckLinkOutput_v7_3::~IDeckLinkOutput_v7_3()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-434974"></a>

## IDeckLinkInputCallback_v7_3::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 126 · prototype

```
HRESULT IDeckLinkInputCallback_v7_3::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode_v7_6 * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434975"></a>

## IDeckLinkInputCallback_v7_3::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 127 · prototype

```
HRESULT IDeckLinkInputCallback_v7_3::VideoInputFrameArrived(IDeckLinkVideoInputFrame_v7_3 * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434976"></a>

## IDeckLinkInputCallback_v7_3::~IDeckLinkInputCallback_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 130 · function

```
IDeckLinkInputCallback_v7_3::~IDeckLinkInputCallback_v7_3()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-434977"></a>

## IDeckLinkInput_v7_3::DoesSupportVideoMode

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 141 · prototype

```
HRESULT IDeckLinkInput_v7_3::DoesSupportVideoMode(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDDisplayModeSupport_v10_11 * result)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434978"></a>

## IDeckLinkInput_v7_3::GetDisplayModeIterator

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 142 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetDisplayModeIterator(IDeckLinkDisplayModeIterator_v7_6 ** iterator)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434979"></a>

## IDeckLinkInput_v7_3::SetScreenPreviewCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 144 · prototype

```
HRESULT IDeckLinkInput_v7_3::SetScreenPreviewCallback(IDeckLinkScreenPreviewCallback * previewCallback)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434980"></a>

## IDeckLinkInput_v7_3::EnableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 148 · prototype

```
HRESULT IDeckLinkInput_v7_3::EnableVideoInput(BMDDisplayMode displayMode,BMDPixelFormat pixelFormat,BMDVideoInputFlags flags)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434981"></a>

## IDeckLinkInput_v7_3::DisableVideoInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 149 · prototype

```
HRESULT IDeckLinkInput_v7_3::DisableVideoInput(void)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434982"></a>

## IDeckLinkInput_v7_3::GetAvailableVideoFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 150 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetAvailableVideoFrameCount(uint32_t * availableFrameCount)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434983"></a>

## IDeckLinkInput_v7_3::EnableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 154 · prototype

```
HRESULT IDeckLinkInput_v7_3::EnableAudioInput(BMDAudioSampleRate sampleRate,BMDAudioSampleType sampleType,uint32_t channelCount)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434984"></a>

## IDeckLinkInput_v7_3::DisableAudioInput

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 155 · prototype

```
HRESULT IDeckLinkInput_v7_3::DisableAudioInput(void)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434985"></a>

## IDeckLinkInput_v7_3::GetAvailableAudioSampleFrameCount

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 156 · prototype

```
HRESULT IDeckLinkInput_v7_3::GetAvailableAudioSampleFrameCount(uint32_t * availableSampleFrameCount)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434986"></a>

## IDeckLinkInput_v7_3::StartStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 160 · prototype

```
HRESULT IDeckLinkInput_v7_3::StartStreams(void)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434987"></a>

## IDeckLinkInput_v7_3::StopStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 161 · prototype

```
HRESULT IDeckLinkInput_v7_3::StopStreams(void)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434988"></a>

## IDeckLinkInput_v7_3::PauseStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 162 · prototype

```
HRESULT IDeckLinkInput_v7_3::PauseStreams(void)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434989"></a>

## IDeckLinkInput_v7_3::FlushStreams

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 163 · prototype

```
HRESULT IDeckLinkInput_v7_3::FlushStreams(void)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434990"></a>

## IDeckLinkInput_v7_3::SetCallback

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 164 · prototype

```
HRESULT IDeckLinkInput_v7_3::SetCallback(IDeckLinkInputCallback_v7_3 * theCallback)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434991"></a>

## IDeckLinkInput_v7_3::~IDeckLinkInput_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 167 · function

```
IDeckLinkInput_v7_3::~IDeckLinkInput_v7_3()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-434992"></a>

## IDeckLinkVideoInputFrame_v7_3::GetStreamTime

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 177 · prototype

```
HRESULT IDeckLinkVideoInputFrame_v7_3::GetStreamTime(BMDTimeValue * frameTime,BMDTimeValue * frameDuration,BMDTimeScale timeScale)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434993"></a>

## IDeckLinkVideoInputFrame_v7_3::~IDeckLinkVideoInputFrame_v7_3

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_3.h, строка 180 · function

```
IDeckLinkVideoInputFrame_v7_3::~IDeckLinkVideoInputFrame_v7_3()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-434994"></a>

## IDeckLinkVideoOutputCallback_v7_6::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 106 · prototype

```
HRESULT IDeckLinkVideoOutputCallback_v7_6::ScheduledFrameCompleted(IDeckLinkVideoFrame_v7_6 * completedFrame,BMDOutputFrameCompletionResult result)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434995"></a>

## IDeckLinkVideoOutputCallback_v7_6::ScheduledPlaybackHasStopped

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 107 · prototype

```
HRESULT IDeckLinkVideoOutputCallback_v7_6::ScheduledPlaybackHasStopped(void)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434996"></a>

## IDeckLinkVideoOutputCallback_v7_6::~IDeckLinkVideoOutputCallback_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 110 · function

```
IDeckLinkVideoOutputCallback_v7_6::~IDeckLinkVideoOutputCallback_v7_6()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-434997"></a>

## IDeckLinkInputCallback_v7_6::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 119 · prototype

```
HRESULT IDeckLinkInputCallback_v7_6::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents notificationEvents,IDeckLinkDisplayMode_v7_6 * newDisplayMode,BMDDetectedVideoInputFormatFlags detectedSignalFlags)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434998"></a>

## IDeckLinkInputCallback_v7_6::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 120 · prototype

```
HRESULT IDeckLinkInputCallback_v7_6::VideoInputFrameArrived(IDeckLinkVideoInputFrame_v7_6 * videoFrame,IDeckLinkAudioInputPacket * audioPacket)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-434999"></a>

## IDeckLinkInputCallback_v7_6::~IDeckLinkInputCallback_v7_6

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 123 · function

```
IDeckLinkInputCallback_v7_6::~IDeckLinkInputCallback_v7_6()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-435000"></a>

## IDeckLinkDisplayModeIterator_v7_6::Next

Plugins/Media/BlackmagicMedia/Source/ThirdParty/BlackmagicLib/Include/Mac/DeckLinkAPI_v7_6.h, строка 132 · prototype

```
HRESULT IDeckLinkDisplayModeIterator_v7_6::Next(IDeckLinkDisplayMode_v7_6 ** deckLinkDisplayMode)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

