# Записи 1178001–1179000

[По модулям](README.md) · [Предыдущий том](symbols-1178.md) · [Следующий том](symbols-1180.md)

<a id="sym-1178001"></a>

## RtAudio::isStreamRunning

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 586 · prototype

```
bool RtAudio::isStreamRunning(void) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178056)

Комментарий исходника

```
! Returns true if the stream is running and false if it is stopped or not open.
```

<a id="sym-1178002"></a>

## RtAudio::getStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 592 · prototype

```
double RtAudio::getStreamTime(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178059)

Комментарий исходника

```
!
If a stream is not open, an RtAudioError (type = INVALID_USE) will be thrown.
```

<a id="sym-1178003"></a>

## RtAudio::setStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 598 · prototype

```
void RtAudio::setStreamTime(double time)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178060)

Комментарий исходника

```
!
If a stream is not open, an RtAudioError (type = INVALID_USE) will be thrown.
```

<a id="sym-1178004"></a>

## RtAudio::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 609 · prototype

```
long RtAudio::getStreamLatency(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178057)

Комментарий исходника

```
!
The stream latency refers to delay in audio input and/or output
caused by internal buffering by the audio system and/or hardware.
For duplex streams, the returned value will represent the sum of
the input and output latencies.  If a stream is not open, an
RtAudioError (type = INVALID_USE) will be thrown.  If the API does not
report latency, the return value will be zero.
```

<a id="sym-1178005"></a>

## RtAudio::getStreamSampleRate

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 617 · prototype

```
unsigned int RtAudio::getStreamSampleRate(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178058)

Комментарий исходника

```
!
On some systems, the sample rate used may be slightly different
than that specified in the stream parameters.  If a stream is not
open, an RtAudioError (type = INVALID_USE) will be thrown.
```

<a id="sym-1178006"></a>

## RtAudio::showWarnings

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 620 · prototype

```
void RtAudio::showWarnings(bool value=true)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178061)

Комментарий исходника

```
! Specify whether warning messages should be printed to stderr.
```

<a id="sym-1178007"></a>

## RtAudio::openRtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 624 · prototype

```
void RtAudio::openRtApi(RtAudio::Api api)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177821)

<a id="sym-1178008"></a>

## CallbackInfo::CallbackInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 670 · function

```
CallbackInfo::CallbackInfo()
```

AST · строки 670–671

```
671 Инициализирует — :object(0), callback(0), userData(0), errorCallback(0), apiInfo(0), isRunning(false), doRealtime(false), priority(0)
671 Пустое тело функции.
```

<a id="sym-1178009"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 695 · function

```
S24::S24()
```

AST · строки 695–695

```
695 Пустое тело функции.
```

<a id="sym-1178010"></a>

## S24::operator =

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 697 · function

```
S24 & S24::operator =(const int & i)
```

Границы Ctags · строки 697–702

```
698 Записывает в c3[0] значение (i & 0x000000ff)
699 Записывает в c3[1] значение (i & 0x0000ff00) >> 8
700 Записывает в c3[2] значение (i & 0x00ff0000) >> 16
701 Возвращает *this
```

<a id="sym-1178011"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 704 · function

```
S24::S24(const S24 & v)
```

AST · строки 704–704

```
704 Записывает в *this значение v
```

<a id="sym-1178012"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 705 · function

```
S24::S24(const double & d)
```

AST · строки 705–705

```
705 Записывает в *this значение (int) d
```

<a id="sym-1178013"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 706 · function

```
S24::S24(const float & f)
```

AST · строки 706–706

```
706 Записывает в *this значение (int) f
```

<a id="sym-1178014"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 707 · function

```
S24::S24(const signed short & s)
```

AST · строки 707–707

```
707 Записывает в *this значение (int) s
```

<a id="sym-1178015"></a>

## S24::S24

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 708 · function

```
S24::S24(const char & c)
```

AST · строки 708–708

```
708 Записывает в *this значение (int) c
```

<a id="sym-1178016"></a>

## S24::asInt

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 710 · function

```
int S24::asInt()
```

AST · строки 710–714

```
711 Объявляет — int i = c3[0] | (c3[1] << 8) | (c3[2] << 16);
712 Если (i & 0x800000)
712   Обновляет i операцией |= с ~0xffffff
713 Возвращает i
```

<a id="sym-1178017"></a>

## RtApi::RtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 728 · prototype

```
RtApi::RtApi()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177825)

<a id="sym-1178018"></a>

## RtApi::~RtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 729 · prototype

```
RtApi::~RtApi()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177826)

<a id="sym-1178019"></a>

## RtApi::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 730 · prototype

```
RtAudio::Api RtApi::getCurrentApi(void)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178020"></a>

## RtApi::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 731 · prototype

```
unsigned int RtApi::getDeviceCount(void)
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178021"></a>

## RtApi::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 732 · prototype

```
RtAudio::DeviceInfo RtApi::getDeviceInfo(unsigned int device)
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178022"></a>

## RtApi::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 733 · prototype

```
unsigned int RtApi::getDefaultInputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177828)

<a id="sym-1178023"></a>

## RtApi::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 734 · prototype

```
unsigned int RtApi::getDefaultOutputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177829)

<a id="sym-1178024"></a>

## RtApi::openStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 735 · prototype

```
void RtApi::openStream(RtAudio::StreamParameters * outputParameters,RtAudio::StreamParameters * inputParameters,RtAudioFormat format,unsigned int sampleRate,unsigned int * bufferFrames,RtAudioCallback callback,void * userData,RtAudio::StreamOptions * options,RtAudioErrorCallback errorCallback)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177827)

<a id="sym-1178025"></a>

## RtApi::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 741 · prototype

```
void RtApi::closeStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177830)

<a id="sym-1178026"></a>

## RtApi::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 742 · prototype

```
void RtApi::startStream(void)
```

Явное объявление · строки 742–742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178027"></a>

## RtApi::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 743 · prototype

```
void RtApi::stopStream(void)
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178028"></a>

## RtApi::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 744 · prototype

```
void RtApi::abortStream(void)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178029"></a>

## RtApi::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 745 · prototype

```
long RtApi::getStreamLatency(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177833)

<a id="sym-1178030"></a>

## RtApi::getStreamSampleRate

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 746 · prototype

```
unsigned int RtApi::getStreamSampleRate(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177836)

<a id="sym-1178031"></a>

## RtApi::getStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 747 · prototype

```
double RtApi::getStreamTime(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177834)

<a id="sym-1178032"></a>

## RtApi::setStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 748 · prototype

```
void RtApi::setStreamTime(double time)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177835)

<a id="sym-1178033"></a>

## RtApi::isStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 749 · function

```
bool RtApi::isStreamOpen(void) const
```

Результат определяет оператор != для левого операнда stream_.state и правого операнда STREAM_CLOSED.

AST · строки 749–749

```
749 Возвращает stream_.state != STREAM_CLOSED
```

<a id="sym-1178034"></a>

## RtApi::isStreamRunning

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 750 · function

```
bool RtApi::isStreamRunning(void) const
```

Результат определяет оператор == для левого операнда stream_.state и правого операнда STREAM_RUNNING.

AST · строки 750–750

```
750 Возвращает stream_.state == STREAM_RUNNING
```

<a id="sym-1178035"></a>

## RtApi::showWarnings

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 751 · function

```
void RtApi::showWarnings(bool value)
```

Выполняет присваивание showWarnings_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 751–751

```
751 Записывает в showWarnings_ значение value
```

<a id="sym-1178036"></a>

## RtApi::RtApiStream::RtApiStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 814 · function

```
RtApi::RtApiStream::RtApiStream()
```

AST · строки 814–815

```
815 Инициализирует — :apiHandle(0), deviceBuffer(0)
815 Записывает в device[0] значение 11111
815 Записывает в device[1] значение 11111
```

<a id="sym-1178037"></a>

## RtApi::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 837 · prototype

```
bool RtApi::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177831)

Комментарий исходника

```
!
Protected, api-specific method that attempts to open a device
with the given parameters.  This function MUST be implemented by
all subclasses.  If an error is encountered during the probe, a
"warning" message is reported and FAILURE is returned. A
successful probe is indicated by a return value of SUCCESS.
```

<a id="sym-1178038"></a>

## RtApi::tickStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 843 · prototype

```
void RtApi::tickStreamTime(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177832)

Комментарий исходника

```
! A protected function used to increment the stream time.
```

<a id="sym-1178039"></a>

## RtApi::clearStreamInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 846 · prototype

```
void RtApi::clearStreamInfo()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177974)

Комментарий исходника

```
! Protected common method to clear an RtApiStream structure.
```

<a id="sym-1178040"></a>

## RtApi::verifyStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 852 · prototype

```
void RtApi::verifyStream(void)
```

Комментарий исходника

```
!
Protected common method that throws an RtAudioError (type =
INVALID_USE) if a stream is not open.
```

<a id="sym-1178041"></a>

## RtApi::error

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 855 · prototype

```
void RtApi::error(RtAudioError::Type type)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177972)

Комментарий исходника

```
! Protected common error method to allow global control over error handling.
```

<a id="sym-1178042"></a>

## RtApi::convertBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 861 · prototype

```
void RtApi::convertBuffer(char * outBuffer,char * inBuffer,ConvertInfo & info)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177977)

Комментарий исходника

```
!
Protected method used to perform format, channel number, and/or interleaving
conversions between the user and device buffers.
```

<a id="sym-1178043"></a>

## RtApi::byteSwapBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 864 · prototype

```
void RtApi::byteSwapBuffer(char * buffer,unsigned int samples,RtAudioFormat format)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177978)

Комментарий исходника

```
! Protected common method used to perform byte-swapping on buffers.
```

<a id="sym-1178044"></a>

## RtApi::formatBytes

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 867 · prototype

```
unsigned int RtApi::formatBytes(RtAudioFormat format)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177975)

Комментарий исходника

```
! Protected common method that returns the number of bytes for a given format.
```

<a id="sym-1178045"></a>

## RtApi::setConvertInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 870 · prototype

```
void RtApi::setConvertInfo(StreamMode mode,unsigned int firstChannel)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177976)

Комментарий исходника

```
! Protected common method that sets up the parameters for buffer conversion.
```

<a id="sym-1178046"></a>

## RtAudio::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 879 · function

```
RtAudio::Api RtAudio::getCurrentApi(void)
```

Возвращает результат rtapi_->getCurrentApi без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает rtapi_->getCurrentApi()
```

<a id="sym-1178047"></a>

## RtAudio::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 880 · function

```
unsigned int RtAudio::getDeviceCount(void)
```

Возвращает результат rtapi_->getDeviceCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–880

```
880 Возвращает rtapi_->getDeviceCount()
```

<a id="sym-1178048"></a>

## RtAudio::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 881 · function

```
RtAudio::DeviceInfo RtAudio::getDeviceInfo(unsigned int device)
```

Возвращает результат rtapi_->getDeviceInfo с аргументами  device . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает rtapi_->getDeviceInfo( device )
```

<a id="sym-1178049"></a>

## RtAudio::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 882 · function

```
unsigned int RtAudio::getDefaultInputDevice(void)
```

Возвращает результат rtapi_->getDefaultInputDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает rtapi_->getDefaultInputDevice()
```

<a id="sym-1178050"></a>

## RtAudio::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 883 · function

```
unsigned int RtAudio::getDefaultOutputDevice(void)
```

Возвращает результат rtapi_->getDefaultOutputDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает rtapi_->getDefaultOutputDevice()
```

<a id="sym-1178051"></a>

## RtAudio::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 884 · function

```
void RtAudio::closeStream(void)
```

Возвращает результат rtapi_->closeStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–884

```
884 Возвращает rtapi_->closeStream()
```

<a id="sym-1178052"></a>

## RtAudio::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 885 · function

```
void RtAudio::startStream(void)
```

Возвращает результат rtapi_->startStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает rtapi_->startStream()
```

<a id="sym-1178053"></a>

## RtAudio::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 886 · function

```
void RtAudio::stopStream(void)
```

Возвращает результат rtapi_->stopStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–886

```
886 Возвращает rtapi_->stopStream()
```

<a id="sym-1178054"></a>

## RtAudio::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 887 · function

```
void RtAudio::abortStream(void)
```

Возвращает результат rtapi_->abortStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–887

```
887 Возвращает rtapi_->abortStream()
```

<a id="sym-1178055"></a>

## RtAudio::isStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 888 · function

```
bool RtAudio::isStreamOpen(void) const
```

Возвращает результат rtapi_->isStreamOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает rtapi_->isStreamOpen()
```

<a id="sym-1178056"></a>

## RtAudio::isStreamRunning

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 889 · function

```
bool RtAudio::isStreamRunning(void) const
```

Возвращает результат rtapi_->isStreamRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–889

```
889 Возвращает rtapi_->isStreamRunning()
```

<a id="sym-1178057"></a>

## RtAudio::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 890 · function

```
long RtAudio::getStreamLatency(void)
```

Возвращает результат rtapi_->getStreamLatency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает rtapi_->getStreamLatency()
```

<a id="sym-1178058"></a>

## RtAudio::getStreamSampleRate

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 891 · function

```
unsigned int RtAudio::getStreamSampleRate(void)
```

Возвращает результат rtapi_->getStreamSampleRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает rtapi_->getStreamSampleRate()
```

<a id="sym-1178059"></a>

## RtAudio::getStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 892 · function

```
double RtAudio::getStreamTime(void)
```

Возвращает результат rtapi_->getStreamTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–892

```
892 Возвращает rtapi_->getStreamTime()
```

<a id="sym-1178060"></a>

## RtAudio::setStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 893 · function

```
void RtAudio::setStreamTime(double time)
```

Возвращает результат rtapi_->setStreamTime с аргументами  time . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–893

```
893 Возвращает rtapi_->setStreamTime( time )
```

<a id="sym-1178061"></a>

## RtAudio::showWarnings

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 894 · function

```
void RtAudio::showWarnings(bool value)
```

Передаёт управление rtapi_->showWarnings с аргументами  value . Сам вызов записан как отдельная инструкция.

AST · строки 894–894

```
894 Вызывает rtapi_->showWarnings( value )
```

<a id="sym-1178062"></a>

## RtApiCore::RtApiCore

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 906 · prototype

```
RtApiCore::RtApiCore()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177838)

<a id="sym-1178063"></a>

## RtApiCore::~RtApiCore

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 907 · prototype

```
RtApiCore::~RtApiCore()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177839)

<a id="sym-1178064"></a>

## RtApiCore::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 908 · function

```
RtAudio::Api RtApiCore::getCurrentApi(void)
```

AST · строки 908–908

```
908 Возвращает RtAudio::MACOSX_CORE
```

<a id="sym-1178065"></a>

## RtApiCore::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 909 · prototype

```
unsigned int RtApiCore::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177840)

<a id="sym-1178066"></a>

## RtApiCore::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 910 · prototype

```
RtAudio::DeviceInfo RtApiCore::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177843)

<a id="sym-1178067"></a>

## RtApiCore::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 911 · prototype

```
unsigned int RtApiCore::getDefaultOutputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177842)

<a id="sym-1178068"></a>

## RtApiCore::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 912 · prototype

```
unsigned int RtApiCore::getDefaultInputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177841)

<a id="sym-1178069"></a>

## RtApiCore::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 913 · prototype

```
void RtApiCore::closeStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177848)

<a id="sym-1178070"></a>

## RtApiCore::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 914 · prototype

```
void RtApiCore::startStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177849)

<a id="sym-1178071"></a>

## RtApiCore::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 915 · prototype

```
void RtApiCore::stopStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177850)

<a id="sym-1178072"></a>

## RtApiCore::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 916 · prototype

```
void RtApiCore::abortStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177851)

<a id="sym-1178073"></a>

## RtApiCore::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 917 · prototype

```
long RtApiCore::getStreamLatency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178074"></a>

## RtApiCore::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 923 · prototype

```
bool RtApiCore::callbackEvent(AudioDeviceID deviceId,const AudioBufferList * inBufferList,const AudioBufferList * outBufferList)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177853)

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178075"></a>

## RtApiCore::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 929 · prototype

```
bool RtApiCore::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177847)

<a id="sym-1178076"></a>

## RtApiCore::getErrorCode

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 933 · prototype

```
const char * RtApiCore::getErrorCode(OSStatus code)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177854)

<a id="sym-1178077"></a>

## RtApiJack::RtApiJack

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 944 · prototype

```
RtApiJack::RtApiJack()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177857)

<a id="sym-1178078"></a>

## RtApiJack::~RtApiJack

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 945 · prototype

```
RtApiJack::~RtApiJack()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177858)

<a id="sym-1178079"></a>

## RtApiJack::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 946 · function

```
RtAudio::Api RtApiJack::getCurrentApi(void)
```

AST · строки 946–946

```
946 Возвращает RtAudio::UNIX_JACK
```

<a id="sym-1178080"></a>

## RtApiJack::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 947 · prototype

```
unsigned int RtApiJack::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177859)

<a id="sym-1178081"></a>

## RtApiJack::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 948 · prototype

```
RtAudio::DeviceInfo RtApiJack::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177860)

<a id="sym-1178082"></a>

## RtApiJack::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 949 · prototype

```
void RtApiJack::closeStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177866)

<a id="sym-1178083"></a>

## RtApiJack::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 950 · prototype

```
void RtApiJack::startStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177867)

<a id="sym-1178084"></a>

## RtApiJack::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 951 · prototype

```
void RtApiJack::stopStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177868)

<a id="sym-1178085"></a>

## RtApiJack::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 952 · prototype

```
void RtApiJack::abortStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177869)

<a id="sym-1178086"></a>

## RtApiJack::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 953 · prototype

```
long RtApiJack::getStreamLatency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178087"></a>

## RtApiJack::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 959 · prototype

```
bool RtApiJack::callbackEvent(unsigned long nframes)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177871)

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178088"></a>

## RtApiJack::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 963 · prototype

```
bool RtApiJack::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177865)

<a id="sym-1178089"></a>

## RtApiAsio::RtApiAsio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 979 · prototype

```
RtApiAsio::RtApiAsio()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177876)

<a id="sym-1178090"></a>

## RtApiAsio::~RtApiAsio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 980 · prototype

```
RtApiAsio::~RtApiAsio()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177877)

<a id="sym-1178091"></a>

## RtApiAsio::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 981 · function

```
RtAudio::Api RtApiAsio::getCurrentApi(void)
```

AST · строки 981–981

```
981 Возвращает RtAudio::WINDOWS_ASIO
```

<a id="sym-1178092"></a>

## RtApiAsio::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 982 · prototype

```
unsigned int RtApiAsio::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177878)

<a id="sym-1178093"></a>

## RtApiAsio::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 983 · prototype

```
RtAudio::DeviceInfo RtApiAsio::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177879)

<a id="sym-1178094"></a>

## RtApiAsio::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 984 · prototype

```
void RtApiAsio::closeStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2773](symbols-1178.md#sym-1177877)

<a id="sym-1178095"></a>

## RtApiAsio::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 985 · prototype

```
void RtApiAsio::startStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178096"></a>

## RtApiAsio::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 986 · prototype

```
void RtApiAsio::stopStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3418](symbols-1178.md#sym-1177886)

<a id="sym-1178097"></a>

## RtApiAsio::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 987 · prototype

```
void RtApiAsio::abortStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178098"></a>

## RtApiAsio::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 988 · prototype

```
long RtApiAsio::getStreamLatency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178099"></a>

## RtApiAsio::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 994 · prototype

```
bool RtApiAsio::callbackEvent(long bufferIndex)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177888)

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178100"></a>

## RtApiAsio::saveDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 999 · prototype

```
void RtApiAsio::saveDeviceInfo(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177881)

<a id="sym-1178101"></a>

## RtApiAsio::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1001 · prototype

```
bool RtApiAsio::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177882)

<a id="sym-1178102"></a>

## RtApiDs::RtApiDs

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1015 · prototype

```
RtApiDs::RtApiDs()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177919)

<a id="sym-1178103"></a>

## RtApiDs::~RtApiDs

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1016 · prototype

```
RtApiDs::~RtApiDs()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177920)

<a id="sym-1178104"></a>

## RtApiDs::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1017 · function

```
RtAudio::Api RtApiDs::getCurrentApi(void)
```

AST · строки 1017–1017

```
1017 Возвращает RtAudio::WINDOWS_DS
```

<a id="sym-1178105"></a>

## RtApiDs::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1018 · prototype

```
unsigned int RtApiDs::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177923)

<a id="sym-1178106"></a>

## RtApiDs::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1019 · prototype

```
unsigned int RtApiDs::getDefaultOutputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177921)

<a id="sym-1178107"></a>

## RtApiDs::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1020 · prototype

```
unsigned int RtApiDs::getDefaultInputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177922)

<a id="sym-1178108"></a>

## RtApiDs::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1021 · prototype

```
RtAudio::DeviceInfo RtApiDs::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177924)

<a id="sym-1178109"></a>

## RtApiDs::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1022 · prototype

```
void RtApiDs::closeStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5262](symbols-1178.md#sym-1177920)

<a id="sym-1178110"></a>

## RtApiDs::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1023 · prototype

```
void RtApiDs::startStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178111"></a>

## RtApiDs::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1024 · prototype

```
void RtApiDs::stopStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6231](symbols-1178.md#sym-1177929) · [строка 6260](symbols-1178.md#sym-1177930)

<a id="sym-1178112"></a>

## RtApiDs::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1025 · prototype

```
void RtApiDs::abortStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6283](symbols-1178.md#sym-1177930)

<a id="sym-1178113"></a>

## RtApiDs::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1026 · prototype

```
long RtApiDs::getStreamLatency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178114"></a>

## RtApiDs::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1032 · prototype

```
void RtApiDs::callbackEvent(void)
```

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178115"></a>

## RtApiDs::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1040 · prototype

```
bool RtApiDs::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177925)

<a id="sym-1178116"></a>

## RtApiWasapi::RtApiWasapi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1055 · prototype

```
RtApiWasapi::RtApiWasapi()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177898)

<a id="sym-1178117"></a>

## RtApiWasapi::~RtApiWasapi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1056 · prototype

```
RtApiWasapi::~RtApiWasapi()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177899)

<a id="sym-1178118"></a>

## RtApiWasapi::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1058 · function

```
RtAudio::Api RtApiWasapi::getCurrentApi(void)
```

AST · строки 1058–1058

```
1058 Возвращает RtAudio::WINDOWS_WASAPI
```

<a id="sym-1178119"></a>

## RtApiWasapi::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1059 · prototype

```
unsigned int RtApiWasapi::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177900)

<a id="sym-1178120"></a>

## RtApiWasapi::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1060 · prototype

```
RtAudio::DeviceInfo RtApiWasapi::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177901)

<a id="sym-1178121"></a>

## RtApiWasapi::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1061 · prototype

```
unsigned int RtApiWasapi::getDefaultOutputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177902)

<a id="sym-1178122"></a>

## RtApiWasapi::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1062 · prototype

```
unsigned int RtApiWasapi::getDefaultInputDevice(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177903)

<a id="sym-1178123"></a>

## RtApiWasapi::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1063 · prototype

```
void RtApiWasapi::closeStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177904)

<a id="sym-1178124"></a>

## RtApiWasapi::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1064 · prototype

```
void RtApiWasapi::startStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177905)

<a id="sym-1178125"></a>

## RtApiWasapi::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1065 · prototype

```
void RtApiWasapi::stopStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177906)

<a id="sym-1178126"></a>

## RtApiWasapi::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1066 · prototype

```
void RtApiWasapi::abortStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177907)

<a id="sym-1178127"></a>

## RtApiWasapi::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1072 · prototype

```
bool RtApiWasapi::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177908)

<a id="sym-1178128"></a>

## RtApiWasapi::runWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1077 · prototype

```
DWORD WINAPI RtApiWasapi::runWasapiThread(void * wasapiPtr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177909)

<a id="sym-1178129"></a>

## RtApiWasapi::stopWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1078 · prototype

```
DWORD WINAPI RtApiWasapi::stopWasapiThread(void * wasapiPtr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177910)

<a id="sym-1178130"></a>

## RtApiWasapi::abortWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1079 · prototype

```
DWORD WINAPI RtApiWasapi::abortWasapiThread(void * wasapiPtr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177911)

<a id="sym-1178131"></a>

## RtApiWasapi::wasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1080 · prototype

```
void RtApiWasapi::wasapiThread()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177912)

<a id="sym-1178132"></a>

## RtApiAlsa::RtApiAlsa

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1091 · prototype

```
RtApiAlsa::RtApiAlsa()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177936)

<a id="sym-1178133"></a>

## RtApiAlsa::~RtApiAlsa

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1092 · prototype

```
RtApiAlsa::~RtApiAlsa()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177937)

<a id="sym-1178134"></a>

## RtApiAlsa::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1093 · function

```
RtAudio::Api RtApiAlsa::getCurrentApi()
```

AST · строки 1093–1093

```
1093 Возвращает RtAudio::LINUX_ALSA
```

<a id="sym-1178135"></a>

## RtApiAlsa::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1094 · prototype

```
unsigned int RtApiAlsa::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177938)

<a id="sym-1178136"></a>

## RtApiAlsa::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1095 · prototype

```
RtAudio::DeviceInfo RtApiAlsa::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177939)

<a id="sym-1178137"></a>

## RtApiAlsa::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1096 · prototype

```
void RtApiAlsa::closeStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6834](symbols-1178.md#sym-1177937)

<a id="sym-1178138"></a>

## RtApiAlsa::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1097 · prototype

```
void RtApiAlsa::startStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178139"></a>

## RtApiAlsa::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1098 · prototype

```
void RtApiAlsa::stopStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 8064](symbols-1178.md#sym-1177946)

<a id="sym-1178140"></a>

## RtApiAlsa::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1099 · prototype

```
void RtApiAlsa::abortStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7916](symbols-1178.md#sym-1177946)

<a id="sym-1178141"></a>

## RtApiAlsa::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1105 · prototype

```
void RtApiAlsa::callbackEvent(void)
```

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178142"></a>

## RtApiAlsa::saveDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1110 · prototype

```
void RtApiAlsa::saveDeviceInfo(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177940)

<a id="sym-1178143"></a>

## RtApiAlsa::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1111 · prototype

```
bool RtApiAlsa::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177941)

<a id="sym-1178144"></a>

## RtApiPulse::~RtApiPulse

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1124 · prototype

```
RtApiPulse::~RtApiPulse()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177949)

<a id="sym-1178145"></a>

## RtApiPulse::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1125 · function

```
RtAudio::Api RtApiPulse::getCurrentApi()
```

AST · строки 1125–1125

```
1125 Возвращает RtAudio::LINUX_PULSE
```

<a id="sym-1178146"></a>

## RtApiPulse::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1126 · prototype

```
unsigned int RtApiPulse::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177950)

<a id="sym-1178147"></a>

## RtApiPulse::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1127 · prototype

```
RtAudio::DeviceInfo RtApiPulse::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177951)

<a id="sym-1178148"></a>

## RtApiPulse::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1128 · prototype

```
void RtApiPulse::closeStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177953)

<a id="sym-1178149"></a>

## RtApiPulse::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1129 · prototype

```
void RtApiPulse::startStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177955)

<a id="sym-1178150"></a>

## RtApiPulse::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1130 · prototype

```
void RtApiPulse::stopStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177956)

<a id="sym-1178151"></a>

## RtApiPulse::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1131 · prototype

```
void RtApiPulse::abortStream(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177957)

<a id="sym-1178152"></a>

## RtApiPulse::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1137 · prototype

```
void RtApiPulse::callbackEvent(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177954)

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178153"></a>

## RtApiPulse::saveDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1142 · prototype

```
void RtApiPulse::saveDeviceInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178154"></a>

## RtApiPulse::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1143 · prototype

```
bool RtApiPulse::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177958)

<a id="sym-1178155"></a>

## RtApiOss::RtApiOss

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1157 · prototype

```
RtApiOss::RtApiOss()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177961)

<a id="sym-1178156"></a>

## RtApiOss::~RtApiOss

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1158 · prototype

```
RtApiOss::~RtApiOss()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177962)

<a id="sym-1178157"></a>

## RtApiOss::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1159 · function

```
RtAudio::Api RtApiOss::getCurrentApi()
```

AST · строки 1159–1159

```
1159 Возвращает RtAudio::LINUX_OSS
```

<a id="sym-1178158"></a>

## RtApiOss::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1160 · prototype

```
unsigned int RtApiOss::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177963)

<a id="sym-1178159"></a>

## RtApiOss::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1161 · prototype

```
RtAudio::DeviceInfo RtApiOss::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177964)

<a id="sym-1178160"></a>

## RtApiOss::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1162 · prototype

```
void RtApiOss::closeStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 8611](symbols-1178.md#sym-1177962)

<a id="sym-1178161"></a>

## RtApiOss::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1163 · prototype

```
void RtApiOss::startStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178162"></a>

## RtApiOss::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1164 · prototype

```
void RtApiOss::stopStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 9506](symbols-1178.md#sym-1177970)

<a id="sym-1178163"></a>

## RtApiOss::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1165 · prototype

```
void RtApiOss::abortStream(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 9412](symbols-1178.md#sym-1177970)

<a id="sym-1178164"></a>

## RtApiOss::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1171 · prototype

```
void RtApiOss::callbackEvent(void)
```

Комментарий исходника

```
This function is intended for internal use only.  It must be
public because it is called by the internal callback handler,
which is not a member of RtAudio.  External use of this function
will most likely produce highly undesireable results!
```

<a id="sym-1178165"></a>

## RtApiOss::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1175 · prototype

```
bool RtApiOss::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177965)

<a id="sym-1178166"></a>

## RtApiDummy::RtApiDummy

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1189 · function

```
RtApiDummy::RtApiDummy()
```

AST · строки 1189–1189

```
1189 Записывает в errorText_ значение "RtApiDummy: This class provides no functionality."
1189 Вызывает error( RtAudioError::WARNING )
```

<a id="sym-1178167"></a>

## RtApiDummy::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1190 · function

```
RtAudio::Api RtApiDummy::getCurrentApi(void)
```

AST · строки 1190–1190

```
1190 Возвращает RtAudio::RTAUDIO_DUMMY
```

<a id="sym-1178168"></a>

## RtApiDummy::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1191 · function

```
unsigned int RtApiDummy::getDeviceCount(void)
```

AST · строки 1191–1191

```
1191 Возвращает 0
```

<a id="sym-1178169"></a>

## RtApiDummy::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1192 · function

```
RtAudio::DeviceInfo RtApiDummy::getDeviceInfo(unsigned int)
```

AST · строки 1192–1192

```
1192 Объявляет — RtAudio::DeviceInfo info;
1192 Возвращает info
```

<a id="sym-1178170"></a>

## RtApiDummy::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1193 · function

```
void RtApiDummy::closeStream(void)
```

AST · строки 1193–1193

```
1193 Пустое тело функции.
```

<a id="sym-1178171"></a>

## RtApiDummy::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1194 · function

```
void RtApiDummy::startStream(void)
```

AST · строки 1194–1194

```
1194 Пустое тело функции.
```

<a id="sym-1178172"></a>

## RtApiDummy::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1195 · function

```
void RtApiDummy::stopStream(void)
```

AST · строки 1195–1195

```
1195 Пустое тело функции.
```

<a id="sym-1178173"></a>

## RtApiDummy::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1196 · function

```
void RtApiDummy::abortStream(void)
```

AST · строки 1196–1196

```
1196 Пустое тело функции.
```

<a id="sym-1178174"></a>

## RtApiDummy::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 1200 · function

```
bool RtApiDummy::probeDeviceOpen(unsigned int,StreamMode,unsigned int,unsigned int,unsigned int,RtAudioFormat,unsigned int *,RtAudio::StreamOptions *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1200–1203

```
1203 Возвращает false
```

<a id="sym-1178175"></a>

## Audio::FRtAudioInputWrapper::FRtAudioInputWrapper

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 19 · function

```
Audio::FRtAudioInputWrapper::FRtAudioInputWrapper()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 19–22

```
20 Инициализирует — : Impl(MakePimpl<RtAudio>())
21 Пустое тело функции.
```

<a id="sym-1178176"></a>

## Audio::FRtAudioInputWrapper::GetDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 25 · function

```
uint32 Audio::FRtAudioInputWrapper::GetDefaultInputDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 25–43

```
27 Объявляет — static const TCHAR* Action = TEXT("get default input device");
28 Защищённый блок — try
30   Возвращает Impl->getDefaultInputDevice()
32   Обработчик исключения — catch (const std::exception& e)
34     Объявляет — FString Message(e.what());
35     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
37   Обработчик исключения — catch (...)
39     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
42 Возвращает InvalidDeviceID
```

<a id="sym-1178177"></a>

## Audio::FRtAudioInputWrapper::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 46 · function

```
FRtAudioInputWrapper::FDeviceInfo Audio::FRtAudioInputWrapper::GetDeviceInfo(uint32 InDeviceID)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 46–64

```
48 Объявляет — static const TCHAR* Action = TEXT("get device info");
49 Защищённый блок — try
51   Объявляет — RtAudio::DeviceInfo RtInfo = Impl->getDeviceInfo(InDeviceID);
52   Возвращает FDeviceInfo {static_cast<float>(RtInfo.preferredSampleRate), RtInfo.inputChannels}
54   Обработчик исключения — catch (const std::exception& e)
56     Объявляет — FString Message(e.what());
57     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
59   Обработчик исключения — catch (...)
61     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
63 Возвращает FDeviceInfo{}
```

<a id="sym-1178178"></a>

## Audio::FRtAudioInputWrapper::OpenStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::FRtAudioInputWrapper::OpenStream(const FStreamParameters & InStreamParams,float InDesiredSampleRate,uint32 * InOutDesiredBufferNumFrames,FAudioCallback Callback,void * InUserData)
```

AST · строки 69–94

```
71 Объявляет — static const TCHAR* Action = TEXT("open RtAudio stream");
72 Защищённый блок — try
74   Объявляет — RtAudio::StreamParameters RtStreamParams;
75   Записывает в RtStreamParams.deviceId значение InStreamParams.DeviceID
76   Записывает в RtStreamParams.nChannels значение InStreamParams.NumChannels
77   Записывает в RtStreamParams.firstChannel значение 0
79   Вызывает Impl->openStream(nullptr, &RtStreamParams, RTAUDIO_SINT16, InDesiredSampleRate, InOutDesiredBufferNumFrames, Callback, InUserData)
81   Обработчик исключения — catch (const std::exception& e)
83     Объявляет — FString Message(e.what());
84     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
85     Возвращает false
87   Обработчик исключения — catch (...)
89     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
90     Возвращает false
93 Возвращает true
```

<a id="sym-1178179"></a>

## Audio::FRtAudioInputWrapper::StartStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 98 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Audio::FRtAudioInputWrapper::StartStream()
```

AST · строки 98–114

```
100 Объявляет — static const TCHAR* Action = TEXT("start RtAudio stream");
101 Защищённый блок — try
103   Вызывает Impl->startStream()
105   Обработчик исключения — catch (const std::exception& e)
107     Объявляет — FString Message(e.what());
108     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
110   Обработчик исключения — catch (...)
112     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
```

<a id="sym-1178180"></a>

## Audio::FRtAudioInputWrapper::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 117 · function

```
bool Audio::FRtAudioInputWrapper::IsStreamOpen()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 117–135

```
119 Объявляет — static const TCHAR* Action = TEXT("check if RtAudio stream is open");
120 Защищённый блок — try
122   Возвращает Impl->isStreamOpen()
124   Обработчик исключения — catch (const std::exception& e)
126     Объявляет — FString Message(e.what());
127     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
129   Обработчик исключения — catch (...)
131     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
134 Возвращает false
```

<a id="sym-1178181"></a>

## Audio::FRtAudioInputWrapper::AbortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 138 · function

```
void Audio::FRtAudioInputWrapper::AbortStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 138–154

```
140 Объявляет — static const TCHAR* Action = TEXT("abort RtAudio stream");
141 Защищённый блок — try
143   Вызывает Impl->abortStream()
145   Обработчик исключения — catch (const std::exception& e)
147     Объявляет — FString Message(e.what());
148     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
150   Обработчик исключения — catch (...)
152     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
```

<a id="sym-1178182"></a>

## Audio::FRtAudioInputWrapper::StopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 157 · function

```
void Audio::FRtAudioInputWrapper::StopStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 157–173

```
159 Объявляет — static const TCHAR* Action = TEXT("stop RtAudio stream");
160 Защищённый блок — try
162   Вызывает Impl->stopStream()
164   Обработчик исключения — catch (const std::exception& e)
166     Объявляет — FString Message(e.what());
167     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
169   Обработчик исключения — catch (...)
171     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
```

<a id="sym-1178183"></a>

## Audio::FRtAudioInputWrapper::CloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 176 · function

```
void Audio::FRtAudioInputWrapper::CloseStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC
```

AST · строки 176–192

```
178 Объявляет — static const TCHAR* Action = TEXT("close RtAudio stream");
179 Защищённый блок — try
181   Вызывает Impl->closeStream()
183   Обработчик исключения — catch (const std::exception& e)
185     Объявляет — FString Message(e.what());
186     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
188   Обработчик исключения — catch (...)
190     Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
```

<a id="sym-1178184"></a>

## Audio::FRtAudioInputWrapper::FRtAudioInputWrapper

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 199 · function

```
Audio::FRtAudioInputWrapper::FRtAudioInputWrapper()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

Передаёт управление UE_LOGF с аргументами LogAudioCaptureCore, Error, "RtAudio is not supported on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает UE_LOGF(LogAudioCaptureCore, Error, "RtAudio is not supported on this platform")
```

<a id="sym-1178185"></a>

## Audio::FRtAudioInputWrapper::GetDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 205 · function

```
uint32 Audio::FRtAudioInputWrapper::GetDefaultInputDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

AST · строки 205–208

```
207 Возвращает InvalidDeviceID
```

<a id="sym-1178186"></a>

## Audio::FRtAudioInputWrapper::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 211 · function

```
FRtAudioInputWrapper::FDeviceInfo Audio::FRtAudioInputWrapper::GetDeviceInfo(uint32 InDeviceID)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

AST · строки 211–214

```
213 Возвращает FDeviceInfo{}
```

<a id="sym-1178187"></a>

## Audio::FRtAudioInputWrapper::OpenStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 217 · function

```
bool Audio::FRtAudioInputWrapper::OpenStream(const FStreamParameters & InStreamParams,float InDesiredSampleRate,uint32 * InOutDesiredBufferNumFrames,FAudioCallback Callback,void * InUserData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–220

```
219 Возвращает false
```

<a id="sym-1178188"></a>

## Audio::FRtAudioInputWrapper::StartStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 223 · function

```
void Audio::FRtAudioInputWrapper::StartStream()
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-1178189"></a>

## Audio::FRtAudioInputWrapper::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 228 · function

```
bool Audio::FRtAudioInputWrapper::IsStreamOpen()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–231

```
230 Возвращает false
```

<a id="sym-1178190"></a>

## Audio::FRtAudioInputWrapper::AbortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 234 · function

```
void Audio::FRtAudioInputWrapper::AbortStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-1178191"></a>

## Audio::FRtAudioInputWrapper::StopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 239 · function

```
void Audio::FRtAudioInputWrapper::StopStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-1178192"></a>

## Audio::FRtAudioInputWrapper::CloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudioWrapper.cpp, строка 244 · function

```
void Audio::FRtAudioInputWrapper::CloseStream()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MICROSOFT || PLATFORM_MAC → #else
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-1178193"></a>

## Audio::FRtAudioInputWrapper::FRtAudioInputWrapper

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 35 · prototype

```
Audio::FRtAudioInputWrapper::FRtAudioInputWrapper()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178175) · [вариант 2](symbols-1179.md#sym-1178184)

<a id="sym-1178194"></a>

## Audio::FRtAudioInputWrapper::GetDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 38 · prototype

```
uint32 Audio::FRtAudioInputWrapper::GetDefaultInputDevice()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178176) · [вариант 2](symbols-1179.md#sym-1178185)

Комментарий исходника

```
Returns ID of default input device
```

<a id="sym-1178195"></a>

## Audio::FRtAudioInputWrapper::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 41 · prototype

```
FDeviceInfo Audio::FRtAudioInputWrapper::GetDeviceInfo(uint32 InDeviceID)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178177) · [вариант 2](symbols-1179.md#sym-1178186)

Комментарий исходника

```
Returns info about device.
```

<a id="sym-1178196"></a>

## Audio::FRtAudioInputWrapper::OpenStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 44 · prototype

```
bool Audio::FRtAudioInputWrapper::OpenStream(const FStreamParameters & InStreamParams,float InDesiredSampleRate,uint32 * InOutDesiredBufferNumFrames,FAudioCallback Callback,void * InUserData)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178187)

Комментарий исходника

```
Opens an audio stream. Returns true on success, false on error.
```

<a id="sym-1178197"></a>

## Audio::FRtAudioInputWrapper::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 47 · prototype

```
bool Audio::FRtAudioInputWrapper::IsStreamOpen()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178180) · [вариант 2](symbols-1179.md#sym-1178189)

Комментарий исходника

```
Returns true if the stream is open.
```

<a id="sym-1178198"></a>

## Audio::FRtAudioInputWrapper::StartStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 50 · prototype

```
void Audio::FRtAudioInputWrapper::StartStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178188)

Комментарий исходника

```
Starts an open stream
```

<a id="sym-1178199"></a>

## Audio::FRtAudioInputWrapper::AbortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 53 · prototype

```
void Audio::FRtAudioInputWrapper::AbortStream()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178181) · [вариант 2](symbols-1179.md#sym-1178190)

Комментарий исходника

```
Stops stream, discarding any remaining samples
```

<a id="sym-1178200"></a>

## Audio::FRtAudioInputWrapper::StopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 56 · prototype

```
void Audio::FRtAudioInputWrapper::StopStream()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178182) · [вариант 2](symbols-1179.md#sym-1178191)

Комментарий исходника

```
Stops stream, allowing any remaining samples to be played.
```

<a id="sym-1178201"></a>

## Audio::FRtAudioInputWrapper::CloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Public/RtAudioWrapper.h, строка 59 · prototype

```
void Audio::FRtAudioInputWrapper::CloseStream()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1179.md#sym-1178183) · [вариант 2](symbols-1179.md#sym-1178192)

Комментарий исходника

```
Close stream and free associated memory.
```

<a id="sym-1178202"></a>

## Audio::FAudioCaptureAudioUnitStream::FAudioCaptureAudioUnitStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 12 · function

```
Audio::FAudioCaptureAudioUnitStream::FAudioCaptureAudioUnitStream()
```

Границы Ctags · строки 12–19

```
18 Пустое тело функции.
```

<a id="sym-1178203"></a>

## RecordingCallback

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 21 · function

```
OSStatus RecordingCallback(void * inRefCon,AudioUnitRenderActionFlags * ioActionFlags,const AudioTimeStamp * inTimeStamp,UInt32 inBusNumber,UInt32 inNumberFrames,AudioBufferList * ioData)
```

AST · строки 21–30

```
28 Объявляет — Audio::FAudioCaptureAudioUnitStream* AudioCapture = (Audio::FAudioCaptureAudioUnitStream*)inRefCon;
29 Возвращает AudioCapture->OnCaptureCallback(ioActionFlags, inTimeStamp, inBusNumber, inNumberFrames, ioData)
```

<a id="sym-1178204"></a>

## Audio::FAudioCaptureAudioUnitStream::OnCaptureCallback

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 32 · function

```
OSStatus Audio::FAudioCaptureAudioUnitStream::OnCaptureCallback(AudioUnitRenderActionFlags * ioActionFlags,const AudioTimeStamp * inTimeStamp,UInt32 inBusNumber,UInt32 inNumberFrames,AudioBufferList * ioData)
```

Границы Ctags · строки 32–60

```
34 Объявляет — OSStatus status = noErr;
36 Объявляет — const int NeededBufferSize = inNumberFrames * NumChannels * sizeof(float);
37 Если (CaptureBuffer.Num() == 0 || BufferSize < NeededBufferSize)
39   Записывает в BufferSize значение NeededBufferSize
40   Вызывает AllocateBuffer(BufferSize)
43 Объявляет — AudioBufferList* BufferList = (AudioBufferList*) CaptureBuffer.GetData();
44 Цикл — for (int i=0; i < BufferList->mNumberBuffers; ++i)
45   Записывает в BufferList->mBuffers[i].mDataByteSize значение (UInt32) BufferSize
48 Записывает в status значение AudioUnitRender(IOUnit, ioActionFlags, inTimeStamp, inBusNumber, inNumberFrames, BufferList)
54 Вызывает check(status == noErr)
56 Объявляет — void* InBuffer = (void*)BufferList->mBuffers[0].mData;
57 Вызывает OnAudioCapture(InBuffer, inNumberFrames, 0.0, false)
59 Возвращает noErr
```

<a id="sym-1178205"></a>

## Audio::FAudioCaptureAudioUnitStream::AllocateBuffer

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 62 · function

```
void Audio::FAudioCaptureAudioUnitStream::AllocateBuffer(int SizeInBytes)
```

Границы Ctags · строки 62–80

```
64 Объявляет — size_t NeedBytes = sizeof(AudioBufferList) + NumChannels * (sizeof(AudioBuffer) + SizeInBytes);
66 Вызывает CaptureBuffer.SetNum(NeedBytes)
68 Объявляет — AudioBufferList* list = (AudioBufferList*) CaptureBuffer.GetData();
69 Объявляет — uint8* data = CaptureBuffer.GetData() + sizeof(AudioBufferList) + sizeof(AudioBuffer);
71 Записывает в list->mNumberBuffers значение NumChannels
72 Цикл — for(int i=0; i < NumChannels; i++)
74   Записывает в list->mBuffers[i].mNumberChannels значение 1
75   Записывает в list->mBuffers[i].mDataByteSize значение (UInt32) SizeInBytes
76   Записывает в list->mBuffers[i].mData значение data
78   Обновляет data операцией += с (SizeInBytes + sizeof(AudioBuffer))
```

<a id="sym-1178206"></a>

## Audio::FAudioCaptureAudioUnitStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 82 · function

```
bool Audio::FAudioCaptureAudioUnitStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

Границы Ctags · строки 82–110

```
84 Выбор ветви — switch (DeviceIndex)
86   Ветка Audio::DefaultDeviceIndex
87   Ветка kRemoteIODeviceIndex
89     Записывает в OutInfo.DeviceName значение FString("Remote IO Audio Component")
90     Записывает в OutInfo.DeviceId значение OutInfo.DeviceName
91     Записывает в OutInfo.InputChannels значение 1
92     Записывает в OutInfo.PreferredSampleRate значение 48000
93     Записывает в OutInfo.bSupportsHardwareAEC значение false
94     Возвращает true
96   Ветка kVoiceProcessingIODeviceIndex
98     Записывает в OutInfo.DeviceName значение FString("VoiceProcesing IO Audio Component")
99     Записывает в OutInfo.DeviceId значение OutInfo.DeviceName
100     Записывает в OutInfo.InputChannels значение 1
101     Записывает в OutInfo.PreferredSampleRate значение 48000
102     Записывает в OutInfo.bSupportsHardwareAEC значение true
103     Возвращает true
105   Ветка default
107     Возвращает false
```

<a id="sym-1178207"></a>

## Audio::FAudioCaptureAudioUnitStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 112 · function

```
bool Audio::FAudioCaptureAudioUnitStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

Границы Ctags с фрагментами · строки 112–234

```
114 Выбор ветви — switch (InParams.DeviceIndex)
116   Ветка Audio::DefaultDeviceIndex
117   Ветка kRemoteIODeviceIndex
119     Записывает в bIsHardwareVoiceProcessingSupported значение false
120     Вызывает UE_CLOGF(InParams.bUseHardwareAEC, LogAudioCaptureCore, Warning, "Hardware support is only available for VoiceProcessing IO Audio Component (DeviceIndex = %d)", kVoiceProcessingIODeviceIndex)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка kVoiceProcessingIODeviceIndex
125     Записывает в bIsHardwareVoiceProcessingSupported значение true
126     Выходит из ближайшего цикла или switch — break;
128   Ветка default
130     Возвращает false
134 Записывает в NumChannels значение 1
135 Записывает в SampleRate значение 48000
136 Записывает в OnCapture значение MoveTemp(InOnCapture)
138 Объявляет — OSStatus Status = noErr;
142 Объявляет — AudioComponentDescription desc;
143 Записывает в desc.componentType значение kAudioUnitType_Output
144 Записывает в desc.componentSubType значение bIsHardwareVoiceProcessingSupported ? kAudioUnitSubType_VoiceProcessingIO : kAudioUnitSubType_RemoteIO
145 Записывает в desc.componentManufacturer значение kAudioUnitManufacturer_Apple
146 Записывает в desc.componentFlags значение 0
147 Записывает в desc.componentFlagsMask значение 0
150 Объявляет — NSString* Mode = [[AVAudioSession sharedInstance] mode]; NSString* Category = [[AVAudioSession sharedInstance] category];
152 Объявляет — AVAudioSessionCategoryOptions Options = [[AVAudioSession sharedInstance] categoryOptions];
154 Объявляет — AudioComponent InputComponent = AudioComponentFindNext(NULL, &desc);
156 Записывает в Status значение AudioComponentInstanceNew(InputComponent, &IOUnit)
157 Вызывает check(Status == noErr)
160 Объявляет — uint32 EnableIO = 1;
161 Записывает в Status значение AudioUnitSetProperty(IOUnit, kAudioOutputUnitProperty_EnableIO, kAudioUnitScope_Input, kInputBus, &EnableIO, sizeof(EnableIO))
167 Вызывает check(Status == noErr)
170 Записывает в EnableIO значение 0
171 Записывает в Status значение AudioUnitSetProperty(IOUnit, kAudioOutputUnitProperty_EnableIO, kAudioUnitScope_Output, kOutputBus, &EnableIO, sizeof(EnableIO))
177 Вызывает check(Status == noErr)
179 Объявляет — AudioStreamBasicDescription StreamDescription = {0};
180 Объявляет — const UInt32 BytesPerSample = sizeof(Float32);
182 Записывает в StreamDescription.mSampleRate значение SampleRate
183 Записывает в StreamDescription.mFormatID значение kAudioFormatLinearPCM
184 Записывает в StreamDescription.mFormatFlags значение kAudioFormatFlagsNativeFloatPacked
185 Записывает в StreamDescription.mChannelsPerFrame значение NumChannels
186 Записывает в StreamDescription.mBitsPerChannel значение 8 * BytesPerSample
187 Записывает в StreamDescription.mBytesPerFrame значение BytesPerSample * StreamDescription.mChannelsPerFrame
188 Записывает в StreamDescription.mFramesPerPacket значение 1
189 Записывает в StreamDescription.mBytesPerPacket значение StreamDescription.mFramesPerPacket * StreamDescription.mBytesPerFrame
192 Записывает в Status значение AudioUnitSetProperty(IOUnit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output, kInputBus, &StreamDescription, sizeof(StreamDescription))
198 Вызывает check(Status == noErr)
201 Объявляет — AURenderCallbackStruct CallbackInfo;
202 Записывает в CallbackInfo.inputProc значение RecordingCallback
203 Записывает в CallbackInfo.inputProcRefCon значение this
204 Записывает в Status значение AudioUnitSetProperty(IOUnit, kAudioOutputUnitProperty_SetInputCallback, kAudioUnitScope_Global, kInputBus, &CallbackInfo, sizeof(CallbackInfo))
210 Вызывает check(Status == noErr)
213 Если (bIsHardwareVoiceProcessingSupported)
215   Вызывает SetHardwareFeatureEnabled(Audio::EHardwareInputFeature::EchoCancellation, InParams.bUseHardwareAEC)
216   Вызывает SetHardwareFeatureEnabled(Audio::EHardwareInputFeature::AutomaticGainControl, InParams.bUseHardwareAEC)
220 Записывает в Status значение AudioUnitInitialize(IOUnit)
221 Вызывает check(Status == noErr)
223 Записывает в bIsStreamOpen значение (Status == noErr)
225 Если ([[[AVAudioSession sharedInstance] category] compare:Category] != NSOrderedSame || [[[AVAudioSession sharedInstance] mode] compare:Mode] != NSOrderedSame || [[AVAudioSession sharedInstance] categoryOptions] != Options) { NSError* ActiveError = nil; [[AVAudioSession sharedInstance] setCategory:Category mode:Mode options:Options error:&ActiveError]; } return bIsStreamOpen
233   Операция — ;
```

<a id="sym-1178208"></a>

## Audio::FAudioCaptureAudioUnitStream::CloseStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 236 · function

```
bool Audio::FAudioCaptureAudioUnitStream::CloseStream()
```

Границы Ctags · строки 236–243

```
238 Вызывает StopStream()
239 Вызывает AudioComponentInstanceDispose(IOUnit)
240 Записывает в bIsStreamOpen значение false
242 Возвращает true
```

<a id="sym-1178209"></a>

## Audio::FAudioCaptureAudioUnitStream::StartStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 245 · function

```
bool Audio::FAudioCaptureAudioUnitStream::StartStream()
```

Границы Ctags · строки 245–249

```
247 Записывает в bHasCaptureStarted значение (AudioOutputUnitStart(IOUnit) == noErr)
248 Возвращает bHasCaptureStarted
```

<a id="sym-1178210"></a>

## Audio::FAudioCaptureAudioUnitStream::StopStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 251 · function

```
bool Audio::FAudioCaptureAudioUnitStream::StopStream()
```

Границы Ctags · строки 251–255

```
253 Записывает в bHasCaptureStarted значение false
254 Возвращает (AudioOutputUnitStop(IOUnit) == noErr)
```

<a id="sym-1178211"></a>

## Audio::FAudioCaptureAudioUnitStream::AbortStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 257 · function

```
bool Audio::FAudioCaptureAudioUnitStream::AbortStream()
```

Границы Ctags · строки 257–262

```
259 Вызывает StopStream()
260 Вызывает CloseStream()
261 Возвращает true
```

<a id="sym-1178212"></a>

## Audio::FAudioCaptureAudioUnitStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 264 · function

```
bool Audio::FAudioCaptureAudioUnitStream::GetStreamTime(double & OutStreamTime)
```

Границы Ctags · строки 264–268

```
266 Записывает в OutStreamTime значение 0.0f
267 Возвращает true
```

<a id="sym-1178213"></a>

## Audio::FAudioCaptureAudioUnitStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 270 · function

```
bool Audio::FAudioCaptureAudioUnitStream::IsStreamOpen() const
```

Границы Ctags · строки 270–273

```
272 Возвращает bIsStreamOpen
```

<a id="sym-1178214"></a>

## Audio::FAudioCaptureAudioUnitStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 275 · function

```
bool Audio::FAudioCaptureAudioUnitStream::IsCapturing() const
```

Границы Ctags · строки 275–278

```
277 Возвращает bHasCaptureStarted
```

<a id="sym-1178215"></a>

## Audio::FAudioCaptureAudioUnitStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 280 · function

```
void Audio::FAudioCaptureAudioUnitStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

Передаёт управление OnCapture с аргументами InBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 280–283

```
282 Вызывает OnCapture(InBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow)
```

<a id="sym-1178216"></a>

## Audio::FAudioCaptureAudioUnitStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 285 · function

```
bool Audio::FAudioCaptureAudioUnitStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

Границы Ctags · строки 285–293

```
287 Вызывает OutDevices.Reset()
289 Вызывает GetCaptureDeviceInfo(OutDevices.AddDefaulted_GetRef(), kRemoteIODeviceIndex)
290 Вызывает GetCaptureDeviceInfo(OutDevices.AddDefaulted_GetRef(), kVoiceProcessingIODeviceIndex)
292 Возвращает true
```

<a id="sym-1178217"></a>

## Audio::FAudioCaptureAudioUnitStream::SetHardwareFeatureEnabled

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.cpp, строка 295 · function

```
void Audio::FAudioCaptureAudioUnitStream::SetHardwareFeatureEnabled(EHardwareInputFeature FeatureType,bool bEnabled)
```

Границы Ctags · строки 295–333

```
297 Если (IOUnit == nil || !bIsHardwareVoiceProcessingSupported)
299   Вызывает UE_CLOGF(!bIsHardwareVoiceProcessingSupported, LogAudioCaptureCore, Warning, "Hardware support is only available for VoiceProcessing IO Audio Component (DeviceIndex = %d)", kVoiceProcessingIODeviceIndex)
300   Завершает вызов без значения
304 Объявляет — OSStatus status = noErr;
306 Выбор ветви — switch(FeatureType)
308   Ветка Audio::EHardwareInputFeature::EchoCancellation
310     Объявляет — const UInt32 EnableParam = (bEnabled ? 0 : 1);
311     Записывает в status значение AudioUnitSetProperty(IOUnit, kAUVoiceIOProperty_BypassVoiceProcessing, kAudioUnitScope_Global, kInputBus, &EnableParam, sizeof(EnableParam) )
319     Выходит из ближайшего цикла или switch — break;
320   Ветка Audio::EHardwareInputFeature::AutomaticGainControl
322     Объявляет — const UInt32 EnableParam = (bEnabled ? 1 : 0);
323     Записывает в status значение AudioUnitSetProperty(IOUnit, kAUVoiceIOProperty_VoiceProcessingEnableAGC, kAudioUnitScope_Global, kInputBus, &EnableParam, sizeof(EnableParam) )
331     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1178218"></a>

## Audio::FAudioCaptureAudioUnitStream::FAudioCaptureAudioUnitStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 13 · prototype

```
Audio::FAudioCaptureAudioUnitStream::FAudioCaptureAudioUnitStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178202)

<a id="sym-1178219"></a>

## Audio::FAudioCaptureAudioUnitStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 15 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178206)

<a id="sym-1178220"></a>

## Audio::FAudioCaptureAudioUnitStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 16 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178207)

<a id="sym-1178221"></a>

## Audio::FAudioCaptureAudioUnitStream::CloseStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 17 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::CloseStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178208)

<a id="sym-1178222"></a>

## Audio::FAudioCaptureAudioUnitStream::StartStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 18 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::StartStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178209)

<a id="sym-1178223"></a>

## Audio::FAudioCaptureAudioUnitStream::StopStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 19 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::StopStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178210)

<a id="sym-1178224"></a>

## Audio::FAudioCaptureAudioUnitStream::AbortStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 20 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::AbortStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178211)

<a id="sym-1178225"></a>

## Audio::FAudioCaptureAudioUnitStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 21 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::GetStreamTime(double & OutStreamTime)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178212)

<a id="sym-1178226"></a>

## Audio::FAudioCaptureAudioUnitStream::GetSampleRate

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 22 · function

```
int32 Audio::FAudioCaptureAudioUnitStream::GetSampleRate() const
```

AST · строки 22–22

```
22 Возвращает SampleRate
```

<a id="sym-1178227"></a>

## Audio::FAudioCaptureAudioUnitStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 23 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178213)

<a id="sym-1178228"></a>

## Audio::FAudioCaptureAudioUnitStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 24 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::IsCapturing() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178214)

<a id="sym-1178229"></a>

## Audio::FAudioCaptureAudioUnitStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 25 · prototype

```
void Audio::FAudioCaptureAudioUnitStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178215)

<a id="sym-1178230"></a>

## Audio::FAudioCaptureAudioUnitStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 26 · prototype

```
bool Audio::FAudioCaptureAudioUnitStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178216)

<a id="sym-1178231"></a>

## Audio::FAudioCaptureAudioUnitStream::SetHardwareFeatureEnabled

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 27 · prototype

```
void Audio::FAudioCaptureAudioUnitStream::SetHardwareFeatureEnabled(EHardwareInputFeature FeatureType,bool bEnabled)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178217)

<a id="sym-1178232"></a>

## Audio::FAudioCaptureAudioUnitStream::OnCaptureCallback

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 29 · prototype

```
OSStatus Audio::FAudioCaptureAudioUnitStream::OnCaptureCallback(AudioUnitRenderActionFlags * ioActionFlags,const AudioTimeStamp * inTimeStamp,UInt32 inBusNumber,UInt32 inNumberFrames,AudioBufferList * ioData)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178204)

<a id="sym-1178233"></a>

## Audio::FAudioCaptureAudioUnitStream::AllocateBuffer

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnit.h, строка 32 · prototype

```
void Audio::FAudioCaptureAudioUnitStream::AllocateBuffer(int SizeInBytes)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178205)

<a id="sym-1178234"></a>

## Audio::FAudioCaptureAudioUnitFactory::CreateNewAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnitModule.cpp, строка 14 · function

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCaptureAudioUnitFactory::CreateNewAudioCaptureStream()
```

AST · строки 14–17

```
16 Возвращает TUniquePtr<IAudioCaptureStream>(new FAudioCaptureAudioUnitStream())
```

<a id="sym-1178235"></a>

## Audio::FAudioCaptureAudioUnitModule::StartupModule

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnitModule.cpp, строка 26 · function

```
void Audio::FAudioCaptureAudioUnitModule::StartupModule()
```

AST · строки 26–29

```
28 Вызывает IModularFeatures::Get().RegisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1178236"></a>

## Audio::FAudioCaptureAudioUnitModule::ShutdownModule

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/Private/AudioCaptureAudioUnitModule.cpp, строка 31 · function

```
void Audio::FAudioCaptureAudioUnitModule::ShutdownModule()
```

AST · строки 31–34

```
33 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1178237"></a>

## Audio::FAudioCaptureWasapiStream::FAudioCaptureWasapiStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 9 · function

```
Audio::FAudioCaptureWasapiStream::FAudioCaptureWasapiStream()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1178238"></a>

## Audio::FAudioCaptureWasapiStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 13 · function

```
bool Audio::FAudioCaptureWasapiStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

AST · строки 13–50

```
15 Объявляет — FString DeviceId;
16 Если (DeviceIndex == DefaultDeviceIndex)
18   Записывает в DeviceId значение CaptureDevice.GetDefaultInputDeviceId()
20 Иначе
22   Вызывает CaptureDevice.GetDeviceIdFromIndex(DeviceIndex, eCapture, DeviceId)
25 Если (!DeviceId.IsEmpty())
27   Объявляет — FWasapiDeviceEnumeration::FDeviceInfo DeviceInfo;
30   Если (CaptureDevice.GetDeviceInfo(DeviceId, DeviceInfo))
32     Объявляет — FCaptureDeviceInfo CaptureDeviceInfo;
33     Записывает в CaptureDeviceInfo.DeviceId значение DeviceInfo.DeviceId
34     Записывает в CaptureDeviceInfo.DeviceName значение DeviceInfo.FriendlyName
35     Записывает в CaptureDeviceInfo.InputChannels значение DeviceInfo.NumInputChannels
36     Записывает в CaptureDeviceInfo.PreferredSampleRate значение DeviceInfo.PreferredSampleRate
37     Записывает в CaptureDeviceInfo.bSupportsHardwareAEC значение false
39     Записывает в OutInfo значение MoveTemp(CaptureDeviceInfo)
41     Возвращает true
44 Иначе
46   Вызывает UE_LOGF(LogAudioCaptureCore, Display, "FAudioCaptureWasapiStream::GetCaptureDeviceInfo: no default capture device found")
49 Возвращает false
```

<a id="sym-1178239"></a>

## Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 52 · function

```
bool Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

AST · строки 52–101

```
54 Если (CaptureDevice.IsStreamOpen())
56   Вызывает CaptureDevice.StopStream()
57   Вызывает CaptureDevice.CloseStream()
60 Объявляет — FString DeviceId;
61 Если (InParams.DeviceIndex == DefaultDeviceIndex)
63   Записывает в DeviceId значение CaptureDevice.GetDefaultInputDeviceId()
65 Иначе
68   Вызывает CaptureDevice.GetDeviceIdFromIndex(InParams.DeviceIndex, eCapture, DeviceId)
71 Если (!DeviceId.IsEmpty())
73   Объявляет — FWasapiDeviceEnumeration::FDeviceInfo DeviceInfo;
74   Если (CaptureDevice.GetDeviceInfo(DeviceId, DeviceInfo))
76     Объявляет — FWasapiAudioFormat AudioFormat;
77     Если (GetAudioFormatFromCaptureParams(InParams, DeviceInfo, AudioFormat))
79       Объявляет — FWasapiOnAudioCaptureFunction OnAudioCaptureCallback = [this](void* InBuffer, uint32 InNumFrames, double InStreamPosition, bool bInDiscontinuityError) { OnAudioCapture(InBuffer, InNumFrames, InStreamPosition, bInDiscontinuityError); };
84       Если (CaptureDevice.OpenStream(DeviceId, AudioFormat, NumFramesDesired, MoveTemp(OnAudioCaptureCallback)))
86         Записывает в NumChannels значение AudioFormat.GetNumChannels()
87         Записывает в SampleRate значение AudioFormat.GetSampleRate()
88         Записывает в OnCapture значение MoveTemp(InOnCapture)
90         Возвращает true
95 Иначе
97   Вызывает UE_LOGF(LogAudioCaptureCore, Display, "FAudioCaptureWasapiStream::OpenAudioCaptureStream: no default capture device found")
100 Возвращает false
```

<a id="sym-1178240"></a>

## Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream::__anone1a188550102

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 80 · function

```
Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream::__anone1a188550102(void* InBuffer, uint32 InNumFrames, double InStreamPosition, bool bInDiscontinuityError)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает OnAudioCapture(InBuffer, InNumFrames, InStreamPosition, bInDiscontinuityError)
```

<a id="sym-1178241"></a>

## Audio::FAudioCaptureWasapiStream::CloseStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 103 · function

```
bool Audio::FAudioCaptureWasapiStream::CloseStream()
```

AST · строки 103–113

```
105 Если (CaptureDevice.IsStreamOpen())
107   Вызывает CaptureDevice.CloseStream()
109   Возвращает !CaptureDevice.IsStreamOpen()
112 Возвращает true
```

<a id="sym-1178242"></a>

## Audio::FAudioCaptureWasapiStream::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 115 · function

```
bool Audio::FAudioCaptureWasapiStream::StartStream()
```

AST · строки 115–120

```
117 Вызывает CaptureDevice.StartStream()
119 Возвращает CaptureDevice.IsCapturing()
```

<a id="sym-1178243"></a>

## Audio::FAudioCaptureWasapiStream::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 122 · function

```
bool Audio::FAudioCaptureWasapiStream::StopStream()
```

AST · строки 122–132

```
124 Если (CaptureDevice.IsStreamOpen())
126   Вызывает CaptureDevice.StopStream()
128   Возвращает !CaptureDevice.IsCapturing()
131 Возвращает true
```

<a id="sym-1178244"></a>

## Audio::FAudioCaptureWasapiStream::AbortStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 134 · function

```
bool Audio::FAudioCaptureWasapiStream::AbortStream()
```

AST · строки 134–144

```
136 Если (CaptureDevice.IsStreamOpen())
138   Вызывает CaptureDevice.AbortStream()
140   Возвращает !CaptureDevice.IsStreamOpen()
143 Возвращает true
```

<a id="sym-1178245"></a>

## Audio::FAudioCaptureWasapiStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 146 · function

```
bool Audio::FAudioCaptureWasapiStream::GetStreamTime(double & OutStreamTime)
```

AST · строки 146–150

```
148 Записывает в OutStreamTime значение CaptureDevice.GetStreamPosition()
149 Возвращает true
```

<a id="sym-1178246"></a>

## Audio::FAudioCaptureWasapiStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 152 · function

```
bool Audio::FAudioCaptureWasapiStream::IsStreamOpen() const
```

Возвращает результат CaptureDevice.IsStreamOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает CaptureDevice.IsStreamOpen()
```

<a id="sym-1178247"></a>

## Audio::FAudioCaptureWasapiStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 157 · function

```
bool Audio::FAudioCaptureWasapiStream::IsCapturing() const
```

Возвращает результат CaptureDevice.IsCapturing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает CaptureDevice.IsCapturing()
```

<a id="sym-1178248"></a>

## Audio::FAudioCaptureWasapiStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 162 · function

```
void Audio::FAudioCaptureWasapiStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

Передаёт управление OnCapture с аргументами InBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает OnCapture(InBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow)
```

<a id="sym-1178249"></a>

## Audio::FAudioCaptureWasapiStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 167 · function

```
bool Audio::FAudioCaptureWasapiStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

AST · строки 167–188

```
169 Объявляет — TArray<FWasapiDeviceEnumeration::FDeviceInfo> Devices;
170 Если (CaptureDevice.GetInputDevicesAvailable(Devices))
172   Перебор — for (const FWasapiDeviceEnumeration::FDeviceInfo& DeviceInfo : Devices)
174     Объявляет — FCaptureDeviceInfo CaptureDeviceInfo;
175     Записывает в CaptureDeviceInfo.DeviceId значение DeviceInfo.DeviceId
176     Записывает в CaptureDeviceInfo.DeviceName значение DeviceInfo.FriendlyName
177     Записывает в CaptureDeviceInfo.InputChannels значение DeviceInfo.NumInputChannels
178     Записывает в CaptureDeviceInfo.PreferredSampleRate значение DeviceInfo.PreferredSampleRate
179     Записывает в CaptureDeviceInfo.bSupportsHardwareAEC значение false
181     Вызывает OutDevices.Emplace(MoveTemp(CaptureDeviceInfo))
184   Возвращает true
187 Возвращает false
```

<a id="sym-1178250"></a>

## Audio::FAudioCaptureWasapiStream::GetAudioFormatFromCaptureParams

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.cpp, строка 190 · function

```
bool Audio::FAudioCaptureWasapiStream::GetAudioFormatFromCaptureParams(const FAudioCaptureDeviceParams & InParams,const FWasapiDeviceEnumeration::FDeviceInfo & InDeviceInfo,FWasapiAudioFormat & OutAudioFormat)
```

AST · строки 190–247

```
198 Объявляет — int32 NumChannels = InDeviceInfo.NumInputChannels;
199 Объявляет — int32 SampleRate = InParams.SampleRate;
202 Если (SampleRate == InvalidDeviceSampleRate)
204   Записывает в SampleRate значение InDeviceInfo.PreferredSampleRate
208 Объявляет — EWasapiAudioEncoding AudioEncoding;
209 Выбор ветви — switch (InParams.PCMAudioEncoding)
211   Ветка EPCMAudioEncoding::PCM_8
212     Записывает в AudioEncoding значение EWasapiAudioEncoding::PCM_8
213     Выходит из ближайшего цикла или switch — break;
215   Ветка EPCMAudioEncoding::PCM_16
216     Записывает в AudioEncoding значение EWasapiAudioEncoding::PCM_16
217     Выходит из ближайшего цикла или switch — break;
219   Ветка EPCMAudioEncoding::PCM_24
220     Записывает в AudioEncoding значение EWasapiAudioEncoding::PCM_24
221     Выходит из ближайшего цикла или switch — break;
223   Ветка EPCMAudioEncoding::PCM_24_IN_32
224     Записывает в AudioEncoding значение EWasapiAudioEncoding::PCM_24_IN_32
225     Выходит из ближайшего цикла или switch — break;
227   Ветка EPCMAudioEncoding::PCM_32
228     Записывает в AudioEncoding значение EWasapiAudioEncoding::PCM_32
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EPCMAudioEncoding::FLOATING_POINT_32
232     Записывает в AudioEncoding значение EWasapiAudioEncoding::FLOATING_POINT_32
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EPCMAudioEncoding::FLOATING_POINT_64
236     Записывает в AudioEncoding значение EWasapiAudioEncoding::FLOATING_POINT_64
237     Выходит из ближайшего цикла или switch — break;
239   Ветка EPCMAudioEncoding::UNKNOWN
240   Ветка default
241     Возвращает false
244 Записывает в OutAudioFormat значение FWasapiAudioFormat(NumChannels, SampleRate, AudioEncoding)
246 Возвращает true
```

<a id="sym-1178251"></a>

## Audio::FAudioCaptureWasapiStream::FAudioCaptureWasapiStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 19 · prototype

```
Audio::FAudioCaptureWasapiStream::FAudioCaptureWasapiStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178237)

<a id="sym-1178252"></a>

## Audio::FAudioCaptureWasapiStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 22 · prototype

```
bool Audio::FAudioCaptureWasapiStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178238)

Комментарий исходника

```
Begin IAudioCaptureStream overrides
```

<a id="sym-1178253"></a>

## Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 24 · prototype

```
bool Audio::FAudioCaptureWasapiStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178239)

<a id="sym-1178254"></a>

## Audio::FAudioCaptureWasapiStream::CloseStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 26 · prototype

```
bool Audio::FAudioCaptureWasapiStream::CloseStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178241)

<a id="sym-1178255"></a>

## Audio::FAudioCaptureWasapiStream::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 28 · prototype

```
bool Audio::FAudioCaptureWasapiStream::StartStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178242)

<a id="sym-1178256"></a>

## Audio::FAudioCaptureWasapiStream::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 30 · prototype

```
bool Audio::FAudioCaptureWasapiStream::StopStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178243)

<a id="sym-1178257"></a>

## Audio::FAudioCaptureWasapiStream::AbortStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 32 · prototype

```
bool Audio::FAudioCaptureWasapiStream::AbortStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178244)

<a id="sym-1178258"></a>

## Audio::FAudioCaptureWasapiStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 34 · prototype

```
bool Audio::FAudioCaptureWasapiStream::GetStreamTime(double & OutStreamTime)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178245)

<a id="sym-1178259"></a>

## Audio::FAudioCaptureWasapiStream::GetSampleRate

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 36 · function

```
int32 Audio::FAudioCaptureWasapiStream::GetSampleRate() const
```

AST · строки 36–36

```
36 Возвращает SampleRate
```

<a id="sym-1178260"></a>

## Audio::FAudioCaptureWasapiStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 38 · prototype

```
bool Audio::FAudioCaptureWasapiStream::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178246)

<a id="sym-1178261"></a>

## Audio::FAudioCaptureWasapiStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 40 · prototype

```
bool Audio::FAudioCaptureWasapiStream::IsCapturing() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178247)

<a id="sym-1178262"></a>

## Audio::FAudioCaptureWasapiStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 42 · prototype

```
void Audio::FAudioCaptureWasapiStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178248)

<a id="sym-1178263"></a>

## Audio::FAudioCaptureWasapiStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 44 · prototype

```
bool Audio::FAudioCaptureWasapiStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178249)

<a id="sym-1178264"></a>

## Audio::FAudioCaptureWasapiStream::GetAudioFormatFromCaptureParams

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapi.h, строка 65 · prototype

```
bool Audio::FAudioCaptureWasapiStream::GetAudioFormatFromCaptureParams(const FAudioCaptureDeviceParams & InParams,const FWasapiDeviceEnumeration::FDeviceInfo & InDeviceInfo,FWasapiAudioFormat & OutAudioFormat)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178250)

Комментарий исходника

```
GetAudioFormatFromCaptureParams - Converts FAudioCaptureDeviceParams into a corresponding FWasapiAudioFormat
utilizing InDeviceInfo for default values if needed.

@param InParams - The capture parameters supplied by the caller to be used when configuring the audio format.
@param InDeviceInfo - The audio device info which will be used as a fallback for default format values if needed.
@param OutAudioFormat - The resulting audio format to corresponding to the input parameters.
```

<a id="sym-1178265"></a>

## Audio::FAudioCaptureWasapiFactory::CreateNewAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapiModule.cpp, строка 14 · function

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCaptureWasapiFactory::CreateNewAudioCaptureStream()
```

AST · строки 14–17

```
16 Возвращает TUniquePtr<IAudioCaptureStream>(new FAudioCaptureWasapiStream())
```

<a id="sym-1178266"></a>

## Audio::FAudioCaptureWasapiModule::StartupModule

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapiModule.cpp, строка 29 · function

```
void Audio::FAudioCaptureWasapiModule::StartupModule()
```

AST · строки 29–34

```
31 Записывает в bCoInitialized значение FWindowsPlatformMisc::CoInitialize()
33 Вызывает IModularFeatures::Get().RegisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1178267"></a>

## Audio::FAudioCaptureWasapiModule::ShutdownModule

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/AudioCaptureWasapiModule.cpp, строка 36 · function

```
void Audio::FAudioCaptureWasapiModule::ShutdownModule()
```

AST · строки 36–44

```
38 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
40 Если (bCoInitialized)
42   Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-1178268"></a>

## Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 9 · function

```
Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable(TSharedPtr<FWasapiInputStream> InStream)
```

AST · строки 9–12

```
9 Инициализирует — : InputStream(InStream)
11 Пустое тело функции.
```

<a id="sym-1178269"></a>

## Audio::FWasapiCaptureRunnable::Run

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 14 · function

```
uint32 Audio::FWasapiCaptureRunnable::Run()
```

AST · строки 14–45

```
16 Записывает в bIsRunning значение true
18 Объявляет — bool bCoInitialized = FWindowsPlatformMisc::CoInitialize(ECOMModel::Multithreaded);
20 Вызывает InputStream->StartStream()
21 Цикл с условием — while (bIsRunning.load())
23   Если (!InputStream->WaitOnBuffer())
26     Операция — ++InputStreamTimeoutsDetected
29   Если (!InputStream->CaptureAudioFrames())
33     Операция — ++InputStreamDeviceErrorsDetected
37 Вызывает InputStream->StopStream()
39 Если (bCoInitialized)
41   Вызывает FWindowsPlatformMisc::CoUninitialize()
44 Возвращает 0
```

<a id="sym-1178270"></a>

## Audio::FWasapiCaptureRunnable::Stop

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 47 · function

```
void Audio::FWasapiCaptureRunnable::Stop()
```

AST · строки 47–58

```
49 Записывает в bIsRunning значение false
50 Если (InputStreamTimeoutsDetected > 0)
52   Вызывает UE_LOGF(LogAudioCaptureCore, Error, "WasapiCapture Error: InputStream->WaitOnBuffer() reported %d timeouts during capture", InputStreamTimeoutsDetected)
54 Если (InputStreamDeviceErrorsDetected > 0)
56   Вызывает UE_LOGF(LogAudioCaptureCore, Error, "WasapiCapture Error: InputStream->WaitOnBuffer() reported %d device during capture", InputStreamDeviceErrorsDetected)
```

<a id="sym-1178271"></a>

## Audio::FWasapiCaptureThread::FWasapiCaptureThread

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 60 · function

```
Audio::FWasapiCaptureThread::FWasapiCaptureThread(TSharedPtr<FWasapiInputStream> InStream)
```

AST · строки 60–63

```
60 Инициализирует — : CaptureRunnable(MakeUnique<FWasapiCaptureRunnable>(InStream))
62 Пустое тело функции.
```

<a id="sym-1178272"></a>

## Audio::FWasapiCaptureThread::Start

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 65 · function

```
bool Audio::FWasapiCaptureThread::Start()
```

AST · строки 65–71

```
67 Вызывает check(CaptureThread == nullptr)
69 Записывает в CaptureThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(CaptureRunnable.Get(), TEXT("Audio Capture Thread"), 0, TPri_TimeCritical))
70 Возвращает CaptureThread.IsValid()
```

<a id="sym-1178273"></a>

## Audio::FWasapiCaptureThread::Stop

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 73 · function

```
void Audio::FWasapiCaptureThread::Stop()
```

AST · строки 73–83

```
75 Если (CaptureThread.IsValid())
77   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Audio::FWasapiCaptureThread::Stop)
79   Объявляет — bool bShouldWait = true;
80   Вызывает CaptureThread->Kill(bShouldWait)
81   Записывает в CaptureThread значение nullptr
```

<a id="sym-1178274"></a>

## Audio::FWasapiCaptureThread::Abort

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.cpp, строка 85 · function

```
void Audio::FWasapiCaptureThread::Abort()
```

AST · строки 85–97

```
87 Если (CaptureThread.IsValid())
89   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Audio::FWasapiCaptureThread::Abort)
93   Объявляет — bool bShouldWait = true;
94   Вызывает CaptureThread->Kill(bShouldWait)
95   Записывает в CaptureThread значение nullptr
```

<a id="sym-1178275"></a>

## Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 20 · prototype

```
Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178276"></a>

## Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 21 · prototype

```
Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable(FWasapiCaptureRunnable && InOther)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178277"></a>

## Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 22 · prototype

```
Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable(const FWasapiCaptureRunnable & InOther)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178278"></a>

## Audio::FWasapiCaptureRunnable::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 24 · prototype

```
FWasapiCaptureRunnable & Audio::FWasapiCaptureRunnable::operator =(FWasapiCaptureRunnable && InOther)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178279"></a>

## Audio::FWasapiCaptureRunnable::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 25 · prototype

```
FWasapiCaptureRunnable & Audio::FWasapiCaptureRunnable::operator =(const FWasapiCaptureRunnable & InOther)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178280"></a>

## Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 32 · prototype

```
Audio::FWasapiCaptureRunnable::FWasapiCaptureRunnable(TSharedPtr<FWasapiInputStream> InStream)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178268)

Комментарий исходника

```
FWasapiCaptureRunnable - Constructor with given FWasapiInputStream.

@param InStream - The stream which will receive audio data as it is received.
```

<a id="sym-1178281"></a>

## Audio::FWasapiCaptureRunnable::~FWasapiCaptureRunnable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 35 · prototype

```
Audio::FWasapiCaptureRunnable::~FWasapiCaptureRunnable()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178282"></a>

## Audio::FWasapiCaptureRunnable::Run

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 38 · prototype

```
uint32 Audio::FWasapiCaptureRunnable::Run()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178269)

Комментарий исходника

```
Begin FRunnable overrides
```

<a id="sym-1178283"></a>

## Audio::FWasapiCaptureRunnable::Stop

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 39 · prototype

```
void Audio::FWasapiCaptureRunnable::Stop()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178270)

<a id="sym-1178284"></a>

## Audio::FWasapiCaptureThread::FWasapiCaptureThread

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 65 · prototype

```
Audio::FWasapiCaptureThread::FWasapiCaptureThread()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178285"></a>

## Audio::FWasapiCaptureThread::FWasapiCaptureThread

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 70 · prototype

```
Audio::FWasapiCaptureThread::FWasapiCaptureThread(TSharedPtr<FWasapiInputStream> InStream)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178271)

Комментарий исходника

```
FWasapiCaptureThread - Constructor which accepts FWasapiInputStream and creates FWasapiCaptureRunnable with it.
```

<a id="sym-1178286"></a>

## Audio::FWasapiCaptureThread::Start

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 77 · prototype

```
bool Audio::FWasapiCaptureThread::Start()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178272)

Комментарий исходника

```
Start - Creates the FRunnableThread object which immediately begins running the FWasapiCaptureRunnable member.

@return - Boolean indicating of the thread was succesfully created.
```

<a id="sym-1178287"></a>

## Audio::FWasapiCaptureThread::Stop

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 82 · prototype

```
void Audio::FWasapiCaptureThread::Stop()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178273)

Комментарий исходника

```
Stop - Gracefully shuts down the capture thread.
```

<a id="sym-1178288"></a>

## Audio::FWasapiCaptureThread::Abort

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiCaptureThread.h, строка 88 · prototype

```
void Audio::FWasapiCaptureThread::Abort()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178274)

Комментарий исходника

```
Abort - Performs non-graceful shutdown of capture thread which will close the underyling thread handle 
without waiting for it to finish.
```

<a id="sym-1178289"></a>

## Audio::FWasapiDeviceEnumeration::Initialize

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 23 · function

```
void Audio::FWasapiDeviceEnumeration::Initialize()
```

AST · строки 23–33

```
26 Вызывает ensure( SUCCEEDED( ::CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&DeviceEnumerator)) ) && (DeviceEnumerator != nullptr) )
32 Вызывает EnumerateDefaults()
```

<a id="sym-1178290"></a>

## Audio::FWasapiDeviceEnumeration::EnumerateDefaults

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 35 · function

```
void Audio::FWasapiDeviceEnumeration::EnumerateDefaults()
```

AST · строки 35–76

```
37 Объявляет — auto GetDefaultDeviceID = [this](EDataFlow InDataFlow, ERole InRole, FString& OutDeviceId) -> bool { // Mark default device. bool bSuccess = false; TComPtr<IMMDevice> DefaultDevice; if (SUCCEEDED(DeviceEnumerator->GetDefaultAudioEndpoint(InDataFlow, InRole, &DefaultDevice))) { LPWSTR IdString = nullptr; if (SUCCEEDED(DefaultDevice->GetId(&IdString)) && IdString) { OutDeviceId = FString(IdString); ::CoTaskMemFree(IdString); bSuccess = true; } } return bSuccess; };
56 Объявляет — FString DeviceIdName;
57 Если (GetDefaultDeviceID(eRender, eConsole, DeviceIdName))
59   Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "FWasapiDeviceEnumeration: Default Device='%ls'", *DeviceIdName)
60   Записывает в DefaultRenderId значение DeviceIdName
62 Иначе
64   Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "FWasapiDeviceEnumeration: no default render device found")
67 Если (GetDefaultDeviceID(eCapture, eConsole, DeviceIdName))
69   Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "FWasapiDeviceEnumeration: Default Device='%ls'", *DeviceIdName)
70   Записывает в DefaultCaptureId значение DeviceIdName
72 Иначе
74   Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "FWasapiDeviceEnumeration: no default capture device found")
```

<a id="sym-1178291"></a>

## Audio::FWasapiDeviceEnumeration::EnumerateDefaults::__anond01db7e60102

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 38 · function

```
bool Audio::FWasapiDeviceEnumeration::EnumerateDefaults::__anond01db7e60102(EDataFlow InDataFlow, ERole InRole, FString& OutDeviceId)
```

Лямбда AST · строки 38–53

```
37 Захват лямбды — [this]
40 Объявляет — bool bSuccess = false;
41 Объявляет — TComPtr<IMMDevice> DefaultDevice;
42 Если (SUCCEEDED(DeviceEnumerator->GetDefaultAudioEndpoint(InDataFlow, InRole, &DefaultDevice)))
44   Объявляет — LPWSTR IdString = nullptr;
45   Если (SUCCEEDED(DefaultDevice->GetId(&IdString)) && IdString)
47     Записывает в OutDeviceId значение FString(IdString)
48     Вызывает ::CoTaskMemFree(IdString)
49     Записывает в bSuccess значение true
52 Возвращает bSuccess
```

<a id="sym-1178292"></a>

## Audio::FWasapiDeviceEnumeration::GetDefaultInputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 78 · function

```
FString Audio::FWasapiDeviceEnumeration::GetDefaultInputDeviceId()
```

AST · строки 78–81

```
80 Возвращает DefaultCaptureId
```

<a id="sym-1178293"></a>

## Audio::FWasapiDeviceEnumeration::GetDefaultOutputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 83 · function

```
FString Audio::FWasapiDeviceEnumeration::GetDefaultOutputDeviceId()
```

AST · строки 83–86

```
85 Возвращает DefaultRenderId
```

<a id="sym-1178294"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 88 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceInfo(const FString & InDeviceId,FDeviceInfo & OutDeviceInfo)
```

AST · строки 88–102

```
90 Объявляет — TComPtr<IMMDevice> Device;
91 Если (GetIMMDevice(InDeviceId, Device))
93   Объявляет — FDeviceInfo DeviceInfo;
94   Если (GetDeviceProperties(Device, DeviceInfo))
96     Записывает в OutDeviceInfo значение MoveTemp(DeviceInfo)
97     Возвращает true
101 Возвращает false
```

<a id="sym-1178295"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceIdFromIndex

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 104 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceIdFromIndex(int32 InDeviceIndex,EDataFlow InDataFlow,FString & OutDeviceId)
```

AST · строки 104–128

```
106 Объявляет — TComPtr<IMMDeviceCollection> Collection;
107 Объявляет — HRESULT Result = DeviceEnumerator->EnumAudioEndpoints(InDataFlow, DEVICE_STATE_ACTIVE, &Collection);
108 Если (FAILED(Result))
110   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceCollection::EnumAudioEndpoints", Result)
111   Возвращает false
114 Объявляет — TComPtr<IMMDevice> Device;
115 Записывает в Result значение Collection->Item(InDeviceIndex, &Device)
116 Если (SUCCEEDED(Result))
118   Объявляет — LPWSTR IdString = nullptr;
119   Если (SUCCEEDED(Device->GetId(&IdString)) && IdString)
121     Записывает в OutDeviceId значение FString(IdString)
122     Вызывает ::CoTaskMemFree(IdString)
123     Возвращает true
127 Возвращает false
```

<a id="sym-1178296"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceIndexFromId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 130 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceIndexFromId(const FString & InDeviceId,int32 & OutDeviceIndex)
```

AST · строки 130–170

```
132 Записывает в OutDeviceIndex значение INDEX_NONE
134 Объявляет — TComPtr<IMMDeviceCollection> Collection;
136 Объявляет — HRESULT Result = DeviceEnumerator->EnumAudioEndpoints(eAll, DEVICE_STATE_ACTIVE, &Collection);
137 Если (FAILED(Result))
139   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceCollection::EnumAudioEndpoints", Result)
140   Возвращает false
143 Объявляет — uint32 Count;
144 Записывает в Result значение Collection->GetCount(&Count)
145 Если (FAILED(Result))
147   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceCollection::GetCount", Result)
148   Возвращает false
151 Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < Count; ++DeviceIndex)
153   Объявляет — TComPtr<IMMDevice> Device;
154   Записывает в Result значение Collection->Item(DeviceIndex, &Device)
155   Если (SUCCEEDED(Result))
157     Объявляет — FString DeviceId;
158     Если (GetDeviceId(Device, DeviceId))
160       Если (DeviceId == InDeviceId)
162         Записывает в OutDeviceIndex значение DeviceIndex
163         Возвращает true
169 Возвращает false
```

<a id="sym-1178297"></a>

## Audio::FWasapiDeviceEnumeration::GetIMMDevice

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 172 · function

```
bool Audio::FWasapiDeviceEnumeration::GetIMMDevice(const FString & InDeviceId,TComPtr<IMMDevice> & OutDevice)
```

AST · строки 172–184

```
174 Объявляет — TComPtr<IMMDevice> Device;
175 Объявляет — HRESULT Result = DeviceEnumerator->GetDevice(TCHAR_TO_WCHAR(*InDeviceId), &Device);
176 Если (FAILED(Result))
178   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceEnumerator::GetDevice", Result)
179   Возвращает false
182 Записывает в OutDevice значение Device
183 Возвращает true
```

<a id="sym-1178298"></a>

## Audio::FWasapiDeviceEnumeration::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 186 · function

```
bool Audio::FWasapiDeviceEnumeration::GetInputDevicesAvailable(TArray<FDeviceInfo> & OutDevices)
```

AST · строки 186–232

```
188 Объявляет — TComPtr<IMMDeviceCollection> Collection;
189 Объявляет — HRESULT Result = DeviceEnumerator->EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE, &Collection);
190 Если (FAILED(Result))
192   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceCollection::EnumAudioEndpoints", Result)
193   Возвращает false
196 Объявляет — uint32 Count;
197 Записывает в Result значение Collection->GetCount(&Count)
198 Если (FAILED(Result))
200   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDeviceCollection::GetCount", Result)
201   Возвращает false
204 Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < Count; ++DeviceIndex)
206   Объявляет — TComPtr<IMMDevice> Device;
207   Записывает в Result значение Collection->Item(DeviceIndex, &Device)
208   Если (SUCCEEDED(Result))
210     Объявляет — FDeviceInfo DeviceInfo;
211     Если (GetDeviceProperties(Device, DeviceInfo))
213       Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "Device %d: \"%ls\" (%ls)", DeviceIndex, DeviceInfo.FriendlyName.GetCharArray().GetData(), DeviceInfo.DeviceId.GetCharArray().GetData())
216       Вызывает UE_LOGF(LogAudioCaptureCore, Verbose, "\tBPS: %d, SR: %d", DeviceInfo.BitsPerSample, DeviceInfo.PreferredSampleRate)
218       Вызывает OutDevices.Emplace(MoveTemp(DeviceInfo))
220     Иначе
222       Вызывает UE_LOGF(LogAudioCaptureCore, Warning, "Unable to fetch audio capture device properties...skipping")
225   Иначе
227     Вызывает UE_LOGF(LogAudioCaptureCore, Warning, "Unable to fetch audio capture device...skipping")
231 Возвращает true
```

<a id="sym-1178299"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceProperties

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 234 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceProperties(TComPtr<IMMDevice> InDevice,FDeviceInfo & OutInfo)
```

AST с фрагментами · строки 234–273

```
236 Объявляет — FString IdString;
237 Объявляет — FString FriendlyName;
238 Если (GetDeviceId(InDevice, IdString) && GetDeviceFriendlyName(InDevice, FriendlyName))
240   Объявляет — TComPtr<IAudioClient3> AudioClient;
241   Объявляет — HRESULT Result = InDevice->Activate(__uuidof(IAudioClient3), CLSCTX_INPROC_SERVER, nullptr, IID_PPV_ARGS_Helper(&AudioClient));
242   Если (FAILED(Result))
244     Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::Activate", Result)
245     Возвращает false
248   Объявляет — WAVEFORMATEX* DeviceFormat = nullptr;
249   Если (GetAudioClientMixFormat(AudioClient, &DeviceFormat))
251     Операция — ON_SCOPE_EXIT{ ::CoTaskMemFree(DeviceFormat); }
253     Записывает в OutInfo.DeviceId значение IdString
254     Записывает в OutInfo.FriendlyName значение FriendlyName
255     Записывает в OutInfo.BitsPerSample значение DeviceFormat->wBitsPerSample
256     Записывает в OutInfo.PreferredSampleRate значение DeviceFormat->nSamplesPerSec
258     Записывает в OutInfo.EndpointType значение GetEndpointType(InDevice)
259     Если (OutInfo.EndpointType == FDeviceInfo::EEndpointType::Capture)
261       Записывает в OutInfo.NumInputChannels значение DeviceFormat->nChannels
263     Иначе
263       Если (OutInfo.EndpointType == FDeviceInfo::EEndpointType::Render)
265         Записывает в OutInfo.NumOutputChannels значение DeviceFormat->nChannels
268     Возвращает true
272 Возвращает false
```

<a id="sym-1178300"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 275 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceId(TComPtr<IMMDevice> InDevice,FString & OutString)
```

AST · строки 275–289

```
277 Объявляет — LPWSTR IdString = nullptr;
278 Объявляет — HRESULT Result = InDevice->GetId(&IdString);
279 Если (FAILED(Result))
281   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDevice::GetId", Result)
282   Возвращает false
285 Записывает в OutString значение FString(IdString)
286 Вызывает ::CoTaskMemFree(IdString)
288 Возвращает true
```

<a id="sym-1178301"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceFriendlyName

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 291 · function

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceFriendlyName(TComPtr<IMMDevice> InDevice,FString & OutString)
```

AST · строки 291–317

```
293 Объявляет — TComPtr<IPropertyStore> Props;
294 Объявляет — HRESULT Result = InDevice->OpenPropertyStore(STGM_READ, &Props);
295 Если (FAILED(Result))
297   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDevice::OpenPropertyStore", Result)
298   Возвращает false
301 Объявляет — PROPVARIANT VarName;
303 Вызывает ::PropVariantInit(&VarName)
306 Записывает в Result значение Props->GetValue(PKEY_Device_FriendlyName, &VarName)
307 Если (FAILED(Result))
309   Вызывает WASAPI_CAPTURE_LOG_RESULT("IPropertyStore::GetValue", Result)
310   Возвращает false
313 Записывает в OutString значение FString(VarName.pwszVal)
314 Вызывает ::PropVariantClear(&VarName)
316 Возвращает true
```

<a id="sym-1178302"></a>

## Audio::FWasapiDeviceEnumeration::GetEndpointType

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 319 · function

```
FDeviceInfo::EEndpointType Audio::FWasapiDeviceEnumeration::GetEndpointType(TComPtr<IMMDevice> InDevice)
```

AST · строки 319–350

```
321 Объявляет — TComPtr<IMMEndpoint> Endpoint;
322 Объявляет — HRESULT Result = InDevice->QueryInterface(IID_PPV_ARGS(&Endpoint));
323 Если (SUCCEEDED(Result))
325   Объявляет — EDataFlow DataFlow = eRender;
326   Записывает в Result значение Endpoint->GetDataFlow(&DataFlow)
327   Если (SUCCEEDED(Result))
329     Выбор ветви — switch (DataFlow)
331       Ветка eRender
332         Возвращает FDeviceInfo::EEndpointType::Render
333       Ветка eCapture
334         Возвращает FDeviceInfo::EEndpointType::Capture
335       Ветка default
336         Выходит из ближайшего цикла или switch — break;
339   Иначе
341     Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMEndpoint::GetDataFlow", Result)
344 Иначе
346   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDevice::QueryInterface", Result)
349 Возвращает FDeviceInfo::EEndpointType::Unknown
```

<a id="sym-1178303"></a>

## Audio::FWasapiDeviceEnumeration::GetAudioClientMixFormat

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.cpp, строка 352 · function

```
bool Audio::FWasapiDeviceEnumeration::GetAudioClientMixFormat(TComPtr<IAudioClient3> AudioClient,WAVEFORMATEX ** OutFormat)
```

AST · строки 352–362

```
354 Объявляет — HRESULT Result = AudioClient->GetMixFormat(OutFormat);
355 Если (FAILED(Result))
357   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::GetMixFormat", Result)
358   Возвращает false
361 Возвращает true
```

<a id="sym-1178304"></a>

## Audio::FWasapiDeviceEnumeration::FWasapiDeviceEnumeration

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 55 · prototype

```
Audio::FWasapiDeviceEnumeration::FWasapiDeviceEnumeration()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178305"></a>

## Audio::FWasapiDeviceEnumeration::~FWasapiDeviceEnumeration

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 56 · prototype

```
Audio::FWasapiDeviceEnumeration::~FWasapiDeviceEnumeration()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178306"></a>

## Audio::FWasapiDeviceEnumeration::Initialize

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 59 · prototype

```
void Audio::FWasapiDeviceEnumeration::Initialize()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178289)

Комментарий исходника

```
Instantiates DeviceEnumerator and initializes the default input and output devices IDs.
```

<a id="sym-1178307"></a>

## Audio::FWasapiDeviceEnumeration::GetDefaultInputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 62 · prototype

```
FString Audio::FWasapiDeviceEnumeration::GetDefaultInputDeviceId()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178292)

Комментарий исходника

```
Returns the Id of the default input device.
```

<a id="sym-1178308"></a>

## Audio::FWasapiDeviceEnumeration::GetDefaultOutputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 64 · prototype

```
FString Audio::FWasapiDeviceEnumeration::GetDefaultOutputDeviceId()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178293)

Комментарий исходника

```
Returns the Id of the default output device.
```

<a id="sym-1178309"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 74 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceInfo(const FString & InDeviceId,FDeviceInfo & OutDeviceInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178294)

Комментарий исходника

```
GetDeviceInfo - Gets the FDeviceInfo for the device with the given Id.

@param InDeviceId - The Id of the device to fetch information for.
@param OutDeviceInfo - Upon success, the device info struct for the device. 
Untouched on failure.
@return - Boolean indicating success or failure when attempting to fetch the device info.
```

<a id="sym-1178310"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceIdFromIndex

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 84 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceIdFromIndex(int32 InDeviceIndex,EDataFlow InDataFlow,FString & OutDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178295)

Комментарий исходника

```
GetDeviceIdFromIndex - Gets the device Id from a device index.

@param InDeviceIndex - The index for the device to get the Id for.
@param InDataFlow - Indicates which device collection to search (render, capture or both).
@param OutDeviceId - Upon success, the Id of the device at the given index.
@return - Boolean indicating success or failure when looking up the device index.
```

<a id="sym-1178311"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceIndexFromId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 94 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceIndexFromId(const FString & InDeviceId,int32 & OutDeviceIndex)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178296)

Комментарий исходника

```
GetDeviceIndexFromId - Gets the index of a device with the given Id. Searches the
collection of active devices for both capture and render data flows. 

@param InDeviceId - Device Id to get the index for.
@param OutDeviceIndex - Upon success, will contain the index for the device.
@return - Boolean indicating success or failure when looking up the device Id.
```

<a id="sym-1178312"></a>

## Audio::FWasapiDeviceEnumeration::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 102 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetInputDevicesAvailable(TArray<FDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178298)

Комментарий исходника

```
GetInputDevicesAvailable - Gets the collection of currently active audio capture devices.

@param OutDevices - TArray of FDeviceInfo objects for the currently available capture devices.
@return - Boolean indicating success or failure when access the collection of devices.
```

<a id="sym-1178313"></a>

## Audio::FWasapiDeviceEnumeration::GetIMMDevice

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 111 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetIMMDevice(const FString & InDeviceId,TComPtr<IMMDevice> & OutDevice)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178297)

Комментарий исходника

```
GetIMMDevice - Gets a COM pointer to the IMMDevice for the give device Id.

@param InDeviceId - Device Id of the device to get.
@param OutDevice - COM pointer to the device for the given Id.
@return - Boolean indicating success or failure when looking up the give Id.
```

<a id="sym-1178314"></a>

## Audio::FWasapiDeviceEnumeration::EnumerateDefaults

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 122 · prototype

```
void Audio::FWasapiDeviceEnumeration::EnumerateDefaults()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178290)

Комментарий исходника

```
EnumerateDefaults - Get the IDs for the system default devices.
```

<a id="sym-1178315"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceProperties

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 125 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceProperties(TComPtr<IMMDevice> InDevice,FDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178299)

Комментарий исходника

```
GetDeviceProperties - Convenience function for getting the device info of an IMMDevice.
```

<a id="sym-1178316"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 128 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceId(TComPtr<IMMDevice> InDevice,FString & OutString)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178300)

Комментарий исходника

```
GetDeviceId - Convenience function for getting the device Id of an IMMDevice.
```

<a id="sym-1178317"></a>

## Audio::FWasapiDeviceEnumeration::GetDeviceFriendlyName

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 131 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetDeviceFriendlyName(TComPtr<IMMDevice> InDevice,FString & OutString)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178301)

Комментарий исходника

```
GetDeviceFriendlyName - Convenience function for getting the friendly name of an IMMDevice.
```

<a id="sym-1178318"></a>

## Audio::FWasapiDeviceEnumeration::GetEndpointType

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 134 · prototype

```
FDeviceInfo::EEndpointType Audio::FWasapiDeviceEnumeration::GetEndpointType(TComPtr<IMMDevice> InDevice)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178302)

Комментарий исходника

```
GetEndpointType - Returns endpoint type (render or capture) for the given IMMDevice.
```

<a id="sym-1178319"></a>

## Audio::FWasapiDeviceEnumeration::GetAudioClientMixFormat

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiDeviceEnumeration.h, строка 141 · prototype

```
bool Audio::FWasapiDeviceEnumeration::GetAudioClientMixFormat(TComPtr<IAudioClient3> AudioClient,WAVEFORMATEX ** OutFormat)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178303)

Комментарий исходника

```
GetAudioClientMixFormat - Returns the current mix format for the given audio client.
The mix format is the audio format used by the OS audio mixer when mixing shared
mode streams.
```

<a id="sym-1178320"></a>

## Audio::FWasapiInputStream::FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 12 · function

```
Audio::FWasapiInputStream::FWasapiInputStream(TComPtr<IMMDevice> InDevice,const FWasapiAudioFormat & InFormat,uint32 InNumFramesDesired,FWasapiOnAudioCaptureFunction InCallback)
```

AST · строки 12–101

```
18 Вызывает check(InDevice.IsValid())
21 Объявляет — TComPtr<IAudioClient3> TempAudioClient;
22 Объявляет — HRESULT Result = InDevice->Activate(__uuidof(IAudioClient3), CLSCTX_INPROC_SERVER, nullptr, IID_PPV_ARGS_Helper(&TempAudioClient));
23 Если (FAILED(Result))
25   Вызывает WASAPI_CAPTURE_LOG_RESULT("IMMDevice::Activate", Result)
26   Завершает вызов без значения
29 Объявляет — WAVEFORMATEX* MixFormat = nullptr;
30 Записывает в Result значение TempAudioClient->GetMixFormat(&MixFormat)
31 Если (FAILED(Result))
33   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::GetMixFormat", Result)
34   Завершает вызов без значения
37 Объявляет — REFERENCE_TIME MinimumPeriodInRefTimes = 0;
38 Записывает в Result значение TempAudioClient->GetDevicePeriod(nullptr, &MinimumPeriodInRefTimes)
39 Если (FAILED(Result))
41   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::GetDevicePeriod", Result)
42   Завершает вызов без значения
46 Объявляет — uint32 Flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
48 Объявляет — double BufferDurationSeconds = static_cast<double>(InNumFramesDesired) / InFormat.GetSampleRate();
49 Объявляет — REFERENCE_TIME DesiredBufferDuration = static_cast<REFERENCE_TIME>(BufferDurationSeconds * ReferenceTimeBase);
51 Записывает в DesiredBufferDuration значение FMath::Max(MinimumPeriodInRefTimes, DesiredBufferDuration)
53 Записывает в Result значение TempAudioClient->Initialize(AUDCLNT_SHAREMODE_SHARED, Flags, DesiredBufferDuration, 0, InFormat.GetWaveFormat(), nullptr)
54 Если (FAILED(Result))
56   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::Initialize", Result)
57   Завершает вызов без значения
60 Записывает в Result значение TempAudioClient->GetBufferSize(&NumFramesPerBuffer)
61 Если (FAILED(Result))
63   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::GetBufferSize", Result)
64   Завершает вызов без значения
69 Записывает в EventHandle значение ::CreateEvent(nullptr, 0, 0, nullptr)
70 Если (EventHandle == nullptr)
72   Вызывает WASAPI_CAPTURE_LOG_RESULT("CreateEvent", Result)
73   Завершает вызов без значения
76 Записывает в Result значение TempAudioClient->SetEventHandle(EventHandle)
77 Если (FAILED(Result))
79   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::SetEventHandle", Result)
80   Завершает вызов без значения
83 Объявляет — TComPtr<IAudioCaptureClient> TempCaptureClient;
84 Записывает в Result значение TempAudioClient->GetService(__uuidof(IAudioCaptureClient), IID_PPV_ARGS_Helper(&TempCaptureClient))
85 Если (FAILED(Result))
87   Вызывает WASAPI_CAPTURE_LOG_RESULT("IAudioClient3::GetService", Result)
88   Завершает вызов без значения
91 Записывает в AudioClient значение MoveTemp(TempAudioClient)
92 Записывает в CaptureClient значение MoveTemp(TempCaptureClient)
93 Записывает в AudioFormat значение InFormat
94 Записывает в OnAudioCaptureCallback значение MoveTemp(InCallback)
95 Вызывает SilienceBuffer.SetNumZeroed(GetBufferSizeBytes(), EAllowShrinking::No)
97 Записывает в bIsInitialized значение true
99 Вызывает UE_LOGF(LogAudioCaptureCore, Display, "WasapiCapture AudioFormat SampeRate: %d, BitDepth: %ls", AudioFormat.GetSampleRate(), *(AudioFormat.GetEncodingString()))
```

<a id="sym-1178321"></a>

## Audio::FWasapiInputStream::~FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 103 · function

```
Audio::FWasapiInputStream::~FWasapiInputStream()
```

AST · строки 103–109

```
105 Если (EventHandle)
107   Вызывает ::CloseHandle(EventHandle)
```

<a id="sym-1178322"></a>

## Audio::FWasapiInputStream::IsInitialized

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 111 · function

```
bool Audio::FWasapiInputStream::IsInitialized() const
```

AST · строки 111–114

```
113 Возвращает bIsInitialized
```

<a id="sym-1178323"></a>

## Audio::FWasapiInputStream::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 116 · function

```
void Audio::FWasapiInputStream::StartStream()
```

AST · строки 116–127

```
118 Если (AudioClient)
120   Вызывает AudioClient->Start()
125   Вызывает DrainInputBuffer()
```

<a id="sym-1178324"></a>

## Audio::FWasapiInputStream::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 129 · function

```
void Audio::FWasapiInputStream::StopStream()
```

AST · строки 129–135

```
131 Если (AudioClient)
133   Вызывает AudioClient->Stop()
```

<a id="sym-1178325"></a>

## Audio::FWasapiInputStream::WaitOnBuffer

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 137 · function

```
bool Audio::FWasapiInputStream::WaitOnBuffer() const
```

AST · строки 137–147

```
139 Объявляет — static constexpr uint32 TimeoutInMs = 1000;
141 Если (::WaitForSingleObject(EventHandle, TimeoutInMs) != WAIT_OBJECT_0)
143   Возвращает false
146 Возвращает true
```

<a id="sym-1178326"></a>

## Audio::FWasapiInputStream::GetBufferSizeFrames

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 149 · function

```
uint32 Audio::FWasapiInputStream::GetBufferSizeFrames() const
```

AST · строки 149–152

```
151 Возвращает NumFramesPerBuffer
```

<a id="sym-1178327"></a>

## Audio::FWasapiInputStream::GetBufferSizeBytes

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 154 · function

```
uint32 Audio::FWasapiInputStream::GetBufferSizeBytes() const
```

AST · строки 154–157

```
156 Возвращает NumFramesPerBuffer * AudioFormat.GetNumChannels() * AudioFormat.GetBytesPerSample()
```

<a id="sym-1178328"></a>

## Audio::FWasapiInputStream::GetStreamPosition

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 159 · function

```
double Audio::FWasapiInputStream::GetStreamPosition() const
```

AST · строки 159–162

```
161 Возвращает DevicePosition
```

<a id="sym-1178329"></a>

## Audio::FWasapiInputStream::DrainInputBuffer

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 164 · function

```
bool Audio::FWasapiInputStream::DrainInputBuffer()
```

AST · строки 164–196

```
166 Объявляет — uint32 NextPacketSize = 0;
167 Объявляет — HRESULT Result = CaptureClient->GetNextPacketSize(&NextPacketSize);
168 Если (FAILED(Result))
171   Возвращает false
174 Цикл с условием — while (NextPacketSize > 0)
176   Объявляет — DWORD Flags = 0;
177   Объявляет — uint8* Data = nullptr;
178   Объявляет — uint32 NumFramesRead = 0;
180   Записывает в Result значение CaptureClient->GetBuffer(&Data, &NumFramesRead, &Flags, nullptr, nullptr)
181   Если (FAILED(Result))
183     Возвращает false
186   Вызывает CaptureClient->ReleaseBuffer(NumFramesRead)
188   Записывает в Result значение CaptureClient->GetNextPacketSize(&NextPacketSize)
189   Если (FAILED(Result))
191     Возвращает false
195 Возвращает true
```

<a id="sym-1178330"></a>

## Audio::FWasapiInputStream::CaptureAudioFrames

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.cpp, строка 198 · function

```
bool Audio::FWasapiInputStream::CaptureAudioFrames()
```

AST · строки 198–251

```
200 Вызывает SCOPED_NAMED_EVENT(FWasapiInputStream_CaptureAudioFrames, FColor::Red)
202 Объявляет — uint32 NextPacketSize = 0;
203 Объявляет — HRESULT Result = CaptureClient->GetNextPacketSize(&NextPacketSize);
204 Если (FAILED(Result))
208   Возвращает false
211 Объявляет — DWORD Flags = 0;
212 Объявляет — uint8* Data = nullptr;
213 Объявляет — uint32 NumFramesRead = 0;
214 Объявляет — uint64 TempDevicePosition = 0;
216 Цикл с условием — while (NextPacketSize > 0)
218   Записывает в Result значение CaptureClient->GetBuffer(&Data, &NumFramesRead, &Flags, &TempDevicePosition, nullptr)
219   Если (FAILED(Result))
221     Возвращает false
224   Вызывает DevicePosition.store(static_cast<double>(TempDevicePosition) / AudioFormat.GetSampleRate(), std::memory_order_relaxed)
225   Объявляет — bool bHasDiscontinuityError = ((Flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY) != 0);
229   Если ((Flags & AUDCLNT_BUFFERFLAGS_SILENT) != 0)
231     Объявляет — int32 BytesRead = NumFramesRead * AudioFormat.GetNumChannels() * AudioFormat.GetBytesPerSample();
232     Вызывает check(SilienceBuffer.Max() >= BytesRead)
233     Записывает в Data значение SilienceBuffer.GetData()
236   Если (OnAudioCaptureCallback != nullptr)
238     Вызывает OnAudioCaptureCallback(Data, NumFramesRead, DevicePosition, bHasDiscontinuityError)
241   Вызывает CaptureClient->ReleaseBuffer(NumFramesRead)
243   Записывает в Result значение CaptureClient->GetNextPacketSize(&NextPacketSize)
244   Если (FAILED(Result))
246     Возвращает false
250 Возвращает true
```

<a id="sym-1178331"></a>

## Audio::FWasapiInputStream::FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 36 · prototype

```
Audio::FWasapiInputStream::FWasapiInputStream()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178332"></a>

## Audio::FWasapiInputStream::FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 37 · prototype

```
Audio::FWasapiInputStream::FWasapiInputStream(FWasapiInputStream && InOther)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178333"></a>

## Audio::FWasapiInputStream::FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 38 · prototype

```
Audio::FWasapiInputStream::FWasapiInputStream(const FWasapiInputStream & InOther)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178334"></a>

## Audio::FWasapiInputStream::FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 40 · prototype

```
Audio::FWasapiInputStream::FWasapiInputStream(TComPtr<IMMDevice> InDevice,const FWasapiAudioFormat & InFormat,uint32 InNumFramesDesired,FWasapiOnAudioCaptureFunction InCallback)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178320)

<a id="sym-1178335"></a>

## Audio::FWasapiInputStream::~FWasapiInputStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 46 · prototype

```
Audio::FWasapiInputStream::~FWasapiInputStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178321)

<a id="sym-1178336"></a>

## Audio::FWasapiInputStream::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 48 · prototype

```
FWasapiInputStream & Audio::FWasapiInputStream::operator =(FWasapiInputStream && InOther)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178337"></a>

## Audio::FWasapiInputStream::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 49 · prototype

```
FWasapiInputStream & Audio::FWasapiInputStream::operator =(const FWasapiInputStream & InOther)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178338"></a>

## Audio::FWasapiInputStream::IsInitialized

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 52 · prototype

```
bool Audio::FWasapiInputStream::IsInitialized() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178322)

Комментарий исходника

```
Returns whether or not this object has been successfully initialized.
```

<a id="sym-1178339"></a>

## Audio::FWasapiInputStream::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 55 · prototype

```
void Audio::FWasapiInputStream::StartStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178323)

Комментарий исходника

```
Starts the audio capture which triggers periodic callbacks with new audio data.
```

<a id="sym-1178340"></a>

## Audio::FWasapiInputStream::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 57 · prototype

```
void Audio::FWasapiInputStream::StopStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178324)

Комментарий исходника

```
Stops the audio client which will shut down the stream and any further callbacks.
```

<a id="sym-1178341"></a>

## Audio::FWasapiInputStream::WaitOnBuffer

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 60 · prototype

```
bool Audio::FWasapiInputStream::WaitOnBuffer() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178325)

Комментарий исходника

```
Waits on the audio client event handle which will get set when new capture data is available.
```

<a id="sym-1178342"></a>

## Audio::FWasapiInputStream::CaptureAudioFrames

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 62 · prototype

```
bool Audio::FWasapiInputStream::CaptureAudioFrames()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178330)

Комментарий исходника

```
The capture thread calls this periodically with new audio data during a capture.
```

<a id="sym-1178343"></a>

## Audio::FWasapiInputStream::GetBufferSizeFrames

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 65 · prototype

```
uint32 Audio::FWasapiInputStream::GetBufferSizeFrames() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178326)

Комментарий исходника

```
Returns the buffer size in frames for the buffer for the audio callback.
```

<a id="sym-1178344"></a>

## Audio::FWasapiInputStream::GetBufferSizeBytes

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 67 · prototype

```
uint32 Audio::FWasapiInputStream::GetBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178327)

Комментарий исходника

```
Returns the buffer size in bytes corresponding to the buffer for the audio callback.
```

<a id="sym-1178345"></a>

## Audio::FWasapiInputStream::GetStreamPosition

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 69 · prototype

```
double Audio::FWasapiInputStream::GetStreamPosition() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178328)

Комментарий исходника

```
Returns the current stream position in seconds.
```

<a id="sym-1178346"></a>

## Audio::FWasapiInputStream::DrainInputBuffer

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiInputStream.h, строка 103 · prototype

```
bool Audio::FWasapiInputStream::DrainInputBuffer()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178329)

Комментарий исходника

```
DrainInputBuffer - Prepares the capture client by draining the input buffer of any audio data
which may have accumulated.
```

<a id="sym-1178347"></a>

## Audio::FWasapiStreamManager::FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 11 · function

```
Audio::FWasapiStreamManager::FWasapiStreamManager()
```

Передаёт управление DeviceEnumerator.Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает DeviceEnumerator.Initialize()
```

<a id="sym-1178348"></a>

## Audio::FWasapiStreamManager::~FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 16 · function

```
Audio::FWasapiStreamManager::~FWasapiStreamManager()
```

Передаёт управление CloseStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает CloseStream()
```

<a id="sym-1178349"></a>

## Audio::FWasapiStreamManager::GetDefaultInputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 21 · function

```
FString Audio::FWasapiStreamManager::GetDefaultInputDeviceId()
```

Возвращает результат DeviceEnumerator.GetDefaultInputDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает DeviceEnumerator.GetDefaultInputDeviceId()
```

<a id="sym-1178350"></a>

## Audio::FWasapiStreamManager::GetDefaultOutputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 26 · function

```
FString Audio::FWasapiStreamManager::GetDefaultOutputDeviceId()
```

Возвращает результат DeviceEnumerator.GetDefaultOutputDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает DeviceEnumerator.GetDefaultOutputDeviceId()
```

<a id="sym-1178351"></a>

## Audio::FWasapiStreamManager::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 31 · function

```
bool Audio::FWasapiStreamManager::GetDeviceInfo(const FString & InDeviceId,FDeviceInfo & OutDeviceInfo)
```

Возвращает результат DeviceEnumerator.GetDeviceInfo с аргументами InDeviceId, OutDeviceInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает DeviceEnumerator.GetDeviceInfo(InDeviceId, OutDeviceInfo)
```

<a id="sym-1178352"></a>

## Audio::FWasapiStreamManager::GetDeviceIndexFromId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 36 · function

```
bool Audio::FWasapiStreamManager::GetDeviceIndexFromId(const FString & InDeviceId,int32 & OutDeviceIndex)
```

Возвращает результат DeviceEnumerator.GetDeviceIndexFromId с аргументами InDeviceId, OutDeviceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает DeviceEnumerator.GetDeviceIndexFromId(InDeviceId, OutDeviceIndex)
```

<a id="sym-1178353"></a>

## Audio::FWasapiStreamManager::GetDeviceIdFromIndex

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 41 · function

```
bool Audio::FWasapiStreamManager::GetDeviceIdFromIndex(int32 InDeviceIndex,EDataFlow InDataFlow,FString & OutDeviceId)
```

Возвращает результат DeviceEnumerator.GetDeviceIdFromIndex с аргументами InDeviceIndex, InDataFlow, OutDeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает DeviceEnumerator.GetDeviceIdFromIndex(InDeviceIndex, InDataFlow, OutDeviceId)
```

<a id="sym-1178354"></a>

## Audio::FWasapiStreamManager::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 46 · function

```
bool Audio::FWasapiStreamManager::GetInputDevicesAvailable(TArray<FDeviceInfo> & OutDevices)
```

Возвращает результат DeviceEnumerator.GetInputDevicesAvailable с аргументами OutDevices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает DeviceEnumerator.GetInputDevicesAvailable(OutDevices)
```

<a id="sym-1178355"></a>

## Audio::FWasapiStreamManager::OpenStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 51 · function

```
bool Audio::FWasapiStreamManager::OpenStream(const FString & InDeviceId,const FWasapiAudioFormat & InFormat,uint32 InNumFramesDesired,FWasapiOnAudioCaptureFunction InCallback)
```

AST · строки 51–78

```
57 Вызывает check(State == EStreamState::STREAM_CLOSED)
58 Вызывает check(InputStream == nullptr)
60 Объявляет — TComPtr<IMMDevice> Device;
61 Если (DeviceEnumerator.GetIMMDevice(InDeviceId, Device))
63   Записывает в InputStream значение MakeShared<FWasapiInputStream>(Device, InFormat, InNumFramesDesired, MoveTemp(InCallback))
64   Если (InputStream->IsInitialized())
66     Записывает в CaptureThread значение MakeUnique<FWasapiCaptureThread>(InputStream)
67     Записывает в State значение EStreamState::STREAM_STOPPED
69     Возвращает true
71   Иначе
73     Записывает в InputStream значение nullptr
77 Возвращает false
```

<a id="sym-1178356"></a>

## Audio::FWasapiStreamManager::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 80 · function

```
bool Audio::FWasapiStreamManager::IsStreamOpen() const
```

Результат определяет оператор != для левого операнда State и правого операнда EStreamState::STREAM_CLOSED.

AST · строки 80–83

```
82 Возвращает State != EStreamState::STREAM_CLOSED
```

<a id="sym-1178357"></a>

## Audio::FWasapiStreamManager::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 85 · function

```
void Audio::FWasapiStreamManager::StartStream()
```

AST · строки 85–97

```
87 Вызывает check(State == EStreamState::STREAM_STOPPED)
89 Если (CaptureThread->Start())
91   Записывает в State значение EStreamState::STREAM_CAPTURING
93 Иначе
95   Записывает в State значение EStreamState::INVALID_STATE
```

<a id="sym-1178358"></a>

## Audio::FWasapiStreamManager::IsCapturing

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 99 · function

```
bool Audio::FWasapiStreamManager::IsCapturing() const
```

Результат определяет оператор == для левого операнда State и правого операнда EStreamState::STREAM_CAPTURING.

AST · строки 99–102

```
101 Возвращает State == EStreamState::STREAM_CAPTURING
```

<a id="sym-1178359"></a>

## Audio::FWasapiStreamManager::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 104 · function

```
void Audio::FWasapiStreamManager::StopStream()
```

AST · строки 104–111

```
106 Вызывает check(State == EStreamState::STREAM_CAPTURING)
108 Записывает в State значение EStreamState::STREAM_STOPPING
109 Вызывает CaptureThread->Stop()
110 Записывает в State значение EStreamState::STREAM_STOPPED
```

<a id="sym-1178360"></a>

## Audio::FWasapiStreamManager::AbortStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 113 · function

```
void Audio::FWasapiStreamManager::AbortStream()
```

AST · строки 113–118

```
115 Записывает в State значение EStreamState::STREAM_STOPPING
116 Вызывает CaptureThread->Abort()
117 Записывает в State значение EStreamState::STREAM_STOPPED
```

<a id="sym-1178361"></a>

## Audio::FWasapiStreamManager::CloseStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 120 · function

```
void Audio::FWasapiStreamManager::CloseStream()
```

AST · строки 120–131

```
122 Если (State == EStreamState::STREAM_CAPTURING)
124   Вызывает StopStream()
127 Записывает в CaptureThread значение nullptr
128 Записывает в InputStream значение nullptr
130 Записывает в State значение EStreamState::STREAM_CLOSED
```

<a id="sym-1178362"></a>

## Audio::FWasapiStreamManager::GetStreamBufferSizeBytes

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 133 · function

```
uint32 Audio::FWasapiStreamManager::GetStreamBufferSizeBytes() const
```

Возвращает результат InputStream->GetBufferSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает InputStream->GetBufferSizeBytes()
```

<a id="sym-1178363"></a>

## Audio::FWasapiStreamManager::GetStreamPosition

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.cpp, строка 138 · function

```
double Audio::FWasapiStreamManager::GetStreamPosition() const
```

Возвращает результат InputStream->GetStreamPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает InputStream->GetStreamPosition()
```

<a id="sym-1178364"></a>

## Audio::FWasapiStreamManager::FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 24 · prototype

```
Audio::FWasapiStreamManager::FWasapiStreamManager()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178347)

<a id="sym-1178365"></a>

## Audio::FWasapiStreamManager::FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 25 · prototype

```
Audio::FWasapiStreamManager::FWasapiStreamManager(FWasapiStreamManager && InOther)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178366"></a>

## Audio::FWasapiStreamManager::FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 26 · prototype

```
Audio::FWasapiStreamManager::FWasapiStreamManager(const FWasapiStreamManager & InOther)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178367"></a>

## Audio::FWasapiStreamManager::~FWasapiStreamManager

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 28 · prototype

```
Audio::FWasapiStreamManager::~FWasapiStreamManager()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178348)

<a id="sym-1178368"></a>

## Audio::FWasapiStreamManager::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 30 · prototype

```
FWasapiStreamManager & Audio::FWasapiStreamManager::operator =(FWasapiStreamManager && InOther)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178369"></a>

## Audio::FWasapiStreamManager::operator =

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 31 · prototype

```
FWasapiStreamManager & Audio::FWasapiStreamManager::operator =(const FWasapiStreamManager & InOther)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1178370"></a>

## Audio::FWasapiStreamManager::GetDefaultInputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 34 · prototype

```
FString Audio::FWasapiStreamManager::GetDefaultInputDeviceId()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178349)

Комментарий исходника

```
Returns the default input device Id.
```

<a id="sym-1178371"></a>

## Audio::FWasapiStreamManager::GetDefaultOutputDeviceId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 36 · prototype

```
FString Audio::FWasapiStreamManager::GetDefaultOutputDeviceId()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178350)

Комментарий исходника

```
Returns the default output device Id.
```

<a id="sym-1178372"></a>

## Audio::FWasapiStreamManager::GetDeviceInfo

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 41 · prototype

```
bool Audio::FWasapiStreamManager::GetDeviceInfo(const FString & InDeviceId,FDeviceInfo & OutDeviceInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178351)

Комментарий исходника

```
GetDeviceInfo - Convienence method for FWasapiDeviceEnumeration::GetDeviceInfo()
```

<a id="sym-1178373"></a>

## Audio::FWasapiStreamManager::GetDeviceIndexFromId

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 46 · prototype

```
bool Audio::FWasapiStreamManager::GetDeviceIndexFromId(const FString & InDeviceId,int32 & OutDeviceIndex)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178352)

Комментарий исходника

```
GetDeviceIndexFromId - Convienence method for FWasapiDeviceEnumeration::GetDeviceIndexFromId()
```

<a id="sym-1178374"></a>

## Audio::FWasapiStreamManager::GetDeviceIdFromIndex

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 51 · prototype

```
bool Audio::FWasapiStreamManager::GetDeviceIdFromIndex(int32 InDeviceIndex,EDataFlow InDataFlow,FString & OutDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178353)

Комментарий исходника

```
GetDeviceIdFromIndex - Convienence method for FWasapiDeviceEnumeration::GetDeviceIdFromIndex()
```

<a id="sym-1178375"></a>

## Audio::FWasapiStreamManager::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 56 · prototype

```
bool Audio::FWasapiStreamManager::GetInputDevicesAvailable(TArray<FDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178354)

Комментарий исходника

```
GetInputDevicesAvailable - Convienence method for FWasapiDeviceEnumeration::GetInputDevicesAvailable()
```

<a id="sym-1178376"></a>

## Audio::FWasapiStreamManager::OpenStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 68 · prototype

```
bool Audio::FWasapiStreamManager::OpenStream(const FString & InDeviceId,const FWasapiAudioFormat & InFormat,uint32 InNumFramesDesired,FWasapiOnAudioCaptureFunction InCallback)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178355)

Комментарий исходника

```
OpenStream - Finds the device for the given Id and prepares it for capturing audio. It also
spawns a capture thread.

@param InDeviceId - Id of the device to use for capturing audio.
@param InFormat - The audio format to use for the capture.
@param InNumFramesDesired - The number of audio frames desired when audio is delivered via 
the capture callback.
@param InCallback - The callback which is called periodically during capture with audio data.
```

<a id="sym-1178377"></a>

## Audio::FWasapiStreamManager::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 75 · prototype

```
bool Audio::FWasapiStreamManager::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178356)

Комментарий исходника

```
Returns whether or not this object has been successfully initialized.
```

<a id="sym-1178378"></a>

## Audio::FWasapiStreamManager::StartStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 78 · prototype

```
void Audio::FWasapiStreamManager::StartStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178357)

Комментарий исходника

```
Starts the audio capture which triggers periodic callbacks with new audio data.
```

<a id="sym-1178379"></a>

## Audio::FWasapiStreamManager::IsCapturing

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 80 · prototype

```
bool Audio::FWasapiStreamManager::IsCapturing() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178358)

Комментарий исходника

```
Indicates if the stream was successfully started and is capturing data.
```

<a id="sym-1178380"></a>

## Audio::FWasapiStreamManager::StopStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 82 · prototype

```
void Audio::FWasapiStreamManager::StopStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178359)

Комментарий исходника

```
Stops the capture thread which, in turn, completes the runnable and stops the input stream.
```

<a id="sym-1178381"></a>

## Audio::FWasapiStreamManager::AbortStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 85 · prototype

```
void Audio::FWasapiStreamManager::AbortStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178360)

Комментарий исходника

```
Brute force stops the capture thread.
```

<a id="sym-1178382"></a>

## Audio::FWasapiStreamManager::CloseStream

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 87 · prototype

```
void Audio::FWasapiStreamManager::CloseStream()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178361)

Комментарий исходника

```
Releases resources related to the capture thread and input streams.
```

<a id="sym-1178383"></a>

## Audio::FWasapiStreamManager::GetStreamBufferSizeBytes

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 90 · prototype

```
uint32 Audio::FWasapiStreamManager::GetStreamBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178362)

Комментарий исходника

```
Returns the buffer size in bytes of the callback buffer.
```

<a id="sym-1178384"></a>

## Audio::FWasapiStreamManager::GetStreamPosition

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/Private/WasapiStreamManager.h, строка 92 · prototype

```
double Audio::FWasapiStreamManager::GetStreamPosition() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178363)

Комментарий исходника

```
Returns the current position (in seconds) of the input stream.
```

<a id="sym-1178385"></a>

## FAudioChannelAgnosticCoreModule::StartupModule

Source/Runtime/AudioChannelAgnosticCore/AudioChannelAgnosticCoreModule.cpp, строка 10 · function

```
void FAudioChannelAgnosticCoreModule::StartupModule()
```

Передаёт управление Audio::RegisterCatBaseClassesWithChannelRegistry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Audio::RegisterCatBaseClassesWithChannelRegistry()
```

<a id="sym-1178386"></a>

## FAudioChannelAgnosticCoreModule::ShutdownModule

Source/Runtime/AudioChannelAgnosticCore/AudioChannelAgnosticCoreModule.cpp, строка 15 · function

```
void FAudioChannelAgnosticCoreModule::ShutdownModule()
```

Передаёт управление Audio::UnregisterCatBaseClassesWithChannelRegistry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Audio::UnregisterCatBaseClassesWithChannelRegistry()
```

<a id="sym-1178387"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioChannelAgnosticCore/AudioChannelAgnosticCoreModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FAudioChannelAgnosticCoreModule,AudioChannelAgnosticCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1178388"></a>

## Audio::MakeGainMatrixFrom

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 14 · prototype

```
bool Audio::MakeGainMatrixFrom(const FDiscreteChannelTypeFamily & InSrc,const FDiscreteChannelTypeFamily & InDst,TArray<float> & OutMatrix)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178410)

<a id="sym-1178389"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 19 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InSrcType,const FDiscrete & InDstType,const FParams & InParams)
```

AST · строки 19–77

```
23 Если (&InDstType == &InSrcType)
25   Объявляет — const int32 NumChannels = InDstType.NumChannels();
26   Возвращает [NumChannels](TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames) { for (int32 i = 0; i < NumChannels; ++i) { FMemory::Memcpy(Dst[i], Src[i], NumFrames * sizeof(float)); } }
35 Выбор ветви — switch (InParams.TranscodeMethod)
37   Ветка EChannelTranscodeMethod::ChannelDrop
39     Объявляет — const TArray<FDiscreteChannelTypeFamily::FSpeaker> SrcOrder = InSrcType.GetSpeakerOrder();
40     Объявляет — const TArray<FDiscreteChannelTypeFamily::FSpeaker> DstOrder = InDstType.GetSpeakerOrder();
41     Объявляет — const int32 NumSrcChannels = InSrcType.NumChannels();
42     Объявляет — const int32 NumDstChannels = InDstType.NumChannels();
43     Возвращает [SrcOrder, DstOrder, NumSrcChannels, NumDstChannels](TArrayView<const float*> SrcChannels, TArrayView<float*> DstChannels, const int32 NumFrames) { checkSlow(SrcChannels.Num() == NumSrcChannels); checkSlow(DstChannels.Num() == NumDstChannels); // Copy everything destination wants, and nothing else. for (int32 i = 0; i < NumDstChannels; ++i) { const FName DstSpeaker = DstOrder[i].ID; if (const int32 SrcChannelIndex = SrcOrder.IndexOfByPredicate([&](const FDiscreteChannelTypeFamily::FSpeaker& j) { return j.ID == DstSpeaker; }); SrcChannelIndex != INDEX_NONE) { FMemory::Memcpy(DstChannels[i], SrcChannels[SrcChannelIndex], NumFrames * sizeof(float)); } else { FMemory::Memzero(DstChannels[i], NumFrames * sizeof(float)); } } }
64   Ветка EChannelTranscodeMethod::MixUpOrDown
66     Если (TArray<float> Gains; MakeGainMatrixFrom(InSrcType, InDstType, Gains))
68       Возвращает [MixGains = MoveTemp(Gains)](TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames) { MultiMonoMixUpOrDown(InSrc, InDst, NumFrames, MixGains); }
76 Возвращает {}
```

<a id="sym-1178390"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0102

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 27 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0102(TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — [NumChannels]
28 Цикл — for (int32 i = 0; i < NumChannels; ++i)
30   Вызывает FMemory::Memcpy(Dst[i], Src[i], NumFrames * sizeof(float))
```

<a id="sym-1178391"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0202

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 44 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0202(TArrayView<const float*> SrcChannels, TArrayView<float*> DstChannels, const int32 NumFrames)
```

Лямбда AST · строки 44–61

```
43 Захват лямбды — [SrcOrder, DstOrder, NumSrcChannels, NumDstChannels]
45 Вызывает checkSlow(SrcChannels.Num() == NumSrcChannels)
46 Вызывает checkSlow(DstChannels.Num() == NumDstChannels)
48 Цикл — for (int32 i = 0; i < NumDstChannels; ++i)
50   Объявляет — const FName DstSpeaker = DstOrder[i].ID;
51   Если (const int32 SrcChannelIndex = SrcOrder.IndexOfByPredicate([&](const FDiscreteChannelTypeFamily::FSpeaker& j) { return j.ID == DstSpeaker; }); SrcChannelIndex != INDEX_NONE)
54     Вызывает FMemory::Memcpy(DstChannels[i], SrcChannels[SrcChannelIndex], NumFrames * sizeof(float))
56   Иначе
58     Вызывает FMemory::Memzero(DstChannels[i], NumFrames * sizeof(float))
```

<a id="sym-1178392"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0202::__anon56b0d89b0302

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 51 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0202::__anon56b0d89b0302(const FDiscreteChannelTypeFamily::FSpeaker& j)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [&]
51 Возвращает j.ID == DstSpeaker
```

<a id="sym-1178393"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0402

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 69 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0402(TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [MixGains = MoveTemp(Gains)]
70 Вызывает MultiMonoMixUpOrDown(InSrc, InDst, NumFrames, MixGains)
```

<a id="sym-1178394"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 80 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InFromType,const FSoundfield & InToType,const FParams &)
```

AST · строки 80–117

```
82 Объявляет — const TArray<FDiscreteChannelTypeFamily::FSpeaker>& Speakers = InFromType.GetSpeakerOrder();
83 Объявляет — TArray<TArray<float>> AllChannelGainArrays;
84 Вызывает AllChannelGainArrays.SetNum(InFromType.NumChannels())
86 Цикл — for (int32 i = 0; i < InFromType.NumChannels(); ++i)
88   Объявляет — const FDiscreteChannelTypeFamily::FSpeaker& Speaker = Speakers[i];
90   Объявляет — TArray<float>& GainArray = AllChannelGainArrays[i];
91   Вызывает GainArray.SetNumZeroed(InToType.NumChannels())
94   Если (Speakers[i].ID == LexToName(ESpeakerShortNames::LFE))
96     Переходит к следующей итерации — continue;
99   Объявляет — const float AzimuthRads = FMath::DegreesToRadians(Speaker.AzimuthDegrees);
100   Объявляет — const float ElevationRads = FMath::DegreesToRadians(Speaker.ElevationDegrees);
101   Вызывает FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(InToType.GetAmbisonicsOrder(), AzimuthRads, ElevationRads, GainArray)
102   Вызывает FSphericalHarmonicCalculator::NormalizeGains(GainArray)
105 Возвращает [Gains = MoveTemp(AllChannelGainArrays)](TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames) { const int32 NumSrcChannels = Src.Num(); for( int32 i = 0; i < Dst.Num(); ++i) { FMemory::Memzero(Dst[i], sizeof(float) * NumFrames); } for (int32 SourceChannelIndex = 0; SourceChannelIndex < NumSrcChannels; ++SourceChannelIndex) { EncodeMonoAmbisonicMixIn(MakeArrayView(Src[SourceChannelIndex], NumFrames), Dst, Gains[SourceChannelIndex]); } }
```

<a id="sym-1178395"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0502

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 106 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0502(TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames)
```

Лямбда AST · строки 106–116

```
105 Захват лямбды — [Gains = MoveTemp(AllChannelGainArrays)]
107 Объявляет — const int32 NumSrcChannels = Src.Num();
108 Цикл — for( int32 i = 0; i < Dst.Num(); ++i)
110   Вызывает FMemory::Memzero(Dst[i], sizeof(float) * NumFrames)
112 Цикл — for (int32 SourceChannelIndex = 0; SourceChannelIndex < NumSrcChannels; ++SourceChannelIndex)
114   Вызывает EncodeMonoAmbisonicMixIn(MakeArrayView(Src[SourceChannelIndex], NumFrames), Dst, Gains[SourceChannelIndex])
```

<a id="sym-1178396"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 120 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InFrom,const FComposite & InTo,const FParams &)
```

AST · строки 120–123

```
122 Возвращает {}
```

<a id="sym-1178397"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 126 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFromType,const FDiscrete & InToType,const FParams &)
```

AST · строки 126–160

```
128 Объявляет — TArray<TArray<float>> AllChannelGainArrays;
129 Вызывает AllChannelGainArrays.SetNum(InToType.NumChannels())
130 Объявляет — const TArray<FDiscreteChannelTypeFamily::FSpeaker>& Order = InToType.GetSpeakerOrder();
131 Цикл — for (int32 i = 0; i < InToType.NumChannels(); ++i)
133   Объявляет — const FDiscreteChannelTypeFamily::FSpeaker& Speaker = Order[i];
135   Объявляет — TArray<float>& GainArray = AllChannelGainArrays[i];
136   Вызывает GainArray.SetNumZeroed(InFromType.NumChannels())
139   Если (Order[i].ID == LexToName(ESpeakerShortNames::LFE))
141     Переходит к следующей итерации — continue;
144   Вызывает check(GainArray.Num() == FSoundfieldChannelTypeFamily::OrderToNumChannels(InFromType.GetAmbisonicsOrder()))
145   Объявляет — const float AzimuthRads = FMath::DegreesToRadians(Speaker.AzimuthDegrees);
146   Объявляет — const float ElevationRads = FMath::DegreesToRadians(Speaker.ElevationDegrees);
147   Вызывает FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(InFromType.GetAmbisonicsOrder(), AzimuthRads, ElevationRads, GainArray)
148   Вызывает FSphericalHarmonicCalculator::NormalizeGains(GainArray)
151 Возвращает [NumSpeakers = InToType.NumChannels(), Gains = MoveTemp(AllChannelGainArrays)](TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames) { for (int32 i = 0; i < NumSpeakers; ++i) { TArrayView<float> DstChannel = MakeArrayView(Dst[i],NumFrames); FMemory::Memzero(DstChannel.GetData(), DstChannel.NumBytes()); // Decoder is MixIn. DecodeMonoAmbisonicMixIn(Src, DstChannel, Gains[i]); } }
```

<a id="sym-1178398"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0602

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 152 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0602(TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames)
```

Лямбда AST · строки 152–159

```
151 Захват лямбды — [NumSpeakers = InToType.NumChannels(), Gains = MoveTemp(AllChannelGainArrays)]
153 Цикл — for (int32 i = 0; i < NumSpeakers; ++i)
155   Объявляет — TArrayView<float> DstChannel = MakeArrayView(Dst[i],NumFrames);
156   Вызывает FMemory::Memzero(DstChannel.GetData(), DstChannel.NumBytes())
157   Вызывает DecodeMonoAmbisonicMixIn(Src, DstChannel, Gains[i])
```

<a id="sym-1178399"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 163 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFromType,const FSoundfield & InToType,const FParams & InParams)
```

AST · строки 163–195

```
166 Если (&InToType == &InFromType)
169   Возвращает [](TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames) { for (int32 i = 0; i < InSrc.Num(); ++i) { FMemory::Memcpy(InDst[i], InSrc[i], sizeof(float) * NumFrames); } }
178 Объявляет — const int32 NumChannelsToCopy = FMath::Min(InToType.NumChannels(), InFromType.NumChannels());
179 Возвращает [NumChannelsToCopy](TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames) { checkSlow(InSrc.Num() >= NumChannelsToCopy); checkSlow(InDst.Num() >= NumChannelsToCopy); // Copy as many channels as destination will hold. for (int32 i = 0; i < NumChannelsToCopy; ++i) { FMemory::Memcpy(InDst[i], InSrc[i], sizeof(float) * NumFrames); } // Zero unwritten channels. for (int32 i = NumChannelsToCopy; i < InDst.Num(); ++i) { FMemory::Memzero(InDst[i], sizeof(float) * NumFrames); } }
```

<a id="sym-1178400"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0702

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 170 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0702(TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames)
```

Лямбда AST · строки 170–175

```
169 Захват лямбды — []
171 Цикл — for (int32 i = 0; i < InSrc.Num(); ++i)
173   Вызывает FMemory::Memcpy(InDst[i], InSrc[i], sizeof(float) * NumFrames)
```

<a id="sym-1178401"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0802

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 180 · function

```
Audio::ChannelAgnosticTranscoder::GetTranscoder::__anon56b0d89b0802(TArrayView<const float*> InSrc, TArrayView<float*> InDst, const int32 NumFrames)
```

Лямбда AST · строки 180–194

```
179 Захват лямбды — [NumChannelsToCopy]
181 Вызывает checkSlow(InSrc.Num() >= NumChannelsToCopy)
182 Вызывает checkSlow(InDst.Num() >= NumChannelsToCopy)
184 Цикл — for (int32 i = 0; i < NumChannelsToCopy; ++i)
186   Вызывает FMemory::Memcpy(InDst[i], InSrc[i], sizeof(float) * NumFrames)
190 Цикл — for (int32 i = NumChannelsToCopy; i < InDst.Num(); ++i)
192   Вызывает FMemory::Memzero(InDst[i], sizeof(float) * NumFrames)
```

<a id="sym-1178402"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 198 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFrom,const FComposite & InTo,const FParams &)
```

AST · строки 198–201

```
200 Возвращает {}
```

<a id="sym-1178403"></a>

## Audio::ChannelAgnosticTranscoder::GetCompositeToX

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 203 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetCompositeToX(const FComposite & InFrom,const FChannelTypeFamily & InTo,const FParams & InParams)
```

AST · строки 203–237

```
205 Операция — using FCoderInfo = TTuple<FComposite::FContainedType, FTranscoder>;
206 Объявляет — TArray<FCoderInfo> Coders;
207 Вызывает Coders.Reserve(InFrom.NumTypes())
208 Цикл — for (int32 i = 0; i < InFrom.NumTypes(); ++i)
210   Объявляет — const FComposite::FContainedType* Contained = InFrom.GetType(i);
211   Объявляет — const FChannelTypeFamily* ContainedFrom = GetChannelRegistry().FindChannel(Contained->Type);
212   Если (ensure(ContainedFrom))
214     Вызывает Coders.Emplace( *Contained, FTranscoderResolver::Resolve(*ContainedFrom, InParams) )
221 Возвращает [Coders](TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames) { for (const FCoderInfo& i : Coders) { // Pull out stuff from tuple. const int32 CompositeChannelOffset = i.Get<0>().Offset; const int32 CompositeNumChannels = i.Get<0>().Count; const FTranscoder& Coder = i.Get<1>(); // Slice SRC info just what this composite item should see const TArrayView<const float*> SrcSlice = Src.Slice(CompositeChannelOffset, CompositeNumChannels); // Execute. Coder(SrcSlice, Dst, NumFrames); } }
```

<a id="sym-1178404"></a>

## Audio::ChannelAgnosticTranscoder::GetCompositeToX::__anon56b0d89b0902

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 222 · function

```
Audio::ChannelAgnosticTranscoder::GetCompositeToX::__anon56b0d89b0902(TArrayView<const float*> Src, TArrayView<float*> Dst, const int32 NumFrames)
```

Лямбда AST · строки 222–236

```
221 Захват лямбды — [Coders]
223 Перебор — for (const FCoderInfo& i : Coders)
226   Объявляет — const int32 CompositeChannelOffset = i.Get<0>().Offset;
227   Объявляет — const int32 CompositeNumChannels = i.Get<0>().Count;
228   Объявляет — const FTranscoder& Coder = i.Get<1>();
231   Объявляет — const TArrayView<const float*> SrcSlice = Src.Slice(CompositeChannelOffset, CompositeNumChannels);
234   Вызывает Coder(SrcSlice, Dst, NumFrames)
```

<a id="sym-1178405"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 240 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FSoundfield & InTo,const FParams & InParams)
```

Возвращает результат GetCompositeToX с аргументами InFrom, InTo, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает GetCompositeToX(InFrom, InTo, InParams)
```

<a id="sym-1178406"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 245 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FComposite & InTo,const FParams & InParams)
```

Возвращает результат GetCompositeToX с аргументами InFrom, InTo, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает GetCompositeToX(InFrom, InTo, InParams)
```

<a id="sym-1178407"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 251 · function

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FDiscrete & InTo,const FParams & InParams)
```

Возвращает результат GetCompositeToX с аргументами InFrom, InTo, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает GetCompositeToX(InFrom, InTo, InParams)
```

<a id="sym-1178408"></a>

## Audio::ChannelAgnosticTranscoder::TranslateGainMatrix

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 256 · function

```
void Audio::ChannelAgnosticTranscoder::TranslateGainMatrix(const TArrayView<float> & InGainMatrix,const int32 InNumInputChannels,const int32 InNumOutputChannels,const TArrayView<const ESpeakerShortNames> & InOldOrder,const TArrayView<const ESpeakerShortNames> & InNewOrder,TArray<float> & OutGains)
```

AST · строки 256–298

```
264 Вызывает check(InOldOrder.Num() >= InNumInputChannels && InOldOrder.Num() >= InNumOutputChannels)
266 Вызывает OutGains.SetNumZeroed(InNumOutputChannels*InNumInputChannels)
269 Объявляет — int32 Lookup[static_cast<int32>(ESpeakerShortNames::NumChannels)];
270 Перебор — for (int32& L : Lookup)
272   Записывает в L значение INDEX_NONE
275 Цикл — for (int32 i = 0; i < InOldOrder.Num(); ++i)
277   Записывает в Lookup[static_cast<int32>(InOldOrder[i])] значение InNewOrder.IndexOfByKey(InOldOrder[i])
281 Цикл — for (int32 InputChannelIndex=0; InputChannelIndex < InNumInputChannels; ++InputChannelIndex)
284   Объявляет — const ESpeakerShortNames OldIn = InOldOrder[InputChannelIndex];
285   Если (const int32 NewIn = Lookup[static_cast<int32>(OldIn)]; NewIn != INDEX_NONE)
287     Цикл — for (int32 OutputChannelIndex=0; OutputChannelIndex < InNumOutputChannels; ++OutputChannelIndex)
289       Объявляет — const ESpeakerShortNames OldOut = InOldOrder[OutputChannelIndex];
290       Если (const int32 NewOut = Lookup[static_cast<int32>(OldOut)]; NewOut != INDEX_NONE)
292         Записывает в OutGains[(NewIn * InNumOutputChannels) + NewOut] значение InGainMatrix[(InputChannelIndex * InNumOutputChannels) + OutputChannelIndex]
```

<a id="sym-1178409"></a>

## Audio::ChannelAgnosticTranscoder::ChoosePanner

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 300 · function

```
const IDiscretePanner * Audio::ChannelAgnosticTranscoder::ChoosePanner(const FDiscreteChannelTypeFamily & InFrom,const FDiscreteChannelTypeFamily & InTo)
```

Возвращает результат InTo.GetPanner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–305

```
304 Возвращает InTo.GetPanner()
```

<a id="sym-1178410"></a>

## Audio::MakeGainMatrixFrom

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 309 · function

```
bool Audio::MakeGainMatrixFrom(const FDiscreteChannelTypeFamily & InSrc,const FDiscreteChannelTypeFamily & InDst,TArray<float> & OutMatrix)
```

AST · строки 309–390

```
318 Объявляет — TSet<FName> MixedChannels;
319 Объявляет — const int32 NumDstChannels = InDst.NumChannels();
320 Объявляет — const int32 NumSrcChannels = InSrc.NumChannels();
321 Вызывает OutMatrix.SetNumZeroed(NumSrcChannels*NumDstChannels)
322 Объявляет — const TArray<FDiscreteChannelTypeFamily::FSpeaker>& SrcOrder = InSrc.GetSpeakerOrder();
326 Если (const IDiscretePanner* Panner = ChannelAgnosticTranscoder::ChoosePanner(InSrc, InDst))
329   Цикл — for (int32 SrcIndex = 0; SrcIndex < NumSrcChannels; ++SrcIndex)
331     Объявляет — const FDiscreteChannelTypeFamily::FSpeaker& SrcSpeaker = SrcOrder[SrcIndex];
332     Объявляет — const IDiscretePanner::FInputParams Params { .AzimuthDegrees = SrcSpeaker.AzimuthDegrees, .ElevationDegrees = SrcSpeaker.ElevationDegrees, .bAllowAzimuthMirroring = true };
337     Объявляет — IDiscretePanner::FOutputParams Output;
338     Если (Panner->ComputeGains(Params,Output) )
340       Объявляет — const int32 RowOffset = SrcIndex * NumDstChannels;
341       Если (Output.Results.Num() > 0)
343         Вызывает MixedChannels.Add(SrcSpeaker.ID)
347       Цикл — for (int32 i = 0; i < Output.Results.Num(); ++i)
349         Объявляет — const IDiscretePanner::FPanResult& Result = Output.Results[i];
350         Если (const int32 DstChannelIndex = Result.ChannelIndex; DstChannelIndex != INDEX_NONE)
352           Записывает в OutMatrix[RowOffset + DstChannelIndex] значение Result.Gain
360 Если (MixedChannels.Num() != InSrc.NumChannels())
362   Цикл — for (int32 SrcIndex = 0; SrcIndex < NumSrcChannels; ++SrcIndex)
364     Объявляет — const int32 RowOffset = SrcIndex * NumDstChannels;
365     Объявляет — const FDiscreteChannelTypeFamily::FSpeaker& SrcSpeaker = SrcOrder[SrcIndex];
366     Если (MixedChannels.Contains(SrcSpeaker.ID))
368       Переходит к следующей итерации — continue;
372     Если (!SrcSpeaker.bIsSpatialized)
375       Если (const int32 IndexOf = InDst.GetSpeakerOrder().IndexOfByPredicate( [&SrcSpeaker](const FDiscreteChannelTypeFamily::FSpeaker& In) -> bool { return In.ID == SrcSpeaker.ID; }); IndexOf != INDEX_NONE)
381         Записывает в OutMatrix[RowOffset + IndexOf] значение 1.0f
382         Вызывает MixedChannels.Add(SrcSpeaker.ID)
389 Возвращает !MixedChannels.IsEmpty()
```

<a id="sym-1178411"></a>

## Audio::MakeGainMatrixFrom::__anon56b0d89b0a02

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTranscoding.cpp, строка 377 · function

```
bool Audio::MakeGainMatrixFrom::__anon56b0d89b0a02(const FDiscreteChannelTypeFamily::FSpeaker& In)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [&SrcSpeaker]
378 Возвращает In.ID == SrcSpeaker.ID
```

<a id="sym-1178412"></a>

## Audio::FChannelAgnosticType::GetDefaultAllocator

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 10 · function

```
FSimpleAllocBase & Audio::FChannelAgnosticType::GetDefaultAllocator()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FSimpleHeapAllocator Allocator;
13 Возвращает Allocator
```

<a id="sym-1178413"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 16 · function

```
Audio::FChannelAgnosticType::FChannelAgnosticType(const TRetainedRef<const FChannelTypeFamily> InType,const int32 InNumFrames,FSimpleAllocBase * InAllocator)
```

AST · строки 16–19

```
17 Инициализирует — : FChannelAgnosticType(InType, InNumFrames, InType.Get().NumChannels(), InAllocator)
18 Пустое тело функции.
```

<a id="sym-1178414"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 21 · function

```
Audio::FChannelAgnosticType::FChannelAgnosticType(const TRetainedRef<const FChannelTypeFamily> InType,const int32 InNumFrames,const int32 InNumChannels,FSimpleAllocBase * InAllocator)
```

AST · строки 21–30

```
22 Инициализирует — : Buffer(InNumFrames * InNumChannels, InAllocator) , Type(&InType.Get()) // FChannelTypeFamily objects are registry-owned with static lifetime; raw pointer is safe and enables copyability. , NumFramesPrivate(InNumFrames) , NumChannelsPrivate(InNumChannels)
27 Вызывает check(Type)
28 Вызывает check(NumChannelsPrivate > 0)
29 Вызывает check(Type->NumChannels() == InNumChannels || (Type->NumChannels() == 0 && InNumChannels > 0))
```

<a id="sym-1178415"></a>

## Audio::FChannelAgnosticType::IsA

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 32 · function

```
bool Audio::FChannelAgnosticType::IsA(const FChannelAgnosticType & InOther) const
```

AST · строки 32–37

```
34 Вызывает check(Type)
35 Вызывает check(InOther.Type)
36 Возвращает Type->IsA(InOther.Type)
```

<a id="sym-1178416"></a>

## Audio::FChannelAgnosticType::IsA

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 39 · function

```
bool Audio::FChannelAgnosticType::IsA(const FName & InTypeName) const
```

AST · строки 39–43

```
41 Вызывает check(Type)
42 Возвращает Type->IsA(InTypeName)
```

<a id="sym-1178417"></a>

## Audio::FChannelAgnosticType::GetTypeName

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 45 · function

```
const FName & Audio::FChannelAgnosticType::GetTypeName() const
```

Границы Ctags · строки 45–49

```
47 Вызывает check(Type)
48 Возвращает Type->GetName()
```

<a id="sym-1178418"></a>

## Audio::FChannelAgnosticType::Zero

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticType.cpp, строка 51 · function

```
void Audio::FChannelAgnosticType::Zero()
```

AST · строки 51–54

```
53 Вызывает FMemory::Memzero(Buffer.GetView().GetData(), Buffer.GetView().NumBytes())
```

<a id="sym-1178419"></a>

## Audio::Interleave

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 13 · function

```
void Audio::Interleave(const TArrayView<const float> InMultiMono,const int32 InNumChannels,const TArrayView<float> OutInterleaved)
```

AST · строки 13–30

```
15 Вызывает check(InNumChannels > 0)
16 Вызывает checkSlow(InMultiMono.Num() <= OutInterleaved.Num())
18 Объявляет — float* Dst = OutInterleaved.GetData();
19 Объявляет — const float* Src = InMultiMono.GetData();
20 Объявляет — const int32 NumFrames = InMultiMono.Num() / InNumChannels;
21 Вызывает checkSlow(InMultiMono.Num() % InNumChannels == 0)
23 Цикл — for(int32 Frame = 0; Frame < NumFrames; ++Frame)
25   Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
27     Записывает в *Dst++ значение Src[NumFrames * Channel + Frame]
```

<a id="sym-1178420"></a>

## Audio::FChannelAgnosticUtils::FindChannelMaskFromAudioMixerNumChannels

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 32 · function

```
TOptional<uint32> Audio::FChannelAgnosticUtils::FindChannelMaskFromAudioMixerNumChannels(const int32 InNumChannels)
```

Возвращает результат WavFormatUtils::NumChannelsToCommonChannelMask с аргументами InNumChannels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает WavFormatUtils::NumChannelsToCommonChannelMask(InNumChannels)
```

<a id="sym-1178421"></a>

## Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 37 · function

```
bool Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels(const TArray<FName> & InIds,TArray<ESpeakerShortNames> & OutShortNames)
```

AST · строки 37–51

```
39 Объявляет — bool bResult = true;
40 Вызывает OutShortNames.Reset()
41 Вызывает Algo::Transform(InIds, OutShortNames, [&bResult](const FName InName) -> ESpeakerShortNames { if (TOptional<ESpeakerShortNames> Enum = NameToShortSpeakerName(InName); Enum.IsSet()) { return *Enum; } bResult = false; return ESpeakerShortNames::Unknown; })
50 Возвращает bResult
```

<a id="sym-1178422"></a>

## Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels::__anon38cbc2f20102

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 42 · function

```
ESpeakerShortNames Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels::__anon38cbc2f20102(const FName InName)
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — [&bResult]
43 Если (TOptional<ESpeakerShortNames> Enum = NameToShortSpeakerName(InName); Enum.IsSet())
45   Возвращает *Enum
47 Записывает в bResult значение false
48 Возвращает ESpeakerShortNames::Unknown
```

<a id="sym-1178423"></a>

## Audio::FChannelAgnosticUtils::Interleave

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 54 · function

```
void Audio::FChannelAgnosticUtils::Interleave(const FChannelAgnosticType & In,const TArrayView<float> Out)
```

AST · строки 54–57

```
56 Вызывает Audio::Interleave(In.Buffer.GetView(), In.NumChannels(), Out)
```

<a id="sym-1178424"></a>

## Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels

Source/Runtime/AudioChannelAgnosticCore/Private/ChannelAgnostic/ChannelAgnosticTypeUtils.cpp, строка 59 · function

```
TSharedPtr<const FDiscreteChannelTypeFamily> Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(const int32 InNumChannels)
```

AST · строки 59–67

```
61 Объявляет — const TOptional<uint32> Mask = FindChannelMaskFromAudioMixerNumChannels(InNumChannels);
62 Если (!Mask.IsSet())
64   Возвращает {}
66 Возвращает GetChannelRegistry().FindDiscreteChannelFromBitMask(*Mask)
```

<a id="sym-1178425"></a>

## Audio::ChannelTypeFamilyPrivate::MakePrettyString

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 16 · function

```
FString Audio::ChannelTypeFamilyPrivate::MakePrettyString(const TArray<FDiscreteChannelTypeFamily::FSpeaker> & InSpeakers)
```

AST · строки 16–23

```
18 Возвращает FString::JoinBy(InSpeakers,TEXT(", "), [](FDiscreteChannelTypeFamily::FSpeaker InSpeaker) -> FString { return FString::Printf(TEXT("[Name=%s,Az=%2.2f, El=%2.2f]"), *InSpeaker.ID.ToString(), InSpeaker.AzimuthDegrees, InSpeaker.ElevationDegrees); })
```

<a id="sym-1178426"></a>

## Audio::ChannelTypeFamilyPrivate::MakePrettyString::__anonf622769e0102

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 19 · function

```
FString Audio::ChannelTypeFamilyPrivate::MakePrettyString::__anonf622769e0102(FDiscreteChannelTypeFamily::FSpeaker InSpeaker)
```

Лямбда AST · строки 19–22

```
18 Захват лямбды — []
20 Возвращает FString::Printf(TEXT("[Name=%s,Az=%2.2f, El=%2.2f]"), *InSpeaker.ID.ToString(), InSpeaker.AzimuthDegrees, InSpeaker.ElevationDegrees)
```

<a id="sym-1178427"></a>

## Audio::FChannelRegistryImpl::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 33 · prototype

```
Audio::FChannelRegistryImpl::UE_NONCOPYABLE(FChannelRegistryImpl)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178428"></a>

## Audio::FChannelRegistryImpl::FChannelRegistryImpl

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 34 · prototype

```
Audio::FChannelRegistryImpl::FChannelRegistryImpl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178429"></a>

## Audio::FChannelRegistryImpl::~FChannelRegistryImpl

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 35 · prototype

```
Audio::FChannelRegistryImpl::~FChannelRegistryImpl()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178430"></a>

## Audio::FChannelRegistryImpl::RegisterType

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 37 · function

```
bool Audio::FChannelRegistryImpl::RegisterType(const FName & InUniqueName,TUniquePtr<FTypeFamily> && InType)
```

AST · строки 37–74

```
39 Объявляет — static const FName ChannelTypeName = TEXT("Cat");
40 Объявляет — const FTypeFamily* Type = FindTypeInternal(ChannelTypeName);
41 Если (InUniqueName != ChannelTypeName)
43   Если (!Type)
46     Вызывает checkNoEntry()
47     Возвращает false
51 Если (Type && !InType->IsA(Type))
54   Возвращает false
58 Если (Types.Find(InUniqueName) != nullptr)
60   Возвращает false
64 Объявляет — TSharedRef<FChannelTypeFamily> Ref(static_cast<FChannelTypeFamily*>(InType.Release()));
67 Вызывает check(Types.Find(InUniqueName) == nullptr)
68 Вызывает Types.Emplace(InUniqueName,MoveTemp(Ref))
71 Вызывает BuildDiscreteBitmaskLookupMap()
73 Возвращает true
```

<a id="sym-1178431"></a>

## Audio::FChannelRegistryImpl::UnregisterType

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 75 · function

```
bool Audio::FChannelRegistryImpl::UnregisterType(const FName & InUniqueName)
```

AST · строки 75–101

```
77 Если (TSharedRef<const FChannelTypeFamily>* Found = Types.Find(InUniqueName))
79   Объявляет — const TSharedPtr<const FChannelTypeFamily> Removed(*Found);
80   Вызывает Types.Remove(InUniqueName)
81   Объявляет — TSet<FName> Dependencies;
82   Перебор — for (auto i : Types)
84     Если (i.Value->GetParent() && i.Value->GetParent() == Removed.Get())
86       Вызывает Dependencies.Add(i.Key)
91   Перебор — for (const FName i : Dependencies)
93     Вызывает UnregisterType(i)
97   Вызывает BuildDiscreteBitmaskLookupMap()
98   Возвращает true
100 Возвращает false
```

<a id="sym-1178432"></a>

## Audio::FChannelRegistryImpl::FindTypeInternal

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 103 · function

```
const FTypeFamily * Audio::FChannelRegistryImpl::FindTypeInternal(const FName InUniqueName) const
```

AST · строки 103–110

```
105 Если (const TSharedRef<const FChannelTypeFamily>* Found = Types.Find(InUniqueName))
107   Возвращает &(Found->Get())
109 Возвращает nullptr
```

<a id="sym-1178433"></a>

## Audio::FChannelRegistryImpl::GetAllChannelFormats

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 112 · function

```
TArray<TSharedRef<const FChannelTypeFamily>> Audio::FChannelRegistryImpl::GetAllChannelFormats() const
```

AST · строки 112–117

```
114 Объявляет — TArray<TSharedRef<const FChannelTypeFamily>> AllFormats;
115 Вызывает Types.GenerateValueArray(AllFormats)
116 Возвращает AllFormats
```

<a id="sym-1178434"></a>

## Audio::FChannelRegistryImpl::FindAllFamily

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 119 · function

```
TArray<TSharedRef<const FChannelTypeFamily>> Audio::FChannelRegistryImpl::FindAllFamily(const FName InFamilyName) const
```

AST · строки 119–128

```
121 Объявляет — TArray<TSharedRef<const FChannelTypeFamily>> Matches;
122 Объявляет — const TArray<TSharedRef<const FChannelTypeFamily>> AllFormats = GetAllChannelFormats();
123 Вызывает Algo::CopyIf(AllFormats, Matches, [&InFamilyName](const TSharedRef<const FChannelTypeFamily>& i) -> bool { return i->GetFamilyName() == InFamilyName; })
127 Возвращает Matches
```

<a id="sym-1178435"></a>

## Audio::FChannelRegistryImpl::FindAllFamily::__anonf622769e0202

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 124 · function

```
bool Audio::FChannelRegistryImpl::FindAllFamily::__anonf622769e0202(const TSharedRef<const FChannelTypeFamily>& i)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&InFamilyName]
125 Возвращает i->GetFamilyName() == InFamilyName
```

<a id="sym-1178436"></a>

## Audio::FChannelRegistryImpl::BuildDiscreteBitmaskLookupMap

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 130 · function

```
void Audio::FChannelRegistryImpl::BuildDiscreteBitmaskLookupMap()
```

AST · строки 130–152

```
132 Вызывает ChannelBitMaskToDiscreteLookupMap.Reset()
133 Объявляет — const TArray<TSharedRef<const FChannelTypeFamily>> AllDiscrete = FindAllFamily(FDiscreteChannelTypeFamily::GetFamilyTypeName());
134 Перебор — for (const TSharedRef<const FChannelTypeFamily>& i : AllDiscrete)
136   Объявляет — TSharedRef<const FDiscreteChannelTypeFamily> Discrete = StaticCastSharedRef<const FDiscreteChannelTypeFamily>(i);
137   Если (Discrete->IsAbstract())
139     Переходит к следующей итерации — continue;
143   Если (TArray<ESpeakerShortNames> Channels; FChannelAgnosticUtils::ChannelIdToShortMixerChannels(Discrete->GetSpeakerIds(), Channels))
145     Если (const uint32 BitMask = ShortNamesToChannelMask(Channels); BitMask != 0)
147       Вызывает ensure(!ChannelBitMaskToDiscreteLookupMap.Contains(BitMask))
148       Вызывает ChannelBitMaskToDiscreteLookupMap.Emplace(BitMask, Discrete)
```

<a id="sym-1178437"></a>

## Audio::FChannelRegistryImpl::FindDiscreteChannelFromBitMask

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 153 · function

```
const TSharedPtr<const FDiscreteChannelTypeFamily> Audio::FChannelRegistryImpl::FindDiscreteChannelFromBitMask(const uint32 InChannelMask) const
```

AST · строки 153–163

```
156 Если (const TSharedRef<const FDiscreteChannelTypeFamily>* Found = ChannelBitMaskToDiscreteLookupMap.Find(InChannelMask))
158   Возвращает Found->ToSharedPtr()
162 Возвращает {}
```

<a id="sym-1178438"></a>

## Audio::FSoundfieldChannelTypeFamily::OrderToNumChannels

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 166 · function

```
int32 Audio::FSoundfieldChannelTypeFamily::OrderToNumChannels(const int32 InOrder)
```

Возвращает результат FSphericalHarmonicCalculator::OrderToNumChannels с аргументами InOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FSphericalHarmonicCalculator::OrderToNumChannels(InOrder)
```

<a id="sym-1178439"></a>

## Audio::FSoundfieldChannelTypeFamily::GetChannelName

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 171 · function

```
TOptional<FChannelTypeFamily::FChannelName> Audio::FSoundfieldChannelTypeFamily::GetChannelName(const int32 InChannelIndex) const
```

AST · строки 171–187

```
173 Если (InChannelIndex < 0)
175   Возвращает {}
178 Объявляет — int32 OrderNum=0;
179 Объявляет — int32 DegreeNum=0;
180 Вызывает FSphericalHarmonicCalculator::IndexToOrderAndDegree(InChannelIndex, OrderNum, DegreeNum)
181 Объявляет — const FName ChannelName = *FString::Printf(TEXT("ACN %d"), InChannelIndex);
182 Возвращает FChannelName { .Name = ChannelName, .FriendlyName = FString::Printf(TEXT("ACN=%d, Order=%d, Degree=%d"), InChannelIndex, Order, DegreeNum) }
```

<a id="sym-1178440"></a>

## Audio::GetChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 190 · function

```
IChannelTypeRegistry & Audio::GetChannelRegistry()
```

Границы Ctags · строки 190–194

```
192 Объявляет — static FChannelRegistryImpl Registry;
193 Возвращает Registry
```

<a id="sym-1178441"></a>

## Audio::FChannelTypeFamily::FChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 196 · function

```
Audio::FChannelTypeFamily::FChannelTypeFamily(const FName & InUniqueName,const FName & InFamilyTypeName,const int32 InNumChannels,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const bool InbIsParentsDefault,const bool InbIsAbstract)
```

AST · строки 196–218

```
204 Инициализирует — : Super(InUniqueName, InParentType, InFriendlyName) , bIsAbstract(InbIsAbstract) , bIsParentsDefault(InbIsParentsDefault) , NumChannelsPrivate(InNumChannels) , FamilyType(InFamilyTypeName)
210 Вызывает check(InNumChannels >= 0)
211 Вызывает check(!InUniqueName.IsNone())
212 Если (bIsParentsDefault)
214   Вызывает check(InParentType)
215   Вызывает check(InParentType->DefaultChild == nullptr)
216   Записывает в InParentType->DefaultChild значение this
```

<a id="sym-1178442"></a>

## Audio::FDiscreteChannelTypeFamily::FDiscreteChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 220 · function

```
Audio::FDiscreteChannelTypeFamily::FDiscreteChannelTypeFamily(const FName & InUniqueName,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const TArray<FSpeaker> & InOrder,const bool bIsParentsDefault,const bool bIsAbstract)
```

AST · строки 220–226

```
221 Инициализирует — : Super(InUniqueName, GetFamilyTypeName(), InOrder.Num(), InParentType, InFriendlyName, bIsParentsDefault, bIsAbstract) , Order(InOrder) , Panner(MakePanner(InOrder))
225 Вызывает checkf(InParentType, TEXT("Type=%s, Has a Null Parent"), *GetName().ToString())
```

<a id="sym-1178443"></a>

## Audio::FDiscreteChannelTypeFamily::~FDiscreteChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 228 · function

```
Audio::FDiscreteChannelTypeFamily::~FDiscreteChannelTypeFamily()
```

AST · строки 228–231

```
229 Пустое тело функции.
```

<a id="sym-1178444"></a>

## Audio::FDiscreteChannelTypeFamily::GetChannelName

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 233 · function

```
TOptional<FChannelTypeFamily::FChannelName> Audio::FDiscreteChannelTypeFamily::GetChannelName(const int32 InChannelIndex) const
```

AST · строки 233–248

```
235 Вызывает check(InChannelIndex >= 0 && InChannelIndex < NumChannels())
236 Если (Order.IsValidIndex(InChannelIndex))
238   Объявляет — const FName SpeakerId = Order[InChannelIndex].ID;
239   Возвращает { // Optional. { .Name = SpeakerId, .FriendlyName = SpeakerId.ToString() } }
247 Возвращает {}
```

<a id="sym-1178445"></a>

## Audio::FDiscreteChannelTypeFamily::MakePanner

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 250 · function

```
TUniquePtr<IDiscretePanner> Audio::FDiscreteChannelTypeFamily::MakePanner(const TArray<FSpeaker> & InOrder)
```

AST · строки 250–278

```
253 Объявляет — TArray<IDiscretePanner::FSpeaker> Speakers;
254 Цикл — for (int32 Channel = 0; Channel < InOrder.Num(); Channel++)
256   Объявляет — const FSpeaker& Speaker = InOrder[Channel];
260   Если (Speaker.bIsSpatialized)
262     Объявляет — IDiscretePanner::FSpeaker PannerSpeaker { .AzimuthDegrees = Speaker.AzimuthDegrees, .ElevationDegrees = Speaker.ElevationDegrees, .ChannelID = Speaker.ID, .ChannelIndex = Channel };
269     Вызывает Speakers.Add(PannerSpeaker)
273 Если (Speakers.Num() > 0)
275   Возвращает MakeUnique<FVBap2D>(Speakers)
277 Возвращает {}
```

<a id="sym-1178446"></a>

## Audio::RegisterCatBaseClassesWithChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 281 · function

```
void Audio::RegisterCatBaseClassesWithChannelRegistry(IChannelTypeRegistry & Registry)
```

AST · строки 281–313

```
284 Вызывает Registry.RegisterType(TEXT("Cat"), MakeUnique<FChannelTypeFamily>(TEXT("Cat"), TEXT("Cat"), 0, nullptr, TEXT("Base Cat"), false, true))
285 Объявляет — FChannelTypeFamily* BaseCat = Registry.FindChannel(TEXT("Cat"));
286 Вызывает check(BaseCat)
288 Вызывает Registry.RegisterType( TEXT("Cat:Discrete"), MakeUnique<FDiscreteChannelTypeFamily>( TEXT("Cat:Discrete"), BaseCat, TEXT("Discrete Channel Format"), TArray<FDiscreteChannelTypeFamily::FSpeaker>(), true, true) )
298 Вызывает Registry.RegisterType( TEXT("Cat:Soundfield"), MakeUnique<FSoundfieldChannelTypeFamily>( TEXT("Cat:Soundfield"), 0, BaseCat, TEXT("Soundfield Format"), false, true))
306 Вызывает Registry.RegisterType( TEXT("Cat:Composite"), MakeUnique<FCompositeChannelTypeFamily>( TEXT("Cat:Composite"), BaseCat, TEXT("Composite Format"), false))
```

<a id="sym-1178447"></a>

## Audio::UnregisterCatBaseClassesWithChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 315 · function

```
void Audio::UnregisterCatBaseClassesWithChannelRegistry(IChannelTypeRegistry & Registry)
```

AST · строки 315–322

```
318 Вызывает Registry.UnregisterType(TEXT("Cat"))
319 Вызывает Registry.UnregisterType(TEXT("Cat:Discrete"))
320 Вызывает Registry.UnregisterType(TEXT("Cat:Soundfield"))
321 Вызывает Registry.UnregisterType(TEXT("Cat:Composite"))
```

<a id="sym-1178448"></a>

## LexToString

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 327 · function

```
const TCHAR * LexToString(const ESpeakerShortNames InSpeaker)
```

AST · строки 327–354

```
330 Операция — #define CASE_AND_STRING(X) case ESpeakerShortNames::X: return TEXT(#X)
332 Объявляет — using enum ESpeakerShortNames;
333 Выбор ветви — switch (InSpeaker)
335   Вызывает CASE_AND_STRING(FL)
336   Вызывает CASE_AND_STRING(FR)
337   Вызывает CASE_AND_STRING(FC)
338   Вызывает CASE_AND_STRING(LFE)
339   Вызывает CASE_AND_STRING(FLC)
340   Вызывает CASE_AND_STRING(FRC)
341   Вызывает CASE_AND_STRING(SL)
342   Вызывает CASE_AND_STRING(SR)
343   Вызывает CASE_AND_STRING(BL)
344   Вызывает CASE_AND_STRING(BR)
345   Вызывает CASE_AND_STRING(BC)
346   Вызывает CASE_AND_STRING(TFL)
347   Вызывает CASE_AND_STRING(TFR)
348   Вызывает CASE_AND_STRING(TBL)
349   Вызывает CASE_AND_STRING(TBR)
350   Ветка default
351     Выходит из ближайшего цикла или switch — break;
353 Возвращает TEXT("Unknown")
```

<a id="sym-1178449"></a>

## LexToName

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 355 · function

```
FName LexToName(const ESpeakerShortNames InSpeaker)
```

AST с фрагментами · строки 355–371

```
357 Операция — #define CASE_TO_CONST_FNAME(X)\ case X:\ {\ static const FName Name = LexToString(InSpeaker);\ return Name;\ }
363 Выбор ветви — switch (InSpeaker)
365   Вызывает FOREACH_ENUM_ESPEAKERSHORTNAMES(CASE_TO_CONST_FNAME)
366   Ветка default
367     Вызывает checkNoEntry()
369 Возвращает {}
370 Операция — #undef CASE_TO_CONST_FNAME
```

<a id="sym-1178450"></a>

## NameToShortSpeakerName

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 373 · function

```
TOptional<ESpeakerShortNames> NameToShortSpeakerName(const FName InName)
```

AST с фрагментами · строки 373–385

```
375 Операция — #define IF_FNAME_RETURN(X)\ {\ static const FName Name = LexToString(X);\ if (Name == InName) return X;\ }
380 Вызывает FOREACH_ENUM_ESPEAKERSHORTNAMES(IF_FNAME_RETURN)
381 Операция — #undef IF_FNAME_RETURN
384 Возвращает {}
```

<a id="sym-1178451"></a>

## ShortNamesToChannelMask

Source/Runtime/AudioChannelAgnosticCore/Private/TypeFamily/ChannelTypeFamily.cpp, строка 387 · function

```
uint32 ShortNamesToChannelMask(const TArray<ESpeakerShortNames> & InChannels)
```

AST · строки 387–395

```
389 Объявляет — uint32 ChannelMask = 0;
390 Перебор — for (const ESpeakerShortNames i : InChannels)
392   Обновляет ChannelMask операцией |= с 1 << static_cast<uint32>(i)
394 Возвращает ChannelMask
```

<a id="sym-1178452"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 33 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InFrom,const FDiscrete & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178389)

Комментарий исходника

```
Discrete-to-X
```

<a id="sym-1178453"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 34 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InFrom,const FSoundfield & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178394)

<a id="sym-1178454"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 35 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FDiscrete & InFrom,const FComposite & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178396)

<a id="sym-1178455"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 38 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFrom,const FSoundfield & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178399)

Комментарий исходника

```
Soundfield-to-X
```

<a id="sym-1178456"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 39 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFrom,const FDiscrete & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178397)

<a id="sym-1178457"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 40 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FSoundfield & InFrom,const FComposite & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178402)

<a id="sym-1178458"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 43 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FComposite & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178406)

Комментарий исходника

```
Composite-to-X
```

<a id="sym-1178459"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 44 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FDiscrete & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178407)

<a id="sym-1178460"></a>

## Audio::ChannelAgnosticTranscoder::GetTranscoder

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 45 · prototype

```
FTranscoder Audio::ChannelAgnosticTranscoder::GetTranscoder(const FComposite & InFrom,const FSoundfield & InTo,const FParams &)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178405)

<a id="sym-1178461"></a>

## Audio::TFromVisitor::TFromVisitor

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 55 · function

```
Audio::TFromVisitor::TFromVisitor(const TFromType & InFromType,const ChannelAgnosticTranscoder::FGetTranscoderParams & InParams,ChannelAgnosticTranscoder::FTranscoder & InTranscoder)
```

AST · строки 55–57

```
56 Инициализирует — : FromType(InFromType), Params(InParams), Transcoder(InTranscoder)
57 Пустое тело функции.
```

<a id="sym-1178462"></a>

## Audio::TFromVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 59 · function

```
void Audio::TFromVisitor::Visit(const FDiscreteChannelTypeFamily & InTo)
```

AST · строки 59–62

```
61 Записывает в Transcoder значение ChannelAgnosticTranscoder::GetTranscoder(FromType, InTo, Params)
```

<a id="sym-1178463"></a>

## Audio::TFromVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 63 · function

```
void Audio::TFromVisitor::Visit(const FSoundfieldChannelTypeFamily & InTo)
```

AST · строки 63–66

```
65 Записывает в Transcoder значение ChannelAgnosticTranscoder::GetTranscoder(FromType, InTo, Params)
```

<a id="sym-1178464"></a>

## Audio::TFromVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 67 · function

```
void Audio::TFromVisitor::Visit(const FCompositeChannelTypeFamily & InTo)
```

AST · строки 67–70

```
69 Записывает в Transcoder значение ChannelAgnosticTranscoder::GetTranscoder(FromType, InTo, Params)
```

<a id="sym-1178465"></a>

## Audio::FTranscoderResolver::FTranscoderResolver

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 77 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS Audio::FTranscoderResolver::FTranscoderResolver(const ChannelAgnosticTranscoder::FGetTranscoderParams & InParams)
```

AST · строки 77–77

```
77 Инициализирует — : Params(InParams)
77 Пустое тело функции.
```

<a id="sym-1178466"></a>

## Audio::FTranscoderResolver::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 78 · function

```
void Audio::FTranscoderResolver::Visit(const FDiscreteChannelTypeFamily & InFrom)
```

AST · строки 78–82

```
80 Объявляет — TFromVisitor Visitor(InFrom, Params, Result);
81 Вызывает Params.ToType.Accept(Visitor)
```

<a id="sym-1178467"></a>

## Audio::FTranscoderResolver::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 83 · function

```
void Audio::FTranscoderResolver::Visit(const FSoundfieldChannelTypeFamily & InFrom)
```

AST · строки 83–87

```
85 Объявляет — TFromVisitor Visitor(InFrom, Params, Result);
86 Вызывает Params.ToType.Accept(Visitor)
```

<a id="sym-1178468"></a>

## Audio::FTranscoderResolver::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 88 · function

```
void Audio::FTranscoderResolver::Visit(const FCompositeChannelTypeFamily & InFrom)
```

AST · строки 88–92

```
90 Объявляет — TFromVisitor Visitor(InFrom, Params, Result);
91 Вызывает Params.ToType.Accept(Visitor)
```

<a id="sym-1178469"></a>

## Audio::FTranscoderResolver::Resolve

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTranscoding.h, строка 95 · function

```
Audio::FTranscoderResolver::Resolve(const FChannelTypeFamily & FromType,const ChannelAgnosticTranscoder::FGetTranscoderParams & Params)
```

AST · строки 95–100

```
97 Объявляет — FTranscoderResolver Resolver(Params);
98 Вызывает FromType.Accept(Resolver)
99 Возвращает MoveTemp(Resolver.Result)
```

<a id="sym-1178470"></a>

## Audio::FChannelAgnosticType::GetDefaultAllocator

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 22 · prototype

```
Audio::FChannelAgnosticType::GetDefaultAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1178471"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 25 · prototype

```
Audio::FChannelAgnosticType::FChannelAgnosticType(const TRetainedRef<const FChannelTypeFamily> InType,const int32 InNumFrames,FSimpleAllocBase * InAllocator=& GetDefaultAllocator ())
```

[Разбор связанной реализации](symbols-1179.md#sym-1178413)

<a id="sym-1178472"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 35 · prototype

```
Audio::FChannelAgnosticType::FChannelAgnosticType(const TRetainedRef<const FChannelTypeFamily> InType,const int32 InNumFrames,const int32 InNumChannels,FSimpleAllocBase * InAllocator=& GetDefaultAllocator ())
```

[Разбор связанной реализации](symbols-1179.md#sym-1178414)

<a id="sym-1178473"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 38 · prototype

```
Audio::FChannelAgnosticType::FChannelAgnosticType(const FChannelAgnosticType & Other)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178474"></a>

## Audio::FChannelAgnosticType::FChannelAgnosticType

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 39 · prototype

```
Audio::FChannelAgnosticType::FChannelAgnosticType(FChannelAgnosticType && Other)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178475"></a>

## Audio::FChannelAgnosticType::operator =

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 40 · prototype

```
FChannelAgnosticType & Audio::FChannelAgnosticType::operator =(FChannelAgnosticType && Other)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1178476"></a>

## Audio::FChannelAgnosticType::operator =

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 41 · prototype

```
FChannelAgnosticType & Audio::FChannelAgnosticType::operator =(const FChannelAgnosticType & Other)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1178477"></a>

## Audio::FChannelAgnosticType::NumFrames

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 45 · function

```
Audio::FChannelAgnosticType::NumFrames() const
```

AST · строки 45–45

```
45 Возвращает NumFramesPrivate
```

<a id="sym-1178478"></a>

## Audio::FChannelAgnosticType::NumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 49 · function

```
Audio::FChannelAgnosticType::NumChannels() const
```

AST · строки 49–49

```
49 Возвращает NumChannelsPrivate
```

<a id="sym-1178479"></a>

## Audio::FChannelAgnosticType::GetChannel

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 53 · function

```
Audio::FChannelAgnosticType::GetChannel(const int32 InChannelIndex) const
```

AST · строки 53–58

```
55 Вызывает check(InChannelIndex >= 0 && InChannelIndex < NumChannelsPrivate)
56 Объявляет — const TArrayView<const float> AllChannels = Buffer.GetView();
57 Возвращает MakeArrayView(AllChannels.GetData() + (NumFramesPrivate * InChannelIndex), NumFramesPrivate)
```

<a id="sym-1178480"></a>

## Audio::FChannelAgnosticType::GetChannel

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 62 · function

```
Audio::FChannelAgnosticType::GetChannel(const int32 InChannelIndex)
```

AST · строки 62–66

```
64 Объявляет — const TArrayView<const float> ConstView = std::as_const(*this).GetChannel(InChannelIndex);
65 Возвращает MakeArrayView<float>(const_cast<float*>(ConstView.GetData()), ConstView.Num())
```

<a id="sym-1178481"></a>

## Audio::FChannelAgnosticType::IsA

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 69 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FChannelAgnosticType::IsA(const FChannelAgnosticType & InOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1178482"></a>

## Audio::FChannelAgnosticType::IsA

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 71 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FChannelAgnosticType::IsA(const FName & InTypeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1178483"></a>

## Audio::FChannelAgnosticType::GetTypeName

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 73 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FName & Audio::FChannelAgnosticType::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1178484"></a>

## Audio::FChannelAgnosticType::GetType

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 75 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FChannelTypeFamily & Audio::FChannelAgnosticType::GetType() const
```

Границы Ctags · строки 75–75

```
75 Возвращает *Type
```

<a id="sym-1178485"></a>

## Audio::FChannelAgnosticType::Zero

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 81 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FChannelAgnosticType::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1178486"></a>

## Audio::FChannelAgnosticType::GetRawMultiMono

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 89 · function

```
Audio::FChannelAgnosticType::GetRawMultiMono()
```

Возвращает результат Buffer.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Buffer.GetView()
```

<a id="sym-1178487"></a>

## Audio::FChannelAgnosticType::GetRawMultiMono

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticType.h, строка 99 · function

```
Audio::FChannelAgnosticType::GetRawMultiMono() const
```

Возвращает результат Buffer.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Buffer.GetView()
```

<a id="sym-1178488"></a>

## Audio::FChannelAgnosticUtils::FindChannelMaskFromAudioMixerNumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTypeUtils.h, строка 22 · prototype

```
Audio::FChannelAgnosticUtils::FindChannelMaskFromAudioMixerNumChannels(const int32 InNumChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178489"></a>

## Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTypeUtils.h, строка 25 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FChannelAgnosticUtils::ChannelIdToShortMixerChannels(const TArray<FName> & InIds,TArray<ESpeakerShortNames> & OutShortNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178490"></a>

## Audio::FChannelAgnosticUtils::Interleave

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTypeUtils.h, строка 28 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FChannelAgnosticUtils::Interleave(const FChannelAgnosticType & In,TArrayView<float> Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178491"></a>

## Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/ChannelAgnostic/ChannelAgnosticTypeUtils.h, строка 36 · prototype

```
Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(const int32 InNumChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178492"></a>

## Audio::TScratchBuffer::TScratchBuffer

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 17 · function

```
Audio::TScratchBuffer::TScratchBuffer(const int32 InNum,FSimpleAllocBase * InAllocator)
```

AST · строки 17–21

```
18 Инициализирует — : Allocator(InAllocator)
20 Вызывает DoAllocation(InNum)
```

<a id="sym-1178493"></a>

## Audio::TScratchBuffer::TScratchBuffer

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 23 · function

```
Audio::TScratchBuffer::TScratchBuffer(const TScratchBuffer & Other)
```

AST · строки 23–27

```
24 Инициализирует — : Allocator(Other.Allocator)
26 Записывает в *this значение Other
```

<a id="sym-1178494"></a>

## Audio::TScratchBuffer::TScratchBuffer

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 29 · function

```
Audio::TScratchBuffer::TScratchBuffer(TScratchBuffer && Other)
```

AST · строки 29–33

```
30 Инициализирует — : Allocator(Other.Allocator)
32 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1178495"></a>

## Audio::TScratchBuffer::operator =

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 35 · function

```
TScratchBuffer & Audio::TScratchBuffer::operator =(const TScratchBuffer & Other)
```

Границы Ctags · строки 35–53

```
37 Если (this != &Other)
40   Вызывает FreeAllocation()
43   Записывает в Allocator значение Other.Allocator
44   Вызывает DoAllocation(Other.Allocation.Num())
47   Если (Allocation.GetData() && Allocation.Num() > 0)
49     Вызывает FMemory::Memcpy(Allocation.GetData(), Other.Allocation.GetData(), Allocation.GetTypeSize() * Allocation.Num())
52 Возвращает *this
```

<a id="sym-1178496"></a>

## Audio::TScratchBuffer::operator =

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 57 · function

```
TScratchBuffer & Audio::TScratchBuffer::operator =(TScratchBuffer && Other)
```

Границы Ctags · строки 57–72

```
59 Если (this == &Other)
61   Возвращает *this
64 Вызывает FreeAllocation()
65 Записывает в Allocator значение Other.Allocator
66 Записывает в Allocation значение MoveTemp(Other.Allocation)
67 Записывает в LifetimeToken значение Other.LifetimeToken
70 Вызывает Other.Reset()
71 Возвращает *this
```

<a id="sym-1178497"></a>

## Audio::TScratchBuffer::~TScratchBuffer

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 74 · function

```
Audio::TScratchBuffer::~TScratchBuffer()
```

Передаёт управление FreeAllocation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FreeAllocation()
```

<a id="sym-1178498"></a>

## Audio::TScratchBuffer::IsValid

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 79 · function

```
bool Audio::TScratchBuffer::IsValid() const
```

AST · строки 79–82

```
81 Возвращает Allocator->GetCurrentLifetime() == LifetimeToken
```

<a id="sym-1178499"></a>

## Audio::TScratchBuffer::Num

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 84 · function

```
int32 Audio::TScratchBuffer::Num() const
```

AST · строки 84–88

```
86 Вызывает check(IsValid())
87 Возвращает Allocation.Num()
```

<a id="sym-1178500"></a>

## Audio::TScratchBuffer::GetView

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 90 · function

```
TArrayView<ValueType> Audio::TScratchBuffer::GetView()
```

AST · строки 90–94

```
92 Вызывает check(IsValid())
93 Возвращает MakeArrayView(Allocation.GetData(), Num())
```

<a id="sym-1178501"></a>

## Audio::TScratchBuffer::GetView

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 96 · function

```
TArrayView<const ValueType> Audio::TScratchBuffer::GetView() const
```

AST · строки 96–100

```
98 Вызывает check(IsValid())
99 Возвращает MakeArrayView(Allocation.GetData(), Num())
```

<a id="sym-1178502"></a>

## Audio::TScratchBuffer::Reset

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 103 · function

```
void Audio::TScratchBuffer::Reset()
```

AST · строки 103–107

```
105 Записывает в Allocation значение {}
106 Записывает в LifetimeToken значение -1
```

<a id="sym-1178503"></a>

## Audio::TScratchBuffer::DoAllocation

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 109 · function

```
void Audio::TScratchBuffer::DoAllocation(const int32 InNum)
```

AST · строки 109–121

```
111 Если (InNum > 0)
113   Вызывает check(Allocation.GetData() == nullptr)
114   Записывает в Allocation значение MakeArrayView<ValueType>( static_cast<ValueType*>(Allocator->Malloc(InNum * sizeof(ValueType))), InNum)
117   Вызывает check(Allocation.GetData() != nullptr)
118   Записывает в LifetimeToken значение Allocator->GetCurrentLifetime()
119   Вызывает FMemory::Memzero(Allocation.GetData(), Allocation.GetTypeSize() * Allocation.Num())
```

<a id="sym-1178504"></a>

## Audio::TScratchBuffer::FreeAllocation

Source/Runtime/AudioChannelAgnosticCore/Public/ScratchBuffer.h, строка 122 · function

```
void Audio::TScratchBuffer::FreeAllocation()
```

AST · строки 122–129

```
124 Если (Allocation.GetData() != nullptr)
126   Вызывает Allocator->Free(Allocation.GetData())
127   Записывает в Allocation значение {}
```

<a id="sym-1178505"></a>

## Audio::FSimpleAllocBase::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 14 · prototype

```
Audio::FSimpleAllocBase::UE_NONCOPYABLE(FSimpleAllocBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178506"></a>

## Audio::FSimpleAllocBase::FSimpleAllocBase

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 16 · prototype

```
Audio::FSimpleAllocBase::FSimpleAllocBase()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178507"></a>

## Audio::FSimpleAllocBase::~FSimpleAllocBase

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 18 · prototype

```
Audio::FSimpleAllocBase::~FSimpleAllocBase()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178508"></a>

## Audio::FSimpleAllocBase::Malloc

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 21 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void * Audio::FSimpleAllocBase::Malloc(const SIZE_T,const uint32 InAlignment=DEFAULT_ALIGNMENT)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178509"></a>

## Audio::FSimpleAllocBase::Free

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 23 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSimpleAllocBase::Free(void *)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178510"></a>

## Audio::FSimpleAllocBase::GetCurrentLifetime

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 25 · function

```
Audio::FSimpleAllocBase::GetCurrentLifetime() const
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-1178511"></a>

## Audio::FSimpleAllocBase::Reset

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 27 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSimpleAllocBase::Reset()
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1178512"></a>

## Audio::SimpleAllocBasePrivate::GetDefaultSizeToAlignment

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleAllocBase.h, строка 33 · function

```
uint32 Audio::SimpleAllocBasePrivate::GetDefaultSizeToAlignment(const uint32 InSize)
```

AST · строки 33–37

```
35 Вызывает check(InSize > 0)
36 Возвращает InSize >= 16 ? 16 : 8
```

<a id="sym-1178513"></a>

## Audio::FSimpleHeapAllocator::FSimpleHeapAllocator

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleHeapAllocator.h, строка 15 · prototype

```
Audio::FSimpleHeapAllocator::FSimpleHeapAllocator()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178514"></a>

## Audio::FSimpleHeapAllocator::Malloc

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleHeapAllocator.h, строка 17 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void * Audio::FSimpleHeapAllocator::Malloc(const SIZE_T InSizeBytes,const uint32 InAlignment=DEFAULT_ALIGNMENT)
```

Возвращает результат FMemory::Malloc с аргументами InSizeBytes, InAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FMemory::Malloc(InSizeBytes, InAlignment)
```

<a id="sym-1178515"></a>

## Audio::FSimpleHeapAllocator::Free

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleHeapAllocator.h, строка 22 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSimpleHeapAllocator::Free(void * InPtr)
```

Возвращает результат FMemory::Free с аргументами InPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FMemory::Free(InPtr)
```

<a id="sym-1178516"></a>

## Audio::FSimpleLinearAllocator::FSimpleLinearAllocator

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 16 · function

```
Audio::FSimpleLinearAllocator::FSimpleLinearAllocator(const TArrayView<uint8> InPage)
```

AST · строки 16–21

```
17 Инициализирует — : Page(InPage)
19 Вызывает check(InPage.Num() > 0)
20 Вызывает check(IsAligned(InPage.GetData(), SimpleAllocBasePrivate::GetDefaultSizeToAlignment(InPage.Num())))
```

<a id="sym-1178517"></a>

## Audio::FSimpleLinearAllocator::Malloc

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 24 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void * Audio::FSimpleLinearAllocator::Malloc(const SIZE_T InSizeBytes,const uint32 InAlignment=DEFAULT_ALIGNMENT)
```

AST · строки 24–38

```
26 Вызывает check(InSizeBytes > 0)
27 Объявляет — const uint32 Alignment = InAlignment == DEFAULT_ALIGNMENT ? SimpleAllocBasePrivate::GetDefaultSizeToAlignment(InSizeBytes) : InAlignment;
28 Объявляет — const uint32 AlignedNewTop = Align(Top, Alignment);
30 Если (AlignedNewTop + InSizeBytes <= Page.Num())
32   Записывает в Top значение AlignedNewTop
33   Объявляет — void* Ret = Page.GetData() + Top;
34   Обновляет Top операцией += с InSizeBytes
35   Возвращает Ret
37 Возвращает nullptr
```

<a id="sym-1178518"></a>

## Audio::FSimpleLinearAllocator::Free

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 41 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSimpleLinearAllocator::Free(void *)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1178519"></a>

## Audio::FSimpleLinearAllocator::GetCurrentLifetime

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 44 · function

```
Audio::FSimpleLinearAllocator::GetCurrentLifetime() const
```

AST · строки 44–47

```
46 Возвращает CurrentLifetime
```

<a id="sym-1178520"></a>

## Audio::FSimpleLinearAllocator::Reset

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 49 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSimpleLinearAllocator::Reset()
```

AST · строки 49–53

```
51 Записывает в Top значение 0
52 Операция — CurrentLifetime++
```

<a id="sym-1178521"></a>

## Audio::FSimpleLinearAllocatorFromHeap::FSimpleLinearAllocatorFromHeap

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 65 · function

```
Audio::FSimpleLinearAllocatorFromHeap::FSimpleLinearAllocatorFromHeap(const SIZE_T InPageSize,const uint32 InPageAlignment=DEFAULT_ALIGNMENT)
```

AST · строки 65–67

```
66 Инициализирует — : FSimpleLinearAllocator(MakeArrayView(static_cast<uint8*>(FMemory::Malloc(InPageSize,InPageAlignment)), IntCastChecked<int32>(InPageSize)))
67 Пустое тело функции.
```

<a id="sym-1178522"></a>

## Audio::FSimpleLinearAllocatorFromHeap::~FSimpleLinearAllocatorFromHeap

Source/Runtime/AudioChannelAgnosticCore/Public/SimpleAlloc/SimpleLinearAllocator.h, строка 69 · function

```
Audio::FSimpleLinearAllocatorFromHeap::~FSimpleLinearAllocatorFromHeap()
```

AST · строки 69–72

```
71 Вызывает FMemory::Free(Page.GetData())
```

<a id="sym-1178523"></a>

## LexToString

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 63 · prototype

```
const TCHAR * LexToString(const ESpeakerShortNames InSpeaker)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178448)

<a id="sym-1178524"></a>

## LexToName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 64 · prototype

```
FName LexToName(const ESpeakerShortNames InSpeaker)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178449)

<a id="sym-1178525"></a>

## NameToShortSpeakerName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 65 · prototype

```
TOptional<ESpeakerShortNames> NameToShortSpeakerName(const FName InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178450)

<a id="sym-1178526"></a>

## ShortNamesToChannelMask

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 66 · prototype

```
uint32 ShortNamesToChannelMask(const TArray<ESpeakerShortNames> & InChannels)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178451)

<a id="sym-1178527"></a>

## Audio::IChannelTypeVisitor::~IChannelTypeVisitor

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 78 · prototype

```
Audio::IChannelTypeVisitor::~IChannelTypeVisitor()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178528"></a>

## Audio::IChannelTypeVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 80 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::IChannelTypeVisitor::Visit(const FDiscreteChannelTypeFamily &)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178529"></a>

## Audio::IChannelTypeVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 82 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::IChannelTypeVisitor::Visit(const FSoundfieldChannelTypeFamily &)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178530"></a>

## Audio::IChannelTypeVisitor::Visit

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 84 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::IChannelTypeVisitor::Visit(const FCompositeChannelTypeFamily &)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178531"></a>

## Audio::FChannelTypeFamily::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 91 · prototype

```
Audio::FChannelTypeFamily::UE_NONCOPYABLE(FChannelTypeFamily)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178532"></a>

## Audio::FChannelTypeFamily::FChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 104 · prototype

```
Audio::FChannelTypeFamily::FChannelTypeFamily(const FName & InUniqueName,const FName & InFamilyTypeName,const int32 InNumChannels,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const bool InbIsParentsDefault,const bool InbIsAbstract)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178441)

<a id="sym-1178533"></a>

## Audio::FChannelTypeFamily::~FChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 114 · prototype

```
Audio::FChannelTypeFamily::~FChannelTypeFamily()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178534"></a>

## Audio::FChannelTypeFamily::IsAbstract

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 121 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FChannelTypeFamily::IsAbstract() const
```

AST · строки 121–124

```
123 Возвращает bIsAbstract
```

<a id="sym-1178535"></a>

## Audio::FChannelTypeFamily::IsParentsDefault

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 131 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FChannelTypeFamily::IsParentsDefault() const
```

AST · строки 131–134

```
133 Возвращает bIsParentsDefault
```

<a id="sym-1178536"></a>

## Audio::FChannelTypeFamily::GetDefaultChild

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 141 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FChannelTypeFamily * Audio::FChannelTypeFamily::GetDefaultChild() const
```

AST · строки 141–141

```
141 Возвращает DefaultChild
```

<a id="sym-1178537"></a>

## Audio::FChannelTypeFamily::NumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 148 · function

```
Audio::FChannelTypeFamily::NumChannels() const
```

AST · строки 148–148

```
148 Возвращает NumChannelsPrivate
```

<a id="sym-1178538"></a>

## Audio::FChannelTypeFamily::GetPanner

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 159 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const IPanner * Audio::FChannelTypeFamily::GetPanner(const FGetPannerParams & InParams={}) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–159

```
159 Возвращает nullptr
```

<a id="sym-1178539"></a>

## Audio::FChannelTypeFamily::GetFamilyName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 166 · function

```
Audio::FChannelTypeFamily::GetFamilyName() const
```

AST · строки 166–166

```
166 Возвращает FamilyType
```

<a id="sym-1178540"></a>

## Audio::FChannelTypeFamily::GetChannelName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 180 · function

```
Audio::FChannelTypeFamily::GetChannelName(const int32 InChannelIndex) const
```

AST · строки 180–180

```
180 Возвращает {}
```

<a id="sym-1178541"></a>

## Audio::FChannelTypeFamily::Cast

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 184 · function

```
Audio::FChannelTypeFamily::Cast()
```

AST с фрагментами · строки 184–193

```
186 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (T::GetFamilyTypeName() == GetFamilyName())
189 Возвращает static_cast<T*>(this)
191 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return nullptr;
```

<a id="sym-1178542"></a>

## Audio::FChannelTypeFamily::Cast

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 197 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const T * Audio::FChannelTypeFamily::Cast() const
```

AST · строки 197–197

```
197 Возвращает const_cast<FChannelTypeFamily*>(this)->Cast<T>()
```

<a id="sym-1178543"></a>

## Audio::FChannelTypeFamily::Accept

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 200 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FChannelTypeFamily::Accept(IChannelTypeVisitor & InVisitor) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает checkNoEntry()
```

<a id="sym-1178544"></a>

## Audio::FChannelTypeFamily::SetNumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 211 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FChannelTypeFamily::SetNumChannels(const int32 InNumChannels)
```

Выполняет присваивание NumChannelsPrivate из InNumChannels. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в NumChannelsPrivate значение InNumChannels
```

<a id="sym-1178545"></a>

## Audio::FDiscreteChannelTypeFamily::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 227 · prototype

```
Audio::FDiscreteChannelTypeFamily::UE_NONCOPYABLE(FDiscreteChannelTypeFamily)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178546"></a>

## Audio::FDiscreteChannelTypeFamily::GetFamilyTypeName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 238 · function

```
FName Audio::FDiscreteChannelTypeFamily::GetFamilyTypeName()
```

AST · строки 238–242

```
240 Объявляет — static const FName Name = TEXT("Discrete");
241 Возвращает Name
```

<a id="sym-1178547"></a>

## Audio::FDiscreteChannelTypeFamily::FDiscreteChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 245 · prototype

```
Audio::FDiscreteChannelTypeFamily::FDiscreteChannelTypeFamily(const FName & InUniqueName,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const TArray<FSpeaker> & InOrder,const bool bIsParentsDefault,const bool bIsAbstract)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178442)

<a id="sym-1178548"></a>

## Audio::FDiscreteChannelTypeFamily::~FDiscreteChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 249 · prototype

```
Audio::FDiscreteChannelTypeFamily::~FDiscreteChannelTypeFamily()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178443)

<a id="sym-1178549"></a>

## Audio::FDiscreteChannelTypeFamily::HasHeightChannels

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 256 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FDiscreteChannelTypeFamily::HasHeightChannels() const
```

AST · строки 256–259

```
258 Возвращает Order.FindByPredicate([](const FSpeaker& i) -> bool { return !FMath::IsNearlyZero(i.ElevationDegrees); }) != nullptr
```

<a id="sym-1178550"></a>

## Audio::FDiscreteChannelTypeFamily::HasHeightChannels::__anonfa81a7870102

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 258 · function

```
bool Audio::FDiscreteChannelTypeFamily::HasHeightChannels::__anonfa81a7870102(const FSpeaker& i)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Возвращает !FMath::IsNearlyZero(i.ElevationDegrees)
```

<a id="sym-1178551"></a>

## Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 267 · function

```
Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex(const ESpeakerShortNames InSpeaker) const
```

AST · строки 267–271

```
269 Объявляет — const FName SpeakerName = LexToString(InSpeaker);
270 Возвращает Order.IndexOfByPredicate([SpeakerName](const FSpeaker& i) -> bool { return SpeakerName == i.ID; })
```

<a id="sym-1178552"></a>

## Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex::__anonfa81a7870202

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 270 · function

```
bool Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex::__anonfa81a7870202(const FSpeaker& i)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [SpeakerName]
270 Возвращает SpeakerName == i.ID
```

<a id="sym-1178553"></a>

## Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 274 · function

```
Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex(const FName InSpeaker) const
```

AST · строки 274–277

```
276 Возвращает Order.IndexOfByPredicate([InSpeaker](const FSpeaker& i) -> bool { return InSpeaker == i.ID; })
```

<a id="sym-1178554"></a>

## Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex::__anonfa81a7870302

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 276 · function

```
bool Audio::FDiscreteChannelTypeFamily::FindSpeakerIndex::__anonfa81a7870302(const FSpeaker& i)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [InSpeaker]
276 Возвращает InSpeaker == i.ID
```

<a id="sym-1178555"></a>

## Audio::FDiscreteChannelTypeFamily::HasSpeaker

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 286 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FDiscreteChannelTypeFamily::HasSpeaker(const ESpeakerShortNames InSpeaker) const
```

AST с фрагментами · строки 286–291

```
288 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return FindSpeakerIndex(InSpeaker) != INDEX_NONE;
290 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178556"></a>

## Audio::FDiscreteChannelTypeFamily::GetChannelName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 299 · prototype

```
Audio::FDiscreteChannelTypeFamily::GetChannelName(const int32 InChannelIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1178557"></a>

## Audio::FDiscreteChannelTypeFamily::GetSpeakerOrder

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 306 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const TArray<FSpeaker> & Audio::FDiscreteChannelTypeFamily::GetSpeakerOrder() const
```

Границы Ctags · строки 306–306

```
306 Возвращает Order
```

<a id="sym-1178558"></a>

## Audio::FDiscreteChannelTypeFamily::GetSpeakerIds

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 309 · function

```
Audio::FDiscreteChannelTypeFamily::GetSpeakerIds() const
```

AST · строки 309–314

```
311 Объявляет — TArray<FName> Ids;
312 Вызывает Algo::Transform(Order, Ids, [](const FSpeaker& i) -> FName { return i.ID; })
313 Возвращает Ids
```

<a id="sym-1178559"></a>

## Audio::FDiscreteChannelTypeFamily::GetSpeakerIds::__anonfa81a7870402

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 312 · function

```
FName Audio::FDiscreteChannelTypeFamily::GetSpeakerIds::__anonfa81a7870402(const FSpeaker& i)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает i.ID
```

<a id="sym-1178560"></a>

## Audio::FDiscreteChannelTypeFamily::Accept

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 317 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FDiscreteChannelTypeFamily::Accept(IChannelTypeVisitor & InVisitor) const
```

AST с фрагментами · строки 317–322

```
319 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS InVisitor.Visit(*this);
321 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178561"></a>

## Audio::FDiscreteChannelTypeFamily::GetPanner

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 325 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const IPanner * Audio::FDiscreteChannelTypeFamily::GetPanner(const FGetPannerParams & InParams={}) const
```

AST с фрагментами · строки 325–330

```
327 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return Panner.Get();
329 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178562"></a>

## Audio::FDiscreteChannelTypeFamily::MakePanner

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 333 · prototype

```
TUniquePtr<IDiscretePanner> Audio::FDiscreteChannelTypeFamily::MakePanner(const TArray<FSpeaker> & Order)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178445)

<a id="sym-1178563"></a>

## Audio::FSoundfieldChannelTypeFamily::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 343 · prototype

```
Audio::FSoundfieldChannelTypeFamily::UE_NONCOPYABLE(FSoundfieldChannelTypeFamily)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178564"></a>

## Audio::FSoundfieldChannelTypeFamily::GetFamilyTypeName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 348 · function

```
Audio::FSoundfieldChannelTypeFamily::GetFamilyTypeName()
```

AST · строки 348–352

```
350 Объявляет — static const FName Name = TEXT("Soundfield");
351 Возвращает Name
```

<a id="sym-1178565"></a>

## Audio::FSoundfieldChannelTypeFamily::OrderToNumChannels

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 355 · prototype

```
Audio::FSoundfieldChannelTypeFamily::OrderToNumChannels(const int32 InOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178566"></a>

## Audio::FSoundfieldChannelTypeFamily::FSoundfieldChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 358 · function

```
Audio::FSoundfieldChannelTypeFamily::FSoundfieldChannelTypeFamily(const FName & InUniqueName,const int32 InOrder,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const bool bIsParentsDefault,const bool InbIsAbstract)
```

AST · строки 358–361

```
359 Инициализирует — : Super(InUniqueName, GetFamilyTypeName(), OrderToNumChannels(InOrder), InParentType, InFriendlyName, bIsParentsDefault, InbIsAbstract) , Order(InOrder)
361 Пустое тело функции.
```

<a id="sym-1178567"></a>

## Audio::FSoundfieldChannelTypeFamily::GetAmbisonicsOrder

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 364 · function

```
Audio::FSoundfieldChannelTypeFamily::GetAmbisonicsOrder() const
```

AST · строки 364–364

```
364 Возвращает Order
```

<a id="sym-1178568"></a>

## Audio::FSoundfieldChannelTypeFamily::GetChannelName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 367 · prototype

```
Audio::FSoundfieldChannelTypeFamily::GetChannelName(const int32 InChannelIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1178569"></a>

## Audio::FSoundfieldChannelTypeFamily::Accept

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 370 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FSoundfieldChannelTypeFamily::Accept(IChannelTypeVisitor & InVisitor) const
```

Передаёт управление InVisitor.Visit с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает InVisitor.Visit(*this)
```

<a id="sym-1178570"></a>

## Audio::FCompositeChannelTypeFamily::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 384 · prototype

```
Audio::FCompositeChannelTypeFamily::UE_NONCOPYABLE(FCompositeChannelTypeFamily)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178571"></a>

## Audio::FCompositeChannelTypeFamily::GetFamilyTypeName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 390 · function

```
Audio::FCompositeChannelTypeFamily::GetFamilyTypeName()
```

AST · строки 390–394

```
392 Объявляет — static const FName Name = TEXT("Composite");
393 Возвращает Name
```

<a id="sym-1178572"></a>

## Audio::FCompositeChannelTypeFamily::FCompositeChannelTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 396 · function

```
Audio::FCompositeChannelTypeFamily::FCompositeChannelTypeFamily(const FName & InUniqueName,FChannelTypeFamily * InParentType,const FString & InFriendlyName,const bool bIsParentsDefault)
```

AST · строки 396–399

```
397 Инициализирует — : Super(InUniqueName, GetFamilyTypeName(), /* Placeholder, NumChannels=1 */ 1, InParentType, InFriendlyName, bIsParentsDefault, false)
398 Пустое тело функции.
```

<a id="sym-1178573"></a>

## Audio::FCompositeChannelTypeFamily::NumTypes

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 402 · function

```
Audio::FCompositeChannelTypeFamily::NumTypes() const
```

Возвращает результат Types.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает Types.Num()
```

<a id="sym-1178574"></a>

## Audio::FCompositeChannelTypeFamily::GetType

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 415 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FContainedType * Audio::FCompositeChannelTypeFamily::GetType(const int32 InTypeIndex) const
```

AST · строки 415–422

```
417 Если (Types.IsValidIndex(InTypeIndex))
419   Возвращает &Types[InTypeIndex]
421 Возвращает nullptr
```

<a id="sym-1178575"></a>

## Audio::FCompositeChannelTypeFamily::Accept

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 425 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::FCompositeChannelTypeFamily::Accept(IChannelTypeVisitor & InVisitor) const
```

Передаёт управление InVisitor.Visit с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает InVisitor.Visit(*this)
```

<a id="sym-1178576"></a>

## Audio::IChannelTypeRegistry::FindChannel

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 443 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FChannelTypeFamily * Audio::IChannelTypeRegistry::FindChannel(const FName InName) const
```

AST · строки 443–446

```
445 Возвращает Find<FChannelTypeFamily>(InName)
```

<a id="sym-1178577"></a>

## Audio::IChannelTypeRegistry::FindChannel

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 448 · function

```
Audio::IChannelTypeRegistry::FindChannel(const FName InName)
```

AST · строки 448–451

```
450 Возвращает const_cast<FChannelTypeFamily*>(const_cast<const IChannelTypeRegistry*>(this)->FindChannel(InName))
```

<a id="sym-1178578"></a>

## Audio::IChannelTypeRegistry::FindDiscreteChannelFromBitMask

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 454 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const TSharedPtr<const FDiscreteChannelTypeFamily> Audio::IChannelTypeRegistry::FindDiscreteChannelFromBitMask(const uint32 InChannelMask) const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178579"></a>

## Audio::IChannelTypeRegistry::FindConcreteChannel

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 464 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FChannelTypeFamily * Audio::IChannelTypeRegistry::FindConcreteChannel(const FName InName) const
```

AST · строки 464–475

```
466 Вызывает check(!InName.IsNone())
469 Объявляет — const FChannelTypeFamily* Channel = FindChannel(InName);
470 Цикл с условием — while (Channel && Channel->IsAbstract())
472   Записывает в Channel значение Channel->GetDefaultChild()
474 Возвращает Channel
```

<a id="sym-1178580"></a>

## Audio::IChannelTypeRegistry::FindConcreteChannelChecked

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 477 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FChannelTypeFamily & Audio::IChannelTypeRegistry::FindConcreteChannelChecked(const FName InName) const
```

Границы Ctags · строки 477–482

```
479 Объявляет — const FChannelTypeFamily* Concrete = FindConcreteChannel(InName);
480 Вызывает checkf(Concrete, TEXT("Concrete Channel not Found: %s"), *InName.ToString())
481 Возвращает *Concrete
```

<a id="sym-1178581"></a>

## Audio::IChannelTypeRegistry::GetAllChannelFormats

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 489 · prototype

```
Audio::IChannelTypeRegistry::GetAllChannelFormats() const
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178582"></a>

## Audio::IChannelTypeRegistry::FindAllFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 492 · prototype

```
Audio::IChannelTypeRegistry::FindAllFamily(const FName InFamilyName) const
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178583"></a>

## Audio::GetChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 498 · prototype

```
Audio::GetChannelRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1178584"></a>

## Audio::RegisterCatBaseClassesWithChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 501 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::RegisterCatBaseClassesWithChannelRegistry(IChannelTypeRegistry & Registry=GetChannelRegistry ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 12](symbols-1179.md#sym-1178385)

<a id="sym-1178585"></a>

## Audio::UnregisterCatBaseClassesWithChannelRegistry

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/ChannelTypeFamily.h, строка 504 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")void Audio::UnregisterCatBaseClassesWithChannelRegistry(IChannelTypeRegistry & Registry=GetChannelRegistry ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 17](symbols-1179.md#sym-1178386)

<a id="sym-1178586"></a>

## Audio::FTypeFamily::UE_NONCOPYABLE

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 13 · prototype

```
Audio::FTypeFamily::UE_NONCOPYABLE(FTypeFamily)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1178587"></a>

## Audio::FTypeFamily::FindAncestor

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 21 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FTypeFamily * Audio::FTypeFamily::FindAncestor(Predicate Pred) const
```

AST · строки 21–31

```
23 Цикл — for (const FTypeFamily* i=this; i; i=i->Parent)
25   Если (::Invoke(Pred,i))
27     Возвращает i
30 Возвращает nullptr
```

<a id="sym-1178588"></a>

## Audio::FTypeFamily::FTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 34 · function

```
Audio::FTypeFamily::FTypeFamily(const FName InName,const FTypeFamily * InParent,const FString & InFriendlyName)
```

AST · строки 34–38

```
35 Инициализирует — : Name(InName) , Parent(InParent) , FriendlyName(InFriendlyName)
38 Пустое тело функции.
```

<a id="sym-1178589"></a>

## Audio::FTypeFamily::~FTypeFamily

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 40 · prototype

```
Audio::FTypeFamily::~FTypeFamily()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178590"></a>

## Audio::FTypeFamily::IsA

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 43 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FTypeFamily::IsA(const FTypeFamily * Other) const
```

AST с фрагментами · строки 43–48

```
45 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return nullptr != FindAncestor([Other](const FTypeFamily* i) -> bool { return i==Other; });
47 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178591"></a>

## Audio::FTypeFamily::IsA::__anon74ffd8ae0102

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 46 · function

```
bool Audio::FTypeFamily::IsA::__anon74ffd8ae0102(const FTypeFamily* i)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [Other]
46 Возвращает i==Other
```

<a id="sym-1178592"></a>

## Audio::FTypeFamily::IsA

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 50 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::FTypeFamily::IsA(const FName & Other) const
```

AST с фрагментами · строки 50–55

```
52 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return nullptr != FindAncestor([&](const FTypeFamily* i) -> bool { return i->Name==Other; });
54 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178593"></a>

## Audio::FTypeFamily::IsA::__anon74ffd8ae0202

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 53 · function

```
bool Audio::FTypeFamily::IsA::__anon74ffd8ae0202(const FTypeFamily* i)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [&]
53 Возвращает i->Name==Other
```

<a id="sym-1178594"></a>

## Audio::FTypeFamily::GetName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 57 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FName & Audio::FTypeFamily::GetName() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Name
```

<a id="sym-1178595"></a>

## Audio::FTypeFamily::GetFriendlyName

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 59 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FString & Audio::FTypeFamily::GetFriendlyName() const
```

Границы Ctags · строки 59–59

```
59 Возвращает FriendlyName
```

<a id="sym-1178596"></a>

## Audio::FTypeFamily::GetParent

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 61 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FTypeFamily * Audio::FTypeFamily::GetParent() const
```

AST · строки 61–61

```
61 Возвращает Parent
```

<a id="sym-1178597"></a>

## Audio::ITypeFamilyRegistry::~ITypeFamilyRegistry

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 69 · prototype

```
Audio::ITypeFamilyRegistry::~ITypeFamilyRegistry()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178598"></a>

## Audio::ITypeFamilyRegistry::RegisterType

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 72 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::ITypeFamilyRegistry::RegisterType(const FName & InUniqueName,TUniquePtr<FTypeFamily> && InType)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178599"></a>

## Audio::ITypeFamilyRegistry::UnregisterType

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 75 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")bool Audio::ITypeFamilyRegistry::UnregisterType(const FName & InUniqueName)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178600"></a>

## Audio::ITypeFamilyRegistry::Find

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 79 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const T * Audio::ITypeFamilyRegistry::Find(const FName & InUniqueName) const
```

AST с фрагментами · строки 79–85

```
82 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return static_cast<const T*>(FindTypeInternal(InUniqueName));
84 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178601"></a>

## Audio::ITypeFamilyRegistry::FindTypeInternal

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 88 · prototype

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const FTypeFamily * Audio::ITypeFamilyRegistry::FindTypeInternal(const FName InUniqueName) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178602"></a>

## Audio::TFamilyRegistry::TFamilyRegistry

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 96 · function

```
Audio::TFamilyRegistry::TFamilyRegistry(ITypeFamilyRegistry & InFamilyRegistry)
```

AST · строки 96–98

```
97 Инициализирует — : FamilyRegistry(InFamilyRegistry)
98 Пустое тело функции.
```

<a id="sym-1178603"></a>

## Audio::TFamilyRegistry::Find

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 100 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const T * Audio::TFamilyRegistry::Find(const FName & InName) const
```

AST с фрагментами · строки 100–105

```
102 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return FamilyRegistry.Find<T>(InName);
104 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178604"></a>

## Audio::TFamilyRegistry::FindChecked

Source/Runtime/AudioChannelAgnosticCore/Public/TypeFamily/TypeFamily.h, строка 107 · function

```
UE_EXPERIMENTAL (5.8,"AudioChannelAgnosticCore is experimental and in flux")const T & Audio::TFamilyRegistry::FindChecked(const FName & InName) const
```

Границы Ctags с фрагментами · строки 107–114

```
109 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const T* Found = Find(InName);
111 Вызывает check(Found)
112 Возвращает *Found
113 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1178605"></a>

## Audio::ConvertWordToDeviceState

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/ConversionHelpers.h, строка 19 · function

```
EAudioDeviceState Audio::ConvertWordToDeviceState(DWORD InWord)
```

AST · строки 19–32

```
21 Выбор ветви — switch (InWord)
23   Ветка DEVICE_STATE_ACTIVE
23     Возвращает Audio::EAudioDeviceState::Active
24   Ветка DEVICE_STATE_DISABLED
24     Возвращает Audio::EAudioDeviceState::Disabled
25   Ветка DEVICE_STATE_UNPLUGGED
25     Возвращает Audio::EAudioDeviceState::Unplugged
26   Ветка DEVICE_STATE_NOTPRESENT
26     Возвращает Audio::EAudioDeviceState::NotPresent
27   Ветка default
28     Выходит из ближайшего цикла или switch — break;
30 Вызывает checkNoEntry()
31 Возвращает Audio::EAudioDeviceState::NotPresent
```

<a id="sym-1178606"></a>

## Audio::AudioSessionDisconnectToEDisconnectReason

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/ConversionHelpers.h, строка 34 · function

```
IAudioMixerDeviceChangedListener::EDisconnectReason Audio::AudioSessionDisconnectToEDisconnectReason(AudioSessionDisconnectReason InDisconnectReason)
```

AST · строки 34–50

```
36 Объявляет — using namespace Audio;
37 Выбор ветви — switch (InDisconnectReason)
39   Ветка DisconnectReasonDeviceRemoval
39     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::DeviceRemoval
40   Ветка DisconnectReasonServerShutdown
40     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::ServerShutdown
41   Ветка DisconnectReasonFormatChanged
41     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::FormatChanged
42   Ветка DisconnectReasonSessionLogoff
42     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::SessionLogoff
43   Ветка DisconnectReasonSessionDisconnected
43     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::SessionDisconnected
44   Ветка DisconnectReasonExclusiveModeOverride
44     Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::ExclusiveModeOverride
45   Ветка default
45     Выходит из ближайшего цикла или switch — break;
48 Вызывает checkNoEntry()
49 Возвращает IAudioMixerDeviceChangedListener::EDisconnectReason::DeviceRemoval
```

<a id="sym-1178607"></a>

## Audio::WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.cpp, строка 32 · function

```
bool Audio::WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps()
```

Результат определяет оператор != для левого операнда DisableDeviceSwapCVar и правого операнда 0.

AST · строки 32–35

```
34 Возвращает DisableDeviceSwapCVar != 0
```

<a id="sym-1178608"></a>

## Audio::WindowsMMCvarUtils::ShouldLogDeviceSwaps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.cpp, строка 37 · function

```
bool Audio::WindowsMMCvarUtils::ShouldLogDeviceSwaps()
```

Результат определяет оператор != для левого операнда EnableDetailedWindowsDeviceLoggingCVar и правого операнда 0.

AST · строки 37–40

```
39 Возвращает EnableDetailedWindowsDeviceLoggingCVar != 0
```

<a id="sym-1178609"></a>

## Audio::WindowsMMCvarUtils::IsAggregateDeviceSupportCVarEnabled

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.cpp, строка 42 · function

```
bool Audio::WindowsMMCvarUtils::IsAggregateDeviceSupportCVarEnabled()
```

Результат определяет оператор != для левого операнда EnableAggregateAudioDevicesCVar и правого операнда 0.

AST · строки 42–45

```
44 Возвращает EnableAggregateAudioDevicesCVar != 0
```

<a id="sym-1178610"></a>

## Audio::WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.h, строка 12 · prototype

```
bool Audio::WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178607)

Комментарий исходника

```
Called by FWindowsMMNotificationClient to bypass notifications for audio device changes:
```

<a id="sym-1178611"></a>

## Audio::WindowsMMCvarUtils::ShouldLogDeviceSwaps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.h, строка 15 · prototype

```
bool Audio::WindowsMMCvarUtils::ShouldLogDeviceSwaps()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178608)

Комментарий исходника

```
Called by FWindowsMMNotificationClient to toggle logging for audio device changes:
```

<a id="sym-1178612"></a>

## Audio::WindowsMMCvarUtils::IsAggregateDeviceSupportCVarEnabled

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMCvarUtils.h, строка 18 · prototype

```
bool Audio::WindowsMMCvarUtils::IsAggregateDeviceSupportCVarEnabled()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178609)

Комментарий исходника

```
Called by FWindowsMMNotificationClient to determine if Wasapi aggregate device support is enabled.
```

<a id="sym-1178613"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceEnumerationLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioEnumeration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1178614"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceEnumerationModule.cpp, строка 19 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY(LogAudioEnumeration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1178615"></a>

## Audio::FWindowsMMDeviceEnumerationModule::StartupModule

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceEnumerationModule.cpp, строка 26 · function

```
void Audio::FWindowsMMDeviceEnumerationModule::StartupModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1178616"></a>

## Audio::FWindowsMMDeviceEnumerationModule::ShutdownModule

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceEnumerationModule.cpp, строка 30 · function

```
void Audio::FWindowsMMDeviceEnumerationModule::ShutdownModule()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1178617"></a>

## Audio::GetForceSurroundSound

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 32 · function

```
bool Audio::GetForceSurroundSound()
```

AST · строки 32–36

```
34 Объявляет — static bool bForceSurroundSound = FParse::Param(FCommandLine::Get(), TEXT("ForceSurroundSound"));
35 Возвращает bForceSurroundSound
```

<a id="sym-1178618"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::operator =

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 38 · function

```
FWindowsMMDeviceCache::FCacheEntry & Audio::FWindowsMMDeviceCache::FCacheEntry::operator =(FCacheEntry && InOther)
```

Границы Ctags · строки 38–52

```
40 Записывает в DeviceId значение MoveTemp(InOther.DeviceId)
41 Записывает в FriendlyName значение MoveTemp(InOther.FriendlyName)
42 Записывает в DeviceFriendlyName значение MoveTemp(InOther.DeviceFriendlyName)
43 Записывает в State значение MoveTemp(InOther.State)
44 Записывает в NumChannels значение MoveTemp(InOther.NumChannels)
45 Записывает в SampleRate значение MoveTemp(InOther.SampleRate)
46 Записывает в Type значение MoveTemp(InOther.Type)
47 Записывает в ChannelBitmask значение MoveTemp(InOther.ChannelBitmask)
48 Записывает в OutputChannels значение MoveTemp(InOther.OutputChannels)
49 Записывает в HardwareId значение MoveTemp(InOther.HardwareId)
50 Записывает в FilterId значение MoveTemp(InOther.FilterId)
51 Возвращает *this
```

<a id="sym-1178619"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::operator =

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 54 · function

```
FWindowsMMDeviceCache::FCacheEntry & Audio::FWindowsMMDeviceCache::FCacheEntry::operator =(const FCacheEntry & InOther)
```

Границы Ctags · строки 54–69

```
57 Записывает в DeviceId значение InOther.DeviceId
58 Записывает в FriendlyName значение InOther.FriendlyName
59 Записывает в DeviceFriendlyName значение InOther.DeviceFriendlyName
60 Записывает в State значение InOther.State
61 Записывает в NumChannels значение InOther.NumChannels
62 Записывает в SampleRate значение InOther.SampleRate
63 Записывает в Type значение InOther.Type
64 Записывает в ChannelBitmask значение InOther.ChannelBitmask
65 Записывает в OutputChannels значение InOther.OutputChannels
66 Записывает в HardwareId значение InOther.HardwareId
67 Записывает в FilterId значение InOther.FilterId
68 Возвращает *this
```

<a id="sym-1178620"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 71 · function

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(const FString & InDeviceId)
```

Границы Ctags · строки 71–74

```
73 Пустое тело функции.
```

<a id="sym-1178621"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 76 · function

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(FCacheEntry && InOther)
```

Границы Ctags · строки 76–79

```
78 Записывает в *this значение MoveTemp(InOther)
```

<a id="sym-1178622"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 81 · function

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(const FCacheEntry & InOther)
```

Границы Ctags · строки 81–84

```
83 Записывает в *this значение InOther
```

<a id="sym-1178623"></a>

## Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 86 · function

```
Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache(bool bInEnableAggregateDeviceSupport)
```

AST · строки 86–92

```
86 Инициализирует — : bIsAggregateDeviceSupportEnabled(bInEnableAggregateDeviceSupport)
89 Вызывает ensure(SUCCEEDED(CoCreateInstance(__uuidof(MMDeviceEnumerator), NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&DeviceEnumerator))) && DeviceEnumerator)
91 Вызывает Refresh()
```

<a id="sym-1178624"></a>

## Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 94 · function

```
Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache()
```

AST · строки 94–97

```
94 Инициализирует — : FWindowsMMDeviceCache(false)
96 Пустое тело функции.
```

<a id="sym-1178625"></a>

## Audio::FWindowsMMDeviceCache::Refresh

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 99 · function

```
void Audio::FWindowsMMDeviceCache::Refresh()
```

AST · строки 99–108

```
101 Вызывает UE_LOGF(LogAudioEnumeration, Display, "Refreshing FWindowsMMDeviceCache")
105 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
106 Вызывает EnumerateEndpoints_NoLock()
107 Вызывает EnumerateDefaults_NoLock()
```

<a id="sym-1178626"></a>

## Audio::FWindowsMMDeviceCache::EnumerateEndpoints

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 111 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void Audio::FWindowsMMDeviceCache::EnumerateEndpoints()
```

AST · строки 111–116

```
114 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
115 Вызывает EnumerateEndpoints_NoLock()
```

<a id="sym-1178627"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDefaults

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 118 · function

```
void Audio::FWindowsMMDeviceCache::EnumerateDefaults()
```

AST · строки 118–123

```
121 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
122 Вызывает EnumerateDefaults_NoLock()
```

<a id="sym-1178628"></a>

## Audio::FWindowsMMDeviceCache::EnumerateChannelMask

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 126 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Audio::FWindowsMMDeviceCache::EnumerateChannelMask(uint32 InMask,FCacheEntry & OutInfo)
```

AST · строки 126–229

```
134 Объявляет — static const uint32 REMOVE_ME_ChannelTypeMap[EAudioMixerChannel::ChannelTypeCount] = { SPEAKER_FRONT_LEFT, SPEAKER_FRONT_RIGHT, SPEAKER_FRONT_CENTER, SPEAKER_LOW_FREQUENCY, SPEAKER_BACK_LEFT, SPEAKER_BACK_RIGHT, SPEAKER_FRONT_LEFT_OF_CENTER, SPEAKER_FRONT_RIGHT_OF_CENTER, SPEAKER_BACK_CENTER, SPEAKER_SIDE_LEFT, SPEAKER_SIDE_RIGHT, SPEAKER_TOP_CENTER, SPEAKER_TOP_FRONT_LEFT, SPEAKER_TOP_FRONT_CENTER, SPEAKER_TOP_FRONT_RIGHT, SPEAKER_TOP_BACK_LEFT, SPEAKER_TOP_BACK_CENTER, SPEAKER_TOP_BACK_RIGHT, SPEAKER_RESERVED, };
157 Записывает в OutInfo.ChannelBitmask значение InMask
158 Вызывает OutInfo.OutputChannels.Reset()
161 Если (OutInfo.Type == EDeviceEndpointType::Capture)
163   Возвращает true
166 Объявляет — uint32 ChanCount = 0;
167 Цикл — for (uint32 ChannelTypeIndex = 0; ChannelTypeIndex < EAudioMixerChannel::ChannelTypeCount && ChanCount < (uint32)OutInfo.NumChannels; ++ChannelTypeIndex)
169   Если (InMask & REMOVE_ME_ChannelTypeMap[ChannelTypeIndex])
171     Вызывает OutInfo.OutputChannels.Add((EAudioMixerChannel::Type)ChannelTypeIndex)
172     Операция — ++ChanCount
177 Если (ChanCount < (uint32)OutInfo.NumChannels)
179   Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Warning, "FWindowsMMDeviceCache: Did not find the channel type flags for audio device '%ls'. Reverting to a default channel ordering.", *OutInfo.FriendlyName)
181   Вызывает OutInfo.OutputChannels.Reset()
183   Объявляет — static const EAudioMixerChannel::Type DefaultChannelOrdering[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::SideLeft, EAudioMixerChannel::SideRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
194   Объявляет — const EAudioMixerChannel::Type* ChannelOrdering = DefaultChannelOrdering;
197   Если (OutInfo.NumChannels == 4)
199     Объявляет — static EAudioMixerChannel::Type DefaultChannelOrderingQuad[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
206     Записывает в ChannelOrdering значение DefaultChannelOrderingQuad
208   Иначе
208     Если (OutInfo.NumChannels == 6)
210       Объявляет — static const EAudioMixerChannel::Type DefaultChannelOrdering51[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
219       Записывает в ChannelOrdering значение DefaultChannelOrdering51
222   Вызывает check(OutInfo.NumChannels <= 8)
223   Цикл — for (int32 Index = 0; Index < OutInfo.NumChannels; ++Index)
225     Вызывает OutInfo.OutputChannels.Add(ChannelOrdering[Index])
228 Возвращает true
```

<a id="sym-1178629"></a>

## Audio::FWindowsMMDeviceCache::EnumerateChannelFormat

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 231 · function

```
bool Audio::FWindowsMMDeviceCache::EnumerateChannelFormat(const WAVEFORMATEX * InFormat,FCacheEntry & OutInfo)
```

AST · строки 231–254

```
233 Вызывает OutInfo.OutputChannels.Empty()
236 Если (InFormat->wFormatTag == WAVE_FORMAT_EXTENSIBLE)
239   Объявляет — const WAVEFORMATEXTENSIBLE* WaveFormatExtensible = (const WAVEFORMATEXTENSIBLE*)(InFormat);
240   Возвращает EnumerateChannelMask(WaveFormatExtensible->dwChannelMask, OutInfo)
242 Иначе
245   Вызывает OutInfo.OutputChannels.Add(EAudioMixerChannel::FrontLeft)
246   Если (OutInfo.NumChannels == 2)
248     Вызывает OutInfo.OutputChannels.Add(EAudioMixerChannel::FrontRight)
253 Возвращает true
```

<a id="sym-1178630"></a>

## Audio::FWindowsMMDeviceCache::QueryDeviceDataFlow

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 256 · function

```
EDeviceEndpointType Audio::FWindowsMMDeviceCache::QueryDeviceDataFlow(const TComPtr<IMMDevice> & InDevice) const
```

AST · строки 256–276

```
258 Объявляет — TComPtr<IMMEndpoint> Endpoint;
259 Если (SUCCEEDED(InDevice->QueryInterface(IID_PPV_ARGS(&Endpoint))))
261   Объявляет — EDataFlow DataFlow = eRender;
262   Если (SUCCEEDED(Endpoint->GetDataFlow(&DataFlow)))
264     Выбор ветви — switch (DataFlow)
266       Ветка eRender
267         Возвращает EDeviceEndpointType::Render
268       Ветка eCapture
269         Возвращает EDeviceEndpointType::Capture
270       Ветка default
271         Выходит из ближайшего цикла или switch — break;
275 Возвращает EDeviceEndpointType::Unknown
```

<a id="sym-1178631"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDeviceProps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 278 · function

```
bool Audio::FWindowsMMDeviceCache::EnumerateDeviceProps(const TComPtr<IMMDevice> & InDevice,FCacheEntry & OutInfo)
```

AST · строки 278–342

```
281 Записывает в OutInfo.Type значение QueryDeviceDataFlow(InDevice)
284 Объявляет — DWORD DeviceState = DEVICE_STATE_NOTPRESENT;
285 Если (SUCCEEDED(InDevice->GetState(&DeviceState)))
287   Записывает в OutInfo.State значение ConvertWordToDeviceState(DeviceState)
290 Объявляет — TComPtr<IPropertyStore> PropertyStore;
291 Если (SUCCEEDED(InDevice->OpenPropertyStore(STGM_READ, &PropertyStore)))
294   Объявляет — PROPVARIANT FriendlyName;
295   Вызывает PropVariantInit(&FriendlyName)
296   Если (SUCCEEDED(PropertyStore->GetValue(PKEY_Device_FriendlyName, &FriendlyName)) && FriendlyName.pwszVal)
298     Записывает в OutInfo.FriendlyName значение FString(FriendlyName.pwszVal)
299     Вызывает PropVariantClear(&FriendlyName)
302   Объявляет — auto EnumDeviceFormat = [this](const TComPtr<IPropertyStore>& InPropStore, REFPROPERTYKEY InKey, FCacheEntry& OutInfo) -> bool { // Device Format PROPVARIANT DeviceFormat; PropVariantInit(&DeviceFormat); if (SUCCEEDED(InPropStore->GetValue(InKey, &DeviceFormat)) && DeviceFormat.blob.pBlobData) { const WAVEFORMATEX* WaveFormatEx = (const WAVEFORMATEX*)(DeviceFormat.blob.pBlobData); if (GetForceSurroundSound()) { OutInfo.NumChannels = 8; } else { OutInfo.NumChannels = FMath::Clamp((int32)WaveFormatEx->nChannels, 2, 8); } OutInfo.SampleRate = WaveFormatEx->nSamplesPerSec; EnumerateChannelFormat(WaveFormatEx, OutInfo); PropVariantClear(&DeviceFormat); return true; } return false; };
329   Если (EnumDeviceFormat(PropertyStore, PKEY_AudioEngine_DeviceFormat, OutInfo) || EnumDeviceFormat(PropertyStore, PKEY_AudioEngine_OEMFormat, OutInfo))
333   Иначе
336     Вызывает UE_CLOGF(DeviceState == DEVICE_STATE_ACTIVE, LogAudioEnumeration, Warning, "FWindowsMMDeviceCache: Failed to get Format for active device '%ls'", *OutInfo.FriendlyName)
341 Возвращает true
```

<a id="sym-1178632"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDeviceProps::__anonc3464de50102

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 303 · function

```
bool Audio::FWindowsMMDeviceCache::EnumerateDeviceProps::__anonc3464de50102(const TComPtr<IPropertyStore>& InPropStore, REFPROPERTYKEY InKey, FCacheEntry& OutInfo)
```

Лямбда AST · строки 303–327

```
302 Захват лямбды — [this]
305 Объявляет — PROPVARIANT DeviceFormat;
306 Вызывает PropVariantInit(&DeviceFormat)
308 Если (SUCCEEDED(InPropStore->GetValue(InKey, &DeviceFormat)) && DeviceFormat.blob.pBlobData)
310   Объявляет — const WAVEFORMATEX* WaveFormatEx = (const WAVEFORMATEX*)(DeviceFormat.blob.pBlobData);
311   Если (GetForceSurroundSound())
313     Записывает в OutInfo.NumChannels значение 8
315   Иначе
317     Записывает в OutInfo.NumChannels значение FMath::Clamp((int32)WaveFormatEx->nChannels, 2, 8)
320   Записывает в OutInfo.SampleRate значение WaveFormatEx->nSamplesPerSec
322   Вызывает EnumerateChannelFormat(WaveFormatEx, OutInfo)
323   Вызывает PropVariantClear(&DeviceFormat)
324   Возвращает true
326 Возвращает false
```

<a id="sym-1178633"></a>

## Audio::FWindowsMMDeviceCache::EnumerateHardwareTopology

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 344 · function

```
bool Audio::FWindowsMMDeviceCache::EnumerateHardwareTopology(const TComPtr<IMMDevice> & InDevice,FCacheEntry & OutInfo)
```

AST · строки 344–416

```
346 Вызывает SCOPED_NAMED_EVENT(FWindowsMMDeviceCache_EnumerateHardwareTopology, FColor::Blue)
348 Ветка препроцессора — #if PLATFORM_WINDOWS
350   Если (!DeviceEnumerator)
352     Возвращает false
355   Объявляет — TComPtr<IDeviceTopology> RenderEndpointTopology;
356   Объявляет — HRESULT Result = InDevice->Activate(__uuidof(IDeviceTopology), CLSCTX_ALL, NULL, (void**)&RenderEndpointTopology);
357   Если (FAILED(Result))
359     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to fetch IDeviceTopology: 0x%x", Result)
360     Возвращает false
363   Объявляет — TComPtr<IConnector> Connector;
364   Записывает в Result значение RenderEndpointTopology->GetConnector(0, &Connector)
365   Если (FAILED(Result))
367     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to fetch connector: 0x%x", Result)
368     Возвращает false
371   Объявляет — LPWSTR RenderFilterId = nullptr;
372   Записывает в Result значение Connector->GetDeviceIdConnectedTo(&RenderFilterId)
373   Если (FAILED(Result) || !RenderFilterId)
375     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to fetch render filter Id: 0x%x", Result)
376     Возвращает false
379   Объявляет — FString TempFilterId(RenderFilterId);
380   Вызывает CoTaskMemFree(RenderFilterId)
382   Объявляет — TComPtr<IMMDevice> RenderDevnode;
383   Записывает в Result значение DeviceEnumerator->GetDevice(*TempFilterId, &RenderDevnode)
384   Если (FAILED(Result))
386     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to fetch render node: 0x%x", Result)
387     Возвращает false
390   Объявляет — TComPtr<IPropertyStore> PropertyStore;
391   Записывает в Result значение RenderDevnode->OpenPropertyStore(STGM_READ, &PropertyStore)
392   Если (FAILED(Result))
394     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to open property store: 0x%x", Result)
395     Возвращает false
398   Объявляет — PROPVARIANT HardwareId;
399   Вызывает PropVariantInit(&HardwareId)
400   Записывает в Result значение PropertyStore->GetValue(PKEY_Device_InstanceId, &HardwareId)
401   Если (FAILED(Result) || !HardwareId.pwszVal)
403     Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache::EnumerateHardwareTopology failed to fetch hardward Id: 0x%x", Result)
404     Возвращает false
407   Записывает в OutInfo.HardwareId значение FName(HardwareId.pwszVal)
408   Вызывает PropVariantClear(&HardwareId)
410   Записывает в OutInfo.FilterId значение TempFilterId
412   Возвращает true
413   Ветка препроцессора — #else
414     Возвращает false
```

<a id="sym-1178634"></a>

## Audio::FWindowsMMDeviceCache::EnumerateEndpoints_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 418 · function

```
void Audio::FWindowsMMDeviceCache::EnumerateEndpoints_NoLock()
```

AST · строки 418–473

```
420 Вызывает SCOPED_NAMED_EVENT(FWindowsMMDeviceCache_EnumerateEndpoints, FColor::Blue)
424 Объявляет — TMap<FName, FCacheEntry> NewCache;
427 Если (DeviceEnumerator)
430   Объявляет — TComPtr<IMMDeviceCollection> DeviceCollection;
431   Объявляет — uint32 DeviceCount = 0;
432   Если (SUCCEEDED(DeviceEnumerator->EnumAudioEndpoints(eAll, DEVICE_STATEMASK_ALL, &DeviceCollection)) && DeviceCollection && SUCCEEDED(DeviceCollection->GetCount(&DeviceCount)))
435     Цикл — for (uint32 i = 0; i < DeviceCount; ++i)
437       Объявляет — TComPtr<IMMDevice> Device;
438       Если (SUCCEEDED(DeviceCollection->Item(i, &Device)) && Device)
441         Объявляет — Audio::FScopeComString DeviceIdString;
442         Если (SUCCEEDED(Device->GetId(&DeviceIdString.StringPtr)) && DeviceIdString)
444           Объявляет — FCacheEntry Info{ DeviceIdString.Get() };
447           Вызывает EnumerateDeviceProps(Device, Info)
450           Если (IsAggregateDeviceSupportEnabled())
452             Вызывает EnumerateHardwareTopology(Device, Info)
455           Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: %ls Device '%ls' ID='%ls'", Info.Type == EDeviceEndpointType::Capture ? TEXT("Capture") : Info.Type == EDeviceEndpointType::Render ? TEXT("Render") : TEXT("UNKNOWN!"), *Info.DeviceId.ToString(), *Info.FriendlyName )
463           Вызывает check(!NewCache.Contains(Info.DeviceId))
464           Вызывает NewCache.Emplace(Info.DeviceId, Info)
471   Записывает в Cache значение MoveTemp(NewCache)
```

<a id="sym-1178635"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 475 · function

```
void Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock()
```

AST · строки 475–523

```
477 Если (!DeviceEnumerator.IsValid())
479   Вызывает UE_LOGF(LogAudioEnumeration, Warning, "FWindowsMMDeviceCache::EnumerateDefaults() NULL device enumerator")
480   Завершает вызов без значения
483 Объявляет — auto GetDefaultDeviceID = [this](EDataFlow InDataFlow, ERole InRole, FName& OutDeviceId) -> bool { // Mark default device. bool bSuccess = false; TComPtr<IMMDevice> DefaultDevice; if (SUCCEEDED(DeviceEnumerator->GetDefaultAudioEndpoint(InDataFlow, InRole, &DefaultDevice))) { if (DefaultDevice.IsValid()) { Audio::FScopeComString DeviceIdString; if (SUCCEEDED(DefaultDevice->GetId(&DeviceIdString.StringPtr)) && DeviceIdString) { OutDeviceId = DeviceIdString.Get(); bSuccess = true; } } else { UE_LOGF(LogAudioEnumeration, Display, "FWindowsMMDeviceCache::EnumerateDefaults() NULL default device for InDataFlow: %d InRole: %d", InDataFlow, InRole); } } return bSuccess; };
508 Операция — static_assert((int32)EAudioDeviceRole::COUNT == ERole_enum_count, "EAudioDeviceRole should be the same as ERole");
509 Цикл — for (int32 i = 0; i < ERole_enum_count; ++i)
511   Объявляет — FName DeviceIdName;
512   Если (GetDefaultDeviceID(eRender, static_cast<ERole>(i), DeviceIdName))
514     Вызывает UE_CLOGF(!DeviceIdName.IsNone(), LogAudioEnumeration, Display, "FWindowsMMDeviceCache: Default Render Role='%ls', Device='%ls'", ToString((EAudioDeviceRole)i), *GetFriendlyName(DeviceIdName))
515     Записывает в DefaultRenderId[i] значение DeviceIdName
517   Если (GetDefaultDeviceID(eCapture, static_cast<ERole>(i), DeviceIdName))
519     Вызывает UE_CLOGF(!DeviceIdName.IsNone(), LogAudioEnumeration, Display, "FWindowsMMDeviceCache: Default Capture Role='%ls', Device='%ls'", ToString((EAudioDeviceRole)i), *GetFriendlyName(DeviceIdName))
520     Записывает в DefaultCaptureId[i] значение DeviceIdName
```

<a id="sym-1178636"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock::__anonc3464de50202

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 484 · function

```
bool Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock::__anonc3464de50202(EDataFlow InDataFlow, ERole InRole, FName& OutDeviceId)
```

Лямбда AST · строки 484–505

```
483 Захват лямбды — [this]
486 Объявляет — bool bSuccess = false;
487 Объявляет — TComPtr<IMMDevice> DefaultDevice;
488 Если (SUCCEEDED(DeviceEnumerator->GetDefaultAudioEndpoint(InDataFlow, InRole, &DefaultDevice)))
490   Если (DefaultDevice.IsValid())
492     Объявляет — Audio::FScopeComString DeviceIdString;
493     Если (SUCCEEDED(DefaultDevice->GetId(&DeviceIdString.StringPtr)) && DeviceIdString)
495       Записывает в OutDeviceId значение DeviceIdString.Get()
496       Записывает в bSuccess значение true
499   Иначе
501     Вызывает UE_LOGF(LogAudioEnumeration, Display, "FWindowsMMDeviceCache::EnumerateDefaults() NULL default device for InDataFlow: %d InRole: %d", InDataFlow, InRole)
504 Возвращает bSuccess
```

<a id="sym-1178637"></a>

## Audio::FWindowsMMDeviceCache::OnDefaultCaptureDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 525 · function

```
void Audio::FWindowsMMDeviceCache::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 525–530

```
527 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
528 Вызывает check(InAudioDeviceRole < EAudioDeviceRole::COUNT)
529 Записывает в DefaultCaptureId[(int32)InAudioDeviceRole] значение *DeviceId
```

<a id="sym-1178638"></a>

## Audio::FWindowsMMDeviceCache::OnDefaultRenderDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 532 · function

```
void Audio::FWindowsMMDeviceCache::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 532–537

```
534 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
535 Вызывает check(InAudioDeviceRole < EAudioDeviceRole::COUNT)
536 Записывает в DefaultRenderId[(int32)InAudioDeviceRole] значение *DeviceId
```

<a id="sym-1178639"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceAdded

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 539 · function

```
void Audio::FWindowsMMDeviceCache::OnDeviceAdded(const FString & DeviceId,bool bIsRender)
```

AST · строки 539–558

```
541 Если (TOptional<FCacheEntry> NewDeviceEntry = BuildCacheEntry(DeviceId))
543   Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
544   Если (FCacheEntry* Entry = Cache.Find(NewDeviceEntry->DeviceId))
546     Записывает в *Entry значение MoveTemp(*NewDeviceEntry)
547     Вызывает UE_LOGF(LogAudioEnumeration, Warning, "FWindowsMMDeviceCache::OnDeviceAdded: Device already in cache. Replacing entry for DeviceID='%ls'", *DeviceId)
549   Иначе
551     Вызывает Cache.Emplace(NewDeviceEntry->DeviceId, MoveTemp(*NewDeviceEntry))
554 Иначе
556   Вызывает UE_LOGF(LogAudioEnumeration, Warning, "FWindowsMMDeviceCache::OnDeviceAdded: Failed to add DeviceID='%ls' to cache. ", *DeviceId)
```

<a id="sym-1178640"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceRemoved

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 560 · function

```
void Audio::FWindowsMMDeviceCache::OnDeviceRemoved(const FString & DeviceId,bool)
```

AST · строки 560–566

```
562 Объявляет — FWriteScopeLock WriteLock(CacheMutationLock);
563 Объявляет — FName DeviceIdName = *DeviceId;
564 Вызывает UE_CLOGF(!Cache.Contains(DeviceIdName), LogAudioEnumeration, Warning, "FWindowsMMDeviceCache::OnDeviceRemoved: DeviceId='%ls' was not in the cache. ", *DeviceId)
565 Вызывает Cache.Remove(DeviceIdName)
```

<a id="sym-1178641"></a>

## Audio::FWindowsMMDeviceCache::BuildCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 568 · function

```
TOptional<FWindowsMMDeviceCache::FCacheEntry> Audio::FWindowsMMDeviceCache::BuildCacheEntry(const FString & DeviceId)
```

AST · строки 568–583

```
570 Если (ensure(DeviceEnumerator))
572   Объявляет — TComPtr<IMMDevice> Device;
573   Если (SUCCEEDED(DeviceEnumerator->GetDevice(*DeviceId, &Device)))
575     Объявляет — FCacheEntry Info{ *DeviceId };
576     Если (EnumerateDeviceProps(Device, Info))
578       Возвращает Info
582 Возвращает {}
```

<a id="sym-1178642"></a>

## Audio::FWindowsMMDeviceCache::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 585 · function

```
FString Audio::FWindowsMMDeviceCache::GetFriendlyName(FName InDeviceId) const
```

AST · строки 585–592

```
587 Если (const FCacheEntry* Entry = Cache.Find(InDeviceId))
589   Возвращает Entry->FriendlyName
591 Возвращает TEXT("Unknown")
```

<a id="sym-1178643"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 594 · function

```
void Audio::FWindowsMMDeviceCache::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool)
```

AST · строки 594–612

```
596 Объявляет — FName DeviceIdName = *DeviceId;
601 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
602 Если (FCacheEntry* Entry = Cache.Find(DeviceIdName))
605   Объявляет — FWriteScopeLock WriteLock(Entry->MutationLock);
607   Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: DeviceName='%ls' - DeviceID='%ls' state changed from '%ls' to '%ls'.", *Entry->FriendlyName, *DeviceId, ToString(Entry->State), ToString(InState))
610   Записывает в Entry->State значение InState
```

<a id="sym-1178644"></a>

## Audio::FWindowsMMDeviceCache::InvalidateDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 614 · function

```
void Audio::FWindowsMMDeviceCache::InvalidateDevice(FName InDeviceId)
```

AST · строки 614–638

```
619 Если (InDeviceId.IsNone())
621   Завершает вызов без значения
626 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
628 Если (FCacheEntry* Entry = Cache.Find(InDeviceId))
630   Объявляет — FWriteScopeLock WriteLock(Entry->MutationLock);
631   Если (Entry->State == EAudioDeviceState::Active)
633     Вызывает UE_LOGF(LogAudioEnumeration, Warning, "FWindowsMMDeviceCache::InvalidateDevice: FriendlyName='%ls' DeviceID='%ls' marked NotPresent; caller observed it unreachable.", *Entry->FriendlyName, *InDeviceId.ToString())
635     Записывает в Entry->State значение EAudioDeviceState::NotPresent
```

<a id="sym-1178645"></a>

## Audio::FWindowsMMDeviceCache::OnFormatChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 640 · function

```
void Audio::FWindowsMMDeviceCache::OnFormatChanged(const FString & InDeviceId,const FFormatChangedData & InFormat)
```

AST · строки 640–691

```
642 Объявляет — FName DeviceName(InDeviceId);
643 Объявляет — bool bNeedToEnumerateChannels = false;
644 Объявляет — bool bDirty = false;
646 Объявляет — FReadScopeLock MapReadLock(CacheMutationLock);
647 Если (FCacheEntry* Found = Cache.Find(DeviceName))
650   Объявляет — FCacheEntry EntryCopy(InDeviceId);
652   Объявляет — FReadScopeLock FoundReadLock(Found->MutationLock);
653   Записывает в EntryCopy значение *Found
656   Если (EntryCopy.NumChannels != InFormat.NumChannels)
658     Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: DeviceID='%ls', Name='%ls' changed default format from %d channels to %d.", *InDeviceId, *EntryCopy.FriendlyName, EntryCopy.NumChannels, InFormat.NumChannels)
659     Записывает в EntryCopy.NumChannels значение InFormat.NumChannels
660     Записывает в bNeedToEnumerateChannels значение true
661     Записывает в bDirty значение true
663   Если (EntryCopy.SampleRate != InFormat.SampleRate)
665     Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: DeviceID='%ls', Name='%ls' changed default format from %dhz to %dhz.", *InDeviceId, *EntryCopy.FriendlyName, EntryCopy.SampleRate, InFormat.SampleRate)
666     Записывает в EntryCopy.SampleRate значение InFormat.SampleRate
667     Записывает в bDirty значение true
669   Если (EntryCopy.ChannelBitmask != InFormat.ChannelBitmask)
671     Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: DeviceID='%ls', Name='%ls' changed default format from 0x%x to 0x%x bitmask", *InDeviceId, *EntryCopy.FriendlyName, EntryCopy.ChannelBitmask, InFormat.ChannelBitmask)
672     Записывает в EntryCopy.ChannelBitmask значение InFormat.ChannelBitmask
673     Записывает в bNeedToEnumerateChannels значение true
674     Записывает в bDirty значение true
677   Если (bNeedToEnumerateChannels)
679     Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: Channel Change, DeviceID='%ls', Name='%ls' OLD=[%ls]", *InDeviceId, *EntryCopy.FriendlyName, *ToFString(EntryCopy.OutputChannels))
680     Вызывает EnumerateChannelMask(InFormat.ChannelBitmask, EntryCopy)
681     Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "FWindowsMMDeviceCache: Channel Change, DeviceID='%ls', Name='%ls' NEW=[%ls]", *InDeviceId, *EntryCopy.FriendlyName, *ToFString(EntryCopy.OutputChannels))
685   Если (bDirty)
687     Объявляет — FWriteScopeLock FoundWriteLock(Found->MutationLock);
688     Записывает в *Found значение EntryCopy
```

<a id="sym-1178646"></a>

## Audio::FWindowsMMDeviceCache::MakeDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 693 · function

```
void Audio::FWindowsMMDeviceCache::MakeDeviceInfo(const FCacheEntry & InEntry,FName InDefaultDevice,FAudioPlatformDeviceInfo & OutInfo) const
```

AST · строки 693–703

```
695 Вызывает OutInfo.Reset()
696 Записывает в OutInfo.Name значение InEntry.FriendlyName
697 Записывает в OutInfo.DeviceId значение InEntry.DeviceId.GetPlainNameString()
698 Записывает в OutInfo.NumChannels значение InEntry.NumChannels
699 Записывает в OutInfo.SampleRate значение InEntry.SampleRate
700 Записывает в OutInfo.OutputChannelArray значение InEntry.OutputChannels
701 Записывает в OutInfo.Format значение EAudioMixerStreamDataFormat::Float
702 Записывает в OutInfo.bIsSystemDefault значение InEntry.DeviceId == InDefaultDevice
```

<a id="sym-1178647"></a>

## Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 705 · function

```
TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices() const
```

AST · строки 705–766

```
707 Вызывает SCOPED_NAMED_EVENT(FWindowsMMDeviceCache_GetAllActiveOutputDevices, FColor::Blue)
710 Объявляет — TArray<FAudioPlatformDeviceInfo> ActiveDevices;
712 Если (IsAggregateDeviceSupportEnabled())
715   Записывает в ActiveDevices значение SynthesizeAggregateDeviceList(EDeviceEndpointType::Render)
716   Вызывает Algo::Sort(ActiveDevices, [](const FAudioPlatformDeviceInfo& ItemA, const FAudioPlatformDeviceInfo& ItemB) { return ItemA.Name.Compare(ItemB.Name) < 0; })
722 Объявляет — TArray<FAudioPlatformDeviceInfo> NonAggregateDevices;
725 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
726 Вызывает NonAggregateDevices.Reserve(Cache.Num())
729 Объявляет — FName DefaultRenderDeviceId = GetDefaultOutputDevice_NoLock();
732 Перебор — for (const auto& i : Cache)
735   Объявляет — FReadScopeLock CacheEntryReadLock(i.Value.MutationLock);
736   Если (i.Value.State == EAudioDeviceState::Active && i.Value.Type == EDeviceEndpointType::Render)
739     Объявляет — FAudioPlatformDeviceInfo& Info = NonAggregateDevices.Emplace_GetRef();
740     Вызывает MakeDeviceInfo(i.Value, DefaultRenderDeviceId, Info)
744 Вызывает Algo::Sort(NonAggregateDevices, [](const FAudioPlatformDeviceInfo& ItemA, const FAudioPlatformDeviceInfo& ItemB) { // See if both devices belong to an aggregate group. If so, then we use channel numbers // as the secondary sort criteria. FString ItemAHardwareName = ExtractAggregateDeviceName(ItemA.Name); FString ItemBHardwareName = ExtractAggregateDeviceName(ItemB.Name); int32 Result = ItemAHardwareName.Compare(ItemBHardwareName); if (Result == 0) { int32 ItemAChannelNumber = ExtractAggregateChannelNumber(ItemA.Name); int32 ItemBChannelNumber = ExtractAggregateChannelNumber(ItemB.Name); return ItemAChannelNumber < ItemBChannelNumber; } return Result < 0; })
762 Вызывает ActiveDevices.Append(NonAggregateDevices)
765 Возвращает ActiveDevices
```

<a id="sym-1178648"></a>

## Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices::__anonc3464de50302

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 717 · function

```
Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices::__anonc3464de50302(const FAudioPlatformDeviceInfo& ItemA, const FAudioPlatformDeviceInfo& ItemB)
```

Лямбда AST · строки 717–719

```
716 Захват лямбды — []
718 Возвращает ItemA.Name.Compare(ItemB.Name) < 0
```

<a id="sym-1178649"></a>

## Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices::__anonc3464de50402

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 745 · function

```
Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices::__anonc3464de50402(const FAudioPlatformDeviceInfo& ItemA, const FAudioPlatformDeviceInfo& ItemB)
```

Лямбда AST · строки 745–760

```
744 Захват лямбды — []
748 Объявляет — FString ItemAHardwareName = ExtractAggregateDeviceName(ItemA.Name);
749 Объявляет — FString ItemBHardwareName = ExtractAggregateDeviceName(ItemB.Name);
751 Объявляет — int32 Result = ItemAHardwareName.Compare(ItemBHardwareName);
752 Если (Result == 0)
754   Объявляет — int32 ItemAChannelNumber = ExtractAggregateChannelNumber(ItemA.Name);
755   Объявляет — int32 ItemBChannelNumber = ExtractAggregateChannelNumber(ItemB.Name);
756   Возвращает ItemAChannelNumber < ItemBChannelNumber
759 Возвращает Result < 0
```

<a id="sym-1178650"></a>

## Audio::FWindowsMMDeviceCache::IsAggregateHardwareDeviceId

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 768 · function

```
bool Audio::FWindowsMMDeviceCache::IsAggregateHardwareDeviceId(const FName InDeviceID) const
```

AST · строки 768–786

```
770 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
772 Если (!InDeviceID.IsNone())
774   Объявляет — TArray<FCacheEntry> ActiveDevices;
775   Перебор — for (const auto& Entry : Cache)
778     Если (Entry.Value.HardwareId == InDeviceID)
780       Возвращает true
785 Возвращает false
```

<a id="sym-1178651"></a>

## Audio::FWindowsMMDeviceCache::GetAggregateHardwareDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 788 · function

```
TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetAggregateHardwareDeviceInfo(const FName InHardwareId,const EDeviceEndpointType InEndpointType) const
```

AST · строки 788–807

```
790 Объявляет — TSet<FCacheEntry, FCacheKeyFuncs> UniqueHardwareIds;
791 Объявляет — TMap<FName, FDeviceChannelInfo> DeviceChannelInfos;
793 Вызывает GetHardwareInfo(UniqueHardwareIds, DeviceChannelInfos, InEndpointType)
795 Перебор — for (const auto& Entry : UniqueHardwareIds)
797   Если (Entry.HardwareId == InHardwareId)
799     Если (ensure(DeviceChannelInfos.Contains(Entry.HardwareId)))
801       Возвращает CreateAggregateDeviceInfo(Entry, DeviceChannelInfos[Entry.HardwareId])
806 Возвращает {}
```

<a id="sym-1178652"></a>

## Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 809 · function

```
TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices(const FName InHardwareId,const EDeviceEndpointType InEndpointType) const
```

AST · строки 809–839

```
811 Объявляет — TArray<FAudioPlatformDeviceInfo> AggregateDevice;
812 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
814 Объявляет — TArray<FCacheEntry> ActiveDevices;
815 Перебор — for (const auto& Entry : Cache)
817   Если (Entry.Value.HardwareId == InHardwareId && Entry.Value.State == EAudioDeviceState::Active && Entry.Value.Type == InEndpointType)
821     Вызывает ActiveDevices.Emplace(Entry.Value)
827 Вызывает Algo::Sort(ActiveDevices, [](const FCacheEntry& InEntryA, const FCacheEntry& InEntryB) { return InEntryA.FilterId.Compare(InEntryB.FilterId) < 0; })
832 Перебор — for (const FCacheEntry& Device : ActiveDevices)
834   Объявляет — FAudioPlatformDeviceInfo& Info = AggregateDevice.Emplace_GetRef();
835   Вызывает MakeDeviceInfo(Device, GetDefaultOutputDevice_NoLock(), Info)
838 Возвращает AggregateDevice
```

<a id="sym-1178653"></a>

## Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices::__anonc3464de50502

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 828 · function

```
Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices::__anonc3464de50502(const FCacheEntry& InEntryA, const FCacheEntry& InEntryB)
```

Лямбда AST · строки 828–830

```
827 Захват лямбды — []
829 Возвращает InEntryA.FilterId.Compare(InEntryB.FilterId) < 0
```

<a id="sym-1178654"></a>

## Audio::FWindowsMMDeviceCache::GetHardwareInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 841 · function

```
void Audio::FWindowsMMDeviceCache::GetHardwareInfo(TSet<FCacheEntry,FCacheKeyFuncs> & OutUniqueHardwareIds,TMap<FName,FDeviceChannelInfo> & OutDeviceChannelInfos,EDeviceEndpointType InType) const
```

AST · строки 841–868

```
845 Объявляет — FReadScopeLock ReadLock(CacheMutationLock);
846 Перебор — for (const auto& Entry : Cache)
848   Если (Entry.Value.State == EAudioDeviceState::Active && Entry.Value.Type == InType)
850     Вызывает OutUniqueHardwareIds.Add(Entry.Value)
853     Если (OutDeviceChannelInfos.Contains(Entry.Value.HardwareId))
855       Объявляет — FDeviceChannelInfo* ChannelInfo = OutDeviceChannelInfos.Find(Entry.Value.HardwareId);
856       Вызывает ensure(ChannelInfo->LogicDeviceChannelCount == Entry.Value.NumChannels)
858       Обновляет ChannelInfo->TotalChannelCount операцией += с Entry.Value.NumChannels
860     Иначе
862       Объявляет — FDeviceChannelInfo& ChannelInfo = OutDeviceChannelInfos.Add(Entry.Value.HardwareId);
863       Записывает в ChannelInfo.LogicDeviceChannelCount значение Entry.Value.NumChannels
864       Обновляет ChannelInfo.TotalChannelCount операцией += с Entry.Value.NumChannels
```

<a id="sym-1178655"></a>

## Audio::FWindowsMMDeviceCache::CreateAggregateDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 870 · function

```
FAudioPlatformDeviceInfo Audio::FWindowsMMDeviceCache::CreateAggregateDeviceInfo(const FCacheEntry & InCacheEntry,const FDeviceChannelInfo & InDeviceChannelInfo)
```

AST · строки 870–888

```
872 Объявляет — FAudioPlatformDeviceInfo Info;
875 Записывает в Info.Name значение ExtractAggregateDeviceName(InCacheEntry.FriendlyName)
877 Записывает в Info.DeviceId значение InCacheEntry.HardwareId.GetPlainNameString()
878 Записывает в Info.NumChannels значение InCacheEntry.NumChannels
879 Записывает в Info.SampleRate значение InCacheEntry.SampleRate
880 Записывает в Info.OutputChannelArray значение InCacheEntry.OutputChannels
881 Записывает в Info.Format значение EAudioMixerStreamDataFormat::Float
882 Записывает в Info.bIsSystemDefault значение false
884 Объявляет — int32 NumDirectOuts = InDeviceChannelInfo.TotalChannelCount - InDeviceChannelInfo.LogicDeviceChannelCount;
885 Записывает в Info.NumDirectOutChannels значение FMath::Max(0, NumDirectOuts)
887 Возвращает Info
```

<a id="sym-1178656"></a>

## Audio::FWindowsMMDeviceCache::SynthesizeAggregateDeviceList

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 890 · function

```
TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::SynthesizeAggregateDeviceList(EDeviceEndpointType InType) const
```

AST · строки 890–913

```
892 Объявляет — TSet<FCacheEntry, FCacheKeyFuncs> UniqueHardwareIds;
893 Объявляет — TMap<FName, FDeviceChannelInfo> DeviceChannelInfos;
895 Вызывает GetHardwareInfo(UniqueHardwareIds, DeviceChannelInfos, InType)
896 Объявляет — TArray<FAudioPlatformDeviceInfo> AggregateDeviceList;
898 Перебор — for (const auto& Entry : UniqueHardwareIds)
900   Если (ensure(DeviceChannelInfos.Contains(Entry.HardwareId)))
902     Объявляет — FAudioPlatformDeviceInfo Info = CreateAggregateDeviceInfo(Entry, DeviceChannelInfos[Entry.HardwareId]);
905     Если (Info.NumDirectOutChannels > 0)
907       Вызывает AggregateDeviceList.Emplace(MoveTemp(Info))
912 Возвращает AggregateDeviceList
```

<a id="sym-1178657"></a>

## Audio::FWindowsMMDeviceCache::ExtractAggregateDeviceName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 915 · function

```
FString Audio::FWindowsMMDeviceCache::ExtractAggregateDeviceName(const FString & InName)
```

AST · строки 915–927

```
918 Объявляет — const FRegexPattern RegexPattern(TEXT("\\(([^\\(\\)]+)\\)$"));
919 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, InName);
921 Если (RegexMatcher.FindNext())
923   Возвращает RegexMatcher.GetCaptureGroup(1)
926 Возвращает InName
```

<a id="sym-1178658"></a>

## Audio::FWindowsMMDeviceCache::ExtractAggregateChannelNumber

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 929 · function

```
int32 Audio::FWindowsMMDeviceCache::ExtractAggregateChannelNumber(const FString & InName)
```

AST · строки 929–942

```
932 Объявляет — const FRegexPattern RegexPattern(TEXT("^.+?\\(([\\d]+)-[\\d]+\\)"));
933 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, InName);
935 Если (RegexMatcher.FindNext())
937   Объявляет — FString ChannelNumber = RegexMatcher.GetCaptureGroup(1);
938   Возвращает FCString::Atoi(*ChannelNumber)
941 Возвращает 0
```

<a id="sym-1178659"></a>

## Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 944 · function

```
FName Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice(EAudioDeviceRole InRole) const
```

AST · строки 944–953

```
946 Объявляет — FReadScopeLock MapReadLock(CacheMutationLock);
948 Если (ensure(InRole >= EAudioDeviceRole::Console && InRole < EAudioDeviceRole::COUNT))
950   Возвращает DefaultRenderId[(int32)InRole]
952 Возвращает NAME_None
```

<a id="sym-1178660"></a>

## Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 955 · function

```
FName Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice_NoLock() const
```

AST · строки 955–966

```
957 Если (!DefaultRenderId[(int32)EAudioDeviceRole::Console].IsNone())
959   Возвращает DefaultRenderId[(int32)EAudioDeviceRole::Console]
961 Если (!DefaultRenderId[(int32)EAudioDeviceRole::Multimedia].IsNone())
963   Возвращает DefaultRenderId[(int32)EAudioDeviceRole::Multimedia]
965 Возвращает NAME_None
```

<a id="sym-1178661"></a>

## Audio::FWindowsMMDeviceCache::FindDefaultOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 968 · function

```
TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::FindDefaultOutputDevice() const
```

Возвращает результат FindActiveOutputDevice с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает FindActiveOutputDevice(NAME_None)
```

<a id="sym-1178662"></a>

## Audio::FWindowsMMDeviceCache::FindActiveOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 973 · function

```
TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::FindActiveOutputDevice(FName InDeviceID) const
```

AST · строки 973–1023

```
975 Вызывает SCOPED_NAMED_EVENT(FWindowsMMDeviceCache_FindActiveOutputDevice, FColor::Blue)
977 Объявляет — FReadScopeLock MapReadLock(CacheMutationLock);
980 Объявляет — const FName DefaultOutputDevice = GetDefaultOutputDevice_NoLock();
983 Если (InDeviceID.IsNone())
985   Записывает в InDeviceID значение DefaultOutputDevice
986   Если (InDeviceID.IsNone())
989     Возвращает {}
994 Если (const FCacheEntry* Found = Cache.Find(InDeviceID))
996   Объявляет — FReadScopeLock EntryReadLock(Found->MutationLock);
997   Если (Found->State == EAudioDeviceState::Active && Found->Type == EDeviceEndpointType::Render)
1000     Объявляет — FAudioPlatformDeviceInfo Info;
1001     Вызывает MakeDeviceInfo(*Found, DefaultOutputDevice, Info)
1002     Возвращает Info
1006 Если (bIsAggregateDeviceSupportEnabled)
1014   Объявляет — TOptional<FAudioPlatformDeviceInfo> Info = GetAggregateHardwareDeviceInfo(InDeviceID, EDeviceEndpointType::Render);
1015   Если (Info.IsSet())
1017     Возвращает Info
1022 Возвращает {}
```

<a id="sym-1178663"></a>

## Audio::FWindowsMMDeviceCache::IsAggregateDeviceSupportEnabled

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMDeviceInfoCache.cpp, строка 1025 · function

```
bool Audio::FWindowsMMDeviceCache::IsAggregateDeviceSupportEnabled() const
```

AST · строки 1025–1028

```
1027 Возвращает bIsAggregateDeviceSupportEnabled || WindowsMMCvarUtils::IsAggregateDeviceSupportCVarEnabled()
```

<a id="sym-1178664"></a>

## Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 21 · function

```
bool Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications(const TComPtr<IMMDevice> & InDevice)
```

AST · строки 21–50

```
23 Объявляет — FScopeLock Lock(&SessionRegistrationCS);
26 Если (DeviceListeningToSessionEvents == InDevice)
28   Возвращает true
31 Вызывает UnregisterForSessionNotifications()
33 Записывает в DeviceListeningToSessionEvents значение InDevice
35 Если (InDevice)
37   Если (SUCCEEDED(InDevice->Activate(__uuidof(IAudioSessionManager), CLSCTX_INPROC_SERVER, NULL, (void**)&SessionManager)))
39     Если (SUCCEEDED(SessionManager->GetAudioSessionControl(NULL, 0, &SessionControls)))
41       Если (SUCCEEDED(SessionControls->RegisterAudioSessionNotification(this)))
43         Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMNotificationClient: Registering for sessions events for '%ls'", *GetFriendlyName(DeviceListeningToSessionEvents.Get()))
44         Возвращает true
49 Возвращает false
```

<a id="sym-1178665"></a>

## Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 52 · function

```
bool Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications(const FString & InDeviceId)
```

AST · строки 52–59

```
54 Если (TComPtr<IMMDevice> Device = GetDevice(InDeviceId))
56   Возвращает RegisterForSessionNotifications(Device)
58 Возвращает false
```

<a id="sym-1178666"></a>

## Audio::FWindowsMMNotificationClient::OnSessionDisconnected

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 62 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnSessionDisconnected(AudioSessionDisconnectReason InDisconnectReason)
```

Границы Ctags · строки 62–83

```
64 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "Session Disconnect: Reason=%ls, DeviceBound=%ls, HasDisconnectSessionHappened=%d", ToString(InDisconnectReason), *GetFriendlyName(DeviceListeningToSessionEvents), (int32)bHasDisconnectSessionHappened)
67 Если (!bHasDisconnectSessionHappened)
70   Объявляет — FReadScopeLock Lock(ListenersSetRwLock);
71   Объявляет — Audio::IAudioMixerDeviceChangedListener::EDisconnectReason Reason = AudioSessionDisconnectToEDisconnectReason(InDisconnectReason);
72   Перебор — for (Audio::IAudioMixerDeviceChangedListener* i : Listeners)
74     Вызывает i->OnSessionDisconnect(Reason)
79   Записывает в bHasDisconnectSessionHappened значение true
82 Возвращает S_OK
```

<a id="sym-1178667"></a>

## Audio::FWindowsMMNotificationClient::OnStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 85 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnStateChanged(AudioSessionState NewState)
```

Границы Ctags · строки 85–88

```
87 Возвращает S_OK
```

<a id="sym-1178668"></a>

## Audio::FWindowsMMNotificationClient::OnGroupingParamChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 90 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnGroupingParamChanged(LPCGUID NewGroupingParam,LPCGUID EventContext)
```

Границы Ctags · строки 90–93

```
92 Возвращает S_OK
```

<a id="sym-1178669"></a>

## Audio::FWindowsMMNotificationClient::OnChannelVolumeChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 95 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnChannelVolumeChanged(DWORD ChannelCount,float NewChannelVolumeArray[],DWORD ChangedChannel,LPCGUID EventContext)
```

Границы Ctags · строки 95–98

```
97 Возвращает S_OK
```

<a id="sym-1178670"></a>

## Audio::FWindowsMMNotificationClient::OnSimpleVolumeChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 100 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnSimpleVolumeChanged(float NewVolume,BOOL NewMute,LPCGUID EventContext)
```

Границы Ctags · строки 100–103

```
102 Возвращает S_OK
```

<a id="sym-1178671"></a>

## Audio::FWindowsMMNotificationClient::OnIconPathChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 105 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnIconPathChanged(LPCWSTR NewIconPath,LPCGUID EventContext)
```

Границы Ctags · строки 105–108

```
107 Возвращает S_OK
```

<a id="sym-1178672"></a>

## Audio::FWindowsMMNotificationClient::OnDisplayNameChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 110 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDisplayNameChanged(LPCWSTR NewDisplayName,LPCGUID EventContext)
```

Границы Ctags · строки 110–113

```
112 Возвращает S_OK
```

<a id="sym-1178673"></a>

## Audio::FWindowsMMNotificationClient::UnRegisterDeviceDeviceChangedListener

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 116 · function

```
void Audio::FWindowsMMNotificationClient::UnRegisterDeviceDeviceChangedListener(Audio::IAudioMixerDeviceChangedListener * DeviceChangedListener)
```

AST · строки 116–121

```
119 Объявляет — FWriteScopeLock Lock(ListenersSetRwLock);
120 Вызывает Listeners.Remove(DeviceChangedListener)
```

<a id="sym-1178674"></a>

## Audio::FWindowsMMNotificationClient::RegisterDeviceChangedListener

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 123 · function

```
void Audio::FWindowsMMNotificationClient::RegisterDeviceChangedListener(Audio::IAudioMixerDeviceChangedListener * DeviceChangedListener)
```

AST · строки 123–128

```
126 Объявляет — FWriteScopeLock Lock(ListenersSetRwLock);
127 Вызывает Listeners.Add(DeviceChangedListener)
```

<a id="sym-1178675"></a>

## Audio::FWindowsMMNotificationClient::AddRef

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 136 · function

```
ULONG STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::AddRef()
```

Возвращает результат InterlockedIncrement с аргументами &Ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает InterlockedIncrement(&Ref)
```

<a id="sym-1178676"></a>

## Audio::FWindowsMMNotificationClient::Release

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 141 · function

```
ULONG STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::Release()
```

Границы Ctags · строки 141–149

```
143 Объявляет — ULONG ulRef = InterlockedDecrement(&Ref);
144 Если (0 == ulRef)
146   Операция — delete this
148 Возвращает ulRef
```

<a id="sym-1178677"></a>

## Audio::FWindowsMMNotificationClient::QueryInterface

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 156 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::QueryInterface(const IID & IId,void ** UnknownPtrPtr)
```

Границы Ctags · строки 156–192

```
164 Если (!UnknownPtrPtr)
166   Возвращает E_POINTER
175 Если (IId == __uuidof(IMMNotificationClient) || IId == __uuidof(IUnknown))
177   Записывает в *UnknownPtrPtr значение (IMMNotificationClient*)(this)
178   Вызывает AddRef()
179   Возвращает S_OK
181 Иначе
181   Если (IId == __uuidof(IAudioSessionEvents))
183     Записывает в *UnknownPtrPtr значение (IAudioSessionEvents*)this
184     Вызывает AddRef()
185     Возвращает S_OK
190 Записывает в *UnknownPtrPtr значение nullptr
191 Возвращает E_NOINTERFACE
```

<a id="sym-1178678"></a>

## Audio::FWindowsMMNotificationClient::OnPropertyValueChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 194 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnPropertyValueChanged(LPCWSTR pwstrDeviceId,const PROPERTYKEY key)
```

Границы Ctags · строки 194–241

```
196 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Verbose, "OnPropertyValueChanged: %ls : %ls", *GetFriendlyName(pwstrDeviceId), *ToFString(key))
198 Если (key.fmtid == PKEY_AudioEngine_DeviceFormat.fmtid)
201   Объявляет — FString DeviceId = pwstrDeviceId;
202   Объявляет — TComPtr<IMMDevice> Device;
203   Объявляет — HRESULT Hr = DeviceEnumerator->GetDevice(*DeviceId, &Device);
206   Объявляет — TComPtr<IPropertyStore> PropertyStore;
207   Если (SUCCEEDED(Hr) && Device)
209     Записывает в Hr значение Device->OpenPropertyStore(STGM_READ, &PropertyStore)
210     Если (SUCCEEDED(Hr) && PropertyStore)
213       Объявляет — PROPVARIANT Prop;
214       Вызывает PropVariantInit(&Prop)
216       Если (key.fmtid == PKEY_AudioEngine_DeviceFormat.fmtid)
219         Если (SUCCEEDED(PropertyStore->GetValue(key, &Prop)) && Prop.blob.pBlobData)
221           Объявляет — const WAVEFORMATEX* WaveFormatEx = (const WAVEFORMATEX*)(Prop.blob.pBlobData);
223           Объявляет — Audio::IAudioMixerDeviceChangedListener::FFormatChangedData FormatChanged;
224           Записывает в FormatChanged.NumChannels значение FMath::Clamp((int32)WaveFormatEx->nChannels, 2, 8)
225           Записывает в FormatChanged.SampleRate значение WaveFormatEx->nSamplesPerSec
226           Записывает в FormatChanged.ChannelBitmask значение WaveFormatEx->wFormatTag == WAVE_FORMAT_EXTENSIBLE ? ((const WAVEFORMATEXTENSIBLE*)WaveFormatEx)->dwChannelMask : 0
229           Объявляет — FReadScopeLock ReadLock(ListenersSetRwLock);
230           Перебор — for (Audio::IAudioMixerDeviceChangedListener* i : Listeners)
232             Вызывает i->OnFormatChanged(DeviceId, FormatChanged)
236       Вызывает PropVariantClear(&Prop)
240 Возвращает S_OK
```

<a id="sym-1178679"></a>

## Audio::FWindowsMMNotificationClient::GetDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 243 · function

```
TComPtr<IMMDevice> Audio::FWindowsMMNotificationClient::GetDevice(const FString InDeviceID) const
```

AST · строки 243–255

```
246 Объявляет — TComPtr<IMMDevice> Device;
247 Объявляет — HRESULT Hr = DeviceEnumerator->GetDevice(*InDeviceID, &Device);
248 Если (SUCCEEDED(Hr))
250   Возвращает Device
254 Возвращает {}
```

<a id="sym-1178680"></a>

## Audio::FWindowsMMNotificationClient::ReleaseClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 257 · function

```
uint32 Audio::FWindowsMMNotificationClient::ReleaseClient()
```

Возвращает результат Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает Release()
```

<a id="sym-1178681"></a>

## Audio::FWindowsMMNotificationClient::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 262 · function

```
FString Audio::FWindowsMMNotificationClient::GetFriendlyName(const TComPtr<IMMDevice> & InDevice)
```

AST · строки 262–293

```
264 Объявляет — FString FriendlyName = "[No Friendly Name for Device]";
266 Если (InDevice)
269   Объявляет — TComPtr<IPropertyStore> PropStore;
270   Объявляет — HRESULT Hr = InDevice->OpenPropertyStore(STGM_READ, &PropStore);
273   Если (SUCCEEDED(Hr) && PropStore)
275     Объявляет — PROPVARIANT PropString;
276     Вызывает PropVariantInit(&PropString)
279     Записывает в Hr значение PropStore->GetValue(PKEY_Device_FriendlyName, &PropString)
280     Если (SUCCEEDED(Hr))
283       Если (PropString.pwszVal)
285         Записывает в FriendlyName значение PropString.pwszVal
289     Вызывает PropVariantClear(&PropString)
292 Возвращает FriendlyName
```

<a id="sym-1178682"></a>

## Audio::FWindowsMMNotificationClient::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 295 · function

```
FString Audio::FWindowsMMNotificationClient::GetFriendlyName(const FString InDeviceID)
```

AST · строки 295–310

```
297 Если (InDeviceID.IsEmpty())
299   Возвращает TEXT("System Default")
302 Объявляет — FString FriendlyName = "[No Friendly Name for Device]";
305 Если (TComPtr<IMMDevice> Device = GetDevice(*InDeviceID))
307   Возвращает GetFriendlyName(Device)
309 Возвращает FriendlyName
```

<a id="sym-1178683"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 313 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceStateChanged(LPCWSTR pwstrDeviceId,DWORD dwNewState)
```

Границы Ctags · строки 313–335

```
315 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Display, "FWindowsMMNotificationClient: OnDeviceStateChanged: %ls, %d", *GetFriendlyName(pwstrDeviceId), dwNewState)
317 Если (WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps())
319   Возвращает S_OK
322 Объявляет — bool bIsRender = IsRenderDevice(pwstrDeviceId);
323 Если (dwNewState == DEVICE_STATE_ACTIVE || dwNewState == DEVICE_STATE_DISABLED || dwNewState == DEVICE_STATE_UNPLUGGED || dwNewState == DEVICE_STATE_NOTPRESENT)
325   Объявляет — Audio::EAudioDeviceState State = ConvertWordToDeviceState(dwNewState);
327   Объявляет — FString DeviceString(pwstrDeviceId);
328   Объявляет — FReadScopeLock ReadLock(ListenersSetRwLock);
329   Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
331     Вызывает Listener->OnDeviceStateChanged(DeviceString, State, bIsRender)
334 Возвращает S_OK
```

<a id="sym-1178684"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceRemoved

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 337 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceRemoved(LPCWSTR pwstrDeviceId)
```

Границы Ctags · строки 337–354

```
339 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Display, "FWindowsMMNotificationClient: OnDeviceRemoved: %ls", *GetFriendlyName(pwstrDeviceId))
341 Если (WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps())
343   Возвращает S_OK
346 Объявляет — bool bIsRender = IsRenderDevice(pwstrDeviceId);
347 Объявляет — FString DeviceString(pwstrDeviceId);
348 Объявляет — FReadScopeLock ReadLock(ListenersSetRwLock);
349 Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
351   Вызывает Listener->OnDeviceRemoved(DeviceString, bIsRender)
353 Возвращает S_OK
```

<a id="sym-1178685"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceAdded

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 356 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceAdded(LPCWSTR pwstrDeviceId)
```

Границы Ctags · строки 356–373

```
358 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Display, "FWindowsMMNotificationClient: OnDeviceAdded: %ls", *GetFriendlyName(pwstrDeviceId))
360 Если (WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps())
362   Возвращает S_OK
365 Объявляет — bool bIsRender = IsRenderDevice(pwstrDeviceId);
366 Объявляет — FString DeviceString(pwstrDeviceId);
367 Объявляет — FReadScopeLock ReadLock(ListenersSetRwLock);
368 Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
370   Вызывает Listener->OnDeviceAdded(DeviceString, bIsRender)
372 Возвращает S_OK
```

<a id="sym-1178686"></a>

## Audio::FWindowsMMNotificationClient::IsRenderDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 375 · function

```
bool Audio::FWindowsMMNotificationClient::IsRenderDevice(const FString & InDeviceId) const
```

AST · строки 375–391

```
377 Объявляет — bool bIsRender = true;
378 Если (TComPtr<IMMDevice> Device = GetDevice(InDeviceId))
380   Объявляет — TComPtr<IMMEndpoint> Endpoint;
381   Если (SUCCEEDED(Device->QueryInterface(IID_PPV_ARGS(&Endpoint))))
383     Объявляет — EDataFlow DataFlow = eRender;
384     Если (SUCCEEDED(Endpoint->GetDataFlow(&DataFlow)))
386       Записывает в bIsRender значение DataFlow == eRender
390 Возвращает bIsRender
```

<a id="sym-1178687"></a>

## Audio::FWindowsMMNotificationClient::OnDefaultDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 393 · function

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDefaultDeviceChanged(EDataFlow InFlow,ERole InRole,LPCWSTR pwstrDeviceId)
```

Границы Ctags · строки 393–445

```
395 Вызывает UE_CLOGF(WindowsMMCvarUtils::ShouldLogDeviceSwaps(), LogAudioEnumeration, Display, "FWindowsMMNotificationClient: OnDefaultDeviceChanged: %ls, %ls, %ls - %ls", ToString(InFlow), ToString(InRole), pwstrDeviceId, *GetFriendlyName(pwstrDeviceId))
398 Объявляет — Audio::EAudioDeviceRole AudioDeviceRole;
400 Если (WindowsMMCvarUtils::ShouldIgnoreDeviceSwaps())
402   Возвращает S_OK
405 Если (InRole == eConsole)
407   Записывает в AudioDeviceRole значение Audio::EAudioDeviceRole::Console
409 Иначе
409   Если (InRole == eMultimedia)
411     Записывает в AudioDeviceRole значение Audio::EAudioDeviceRole::Multimedia
413   Иначе
415     Записывает в AudioDeviceRole значение Audio::EAudioDeviceRole::Communications
418 Объявляет — FString DeviceString(pwstrDeviceId);
419 Если (InFlow == eRender)
421   Объявляет — FReadScopeLock Lock(ListenersSetRwLock);
422   Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
424     Вызывает Listener->OnDefaultRenderDeviceChanged(AudioDeviceRole, DeviceString)
427 Иначе
427   Если (InFlow == eCapture)
429     Объявляет — FReadScopeLock Lock(ListenersSetRwLock);
430     Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
432       Вызывает Listener->OnDefaultCaptureDeviceChanged(AudioDeviceRole, DeviceString)
435   Иначе
437     Объявляет — FReadScopeLock Lock(ListenersSetRwLock);
438     Перебор — for (Audio::IAudioMixerDeviceChangedListener* Listener : Listeners)
440       Вызывает Listener->OnDefaultCaptureDeviceChanged(AudioDeviceRole, DeviceString)
441       Вызывает Listener->OnDefaultRenderDeviceChanged(AudioDeviceRole, DeviceString)
444 Возвращает S_OK
```

<a id="sym-1178688"></a>

## Audio::FWindowsMMNotificationClient::~FWindowsMMNotificationClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 447 · function

```
Audio::FWindowsMMNotificationClient::~FWindowsMMNotificationClient()
```

AST · строки 447–464

```
449 Ветка препроцессора — #if PLATFORM_WINDOWS
450   Вызывает UnregisterForSessionNotifications()
453 Если (DeviceEnumerator)
455   Вызывает DeviceEnumerator->UnregisterEndpointNotificationCallback(this)
458 Ветка препроцессора — #if PLATFORM_WINDOWS
459   Если (bComInitialized)
461     Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-1178689"></a>

## Audio::FWindowsMMNotificationClient::UnregisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 467 · function

```
void Audio::FWindowsMMNotificationClient::UnregisterForSessionNotifications()
```

AST · строки 467–487

```
469 Объявляет — FScopeLock Lock(&SessionRegistrationCS);
472 Если (SessionControls)
474   Вызывает UE_LOGF(LogAudioEnumeration, Verbose, "FWindowsMMNotificationClient: Unregistering for sessions events for device '%ls'", DeviceListeningToSessionEvents ? *GetFriendlyName(DeviceListeningToSessionEvents.Get()) : TEXT("None"))
475   Вызывает SessionControls->UnregisterAudioSessionNotification(this)
476   Вызывает SessionControls.Reset()
478 Если (SessionManager)
480   Вызывает SessionManager.Reset()
483 Вызывает DeviceListeningToSessionEvents.Reset()
486 Записывает в bHasDisconnectSessionHappened значение false
```

<a id="sym-1178690"></a>

## Audio::FWindowsMMNotificationClient::FWindowsMMNotificationClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMNotificationClient.cpp, строка 490 · function

```
Audio::FWindowsMMNotificationClient::FWindowsMMNotificationClient()
```

AST · строки 490–513

```
492 Ветка препроцессора — #if PLATFORM_WINDOWS
493   Записывает в bComInitialized значение FWindowsPlatformMisc::CoInitialize()
496 Объявляет — HRESULT Result = CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&DeviceEnumerator));
497 Если (Result == S_OK)
499   Вызывает DeviceEnumerator->RegisterEndpointNotificationCallback(this)
502 Ветка препроцессора — #if PLATFORM_WINDOWS
504   Если (DeviceEnumerator)
506     Объявляет — TComPtr<IMMDevice> DefaultDevice;
507     Если (SUCCEEDED(DeviceEnumerator->GetDefaultAudioEndpoint(eRender, eConsole, &DefaultDevice)))
509       Вызывает RegisterForSessionNotifications(DefaultDevice)
```

<a id="sym-1178691"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 21 · function

```
const TCHAR * Audio::ToString(AudioSessionDisconnectReason InDisconnectReason)
```

AST · строки 21–40

```
23 Ветка препроцессора — #if !NO_LOGGING
24   Операция — #define CASE_TO_STRING(X) case AudioSessionDisconnectReason::X: return TEXT(#X)
25   Выбор ветви — switch (InDisconnectReason)
27     Вызывает CASE_TO_STRING(DisconnectReasonDeviceRemoval)
28     Вызывает CASE_TO_STRING(DisconnectReasonServerShutdown)
29     Вызывает CASE_TO_STRING(DisconnectReasonFormatChanged)
30     Вызывает CASE_TO_STRING(DisconnectReasonSessionLogoff)
31     Вызывает CASE_TO_STRING(DisconnectReasonSessionDisconnected)
32     Вызывает CASE_TO_STRING(DisconnectReasonExclusiveModeOverride)
33     Ветка default
34       Вызывает checkNoEntry()
35       Выходит из ближайшего цикла или switch — break;
37   Операция — #undef CASE_TO_STRING
39 Возвращает TEXT("Unknown")
```

<a id="sym-1178692"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 42 · function

```
const TCHAR * Audio::ToString(ERole InRole)
```

AST · строки 42–58

```
44 Ветка препроцессора — #if !NO_LOGGING
45   Операция — #define CASE_TO_STRING(X) case ERole::X: return TEXT(#X)
46   Выбор ветви — switch (InRole)
48     Вызывает CASE_TO_STRING(eConsole)
49     Вызывает CASE_TO_STRING(eMultimedia)
50     Вызывает CASE_TO_STRING(eCommunications)
51     Ветка default
52       Вызывает checkNoEntry()
53       Выходит из ближайшего цикла или switch — break;
55   Операция — #undef CASE_TO_STRING
57 Возвращает TEXT("Unknown")
```

<a id="sym-1178693"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 60 · function

```
const TCHAR * Audio::ToString(EDataFlow InFlow)
```

AST · строки 60–76

```
62 Ветка препроцессора — #if !NO_LOGGING
63   Операция — #define CASE_TO_STRING(X) case EDataFlow::X: return TEXT(#X)
64   Выбор ветви — switch (InFlow)
66     Вызывает CASE_TO_STRING(eRender)
67     Вызывает CASE_TO_STRING(eCapture)
68     Вызывает CASE_TO_STRING(eAll)
69     Ветка default
70       Вызывает checkNoEntry()
71       Выходит из ближайшего цикла или switch — break;
74 Операция — #undef CASE_TO_STRING
75 Возвращает TEXT("Unknown")
```

<a id="sym-1178694"></a>

## Audio::ToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 78 · function

```
FString Audio::ToFString(const PROPERTYKEY InKey)
```

AST · строки 78–106

```
80 Ветка препроцессора — #if PLATFORM_WINDOWS
81   Ветка препроцессора — #if !NO_LOGGING
82     Операция — #define IF_PROP_STRING(PROP) if(InKey.fmtid == PROP.fmtid) return TEXT(#PROP)
84     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_PhysicalSpeakers)
85     Вызывает IF_PROP_STRING(PKEY_AudioEngine_DeviceFormat)
86     Вызывает IF_PROP_STRING(PKEY_AudioEngine_OEMFormat)
87     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_Association)
88     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_ControlPanelPageProvider)
89     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_Disable_SysFx)
90     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_FormFactor)
91     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_FullRangeSpeakers)
92     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_GUID)
93     Вызывает IF_PROP_STRING(PKEY_AudioEndpoint_Supports_EventDriven_Mode)
95     Операция — #undef IF_PROP_STRING
97     Объявляет — TCHAR KeyString[PKEYSTR_MAX];
98     Объявляет — HRESULT HR = PSStringFromPropertyKey(InKey, KeyString, ARRAYSIZE(KeyString));
99     Если (SUCCEEDED(HR))
101       Возвращает FString(KeyString)
105 Возвращает TEXT("Unknown")
```

<a id="sym-1178695"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 108 · function

```
const TCHAR * Audio::ToString(EAudioDeviceRole InRole)
```

AST · строки 108–120

```
110 Операция — #define CASE_TO_STRING(X) case EAudioDeviceRole::X: return TEXT(#X)
111 Выбор ветви — switch (InRole)
113   Вызывает CASE_TO_STRING(Console)
114   Вызывает CASE_TO_STRING(Multimedia)
115   Вызывает CASE_TO_STRING(Communications)
116   Ветка default
117     Возвращает TEXT("Unknown")
119 Операция — #undef CASE_TO_STRING
```

<a id="sym-1178696"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 122 · function

```
const TCHAR * Audio::ToString(EAudioDeviceState InState)
```

AST · строки 122–135

```
124 Операция — #define CASE_TO_STRING(X) case EAudioDeviceState::X: return TEXT(#X)
125 Выбор ветви — switch (InState)
127   Вызывает CASE_TO_STRING(Active)
128   Вызывает CASE_TO_STRING(Disabled)
129   Вызывает CASE_TO_STRING(NotPresent)
130   Вызывает CASE_TO_STRING(Unplugged)
131   Ветка default
132     Возвращает TEXT("Unknown")
134 Операция — #undef CASE_TO_STRING
```

<a id="sym-1178697"></a>

## Audio::ToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 137 · function

```
FString Audio::ToFString(const TArray<EAudioMixerChannel::Type> & InChannels)
```

AST · строки 137–148

```
139 Объявляет — FString ChannelString;
140 Объявляет — static const int32 ApproxChannelNameLength = 18;
141 Вызывает ChannelString.Reserve(ApproxChannelNameLength * InChannels.Num())
142 Перебор — for (EAudioMixerChannel::Type i : InChannels)
144   Вызывает ChannelString.Append(EAudioMixerChannel::ToString(i))
145   Вызывает ChannelString.Append(TEXT("|"))
147 Возвращает ChannelString
```

<a id="sym-1178698"></a>

## Audio::AudioClientErrorToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Private/WindowsMMStringUtils.cpp, строка 150 · function

```
FString Audio::AudioClientErrorToFString(HRESULT InResult)
```

AST · строки 150–222

```
152 Операция — #define CASE_AND_STRING(RESULT) case HRESULT(RESULT): return TEXT(#RESULT)
154 Выбор ветви — switch (InResult)
156   Ветка HRESULT(REGDB_E_CLASSNOTREG)
156     Возвращает TEXT("REGDB_E_CLASSNOTREG")
157   Ветка HRESULT(CLASS_E_NOAGGREGATION)
157     Возвращает TEXT("CLASS_E_NOAGGREGATION")
158   Ветка HRESULT(E_NOINTERFACE)
158     Возвращает TEXT("E_NOINTERFACE")
159   Ветка HRESULT(E_POINTER)
159     Возвращает TEXT("E_POINTER")
160   Ветка HRESULT(E_INVALIDARG)
160     Возвращает TEXT("E_INVALIDARG")
161   Ветка HRESULT(E_OUTOFMEMORY)
161     Возвращает TEXT("E_OUTOFMEMORY")
164     Вызывает CASE_AND_STRING(AUDCLNT_E_NOT_INITIALIZED)
165     Вызывает CASE_AND_STRING(AUDCLNT_E_ALREADY_INITIALIZED)
166     Вызывает CASE_AND_STRING(AUDCLNT_E_WRONG_ENDPOINT_TYPE)
167     Вызывает CASE_AND_STRING(AUDCLNT_E_DEVICE_INVALIDATED)
168     Вызывает CASE_AND_STRING(AUDCLNT_E_NOT_STOPPED)
169     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFFER_TOO_LARGE)
170     Вызывает CASE_AND_STRING(AUDCLNT_E_OUT_OF_ORDER)
171     Вызывает CASE_AND_STRING(AUDCLNT_E_UNSUPPORTED_FORMAT)
172     Вызывает CASE_AND_STRING(AUDCLNT_E_INVALID_SIZE)
173     Вызывает CASE_AND_STRING(AUDCLNT_E_DEVICE_IN_USE)
174     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFFER_OPERATION_PENDING)
175     Вызывает CASE_AND_STRING(AUDCLNT_E_THREAD_NOT_REGISTERED)
176     Вызывает CASE_AND_STRING(AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED)
177     Вызывает CASE_AND_STRING(AUDCLNT_E_ENDPOINT_CREATE_FAILED)
178     Вызывает CASE_AND_STRING(AUDCLNT_E_SERVICE_NOT_RUNNING)
179     Вызывает CASE_AND_STRING(AUDCLNT_E_EVENTHANDLE_NOT_EXPECTED)
180     Вызывает CASE_AND_STRING(AUDCLNT_E_EXCLUSIVE_MODE_ONLY)
181     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFDURATION_PERIOD_NOT_EQUAL)
182     Вызывает CASE_AND_STRING(AUDCLNT_E_EVENTHANDLE_NOT_SET)
183     Вызывает CASE_AND_STRING(AUDCLNT_E_INCORRECT_BUFFER_SIZE)
184     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFFER_SIZE_ERROR)
185     Вызывает CASE_AND_STRING(AUDCLNT_E_CPUUSAGE_EXCEEDED)
186     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFFER_ERROR)
187     Вызывает CASE_AND_STRING(AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED)
188     Вызывает CASE_AND_STRING(AUDCLNT_E_INVALID_DEVICE_PERIOD)
189     Вызывает CASE_AND_STRING(AUDCLNT_E_INVALID_STREAM_FLAG)
190     Вызывает CASE_AND_STRING(AUDCLNT_E_ENDPOINT_OFFLOAD_NOT_CAPABLE)
191     Вызывает CASE_AND_STRING(AUDCLNT_E_OUT_OF_OFFLOAD_RESOURCES)
192     Вызывает CASE_AND_STRING(AUDCLNT_E_OFFLOAD_MODE_ONLY)
193     Вызывает CASE_AND_STRING(AUDCLNT_E_NONOFFLOAD_MODE_ONLY)
194     Вызывает CASE_AND_STRING(AUDCLNT_E_RESOURCES_INVALIDATED)
195     Вызывает CASE_AND_STRING(AUDCLNT_E_RAW_MODE_UNSUPPORTED)
196     Вызывает CASE_AND_STRING(AUDCLNT_E_ENGINE_PERIODICITY_LOCKED)
197     Вызывает CASE_AND_STRING(AUDCLNT_E_ENGINE_FORMAT_LOCKED)
198     Вызывает CASE_AND_STRING(AUDCLNT_S_BUFFER_EMPTY)
199     Вызывает CASE_AND_STRING(AUDCLNT_S_THREAD_ALREADY_REGISTERED)
200     Вызывает CASE_AND_STRING(AUDCLNT_S_POSITION_STALLED)
202   Операция — #undef CASE_AND_STRING
204   Ветка HRESULT(0xe000020b)
204     Возвращает TEXT("ERROR_NO_SUCH_DEVINST")
205   Ветка HRESULT(0x80010108)
205     Возвращает TEXT("RPC_E_DISCONNECTED")
207   Ветка default
210     Объявляет — TCHAR Buffer[1024] = { 0 };
211     Объявляет — FString Msg(FPlatformMisc::GetSystemErrorMessage(Buffer, UE_ARRAY_COUNT(Buffer), InResult));
214     Если (Msg.IsEmpty())
216       Записывает в Msg значение FString::Printf(TEXT("0x%x (UNKNOWN)"), InResult)
219     Возвращает Msg
```

<a id="sym-1178699"></a>

## Audio::FScopeComString::UE_NONCOPYABLE

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 20 · function

```
Audio::FScopeComString::UE_NONCOPYABLE(FScopeComString) const
```

Границы Ctags · строки 20–25

```
24 Возвращает StringPtr
```

<a id="sym-1178700"></a>

## Audio::FScopeComString::operator bool

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 27 · function

```
Audio::FScopeComString::operator bool() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Get() != nullptr
```

<a id="sym-1178701"></a>

## Audio::FScopeComString::FScopeComString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 32 · function

```
Audio::FScopeComString::FScopeComString(LPTSTR InStringPtr=nullptr)
```

AST · строки 32–34

```
33 Инициализирует — : StringPtr(InStringPtr)
34 Пустое тело функции.
```

<a id="sym-1178702"></a>

## Audio::FScopeComString::~FScopeComString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 36 · function

```
Audio::FScopeComString::~FScopeComString()
```

AST · строки 36–42

```
38 Если (StringPtr)
40   Вызывает CoTaskMemFree(StringPtr)
```

<a id="sym-1178703"></a>

## Audio::FScopedCoInitialize::FScopedCoInitialize

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 48 · function

```
Audio::FScopedCoInitialize::FScopedCoInitialize()
```

AST · строки 48–53

```
50 Ветка препроцессора — #if PLATFORM_WINDOWS
51   Записывает в bCoInitialized значение FPlatformMisc::CoInitialize(ECOMModel::Multithreaded)
```

<a id="sym-1178704"></a>

## Audio::FScopedCoInitialize::~FScopedCoInitialize

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/ScopedCom.h, строка 55 · function

```
Audio::FScopedCoInitialize::~FScopedCoInitialize()
```

AST · строки 55–63

```
57 Ветка препроцессора — #if PLATFORM_WINDOWS
58   Если (bCoInitialized)
60     Вызывает FPlatformMisc::CoUninitialize()
```

<a id="sym-1178705"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::operator =

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 47 · prototype

```
FCacheEntry & Audio::FWindowsMMDeviceCache::FCacheEntry::operator =(const FCacheEntry & InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178619)

<a id="sym-1178706"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::operator =

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 49 · prototype

```
FCacheEntry & Audio::FWindowsMMDeviceCache::FCacheEntry::operator =(FCacheEntry && InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178618)

<a id="sym-1178707"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 51 · prototype

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(const FCacheEntry & InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178622)

<a id="sym-1178708"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 53 · prototype

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(FCacheEntry && InOther)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178621)

<a id="sym-1178709"></a>

## Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 55 · prototype

```
Audio::FWindowsMMDeviceCache::FCacheEntry::FCacheEntry(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178620)

<a id="sym-1178710"></a>

## Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 65 · prototype

```
UE_API Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178624)

<a id="sym-1178711"></a>

## Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 66 · prototype

```
UE_API Audio::FWindowsMMDeviceCache::FWindowsMMDeviceCache(bool bInEnableAggregateDeviceSupport)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178623)

<a id="sym-1178712"></a>

## Audio::FWindowsMMDeviceCache::~FWindowsMMDeviceCache

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 67 · prototype

```
Audio::FWindowsMMDeviceCache::~FWindowsMMDeviceCache()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178713"></a>

## Audio::FWindowsMMDeviceCache::EnumerateChannelMask

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 69 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::EnumerateChannelMask(uint32 InMask,FCacheEntry & OutInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178628)

<a id="sym-1178714"></a>

## Audio::FWindowsMMDeviceCache::EnumerateChannelFormat

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 71 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::EnumerateChannelFormat(const WAVEFORMATEX * InFormat,FCacheEntry & OutInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178629)

<a id="sym-1178715"></a>

## Audio::FWindowsMMDeviceCache::QueryDeviceDataFlow

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 73 · prototype

```
UE_API EDeviceEndpointType Audio::FWindowsMMDeviceCache::QueryDeviceDataFlow(const TComPtr<IMMDevice> & InDevice) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178630)

<a id="sym-1178716"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDeviceProps

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 75 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::EnumerateDeviceProps(const TComPtr<IMMDevice> & InDevice,FCacheEntry & OutInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178631)

<a id="sym-1178717"></a>

## Audio::FWindowsMMDeviceCache::EnumerateHardwareTopology

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 77 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::EnumerateHardwareTopology(const TComPtr<IMMDevice> & InDevice,FCacheEntry & OutInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178633)

<a id="sym-1178718"></a>

## Audio::FWindowsMMDeviceCache::EnumerateEndpoints

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 80 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::EnumerateEndpoints()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178626)

<a id="sym-1178719"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDefaults

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 83 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::EnumerateDefaults()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178627)

<a id="sym-1178720"></a>

## Audio::FWindowsMMDeviceCache::OnDefaultCaptureDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 85 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178637)

<a id="sym-1178721"></a>

## Audio::FWindowsMMDeviceCache::OnDefaultRenderDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 87 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178638)

<a id="sym-1178722"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceAdded

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 89 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnDeviceAdded(const FString & DeviceId,bool bIsRender)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178639)

<a id="sym-1178723"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceRemoved

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 91 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnDeviceRemoved(const FString & DeviceId,bool)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178640)

<a id="sym-1178724"></a>

## Audio::FWindowsMMDeviceCache::BuildCacheEntry

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 93 · prototype

```
UE_API TOptional<FCacheEntry> Audio::FWindowsMMDeviceCache::BuildCacheEntry(const FString & DeviceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1178725"></a>

## Audio::FWindowsMMDeviceCache::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 95 · prototype

```
UE_API FString Audio::FWindowsMMDeviceCache::GetFriendlyName(FName InDeviceId) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178642)

<a id="sym-1178726"></a>

## Audio::FWindowsMMDeviceCache::OnDeviceStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 97 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178643)

<a id="sym-1178727"></a>

## Audio::FWindowsMMDeviceCache::OnFormatChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 99 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::OnFormatChanged(const FString & InDeviceId,const FFormatChangedData & InFormat)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178645)

<a id="sym-1178728"></a>

## Audio::FWindowsMMDeviceCache::MakeDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 101 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::MakeDeviceInfo(const FCacheEntry & InEntry,FName InDefaultDevice,FAudioPlatformDeviceInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178646)

<a id="sym-1178729"></a>

## Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 103 · prototype

```
UE_API TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetAllActiveOutputDevices() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178647)

<a id="sym-1178730"></a>

## Audio::FWindowsMMDeviceCache::IsAggregateHardwareDeviceId

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 105 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::IsAggregateHardwareDeviceId(const FName InDeviceID) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178650)

<a id="sym-1178731"></a>

## Audio::FWindowsMMDeviceCache::GetAggregateHardwareDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 107 · prototype

```
UE_API TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetAggregateHardwareDeviceInfo(const FName InHardwareId,const EDeviceEndpointType InEndpointType) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178651)

<a id="sym-1178732"></a>

## Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 109 · prototype

```
UE_API TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::GetLogicalAggregateDevices(const FName InHardwareId,const EDeviceEndpointType InEndpointType) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178652)

<a id="sym-1178733"></a>

## Audio::FWindowsMMDeviceCache::SynthesizeAggregateDeviceList

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 111 · prototype

```
UE_API TArray<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::SynthesizeAggregateDeviceList(const EDeviceEndpointType InType) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178656)

<a id="sym-1178734"></a>

## Audio::FWindowsMMDeviceCache::Refresh

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 113 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::Refresh()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178625)

<a id="sym-1178735"></a>

## Audio::FWindowsMMDeviceCache::InvalidateDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 115 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::InvalidateDevice(FName InDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178644)

<a id="sym-1178736"></a>

## Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 117 · prototype

```
UE_API FName Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice(EAudioDeviceRole InRole) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178659)

<a id="sym-1178737"></a>

## Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 119 · prototype

```
UE_API FName Audio::FWindowsMMDeviceCache::GetDefaultOutputDevice_NoLock() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178660)

<a id="sym-1178738"></a>

## Audio::FWindowsMMDeviceCache::FindDefaultOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 121 · prototype

```
UE_API TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::FindDefaultOutputDevice() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178661)

<a id="sym-1178739"></a>

## Audio::FWindowsMMDeviceCache::FindActiveOutputDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 123 · prototype

```
UE_API TOptional<FAudioPlatformDeviceInfo> Audio::FWindowsMMDeviceCache::FindActiveOutputDevice(FName InDeviceID) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178662)

<a id="sym-1178740"></a>

## Audio::FWindowsMMDeviceCache::IsAggregateDeviceSupportEnabled

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 125 · prototype

```
UE_API bool Audio::FWindowsMMDeviceCache::IsAggregateDeviceSupportEnabled() const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178663)

<a id="sym-1178741"></a>

## Audio::FWindowsMMDeviceCache::ExtractAggregateDeviceName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 127 · prototype

```
UE_API FString Audio::FWindowsMMDeviceCache::ExtractAggregateDeviceName(const FString & InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178657)

<a id="sym-1178742"></a>

## Audio::FWindowsMMDeviceCache::EnumerateEndpoints_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 131 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::EnumerateEndpoints_NoLock()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178634)

Комментарий исходника

```
Re-enumerates all endpoints into the cache. Caller MUST hold CacheMutationLock for write.
```

<a id="sym-1178743"></a>

## Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 134 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::EnumerateDefaults_NoLock()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178635)

Комментарий исходника

```
Re-reads default render/capture device IDs. Caller MUST hold CacheMutationLock for write.
```

<a id="sym-1178744"></a>

## Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::GetSetKey

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 138 · function

```
KeyInitType Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 138–141

```
140 Возвращает Element.HardwareId
```

<a id="sym-1178745"></a>

## Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::Matches

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 143 · function

```
bool Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.IsEqual с аргументами B, ENameCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает A.IsEqual(B, ENameCase::CaseSensitive)
```

<a id="sym-1178746"></a>

## Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::GetKeyHash

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 148 · function

```
uint32 Audio::FWindowsMMDeviceCache::FCacheKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает GetTypeHash(Key)
```

<a id="sym-1178747"></a>

## Audio::FWindowsMMDeviceCache::GetHardwareInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 162 · prototype

```
UE_API void Audio::FWindowsMMDeviceCache::GetHardwareInfo(TSet<FCacheEntry,FCacheKeyFuncs> & OutUniqueHardwareIds,TMap<FName,FDeviceChannelInfo> & OutDeviceChannelInfos,EDeviceEndpointType InType) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178654)

<a id="sym-1178748"></a>

## Audio::FWindowsMMDeviceCache::CreateAggregateDeviceInfo

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 164 · prototype

```
UE_API FAudioPlatformDeviceInfo Audio::FWindowsMMDeviceCache::CreateAggregateDeviceInfo(const FCacheEntry & InCacheEntry,const FDeviceChannelInfo & InDeviceChannelInfo)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178655)

<a id="sym-1178749"></a>

## Audio::FWindowsMMDeviceCache::ExtractAggregateChannelNumber

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMDeviceInfoCache.h, строка 166 · prototype

```
UE_API int32 Audio::FWindowsMMDeviceCache::ExtractAggregateChannelNumber(const FString & InName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178658)

<a id="sym-1178750"></a>

## Audio::FWindowsMMNotificationClient::FWindowsMMNotificationClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 34 · prototype

```
Audio::FWindowsMMNotificationClient::FWindowsMMNotificationClient()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178690)

<a id="sym-1178751"></a>

## Audio::FWindowsMMNotificationClient::~FWindowsMMNotificationClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 35 · prototype

```
Audio::FWindowsMMNotificationClient::~FWindowsMMNotificationClient()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178688)

<a id="sym-1178752"></a>

## Audio::FWindowsMMNotificationClient::IsRenderDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 38 · prototype

```
bool Audio::FWindowsMMNotificationClient::IsRenderDevice(const FString & InDeviceId) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178686)

Комментарий исходника

```
TODO: Ideally we'd use the cache instead of ask for this.
```

<a id="sym-1178753"></a>

## Audio::FWindowsMMNotificationClient::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 40 · prototype

```
FString Audio::FWindowsMMNotificationClient::GetFriendlyName(const FString InDeviceID)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178682)

<a id="sym-1178754"></a>

## Audio::FWindowsMMNotificationClient::GetFriendlyName

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 41 · prototype

```
FString Audio::FWindowsMMNotificationClient::GetFriendlyName(const TComPtr<IMMDevice> & InDevice)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178681)

<a id="sym-1178755"></a>

## Audio::FWindowsMMNotificationClient::GetDevice

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 43 · prototype

```
TComPtr<IMMDevice> Audio::FWindowsMMNotificationClient::GetDevice(const FString InDeviceID) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178679)

<a id="sym-1178756"></a>

## Audio::FWindowsMMNotificationClient::ReleaseClient

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 44 · prototype

```
uint32 Audio::FWindowsMMNotificationClient::ReleaseClient()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178680)

<a id="sym-1178757"></a>

## Audio::FWindowsMMNotificationClient::RegisterDeviceChangedListener

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 46 · prototype

```
void Audio::FWindowsMMNotificationClient::RegisterDeviceChangedListener(Audio::IAudioMixerDeviceChangedListener * DeviceChangedListener)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178674)

<a id="sym-1178758"></a>

## Audio::FWindowsMMNotificationClient::UnRegisterDeviceDeviceChangedListener

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 47 · prototype

```
void Audio::FWindowsMMNotificationClient::UnRegisterDeviceDeviceChangedListener(Audio::IAudioMixerDeviceChangedListener * DeviceChangedListener)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178673)

<a id="sym-1178759"></a>

## Audio::FWindowsMMNotificationClient::QueryInterface

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 50 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::QueryInterface(const IID & IId,void ** UnknownPtrPtr)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178677)

Комментарий исходника

```
Begin IUnknown overrides
```

<a id="sym-1178760"></a>

## Audio::FWindowsMMNotificationClient::AddRef

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 51 · prototype

```
ULONG STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::AddRef()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178675)

<a id="sym-1178761"></a>

## Audio::FWindowsMMNotificationClient::Release

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 52 · prototype

```
ULONG STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::Release()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178676)

<a id="sym-1178762"></a>

## Audio::FWindowsMMNotificationClient::OnDefaultDeviceChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 56 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDefaultDeviceChanged(EDataFlow InFlow,ERole InRole,LPCWSTR pwstrDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178687)

Комментарий исходника

```
Begin IMMNotificationClient overrides
```

<a id="sym-1178763"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceAdded

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 57 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceAdded(LPCWSTR pwstrDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178685)

<a id="sym-1178764"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceRemoved

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 58 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceRemoved(LPCWSTR pwstrDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178684)

<a id="sym-1178765"></a>

## Audio::FWindowsMMNotificationClient::OnDeviceStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 59 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDeviceStateChanged(LPCWSTR pwstrDeviceId,DWORD dwNewState)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178683)

<a id="sym-1178766"></a>

## Audio::FWindowsMMNotificationClient::OnPropertyValueChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 60 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnPropertyValueChanged(LPCWSTR pwstrDeviceId,const PROPERTYKEY key)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178678)

<a id="sym-1178767"></a>

## Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 64 · prototype

```
bool Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications(const TComPtr<IMMDevice> & InDevice)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178664)

<a id="sym-1178768"></a>

## Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 65 · prototype

```
bool Audio::FWindowsMMNotificationClient::RegisterForSessionNotifications(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178665)

<a id="sym-1178769"></a>

## Audio::FWindowsMMNotificationClient::UnregisterForSessionNotifications

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 66 · prototype

```
void Audio::FWindowsMMNotificationClient::UnregisterForSessionNotifications()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178689)

<a id="sym-1178770"></a>

## Audio::FWindowsMMNotificationClient::OnDisplayNameChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 69 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnDisplayNameChanged(LPCWSTR NewDisplayName,LPCGUID EventContext)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178672)

Комментарий исходника

```
Begin IAudioSessionEvents overrides
```

<a id="sym-1178771"></a>

## Audio::FWindowsMMNotificationClient::OnIconPathChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 73 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnIconPathChanged(LPCWSTR NewIconPath,LPCGUID EventContext)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178671)

<a id="sym-1178772"></a>

## Audio::FWindowsMMNotificationClient::OnSimpleVolumeChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 77 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnSimpleVolumeChanged(float NewVolume,BOOL NewMute,LPCGUID EventContext)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178670)

<a id="sym-1178773"></a>

## Audio::FWindowsMMNotificationClient::OnChannelVolumeChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 82 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnChannelVolumeChanged(DWORD ChannelCount,float NewChannelVolumeArray[],DWORD ChangedChannel,LPCGUID EventContext)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178669)

<a id="sym-1178774"></a>

## Audio::FWindowsMMNotificationClient::OnGroupingParamChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 88 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnGroupingParamChanged(LPCGUID NewGroupingParam,LPCGUID EventContext)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178668)

<a id="sym-1178775"></a>

## Audio::FWindowsMMNotificationClient::OnStateChanged

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 92 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnStateChanged(AudioSessionState NewState)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178667)

<a id="sym-1178776"></a>

## Audio::FWindowsMMNotificationClient::OnSessionDisconnected

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMNotificationClient.h, строка 95 · prototype

```
HRESULT STDMETHODCALLTYPE Audio::FWindowsMMNotificationClient::OnSessionDisconnected(AudioSessionDisconnectReason InDisconnectReason)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178666)

<a id="sym-1178777"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 20 · prototype

```
const TCHAR * Audio::ToString(AudioSessionDisconnectReason InDisconnectReason)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178691)

<a id="sym-1178778"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 21 · prototype

```
const TCHAR * Audio::ToString(ERole InRole)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178692)

<a id="sym-1178779"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 22 · prototype

```
const TCHAR * Audio::ToString(EDataFlow InFlow)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178693)

<a id="sym-1178780"></a>

## Audio::ToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 23 · prototype

```
FString Audio::ToFString(const PROPERTYKEY Key)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178694)

<a id="sym-1178781"></a>

## Audio::ToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 25 · prototype

```
FString Audio::ToFString(const TArray<EAudioMixerChannel::Type> & InChannels)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178697)

<a id="sym-1178782"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 27 · prototype

```
const TCHAR * Audio::ToString(EAudioDeviceRole InRole)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178695)

<a id="sym-1178783"></a>

## Audio::ToString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 28 · prototype

```
const TCHAR * Audio::ToString(EAudioDeviceState InState)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178696)

<a id="sym-1178784"></a>

## Audio::AudioClientErrorToFString

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/Public/WindowsMMStringUtils.h, строка 29 · prototype

```
FString Audio::AudioClientErrorToFString(HRESULT InResult)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178698)

<a id="sym-1178785"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioExtensions/Private/AudioExtensionsModule.cpp, строка 15 · function

```
DEFINE_LOG_CATEGORY(LogAudioExtensions)
```

Границы Ctags · строки 15–21

```
20 Возвращает FModuleManager::Get().LoadModulePtr<FAudioExtensionsModule>(TEXT("AudioExtensions"))
```

<a id="sym-1178786"></a>

## FAudioExtensionsModule::StartupModule

Source/Runtime/AudioExtensions/Private/AudioExtensionsModule.cpp, строка 23 · function

```
void FAudioExtensionsModule::StartupModule()
```

AST · строки 23–41

```
26 Объявляет — TArray<FName> Platforms = FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::TruePlatformsOnly);
27 Вызывает Algo::ForEach(Platforms,[](const FName InName) { // Load any modules that are named <PlatformName>AudioFeatures, which will load hidden platforms. // This equivalent, but slightly safer that using the wildcard "*AudioFeatures" but without the risk // of accidentally bringing in user modules. const FString PlatformModuleName = InName.ToString() + TEXT("AudioFeatures"); // Most of these calls will fail, but will do so quickly as the module manager already knows about all // possible modules, so this is a quick lookup. FModuleManager::Get().LoadModule(*PlatformModuleName); })
39 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("SignalProcessing"))
40 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1178787"></a>

## FAudioExtensionsModule::StartupModule::__anoncbcb094c0102

Source/Runtime/AudioExtensions/Private/AudioExtensionsModule.cpp, строка 28 · function

```
FAudioExtensionsModule::StartupModule::__anoncbcb094c0102(const FName InName)
```

Лямбда AST · строки 28–37

```
27 Захват лямбды — []
32 Объявляет — const FString PlatformModuleName = InName.ToString() + TEXT("AudioFeatures");
36 Вызывает FModuleManager::Get().LoadModule(*PlatformModuleName)
```

<a id="sym-1178788"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioExtensions/Private/AudioExtensionsModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FAudioExtensionsModule,AudioExtensions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1178789"></a>

## FAudioExtensionsModule::Get

Source/Runtime/AudioExtensions/Private/AudioExtentionsModule.h, строка 9 · prototype

```
FAudioExtensionsModule * FAudioExtensionsModule::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1178790"></a>

## FAudioExtensionsModule::StartupModule

Source/Runtime/AudioExtensions/Private/AudioExtentionsModule.h, строка 11 · prototype

```
void FAudioExtensionsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1179.md#sym-1178786)

<a id="sym-1178791"></a>

## Audio::ParameterPrivate::SetOrMergeArray

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 13 · function

```
void Audio::ParameterPrivate::SetOrMergeArray(const TArray<T> & InArray,TArray<T> & OutArray,bool bInMerge)
```

AST · строки 13–23

```
15 Если (bInMerge)
17   Вызывает OutArray.Append(InArray)
19 Иначе
21   Записывает в OutArray значение InArray
```

<a id="sym-1178792"></a>

## Audio::FParameterPath::CombineNames

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 28 · function

```
FName Audio::FParameterPath::CombineNames(FName InLeft,FName InRight)
```

AST · строки 28–37

```
30 Если (InLeft.IsNone())
32   Возвращает InRight
35 Объявляет — const FString FullName = FString::Join(TArray<FString>({ *InLeft.ToString(), *InRight.ToString() }), *NamespaceDelimiter);
36 Возвращает FName(FullName)
```

<a id="sym-1178793"></a>

## Audio::FParameterPath::SplitName

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 39 · function

```
void Audio::FParameterPath::SplitName(FName InFullName,FName & OutNamespace,FName & OutParameterName)
```

AST · строки 39–53

```
41 Объявляет — FString FullName = InFullName.ToString();
42 Объявляет — const int32 IndexOfDelim = FullName.Find(NamespaceDelimiter, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
43 Если (IndexOfDelim != INDEX_NONE)
45   Записывает в OutNamespace значение FName(*FullName.Left(IndexOfDelim))
46   Записывает в OutParameterName значение FName(*FullName.RightChop(IndexOfDelim + 1))
48 Иначе
50   Записывает в OutNamespace значение FName()
51   Записывает в OutParameterName значение InFullName
```

<a id="sym-1178794"></a>

## FAudioParameter::Merge

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 56 · function

```
void FAudioParameter::Merge(const FAudioParameter & InParameter,bool bInTakeName,bool bInTakeType,bool bInMergeArrayTypes)
```

AST · строки 56–183

```
58 Если (bInTakeName)
60   Записывает в ParamName значение InParameter.ParamName
63 Если (bInTakeType)
65   Записывает в ParamType значение InParameter.ParamType
68 Выбор ветви — switch (InParameter.ParamType)
70   Ветка EAudioParameterType::Boolean
72     Записывает в BoolParam значение InParameter.BoolParam
74     Выходит из ближайшего цикла или switch — break;
76   Ветка EAudioParameterType::BooleanArray
78     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayBoolParam, ArrayBoolParam, bInMergeArrayTypes)
80     Выходит из ближайшего цикла или switch — break;
82   Ветка EAudioParameterType::Float
84     Записывает в FloatParam значение InParameter.FloatParam
86     Выходит из ближайшего цикла или switch — break;
88   Ветка EAudioParameterType::FloatArray
90     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayFloatParam, ArrayFloatParam, bInMergeArrayTypes)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка EAudioParameterType::Integer
95   Ветка EAudioParameterType::NoneArray
97     Если (bInMergeArrayTypes)
99       Обновляет IntParam операцией += с InParameter.IntParam
101     Иначе
103       Записывает в IntParam значение InParameter.IntParam
106     Выходит из ближайшего цикла или switch — break;
108   Ветка EAudioParameterType::IntegerArray
110     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayIntParam, ArrayIntParam, bInMergeArrayTypes)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EAudioParameterType::None
116     Записывает в FloatParam значение InParameter.FloatParam
117     Записывает в BoolParam значение InParameter.BoolParam
118     Записывает в IntParam значение InParameter.IntParam
119     Записывает в ObjectParam значение InParameter.ObjectParam
120     Записывает в StringParam значение InParameter.StringParam
122     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayBoolParam, ArrayBoolParam, bInMergeArrayTypes)
123     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayFloatParam, ArrayFloatParam, bInMergeArrayTypes)
124     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayIntParam, ArrayIntParam, bInMergeArrayTypes)
125     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayObjectParam, ArrayObjectParam, bInMergeArrayTypes)
126     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayStringParam, ArrayStringParam, bInMergeArrayTypes)
128     Если (!bInMergeArrayTypes)
130       Вызывает ObjectProxies.Reset()
133     Перебор — for (const TSharedPtr<Audio::IProxyData>& ProxyPtr : InParameter.ObjectProxies)
135       Вызывает ObjectProxies.Emplace(ProxyPtr)
138     Выходит из ближайшего цикла или switch — break;
140   Ветка EAudioParameterType::Object
142     Записывает в ObjectParam значение InParameter.ObjectParam
144     Вызывает ObjectProxies.Reset()
145     Перебор — for (const TSharedPtr<Audio::IProxyData>& ProxyPtr : InParameter.ObjectProxies)
147       Вызывает ObjectProxies.Emplace(ProxyPtr)
150     Выходит из ближайшего цикла или switch — break;
152   Ветка EAudioParameterType::ObjectArray
154     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayObjectParam, ArrayObjectParam, bInMergeArrayTypes)
156     Если (!bInMergeArrayTypes)
158       Вызывает ObjectProxies.Reset()
161     Перебор — for (const TSharedPtr<Audio::IProxyData>& ProxyPtr : InParameter.ObjectProxies)
163       Вызывает ObjectProxies.Emplace(ProxyPtr)
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EAudioParameterType::String
170     Записывает в StringParam значение InParameter.StringParam
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EAudioParameterType::StringArray
176     Вызывает Audio::ParameterPrivate::SetOrMergeArray(InParameter.ArrayStringParam, ArrayStringParam, bInMergeArrayTypes)
178     Выходит из ближайшего цикла или switch — break;
180   Ветка default
181     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1178795"></a>

## FAudioParameter::Merge

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 185 · function

```
void FAudioParameter::Merge(TArray<FAudioParameter> && InParams,TArray<FAudioParameter> & OutParams)
```

AST · строки 185–216

```
187 Если (InParams.IsEmpty())
189   Завершает вызов без значения
192 Если (OutParams.IsEmpty())
194   Записывает в OutParams значение MoveTemp(InParams)
195   Завершает вызов без значения
198 Объявляет — auto SortParamsPredicate = [](const FAudioParameter& A, const FAudioParameter& B) { return A.ParamName.FastLess(B.ParamName); };
199 Вызывает OutParams.Sort(SortParamsPredicate)
201 Перебор — for (FAudioParameter& NewParam : InParams)
203   Объявляет — const int32 ExistingElementIndex = Algo::LowerBound(OutParams, NewParam, SortParamsPredicate);
204   Если (OutParams.IsValidIndex(ExistingElementIndex))
206     Объявляет — FAudioParameter& ExistingParam = OutParams[ExistingElementIndex];
207     Если (ExistingParam.ParamName == NewParam.ParamName)
209       Вызывает ExistingParam.Merge(NewParam)
210       Переходит к следующей итерации — continue;
214   Вызывает OutParams.Emplace(MoveTemp(NewParam))
```

<a id="sym-1178796"></a>

## FAudioParameter::Merge::__anonb9432e970102

Source/Runtime/AudioExtensions/Private/AudioParameter.cpp, строка 198 · function

```
FAudioParameter::Merge::__anonb9432e970102(const FAudioParameter& A, const FAudioParameter& B)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает A.ParamName.FastLess(B.ParamName)
```

<a id="sym-1178797"></a>

## UAudioParameterControllerInterface::UAudioParameterControllerInterface

Source/Runtime/AudioExtensions/Private/AudioParameterControllerInterface.cpp, строка 8 · function

```
UAudioParameterControllerInterface::UAudioParameterControllerInterface(FObjectInitializer const & InObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : UInterface(InObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1178798"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioEndpoints)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1178799"></a>

## UDummyEndpointSettings::GetProxy

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 11 · function

```
TUniquePtr<IAudioEndpointSettingsProxy> UDummyEndpointSettings::GetProxy() const
```

AST · строки 11–16

```
13 Объявляет — FDummyEndpointSettingsProxy* Settings = new FDummyEndpointSettingsProxy();
15 Возвращает TUniquePtr<IAudioEndpointSettingsProxy>(Settings)
```

<a id="sym-1178800"></a>

## IAudioEndpoint::PatchNewInput

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 18 · function

```
Audio::FPatchInput IAudioEndpoint::PatchNewInput(float ExpectedDurationPerRender,float & OutSampleRate,int32 & OutNumChannels)
```

AST · строки 18–36

```
20 Записывает в OutSampleRate значение GetSampleRate()
21 Записывает в OutNumChannels значение GetNumChannels()
25 Объявляет — int32 NumSamplesToBuffer = FMath::CeilToInt(ExpectedDurationPerRender * OutNumChannels * OutSampleRate);
26 Если (EndpointRequiresCallback())
28   Записывает в NumSamplesToBuffer значение FMath::Max(GetDesiredNumFrames() * OutNumChannels, NumSamplesToBuffer) * 2
30 Иначе
32   Обновляет NumSamplesToBuffer операцией *= с 2
35 Возвращает PatchMixer.AddNewInput(NumSamplesToBuffer, 1.0f)
```

<a id="sym-1178801"></a>

## IAudioEndpoint::SetNewSettings

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 38 · function

```
void IAudioEndpoint::SetNewSettings(TUniquePtr<IAudioEndpointSettingsProxy> && InNewSettings)
```

AST · строки 38–43

```
40 Объявляет — FScopeLock ScopeLock(&CurrentSettingsCriticalSection);
42 Записывает в CurrentSettings значение MoveTemp(InNewSettings)
```

<a id="sym-1178802"></a>

## IAudioEndpoint::ProcessAudioIfNeccessary

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 45 · function

```
void IAudioEndpoint::ProcessAudioIfNeccessary()
```

AST · строки 45–52

```
47 Объявляет — const bool bShouldExecuteCallback = !RenderCallback.IsValid() && EndpointRequiresCallback();
48 Если (bShouldExecuteCallback)
50   Вызывает RunCallbackSynchronously()
```

<a id="sym-1178803"></a>

## IAudioEndpoint::IsImplemented

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 54 · function

```
bool IAudioEndpoint::IsImplemented()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1178804"></a>

## IAudioEndpoint::GetSampleRate

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 59 · function

```
float IAudioEndpoint::GetSampleRate() const
```

AST · строки 59–62

```
61 Возвращает 0
```

<a id="sym-1178805"></a>

## IAudioEndpoint::GetNumChannels

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 64 · function

```
int32 IAudioEndpoint::GetNumChannels() const
```

AST · строки 64–67

```
66 Возвращает 0
```

<a id="sym-1178806"></a>

## IAudioEndpoint::PopAudio

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 69 · function

```
int32 IAudioEndpoint::PopAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 69–73

```
71 Вызывает check(OutAudio)
72 Возвращает PatchMixer.PopAudio(OutAudio, NumSamples, false)
```

<a id="sym-1178807"></a>

## IAudioEndpoint::PollSettings

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 75 · function

```
void IAudioEndpoint::PollSettings(TFunctionRef<void (const IAudioEndpointSettingsProxy *)> SettingsCallback)
```

AST · строки 75–79

```
77 Объявляет — FScopeLock ScopeLock(&CurrentSettingsCriticalSection);
78 Вызывает SettingsCallback(CurrentSettings.Get())
```

<a id="sym-1178808"></a>

## IAudioEndpoint::DisconnectAllInputs

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 81 · function

```
void IAudioEndpoint::DisconnectAllInputs()
```

Передаёт управление PatchMixer.DisconnectAllInputs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает PatchMixer.DisconnectAllInputs()
```

<a id="sym-1178809"></a>

## IAudioEndpoint::StartRunningAsyncCallback

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 86 · function

```
void IAudioEndpoint::StartRunningAsyncCallback()
```

AST · строки 86–99

```
88 Если (!ensureMsgf(GetSampleRate() > 0.0f, TEXT("Invalid sample rate returned!")))
90   Завершает вызов без значения
93 Объявляет — float CallbackDuration = ((float)GetDesiredNumFrames()) / GetSampleRate();
95 Вызывает RenderCallback.Reset(new Audio::FMixerNullCallback(CallbackDuration, [&]() { RunCallbackSynchronously(); }))
```

<a id="sym-1178810"></a>

## IAudioEndpoint::StartRunningAsyncCallback::__anon284dd1600102

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 96 · function

```
IAudioEndpoint::StartRunningAsyncCallback::__anon284dd1600102()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&]
97 Вызывает RunCallbackSynchronously()
```

<a id="sym-1178811"></a>

## IAudioEndpoint::StopRunningAsyncCallback

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 101 · function

```
void IAudioEndpoint::StopRunningAsyncCallback()
```

Передаёт управление RenderCallback.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает RenderCallback.Reset()
```

<a id="sym-1178812"></a>

## IAudioEndpoint::RunCallbackSynchronously

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 106 · function

```
void IAudioEndpoint::RunCallbackSynchronously()
```

AST · строки 106–130

```
108 Объявляет — const int32 NumSamplesToBuffer = GetDesiredNumFrames() * GetNumChannels();
110 Вызывает BufferForRenderCallback.Reset()
111 Вызывает BufferForRenderCallback.AddUninitialized(NumSamplesToBuffer)
113 Цикл с условием — while (PatchMixer.MaxNumberOfSamplesThatCanBePopped() >= NumSamplesToBuffer)
115   Объявляет — int32 PopResult = PatchMixer.PopAudio(BufferForRenderCallback.GetData(), BufferForRenderCallback.Num(), false);
116   Вызывает check(PopResult == BufferForRenderCallback.Num() || PopResult < 0)
118   Объявляет — const TArrayView<const float> PoppedAudio = TArrayView<const float>(BufferForRenderCallback);
120   Объявляет — auto CallbackWithSettings = [&, PoppedAudio](const IAudioEndpointSettingsProxy* InSettings) { if (!OnAudioCallback(PoppedAudio, GetNumChannels(), InSettings)) { DisconnectAllInputs(); } };
128   Вызывает PollSettings(CallbackWithSettings)
```

<a id="sym-1178813"></a>

## IAudioEndpoint::RunCallbackSynchronously::__anon284dd1600202

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 121 · function

```
IAudioEndpoint::RunCallbackSynchronously::__anon284dd1600202(const IAudioEndpointSettingsProxy* InSettings)
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [&, PoppedAudio]
122 Если (!OnAudioCallback(PoppedAudio, GetNumChannels(), InSettings))
124   Вызывает DisconnectAllInputs()
```

<a id="sym-1178814"></a>

## IAudioEndpointFactory::GetEndpointTypeName

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 132 · function

```
FName IAudioEndpointFactory::GetEndpointTypeName()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FName()
```

<a id="sym-1178815"></a>

## IAudioEndpointFactory::GetTypeNameForDefaultEndpoint

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 137 · function

```
FName IAudioEndpointFactory::GetTypeNameForDefaultEndpoint()
```

AST · строки 137–141

```
139 Объявляет — static FName DefaultEndpointName = FName("Default Endpoint");
140 Возвращает DefaultEndpointName
```

<a id="sym-1178816"></a>

## IAudioEndpointFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 143 · function

```
FName IAudioEndpointFactory::GetModularFeatureName()
```

AST · строки 143–147

```
145 Объявляет — static FName ModularFeatureName = "External Audio Endpoint";
146 Возвращает ModularFeatureName
```

<a id="sym-1178817"></a>

## IAudioEndpointFactory::RegisterEndpointType

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 149 · function

```
void IAudioEndpointFactory::RegisterEndpointType(IAudioEndpointFactory * InFactory)
```

AST · строки 149–152

```
151 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1178818"></a>

## IAudioEndpointFactory::UnregisterEndpointType

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 154 · function

```
void IAudioEndpointFactory::UnregisterEndpointType(IAudioEndpointFactory * InFactory)
```

AST · строки 154–157

```
156 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1178819"></a>

## IAudioEndpointFactory::Get

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 159 · function

```
IAudioEndpointFactory * IAudioEndpointFactory::Get(const FName & InName)
```

AST · строки 159–181

```
161 Если (InName == GetTypeNameForDefaultEndpoint() || InName == FName())
163   Возвращает nullptr
166 Вызывает IModularFeatures::Get().LockModularFeatureList()
167 Объявляет — TArray<IAudioEndpointFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioEndpointFactory>(GetModularFeatureName());
168 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
170 Перебор — for (IAudioEndpointFactory* Factory : Factories)
172   Если (Factory && Factory->bIsImplemented && InName == Factory->GetEndpointTypeName())
174     Возвращает Factory
179 Вызывает UE_LOGF(LogAudioEndpoints, Display, "No endpoint implementation for %ls found for this platform. Endpoint Submixes set to this type will not do anything.", *InName.ToString())
180 Возвращает GetDummyFactory()
```

<a id="sym-1178820"></a>

## IAudioEndpointFactory::GetAvailableEndpointTypes

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 183 · function

```
TArray<FName> IAudioEndpointFactory::GetAvailableEndpointTypes()
```

AST · строки 183–202

```
186 Вызывает ensure(FAudioExtensionsModule::Get() != nullptr)
188 Объявляет — TArray<FName> EndpointNames;
190 Вызывает EndpointNames.Add(GetTypeNameForDefaultEndpoint())
192 Вызывает IModularFeatures::Get().LockModularFeatureList()
193 Объявляет — TArray<IAudioEndpointFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioEndpointFactory>(GetModularFeatureName());
194 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
196 Перебор — for (IAudioEndpointFactory* Factory : Factories)
198   Вызывает EndpointNames.AddUnique(Factory->GetEndpointTypeName())
201 Возвращает EndpointNames
```

<a id="sym-1178821"></a>

## IAudioEndpointFactory::CreateNewEndpointInstance

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 204 · function

```
TUniquePtr<IAudioEndpoint> IAudioEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const IAudioEndpointSettingsProxy & InitialSettings)
```

AST · строки 204–207

```
206 Возвращает TUniquePtr<IAudioEndpoint>(new IAudioEndpoint())
```

<a id="sym-1178822"></a>

## IAudioEndpointFactory::GetCustomSettingsClass

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 209 · function

```
UClass * IAudioEndpointFactory::GetCustomSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–212

```
211 Возвращает nullptr
```

<a id="sym-1178823"></a>

## IAudioEndpointFactory::GetDefaultSettings

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 214 · function

```
const UAudioEndpointSettingsBase * IAudioEndpointFactory::GetDefaultSettings() const
```

AST · строки 214–217

```
216 Возвращает GetDefault<UDummyEndpointSettings>()
```

<a id="sym-1178824"></a>

## IAudioEndpointFactory::GetDummyFactory

Source/Runtime/AudioExtensions/Private/IAudioEndpoint.cpp, строка 219 · function

```
IAudioEndpointFactory * IAudioEndpointFactory::GetDummyFactory()
```

AST · строки 219–223

```
221 Объявляет — static IAudioEndpointFactory DummyFactory = IAudioEndpointFactory();
222 Возвращает &DummyFactory
```

<a id="sym-1178825"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::IsRegistered

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 31 · function

```
bool Audio::ModulationInterfacePrivate::FModulationParameterRegistry::IsRegistered(FName InName) const
```

AST · строки 31–35

```
33 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
34 Возвращает Values.Contains(InName)
```

<a id="sym-1178826"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Register

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 37 · function

```
void Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Register(FName InName,FModulationParameter && InParameter)
```

AST · строки 37–50

```
39 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
40 Если (const TUniquePtr<FModulationParameter>* ParamPtr = Values.Find(InName))
42   Если (FModulationParameter* Param = ParamPtr->Get())
44     Записывает в *Param значение MoveTemp(InParameter)
45     Завершает вызов без значения
49 Вызывает Values.Add(InName, MakeUnique<FModulationParameter>(FModulationParameter(InParameter)))
```

<a id="sym-1178827"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Unregister

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 52 · function

```
bool Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Unregister(FName InName)
```

AST · строки 52–56

```
54 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
55 Возвращает Values.Remove(InName) > 0
```

<a id="sym-1178828"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::UnregisterAll

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 58 · function

```
void Audio::ModulationInterfacePrivate::FModulationParameterRegistry::UnregisterAll()
```

AST · строки 58–62

```
60 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
61 Вызывает Values.Reset()
```

<a id="sym-1178829"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::SetClampOverride

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 64 · function

```
void Audio::ModulationInterfacePrivate::FModulationParameterRegistry::SetClampOverride(FName InName,bool bClampOverride)
```

AST · строки 64–75

```
66 Объявляет — FScopeLock Lock(&ThreadSafeClampOverrideAccessor);
67 Если (ClampOverrides.Contains(InName))
69   Записывает в ClampOverrides[InName] значение bClampOverride
71 Иначе
73   Вызывает ClampOverrides.Add(InName, bClampOverride)
```

<a id="sym-1178830"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::ClearClampOverride

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 77 · function

```
void Audio::ModulationInterfacePrivate::FModulationParameterRegistry::ClearClampOverride(FName InName)
```

AST · строки 77–84

```
79 Объявляет — FScopeLock Lock(&ThreadSafeClampOverrideAccessor);
80 Если (ClampOverrides.Contains(InName))
82   Вызывает ClampOverrides.Remove(InName)
```

<a id="sym-1178831"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::ClearAllClampOverrides

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 86 · function

```
void Audio::ModulationInterfacePrivate::FModulationParameterRegistry::ClearAllClampOverrides()
```

AST · строки 86–90

```
88 Объявляет — FScopeLock Lock(&ThreadSafeClampOverrideAccessor);
89 Вызывает ClampOverrides.Empty()
```

<a id="sym-1178832"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Get

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 92 · function

```
const FModulationParameter * Audio::ModulationInterfacePrivate::FModulationParameterRegistry::Get(FName InName) const
```

AST · строки 92–104

```
94 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
95 Если (const TUniquePtr<FModulationParameter>* ParamPtr = Values.Find(InName))
97   Если (const FModulationParameter* Param = ParamPtr->Get())
99     Возвращает Param
103 Возвращает nullptr
```

<a id="sym-1178833"></a>

## Audio::ModulationInterfacePrivate::FModulationParameterRegistry::GetParameterClamp

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 106 · function

```
bool Audio::ModulationInterfacePrivate::FModulationParameterRegistry::GetParameterClamp(FName InName) const
```

AST · строки 106–126

```
108 Объявляет — FScopeLock Lock(&ThreadSafeValueAccessor);
109 Объявляет — FScopeLock ClampLock(&ThreadSafeClampOverrideAccessor);
112 Если (ClampOverrides.Contains(InName))
114   Возвращает ClampOverrides[InName]
117 Если (const TUniquePtr<FModulationParameter>* ParamPtr = Values.Find(InName))
119   Если (FModulationParameter* Param = ParamPtr->Get())
121     Возвращает Param->bClampToNormalizedRange
125 Возвращает true
```

<a id="sym-1178834"></a>

## Audio::CreateModulatorHandleId

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 130 · function

```
FModulatorHandleId Audio::CreateModulatorHandleId()
```

AST · строки 130–133

```
132 Возвращает ++ModulationPrivate::NextHandleId
```

<a id="sym-1178835"></a>

## Audio::FModulationParameter::FModulationParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 135 · function

```
Audio::FModulationParameter::FModulationParameter()
```

AST · строки 135–140

```
136 Инициализирует — : MixFunction(GetDefaultMixFunction()) , UnitFunction(GetDefaultUnitConversionFunction()) , NormalizedFunction(GetDefaultNormalizedConversionFunction())
139 Пустое тело функции.
```

<a id="sym-1178836"></a>

## Audio::FModulationParameter::GetDefaultMixFunction

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 142 · function

```
const FModulationMixFunction & Audio::FModulationParameter::GetDefaultMixFunction()
```

Границы Ctags · строки 142–150

```
144 Объявляет — static const FModulationMixFunction DefaultMixFunction = [](float& InOutValueA, float InValueB) { InOutValueA *= InValueB; };
149 Возвращает DefaultMixFunction
```

<a id="sym-1178837"></a>

## Audio::FModulationParameter::GetDefaultMixFunction::__anon5a4134bb0102

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 145 · function

```
Audio::FModulationParameter::GetDefaultMixFunction::__anon5a4134bb0102(float& InOutValueA, float InValueB)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — []
146 Обновляет InOutValueA операцией *= с InValueB
```

<a id="sym-1178838"></a>

## Audio::FModulationParameter::GetDefaultUnitConversionFunction

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 152 · function

```
const FModulationUnitConversionFunction & Audio::FModulationParameter::GetDefaultUnitConversionFunction()
```

Границы Ctags · строки 152–159

```
154 Объявляет — static const FModulationUnitConversionFunction ConversionFunction = [](float& InOutValue) { };
158 Возвращает ConversionFunction
```

<a id="sym-1178839"></a>

## Audio::FModulationParameter::GetDefaultUnitConversionFunction::__anon5a4134bb0202

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 155 · function

```
Audio::FModulationParameter::GetDefaultUnitConversionFunction::__anon5a4134bb0202(float& InOutValue)
```

Лямбда AST · строки 155–156

```
154 Захват лямбды — []
155 Пустое тело функции.
```

<a id="sym-1178840"></a>

## Audio::FModulationParameter::GetDefaultNormalizedConversionFunction

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 161 · function

```
const FModulationNormalizedConversionFunction & Audio::FModulationParameter::GetDefaultNormalizedConversionFunction()
```

Границы Ctags · строки 161–168

```
163 Объявляет — static const FModulationNormalizedConversionFunction ConversionFunction = [](float& InOutValue) { };
167 Возвращает ConversionFunction
```

<a id="sym-1178841"></a>

## Audio::FModulationParameter::GetDefaultNormalizedConversionFunction::__anon5a4134bb0302

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 164 · function

```
Audio::FModulationParameter::GetDefaultNormalizedConversionFunction::__anon5a4134bb0302(float& InOutValue)
```

Лямбда AST · строки 164–165

```
163 Захват лямбды — []
164 Пустое тело функции.
```

<a id="sym-1178842"></a>

## Audio::RegisterModulationParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 170 · function

```
void Audio::RegisterModulationParameter(FName InName,FModulationParameter && InParameter)
```

AST · строки 170–174

```
172 Объявляет — using namespace ModulationInterfacePrivate;
173 Вызывает ParameterRegistry.Register(InName, MoveTemp(InParameter))
```

<a id="sym-1178843"></a>

## Audio::UnregisterModulationParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 176 · function

```
bool Audio::UnregisterModulationParameter(FName InName)
```

AST · строки 176–180

```
178 Объявляет — using namespace ModulationInterfacePrivate;
179 Возвращает ParameterRegistry.Unregister(InName)
```

<a id="sym-1178844"></a>

## Audio::UnregisterAllModulationParameters

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 182 · function

```
void Audio::UnregisterAllModulationParameters()
```

AST · строки 182–186

```
184 Объявляет — using namespace ModulationInterfacePrivate;
185 Вызывает ParameterRegistry.UnregisterAll()
```

<a id="sym-1178845"></a>

## Audio::IsModulationParameterRegistered

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 188 · function

```
bool Audio::IsModulationParameterRegistered(FName InName)
```

AST · строки 188–192

```
190 Объявляет — using namespace ModulationInterfacePrivate;
191 Возвращает ParameterRegistry.IsRegistered(InName)
```

<a id="sym-1178846"></a>

## Audio::GetModulationParameterPtr

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 194 · function

```
const FModulationParameter * Audio::GetModulationParameterPtr(FName InName)
```

AST · строки 194–198

```
196 Объявляет — using namespace ModulationInterfacePrivate;
197 Возвращает ParameterRegistry.Get(InName)
```

<a id="sym-1178847"></a>

## Audio::GetDefaultModulationParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 200 · function

```
const FModulationParameter & Audio::GetDefaultModulationParameter()
```

Границы Ctags · строки 200–203

```
202 Возвращает ModulationPrivate::DefaultParameter
```

<a id="sym-1178848"></a>

## Audio::SetModulationParameterClampOverride

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 205 · function

```
void Audio::SetModulationParameterClampOverride(FName InName,bool bClamp)
```

Передаёт управление ModulationInterfacePrivate::ParameterRegistry.SetClampOverride с аргументами InName, bClamp. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает ModulationInterfacePrivate::ParameterRegistry.SetClampOverride(InName, bClamp)
```

<a id="sym-1178849"></a>

## Audio::ClearModulationParameterClampOverride

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 210 · function

```
void Audio::ClearModulationParameterClampOverride(FName InName)
```

Передаёт управление ModulationInterfacePrivate::ParameterRegistry.ClearClampOverride с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает ModulationInterfacePrivate::ParameterRegistry.ClearClampOverride(InName)
```

<a id="sym-1178850"></a>

## Audio::ClearAllModulationParameterClampOverrides

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 215 · function

```
void Audio::ClearAllModulationParameterClampOverrides()
```

Передаёт управление ModulationInterfacePrivate::ParameterRegistry.ClearAllClampOverrides без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает ModulationInterfacePrivate::ParameterRegistry.ClearAllClampOverrides()
```

<a id="sym-1178851"></a>

## Audio::GetModulationParameterClampValue

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 220 · function

```
bool Audio::GetModulationParameterClampValue(const FName & ParameterName,bool & bClampOut)
```

AST · строки 220–229

```
222 Если (ModulationInterfacePrivate::ParameterRegistry.IsRegistered(ParameterName))
224   Записывает в bClampOut значение ModulationInterfacePrivate::ParameterRegistry.GetParameterClamp(ParameterName)
225   Возвращает true
228 Возвращает false
```

<a id="sym-1178852"></a>

## Audio::GetModulationParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 231 · function

```
const FModulationParameter & Audio::GetModulationParameter(FName InName)
```

Границы Ctags · строки 231–241

```
233 Объявляет — using namespace ModulationInterfacePrivate;
235 Если (const FModulationParameter* Param = ParameterRegistry.Get(InName))
237   Возвращает *Param
240 Возвращает ModulationPrivate::DefaultParameter
```

<a id="sym-1178853"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 243 · function

```
Audio::FModulatorHandle::FModulatorHandle(Audio::FModulationParameter && InParameter)
```

AST · строки 243–247

```
244 Инициализирует — : Parameter(InParameter) , HandleId(CreateModulatorHandleId())
246 Пустое тело функции.
```

<a id="sym-1178854"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 249 · function

```
Audio::FModulatorHandle::FModulatorHandle(IAudioModulationManager & InModulation,const Audio::IModulatorSettings & InModulatorSettings,Audio::FModulationParameter && InParameter)
```

AST · строки 249–259

```
250 Инициализирует — : Parameter(MoveTemp(InParameter)) , HandleId(CreateModulatorHandleId()) , Modulation(InModulation.AsShared())
254 Записывает в ModulatorTypeId значение InModulatorSettings.Register(HandleId, InModulation)
255 Если (ModulatorTypeId != INDEX_NONE)
257   Записывает в ModulatorId значение InModulatorSettings.GetModulatorId()
```

<a id="sym-1178855"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 261 · function

```
Audio::FModulatorHandle::FModulatorHandle(const FModulatorHandle & InOther)
```

AST · строки 261–273

```
263 Записывает в HandleId значение CreateModulatorHandleId()
265 Если (TSharedPtr<IAudioModulationManager> ModPtr = InOther.Modulation.Pin())
267   Вызывает ModPtr->RegisterModulator(HandleId, InOther.ModulatorId)
268   Записывает в Parameter значение InOther.Parameter
269   Записывает в ModulatorId значение InOther.ModulatorId
270   Записывает в ModulatorTypeId значение InOther.ModulatorTypeId
271   Записывает в Modulation значение InOther.Modulation
```

<a id="sym-1178856"></a>

## Audio::FModulatorHandle::FModulatorHandle

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 275 · function

```
Audio::FModulatorHandle::FModulatorHandle(FModulatorHandle && InOther)
```

AST · строки 275–291

```
276 Инициализирует — : Parameter(MoveTemp(InOther.Parameter)) , HandleId(InOther.HandleId) , ModulatorTypeId(InOther.ModulatorTypeId) , ModulatorId(InOther.ModulatorId) , Modulation(InOther.Modulation)
286 Записывает в InOther.Parameter значение FModulationParameter()
287 Записывает в InOther.HandleId значение INDEX_NONE
288 Записывает в InOther.ModulatorTypeId значение INDEX_NONE
289 Записывает в InOther.ModulatorId значение INDEX_NONE
290 Вызывает InOther.Modulation.Reset()
```

<a id="sym-1178857"></a>

## Audio::FModulatorHandle::~FModulatorHandle

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 293 · function

```
Audio::FModulatorHandle::~FModulatorHandle()
```

AST · строки 293–299

```
295 Если (TSharedPtr<IAudioModulationManager> ModPtr = Modulation.Pin())
297   Вызывает ModPtr->UnregisterModulator(*this)
```

<a id="sym-1178858"></a>

## Audio::FModulatorHandle::operator =

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 301 · function

```
FModulatorHandle & Audio::FModulatorHandle::operator =(const FModulatorHandle & InOther)
```

Границы Ctags · строки 301–326

```
303 Записывает в Parameter значение InOther.Parameter
305 Если (TSharedPtr<IAudioModulationManager> ModPtr = InOther.Modulation.Pin())
307   Записывает в HandleId значение CreateModulatorHandleId()
308   Записывает в ModulatorId значение InOther.ModulatorId
309   Записывает в ModulatorTypeId значение InOther.ModulatorTypeId
310   Записывает в Modulation значение InOther.Modulation
312   Если (ModulatorId != INDEX_NONE)
314     Вызывает ModPtr->RegisterModulator(HandleId, ModulatorId)
317 Иначе
319   Записывает в HandleId значение INDEX_NONE
320   Записывает в ModulatorId значение INDEX_NONE
321   Записывает в ModulatorTypeId значение INDEX_NONE
322   Вызывает Modulation.Reset()
325 Возвращает *this
```

<a id="sym-1178859"></a>

## Audio::FModulatorHandle::operator =

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 328 · function

```
FModulatorHandle & Audio::FModulatorHandle::operator =(FModulatorHandle && InOther)
```

Границы Ctags · строки 328–355

```
330 Если (HandleId != INDEX_NONE)
332   Если (TSharedPtr<IAudioModulationManager> ModPtr = Modulation.Pin())
334     Вызывает ModPtr->UnregisterModulator(*this)
342 Записывает в Parameter значение MoveTemp(InOther.Parameter)
343 Записывает в HandleId значение InOther.HandleId
344 Записывает в ModulatorId значение InOther.ModulatorId
345 Записывает в ModulatorTypeId значение InOther.ModulatorTypeId
346 Записывает в Modulation значение InOther.Modulation
348 Записывает в InOther.Parameter значение FModulationParameter()
349 Записывает в InOther.HandleId значение INDEX_NONE
350 Записывает в InOther.ModulatorId значение INDEX_NONE
351 Записывает в InOther.ModulatorTypeId значение INDEX_NONE
352 Вызывает InOther.Modulation.Reset()
354 Возвращает *this
```

<a id="sym-1178860"></a>

## Audio::FModulatorHandle::GetModulatorId

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 357 · function

```
FModulatorId Audio::FModulatorHandle::GetModulatorId() const
```

AST · строки 357–360

```
359 Возвращает ModulatorId
```

<a id="sym-1178861"></a>

## Audio::FModulatorHandle::GetParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 362 · function

```
const FModulationParameter & Audio::FModulatorHandle::GetParameter() const
```

Границы Ctags · строки 362–365

```
364 Возвращает Parameter
```

<a id="sym-1178862"></a>

## Audio::FModulatorHandle::GetTypeId

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 367 · function

```
FModulatorTypeId Audio::FModulatorHandle::GetTypeId() const
```

AST · строки 367–370

```
369 Возвращает ModulatorTypeId
```

<a id="sym-1178863"></a>

## Audio::FModulatorHandle::GetHandleId

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 372 · function

```
uint32 Audio::FModulatorHandle::GetHandleId() const
```

AST · строки 372–375

```
374 Возвращает HandleId
```

<a id="sym-1178864"></a>

## Audio::FModulatorHandle::GetValue

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 377 · function

```
bool Audio::FModulatorHandle::GetValue(float & OutValue) const
```

AST · строки 377–389

```
379 Вызывает check(IsValid())
381 Записывает в OutValue значение 1.0f
383 Если (TSharedPtr<IAudioModulationManager> ModPtr = Modulation.Pin())
385   Возвращает ModPtr->GetModulatorValue(*this, OutValue)
388 Возвращает false
```

<a id="sym-1178865"></a>

## Audio::FModulatorHandle::GetValueThreadSafe

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 391 · function

```
bool Audio::FModulatorHandle::GetValueThreadSafe(float & OutValue) const
```

AST · строки 391–402

```
393 Вызывает check(IsValid())
395 Записывает в OutValue значение 1.0f
396 Если (TSharedPtr<IAudioModulationManager> ModPtr = Modulation.Pin())
398   Возвращает ModPtr->GetModulatorValueThreadSafe(*this, OutValue)
401 Возвращает false
```

<a id="sym-1178866"></a>

## Audio::FModulatorHandle::IsValid

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 404 · function

```
bool Audio::FModulatorHandle::IsValid() const
```

Результат определяет оператор != для левого операнда ModulatorId и правого операнда INDEX_NONE.

AST · строки 404–407

```
406 Возвращает ModulatorId != INDEX_NONE
```

<a id="sym-1178867"></a>

## USoundModulatorBase::GetOutputParameter

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 410 · function

```
const Audio::FModulationParameter & USoundModulatorBase::GetOutputParameter() const
```

Границы Ctags · строки 410–413

```
412 Возвращает Audio::ModulationPrivate::DefaultParameter
```

<a id="sym-1178868"></a>

## USoundModulatorBase::CreateProxyData

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 415 · function

```
TSharedPtr<Audio::IProxyData> USoundModulatorBase::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 415–420

```
418 Вызывает checkNoEntry()
419 Возвращает TSharedPtr<Audio::IProxyData>()
```

<a id="sym-1178869"></a>

## USoundModulatorBase::CreateProxySettings

Source/Runtime/AudioExtensions/Private/IAudioModulation.cpp, строка 422 · function

```
TUniquePtr<Audio::IModulatorSettings> USoundModulatorBase::CreateProxySettings() const
```

AST · строки 422–426

```
424 Вызывает checkNoEntry()
425 Возвращает TUniquePtr<Audio::IModulatorSettings>()
```

<a id="sym-1178870"></a>

## Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::IterateInterfaces

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 14 · function

```
void Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::IterateInterfaces(TFunction<void (FParameterInterfacePtr)> InFunction) const
```

AST · строки 14–20

```
16 Перебор — for (const FParameterInterfacePtr& InterfacePtr : Interfaces)
18   Вызывает InFunction(InterfacePtr)
```

<a id="sym-1178871"></a>

## Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::RegisterInterface

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 22 · function

```
void Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::RegisterInterface(FParameterInterfacePtr InInterface)
```

AST · строки 22–29

```
24 Вызывает Interfaces.Add(InInterface)
25 Если (RegistrationFunction)
27   Вызывает RegistrationFunction(InInterface)
```

<a id="sym-1178872"></a>

## Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::OnRegistration

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 31 · function

```
void Audio::ParameterInterfaceRegistryPrivate::FParameterInterfaceRegistry::OnRegistration(TUniqueFunction<void (FParameterInterfacePtr)> && InFunction)
```

AST · строки 31–34

```
33 Записывает в RegistrationFunction значение MoveTemp(InFunction)
```

<a id="sym-1178873"></a>

## Audio::FParameterInterface::FParameterInterface

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 38 · function

```
Audio::FParameterInterface::FParameterInterface(FName InName,const FVersion & InVersion,const UClass & InType)
```

AST · строки 38–47

```
43 Инициализирует — : NamePrivate(InName) , VersionPrivate(InVersion) , UClassOptions({ { InType.GetClassPathName() } })
46 Пустое тело функции.
```

<a id="sym-1178874"></a>

## Audio::FParameterInterface::FParameterInterface

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 49 · function

```
Audio::FParameterInterface::FParameterInterface(FName InName,const FVersion & InVersion)
```

AST · строки 49–53

```
50 Инициализирует — : NamePrivate(InName) , VersionPrivate(InVersion)
52 Пустое тело функции.
```

<a id="sym-1178875"></a>

## Audio::FParameterInterface::GetName

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 55 · function

```
FName Audio::FParameterInterface::GetName() const
```

AST · строки 55–58

```
57 Возвращает NamePrivate
```

<a id="sym-1178876"></a>

## Audio::FParameterInterface::GetVersion

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 60 · function

```
const FParameterInterface::FVersion & Audio::FParameterInterface::GetVersion() const
```

Границы Ctags · строки 60–63

```
62 Возвращает VersionPrivate
```

<a id="sym-1178877"></a>

## Audio::FParameterInterface::GetType

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 65 · function

```
const UClass & Audio::FParameterInterface::GetType() const
```

Границы Ctags · строки 65–68

```
67 Возвращает *UObject::StaticClass()
```

<a id="sym-1178878"></a>

## Audio::FParameterInterface::GetUClassOptions

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 70 · function

```
const TArray<FParameterInterface::FClassOptions> & Audio::FParameterInterface::GetUClassOptions() const
```

Границы Ctags · строки 70–73

```
72 Возвращает UClassOptions
```

<a id="sym-1178879"></a>

## Audio::FParameterInterface::GetInputs

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 75 · function

```
const TArray<FParameterInterface::FInput> & Audio::FParameterInterface::GetInputs() const
```

Границы Ctags · строки 75–78

```
77 Возвращает Inputs
```

<a id="sym-1178880"></a>

## Audio::FParameterInterface::GetOutputs

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 80 · function

```
const TArray<FParameterInterface::FOutput> & Audio::FParameterInterface::GetOutputs() const
```

Границы Ctags · строки 80–83

```
82 Возвращает Outputs
```

<a id="sym-1178881"></a>

## Audio::FParameterInterface::GetEnvironment

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 85 · function

```
const TArray<FParameterInterface::FEnvironmentVariable> & Audio::FParameterInterface::GetEnvironment() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Environment
```

<a id="sym-1178882"></a>

## Audio::FParameterInterface::GetDescription

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 91 · function

```
const FText & Audio::FParameterInterface::GetDescription() const
```

Границы Ctags · строки 91–94

```
93 Возвращает Description
```

<a id="sym-1178883"></a>

## Audio::FParameterInterface::FindSupportedUClasses

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 97 · function

```
TArray<const UClass * > Audio::FParameterInterface::FindSupportedUClasses() const
```

AST · строки 97–109

```
99 Объявляет — TArray<const UClass*> SupportedUClasses;
100 Перебор — for (const FClassOptions& Options : UClassOptions)
102   Если (const UClass* Class = FindObject<const UClass>(Options.ClassPath))
104     Вызывает SupportedUClasses.Add(Class)
108 Возвращает SupportedUClasses
```

<a id="sym-1178884"></a>

## Audio::IAudioParameterInterfaceRegistry::Get

Source/Runtime/AudioExtensions/Private/IAudioParameterInterfaceRegistry.cpp, строка 113 · function

```
IAudioParameterInterfaceRegistry & Audio::IAudioParameterInterfaceRegistry::Get()
```

Границы Ctags · строки 113–122

```
115 Объявляет — using namespace ParameterInterfaceRegistryPrivate;
117 Если (!Instance.IsValid())
119   Записывает в Instance значение MakeUnique<FParameterInterfaceRegistry>()
121 Возвращает *Instance
```

<a id="sym-1178885"></a>

## Audio::ILegacyParameterTransmitter::GetReferencedObjects

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 10 · function

```
TArray<const TObjectPtr<UObject> * > Audio::ILegacyParameterTransmitter::GetReferencedObjects() const
```

AST · строки 10–13

```
12 Возвращает { }
```

<a id="sym-1178886"></a>

## Audio::ILegacyParameterTransmitter::AddReferencedObjects

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 15 · function

```
void Audio::ILegacyParameterTransmitter::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1178887"></a>

## Audio::FParameterTransmitterBase::FParameterTransmitterBase

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Audio::FParameterTransmitterBase::FParameterTransmitterBase(TArray<FAudioParameter> InDefaultParams)
```

AST · строки 20–24

```
21 Инициализирует — : AudioParameters(MoveTemp(InDefaultParams)) , bIsVirtualized(false)
23 Пустое тело функции.
```

<a id="sym-1178888"></a>

## Audio::FParameterTransmitterBase::~FParameterTransmitterBase

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 26 · prototype

```
Audio::FParameterTransmitterBase::~FParameterTransmitterBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178889"></a>

## Audio::FParameterTransmitterBase::GetParameter

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 29 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Audio::FParameterTransmitterBase::GetParameter(FName InName,FAudioParameter & OutValue) const
```

AST с фрагментами · строки 29–41

```
31 Вызывает check(IsInAudioThread())
32 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private
40 Возвращает false
```

<a id="sym-1178890"></a>

## Audio::FParameterTransmitterBase::ResetParameters

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 43 · function

```
void Audio::FParameterTransmitterBase::ResetParameters()
```

AST с фрагментами · строки 43–50

```
45 Вызывает check(IsInAudioThread())
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private AudioParameters.Reset();
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178891"></a>

## Audio::FParameterTransmitterBase::GetParameters

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 52 · function

```
const TArray<FAudioParameter> & Audio::FParameterTransmitterBase::GetParameters() const
```

Границы Ctags с фрагментами · строки 52–58

```
54 Вызывает check(IsInAudioThread())
55 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private return AudioParameters;
57 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178892"></a>

## Audio::FParameterTransmitterBase::CopyParameters

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 60 · function

```
void Audio::FParameterTransmitterBase::CopyParameters(TArray<FAudioParameter> & OutParameters) const
```

AST с фрагментами · строки 60–65

```
62 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private OutParameters = AudioParameters;
64 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178893"></a>

## Audio::FParameterTransmitterBase::SetParameters

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 67 · function

```
bool Audio::FParameterTransmitterBase::SetParameters(TArray<FAudioParameter> && InParameters)
```

AST с фрагментами · строки 67–74

```
69 Вызывает check(IsInAudioThread())
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private FAudioParameter::Merge(MoveTemp(InParameters), AudioParameters);
72 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1178894"></a>

## Audio::FParameterTransmitterBase::AddReferencedObjects

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 76 · function

```
void Audio::FParameterTransmitterBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST с фрагментами · строки 76–81

```
78 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because AudioParameters will become private AddReferencedObjectsFromParameters(InCollector, AudioParameters);
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178895"></a>

## Audio::FParameterTransmitterBase::OnVirtualizeActiveSound

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 83 · function

```
void Audio::FParameterTransmitterBase::OnVirtualizeActiveSound()
```

AST с фрагментами · строки 83–89

```
85 Вызывает check(IsInAudioThread())
86 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because bIsVirtualized will become private bIsVirtualized = true;
88 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178896"></a>

## Audio::FParameterTransmitterBase::OnRealizeVirtualizedActiveSound

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 91 · function

```
void Audio::FParameterTransmitterBase::OnRealizeVirtualizedActiveSound(TArray<FAudioParameter> && InParameters)
```

AST · строки 91–98

```
93 Вызывает check(IsInAudioThread())
94 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because bIsVirtualized will become private bIsVirtualized = false;
96 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetParameters(MoveTemp(InParameters));
```

<a id="sym-1178897"></a>

## Audio::FParameterTransmitterBase::IsVirtualized

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 100 · function

```
bool Audio::FParameterTransmitterBase::IsVirtualized() const
```

AST с фрагментами · строки 100–106

```
102 Вызывает check(IsInAudioThread())
103 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // deprecation is because bIsVirtualized will become private return bIsVirtualized;
105 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1178898"></a>

## Audio::FParameterTransmitterBase::AddReferencedObjectsFromParameters

Source/Runtime/AudioExtensions/Private/IAudioParameterTransmitter.cpp, строка 108 · function

```
void Audio::FParameterTransmitterBase::AddReferencedObjectsFromParameters(FReferenceCollector & InCollector,TArrayView<FAudioParameter> InParameters) const
```

AST · строки 108–125

```
110 Перебор — for (FAudioParameter& Param : InParameters)
112   Если (Param.ObjectParam)
114     Вызывает InCollector.AddReferencedObject(Param.ObjectParam)
117   Перебор — for (TObjectPtr<UObject>& Object : Param.ArrayObjectParam)
119     Если (Object)
121       Вызывает InCollector.AddReferencedObject(Object)
```

<a id="sym-1178899"></a>

## IAudioPropertiesDetailsInjector::~IAudioPropertiesDetailsInjector

Source/Runtime/AudioExtensions/Private/IAudioPropertiesDetailsInjector.cpp, строка 5 · function

```
IAudioPropertiesDetailsInjector::~IAudioPropertiesDetailsInjector()
```

AST · строки 5–5

```
5 Пустое тело функции.
```

<a id="sym-1178900"></a>

## IAudioPropertiesDetailsInjectorBuilder::~IAudioPropertiesDetailsInjectorBuilder

Source/Runtime/AudioExtensions/Private/IAudioPropertiesDetailsInjector.cpp, строка 7 · function

```
IAudioPropertiesDetailsInjectorBuilder::~IAudioPropertiesDetailsInjectorBuilder()
```

AST · строки 7–7

```
7 Пустое тело функции.
```

<a id="sym-1178901"></a>

## IAudioProxyDataFactory::CreateNewProxyData

Source/Runtime/AudioExtensions/Private/IAudioProxyInitializer.cpp, строка 12 · function

```
TUniquePtr<Audio::IProxyData> IAudioProxyDataFactory::CreateNewProxyData(const Audio::FProxyDataInitParams & InitParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 12–15

```
14 Возвращает nullptr
```

<a id="sym-1178902"></a>

## IAudioProxyDataFactory::CreateProxyData

Source/Runtime/AudioExtensions/Private/IAudioProxyInitializer.cpp, строка 17 · function

```
TSharedPtr<Audio::IProxyData> IAudioProxyDataFactory::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST с фрагментами · строки 17–38

```
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<Audio::IProxyData> Proxy = CreateNewProxyData(InitParams);
22 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Only log an error once per a proxy data type to avoid logspam. static TSet<FName> LoggedProxyWarnings;
26 Если (Proxy.IsValid())
28   Объявляет — const FName ProxyTypeName = Proxy->GetProxyTypeName();
29   Если (!LoggedProxyWarnings.Contains(ProxyTypeName))
31     Вызывает LoggedProxyWarnings.Add(ProxyTypeName)
32     Вызывает UE_LOGF(LogAudioExtensions, Warning, "Use of deprecated 'TUniquePtr<Audio::IProxyData> CreateNewProxyData(...)' for proxy type \"%ls\". Please override 'TSharedPtr<Audio::IProxyData> CreateProxyData(...)'", *ProxyTypeName.ToString())
37 Возвращает TSharedPtr<Audio::IProxyData>(Proxy.Release())
```

<a id="sym-1178903"></a>

## ISoundfieldEndpoint::ISoundfieldEndpoint

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 9 · function

```
ISoundfieldEndpoint::ISoundfieldEndpoint(int32 NumRenderCallbacksToBuffer)
```

AST · строки 9–13

```
11 Записывает в NumRenderCallbacksToBuffer значение FMath::Max(NumRenderCallbacksToBuffer, 2)
12 Вызывает AudioPacketBuffer.AddDefaulted(NumRenderCallbacksToBuffer)
```

<a id="sym-1178904"></a>

## ISoundfieldEndpoint::PushAudio

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 15 · function

```
bool ISoundfieldEndpoint::PushAudio(TUniquePtr<ISoundfieldAudioPacket> && InPacket)
```

AST · строки 15–28

```
17 Если (GetRemainderInPacketBuffer() > 0)
19   Объявляет — int32 WriteIndex = WriteCounter.GetValue();
20   Записывает в AudioPacketBuffer[WriteIndex] значение MoveTemp(InPacket)
21   Вызывает WriteCounter.Set((WriteIndex + 1) % AudioPacketBuffer.Num())
22   Возвращает true
24 Иначе
26   Возвращает false
```

<a id="sym-1178905"></a>

## ISoundfieldEndpoint::SetNewSettings

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 30 · function

```
void ISoundfieldEndpoint::SetNewSettings(TUniquePtr<ISoundfieldEndpointSettingsProxy> && InNewSettings)
```

AST · строки 30–34

```
32 Объявляет — FScopeLock ScopeLock(&CurrentSettingsCriticalSection);
33 Записывает в CurrentSettings значение MoveTemp(InNewSettings)
```

<a id="sym-1178906"></a>

## ISoundfieldEndpoint::GetNumPacketsBuffer

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 36 · function

```
int32 ISoundfieldEndpoint::GetNumPacketsBuffer()
```

AST · строки 36–49

```
38 Объявляет — const int32 ReadIndex = ReadCounter.GetValue();
39 Объявляет — const int32 WriteIndex = WriteCounter.GetValue();
41 Если (WriteIndex >= ReadIndex)
43   Возвращает WriteIndex - ReadIndex
45 Иначе
47   Возвращает AudioPacketBuffer.Num() - ReadIndex + WriteIndex
```

<a id="sym-1178907"></a>

## ISoundfieldEndpoint::GetRemainderInPacketBuffer

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 51 · function

```
int32 ISoundfieldEndpoint::GetRemainderInPacketBuffer()
```

AST · строки 51–57

```
53 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
54 Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
56 Возвращает (AudioPacketBuffer.Num() - 1 - WriteIndex + ReadIndex) % AudioPacketBuffer.Num()
```

<a id="sym-1178908"></a>

## ISoundfieldEndpoint::ProcessAudioIfNecessary

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 59 · function

```
void ISoundfieldEndpoint::ProcessAudioIfNecessary()
```

AST · строки 59–66

```
61 Объявляет — const bool bShouldProcessAudio = !RenderCallback.IsValid() && EndpointRequiresCallback();
62 Если (bShouldProcessAudio)
64   Вызывает RunCallbackSynchronously()
```

<a id="sym-1178909"></a>

## ISoundfieldEndpoint::PopAudio

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 68 · function

```
TUniquePtr<ISoundfieldAudioPacket> ISoundfieldEndpoint::PopAudio()
```

AST · строки 68–81

```
70 Если (GetNumPacketsBuffer() > 0)
72   Объявляет — const int32 ReadIndex = ReadCounter.GetValue();
73   Объявляет — TUniquePtr<ISoundfieldAudioPacket> PoppedPacket = MoveTemp(AudioPacketBuffer[ReadIndex]);
74   Вызывает ReadCounter.Set((ReadIndex + 1) % AudioPacketBuffer.Num())
75   Возвращает PoppedPacket
77 Иначе
79   Возвращает nullptr
```

<a id="sym-1178910"></a>

## ISoundfieldEndpoint::PollSettings

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 83 · function

```
void ISoundfieldEndpoint::PollSettings(TFunctionRef<void (const ISoundfieldEndpointSettingsProxy *)> SettingsCallback)
```

AST · строки 83–87

```
85 Объявляет — FScopeLock ScopeLock(&CurrentSettingsCriticalSection);
86 Вызывает SettingsCallback(CurrentSettings.Get())
```

<a id="sym-1178911"></a>

## ISoundfieldEndpoint::StartRunningCallback

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 89 · function

```
void ISoundfieldEndpoint::StartRunningCallback()
```

AST · строки 89–97

```
91 Объявляет — float CallbackDuration = GetDesiredCallbackPeriodicity();
93 Вызывает RenderCallback.Reset(new Audio::FMixerNullCallback(CallbackDuration, [&]() { RunCallbackSynchronously(); }))
```

<a id="sym-1178912"></a>

## ISoundfieldEndpoint::StartRunningCallback::__anon979423db0102

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 94 · function

```
ISoundfieldEndpoint::StartRunningCallback::__anon979423db0102()
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&]
95 Вызывает RunCallbackSynchronously()
```

<a id="sym-1178913"></a>

## ISoundfieldEndpoint::StopRunningCallback

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 99 · function

```
void ISoundfieldEndpoint::StopRunningCallback()
```

Передаёт управление RenderCallback.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает RenderCallback.Reset()
```

<a id="sym-1178914"></a>

## ISoundfieldEndpoint::RunCallbackSynchronously

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 104 · function

```
void ISoundfieldEndpoint::RunCallbackSynchronously()
```

AST · строки 104–115

```
106 Объявляет — auto CallbackWithSettings = [&](const ISoundfieldEndpointSettingsProxy* InSettings) { while (TUniquePtr<ISoundfieldAudioPacket> PoppedPacket = PopAudio()) { OnAudioCallback(MoveTemp(PoppedPacket), InSettings); } };
114 Вызывает PollSettings(CallbackWithSettings)
```

<a id="sym-1178915"></a>

## ISoundfieldEndpoint::RunCallbackSynchronously::__anon979423db0202

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 107 · function

```
ISoundfieldEndpoint::RunCallbackSynchronously::__anon979423db0202(const ISoundfieldEndpointSettingsProxy* InSettings)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [&]
108 Цикл с условием — while (TUniquePtr<ISoundfieldAudioPacket> PoppedPacket = PopAudio())
110   Вызывает OnAudioCallback(MoveTemp(PoppedPacket), InSettings)
```

<a id="sym-1178916"></a>

## ISoundfieldEndpointFactory::Get

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 117 · function

```
ISoundfieldEndpointFactory * ISoundfieldEndpointFactory::Get(const FName & InName)
```

AST · строки 117–137

```
119 Если (InName == DefaultSoundfieldEndpointName() || InName == FName())
121   Возвращает nullptr
123 Вызывает IModularFeatures::Get().LockModularFeatureList()
124 Объявляет — TArray<ISoundfieldEndpointFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<ISoundfieldEndpointFactory>(GetModularFeatureName());
125 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
127 Перебор — for (ISoundfieldEndpointFactory* Factory : Factories)
129   Если (Factory && InName == Factory->GetEndpointTypeName())
131     Возвращает Factory
135 Вызывает ensureMsgf(false, TEXT("Soundfield Endpoint Type %s not found!"), *InName.ToString())
136 Возвращает nullptr
```

<a id="sym-1178917"></a>

## ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 139 · function

```
TArray<FName> ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes()
```

AST · строки 139–158

```
142 Вызывает ensure(FAudioExtensionsModule::Get() != nullptr)
144 Объявляет — TArray<FName> SoundfieldFormatNames;
146 Вызывает SoundfieldFormatNames.Add(DefaultSoundfieldEndpointName())
148 Вызывает IModularFeatures::Get().LockModularFeatureList()
149 Объявляет — TArray<ISoundfieldEndpointFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<ISoundfieldEndpointFactory>(GetModularFeatureName());
150 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
152 Перебор — for (ISoundfieldEndpointFactory* Factory : Factories)
154   Вызывает SoundfieldFormatNames.Add(Factory->GetEndpointTypeName())
157 Возвращает SoundfieldFormatNames
```

<a id="sym-1178918"></a>

## ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 160 · function

```
FName ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName()
```

AST · строки 160–164

```
162 Объявляет — static FName DefaultEndpointName = FName("Default Soundfield Endpoint");
163 Возвращает DefaultEndpointName
```

<a id="sym-1178919"></a>

## ISoundfieldEndpointFactory::CreateDecoderStream

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 166 · function

```
TUniquePtr<ISoundfieldDecoderStream> ISoundfieldEndpointFactory::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 166–171

```
169 Вызывает checkNoEntry()
170 Возвращает nullptr
```

<a id="sym-1178920"></a>

## ISoundfieldEndpointFactory::GetSoundfieldFormatName

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 173 · function

```
FName ISoundfieldEndpointFactory::GetSoundfieldFormatName()
```

Возвращает результат GetEndpointTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает GetEndpointTypeName()
```

<a id="sym-1178921"></a>

## ISoundfieldEndpointFactory::CanTranscodeToSoundfieldFormat

Source/Runtime/AudioExtensions/Private/ISoundfieldEndpoint.cpp, строка 178 · function

```
bool ISoundfieldEndpointFactory::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–181

```
180 Возвращает false
```

<a id="sym-1178922"></a>

## ISoundfieldFactory::GetFormatNameForNoEncoding

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 10 · function

```
FName ISoundfieldFactory::GetFormatNameForNoEncoding()
```

AST · строки 10–14

```
12 Объявляет — static FName NoEncodingFormatName = FName("No Encoding");
13 Возвращает NoEncodingFormatName
```

<a id="sym-1178923"></a>

## ISoundfieldFactory::GetFormatNameForInheritedEncoding

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 16 · function

```
FName ISoundfieldFactory::GetFormatNameForInheritedEncoding()
```

AST · строки 16–20

```
18 Объявляет — static FName InheritedFormatName = FName("Inherited Encoding");
19 Возвращает InheritedFormatName
```

<a id="sym-1178924"></a>

## ISoundfieldFactory::GetModularFeatureName

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 22 · function

```
FName ISoundfieldFactory::GetModularFeatureName()
```

AST · строки 22–26

```
24 Объявляет — static FName SoundfieldFactoryName = FName("Soundfield Format");
25 Возвращает SoundfieldFactoryName
```

<a id="sym-1178925"></a>

## ISoundfieldFactory::RegisterSoundfieldFormat

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 28 · function

```
void ISoundfieldFactory::RegisterSoundfieldFormat(ISoundfieldFactory * InFactory)
```

AST · строки 28–32

```
30 Вызывает check(IsInGameThread())
31 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1178926"></a>

## ISoundfieldFactory::UnregisterSoundfieldFormat

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 34 · function

```
void ISoundfieldFactory::UnregisterSoundfieldFormat(ISoundfieldFactory * InFactory)
```

AST · строки 34–38

```
36 Вызывает check(IsInGameThread())
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), InFactory)
```

<a id="sym-1178927"></a>

## ISoundfieldFactory::Get

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 40 · function

```
ISoundfieldFactory * ISoundfieldFactory::Get(const FName & InName)
```

AST · строки 40–66

```
42 Если (InName == GetFormatNameForNoEncoding() || InName == FName())
44   Возвращает nullptr
47 Вызывает IModularFeatures::Get().LockModularFeatureList()
48 Объявляет — TArray<ISoundfieldFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<ISoundfieldFactory>(GetModularFeatureName());
49 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
51 Перебор — for (ISoundfieldFactory* Factory : Factories)
53   Если (Factory && InName == Factory->GetSoundfieldFormatName())
55     Если (Factory->IsEndpointFormat())
57       Вызывает ensureAlwaysMsgf(false, TEXT("This format is only supported for endpoints. Use ISoundfieldEndpointFactory::Get instead."))
60     Возвращает Factory
64 Вызывает ensureAlwaysMsgf(false, TEXT("Soundfield Format %s not found!"), *InName.ToString())
65 Возвращает nullptr
```

<a id="sym-1178928"></a>

## ISoundfieldFactory::GetAvailableSoundfieldFormats

Source/Runtime/AudioExtensions/Private/ISoundfieldFormat.cpp, строка 68 · function

```
TArray<FName> ISoundfieldFactory::GetAvailableSoundfieldFormats()
```

AST · строки 68–88

```
71 Вызывает ensure(FAudioExtensionsModule::Get() != nullptr)
73 Объявляет — TArray<FName> SoundfieldFormatNames;
75 Вызывает SoundfieldFormatNames.Add(GetFormatNameForInheritedEncoding())
76 Вызывает SoundfieldFormatNames.Add(GetFormatNameForNoEncoding())
78 Вызывает IModularFeatures::Get().LockModularFeatureList()
79 Объявляет — TArray<ISoundfieldFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<ISoundfieldFactory>(GetModularFeatureName());
80 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
82 Перебор — for (ISoundfieldFactory* Factory : Factories)
84   Вызывает SoundfieldFormatNames.Add(Factory->GetSoundfieldFormatName())
87 Возвращает SoundfieldFormatNames
```

<a id="sym-1178929"></a>

## UWaveformTransformationChain::CreateTransformations

Source/Runtime/AudioExtensions/Private/IWaveformTransformation.cpp, строка 9 · function

```
TArray<Audio::FTransformationPtr> UWaveformTransformationChain::CreateTransformations() const
```

AST · строки 9–22

```
11 Объявляет — TArray<Audio::FTransformationPtr> TransformationPtrs;
13 Перебор — for(UWaveformTransformationBase* Transformation : Transformations)
15   Если (Transformation)
17     Вызывает TransformationPtrs.Add(Transformation->CreateTransformation())
21 Возвращает TransformationPtrs
```

<a id="sym-1178930"></a>

## UWaveformTransformationBase::PostEditUndo

Source/Runtime/AudioExtensions/Private/IWaveformTransformation.cpp, строка 25 · function

```
void UWaveformTransformationBase::PostEditUndo()
```

AST · строки 25–31

```
27 Вызывает Super::PostEditUndo()
29 Объявляет — constexpr bool bMarkFileDirty = true;
30 Вызывает OnTransformationChanged.ExecuteIfBound(bMarkFileDirty)
```

<a id="sym-1178931"></a>

## UWaveformTransformationBase::PostEditChangeProperty

Source/Runtime/AudioExtensions/Private/IWaveformTransformation.cpp, строка 33 · function

```
void UWaveformTransformationBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–39

```
35 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
37 Объявляет — const bool bMarkFileDirty = (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive);
38 Вызывает OnTransformationChanged.ExecuteIfBound(bMarkFileDirty)
```

<a id="sym-1178932"></a>

## UWaveformTransformationBase::NotifyPropertyChange

Source/Runtime/AudioExtensions/Private/IWaveformTransformation.cpp, строка 41 · function

```
void UWaveformTransformationBase::NotifyPropertyChange(FProperty * Property)
```

AST · строки 41–48

```
43 Если (Property)
45   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
46   Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1178933"></a>

## FWaveTransformUObjectConfiguration::GetEndFrameOffset

Source/Runtime/AudioExtensions/Private/IWaveformTransformation.cpp, строка 51 · function

```
int64 FWaveTransformUObjectConfiguration::GetEndFrameOffset() const
```

AST · строки 51–62

```
53 Если (EndTime < 0.f || OriginalNumFrames <= 0 || SampleRate <= 0.f)
55   Возвращает 0
58 Объявляет — int64 EndTimeInFrames = FMath::RoundToInt64(EndTime * SampleRate);
61 Возвращает FMath::Clamp((OriginalNumFrames - EndTimeInFrames), 0, OriginalNumFrames)
```

<a id="sym-1178934"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioExtensions/Public/AudioExtensionsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioExtensions,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1178935"></a>

## Audio::FParameterPath::CombineNames

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 33 · prototype

```
FName Audio::FParameterPath::CombineNames(FName InLeft,FName InRight)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178792)

Комментарий исходника

```
Combines names using the namespace delimiter
```

<a id="sym-1178936"></a>

## Audio::FParameterPath::SplitName

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 36 · prototype

```
void Audio::FParameterPath::SplitName(FName InFullName,FName & OutNamespace,FName & OutParameterName)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178793)

Комментарий исходника

```
Splits name into namespace & parameter name
```

<a id="sym-1178937"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 96 · prototype

```
GENERATED_USTRUCT_BODY () FAudioParameter::FAudioParameter()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178938"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 98 · function

```
FAudioParameter::FAudioParameter(FName InName)
```

AST · строки 98–101

```
99 Инициализирует — : ParamName(InName)
100 Пустое тело функции.
```

<a id="sym-1178939"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 103 · function

```
FAudioParameter::FAudioParameter(FName InName,float InValue)
```

AST · строки 103–108

```
104 Инициализирует — : ParamName(InName) , FloatParam(InValue) , ParamType(EAudioParameterType::Float)
107 Пустое тело функции.
```

<a id="sym-1178940"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 110 · function

```
FAudioParameter::FAudioParameter(FName InName,bool InValue)
```

AST · строки 110–115

```
111 Инициализирует — : ParamName(InName) , BoolParam(InValue) , ParamType(EAudioParameterType::Boolean)
114 Пустое тело функции.
```

<a id="sym-1178941"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 117 · function

```
FAudioParameter::FAudioParameter(FName InName,int32 InValue)
```

AST · строки 117–122

```
118 Инициализирует — : ParamName(InName) , IntParam(InValue) , ParamType(EAudioParameterType::Integer)
121 Пустое тело функции.
```

<a id="sym-1178942"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 124 · function

```
FAudioParameter::FAudioParameter(FName InName,UObject * InValue)
```

AST · строки 124–129

```
125 Инициализирует — : ParamName(InName) , ObjectParam(InValue) , ParamType(EAudioParameterType::Object)
128 Пустое тело функции.
```

<a id="sym-1178943"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 131 · function

```
FAudioParameter::FAudioParameter(FName InName,const FString & InValue)
```

AST · строки 131–136

```
132 Инициализирует — : ParamName(InName) , StringParam(InValue) , ParamType(EAudioParameterType::String)
135 Пустое тело функции.
```

<a id="sym-1178944"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 138 · function

```
FAudioParameter::FAudioParameter(FName InName,const TArray<float> & InValue)
```

AST · строки 138–143

```
139 Инициализирует — : ParamName(InName) , ArrayFloatParam(InValue) , ParamType(EAudioParameterType::FloatArray)
142 Пустое тело функции.
```

<a id="sym-1178945"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 145 · function

```
FAudioParameter::FAudioParameter(FName InName,TArray<float> && InValue)
```

AST · строки 145–150

```
146 Инициализирует — : ParamName(InName) , ArrayFloatParam(MoveTemp(InValue)) , ParamType(EAudioParameterType::FloatArray)
149 Пустое тело функции.
```

<a id="sym-1178946"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 152 · function

```
FAudioParameter::FAudioParameter(FName InName,const TArray<bool> & InValue)
```

AST · строки 152–157

```
153 Инициализирует — : ParamName(InName) , ArrayBoolParam(InValue) , ParamType(EAudioParameterType::BooleanArray)
156 Пустое тело функции.
```

<a id="sym-1178947"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 159 · function

```
FAudioParameter::FAudioParameter(FName InName,TArray<bool> && InValue)
```

AST · строки 159–164

```
160 Инициализирует — : ParamName(InName) , ArrayBoolParam(MoveTemp(InValue)) , ParamType(EAudioParameterType::BooleanArray)
163 Пустое тело функции.
```

<a id="sym-1178948"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 166 · function

```
FAudioParameter::FAudioParameter(FName InName,const TArray<int32> & InValue)
```

AST · строки 166–171

```
167 Инициализирует — : ParamName(InName) , ArrayIntParam(InValue) , ParamType(EAudioParameterType::IntegerArray)
170 Пустое тело функции.
```

<a id="sym-1178949"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 173 · function

```
FAudioParameter::FAudioParameter(FName InName,TArray<int32> && InValue)
```

AST · строки 173–178

```
174 Инициализирует — : ParamName(InName) , ArrayIntParam(MoveTemp(InValue)) , ParamType(EAudioParameterType::IntegerArray)
177 Пустое тело функции.
```

<a id="sym-1178950"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 180 · function

```
FAudioParameter::FAudioParameter(FName InName,const TArray<UObject * > & InValue)
```

AST · строки 180–185

```
181 Инициализирует — : ParamName(InName) , ArrayObjectParam(InValue) , ParamType(EAudioParameterType::ObjectArray)
184 Пустое тело функции.
```

<a id="sym-1178951"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 197 · function

```
FAudioParameter::FAudioParameter(FName InName,const TArray<FString> & InValue)
```

AST · строки 197–202

```
198 Инициализирует — : ParamName(InName) , ArrayStringParam(InValue) , ParamType(EAudioParameterType::StringArray)
201 Пустое тело функции.
```

<a id="sym-1178952"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 204 · function

```
FAudioParameter::FAudioParameter(FName InName,TArray<FString> && InValue)
```

AST · строки 204–209

```
205 Инициализирует — : ParamName(InName) , ArrayStringParam(MoveTemp(InValue)) , ParamType(EAudioParameterType::StringArray)
208 Пустое тело функции.
```

<a id="sym-1178953"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 211 · function

```
FAudioParameter::FAudioParameter(FName InName,EAudioParameterType Type)
```

AST · строки 211–219

```
212 Инициализирует — : ParamName(InName) , ParamType(Type)
215 Если (Type == EAudioParameterType::Trigger)
217   Записывает в BoolParam значение true
```

<a id="sym-1178954"></a>

## FAudioParameter::CreateDefaultArray

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 222 · function

```
FAudioParameter FAudioParameter::CreateDefaultArray(FName InName,int32 InNum)
```

AST · строки 222–227

```
224 Объявляет — FAudioParameter NewParam(InName, InNum);
225 Записывает в NewParam.ParamType значение EAudioParameterType::NoneArray
226 Возвращает NewParam
```

<a id="sym-1178955"></a>

## FAudioParameter::Merge

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 233 · prototype

```
void FAudioParameter::Merge(const FAudioParameter & InParameter,bool bInTakeName=true,bool bInTakeType=true,bool bInMergeArrayTypes=false)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178794)

Комментарий исходника

```
Sets values specified by type field of the given parameter on this parameter. If the provided parameter is set to type 'None', takes all values of the given parameter.
bInTakeName = Take the name of the provided parameter.
bInTakeType = Take the type of the provided parameter.
bInMergeArrayTypes - Appends array(s) for specified type if true, else swaps the local value with that of the provided parameter if false.
```

<a id="sym-1178956"></a>

## FAudioParameter::Merge

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 239 · prototype

```
void FAudioParameter::Merge(TArray<FAudioParameter> && InParams,TArray<FAudioParameter> & OutParams)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178795)

Комментарий исходника

```
Moves InParams to OutParams that are not already included. For backward compatibility (i.e. SoundCues),
if a param is already in OutParams, attempts to merge param values together, but assigns the param the
incoming param's type. Currently existing OutParam values left if new value of the same type is provided
by InParam.
```

<a id="sym-1178957"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 241 · prototype

```
FAudioParameter::FAudioParameter(FAudioParameter && InParameter)
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178958"></a>

## FAudioParameter::FAudioParameter

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 242 · prototype

```
FAudioParameter::FAudioParameter(const FAudioParameter & InParameter)
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178959"></a>

## FAudioParameter::operator =

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 244 · prototype

```
FAudioParameter & FAudioParameter::operator =(const FAudioParameter & InParameter)
```

Явное объявление · строки 244–244

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1178960"></a>

## FAudioParameter::operator =

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 245 · prototype

```
FAudioParameter & FAudioParameter::operator =(FAudioParameter && InParameter)
```

Явное объявление · строки 245–245

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1178961"></a>

## FAudioParameter::FindParam

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 302 · function

```
const FAudioParameter * FAudioParameter::FindParam(const TArray<FAudioParameter> & InParams,FName InParamName)
```

AST · строки 302–316

```
304 Если (!InParamName.IsNone())
306   Перебор — for (const FAudioParameter& ExistingParam : InParams)
308     Если (ExistingParam.ParamName == InParamName)
310       Возвращает &ExistingParam
315 Возвращает nullptr
```

<a id="sym-1178962"></a>

## FAudioParameter::FindOrAddParam

Source/Runtime/AudioExtensions/Public/AudioParameter.h, строка 319 · function

```
FAudioParameter * FAudioParameter::FindOrAddParam(TArray<FAudioParameter> & OutParams,FName InParamName)
```

AST · строки 319–343

```
321 Объявляет — FAudioParameter* Param = nullptr;
322 Если (InParamName.IsNone())
324   Возвращает Param
327 Перебор — for (FAudioParameter& ExistingParam : OutParams)
329   Если (ExistingParam.ParamName == InParamName)
331     Записывает в Param значение &ExistingParam
332     Выходит из ближайшего цикла или switch — break;
336 Если (!Param)
338   Записывает в Param значение &OutParams.AddDefaulted_GetRef()
339   Записывает в Param->ParamName значение InParamName
342 Возвращает Param
```

<a id="sym-1178963"></a>

## IAudioParameterControllerInterface::ResetParameters

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 38 · prototype

```
void IAudioParameterControllerInterface::ResetParameters()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178964"></a>

## IAudioParameterControllerInterface::SetTriggerParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 45 · prototype

```
void IAudioParameterControllerInterface::SetTriggerParameter(FName InName)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178965"></a>

## IAudioParameterControllerInterface::SetBoolParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 49 · prototype

```
void IAudioParameterControllerInterface::SetBoolParameter(FName InName,bool InBool)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178966"></a>

## IAudioParameterControllerInterface::SetBoolArrayParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 53 · prototype

```
void IAudioParameterControllerInterface::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178967"></a>

## IAudioParameterControllerInterface::SetIntParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 57 · prototype

```
void IAudioParameterControllerInterface::SetIntParameter(FName InName,int32 InInt)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178968"></a>

## IAudioParameterControllerInterface::SetIntArrayParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 61 · prototype

```
void IAudioParameterControllerInterface::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178969"></a>

## IAudioParameterControllerInterface::SetFloatParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 65 · prototype

```
void IAudioParameterControllerInterface::SetFloatParameter(FName InName,float InFloat)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178970"></a>

## IAudioParameterControllerInterface::SetFloatArrayParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 69 · prototype

```
void IAudioParameterControllerInterface::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178971"></a>

## IAudioParameterControllerInterface::SetStringParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 73 · prototype

```
void IAudioParameterControllerInterface::SetStringParameter(FName InName,const FString & InValue)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178972"></a>

## IAudioParameterControllerInterface::SetStringArrayParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 77 · prototype

```
void IAudioParameterControllerInterface::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178973"></a>

## IAudioParameterControllerInterface::SetObjectParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 81 · prototype

```
void IAudioParameterControllerInterface::SetObjectParameter(FName InName,UObject * InValue)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178974"></a>

## IAudioParameterControllerInterface::SetObjectArrayParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 85 · prototype

```
void IAudioParameterControllerInterface::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178975"></a>

## IAudioParameterControllerInterface::SetParameters_Blueprint

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 89 · prototype

```
void IAudioParameterControllerInterface::SetParameters_Blueprint(const TArray<FAudioParameter> & InParameters)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178976"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 92 · prototype

```
void IAudioParameterControllerInterface::SetParameter(FAudioParameter && InValue)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178977"></a>

## IAudioParameterControllerInterface::SetParameters

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 95 · prototype

```
void IAudioParameterControllerInterface::SetParameters(TArray<FAudioParameter> && InValues)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178978"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 98 · prototype

```
void IAudioParameterControllerInterface::SetParameter(FName InName,DataType &&)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1178979"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 99 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,bool && InBool)
```

AST · строки 99–99

```
99 Вызывает SetParameter({ InName, MoveTemp(InBool) })
```

<a id="sym-1178980"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 100 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,float && InFloat)
```

AST · строки 100–100

```
100 Вызывает SetParameter({ InName, MoveTemp(InFloat) })
```

<a id="sym-1178981"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 101 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,int32 && InInteger)
```

AST · строки 101–101

```
101 Вызывает SetParameter({ InName, MoveTemp(InInteger) })
```

<a id="sym-1178982"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 102 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,FString && InString)
```

AST · строки 102–102

```
102 Вызывает SetParameter({ InName, MoveTemp(InString) })
```

<a id="sym-1178983"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 103 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,UObject * && InObject)
```

AST · строки 103–103

```
103 Вызывает SetParameter({ InName, MoveTemp(InObject) })
```

<a id="sym-1178984"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 104 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,TArray<bool> && InBools)
```

AST · строки 104–104

```
104 Вызывает SetParameter({ InName, MoveTemp(InBools)})
```

<a id="sym-1178985"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 105 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,TArray<float> && InFloats)
```

AST · строки 105–105

```
105 Вызывает SetParameter({ InName, MoveTemp(InFloats) })
```

<a id="sym-1178986"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 106 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,TArray<int32> && InIntegers)
```

AST · строки 106–106

```
106 Вызывает SetParameter({ InName, MoveTemp(InIntegers) })
```

<a id="sym-1178987"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 107 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,TArray<FString> && InStrings)
```

AST · строки 107–107

```
107 Вызывает SetParameter({ InName, MoveTemp(InStrings) })
```

<a id="sym-1178988"></a>

## IAudioParameterControllerInterface::SetParameter

Source/Runtime/AudioExtensions/Public/AudioParameterControllerInterface.h, строка 108 · function

```
void IAudioParameterControllerInterface::SetParameter(FName InName,TArray<UObject * > && InObjects)
```

AST · строки 108–108

```
108 Вызывает SetParameter({ InName, MoveTemp(InObjects) })
```

<a id="sym-1178989"></a>

## IAudioPropertiesSheetAssetUserInterface::AllowPropertyParsing

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 33 · prototype

```
void IAudioPropertiesSheetAssetUserInterface::AllowPropertyParsing(const FProperty & TargetProperty)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178990"></a>

## IAudioPropertiesSheetAssetUserInterface::IgnorePropertyParsing

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 34 · prototype

```
void IAudioPropertiesSheetAssetUserInterface::IgnorePropertyParsing(const FProperty & PropertyToIgnore)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178991"></a>

## IAudioPropertiesSheetAssetUserInterface::ShouldParseProperty

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 35 · prototype

```
bool IAudioPropertiesSheetAssetUserInterface::ShouldParseProperty(const FProperty & TargetProperty) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178992"></a>

## UAudioPropertiesSheetAssetBase::CopyToObjectProperties

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 47 · function

```
bool UAudioPropertiesSheetAssetBase::CopyToObjectProperties(UObject * TargetObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1178993"></a>

## UAudioPropertiesSheetAssetBase::BindPropertiesCopyToSheetChanges

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 49 · function

```
FDelegateHandle UAudioPropertiesSheetAssetBase::BindPropertiesCopyToSheetChanges(UObject * TargetObject)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FDelegateHandle()
```

<a id="sym-1178994"></a>

## UAudioPropertiesSheetAssetBase::UnbindCopyFromPropertySheetChanges

Source/Runtime/AudioExtensions/Public/AudioPropertiesSheetAssetBase.h, строка 50 · function

```
void UAudioPropertiesSheetAssetBase::UnbindCopyFromPropertySheetChanges(UObject * ObjectToUnbind)
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1178995"></a>

## Audio::IUnknown::~IUnknown

Source/Runtime/AudioExtensions/Public/AudioUnknown.h, строка 15 · prototype

```
Audio::IUnknown::~IUnknown()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1178996"></a>

## Audio::IUnknown::QueryInterface

Source/Runtime/AudioExtensions/Public/AudioUnknown.h, строка 16 · function

```
const void * Audio::IUnknown::QueryInterface(const FName InInterfaceName) const
```

AST · строки 16–19

```
18 Возвращает const_cast<IUnknown*>(this)->QueryInterface(InInterfaceName)
```

<a id="sym-1178997"></a>

## Audio::IUnknown::QueryInterface

Source/Runtime/AudioExtensions/Public/AudioUnknown.h, строка 20 · prototype

```
void * Audio::IUnknown::QueryInterface(const FName InInterfaceName)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1178998"></a>

## Audio::QueryInterface

Source/Runtime/AudioExtensions/Public/AudioUnknown.h, строка 30 · function

```
const TInterface * Audio::QueryInterface(const IUnknown * InUnknown)
```

AST · строки 30–37

```
32 Если (InUnknown)
34   Возвращает static_cast<const TInterface*>(InUnknown->QueryInterface(TInterface::GetInterfaceId()))
36 Возвращает nullptr
```

<a id="sym-1178999"></a>

## Audio::QueryInterface

Source/Runtime/AudioExtensions/Public/AudioUnknown.h, строка 40 · function

```
TInterface * Audio::QueryInterface(IUnknown * InUnknown)
```

AST · строки 40–47

```
42 Если (InUnknown)
44   Возвращает static_cast<TInterface*>(InUnknown->QueryInterface(TInterface::GetInterfaceId()))
46 Возвращает nullptr
```

<a id="sym-1179000"></a>

## IAudioDecoderOverride::CreateOverrideDecoder

Source/Runtime/AudioExtensions/Public/IAudioDecoderOverride.h, строка 16 · prototype

```
ICompressedAudioInfo * IAudioDecoderOverride::CreateOverrideDecoder(const FName SoundAssetName)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

