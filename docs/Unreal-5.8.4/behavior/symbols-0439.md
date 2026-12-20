# Записи 438001–439000

[По модулям](README.md) · [Предыдущий том](symbols-0438.md) · [Следующий том](symbols-0440.md)

<a id="sym-438001"></a>

## FElectraH264VideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 508 · function

```
int32 FElectraH264VideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

AST · строки 508–526

```
510 Объявляет — FScopeLock lock(&Lock);
511 Если (bHaveDecoder)
513   Объявляет — int32 result = -1;
514   Записывает в result значение CallMethodNoVerify<int>(SetOutputSurfaceFN, InNewOutputSurface)
515   Вызывает GClearException()
516   Если (result != 0)
518     Возвращает 1
520   Возвращает 0
522 Иначе
524   Возвращает 1
```

<a id="sym-438002"></a>

## FElectraH264VideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 535 · function

```
int32 FElectraH264VideoDecoderAndroidJava::ReleaseDecoder()
```

AST · строки 535–546

```
537 Объявляет — FScopeLock lock(&Lock);
538 Если (bHaveDecoder)
540   Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseDecoderFN);
541   Вызывает GClearException()
542   Записывает в bHaveDecoder значение false
543   Возвращает result ? 1 : 0
545 Возвращает 1
```

<a id="sym-438003"></a>

## FElectraH264VideoDecoderAndroidJava::release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 555 · function

```
int32 FElectraH264VideoDecoderAndroidJava::release()
```

AST · строки 555–562

```
557 Вызывает Stop()
559 Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseFN);
560 Вызывает GClearException()
561 Возвращает result ? 1 : 0
```

<a id="sym-438004"></a>

## FElectraH264VideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 571 · function

```
const IElectraH264VideoDecoderAndroidJava::FDecoderInformation * FElectraH264VideoDecoderAndroidJava::GetDecoderInformation()
```

Возвращает результат CurrentDecoderInformation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает CurrentDecoderInformation.Get()
```

<a id="sym-438005"></a>

## FElectraH264VideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 583 · function

```
int32 FElectraH264VideoDecoderAndroidJava::Start()
```

AST · строки 583–598

```
585 Объявляет — FScopeLock lock(&Lock);
586 Если (bHaveDecoder && !bIsStarted)
588   Объявляет — int32 result = CallMethodNoVerify<int>(StartFN);
589   Вызывает GClearException()
590   Если (result)
592     Возвращает result
594   Записывает в bIsStarted значение true
595   Возвращает 0
597 Возвращает 1
```

<a id="sym-438006"></a>

## FElectraH264VideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 607 · function

```
int32 FElectraH264VideoDecoderAndroidJava::Stop()
```

AST · строки 607–622

```
609 Объявляет — FScopeLock lock(&Lock);
610 Если (bHaveDecoder && bIsStarted)
612   Объявляет — int32 result = CallMethodNoVerify<int>(StopFN);
613   Вызывает GClearException()
614   Если (result)
616     Возвращает result
618   Записывает в bIsStarted значение false
619   Возвращает 0
621 Возвращает 1
```

<a id="sym-438007"></a>

## FElectraH264VideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 631 · function

```
int32 FElectraH264VideoDecoderAndroidJava::Flush()
```

AST · строки 631–647

```
633 Объявляет — FScopeLock lock(&Lock);
637 Вызывает FPlatformAtomics::InterlockedIncrement(&CurrentValidCount)
640 Если (bHaveDecoder && bIsStarted)
642   Объявляет — int32 result = CallMethodNoVerify<int>(FlushFN);
643   Вызывает GClearException()
644   Возвращает result
646 Возвращает 1
```

<a id="sym-438008"></a>

## FElectraH264VideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 656 · function

```
int32 FElectraH264VideoDecoderAndroidJava::Reset()
```

AST · строки 656–667

```
658 Объявляет — FScopeLock lock(&Lock);
660 Если (bHaveDecoder && !bIsStarted)
662   Объявляет — int32 result = CallMethodNoVerify<int>(ResetFN);
663   Вызывает GClearException()
664   Возвращает result ? 1 : 0
666 Возвращает 1
```

<a id="sym-438009"></a>

## FElectraH264VideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 678 · function

```
int32 FElectraH264VideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

AST · строки 678–688

```
680 Объявляет — FScopeLock lock(&Lock);
681 Если (bHaveDecoder)
683   Объявляет — int32 result = CallMethodNoVerify<int>(DequeueInputBufferFN, InTimeoutUsec);
684   Вызывает GClearException()
685   Возвращает result
687 Возвращает -1
```

<a id="sym-438010"></a>

## FElectraH264VideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 704 · function

```
int32 FElectraH264VideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

AST · строки 704–731

```
706 Объявляет — FScopeLock lock(&Lock);
707 Если (bHaveDecoder)
709   Объявляет — int32 result;
710   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
711   Если (InPrefixData && InPrefixSize)
713     Объявляет — uint8* Temp = (uint8*)FMemory::Malloc(InPrefixSize + InAccessUnitSize);
714     Вызывает FMemory::Memcpy(Temp, InPrefixData, InPrefixSize)
715     Вызывает FMemory::Memcpy(Temp+InPrefixSize, InAccessUnitData, InAccessUnitSize)
716     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)Temp, InPrefixSize + InAccessUnitSize);
717     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
718     Вызывает JEnv->DeleteLocalRef(InData)
719     Вызывает FMemory::Free(Temp)
721   Иначе
723     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InAccessUnitData, InAccessUnitSize);
724     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
725     Вызывает JEnv->DeleteLocalRef(InData)
727   Вызывает GClearException(JEnv)
728   Возвращает result ? 1 : 0
730 Возвращает 1
```

<a id="sym-438011"></a>

## FElectraH264VideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 745 · function

```
int32 FElectraH264VideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

AST · строки 745–758

```
747 Объявляет — FScopeLock lock(&Lock);
748 Если (bHaveDecoder)
750   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
751   Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InCSDData, InCSDSize);
752   Объявляет — int32 result = CallMethodNoVerify<int>(QueueCSDInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData);
753   Вызывает JEnv->DeleteLocalRef(InData)
754   Вызывает GClearException(JEnv)
755   Возвращает result ? 1 : 0
757 Возвращает 1
```

<a id="sym-438012"></a>

## FElectraH264VideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 770 · function

```
int32 FElectraH264VideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

AST · строки 770–780

```
772 Объявляет — FScopeLock lock(&Lock);
773 Если (bHaveDecoder)
775   Объявляет — int32 result = CallMethodNoVerify<int>(QueueEOSInputBufferFN, InBufferIndex, (jlong)InTimestampUSec);
776   Вызывает GClearException()
777   Возвращает result ? 1 : 0
779 Возвращает 1
```

<a id="sym-438013"></a>

## FElectraH264VideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 792 · function

```
int32 FElectraH264VideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

AST · строки 792–817

```
794 Объявляет — FScopeLock lock(&Lock);
795 Если (bHaveDecoder)
797   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
798   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetOutputFormatInfoFN.Method, InOutputBufferIndex);
799   Вызывает GClearException(JEnv)
801   Если (OutputInfo != nullptr)
803     Записывает в OutFormatInfo.Width значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Width)
804     Записывает в OutFormatInfo.Height значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Height)
805     Записывает в OutFormatInfo.CropTop значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropTop)
806     Записывает в OutFormatInfo.CropBottom значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropBottom)
807     Записывает в OutFormatInfo.CropLeft значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropLeft)
808     Записывает в OutFormatInfo.CropRight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropRight)
809     Записывает в OutFormatInfo.Stride значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Stride)
810     Записывает в OutFormatInfo.SliceHeight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_SliceHeight)
811     Записывает в OutFormatInfo.ColorFormat значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_ColorFormat)
812     Вызывает JEnv->DeleteLocalRef(OutputInfo)
813     Возвращает 0
816 Возвращает 1
```

<a id="sym-438014"></a>

## FElectraH264VideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 828 · function

```
int32 FElectraH264VideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

AST · строки 828–850

```
830 Объявляет — FScopeLock lock(&Lock);
831 Если (bHaveDecoder)
833   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
834   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, DequeueOutputBufferFN.Method, InTimeoutUsec);
835   Вызывает GClearException(JEnv)
837   Если (OutputInfo != nullptr)
839     Записывает в OutBufferInfo.ValidCount значение CurrentValidCount
840     Записывает в OutBufferInfo.BufferIndex значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_BufferIndex)
841     Записывает в OutBufferInfo.PresentationTimestamp значение JEnv->GetLongField(OutputInfo, FOutputBufferInfo_PresentationTimestamp)
842     Записывает в OutBufferInfo.Size значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_Size)
843     Записывает в OutBufferInfo.bIsEOS значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsEOS)
844     Записывает в OutBufferInfo.bIsConfig значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsConfig)
845     Вызывает JEnv->DeleteLocalRef(OutputInfo)
846     Возвращает 0
849 Возвращает 1
```

<a id="sym-438015"></a>

## FElectraH264VideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 863 · function

```
int32 FElectraH264VideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

AST с фрагментами · строки 863–898

```
865 Объявляет — FScopeLock lock(&Lock);
866 Если (bHaveDecoder)
868   Если (InOutBufferInfo.ValidCount == CurrentValidCount)
870     Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
871     Объявляет — jbyteArray RawDecoderArray = (jbyteArray)JEnv->CallObjectMethod(Object, GetOutputBufferFN.Method, InOutBufferInfo.BufferIndex);
872     Вызывает GClearException(JEnv)
874     Если (RawDecoderArray != nullptr && OutBufferDataPtr != nullptr)
876       Объявляет — jbyte* RawDataPtr = JEnv->GetByteArrayElements(RawDecoderArray, 0);
877       Объявляет — int32 RawBufferSize = JEnv->GetArrayLength(RawDecoderArray);
879       Вызывает check(RawBufferSize == InOutBufferInfo.Size)
880       Вызывает check(RawBufferSize <= OutBufferDataSize)
881       Если (RawDataPtr != nullptr)
883         Вызывает FMemory::Memcpy(OutBufferDataPtr, RawDataPtr, RawBufferSize <= OutBufferDataSize ? RawBufferSize : OutBufferDataSize)
884         Вызывает JEnv->ReleaseByteArrayElements(RawDecoderArray, RawDataPtr, JNI_ABORT)
887       Вызывает JEnv->DeleteLocalRef(RawDecoderArray)
889     Возвращает 0
891   Иначе
894     Возвращает 1
897 Возвращает 1
```

<a id="sym-438016"></a>

## FElectraH264VideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.cpp, строка 912 · function

```
int32 FElectraH264VideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

AST · строки 912–934

```
914 Объявляет — FScopeLock lock(&Lock);
915 Если (bHaveDecoder)
918   Если (ValidCount == CurrentValidCount)
921     Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseOutputBufferFN, BufferIndex, bRender, releaseAt);
922     Вызывает GClearException()
923     Возвращает result ? 1 : 0
925   Иначе
929     Возвращает 0
932 Возвращает 1
```

<a id="sym-438017"></a>

## IElectraH264VideoDecoderAndroidJava::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 19 · prototype

```
TSharedPtr<IElectraH264VideoDecoderAndroidJava,ESPMode::ThreadSafe> IElectraH264VideoDecoderAndroidJava::Create()
```

[Разбор связанной реализации](symbols-0438.md#sym-437995)

<a id="sym-438018"></a>

## IElectraH264VideoDecoderAndroidJava::~IElectraH264VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 21 · prototype

```
IElectraH264VideoDecoderAndroidJava::~IElectraH264VideoDecoderAndroidJava()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438019"></a>

## IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 46 · function

```
IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Clear()
```

<a id="sym-438020"></a>

## IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 51 · function

```
void IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::Clear()
```

AST · строки 51–62

```
53 Записывает в Width значение 0
54 Записывает в Height значение 0
55 Записывает в CropTop значение 0
56 Записывает в CropBottom значение 0
57 Записывает в CropLeft значение 0
58 Записывает в CropRight значение 0
59 Записывает в Stride значение 0
60 Записывает в SliceHeight значение 0
61 Записывает в ColorFormat значение 0
```

<a id="sym-438021"></a>

## IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::IsValid

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 64 · function

```
bool IElectraH264VideoDecoderAndroidJava::FOutputFormatInfo::IsValid() const
```

AST · строки 64–67

```
66 Возвращает Width != 0 && Height != 0
```

<a id="sym-438022"></a>

## IElectraH264VideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 89 · function

```
IElectraH264VideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Clear()
```

<a id="sym-438023"></a>

## IElectraH264VideoDecoderAndroidJava::FOutputBufferInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 94 · function

```
void IElectraH264VideoDecoderAndroidJava::FOutputBufferInfo::Clear()
```

AST · строки 94–102

```
96 Записывает в PresentationTimestamp значение -1
97 Записывает в BufferIndex значение -1
98 Записывает в Size значение 0
99 Записывает в ValidCount значение -1
100 Записывает в bIsEOS значение false
101 Записывает в bIsConfig значение false
```

<a id="sym-438024"></a>

## IElectraH264VideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 118 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::CreateDecoder()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438025"></a>

## IElectraH264VideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 127 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438026"></a>

## IElectraH264VideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 136 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438027"></a>

## IElectraH264VideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 143 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::ReleaseDecoder()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438028"></a>

## IElectraH264VideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 150 · prototype

```
const FDecoderInformation * IElectraH264VideoDecoderAndroidJava::GetDecoderInformation()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438029"></a>

## IElectraH264VideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 157 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::Start()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438030"></a>

## IElectraH264VideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 164 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::Stop()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438031"></a>

## IElectraH264VideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 171 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::Flush()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438032"></a>

## IElectraH264VideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 178 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::Reset()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438033"></a>

## IElectraH264VideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 187 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438034"></a>

## IElectraH264VideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 201 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438035"></a>

## IElectraH264VideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 213 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438036"></a>

## IElectraH264VideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 223 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438037"></a>

## IElectraH264VideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 233 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438038"></a>

## IElectraH264VideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 242 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438039"></a>

## IElectraH264VideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 253 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438040"></a>

## IElectraH264VideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h264/VideoDecoderH264_JavaWrapper_Android.h, строка 260 · prototype

```
int32 IElectraH264VideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438041"></a>

## FH265VideoDecoderFactoryAndroid::~FH265VideoDecoderFactoryAndroid

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 12 · function

```
FH265VideoDecoderFactoryAndroid::~FH265VideoDecoderFactoryAndroid()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-438042"></a>

## FH265VideoDecoderFactoryAndroid::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 15 · function

```
void FH265VideoDecoderFactoryAndroid::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH265_Android::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает IElectraVideoDecoderH265_Android::GetConfigurationOptions(OutOptions)
```

<a id="sym-438043"></a>

## FH265VideoDecoderFactoryAndroid::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 20 · function

```
int32 FH265VideoDecoderFactoryAndroid::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 20–64

```
22 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
24   Возвращает 0
26 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','e','v','1'))
28   Возвращает 0
30 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
31 Объявляет — const uint32 Width = (uint32)vid.Width;
32 Объявляет — const uint32 Height = (uint32)vid.Height;
33 Объявляет — const double fps = vid.FrameRate.IsValid() ? vid.FrameRate.AsDecimal() : 0.0;
35 Объявляет — TArray<IElectraVideoDecoderH265_Android::FSupportedConfiguration> Configs;
36 Вызывает IElectraVideoDecoderH265_Android::PlatformGetSupportedConfigurations(Configs)
37 Объявляет — bool bSupported = false;
38 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
40   Объявляет — const IElectraVideoDecoderH265_Android::FSupportedConfiguration& Cfg = Configs[i];
41   Если (Cfg.Profile == vid.Profile.Profile)
43     Если (vid.Profile.Level > Cfg.Level)
45       Переходит к следующей итерации — continue;
47     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
49       Переходит к следующей итерации — continue;
51     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
53       Переходит к следующей итерации — continue;
55     Если (Cfg.Num8x8Macroblocks && (((Align(Width, 8) * Align(Height, 8)) / 64) * (fps > 0.0 ? fps : 1.0)) > Cfg.Num8x8Macroblocks)
57       Переходит к следующей итерации — continue;
59     Записывает в bSupported значение true
60     Выходит из ближайшего цикла или switch — break;
63 Возвращает bSupported ? 1 : 0
```

<a id="sym-438044"></a>

## FH265VideoDecoderFactoryAndroid::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 66 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH265VideoDecoderFactoryAndroid::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 66–69

```
68 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH265_Android::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-438045"></a>

## FH265VideoDecoderFactoryAndroid::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 72 · function

```
const IProviderInformation & FH265VideoDecoderFactoryAndroid::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–73

```
73 Возвращает *this
```

<a id="sym-438046"></a>

## FH265VideoDecoderFactoryAndroid::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 74 · function

```
FString FH265VideoDecoderFactoryAndroid::GetName() const
```

AST · строки 74–75

```
75 Возвращает FString(TEXT("Android"))
```

<a id="sym-438047"></a>

## FH265VideoDecoderFactoryAndroid::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 76 · function

```
FString FH265VideoDecoderFactoryAndroid::GetVersion() const
```

AST · строки 76–77

```
77 Возвращает (FString())
```

<a id="sym-438048"></a>

## FH265VideoDecoderFactoryAndroid::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 78 · function

```
FString FH265VideoDecoderFactoryAndroid::GetImplementation() const
```

AST · строки 78–79

```
79 Возвращает (FString())
```

<a id="sym-438049"></a>

## FH265VideoDecoderFactoryAndroid::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 80 · function

```
FString FH265VideoDecoderFactoryAndroid::GetVendor() const
```

AST · строки 80–81

```
81 Возвращает (FString())
```

<a id="sym-438050"></a>

## FH265VideoDecoderAndroid::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.cpp, строка 85 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderAndroid::CreateFactory()
```

AST · строки 85–88

```
87 Возвращает MakeShared<FH265VideoDecoderFactoryAndroid, ESPMode::ThreadSafe>()
```

<a id="sym-438051"></a>

## FH265VideoDecoderAndroid::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/H265_VideoDecoder_Android.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderAndroid::CreateFactory()
```

[Разбор связанной реализации](symbols-0439.md#sym-438050)

<a id="sym-438052"></a>

## FElectraVideoDecoderOutputH265_Android::~FElectraVideoDecoderOutputH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 48 · function

```
FElectraVideoDecoderOutputH265_Android::~FElectraVideoDecoderOutputH265_Android()
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-438053"></a>

## FElectraVideoDecoderOutputH265_Android::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 51 · function

```
FTimespan FElectraVideoDecoderOutputH265_Android::GetPTS() const
```

AST · строки 51–52

```
52 Возвращает PTS
```

<a id="sym-438054"></a>

## FElectraVideoDecoderOutputH265_Android::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 53 · function

```
uint64 FElectraVideoDecoderOutputH265_Android::GetUserValue() const
```

AST · строки 53–54

```
54 Возвращает UserValue
```

<a id="sym-438055"></a>

## FElectraVideoDecoderOutputH265_Android::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 56 · function

```
EOutputType FElectraVideoDecoderOutputH265_Android::GetOutputType() const
```

AST · строки 56–57

```
57 Возвращает EOutputType::Output
```

<a id="sym-438056"></a>

## FElectraVideoDecoderOutputH265_Android::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 58 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetWidth() const
```

AST · строки 58–59

```
59 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-438057"></a>

## FElectraVideoDecoderOutputH265_Android::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 60 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetHeight() const
```

AST · строки 60–61

```
61 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-438058"></a>

## FElectraVideoDecoderOutputH265_Android::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 62 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetDecodedWidth() const
```

AST · строки 62–63

```
63 Возвращает Width
```

<a id="sym-438059"></a>

## FElectraVideoDecoderOutputH265_Android::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 64 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetDecodedHeight() const
```

AST · строки 64–65

```
65 Возвращает Height
```

<a id="sym-438060"></a>

## FElectraVideoDecoderOutputH265_Android::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 66 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH265_Android::GetCropValues() const
```

AST · строки 66–67

```
67 Возвращает Crop
```

<a id="sym-438061"></a>

## FElectraVideoDecoderOutputH265_Android::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 68 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetAspectRatioW() const
```

AST · строки 68–69

```
69 Возвращает AspectW
```

<a id="sym-438062"></a>

## FElectraVideoDecoderOutputH265_Android::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 70 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetAspectRatioH() const
```

AST · строки 70–71

```
71 Возвращает AspectH
```

<a id="sym-438063"></a>

## FElectraVideoDecoderOutputH265_Android::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 72 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetFrameRateNumerator() const
```

AST · строки 72–73

```
73 Возвращает FrameRateN
```

<a id="sym-438064"></a>

## FElectraVideoDecoderOutputH265_Android::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 74 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetFrameRateDenominator() const
```

AST · строки 74–75

```
75 Возвращает FrameRateD
```

<a id="sym-438065"></a>

## FElectraVideoDecoderOutputH265_Android::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 76 · function

```
int32 FElectraVideoDecoderOutputH265_Android::GetNumberOfBits() const
```

AST · строки 76–77

```
77 Возвращает NumBits
```

<a id="sym-438066"></a>

## FElectraVideoDecoderOutputH265_Android::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 78 · function

```
void FElectraVideoDecoderOutputH265_Android::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–79

```
79 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438067"></a>

## FElectraVideoDecoderOutputH265_Android::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 80 · function

```
void * FElectraVideoDecoderOutputH265_Android::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–81

```
81 Возвращает nullptr
```

<a id="sym-438068"></a>

## FElectraVideoDecoderOutputH265_Android::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 82 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH265_Android::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 82–83

```
83 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438069"></a>

## FElectraVideoDecoderH265_Android::FElectraVideoDecoderH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 107 · prototype

```
FElectraVideoDecoderH265_Android::FElectraVideoDecoderH265_Android(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438103)

<a id="sym-438070"></a>

## FElectraVideoDecoderH265_Android::~FElectraVideoDecoderH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 108 · prototype

```
FElectraVideoDecoderH265_Android::~FElectraVideoDecoderH265_Android()
```

[Разбор связанной реализации](symbols-0439.md#sym-438104)

<a id="sym-438071"></a>

## FElectraVideoDecoderH265_Android::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 110 · function

```
IElectraDecoder::EType FElectraVideoDecoderH265_Android::GetType() const
```

AST · строки 110–111

```
111 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438072"></a>

## FElectraVideoDecoderH265_Android::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 113 · prototype

```
void FElectraVideoDecoderH265_Android::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438107)

<a id="sym-438073"></a>

## FElectraVideoDecoderH265_Android::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 115 · prototype

```
FError FElectraVideoDecoderH265_Android::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438108)

<a id="sym-438074"></a>

## FElectraVideoDecoderH265_Android::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 117 · prototype

```
void FElectraVideoDecoderH265_Android::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438109)

<a id="sym-438075"></a>

## FElectraVideoDecoderH265_Android::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 118 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Android::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438110)

<a id="sym-438076"></a>

## FElectraVideoDecoderH265_Android::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 119 · prototype

```
bool FElectraVideoDecoderH265_Android::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438111)

<a id="sym-438077"></a>

## FElectraVideoDecoderH265_Android::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 121 · prototype

```
EDecoderError FElectraVideoDecoderH265_Android::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438112)

<a id="sym-438078"></a>

## FElectraVideoDecoderH265_Android::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 122 · prototype

```
EDecoderError FElectraVideoDecoderH265_Android::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438114)

<a id="sym-438079"></a>

## FElectraVideoDecoderH265_Android::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 123 · prototype

```
EDecoderError FElectraVideoDecoderH265_Android::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438115)

<a id="sym-438080"></a>

## FElectraVideoDecoderH265_Android::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 124 · prototype

```
EOutputStatus FElectraVideoDecoderH265_Android::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438116)

<a id="sym-438081"></a>

## FElectraVideoDecoderH265_Android::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 125 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438117)

<a id="sym-438082"></a>

## FElectraVideoDecoderH265_Android::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 127 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::CreateBitstreamProcessor()
```

AST · строки 127–132

```
129 Объявляет — TMap<FString, FVariant> DecoderFeatures;
130 Вызывает GetFeatures(DecoderFeatures)
131 Возвращает FElectraDecoderBitstreamProcessorH265::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438083"></a>

## FElectraVideoDecoderH265_Android::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 134 · prototype

```
void FElectraVideoDecoderH265_Android::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438118)

<a id="sym-438084"></a>

## FElectraVideoDecoderH265_Android::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 135 · prototype

```
void FElectraVideoDecoderH265_Android::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438119)

<a id="sym-438085"></a>

## FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::~FSurfaceRequestCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 141 · prototype

```
FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::~FSurfaceRequestCallback()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438086"></a>

## FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::HasCompleted

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 142 · function

```
bool FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::HasCompleted() const
```

AST · строки 142–143

```
143 Возвращает bIsSet
```

<a id="sym-438087"></a>

## FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 144 · function

```
ESurfaceType FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::GetType() const
```

AST · строки 144–145

```
145 Возвращает SurfaceType
```

<a id="sym-438088"></a>

## FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::GetSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 146 · function

```
jobject FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::GetSurface() const
```

AST · строки 146–147

```
147 Возвращает Surface
```

<a id="sym-438089"></a>

## FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::OnNewSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 149 · function

```
void FElectraVideoDecoderH265_Android::FSurfaceRequestCallback::OnNewSurface(ESurfaceType InSurfaceType,jobject InSurface)
```

AST · строки 149–155

```
151 Записывает в SurfaceType значение InSurfaceType
152 Записывает в Surface значение InSurface
153 Вызывает FPlatformMisc::MemoryBarrier()
154 Записывает в bIsSet значение true
```

<a id="sym-438090"></a>

## FElectraVideoDecoderH265_Android::FInitialMaxValues::IsSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 167 · function

```
bool FElectraVideoDecoderH265_Android::FInitialMaxValues::IsSet() const
```

AST · строки 167–170

```
169 Возвращает Width && Height && Profile && Level
```

<a id="sym-438091"></a>

## FElectraVideoDecoderH265_Android::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 188 · prototype

```
bool FElectraVideoDecoderH265_Android::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438120)

<a id="sym-438092"></a>

## FElectraVideoDecoderH265_Android::GetDCRFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 190 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetDCRFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438105)

<a id="sym-438093"></a>

## FElectraVideoDecoderH265_Android::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 191 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438106)

<a id="sym-438094"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 193 · prototype

```
bool FElectraVideoDecoderH265_Android::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438121)

<a id="sym-438095"></a>

## FElectraVideoDecoderH265_Android::InternalHandleDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 194 · prototype

```
bool FElectraVideoDecoderH265_Android::InternalHandleDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438122)

<a id="sym-438096"></a>

## FElectraVideoDecoderH265_Android::InternalFinishDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 195 · prototype

```
bool FElectraVideoDecoderH265_Android::InternalFinishDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438123)

<a id="sym-438097"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 196 · prototype

```
void FElectraVideoDecoderH265_Android::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438125)

<a id="sym-438098"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 197 · prototype

```
bool FElectraVideoDecoderH265_Android::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438124)

<a id="sym-438099"></a>

## FElectraVideoDecoderH265_Android::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 205 · prototype

```
EConvertResult FElectraVideoDecoderH265_Android::ConvertDecoderOutput(const IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo & InInfo)
```

[Разбор связанной реализации](symbols-0439.md#sym-438126)

<a id="sym-438100"></a>

## IElectraVideoDecoderH265_Android::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 244 · function

```
void IElectraVideoDecoderH265_Android::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 244–263

```
246 Если (IElectraVideoDecoderH265_Android_Platform::bDecoderConfigurationsDirty)
248   Вызывает IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations.Empty()
254   Вызывает IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Android::FSupportedConfiguration(0, 1, 0, 153, 60, 4096, 2304, 0))
255   Вызывает IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Android::FSupportedConfiguration(0, 1, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
257   Вызывает IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Android::FSupportedConfiguration(0, 2, 0, 153, 60, 4096, 2304, 0))
258   Вызывает IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Android::FSupportedConfiguration(0, 2, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
260   Записывает в IElectraVideoDecoderH265_Android_Platform::bDecoderConfigurationsDirty значение false
262 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH265_Android_Platform::DecoderConfigurations
```

<a id="sym-438101"></a>

## IElectraVideoDecoderH265_Android::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 265 · function

```
void IElectraVideoDecoderH265_Android::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 265–272

```
267 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
268 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
269 Вызывает OutOptions.Emplace(IElectraDecoderFeature::NeedReplayDataOnDecoderLoss, FVariant(true))
270 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
271 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-438102"></a>

## IElectraVideoDecoderH265_Android::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 274 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Android::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 274–278

```
276 Объявляет — TSharedPtr<FElectraVideoDecoderH265_Android, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH265_Android>(InCodecFormat, InAdditionalOptions);
277 Возвращает New
```

<a id="sym-438103"></a>

## FElectraVideoDecoderH265_Android::FElectraVideoDecoderH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 281 · function

```
FElectraVideoDecoderH265_Android::FElectraVideoDecoderH265_Android(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 281–306

```
282 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
285 Записывает в ResourceInstance значение FElectraDecodersPlatformResources::CreateResourceInstance(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, FElectraDecodersPlatformResources::OptionKeyOutputTexturePoolID().ToString(), 0))
287 Записывает в NativeDecoderID значение ++NextNativeDecoderID
288 Записывает в DecoderCreatedAtResumeCount значение 0
289 Записывает в CurrentResumeCount значение 0
292 Записывает в InitialMaxValues.Width значение (int32) Align(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, TEXT("max_width"), 0), 16)
293 Записывает в InitialMaxValues.Height значение (int32) Align(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, TEXT("max_height"), 0), 16)
294 Объявляет — const FVariant* Var = InitialCreationOptions.Find(TEXT("max_codecprofile"));
295 Если (Var && Var->GetType() == EVariantTypes::String)
297   Объявляет — Electra::FCodecTypeFormat ctf;
298   Записывает в ctf.RFC6381 значение Var->GetValue<FString>()
299   Если (FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(ctf))
301     Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = ctf.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
302     Записывает в InitialMaxValues.Profile значение vid.Profile.Profile
303     Записывает в InitialMaxValues.Level значение vid.Profile.Level
```

<a id="sym-438104"></a>

## FElectraVideoDecoderH265_Android::~FElectraVideoDecoderH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 309 · function

```
FElectraVideoDecoderH265_Android::~FElectraVideoDecoderH265_Android()
```

AST · строки 309–317

```
312 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
314 Вызывает Close()
316 Вызывает FElectraDecodersPlatformResources::ReleaseResourceInstance(ResourceInstance)
```

<a id="sym-438105"></a>

## FElectraVideoDecoderH265_Android::GetDCRFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 320 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetDCRFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 320–338

```
322 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("dcr"));
323 Если (SidebandData.Num())
325   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord;
326   Записывает в NewConfigRecord значение MakeShared<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord, ESPMode::ThreadSafe>()
327   Если (NewConfigRecord->Parse(SidebandData))
329     Возвращает NewConfigRecord
331   Иначе
333     Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
334     Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
337 Возвращает nullptr
```

<a id="sym-438106"></a>

## FElectraVideoDecoderH265_Android::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 340 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 340–365

```
342 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
343 Если (SidebandData.Num())
345   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
346   Вызывает ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
347   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
349     Если (NALUs[i].Type == 33)
351       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe>();
352       Если (ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
354         Возвращает NewSPS
356       Иначе
358         Выходит из ближайшего цикла или switch — break;
362   Вызывает PostError(0, TEXT("Failed to parse codec specific data"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
364 Возвращает nullptr
```

<a id="sym-438107"></a>

## FElectraVideoDecoderH265_Android::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 368 · function

```
void FElectraVideoDecoderH265_Android::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

AST · строки 368–372

```
370 Вызывает GetConfigurationOptions(OutFeatures)
371 Вызывает OutFeatures.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
```

<a id="sym-438108"></a>

## FElectraVideoDecoderH265_Android::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 375 · function

```
IElectraDecoder::FError FElectraVideoDecoderH265_Android::GetError() const
```

AST · строки 375–378

```
377 Возвращает LastError
```

<a id="sym-438109"></a>

## FElectraVideoDecoderH265_Android::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 381 · function

```
void FElectraVideoDecoderH265_Android::Close()
```

AST · строки 381–386

```
383 Вызывает ResetToCleanStart()
385 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438110"></a>

## FElectraVideoDecoderH265_Android::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 389 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Android::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 389–405

```
392 Если (!DecoderInstance.IsValid())
394   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
397 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = GetSPSFromOptions(CSDAndAdditionalOptions);
398 Если (!NewSPS.IsValid())
400   Вызывает UE_LOGF(LogElectraDecoders, Warning, "No CSD provided to IsCompatibleWith(), returning to drain and reset.")
401   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
404 Возвращает DecoderInfo.bIsAdaptive ? IElectraDecoder::ECSDCompatibility::Compatible : IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-438111"></a>

## FElectraVideoDecoderH265_Android::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 407 · function

```
bool FElectraVideoDecoderH265_Android::ResetToCleanStart()
```

AST · строки 407–422

```
409 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::ResetToCleanStart()"))
410 Вызывает InternalDecoderDestroy()
412 Вызывает ConfigRecord.Reset()
413 Вызывает CurrentSPS.Reset()
414 Вызывает CurrentOutput.Reset()
415 Вызывает InDecoderInput.Empty()
416 Записывает в DecodeState значение EDecodeState::Decoding
417 Вызывает DecoderPTSOffset.Reset()
418 Записывает в LastPushedPresentationTime значение -1
419 Записывает в bDidSendEOS значение false
421 Возвращает !LastError.IsSet()
```

<a id="sym-438112"></a>

## FElectraVideoDecoderH265_Android::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 425 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Android::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 425–582

```
428 Если (LastError.IsSet())
430   Возвращает IElectraDecoder::EDecoderError::Error
434 Если (DecodeState == EDecodeState::Draining)
436   Возвращает IElectraDecoder::EDecoderError::EndOfData
440 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
443 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
445   Возвращает IElectraDecoder::EDecoderError::None
449 Если (DecodeState == EDecodeState::CreatingDecoder)
451   Если (!InternalHandleDecoderCreate())
453     Возвращает IElectraDecoder::EDecoderError::Error
455   Иначе
455     Если (DecodeState == EDecodeState::CreatingDecoder)
457       Возвращает IElectraDecoder::EDecoderError::NoBuffer
462 Если (!ConfigRecord.IsValid())
464   Записывает в ConfigRecord значение GetDCRFromOptions(InAdditionalOptions)
465   Если (!ConfigRecord.IsValid())
467     Возвращает IElectraDecoder::EDecoderError::Error
473 Если (DecoderCreatedAtResumeCount != CurrentResumeCount)
475   Записывает в bTriggerReplay значение true
476   Вызывает CurrentOutput.Reset()
477   Вызывает InDecoderInput.Empty()
478   Вызывает DecoderPTSOffset.Reset()
479   Записывает в LastPushedPresentationTime значение -1
480   Записывает в bNewDecoderRequired значение true
484 Если (bNewDecoderRequired)
486   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::DecodeAccessUnit() - require new decoder, destroying..."))
487   Вызывает InternalDecoderDestroy()
489 Если (!DecoderInstance.IsValid())
491   Вызывает InternalDecoderCreate()
492   Возвращает InternalHandleDecoderCreate() ? IElectraDecoder::EDecoderError::NoBuffer : IElectraDecoder::EDecoderError::Error
495 Если (bTriggerReplay)
497   Записывает в bTriggerReplay значение false
498   Возвращает IElectraDecoder::EDecoderError::LostDecoder
502 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
504   Объявляет — int32 InputBufferIndex = DecoderInstance->DequeueInputBuffer(0);
505   Если (InputBufferIndex >= 0)
509     Объявляет — int64 PTSTicks = InInputAccessUnit.PTS.GetTicks();
510     Если (!DecoderPTSOffset.IsSet())
512       Записывает в DecoderPTSOffset значение PlatformElectraDecodersAndroid::CVarElectraDecoderAndroidRebasePTS.GetValueOnAnyThread() ? PTSTicks : 0
513       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::DecodeAccessUnit() - Rebase PTS offset %lld"), (long long int)DecoderPTSOffset.GetValue())
515     Обновляет PTSTicks операцией -= с DecoderPTSOffset.GetValue()
519     Обновляет PTSTicks операцией /= с 10
521     Объявляет — int32 Result = 0;
524     Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
526       Записывает в CurrentSPS значение GetSPSFromOptions(InAdditionalOptions)
527       Если (!CurrentSPS.IsValid())
529         Вызывает PostError(Result, TEXT("Failed to parse video SPS"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
530         Возвращает IElectraDecoder::EDecoderError::Error
533       Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
534       Записывает в Result значение DecoderInstance->QueueInputBuffer(InputBufferIndex, CSD.GetData(), CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize, PTSTicks)
536     Иначе
538       Записывает в Result значение DecoderInstance->QueueInputBuffer(InputBufferIndex, nullptr, 0, InInputAccessUnit.Data, InInputAccessUnit.DataSize, PTSTicks)
540     Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::DecodeAccessUnit() - queue input %lld (%lld), 0x%x"), (long long int)PTSTicks, (long long int)InInputAccessUnit.PTS.GetTicks(), InInputAccessUnit.Flags)
541     Если (Result == 0)
543       Записывает в LastPushedPresentationTime значение PTSTicks
546       Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
547       Записывает в In->AdditionalOptions значение InAdditionalOptions
548       Записывает в In->AccessUnit значение InInputAccessUnit
549       Записывает в In->SPS значение CurrentSPS
550       Записывает в In->DecoderPTS значение PTSTicks
554       Записывает в In->AccessUnit.Data значение nullptr
555       Записывает в In->AccessUnit.DataSize значение 0
556       Вызывает InDecoderInput.Emplace(MoveTemp(In))
557       Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
562       Возвращает IElectraDecoder::EDecoderError::None
564     Иначе
566       Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
567       Возвращает IElectraDecoder::EDecoderError::Error
570   Иначе
570     Если (InputBufferIndex == -1)
573       Возвращает IElectraDecoder::EDecoderError::NoBuffer
575     Иначе
577       Вызывает PostError(InputBufferIndex, TEXT("Failed to get a decoder input buffer"), ERRCODE_INTERNAL_DID_NOT_GET_INPUT_BUFFER)
578       Возвращает IElectraDecoder::EDecoderError::Error
581 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438113"></a>

## FElectraVideoDecoderH265_Android::DecodeAccessUnit::__anon2e726b6e0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 558 · function

```
FElectraVideoDecoderH265_Android::DecodeAccessUnit::__anon2e726b6e0102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — []
559 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-438114"></a>

## FElectraVideoDecoderH265_Android::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 585 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Android::SendEndOfData()
```

AST · строки 585–610

```
587 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::SendEndOfData()"))
589 Если (LastError.IsSet())
591   Возвращает IElectraDecoder::EDecoderError::Error
595 Если (DecodeState == EDecodeState::Draining)
597   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::SendEndOfData() - already sent"))
598   Возвращает IElectraDecoder::EDecoderError::EndOfData
601 Если (DecoderInstance.IsValid())
603   Если (!InternalDecoderDrain())
605     Возвращает IElectraDecoder::EDecoderError::Error
607   Записывает в DecodeState значение EDecodeState::Draining
609 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438115"></a>

## FElectraVideoDecoderH265_Android::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 613 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Android::Flush()
```

AST · строки 613–638

```
615 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::Flush()"))
617 Если (LastError.IsSet())
619   Возвращает IElectraDecoder::EDecoderError::Error
622 Ветка препроцессора — #ifdef DESTROY_DECODER_WHEN_FLUSHING
623   Вызывает ResetToCleanStart()
625   Ветка препроцессора — #else
626     Если (DecoderInstance.IsValid())
628       Вызывает DecoderInstance->Flush()
630     Вызывает CurrentOutput.Reset()
631     Вызывает InDecoderInput.Empty()
632     Вызывает DecoderPTSOffset.Reset()
633     Записывает в LastPushedPresentationTime значение -1
634     Записывает в bDidSendEOS значение false
635     Записывает в DecodeState значение EDecodeState::Decoding
637 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438116"></a>

## FElectraVideoDecoderH265_Android::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 641 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH265_Android::HaveOutput()
```

AST · строки 641–786

```
644 Если (LastError.IsSet())
646   Возвращает IElectraDecoder::EOutputStatus::Error
649 Если (CurrentOutput.IsValid())
651   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() -> Have"))
652   Возвращает IElectraDecoder::EOutputStatus::Available
655 Если (bNewDecoderRequired || !DecoderInstance.IsValid())
657   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() no / need new decoder"))
658   Возвращает IElectraDecoder::EOutputStatus::NeedInput
664 Если (DecodeState == EDecodeState::Draining && !bDidSendEOS)
666   Объявляет — int32 Result = -1;
667   Объявляет — int32 InputBufferIndex = DecoderInstance->DequeueInputBuffer(0);
668   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() Sending EOS"))
669   Если (InputBufferIndex >= 0)
671     Записывает в Result значение DecoderInstance->QueueEOSInputBuffer(InputBufferIndex, LastPushedPresentationTime)
672     Если (Result == 0)
674       Записывает в bDidSendEOS значение true
676     Иначе
678       Вызывает PostError(Result, TEXT("Failed to submit decoder EOS input buffer"), ERRCODE_INTERNAL_FAILED_TO_HANDLE_OUTPUT)
679       Возвращает IElectraDecoder::EOutputStatus::Error
682   Иначе
682     Если (InputBufferIndex == -1)
686     Иначе
688       Вызывает PostError(InputBufferIndex, TEXT("Failed to get a decoder input buffer for EOS"), ERRCODE_INTERNAL_FAILED_TO_HANDLE_OUTPUT)
689       Возвращает IElectraDecoder::EOutputStatus::Error
694 Цикл с условием — while(1)
696   Объявляет — IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo OutputBufferInfo;
697   Объявляет — int32 Result = DecoderInstance->DequeueOutputBuffer(OutputBufferInfo, 0);
698   Если (Result != 0)
700     Вызывает PostError(Result, TEXT("Failed to get decoder output buffer"), ERRCODE_INTERNAL_DID_NOT_GET_OUTPUT_BUFFER)
701     Возвращает IElectraDecoder::EOutputStatus::Error
705   Если (OutputBufferInfo.BufferIndex >= 0)
708     Если (OutputBufferInfo.bIsEOS && OutputBufferInfo.Size == 0)
710       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() got EOS, %d still in?"), InDecoderInput.Num())
712       Записывает в Result значение DecoderInstance->ReleaseOutputBuffer(OutputBufferInfo.BufferIndex, OutputBufferInfo.ValidCount, false, -1)
715       Если (DecodeState == EDecodeState::Draining)
717         Записывает в DecodeState значение EDecodeState::Decoding
718         Записывает в bDidSendEOS значение false
719         Вызывает InDecoderInput.Empty()
722         Записывает в bNewDecoderRequired значение true
723         Возвращает IElectraDecoder::EOutputStatus::EndOfData
726       Иначе
728         Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("  -> UNEXPECTED, continuing!"))
729         Переходит к следующей итерации — continue;
733     Если (OutputBufferInfo.bIsConfig)
735       Записывает в Result значение DecoderInstance->ReleaseOutputBuffer(OutputBufferInfo.BufferIndex, OutputBufferInfo.ValidCount, false, -1)
736       Переходит к следующей итерации — continue;
739     Объявляет — EConvertResult CnvRes = ConvertDecoderOutput(OutputBufferInfo);
740     Если (CnvRes == EConvertResult::Success)
743       Если (OutputBufferInfo.bIsEOS && DecodeState == EDecodeState::Draining)
746         Записывает в DecodeState значение EDecodeState::Decoding
747         Записывает в bDidSendEOS значение false
748         Вызывает InDecoderInput.Empty()
749         Вызывает CurrentOutput.Reset()
750         Записывает в bNewDecoderRequired значение true
751         Возвращает IElectraDecoder::EOutputStatus::EndOfData
753       Возвращает IElectraDecoder::EOutputStatus::Available
755     Иначе
757       Возвращает IElectraDecoder::EOutputStatus::Error
760   Иначе
760     Если (OutputBufferInfo.BufferIndex == IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_TRY_AGAIN_LATER)
762       Если (DecodeState == EDecodeState::Draining)
764         Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() - DRAINING - TRY AGAIN LATER!?!"))
765         Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
767       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::HaveOutput() - TRY AGAIN LATER!?!"))
768       Возвращает IElectraDecoder::EOutputStatus::NeedInput
770     Иначе
770       Если (OutputBufferInfo.BufferIndex == IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_OUTPUT_FORMAT_CHANGED)
774       Иначе
774         Если (OutputBufferInfo.BufferIndex == IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_OUTPUT_BUFFERS_CHANGED)
778         Иначе
780           Вызывает PostError(Result, TEXT("Unhandled output buffer index value"), ERRCODE_INTERNAL_UNEXPECTED_PROBLEM)
781           Возвращает IElectraDecoder::EOutputStatus::Error
784 Вызывает check(!"should never get here!")
785 Возвращает IElectraDecoder::EOutputStatus::Error
```

<a id="sym-438117"></a>

## FElectraVideoDecoderH265_Android::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 789 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Android::GetOutput()
```

AST · строки 789–794

```
791 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
792 Вызывает CurrentOutput.Reset()
793 Возвращает Out
```

<a id="sym-438118"></a>

## FElectraVideoDecoderH265_Android::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 797 · function

```
void FElectraVideoDecoderH265_Android::Suspend()
```

AST · строки 797–800

```
799 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::Suspend()"))
```

<a id="sym-438119"></a>

## FElectraVideoDecoderH265_Android::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 803 · function

```
void FElectraVideoDecoderH265_Android::Resume()
```

AST · строки 803–808

```
805 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::Resume()"))
807 Операция — ++CurrentResumeCount
```

<a id="sym-438120"></a>

## FElectraVideoDecoderH265_Android::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 811 · function

```
bool FElectraVideoDecoderH265_Android::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 811–817

```
813 Записывает в LastError.Code значение Code
814 Записывает в LastError.SdkCode значение ApiReturnValue
815 Записывает в LastError.Message значение MoveTemp(Message)
816 Возвращает false
```

<a id="sym-438121"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 820 · function

```
bool FElectraVideoDecoderH265_Android::InternalDecoderCreate()
```

AST · строки 820–829

```
822 Записывает в bDidSendEOS значение false
823 Записывает в bNewDecoderRequired значение false
825 Вызывает CurrentSurfaceRequest.Reset()
827 Записывает в DecodeState значение EDecodeState::CreatingDecoder
828 Возвращает true
```

<a id="sym-438122"></a>

## FElectraVideoDecoderH265_Android::InternalHandleDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 832 · function

```
bool FElectraVideoDecoderH265_Android::InternalHandleDecoderCreate()
```

AST · строки 832–866

```
834 Если (CurrentSurfaceRequest.IsValid())
837   Если (!CurrentSurfaceRequest->HasCompleted())
840     Возвращает true
842   Выбор ветви — switch(CurrentSurfaceRequest->GetType())
845     Ветка default
847       Возвращает PostError(0, TEXT("Failed to create decoder. Failed to obtain a surface to decode onto."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
849     Ветка FSurfaceRequestCallback::ESurfaceType::NoSurface
851       Возвращает PostError(0, TEXT("Failed to create decoder. Decoding into CPU buffer is not supported."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
853     Ветка FSurfaceRequestCallback::ESurfaceType::Surface
855       Возвращает InternalFinishDecoderCreate()
859 Иначе
862   Записывает в CurrentSurfaceRequest значение MakeShared<FSurfaceRequestCallback, ESPMode::ThreadSafe>()
863   Вызывает ResourceInstance->RequestSurface(CurrentSurfaceRequest)
865 Возвращает true
```

<a id="sym-438123"></a>

## FElectraVideoDecoderH265_Android::InternalFinishDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 868 · function

```
bool FElectraVideoDecoderH265_Android::InternalFinishDecoderCreate()
```

AST · строки 868–938

```
870 Если (CurrentSurfaceRequest.IsValid())
872   Записывает в DecoderInstance значение IElectraH265VideoDecoderAndroidJava::Create()
874   Объявляет — int32 Width = InitialMaxValues.Width ? InitialMaxValues.Width : 640;
875   Объявляет — int32 Height = InitialMaxValues.Height ? InitialMaxValues.Height : 480;
876   Объявляет — int32 ProfileIdc = InitialMaxValues.Profile ? InitialMaxValues.Profile : 100;
877   Объявляет — int32 LevelIdc = InitialMaxValues.Level ? InitialMaxValues.Level : 30;
878   Если (ConfigRecord.IsValid())
880     Если (ensure(!ConfigRecord->GetParsedSequenceParameterSets().IsEmpty()))
882       Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& SPS = ConfigRecord->GetParsedSequenceParameterSets()[0];
883       Если (SPS.GetWidth() > Width || SPS.GetHeight() > Height || SPS.profile_tier_level.general_profile_idc > ProfileIdc || SPS.profile_tier_level.general_level_idc > LevelIdc)
885         Записывает в Width значение SPS.GetWidth()
886         Записывает в Height значение SPS.GetHeight()
887         Записывает в ProfileIdc значение SPS.profile_tier_level.general_profile_idc
888         Записывает в LevelIdc значение SPS.profile_tier_level.general_level_idc
894   Записывает в DecoderCreatedAtResumeCount значение CurrentResumeCount
896   Объявляет — IElectraH265VideoDecoderAndroidJava::FCreateParameters cp;
897   Записывает в cp.CodecData значение ConfigRecord.Get()
898   Записывает в cp.MaxWidth значение Width
899   Записывает в cp.MaxHeight значение Height
900   Записывает в cp.MaxTier значение 1
901   Записывает в cp.MaxProfile значение ProfileIdc
902   Записывает в cp.MaxProfileLevel значение LevelIdc
903   Записывает в cp.MaxFrameRate значение 60
904   Записывает в cp.NativeDecoderID значение NativeDecoderID
905   Записывает в cp.VideoCodecSurface значение CurrentSurfaceRequest->GetSurface()
907   Объявляет — int32 Result = DecoderInstance->CreateDecoder();
908   Если (Result)
910     Возвращает PostError(Result, TEXT("Failed to create decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
912   Записывает в Result значение DecoderInstance->InitializeDecoder(cp)
913   Если (Result)
915     Возвращает PostError(Result, TEXT("Failed to initialize decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
918   Объявляет — const IElectraH265VideoDecoderAndroidJava::FDecoderInformation* DecInf = DecoderInstance->GetDecoderInformation();
919   Если (!DecInf)
921     Возвращает PostError(0, TEXT("Failed to initialize decoder, could not get decoder information"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
923   Записывает в DecoderInfo значение *DecInf
925   Записывает в Result значение DecoderInstance->Start()
926   Если (Result)
928     Возвращает PostError(Result, TEXT("Failed to start decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
930   Записывает в DecodeState значение EDecodeState::Decoding
932   Возвращает true
934 Иначе
936   Возвращает PostError(0, TEXT("Failed to start decoder, surface interface disappeared."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
```

<a id="sym-438124"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 940 · function

```
bool FElectraVideoDecoderH265_Android::InternalDecoderDrain()
```

AST · строки 940–944

```
942 Записывает в bDidSendEOS значение false
943 Возвращает true
```

<a id="sym-438125"></a>

## FElectraVideoDecoderH265_Android::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 947 · function

```
void FElectraVideoDecoderH265_Android::InternalDecoderDestroy()
```

AST · строки 947–958

```
949 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::InternalDecoderDestroy()"))
950 Если (DecoderInstance.IsValid())
952   Вызывает CurrentSurfaceRequest.Reset()
953   Вызывает DecoderInstance->Flush()
954   Вызывает DecoderInstance->Stop()
955   Вызывает DecoderInstance->ReleaseDecoder()
956   Вызывает DecoderInstance.Reset()
```

<a id="sym-438126"></a>

## FElectraVideoDecoderH265_Android::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.cpp, строка 961 · function

```
FElectraVideoDecoderH265_Android::EConvertResult FElectraVideoDecoderH265_Android::ConvertDecoderOutput(const IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo & InInfo)
```

AST · строки 961–1043

```
963 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::ConvertDecoderOutput()"))
964 Если (!InDecoderInput.Num())
966   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
967   Возвращает EConvertResult::Failure
971 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
972 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
974   Если (InDecoderInput[nInDec]->DecoderPTS == InInfo.PresentationTimestamp)
976     Записывает в In значение InDecoderInput[nInDec]
977     Вызывает InDecoderInput.RemoveAt(nInDec)
978     Выходит из ближайшего цикла или switch — break;
981 Если (!In.IsValid())
983   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
984   Возвращает EConvertResult::Failure
986 Если (!In->SPS.IsValid())
988   Вызывает PostError(0, TEXT("There is no SPS associated with the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
989   Возвращает EConvertResult::Failure
993 Если ((In->AccessUnit.Flags & (EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::DoNotOutput)) != EElectraDecoderFlags::None)
995   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::ConvertDecoderOutput() - Discard output %lld (%lld), 0x%x"), (long long int)In->DecoderPTS, (long long int)In->AccessUnit.PTS.GetTicks(), In->AccessUnit.Flags)
996   Если (DecoderInstance.IsValid())
998     Вызывает DecoderInstance->ReleaseOutputBuffer(InInfo.BufferIndex, InInfo.ValidCount, false, -1)
1000   Возвращает EConvertResult::Success
1002 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderH265::ConvertDecoderOutput() - Convert output %lld (%lld), 0x%x"), (long long int)In->DecoderPTS, (long long int)In->AccessUnit.PTS.GetTicks(), In->AccessUnit.Flags)
1004 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH265_Android, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH265_Android>();
1005 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
1006 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
1008 Записывает в NewOutput->Width значение In->SPS->GetWidth()
1009 Записывает в NewOutput->Height значение In->SPS->GetHeight()
1010 Записывает в NewOutput->Pitch значение NewOutput->Width
1011 Записывает в NewOutput->NumBits значение 8 + In->SPS->bit_depth_luma_minus8
1012 Записывает в NewOutput->PixelFormat значение 0
1013 Вызывает In->SPS->GetCrop(NewOutput->Crop.Left, NewOutput->Crop.Right, NewOutput->Crop.Top, NewOutput->Crop.Bottom)
1014 Вызывает In->SPS->GetAspect(NewOutput->AspectW, NewOutput->AspectH)
1015 Если (NewOutput->AspectW == 0 || NewOutput->AspectH == 0)
1017   Записывает в NewOutput->AspectW значение 1
1018   Записывает в NewOutput->AspectH значение 1
1020 Объявляет — ElectraDecodersUtil::FFractionalValue fr(In->SPS->GetTiming());
1021 Если (fr.Denom)
1023   Записывает в NewOutput->FrameRateN значение fr.Num
1024   Записывает в NewOutput->FrameRateD значение fr.Denom
1027 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("android")))
1028 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("hevc")))
1030 Записывает в CurrentOutput значение MoveTemp(NewOutput)
1032 Если (DecoderInstance.IsValid())
1034   Объявляет — int32 Result = DecoderInstance->ReleaseOutputBuffer(InInfo.BufferIndex, InInfo.ValidCount, true, -1);
1035   Если (Result)
1037     Вызывает PostError(Result, TEXT("Failed to release decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1038     Возвращает EConvertResult::Failure
1042 Возвращает EConvertResult::Success
```

<a id="sym-438127"></a>

## IElectraVideoDecoderH265_Android::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.h, строка 12 · function

```
IElectraVideoDecoderH265_Android::FSupportedConfiguration::FSupportedConfiguration(int32 InTier,int32 InProfile,uint32 InProfileCompatibility,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum8x8Macroblocks)
```

AST · строки 12–14

```
13 Инициализирует — : Tier(InTier), Profile(InProfile), ProfileCompatibility(InProfileCompatibility), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num8x8Macroblocks(InNum8x8Macroblocks)
14 Пустое тело функции.
```

<a id="sym-438128"></a>

## IElectraVideoDecoderH265_Android::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.h, строка 25 · prototype

```
void IElectraVideoDecoderH265_Android::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0439.md#sym-438100)

<a id="sym-438129"></a>

## IElectraVideoDecoderH265_Android::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.h, строка 27 · prototype

```
void IElectraVideoDecoderH265_Android::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438101)

<a id="sym-438130"></a>

## IElectraVideoDecoderH265_Android::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.h, строка 28 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Android::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438102)

<a id="sym-438131"></a>

## IElectraVideoDecoderH265_Android::~IElectraVideoDecoderH265_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_Android.h, строка 30 · prototype

```
IElectraVideoDecoderH265_Android::~IElectraVideoDecoderH265_Android()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438132"></a>

## FElectraH265VideoDecoderAndroidJava::FElectraH265VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 35 · prototype

```
FElectraH265VideoDecoderAndroidJava::FElectraH265VideoDecoderAndroidJava()
```

[Разбор связанной реализации](symbols-0439.md#sym-438167)

<a id="sym-438133"></a>

## FElectraH265VideoDecoderAndroidJava::~FElectraH265VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 36 · prototype

```
FElectraH265VideoDecoderAndroidJava::~FElectraH265VideoDecoderAndroidJava()
```

[Разбор связанной реализации](symbols-0439.md#sym-438168)

<a id="sym-438134"></a>

## FElectraH265VideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 38 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::CreateDecoder()
```

[Разбор связанной реализации](symbols-0439.md#sym-438170)

<a id="sym-438135"></a>

## FElectraH265VideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 39 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

[Разбор связанной реализации](symbols-0439.md#sym-438171)

<a id="sym-438136"></a>

## FElectraH265VideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 40 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

[Разбор связанной реализации](symbols-0439.md#sym-438172)

<a id="sym-438137"></a>

## FElectraH265VideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 41 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::ReleaseDecoder()
```

[Разбор связанной реализации](symbols-0439.md#sym-438173)

<a id="sym-438138"></a>

## FElectraH265VideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 42 · prototype

```
const FDecoderInformation * FElectraH265VideoDecoderAndroidJava::GetDecoderInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-438139"></a>

## FElectraH265VideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 43 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::Start()
```

[Разбор связанной реализации](symbols-0439.md#sym-438176)

<a id="sym-438140"></a>

## FElectraH265VideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 44 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::Stop()
```

[Разбор связанной реализации](symbols-0439.md#sym-438177)

<a id="sym-438141"></a>

## FElectraH265VideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 45 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438178)

<a id="sym-438142"></a>

## FElectraH265VideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 46 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::Reset()
```

[Разбор связанной реализации](symbols-0439.md#sym-438179)

<a id="sym-438143"></a>

## FElectraH265VideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 47 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438180)

<a id="sym-438144"></a>

## FElectraH265VideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 48 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438181)

<a id="sym-438145"></a>

## FElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 49 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438182)

<a id="sym-438146"></a>

## FElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 50 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438183)

<a id="sym-438147"></a>

## FElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 51 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

[Разбор связанной реализации](symbols-0439.md#sym-438184)

<a id="sym-438148"></a>

## FElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 52 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438185)

<a id="sym-438149"></a>

## FElectraH265VideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 53 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

[Разбор связанной реализации](symbols-0439.md#sym-438186)

<a id="sym-438150"></a>

## FElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 54 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

[Разбор связанной реализации](symbols-0439.md#sym-438187)

<a id="sym-438151"></a>

## FElectraH265VideoDecoderAndroidJava::GClearException

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 63 · function

```
void FElectraH265VideoDecoderAndroidJava::GClearException(JNIEnv * JEnv=AndroidJavaEnv::GetJavaEnv ())
```

AST · строки 63–70

```
65 Если (JEnv->ExceptionCheck())
67   Вызывает JEnv->ExceptionDescribe()
68   Вызывает JEnv->ExceptionClear()
```

<a id="sym-438152"></a>

## FElectraH265VideoDecoderAndroidJava::GetClassName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 72 · function

```
FName FElectraH265VideoDecoderAndroidJava::GetClassName()
```

Возвращает результат FName с аргументами "com/epicgames/unreal/ElectraDecoderVideoH265". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FName("com/epicgames/unreal/ElectraDecoderVideoH265")
```

<a id="sym-438153"></a>

## FElectraH265VideoDecoderAndroidJava::FindField

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 77 · function

```
jfieldID FElectraH265VideoDecoderAndroidJava::FindField(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InFieldName,const ANSICHAR * InFieldType,bool bIsOptional)
```

AST · строки 77–82

```
79 Объявляет — jfieldID Field = InClass == nullptr ? nullptr : JEnv->GetFieldID(InClass, InFieldName, InFieldType);
80 Вызывает CHECK_JNI_RESULT(Field)
81 Возвращает Field
```

<a id="sym-438154"></a>

## FElectraH265VideoDecoderAndroidJava::FindMethod

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 84 · function

```
jmethodID FElectraH265VideoDecoderAndroidJava::FindMethod(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InMethodName,const ANSICHAR * InMethodSignature,bool bIsOptional)
```

AST · строки 84–89

```
86 Объявляет — jmethodID Method = InClass == nullptr ? nullptr : JEnv->GetMethodID(InClass, InMethodName, InMethodSignature);
87 Вызывает CHECK_JNI_RESULT(Method)
88 Возвращает Method
```

<a id="sym-438155"></a>

## FElectraH265VideoDecoderAndroidJava::MakeJavaByteArray

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 92 · function

```
jbyteArray FElectraH265VideoDecoderAndroidJava::MakeJavaByteArray(const uint8 * InData,int32 InNumBytes)
```

AST · строки 92–98

```
94 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
95 Объявляет — jbyteArray RawBuffer = JEnv->NewByteArray(InNumBytes);
96 Вызывает JEnv->SetByteArrayRegion(RawBuffer, 0, InNumBytes, reinterpret_cast<const jbyte*>(InData))
97 Возвращает RawBuffer
```

<a id="sym-438156"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 101 · prototype

```
ReturnType FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-438157"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 104 · function

```
void FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 104–111

```
106 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
107 Объявляет — va_list Params;
108 Вызывает va_start(Params, Method)
109 Вызывает JEnv->CallVoidMethodV(Object, Method.Method, Params)
110 Вызывает va_end(Params)
```

<a id="sym-438158"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 114 · function

```
bool FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 114–122

```
116 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
117 Объявляет — va_list Params;
118 Вызывает va_start(Params, Method)
119 Объявляет — bool RetVal = JEnv->CallBooleanMethodV(Object, Method.Method, Params);
120 Вызывает va_end(Params)
121 Возвращает RetVal
```

<a id="sym-438159"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 125 · function

```
int FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 125–133

```
127 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
128 Объявляет — va_list Params;
129 Вызывает va_start(Params, Method)
130 Объявляет — int RetVal = JEnv->CallIntMethodV(Object, Method.Method, Params);
131 Вызывает va_end(Params)
132 Возвращает RetVal
```

<a id="sym-438160"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 136 · function

```
jobject FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 136–146

```
138 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
139 Объявляет — va_list Params;
140 Вызывает va_start(Params, Method)
141 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
142 Вызывает va_end(Params)
143 Объявляет — jobject RetVal = JEnv->NewGlobalRef(val);
144 Вызывает JEnv->DeleteLocalRef(val)
145 Возвращает RetVal
```

<a id="sym-438161"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 149 · function

```
jobjectArray FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 149–159

```
151 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
152 Объявляет — va_list Params;
153 Вызывает va_start(Params, Method)
154 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
155 Вызывает va_end(Params)
156 Объявляет — jobjectArray RetVal = (jobjectArray)JEnv->NewGlobalRef(val);
157 Вызывает JEnv->DeleteLocalRef(val)
158 Возвращает RetVal
```

<a id="sym-438162"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 162 · function

```
int64 FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 162–170

```
164 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
165 Объявляет — va_list Params;
166 Вызывает va_start(Params, Method)
167 Объявляет — int64 RetVal = JEnv->CallLongMethodV(Object, Method.Method, Params);
168 Вызывает va_end(Params)
169 Возвращает RetVal
```

<a id="sym-438163"></a>

## FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 173 · function

```
FString FElectraH265VideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 173–183

```
175 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
176 Объявляет — va_list Params;
177 Вызывает va_start(Params, Method)
178 Объявляет — jstring RetVal = static_cast<jstring>( JEnv->CallObjectMethodV(Object, Method.Method, Params));
180 Вызывает va_end(Params)
181 Объявляет — auto Result = FJavaHelper::FStringFromLocalRef(JEnv, RetVal);
182 Возвращает Result
```

<a id="sym-438164"></a>

## FElectraH265VideoDecoderAndroidJava::SetupDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 185 · prototype

```
void FElectraH265VideoDecoderAndroidJava::SetupDecoderInformation()
```

[Разбор связанной реализации](symbols-0439.md#sym-438169)

<a id="sym-438165"></a>

## FElectraH265VideoDecoderAndroidJava::release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 187 · prototype

```
int32 FElectraH265VideoDecoderAndroidJava::release()
```

[Разбор связанной реализации](symbols-0439.md#sym-438174)

<a id="sym-438166"></a>

## IElectraH265VideoDecoderAndroidJava::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 266 · function

```
TSharedPtr<IElectraH265VideoDecoderAndroidJava,ESPMode::ThreadSafe> IElectraH265VideoDecoderAndroidJava::Create()
```

AST · строки 266–269

```
268 Возвращает MakeShared<FElectraH265VideoDecoderAndroidJava>()
```

<a id="sym-438167"></a>

## FElectraH265VideoDecoderAndroidJava::FElectraH265VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 276 · function

```
FElectraH265VideoDecoderAndroidJava::FElectraH265VideoDecoderAndroidJava()
```

AST · строки 276–350

```
277 Инициализирует — : FJavaClassObject(GetClassName(), "()V") , CreateDecoderFN(GetClassMethod("CreateDecoder", "()I")) , ReleaseDecoderFN(GetClassMethod("ReleaseDecoder", "()I")) , ConfigureDecoderFN(GetClassMethod("ConfigureDecoder", "(Lcom/epicgames/unreal/ElectraDecoderVideoH265$FCreateParameters;)I")) , SetOutputSurfaceFN(GetClassMethod("SetOutputSurface", "(Landroid/view/Surface;)I")) , ReleaseFN(GetClassMethod("release", "()I")) , StartFN(GetClassMethod("Start", "()I")) , StopFN(GetClassMethod("Stop", "()I")) , FlushFN(GetClassMethod("Flush", "()I")) , ResetFN(GetClassMethod("Reset", "()I")) , DequeueInputBufferFN(GetClassMethod("DequeueInputBuffer", "(I)I")) , QueueInputBufferFN(GetClassMethod("QueueInputBuffer", "(IJ[B)I")) , QueueCSDInputBufferFN(GetClassMethod("QueueCSDInputBuffer", "(IJ[B)I")) , QueueEOSInputBufferFN(GetClassMethod("QueueEOSInputBuffer", "(IJ)I")) , GetDecoderInformationFN(GetClassMethod("GetDecoderInformation", "()Lcom/epicgames/unreal/ElectraDecoderVideoH265$FDecoderInformation;")) , GetOutputFormatInfoFN(GetClassMethod("GetOutputFormatInfo", "(I)Lcom/epicgames/unreal/ElectraDecoderVideoH265$FOutputFormatInfo;")) , DequeueOutputBufferFN(GetClassMethod("DequeueOutputBuffer", "(I)Lcom/epicgames/unreal/ElectraDecoderVideoH265$FOutputBufferInfo;")) , GetOutputBufferFN(GetClassMethod("GetOutputBuffer", "(I)[B")) , ReleaseOutputBufferFN(GetClassMethod("ReleaseOutputBuffer", "(IZJ)I"))
297 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
300 Объявляет — jclass localCreateParametersClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoH265$FCreateParameters");
301 Записывает в FCreateParametersClass значение (jclass)JEnv->NewGlobalRef(localCreateParametersClass)
302 Вызывает JEnv->DeleteLocalRef(localCreateParametersClass)
303 Записывает в FCreateParametersCTOR значение FindMethod(JEnv, FCreateParametersClass, "<init>", "()V", false)
304 Записывает в FCreateParameters_MaxWidth значение FindField(JEnv, FCreateParametersClass, "MaxWidth", "I", false)
305 Записывает в FCreateParameters_MaxHeight значение FindField(JEnv, FCreateParametersClass, "MaxHeight", "I", false)
306 Записывает в FCreateParameters_MaxFPS значение FindField(JEnv, FCreateParametersClass, "MaxFPS", "I", false)
307 Записывает в FCreateParameters_Width значение FindField(JEnv, FCreateParametersClass, "Width", "I", false)
308 Записывает в FCreateParameters_Height значение FindField(JEnv, FCreateParametersClass, "Height", "I", false)
309 Записывает в FCreateParameters_bNeedSecure значение FindField(JEnv, FCreateParametersClass, "bNeedSecure", "Z", false)
310 Записывает в FCreateParameters_bNeedTunneling значение FindField(JEnv, FCreateParametersClass, "bNeedTunneling", "Z", false)
311 Записывает в FCreateParameters_CSD0 значение FindField(JEnv, FCreateParametersClass, "CSD0", "[B", false)
312 Записывает в FCreateParameters_NativeDecoderID значение FindField(JEnv, FCreateParametersClass, "NativeDecoderID", "I", false)
313 Записывает в FCreateParameters_VideoCodecSurface значение FindField(JEnv, FCreateParametersClass, "VideoCodecSurface", "Landroid/view/Surface;", false)
314 Записывает в FCreateParameters_bSurfaceIsView значение FindField(JEnv, FCreateParametersClass, "bSurfaceIsView", "Z", false)
317 Объявляет — jclass localDecoderInformationClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoH265$FDecoderInformation");
318 Записывает в FDecoderInformationClass значение (jclass)JEnv->NewGlobalRef(localDecoderInformationClass)
319 Вызывает JEnv->DeleteLocalRef(localDecoderInformationClass)
320 Записывает в FDecoderInformation_bIsAdaptive значение FindField(JEnv, FDecoderInformationClass, "bIsAdaptive", "Z", false)
321 Записывает в FDecoderInformation_ApiLevel значение FindField(JEnv, FDecoderInformationClass, "ApiLevel", "I", false)
322 Записывает в FDecoderInformation_bCanUse_SetOutputSurface значение FindField(JEnv, FDecoderInformationClass, "bCanUse_SetOutputSurface", "Z", false)
325 Объявляет — jclass localOutputFormatInfoClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoH265$FOutputFormatInfo");
326 Записывает в FOutputFormatInfoClass значение (jclass)JEnv->NewGlobalRef(localOutputFormatInfoClass)
327 Вызывает JEnv->DeleteLocalRef(localOutputFormatInfoClass)
328 Записывает в FOutputFormatInfo_Width значение FindField(JEnv, FOutputFormatInfoClass, "Width", "I", false)
329 Записывает в FOutputFormatInfo_Height значение FindField(JEnv, FOutputFormatInfoClass, "Height", "I", false)
330 Записывает в FOutputFormatInfo_CropTop значение FindField(JEnv, FOutputFormatInfoClass, "CropTop", "I", false)
331 Записывает в FOutputFormatInfo_CropBottom значение FindField(JEnv, FOutputFormatInfoClass, "CropBottom", "I", false)
332 Записывает в FOutputFormatInfo_CropLeft значение FindField(JEnv, FOutputFormatInfoClass, "CropLeft", "I", false)
333 Записывает в FOutputFormatInfo_CropRight значение FindField(JEnv, FOutputFormatInfoClass, "CropRight", "I", false)
334 Записывает в FOutputFormatInfo_Stride значение FindField(JEnv, FOutputFormatInfoClass, "Stride", "I", false)
335 Записывает в FOutputFormatInfo_SliceHeight значение FindField(JEnv, FOutputFormatInfoClass, "SliceHeight", "I", false)
336 Записывает в FOutputFormatInfo_ColorFormat значение FindField(JEnv, FOutputFormatInfoClass, "ColorFormat", "I", false)
339 Объявляет — jclass localOutputBufferInfoClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoH265$FOutputBufferInfo");
340 Записывает в FOutputBufferInfoClass значение (jclass)JEnv->NewGlobalRef(localOutputBufferInfoClass)
341 Вызывает JEnv->DeleteLocalRef(localOutputBufferInfoClass)
342 Записывает в FOutputBufferInfo_BufferIndex значение FindField(JEnv, FOutputBufferInfoClass, "BufferIndex", "I", false)
343 Записывает в FOutputBufferInfo_PresentationTimestamp значение FindField(JEnv, FOutputBufferInfoClass, "PresentationTimestamp", "J", false)
344 Записывает в FOutputBufferInfo_Size значение FindField(JEnv, FOutputBufferInfoClass, "Size", "I", false)
345 Записывает в FOutputBufferInfo_bIsEOS значение FindField(JEnv, FOutputBufferInfoClass, "bIsEOS", "Z", false)
346 Записывает в FOutputBufferInfo_bIsConfig значение FindField(JEnv, FOutputBufferInfoClass, "bIsConfig", "Z", false)
349 Вызывает SetupDecoderInformation()
```

<a id="sym-438168"></a>

## FElectraH265VideoDecoderAndroidJava::~FElectraH265VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 357 · function

```
FElectraH265VideoDecoderAndroidJava::~FElectraH265VideoDecoderAndroidJava()
```

AST · строки 357–369

```
359 Объявляет — FScopeLock lock(&Lock);
360 Вызывает release()
362 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
363 Вызывает JEnv->DeleteGlobalRef(FCreateParametersClass)
364 Вызывает JEnv->DeleteGlobalRef(FDecoderInformationClass)
365 Вызывает JEnv->DeleteGlobalRef(FOutputBufferInfoClass)
366 Вызывает JEnv->DeleteGlobalRef(FOutputFormatInfoClass)
368 Вызывает CurrentDecoderInformation.Reset()
```

<a id="sym-438169"></a>

## FElectraH265VideoDecoderAndroidJava::SetupDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 376 · function

```
void FElectraH265VideoDecoderAndroidJava::SetupDecoderInformation()
```

AST · строки 376–392

```
379 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
380 Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetDecoderInformationFN.Method);
381 Вызывает GClearException(JEnv)
383 Вызывает check(OutputInfo != nullptr)
384 Если (OutputInfo != nullptr)
386   Записывает в CurrentDecoderInformation значение MakeUnique<FDecoderInformation>()
387   Записывает в CurrentDecoderInformation->ApiLevel значение JEnv->GetIntField(OutputInfo, FDecoderInformation_ApiLevel)
388   Записывает в CurrentDecoderInformation->bIsAdaptive значение JEnv->GetBooleanField(OutputInfo, FDecoderInformation_bIsAdaptive)
389   Записывает в CurrentDecoderInformation->bCanUse_SetOutputSurface значение JEnv->GetBooleanField(OutputInfo, FDecoderInformation_bCanUse_SetOutputSurface)
390   Вызывает JEnv->DeleteLocalRef(OutputInfo)
```

<a id="sym-438170"></a>

## FElectraH265VideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 401 · function

```
int32 FElectraH265VideoDecoderAndroidJava::CreateDecoder()
```

AST · строки 401–423

```
403 Объявляет — FScopeLock lock(&Lock);
404 Объявляет — int32 result = -1;
406 Вызывает check(!bHaveDecoder)
408 Вызывает CurrentDecoderInformation.Reset()
411 Записывает в result значение CallMethodNoVerify<int>(CreateDecoderFN)
412 Вызывает GClearException()
413 Если (result != 0)
415   Возвращает 1
419 Вызывает SetupDecoderInformation()
421 Записывает в bHaveDecoder значение true
422 Возвращает 0
```

<a id="sym-438171"></a>

## FElectraH265VideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 433 · function

```
int32 FElectraH265VideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

AST · строки 433–488

```
435 Объявляет — FScopeLock lock(&Lock);
436 Если (bHaveDecoder)
438   Объявляет — int32 result = -1;
441   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
442   Объявляет — jobject CreateParams = JEnv->NewObject(FCreateParametersClass, FCreateParametersCTOR);
443   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxWidth, InCreateParams.MaxWidth)
444   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxHeight, InCreateParams.MaxHeight)
445   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxFPS, InCreateParams.MaxFrameRate)
448   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_NativeDecoderID, InCreateParams.NativeDecoderID)
450   Если (InCreateParams.CodecData && !InCreateParams.CodecData->GetParsedSequenceParameterSets().IsEmpty())
452     Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_Width, InCreateParams.CodecData->GetParsedSequenceParameterSets()[0].GetWidth())
453     Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_Height, InCreateParams.CodecData->GetParsedSequenceParameterSets()[0].GetHeight())
454     Объявляет — jbyteArray CSD0 = MakeJavaByteArray(InCreateParams.CodecData->GetCodecSpecificData().GetData(), InCreateParams.CodecData->GetCodecSpecificData().Num());
455     Вызывает JEnv->SetObjectField(CreateParams, FCreateParameters_CSD0, CSD0)
456     Вызывает JEnv->DeleteLocalRef(CSD0)
460   Объявляет — jobject GlobalSurfaceRef = InCreateParams.VideoCodecSurface;
461   Если (GlobalSurfaceRef)
463     Вызывает JEnv->SetObjectField(CreateParams, FCreateParameters_VideoCodecSurface, GlobalSurfaceRef)
465   Вызывает JEnv->SetBooleanField(CreateParams, FCreateParameters_bSurfaceIsView, InCreateParams.bSurfaceIsView)
468   Записывает в result значение CallMethodNoVerify<int>(ConfigureDecoderFN, CreateParams)
469   Вызывает JEnv->DeleteLocalRef(CreateParams)
471   Если (GlobalSurfaceRef)
473     Вызывает JEnv->DeleteGlobalRef(GlobalSurfaceRef)
476   Вызывает GClearException(JEnv)
477   Если (result != 0)
479     Возвращает 1
482   Возвращает 0
484 Иначе
486   Возвращает 1
```

<a id="sym-438172"></a>

## FElectraH265VideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 499 · function

```
int32 FElectraH265VideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

AST · строки 499–517

```
501 Объявляет — FScopeLock lock(&Lock);
502 Если (bHaveDecoder)
504   Объявляет — int32 result = -1;
505   Записывает в result значение CallMethodNoVerify<int>(SetOutputSurfaceFN, InNewOutputSurface)
506   Вызывает GClearException()
507   Если (result != 0)
509     Возвращает 1
511   Возвращает 0
513 Иначе
515   Возвращает 1
```

<a id="sym-438173"></a>

## FElectraH265VideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 526 · function

```
int32 FElectraH265VideoDecoderAndroidJava::ReleaseDecoder()
```

AST · строки 526–537

```
528 Объявляет — FScopeLock lock(&Lock);
529 Если (bHaveDecoder)
531   Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseDecoderFN);
532   Вызывает GClearException()
533   Записывает в bHaveDecoder значение false
534   Возвращает result ? 1 : 0
536 Возвращает 1
```

<a id="sym-438174"></a>

## FElectraH265VideoDecoderAndroidJava::release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 546 · function

```
int32 FElectraH265VideoDecoderAndroidJava::release()
```

AST · строки 546–553

```
548 Вызывает Stop()
550 Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseFN);
551 Вызывает GClearException()
552 Возвращает result ? 1 : 0
```

<a id="sym-438175"></a>

## FElectraH265VideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 562 · function

```
const IElectraH265VideoDecoderAndroidJava::FDecoderInformation * FElectraH265VideoDecoderAndroidJava::GetDecoderInformation()
```

Возвращает результат CurrentDecoderInformation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает CurrentDecoderInformation.Get()
```

<a id="sym-438176"></a>

## FElectraH265VideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 574 · function

```
int32 FElectraH265VideoDecoderAndroidJava::Start()
```

AST · строки 574–589

```
576 Объявляет — FScopeLock lock(&Lock);
577 Если (bHaveDecoder && !bIsStarted)
579   Объявляет — int32 result = CallMethodNoVerify<int>(StartFN);
580   Вызывает GClearException()
581   Если (result)
583     Возвращает result
585   Записывает в bIsStarted значение true
586   Возвращает 0
588 Возвращает 1
```

<a id="sym-438177"></a>

## FElectraH265VideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 598 · function

```
int32 FElectraH265VideoDecoderAndroidJava::Stop()
```

AST · строки 598–613

```
600 Объявляет — FScopeLock lock(&Lock);
601 Если (bHaveDecoder && bIsStarted)
603   Объявляет — int32 result = CallMethodNoVerify<int>(StopFN);
604   Вызывает GClearException()
605   Если (result)
607     Возвращает result
609   Записывает в bIsStarted значение false
610   Возвращает 0
612 Возвращает 1
```

<a id="sym-438178"></a>

## FElectraH265VideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 622 · function

```
int32 FElectraH265VideoDecoderAndroidJava::Flush()
```

AST · строки 622–638

```
624 Объявляет — FScopeLock lock(&Lock);
628 Вызывает FPlatformAtomics::InterlockedIncrement(&CurrentValidCount)
631 Если (bHaveDecoder && bIsStarted)
633   Объявляет — int32 result = CallMethodNoVerify<int>(FlushFN);
634   Вызывает GClearException()
635   Возвращает result
637 Возвращает 1
```

<a id="sym-438179"></a>

## FElectraH265VideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 647 · function

```
int32 FElectraH265VideoDecoderAndroidJava::Reset()
```

AST · строки 647–658

```
649 Объявляет — FScopeLock lock(&Lock);
651 Если (bHaveDecoder && !bIsStarted)
653   Объявляет — int32 result = CallMethodNoVerify<int>(ResetFN);
654   Вызывает GClearException()
655   Возвращает result ? 1 : 0
657 Возвращает 1
```

<a id="sym-438180"></a>

## FElectraH265VideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 669 · function

```
int32 FElectraH265VideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

AST · строки 669–679

```
671 Объявляет — FScopeLock lock(&Lock);
672 Если (bHaveDecoder)
674   Объявляет — int32 result = CallMethodNoVerify<int>(DequeueInputBufferFN, InTimeoutUsec);
675   Вызывает GClearException()
676   Возвращает result
678 Возвращает -1
```

<a id="sym-438181"></a>

## FElectraH265VideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 695 · function

```
int32 FElectraH265VideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

AST · строки 695–722

```
697 Объявляет — FScopeLock lock(&Lock);
698 Если (bHaveDecoder)
700   Объявляет — int32 result;
701   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
702   Если (InPrefixData && InPrefixSize)
704     Объявляет — uint8* Temp = (uint8*)FMemory::Malloc(InPrefixSize + InAccessUnitSize);
705     Вызывает FMemory::Memcpy(Temp, InPrefixData, InPrefixSize)
706     Вызывает FMemory::Memcpy(Temp+InPrefixSize, InAccessUnitData, InAccessUnitSize)
707     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)Temp, InPrefixSize + InAccessUnitSize);
708     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
709     Вызывает JEnv->DeleteLocalRef(InData)
710     Вызывает FMemory::Free(Temp)
712   Иначе
714     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InAccessUnitData, InAccessUnitSize);
715     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
716     Вызывает JEnv->DeleteLocalRef(InData)
718   Вызывает GClearException(JEnv)
719   Возвращает result ? 1 : 0
721 Возвращает 1
```

<a id="sym-438182"></a>

## FElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 736 · function

```
int32 FElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

AST · строки 736–749

```
738 Объявляет — FScopeLock lock(&Lock);
739 Если (bHaveDecoder)
741   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
742   Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InCSDData, InCSDSize);
743   Объявляет — int32 result = CallMethodNoVerify<int>(QueueCSDInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData);
744   Вызывает JEnv->DeleteLocalRef(InData)
745   Вызывает GClearException(JEnv)
746   Возвращает result ? 1 : 0
748 Возвращает 1
```

<a id="sym-438183"></a>

## FElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 761 · function

```
int32 FElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

AST · строки 761–771

```
763 Объявляет — FScopeLock lock(&Lock);
764 Если (bHaveDecoder)
766   Объявляет — int32 result = CallMethodNoVerify<int>(QueueEOSInputBufferFN, InBufferIndex, (jlong)InTimestampUSec);
767   Вызывает GClearException()
768   Возвращает result ? 1 : 0
770 Возвращает 1
```

<a id="sym-438184"></a>

## FElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 783 · function

```
int32 FElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

AST · строки 783–808

```
785 Объявляет — FScopeLock lock(&Lock);
786 Если (bHaveDecoder)
788   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
789   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetOutputFormatInfoFN.Method, InOutputBufferIndex);
790   Вызывает GClearException(JEnv)
792   Если (OutputInfo != nullptr)
794     Записывает в OutFormatInfo.Width значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Width)
795     Записывает в OutFormatInfo.Height значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Height)
796     Записывает в OutFormatInfo.CropTop значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropTop)
797     Записывает в OutFormatInfo.CropBottom значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropBottom)
798     Записывает в OutFormatInfo.CropLeft значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropLeft)
799     Записывает в OutFormatInfo.CropRight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropRight)
800     Записывает в OutFormatInfo.Stride значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Stride)
801     Записывает в OutFormatInfo.SliceHeight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_SliceHeight)
802     Записывает в OutFormatInfo.ColorFormat значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_ColorFormat)
803     Вызывает JEnv->DeleteLocalRef(OutputInfo)
804     Возвращает 0
807 Возвращает 1
```

<a id="sym-438185"></a>

## FElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 819 · function

```
int32 FElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

AST · строки 819–841

```
821 Объявляет — FScopeLock lock(&Lock);
822 Если (bHaveDecoder)
824   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
825   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, DequeueOutputBufferFN.Method, InTimeoutUsec);
826   Вызывает GClearException(JEnv)
828   Если (OutputInfo != nullptr)
830     Записывает в OutBufferInfo.ValidCount значение CurrentValidCount
831     Записывает в OutBufferInfo.BufferIndex значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_BufferIndex)
832     Записывает в OutBufferInfo.PresentationTimestamp значение JEnv->GetLongField(OutputInfo, FOutputBufferInfo_PresentationTimestamp)
833     Записывает в OutBufferInfo.Size значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_Size)
834     Записывает в OutBufferInfo.bIsEOS значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsEOS)
835     Записывает в OutBufferInfo.bIsConfig значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsConfig)
836     Вызывает JEnv->DeleteLocalRef(OutputInfo)
837     Возвращает 0
840 Возвращает 1
```

<a id="sym-438186"></a>

## FElectraH265VideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 854 · function

```
int32 FElectraH265VideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

AST с фрагментами · строки 854–889

```
856 Объявляет — FScopeLock lock(&Lock);
857 Если (bHaveDecoder)
859   Если (InOutBufferInfo.ValidCount == CurrentValidCount)
861     Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
862     Объявляет — jbyteArray RawDecoderArray = (jbyteArray)JEnv->CallObjectMethod(Object, GetOutputBufferFN.Method, InOutBufferInfo.BufferIndex);
863     Вызывает GClearException(JEnv)
865     Если (RawDecoderArray != nullptr && OutBufferDataPtr != nullptr)
867       Объявляет — jbyte* RawDataPtr = JEnv->GetByteArrayElements(RawDecoderArray, 0);
868       Объявляет — int32 RawBufferSize = JEnv->GetArrayLength(RawDecoderArray);
870       Вызывает check(RawBufferSize == InOutBufferInfo.Size)
871       Вызывает check(RawBufferSize <= OutBufferDataSize)
872       Если (RawDataPtr != nullptr)
874         Вызывает FMemory::Memcpy(OutBufferDataPtr, RawDataPtr, RawBufferSize <= OutBufferDataSize ? RawBufferSize : OutBufferDataSize)
875         Вызывает JEnv->ReleaseByteArrayElements(RawDecoderArray, RawDataPtr, JNI_ABORT)
878       Вызывает JEnv->DeleteLocalRef(RawDecoderArray)
880     Возвращает 0
882   Иначе
885     Возвращает 1
888 Возвращает 1
```

<a id="sym-438187"></a>

## FElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.cpp, строка 903 · function

```
int32 FElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

AST · строки 903–925

```
905 Объявляет — FScopeLock lock(&Lock);
906 Если (bHaveDecoder)
909   Если (ValidCount == CurrentValidCount)
912     Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseOutputBufferFN, BufferIndex, bRender, releaseAt);
913     Вызывает GClearException()
914     Возвращает result ? 1 : 0
916   Иначе
920     Возвращает 0
923 Возвращает 1
```

<a id="sym-438188"></a>

## IElectraH265VideoDecoderAndroidJava::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 19 · prototype

```
TSharedPtr<IElectraH265VideoDecoderAndroidJava,ESPMode::ThreadSafe> IElectraH265VideoDecoderAndroidJava::Create()
```

[Разбор связанной реализации](symbols-0439.md#sym-438166)

<a id="sym-438189"></a>

## IElectraH265VideoDecoderAndroidJava::~IElectraH265VideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 21 · prototype

```
IElectraH265VideoDecoderAndroidJava::~IElectraH265VideoDecoderAndroidJava()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438190"></a>

## IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 47 · function

```
IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Clear()
```

<a id="sym-438191"></a>

## IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 52 · function

```
void IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::Clear()
```

AST · строки 52–63

```
54 Записывает в Width значение 0
55 Записывает в Height значение 0
56 Записывает в CropTop значение 0
57 Записывает в CropBottom значение 0
58 Записывает в CropLeft значение 0
59 Записывает в CropRight значение 0
60 Записывает в Stride значение 0
61 Записывает в SliceHeight значение 0
62 Записывает в ColorFormat значение 0
```

<a id="sym-438192"></a>

## IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::IsValid

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 65 · function

```
bool IElectraH265VideoDecoderAndroidJava::FOutputFormatInfo::IsValid() const
```

AST · строки 65–68

```
67 Возвращает Width != 0 && Height != 0
```

<a id="sym-438193"></a>

## IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 90 · function

```
IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Clear()
```

<a id="sym-438194"></a>

## IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 95 · function

```
void IElectraH265VideoDecoderAndroidJava::FOutputBufferInfo::Clear()
```

AST · строки 95–103

```
97 Записывает в PresentationTimestamp значение -1
98 Записывает в BufferIndex значение -1
99 Записывает в Size значение 0
100 Записывает в ValidCount значение -1
101 Записывает в bIsEOS значение false
102 Записывает в bIsConfig значение false
```

<a id="sym-438195"></a>

## IElectraH265VideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 119 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::CreateDecoder()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438196"></a>

## IElectraH265VideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 128 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438197"></a>

## IElectraH265VideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 137 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438198"></a>

## IElectraH265VideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 144 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::ReleaseDecoder()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438199"></a>

## IElectraH265VideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 151 · prototype

```
const FDecoderInformation * IElectraH265VideoDecoderAndroidJava::GetDecoderInformation()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438200"></a>

## IElectraH265VideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 158 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::Start()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438201"></a>

## IElectraH265VideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 165 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::Stop()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438202"></a>

## IElectraH265VideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 172 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::Flush()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438203"></a>

## IElectraH265VideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 179 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::Reset()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438204"></a>

## IElectraH265VideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 188 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438205"></a>

## IElectraH265VideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 202 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438206"></a>

## IElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 214 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438207"></a>

## IElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 224 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438208"></a>

## IElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 234 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438209"></a>

## IElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 243 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438210"></a>

## IElectraH265VideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 254 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438211"></a>

## IElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/h265/VideoDecoderH265_JavaWrapper_Android.h, строка 261 · prototype

```
int32 IElectraH265VideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438212"></a>

## FVPxVideoDecoderFactoryAndroid::~FVPxVideoDecoderFactoryAndroid

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 12 · function

```
FVPxVideoDecoderFactoryAndroid::~FVPxVideoDecoderFactoryAndroid()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-438213"></a>

## FVPxVideoDecoderFactoryAndroid::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 15 · function

```
void FVPxVideoDecoderFactoryAndroid::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderVPx_Android::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает IElectraVideoDecoderVPx_Android::GetConfigurationOptions(OutOptions)
```

<a id="sym-438214"></a>

## FVPxVideoDecoderFactoryAndroid::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 20 · function

```
int32 FVPxVideoDecoderFactoryAndroid::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 20–31

```
22 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
24   Возвращает 0
26 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('v','p','0','8') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('v','p','0','9'))
28   Возвращает 0
30 Возвращает 1
```

<a id="sym-438215"></a>

## FVPxVideoDecoderFactoryAndroid::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 33 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FVPxVideoDecoderFactoryAndroid::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 33–36

```
35 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderVPx_Android::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-438216"></a>

## FVPxVideoDecoderFactoryAndroid::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 38 · function

```
const IProviderInformation & FVPxVideoDecoderFactoryAndroid::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 38–39

```
39 Возвращает *this
```

<a id="sym-438217"></a>

## FVPxVideoDecoderFactoryAndroid::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 40 · function

```
FString FVPxVideoDecoderFactoryAndroid::GetName() const
```

AST · строки 40–41

```
41 Возвращает FString(TEXT("Android"))
```

<a id="sym-438218"></a>

## FVPxVideoDecoderFactoryAndroid::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 42 · function

```
FString FVPxVideoDecoderFactoryAndroid::GetVersion() const
```

AST · строки 42–43

```
43 Возвращает (FString())
```

<a id="sym-438219"></a>

## FVPxVideoDecoderFactoryAndroid::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 44 · function

```
FString FVPxVideoDecoderFactoryAndroid::GetImplementation() const
```

AST · строки 44–45

```
45 Возвращает (FString())
```

<a id="sym-438220"></a>

## FVPxVideoDecoderFactoryAndroid::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 46 · function

```
FString FVPxVideoDecoderFactoryAndroid::GetVendor() const
```

AST · строки 46–47

```
47 Возвращает (FString())
```

<a id="sym-438221"></a>

## FVPxVideoDecoderAndroid::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.cpp, строка 51 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FVPxVideoDecoderAndroid::CreateFactory()
```

AST · строки 51–54

```
53 Возвращает MakeShared<FVPxVideoDecoderFactoryAndroid, ESPMode::ThreadSafe>()
```

<a id="sym-438222"></a>

## FVPxVideoDecoderAndroid::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VPx_VideoDecoder_Android.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FVPxVideoDecoderAndroid::CreateFactory()
```

[Разбор связанной реализации](symbols-0439.md#sym-438221)

<a id="sym-438223"></a>

## FElectraVideoDecoderOutputVPx_Android::~FElectraVideoDecoderOutputVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 48 · function

```
FElectraVideoDecoderOutputVPx_Android::~FElectraVideoDecoderOutputVPx_Android()
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-438224"></a>

## FElectraVideoDecoderOutputVPx_Android::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 51 · function

```
FTimespan FElectraVideoDecoderOutputVPx_Android::GetPTS() const
```

AST · строки 51–52

```
52 Возвращает PTS
```

<a id="sym-438225"></a>

## FElectraVideoDecoderOutputVPx_Android::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 53 · function

```
uint64 FElectraVideoDecoderOutputVPx_Android::GetUserValue() const
```

AST · строки 53–54

```
54 Возвращает UserValue
```

<a id="sym-438226"></a>

## FElectraVideoDecoderOutputVPx_Android::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 56 · function

```
EOutputType FElectraVideoDecoderOutputVPx_Android::GetOutputType() const
```

AST · строки 56–57

```
57 Возвращает EOutputType::Output
```

<a id="sym-438227"></a>

## FElectraVideoDecoderOutputVPx_Android::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 58 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetWidth() const
```

AST · строки 58–59

```
59 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-438228"></a>

## FElectraVideoDecoderOutputVPx_Android::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 60 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetHeight() const
```

AST · строки 60–61

```
61 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-438229"></a>

## FElectraVideoDecoderOutputVPx_Android::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 62 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetDecodedWidth() const
```

AST · строки 62–63

```
63 Возвращает Width
```

<a id="sym-438230"></a>

## FElectraVideoDecoderOutputVPx_Android::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 64 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetDecodedHeight() const
```

AST · строки 64–65

```
65 Возвращает Height
```

<a id="sym-438231"></a>

## FElectraVideoDecoderOutputVPx_Android::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 66 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputVPx_Android::GetCropValues() const
```

AST · строки 66–67

```
67 Возвращает Crop
```

<a id="sym-438232"></a>

## FElectraVideoDecoderOutputVPx_Android::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 68 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetAspectRatioW() const
```

AST · строки 68–69

```
69 Возвращает AspectW
```

<a id="sym-438233"></a>

## FElectraVideoDecoderOutputVPx_Android::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 70 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetAspectRatioH() const
```

AST · строки 70–71

```
71 Возвращает AspectH
```

<a id="sym-438234"></a>

## FElectraVideoDecoderOutputVPx_Android::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 72 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetFrameRateNumerator() const
```

AST · строки 72–73

```
73 Возвращает FrameRateN
```

<a id="sym-438235"></a>

## FElectraVideoDecoderOutputVPx_Android::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 74 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetFrameRateDenominator() const
```

AST · строки 74–75

```
75 Возвращает FrameRateD
```

<a id="sym-438236"></a>

## FElectraVideoDecoderOutputVPx_Android::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 76 · function

```
int32 FElectraVideoDecoderOutputVPx_Android::GetNumberOfBits() const
```

AST · строки 76–77

```
77 Возвращает NumBits
```

<a id="sym-438237"></a>

## FElectraVideoDecoderOutputVPx_Android::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 78 · function

```
void FElectraVideoDecoderOutputVPx_Android::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–79

```
79 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438238"></a>

## FElectraVideoDecoderOutputVPx_Android::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 80 · function

```
void * FElectraVideoDecoderOutputVPx_Android::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–81

```
81 Возвращает nullptr
```

<a id="sym-438239"></a>

## FElectraVideoDecoderOutputVPx_Android::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 82 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputVPx_Android::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 82–83

```
83 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438240"></a>

## FElectraVideoDecoderVPx_Android::FElectraVideoDecoderVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 107 · prototype

```
FElectraVideoDecoderVPx_Android::FElectraVideoDecoderVPx_Android(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438272)

<a id="sym-438241"></a>

## FElectraVideoDecoderVPx_Android::~FElectraVideoDecoderVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 108 · prototype

```
FElectraVideoDecoderVPx_Android::~FElectraVideoDecoderVPx_Android()
```

[Разбор связанной реализации](symbols-0439.md#sym-438273)

<a id="sym-438242"></a>

## FElectraVideoDecoderVPx_Android::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 110 · function

```
IElectraDecoder::EType FElectraVideoDecoderVPx_Android::GetType() const
```

AST · строки 110–111

```
111 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438243"></a>

## FElectraVideoDecoderVPx_Android::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 113 · prototype

```
void FElectraVideoDecoderVPx_Android::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438274)

<a id="sym-438244"></a>

## FElectraVideoDecoderVPx_Android::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 115 · prototype

```
FError FElectraVideoDecoderVPx_Android::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438275)

<a id="sym-438245"></a>

## FElectraVideoDecoderVPx_Android::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 117 · prototype

```
void FElectraVideoDecoderVPx_Android::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438276)

<a id="sym-438246"></a>

## FElectraVideoDecoderVPx_Android::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 118 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderVPx_Android::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438277)

<a id="sym-438247"></a>

## FElectraVideoDecoderVPx_Android::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 119 · prototype

```
bool FElectraVideoDecoderVPx_Android::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438278)

<a id="sym-438248"></a>

## FElectraVideoDecoderVPx_Android::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 121 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Android::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438279)

<a id="sym-438249"></a>

## FElectraVideoDecoderVPx_Android::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 122 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Android::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438281)

<a id="sym-438250"></a>

## FElectraVideoDecoderVPx_Android::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 123 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Android::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438282)

<a id="sym-438251"></a>

## FElectraVideoDecoderVPx_Android::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 124 · prototype

```
EOutputStatus FElectraVideoDecoderVPx_Android::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438283)

<a id="sym-438252"></a>

## FElectraVideoDecoderVPx_Android::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 125 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Android::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438284)

<a id="sym-438253"></a>

## FElectraVideoDecoderVPx_Android::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 127 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Android::CreateBitstreamProcessor()
```

AST · строки 127–132

```
129 Объявляет — TMap<FString, FVariant> DecoderFeatures;
130 Вызывает GetFeatures(DecoderFeatures)
131 Возвращает FElectraDecoderBitstreamProcessorVPx::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438254"></a>

## FElectraVideoDecoderVPx_Android::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 134 · prototype

```
void FElectraVideoDecoderVPx_Android::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438285)

<a id="sym-438255"></a>

## FElectraVideoDecoderVPx_Android::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 135 · prototype

```
void FElectraVideoDecoderVPx_Android::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438286)

<a id="sym-438256"></a>

## FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::~FSurfaceRequestCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 141 · prototype

```
FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::~FSurfaceRequestCallback()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438257"></a>

## FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::HasCompleted

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 142 · function

```
bool FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::HasCompleted() const
```

AST · строки 142–143

```
143 Возвращает bIsSet
```

<a id="sym-438258"></a>

## FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 144 · function

```
ESurfaceType FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::GetType() const
```

AST · строки 144–145

```
145 Возвращает SurfaceType
```

<a id="sym-438259"></a>

## FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::GetSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 146 · function

```
jobject FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::GetSurface() const
```

AST · строки 146–147

```
147 Возвращает Surface
```

<a id="sym-438260"></a>

## FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::OnNewSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 149 · function

```
void FElectraVideoDecoderVPx_Android::FSurfaceRequestCallback::OnNewSurface(ESurfaceType InSurfaceType,jobject InSurface)
```

AST · строки 149–155

```
151 Записывает в SurfaceType значение InSurfaceType
152 Записывает в Surface значение InSurface
153 Вызывает FPlatformMisc::MemoryBarrier()
154 Записывает в bIsSet значение true
```

<a id="sym-438261"></a>

## FElectraVideoDecoderVPx_Android::FInitialMaxValues::IsSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 173 · function

```
bool FElectraVideoDecoderVPx_Android::FInitialMaxValues::IsSet() const
```

AST · строки 173–176

```
175 Возвращает Width && Height && Profile && Level
```

<a id="sym-438262"></a>

## FElectraVideoDecoderVPx_Android::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 195 · prototype

```
bool FElectraVideoDecoderVPx_Android::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438287)

<a id="sym-438263"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 197 · prototype

```
bool FElectraVideoDecoderVPx_Android::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438288)

<a id="sym-438264"></a>

## FElectraVideoDecoderVPx_Android::InternalHandleDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 198 · prototype

```
bool FElectraVideoDecoderVPx_Android::InternalHandleDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438289)

<a id="sym-438265"></a>

## FElectraVideoDecoderVPx_Android::InternalFinishDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 199 · prototype

```
bool FElectraVideoDecoderVPx_Android::InternalFinishDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438290)

<a id="sym-438266"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 200 · prototype

```
void FElectraVideoDecoderVPx_Android::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438292)

<a id="sym-438267"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 201 · prototype

```
bool FElectraVideoDecoderVPx_Android::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438291)

<a id="sym-438268"></a>

## FElectraVideoDecoderVPx_Android::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 209 · prototype

```
EConvertResult FElectraVideoDecoderVPx_Android::ConvertDecoderOutput(const IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo & InInfo)
```

[Разбор связанной реализации](symbols-0439.md#sym-438293)

<a id="sym-438269"></a>

## IElectraVideoDecoderVPx_Android::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 247 · function

```
void IElectraVideoDecoderVPx_Android::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 247–266

```
249 Если (IElectraVideoDecoderVPx_Android_Platform::bDecoderConfigurationsDirty)
251   Вызывает IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations.Empty()
257   Вызывает IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderVPx_Android::FSupportedConfiguration(0, 1, 0, 153, 60, 4096, 2304, 0))
258   Вызывает IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderVPx_Android::FSupportedConfiguration(0, 1, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
260   Вызывает IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderVPx_Android::FSupportedConfiguration(0, 2, 0, 153, 60, 4096, 2304, 0))
261   Вызывает IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderVPx_Android::FSupportedConfiguration(0, 2, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
263   Записывает в IElectraVideoDecoderVPx_Android_Platform::bDecoderConfigurationsDirty значение false
265 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderVPx_Android_Platform::DecoderConfigurations
```

<a id="sym-438270"></a>

## IElectraVideoDecoderVPx_Android::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 268 · function

```
void IElectraVideoDecoderVPx_Android::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 268–275

```
270 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
271 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
272 Вызывает OutOptions.Emplace(IElectraDecoderFeature::NeedReplayDataOnDecoderLoss, FVariant(true))
273 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
274 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-438271"></a>

## IElectraVideoDecoderVPx_Android::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 277 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderVPx_Android::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 277–281

```
279 Объявляет — TSharedPtr<FElectraVideoDecoderVPx_Android, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderVPx_Android>(InCodecFormat, InAdditionalOptions);
280 Возвращает New
```

<a id="sym-438272"></a>

## FElectraVideoDecoderVPx_Android::FElectraVideoDecoderVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 284 · function

```
FElectraVideoDecoderVPx_Android::FElectraVideoDecoderVPx_Android(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 284–311

```
285 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
288 Записывает в ResourceInstance значение FElectraDecodersPlatformResources::CreateResourceInstance(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, FElectraDecodersPlatformResources::OptionKeyOutputTexturePoolID().ToString(), 0))
290 Записывает в NativeDecoderID значение ++NextNativeDecoderID
291 Записывает в DecoderCreatedAtResumeCount значение 0
292 Записывает в CurrentResumeCount значение 0
294 Записывает в ActiveCodec значение InitialCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','9') ? ECodec::VP9 : ECodec::VP8
297 Записывает в InitialMaxValues.Width значение (int32) Align(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, TEXT("max_width"), 0), 16)
298 Записывает в InitialMaxValues.Height значение (int32) Align(ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, TEXT("max_height"), 0), 16)
299 Объявляет — const FVariant* Var = InitialCreationOptions.Find(TEXT("max_codecprofile"));
300 Если (Var && Var->GetType() == EVariantTypes::String)
302   Объявляет — Electra::FCodecTypeFormat ctf;
303   Записывает в ctf.RFC6381 значение Var->GetValue<FString>()
304   Если (FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(ctf))
306     Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = ctf.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
307     Записывает в InitialMaxValues.Profile значение vid.Profile.Profile
308     Записывает в InitialMaxValues.Level значение vid.Profile.Level
```

<a id="sym-438273"></a>

## FElectraVideoDecoderVPx_Android::~FElectraVideoDecoderVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 314 · function

```
FElectraVideoDecoderVPx_Android::~FElectraVideoDecoderVPx_Android()
```

AST · строки 314–322

```
317 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
319 Вызывает Close()
321 Вызывает FElectraDecodersPlatformResources::ReleaseResourceInstance(ResourceInstance)
```

<a id="sym-438274"></a>

## FElectraVideoDecoderVPx_Android::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 325 · function

```
void FElectraVideoDecoderVPx_Android::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

AST · строки 325–329

```
327 Вызывает GetConfigurationOptions(OutFeatures)
328 Вызывает OutFeatures.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
```

<a id="sym-438275"></a>

## FElectraVideoDecoderVPx_Android::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 332 · function

```
IElectraDecoder::FError FElectraVideoDecoderVPx_Android::GetError() const
```

AST · строки 332–335

```
334 Возвращает LastError
```

<a id="sym-438276"></a>

## FElectraVideoDecoderVPx_Android::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 338 · function

```
void FElectraVideoDecoderVPx_Android::Close()
```

AST · строки 338–343

```
340 Вызывает ResetToCleanStart()
342 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438277"></a>

## FElectraVideoDecoderVPx_Android::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 346 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderVPx_Android::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 346–354

```
349 Если (!DecoderInstance.IsValid())
351   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
353 Возвращает DecoderInfo.bIsAdaptive ? IElectraDecoder::ECSDCompatibility::Compatible : IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-438278"></a>

## FElectraVideoDecoderVPx_Android::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 356 · function

```
bool FElectraVideoDecoderVPx_Android::ResetToCleanStart()
```

AST · строки 356–369

```
358 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::ResetToCleanStart()"))
359 Вызывает InternalDecoderDestroy()
361 Вызывает CurrentOutput.Reset()
362 Вызывает InDecoderInput.Empty()
363 Записывает в DecodeState значение EDecodeState::Decoding
364 Вызывает DecoderPTSOffset.Reset()
365 Записывает в LastPushedPresentationTime значение -1
366 Записывает в bDidSendEOS значение false
368 Возвращает !LastError.IsSet()
```

<a id="sym-438279"></a>

## FElectraVideoDecoderVPx_Android::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 372 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Android::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 372–531

```
375 Если (LastError.IsSet())
377   Возвращает IElectraDecoder::EDecoderError::Error
381 Если (DecodeState == EDecodeState::Draining)
383   Возвращает IElectraDecoder::EDecoderError::EndOfData
387 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
390 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
392   Возвращает IElectraDecoder::EDecoderError::None
396 Если (DecodeState == EDecodeState::CreatingDecoder)
398   Если (!InternalHandleDecoderCreate())
400     Возвращает IElectraDecoder::EDecoderError::Error
402   Иначе
402     Если (DecodeState == EDecodeState::CreatingDecoder)
404       Возвращает IElectraDecoder::EDecoderError::NoBuffer
410 Если (DecoderCreatedAtResumeCount != CurrentResumeCount)
412   Записывает в bTriggerReplay значение true
413   Вызывает CurrentOutput.Reset()
414   Вызывает InDecoderInput.Empty()
415   Вызывает DecoderPTSOffset.Reset()
416   Записывает в LastPushedPresentationTime значение -1
417   Записывает в bNewDecoderRequired значение true
421 Если (bNewDecoderRequired)
423   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::DecodeAccessUnit() - require new decoder, destroying..."))
424   Вызывает InternalDecoderDestroy()
426 Если (!DecoderInstance.IsValid())
428   Вызывает InternalDecoderCreate()
429   Возвращает InternalHandleDecoderCreate() ? IElectraDecoder::EDecoderError::NoBuffer : IElectraDecoder::EDecoderError::Error
432 Если (bTriggerReplay)
434   Записывает в bTriggerReplay значение false
435   Возвращает IElectraDecoder::EDecoderError::LostDecoder
439 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
441   Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader HdrVP8;
442   Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader HdrVP9;
443   Если (ActiveCodec == ECodec::VP9)
445     Если (!ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(HdrVP9, InInputAccessUnit.Data, InInputAccessUnit.DataSize))
447       Вызывает PostError(0, TEXT("Failed to validate VP9 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
448       Возвращает IElectraDecoder::EDecoderError::Error
451   Иначе
453     Если (!ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(HdrVP8, InInputAccessUnit.Data, InInputAccessUnit.DataSize))
455       Вызывает PostError(0, TEXT("Failed to validate VP8 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
456       Возвращает IElectraDecoder::EDecoderError::Error
460   Объявляет — int32 InputBufferIndex = DecoderInstance->DequeueInputBuffer(0);
461   Если (InputBufferIndex >= 0)
465     Объявляет — int64 PTSTicks = InInputAccessUnit.PTS.GetTicks();
466     Если (!DecoderPTSOffset.IsSet())
468       Записывает в DecoderPTSOffset значение PlatformElectraDecodersAndroid::CVarElectraDecoderAndroidRebasePTS.GetValueOnAnyThread() ? PTSTicks : 0
469       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::DecodeAccessUnit() - Rebase PTS offset %lld"), (long long int)DecoderPTSOffset.GetValue())
471     Обновляет PTSTicks операцией -= с DecoderPTSOffset.GetValue()
475     Обновляет PTSTicks операцией /= с 10
477     Объявляет — int32 Result = 0;
480     Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
482       Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
483       Записывает в Result значение DecoderInstance->QueueInputBuffer(InputBufferIndex, CSD.GetData(), CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize, PTSTicks)
485     Иначе
487       Записывает в Result значение DecoderInstance->QueueInputBuffer(InputBufferIndex, nullptr, 0, InInputAccessUnit.Data, InInputAccessUnit.DataSize, PTSTicks)
489     Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::DecodeAccessUnit() - queue input %lld (%lld), 0x%x"), (long long int)PTSTicks, (long long int)InInputAccessUnit.PTS.GetTicks(), InInputAccessUnit.Flags)
490     Если (Result == 0)
492       Записывает в LastPushedPresentationTime значение PTSTicks
495       Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
496       Записывает в In->AdditionalOptions значение InAdditionalOptions
497       Записывает в In->AccessUnit значение InInputAccessUnit
498       Записывает в In->HdrVP8 значение HdrVP8
499       Записывает в In->HdrVP9 значение HdrVP9
500       Записывает в In->DecoderPTS значение PTSTicks
503       Записывает в In->AccessUnit.Data значение nullptr
504       Записывает в In->AccessUnit.DataSize значение 0
505       Вызывает InDecoderInput.Emplace(MoveTemp(In))
506       Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
511       Возвращает IElectraDecoder::EDecoderError::None
513     Иначе
515       Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
516       Возвращает IElectraDecoder::EDecoderError::Error
519   Иначе
519     Если (InputBufferIndex == -1)
522       Возвращает IElectraDecoder::EDecoderError::NoBuffer
524     Иначе
526       Вызывает PostError(InputBufferIndex, TEXT("Failed to get a decoder input buffer"), ERRCODE_INTERNAL_DID_NOT_GET_INPUT_BUFFER)
527       Возвращает IElectraDecoder::EDecoderError::Error
530 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438280"></a>

## FElectraVideoDecoderVPx_Android::DecodeAccessUnit::__anonf3be7da00102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 507 · function

```
FElectraVideoDecoderVPx_Android::DecodeAccessUnit::__anonf3be7da00102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2)
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — []
508 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-438281"></a>

## FElectraVideoDecoderVPx_Android::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 534 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Android::SendEndOfData()
```

AST · строки 534–559

```
536 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::SendEndOfData()"))
538 Если (LastError.IsSet())
540   Возвращает IElectraDecoder::EDecoderError::Error
544 Если (DecodeState == EDecodeState::Draining)
546   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::SendEndOfData() - already sent"))
547   Возвращает IElectraDecoder::EDecoderError::EndOfData
550 Если (DecoderInstance.IsValid())
552   Если (!InternalDecoderDrain())
554     Возвращает IElectraDecoder::EDecoderError::Error
556   Записывает в DecodeState значение EDecodeState::Draining
558 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438282"></a>

## FElectraVideoDecoderVPx_Android::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 562 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Android::Flush()
```

AST · строки 562–587

```
564 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::Flush()"))
566 Если (LastError.IsSet())
568   Возвращает IElectraDecoder::EDecoderError::Error
571 Ветка препроцессора — #ifdef DESTROY_DECODER_WHEN_FLUSHING
572   Вызывает ResetToCleanStart()
574   Ветка препроцессора — #else
575     Если (DecoderInstance.IsValid())
577       Вызывает DecoderInstance->Flush()
579     Вызывает CurrentOutput.Reset()
580     Вызывает InDecoderInput.Empty()
581     Вызывает DecoderPTSOffset.Reset()
582     Записывает в LastPushedPresentationTime значение -1
583     Записывает в bDidSendEOS значение false
584     Записывает в DecodeState значение EDecodeState::Decoding
586 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438283"></a>

## FElectraVideoDecoderVPx_Android::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 590 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderVPx_Android::HaveOutput()
```

AST · строки 590–735

```
593 Если (LastError.IsSet())
595   Возвращает IElectraDecoder::EOutputStatus::Error
598 Если (CurrentOutput.IsValid())
600   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() -> Have"))
601   Возвращает IElectraDecoder::EOutputStatus::Available
604 Если (bNewDecoderRequired || !DecoderInstance.IsValid())
606   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() no / need new decoder"))
607   Возвращает IElectraDecoder::EOutputStatus::NeedInput
613 Если (DecodeState == EDecodeState::Draining && !bDidSendEOS)
615   Объявляет — int32 Result = -1;
616   Объявляет — int32 InputBufferIndex = DecoderInstance->DequeueInputBuffer(0);
617   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() Sending EOS"))
618   Если (InputBufferIndex >= 0)
620     Записывает в Result значение DecoderInstance->QueueEOSInputBuffer(InputBufferIndex, LastPushedPresentationTime)
621     Если (Result == 0)
623       Записывает в bDidSendEOS значение true
625     Иначе
627       Вызывает PostError(Result, TEXT("Failed to submit decoder EOS input buffer"), ERRCODE_INTERNAL_FAILED_TO_HANDLE_OUTPUT)
628       Возвращает IElectraDecoder::EOutputStatus::Error
631   Иначе
631     Если (InputBufferIndex == -1)
635     Иначе
637       Вызывает PostError(InputBufferIndex, TEXT("Failed to get a decoder input buffer for EOS"), ERRCODE_INTERNAL_FAILED_TO_HANDLE_OUTPUT)
638       Возвращает IElectraDecoder::EOutputStatus::Error
643 Цикл с условием — while(1)
645   Объявляет — IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo OutputBufferInfo;
646   Объявляет — int32 Result = DecoderInstance->DequeueOutputBuffer(OutputBufferInfo, 0);
647   Если (Result != 0)
649     Вызывает PostError(Result, TEXT("Failed to get decoder output buffer"), ERRCODE_INTERNAL_DID_NOT_GET_OUTPUT_BUFFER)
650     Возвращает IElectraDecoder::EOutputStatus::Error
654   Если (OutputBufferInfo.BufferIndex >= 0)
657     Если (OutputBufferInfo.bIsEOS && OutputBufferInfo.Size == 0)
659       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() got EOS, %d still in?"), InDecoderInput.Num())
661       Записывает в Result значение DecoderInstance->ReleaseOutputBuffer(OutputBufferInfo.BufferIndex, OutputBufferInfo.ValidCount, false, -1)
664       Если (DecodeState == EDecodeState::Draining)
666         Записывает в DecodeState значение EDecodeState::Decoding
667         Записывает в bDidSendEOS значение false
668         Вызывает InDecoderInput.Empty()
671         Записывает в bNewDecoderRequired значение true
672         Возвращает IElectraDecoder::EOutputStatus::EndOfData
675       Иначе
677         Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("  -> UNEXPECTED, continuing!"))
678         Переходит к следующей итерации — continue;
682     Если (OutputBufferInfo.bIsConfig)
684       Записывает в Result значение DecoderInstance->ReleaseOutputBuffer(OutputBufferInfo.BufferIndex, OutputBufferInfo.ValidCount, false, -1)
685       Переходит к следующей итерации — continue;
688     Объявляет — EConvertResult CnvRes = ConvertDecoderOutput(OutputBufferInfo);
689     Если (CnvRes == EConvertResult::Success)
692       Если (OutputBufferInfo.bIsEOS && DecodeState == EDecodeState::Draining)
695         Записывает в DecodeState значение EDecodeState::Decoding
696         Записывает в bDidSendEOS значение false
697         Вызывает InDecoderInput.Empty()
698         Вызывает CurrentOutput.Reset()
699         Записывает в bNewDecoderRequired значение true
700         Возвращает IElectraDecoder::EOutputStatus::EndOfData
702       Возвращает IElectraDecoder::EOutputStatus::Available
704     Иначе
706       Возвращает IElectraDecoder::EOutputStatus::Error
709   Иначе
709     Если (OutputBufferInfo.BufferIndex == IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_TRY_AGAIN_LATER)
711       Если (DecodeState == EDecodeState::Draining)
713         Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() - DRAINING - TRY AGAIN LATER!?!"))
714         Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
716       Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::HaveOutput() - TRY AGAIN LATER!?!"))
717       Возвращает IElectraDecoder::EOutputStatus::NeedInput
719     Иначе
719       Если (OutputBufferInfo.BufferIndex == IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_OUTPUT_FORMAT_CHANGED)
723       Иначе
723         Если (OutputBufferInfo.BufferIndex == IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::EBufferIndexValues::MediaCodec_INFO_OUTPUT_BUFFERS_CHANGED)
727         Иначе
729           Вызывает PostError(Result, TEXT("Unhandled output buffer index value"), ERRCODE_INTERNAL_UNEXPECTED_PROBLEM)
730           Возвращает IElectraDecoder::EOutputStatus::Error
733 Вызывает check(!"should never get here!")
734 Возвращает IElectraDecoder::EOutputStatus::Error
```

<a id="sym-438284"></a>

## FElectraVideoDecoderVPx_Android::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 738 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Android::GetOutput()
```

AST · строки 738–743

```
740 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
741 Вызывает CurrentOutput.Reset()
742 Возвращает Out
```

<a id="sym-438285"></a>

## FElectraVideoDecoderVPx_Android::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 746 · function

```
void FElectraVideoDecoderVPx_Android::Suspend()
```

AST · строки 746–749

```
748 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::Suspend()"))
```

<a id="sym-438286"></a>

## FElectraVideoDecoderVPx_Android::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 752 · function

```
void FElectraVideoDecoderVPx_Android::Resume()
```

AST · строки 752–757

```
754 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::Resume()"))
756 Операция — ++CurrentResumeCount
```

<a id="sym-438287"></a>

## FElectraVideoDecoderVPx_Android::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 760 · function

```
bool FElectraVideoDecoderVPx_Android::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 760–766

```
762 Записывает в LastError.Code значение Code
763 Записывает в LastError.SdkCode значение ApiReturnValue
764 Записывает в LastError.Message значение MoveTemp(Message)
765 Возвращает false
```

<a id="sym-438288"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 769 · function

```
bool FElectraVideoDecoderVPx_Android::InternalDecoderCreate()
```

AST · строки 769–778

```
771 Записывает в bDidSendEOS значение false
772 Записывает в bNewDecoderRequired значение false
774 Вызывает CurrentSurfaceRequest.Reset()
776 Записывает в DecodeState значение EDecodeState::CreatingDecoder
777 Возвращает true
```

<a id="sym-438289"></a>

## FElectraVideoDecoderVPx_Android::InternalHandleDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 781 · function

```
bool FElectraVideoDecoderVPx_Android::InternalHandleDecoderCreate()
```

AST · строки 781–815

```
783 Если (CurrentSurfaceRequest.IsValid())
786   Если (!CurrentSurfaceRequest->HasCompleted())
789     Возвращает true
791   Выбор ветви — switch(CurrentSurfaceRequest->GetType())
794     Ветка default
796       Возвращает PostError(0, TEXT("Failed to create decoder. Failed to obtain a surface to decode onto."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
798     Ветка FSurfaceRequestCallback::ESurfaceType::NoSurface
800       Возвращает PostError(0, TEXT("Failed to create decoder. Decoding into CPU buffer is not supported."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
802     Ветка FSurfaceRequestCallback::ESurfaceType::Surface
804       Возвращает InternalFinishDecoderCreate()
808 Иначе
811   Записывает в CurrentSurfaceRequest значение MakeShared<FSurfaceRequestCallback, ESPMode::ThreadSafe>()
812   Вызывает ResourceInstance->RequestSurface(CurrentSurfaceRequest)
814 Возвращает true
```

<a id="sym-438290"></a>

## FElectraVideoDecoderVPx_Android::InternalFinishDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 817 · function

```
bool FElectraVideoDecoderVPx_Android::InternalFinishDecoderCreate()
```

AST · строки 817–865

```
819 Если (CurrentSurfaceRequest.IsValid())
821   Записывает в DecoderInstance значение IElectraVPxVideoDecoderAndroidJava::Create()
824   Записывает в DecoderCreatedAtResumeCount значение CurrentResumeCount
826   Объявляет — IElectraVPxVideoDecoderAndroidJava::FCreateParameters cp;
827   Записывает в cp.CodecData значение nullptr
828   Записывает в cp.MaxWidth значение InitialMaxValues.Width ? InitialMaxValues.Width : 640
829   Записывает в cp.MaxHeight значение InitialMaxValues.Height ? InitialMaxValues.Height : 480
830   Записывает в cp.MaxProfile значение InitialMaxValues.Profile
831   Записывает в cp.MaxFrameRate значение 60
832   Записывает в cp.NativeDecoderID значение NativeDecoderID
833   Записывает в cp.VideoCodecSurface значение CurrentSurfaceRequest->GetSurface()
834   Объявляет — int32 Result = DecoderInstance->CreateDecoder(ActiveCodec == ECodec::VP9);
835   Если (Result)
837     Возвращает PostError(Result, TEXT("Failed to create decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
839   Записывает в Result значение DecoderInstance->InitializeDecoder(cp)
840   Если (Result)
842     Возвращает PostError(Result, TEXT("Failed to initialize decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
845   Объявляет — const IElectraVPxVideoDecoderAndroidJava::FDecoderInformation* DecInf = DecoderInstance->GetDecoderInformation();
846   Если (!DecInf)
848     Возвращает PostError(0, TEXT("Failed to initialize decoder, could not get decoder information"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
850   Записывает в DecoderInfo значение *DecInf
852   Записывает в Result значение DecoderInstance->Start()
853   Если (Result)
855     Возвращает PostError(Result, TEXT("Failed to start decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
857   Записывает в DecodeState значение EDecodeState::Decoding
859   Возвращает true
861 Иначе
863   Возвращает PostError(0, TEXT("Failed to start decoder, surface interface disappeared."), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
```

<a id="sym-438291"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 867 · function

```
bool FElectraVideoDecoderVPx_Android::InternalDecoderDrain()
```

AST · строки 867–871

```
869 Записывает в bDidSendEOS значение false
870 Возвращает true
```

<a id="sym-438292"></a>

## FElectraVideoDecoderVPx_Android::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 874 · function

```
void FElectraVideoDecoderVPx_Android::InternalDecoderDestroy()
```

AST · строки 874–885

```
876 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::InternalDecoderDestroy()"))
877 Если (DecoderInstance.IsValid())
879   Вызывает CurrentSurfaceRequest.Reset()
880   Вызывает DecoderInstance->Flush()
881   Вызывает DecoderInstance->Stop()
882   Вызывает DecoderInstance->ReleaseDecoder()
883   Вызывает DecoderInstance.Reset()
```

<a id="sym-438293"></a>

## FElectraVideoDecoderVPx_Android::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.cpp, строка 888 · function

```
FElectraVideoDecoderVPx_Android::EConvertResult FElectraVideoDecoderVPx_Android::ConvertDecoderOutput(const IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo & InInfo)
```

AST · строки 888–964

```
890 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::ConvertDecoderOutput()"))
891 Если (!InDecoderInput.Num())
893   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
894   Возвращает EConvertResult::Failure
898 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
899 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
901   Если (InDecoderInput[nInDec]->DecoderPTS == InInfo.PresentationTimestamp)
903     Записывает в In значение InDecoderInput[nInDec]
904     Вызывает InDecoderInput.RemoveAt(nInDec)
905     Выходит из ближайшего цикла или switch — break;
908 Если (!In.IsValid())
910   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
911   Возвращает EConvertResult::Failure
915 Если ((In->AccessUnit.Flags & (EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::DoNotOutput)) != EElectraDecoderFlags::None)
917   Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::ConvertDecoderOutput() - Discard output %lld (%lld), 0x%x"), (long long int)In->DecoderPTS, (long long int)In->AccessUnit.PTS.GetTicks(), In->AccessUnit.Flags)
918   Если (DecoderInstance.IsValid())
920     Вызывает DecoderInstance->ReleaseOutputBuffer(InInfo.BufferIndex, InInfo.ValidCount, false, -1)
922   Возвращает EConvertResult::Success
924 Вызывает DETAILLOG(LogElectraDecoders, Log, TEXT("VideoDecoderVPx::ConvertDecoderOutput() - Convert output %lld (%lld), 0x%x"), (long long int)In->DecoderPTS, (long long int)In->AccessUnit.PTS.GetTicks(), In->AccessUnit.Flags)
926 Объявляет — IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo Info;
927 Если (!DecoderInstance.IsValid() || DecoderInstance->GetOutputFormatInfo(Info, InInfo.BufferIndex) != 0)
929   Вызывает PostError(0, TEXT("Could not get decoded buffer format info!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
930   Возвращает EConvertResult::Failure
933 Объявляет — TSharedPtr<FElectraVideoDecoderOutputVPx_Android, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputVPx_Android>();
934 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
935 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
936 Записывает в NewOutput->Width значение Info.Width
937 Записывает в NewOutput->Height значение Info.Height
938 Записывает в NewOutput->Pitch значение Info.Stride
939 Записывает в NewOutput->NumBits значение ActiveCodec == ECodec::VP8 ? 8 : In->HdrVP9.GetBitDepth()
940 Записывает в NewOutput->PixelFormat значение 0
941 Записывает в NewOutput->Crop.Left значение Info.CropLeft
942 Записывает в NewOutput->Crop.Right значение Info.Width - Info.CropRight - 1
943 Записывает в NewOutput->Crop.Top значение Info.CropTop
944 Записывает в NewOutput->Crop.Bottom значение Info.Height - Info.CropBottom - 1
945 Записывает в NewOutput->AspectW значение 1
946 Записывает в NewOutput->AspectH значение 1
948 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("android")))
949 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(ActiveCodec == ECodec::VP9 ? TEXT("vp9") : TEXT("vp8")))
951 Записывает в CurrentOutput значение MoveTemp(NewOutput)
953 Если (DecoderInstance.IsValid())
955   Объявляет — int32 Result = DecoderInstance->ReleaseOutputBuffer(InInfo.BufferIndex, InInfo.ValidCount, true, -1);
956   Если (Result)
958     Вызывает PostError(Result, TEXT("Failed to release decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
959     Возвращает EConvertResult::Failure
963 Возвращает EConvertResult::Success
```

<a id="sym-438294"></a>

## IElectraVideoDecoderVPx_Android::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.h, строка 12 · function

```
IElectraVideoDecoderVPx_Android::FSupportedConfiguration::FSupportedConfiguration(int32 InTier,int32 InProfile,uint32 InProfileCompatibility,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum8x8Macroblocks)
```

AST · строки 12–14

```
13 Инициализирует — : Tier(InTier), Profile(InProfile), ProfileCompatibility(InProfileCompatibility), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num8x8Macroblocks(InNum8x8Macroblocks)
14 Пустое тело функции.
```

<a id="sym-438295"></a>

## IElectraVideoDecoderVPx_Android::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.h, строка 25 · prototype

```
void IElectraVideoDecoderVPx_Android::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0439.md#sym-438269)

<a id="sym-438296"></a>

## IElectraVideoDecoderVPx_Android::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.h, строка 27 · prototype

```
void IElectraVideoDecoderVPx_Android::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438270)

<a id="sym-438297"></a>

## IElectraVideoDecoderVPx_Android::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.h, строка 28 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderVPx_Android::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438271)

<a id="sym-438298"></a>

## IElectraVideoDecoderVPx_Android::~IElectraVideoDecoderVPx_Android

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_Android.h, строка 30 · prototype

```
IElectraVideoDecoderVPx_Android::~IElectraVideoDecoderVPx_Android()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438299"></a>

## FElectraVPxVideoDecoderAndroidJava::FElectraVPxVideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 35 · prototype

```
FElectraVPxVideoDecoderAndroidJava::FElectraVPxVideoDecoderAndroidJava()
```

[Разбор связанной реализации](symbols-0439.md#sym-438334)

<a id="sym-438300"></a>

## FElectraVPxVideoDecoderAndroidJava::~FElectraVPxVideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 36 · prototype

```
FElectraVPxVideoDecoderAndroidJava::~FElectraVPxVideoDecoderAndroidJava()
```

[Разбор связанной реализации](symbols-0439.md#sym-438335)

<a id="sym-438301"></a>

## FElectraVPxVideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 38 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::CreateDecoder(bool bCreateVP9)
```

[Разбор связанной реализации](symbols-0439.md#sym-438337)

<a id="sym-438302"></a>

## FElectraVPxVideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 39 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

[Разбор связанной реализации](symbols-0439.md#sym-438338)

<a id="sym-438303"></a>

## FElectraVPxVideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 40 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

[Разбор связанной реализации](symbols-0439.md#sym-438339)

<a id="sym-438304"></a>

## FElectraVPxVideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 41 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::ReleaseDecoder()
```

[Разбор связанной реализации](symbols-0439.md#sym-438340)

<a id="sym-438305"></a>

## FElectraVPxVideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 42 · prototype

```
const FDecoderInformation * FElectraVPxVideoDecoderAndroidJava::GetDecoderInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-438306"></a>

## FElectraVPxVideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 43 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::Start()
```

[Разбор связанной реализации](symbols-0439.md#sym-438343)

<a id="sym-438307"></a>

## FElectraVPxVideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 44 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::Stop()
```

[Разбор связанной реализации](symbols-0439.md#sym-438344)

<a id="sym-438308"></a>

## FElectraVPxVideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 45 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438345)

<a id="sym-438309"></a>

## FElectraVPxVideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 46 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::Reset()
```

[Разбор связанной реализации](symbols-0439.md#sym-438346)

<a id="sym-438310"></a>

## FElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 47 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438347)

<a id="sym-438311"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 48 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438348)

<a id="sym-438312"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 49 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438349)

<a id="sym-438313"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 50 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438350)

<a id="sym-438314"></a>

## FElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 51 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

[Разбор связанной реализации](symbols-0439.md#sym-438351)

<a id="sym-438315"></a>

## FElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 52 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

[Разбор связанной реализации](symbols-0439.md#sym-438352)

<a id="sym-438316"></a>

## FElectraVPxVideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 53 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

[Разбор связанной реализации](symbols-0439.md#sym-438353)

<a id="sym-438317"></a>

## FElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 54 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

[Разбор связанной реализации](symbols-0439.md#sym-438354)

<a id="sym-438318"></a>

## FElectraVPxVideoDecoderAndroidJava::GClearException

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 63 · function

```
void FElectraVPxVideoDecoderAndroidJava::GClearException(JNIEnv * JEnv=AndroidJavaEnv::GetJavaEnv ())
```

AST · строки 63–70

```
65 Если (JEnv->ExceptionCheck())
67   Вызывает JEnv->ExceptionDescribe()
68   Вызывает JEnv->ExceptionClear()
```

<a id="sym-438319"></a>

## FElectraVPxVideoDecoderAndroidJava::GetClassName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 72 · function

```
FName FElectraVPxVideoDecoderAndroidJava::GetClassName()
```

Возвращает результат FName с аргументами "com/epicgames/unreal/ElectraDecoderVideoVPx". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FName("com/epicgames/unreal/ElectraDecoderVideoVPx")
```

<a id="sym-438320"></a>

## FElectraVPxVideoDecoderAndroidJava::FindField

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 77 · function

```
jfieldID FElectraVPxVideoDecoderAndroidJava::FindField(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InFieldName,const ANSICHAR * InFieldType,bool bIsOptional)
```

AST · строки 77–82

```
79 Объявляет — jfieldID Field = InClass == nullptr ? nullptr : JEnv->GetFieldID(InClass, InFieldName, InFieldType);
80 Вызывает CHECK_JNI_RESULT(Field)
81 Возвращает Field
```

<a id="sym-438321"></a>

## FElectraVPxVideoDecoderAndroidJava::FindMethod

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 84 · function

```
jmethodID FElectraVPxVideoDecoderAndroidJava::FindMethod(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InMethodName,const ANSICHAR * InMethodSignature,bool bIsOptional)
```

AST · строки 84–89

```
86 Объявляет — jmethodID Method = InClass == nullptr ? nullptr : JEnv->GetMethodID(InClass, InMethodName, InMethodSignature);
87 Вызывает CHECK_JNI_RESULT(Method)
88 Возвращает Method
```

<a id="sym-438322"></a>

## FElectraVPxVideoDecoderAndroidJava::MakeJavaByteArray

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 92 · function

```
jbyteArray FElectraVPxVideoDecoderAndroidJava::MakeJavaByteArray(const uint8 * InData,int32 InNumBytes)
```

AST · строки 92–98

```
94 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
95 Объявляет — jbyteArray RawBuffer = JEnv->NewByteArray(InNumBytes);
96 Вызывает JEnv->SetByteArrayRegion(RawBuffer, 0, InNumBytes, reinterpret_cast<const jbyte*>(InData))
97 Возвращает RawBuffer
```

<a id="sym-438323"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 101 · prototype

```
ReturnType FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-438324"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 104 · function

```
void FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 104–111

```
106 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
107 Объявляет — va_list Params;
108 Вызывает va_start(Params, Method)
109 Вызывает JEnv->CallVoidMethodV(Object, Method.Method, Params)
110 Вызывает va_end(Params)
```

<a id="sym-438325"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 114 · function

```
bool FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 114–122

```
116 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
117 Объявляет — va_list Params;
118 Вызывает va_start(Params, Method)
119 Объявляет — bool RetVal = JEnv->CallBooleanMethodV(Object, Method.Method, Params);
120 Вызывает va_end(Params)
121 Возвращает RetVal
```

<a id="sym-438326"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 125 · function

```
int FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 125–133

```
127 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
128 Объявляет — va_list Params;
129 Вызывает va_start(Params, Method)
130 Объявляет — int RetVal = JEnv->CallIntMethodV(Object, Method.Method, Params);
131 Вызывает va_end(Params)
132 Возвращает RetVal
```

<a id="sym-438327"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 136 · function

```
jobject FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 136–146

```
138 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
139 Объявляет — va_list Params;
140 Вызывает va_start(Params, Method)
141 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
142 Вызывает va_end(Params)
143 Объявляет — jobject RetVal = JEnv->NewGlobalRef(val);
144 Вызывает JEnv->DeleteLocalRef(val)
145 Возвращает RetVal
```

<a id="sym-438328"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 149 · function

```
jobjectArray FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 149–159

```
151 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
152 Объявляет — va_list Params;
153 Вызывает va_start(Params, Method)
154 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
155 Вызывает va_end(Params)
156 Объявляет — jobjectArray RetVal = (jobjectArray)JEnv->NewGlobalRef(val);
157 Вызывает JEnv->DeleteLocalRef(val)
158 Возвращает RetVal
```

<a id="sym-438329"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 162 · function

```
int64 FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 162–170

```
164 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
165 Объявляет — va_list Params;
166 Вызывает va_start(Params, Method)
167 Объявляет — int64 RetVal = JEnv->CallLongMethodV(Object, Method.Method, Params);
168 Вызывает va_end(Params)
169 Возвращает RetVal
```

<a id="sym-438330"></a>

## FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 173 · function

```
FString FElectraVPxVideoDecoderAndroidJava::CallMethodNoVerify(FJavaClassMethod Method,...)
```

AST · строки 173–183

```
175 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
176 Объявляет — va_list Params;
177 Вызывает va_start(Params, Method)
178 Объявляет — jstring RetVal = static_cast<jstring>( JEnv->CallObjectMethodV(Object, Method.Method, Params));
180 Вызывает va_end(Params)
181 Объявляет — auto Result = FJavaHelper::FStringFromLocalRef(JEnv, RetVal);
182 Возвращает Result
```

<a id="sym-438331"></a>

## FElectraVPxVideoDecoderAndroidJava::SetupDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 185 · prototype

```
void FElectraVPxVideoDecoderAndroidJava::SetupDecoderInformation()
```

[Разбор связанной реализации](symbols-0439.md#sym-438336)

<a id="sym-438332"></a>

## FElectraVPxVideoDecoderAndroidJava::release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 187 · prototype

```
int32 FElectraVPxVideoDecoderAndroidJava::release()
```

[Разбор связанной реализации](symbols-0439.md#sym-438341)

<a id="sym-438333"></a>

## IElectraVPxVideoDecoderAndroidJava::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 266 · function

```
TSharedPtr<IElectraVPxVideoDecoderAndroidJava,ESPMode::ThreadSafe> IElectraVPxVideoDecoderAndroidJava::Create()
```

AST · строки 266–269

```
268 Возвращает MakeShared<FElectraVPxVideoDecoderAndroidJava>()
```

<a id="sym-438334"></a>

## FElectraVPxVideoDecoderAndroidJava::FElectraVPxVideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 276 · function

```
FElectraVPxVideoDecoderAndroidJava::FElectraVPxVideoDecoderAndroidJava()
```

AST · строки 276–350

```
277 Инициализирует — : FJavaClassObject(GetClassName(), "()V") , CreateDecoderFN(GetClassMethod("CreateDecoder", "(Z)I")) , ReleaseDecoderFN(GetClassMethod("ReleaseDecoder", "()I")) , ConfigureDecoderFN(GetClassMethod("ConfigureDecoder", "(Lcom/epicgames/unreal/ElectraDecoderVideoVPx$FCreateParameters;)I")) , SetOutputSurfaceFN(GetClassMethod("SetOutputSurface", "(Landroid/view/Surface;)I")) , ReleaseFN(GetClassMethod("release", "()I")) , StartFN(GetClassMethod("Start", "()I")) , StopFN(GetClassMethod("Stop", "()I")) , FlushFN(GetClassMethod("Flush", "()I")) , ResetFN(GetClassMethod("Reset", "()I")) , DequeueInputBufferFN(GetClassMethod("DequeueInputBuffer", "(I)I")) , QueueInputBufferFN(GetClassMethod("QueueInputBuffer", "(IJ[B)I")) , QueueCSDInputBufferFN(GetClassMethod("QueueCSDInputBuffer", "(IJ[B)I")) , QueueEOSInputBufferFN(GetClassMethod("QueueEOSInputBuffer", "(IJ)I")) , GetDecoderInformationFN(GetClassMethod("GetDecoderInformation", "()Lcom/epicgames/unreal/ElectraDecoderVideoVPx$FDecoderInformation;")) , GetOutputFormatInfoFN(GetClassMethod("GetOutputFormatInfo", "(I)Lcom/epicgames/unreal/ElectraDecoderVideoVPx$FOutputFormatInfo;")) , DequeueOutputBufferFN(GetClassMethod("DequeueOutputBuffer", "(I)Lcom/epicgames/unreal/ElectraDecoderVideoVPx$FOutputBufferInfo;")) , GetOutputBufferFN(GetClassMethod("GetOutputBuffer", "(I)[B")) , ReleaseOutputBufferFN(GetClassMethod("ReleaseOutputBuffer", "(IZJ)I"))
297 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
300 Объявляет — jclass localCreateParametersClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoVPx$FCreateParameters");
301 Записывает в FCreateParametersClass значение (jclass)JEnv->NewGlobalRef(localCreateParametersClass)
302 Вызывает JEnv->DeleteLocalRef(localCreateParametersClass)
303 Записывает в FCreateParametersCTOR значение FindMethod(JEnv, FCreateParametersClass, "<init>", "()V", false)
304 Записывает в FCreateParameters_MaxWidth значение FindField(JEnv, FCreateParametersClass, "MaxWidth", "I", false)
305 Записывает в FCreateParameters_MaxHeight значение FindField(JEnv, FCreateParametersClass, "MaxHeight", "I", false)
306 Записывает в FCreateParameters_MaxFPS значение FindField(JEnv, FCreateParametersClass, "MaxFPS", "I", false)
307 Записывает в FCreateParameters_Width значение FindField(JEnv, FCreateParametersClass, "Width", "I", false)
308 Записывает в FCreateParameters_Height значение FindField(JEnv, FCreateParametersClass, "Height", "I", false)
309 Записывает в FCreateParameters_bNeedSecure значение FindField(JEnv, FCreateParametersClass, "bNeedSecure", "Z", false)
310 Записывает в FCreateParameters_bNeedTunneling значение FindField(JEnv, FCreateParametersClass, "bNeedTunneling", "Z", false)
311 Записывает в FCreateParameters_CSD0 значение FindField(JEnv, FCreateParametersClass, "CSD0", "[B", false)
312 Записывает в FCreateParameters_NativeDecoderID значение FindField(JEnv, FCreateParametersClass, "NativeDecoderID", "I", false)
313 Записывает в FCreateParameters_VideoCodecSurface значение FindField(JEnv, FCreateParametersClass, "VideoCodecSurface", "Landroid/view/Surface;", false)
314 Записывает в FCreateParameters_bSurfaceIsView значение FindField(JEnv, FCreateParametersClass, "bSurfaceIsView", "Z", false)
317 Объявляет — jclass localDecoderInformationClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoVPx$FDecoderInformation");
318 Записывает в FDecoderInformationClass значение (jclass)JEnv->NewGlobalRef(localDecoderInformationClass)
319 Вызывает JEnv->DeleteLocalRef(localDecoderInformationClass)
320 Записывает в FDecoderInformation_bIsAdaptive значение FindField(JEnv, FDecoderInformationClass, "bIsAdaptive", "Z", false)
321 Записывает в FDecoderInformation_ApiLevel значение FindField(JEnv, FDecoderInformationClass, "ApiLevel", "I", false)
322 Записывает в FDecoderInformation_bCanUse_SetOutputSurface значение FindField(JEnv, FDecoderInformationClass, "bCanUse_SetOutputSurface", "Z", false)
325 Объявляет — jclass localOutputFormatInfoClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoVPx$FOutputFormatInfo");
326 Записывает в FOutputFormatInfoClass значение (jclass)JEnv->NewGlobalRef(localOutputFormatInfoClass)
327 Вызывает JEnv->DeleteLocalRef(localOutputFormatInfoClass)
328 Записывает в FOutputFormatInfo_Width значение FindField(JEnv, FOutputFormatInfoClass, "Width", "I", false)
329 Записывает в FOutputFormatInfo_Height значение FindField(JEnv, FOutputFormatInfoClass, "Height", "I", false)
330 Записывает в FOutputFormatInfo_CropTop значение FindField(JEnv, FOutputFormatInfoClass, "CropTop", "I", false)
331 Записывает в FOutputFormatInfo_CropBottom значение FindField(JEnv, FOutputFormatInfoClass, "CropBottom", "I", false)
332 Записывает в FOutputFormatInfo_CropLeft значение FindField(JEnv, FOutputFormatInfoClass, "CropLeft", "I", false)
333 Записывает в FOutputFormatInfo_CropRight значение FindField(JEnv, FOutputFormatInfoClass, "CropRight", "I", false)
334 Записывает в FOutputFormatInfo_Stride значение FindField(JEnv, FOutputFormatInfoClass, "Stride", "I", false)
335 Записывает в FOutputFormatInfo_SliceHeight значение FindField(JEnv, FOutputFormatInfoClass, "SliceHeight", "I", false)
336 Записывает в FOutputFormatInfo_ColorFormat значение FindField(JEnv, FOutputFormatInfoClass, "ColorFormat", "I", false)
339 Объявляет — jclass localOutputBufferInfoClass = AndroidJavaEnv::FindJavaClass("com/epicgames/unreal/ElectraDecoderVideoVPx$FOutputBufferInfo");
340 Записывает в FOutputBufferInfoClass значение (jclass)JEnv->NewGlobalRef(localOutputBufferInfoClass)
341 Вызывает JEnv->DeleteLocalRef(localOutputBufferInfoClass)
342 Записывает в FOutputBufferInfo_BufferIndex значение FindField(JEnv, FOutputBufferInfoClass, "BufferIndex", "I", false)
343 Записывает в FOutputBufferInfo_PresentationTimestamp значение FindField(JEnv, FOutputBufferInfoClass, "PresentationTimestamp", "J", false)
344 Записывает в FOutputBufferInfo_Size значение FindField(JEnv, FOutputBufferInfoClass, "Size", "I", false)
345 Записывает в FOutputBufferInfo_bIsEOS значение FindField(JEnv, FOutputBufferInfoClass, "bIsEOS", "Z", false)
346 Записывает в FOutputBufferInfo_bIsConfig значение FindField(JEnv, FOutputBufferInfoClass, "bIsConfig", "Z", false)
349 Вызывает SetupDecoderInformation()
```

<a id="sym-438335"></a>

## FElectraVPxVideoDecoderAndroidJava::~FElectraVPxVideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 357 · function

```
FElectraVPxVideoDecoderAndroidJava::~FElectraVPxVideoDecoderAndroidJava()
```

AST · строки 357–369

```
359 Объявляет — FScopeLock lock(&Lock);
360 Вызывает release()
362 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
363 Вызывает JEnv->DeleteGlobalRef(FCreateParametersClass)
364 Вызывает JEnv->DeleteGlobalRef(FDecoderInformationClass)
365 Вызывает JEnv->DeleteGlobalRef(FOutputBufferInfoClass)
366 Вызывает JEnv->DeleteGlobalRef(FOutputFormatInfoClass)
368 Вызывает CurrentDecoderInformation.Reset()
```

<a id="sym-438336"></a>

## FElectraVPxVideoDecoderAndroidJava::SetupDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 376 · function

```
void FElectraVPxVideoDecoderAndroidJava::SetupDecoderInformation()
```

AST · строки 376–392

```
379 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
380 Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetDecoderInformationFN.Method);
381 Вызывает GClearException(JEnv)
383 Вызывает check(OutputInfo != nullptr)
384 Если (OutputInfo != nullptr)
386   Записывает в CurrentDecoderInformation значение MakeUnique<FDecoderInformation>()
387   Записывает в CurrentDecoderInformation->ApiLevel значение JEnv->GetIntField(OutputInfo, FDecoderInformation_ApiLevel)
388   Записывает в CurrentDecoderInformation->bIsAdaptive значение JEnv->GetBooleanField(OutputInfo, FDecoderInformation_bIsAdaptive)
389   Записывает в CurrentDecoderInformation->bCanUse_SetOutputSurface значение JEnv->GetBooleanField(OutputInfo, FDecoderInformation_bCanUse_SetOutputSurface)
390   Вызывает JEnv->DeleteLocalRef(OutputInfo)
```

<a id="sym-438337"></a>

## FElectraVPxVideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 401 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::CreateDecoder(bool bCreateVP9)
```

AST · строки 401–423

```
403 Объявляет — FScopeLock lock(&Lock);
404 Объявляет — int32 result = -1;
406 Вызывает check(!bHaveDecoder)
408 Вызывает CurrentDecoderInformation.Reset()
411 Записывает в result значение CallMethodNoVerify<int>(CreateDecoderFN, bCreateVP9)
412 Вызывает GClearException()
413 Если (result != 0)
415   Возвращает 1
419 Вызывает SetupDecoderInformation()
421 Записывает в bHaveDecoder значение true
422 Возвращает 0
```

<a id="sym-438338"></a>

## FElectraVPxVideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 433 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

AST · строки 433–486

```
435 Объявляет — FScopeLock lock(&Lock);
436 Если (bHaveDecoder)
438   Объявляет — int32 result = -1;
441   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
442   Объявляет — jobject CreateParams = JEnv->NewObject(FCreateParametersClass, FCreateParametersCTOR);
443   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxWidth, InCreateParams.MaxWidth)
444   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxHeight, InCreateParams.MaxHeight)
445   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_MaxFPS, InCreateParams.MaxFrameRate)
448   Вызывает JEnv->SetIntField(CreateParams, FCreateParameters_NativeDecoderID, InCreateParams.NativeDecoderID)
458   Объявляет — jobject GlobalSurfaceRef = InCreateParams.VideoCodecSurface;
459   Если (GlobalSurfaceRef)
461     Вызывает JEnv->SetObjectField(CreateParams, FCreateParameters_VideoCodecSurface, GlobalSurfaceRef)
463   Вызывает JEnv->SetBooleanField(CreateParams, FCreateParameters_bSurfaceIsView, InCreateParams.bSurfaceIsView)
466   Записывает в result значение CallMethodNoVerify<int>(ConfigureDecoderFN, CreateParams)
467   Вызывает JEnv->DeleteLocalRef(CreateParams)
469   Если (GlobalSurfaceRef)
471     Вызывает JEnv->DeleteGlobalRef(GlobalSurfaceRef)
474   Вызывает GClearException(JEnv)
475   Если (result != 0)
477     Возвращает 1
480   Возвращает 0
482 Иначе
484   Возвращает 1
```

<a id="sym-438339"></a>

## FElectraVPxVideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 497 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

AST · строки 497–515

```
499 Объявляет — FScopeLock lock(&Lock);
500 Если (bHaveDecoder)
502   Объявляет — int32 result = -1;
503   Записывает в result значение CallMethodNoVerify<int>(SetOutputSurfaceFN, InNewOutputSurface)
504   Вызывает GClearException()
505   Если (result != 0)
507     Возвращает 1
509   Возвращает 0
511 Иначе
513   Возвращает 1
```

<a id="sym-438340"></a>

## FElectraVPxVideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 524 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::ReleaseDecoder()
```

AST · строки 524–535

```
526 Объявляет — FScopeLock lock(&Lock);
527 Если (bHaveDecoder)
529   Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseDecoderFN);
530   Вызывает GClearException()
531   Записывает в bHaveDecoder значение false
532   Возвращает result ? 1 : 0
534 Возвращает 1
```

<a id="sym-438341"></a>

## FElectraVPxVideoDecoderAndroidJava::release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 544 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::release()
```

AST · строки 544–551

```
546 Вызывает Stop()
548 Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseFN);
549 Вызывает GClearException()
550 Возвращает result ? 1 : 0
```

<a id="sym-438342"></a>

## FElectraVPxVideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 560 · function

```
const IElectraVPxVideoDecoderAndroidJava::FDecoderInformation * FElectraVPxVideoDecoderAndroidJava::GetDecoderInformation()
```

Возвращает результат CurrentDecoderInformation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает CurrentDecoderInformation.Get()
```

<a id="sym-438343"></a>

## FElectraVPxVideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 572 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::Start()
```

AST · строки 572–587

```
574 Объявляет — FScopeLock lock(&Lock);
575 Если (bHaveDecoder && !bIsStarted)
577   Объявляет — int32 result = CallMethodNoVerify<int>(StartFN);
578   Вызывает GClearException()
579   Если (result)
581     Возвращает result
583   Записывает в bIsStarted значение true
584   Возвращает 0
586 Возвращает 1
```

<a id="sym-438344"></a>

## FElectraVPxVideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 596 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::Stop()
```

AST · строки 596–611

```
598 Объявляет — FScopeLock lock(&Lock);
599 Если (bHaveDecoder && bIsStarted)
601   Объявляет — int32 result = CallMethodNoVerify<int>(StopFN);
602   Вызывает GClearException()
603   Если (result)
605     Возвращает result
607   Записывает в bIsStarted значение false
608   Возвращает 0
610 Возвращает 1
```

<a id="sym-438345"></a>

## FElectraVPxVideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 620 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::Flush()
```

AST · строки 620–636

```
622 Объявляет — FScopeLock lock(&Lock);
626 Вызывает FPlatformAtomics::InterlockedIncrement(&CurrentValidCount)
629 Если (bHaveDecoder && bIsStarted)
631   Объявляет — int32 result = CallMethodNoVerify<int>(FlushFN);
632   Вызывает GClearException()
633   Возвращает result
635 Возвращает 1
```

<a id="sym-438346"></a>

## FElectraVPxVideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 645 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::Reset()
```

AST · строки 645–656

```
647 Объявляет — FScopeLock lock(&Lock);
649 Если (bHaveDecoder && !bIsStarted)
651   Объявляет — int32 result = CallMethodNoVerify<int>(ResetFN);
652   Вызывает GClearException()
653   Возвращает result ? 1 : 0
655 Возвращает 1
```

<a id="sym-438347"></a>

## FElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 667 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

AST · строки 667–677

```
669 Объявляет — FScopeLock lock(&Lock);
670 Если (bHaveDecoder)
672   Объявляет — int32 result = CallMethodNoVerify<int>(DequeueInputBufferFN, InTimeoutUsec);
673   Вызывает GClearException()
674   Возвращает result
676 Возвращает -1
```

<a id="sym-438348"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 693 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

AST · строки 693–720

```
695 Объявляет — FScopeLock lock(&Lock);
696 Если (bHaveDecoder)
698   Объявляет — int32 result;
699   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
700   Если (InPrefixData && InPrefixSize)
702     Объявляет — uint8* Temp = (uint8*)FMemory::Malloc(InPrefixSize + InAccessUnitSize);
703     Вызывает FMemory::Memcpy(Temp, InPrefixData, InPrefixSize)
704     Вызывает FMemory::Memcpy(Temp+InPrefixSize, InAccessUnitData, InAccessUnitSize)
705     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)Temp, InPrefixSize + InAccessUnitSize);
706     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
707     Вызывает JEnv->DeleteLocalRef(InData)
708     Вызывает FMemory::Free(Temp)
710   Иначе
712     Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InAccessUnitData, InAccessUnitSize);
713     Записывает в result значение CallMethodNoVerify<int>(QueueInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData)
714     Вызывает JEnv->DeleteLocalRef(InData)
716   Вызывает GClearException(JEnv)
717   Возвращает result ? 1 : 0
719 Возвращает 1
```

<a id="sym-438349"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 734 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

AST · строки 734–747

```
736 Объявляет — FScopeLock lock(&Lock);
737 Если (bHaveDecoder)
739   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
740   Объявляет — jbyteArray InData = MakeJavaByteArray((const uint8*)InCSDData, InCSDSize);
741   Объявляет — int32 result = CallMethodNoVerify<int>(QueueCSDInputBufferFN, InBufferIndex, (jlong)InTimestampUSec, InData);
742   Вызывает JEnv->DeleteLocalRef(InData)
743   Вызывает GClearException(JEnv)
744   Возвращает result ? 1 : 0
746 Возвращает 1
```

<a id="sym-438350"></a>

## FElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 759 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

AST · строки 759–769

```
761 Объявляет — FScopeLock lock(&Lock);
762 Если (bHaveDecoder)
764   Объявляет — int32 result = CallMethodNoVerify<int>(QueueEOSInputBufferFN, InBufferIndex, (jlong)InTimestampUSec);
765   Вызывает GClearException()
766   Возвращает result ? 1 : 0
768 Возвращает 1
```

<a id="sym-438351"></a>

## FElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 781 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

AST · строки 781–806

```
783 Объявляет — FScopeLock lock(&Lock);
784 Если (bHaveDecoder)
786   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
787   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetOutputFormatInfoFN.Method, InOutputBufferIndex);
788   Вызывает GClearException(JEnv)
790   Если (OutputInfo != nullptr)
792     Записывает в OutFormatInfo.Width значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Width)
793     Записывает в OutFormatInfo.Height значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Height)
794     Записывает в OutFormatInfo.CropTop значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropTop)
795     Записывает в OutFormatInfo.CropBottom значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropBottom)
796     Записывает в OutFormatInfo.CropLeft значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropLeft)
797     Записывает в OutFormatInfo.CropRight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_CropRight)
798     Записывает в OutFormatInfo.Stride значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_Stride)
799     Записывает в OutFormatInfo.SliceHeight значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_SliceHeight)
800     Записывает в OutFormatInfo.ColorFormat значение JEnv->GetIntField(OutputInfo, FOutputFormatInfo_ColorFormat)
801     Вызывает JEnv->DeleteLocalRef(OutputInfo)
802     Возвращает 0
805 Возвращает 1
```

<a id="sym-438352"></a>

## FElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 817 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

AST · строки 817–839

```
819 Объявляет — FScopeLock lock(&Lock);
820 Если (bHaveDecoder)
822   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
823   Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, DequeueOutputBufferFN.Method, InTimeoutUsec);
824   Вызывает GClearException(JEnv)
826   Если (OutputInfo != nullptr)
828     Записывает в OutBufferInfo.ValidCount значение CurrentValidCount
829     Записывает в OutBufferInfo.BufferIndex значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_BufferIndex)
830     Записывает в OutBufferInfo.PresentationTimestamp значение JEnv->GetLongField(OutputInfo, FOutputBufferInfo_PresentationTimestamp)
831     Записывает в OutBufferInfo.Size значение JEnv->GetIntField(OutputInfo, FOutputBufferInfo_Size)
832     Записывает в OutBufferInfo.bIsEOS значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsEOS)
833     Записывает в OutBufferInfo.bIsConfig значение JEnv->GetBooleanField(OutputInfo, FOutputBufferInfo_bIsConfig)
834     Вызывает JEnv->DeleteLocalRef(OutputInfo)
835     Возвращает 0
838 Возвращает 1
```

<a id="sym-438353"></a>

## FElectraVPxVideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 852 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

AST с фрагментами · строки 852–887

```
854 Объявляет — FScopeLock lock(&Lock);
855 Если (bHaveDecoder)
857   Если (InOutBufferInfo.ValidCount == CurrentValidCount)
859     Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
860     Объявляет — jbyteArray RawDecoderArray = (jbyteArray)JEnv->CallObjectMethod(Object, GetOutputBufferFN.Method, InOutBufferInfo.BufferIndex);
861     Вызывает GClearException(JEnv)
863     Если (RawDecoderArray != nullptr && OutBufferDataPtr != nullptr)
865       Объявляет — jbyte* RawDataPtr = JEnv->GetByteArrayElements(RawDecoderArray, 0);
866       Объявляет — int32 RawBufferSize = JEnv->GetArrayLength(RawDecoderArray);
868       Вызывает check(RawBufferSize == InOutBufferInfo.Size)
869       Вызывает check(RawBufferSize <= OutBufferDataSize)
870       Если (RawDataPtr != nullptr)
872         Вызывает FMemory::Memcpy(OutBufferDataPtr, RawDataPtr, RawBufferSize <= OutBufferDataSize ? RawBufferSize : OutBufferDataSize)
873         Вызывает JEnv->ReleaseByteArrayElements(RawDecoderArray, RawDataPtr, JNI_ABORT)
876       Вызывает JEnv->DeleteLocalRef(RawDecoderArray)
878     Возвращает 0
880   Иначе
883     Возвращает 1
886 Возвращает 1
```

<a id="sym-438354"></a>

## FElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.cpp, строка 901 · function

```
int32 FElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

AST · строки 901–923

```
903 Объявляет — FScopeLock lock(&Lock);
904 Если (bHaveDecoder)
907   Если (ValidCount == CurrentValidCount)
910     Объявляет — int32 result = CallMethodNoVerify<int>(ReleaseOutputBufferFN, BufferIndex, bRender, releaseAt);
911     Вызывает GClearException()
912     Возвращает result ? 1 : 0
914   Иначе
918     Возвращает 0
921 Возвращает 1
```

<a id="sym-438355"></a>

## IElectraVPxVideoDecoderAndroidJava::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 19 · prototype

```
TSharedPtr<IElectraVPxVideoDecoderAndroidJava,ESPMode::ThreadSafe> IElectraVPxVideoDecoderAndroidJava::Create()
```

[Разбор связанной реализации](symbols-0439.md#sym-438333)

<a id="sym-438356"></a>

## IElectraVPxVideoDecoderAndroidJava::~IElectraVPxVideoDecoderAndroidJava

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 21 · prototype

```
IElectraVPxVideoDecoderAndroidJava::~IElectraVPxVideoDecoderAndroidJava()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438357"></a>

## IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 45 · function

```
IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::FOutputFormatInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Clear()
```

<a id="sym-438358"></a>

## IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 50 · function

```
void IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::Clear()
```

AST · строки 50–61

```
52 Записывает в Width значение 0
53 Записывает в Height значение 0
54 Записывает в CropTop значение 0
55 Записывает в CropBottom значение 0
56 Записывает в CropLeft значение 0
57 Записывает в CropRight значение 0
58 Записывает в Stride значение 0
59 Записывает в SliceHeight значение 0
60 Записывает в ColorFormat значение 0
```

<a id="sym-438359"></a>

## IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::IsValid

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 63 · function

```
bool IElectraVPxVideoDecoderAndroidJava::FOutputFormatInfo::IsValid() const
```

AST · строки 63–66

```
65 Возвращает Width != 0 && Height != 0
```

<a id="sym-438360"></a>

## IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 88 · function

```
IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::FOutputBufferInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Clear()
```

<a id="sym-438361"></a>

## IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 93 · function

```
void IElectraVPxVideoDecoderAndroidJava::FOutputBufferInfo::Clear()
```

AST · строки 93–101

```
95 Записывает в PresentationTimestamp значение -1
96 Записывает в BufferIndex значение -1
97 Записывает в Size значение 0
98 Записывает в ValidCount значение -1
99 Записывает в bIsEOS значение false
100 Записывает в bIsConfig значение false
```

<a id="sym-438362"></a>

## IElectraVPxVideoDecoderAndroidJava::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 117 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::CreateDecoder(bool bCreateVP9)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438363"></a>

## IElectraVPxVideoDecoderAndroidJava::InitializeDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 126 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::InitializeDecoder(const FCreateParameters & InCreateParams)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438364"></a>

## IElectraVPxVideoDecoderAndroidJava::SetOutputSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 135 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::SetOutputSurface(jobject InNewOutputSurface)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438365"></a>

## IElectraVPxVideoDecoderAndroidJava::ReleaseDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 142 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::ReleaseDecoder()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438366"></a>

## IElectraVPxVideoDecoderAndroidJava::GetDecoderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 149 · prototype

```
const FDecoderInformation * IElectraVPxVideoDecoderAndroidJava::GetDecoderInformation()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438367"></a>

## IElectraVPxVideoDecoderAndroidJava::Start

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 156 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::Start()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438368"></a>

## IElectraVPxVideoDecoderAndroidJava::Stop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 163 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::Stop()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438369"></a>

## IElectraVPxVideoDecoderAndroidJava::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 170 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::Flush()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438370"></a>

## IElectraVPxVideoDecoderAndroidJava::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 177 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::Reset()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438371"></a>

## IElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 186 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::DequeueInputBuffer(int32 InTimeoutUsec)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438372"></a>

## IElectraVPxVideoDecoderAndroidJava::QueueInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 200 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::QueueInputBuffer(int32 InBufferIndex,const void * InPrefixData,int32 InPrefixSize,const void * InAccessUnitData,int32 InAccessUnitSize,int64 InTimestampUSec)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438373"></a>

## IElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 212 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::QueueCSDInputBuffer(int32 InBufferIndex,const void * InCSDData,int32 InCSDSize,int64 InTimestampUSec)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438374"></a>

## IElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 222 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::QueueEOSInputBuffer(int32 InBufferIndex,int64 InTimestampUSec)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438375"></a>

## IElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 232 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::GetOutputFormatInfo(FOutputFormatInfo & OutFormatInfo,int32 InOutputBufferIndex)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438376"></a>

## IElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 241 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::DequeueOutputBuffer(FOutputBufferInfo & OutBufferInfo,int32 InTimeoutUsec)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438377"></a>

## IElectraVPxVideoDecoderAndroidJava::GetOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 252 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::GetOutputBuffer(void * & OutBufferDataPtr,int32 OutBufferDataSize,const FOutputBufferInfo & InOutBufferInfo)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438378"></a>

## IElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Android/vpx/VideoDecoderVPx_JavaWrapper_Android.h, строка 259 · prototype

```
int32 IElectraVPxVideoDecoderAndroidJava::ReleaseOutputBuffer(int32 BufferIndex,int32 ValidCount,bool bRender,int64 releaseAt)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438379"></a>

## FElectraDecodersPlatformResourcesApple::GetMetalDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/AppleElectraDecodersPlatformResources.cpp, строка 18 · function

```
bool FElectraDecodersPlatformResourcesApple::GetMetalDevice(void ** OutMetalDevice)
```

AST · строки 18–32

```
20 Записывает в *OutMetalDevice значение nullptr
21 Если (!GDynamicRHI || !OutMetalDevice)
23   Возвращает false
25 Объявляет — auto RHIType = RHIGetInterfaceType();
26 Если (RHIType != ERHIInterfaceType::Metal)
28   Возвращает false
30 Записывает в *OutMetalDevice значение GetIMetalDynamicRHI()->RHIGetDevice()
31 Возвращает true
```

<a id="sym-438380"></a>

## FElectraDecodersPlatformResourcesApple::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/AppleElectraDecodersPlatformResources.cpp, строка 34 · function

```
FElectraDecodersPlatformResourcesApple::IDecoderPlatformResource * FElectraDecodersPlatformResourcesApple::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-438381"></a>

## FElectraDecodersPlatformResourcesApple::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/AppleElectraDecodersPlatformResources.cpp, строка 39 · function

```
void FElectraDecodersPlatformResourcesApple::ReleasePlatformVideoResource(void * InOwnerHandle,FElectraDecodersPlatformResourcesApple::IDecoderPlatformResource * InHandleToRelease)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-438382"></a>

## FElectraDecodersPlatformResourcesApple::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/AppleElectraDecodersPlatformResources.cpp, строка 43 · function

```
bool FElectraDecodersPlatformResourcesApple::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,FElectraDecodersPlatformResourcesApple::IDecoderPlatformResource * InPlatformResource)
```

AST · строки 43–127

```
45 Если (!InOutTextureSampleToSetup.IsValid() || !InDecoderOutput.IsValid() || !InOutBufferPropertes.IsValid())
47   Записывает в OutErrorMessage значение TEXT("Bad parameter")
48   Возвращает false
51 Объявляет — TMap<FString, FVariant> ExtraValues;
52 Вызывает InDecoderOutput->GetExtraValues(ExtraValues)
54 Объявляет — FElectraVideoDecoderOutputCropValues Crop = InDecoderOutput->GetCropValues();
55 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Width, Electra::FVariantValue((int64)InDecoderOutput->GetWidth()))
56 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Height, Electra::FVariantValue((int64)InDecoderOutput->GetHeight()))
57 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropLeft, Electra::FVariantValue((int64)Crop.Left))
58 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropRight, Electra::FVariantValue((int64)Crop.Right))
59 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropTop, Electra::FVariantValue((int64)Crop.Top))
60 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropBottom, Electra::FVariantValue((int64)Crop.Bottom))
61 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectRatio, Electra::FVariantValue((double)InDecoderOutput->GetAspectRatioW() / (double)InDecoderOutput->GetAspectRatioH()))
62 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectW, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioW()))
63 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectH, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioH()))
64 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSNumerator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateNumerator()))
65 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSDenominator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateDenominator()))
66 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64)InDecoderOutput->GetNumberOfBits()))
67 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelDataScale, Electra::FVariantValue((double)ElectraDecodersUtil::GetVariantValueSafeDouble(ExtraValues, TEXT("pix_datascale"), 1.0)))
69 Объявляет — IElectraDecoderVideoOutputImageBuffers* ImageBuffers = reinterpret_cast<IElectraDecoderVideoOutputImageBuffers*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::ImageBuffers));
70 Если (ImageBuffers && ImageBuffers->GetNumberOfBuffers() == 1)
72   Объявляет — EPixelFormat PixFmt = ImageBuffers->GetBufferFormatByIndex(0);
73   Объявляет — EElectraTextureSamplePixelEncoding PixEnc = ImageBuffers->GetBufferEncodingByIndex(0);
74   Объявляет — int32 Pitch = ImageBuffers->GetBufferPitchByIndex(0);
75   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)PixFmt))
76   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelEncoding, Electra::FVariantValue((int64)PixEnc))
77   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
79   Вызывает InOutTextureSampleToSetup->InitializeCommon(*InOutBufferPropertes)
81   Объявляет — bool bIsValid = false;
82   Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> ColorBuffer = ImageBuffers->GetBufferDataByIndex(0);
83   Если (ColorBuffer.IsValid() && ColorBuffer->Num())
88     Объявляет — int32 Width = InDecoderOutput->GetDecodedWidth();
89     Объявляет — int32 Height = InDecoderOutput->GetDecodedHeight();
91     Записывает в InOutTextureSampleToSetup->Buffer значение MoveTemp(ColorBuffer)
92     Записывает в InOutTextureSampleToSetup->Stride значение Pitch
93     Вызывает InOutTextureSampleToSetup->SetDim(FIntPoint(Width, Height))
94     Записывает в bIsValid значение true
96   Иначе
101     Объявляет — CVImageBufferRef ImageBuffer = static_cast<CVImageBufferRef>(ImageBuffers->GetBufferTextureByIndex(0));
102     Если (ImageBuffer != nullptr)
104       Если (InOutTextureSampleToSetup->ImageBufferRef)
106         Вызывает CFRelease(InOutTextureSampleToSetup->ImageBufferRef)
108       Записывает в InOutTextureSampleToSetup->ImageBufferRef значение ImageBuffer
109       Вызывает CFRetain(InOutTextureSampleToSetup->ImageBufferRef)
110       Записывает в InOutTextureSampleToSetup->Stride значение CVPixelBufferGetBytesPerRow(InOutTextureSampleToSetup->ImageBufferRef)
111       Записывает в bIsValid значение true
115   Если (bIsValid)
117     Если (!InOutTextureSampleToSetup->FinishInitialization())
119       Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromBuffer(): Unsupported pixel format encoding"))
120       Возвращает false
122     Возвращает true
125 Записывает в OutErrorMessage значение TEXT("Unhandled decoder output format")
126 Возвращает false
```

<a id="sym-438383"></a>

## FPlatformElectraDecodersApple::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.cpp, строка 17 · function

```
void FPlatformElectraDecodersApple::Startup()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-438384"></a>

## FPlatformElectraDecodersApple::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.cpp, строка 21 · function

```
void FPlatformElectraDecodersApple::Shutdown()
```

Передаёт управление PlatformElectraDecodersApple::Factories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает PlatformElectraDecodersApple::Factories.Empty()
```

<a id="sym-438385"></a>

## FPlatformElectraDecodersApple::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.cpp, строка 26 · function

```
void FPlatformElectraDecodersApple::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

AST · строки 26–47

```
28 Вызывает check(InCodecFactoryToRegisterWith)
29 Если (InCodecFactoryToRegisterWith)
31   Объявляет — auto RegisterFactory = [&](TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory) -> void { if (InFactory.IsValid()) { PlatformElectraDecodersApple::Factories.Emplace(InFactory); InCodecFactoryToRegisterWith->AddCodecFactory(InFactory); } };
41   Вызывает RegisterFactory(FH264VideoDecoderApple::CreateFactory())
43   Вызывает RegisterFactory(FH265VideoDecoderApple::CreateFactory())
45   Вызывает RegisterFactory(FAACAudioDecoderApple::CreateFactory())
```

<a id="sym-438386"></a>

## FPlatformElectraDecodersApple::RegisterWithCodecFactory::__anon59f4e3190102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.cpp, строка 32 · function

```
void FPlatformElectraDecodersApple::RegisterWithCodecFactory::__anon59f4e3190102(TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory)
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [&]
33 Если (InFactory.IsValid())
35   Вызывает PlatformElectraDecodersApple::Factories.Emplace(InFactory)
36   Вызывает InCodecFactoryToRegisterWith->AddCodecFactory(InFactory)
```

<a id="sym-438387"></a>

## FPlatformElectraDecodersApple::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.h, строка 14 · prototype

```
void FPlatformElectraDecodersApple::Startup()
```

[Разбор связанной реализации](symbols-0439.md#sym-438383)

<a id="sym-438388"></a>

## FPlatformElectraDecodersApple::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.h, строка 15 · prototype

```
void FPlatformElectraDecodersApple::Shutdown()
```

[Разбор связанной реализации](symbols-0439.md#sym-438384)

<a id="sym-438389"></a>

## FPlatformElectraDecodersApple::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/ApplePlatformElectraDecoders.h, строка 16 · prototype

```
void FPlatformElectraDecodersApple::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

[Разбор связанной реализации](symbols-0439.md#sym-438385)

<a id="sym-438390"></a>

## FAACAudioDecoderFactoryApple::~FAACAudioDecoderFactoryApple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 14 · function

```
FAACAudioDecoderFactoryApple::~FAACAudioDecoderFactoryApple()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-438391"></a>

## FAACAudioDecoderFactoryApple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 17 · function

```
void FAACAudioDecoderFactoryApple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraAudioDecoderAAC_Apple::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IElectraAudioDecoderAAC_Apple::GetConfigurationOptions(OutOptions)
```

<a id="sym-438392"></a>

## FAACAudioDecoderFactoryApple::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 22 · function

```
int32 FAACAudioDecoderFactoryApple::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST с фрагментами · строки 22–55

```
24 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
26   Возвращает 0
28 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('m','p','4','a'))
30   Возвращает 0
33 Объявляет — const Electra::FCodecTypeFormat::FAudio& ai = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FAudio>();
34 Если (ai.ObjectType.IsType<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
37   Объявляет — const Electra::FCodecTypeFormat::FAudio::FMPEGObjectType& OT(ai.ObjectType.Get<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>());
38   Если (OT.ObjectType != 0x40 || (OT.AudioObjectType != 2 && OT.AudioObjectType != 5 && OT.AudioObjectType != 29))
40     Возвращает 0
44 Если (!(ai.NumChannels <= 8 && ( ai.ChannelConfiguration == 0 || // unspecified ai.ChannelConfiguration == 1 || // Mono ai.ChannelConfiguration == 2 || // Stereo ai.ChannelConfiguration == 3 || // L/C/R ai.ChannelConfiguration == 6 || // 5.1 ai.ChannelConfiguration == 12)))
52   Возвращает 0
54 Возвращает 1
```

<a id="sym-438393"></a>

## FAACAudioDecoderFactoryApple::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 57 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAACAudioDecoderFactoryApple::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 57–60

```
59 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? IElectraAudioDecoderAAC_Apple::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-438394"></a>

## FAACAudioDecoderFactoryApple::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 63 · function

```
const IProviderInformation & FAACAudioDecoderFactoryApple::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 63–64

```
64 Возвращает *this
```

<a id="sym-438395"></a>

## FAACAudioDecoderFactoryApple::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 65 · function

```
FString FAACAudioDecoderFactoryApple::GetName() const
```

AST · строки 65–66

```
66 Возвращает FString(TEXT("Audio Toolbox"))
```

<a id="sym-438396"></a>

## FAACAudioDecoderFactoryApple::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 67 · function

```
FString FAACAudioDecoderFactoryApple::GetVersion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает FString()
```

<a id="sym-438397"></a>

## FAACAudioDecoderFactoryApple::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 69 · function

```
FString FAACAudioDecoderFactoryApple::GetImplementation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает FString()
```

<a id="sym-438398"></a>

## FAACAudioDecoderFactoryApple::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 71 · function

```
FString FAACAudioDecoderFactoryApple::GetVendor() const
```

AST · строки 71–72

```
72 Возвращает (FString(TEXT("Apple")))
```

<a id="sym-438399"></a>

## FAACAudioDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.cpp, строка 76 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderApple::CreateFactory()
```

AST · строки 76–79

```
78 Возвращает MakeShared<FAACAudioDecoderFactoryApple, ESPMode::ThreadSafe>()
```

<a id="sym-438400"></a>

## FAACAudioDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AAC_AudioDecoder_Apple.h, строка 15 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderApple::CreateFactory()
```

[Разбор связанной реализации](symbols-0439.md#sym-438399)

<a id="sym-438401"></a>

## FElectraAudioDecoderOutputAAC_Apple::~FElectraAudioDecoderOutputAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 28 · function

```
FElectraAudioDecoderOutputAAC_Apple::~FElectraAudioDecoderOutputAAC_Apple()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FMemory::Free(Buffer)
```

<a id="sym-438402"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 33 · function

```
FTimespan FElectraAudioDecoderOutputAAC_Apple::GetPTS() const
```

AST · строки 33–34

```
34 Возвращает PTS
```

<a id="sym-438403"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 35 · function

```
uint64 FElectraAudioDecoderOutputAAC_Apple::GetUserValue() const
```

AST · строки 35–36

```
36 Возвращает UserValue
```

<a id="sym-438404"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetNumChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 38 · function

```
int32 FElectraAudioDecoderOutputAAC_Apple::GetNumChannels() const
```

AST · строки 38–39

```
39 Возвращает NumChannels
```

<a id="sym-438405"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetSampleRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 40 · function

```
int32 FElectraAudioDecoderOutputAAC_Apple::GetSampleRate() const
```

AST · строки 40–41

```
41 Возвращает SampleRate
```

<a id="sym-438406"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetNumFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 42 · function

```
int32 FElectraAudioDecoderOutputAAC_Apple::GetNumFrames() const
```

AST · строки 42–43

```
43 Возвращает NumFrames
```

<a id="sym-438407"></a>

## FElectraAudioDecoderOutputAAC_Apple::IsInterleaved

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 44 · function

```
bool FElectraAudioDecoderOutputAAC_Apple::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–45

```
45 Возвращает true
```

<a id="sym-438408"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetChannelPosition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 46 · function

```
EChannelPosition FElectraAudioDecoderOutputAAC_Apple::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 46–47

```
47 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-438409"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetSampleFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 48 · function

```
ESampleFormat FElectraAudioDecoderOutputAAC_Apple::GetSampleFormat() const
```

AST · строки 48–49

```
49 Возвращает ESampleFormat::Float
```

<a id="sym-438410"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetBytesPerSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 50 · function

```
int32 FElectraAudioDecoderOutputAAC_Apple::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–51

```
51 Возвращает sizeof(float)
```

<a id="sym-438411"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetBytesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 52 · function

```
int32 FElectraAudioDecoderOutputAAC_Apple::GetBytesPerFrame() const
```

AST · строки 52–53

```
53 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-438412"></a>

## FElectraAudioDecoderOutputAAC_Apple::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 54 · function

```
const void * FElectraAudioDecoderOutputAAC_Apple::GetData(int32 InChannelNumber) const
```

AST · строки 54–55

```
55 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber : nullptr
```

<a id="sym-438413"></a>

## FElectraAudioDecoderAAC_Apple::FElectraAudioDecoderAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 76 · prototype

```
FElectraAudioDecoderAAC_Apple::FElectraAudioDecoderAAC_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438444)

<a id="sym-438414"></a>

## FElectraAudioDecoderAAC_Apple::~FElectraAudioDecoderAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 77 · prototype

```
FElectraAudioDecoderAAC_Apple::~FElectraAudioDecoderAAC_Apple()
```

[Разбор связанной реализации](symbols-0439.md#sym-438445)

<a id="sym-438415"></a>

## FElectraAudioDecoderAAC_Apple::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 79 · function

```
IElectraDecoder::EType FElectraAudioDecoderAAC_Apple::GetType() const
```

AST · строки 79–80

```
80 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-438416"></a>

## FElectraAudioDecoderAAC_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 82 · prototype

```
void FElectraAudioDecoderAAC_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438447)

<a id="sym-438417"></a>

## FElectraAudioDecoderAAC_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 84 · prototype

```
FError FElectraAudioDecoderAAC_Apple::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438448)

<a id="sym-438418"></a>

## FElectraAudioDecoderAAC_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 86 · prototype

```
void FElectraAudioDecoderAAC_Apple::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438449)

<a id="sym-438419"></a>

## FElectraAudioDecoderAAC_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 87 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438450)

<a id="sym-438420"></a>

## FElectraAudioDecoderAAC_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 88 · prototype

```
bool FElectraAudioDecoderAAC_Apple::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438451)

<a id="sym-438421"></a>

## FElectraAudioDecoderAAC_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 90 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438452)

<a id="sym-438422"></a>

## FElectraAudioDecoderAAC_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 91 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Apple::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438454)

<a id="sym-438423"></a>

## FElectraAudioDecoderAAC_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 92 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Apple::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438455)

<a id="sym-438424"></a>

## FElectraAudioDecoderAAC_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 93 · prototype

```
EOutputStatus FElectraAudioDecoderAAC_Apple::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438456)

<a id="sym-438425"></a>

## FElectraAudioDecoderAAC_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 94 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Apple::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438457)

<a id="sym-438426"></a>

## FElectraAudioDecoderAAC_Apple::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 96 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Apple::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–97

```
97 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-438427"></a>

## FElectraAudioDecoderAAC_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 99 · prototype

```
void FElectraAudioDecoderAAC_Apple::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438458)

<a id="sym-438428"></a>

## FElectraAudioDecoderAAC_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 100 · prototype

```
void FElectraAudioDecoderAAC_Apple::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438459)

<a id="sym-438429"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FAudioConverterInstance

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 105 · function

```
FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FAudioConverterInstance()
```

AST · строки 105–112

```
107 Записывает в ConverterRef значение nullptr
108 Записывает в InputDescr значение {}
109 Записывает в OutputDescr значение {}
110 Записывает в PacketDescr значение {}
111 Записывает в NumDecodedSamplesPerBlock значение 0
```

<a id="sym-438430"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FWorkData::FWorkData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 115 · function

```
FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FWorkData::FWorkData()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Clear()
```

<a id="sym-438431"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FWorkData::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 119 · function

```
void FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::FWorkData::Clear()
```

AST · строки 119–124

```
121 Записывает в InputData значение nullptr
122 Записывает в InputSize значение 0
123 Записывает в InputConsumed значение 0
```

<a id="sym-438432"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::AudioToolbox_ComplexInputCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 137 · prototype

```
OSStatus FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::AudioToolbox_ComplexInputCallback(AudioConverterRef InAudioConverter,UInt32 * InOutNumberDataPackets,AudioBufferList * InOutData,AudioStreamPacketDescription ** OutDataPacketDescription)
```

[Разбор связанной реализации](symbols-0439.md#sym-438441)

Комментарий исходника

```
Methods for Audio Toolbox
```

<a id="sym-438433"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::_AudioToolbox_ComplexInputCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 138 · function

```
OSStatus FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::_AudioToolbox_ComplexInputCallback(AudioConverterRef InAudioConverter,UInt32 * InOutNumberDataPackets,AudioBufferList * InOutData,AudioStreamPacketDescription ** OutDataPacketDescription,void * InUserData)
```

AST · строки 138–141

```
140 Возвращает static_cast<FElectraAudioDecoderAAC_Apple::FAudioConverterInstance*>(InUserData)->AudioToolbox_ComplexInputCallback(InAudioConverter, InOutNumberDataPackets, InOutData, OutDataPacketDescription)
```

<a id="sym-438434"></a>

## FElectraAudioDecoderAAC_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 157 · prototype

```
bool FElectraAudioDecoderAAC_Apple::PostError(OSStatus ApiReturnValue,FString Message,int32 Code)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 345](symbols-0439.md#sym-438449) · [строка 451](symbols-0439.md#sym-438452) · [строка 568](symbols-0439.md#sym-438456) · [строка 660](symbols-0439.md#sym-438461)

<a id="sym-438435"></a>

## FElectraAudioDecoderAAC_Apple::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 159 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Apple::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438446)

<a id="sym-438436"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 161 · prototype

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438461)

<a id="sym-438437"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 162 · prototype

```
void FElectraAudioDecoderAAC_Apple::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438464)

<a id="sym-438438"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 163 · prototype

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438462)

<a id="sym-438439"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 164 · prototype

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderFlush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438463)

<a id="sym-438440"></a>

## FElectraAudioDecoderAAC_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 166 · prototype

```
bool FElectraAudioDecoderAAC_Apple::ConvertDecoderOutput(int32 InNumSamplesProduced)
```

[Разбор связанной реализации](symbols-0439.md#sym-438465)

<a id="sym-438441"></a>

## FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::AudioToolbox_ComplexInputCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 213 · function

```
OSStatus FElectraAudioDecoderAAC_Apple::FAudioConverterInstance::AudioToolbox_ComplexInputCallback(AudioConverterRef InAudioConverter,UInt32 * InOutNumberDataPackets,AudioBufferList * InOutData,AudioStreamPacketDescription ** OutDataPacketDescription)
```

Границы Ctags · строки 213–263

```
216 Если (WorkData.InputData)
218   Если (WorkData.InputSize)
220     Если (InOutNumberDataPackets)
222       Записывает в *InOutNumberDataPackets значение 1
223       Записывает в InOutData->mNumberBuffers значение 1
224       Записывает в InOutData->mBuffers[0].mData значение WorkData.InputData
225       Записывает в InOutData->mBuffers[0].mDataByteSize значение WorkData.InputSize
227       Если (OutDataPacketDescription)
229         Записывает в *OutDataPacketDescription значение &PacketDescr
230         Записывает в PacketDescr.mStartOffset значение 0
231         Записывает в PacketDescr.mVariableFramesInPacket значение 0
232         Записывает в PacketDescr.mDataByteSize значение WorkData.InputSize
234       Записывает в WorkData.InputConsumed значение WorkData.InputSize
235       Записывает в WorkData.InputData значение nullptr
236       Записывает в WorkData.InputSize значение 0
239   Иначе
241     Если (InOutNumberDataPackets)
243       Записывает в *InOutNumberDataPackets значение 0
245     Если (OutDataPacketDescription)
247       Записывает в *OutDataPacketDescription значение &PacketDescr
248       Записывает в PacketDescr.mStartOffset значение 0
249       Записывает в PacketDescr.mVariableFramesInPacket значение 0
250       Записывает в PacketDescr.mDataByteSize значение 0
253   Возвращает 0
255 Иначе
260   Записывает в *InOutNumberDataPackets значение 0
261   Возвращает MAGIC_INSUFFICIENT_INPUT_MARKER
```

<a id="sym-438442"></a>

## IElectraAudioDecoderAAC_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 265 · function

```
void IElectraAudioDecoderAAC_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutFeatures)
```

AST · строки 265–267

```
266 Пустое тело функции.
```

<a id="sym-438443"></a>

## IElectraAudioDecoderAAC_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 269 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 269–273

```
271 Объявляет — TSharedPtr<FElectraAudioDecoderAAC_Apple, ESPMode::ThreadSafe> New = MakeShared<FElectraAudioDecoderAAC_Apple>(InCodecFormat, InAdditionalOptions);
272 Возвращает New
```

<a id="sym-438444"></a>

## FElectraAudioDecoderAAC_Apple::FElectraAudioDecoderAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 276 · function

```
FElectraAudioDecoderAAC_Apple::FElectraAudioDecoderAAC_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 276–292

```
278 Если (InCodecFormat.CSD.Num())
280   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord = MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>();
281   Если (NewConfigRecord->Parse(InCodecFormat.CSD))
283     Записывает в ConfigRecord значение MoveTemp(NewConfigRecord)
287 Записывает в PCMBufferSize значение 2048 * FElectraAudioDecoderOutputAAC_Apple::kMaxChannels * sizeof(float)
289 Обновляет PCMBufferSize операцией *= с 4
290 Записывает в PCMBuffer значение (float*)FMemory::Malloc(PCMBufferSize)
291 Записывает в NumSamplesInPCMBuffer значение 0
```

<a id="sym-438445"></a>

## FElectraAudioDecoderAAC_Apple::~FElectraAudioDecoderAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 295 · function

```
FElectraAudioDecoderAAC_Apple::~FElectraAudioDecoderAAC_Apple()
```

AST · строки 295–303

```
298 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
300 Вызывает Close()
302 Вызывает FMemory::Free(PCMBuffer)
```

<a id="sym-438446"></a>

## FElectraAudioDecoderAAC_Apple::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 306 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Apple::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 306–324

```
308 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
309 Если (SidebandData.Num())
311   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord;
312   Записывает в NewConfigRecord значение MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>()
313   Если (NewConfigRecord->ParseFrom(SidebandData.GetData(), SidebandData.Num()))
315     Возвращает NewConfigRecord
317   Иначе
319     Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
320     Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
323 Возвращает nullptr
```

<a id="sym-438447"></a>

## FElectraAudioDecoderAAC_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 327 · function

```
void FElectraAudioDecoderAAC_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

AST · строки 327–332

```
329 Ветка препроцессора — #if PLATFORM_IOS
330   Вызывает OutFeatures.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
```

<a id="sym-438448"></a>

## FElectraAudioDecoderAAC_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 335 · function

```
IElectraDecoder::FError FElectraAudioDecoderAAC_Apple::GetError() const
```

AST · строки 335–338

```
337 Возвращает LastError
```

<a id="sym-438449"></a>

## FElectraAudioDecoderAAC_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 341 · function

```
void FElectraAudioDecoderAAC_Apple::Close()
```

AST · строки 341–346

```
343 Вызывает ResetToCleanStart()
345 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438450"></a>

## FElectraAudioDecoderAAC_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 348 · function

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 348–351

```
350 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-438451"></a>

## FElectraAudioDecoderAAC_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 353 · function

```
bool FElectraAudioDecoderAAC_Apple::ResetToCleanStart()
```

AST · строки 353–368

```
355 Если (DecoderInstance)
357   Вызывает InternalDecoderFlush()
359 Вызывает InternalDecoderDestroy()
361 Вызывает ConfigRecord.Reset()
362 Вызывает InDecoderInput.Empty()
363 Вызывает CurrentOutput.Reset()
364 Записывает в DecodeState значение EDecodeState::Decoding
365 Записывает в NumSamplesInPCMBuffer значение 0
367 Возвращает !LastError.IsSet()
```

<a id="sym-438452"></a>

## FElectraAudioDecoderAAC_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 371 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 371–472

```
374 Если (LastError.IsSet())
376   Возвращает IElectraDecoder::EDecoderError::Error
380 Если (DecodeState == EDecodeState::Draining || DecodeState == EDecodeState::Drained)
382   Возвращает IElectraDecoder::EDecoderError::EndOfData
387 Если (CurrentOutput.IsValid())
389   Возвращает IElectraDecoder::EDecoderError::NoBuffer
393 Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) != EElectraDecoderFlags::None)
395   Вызывает ConfigRecord.Reset()
396   Вызывает InternalDecoderDestroy()
400 Если (!ConfigRecord.IsValid())
402   Записывает в ConfigRecord значение GetCSDFromOptions(InAdditionalOptions)
403   Если (!ConfigRecord.IsValid())
405     Возвращает IElectraDecoder::EDecoderError::Error
410 Если (DecoderInstance == nullptr && !InternalDecoderCreate())
412   Возвращает IElectraDecoder::EDecoderError::Error
416 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
419   Объявляет — FDecoderInput In;
420   Записывает в In.AdditionalOptions значение InAdditionalOptions
421   Записывает в In.AccessUnit значение InInputAccessUnit
422   Вызывает InDecoderInput.Emplace(MoveTemp(In))
423   Вызывает InDecoderInput.Sort([](const FDecoderInput& e1, const FDecoderInput& e2) { return e1.AccessUnit.PTS < e2.AccessUnit.PTS; })
428   Объявляет — uint32 NumberOfChannels = DecoderInstance->OutputDescr.mChannelsPerFrame;
429   Объявляет — uint32 SamplingRate = DecoderInstance->InputDescr.mSampleRate;
431   Вызывает DecoderInstance->WorkData.Clear()
432   Записывает в DecoderInstance->WorkData.InputData значение const_cast<void*>(InInputAccessUnit.Data)
433   Записывает в DecoderInstance->WorkData.InputSize значение InInputAccessUnit.DataSize
434   Цикл с условием — while(1)
436     Объявляет — float* CurrentOutputBufferAddr = PCMBuffer + NumSamplesInPCMBuffer * NumberOfChannels;
437     Объявляет — int32 CurrentOutputBufferAvailSize = PCMBufferSize - NumSamplesInPCMBuffer * NumberOfChannels * sizeof(float);
439     Объявляет — AudioBuffer OutputBuffer;
440     Объявляет — AudioBufferList OutputBufferList;
441     Записывает в OutputBuffer.mNumberChannels значение NumberOfChannels
442     Записывает в OutputBuffer.mDataByteSize значение CurrentOutputBufferAvailSize
443     Записывает в OutputBuffer.mData значение CurrentOutputBufferAddr
444     Записывает в OutputBufferList.mNumberBuffers значение 1
445     Записывает в OutputBufferList.mBuffers[0] значение OutputBuffer
447     Объявляет — UInt32 InOutPacketSize = (UInt32)DecoderInstance->NumDecodedSamplesPerBlock;
448     Объявляет — OSStatus Result = AudioConverterFillComplexBuffer(DecoderInstance->ConverterRef, FAudioConverterInstance::_AudioToolbox_ComplexInputCallback, DecoderInstance, &InOutPacketSize, &OutputBufferList, nullptr);
449     Если (Result != 0 && Result != MAGIC_INSUFFICIENT_INPUT_MARKER)
451       Вызывает PostError(Result, "Failed to decode", ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
452       Возвращает IElectraDecoder::EDecoderError::Error
455     Если (InOutPacketSize)
457       Обновляет NumSamplesInPCMBuffer операцией += с InOutPacketSize
459       Если (InOutPacketSize * NumberOfChannels * sizeof(float) > CurrentOutputBufferAvailSize)
461         Вызывает PostError(0, "Output buffer not large enough", ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
462         Возвращает IElectraDecoder::EDecoderError::Error
465     Если (InOutPacketSize == 0 || Result == MAGIC_INSUFFICIENT_INPUT_MARKER)
467       Выходит из ближайшего цикла или switch — break;
471 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438453"></a>

## FElectraAudioDecoderAAC_Apple::DecodeAccessUnit::__anon6d50276b0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 424 · function

```
FElectraAudioDecoderAAC_Apple::DecodeAccessUnit::__anon6d50276b0202(const FDecoderInput& e1, const FDecoderInput& e2)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — []
425 Возвращает e1.AccessUnit.PTS < e2.AccessUnit.PTS
```

<a id="sym-438454"></a>

## FElectraAudioDecoderAAC_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 475 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Apple::SendEndOfData()
```

AST · строки 475–498

```
478 Если (LastError.IsSet())
480   Возвращает IElectraDecoder::EDecoderError::Error
484 Если (DecodeState == EDecodeState::Draining || DecodeState == EDecodeState::Drained)
486   Возвращает IElectraDecoder::EDecoderError::EndOfData
489 Если (DecoderInstance)
491   Если (!InternalDecoderDrain())
493     Возвращает IElectraDecoder::EDecoderError::Error
495   Записывает в DecodeState значение EDecodeState::Draining
497 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438455"></a>

## FElectraAudioDecoderAAC_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 501 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Apple::Flush()
```

AST · строки 501–520

```
504 Если (LastError.IsSet())
506   Возвращает IElectraDecoder::EDecoderError::Error
508 Если (DecoderInstance)
510   Если (!InternalDecoderFlush())
512     Возвращает IElectraDecoder::EDecoderError::Error
514   Записывает в DecodeState значение EDecodeState::Decoding
515   Вызывает InDecoderInput.Empty()
516   Вызывает CurrentOutput.Reset()
517   Записывает в NumSamplesInPCMBuffer значение 0
519 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438456"></a>

## FElectraAudioDecoderAAC_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 523 · function

```
IElectraDecoder::EOutputStatus FElectraAudioDecoderAAC_Apple::HaveOutput()
```

AST · строки 523–608

```
526 Если (LastError.IsSet())
528   Возвращает IElectraDecoder::EOutputStatus::Error
531 Если (CurrentOutput.IsValid())
533   Возвращает IElectraDecoder::EOutputStatus::Available
536 Если (!DecoderInstance)
538   Возвращает IElectraDecoder::EOutputStatus::NeedInput
542 Если (DecodeState == EDecodeState::Draining)
544   Объявляет — uint8 NoInput[16] = {0};
545   Объявляет — uint32 NumberOfChannels = DecoderInstance->OutputDescr.mChannelsPerFrame;
546   Объявляет — uint32 SamplingRate = DecoderInstance->InputDescr.mSampleRate;
548   Вызывает DecoderInstance->WorkData.Clear()
549   Записывает в DecoderInstance->WorkData.InputData значение NoInput
550   Записывает в DecoderInstance->WorkData.InputSize значение 0
551   Цикл с условием — while(1)
553     Объявляет — float* CurrentOutputBufferAddr = PCMBuffer + NumSamplesInPCMBuffer * NumberOfChannels;
554     Объявляет — int32 CurrentOutputBufferAvailSize = PCMBufferSize - NumSamplesInPCMBuffer * NumberOfChannels * sizeof(float);
556     Объявляет — AudioBuffer OutputBuffer;
557     Объявляет — AudioBufferList OutputBufferList;
558     Записывает в OutputBuffer.mNumberChannels значение NumberOfChannels
559     Записывает в OutputBuffer.mDataByteSize значение CurrentOutputBufferAvailSize
560     Записывает в OutputBuffer.mData значение CurrentOutputBufferAddr
561     Записывает в OutputBufferList.mNumberBuffers значение 1
562     Записывает в OutputBufferList.mBuffers[0] значение OutputBuffer
564     Объявляет — UInt32 InOutPacketSize = (UInt32)DecoderInstance->NumDecodedSamplesPerBlock;
565     Объявляет — OSStatus Result = AudioConverterFillComplexBuffer(DecoderInstance->ConverterRef, FAudioConverterInstance::_AudioToolbox_ComplexInputCallback, DecoderInstance, &InOutPacketSize, &OutputBufferList, nullptr);
566     Если (Result != 0 && Result != MAGIC_INSUFFICIENT_INPUT_MARKER)
568       Вызывает PostError(Result, "Failed to drain decoder", ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
569       Возвращает IElectraDecoder::EOutputStatus::Error
572     Если (InOutPacketSize)
574       Обновляет NumSamplesInPCMBuffer операцией += с InOutPacketSize
576       Если (InOutPacketSize * NumberOfChannels * sizeof(float) > CurrentOutputBufferAvailSize)
578         Вызывает PostError(0, "Output buffer not large enough", ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
579         Возвращает IElectraDecoder::EOutputStatus::Error
582     Если (InOutPacketSize == 0 || Result == MAGIC_INSUFFICIENT_INPUT_MARKER)
584       Выходит из ближайшего цикла или switch — break;
587   Записывает в DecodeState значение EDecodeState::Drained
591 Если (NumSamplesInPCMBuffer >= DecoderInstance->NumDecodedSamplesPerBlock)
593   Возвращает ConvertDecoderOutput(DecoderInstance->NumDecodedSamplesPerBlock) ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
595 Иначе
595   Если (DecodeState == EDecodeState::Drained)
597     Если (NumSamplesInPCMBuffer)
599       Возвращает ConvertDecoderOutput(DecoderInstance->NumDecodedSamplesPerBlock) ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
601     Вызывает InDecoderInput.Empty()
602     Вызывает InternalDecoderFlush()
603     Записывает в DecodeState значение EDecodeState::Decoding
604     Возвращает IElectraDecoder::EOutputStatus::EndOfData
607 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438457"></a>

## FElectraAudioDecoderAAC_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 611 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Apple::GetOutput()
```

AST · строки 611–616

```
613 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
614 Вызывает CurrentOutput.Reset()
615 Возвращает Out
```

<a id="sym-438458"></a>

## FElectraAudioDecoderAAC_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 619 · function

```
void FElectraAudioDecoderAAC_Apple::Suspend()
```

AST · строки 619–621

```
620 Пустое тело функции.
```

<a id="sym-438459"></a>

## FElectraAudioDecoderAAC_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 624 · function

```
void FElectraAudioDecoderAAC_Apple::Resume()
```

AST · строки 624–626

```
625 Пустое тело функции.
```

<a id="sym-438460"></a>

## FElectraAudioDecoderAAC_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 629 · function

```
bool FElectraAudioDecoderAAC_Apple::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 629–635

```
631 Записывает в LastError.Code значение Code
632 Записывает в LastError.SdkCode значение ApiReturnValue
633 Записывает в LastError.Message значение MoveTemp(Message)
634 Возвращает false
```

<a id="sym-438461"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 638 · function

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderCreate()
```

AST · строки 638–663

```
640 Записывает в DecoderInstance значение new FAudioConverterInstance
642 Вызывает FMemory::Memzero(DecoderInstance->InputDescr)
643 Записывает в DecoderInstance->InputDescr.mSampleRate значение ConfigRecord->ExtSamplingFrequency ? ConfigRecord->ExtSamplingFrequency : ConfigRecord->SamplingRate
644 Записывает в DecoderInstance->InputDescr.mFormatID значение ConfigRecord->PSSignal > 0 ? kAudioFormatMPEG4AAC_HE_V2 : ConfigRecord->SBRSignal > 0 ? kAudioFormatMPEG4AAC_HE : kAudioFormatMPEG4AAC
645 Записывает в DecoderInstance->InputDescr.mFormatFlags значение DecoderInstance->InputDescr.mFormatID == kAudioFormatMPEG4AAC ? kMPEG4Object_AAC_LC : kMPEG4Object_AAC_SBR
646 Записывает в DecoderInstance->InputDescr.mFramesPerPacket значение DecoderInstance->InputDescr.mFormatID == kAudioFormatMPEG4AAC ? 1024 : 2048
648 Записывает в DecoderInstance->NumDecodedSamplesPerBlock значение DecoderInstance->InputDescr.mFramesPerPacket
650 Записывает в DecoderInstance->InputDescr.mChannelsPerFrame значение ConfigRecord->PSSignal > 0 ? 2 : NumChannelsForConfig[ConfigRecord->ChannelConfiguration]
653 Вызывает FMemory::Memzero(DecoderInstance->OutputDescr)
654 Вызывает FillOutASBDForLPCM(DecoderInstance->OutputDescr, DecoderInstance->InputDescr.mSampleRate, DecoderInstance->InputDescr.mChannelsPerFrame, 32, 32, true, false, false)
656 Объявляет — OSStatus Result = AudioConverterNew(&DecoderInstance->InputDescr, &DecoderInstance->OutputDescr, &DecoderInstance->ConverterRef);
657 Если (Result)
659   Вызывает InternalDecoderDestroy()
660   Возвращает PostError(Result, "Failed to create decoder", ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
662 Возвращает true
```

<a id="sym-438462"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 666 · function

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderDrain()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 666–670

```
669 Возвращает true
```

<a id="sym-438463"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 673 · function

```
bool FElectraAudioDecoderAAC_Apple::InternalDecoderFlush()
```

AST · строки 673–684

```
675 Если (DecoderInstance)
677   Объявляет — OSStatus Result = 0;
678   Если (DecoderInstance->ConverterRef)
680     Записывает в Result значение AudioConverterReset(DecoderInstance->ConverterRef)
683 Возвращает true
```

<a id="sym-438464"></a>

## FElectraAudioDecoderAAC_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 687 · function

```
void FElectraAudioDecoderAAC_Apple::InternalDecoderDestroy()
```

AST · строки 687–703

```
689 Если (DecoderInstance)
691   Объявляет — OSStatus Result = 0;
692   Если (DecoderInstance->ConverterRef)
694     Записывает в Result значение AudioConverterReset(DecoderInstance->ConverterRef)
695     Вызывает check(Result == 0)
696     Записывает в Result значение AudioConverterDispose(DecoderInstance->ConverterRef)
697     Вызывает check(Result == 0)
698     Записывает в DecoderInstance->ConverterRef значение nullptr
700   Операция — delete DecoderInstance
701   Записывает в DecoderInstance значение nullptr
```

<a id="sym-438465"></a>

## FElectraAudioDecoderAAC_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.cpp, строка 706 · function

```
bool FElectraAudioDecoderAAC_Apple::ConvertDecoderOutput(int32 InNumSamplesProduced)
```

AST · строки 706–747

```
710 Если (!InDecoderInput.Num())
712   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
713   Возвращает false
715 Объявляет — FDecoderInput MatchingInput = InDecoderInput[0];
716 Вызывает InDecoderInput.RemoveAt(0)
718 Объявляет — TSharedPtr<FElectraAudioDecoderOutputAAC_Apple, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraAudioDecoderOutputAAC_Apple>();
719 Записывает в NewOutput->PTS значение MatchingInput.AccessUnit.PTS
720 Записывает в NewOutput->UserValue значение MatchingInput.AccessUnit.UserValue
722 Объявляет — int32 NumberOfChannels = DecoderInstance->OutputDescr.mChannelsPerFrame;
723 Объявляет — int32 SamplingRate = DecoderInstance->InputDescr.mSampleRate;
725 Записывает в NewOutput->SampleRate значение SamplingRate
726 Записывает в NewOutput->NumChannels значение NumberOfChannels
727 Цикл — for(uint32 i=0; i<NewOutput->NumChannels; ++i)
729   Записывает в NewOutput->ChannelPositions[i] значение MostCommonChannelMapping[NewOutput->NumChannels-1][i]
731 Записывает в NewOutput->NumFrames значение InNumSamplesProduced
733 Записывает в NewOutput->Buffer значение (float*)FMemory::Malloc(NewOutput->NumFrames * NewOutput->NumChannels * sizeof(float))
734 Вызывает FMemory::Memcpy(NewOutput->Buffer, PCMBuffer, NewOutput->NumFrames * NewOutput->NumChannels * sizeof(float))
737 Объявляет — int32 NumRemainingSamples = NumSamplesInPCMBuffer - InNumSamplesProduced;
738 Если (NumRemainingSamples)
740   Объявляет — float* RemainderStart = PCMBuffer + NewOutput->NumFrames * NewOutput->NumChannels;
741   Вызывает FMemory::Memmove(PCMBuffer, RemainderStart, NumRemainingSamples * NewOutput->NumChannels * sizeof(float))
743 Записывает в NumSamplesInPCMBuffer значение NumRemainingSamples
745 Записывает в CurrentOutput значение MoveTemp(NewOutput)
746 Возвращает true
```

<a id="sym-438466"></a>

## IElectraAudioDecoderAAC_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.h, строка 12 · prototype

```
void IElectraAudioDecoderAAC_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438442)

<a id="sym-438467"></a>

## IElectraAudioDecoderAAC_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.h, строка 13 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438443)

<a id="sym-438468"></a>

## IElectraAudioDecoderAAC_Apple::~IElectraAudioDecoderAAC_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/aac/AudioDecoderAAC_Apple.h, строка 15 · prototype

```
IElectraAudioDecoderAAC_Apple::~IElectraAudioDecoderAAC_Apple()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438469"></a>

## FH264VideoDecoderFactoryApple::~FH264VideoDecoderFactoryApple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 14 · function

```
FH264VideoDecoderFactoryApple::~FH264VideoDecoderFactoryApple()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-438470"></a>

## FH264VideoDecoderFactoryApple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 17 · function

```
void FH264VideoDecoderFactoryApple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH264_Apple::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IElectraVideoDecoderH264_Apple::GetConfigurationOptions(OutOptions)
```

<a id="sym-438471"></a>

## FH264VideoDecoderFactoryApple::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 22 · function

```
int32 FH264VideoDecoderFactoryApple::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 22–66

```
24 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
26   Возвращает 0
28 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','3'))
30   Возвращает 0
32 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
33 Объявляет — const uint32 Width = vid.Width;
34 Объявляет — const uint32 Height = vid.Height;
35 Объявляет — double fps = vid.FrameRate.IsValid() ? vid.FrameRate.AsDecimal() : 0.0;
37 Объявляет — TArray<IElectraVideoDecoderH264_Apple::FSupportedConfiguration> Configs;
38 Вызывает IElectraVideoDecoderH264_Apple::PlatformGetSupportedConfigurations(Configs)
39 Объявляет — bool bSupported = false;
40 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
42   Объявляет — const IElectraVideoDecoderH264_Apple::FSupportedConfiguration& Cfg = Configs[i];
43   Если (Cfg.Profile == vid.Profile.Profile)
45     Если (vid.Profile.Level > Cfg.Level)
47       Переходит к следующей итерации — continue;
49     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
51       Переходит к следующей итерации — continue;
53     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
55       Переходит к следующей итерации — continue;
57     Если (Cfg.Num16x16Macroblocks && ((Align(Width, 16) * Align(Height, 16)) / 256) > Cfg.Num16x16Macroblocks)
59       Переходит к следующей итерации — continue;
61     Записывает в bSupported значение true
62     Выходит из ближайшего цикла или switch — break;
65 Возвращает bSupported ? 1 : 0
```

<a id="sym-438472"></a>

## FH264VideoDecoderFactoryApple::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 68 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH264VideoDecoderFactoryApple::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 68–71

```
70 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH264_Apple::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-438473"></a>

## FH264VideoDecoderFactoryApple::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 74 · function

```
const IProviderInformation & FH264VideoDecoderFactoryApple::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 74–75

```
75 Возвращает *this
```

<a id="sym-438474"></a>

## FH264VideoDecoderFactoryApple::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 76 · function

```
FString FH264VideoDecoderFactoryApple::GetName() const
```

AST · строки 76–77

```
77 Возвращает FString(TEXT("Video Toolbox"))
```

<a id="sym-438475"></a>

## FH264VideoDecoderFactoryApple::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 78 · function

```
FString FH264VideoDecoderFactoryApple::GetVersion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–79

```
79 Возвращает FString()
```

<a id="sym-438476"></a>

## FH264VideoDecoderFactoryApple::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 80 · function

```
FString FH264VideoDecoderFactoryApple::GetImplementation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–81

```
81 Возвращает FString()
```

<a id="sym-438477"></a>

## FH264VideoDecoderFactoryApple::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 82 · function

```
FString FH264VideoDecoderFactoryApple::GetVendor() const
```

AST · строки 82–83

```
83 Возвращает (FString(TEXT("Apple")))
```

<a id="sym-438478"></a>

## FH264VideoDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.cpp, строка 87 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderApple::CreateFactory()
```

AST · строки 87–90

```
89 Возвращает MakeShared<FH264VideoDecoderFactoryApple, ESPMode::ThreadSafe>()
```

<a id="sym-438479"></a>

## FH264VideoDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/H264_VideoDecoder_Apple.h, строка 14 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderApple::CreateFactory()
```

[Разбор связанной реализации](symbols-0439.md#sym-438478)

<a id="sym-438480"></a>

## FElectraVideoDecoderOutputH264_Apple::~FElectraVideoDecoderOutputH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 30 · function

```
FElectraVideoDecoderOutputH264_Apple::~FElectraVideoDecoderOutputH264_Apple()
```

Передаёт управление ReleaseOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ReleaseOutputBuffer()
```

<a id="sym-438481"></a>

## FElectraVideoDecoderOutputH264_Apple::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 35 · function

```
FTimespan FElectraVideoDecoderOutputH264_Apple::GetPTS() const
```

AST · строки 35–36

```
36 Возвращает PTS
```

<a id="sym-438482"></a>

## FElectraVideoDecoderOutputH264_Apple::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 37 · function

```
uint64 FElectraVideoDecoderOutputH264_Apple::GetUserValue() const
```

AST · строки 37–38

```
38 Возвращает UserValue
```

<a id="sym-438483"></a>

## FElectraVideoDecoderOutputH264_Apple::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 40 · function

```
EOutputType FElectraVideoDecoderOutputH264_Apple::GetOutputType() const
```

AST · строки 40–41

```
41 Возвращает EOutputType::Output
```

<a id="sym-438484"></a>

## FElectraVideoDecoderOutputH264_Apple::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 42 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetWidth() const
```

AST · строки 42–43

```
43 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-438485"></a>

## FElectraVideoDecoderOutputH264_Apple::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 44 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetHeight() const
```

AST · строки 44–45

```
45 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-438486"></a>

## FElectraVideoDecoderOutputH264_Apple::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 46 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetDecodedWidth() const
```

AST · строки 46–47

```
47 Возвращает Width
```

<a id="sym-438487"></a>

## FElectraVideoDecoderOutputH264_Apple::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 48 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetDecodedHeight() const
```

AST · строки 48–49

```
49 Возвращает Height
```

<a id="sym-438488"></a>

## FElectraVideoDecoderOutputH264_Apple::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 50 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH264_Apple::GetCropValues() const
```

AST · строки 50–51

```
51 Возвращает Crop
```

<a id="sym-438489"></a>

## FElectraVideoDecoderOutputH264_Apple::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 52 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetAspectRatioW() const
```

AST · строки 52–53

```
53 Возвращает AspectW
```

<a id="sym-438490"></a>

## FElectraVideoDecoderOutputH264_Apple::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 54 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetAspectRatioH() const
```

AST · строки 54–55

```
55 Возвращает AspectH
```

<a id="sym-438491"></a>

## FElectraVideoDecoderOutputH264_Apple::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 56 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetFrameRateNumerator() const
```

AST · строки 56–57

```
57 Возвращает FrameRateN
```

<a id="sym-438492"></a>

## FElectraVideoDecoderOutputH264_Apple::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 58 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetFrameRateDenominator() const
```

AST · строки 58–59

```
59 Возвращает FrameRateD
```

<a id="sym-438493"></a>

## FElectraVideoDecoderOutputH264_Apple::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 60 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetNumberOfBits() const
```

AST · строки 60–61

```
61 Возвращает NumBits
```

<a id="sym-438494"></a>

## FElectraVideoDecoderOutputH264_Apple::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 62 · function

```
void FElectraVideoDecoderOutputH264_Apple::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–63

```
63 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438495"></a>

## FElectraVideoDecoderOutputH264_Apple::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 64 · function

```
void * FElectraVideoDecoderOutputH264_Apple::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 64–71

```
66 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
68   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FElectraVideoDecoderOutputH264_Apple*>(this))
70 Возвращает nullptr
```

<a id="sym-438496"></a>

## FElectraVideoDecoderOutputH264_Apple::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 72 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH264_Apple::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 72–73

```
73 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438497"></a>

## FElectraVideoDecoderOutputH264_Apple::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 76 · function

```
uint32 FElectraVideoDecoderOutputH264_Apple::GetCodec4CC() const
```

AST · строки 76–79

```
78 Возвращает 0x34363248
```

<a id="sym-438498"></a>

## FElectraVideoDecoderOutputH264_Apple::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 80 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetNumberOfBuffers() const
```

AST · строки 80–83

```
82 Возвращает 1
```

<a id="sym-438499"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 84 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FElectraVideoDecoderOutputH264_Apple::GetBufferDataByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–87

```
86 Возвращает nullptr
```

<a id="sym-438500"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 88 · function

```
void * FElectraVideoDecoderOutputH264_Apple::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 88–91

```
90 Возвращает InBufferIndex == 0 ? ImageBuffer : nullptr
```

<a id="sym-438501"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 92 · function

```
bool FElectraVideoDecoderOutputH264_Apple::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-438502"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 96 · function

```
EPixelFormat FElectraVideoDecoderOutputH264_Apple::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 96–99

```
98 Возвращает PixelFormat
```

<a id="sym-438503"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 100 · function

```
EElectraTextureSamplePixelEncoding FElectraVideoDecoderOutputH264_Apple::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 100–103

```
102 Возвращает PixelEncoding
```

<a id="sym-438504"></a>

## FElectraVideoDecoderOutputH264_Apple::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 104 · function

```
int32 FElectraVideoDecoderOutputH264_Apple::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 104–107

```
106 Возвращает Pitch
```

<a id="sym-438505"></a>

## FElectraVideoDecoderOutputH264_Apple::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 110 · function

```
void FElectraVideoDecoderOutputH264_Apple::ReleaseOutputBuffer()
```

AST · строки 110–117

```
112 Если (ImageBuffer)
114   Вызывает CFRelease(ImageBuffer)
115   Записывает в ImageBuffer значение nullptr
```

<a id="sym-438506"></a>

## FElectraVideoDecoderH264_Apple::FElectraVideoDecoderH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 148 · prototype

```
FElectraVideoDecoderH264_Apple::FElectraVideoDecoderH264_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438548)

<a id="sym-438507"></a>

## FElectraVideoDecoderH264_Apple::~FElectraVideoDecoderH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 149 · prototype

```
FElectraVideoDecoderH264_Apple::~FElectraVideoDecoderH264_Apple()
```

[Разбор связанной реализации](symbols-0439.md#sym-438549)

<a id="sym-438508"></a>

## FElectraVideoDecoderH264_Apple::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 151 · function

```
IElectraDecoder::EType FElectraVideoDecoderH264_Apple::GetType() const
```

AST · строки 151–152

```
152 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438509"></a>

## FElectraVideoDecoderH264_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 154 · prototype

```
void FElectraVideoDecoderH264_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438552)

<a id="sym-438510"></a>

## FElectraVideoDecoderH264_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 156 · prototype

```
FError FElectraVideoDecoderH264_Apple::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438553)

<a id="sym-438511"></a>

## FElectraVideoDecoderH264_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 158 · prototype

```
void FElectraVideoDecoderH264_Apple::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438554)

<a id="sym-438512"></a>

## FElectraVideoDecoderH264_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 159 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438557)

<a id="sym-438513"></a>

## FElectraVideoDecoderH264_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 160 · prototype

```
bool FElectraVideoDecoderH264_Apple::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438555)

<a id="sym-438514"></a>

## FElectraVideoDecoderH264_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 162 · prototype

```
EDecoderError FElectraVideoDecoderH264_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438558)

<a id="sym-438515"></a>

## FElectraVideoDecoderH264_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 163 · prototype

```
EDecoderError FElectraVideoDecoderH264_Apple::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438560)

<a id="sym-438516"></a>

## FElectraVideoDecoderH264_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 164 · prototype

```
EDecoderError FElectraVideoDecoderH264_Apple::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438561)

<a id="sym-438517"></a>

## FElectraVideoDecoderH264_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 165 · prototype

```
EOutputStatus FElectraVideoDecoderH264_Apple::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438562)

<a id="sym-438518"></a>

## FElectraVideoDecoderH264_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 166 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Apple::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438563)

<a id="sym-438519"></a>

## FElectraVideoDecoderH264_Apple::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 168 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Apple::CreateBitstreamProcessor()
```

AST · строки 168–173

```
170 Объявляет — TMap<FString, FVariant> DecoderFeatures;
171 Вызывает GetFeatures(DecoderFeatures)
172 Возвращает FElectraDecoderBitstreamProcessorH264::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438520"></a>

## FElectraVideoDecoderH264_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 175 · prototype

```
void FElectraVideoDecoderH264_Apple::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438564)

<a id="sym-438521"></a>

## FElectraVideoDecoderH264_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 176 · prototype

```
void FElectraVideoDecoderH264_Apple::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438565)

<a id="sym-438522"></a>

## FElectraVideoDecoderH264_Apple::FDecoderHandle::FDecoderHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 181 · prototype

```
FElectraVideoDecoderH264_Apple::FDecoderHandle::FDecoderHandle()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438523"></a>

## FElectraVideoDecoderH264_Apple::FDecoderHandle::~FDecoderHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 183 · function

```
FElectraVideoDecoderH264_Apple::FDecoderHandle::~FDecoderHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Close()
```

<a id="sym-438524"></a>

## FElectraVideoDecoderH264_Apple::FDecoderHandle::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 188 · function

```
void FElectraVideoDecoderH264_Apple::FDecoderHandle::Close()
```

AST · строки 188–204

```
190 Если (DecompressionSession)
194   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
195   Вызывает VTDecompressionSessionInvalidate(DecompressionSession)
196   Вызывает CFRelease(DecompressionSession)
197   Записывает в DecompressionSession значение nullptr
199 Если (FormatDescription)
201   Вызывает CFRelease(FormatDescription)
202   Записывает в FormatDescription значение nullptr
```

<a id="sym-438525"></a>

## FElectraVideoDecoderH264_Apple::FDecoderHandle::Drain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 206 · function

```
void FElectraVideoDecoderH264_Apple::FDecoderHandle::Drain()
```

AST · строки 206–213

```
208 Если (DecompressionSession)
211   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
```

<a id="sym-438526"></a>

## FElectraVideoDecoderH264_Apple::FDecoderHandle::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 215 · function

```
bool FElectraVideoDecoderH264_Apple::FDecoderHandle::IsCompatibleWith(CMFormatDescriptionRef NewFormatDescription)
```

AST · строки 215–223

```
217 Если (DecompressionSession)
219   Объявляет — Boolean bIsCompatible = VTDecompressionSessionCanAcceptFormatDescription(DecompressionSession, NewFormatDescription);
220   Возвращает bIsCompatible
222 Возвращает false
```

<a id="sym-438527"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 238 · prototype

```
FElectraVideoDecoderH264_Apple::FDecodedImage::FDecodedImage()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438528"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 240 · function

```
FElectraVideoDecoderH264_Apple::FDecodedImage::FDecodedImage(const FDecodedImage & rhs)
```

AST · строки 240–243

```
240 Инициализирует — : ImageBufferRef(nullptr)
242 Вызывает InternalCopy(rhs)
```

<a id="sym-438529"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::operator =

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 245 · function

```
FDecodedImage & FElectraVideoDecoderH264_Apple::FDecodedImage::operator =(const FDecodedImage & rhs)
```

Границы Ctags · строки 245–252

```
247 Если (this != &rhs)
249   Вызывает InternalCopy(rhs)
251 Возвращает *this
```

<a id="sym-438530"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::operator <

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 254 · function

```
bool FElectraVideoDecoderH264_Apple::FDecodedImage::operator <(const FDecodedImage & rhs) const
```

Результат определяет оператор < для левого операнда SourceInfo->AccessUnit.PTS и правого операнда rhs.SourceInfo->AccessUnit.PTS.

AST · строки 254–257

```
256 Возвращает SourceInfo->AccessUnit.PTS < rhs.SourceInfo->AccessUnit.PTS
```

<a id="sym-438531"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::SetImageBufferRef

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 259 · function

```
void FElectraVideoDecoderH264_Apple::FDecodedImage::SetImageBufferRef(CVImageBufferRef InImageBufferRef)
```

AST · строки 259–271

```
261 Если (ImageBufferRef)
263   Вызывает CFRelease(ImageBufferRef)
264   Записывает в ImageBufferRef значение nullptr
266 Если (InImageBufferRef)
268   Вызывает CFRetain(InImageBufferRef)
269   Записывает в ImageBufferRef значение InImageBufferRef
```

<a id="sym-438532"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::ReleaseImageBufferRef

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 273 · function

```
CVImageBufferRef FElectraVideoDecoderH264_Apple::FDecodedImage::ReleaseImageBufferRef()
```

AST · строки 273–278

```
275 Объявляет — CVImageBufferRef ref = ImageBufferRef;
276 Записывает в ImageBufferRef значение nullptr
277 Возвращает ref
```

<a id="sym-438533"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::~FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 280 · function

```
FElectraVideoDecoderH264_Apple::FDecodedImage::~FDecodedImage()
```

AST · строки 280–286

```
282 Если (ImageBufferRef)
284   Вызывает CFRelease(ImageBufferRef)
```

<a id="sym-438534"></a>

## FElectraVideoDecoderH264_Apple::FDecodedImage::InternalCopy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 289 · function

```
void FElectraVideoDecoderH264_Apple::FDecodedImage::InternalCopy(const FDecodedImage & rhs)
```

AST · строки 289–293

```
291 Записывает в SourceInfo значение rhs.SourceInfo
292 Вызывает SetImageBufferRef(rhs.ImageBufferRef)
```

<a id="sym-438535"></a>

## FElectraVideoDecoderH264_Apple::DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 303 · prototype

```
void FElectraVideoDecoderH264_Apple::DecodeCallback(void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

[Разбор связанной реализации](symbols-0439.md#sym-438571)

<a id="sym-438536"></a>

## FElectraVideoDecoderH264_Apple::_DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 304 · function

```
void FElectraVideoDecoderH264_Apple::_DecodeCallback(void * pUser,void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 304–305

```
305 Вызывает static_cast<FElectraVideoDecoderH264_Apple*>(pUser)->DecodeCallback(pSrcRef, status, infoFlags, imageBuffer, presentationTimeStamp, presentationDuration)
```

<a id="sym-438537"></a>

## FElectraVideoDecoderH264_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 307 · prototype

```
bool FElectraVideoDecoderH264_Apple::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438566)

<a id="sym-438538"></a>

## FElectraVideoDecoderH264_Apple::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 309 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Apple::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438550)

<a id="sym-438539"></a>

## FElectraVideoDecoderH264_Apple::CreateFormatDescriptionFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 310 · prototype

```
bool FElectraVideoDecoderH264_Apple::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438551)

<a id="sym-438540"></a>

## FElectraVideoDecoderH264_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 312 · prototype

```
bool FElectraVideoDecoderH264_Apple::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438567)

<a id="sym-438541"></a>

## FElectraVideoDecoderH264_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 313 · prototype

```
void FElectraVideoDecoderH264_Apple::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438568)

<a id="sym-438542"></a>

## FElectraVideoDecoderH264_Apple::InternalFlushAllInputAndOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 314 · prototype

```
void FElectraVideoDecoderH264_Apple::InternalFlushAllInputAndOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438556)

<a id="sym-438543"></a>

## FElectraVideoDecoderH264_Apple::CheckForAvailableOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 316 · prototype

```
bool FElectraVideoDecoderH264_Apple::CheckForAvailableOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438569)

<a id="sym-438544"></a>

## FElectraVideoDecoderH264_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 323 · prototype

```
EConvertResult FElectraVideoDecoderH264_Apple::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438570)

<a id="sym-438545"></a>

## IElectraVideoDecoderH264_Apple::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 355 · function

```
void IElectraVideoDecoderH264_Apple::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 355–374

```
357 Если (IElectraVideoDecoderH264_Apple_Platform::bDecoderConfigurationsDirty)
359   Вызывает IElectraVideoDecoderH264_Apple_Platform::DecoderConfigurations.Empty()
365   Вызывает IElectraVideoDecoderH264_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Apple::FSupportedConfiguration(66, 52, 120, 3840, 2160, 0))
367   Вызывает IElectraVideoDecoderH264_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Apple::FSupportedConfiguration(77, 52, 120, 3840, 2160, 0))
369   Вызывает IElectraVideoDecoderH264_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Apple::FSupportedConfiguration(100, 52, 120, 3840, 2160, 0))
371   Записывает в IElectraVideoDecoderH264_Apple_Platform::bDecoderConfigurationsDirty значение false
373 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH264_Apple_Platform::DecoderConfigurations
```

<a id="sym-438546"></a>

## IElectraVideoDecoderH264_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 377 · function

```
void IElectraVideoDecoderH264_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 377–387

```
379 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
380 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
382 Вызывает OutOptions.Emplace(IElectraDecoderFeature::StartcodeToLength, FVariant(int32(0)))
384 Вызывает OutOptions.Emplace(IElectraDecoderFeature::NeedReplayDataOnDecoderLoss, FVariant(true))
385 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
386 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-438547"></a>

## IElectraVideoDecoderH264_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 389 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 389–393

```
391 Объявляет — TSharedPtr<FElectraVideoDecoderH264_Apple, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH264_Apple>(InCodecFormat, InAdditionalOptions);
392 Возвращает New
```

<a id="sym-438548"></a>

## FElectraVideoDecoderH264_Apple::FElectraVideoDecoderH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 395 · function

```
FElectraVideoDecoderH264_Apple::FElectraVideoDecoderH264_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 395–401

```
396 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
399 Объявляет — const int32 MaxOutputBuffers = static_cast<int32>(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), kDefaultNumReorderFrames));
400 Записывает в NumReorderFrames значение FMath::Max(MaxOutputBuffers, 1)
```

<a id="sym-438549"></a>

## FElectraVideoDecoderH264_Apple::~FElectraVideoDecoderH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 403 · function

```
FElectraVideoDecoderH264_Apple::~FElectraVideoDecoderH264_Apple()
```

AST · строки 403–409

```
406 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
408 Вызывает Close()
```

<a id="sym-438550"></a>

## FElectraVideoDecoderH264_Apple::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 411 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Apple::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 411–436

```
413 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
414 Если (SidebandData.Num())
416   Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
417   Вызывает ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
418   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
420     Если (NALUs[i].Type == 7)
422       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe>();
423       Если (ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
425         Возвращает NewSPS
427       Иначе
429         Выходит из ближайшего цикла или switch — break;
433   Вызывает PostError(0, TEXT("Failed to parse codec specific data"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
435 Возвращает nullptr
```

<a id="sym-438551"></a>

## FElectraVideoDecoderH264_Apple::CreateFormatDescriptionFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 438 · function

```
bool FElectraVideoDecoderH264_Apple::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

AST с фрагментами · строки 438–471

```
440 Объявляет — OSStatus Result = -1;
441 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
442 Если (SidebandData.Num())
444   Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
445   Вызывает ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
446   Объявляет — int32 NumRecords = NALUs.Num();
447   Если (NumRecords)
449     Объявляет — uint8_t const* * DataPointers = new uint8_t const* [NumRecords];
450     Объявляет — SIZE_T* DataSizes = new SIZE_T [NumRecords];
451     Цикл — for(int32 i=0; i<NumRecords; ++i)
453       Записывает в DataPointers[i] значение ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength)
454       Записывает в DataSizes[i] значение NALUs[i].Size
456     Записывает в Result значение CMVideoFormatDescriptionCreateFromH264ParameterSets(kCFAllocatorDefault, NumRecords, DataPointers, DataSizes, 4, &OutFormatDescription)
457     Операция — delete [] DataPointers
458     Операция — delete [] DataSizes
459     Если (Result == 0)
461       Возвращает true
463     Иначе
463       Если (OutFormatDescription)
465         Вызывает CFRelease(OutFormatDescription)
466         Записывает в OutFormatDescription значение nullptr
470 Возвращает PostError(Result, TEXT("Failed to create video format description from CSD"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
```

<a id="sym-438552"></a>

## FElectraVideoDecoderH264_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 474 · function

```
void FElectraVideoDecoderH264_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-438553"></a>

## FElectraVideoDecoderH264_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 479 · function

```
IElectraDecoder::FError FElectraVideoDecoderH264_Apple::GetError() const
```

AST · строки 479–482

```
481 Возвращает LastError
```

<a id="sym-438554"></a>

## FElectraVideoDecoderH264_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 484 · function

```
void FElectraVideoDecoderH264_Apple::Close()
```

AST · строки 484–489

```
486 Вызывает ResetToCleanStart()
488 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438555"></a>

## FElectraVideoDecoderH264_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 491 · function

```
bool FElectraVideoDecoderH264_Apple::ResetToCleanStart()
```

AST · строки 491–497

```
493 Вызывает InternalDecoderDestroy()
494 Вызывает InternalFlushAllInputAndOutput()
495 Записывает в DecodeState значение EDecodeState::Decoding
496 Возвращает !LastError.IsSet()
```

<a id="sym-438556"></a>

## FElectraVideoDecoderH264_Apple::InternalFlushAllInputAndOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 499 · function

```
void FElectraVideoDecoderH264_Apple::InternalFlushAllInputAndOutput()
```

AST · строки 499–510

```
501 Вызывает InDecoderInputLock.Lock()
502 Вызывает InDecoderInput.Empty()
503 Вызывает InDecoderInputLock.Unlock()
505 Вызывает ReadyImageMutex.Lock()
506 Вызывает ReadyImages.Empty()
507 Вызывает ReadyImageMutex.Unlock()
509 Вызывает CurrentOutput.Reset()
```

<a id="sym-438557"></a>

## FElectraVideoDecoderH264_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 513 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 513–532

```
516 Если (!Decoder.IsValid() || !Decoder->DecompressionSession || !Decoder->FormatDescription)
518   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
521 Объявляет — CMFormatDescriptionRef NewFormatDescr = nullptr;
522 Если (!CreateFormatDescriptionFromOptions(NewFormatDescr, CSDAndAdditionalOptions))
524   Вызывает UE_LOGF(LogElectraDecoders, Warning, "No CSD provided to IsCompatibleWith(), returning to drain and reset.")
525   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
528 Объявляет — Boolean bIsCompatible = VTDecompressionSessionCanAcceptFormatDescription(Decoder->DecompressionSession, NewFormatDescr);
529 Вызывает CFRelease(NewFormatDescr)
531 Возвращает bIsCompatible ? IElectraDecoder::ECSDCompatibility::Compatible : IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-438558"></a>

## FElectraVideoDecoderH264_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 534 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 534–666

```
537 Если (LastError.IsSet())
539   Возвращает IElectraDecoder::EDecoderError::Error
543 Если (DecodeState == EDecodeState::Draining)
545   Возвращает IElectraDecoder::EDecoderError::EndOfData
549 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
552 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
554   Возвращает IElectraDecoder::EDecoderError::None
559 Если (CurrentOutput.IsValid())
561   Возвращает IElectraDecoder::EDecoderError::NoBuffer
565 Если (bNewDecoderRequired)
567   Вызывает InternalDecoderDestroy()
571 Если (!Decoder.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
573   Возвращает IElectraDecoder::EDecoderError::Error
577 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
579   Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
581     Записывает в CurrentSPS значение GetSPSFromOptions(InAdditionalOptions)
582     Если (!CurrentSPS.IsValid())
584       Вызывает PostError(0, TEXT("Failed to parse video SPS"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
585       Возвращает IElectraDecoder::EDecoderError::Error
589   Объявляет — CMBlockBufferRef AUDataBlock = nullptr;
590   Объявляет — SIZE_T AUDataSize = (SIZE_T ) InInputAccessUnit.DataSize;
591   Объявляет — OSStatus Result = CMBlockBufferCreateWithMemoryBlock(nullptr, nullptr, AUDataSize, nullptr, nullptr, 0, AUDataSize, kCMBlockBufferAssureMemoryNowFlag, &AUDataBlock);
592   Если (Result != kCMBlockBufferNoErr)
594     Вызывает PostError(Result, TEXT("Failed to create decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
595     Возвращает IElectraDecoder::EDecoderError::Error
597   Записывает в Result значение CMBlockBufferReplaceDataBytes(InInputAccessUnit.Data, AUDataBlock, 0, InInputAccessUnit.DataSize)
598   Если (Result != kCMBlockBufferNoErr)
600     Вызывает PostError(Result, TEXT("Failed to setup decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
601     Возвращает IElectraDecoder::EDecoderError::Error
605   Объявляет — CMSampleTimingInfo TimingInfo;
606   Объявляет — const int64_t HNS_PER_S = 10000000;
607   Записывает в TimingInfo.decodeTimeStamp значение CMTimeMake(InInputAccessUnit.DTS.GetTicks(), HNS_PER_S)
608   Записывает в TimingInfo.presentationTimeStamp значение CMTimeMake(InInputAccessUnit.PTS.GetTicks(), HNS_PER_S)
609   Записывает в TimingInfo.duration значение CMTimeMake(InInputAccessUnit.Duration.GetTicks(), HNS_PER_S)
611   Объявляет — CMSampleBufferRef SampleBufferRef = nullptr;
612   Записывает в Result значение CMSampleBufferCreate(kCFAllocatorDefault, AUDataBlock, true, nullptr, nullptr, Decoder->FormatDescription, 1, 1, &TimingInfo, 0, nullptr, &SampleBufferRef)
614   Вызывает CFRelease(AUDataBlock)
615   Если (Result)
617     Вызывает PostError(Result, TEXT("Failed to create video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
618     Возвращает IElectraDecoder::EDecoderError::Error
622   Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In(new FDecoderInput);
623   Записывает в In->AdditionalOptions значение InAdditionalOptions
624   Записывает в In->AccessUnit значение InInputAccessUnit
625   Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
626   Записывает в In->SPS значение CurrentSPS
629   Записывает в In->AccessUnit.Data значение nullptr
630   Записывает в In->AccessUnit.DataSize значение 0
631   Вызывает InDecoderInputLock.Lock()
632   Вызывает InDecoderInput.Emplace(In)
633   Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
637   Вызывает InDecoderInputLock.Unlock()
640   Объявляет — VTDecodeFrameFlags DecodeFlags = kVTDecodeFrame_EnableAsynchronousDecompression | kVTDecodeFrame_EnableTemporalProcessing;
641   Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::IsLastReplaySample)) != EElectraDecoderFlags::None)
643     Обновляет DecodeFlags операцией |= с kVTDecodeFrame_DoNotOutputFrame
645   Объявляет — VTDecodeInfoFlags InfoFlags = 0;
646   Записывает в Result значение VTDecompressionSessionDecodeFrame(Decoder->DecompressionSession, SampleBufferRef, DecodeFlags, In.Get(), &InfoFlags)
647   Вызывает CFRelease(SampleBufferRef)
648   Если (Result)
650     Вызывает InDecoderInputLock.Lock()
651     Вызывает InDecoderInput.Remove(In)
652     Вызывает InDecoderInputLock.Unlock()
654     Если (Result == kVTInvalidSessionErr)
656       Вызывает InternalFlushAllInputAndOutput()
657       Записывает в bNewDecoderRequired значение true
658       Возвращает IElectraDecoder::EDecoderError::LostDecoder
661     Вызывает PostError(Result, TEXT("Failed to decode video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
662     Возвращает IElectraDecoder::EDecoderError::Error
665 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438559"></a>

## FElectraVideoDecoderH264_Apple::DecodeAccessUnit::__anoncc7666ae0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 634 · function

```
FElectraVideoDecoderH264_Apple::DecodeAccessUnit::__anoncc7666ae0102(const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — []
635 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-438560"></a>

## FElectraVideoDecoderH264_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 668 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Apple::SendEndOfData()
```

AST · строки 668–690

```
671 Если (LastError.IsSet())
673   Возвращает IElectraDecoder::EDecoderError::Error
677 Если (DecodeState == EDecodeState::Draining)
679   Возвращает IElectraDecoder::EDecoderError::EndOfData
683 Если (Decoder.IsValid())
685   Записывает в DecodeState значение EDecodeState::Draining
687   Вызывает Decoder->Drain()
689 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438561"></a>

## FElectraVideoDecoderH264_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 692 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Apple::Flush()
```

AST · строки 692–704

```
695 Если (LastError.IsSet())
697   Возвращает IElectraDecoder::EDecoderError::Error
699 Вызывает InternalDecoderDestroy()
700 Вызывает InternalFlushAllInputAndOutput()
701 Вызывает CurrentSPS.Reset()
702 Записывает в DecodeState значение EDecodeState::Decoding
703 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438562"></a>

## FElectraVideoDecoderH264_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 706 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH264_Apple::HaveOutput()
```

AST · строки 706–751

```
709 Если (LastError.IsSet())
711   Возвращает IElectraDecoder::EOutputStatus::Error
714 Если (CurrentOutput.IsValid())
716   Возвращает IElectraDecoder::EOutputStatus::Available
719 Если (bNewDecoderRequired || !Decoder.IsValid())
721   Возвращает IElectraDecoder::EOutputStatus::NeedInput
725 Если (CheckForAvailableOutput())
727   Объявляет — EConvertResult CnvRes = ConvertDecoderOutput();
728   Если (CnvRes == EConvertResult::Success)
730     Возвращает IElectraDecoder::EOutputStatus::Available
732   Иначе
732     Если (CnvRes == EConvertResult::GotEOS)
735       Записывает в DecodeState значение EDecodeState::Decoding
736       Вызывает InternalFlushAllInputAndOutput()
740       Записывает в bNewDecoderRequired значение true
741       Возвращает IElectraDecoder::EOutputStatus::EndOfData
743     Иначе
745       Возвращает IElectraDecoder::EOutputStatus::Error
750 Возвращает DecodeState == EDecodeState::Draining ? IElectraDecoder::EOutputStatus::TryAgainLater : IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438563"></a>

## FElectraVideoDecoderH264_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 753 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Apple::GetOutput()
```

AST · строки 753–758

```
755 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
756 Вызывает CurrentOutput.Reset()
757 Возвращает Out
```

<a id="sym-438564"></a>

## FElectraVideoDecoderH264_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 760 · function

```
void FElectraVideoDecoderH264_Apple::Suspend()
```

AST · строки 760–762

```
761 Пустое тело функции.
```

<a id="sym-438565"></a>

## FElectraVideoDecoderH264_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 764 · function

```
void FElectraVideoDecoderH264_Apple::Resume()
```

AST · строки 764–766

```
765 Пустое тело функции.
```

<a id="sym-438566"></a>

## FElectraVideoDecoderH264_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 768 · function

```
bool FElectraVideoDecoderH264_Apple::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 768–774

```
770 Записывает в LastError.Code значение Code
771 Записывает в LastError.SdkCode значение ApiReturnValue
772 Записывает в LastError.Message значение MoveTemp(Message)
773 Возвращает false
```

<a id="sym-438567"></a>

## FElectraVideoDecoderH264_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 776 · function

```
bool FElectraVideoDecoderH264_Apple::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 776–842

```
778 Объявляет — CMFormatDescriptionRef NewFormatDescr = nullptr;
779 Если (!CreateFormatDescriptionFromOptions(NewFormatDescr, InAdditionalOptions))
781   Возвращает PostError(0, TEXT("Have no CSD to create decoder with"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
784 Записывает в Decoder значение MakeShared<FDecoderHandle, ESPMode::ThreadSafe>()
784 Операция — ;
785 Записывает в Decoder->FormatDescription значение NewFormatDescr
787 Объявляет — VTDecompressionOutputCallbackRecord CallbackRecord;
788 Записывает в CallbackRecord.decompressionOutputCallback значение _DecodeCallback
789 Записывает в CallbackRecord.decompressionOutputRefCon значение this
792 Объявляет — CFMutableDictionaryRef OutputImageFormat = CFDictionaryCreateMutable(nullptr, 3, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
795 Объявляет — constexpr int NumPixelFormats = 4;
796 Объявляет — int PixelFormatTypes[NumPixelFormats] = { kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr10BiPlanarFullRange };
802 Объявляет — CFNumberRef PixelFormats[NumPixelFormats] = { CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[0]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[1]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[2]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[3]) };
808 Объявляет — CFArrayRef PixelFormatArray = CFArrayCreate(kCFAllocatorDefault, (const void**)PixelFormats, NumPixelFormats, &kCFTypeArrayCallBacks);
810 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferPixelFormatTypeKey, PixelFormatArray)
813 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferMetalCompatibilityKey, kCFBooleanTrue)
814 Ветка препроцессора — #if UE_PLATFORM_IOS_ONLY || PLATFORM_TVOS
815   Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferOpenGLESCompatibilityKey, kCFBooleanFalse)
818 Вызывает CFRelease(PixelFormatArray)
819 Цикл — for (int Idx = 0; Idx < NumPixelFormats; ++Idx)
821   Вызывает CFRelease(PixelFormats[Idx])
825 Объявляет — CFMutableDictionaryRef SessionConfiguration = CFDictionaryCreateMutable(nullptr, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
829 Объявляет — OSStatus Result = VTDecompressionSessionCreate(kCFAllocatorDefault, Decoder->FormatDescription, SessionConfiguration, OutputImageFormat, &CallbackRecord, &Decoder->DecompressionSession);
830 Вызывает CFRelease(SessionConfiguration)
831 Вызывает CFRelease(OutputImageFormat)
832 Если (Result != 0)
834   Вызывает PostError(Result, TEXT("VTDecompressionSessionCreate() failed to create video decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
835   Возвращает false
838 Вызывает InternalFlushAllInputAndOutput()
839 Вызывает CurrentSPS.Reset()
840 Записывает в bNewDecoderRequired значение false
841 Возвращает true
```

<a id="sym-438568"></a>

## FElectraVideoDecoderH264_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 844 · function

```
void FElectraVideoDecoderH264_Apple::InternalDecoderDestroy()
```

AST · строки 844–853

```
846 Если (Decoder.IsValid())
848   Вызывает Decoder->Close()
849   Вызывает Decoder.Reset()
851 Вызывает CurrentSPS.Reset()
852 Вызывает InternalFlushAllInputAndOutput()
```

<a id="sym-438569"></a>

## FElectraVideoDecoderH264_Apple::CheckForAvailableOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 855 · function

```
bool FElectraVideoDecoderH264_Apple::CheckForAvailableOutput()
```

AST · строки 855–866

```
858 Если (!Decoder.IsValid())
860   Возвращает false
863 Объявляет — FScopeLock lock(&ReadyImageMutex);
864 Объявляет — bool bHaveEnough = ReadyImages.Num() >= NumReorderFrames || DecodeState == EDecodeState::Draining;
865 Возвращает bHaveEnough
```

<a id="sym-438570"></a>

## FElectraVideoDecoderH264_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 868 · function

```
FElectraVideoDecoderH264_Apple::EConvertResult FElectraVideoDecoderH264_Apple::ConvertDecoderOutput()
```

AST · строки 868–942

```
870 Объявляет — FScopeLock lock(&ReadyImageMutex);
871 Если (!ReadyImages.Num())
873   Возвращает DecodeState == EDecodeState::Draining ? EConvertResult::GotEOS : EConvertResult::Success
875 Объявляет — FDecodedImage NextImage(ReadyImages[0]);
876 Вызывает ReadyImages.RemoveAt(0)
877 Вызывает lock.Unlock()
879 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In = NextImage.SourceInfo;
881 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH264_Apple, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH264_Apple>();
882 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
883 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
885 Записывает в NewOutput->Width значение In->SPS->GetWidth()
886 Записывает в NewOutput->Height значение In->SPS->GetHeight()
887 Записывает в NewOutput->Pitch значение NewOutput->Width
889 Записывает в NewOutput->ImageBuffer значение NextImage.ReleaseImageBufferRef()
890 Объявляет — int pixelFormat = CVPixelBufferGetPixelFormatType(NewOutput->ImageBuffer);
892 Выбор ветви — switch(pixelFormat)
894   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
895   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
897     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_NV12
898     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
899     Выходит из ближайшего цикла или switch — break;
901   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
902   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarFullRange
904     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_P010
905     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
906     Выходит из ближайшего цикла или switch — break;
908   Ветка default
910     Вызывает check(!"Unexpected output format!")
911     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_Unknown
912     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
916 Записывает в NewOutput->NumBits значение ElectraVideoDecoderFormatTypesApple::GetNumComponentBitsForPixelFormat(pixelFormat)
917 Если (NewOutput->NumBits < 0)
919   Вызывает PostError(0, TEXT("Unrecognized CVPixelBuffer format (number of bits)"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
920   Возвращает EConvertResult::Failure
923 Вызывает In->SPS->GetCrop(NewOutput->Crop.Left, NewOutput->Crop.Right, NewOutput->Crop.Top, NewOutput->Crop.Bottom)
924 Вызывает In->SPS->GetAspect(NewOutput->AspectW, NewOutput->AspectH)
925 Если (NewOutput->AspectW == 0 || NewOutput->AspectH == 0)
927   Записывает в NewOutput->AspectW значение 1
928   Записывает в NewOutput->AspectH значение 1
930 Если (In->SPS->timing_info_present_flag && In->SPS->vui_parameters_present_flag)
932   Записывает в NewOutput->FrameRateN значение In->SPS->time_scale
933   Записывает в NewOutput->FrameRateD значение In->SPS->num_units_in_tick * 2
936 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("apple")))
937 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("avc")))
939 Записывает в CurrentOutput значение MoveTemp(NewOutput)
941 Возвращает EConvertResult::Success
```

<a id="sym-438571"></a>

## FElectraVideoDecoderH264_Apple::DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.cpp, строка 956 · function

```
void FElectraVideoDecoderH264_Apple::DecodeCallback(void * pSrcRef,OSStatus Result,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 956–1002

```
959 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> MatchingInput;
960 Вызывает InDecoderInputLock.Lock()
961 Объявляет — int32 NumCurrentDecodeInputs = InDecoderInput.Num();
962 Цикл — for(int32 i=0; i<NumCurrentDecodeInputs; ++i)
964   Если (InDecoderInput[i].Get() == pSrcRef)
966     Записывает в MatchingInput значение InDecoderInput[i]
967     Вызывает InDecoderInput.RemoveSingle(MatchingInput)
968     Выходит из ближайшего цикла или switch — break;
971 Вызывает InDecoderInputLock.Unlock()
973 Если (!MatchingInput.IsValid())
975   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
976   Завершает вызов без значения
979 Если (Result == 0)
981   Если (imageBuffer != nullptr && (infoFlags & kVTDecodeInfo_FrameDropped) == 0 && !MatchingInput->bDropOutput)
983     Объявляет — FDecodedImage NextImage;
984     Записывает в NextImage.SourceInfo значение MatchingInput
985     Вызывает NextImage.SetImageBufferRef(imageBuffer)
987     Вызывает ReadyImageMutex.Lock()
988     Вызывает ReadyImages.Add(NextImage)
989     Вызывает ReadyImages.Sort()
990     Вызывает ReadyImageMutex.Unlock()
993 Иначе
993   Если (Result == kVTVideoDecoderReferenceMissingErr)
997   Иначе
999     Объявляет — FString Msg = FString::Printf(TEXT("Failed to decode video: DecodeCallback() returned Result 0x%x; flags 0x%x"), Result, infoFlags);
1000     Вызывает PostError(Result, Msg, ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
```

<a id="sym-438572"></a>

## IElectraVideoDecoderH264_Apple::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.h, строка 14 · function

```
IElectraVideoDecoderH264_Apple::FSupportedConfiguration::FSupportedConfiguration(int32 InProfile,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum16x16Macroblocks)
```

AST · строки 14–16

```
15 Инициализирует — : Profile(InProfile), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num16x16Macroblocks(InNum16x16Macroblocks)
16 Пустое тело функции.
```

<a id="sym-438573"></a>

## IElectraVideoDecoderH264_Apple::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.h, строка 25 · prototype

```
void IElectraVideoDecoderH264_Apple::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0439.md#sym-438545)

<a id="sym-438574"></a>

## IElectraVideoDecoderH264_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.h, строка 27 · prototype

```
void IElectraVideoDecoderH264_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438546)

<a id="sym-438575"></a>

## IElectraVideoDecoderH264_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.h, строка 28 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438547)

<a id="sym-438576"></a>

## IElectraVideoDecoderH264_Apple::~IElectraVideoDecoderH264_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h264/VideoDecoderH264_Apple.h, строка 30 · prototype

```
IElectraVideoDecoderH264_Apple::~IElectraVideoDecoderH264_Apple()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438577"></a>

## FH265VideoDecoderFactoryApple::~FH265VideoDecoderFactoryApple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 14 · function

```
FH265VideoDecoderFactoryApple::~FH265VideoDecoderFactoryApple()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-438578"></a>

## FH265VideoDecoderFactoryApple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 17 · function

```
void FH265VideoDecoderFactoryApple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH265_Apple::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IElectraVideoDecoderH265_Apple::GetConfigurationOptions(OutOptions)
```

<a id="sym-438579"></a>

## FH265VideoDecoderFactoryApple::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 22 · function

```
int32 FH265VideoDecoderFactoryApple::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 22–67

```
24 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
26   Возвращает 0
28 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','e','v','1'))
30   Возвращает 0
32 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
33 Объявляет — const uint32 Width = vid.Width;
34 Объявляет — const uint32 Height = vid.Height;
35 Объявляет — double fps = vid.FrameRate.IsValid() ? vid.FrameRate.AsDecimal() : 0.0;
37 Объявляет — TArray<IElectraVideoDecoderH265_Apple::FSupportedConfiguration> Configs;
38 Вызывает IElectraVideoDecoderH265_Apple::PlatformGetSupportedConfigurations(Configs)
39 Объявляет — bool bSupported = false;
40 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
42   Объявляет — const IElectraVideoDecoderH265_Apple::FSupportedConfiguration& Cfg = Configs[i];
43   Если (Cfg.Profile == vid.Profile.Profile)
45     Если (vid.Profile.Level > Cfg.Level)
47       Переходит к следующей итерации — continue;
49     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
51       Переходит к следующей итерации — continue;
53     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
55       Переходит к следующей итерации — continue;
57     Если (Cfg.Num8x8Macroblocks && (((Align(Width, 8) * Align(Height, 8)) / 64) * (fps > 0.0 ? fps : 1.0)) > Cfg.Num8x8Macroblocks)
59       Переходит к следующей итерации — continue;
61     Записывает в bSupported значение true
62     Выходит из ближайшего цикла или switch — break;
66 Возвращает bSupported ? 1 : 0
```

<a id="sym-438580"></a>

## FH265VideoDecoderFactoryApple::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 69 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH265VideoDecoderFactoryApple::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 69–72

```
71 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH265_Apple::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-438581"></a>

## FH265VideoDecoderFactoryApple::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 75 · function

```
const IProviderInformation & FH265VideoDecoderFactoryApple::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 75–76

```
76 Возвращает *this
```

<a id="sym-438582"></a>

## FH265VideoDecoderFactoryApple::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 77 · function

```
FString FH265VideoDecoderFactoryApple::GetName() const
```

AST · строки 77–78

```
78 Возвращает FString(TEXT("Video Toolbox"))
```

<a id="sym-438583"></a>

## FH265VideoDecoderFactoryApple::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 79 · function

```
FString FH265VideoDecoderFactoryApple::GetVersion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–80

```
80 Возвращает FString()
```

<a id="sym-438584"></a>

## FH265VideoDecoderFactoryApple::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 81 · function

```
FString FH265VideoDecoderFactoryApple::GetImplementation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–82

```
82 Возвращает FString()
```

<a id="sym-438585"></a>

## FH265VideoDecoderFactoryApple::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 83 · function

```
FString FH265VideoDecoderFactoryApple::GetVendor() const
```

AST · строки 83–84

```
84 Возвращает (FString(TEXT("Apple")))
```

<a id="sym-438586"></a>

## FH265VideoDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.cpp, строка 88 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderApple::CreateFactory()
```

AST · строки 88–91

```
90 Возвращает MakeShared<FH265VideoDecoderFactoryApple, ESPMode::ThreadSafe>()
```

<a id="sym-438587"></a>

## FH265VideoDecoderApple::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/H265_VideoDecoder_Apple.h, строка 14 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderApple::CreateFactory()
```

[Разбор связанной реализации](symbols-0439.md#sym-438586)

<a id="sym-438588"></a>

## FElectraVideoDecoderOutputH265_Apple::~FElectraVideoDecoderOutputH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 30 · function

```
FElectraVideoDecoderOutputH265_Apple::~FElectraVideoDecoderOutputH265_Apple()
```

Передаёт управление ReleaseOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ReleaseOutputBuffer()
```

<a id="sym-438589"></a>

## FElectraVideoDecoderOutputH265_Apple::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 35 · function

```
FTimespan FElectraVideoDecoderOutputH265_Apple::GetPTS() const
```

AST · строки 35–36

```
36 Возвращает PTS
```

<a id="sym-438590"></a>

## FElectraVideoDecoderOutputH265_Apple::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 37 · function

```
uint64 FElectraVideoDecoderOutputH265_Apple::GetUserValue() const
```

AST · строки 37–38

```
38 Возвращает UserValue
```

<a id="sym-438591"></a>

## FElectraVideoDecoderOutputH265_Apple::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 40 · function

```
EOutputType FElectraVideoDecoderOutputH265_Apple::GetOutputType() const
```

AST · строки 40–41

```
41 Возвращает EOutputType::Output
```

<a id="sym-438592"></a>

## FElectraVideoDecoderOutputH265_Apple::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 42 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetWidth() const
```

AST · строки 42–43

```
43 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-438593"></a>

## FElectraVideoDecoderOutputH265_Apple::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 44 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetHeight() const
```

AST · строки 44–45

```
45 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-438594"></a>

## FElectraVideoDecoderOutputH265_Apple::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 46 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetDecodedWidth() const
```

AST · строки 46–47

```
47 Возвращает Width
```

<a id="sym-438595"></a>

## FElectraVideoDecoderOutputH265_Apple::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 48 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetDecodedHeight() const
```

AST · строки 48–49

```
49 Возвращает Height
```

<a id="sym-438596"></a>

## FElectraVideoDecoderOutputH265_Apple::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 50 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH265_Apple::GetCropValues() const
```

AST · строки 50–51

```
51 Возвращает Crop
```

<a id="sym-438597"></a>

## FElectraVideoDecoderOutputH265_Apple::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 52 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetAspectRatioW() const
```

AST · строки 52–53

```
53 Возвращает AspectW
```

<a id="sym-438598"></a>

## FElectraVideoDecoderOutputH265_Apple::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 54 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetAspectRatioH() const
```

AST · строки 54–55

```
55 Возвращает AspectH
```

<a id="sym-438599"></a>

## FElectraVideoDecoderOutputH265_Apple::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 56 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetFrameRateNumerator() const
```

AST · строки 56–57

```
57 Возвращает FrameRateN
```

<a id="sym-438600"></a>

## FElectraVideoDecoderOutputH265_Apple::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 58 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetFrameRateDenominator() const
```

AST · строки 58–59

```
59 Возвращает FrameRateD
```

<a id="sym-438601"></a>

## FElectraVideoDecoderOutputH265_Apple::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 60 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetNumberOfBits() const
```

AST · строки 60–61

```
61 Возвращает NumBits
```

<a id="sym-438602"></a>

## FElectraVideoDecoderOutputH265_Apple::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 62 · function

```
void FElectraVideoDecoderOutputH265_Apple::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–63

```
63 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438603"></a>

## FElectraVideoDecoderOutputH265_Apple::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 64 · function

```
void * FElectraVideoDecoderOutputH265_Apple::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 64–71

```
66 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
68   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FElectraVideoDecoderOutputH265_Apple*>(this))
70 Возвращает nullptr
```

<a id="sym-438604"></a>

## FElectraVideoDecoderOutputH265_Apple::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 72 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH265_Apple::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 72–73

```
73 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438605"></a>

## FElectraVideoDecoderOutputH265_Apple::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 76 · function

```
uint32 FElectraVideoDecoderOutputH265_Apple::GetCodec4CC() const
```

AST · строки 76–79

```
78 Возвращает 0x31637668
```

<a id="sym-438606"></a>

## FElectraVideoDecoderOutputH265_Apple::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 80 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetNumberOfBuffers() const
```

AST · строки 80–83

```
82 Возвращает 1
```

<a id="sym-438607"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 84 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FElectraVideoDecoderOutputH265_Apple::GetBufferDataByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–87

```
86 Возвращает nullptr
```

<a id="sym-438608"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 88 · function

```
void * FElectraVideoDecoderOutputH265_Apple::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 88–91

```
90 Возвращает InBufferIndex == 0 ? ImageBuffer : nullptr
```

<a id="sym-438609"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 92 · function

```
bool FElectraVideoDecoderOutputH265_Apple::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-438610"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 96 · function

```
EPixelFormat FElectraVideoDecoderOutputH265_Apple::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 96–99

```
98 Возвращает PixelFormat
```

<a id="sym-438611"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 100 · function

```
EElectraTextureSamplePixelEncoding FElectraVideoDecoderOutputH265_Apple::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 100–103

```
102 Возвращает PixelEncoding
```

<a id="sym-438612"></a>

## FElectraVideoDecoderOutputH265_Apple::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 104 · function

```
int32 FElectraVideoDecoderOutputH265_Apple::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 104–107

```
106 Возвращает Pitch
```

<a id="sym-438613"></a>

## FElectraVideoDecoderOutputH265_Apple::ReleaseOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 110 · function

```
void FElectraVideoDecoderOutputH265_Apple::ReleaseOutputBuffer()
```

AST · строки 110–117

```
112 Если (ImageBuffer)
114   Вызывает CFRelease(ImageBuffer)
115   Записывает в ImageBuffer значение nullptr
```

<a id="sym-438614"></a>

## FElectraVideoDecoderH265_Apple::FElectraVideoDecoderH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 148 · prototype

```
FElectraVideoDecoderH265_Apple::FElectraVideoDecoderH265_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438656)

<a id="sym-438615"></a>

## FElectraVideoDecoderH265_Apple::~FElectraVideoDecoderH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 149 · prototype

```
FElectraVideoDecoderH265_Apple::~FElectraVideoDecoderH265_Apple()
```

[Разбор связанной реализации](symbols-0439.md#sym-438657)

<a id="sym-438616"></a>

## FElectraVideoDecoderH265_Apple::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 151 · function

```
IElectraDecoder::EType FElectraVideoDecoderH265_Apple::GetType() const
```

AST · строки 151–152

```
152 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438617"></a>

## FElectraVideoDecoderH265_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 154 · prototype

```
void FElectraVideoDecoderH265_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438660)

<a id="sym-438618"></a>

## FElectraVideoDecoderH265_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 156 · prototype

```
FError FElectraVideoDecoderH265_Apple::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438661)

<a id="sym-438619"></a>

## FElectraVideoDecoderH265_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 158 · prototype

```
void FElectraVideoDecoderH265_Apple::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438662)

<a id="sym-438620"></a>

## FElectraVideoDecoderH265_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 159 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438665)

<a id="sym-438621"></a>

## FElectraVideoDecoderH265_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 160 · prototype

```
bool FElectraVideoDecoderH265_Apple::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438663)

<a id="sym-438622"></a>

## FElectraVideoDecoderH265_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 162 · prototype

```
EDecoderError FElectraVideoDecoderH265_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438666)

<a id="sym-438623"></a>

## FElectraVideoDecoderH265_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 163 · prototype

```
EDecoderError FElectraVideoDecoderH265_Apple::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438668)

<a id="sym-438624"></a>

## FElectraVideoDecoderH265_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 164 · prototype

```
EDecoderError FElectraVideoDecoderH265_Apple::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438669)

<a id="sym-438625"></a>

## FElectraVideoDecoderH265_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 165 · prototype

```
EOutputStatus FElectraVideoDecoderH265_Apple::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438670)

<a id="sym-438626"></a>

## FElectraVideoDecoderH265_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 166 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Apple::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438671)

<a id="sym-438627"></a>

## FElectraVideoDecoderH265_Apple::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 168 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Apple::CreateBitstreamProcessor()
```

AST · строки 168–173

```
170 Объявляет — TMap<FString, FVariant> DecoderFeatures;
171 Вызывает GetFeatures(DecoderFeatures)
172 Возвращает FElectraDecoderBitstreamProcessorH265::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438628"></a>

## FElectraVideoDecoderH265_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 175 · prototype

```
void FElectraVideoDecoderH265_Apple::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438672)

<a id="sym-438629"></a>

## FElectraVideoDecoderH265_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 176 · prototype

```
void FElectraVideoDecoderH265_Apple::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438673)

<a id="sym-438630"></a>

## FElectraVideoDecoderH265_Apple::FDecoderHandle::FDecoderHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 181 · prototype

```
FElectraVideoDecoderH265_Apple::FDecoderHandle::FDecoderHandle()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438631"></a>

## FElectraVideoDecoderH265_Apple::FDecoderHandle::~FDecoderHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 183 · function

```
FElectraVideoDecoderH265_Apple::FDecoderHandle::~FDecoderHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Close()
```

<a id="sym-438632"></a>

## FElectraVideoDecoderH265_Apple::FDecoderHandle::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 188 · function

```
void FElectraVideoDecoderH265_Apple::FDecoderHandle::Close()
```

AST · строки 188–204

```
190 Если (DecompressionSession)
194   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
195   Вызывает VTDecompressionSessionInvalidate(DecompressionSession)
196   Вызывает CFRelease(DecompressionSession)
197   Записывает в DecompressionSession значение nullptr
199 Если (FormatDescription)
201   Вызывает CFRelease(FormatDescription)
202   Записывает в FormatDescription значение nullptr
```

<a id="sym-438633"></a>

## FElectraVideoDecoderH265_Apple::FDecoderHandle::Drain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 206 · function

```
void FElectraVideoDecoderH265_Apple::FDecoderHandle::Drain()
```

AST · строки 206–213

```
208 Если (DecompressionSession)
211   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
```

<a id="sym-438634"></a>

## FElectraVideoDecoderH265_Apple::FDecoderHandle::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 215 · function

```
bool FElectraVideoDecoderH265_Apple::FDecoderHandle::IsCompatibleWith(CMFormatDescriptionRef NewFormatDescription)
```

AST · строки 215–223

```
217 Если (DecompressionSession)
219   Объявляет — Boolean bIsCompatible = VTDecompressionSessionCanAcceptFormatDescription(DecompressionSession, NewFormatDescription);
220   Возвращает bIsCompatible
222 Возвращает false
```

<a id="sym-438635"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 238 · prototype

```
FElectraVideoDecoderH265_Apple::FDecodedImage::FDecodedImage()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438636"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 240 · function

```
FElectraVideoDecoderH265_Apple::FDecodedImage::FDecodedImage(const FDecodedImage & rhs)
```

AST · строки 240–243

```
240 Инициализирует — : ImageBufferRef(nullptr)
242 Вызывает InternalCopy(rhs)
```

<a id="sym-438637"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::operator =

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 245 · function

```
FDecodedImage & FElectraVideoDecoderH265_Apple::FDecodedImage::operator =(const FDecodedImage & rhs)
```

Границы Ctags · строки 245–252

```
247 Если (this != &rhs)
249   Вызывает InternalCopy(rhs)
251 Возвращает *this
```

<a id="sym-438638"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::operator <

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 254 · function

```
bool FElectraVideoDecoderH265_Apple::FDecodedImage::operator <(const FDecodedImage & rhs) const
```

Результат определяет оператор < для левого операнда SourceInfo->AccessUnit.PTS и правого операнда rhs.SourceInfo->AccessUnit.PTS.

AST · строки 254–257

```
256 Возвращает SourceInfo->AccessUnit.PTS < rhs.SourceInfo->AccessUnit.PTS
```

<a id="sym-438639"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::SetImageBufferRef

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 259 · function

```
void FElectraVideoDecoderH265_Apple::FDecodedImage::SetImageBufferRef(CVImageBufferRef InImageBufferRef)
```

AST · строки 259–271

```
261 Если (ImageBufferRef)
263   Вызывает CFRelease(ImageBufferRef)
264   Записывает в ImageBufferRef значение nullptr
266 Если (InImageBufferRef)
268   Вызывает CFRetain(InImageBufferRef)
269   Записывает в ImageBufferRef значение InImageBufferRef
```

<a id="sym-438640"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::ReleaseImageBufferRef

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 273 · function

```
CVImageBufferRef FElectraVideoDecoderH265_Apple::FDecodedImage::ReleaseImageBufferRef()
```

AST · строки 273–278

```
275 Объявляет — CVImageBufferRef ref = ImageBufferRef;
276 Записывает в ImageBufferRef значение nullptr
277 Возвращает ref
```

<a id="sym-438641"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::~FDecodedImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 280 · function

```
FElectraVideoDecoderH265_Apple::FDecodedImage::~FDecodedImage()
```

AST · строки 280–286

```
282 Если (ImageBufferRef)
284   Вызывает CFRelease(ImageBufferRef)
```

<a id="sym-438642"></a>

## FElectraVideoDecoderH265_Apple::FDecodedImage::InternalCopy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 289 · function

```
void FElectraVideoDecoderH265_Apple::FDecodedImage::InternalCopy(const FDecodedImage & rhs)
```

AST · строки 289–293

```
291 Записывает в SourceInfo значение rhs.SourceInfo
292 Вызывает SetImageBufferRef(rhs.ImageBufferRef)
```

<a id="sym-438643"></a>

## FElectraVideoDecoderH265_Apple::DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 303 · prototype

```
void FElectraVideoDecoderH265_Apple::DecodeCallback(void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

[Разбор связанной реализации](symbols-0439.md#sym-438679)

<a id="sym-438644"></a>

## FElectraVideoDecoderH265_Apple::_DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 304 · function

```
void FElectraVideoDecoderH265_Apple::_DecodeCallback(void * pUser,void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 304–305

```
305 Вызывает static_cast<FElectraVideoDecoderH265_Apple*>(pUser)->DecodeCallback(pSrcRef, status, infoFlags, imageBuffer, presentationTimeStamp, presentationDuration)
```

<a id="sym-438645"></a>

## FElectraVideoDecoderH265_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 307 · prototype

```
bool FElectraVideoDecoderH265_Apple::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438674)

<a id="sym-438646"></a>

## FElectraVideoDecoderH265_Apple::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 309 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Apple::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438658)

<a id="sym-438647"></a>

## FElectraVideoDecoderH265_Apple::CreateFormatDescriptionFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 310 · prototype

```
bool FElectraVideoDecoderH265_Apple::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438659)

<a id="sym-438648"></a>

## FElectraVideoDecoderH265_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 312 · prototype

```
bool FElectraVideoDecoderH265_Apple::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438675)

<a id="sym-438649"></a>

## FElectraVideoDecoderH265_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 313 · prototype

```
void FElectraVideoDecoderH265_Apple::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438676)

<a id="sym-438650"></a>

## FElectraVideoDecoderH265_Apple::InternalFlushAllInputAndOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 314 · prototype

```
void FElectraVideoDecoderH265_Apple::InternalFlushAllInputAndOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438664)

<a id="sym-438651"></a>

## FElectraVideoDecoderH265_Apple::CheckForAvailableOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 316 · prototype

```
bool FElectraVideoDecoderH265_Apple::CheckForAvailableOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438677)

<a id="sym-438652"></a>

## FElectraVideoDecoderH265_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 323 · prototype

```
EConvertResult FElectraVideoDecoderH265_Apple::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438678)

<a id="sym-438653"></a>

## IElectraVideoDecoderH265_Apple::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 355 · function

```
void IElectraVideoDecoderH265_Apple::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 355–374

```
357 Если (IElectraVideoDecoderH265_Apple_Platform::bDecoderConfigurationsDirty)
359   Вызывает IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations.Empty()
365   Вызывает IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Apple::FSupportedConfiguration(0, 1, 0, 153, 120, 4096, 2304, 0))
366   Вызывает IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Apple::FSupportedConfiguration(0, 1, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 120))
368   Вызывает IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Apple::FSupportedConfiguration(0, 2, 0, 153, 120, 4096, 2304, 0))
369   Вызывает IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Apple::FSupportedConfiguration(0, 2, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 120))
371   Записывает в IElectraVideoDecoderH265_Apple_Platform::bDecoderConfigurationsDirty значение false
373 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH265_Apple_Platform::DecoderConfigurations
```

<a id="sym-438654"></a>

## IElectraVideoDecoderH265_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 377 · function

```
void IElectraVideoDecoderH265_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 377–387

```
379 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
380 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
382 Вызывает OutOptions.Emplace(IElectraDecoderFeature::StartcodeToLength, FVariant(int32(0)))
384 Вызывает OutOptions.Emplace(IElectraDecoderFeature::NeedReplayDataOnDecoderLoss, FVariant(true))
385 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MustBeSuspendedInBackground, FVariant(true))
386 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-438655"></a>

## IElectraVideoDecoderH265_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 389 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 389–393

```
391 Объявляет — TSharedPtr<FElectraVideoDecoderH265_Apple, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH265_Apple>(InCodecFormat, InAdditionalOptions);
392 Возвращает New
```

<a id="sym-438656"></a>

## FElectraVideoDecoderH265_Apple::FElectraVideoDecoderH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 395 · function

```
FElectraVideoDecoderH265_Apple::FElectraVideoDecoderH265_Apple(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 395–401

```
396 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
399 Объявляет — const int32 MaxOutputBuffers = static_cast<int32>(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), kDefaultNumReorderFrames));
400 Записывает в NumReorderFrames значение FMath::Max(MaxOutputBuffers, 1)
```

<a id="sym-438657"></a>

## FElectraVideoDecoderH265_Apple::~FElectraVideoDecoderH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 403 · function

```
FElectraVideoDecoderH265_Apple::~FElectraVideoDecoderH265_Apple()
```

AST · строки 403–409

```
406 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
408 Вызывает Close()
```

<a id="sym-438658"></a>

## FElectraVideoDecoderH265_Apple::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 411 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Apple::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 411–436

```
413 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
414 Если (SidebandData.Num())
416   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
417   Вызывает ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
418   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
420     Если (NALUs[i].Type == 33)
422       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe>();
423       Если (ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
425         Возвращает NewSPS
427       Иначе
429         Выходит из ближайшего цикла или switch — break;
433   Вызывает PostError(0, TEXT("Failed to parse codec specific data"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
435 Возвращает nullptr
```

<a id="sym-438659"></a>

## FElectraVideoDecoderH265_Apple::CreateFormatDescriptionFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 440 · function

```
bool FElectraVideoDecoderH265_Apple::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

AST с фрагментами · строки 440–474

```
442 Объявляет — OSStatus Result = -1;
443 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
444 Если (SidebandData.Num())
446   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
447   Вызывает ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
448   Объявляет — int32 NumRecords = NALUs.Num();
449   Если (NumRecords)
451     Объявляет — uint8_t const* * DataPointers = new uint8_t const* [NumRecords];
452     Объявляет — SIZE_T* DataSizes = new SIZE_T [NumRecords];
453     Объявляет — CFDictionaryRef NoExtras = nullptr;
454     Цикл — for(int32 i=0; i<NumRecords; ++i)
456       Записывает в DataPointers[i] значение ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength)
457       Записывает в DataSizes[i] значение NALUs[i].Size
459     Записывает в Result значение CMVideoFormatDescriptionCreateFromHEVCParameterSets(kCFAllocatorDefault, NumRecords, DataPointers, DataSizes, 4, NoExtras, &OutFormatDescription)
460     Операция — delete [] DataPointers
461     Операция — delete [] DataSizes
462     Если (Result == 0)
464       Возвращает true
466     Иначе
466       Если (OutFormatDescription)
468         Вызывает CFRelease(OutFormatDescription)
469         Записывает в OutFormatDescription значение nullptr
473 Возвращает PostError(Result, TEXT("Failed to create video format description from CSD"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
```

<a id="sym-438660"></a>

## FElectraVideoDecoderH265_Apple::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 477 · function

```
void FElectraVideoDecoderH265_Apple::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-438661"></a>

## FElectraVideoDecoderH265_Apple::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 482 · function

```
IElectraDecoder::FError FElectraVideoDecoderH265_Apple::GetError() const
```

AST · строки 482–485

```
484 Возвращает LastError
```

<a id="sym-438662"></a>

## FElectraVideoDecoderH265_Apple::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 487 · function

```
void FElectraVideoDecoderH265_Apple::Close()
```

AST · строки 487–492

```
489 Вызывает ResetToCleanStart()
491 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438663"></a>

## FElectraVideoDecoderH265_Apple::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 494 · function

```
bool FElectraVideoDecoderH265_Apple::ResetToCleanStart()
```

AST · строки 494–500

```
496 Вызывает InternalDecoderDestroy()
497 Вызывает InternalFlushAllInputAndOutput()
498 Записывает в DecodeState значение EDecodeState::Decoding
499 Возвращает !LastError.IsSet()
```

<a id="sym-438664"></a>

## FElectraVideoDecoderH265_Apple::InternalFlushAllInputAndOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 502 · function

```
void FElectraVideoDecoderH265_Apple::InternalFlushAllInputAndOutput()
```

AST · строки 502–513

```
504 Вызывает InDecoderInputLock.Lock()
505 Вызывает InDecoderInput.Empty()
506 Вызывает InDecoderInputLock.Unlock()
508 Вызывает ReadyImageMutex.Lock()
509 Вызывает ReadyImages.Empty()
510 Вызывает ReadyImageMutex.Unlock()
512 Вызывает CurrentOutput.Reset()
```

<a id="sym-438665"></a>

## FElectraVideoDecoderH265_Apple::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 516 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Apple::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 516–535

```
519 Если (!Decoder.IsValid() || !Decoder->DecompressionSession || !Decoder->FormatDescription)
521   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
524 Объявляет — CMFormatDescriptionRef NewFormatDescr = nullptr;
525 Если (!CreateFormatDescriptionFromOptions(NewFormatDescr, CSDAndAdditionalOptions))
527   Вызывает UE_LOGF(LogElectraDecoders, Warning, "No CSD provided to IsCompatibleWith(), returning to drain and reset.")
528   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
531 Объявляет — Boolean bIsCompatible = VTDecompressionSessionCanAcceptFormatDescription(Decoder->DecompressionSession, NewFormatDescr);
532 Вызывает CFRelease(NewFormatDescr)
534 Возвращает bIsCompatible ? IElectraDecoder::ECSDCompatibility::Compatible : IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-438666"></a>

## FElectraVideoDecoderH265_Apple::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 537 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Apple::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 537–669

```
540 Если (LastError.IsSet())
542   Возвращает IElectraDecoder::EDecoderError::Error
546 Если (DecodeState == EDecodeState::Draining)
548   Возвращает IElectraDecoder::EDecoderError::EndOfData
552 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
555 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
557   Возвращает IElectraDecoder::EDecoderError::None
562 Если (CurrentOutput.IsValid())
564   Возвращает IElectraDecoder::EDecoderError::NoBuffer
568 Если (bNewDecoderRequired)
570   Вызывает InternalDecoderDestroy()
574 Если (!Decoder.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
576   Возвращает IElectraDecoder::EDecoderError::Error
580 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
582   Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
584     Записывает в CurrentSPS значение GetSPSFromOptions(InAdditionalOptions)
585     Если (!CurrentSPS.IsValid())
587       Вызывает PostError(0, TEXT("Failed to parse video SPS"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
588       Возвращает IElectraDecoder::EDecoderError::Error
592   Объявляет — CMBlockBufferRef AUDataBlock = nullptr;
593   Объявляет — SIZE_T AUDataSize = (SIZE_T ) InInputAccessUnit.DataSize;
594   Объявляет — OSStatus Result = CMBlockBufferCreateWithMemoryBlock(nullptr, nullptr, AUDataSize, nullptr, nullptr, 0, AUDataSize, kCMBlockBufferAssureMemoryNowFlag, &AUDataBlock);
595   Если (Result != kCMBlockBufferNoErr)
597     Вызывает PostError(Result, TEXT("Failed to create decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
598     Возвращает IElectraDecoder::EDecoderError::Error
600   Записывает в Result значение CMBlockBufferReplaceDataBytes(InInputAccessUnit.Data, AUDataBlock, 0, InInputAccessUnit.DataSize)
601   Если (Result != kCMBlockBufferNoErr)
603     Вызывает PostError(Result, TEXT("Failed to setup decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
604     Возвращает IElectraDecoder::EDecoderError::Error
608   Объявляет — CMSampleTimingInfo TimingInfo;
609   Объявляет — const int64_t HNS_PER_S = 10000000;
610   Записывает в TimingInfo.decodeTimeStamp значение CMTimeMake(InInputAccessUnit.DTS.GetTicks(), HNS_PER_S)
611   Записывает в TimingInfo.presentationTimeStamp значение CMTimeMake(InInputAccessUnit.PTS.GetTicks(), HNS_PER_S)
612   Записывает в TimingInfo.duration значение CMTimeMake(InInputAccessUnit.Duration.GetTicks(), HNS_PER_S)
614   Объявляет — CMSampleBufferRef SampleBufferRef = nullptr;
615   Записывает в Result значение CMSampleBufferCreate(kCFAllocatorDefault, AUDataBlock, true, nullptr, nullptr, Decoder->FormatDescription, 1, 1, &TimingInfo, 0, nullptr, &SampleBufferRef)
617   Вызывает CFRelease(AUDataBlock)
618   Если (Result)
620     Вызывает PostError(Result, TEXT("Failed to create video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
621     Возвращает IElectraDecoder::EDecoderError::Error
625   Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In(new FDecoderInput);
626   Записывает в In->AdditionalOptions значение InAdditionalOptions
627   Записывает в In->AccessUnit значение InInputAccessUnit
628   Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
629   Записывает в In->SPS значение CurrentSPS
632   Записывает в In->AccessUnit.Data значение nullptr
633   Записывает в In->AccessUnit.DataSize значение 0
634   Вызывает InDecoderInputLock.Lock()
635   Вызывает InDecoderInput.Emplace(In)
636   Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
640   Вызывает InDecoderInputLock.Unlock()
643   Объявляет — VTDecodeFrameFlags DecodeFlags = kVTDecodeFrame_EnableAsynchronousDecompression | kVTDecodeFrame_EnableTemporalProcessing;
644   Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::IsLastReplaySample)) != EElectraDecoderFlags::None)
646     Обновляет DecodeFlags операцией |= с kVTDecodeFrame_DoNotOutputFrame
648   Объявляет — VTDecodeInfoFlags InfoFlags = 0;
649   Записывает в Result значение VTDecompressionSessionDecodeFrame(Decoder->DecompressionSession, SampleBufferRef, DecodeFlags, In.Get(), &InfoFlags)
650   Вызывает CFRelease(SampleBufferRef)
651   Если (Result)
653     Вызывает InDecoderInputLock.Lock()
654     Вызывает InDecoderInput.Remove(In)
655     Вызывает InDecoderInputLock.Unlock()
657     Если (Result == kVTInvalidSessionErr)
659       Вызывает InternalFlushAllInputAndOutput()
660       Записывает в bNewDecoderRequired значение true
661       Возвращает IElectraDecoder::EDecoderError::LostDecoder
664     Вызывает PostError(Result, TEXT("Failed to decode video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
665     Возвращает IElectraDecoder::EDecoderError::Error
668 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438667"></a>

## FElectraVideoDecoderH265_Apple::DecodeAccessUnit::__anond46f1b500102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 637 · function

```
FElectraVideoDecoderH265_Apple::DecodeAccessUnit::__anond46f1b500102(const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — []
638 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-438668"></a>

## FElectraVideoDecoderH265_Apple::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 671 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Apple::SendEndOfData()
```

AST · строки 671–693

```
674 Если (LastError.IsSet())
676   Возвращает IElectraDecoder::EDecoderError::Error
680 Если (DecodeState == EDecodeState::Draining)
682   Возвращает IElectraDecoder::EDecoderError::EndOfData
686 Если (Decoder.IsValid())
688   Записывает в DecodeState значение EDecodeState::Draining
690   Вызывает Decoder->Drain()
692 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438669"></a>

## FElectraVideoDecoderH265_Apple::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 695 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Apple::Flush()
```

AST · строки 695–707

```
698 Если (LastError.IsSet())
700   Возвращает IElectraDecoder::EDecoderError::Error
702 Вызывает InternalDecoderDestroy()
703 Вызывает InternalFlushAllInputAndOutput()
704 Вызывает CurrentSPS.Reset()
705 Записывает в DecodeState значение EDecodeState::Decoding
706 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438670"></a>

## FElectraVideoDecoderH265_Apple::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 709 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH265_Apple::HaveOutput()
```

AST · строки 709–754

```
712 Если (LastError.IsSet())
714   Возвращает IElectraDecoder::EOutputStatus::Error
717 Если (CurrentOutput.IsValid())
719   Возвращает IElectraDecoder::EOutputStatus::Available
722 Если (bNewDecoderRequired || !Decoder.IsValid())
724   Возвращает IElectraDecoder::EOutputStatus::NeedInput
728 Если (CheckForAvailableOutput())
730   Объявляет — EConvertResult CnvRes = ConvertDecoderOutput();
731   Если (CnvRes == EConvertResult::Success)
733     Возвращает IElectraDecoder::EOutputStatus::Available
735   Иначе
735     Если (CnvRes == EConvertResult::GotEOS)
738       Записывает в DecodeState значение EDecodeState::Decoding
739       Вызывает InternalFlushAllInputAndOutput()
743       Записывает в bNewDecoderRequired значение true
744       Возвращает IElectraDecoder::EOutputStatus::EndOfData
746     Иначе
748       Возвращает IElectraDecoder::EOutputStatus::Error
753 Возвращает DecodeState == EDecodeState::Draining ? IElectraDecoder::EOutputStatus::TryAgainLater : IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438671"></a>

## FElectraVideoDecoderH265_Apple::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 756 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Apple::GetOutput()
```

AST · строки 756–761

```
758 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
759 Вызывает CurrentOutput.Reset()
760 Возвращает Out
```

<a id="sym-438672"></a>

## FElectraVideoDecoderH265_Apple::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 763 · function

```
void FElectraVideoDecoderH265_Apple::Suspend()
```

AST · строки 763–765

```
764 Пустое тело функции.
```

<a id="sym-438673"></a>

## FElectraVideoDecoderH265_Apple::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 767 · function

```
void FElectraVideoDecoderH265_Apple::Resume()
```

AST · строки 767–769

```
768 Пустое тело функции.
```

<a id="sym-438674"></a>

## FElectraVideoDecoderH265_Apple::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 771 · function

```
bool FElectraVideoDecoderH265_Apple::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 771–777

```
773 Записывает в LastError.Code значение Code
774 Записывает в LastError.SdkCode значение ApiReturnValue
775 Записывает в LastError.Message значение MoveTemp(Message)
776 Возвращает false
```

<a id="sym-438675"></a>

## FElectraVideoDecoderH265_Apple::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 779 · function

```
bool FElectraVideoDecoderH265_Apple::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 779–845

```
781 Объявляет — CMFormatDescriptionRef NewFormatDescr = nullptr;
782 Если (!CreateFormatDescriptionFromOptions(NewFormatDescr, InAdditionalOptions))
784   Возвращает PostError(0, TEXT("Have no CSD to create decoder with"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
787 Записывает в Decoder значение MakeShared<FDecoderHandle, ESPMode::ThreadSafe>()
787 Операция — ;
788 Записывает в Decoder->FormatDescription значение NewFormatDescr
790 Объявляет — VTDecompressionOutputCallbackRecord CallbackRecord;
791 Записывает в CallbackRecord.decompressionOutputCallback значение _DecodeCallback
792 Записывает в CallbackRecord.decompressionOutputRefCon значение this
795 Объявляет — CFMutableDictionaryRef OutputImageFormat = CFDictionaryCreateMutable(nullptr, 3, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
798 Объявляет — constexpr int NumPixelFormats = 4;
799 Объявляет — int PixelFormatTypes[NumPixelFormats] = { kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr10BiPlanarFullRange };
805 Объявляет — CFNumberRef PixelFormats[NumPixelFormats] = { CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[0]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[1]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[2]), CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &PixelFormatTypes[3]) };
811 Объявляет — CFArrayRef PixelFormatArray = CFArrayCreate(kCFAllocatorDefault, (const void**)PixelFormats, NumPixelFormats, &kCFTypeArrayCallBacks);
813 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferPixelFormatTypeKey, PixelFormatArray)
816 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferMetalCompatibilityKey, kCFBooleanTrue)
817 Ветка препроцессора — #if UE_PLATFORM_IOS_ONLY || PLATFORM_TVOS
818   Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferOpenGLESCompatibilityKey, kCFBooleanFalse)
821 Вызывает CFRelease(PixelFormatArray)
822 Цикл — for (int Idx = 0; Idx < NumPixelFormats; ++Idx)
824   Вызывает CFRelease(PixelFormats[Idx])
828 Объявляет — CFMutableDictionaryRef SessionConfiguration = CFDictionaryCreateMutable(nullptr, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
832 Объявляет — OSStatus Result = VTDecompressionSessionCreate(kCFAllocatorDefault, Decoder->FormatDescription, SessionConfiguration, OutputImageFormat, &CallbackRecord, &Decoder->DecompressionSession);
833 Вызывает CFRelease(SessionConfiguration)
834 Вызывает CFRelease(OutputImageFormat)
835 Если (Result != 0)
837   Вызывает PostError(Result, TEXT("VTDecompressionSessionCreate() failed to create video decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
838   Возвращает false
841 Вызывает InternalFlushAllInputAndOutput()
842 Вызывает CurrentSPS.Reset()
843 Записывает в bNewDecoderRequired значение false
844 Возвращает true
```

<a id="sym-438676"></a>

## FElectraVideoDecoderH265_Apple::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 847 · function

```
void FElectraVideoDecoderH265_Apple::InternalDecoderDestroy()
```

AST · строки 847–856

```
849 Если (Decoder.IsValid())
851   Вызывает Decoder->Close()
852   Вызывает Decoder.Reset()
854 Вызывает CurrentSPS.Reset()
855 Вызывает InternalFlushAllInputAndOutput()
```

<a id="sym-438677"></a>

## FElectraVideoDecoderH265_Apple::CheckForAvailableOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 858 · function

```
bool FElectraVideoDecoderH265_Apple::CheckForAvailableOutput()
```

AST · строки 858–869

```
861 Если (!Decoder.IsValid())
863   Возвращает false
866 Объявляет — FScopeLock lock(&ReadyImageMutex);
867 Объявляет — bool bHaveEnough = ReadyImages.Num() >= NumReorderFrames || DecodeState == EDecodeState::Draining;
868 Возвращает bHaveEnough
```

<a id="sym-438678"></a>

## FElectraVideoDecoderH265_Apple::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 871 · function

```
FElectraVideoDecoderH265_Apple::EConvertResult FElectraVideoDecoderH265_Apple::ConvertDecoderOutput()
```

AST · строки 871–947

```
873 Объявляет — FScopeLock lock(&ReadyImageMutex);
874 Если (!ReadyImages.Num())
876   Возвращает DecodeState == EDecodeState::Draining ? EConvertResult::GotEOS : EConvertResult::Success
878 Объявляет — FDecodedImage NextImage(ReadyImages[0]);
879 Вызывает ReadyImages.RemoveAt(0)
880 Вызывает lock.Unlock()
882 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In = NextImage.SourceInfo;
884 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH265_Apple, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH265_Apple>();
885 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
886 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
888 Записывает в NewOutput->Width значение In->SPS->GetWidth()
889 Записывает в NewOutput->Height значение In->SPS->GetHeight()
890 Записывает в NewOutput->Pitch значение NewOutput->Width
892 Записывает в NewOutput->ImageBuffer значение NextImage.ReleaseImageBufferRef()
893 Объявляет — int pixelFormat = CVPixelBufferGetPixelFormatType(NewOutput->ImageBuffer);
895 Выбор ветви — switch(pixelFormat)
897   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
898   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
900     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_NV12
901     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
902     Выходит из ближайшего цикла или switch — break;
904   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
905   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarFullRange
907     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_P010
908     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
909     Выходит из ближайшего цикла или switch — break;
911   Ветка default
913     Вызывает check(!"Unexpected output format!")
914     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_Unknown
915     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
919 Записывает в NewOutput->NumBits значение ElectraVideoDecoderFormatTypesApple::GetNumComponentBitsForPixelFormat(pixelFormat)
920 Если (NewOutput->NumBits < 0)
922   Вызывает PostError(0, TEXT("Unrecognized CVPixelBuffer format (number of bits)"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
923   Возвращает EConvertResult::Failure
926 Вызывает In->SPS->GetCrop(NewOutput->Crop.Left, NewOutput->Crop.Right, NewOutput->Crop.Top, NewOutput->Crop.Bottom)
927 Вызывает In->SPS->GetAspect(NewOutput->AspectW, NewOutput->AspectH)
928 Если (NewOutput->AspectW == 0 || NewOutput->AspectH == 0)
930   Записывает в NewOutput->AspectW значение 1
931   Записывает в NewOutput->AspectH значение 1
934 Объявляет — ElectraDecodersUtil::FFractionalValue fr(In->SPS->GetTiming());
935 Если (fr.Denom)
937   Записывает в NewOutput->FrameRateN значение fr.Num
938   Записывает в NewOutput->FrameRateD значение fr.Denom
941 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("apple")))
942 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("hevc")))
944 Записывает в CurrentOutput значение MoveTemp(NewOutput)
946 Возвращает EConvertResult::Success
```

<a id="sym-438679"></a>

## FElectraVideoDecoderH265_Apple::DecodeCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.cpp, строка 961 · function

```
void FElectraVideoDecoderH265_Apple::DecodeCallback(void * pSrcRef,OSStatus Result,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 961–1007

```
964 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> MatchingInput;
965 Вызывает InDecoderInputLock.Lock()
966 Объявляет — int32 NumCurrentDecodeInputs = InDecoderInput.Num();
967 Цикл — for(int32 i=0; i<NumCurrentDecodeInputs; ++i)
969   Если (InDecoderInput[i].Get() == pSrcRef)
971     Записывает в MatchingInput значение InDecoderInput[i]
972     Вызывает InDecoderInput.RemoveSingle(MatchingInput)
973     Выходит из ближайшего цикла или switch — break;
976 Вызывает InDecoderInputLock.Unlock()
978 Если (!MatchingInput.IsValid())
980   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
981   Завершает вызов без значения
984 Если (Result == 0)
986   Если (imageBuffer != nullptr && (infoFlags & kVTDecodeInfo_FrameDropped) == 0 && !MatchingInput->bDropOutput)
988     Объявляет — FDecodedImage NextImage;
989     Записывает в NextImage.SourceInfo значение MatchingInput
990     Вызывает NextImage.SetImageBufferRef(imageBuffer)
992     Вызывает ReadyImageMutex.Lock()
993     Вызывает ReadyImages.Add(NextImage)
994     Вызывает ReadyImages.Sort()
995     Вызывает ReadyImageMutex.Unlock()
998 Иначе
998   Если (Result == kVTVideoDecoderReferenceMissingErr)
1002   Иначе
1004     Объявляет — FString Msg = FString::Printf(TEXT("Failed to decode video: DecodeCallback() returned Result 0x%x; flags 0x%x"), Result, infoFlags);
1005     Вызывает PostError(Result, Msg, ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
```

<a id="sym-438680"></a>

## IElectraVideoDecoderH265_Apple::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.h, строка 14 · function

```
IElectraVideoDecoderH265_Apple::FSupportedConfiguration::FSupportedConfiguration(int32 InTier,int32 InProfile,uint32 InProfileCompatibility,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum8x8Macroblocks)
```

AST · строки 14–16

```
15 Инициализирует — : Tier(InTier), Profile(InProfile), ProfileCompatibility(InProfileCompatibility), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num8x8Macroblocks(InNum8x8Macroblocks)
16 Пустое тело функции.
```

<a id="sym-438681"></a>

## IElectraVideoDecoderH265_Apple::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.h, строка 27 · prototype

```
void IElectraVideoDecoderH265_Apple::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0439.md#sym-438653)

<a id="sym-438682"></a>

## IElectraVideoDecoderH265_Apple::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.h, строка 29 · prototype

```
void IElectraVideoDecoderH265_Apple::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438654)

<a id="sym-438683"></a>

## IElectraVideoDecoderH265_Apple::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.h, строка 30 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Apple::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438655)

<a id="sym-438684"></a>

## IElectraVideoDecoderH265_Apple::~IElectraVideoDecoderH265_Apple

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Apple/h265/VideoDecoderH265_Apple.h, строка 32 · prototype

```
IElectraVideoDecoderH265_Apple::~IElectraVideoDecoderH265_Apple()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438685"></a>

## FElectraAudioDecoderOutputAAC_DX::~FElectraAudioDecoderOutputAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 30 · function

```
FElectraAudioDecoderOutputAAC_DX::~FElectraAudioDecoderOutputAAC_DX()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMemory::Free(Buffer)
```

<a id="sym-438686"></a>

## FElectraAudioDecoderOutputAAC_DX::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 35 · function

```
FTimespan FElectraAudioDecoderOutputAAC_DX::GetPTS() const
```

AST · строки 35–36

```
36 Возвращает PTS
```

<a id="sym-438687"></a>

## FElectraAudioDecoderOutputAAC_DX::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 37 · function

```
uint64 FElectraAudioDecoderOutputAAC_DX::GetUserValue() const
```

AST · строки 37–38

```
38 Возвращает UserValue
```

<a id="sym-438688"></a>

## FElectraAudioDecoderOutputAAC_DX::GetNumChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 40 · function

```
int32 FElectraAudioDecoderOutputAAC_DX::GetNumChannels() const
```

AST · строки 40–41

```
41 Возвращает NumChannels
```

<a id="sym-438689"></a>

## FElectraAudioDecoderOutputAAC_DX::GetSampleRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 42 · function

```
int32 FElectraAudioDecoderOutputAAC_DX::GetSampleRate() const
```

AST · строки 42–43

```
43 Возвращает SampleRate
```

<a id="sym-438690"></a>

## FElectraAudioDecoderOutputAAC_DX::GetNumFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 44 · function

```
int32 FElectraAudioDecoderOutputAAC_DX::GetNumFrames() const
```

AST · строки 44–45

```
45 Возвращает NumFrames
```

<a id="sym-438691"></a>

## FElectraAudioDecoderOutputAAC_DX::IsInterleaved

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 46 · function

```
bool FElectraAudioDecoderOutputAAC_DX::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–47

```
47 Возвращает true
```

<a id="sym-438692"></a>

## FElectraAudioDecoderOutputAAC_DX::GetChannelPosition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 48 · function

```
EChannelPosition FElectraAudioDecoderOutputAAC_DX::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 48–49

```
49 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-438693"></a>

## FElectraAudioDecoderOutputAAC_DX::GetSampleFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 50 · function

```
ESampleFormat FElectraAudioDecoderOutputAAC_DX::GetSampleFormat() const
```

AST · строки 50–51

```
51 Возвращает ESampleFormat::Float
```

<a id="sym-438694"></a>

## FElectraAudioDecoderOutputAAC_DX::GetBytesPerSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 52 · function

```
int32 FElectraAudioDecoderOutputAAC_DX::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–53

```
53 Возвращает sizeof(float)
```

<a id="sym-438695"></a>

## FElectraAudioDecoderOutputAAC_DX::GetBytesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 54 · function

```
int32 FElectraAudioDecoderOutputAAC_DX::GetBytesPerFrame() const
```

AST · строки 54–55

```
55 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-438696"></a>

## FElectraAudioDecoderOutputAAC_DX::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 56 · function

```
const void * FElectraAudioDecoderOutputAAC_DX::GetData(int32 InChannelNumber) const
```

AST · строки 56–57

```
57 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber : nullptr
```

<a id="sym-438697"></a>

## FElectraAudioDecoderAAC_DX::FElectraAudioDecoderAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 78 · prototype

```
FElectraAudioDecoderAAC_DX::FElectraAudioDecoderAAC_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438731)

<a id="sym-438698"></a>

## FElectraAudioDecoderAAC_DX::~FElectraAudioDecoderAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 79 · prototype

```
FElectraAudioDecoderAAC_DX::~FElectraAudioDecoderAAC_DX()
```

[Разбор связанной реализации](symbols-0439.md#sym-438732)

<a id="sym-438699"></a>

## FElectraAudioDecoderAAC_DX::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 81 · function

```
IElectraDecoder::EType FElectraAudioDecoderAAC_DX::GetType() const
```

AST · строки 81–82

```
82 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-438700"></a>

## FElectraAudioDecoderAAC_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 84 · prototype

```
void FElectraAudioDecoderAAC_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438734)

<a id="sym-438701"></a>

## FElectraAudioDecoderAAC_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 86 · prototype

```
FError FElectraAudioDecoderAAC_DX::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438735)

<a id="sym-438702"></a>

## FElectraAudioDecoderAAC_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 88 · prototype

```
void FElectraAudioDecoderAAC_DX::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438736)

<a id="sym-438703"></a>

## FElectraAudioDecoderAAC_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 89 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438738)

<a id="sym-438704"></a>

## FElectraAudioDecoderAAC_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 90 · prototype

```
bool FElectraAudioDecoderAAC_DX::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438737)

<a id="sym-438705"></a>

## FElectraAudioDecoderAAC_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 92 · prototype

```
EDecoderError FElectraAudioDecoderAAC_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438739)

<a id="sym-438706"></a>

## FElectraAudioDecoderAAC_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 93 · prototype

```
EDecoderError FElectraAudioDecoderAAC_DX::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438741)

<a id="sym-438707"></a>

## FElectraAudioDecoderAAC_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 94 · prototype

```
EDecoderError FElectraAudioDecoderAAC_DX::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438742)

<a id="sym-438708"></a>

## FElectraAudioDecoderAAC_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 95 · prototype

```
EOutputStatus FElectraAudioDecoderAAC_DX::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438743)

<a id="sym-438709"></a>

## FElectraAudioDecoderAAC_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 96 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_DX::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438744)

<a id="sym-438710"></a>

## FElectraAudioDecoderAAC_DX::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 98 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_DX::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–99

```
99 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-438711"></a>

## FElectraAudioDecoderAAC_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 101 · prototype

```
void FElectraAudioDecoderAAC_DX::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438745)

<a id="sym-438712"></a>

## FElectraAudioDecoderAAC_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 102 · prototype

```
void FElectraAudioDecoderAAC_DX::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438746)

<a id="sym-438713"></a>

## FElectraAudioDecoderAAC_DX::FDecoderInput::~FDecoderInput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 107 · function

```
FElectraAudioDecoderAAC_DX::FDecoderInput::~FDecoderInput()
```

Передаёт управление ReleasePayload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает ReleasePayload()
```

<a id="sym-438714"></a>

## FElectraAudioDecoderAAC_DX::FDecoderInput::ReleasePayload

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 111 · function

```
void FElectraAudioDecoderAAC_DX::FDecoderInput::ReleasePayload()
```

AST · строки 111–115

```
113 Вызывает FMemory::Free(InputDataCopy)
114 Записывает в InputDataCopy значение nullptr
```

<a id="sym-438715"></a>

## FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 124 · function

```
FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer()
```

AST · строки 124–131

```
126 Если (OutputBuffer.pSample)
128   Вызывает OutputBuffer.pSample->Release()
130 Вызывает ReleaseEvents()
```

<a id="sym-438716"></a>

## FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::DetachOutputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 132 · function

```
TRefCountPtr<IMFSample> FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::DetachOutputSample()
```

AST · строки 132–142

```
134 Объявляет — TRefCountPtr<IMFSample> pOutputSample;
135 Если (OutputBuffer.pSample)
137   Записывает в pOutputSample значение TRefCountPtr<IMFSample>(OutputBuffer.pSample, false)
138   Записывает в OutputBuffer.pSample значение nullptr
140 Вызывает ReleaseEvents()
141 Возвращает pOutputSample
```

<a id="sym-438717"></a>

## FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::PrepareForProcess

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 143 · function

```
void FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::PrepareForProcess()
```

AST · строки 143–148

```
145 Вызывает ReleaseEvents()
146 Записывает в OutputBuffer.dwStatus значение 0
147 Записывает в OutputBuffer.dwStreamID значение 0
```

<a id="sym-438718"></a>

## FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::ReleaseEvents

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 149 · function

```
void FElectraAudioDecoderAAC_DX::FDecoderOutputBuffer::ReleaseEvents()
```

AST · строки 149–156

```
151 Если (OutputBuffer.pEvents)
153   Вызывает OutputBuffer.pEvents->Release()
154   Записывает в OutputBuffer.pEvents значение nullptr
```

<a id="sym-438719"></a>

## FElectraAudioDecoderAAC_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 167 · prototype

```
void FElectraAudioDecoderAAC_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438747)

<a id="sym-438720"></a>

## FElectraAudioDecoderAAC_DX::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 169 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_DX::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438733)

<a id="sym-438721"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 171 · prototype

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0439.md#sym-438748)

<a id="sym-438722"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 172 · prototype

```
void FElectraAudioDecoderAAC_DX::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438751)

<a id="sym-438723"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 173 · prototype

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438749)

<a id="sym-438724"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 174 · prototype

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderFlush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438750)

<a id="sym-438725"></a>

## FElectraAudioDecoderAAC_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 175 · prototype

```
bool FElectraAudioDecoderAAC_DX::SetDecoderOutputType()
```

[Разбор связанной реализации](symbols-0439.md#sym-438752)

<a id="sym-438726"></a>

## FElectraAudioDecoderAAC_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 176 · prototype

```
bool FElectraAudioDecoderAAC_DX::CreateDecoderOutputBuffer()
```

[Разбор связанной реализации](symbols-0439.md#sym-438753)

<a id="sym-438727"></a>

## FElectraAudioDecoderAAC_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 178 · prototype

```
bool FElectraAudioDecoderAAC_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit)
```

[Разбор связанной реализации](symbols-0439.md#sym-438754)

<a id="sym-438728"></a>

## FElectraAudioDecoderAAC_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 179 · prototype

```
bool FElectraAudioDecoderAAC_DX::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438755)

<a id="sym-438729"></a>

## IElectraAudioDecoderAAC_DX::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 252 · function

```
void IElectraAudioDecoderAAC_DX::GetConfigurationOptions(TMap<FString,FVariant> & OutFeatures)
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-438730"></a>

## IElectraAudioDecoderAAC_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 257 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 257–261

```
259 Объявляет — TSharedPtr<FElectraAudioDecoderAAC_DX, ESPMode::ThreadSafe> New = MakeShared<FElectraAudioDecoderAAC_DX>(InCodecFormat, InAdditionalOptions);
260 Возвращает New
```

<a id="sym-438731"></a>

## FElectraAudioDecoderAAC_DX::FElectraAudioDecoderAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 264 · function

```
FElectraAudioDecoderAAC_DX::FElectraAudioDecoderAAC_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 264–274

```
266 Если (InCodecFormat.CSD.Num())
268   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord = MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>();
269   Если (NewConfigRecord->ParseFrom(InCodecFormat.CSD.GetData(), InCodecFormat.CSD.Num()))
271     Записывает в ConfigRecord значение MoveTemp(NewConfigRecord)
```

<a id="sym-438732"></a>

## FElectraAudioDecoderAAC_DX::~FElectraAudioDecoderAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 277 · function

```
FElectraAudioDecoderAAC_DX::~FElectraAudioDecoderAAC_DX()
```

AST · строки 277–283

```
280 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
282 Вызывает Close()
```

<a id="sym-438733"></a>

## FElectraAudioDecoderAAC_DX::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 286 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_DX::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 286–304

```
288 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
289 Если (SidebandData.Num())
291   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord;
292   Записывает в NewConfigRecord значение MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>()
293   Если (NewConfigRecord->ParseFrom(SidebandData.GetData(), SidebandData.Num()))
295     Возвращает NewConfigRecord
297   Иначе
299     Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
300     Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
303 Возвращает nullptr
```

<a id="sym-438734"></a>

## FElectraAudioDecoderAAC_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 307 · function

```
void FElectraAudioDecoderAAC_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-438735"></a>

## FElectraAudioDecoderAAC_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 312 · function

```
IElectraDecoder::FError FElectraAudioDecoderAAC_DX::GetError() const
```

AST · строки 312–315

```
314 Возвращает LastError
```

<a id="sym-438736"></a>

## FElectraAudioDecoderAAC_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 318 · function

```
void FElectraAudioDecoderAAC_DX::Close()
```

AST · строки 318–323

```
320 Вызывает ResetToCleanStart()
322 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438737"></a>

## FElectraAudioDecoderAAC_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 326 · function

```
bool FElectraAudioDecoderAAC_DX::ResetToCleanStart()
```

AST · строки 326–345

```
328 Если (DecoderTransform.IsValid())
330   Вызывает InternalDecoderFlush()
333 Записывает в DecoderTransform значение nullptr
334 Записывает в CurrentOutputMediaType значение nullptr
335 Вызывает FMemory::Memzero(DecoderInputStreamInfo)
336 Вызывает FMemory::Memzero(DecoderOutputStreamInfo)
337 Вызывает ConfigRecord.Reset()
338 Вызывает CurrentDecoderOutputBuffer.Reset()
339 Вызывает InDecoderInput.Empty()
340 Вызывает CurrentOutput.Reset()
341 Записывает в DecodeState значение EDecodeState::Decoding
342 Записывает в bRequireDiscontinuity значение true
344 Возвращает !LastError.IsSet()
```

<a id="sym-438738"></a>

## FElectraAudioDecoderAAC_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 348 · function

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 348–351

```
350 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-438739"></a>

## FElectraAudioDecoderAAC_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 354 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 354–480

```
357 Если (LastError.IsSet())
359   Возвращает IElectraDecoder::EDecoderError::Error
363 Если (DecodeState == EDecodeState::Draining)
365   Возвращает IElectraDecoder::EDecoderError::EndOfData
370 Если (CurrentOutput.IsValid())
372   Возвращает IElectraDecoder::EDecoderError::NoBuffer
376 Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) != EElectraDecoderFlags::None)
378   Вызывает ConfigRecord.Reset()
379   Вызывает InternalDecoderDestroy()
383 Если (!ConfigRecord.IsValid())
385   Записывает в ConfigRecord значение GetCSDFromOptions(InAdditionalOptions)
386   Если (!ConfigRecord.IsValid())
388     Возвращает IElectraDecoder::EDecoderError::Error
393 Если (!DecoderTransform.IsValid() && !InternalDecoderCreate())
395   Возвращает IElectraDecoder::EDecoderError::Error
399 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
402   Объявляет — TRefCountPtr<IMFSample> InputSample;
403   Если (!CreateInputSample(InputSample, InInputAccessUnit))
405     Возвращает IElectraDecoder::EDecoderError::Error
408   Цикл с условием — while(true)
411     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
413       Возвращает IElectraDecoder::EDecoderError::Error
416     Объявляет — DWORD dwStatus = 0;
417     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
418     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
419     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
421       Если (InputSample.IsValid())
423         Записывает в Result значение DecoderTransform->ProcessInput(0, InputSample.GetReference(), 0)
424         Если (FAILED(Result))
426           Вызывает PostError(Result, TEXT("Failed to process audio decoder input"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_INPUT)
427           Возвращает IElectraDecoder::EDecoderError::Error
430         Записывает в InputSample значение nullptr
433         Объявляет — FDecoderInput In;
434         Записывает в In.AdditionalOptions значение InAdditionalOptions
435         Записывает в In.AccessUnit значение InInputAccessUnit
439         Записывает в In.AccessUnit.Data значение nullptr
441         Вызывает InDecoderInput.Emplace(MoveTemp(In))
442         Вызывает InDecoderInput.Sort([](const FDecoderInput& e1, const FDecoderInput& e2) { return e1.AccessUnit.PTS < e2.AccessUnit.PTS; })
447       Иначе
450         Возвращает IElectraDecoder::EDecoderError::None
453     Иначе
453       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
455         Если (!SetDecoderOutputType())
457           Возвращает IElectraDecoder::EDecoderError::Error
459         Вызывает CurrentDecoderOutputBuffer.Reset()
461       Иначе
461         Если (SUCCEEDED(Result))
463           Если (!ConvertDecoderOutput())
465             Возвращает IElectraDecoder::EDecoderError::Error
468           Возвращает InputSample.IsValid() ? IElectraDecoder::EDecoderError::NoBuffer : IElectraDecoder::EDecoderError::None
470         Иначе
472           Вызывает PostError(Result, TEXT("Failed to process audio decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
473           Вызывает CurrentDecoderOutputBuffer.Reset()
474           Возвращает IElectraDecoder::EDecoderError::Error
479 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438740"></a>

## FElectraAudioDecoderAAC_DX::DecodeAccessUnit::__anon22daf48b0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 443 · function

```
FElectraAudioDecoderAAC_DX::DecodeAccessUnit::__anon22daf48b0202(const FDecoderInput& e1, const FDecoderInput& e2)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — []
444 Возвращает e1.AccessUnit.PTS < e2.AccessUnit.PTS
```

<a id="sym-438741"></a>

## FElectraAudioDecoderAAC_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 483 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_DX::SendEndOfData()
```

AST · строки 483–507

```
486 Если (LastError.IsSet())
488   Возвращает IElectraDecoder::EDecoderError::Error
492 Если (DecodeState == EDecodeState::Draining)
494   Возвращает IElectraDecoder::EDecoderError::EndOfData
498 Если (DecoderTransform.IsValid())
500   Если (!InternalDecoderDrain())
502     Возвращает IElectraDecoder::EDecoderError::Error
504   Записывает в DecodeState значение EDecodeState::Draining
506 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438742"></a>

## FElectraAudioDecoderAAC_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 510 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_DX::Flush()
```

AST · строки 510–536

```
513 Если (LastError.IsSet())
515   Возвращает IElectraDecoder::EDecoderError::Error
517 Если (DecoderTransform.IsValid())
519   Если (!InternalDecoderFlush())
521     Возвращает IElectraDecoder::EDecoderError::Error
523   Объявляет — HRESULT Result = DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
524   Если (FAILED(Result))
526     Вызывает PostError(Result, TEXT("Failed to flush and restart audio decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
527     Возвращает IElectraDecoder::EDecoderError::Error
529   Записывает в DecodeState значение EDecodeState::Decoding
530   Вызывает CurrentDecoderOutputBuffer.Reset()
531   Записывает в bRequireDiscontinuity значение true
532   Вызывает InDecoderInput.Empty()
533   Вызывает CurrentOutput.Reset()
535 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438743"></a>

## FElectraAudioDecoderAAC_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 539 · function

```
IElectraDecoder::EOutputStatus FElectraAudioDecoderAAC_DX::HaveOutput()
```

AST · строки 539–611

```
542 Если (LastError.IsSet())
544   Возвращает IElectraDecoder::EOutputStatus::Error
547 Если (CurrentOutput.IsValid())
549   Возвращает IElectraDecoder::EOutputStatus::Available
553 Если (DecoderTransform.IsValid())
555   Цикл с условием — while(true)
558     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
560       Возвращает IElectraDecoder::EOutputStatus::Error
563     Объявляет — DWORD dwStatus = 0;
564     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
565     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
566     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
568       Если (DecodeState == EDecodeState::Draining)
570         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0)
571         Вызывает check(SUCCEEDED(Result))
572         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
573         Если (FAILED(Result))
575           Вызывает PostError(Result, TEXT("Failed to flush and restart audio decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
576           Возвращает IElectraDecoder::EOutputStatus::Error
578         Записывает в DecodeState значение EDecodeState::Decoding
579         Вызывает CurrentDecoderOutputBuffer.Reset()
580         Записывает в bRequireDiscontinuity значение true
581         Вызывает InDecoderInput.Empty()
582         Возвращает IElectraDecoder::EOutputStatus::EndOfData
584       Иначе
586         Возвращает IElectraDecoder::EOutputStatus::NeedInput
589     Иначе
589       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
591         Если (!SetDecoderOutputType())
593           Возвращает IElectraDecoder::EOutputStatus::Error
595         Вызывает CurrentDecoderOutputBuffer.Reset()
597       Иначе
597         Если (SUCCEEDED(Result))
599           Возвращает ConvertDecoderOutput() ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
601         Иначе
603           Вызывает PostError(Result, TEXT("Failed to process audio decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
604           Вызывает CurrentDecoderOutputBuffer.Reset()
605           Возвращает IElectraDecoder::EOutputStatus::Error
610 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438744"></a>

## FElectraAudioDecoderAAC_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 614 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_DX::GetOutput()
```

AST · строки 614–619

```
616 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
617 Вызывает CurrentOutput.Reset()
618 Возвращает Out
```

<a id="sym-438745"></a>

## FElectraAudioDecoderAAC_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 622 · function

```
void FElectraAudioDecoderAAC_DX::Suspend()
```

AST · строки 622–624

```
623 Пустое тело функции.
```

<a id="sym-438746"></a>

## FElectraAudioDecoderAAC_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 627 · function

```
void FElectraAudioDecoderAAC_DX::Resume()
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-438747"></a>

## FElectraAudioDecoderAAC_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 632 · function

```
void FElectraAudioDecoderAAC_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

AST · строки 632–637

```
634 Записывает в LastError.Code значение Code
635 Записывает в LastError.SdkCode значение ApiReturnValue
636 Записывает в LastError.Message значение MoveTemp(Message)
```

<a id="sym-438748"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 641 · function

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderCreate()
```

AST · строки 641–685

```
643 Объявляет — const uint8 NumChannelsForConfig[16] = { 0, 1, 2, 3, 4, 5, 6, 7, 0, 0, 0, 7, 8, 0, 8, 0 };
645 Объявляет — TRefCountPtr<IMFTransform> Decoder;
646 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
647 Объявляет — HRESULT Result;
650 Вызывает VERIFY_HR(CoCreateInstance(MFTmsAACDecoder_Audio, nullptr, CLSCTX_INPROC_SERVER, IID_IMFTransform, reinterpret_cast<void**>(&Decoder)), TEXT("CoCreateInstance failed"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
653 Вызывает VERIFY_HR(MFCreateMediaType(MediaType.GetInitReference()), TEXT("MFCreateMediaType failed"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
654 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio), TEXT("Failed to set input media type for audio"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
655 Объявляет — UINT32 PayloadType = 0;
656 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_SUBTYPE, MEDIASUBTYPE_RAW_AAC1_Audio), TEXT("Failed to set input media audio type to RAW AAC"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
657 Вызывает VERIFY_HR(MediaType->SetUINT32(MF_MT_AAC_PAYLOAD_TYPE, PayloadType), TEXT("Failed to set input media audio payload type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
658 Вызывает VERIFY_HR(MediaType->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, ConfigRecord->SamplingRate), FString::Printf(TEXT("Failed to set input audio sampling rate to %u"), ConfigRecord->SamplingRate), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
660 Вызывает check(ConfigRecord->ChannelConfiguration < 16)
661 Если (NumChannelsForConfig[ConfigRecord->ChannelConfiguration])
663   Вызывает VERIFY_HR(MediaType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, NumChannelsForConfig[ConfigRecord->ChannelConfiguration]), FString::Printf(TEXT("Failed to set input audio number of channels for configuration %u"), ConfigRecord->ChannelConfiguration), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
665 Вызывает VERIFY_HR(MediaType->SetBlob(MF_MT_USER_DATA, ConfigRecord->GetCodecSpecificData().GetData(), ConfigRecord->GetCodecSpecificData().Num()), TEXT("Failed to set input audio CSD"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
667 Вызывает VERIFY_HR(Decoder->SetInputType(0, MediaType, 0), TEXT("Failed to set audio decoder input type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
668 Записывает в DecoderTransform значение Decoder
671 Если (!SetDecoderOutputType())
673   Вызывает InternalDecoderDestroy()
674   Возвращает false
677 Вызывает VERIFY_HR(DecoderTransform->GetInputStreamInfo(0, &DecoderInputStreamInfo), TEXT("Failed to get audio decoder input stream information"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
678 Вызывает VERIFY_HR(DecoderTransform->GetOutputStreamInfo(0, &DecoderOutputStreamInfo), TEXT("Failed to get audio decoder output stream information"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
681 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0), TEXT("Failed to set audio decoder stream begin"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
682 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0), TEXT("Failed to start audio decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
684 Возвращает true
```

<a id="sym-438749"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 688 · function

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderDrain()
```

AST · строки 688–694

```
690 Объявляет — HRESULT Result;
691 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set audio decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
692 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0), TEXT("Failed to issue audio decoder drain command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
693 Возвращает true
```

<a id="sym-438750"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 697 · function

```
bool FElectraAudioDecoderAAC_DX::InternalDecoderFlush()
```

AST · строки 697–703

```
699 Объявляет — HRESULT Result;
700 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set audio decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
701 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0), TEXT("Failed to issue audio decoder flush command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
702 Возвращает true
```

<a id="sym-438751"></a>

## FElectraAudioDecoderAAC_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 706 · function

```
void FElectraAudioDecoderAAC_DX::InternalDecoderDestroy()
```

AST · строки 706–713

```
708 Записывает в DecoderTransform значение nullptr
709 Записывает в CurrentOutputMediaType значение nullptr
710 Вызывает FMemory::Memzero(DecoderInputStreamInfo)
711 Вызывает FMemory::Memzero(DecoderOutputStreamInfo)
712 Вызывает CurrentDecoderOutputBuffer.Reset()
```

<a id="sym-438752"></a>

## FElectraAudioDecoderAAC_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 716 · function

```
bool FElectraAudioDecoderAAC_DX::SetDecoderOutputType()
```

AST · строки 716–742

```
718 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
719 Объявляет — HRESULT Result;
720 Объявляет — uint32 TypeIndex = 0;
721 Цикл с условием — while(SUCCEEDED(DecoderTransform->GetOutputAvailableType(0, TypeIndex++, MediaType.GetInitReference())))
723   Объявляет — GUID Subtype;
724   Записывает в Result значение MediaType->GetGUID(MF_MT_SUBTYPE, &Subtype)
727   Если (SUCCEEDED(Result) && Subtype == MFAudioFormat_Float)
729     Вызывает VERIFY_HR(DecoderTransform->SetOutputType(0, MediaType, 0), TEXT("Failed to set audio decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
730     Записывает в CurrentOutputMediaType значение MediaType
731     Возвращает true
733   Иначе
733     Если (SUCCEEDED(Result) && Subtype == MFAudioFormat_PCM)
735       Вызывает VERIFY_HR(DecoderTransform->SetOutputType(0, MediaType, 0), TEXT("Failed to set audio decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
736       Записывает в CurrentOutputMediaType значение MediaType
737       Возвращает true
740 Вызывает PostError(S_OK, TEXT("Failed to set audio decoder output type to PCM"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
741 Возвращает false
```

<a id="sym-438753"></a>

## FElectraAudioDecoderAAC_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 745 · function

```
bool FElectraAudioDecoderAAC_DX::CreateDecoderOutputBuffer()
```

AST · строки 745–772

```
747 Объявляет — HRESULT Result;
748 Объявляет — TUniquePtr<FDecoderOutputBuffer> NewDecoderOutputBuffer(new FDecoderOutputBuffer);
750 Вызывает VERIFY_HR(DecoderTransform->GetOutputStreamInfo(0, &NewDecoderOutputBuffer->OutputStreamInfo), TEXT("Failed to get audio decoder output stream information"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
752 Если ((NewDecoderOutputBuffer->OutputStreamInfo.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) == 0)
755   Объявляет — TRefCountPtr<IMFSample> OutputSample;
756   Объявляет — TRefCountPtr<IMFMediaBuffer> OutputBuffer;
757   Вызывает VERIFY_HR(MFCreateSample(OutputSample.GetInitReference()), TEXT("Failed to create output sample for audio decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
758   Если (NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment > 0)
760     Вызывает VERIFY_HR(MFCreateAlignedMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment, OutputBuffer.GetInitReference()), TEXT("Failed to create aligned output buffer for audio decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
762   Иначе
764     Вызывает VERIFY_HR(MFCreateMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, OutputBuffer.GetInitReference()), TEXT("Failed to create output buffer for audio decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
766   Вызывает VERIFY_HR(OutputSample->AddBuffer(OutputBuffer.GetReference()), TEXT("Failed to add sample buffer to output sample for audio decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
767   Вызывает (NewDecoderOutputBuffer->OutputBuffer.pSample = OutputSample.GetReference())->AddRef()
768   Записывает в OutputSample значение nullptr
770 Записывает в CurrentDecoderOutputBuffer значение MoveTemp(NewDecoderOutputBuffer)
771 Возвращает true
```

<a id="sym-438754"></a>

## FElectraAudioDecoderAAC_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 775 · function

```
bool FElectraAudioDecoderAAC_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit)
```

AST · строки 775–804

```
778 Объявляет — TRefCountPtr<IMFMediaBuffer> InputSampleBuffer;
779 Объявляет — BYTE* pbNewBuffer = nullptr;
780 Объявляет — DWORD dwMaxBufferSize = 0;
781 Объявляет — DWORD dwSize = 0;
782 Объявляет — LONGLONG llSampleTime = 0;
783 Объявляет — HRESULT Result;
785 Вызывает VERIFY_HR(MFCreateSample(InputSample.GetInitReference()), TEXT("Failed to create audio decoder input sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
786 Вызывает VERIFY_HR(MFCreateMemoryBuffer((DWORD)InInputAccessUnit.DataSize, InputSampleBuffer.GetInitReference()), TEXT("Failed to create audio decoder input sample memory buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
787 Вызывает VERIFY_HR(InputSample->AddBuffer(InputSampleBuffer.GetReference()), TEXT("Failed to set audio decoder input buffer with sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
788 Вызывает VERIFY_HR(InputSampleBuffer->Lock(&pbNewBuffer, &dwMaxBufferSize, &dwSize), TEXT("Failed to lock audio decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
789 Вызывает FMemory::Memcpy(pbNewBuffer, InInputAccessUnit.Data, InInputAccessUnit.DataSize)
790 Вызывает VERIFY_HR(InputSampleBuffer->Unlock(), TEXT("Failed to unlock audio decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
791 Вызывает VERIFY_HR(InputSampleBuffer->SetCurrentLength((DWORD)InInputAccessUnit.DataSize), TEXT("Failed to set audio decoder input sample buffer length"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
793 Записывает в llSampleTime значение InInputAccessUnit.PTS.GetTicks()
794 Вызывает VERIFY_HR(InputSample->SetSampleTime(llSampleTime), TEXT("Failed to set audio decoder input sample decode time"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
795 Записывает в llSampleTime значение InInputAccessUnit.Duration.GetTicks()
796 Вызывает VERIFY_HR(InputSample->SetSampleDuration(llSampleTime), TEXT("Failed to set audio decode input sample duration"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
797 Если (bRequireDiscontinuity)
799   Записывает в bRequireDiscontinuity значение false
800   Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_Discontinuity, 1), TEXT("Failed to set audio decoder input discontinuity"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
803 Возвращает true
```

<a id="sym-438755"></a>

## FElectraAudioDecoderAAC_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.cpp, строка 807 · function

```
bool FElectraAudioDecoderAAC_DX::ConvertDecoderOutput()
```

AST · строки 807–916

```
809 Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = CurrentDecoderOutputBuffer->DetachOutputSample();
810 Вызывает CurrentDecoderOutputBuffer.Reset()
811 Если (!DecodedOutputSample.IsValid())
813   Вызывает PostError(0, TEXT("There is no output sample to convert!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
814   Возвращает false
819 Если (!InDecoderInput.Num())
821   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
822   Возвращает false
824 Объявляет — FDecoderInput MatchingInput = InDecoderInput[0];
825 Вызывает InDecoderInput.RemoveAt(0)
827 Объявляет — TRefCountPtr<IMFMediaBuffer> DecodedLinearOutputBuffer;
828 Объявляет — DWORD dwBufferLen;
829 Объявляет — BYTE* pDecompressedData = nullptr;
830 Объявляет — LONGLONG llTimeStamp = 0;
831 Объявляет — WAVEFORMATEXTENSIBLE OutputWaveFormat;
832 Объявляет — WAVEFORMATEX* OutputWaveFormatPtr = nullptr;
833 Объявляет — UINT32 WaveFormatSize = 0;
834 Объявляет — HRESULT Result;
836 Вызывает VERIFY_HR(DecodedOutputSample->GetSampleTime(&llTimeStamp), TEXT("Failed to get audio decoder output sample timestamp"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
837 Вызывает VERIFY_HR(DecodedOutputSample->ConvertToContiguousBuffer(DecodedLinearOutputBuffer.GetInitReference()), TEXT("Failed to convert audio decoder output sample to contiguous buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
838 Вызывает VERIFY_HR(DecodedLinearOutputBuffer->GetCurrentLength(&dwBufferLen), TEXT("Failed to get audio decoder output buffer current length"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
839 Вызывает VERIFY_HR(MFCreateWaveFormatExFromMFMediaType(CurrentOutputMediaType.GetReference(), &OutputWaveFormatPtr, &WaveFormatSize, MFWaveFormatExConvertFlag_ForceExtensible), TEXT("Failed to create audio decoder output buffer format info"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
840 Если (WaveFormatSize < sizeof(OutputWaveFormat))
842   Вызывает PostError(0, TEXT("Converted wave format struct is not at least a WAVEFORMATEXTENSIBLE"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
843   Возвращает false
845 Вызывает FMemory::Memcpy(&OutputWaveFormat, OutputWaveFormatPtr, sizeof(OutputWaveFormat))
846 Если (OutputWaveFormatPtr->wFormatTag != WAVE_FORMAT_EXTENSIBLE)
848   Вызывает PostError(0, TEXT("Converted wave format struct is not a WAVEFORMATEXTENSIBLE!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
849   Возвращает false
851 Вызывает CoTaskMemFree(OutputWaveFormatPtr)
852 Записывает в OutputWaveFormatPtr значение nullptr
853 Если (OutputWaveFormat.SubFormat != MEDIASUBTYPE_PCM && OutputWaveFormat.SubFormat != MEDIASUBTYPE_FLOAT)
855   Вызывает PostError(0, TEXT("Converted wave format struct is neither int16 nor float!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
856   Возвращает false
859 Если (OutputWaveFormat.dwChannelMask == 0)
861   Вызывает PostError(0, TEXT("Converted wave format struct has a channel mask of zero!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
862   Возвращает false
865 Объявляет — TSharedPtr<FElectraAudioDecoderOutputAAC_DX, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraAudioDecoderOutputAAC_DX>();
866 Записывает в NewOutput->PTS значение MatchingInput.AccessUnit.PTS
867 Записывает в NewOutput->UserValue значение MatchingInput.AccessUnit.UserValue
868 Записывает в NewOutput->NumChannels значение (int32) OutputWaveFormat.Format.nChannels
869 Записывает в NewOutput->SampleRate значение (int32) OutputWaveFormat.Format.nSamplesPerSec
871 Объявляет — int32 FrameSize = OutputWaveFormat.Format.wBitsPerSample / 8 * OutputWaveFormat.Format.nChannels;
872 Объявляет — int32 NumFramesProduced = dwBufferLen / FrameSize;
875 Объявляет — int32 nCh = 0;
876 Цикл — for(int32 i=0; i<32; ++i)
878   Если ((OutputWaveFormat.dwChannelMask & (1<<i)) != 0)
880     Записывает в NewOutput->ChannelPositions[nCh++] значение ChannelBitsToPosition[i]
883 Если (nCh != OutputWaveFormat.Format.nChannels)
885   Вызывает PostError(0, TEXT("Converted wave format struct has a mismatch between number of channels and bits set in the channel mask!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
886   Возвращает false
889 Записывает в NewOutput->NumFrames значение NumFramesProduced
890 Записывает в NewOutput->Buffer значение static_cast<float*>(FMemory::Malloc(sizeof(float) * NewOutput->NumChannels * NewOutput->NumFrames))
891 Если (!NewOutput->Buffer)
893   Вызывает PostError(0, TEXT("Could not allocate memory for decoded samples!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
894   Возвращает false
898 Объявляет — DWORD dwMaxBufferLen, dwBufferLen2;
899 Вызывает VERIFY_HR(DecodedLinearOutputBuffer->Lock(&pDecompressedData, &dwMaxBufferLen, &dwBufferLen2), TEXT("Failed to lock audio decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
900 Вызывает check(dwBufferLen == dwBufferLen2)
901 Объявляет — float* Dest = NewOutput->Buffer;
902 Если (OutputWaveFormat.SubFormat == MEDIASUBTYPE_FLOAT)
904   Объявляет — const float* Source = reinterpret_cast<const float*>(pDecompressedData);
905   Вызывает FMemory::Memcpy(Dest, Source, sizeof(float) * NewOutput->NumChannels * NewOutput->NumFrames)
907 Иначе
909   Объявляет — const int16* Source = reinterpret_cast<const int16*>(pDecompressedData);
910   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(Source, NewOutput->NumChannels* NewOutput->NumFrames) , MakeArrayView(Dest, NewOutput->NumChannels* NewOutput->NumFrames))
913 Вызывает DecodedLinearOutputBuffer->Unlock()
914 Записывает в CurrentOutput значение MoveTemp(NewOutput)
915 Возвращает true
```

<a id="sym-438756"></a>

## IElectraAudioDecoderAAC_DX::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.h, строка 12 · prototype

```
void IElectraAudioDecoderAAC_DX::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438729)

<a id="sym-438757"></a>

## IElectraAudioDecoderAAC_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.h, строка 13 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438730)

<a id="sym-438758"></a>

## IElectraAudioDecoderAAC_DX::~IElectraAudioDecoderAAC_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/AudioDecoderAAC_DX.h, строка 15 · prototype

```
IElectraAudioDecoderAAC_DX::~IElectraAudioDecoderAAC_DX()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438759"></a>

## FElectraVideoDecoderOutputH264_DX::~FElectraVideoDecoderOutputH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 65 · function

```
FElectraVideoDecoderOutputH264_DX::~FElectraVideoDecoderOutputH264_DX()
```

AST · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-438760"></a>

## FElectraVideoDecoderOutputH264_DX::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 68 · function

```
FTimespan FElectraVideoDecoderOutputH264_DX::GetPTS() const
```

AST · строки 68–69

```
69 Возвращает PTS
```

<a id="sym-438761"></a>

## FElectraVideoDecoderOutputH264_DX::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 70 · function

```
uint64 FElectraVideoDecoderOutputH264_DX::GetUserValue() const
```

AST · строки 70–71

```
71 Возвращает UserValue
```

<a id="sym-438762"></a>

## FElectraVideoDecoderOutputH264_DX::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 73 · function

```
EOutputType FElectraVideoDecoderOutputH264_DX::GetOutputType() const
```

AST · строки 73–74

```
74 Возвращает EOutputType::Output
```

<a id="sym-438763"></a>

## FElectraVideoDecoderOutputH264_DX::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 75 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetWidth() const
```

AST · строки 75–76

```
76 Возвращает Width
```

<a id="sym-438764"></a>

## FElectraVideoDecoderOutputH264_DX::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 77 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetHeight() const
```

AST · строки 77–78

```
78 Возвращает Height
```

<a id="sym-438765"></a>

## FElectraVideoDecoderOutputH264_DX::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 79 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetDecodedWidth() const
```

AST · строки 79–80

```
80 Возвращает DecodedWidth
```

<a id="sym-438766"></a>

## FElectraVideoDecoderOutputH264_DX::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 81 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetDecodedHeight() const
```

AST · строки 81–82

```
82 Возвращает DecodedHeight
```

<a id="sym-438767"></a>

## FElectraVideoDecoderOutputH264_DX::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 83 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH264_DX::GetCropValues() const
```

AST · строки 83–84

```
84 Возвращает Crop
```

<a id="sym-438768"></a>

## FElectraVideoDecoderOutputH264_DX::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 85 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetAspectRatioW() const
```

AST · строки 85–86

```
86 Возвращает AspectW
```

<a id="sym-438769"></a>

## FElectraVideoDecoderOutputH264_DX::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 87 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetAspectRatioH() const
```

AST · строки 87–88

```
88 Возвращает AspectH
```

<a id="sym-438770"></a>

## FElectraVideoDecoderOutputH264_DX::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 89 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetFrameRateNumerator() const
```

AST · строки 89–90

```
90 Возвращает FrameRateN
```

<a id="sym-438771"></a>

## FElectraVideoDecoderOutputH264_DX::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 91 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetFrameRateDenominator() const
```

AST · строки 91–92

```
92 Возвращает FrameRateD
```

<a id="sym-438772"></a>

## FElectraVideoDecoderOutputH264_DX::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 93 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetNumberOfBits() const
```

AST · строки 93–94

```
94 Возвращает NumBits
```

<a id="sym-438773"></a>

## FElectraVideoDecoderOutputH264_DX::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 95 · function

```
void FElectraVideoDecoderOutputH264_DX::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–96

```
96 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438774"></a>

## FElectraVideoDecoderOutputH264_DX::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 97 · function

```
void * FElectraVideoDecoderOutputH264_DX::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 97–126

```
99 Выбор ветви — switch(InTypeOfHandle)
101   Ветка препроцессора — #if ELECTRA_HAVE_IMAGEBUFFERS
102     Ветка EElectraDecoderPlatformOutputHandleType::ImageBuffers
106       Возвращает Buffer.Resource.IsValid() ? static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FElectraVideoDecoderOutputH264_DX*>(this)) : nullptr
109   Ветка EElectraDecoderPlatformOutputHandleType::MFSample
111     Возвращает MFSample.GetReference()
113   Ветка EElectraDecoderPlatformOutputHandleType::DXDevice
115     Возвращает Ctx.DxDevice.GetReference()
117   Ветка EElectraDecoderPlatformOutputHandleType::DXDeviceContext
119     Возвращает Ctx.DxDeviceContext.GetReference()
121   Ветка default
123     Возвращает nullptr
```

<a id="sym-438775"></a>

## FElectraVideoDecoderOutputH264_DX::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 127 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH264_DX::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 127–128

```
128 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438776"></a>

## FElectraVideoDecoderOutputH264_DX::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 136 · function

```
uint32 FElectraVideoDecoderOutputH264_DX::GetCodec4CC() const
```

AST · строки 136–139

```
138 Возвращает *(uint32*)"h264"
```

<a id="sym-438777"></a>

## FElectraVideoDecoderOutputH264_DX::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 142 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetNumberOfBuffers() const
```

AST · строки 142–145

```
144 Возвращает 1
```

<a id="sym-438778"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 148 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FElectraVideoDecoderOutputH264_DX::GetBufferDataByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 148–152

```
151 Возвращает nullptr
```

<a id="sym-438779"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 155 · function

```
void * FElectraVideoDecoderOutputH264_DX::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 155–162

```
157 Если (InBufferIndex == 0)
159   Возвращает Buffer.Resource.GetReference()
161 Возвращает nullptr
```

<a id="sym-438780"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 164 · function

```
bool FElectraVideoDecoderOutputH264_DX::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 164–177

```
166 Если (InBufferIndex == 0)
168   Ветка препроцессора — #if ALLOW_MFSAMPLE_WITH_DX12
169     Записывает в SyncObject значение { Buffer.DecoderSync.GetReference(), 0, Buffer.MFSample }
171     Ветка препроцессора — #else
172       Записывает в SyncObject значение { Buffer.Fence.GetReference(), Buffer.FenceValue, nullptr }
174   Возвращает true
176 Возвращает false
```

<a id="sym-438781"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 180 · function

```
EPixelFormat FElectraVideoDecoderOutputH264_DX::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 180–187

```
182 Если (InBufferIndex == 0)
184   Возвращает (EPixelFormat)ElectraDecodersUtil::GetVariantValueSafeU64(ExtraValues, TEXT("pixfmt"), (uint64)EPixelFormat::PF_Unknown)
186 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-438782"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 190 · function

```
EElectraTextureSamplePixelEncoding FElectraVideoDecoderOutputH264_DX::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 190–197

```
192 Если (InBufferIndex == 0)
194   Возвращает (EElectraTextureSamplePixelEncoding)ElectraDecodersUtil::GetVariantValueSafeU64(ExtraValues, TEXT("pixenc"), (uint64)EElectraTextureSamplePixelEncoding::Native)
196 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-438783"></a>

## FElectraVideoDecoderOutputH264_DX::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 200 · function

```
int32 FElectraVideoDecoderOutputH264_DX::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 200–207

```
202 Если (InBufferIndex == 0)
204   Возвращает Pitch
206 Возвращает 0
```

<a id="sym-438784"></a>

## FElectraVideoDecoderH264_DX::FElectraVideoDecoderH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 246 · prototype

```
FElectraVideoDecoderH264_DX::FElectraVideoDecoderH264_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438819)

<a id="sym-438785"></a>

## FElectraVideoDecoderH264_DX::~FElectraVideoDecoderH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 248 · prototype

```
FElectraVideoDecoderH264_DX::~FElectraVideoDecoderH264_DX()
```

[Разбор связанной реализации](symbols-0439.md#sym-438820)

<a id="sym-438786"></a>

## FElectraVideoDecoderH264_DX::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 250 · function

```
IElectraDecoder::EType FElectraVideoDecoderH264_DX::GetType() const
```

AST · строки 250–251

```
251 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438787"></a>

## FElectraVideoDecoderH264_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 253 · prototype

```
void FElectraVideoDecoderH264_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438823)

<a id="sym-438788"></a>

## FElectraVideoDecoderH264_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 255 · prototype

```
FError FElectraVideoDecoderH264_DX::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438824)

<a id="sym-438789"></a>

## FElectraVideoDecoderH264_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 257 · prototype

```
void FElectraVideoDecoderH264_DX::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438825)

<a id="sym-438790"></a>

## FElectraVideoDecoderH264_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 258 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438827)

<a id="sym-438791"></a>

## FElectraVideoDecoderH264_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 259 · prototype

```
bool FElectraVideoDecoderH264_DX::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438826)

<a id="sym-438792"></a>

## FElectraVideoDecoderH264_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 261 · prototype

```
EDecoderError FElectraVideoDecoderH264_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438828)

<a id="sym-438793"></a>

## FElectraVideoDecoderH264_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 262 · prototype

```
EDecoderError FElectraVideoDecoderH264_DX::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438830)

<a id="sym-438794"></a>

## FElectraVideoDecoderH264_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 263 · prototype

```
EDecoderError FElectraVideoDecoderH264_DX::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438831)

<a id="sym-438795"></a>

## FElectraVideoDecoderH264_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 264 · prototype

```
EOutputStatus FElectraVideoDecoderH264_DX::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438832)

<a id="sym-438796"></a>

## FElectraVideoDecoderH264_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 265 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438833)

<a id="sym-438797"></a>

## FElectraVideoDecoderH264_DX::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 267 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::CreateBitstreamProcessor()
```

AST · строки 267–272

```
269 Объявляет — TMap<FString, FVariant> DecoderFeatures;
270 Вызывает GetFeatures(DecoderFeatures)
271 Возвращает FElectraDecoderBitstreamProcessorH264::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438798"></a>

## FElectraVideoDecoderH264_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 274 · prototype

```
void FElectraVideoDecoderH264_DX::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438834)

<a id="sym-438799"></a>

## FElectraVideoDecoderH264_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 275 · prototype

```
void FElectraVideoDecoderH264_DX::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438835)

<a id="sym-438800"></a>

## FElectraVideoDecoderH264_DX::FDecoderInput::~FDecoderInput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 280 · function

```
FElectraVideoDecoderH264_DX::FDecoderInput::~FDecoderInput()
```

Передаёт управление ReleasePayload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает ReleasePayload()
```

<a id="sym-438801"></a>

## FElectraVideoDecoderH264_DX::FDecoderInput::ReleasePayload

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 284 · function

```
void FElectraVideoDecoderH264_DX::FDecoderInput::ReleasePayload()
```

AST · строки 284–288

```
286 Вызывает FMemory::Free(InputDataCopy)
287 Записывает в InputDataCopy значение nullptr
```

<a id="sym-438802"></a>

## FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 298 · function

```
FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer()
```

AST · строки 298–305

```
300 Если (OutputBuffer.pSample)
302   Вызывает OutputBuffer.pSample->Release()
304 Вызывает ReleaseEvents()
```

<a id="sym-438803"></a>

## FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::DetachOutputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 306 · function

```
TRefCountPtr<IMFSample> FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::DetachOutputSample()
```

AST · строки 306–316

```
308 Объявляет — TRefCountPtr<IMFSample> pOutputSample;
309 Если (OutputBuffer.pSample)
311   Записывает в pOutputSample значение TRefCountPtr<IMFSample>(OutputBuffer.pSample, false)
312   Записывает в OutputBuffer.pSample значение nullptr
314 Вызывает ReleaseEvents()
315 Возвращает pOutputSample
```

<a id="sym-438804"></a>

## FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::PrepareForProcess

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 317 · function

```
void FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::PrepareForProcess()
```

AST · строки 317–322

```
319 Вызывает ReleaseEvents()
320 Записывает в OutputBuffer.dwStatus значение 0
321 Записывает в OutputBuffer.dwStreamID значение 0
```

<a id="sym-438805"></a>

## FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::ReleaseEvents

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 323 · function

```
void FElectraVideoDecoderH264_DX::FDecoderOutputBuffer::ReleaseEvents()
```

AST · строки 323–330

```
325 Если (OutputBuffer.pEvents)
327   Вызывает OutputBuffer.pEvents->Release()
328   Записывает в OutputBuffer.pEvents значение nullptr
```

<a id="sym-438806"></a>

## FElectraVideoDecoderH264_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 341 · prototype

```
void FElectraVideoDecoderH264_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438836)

<a id="sym-438807"></a>

## FElectraVideoDecoderH264_DX::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 343 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438822)

<a id="sym-438808"></a>

## FElectraVideoDecoderH264_DX::GetSPSFromCSD

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 344 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetSPSFromCSD(const TArray<uint8> & InCSD)
```

[Разбор связанной реализации](symbols-0439.md#sym-438821)

<a id="sym-438809"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 346 · prototype

```
bool FElectraVideoDecoderH264_DX::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438837)

<a id="sym-438810"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 347 · prototype

```
void FElectraVideoDecoderH264_DX::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438840)

<a id="sym-438811"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 348 · prototype

```
bool FElectraVideoDecoderH264_DX::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438838)

<a id="sym-438812"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 349 · prototype

```
bool FElectraVideoDecoderH264_DX::InternalDecoderFlush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438839)

<a id="sym-438813"></a>

## FElectraVideoDecoderH264_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 350 · prototype

```
bool FElectraVideoDecoderH264_DX::SetDecoderOutputType()
```

[Разбор связанной реализации](symbols-0439.md#sym-438841)

<a id="sym-438814"></a>

## FElectraVideoDecoderH264_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 351 · prototype

```
bool FElectraVideoDecoderH264_DX::CreateDecoderOutputBuffer()
```

[Разбор связанной реализации](symbols-0439.md#sym-438842)

<a id="sym-438815"></a>

## FElectraVideoDecoderH264_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 353 · prototype

```
bool FElectraVideoDecoderH264_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438843)

<a id="sym-438816"></a>

## FElectraVideoDecoderH264_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 354 · prototype

```
bool FElectraVideoDecoderH264_DX::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438845)

<a id="sym-438817"></a>

## FElectraVideoDecoderH264_DX::CopyBufferData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 355 · prototype

```
void FElectraVideoDecoderH264_DX::CopyBufferData(TRefCountPtr<IMF2DBuffer> Buffer2D,TRefCountPtr<ID3D12Resource> BufferResource,TRefCountPtr<ID3D12Fence> BufferFence,uint64 BufferFenceValue,uint32 BufferPitch,int32 DecodedHeight)
```

[Разбор связанной реализации](symbols-0439.md#sym-438844)

<a id="sym-438818"></a>

## IElectraVideoDecoderH264_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 388 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 388–392

```
390 Объявляет — TSharedPtr<FElectraVideoDecoderH264_DX, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH264_DX>(InCodecFormat, InAdditionalOptions);
391 Возвращает New
```

<a id="sym-438819"></a>

## FElectraVideoDecoderH264_DX::FElectraVideoDecoderH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 395 · function

```
FElectraVideoDecoderH264_DX::FElectraVideoDecoderH264_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 395–406

```
396 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
399 Записывает в MaxWidth значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_width"), 1920), 16u)
400 Записывает в MaxHeight значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_height"), 1080), 16u)
402 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
403 Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
405 Записывает в bForceCPUOutput значение !!ElectraDecodersUtil::GetVariantValueSafeI64(InitialCreationOptions, TEXT("force_cpu_output"), 0)
```

<a id="sym-438820"></a>

## FElectraVideoDecoderH264_DX::~FElectraVideoDecoderH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 409 · function

```
FElectraVideoDecoderH264_DX::~FElectraVideoDecoderH264_DX()
```

AST · строки 409–415

```
412 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
414 Вызывает Close()
```

<a id="sym-438821"></a>

## FElectraVideoDecoderH264_DX::GetSPSFromCSD

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 417 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetSPSFromCSD(const TArray<uint8> & InCSD)
```

AST · строки 417–440

```
419 Если (InCSD.Num())
421   Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
422   Вызывает ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, InCSD.GetData(), InCSD.Num())
423   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
425     Если (NALUs[i].Type == 7)
427       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe>();
428       Если (ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(InCSD.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
430         Возвращает NewSPS
432       Иначе
434         Выходит из ближайшего цикла или switch — break;
439 Возвращает nullptr
```

<a id="sym-438822"></a>

## FElectraVideoDecoderH264_DX::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 442 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 442–456

```
444 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
445 Если (SidebandData.Num())
447   Объявляет — auto NewSPS = GetSPSFromCSD(SidebandData);
448   Если (NewSPS.IsValid())
450     Возвращает NewSPS
452   Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
453   Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
455 Возвращает nullptr
```

<a id="sym-438823"></a>

## FElectraVideoDecoderH264_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 459 · function

```
void FElectraVideoDecoderH264_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление PlatformGetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает PlatformGetConfigurationOptions(OutFeatures)
```

<a id="sym-438824"></a>

## FElectraVideoDecoderH264_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 465 · function

```
IElectraDecoder::FError FElectraVideoDecoderH264_DX::GetError() const
```

AST · строки 465–468

```
467 Возвращает LastError
```

<a id="sym-438825"></a>

## FElectraVideoDecoderH264_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 471 · function

```
void FElectraVideoDecoderH264_DX::Close()
```

AST · строки 471–476

```
473 Вызывает ResetToCleanStart()
475 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438826"></a>

## FElectraVideoDecoderH264_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 479 · function

```
bool FElectraVideoDecoderH264_DX::ResetToCleanStart()
```

AST · строки 479–494

```
481 Если (DecoderTransform.IsValid())
483   Вызывает InternalDecoderFlush()
486 Вызывает InternalDecoderDestroy()
487 Вызывает InDecoderInput.Empty()
488 Вызывает CurrentOutput.Reset()
489 Вызывает CurrentSPS.Reset()
490 Записывает в DecodeState значение EDecodeState::Decoding
491 Записывает в bRequireDiscontinuity значение true
493 Возвращает !LastError.IsSet()
```

<a id="sym-438827"></a>

## FElectraVideoDecoderH264_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 497 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 497–513

```
500 Если (!DecoderTransform.IsValid())
502   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
507 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS(GetSPSFromOptions(CSDAndAdditionalOptions));
508 Если (!CurrentSPS.IsValid() || (NewSPS.IsValid() && CurrentSPS.IsValid() && NewSPS->GetDPBSize() != CurrentSPS->GetDPBSize()))
510   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
512 Возвращает IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-438828"></a>

## FElectraVideoDecoderH264_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 516 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 516–634

```
519 Если (LastError.IsSet())
521   Возвращает IElectraDecoder::EDecoderError::Error
525 Если (DecodeState == EDecodeState::Draining)
527   Возвращает IElectraDecoder::EDecoderError::EndOfData
531 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
534 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
536   Возвращает IElectraDecoder::EDecoderError::None
541 Если (CurrentOutput.IsValid())
543   Возвращает IElectraDecoder::EDecoderError::NoBuffer
547 Если (!DecoderTransform.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
549   Возвращает IElectraDecoder::EDecoderError::Error
553 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
556   Объявляет — TRefCountPtr<IMFSample> InputSample;
557   Если (!CreateInputSample(InputSample, InInputAccessUnit, InAdditionalOptions))
559     Возвращает IElectraDecoder::EDecoderError::Error
562   Цикл с условием — while(true)
565     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
567       Возвращает IElectraDecoder::EDecoderError::Error
570     Объявляет — DWORD dwStatus = 0;
571     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
572     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
573     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
575       Если (InputSample.IsValid())
577         Записывает в Result значение DecoderTransform->ProcessInput(0, InputSample.GetReference(), 0)
578         Если (FAILED(Result))
580           Вызывает PostError(Result, TEXT("Failed to process video decoder input"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_INPUT)
581           Возвращает IElectraDecoder::EDecoderError::Error
584         Записывает в InputSample значение nullptr
586         Объявляет — FDecoderInput In;
587         Записывает в In.AdditionalOptions значение InAdditionalOptions
588         Записывает в In.bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
589         Записывает в In.AccessUnit значение InInputAccessUnit
593         Записывает в In.AccessUnit.Data значение nullptr
595         Вызывает InDecoderInput.Emplace(MoveTemp(In))
596         Вызывает InDecoderInput.Sort([](const FDecoderInput& e1, const FDecoderInput& e2) { return e1.AccessUnit.PTS < e2.AccessUnit.PTS; })
601       Иначе
604         Возвращает IElectraDecoder::EDecoderError::None
607     Иначе
607       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
609         Если (!SetDecoderOutputType())
611           Возвращает IElectraDecoder::EDecoderError::Error
613         Вызывает CurrentDecoderOutputBuffer.Reset()
615       Иначе
615         Если (SUCCEEDED(Result))
617           Если (!ConvertDecoderOutput())
619             Возвращает IElectraDecoder::EDecoderError::Error
622           Возвращает InputSample.IsValid() ? IElectraDecoder::EDecoderError::NoBuffer : IElectraDecoder::EDecoderError::None
624         Иначе
626           Вызывает PostError(Result, TEXT("Failed to process video decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
627           Вызывает CurrentDecoderOutputBuffer.Reset()
628           Возвращает IElectraDecoder::EDecoderError::Error
633 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438829"></a>

## FElectraVideoDecoderH264_DX::DecodeAccessUnit::__anon1c1141af0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 597 · function

```
FElectraVideoDecoderH264_DX::DecodeAccessUnit::__anon1c1141af0202(const FDecoderInput& e1, const FDecoderInput& e2)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — []
598 Возвращает e1.AccessUnit.PTS < e2.AccessUnit.PTS
```

<a id="sym-438830"></a>

## FElectraVideoDecoderH264_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 637 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_DX::SendEndOfData()
```

AST · строки 637–661

```
640 Если (LastError.IsSet())
642   Возвращает IElectraDecoder::EDecoderError::Error
646 Если (DecodeState == EDecodeState::Draining)
648   Возвращает IElectraDecoder::EDecoderError::EndOfData
652 Если (DecoderTransform.IsValid())
654   Если (!InternalDecoderDrain())
656     Возвращает IElectraDecoder::EDecoderError::Error
658   Записывает в DecodeState значение EDecodeState::Draining
660 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438831"></a>

## FElectraVideoDecoderH264_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 664 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_DX::Flush()
```

AST · строки 664–691

```
667 Если (LastError.IsSet())
669   Возвращает IElectraDecoder::EDecoderError::Error
671 Если (DecoderTransform.IsValid())
673   Если (!InternalDecoderFlush())
675     Возвращает IElectraDecoder::EDecoderError::Error
677   Объявляет — HRESULT Result = DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
678   Если (FAILED(Result))
680     Вызывает PostError(Result, TEXT("Failed to flush and restart video decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
681     Возвращает IElectraDecoder::EDecoderError::Error
683   Записывает в DecodeState значение EDecodeState::Decoding
684   Вызывает CurrentDecoderOutputBuffer.Reset()
685   Записывает в bRequireDiscontinuity значение true
686   Вызывает InDecoderInput.Empty()
687   Вызывает CurrentOutput.Reset()
688   Вызывает CurrentSPS.Reset()
690 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438832"></a>

## FElectraVideoDecoderH264_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 694 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH264_DX::HaveOutput()
```

AST · строки 694–766

```
697 Если (LastError.IsSet())
699   Возвращает IElectraDecoder::EOutputStatus::Error
702 Если (CurrentOutput.IsValid())
704   Возвращает IElectraDecoder::EOutputStatus::Available
708 Если (DecoderTransform.IsValid())
710   Цикл с условием — while(true)
713     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
715       Возвращает IElectraDecoder::EOutputStatus::Error
718     Объявляет — DWORD dwStatus = 0;
719     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
720     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
721     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
723       Если (DecodeState == EDecodeState::Draining)
725         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0)
726         Вызывает check(SUCCEEDED(Result))
727         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
728         Если (FAILED(Result))
730           Вызывает PostError(Result, TEXT("Failed to flush and restart video decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
731           Возвращает IElectraDecoder::EOutputStatus::Error
733         Записывает в DecodeState значение EDecodeState::Decoding
734         Вызывает CurrentDecoderOutputBuffer.Reset()
735         Записывает в bRequireDiscontinuity значение true
736         Вызывает InDecoderInput.Empty()
737         Вызывает CurrentSPS.Reset()
738         Возвращает IElectraDecoder::EOutputStatus::EndOfData
740       Иначе
742         Возвращает IElectraDecoder::EOutputStatus::NeedInput
745     Иначе
745       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
747         Если (!SetDecoderOutputType())
749           Возвращает IElectraDecoder::EOutputStatus::Error
751         Вызывает CurrentDecoderOutputBuffer.Reset()
753       Иначе
753         Если (SUCCEEDED(Result))
755           Возвращает ConvertDecoderOutput() ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
757         Иначе
759           Вызывает PostError(Result, TEXT("Failed to process video decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
760           Вызывает CurrentDecoderOutputBuffer.Reset()
761           Возвращает IElectraDecoder::EOutputStatus::Error
765 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438833"></a>

## FElectraVideoDecoderH264_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 769 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_DX::GetOutput()
```

AST · строки 769–774

```
771 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
772 Вызывает CurrentOutput.Reset()
773 Возвращает Out
```

<a id="sym-438834"></a>

## FElectraVideoDecoderH264_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 777 · function

```
void FElectraVideoDecoderH264_DX::Suspend()
```

AST · строки 777–779

```
778 Пустое тело функции.
```

<a id="sym-438835"></a>

## FElectraVideoDecoderH264_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 782 · function

```
void FElectraVideoDecoderH264_DX::Resume()
```

AST · строки 782–784

```
783 Пустое тело функции.
```

<a id="sym-438836"></a>

## FElectraVideoDecoderH264_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 787 · function

```
void FElectraVideoDecoderH264_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

AST · строки 787–792

```
789 Записывает в LastError.Code значение Code
790 Записывает в LastError.SdkCode значение ApiReturnValue
791 Записывает в LastError.Message значение MoveTemp(Message)
```

<a id="sym-438837"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 795 · function

```
bool FElectraVideoDecoderH264_DX::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 795–843

```
797 Объявляет — TRefCountPtr<IMFAttributes> Attributes;
798 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
799 Объявляет — HRESULT Result;
802 Объявляет — TMap<FString, FVariant> NoOptions;
803 Записывает в LastError значение PlatformCreateMFDecoderTransform(&DecoderPlatformHandle, NoOptions)
804 Если (LastError.IsSet())
806   Возвращает false
808 Записывает в DecoderTransform значение reinterpret_cast<IMFTransform*>(DecoderPlatformHandle->GetMFTransform())
811 Вызывает VERIFY_HR(DecoderTransform->GetAttributes(Attributes.GetInitReference()), "Failed to get video decoder transform attributes", ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
812 Если (FAILED(Result = Attributes->SetUINT32(MFTms_AVLowLatencyMode, 1)))
818 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
819 Вызывает VERIFY_HR(MFCreateMediaType(MediaType.GetInitReference()), TEXT("MFCreateMediaType failed"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
820 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video), TEXT("Failed to set input media type for video"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
821 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_H264), TEXT("Failed to set input media video type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
822 Вызывает VERIFY_HR(MediaType->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive), TEXT("Failed to set video decoder interlace mode to progressive"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
823 Если (SidebandData.Num())
825   Вызывает VERIFY_HR(MediaType->SetBlob(MF_MT_USER_DATA, SidebandData.GetData(), SidebandData.Num()), TEXT("Failed to set input video CSD"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
829 Вызывает VERIFY_HR(DecoderTransform->SetInputType(0, MediaType, 0), TEXT("Failed to set video decoder input type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
832 Если (!SetDecoderOutputType())
834   Вызывает InternalDecoderDestroy()
835   Возвращает false
839 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0), TEXT("Failed to set video decoder stream begin"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
840 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0), TEXT("Failed to start video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
842 Возвращает true
```

<a id="sym-438838"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 846 · function

```
bool FElectraVideoDecoderH264_DX::InternalDecoderDrain()
```

AST · строки 846–852

```
848 Объявляет — HRESULT Result;
849 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set video decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
850 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0), TEXT("Failed to issue video decoder drain command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
851 Возвращает true
```

<a id="sym-438839"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 855 · function

```
bool FElectraVideoDecoderH264_DX::InternalDecoderFlush()
```

AST · строки 855–861

```
857 Объявляет — HRESULT Result;
858 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set video decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
859 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0), TEXT("Failed to issue video decoder flush command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
860 Возвращает true
```

<a id="sym-438840"></a>

## FElectraVideoDecoderH264_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 864 · function

```
void FElectraVideoDecoderH264_DX::InternalDecoderDestroy()
```

AST · строки 864–870

```
866 Записывает в DecoderTransform значение nullptr
867 Записывает в CurrentOutputMediaType значение nullptr
868 Вызывает CurrentDecoderOutputBuffer.Reset()
869 Вызывает PlatformReleaseMFDecoderTransform(&DecoderPlatformHandle)
```

<a id="sym-438841"></a>

## FElectraVideoDecoderH264_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 873 · function

```
bool FElectraVideoDecoderH264_DX::SetDecoderOutputType()
```

AST · строки 873–895

```
875 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
876 Объявляет — HRESULT Result;
877 Объявляет — uint32 TypeIndex = 0;
880 Цикл с условием — while(SUCCEEDED(DecoderTransform->GetOutputAvailableType(0, TypeIndex++, MediaType.GetInitReference())))
882   Объявляет — GUID MajorType, Subtype;
883   Вызывает VERIFY_HR(MediaType->GetGUID(MF_MT_MAJOR_TYPE, &MajorType), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
884   Вызывает VERIFY_HR(MediaType->GetGUID(MF_MT_SUBTYPE, &Subtype), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
886   Если (MajorType == MFMediaType_Video && Subtype == MFVideoFormat_NV12)
888     Вызывает VERIFY_HR(DecoderTransform->SetOutputType(0, MediaType, 0), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
889     Записывает в CurrentOutputMediaType значение MediaType
890     Возвращает true
893 Вызывает PostError(S_OK, TEXT("Failed to set video decoder output type to NV12"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
894 Возвращает false
```

<a id="sym-438842"></a>

## FElectraVideoDecoderH264_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 898 · function

```
bool FElectraVideoDecoderH264_DX::CreateDecoderOutputBuffer()
```

AST · строки 898–927

```
900 Объявляет — HRESULT Result;
901 Объявляет — TUniquePtr<FDecoderOutputBuffer> NewDecoderOutputBuffer(new FDecoderOutputBuffer);
903 Вызывает VERIFY_HR(DecoderTransform->GetOutputStreamInfo(0, &NewDecoderOutputBuffer->OutputStreamInfo), TEXT("Failed to get video decoder output stream information"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
905 Если ((NewDecoderOutputBuffer->OutputStreamInfo.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) == 0)
908   Объявляет — TRefCountPtr<IMFSample> OutputSample;
909   Объявляет — TRefCountPtr<IMFMediaBuffer> OutputBuffer;
910   Вызывает VERIFY_HR(MFCreateSample(OutputSample.GetInitReference()), TEXT("Failed to create output sample for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
911   Если (NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment > 0)
913     Вызывает VERIFY_HR(MFCreateAlignedMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment, OutputBuffer.GetInitReference()), TEXT("Failed to create aligned output buffer for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
915   Иначе
917     Вызывает VERIFY_HR(MFCreateMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, OutputBuffer.GetInitReference()), TEXT("Failed to create output buffer for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
919   Вызывает VERIFY_HR(OutputSample->AddBuffer(OutputBuffer.GetReference()), TEXT("Failed to add sample buffer to output sample for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
922   Вызывает (NewDecoderOutputBuffer->OutputBuffer.pSample = OutputSample.GetReference())->AddRef()
923   Записывает в OutputSample значение nullptr
925 Записывает в CurrentDecoderOutputBuffer значение MoveTemp(NewDecoderOutputBuffer)
926 Возвращает true
```

<a id="sym-438843"></a>

## FElectraVideoDecoderH264_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 930 · function

```
bool FElectraVideoDecoderH264_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 930–973

```
933 Объявляет — TRefCountPtr<IMFMediaBuffer> InputSampleBuffer;
934 Объявляет — BYTE* pbNewBuffer = nullptr;
935 Объявляет — DWORD dwMaxBufferSize = 0;
936 Объявляет — DWORD dwSize = 0;
937 Объявляет — LONGLONG llSampleTime = 0;
938 Объявляет — HRESULT Result;
940 Объявляет — DWORD InputDataSize = 0;
941 Объявляет — TArray<uint8> CSD;
944 Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
946   Записывает в CSD значение ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"))
947   Записывает в CurrentSPS значение GetSPSFromCSD(CSD)
949 Записывает в InputDataSize значение CSD.Num() + InInputAccessUnit.DataSize
950 Вызывает VERIFY_HR(MFCreateSample(InputSample.GetInitReference()), TEXT("Failed to create video decoder input sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
951 Вызывает VERIFY_HR(MFCreateMemoryBuffer(InputDataSize, InputSampleBuffer.GetInitReference()), TEXT("Failed to create video decoder input sample memory buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
952 Вызывает VERIFY_HR(InputSample->AddBuffer(InputSampleBuffer.GetReference()), TEXT("Failed to set video decoder input buffer with sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
953 Вызывает VERIFY_HR(InputSampleBuffer->Lock(&pbNewBuffer, &dwMaxBufferSize, &dwSize), TEXT("Failed to lock video decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
954 Вызывает FMemory::Memcpy(pbNewBuffer, CSD.GetData(), CSD.Num())
955 Вызывает FMemory::Memcpy(pbNewBuffer + CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize)
956 Вызывает VERIFY_HR(InputSampleBuffer->Unlock(), TEXT("Failed to unlock video decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
957 Вызывает VERIFY_HR(InputSampleBuffer->SetCurrentLength(InputDataSize), TEXT("Failed to set video decoder input sample buffer length"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
959 Записывает в llSampleTime значение InInputAccessUnit.PTS.GetTicks()
960 Вызывает VERIFY_HR(InputSample->SetSampleTime(llSampleTime), TEXT("Failed to set video decoder input sample decode time"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
961 Записывает в llSampleTime значение InInputAccessUnit.DTS.GetTicks()
962 Вызывает VERIFY_HR(InputSample->SetUINT64(MFSampleExtension_DecodeTimestamp, llSampleTime), TEXT("Failed to set video decoder input sample decode time"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
963 Записывает в llSampleTime значение InInputAccessUnit.Duration.GetTicks()
964 Вызывает VERIFY_HR(InputSample->SetSampleDuration(llSampleTime), TEXT("Failed to set video decode input sample duration"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
965 Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_CleanPoint, ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None) ? 1 : 0), TEXT("Failed to set video decoder input sample clean point"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
966 Если (bRequireDiscontinuity)
968   Записывает в bRequireDiscontinuity значение false
969   Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_Discontinuity, 1), TEXT("Failed to set video decoder input discontinuity"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
972 Возвращает true
```

<a id="sym-438844"></a>

## FElectraVideoDecoderH264_DX::CopyBufferData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 976 · function

```
void FElectraVideoDecoderH264_DX::CopyBufferData(TRefCountPtr<IMF2DBuffer> Buffer2D,TRefCountPtr<ID3D12Resource> BufferResource,TRefCountPtr<ID3D12Fence> BufferFence,uint64 BufferFenceValue,uint32 BufferPitch,int32 DecodedHeight)
```

AST · строки 976–1023

```
978 Объявляет — uint8* Data = nullptr;
979 Объявляет — LONG Pitch = 0;
980 Объявляет — TRefCountPtr<IMF2DBuffer2> Buffer2D2;
981 Объявляет — HRESULT Res = Buffer2D->QueryInterface(IID_PPV_ARGS(Buffer2D2.GetInitReference()));
982 Если (SUCCEEDED(Res))
984   Объявляет — uint8* Start = nullptr;
985   Объявляет — DWORD Length = 0;
986   Записывает в Res значение Buffer2D2->Lock2DSize(MF2DBuffer_LockFlags_Read, &Data, &Pitch, &Start, &Length)
987   Если (SUCCEEDED(Res))
989     Вызывает check(Length >= static_cast<DWORD>(Pitch * DecodedHeight * 3 / 2))
991   Иначе
993     Вызывает checkNoEntry()
996 Иначе
998   Записывает в Res значение Buffer2D->Lock2D(&Data, &Pitch)
999   Вызывает check(SUCCEEDED(Res))
1002 Объявляет — ID3D12DynamicRHI* const D3D12RHI = GetID3D12DynamicRHI();
1003 Объявляет — ID3D12Device* const Device = D3D12RHI->RHIGetDevice_NoMGPU();
1005 Объявляет — void* BufferAddr;
1006 Записывает в Res значение BufferResource->Map(0, nullptr, &BufferAddr)
1007 Если (FAILED(Res))
1009   Вызывает D3D12RHI->RHIVerifyResult(Device, Res, "FElectraVideoDecoderH264_DX::CopyBufferData Map", __FILE__, __LINE__)
1012 Вызывает FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust((uint8*)BufferAddr, BufferPitch, Data, Pitch, DecodedHeight * 3 / 2)
1014 Вызывает BufferResource->Unmap(0, nullptr)
1016 Вызывает Buffer2D->Unlock2D()
1018 Записывает в Res значение BufferFence->Signal(BufferFenceValue)
1019 Если (FAILED(Res))
1021   Вызывает D3D12RHI->RHIVerifyResult(Device, Res, "FElectraVideoDecoderH264_DX::CopyBufferData Signal", __FILE__, __LINE__)
```

<a id="sym-438845"></a>

## FElectraVideoDecoderH264_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.cpp, строка 1026 · function

```
bool FElectraVideoDecoderH264_DX::ConvertDecoderOutput()
```

AST с фрагментами · строки 1026–1282

```
1028 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraDecoder_ConvertOutputH264)
1030 Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = CurrentDecoderOutputBuffer->DetachOutputSample();
1031 Вызывает CurrentDecoderOutputBuffer.Reset()
1032 Если (!DecodedOutputSample.IsValid())
1034   Вызывает PostError(0, TEXT("There is no output sample to convert!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1035   Возвращает false
1038 Если (!InDecoderInput.Num())
1040   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1041   Возвращает false
1044 Объявляет — HRESULT Result;
1045 Объявляет — FString ResultMsg;
1046 Объявляет — LONGLONG llTimeStamp = 0;
1047 Вызывает VERIFY_HR(DecodedOutputSample->GetSampleTime(&llTimeStamp), TEXT("Failed to get video decoder output sample timestamp"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1048 Объявляет — FTimespan TimeStamp((int64) llTimeStamp);
1051 Объявляет — FDecoderInput MatchingInput;
1052 Объявляет — bool bFoundMatch = false;
1053 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
1055   Если (InDecoderInput[nInDec].AccessUnit.PTS == TimeStamp)
1057     Записывает в MatchingInput значение InDecoderInput[nInDec]
1058     Записывает в bFoundMatch значение true
1059     Вызывает InDecoderInput.RemoveAt(nInDec)
1060     Выходит из ближайшего цикла или switch — break;
1066 Если (!bFoundMatch)
1068   Записывает в MatchingInput значение InDecoderInput[0]
1069   Записывает в bFoundMatch значение true
1070   Вызывает InDecoderInput.RemoveAt(0)
1080 Если (MatchingInput.bDropOutput)
1082   Возвращает true
1085 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH264_DX, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH264_DX>();
1086 Записывает в NewOutput->PTS значение MatchingInput.AccessUnit.PTS
1087 Записывает в NewOutput->UserValue значение MatchingInput.AccessUnit.UserValue
1091 Объявляет — UINT32 dwInputWidth = 0;
1092 Объявляет — UINT32 dwInputHeight = 0;
1093 Вызывает VERIFY_HR(MFGetAttributeSize(CurrentOutputMediaType.GetReference(), MF_MT_FRAME_SIZE, &dwInputWidth, &dwInputHeight), TEXT("Failed to get decoded image dimensions"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1094 Объявляет — MFVideoArea videoArea = {};
1095 Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_MINIMUM_DISPLAY_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
1096 Если (FAILED(Result))
1098   Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_GEOMETRIC_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
1099   Если (FAILED(Result))
1101     Записывает в videoArea.OffsetX.fract значение 0
1102     Записывает в videoArea.OffsetX.value значение 0
1103     Записывает в videoArea.OffsetY.fract значение 0
1104     Записывает в videoArea.OffsetY.value значение 0
1105     Записывает в videoArea.Area.cx значение dwInputWidth
1106     Записывает в videoArea.Area.cy значение dwInputHeight
1110 Записывает в NewOutput->NumBits значение 8
1112 Записывает в NewOutput->Width значение (int32)videoArea.Area.cx
1113 Записывает в NewOutput->Height значение (int32)videoArea.Area.cy
1116 Записывает в NewOutput->DecodedWidth значение (int32)dwInputWidth
1117 Записывает в NewOutput->DecodedHeight значение (int32)dwInputHeight
1120 Если (DecoderPlatformHandle->IsSoftware() || (DecoderPlatformHandle->GetDXVersionTimes1000() >= 12000 && DecoderPlatformHandle->GetDXDevice() != nullptr) || DecoderPlatformHandle->GetDXVersionTimes1000() == 0)
1122   Ветка препроцессора — #if !ALLOW_MFSAMPLE_WITH_DX12
1123     Если (DecoderPlatformHandle->GetDXVersionTimes1000() < 12000 || CVarElectraWindowsH264UseOldOutputPath.GetValueOnAnyThread() != 0)
1123       Операция — 
1127   Записывает в NewOutput->DecodedHeight значение NewOutput->DecodedHeight * 3 / 2
1132 Записывает в NewOutput->Crop.Left значение 0
1133 Записывает в NewOutput->Crop.Top значение 0
1134 Записывает в NewOutput->Crop.Right значение dwInputWidth - videoArea.Area.cx
1135 Записывает в NewOutput->Crop.Bottom значение dwInputHeight - videoArea.Area.cy
1138 Объявляет — UINT32 stride = MFGetAttributeUINT32(CurrentOutputMediaType, MF_MT_DEFAULT_STRIDE, 0);
1141 Объявляет — UINT32 num=0, denom=0;
1142 Вызывает MFGetAttributeRatio(CurrentOutputMediaType, MF_MT_FRAME_RATE, &num, &denom)
1143 Записывает в NewOutput->FrameRateN значение num
1144 Записывает в NewOutput->FrameRateD значение denom
1147 Операция — num=0, denom=0
1148 Вызывает MFGetAttributeRatio(CurrentOutputMediaType, MF_MT_PIXEL_ASPECT_RATIO, &num, &denom)
1149 Если (!num || !denom)
1151   Записывает в num значение 1
1152   Записывает в denom значение 1
1154 Записывает в NewOutput->AspectW значение num
1155 Записывает в NewOutput->AspectH значение denom
1157 Записывает в NewOutput->PixelFormat значение 0
1158 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("dx")))
1159 Вызывает NewOutput->ExtraValues.Emplace(TEXT("dxversion"), FVariant((int64) DecoderPlatformHandle->GetDXVersionTimes1000()))
1160 Вызывает NewOutput->ExtraValues.Emplace(TEXT("sw"), FVariant(DecoderPlatformHandle->IsSoftware()))
1161 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("avc")))
1162 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixfmt"), FVariant((int64)EPixelFormat::PF_NV12))
1163 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixenc"), FVariant((int64)EElectraTextureSamplePixelEncoding::Native))
1165 Ветка препроцессора — #if ELECTRA_HAVE_IMAGEBUFFERS
1166   Объявляет — void* PlatformDevice = nullptr;
1167   Объявляет — int32 PlatformDeviceVersion = 0;
1168   Объявляет — bool bUseGPUBuffers = false;
1169   Если (CVarElectraWindowsH264UseOldOutputPath.GetValueOnAnyThread() == 0)
1171     Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
1172     Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
1176   Если (bUseGPUBuffers)
1178     Объявляет — DWORD BuffersNum = 0;
1179     Если ((Result = DecodedOutputSample->GetBufferCount(&BuffersNum)) != S_OK)
1181       Вызывает PostError(Result, TEXT("Failed to get buffer count"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1182       Возвращает false
1184     Если (BuffersNum != 1)
1186       Вызывает PostError(0, TEXT("Invalid buffer count"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1187       Возвращает false
1189     Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer;
1190     Если ((Result = DecodedOutputSample->GetBufferByIndex(0, Buffer.GetInitReference())) != S_OK)
1192       Вызывает PostError(Result, TEXT("Failed to get buffer by index"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1193       Возвращает false
1196     Ветка препроцессора — #if !ALLOW_MFSAMPLE_WITH_DX12
1200       Объявляет — TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice));
1203       Если (!D3D12ResourcePool || !D3D12ResourcePool->IsCompatibleAsBuffer(MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, 1))
1205         Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, 1)
1209       Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
1210       Если ((Result = Buffer->QueryInterface(__uuidof(IMF2DBuffer), (void**)Buffer2D.GetInitReference())) != S_OK)
1212         Вызывает PostError(Result, TEXT("Failed to get 2d buffer from buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1213         Возвращает false
1217       Объявляет — uint32 BufferPitch;
1218       Если (!D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, NewOutput->Buffer, BufferPitch))
1220         Вызывает PostError(Result, FString::Printf(TEXT("Failed to allocate D3D12 data buffer (%s)"), *ResultMsg), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1221         Возвращает false
1224       Записывает в NewOutput->Pitch значение BufferPitch
1225       Вызывает CopyBufferData(Buffer2D, NewOutput->Buffer.Resource, NewOutput->Buffer.Fence, NewOutput->Buffer.FenceValue, BufferPitch, NewOutput->DecodedHeight)
1227       Если (bForceCPUOutput)
1229         Записывает в NewOutput->MFSample значение DecodedOutputSample
1231       Ветка препроцессора — #else
1236         Объявляет — TRefCountPtr<IMFDXGIBuffer> DXGIBuffer;
1237         Если ((Result = Buffer->QueryInterface(__uuidof(IMFDXGIBuffer), (void**)DXGIBuffer.GetInitReference())) != S_OK)
1239           Возвращает false
1242         Объявляет — TRefCountPtr<ID3D12Resource> Resource;
1243         Записывает в Result значение DXGIBuffer->GetResource(__uuidof(ID3D12Resource), (void**)Resource.GetInitReference())
1244         Если (Result == S_OK)
1247           Объявляет — TRefCountPtr<IMFD3D12SynchronizationObjectCommands> DecoderSync;
1248           Если ((Result = DXGIBuffer->GetUnknown(MF_D3D12_SYNCHRONIZATION_OBJECT, IID_PPV_ARGS(DecoderSync.GetInitReference()))) != S_OK)
1250             Возвращает false
1253           Записывает в NewOutput->Buffer.Resource значение Resource
1254           Записывает в NewOutput->Buffer.DecoderSync значение DecoderSync
1255           Записывает в NewOutput->Buffer.MFSample значение DecodedOutputSample
1257           Если (bForceCPUOutput)
1260             Записывает в NewOutput->MFSample значение DecodedOutputSample
1265   Фрагмент с неоднозначным синтаксисом — else
1273 Записывает в NewOutput->Pitch значение stride
1274 Записывает в NewOutput->MFSample значение DecodedOutputSample
1278 Вызывает NewOutput->Ctx.SetDeviceAndContext(DecoderPlatformHandle->GetDXDevice(), DecoderPlatformHandle->GetDXDeviceContext())
1280 Записывает в CurrentOutput значение MoveTemp(NewOutput)
1281 Возвращает true
```

<a id="sym-438846"></a>

## IElectraVideoDecoderH264_DX::PlatformStaticInitialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 12 · prototype

```
bool IElectraVideoDecoderH264_DX::PlatformStaticInitialize()
```

[Разбор связанной реализации](symbols-0440.md#sym-439746)

<a id="sym-438847"></a>

## IElectraVideoDecoderH264_DX::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 16 · function

```
IElectraVideoDecoderH264_DX::FSupportedConfiguration::FSupportedConfiguration(int32 InProfile,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum16x16Macroblocks)
```

AST · строки 16–18

```
17 Инициализирует — : Profile(InProfile), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num16x16Macroblocks(InNum16x16Macroblocks)
18 Пустое тело функции.
```

<a id="sym-438848"></a>

## IElectraVideoDecoderH264_DX::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 27 · prototype

```
void IElectraVideoDecoderH264_DX::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0440.md#sym-439747)

<a id="sym-438849"></a>

## IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 29 · prototype

```
void IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439748)

<a id="sym-438850"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::~IPlatformHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 34 · prototype

```
IElectraVideoDecoderH264_DX::IPlatformHandle::~IPlatformHandle()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438851"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXVersionTimes1000

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 36 · prototype

```
int32 IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXVersionTimes1000() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438852"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::GetMFTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 37 · prototype

```
void * IElectraVideoDecoderH264_DX::IPlatformHandle::GetMFTransform() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438853"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 38 · prototype

```
void * IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXDevice() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438854"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXDeviceContext

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 39 · prototype

```
void * IElectraVideoDecoderH264_DX::IPlatformHandle::GetDXDeviceContext() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438855"></a>

## IElectraVideoDecoderH264_DX::IPlatformHandle::IsSoftware

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 40 · prototype

```
bool IElectraVideoDecoderH264_DX::IPlatformHandle::IsSoftware() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438856"></a>

## IElectraVideoDecoderH264_DX::PlatformCreateMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 42 · prototype

```
FError IElectraVideoDecoderH264_DX::PlatformCreateMFDecoderTransform(IPlatformHandle ** OutPlatformHandle,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439749)

<a id="sym-438857"></a>

## IElectraVideoDecoderH264_DX::PlatformReleaseMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 43 · prototype

```
void IElectraVideoDecoderH264_DX::PlatformReleaseMFDecoderTransform(IPlatformHandle ** OutPlatformHandle)
```

[Разбор связанной реализации](symbols-0440.md#sym-439750)

<a id="sym-438858"></a>

## IElectraVideoDecoderH264_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 46 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438818)

<a id="sym-438859"></a>

## IElectraVideoDecoderH264_DX::~IElectraVideoDecoderH264_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH264_DX.h, строка 48 · prototype

```
IElectraVideoDecoderH264_DX::~IElectraVideoDecoderH264_DX()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438860"></a>

## FElectraVideoDecoderOutputH265_DX::~FElectraVideoDecoderOutputH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 64 · function

```
FElectraVideoDecoderOutputH265_DX::~FElectraVideoDecoderOutputH265_DX()
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-438861"></a>

## FElectraVideoDecoderOutputH265_DX::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 67 · function

```
FTimespan FElectraVideoDecoderOutputH265_DX::GetPTS() const
```

AST · строки 67–68

```
68 Возвращает PTS
```

<a id="sym-438862"></a>

## FElectraVideoDecoderOutputH265_DX::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 69 · function

```
uint64 FElectraVideoDecoderOutputH265_DX::GetUserValue() const
```

AST · строки 69–70

```
70 Возвращает UserValue
```

<a id="sym-438863"></a>

## FElectraVideoDecoderOutputH265_DX::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 72 · function

```
EOutputType FElectraVideoDecoderOutputH265_DX::GetOutputType() const
```

AST · строки 72–73

```
73 Возвращает EOutputType::Output
```

<a id="sym-438864"></a>

## FElectraVideoDecoderOutputH265_DX::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 74 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetWidth() const
```

AST · строки 74–75

```
75 Возвращает Width
```

<a id="sym-438865"></a>

## FElectraVideoDecoderOutputH265_DX::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 76 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetHeight() const
```

AST · строки 76–77

```
77 Возвращает Height
```

<a id="sym-438866"></a>

## FElectraVideoDecoderOutputH265_DX::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 78 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetDecodedWidth() const
```

AST · строки 78–79

```
79 Возвращает DecodedWidth
```

<a id="sym-438867"></a>

## FElectraVideoDecoderOutputH265_DX::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 80 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetDecodedHeight() const
```

AST · строки 80–81

```
81 Возвращает DecodedHeight
```

<a id="sym-438868"></a>

## FElectraVideoDecoderOutputH265_DX::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 82 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH265_DX::GetCropValues() const
```

AST · строки 82–83

```
83 Возвращает Crop
```

<a id="sym-438869"></a>

## FElectraVideoDecoderOutputH265_DX::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 84 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetAspectRatioW() const
```

AST · строки 84–85

```
85 Возвращает AspectW
```

<a id="sym-438870"></a>

## FElectraVideoDecoderOutputH265_DX::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 86 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetAspectRatioH() const
```

AST · строки 86–87

```
87 Возвращает AspectH
```

<a id="sym-438871"></a>

## FElectraVideoDecoderOutputH265_DX::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 88 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetFrameRateNumerator() const
```

AST · строки 88–89

```
89 Возвращает FrameRateN
```

<a id="sym-438872"></a>

## FElectraVideoDecoderOutputH265_DX::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 90 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetFrameRateDenominator() const
```

AST · строки 90–91

```
91 Возвращает FrameRateD
```

<a id="sym-438873"></a>

## FElectraVideoDecoderOutputH265_DX::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 92 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetNumberOfBits() const
```

AST · строки 92–93

```
93 Возвращает NumBits
```

<a id="sym-438874"></a>

## FElectraVideoDecoderOutputH265_DX::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 94 · function

```
void FElectraVideoDecoderOutputH265_DX::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–95

```
95 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-438875"></a>

## FElectraVideoDecoderOutputH265_DX::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 96 · function

```
void * FElectraVideoDecoderOutputH265_DX::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 96–123

```
98 Выбор ветви — switch (InTypeOfHandle)
100   Ветка препроцессора — #if ELECTRA_HAVE_IMAGEBUFFERS
101     Ветка EElectraDecoderPlatformOutputHandleType::ImageBuffers
103       Возвращает !MFSample.IsValid() ? static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FElectraVideoDecoderOutputH265_DX*>(this)) : nullptr
106   Ветка EElectraDecoderPlatformOutputHandleType::MFSample
108     Возвращает MFSample.GetReference()
110   Ветка EElectraDecoderPlatformOutputHandleType::DXDevice
112     Возвращает Ctx.DxDevice.GetReference()
114   Ветка EElectraDecoderPlatformOutputHandleType::DXDeviceContext
116     Возвращает Ctx.DxDeviceContext.GetReference()
118   Ветка default
120     Возвращает nullptr
```

<a id="sym-438876"></a>

## FElectraVideoDecoderOutputH265_DX::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 124 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH265_DX::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 124–125

```
125 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-438877"></a>

## FElectraVideoDecoderOutputH265_DX::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 133 · function

```
uint32 FElectraVideoDecoderOutputH265_DX::GetCodec4CC() const
```

AST · строки 133–136

```
135 Возвращает *(uint32*)"hevc"
```

<a id="sym-438878"></a>

## FElectraVideoDecoderOutputH265_DX::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 139 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetNumberOfBuffers() const
```

AST · строки 139–142

```
141 Возвращает 1
```

<a id="sym-438879"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 145 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FElectraVideoDecoderOutputH265_DX::GetBufferDataByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 145–149

```
148 Возвращает nullptr
```

<a id="sym-438880"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 152 · function

```
void * FElectraVideoDecoderOutputH265_DX::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 152–159

```
154 Если (InBufferIndex == 0)
156   Возвращает Buffer.Resource.GetReference()
158 Возвращает nullptr
```

<a id="sym-438881"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 161 · function

```
bool FElectraVideoDecoderOutputH265_DX::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 161–174

```
163 Если (InBufferIndex == 0)
165   Ветка препроцессора — #if ALLOW_MFSAMPLE_WITH_DX12
166     Записывает в SyncObject значение { Buffer.DecoderSync.GetReference(), 0, Buffer.MFSample }
168     Ветка препроцессора — #else
169       Записывает в SyncObject значение { Buffer.Fence.GetReference(), Buffer.FenceValue, nullptr }
171   Возвращает true
173 Возвращает false
```

<a id="sym-438882"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 177 · function

```
EPixelFormat FElectraVideoDecoderOutputH265_DX::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 177–184

```
179 Если (InBufferIndex == 0)
181   Возвращает (EPixelFormat)ElectraDecodersUtil::GetVariantValueSafeU64(ExtraValues, TEXT("pixfmt"), (uint64)EPixelFormat::PF_Unknown)
183 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-438883"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 187 · function

```
EElectraTextureSamplePixelEncoding FElectraVideoDecoderOutputH265_DX::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 187–194

```
189 Если (InBufferIndex == 0)
191   Возвращает (EElectraTextureSamplePixelEncoding)ElectraDecodersUtil::GetVariantValueSafeU64(ExtraValues, TEXT("pixenc"), (uint64)EElectraTextureSamplePixelEncoding::Native)
193 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-438884"></a>

## FElectraVideoDecoderOutputH265_DX::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 197 · function

```
int32 FElectraVideoDecoderOutputH265_DX::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 197–204

```
199 Если (InBufferIndex == 0)
201   Возвращает Pitch
203 Возвращает 0
```

<a id="sym-438885"></a>

## FElectraVideoDecoderH265_DX::FElectraVideoDecoderH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 243 · prototype

```
FElectraVideoDecoderH265_DX::FElectraVideoDecoderH265_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438919)

<a id="sym-438886"></a>

## FElectraVideoDecoderH265_DX::~FElectraVideoDecoderH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 244 · prototype

```
FElectraVideoDecoderH265_DX::~FElectraVideoDecoderH265_DX()
```

[Разбор связанной реализации](symbols-0439.md#sym-438920)

<a id="sym-438887"></a>

## FElectraVideoDecoderH265_DX::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 246 · function

```
IElectraDecoder::EType FElectraVideoDecoderH265_DX::GetType() const
```

AST · строки 246–247

```
247 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-438888"></a>

## FElectraVideoDecoderH265_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 249 · prototype

```
void FElectraVideoDecoderH265_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0439.md#sym-438922)

<a id="sym-438889"></a>

## FElectraVideoDecoderH265_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 251 · prototype

```
FError FElectraVideoDecoderH265_DX::GetError() const
```

[Разбор связанной реализации](symbols-0439.md#sym-438923)

<a id="sym-438890"></a>

## FElectraVideoDecoderH265_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 253 · prototype

```
void FElectraVideoDecoderH265_DX::Close()
```

[Разбор связанной реализации](symbols-0439.md#sym-438924)

<a id="sym-438891"></a>

## FElectraVideoDecoderH265_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 254 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438926)

<a id="sym-438892"></a>

## FElectraVideoDecoderH265_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 255 · prototype

```
bool FElectraVideoDecoderH265_DX::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0439.md#sym-438925)

<a id="sym-438893"></a>

## FElectraVideoDecoderH265_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 257 · prototype

```
EDecoderError FElectraVideoDecoderH265_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438927)

<a id="sym-438894"></a>

## FElectraVideoDecoderH265_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 258 · prototype

```
EDecoderError FElectraVideoDecoderH265_DX::SendEndOfData()
```

[Разбор связанной реализации](symbols-0439.md#sym-438929)

<a id="sym-438895"></a>

## FElectraVideoDecoderH265_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 259 · prototype

```
EDecoderError FElectraVideoDecoderH265_DX::Flush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438930)

<a id="sym-438896"></a>

## FElectraVideoDecoderH265_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 260 · prototype

```
EOutputStatus FElectraVideoDecoderH265_DX::HaveOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438931)

<a id="sym-438897"></a>

## FElectraVideoDecoderH265_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 261 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_DX::GetOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438932)

<a id="sym-438898"></a>

## FElectraVideoDecoderH265_DX::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 263 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH265_DX::CreateBitstreamProcessor()
```

AST · строки 263–268

```
265 Объявляет — TMap<FString, FVariant> DecoderFeatures;
266 Вызывает GetFeatures(DecoderFeatures)
267 Возвращает FElectraDecoderBitstreamProcessorH265::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-438899"></a>

## FElectraVideoDecoderH265_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 270 · prototype

```
void FElectraVideoDecoderH265_DX::Suspend()
```

[Разбор связанной реализации](symbols-0439.md#sym-438933)

<a id="sym-438900"></a>

## FElectraVideoDecoderH265_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 271 · prototype

```
void FElectraVideoDecoderH265_DX::Resume()
```

[Разбор связанной реализации](symbols-0439.md#sym-438934)

<a id="sym-438901"></a>

## FElectraVideoDecoderH265_DX::FDecoderInput::~FDecoderInput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 276 · function

```
FElectraVideoDecoderH265_DX::FDecoderInput::~FDecoderInput()
```

Передаёт управление ReleasePayload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает ReleasePayload()
```

<a id="sym-438902"></a>

## FElectraVideoDecoderH265_DX::FDecoderInput::ReleasePayload

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 280 · function

```
void FElectraVideoDecoderH265_DX::FDecoderInput::ReleasePayload()
```

AST · строки 280–284

```
282 Вызывает FMemory::Free(InputDataCopy)
283 Записывает в InputDataCopy значение nullptr
```

<a id="sym-438903"></a>

## FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 294 · function

```
FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::~FDecoderOutputBuffer()
```

AST · строки 294–301

```
296 Если (OutputBuffer.pSample)
298   Вызывает OutputBuffer.pSample->Release()
300 Вызывает ReleaseEvents()
```

<a id="sym-438904"></a>

## FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::DetachOutputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 302 · function

```
TRefCountPtr<IMFSample> FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::DetachOutputSample()
```

AST · строки 302–312

```
304 Объявляет — TRefCountPtr<IMFSample> pOutputSample;
305 Если (OutputBuffer.pSample)
307   Записывает в pOutputSample значение TRefCountPtr<IMFSample>(OutputBuffer.pSample, false)
308   Записывает в OutputBuffer.pSample значение nullptr
310 Вызывает ReleaseEvents()
311 Возвращает pOutputSample
```

<a id="sym-438905"></a>

## FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::PrepareForProcess

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 313 · function

```
void FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::PrepareForProcess()
```

AST · строки 313–318

```
315 Вызывает ReleaseEvents()
316 Записывает в OutputBuffer.dwStatus значение 0
317 Записывает в OutputBuffer.dwStreamID значение 0
```

<a id="sym-438906"></a>

## FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::ReleaseEvents

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 319 · function

```
void FElectraVideoDecoderH265_DX::FDecoderOutputBuffer::ReleaseEvents()
```

AST · строки 319–326

```
321 Если (OutputBuffer.pEvents)
323   Вызывает OutputBuffer.pEvents->Release()
324   Записывает в OutputBuffer.pEvents значение nullptr
```

<a id="sym-438907"></a>

## FElectraVideoDecoderH265_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 337 · prototype

```
void FElectraVideoDecoderH265_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0439.md#sym-438935)

<a id="sym-438908"></a>

## FElectraVideoDecoderH265_DX::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 339 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_DX::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438921)

<a id="sym-438909"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 341 · prototype

```
bool FElectraVideoDecoderH265_DX::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438936)

<a id="sym-438910"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 342 · prototype

```
void FElectraVideoDecoderH265_DX::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0439.md#sym-438939)

<a id="sym-438911"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 343 · prototype

```
bool FElectraVideoDecoderH265_DX::InternalDecoderDrain()
```

[Разбор связанной реализации](symbols-0439.md#sym-438937)

<a id="sym-438912"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 344 · prototype

```
bool FElectraVideoDecoderH265_DX::InternalDecoderFlush()
```

[Разбор связанной реализации](symbols-0439.md#sym-438938)

<a id="sym-438913"></a>

## FElectraVideoDecoderH265_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 345 · prototype

```
bool FElectraVideoDecoderH265_DX::SetDecoderOutputType()
```

[Разбор связанной реализации](symbols-0439.md#sym-438940)

<a id="sym-438914"></a>

## FElectraVideoDecoderH265_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 346 · prototype

```
bool FElectraVideoDecoderH265_DX::CreateDecoderOutputBuffer()
```

[Разбор связанной реализации](symbols-0439.md#sym-438941)

<a id="sym-438915"></a>

## FElectraVideoDecoderH265_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 348 · prototype

```
bool FElectraVideoDecoderH265_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438942)

<a id="sym-438916"></a>

## FElectraVideoDecoderH265_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 349 · prototype

```
bool FElectraVideoDecoderH265_DX::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0439.md#sym-438944)

<a id="sym-438917"></a>

## FElectraVideoDecoderH265_DX::CopyBufferData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 350 · prototype

```
void FElectraVideoDecoderH265_DX::CopyBufferData(TRefCountPtr<IMF2DBuffer> Buffer2D,TRefCountPtr<ID3D12Resource> BufferResource,TRefCountPtr<ID3D12Fence> BufferFence,uint64 BufferFenceValue,uint32 BufferPitch,int32 DecodedHeight)
```

[Разбор связанной реализации](symbols-0439.md#sym-438943)

<a id="sym-438918"></a>

## IElectraVideoDecoderH265_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 381 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 381–385

```
383 Объявляет — TSharedPtr<FElectraVideoDecoderH265_DX, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH265_DX>(InCodecFormat, InAdditionalOptions);
384 Возвращает New
```

<a id="sym-438919"></a>

## FElectraVideoDecoderH265_DX::FElectraVideoDecoderH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 387 · function

```
FElectraVideoDecoderH265_DX::FElectraVideoDecoderH265_DX(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 387–396

```
388 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
391 Записывает в MaxWidth значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_width"), 3840), 16u)
392 Записывает в MaxHeight значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_height"), 2160), 16u)
394 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
395 Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-438920"></a>

## FElectraVideoDecoderH265_DX::~FElectraVideoDecoderH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 399 · function

```
FElectraVideoDecoderH265_DX::~FElectraVideoDecoderH265_DX()
```

AST · строки 399–405

```
402 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
404 Вызывает Close()
```

<a id="sym-438921"></a>

## FElectraVideoDecoderH265_DX::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 407 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_DX::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 407–433

```
409 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
410 Если (SidebandData.Num())
412   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
413   Вызывает ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
414   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
416     Если (NALUs[i].Type == 33)
418       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe>();
419       Если (ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
421         Возвращает NewSPS
423       Иначе
425         Выходит из ближайшего цикла или switch — break;
429   Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
430   Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
432 Возвращает nullptr
```

<a id="sym-438922"></a>

## FElectraVideoDecoderH265_DX::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 436 · function

```
void FElectraVideoDecoderH265_DX::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление PlatformGetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает PlatformGetConfigurationOptions(OutFeatures)
```

<a id="sym-438923"></a>

## FElectraVideoDecoderH265_DX::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 442 · function

```
IElectraDecoder::FError FElectraVideoDecoderH265_DX::GetError() const
```

AST · строки 442–445

```
444 Возвращает LastError
```

<a id="sym-438924"></a>

## FElectraVideoDecoderH265_DX::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 448 · function

```
void FElectraVideoDecoderH265_DX::Close()
```

AST · строки 448–453

```
450 Вызывает ResetToCleanStart()
452 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-438925"></a>

## FElectraVideoDecoderH265_DX::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 456 · function

```
bool FElectraVideoDecoderH265_DX::ResetToCleanStart()
```

AST · строки 456–470

```
458 Если (DecoderTransform.IsValid())
460   Вызывает InternalDecoderFlush()
463 Вызывает InternalDecoderDestroy()
464 Вызывает InDecoderInput.Empty()
465 Вызывает CurrentOutput.Reset()
466 Записывает в DecodeState значение EDecodeState::Decoding
467 Записывает в bRequireDiscontinuity значение true
469 Возвращает !LastError.IsSet()
```

<a id="sym-438926"></a>

## FElectraVideoDecoderH265_DX::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 473 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_DX::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 473–481

```
476 Если (!DecoderTransform.IsValid())
478   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
480 Возвращает IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-438927"></a>

## FElectraVideoDecoderH265_DX::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 484 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_DX::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 484–602

```
487 Если (LastError.IsSet())
489   Возвращает IElectraDecoder::EDecoderError::Error
493 Если (DecodeState == EDecodeState::Draining)
495   Возвращает IElectraDecoder::EDecoderError::EndOfData
499 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
502 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
504   Возвращает IElectraDecoder::EDecoderError::None
509 Если (CurrentOutput.IsValid())
511   Возвращает IElectraDecoder::EDecoderError::NoBuffer
515 Если (!DecoderTransform.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
517   Возвращает IElectraDecoder::EDecoderError::Error
521 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
524   Объявляет — TRefCountPtr<IMFSample> InputSample;
525   Если (!CreateInputSample(InputSample, InInputAccessUnit, InAdditionalOptions))
527     Возвращает IElectraDecoder::EDecoderError::Error
530   Цикл с условием — while(true)
533     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
535       Возвращает IElectraDecoder::EDecoderError::Error
538     Объявляет — DWORD dwStatus = 0;
539     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
540     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
541     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
543       Если (InputSample.IsValid())
545         Записывает в Result значение DecoderTransform->ProcessInput(0, InputSample.GetReference(), 0)
546         Если (FAILED(Result))
548           Вызывает PostError(Result, TEXT("Failed to process video decoder input"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_INPUT)
549           Возвращает IElectraDecoder::EDecoderError::Error
552         Записывает в InputSample значение nullptr
554         Объявляет — FDecoderInput In;
555         Записывает в In.AdditionalOptions значение InAdditionalOptions
556         Записывает в In.bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
557         Записывает в In.AccessUnit значение InInputAccessUnit
561         Записывает в In.AccessUnit.Data значение nullptr
563         Вызывает InDecoderInput.Emplace(MoveTemp(In))
564         Вызывает InDecoderInput.Sort([](const FDecoderInput& e1, const FDecoderInput& e2) { return e1.AccessUnit.PTS < e2.AccessUnit.PTS; })
569       Иначе
572         Возвращает IElectraDecoder::EDecoderError::None
575     Иначе
575       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
577         Если (!SetDecoderOutputType())
579           Возвращает IElectraDecoder::EDecoderError::Error
581         Вызывает CurrentDecoderOutputBuffer.Reset()
583       Иначе
583         Если (SUCCEEDED(Result))
585           Если (!ConvertDecoderOutput())
587             Возвращает IElectraDecoder::EDecoderError::Error
590           Возвращает InputSample.IsValid() ? IElectraDecoder::EDecoderError::NoBuffer : IElectraDecoder::EDecoderError::None
592         Иначе
594           Вызывает PostError(Result, TEXT("Failed to process video decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
595           Вызывает CurrentDecoderOutputBuffer.Reset()
596           Возвращает IElectraDecoder::EDecoderError::Error
601 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438928"></a>

## FElectraVideoDecoderH265_DX::DecodeAccessUnit::__anon085316900202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 565 · function

```
FElectraVideoDecoderH265_DX::DecodeAccessUnit::__anon085316900202(const FDecoderInput& e1, const FDecoderInput& e2)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает e1.AccessUnit.PTS < e2.AccessUnit.PTS
```

<a id="sym-438929"></a>

## FElectraVideoDecoderH265_DX::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 605 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_DX::SendEndOfData()
```

AST · строки 605–629

```
608 Если (LastError.IsSet())
610   Возвращает IElectraDecoder::EDecoderError::Error
614 Если (DecodeState == EDecodeState::Draining)
616   Возвращает IElectraDecoder::EDecoderError::EndOfData
620 Если (DecoderTransform.IsValid())
622   Если (!InternalDecoderDrain())
624     Возвращает IElectraDecoder::EDecoderError::Error
626   Записывает в DecodeState значение EDecodeState::Draining
628 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438930"></a>

## FElectraVideoDecoderH265_DX::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 632 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_DX::Flush()
```

AST · строки 632–658

```
635 Если (LastError.IsSet())
637   Возвращает IElectraDecoder::EDecoderError::Error
639 Если (DecoderTransform.IsValid())
641   Если (!InternalDecoderFlush())
643     Возвращает IElectraDecoder::EDecoderError::Error
645   Объявляет — HRESULT Result = DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
646   Если (FAILED(Result))
648     Вызывает PostError(Result, TEXT("Failed to flush and restart video decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
649     Возвращает IElectraDecoder::EDecoderError::Error
651   Записывает в DecodeState значение EDecodeState::Decoding
652   Вызывает CurrentDecoderOutputBuffer.Reset()
653   Записывает в bRequireDiscontinuity значение true
654   Вызывает InDecoderInput.Empty()
655   Вызывает CurrentOutput.Reset()
657 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-438931"></a>

## FElectraVideoDecoderH265_DX::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 661 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH265_DX::HaveOutput()
```

AST · строки 661–732

```
664 Если (LastError.IsSet())
666   Возвращает IElectraDecoder::EOutputStatus::Error
669 Если (CurrentOutput.IsValid())
671   Возвращает IElectraDecoder::EOutputStatus::Available
675 Если (DecoderTransform.IsValid())
677   Цикл с условием — while(true)
680     Если (!CurrentDecoderOutputBuffer.IsValid() && !CreateDecoderOutputBuffer())
682       Возвращает IElectraDecoder::EOutputStatus::Error
685     Объявляет — DWORD dwStatus = 0;
686     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
687     Объявляет — HRESULT Result = DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus);
688     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
690       Если (DecodeState == EDecodeState::Draining)
692         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0)
693         Вызывает check(SUCCEEDED(Result))
694         Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
695         Если (FAILED(Result))
697           Вызывает PostError(Result, TEXT("Failed to flush and restart video decoder"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
698           Возвращает IElectraDecoder::EOutputStatus::Error
700         Записывает в DecodeState значение EDecodeState::Decoding
701         Вызывает CurrentDecoderOutputBuffer.Reset()
702         Записывает в bRequireDiscontinuity значение true
703         Вызывает InDecoderInput.Empty()
704         Возвращает IElectraDecoder::EOutputStatus::EndOfData
706       Иначе
708         Возвращает IElectraDecoder::EOutputStatus::NeedInput
711     Иначе
711       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
713         Если (!SetDecoderOutputType())
715           Возвращает IElectraDecoder::EOutputStatus::Error
717         Вызывает CurrentDecoderOutputBuffer.Reset()
719       Иначе
719         Если (SUCCEEDED(Result))
721           Возвращает ConvertDecoderOutput() ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
723         Иначе
725           Вызывает PostError(Result, TEXT("Failed to process video decoder output"), ERRCODE_INTERNAL_FAILED_TO_PROCESS_OUTPUT)
726           Вызывает CurrentDecoderOutputBuffer.Reset()
727           Возвращает IElectraDecoder::EOutputStatus::Error
731 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-438932"></a>

## FElectraVideoDecoderH265_DX::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 735 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_DX::GetOutput()
```

AST · строки 735–740

```
737 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
738 Вызывает CurrentOutput.Reset()
739 Возвращает Out
```

<a id="sym-438933"></a>

## FElectraVideoDecoderH265_DX::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 743 · function

```
void FElectraVideoDecoderH265_DX::Suspend()
```

AST · строки 743–745

```
744 Пустое тело функции.
```

<a id="sym-438934"></a>

## FElectraVideoDecoderH265_DX::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 748 · function

```
void FElectraVideoDecoderH265_DX::Resume()
```

AST · строки 748–750

```
749 Пустое тело функции.
```

<a id="sym-438935"></a>

## FElectraVideoDecoderH265_DX::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 753 · function

```
void FElectraVideoDecoderH265_DX::PostError(HRESULT ApiReturnValue,FString Message,int32 Code)
```

AST · строки 753–758

```
755 Записывает в LastError.Code значение Code
756 Записывает в LastError.SdkCode значение ApiReturnValue
757 Записывает в LastError.Message значение MoveTemp(Message)
```

<a id="sym-438936"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 761 · function

```
bool FElectraVideoDecoderH265_DX::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 761–822

```
763 Объявляет — TRefCountPtr<IMFAttributes> Attributes;
764 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
765 Объявляет — HRESULT Result;
768 Объявляет — TMap<FString, FVariant> NoOptions;
769 Записывает в LastError значение PlatformCreateMFDecoderTransform(&DecoderPlatformHandle, NoOptions)
770 Если (LastError.IsSet())
772   Возвращает false
774 Записывает в DecoderTransform значение reinterpret_cast<IMFTransform*>(DecoderPlatformHandle->GetMFTransform())
777 Вызывает VERIFY_HR(DecoderTransform->GetAttributes(Attributes.GetInitReference()), "Failed to get video decoder transform attributes", ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
778 Если (FAILED(Result = Attributes->SetUINT32(MFTms_AVLowLatencyMode, 1)))
784 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("dcr"));
785 Если (SidebandData.Num() == 0)
787   Вызывает PostError(0, TEXT("No CSD provided to create video decoder with"),ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
788   Возвращает false
791 Вызывает VERIFY_HR(MFCreateMediaType(MediaType.GetInitReference()), TEXT("MFCreateMediaType failed"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
792 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video), TEXT("Failed to set input media type for video"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
793 Вызывает VERIFY_HR(MediaType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_HEVC), TEXT("Failed to set input media video type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
794 Вызывает VERIFY_HR(MediaType->SetBlob(MF_MT_USER_DATA, SidebandData.GetData(), SidebandData.Num()), TEXT("Failed to set input video CSD"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
797 Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord dcr;
798 Если (dcr.Parse(SidebandData) && !dcr.GetParsedSequenceParameterSets().IsEmpty())
800   Вызывает VERIFY_HR(MFSetAttributeSize(MediaType, MF_MT_FRAME_SIZE, dcr.GetParsedSequenceParameterSets()[0].GetWidth(), dcr.GetParsedSequenceParameterSets()[0].GetHeight()), "Failed to set video decoder input media type resolution", ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
802 Иначе
804   Вызывает VERIFY_HR(MFSetAttributeSize(MediaType, MF_MT_FRAME_SIZE, 3840, 2160), "Failed to set video decoder input media type resolution", ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
808 Вызывает VERIFY_HR(DecoderTransform->SetInputType(0, MediaType, 0), TEXT("Failed to set video decoder input type"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
811 Если (!SetDecoderOutputType())
813   Вызывает InternalDecoderDestroy()
814   Возвращает false
818 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0), TEXT("Failed to set video decoder stream begin"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
819 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0), TEXT("Failed to start video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_DECODER)
821 Возвращает true
```

<a id="sym-438937"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderDrain

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 825 · function

```
bool FElectraVideoDecoderH265_DX::InternalDecoderDrain()
```

AST · строки 825–831

```
827 Объявляет — HRESULT Result;
828 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set video decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
829 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0), TEXT("Failed to issue video decoder drain command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
830 Возвращает true
```

<a id="sym-438938"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderFlush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 834 · function

```
bool FElectraVideoDecoderH265_DX::InternalDecoderFlush()
```

AST · строки 834–840

```
836 Объявляет — HRESULT Result;
837 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0), TEXT("Failed to set video decoder end of stream notification"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
838 Вызывает VERIFY_HR(DecoderTransform->ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0), TEXT("Failed to issue video decoder flush command"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
839 Возвращает true
```

<a id="sym-438939"></a>

## FElectraVideoDecoderH265_DX::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 843 · function

```
void FElectraVideoDecoderH265_DX::InternalDecoderDestroy()
```

AST · строки 843–849

```
845 Записывает в DecoderTransform значение nullptr
846 Записывает в CurrentOutputMediaType значение nullptr
847 Вызывает CurrentDecoderOutputBuffer.Reset()
848 Вызывает PlatformReleaseMFDecoderTransform(&DecoderPlatformHandle)
```

<a id="sym-438940"></a>

## FElectraVideoDecoderH265_DX::SetDecoderOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 852 · function

```
bool FElectraVideoDecoderH265_DX::SetDecoderOutputType()
```

AST · строки 852–874

```
854 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
855 Объявляет — HRESULT Result;
856 Объявляет — uint32 TypeIndex = 0;
859 Цикл с условием — while(SUCCEEDED(DecoderTransform->GetOutputAvailableType(0, TypeIndex++, MediaType.GetInitReference())))
861   Объявляет — GUID MajorType, Subtype;
862   Вызывает VERIFY_HR(MediaType->GetGUID(MF_MT_MAJOR_TYPE, &MajorType), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
863   Вызывает VERIFY_HR(MediaType->GetGUID(MF_MT_SUBTYPE, &Subtype), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
865   Если (MajorType == MFMediaType_Video && (Subtype == MFVideoFormat_P010 || Subtype == MFVideoFormat_NV12))
867     Вызывает VERIFY_HR(DecoderTransform->SetOutputType(0, MediaType, 0), TEXT("Failed to set video decoder output type"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
868     Записывает в CurrentOutputMediaType значение MediaType
869     Возвращает true
872 Вызывает PostError(S_OK, TEXT("Failed to set video decoder output type to desired format"), ERRCODE_INTERNAL_FAILED_TO_SET_OUTPUT_TYPE)
873 Возвращает false
```

<a id="sym-438941"></a>

## FElectraVideoDecoderH265_DX::CreateDecoderOutputBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 877 · function

```
bool FElectraVideoDecoderH265_DX::CreateDecoderOutputBuffer()
```

AST · строки 877–906

```
879 Объявляет — HRESULT Result;
880 Объявляет — TUniquePtr<FDecoderOutputBuffer> NewDecoderOutputBuffer(new FDecoderOutputBuffer);
882 Вызывает VERIFY_HR(DecoderTransform->GetOutputStreamInfo(0, &NewDecoderOutputBuffer->OutputStreamInfo), TEXT("Failed to get video decoder output stream information"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
884 Если ((NewDecoderOutputBuffer->OutputStreamInfo.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) == 0)
887   Объявляет — TRefCountPtr<IMFSample> OutputSample;
888   Объявляет — TRefCountPtr<IMFMediaBuffer> OutputBuffer;
889   Вызывает VERIFY_HR(MFCreateSample(OutputSample.GetInitReference()), TEXT("Failed to create output sample for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
890   Если (NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment > 0)
892     Вызывает VERIFY_HR(MFCreateAlignedMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, NewDecoderOutputBuffer->OutputStreamInfo.cbAlignment, OutputBuffer.GetInitReference()), TEXT("Failed to create aligned output buffer for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
894   Иначе
896     Вызывает VERIFY_HR(MFCreateMemoryBuffer(NewDecoderOutputBuffer->OutputStreamInfo.cbSize, OutputBuffer.GetInitReference()), TEXT("Failed to create output buffer for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
898   Вызывает VERIFY_HR(OutputSample->AddBuffer(OutputBuffer.GetReference()), TEXT("Failed to add sample buffer to output sample for video decoder"), ERRCODE_INTERNAL_FAILED_TO_CREATE_BUFFER)
901   Вызывает (NewDecoderOutputBuffer->OutputBuffer.pSample = OutputSample.GetReference())->AddRef()
902   Записывает в OutputSample значение nullptr
904 Записывает в CurrentDecoderOutputBuffer значение MoveTemp(NewDecoderOutputBuffer)
905 Возвращает true
```

<a id="sym-438942"></a>

## FElectraVideoDecoderH265_DX::CreateInputSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 909 · function

```
bool FElectraVideoDecoderH265_DX::CreateInputSample(TRefCountPtr<IMFSample> & InputSample,const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 909–951

```
912 Объявляет — TRefCountPtr<IMFMediaBuffer> InputSampleBuffer;
913 Объявляет — BYTE* pbNewBuffer = nullptr;
914 Объявляет — DWORD dwMaxBufferSize = 0;
915 Объявляет — DWORD dwSize = 0;
916 Объявляет — LONGLONG llSampleTime = 0;
917 Объявляет — HRESULT Result;
919 Объявляет — DWORD InputDataSize = 0;
920 Объявляет — TArray<uint8> CSD;
923 Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
925   Записывает в CSD значение ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"))
927 Записывает в InputDataSize значение CSD.Num() + InInputAccessUnit.DataSize
928 Вызывает VERIFY_HR(MFCreateSample(InputSample.GetInitReference()), TEXT("Failed to create video decoder input sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
929 Вызывает VERIFY_HR(MFCreateMemoryBuffer(InputDataSize, InputSampleBuffer.GetInitReference()), TEXT("Failed to create video decoder input sample memory buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
930 Вызывает VERIFY_HR(InputSample->AddBuffer(InputSampleBuffer.GetReference()), TEXT("Failed to set video decoder input buffer with sample"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
931 Вызывает VERIFY_HR(InputSampleBuffer->Lock(&pbNewBuffer, &dwMaxBufferSize, &dwSize), TEXT("Failed to lock video decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
932 Вызывает FMemory::Memcpy(pbNewBuffer, CSD.GetData(), CSD.Num())
933 Вызывает FMemory::Memcpy(pbNewBuffer + CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize)
934 Вызывает VERIFY_HR(InputSampleBuffer->Unlock(), TEXT("Failed to unlock video decoder input sample buffer"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
935 Вызывает VERIFY_HR(InputSampleBuffer->SetCurrentLength(InputDataSize), TEXT("Failed to set video decoder input sample buffer length"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
937 Записывает в llSampleTime значение InInputAccessUnit.PTS.GetTicks()
938 Вызывает VERIFY_HR(InputSample->SetSampleTime(llSampleTime), TEXT("Failed to set video decoder input sample decode time"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
939 Записывает в llSampleTime значение InInputAccessUnit.DTS.GetTicks()
940 Вызывает VERIFY_HR(InputSample->SetUINT64(MFSampleExtension_DecodeTimestamp, llSampleTime), TEXT("Failed to set video decoder input sample decode time"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
941 Записывает в llSampleTime значение InInputAccessUnit.Duration.GetTicks()
942 Вызывает VERIFY_HR(InputSample->SetSampleDuration(llSampleTime), TEXT("Failed to set video decode input sample duration"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
943 Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_CleanPoint, ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None) ? 1 : 0), TEXT("Failed to set video decoder input sample clean point"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
944 Если (bRequireDiscontinuity)
946   Записывает в bRequireDiscontinuity значение false
947   Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_Discontinuity, 1), TEXT("Failed to set video decoder input discontinuity"), ERRCODE_INTERNAL_FAILED_TO_CREATE_INPUT_SAMPLE)
950 Возвращает true
```

<a id="sym-438943"></a>

## FElectraVideoDecoderH265_DX::CopyBufferData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 954 · function

```
void FElectraVideoDecoderH265_DX::CopyBufferData(TRefCountPtr<IMF2DBuffer> Buffer2D,TRefCountPtr<ID3D12Resource> BufferResource,TRefCountPtr<ID3D12Fence> BufferFence,uint64 BufferFenceValue,uint32 BufferPitch,int32 DecodedHeight)
```

AST · строки 954–1001

```
956 Объявляет — uint8* Data = nullptr;
957 Объявляет — LONG Pitch = 0;
958 Объявляет — TRefCountPtr<IMF2DBuffer2> Buffer2D2;
959 Объявляет — HRESULT Res = Buffer2D->QueryInterface(IID_PPV_ARGS(Buffer2D2.GetInitReference()));
960 Если (SUCCEEDED(Res))
962   Объявляет — uint8* Start = nullptr;
963   Объявляет — DWORD Length = 0;
964   Записывает в Res значение Buffer2D2->Lock2DSize(MF2DBuffer_LockFlags_Read, &Data, &Pitch, &Start, &Length)
965   Если (SUCCEEDED(Res))
967     Вызывает check(Length >= static_cast<DWORD>(Pitch * DecodedHeight * 3 / 2))
969   Иначе
971     Вызывает checkNoEntry()
974 Иначе
976   Записывает в Res значение Buffer2D->Lock2D(&Data, &Pitch)
977   Вызывает check(SUCCEEDED(Res))
980 Объявляет — ID3D12DynamicRHI* const D3D12RHI = GetID3D12DynamicRHI();
981 Объявляет — ID3D12Device* const Device = D3D12RHI->RHIGetDevice_NoMGPU();
983 Объявляет — void* BufferAddr;
984 Записывает в Res значение BufferResource->Map(0, nullptr, &BufferAddr)
985 Если (FAILED(Res))
987   Вызывает D3D12RHI->RHIVerifyResult(Device, Res, "FElectraVideoDecoderH265_DX::CopyBufferData Map", __FILE__, __LINE__)
990 Вызывает FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust((uint8*)BufferAddr, BufferPitch, Data, Pitch, DecodedHeight * 3 / 2)
992 Вызывает BufferResource->Unmap(0, nullptr)
994 Вызывает Buffer2D->Unlock2D()
996 Записывает в Res значение BufferFence->Signal(BufferFenceValue)
997 Если (FAILED(Res))
999   Вызывает D3D12RHI->RHIVerifyResult(Device, Res, "FElectraVideoDecoderH265_DX::CopyBufferData Signal", __FILE__, __LINE__)
```

<a id="sym-438944"></a>

## FElectraVideoDecoderH265_DX::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.cpp, строка 1004 · function

```
bool FElectraVideoDecoderH265_DX::ConvertDecoderOutput()
```

AST с фрагментами · строки 1004–1270

```
1006 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraDecoder_ConvertOutputH265)
1008 Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = CurrentDecoderOutputBuffer->DetachOutputSample();
1009 Вызывает CurrentDecoderOutputBuffer.Reset()
1010 Если (!DecodedOutputSample.IsValid())
1012   Вызывает PostError(0, TEXT("There is no output sample to convert!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1013   Возвращает false
1016 Если (!InDecoderInput.Num())
1018   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1019   Возвращает false
1022 Объявляет — HRESULT Result;
1023 Объявляет — FString ResultMsg;
1024 Объявляет — LONGLONG llTimeStamp = 0;
1025 Вызывает VERIFY_HR(DecodedOutputSample->GetSampleTime(&llTimeStamp), TEXT("Failed to get video decoder output sample timestamp"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1026 Объявляет — FTimespan TimeStamp((int64) llTimeStamp);
1029 Объявляет — FDecoderInput MatchingInput;
1030 Объявляет — bool bFoundMatch = false;
1031 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
1033   Если (InDecoderInput[nInDec].AccessUnit.PTS == TimeStamp)
1035     Записывает в MatchingInput значение InDecoderInput[nInDec]
1036     Записывает в bFoundMatch значение true
1037     Вызывает InDecoderInput.RemoveAt(nInDec)
1038     Выходит из ближайшего цикла или switch — break;
1044 Если (!bFoundMatch)
1046   Записывает в MatchingInput значение InDecoderInput[0]
1047   Записывает в bFoundMatch значение true
1048   Вызывает InDecoderInput.RemoveAt(0)
1058 Если (MatchingInput.bDropOutput)
1060   Возвращает true
1063 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH265_DX, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH265_DX>();
1064 Записывает в NewOutput->PTS значение MatchingInput.AccessUnit.PTS
1065 Записывает в NewOutput->UserValue значение MatchingInput.AccessUnit.UserValue
1069 Объявляет — UINT32 dwInputWidth = 0;
1070 Объявляет — UINT32 dwInputHeight = 0;
1071 Вызывает VERIFY_HR(MFGetAttributeSize(CurrentOutputMediaType.GetReference(), MF_MT_FRAME_SIZE, &dwInputWidth, &dwInputHeight), TEXT("Failed to get decoded image dimensions"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1072 Объявляет — MFVideoArea videoArea = {};
1073 Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_MINIMUM_DISPLAY_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
1074 Если (FAILED(Result))
1076   Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_GEOMETRIC_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
1077   Если (FAILED(Result))
1079     Записывает в videoArea.OffsetX.fract значение 0
1080     Записывает в videoArea.OffsetX.value значение 0
1081     Записывает в videoArea.OffsetY.fract значение 0
1082     Записывает в videoArea.OffsetY.value значение 0
1083     Записывает в videoArea.Area.cx значение dwInputWidth
1084     Записывает в videoArea.Area.cy значение dwInputHeight
1089 Записывает в NewOutput->Width значение (int32)videoArea.Area.cx
1090 Записывает в NewOutput->Height значение (int32)videoArea.Area.cy
1093 Записывает в NewOutput->DecodedWidth значение (int32)dwInputWidth
1094 Записывает в NewOutput->DecodedHeight значение (int32)dwInputHeight
1097 Если (DecoderPlatformHandle->IsSoftware() || (DecoderPlatformHandle->GetDXVersionTimes1000() >= 12000 && DecoderPlatformHandle->GetDXDevice() != nullptr) || DecoderPlatformHandle->GetDXVersionTimes1000() == 0)
1099   Ветка препроцессора — #if !ALLOW_MFSAMPLE_WITH_DX12
1100     Если (DecoderPlatformHandle->GetDXVersionTimes1000() < 12000 || CVarElectraWindowsH265UseOldOutputPath.GetValueOnAnyThread() != 0)
1100       Операция — 
1104   Записывает в NewOutput->DecodedHeight значение NewOutput->DecodedHeight * 3 / 2
1109 Записывает в NewOutput->Crop.Left значение 0
1110 Записывает в NewOutput->Crop.Top значение 0
1111 Записывает в NewOutput->Crop.Right значение dwInputWidth - videoArea.Area.cx
1112 Записывает в NewOutput->Crop.Bottom значение dwInputHeight - videoArea.Area.cy
1115 Объявляет — UINT32 stride = MFGetAttributeUINT32(CurrentOutputMediaType, MF_MT_DEFAULT_STRIDE, 0);
1118 Объявляет — UINT32 num = 0, denom = 0;
1119 Вызывает MFGetAttributeRatio(CurrentOutputMediaType, MF_MT_FRAME_RATE, &num, &denom)
1120 Записывает в NewOutput->FrameRateN значение num
1121 Записывает в NewOutput->FrameRateD значение denom
1124 Операция — num = 0, denom = 0
1125 Вызывает MFGetAttributeRatio(CurrentOutputMediaType, MF_MT_PIXEL_ASPECT_RATIO, &num, &denom)
1126 Если (!num || !denom)
1128   Записывает в num значение 1
1129   Записывает в denom значение 1
1131 Записывает в NewOutput->AspectW значение num
1132 Записывает в NewOutput->AspectH значение denom
1135 Объявляет — GUID CurrentVideoFormatGUID;
1136 Объявляет — EPixelFormat PixFmt;
1137 Если (SUCCEEDED(CurrentOutputMediaType->GetGUID(MF_MT_SUBTYPE, &CurrentVideoFormatGUID)))
1139   Вызывает check(CurrentVideoFormatGUID == MFVideoFormat_NV12 || CurrentVideoFormatGUID == MFVideoFormat_P010)
1141 Иначе
1143   Записывает в CurrentVideoFormatGUID значение MFVideoFormat_NV12
1145 Если (CurrentVideoFormatGUID == MFVideoFormat_NV12)
1147   Записывает в NewOutput->NumBits значение 8
1148   Записывает в NewOutput->PixelFormat значение 0
1149   Записывает в PixFmt значение EPixelFormat::PF_NV12
1151 Иначе
1153   Записывает в NewOutput->NumBits значение 10
1154   Записывает в NewOutput->PixelFormat значение 1
1155   Записывает в PixFmt значение EPixelFormat::PF_P010
1157 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("dx")))
1158 Вызывает NewOutput->ExtraValues.Emplace(TEXT("dxversion"), FVariant((int64)DecoderPlatformHandle->GetDXVersionTimes1000()))
1159 Вызывает NewOutput->ExtraValues.Emplace(TEXT("sw"), FVariant(DecoderPlatformHandle->IsSoftware()))
1160 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("hevc")))
1161 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixfmt"), FVariant((int64)PixFmt))
1162 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixenc"), FVariant((int64)EElectraTextureSamplePixelEncoding::Native))
1164 Ветка препроцессора — #if ELECTRA_HAVE_IMAGEBUFFERS
1165   Объявляет — void* PlatformDevice = nullptr;
1166   Объявляет — int32 PlatformDeviceVersion = 0;
1167   Объявляет — bool bUseGPUBuffers = false;
1168   Если (CVarElectraWindowsH265UseOldOutputPath.GetValueOnAnyThread() == 0)
1170     Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
1171     Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
1175   Если (bUseGPUBuffers)
1177     Объявляет — DWORD BuffersNum = 0;
1178     Если ((Result = DecodedOutputSample->GetBufferCount(&BuffersNum)) != S_OK)
1180       Вызывает PostError(Result, TEXT("Failed to get buffer count"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1181       Возвращает false
1183     Если (BuffersNum != 1)
1185       Вызывает PostError(0, TEXT("Invalid buffer count"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1186       Возвращает false
1188     Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer;
1189     Если ((Result = DecodedOutputSample->GetBufferByIndex(0, Buffer.GetInitReference())) != S_OK)
1191       Вызывает PostError(Result, TEXT("Failed to get buffer by index"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1192       Возвращает false
1195     Ветка препроцессора — #if !ALLOW_MFSAMPLE_WITH_DX12
1199       Объявляет — TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice));
1202       Если (!D3D12ResourcePool || !D3D12ResourcePool->IsCompatibleAsBuffer(MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, (PixFmt == EPixelFormat::PF_NV12) ? 1 : 2))
1204         Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, (PixFmt == EPixelFormat::PF_NV12) ? 1 : 2)
1208       Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
1209       Если ((Result = Buffer->QueryInterface(__uuidof(IMF2DBuffer), (void**)Buffer2D.GetInitReference())) != S_OK)
1211         Вызывает PostError(Result, TEXT("Failed to get 2d buffer from buffer"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1212         Возвращает false
1216       Объявляет — uint32 BufferPitch;
1217       Если (!D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, NewOutput->Buffer, BufferPitch))
1219         Вызывает PostError(Result, FString::Printf(TEXT("Failed to allocate D3D12 data buffer (%s)"), *ResultMsg), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1220         Возвращает false
1223       Записывает в NewOutput->Pitch значение BufferPitch
1224       Вызывает CopyBufferData(Buffer2D, NewOutput->Buffer.Resource, NewOutput->Buffer.Fence, NewOutput->Buffer.FenceValue, BufferPitch, NewOutput->DecodedHeight)
1225       Ветка препроцессора — #else
1230         Объявляет — TRefCountPtr<IMFDXGIBuffer> DXGIBuffer;
1231         Если ((Result = Buffer->QueryInterface(__uuidof(IMFDXGIBuffer), (void**)DXGIBuffer.GetInitReference())) != S_OK)
1233           Возвращает false
1236         Объявляет — TRefCountPtr<ID3D12Resource> Resource;
1237         Записывает в Result значение DXGIBuffer->GetResource(__uuidof(ID3D12Resource), (void**)Resource.GetInitReference())
1238         Если (Result == S_OK)
1241           Объявляет — TRefCountPtr<IMFD3D12SynchronizationObjectCommands> DecoderSync;
1242           Если ((Result = DXGIBuffer->GetUnknown(MF_D3D12_SYNCHRONIZATION_OBJECT, IID_PPV_ARGS(DecoderSync.GetInitReference()))) != S_OK)
1244             Возвращает false
1247           Записывает в NewOutput->Buffer.Resource значение Resource
1248           Записывает в NewOutput->Buffer.DecoderSync значение DecoderSync
1249           Записывает в NewOutput->Buffer.MFSample значение DecodedOutputSample
1253   Фрагмент с неоднозначным синтаксисом — else
1261 Записывает в NewOutput->Pitch значение stride
1262 Записывает в NewOutput->MFSample значение DecodedOutputSample
1266 Вызывает NewOutput->Ctx.SetDeviceAndContext(DecoderPlatformHandle->GetDXDevice(), DecoderPlatformHandle->GetDXDeviceContext())
1268 Записывает в CurrentOutput значение MoveTemp(NewOutput)
1269 Возвращает true
```

<a id="sym-438945"></a>

## IElectraVideoDecoderH265_DX::PlatformStaticInitialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 12 · prototype

```
bool IElectraVideoDecoderH265_DX::PlatformStaticInitialize()
```

[Разбор связанной реализации](symbols-0440.md#sym-439769)

<a id="sym-438946"></a>

## IElectraVideoDecoderH265_DX::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 16 · function

```
IElectraVideoDecoderH265_DX::FSupportedConfiguration::FSupportedConfiguration(int32 InTier,int32 InProfile,uint32 InProfileCompatibility,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum8x8Macroblocks)
```

AST · строки 16–18

```
17 Инициализирует — : Tier(InTier), Profile(InProfile), ProfileCompatibility(InProfileCompatibility), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num8x8Macroblocks(InNum8x8Macroblocks)
18 Пустое тело функции.
```

<a id="sym-438947"></a>

## IElectraVideoDecoderH265_DX::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 29 · prototype

```
void IElectraVideoDecoderH265_DX::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0440.md#sym-439770)

<a id="sym-438948"></a>

## IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 31 · prototype

```
void IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439771)

<a id="sym-438949"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::~IPlatformHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 36 · prototype

```
IElectraVideoDecoderH265_DX::IPlatformHandle::~IPlatformHandle()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438950"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXVersionTimes1000

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 38 · prototype

```
int32 IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXVersionTimes1000() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438951"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::GetMFTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 39 · prototype

```
void * IElectraVideoDecoderH265_DX::IPlatformHandle::GetMFTransform() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438952"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 40 · prototype

```
void * IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXDevice() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438953"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXDeviceContext

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 41 · prototype

```
void * IElectraVideoDecoderH265_DX::IPlatformHandle::GetDXDeviceContext() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438954"></a>

## IElectraVideoDecoderH265_DX::IPlatformHandle::IsSoftware

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 42 · prototype

```
bool IElectraVideoDecoderH265_DX::IPlatformHandle::IsSoftware() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-438955"></a>

## IElectraVideoDecoderH265_DX::PlatformCreateMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 44 · prototype

```
FError IElectraVideoDecoderH265_DX::PlatformCreateMFDecoderTransform(IPlatformHandle ** OutPlatformHandle,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439772)

<a id="sym-438956"></a>

## IElectraVideoDecoderH265_DX::PlatformReleaseMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 45 · prototype

```
void IElectraVideoDecoderH265_DX::PlatformReleaseMFDecoderTransform(IPlatformHandle ** OutPlatformHandle)
```

[Разбор связанной реализации](symbols-0440.md#sym-439773)

<a id="sym-438957"></a>

## IElectraVideoDecoderH265_DX::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 48 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_DX::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438918)

<a id="sym-438958"></a>

## IElectraVideoDecoderH265_DX::~IElectraVideoDecoderH265_DX

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/DX/VideoDecoderH265_DX.h, строка 50 · prototype

```
IElectraVideoDecoderH265_DX::~IElectraVideoDecoderH265_DX()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-438959"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraDecoders)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-438960"></a>

## FElectraDecodersModule::StartupModule

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 24 · function

```
void FElectraDecodersModule::StartupModule()
```

AST · строки 24–29

```
26 Вызывает FElectraCodecFormatUtilsModularFeature::Startup()
27 Вызывает FPlatformElectraDecoders::Startup()
28 Вызывает FElectraMediaMP3Decoder::Startup()
```

<a id="sym-438961"></a>

## FElectraDecodersModule::ShutdownModule

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 31 · function

```
void FElectraDecodersModule::ShutdownModule()
```

AST · строки 31–36

```
33 Вызывает FElectraMediaMP3Decoder::Shutdown()
34 Вызывает FPlatformElectraDecoders::Shutdown()
35 Вызывает FElectraCodecFormatUtilsModularFeature::Shutdown()
```

<a id="sym-438962"></a>

## FElectraDecodersModule::SupportsDynamicReloading

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 38 · function

```
bool FElectraDecodersModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-438963"></a>

## FElectraDecodersModule::RegisterDecodersWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 44 · function

```
void FElectraDecodersModule::RegisterDecodersWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

Передаёт управление FPlatformElectraDecoders::RegisterWithCodecFactory с аргументами InCodecFactoryToRegisterWith. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FPlatformElectraDecoders::RegisterWithCodecFactory(InCodecFactoryToRegisterWith)
```

<a id="sym-438964"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.cpp, строка 50 · prototype

```
IMPLEMENT_MODULE(FElectraDecodersModule,ElectraDecoders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-438965"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraDecodersModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraDecoders,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-438966"></a>

## FElectraAudioDecoderOutputMP3_Common::~FElectraAudioDecoderOutputMP3_Common

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 41 · function

```
FElectraAudioDecoderOutputMP3_Common::~FElectraAudioDecoderOutputMP3_Common()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает FMemory::Free(Buffer)
```

<a id="sym-438967"></a>

## FElectraAudioDecoderOutputMP3_Common::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 46 · function

```
FTimespan FElectraAudioDecoderOutputMP3_Common::GetPTS() const
```

AST · строки 46–49

```
48 Возвращает PTS
```

<a id="sym-438968"></a>

## FElectraAudioDecoderOutputMP3_Common::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 50 · function

```
uint64 FElectraAudioDecoderOutputMP3_Common::GetUserValue() const
```

AST · строки 50–53

```
52 Возвращает UserValue
```

<a id="sym-438969"></a>

## FElectraAudioDecoderOutputMP3_Common::GetNumChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 55 · function

```
int32 FElectraAudioDecoderOutputMP3_Common::GetNumChannels() const
```

AST · строки 55–58

```
57 Возвращает NumChannels
```

<a id="sym-438970"></a>

## FElectraAudioDecoderOutputMP3_Common::GetSampleRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 59 · function

```
int32 FElectraAudioDecoderOutputMP3_Common::GetSampleRate() const
```

AST · строки 59–62

```
61 Возвращает SampleRate
```

<a id="sym-438971"></a>

## FElectraAudioDecoderOutputMP3_Common::GetNumFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 63 · function

```
int32 FElectraAudioDecoderOutputMP3_Common::GetNumFrames() const
```

AST · строки 63–66

```
65 Возвращает NumFrames
```

<a id="sym-438972"></a>

## FElectraAudioDecoderOutputMP3_Common::IsInterleaved

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 67 · function

```
bool FElectraAudioDecoderOutputMP3_Common::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-438973"></a>

## FElectraAudioDecoderOutputMP3_Common::GetChannelPosition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 71 · function

```
EChannelPosition FElectraAudioDecoderOutputMP3_Common::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 71–74

```
73 Возвращает InChannelNumber >= 0 && InChannelNumber < ChannelPositions.Num() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-438974"></a>

## FElectraAudioDecoderOutputMP3_Common::GetSampleFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 75 · function

```
ESampleFormat FElectraAudioDecoderOutputMP3_Common::GetSampleFormat() const
```

AST · строки 75–78

```
77 Возвращает ESampleFormat::Float
```

<a id="sym-438975"></a>

## FElectraAudioDecoderOutputMP3_Common::GetBytesPerSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 79 · function

```
int32 FElectraAudioDecoderOutputMP3_Common::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает sizeof(float)
```

<a id="sym-438976"></a>

## FElectraAudioDecoderOutputMP3_Common::GetBytesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 83 · function

```
int32 FElectraAudioDecoderOutputMP3_Common::GetBytesPerFrame() const
```

AST · строки 83–86

```
85 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-438977"></a>

## FElectraAudioDecoderOutputMP3_Common::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 87 · function

```
const void * FElectraAudioDecoderOutputMP3_Common::GetData(int32 InChannelNumber) const
```

AST · строки 87–90

```
89 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber : nullptr
```

<a id="sym-438978"></a>

## FElectraMP3Decoder::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 106 · function

```
void FElectraMP3Decoder::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-438979"></a>

## FElectraMP3Decoder::FElectraMP3Decoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 110 · prototype

```
FElectraMP3Decoder::FElectraMP3Decoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439017)

<a id="sym-438980"></a>

## FElectraMP3Decoder::~FElectraMP3Decoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 111 · prototype

```
FElectraMP3Decoder::~FElectraMP3Decoder()
```

[Разбор связанной реализации](symbols-0440.md#sym-439018)

<a id="sym-438981"></a>

## FElectraMP3Decoder::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 113 · function

```
IElectraDecoder::EType FElectraMP3Decoder::GetType() const
```

AST · строки 113–116

```
115 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-438982"></a>

## FElectraMP3Decoder::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 118 · prototype

```
void FElectraMP3Decoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439022)

<a id="sym-438983"></a>

## FElectraMP3Decoder::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 120 · prototype

```
FError FElectraMP3Decoder::GetError() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439023)

<a id="sym-438984"></a>

## FElectraMP3Decoder::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 122 · prototype

```
void FElectraMP3Decoder::Close()
```

[Разбор связанной реализации](symbols-0440.md#sym-439025)

<a id="sym-438985"></a>

## FElectraMP3Decoder::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 123 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraMP3Decoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439026)

<a id="sym-438986"></a>

## FElectraMP3Decoder::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 124 · prototype

```
bool FElectraMP3Decoder::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0440.md#sym-439027)

<a id="sym-438987"></a>

## FElectraMP3Decoder::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 126 · prototype

```
EDecoderError FElectraMP3Decoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439029)

<a id="sym-438988"></a>

## FElectraMP3Decoder::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 127 · prototype

```
EDecoderError FElectraMP3Decoder::SendEndOfData()
```

[Разбор связанной реализации](symbols-0440.md#sym-439030)

<a id="sym-438989"></a>

## FElectraMP3Decoder::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 128 · prototype

```
EDecoderError FElectraMP3Decoder::Flush()
```

[Разбор связанной реализации](symbols-0440.md#sym-439031)

<a id="sym-438990"></a>

## FElectraMP3Decoder::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 129 · prototype

```
EOutputStatus FElectraMP3Decoder::HaveOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439032)

<a id="sym-438991"></a>

## FElectraMP3Decoder::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 130 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraMP3Decoder::GetOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439033)

<a id="sym-438992"></a>

## FElectraMP3Decoder::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 132 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraMP3Decoder::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–133

```
133 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-438993"></a>

## FElectraMP3Decoder::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 135 · function

```
void FElectraMP3Decoder::Suspend()
```

AST · строки 135–136

```
136 Пустое тело функции.
```

<a id="sym-438994"></a>

## FElectraMP3Decoder::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 137 · function

```
void FElectraMP3Decoder::Resume()
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-438995"></a>

## FElectraMP3Decoder::FMpegAudioConfig::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 147 · function

```
void FElectraMP3Decoder::FMpegAudioConfig::Reset()
```

AST · строки 147–151

```
149 Записывает в SampleRate значение 0
150 Записывает в NumberOfChannels значение 0
```

<a id="sym-438996"></a>

## FElectraMP3Decoder::FMpegAudioConfig::SameAs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 152 · function

```
bool FElectraMP3Decoder::FMpegAudioConfig::SameAs(const FMpegAudioConfig & rhs)
```

AST · строки 152–155

```
154 Возвращает SampleRate == rhs.SampleRate && NumberOfChannels == rhs.NumberOfChannels
```

<a id="sym-438997"></a>

## FElectraMP3Decoder::Make4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 158 · function

```
uint32 FElectraMP3Decoder::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 158–161

```
160 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-438998"></a>

## FElectraMP3Decoder::ParseMpegAudioHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 163 · prototype

```
bool FElectraMP3Decoder::ParseMpegAudioHeader(FMpegAudioConfig & OutConfig,const void * InData,int64 InDataSize)
```

[Разбор связанной реализации](symbols-0440.md#sym-439019)

<a id="sym-438999"></a>

## FElectraMP3Decoder::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 165 · prototype

```
bool FElectraMP3Decoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0440.md#sym-439024)

<a id="sym-439000"></a>

## FElectraMP3Decoder::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 167 · prototype

```
bool FElectraMP3Decoder::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0440.md#sym-439020)

