# Записи 450001–451000

[По модулям](README.md) · [Предыдущий том](symbols-0450.md) · [Следующий том](symbols-0452.md)

<a id="sym-450001"></a>

## Electra::FURL_RFC3986::IsPathSeparator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 112 · function

```
bool Electra::FURL_RFC3986::IsPathSeparator(TCHAR c)
```

AST · строки 112–113

```
113 Возвращает c == TCHAR('/')
```

<a id="sym-450002"></a>

## Electra::FURL_RFC3986::IsQuerySeparator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 114 · function

```
bool Electra::FURL_RFC3986::IsQuerySeparator(TCHAR c)
```

AST · строки 114–115

```
115 Возвращает c == TCHAR('?')
```

<a id="sym-450003"></a>

## Electra::FURL_RFC3986::IsFragmentSeparator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 116 · function

```
bool Electra::FURL_RFC3986::IsFragmentSeparator(TCHAR c)
```

AST · строки 116–117

```
117 Возвращает c == TCHAR('#')
```

<a id="sym-450004"></a>

## Electra::FURL_RFC3986::IsQueryOrFragmentSeparator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 118 · function

```
bool Electra::FURL_RFC3986::IsQueryOrFragmentSeparator(TCHAR c)
```

AST · строки 118–119

```
119 Возвращает IsQuerySeparator(c) || IsFragmentSeparator(c)
```

<a id="sym-450005"></a>

## Electra::FURL_RFC3986::ParseAuthority

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 121 · prototype

```
bool Electra::FURL_RFC3986::ParseAuthority(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449361)

<a id="sym-450006"></a>

## Electra::FURL_RFC3986::ParseHostAndPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 122 · prototype

```
bool Electra::FURL_RFC3986::ParseHostAndPort(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449362)

<a id="sym-450007"></a>

## Electra::FURL_RFC3986::ParsePathAndQueryFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 123 · prototype

```
bool Electra::FURL_RFC3986::ParsePathAndQueryFragment(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449363)

<a id="sym-450008"></a>

## Electra::FURL_RFC3986::ParsePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 124 · prototype

```
bool Electra::FURL_RFC3986::ParsePath(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449364)

<a id="sym-450009"></a>

## Electra::FURL_RFC3986::ParseQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 125 · prototype

```
bool Electra::FURL_RFC3986::ParseQuery(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449365)

<a id="sym-450010"></a>

## Electra::FURL_RFC3986::ParseFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 126 · prototype

```
bool Electra::FURL_RFC3986::ParseFragment(StringHelpers::FStringIterator & it)
```

[Разбор связанной реализации](symbols-0450.md#sym-449366)

<a id="sym-450011"></a>

## Electra::FURL_RFC3986::GetAuthority

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 128 · prototype

```
FString Electra::FURL_RFC3986::GetAuthority() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449359)

<a id="sym-450012"></a>

## Electra::FURL_RFC3986::BuildPathFromSegments

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 129 · prototype

```
void Electra::FURL_RFC3986::BuildPathFromSegments(const TArray<FString> & Components,bool bAddLeadingSlash,bool bAddTrailingSlash)
```

[Разбор связанной реализации](symbols-0450.md#sym-449379)

<a id="sym-450013"></a>

## Electra::FURL_RFC3986::MergePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 130 · prototype

```
void Electra::FURL_RFC3986::MergePath(const FString & InPathToMerge)
```

[Разбор связанной реализации](symbols-0450.md#sym-449380)

<a id="sym-450014"></a>

## Electra::FURL_RFC3986::RemoveDotSegments

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 131 · prototype

```
void Electra::FURL_RFC3986::RemoveDotSegments()
```

[Разбор связанной реализации](symbols-0450.md#sym-449381)

<a id="sym-450015"></a>

## Electra::AdvancePointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 11 · function

```
T Electra::AdvancePointer(T pPointer,C numBytes)
```

AST · строки 11–14

```
13 Возвращает (T(UPTRINT(pPointer) + UPTRINT(numBytes)))
```

<a id="sym-450016"></a>

## Electra::Utils::AbsoluteValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 19 · function

```
T Electra::Utils::AbsoluteValue(T Value)
```

AST · строки 19–22

```
21 Возвращает Value >= T(0) ? Value : -Value
```

<a id="sym-450017"></a>

## Electra::Utils::Min

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 25 · function

```
T Electra::Utils::Min(T a,T b)
```

AST · строки 25–28

```
27 Возвращает a < b ? a : b
```

<a id="sym-450018"></a>

## Electra::Utils::Max

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 31 · function

```
T Electra::Utils::Max(T a,T b)
```

AST · строки 31–34

```
33 Возвращает a > b ? a : b
```

<a id="sym-450019"></a>

## Electra::Utils::BitReverse32

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 36 · function

```
uint32 Electra::Utils::BitReverse32(uint32 InValue)
```

AST · строки 36–45

```
38 Объявляет — uint32 rev = 0;
39 Цикл — for(int32 i=0; i<32; ++i)
41   Записывает в rev значение (rev << 1) | (InValue & 1)
42   Обновляет InValue операцией >>= с 1
44 Возвращает rev
```

<a id="sym-450020"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 47 · function

```
uint16 Electra::Utils::EndianSwap(uint16 value)
```

AST · строки 47–50

```
49 Возвращает (value >> 8) | (value << 8)
```

<a id="sym-450021"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 51 · function

```
int16 Electra::Utils::EndianSwap(int16 value)
```

AST · строки 51–54

```
53 Возвращает int16(EndianSwap(uint16(value)))
```

<a id="sym-450022"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 55 · function

```
uint32 Electra::Utils::EndianSwap(uint32 value)
```

AST · строки 55–58

```
57 Возвращает (value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24)
```

<a id="sym-450023"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 59 · function

```
int32 Electra::Utils::EndianSwap(int32 value)
```

AST · строки 59–62

```
61 Возвращает int32(EndianSwap(uint32(value)))
```

<a id="sym-450024"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 63 · function

```
uint64 Electra::Utils::EndianSwap(uint64 value)
```

AST · строки 63–66

```
65 Возвращает (uint64(EndianSwap(uint32(value & 0xffffffffU))) << 32) | uint64(EndianSwap(uint32(value >> 32)))
```

<a id="sym-450025"></a>

## Electra::Utils::EndianSwap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 67 · function

```
int64 Electra::Utils::EndianSwap(int64 value)
```

AST · строки 67–70

```
69 Возвращает int64(EndianSwap(uint64(value)))
```

<a id="sym-450026"></a>

## Electra::Utils::Make4CC

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/Utilities.h, строка 72 · function

```
uint32 Electra::Utils::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 72–75

```
74 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-450027"></a>

## Electra::MPEG::FESDescriptor::FESDescriptor

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 17 · prototype

```
UE_API Electra::MPEG::FESDescriptor::FESDescriptor()
```

[Разбор связанной реализации](symbols-0450.md#sym-449404)

<a id="sym-450028"></a>

## Electra::MPEG::FESDescriptor::SetRawData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 18 · prototype

```
UE_API void Electra::MPEG::FESDescriptor::SetRawData(const void * Data,int64 Size)
```

[Разбор связанной реализации](symbols-0450.md#sym-449405)

<a id="sym-450029"></a>

## Electra::MPEG::FESDescriptor::GetRawData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 19 · prototype

```
UE_API const TArray<uint8> & Electra::MPEG::FESDescriptor::GetRawData() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449406)

<a id="sym-450030"></a>

## Electra::MPEG::FESDescriptor::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 21 · prototype

```
UE_API bool Electra::MPEG::FESDescriptor::Parse()
```

[Разбор связанной реализации](symbols-0450.md#sym-449408)

<a id="sym-450031"></a>

## Electra::MPEG::FESDescriptor::GetCodecSpecificData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 23 · prototype

```
UE_API const TArray<uint8> & Electra::MPEG::FESDescriptor::GetCodecSpecificData() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449407)

<a id="sym-450032"></a>

## Electra::MPEG::FESDescriptor::GetBufferSize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 25 · function

```
uint32 Electra::MPEG::FESDescriptor::GetBufferSize() const
```

AST · строки 25–28

```
27 Возвращает BufferSize
```

<a id="sym-450033"></a>

## Electra::MPEG::FESDescriptor::GetMaxBitrate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 30 · function

```
uint32 Electra::MPEG::FESDescriptor::GetMaxBitrate() const
```

AST · строки 30–33

```
32 Возвращает MaxBitrate
```

<a id="sym-450034"></a>

## Electra::MPEG::FESDescriptor::GetAvgBitrate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 35 · function

```
uint32 Electra::MPEG::FESDescriptor::GetAvgBitrate() const
```

AST · строки 35–38

```
37 Возвращает AvgBitrate
```

<a id="sym-450035"></a>

## Electra::MPEG::FESDescriptor::GetObjectTypeID

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 59 · function

```
FObjectTypeID Electra::MPEG::FESDescriptor::GetObjectTypeID() const
```

AST · строки 59–62

```
61 Возвращает ObjectTypeID
```

<a id="sym-450036"></a>

## Electra::MPEG::FESDescriptor::GetStreamType

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 64 · function

```
FStreamType Electra::MPEG::FESDescriptor::GetStreamType() const
```

AST · строки 64–67

```
66 Возвращает StreamTypeID
```

<a id="sym-450037"></a>

## Electra::MPEG::FID3V2Metadata::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 97 · prototype

```
UE_API bool Electra::MPEG::FID3V2Metadata::Parse(const uint8 * InData,int64 InDataSize)
```

[Разбор связанной реализации](symbols-0450.md#sym-449409)

<a id="sym-450038"></a>

## Electra::MPEG::FID3V2Metadata::HaveTag

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 98 · prototype

```
UE_API bool Electra::MPEG::FID3V2Metadata::HaveTag(uint32 InTag)
```

[Разбор связанной реализации](symbols-0450.md#sym-449413)

<a id="sym-450039"></a>

## Electra::MPEG::FID3V2Metadata::GetTag

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 99 · prototype

```
UE_API bool Electra::MPEG::FID3V2Metadata::GetTag(FItem & OutValue,uint32 InTag)
```

[Разбор связанной реализации](symbols-0450.md#sym-449414)

<a id="sym-450040"></a>

## Electra::MPEG::FID3V2Metadata::GetTags

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 100 · prototype

```
UE_API const TMap<uint32,FItem> & Electra::MPEG::FID3V2Metadata::GetTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-450041"></a>

## Electra::MPEG::FID3V2Metadata::GetTags

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 101 · prototype

```
UE_API TMap<uint32,FItem> & Electra::MPEG::FID3V2Metadata::GetTags()
```

Реализация для этой записи пока не установлена.

<a id="sym-450042"></a>

## Electra::MPEG::FID3V2Metadata::GetPrivateItems

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/UtilsMPEG.h, строка 102 · prototype

```
UE_API const TArray<FItem> & Electra::MPEG::FID3V2Metadata::GetPrivateItems() const
```

Реализация для этой записи пока не установлена.

<a id="sym-450043"></a>

## IElectraHTTPStream::Create

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStream.cpp, строка 6 · function

```
TSharedPtr<IElectraHTTPStream,ESPMode::ThreadSafe> IElectraHTTPStream::Create(const Electra::FParamDict & InOptions)
```

Возвращает результат FPlatformElectraHTTPStream::Create с аргументами InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FPlatformElectraHTTPStream::Create(InOptions)
```

<a id="sym-450044"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraHTTPStream)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450045"></a>

## FElectraHTTPStreamModule::StartupModule

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamModule.cpp, строка 22 · function

```
void FElectraHTTPStreamModule::StartupModule()
```

Передаёт управление FPlatformElectraHTTPStream::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FPlatformElectraHTTPStream::Startup()
```

<a id="sym-450046"></a>

## FElectraHTTPStreamModule::ShutdownModule

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamModule.cpp, строка 27 · function

```
void FElectraHTTPStreamModule::ShutdownModule()
```

Передаёт управление FPlatformElectraHTTPStream::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FPlatformElectraHTTPStream::Shutdown()
```

<a id="sym-450047"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FElectraHTTPStreamModule,ElectraHTTPStream)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450048"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraHTTPStream,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450049"></a>

## FElectraHTTPStreamResponse::FElectraHTTPStreamResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 18 · prototype

```
FElectraHTTPStreamResponse::FElectraHTTPStreamResponse()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450050"></a>

## FElectraHTTPStreamResponse::~FElectraHTTPStreamResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 19 · prototype

```
FElectraHTTPStreamResponse::~FElectraHTTPStreamResponse()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450051"></a>

## FElectraHTTPStreamResponse::GetStatus

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 21 · function

```
EStatus FElectraHTTPStreamResponse::GetStatus()
```

AST · строки 21–22

```
22 Возвращает CurrentStatus
```

<a id="sym-450052"></a>

## FElectraHTTPStreamResponse::GetState

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 24 · function

```
EState FElectraHTTPStreamResponse::GetState()
```

AST · строки 24–25

```
25 Возвращает CurrentState
```

<a id="sym-450053"></a>

## FElectraHTTPStreamResponse::GetErrorMessage

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 27 · function

```
FString FElectraHTTPStreamResponse::GetErrorMessage()
```

AST · строки 27–31

```
29 Объявляет — FScopeLock lock(&Lock);
30 Возвращает ErrorMessage
```

<a id="sym-450054"></a>

## FElectraHTTPStreamResponse::GetHTTPResponseCode

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 33 · function

```
int32 FElectraHTTPStreamResponse::GetHTTPResponseCode()
```

AST · строки 33–34

```
34 Возвращает HTTPResponseCode
```

<a id="sym-450055"></a>

## FElectraHTTPStreamResponse::GetNumResponseBytesReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 36 · function

```
int64 FElectraHTTPStreamResponse::GetNumResponseBytesReceived()
```

Возвращает результат ResponseData.GetNumTotalBytesAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает ResponseData.GetNumTotalBytesAdded()
```

<a id="sym-450056"></a>

## FElectraHTTPStreamResponse::GetNumRequestBytesSent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 39 · function

```
int64 FElectraHTTPStreamResponse::GetNumRequestBytesSent()
```

AST · строки 39–40

```
40 Возвращает 0
```

<a id="sym-450057"></a>

## FElectraHTTPStreamResponse::GetEffectiveURL

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 42 · function

```
FString FElectraHTTPStreamResponse::GetEffectiveURL()
```

AST · строки 42–43

```
43 Возвращает EffectiveURL
```

<a id="sym-450058"></a>

## FElectraHTTPStreamResponse::GetAllHeaders

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 45 · function

```
void FElectraHTTPStreamResponse::GetAllHeaders(TArray<FElectraHTTPStreamHeader> & OutHeaders)
```

Выполняет присваивание OutHeaders из ResponseHeaders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–46

```
46 Записывает в OutHeaders значение ResponseHeaders
```

<a id="sym-450059"></a>

## FElectraHTTPStreamResponse::GetHTTPStatusLine

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 48 · function

```
FString FElectraHTTPStreamResponse::GetHTTPStatusLine()
```

AST · строки 48–49

```
49 Возвращает HTTPStatusLine
```

<a id="sym-450060"></a>

## FElectraHTTPStreamResponse::GetContentLengthHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 50 · function

```
FString FElectraHTTPStreamResponse::GetContentLengthHeader()
```

AST · строки 50–51

```
51 Возвращает ContentLength
```

<a id="sym-450061"></a>

## FElectraHTTPStreamResponse::GetContentRangeHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 52 · function

```
FString FElectraHTTPStreamResponse::GetContentRangeHeader()
```

AST · строки 52–53

```
53 Возвращает ContentRange
```

<a id="sym-450062"></a>

## FElectraHTTPStreamResponse::GetAcceptRangesHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 54 · function

```
FString FElectraHTTPStreamResponse::GetAcceptRangesHeader()
```

AST · строки 54–55

```
55 Возвращает AcceptRanges
```

<a id="sym-450063"></a>

## FElectraHTTPStreamResponse::GetTransferEncodingHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 56 · function

```
FString FElectraHTTPStreamResponse::GetTransferEncodingHeader()
```

AST · строки 56–57

```
57 Возвращает TransferEncoding
```

<a id="sym-450064"></a>

## FElectraHTTPStreamResponse::GetContentTypeHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 58 · function

```
FString FElectraHTTPStreamResponse::GetContentTypeHeader()
```

AST · строки 58–59

```
59 Возвращает ContentType
```

<a id="sym-450065"></a>

## FElectraHTTPStreamResponse::GetResponseData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 61 · function

```
IElectraHTTPStreamBuffer & FElectraHTTPStreamResponse::GetResponseData()
```

Границы Ctags · строки 61–62

```
62 Возвращает ResponseData
```

<a id="sym-450066"></a>

## FElectraHTTPStreamResponse::GetTimeElapsed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 64 · function

```
double FElectraHTTPStreamResponse::GetTimeElapsed()
```

AST · строки 64–65

```
65 Возвращает CurrentStatus == EStatus::NotRunning ? 0.0 : TimeUntilFinished > 0.0 ? TimeUntilFinished : FPlatformTime::Seconds() - StartTime
```

<a id="sym-450067"></a>

## FElectraHTTPStreamResponse::GetTimeSinceLastDataArrived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 67 · function

```
double FElectraHTTPStreamResponse::GetTimeSinceLastDataArrived()
```

AST · строки 67–68

```
68 Возвращает CurrentStatus == EStatus::NotRunning || TimeOfMostRecentReceive == 0.0 || TimeUntilFinished > 0.0 ? 0.0 : FPlatformTime::Seconds() - TimeOfMostRecentReceive
```

<a id="sym-450068"></a>

## FElectraHTTPStreamResponse::GetTimeUntilNameResolved

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 70 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilNameResolved()
```

AST · строки 70–71

```
71 Возвращает TimeUntilNameResolved
```

<a id="sym-450069"></a>

## FElectraHTTPStreamResponse::GetTimeUntilConnected

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 72 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilConnected()
```

AST · строки 72–73

```
73 Возвращает TimeUntilConnected
```

<a id="sym-450070"></a>

## FElectraHTTPStreamResponse::GetTimeUntilRequestSent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 74 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilRequestSent()
```

AST · строки 74–75

```
75 Возвращает TimeUntilRequestSent
```

<a id="sym-450071"></a>

## FElectraHTTPStreamResponse::GetTimeUntilHeadersAvailable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 76 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilHeadersAvailable()
```

AST · строки 76–77

```
77 Возвращает TimeUntilHeadersAvailable
```

<a id="sym-450072"></a>

## FElectraHTTPStreamResponse::GetTimeUntilFirstByte

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 78 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilFirstByte()
```

AST · строки 78–79

```
79 Возвращает TimeUntilFirstByte
```

<a id="sym-450073"></a>

## FElectraHTTPStreamResponse::GetTimeUntilFinished

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 80 · function

```
double FElectraHTTPStreamResponse::GetTimeUntilFinished()
```

AST · строки 80–81

```
81 Возвращает TimeUntilFinished
```

<a id="sym-450074"></a>

## FElectraHTTPStreamResponse::GetTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 83 · function

```
int32 FElectraHTTPStreamResponse::GetTimingTraces(TArray<FTimingTrace> * OutTraces,int32 InNumToRemove)
```

AST · строки 83–98

```
85 Объявляет — FScopeLock lock(&Lock);
86 Объявляет — int32 Num = TimingTraces.Num();
87 Если (OutTraces)
89   Вызывает OutTraces->Append(TimingTraces)
91 Если (InNumToRemove > 0)
93   Объявляет — int32 nr = InNumToRemove > Num ? Num : InNumToRemove;
94   Вызывает TimingTraces.RemoveAt(0, nr)
95   Записывает в Num значение OutTraces ? Num : nr
97 Возвращает Num
```

<a id="sym-450075"></a>

## FElectraHTTPStreamResponse::SetEnableTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 100 · function

```
void FElectraHTTPStreamResponse::SetEnableTimingTraces()
```

Выполняет присваивание bCollectTimingTraces из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bCollectTimingTraces значение true
```

<a id="sym-450076"></a>

## FElectraHTTPStreamResponse::AddTrace

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 107 · function

```
void FElectraHTTPStreamResponse::AddTrace(T InNewData,bool bAddTrace)
```

AST · строки 107–118

```
109 Если (bAddTrace && bCollectTimingTraces)
111   Объявляет — FTimingTrace Trace;
112   Записывает в Trace.TimeSinceStart значение FPlatformTime::Seconds() - StartTime
113   Записывает в Trace.NumBytesAdded значение InNewData.Num()
114   Записывает в Trace.TotalBytesAdded значение ResponseData.GetNumTotalBytesAdded() + InNewData.Num()
115   Объявляет — FScopeLock lock(&Lock);
116   Вызывает TimingTraces.Emplace(MoveTemp(Trace))
```

<a id="sym-450077"></a>

## FElectraHTTPStreamResponse::AddResponseData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 121 · function

```
void FElectraHTTPStreamResponse::AddResponseData(const TArray<uint8> & InNewData,bool bAddTrace=true)
```

AST · строки 121–125

```
123 Вызывает AddTrace(InNewData, bAddTrace)
124 Вызывает ResponseData.AddData(InNewData)
```

<a id="sym-450078"></a>

## FElectraHTTPStreamResponse::AddResponseData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 126 · function

```
void FElectraHTTPStreamResponse::AddResponseData(TArray<uint8> && InNewData,bool bAddTrace=true)
```

AST · строки 126–130

```
128 Вызывает AddTrace(InNewData, bAddTrace)
129 Вызывает ResponseData.AddData(MoveTemp(InNewData))
```

<a id="sym-450079"></a>

## FElectraHTTPStreamResponse::AddResponseData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 131 · function

```
void FElectraHTTPStreamResponse::AddResponseData(const TConstArrayView<const uint8> & InNewData,bool bAddTrace=true)
```

AST · строки 131–135

```
133 Вызывает AddTrace(InNewData, bAddTrace)
134 Вызывает ResponseData.AddData(InNewData)
```

<a id="sym-450080"></a>

## FElectraHTTPStreamResponse::SetEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 138 · function

```
void FElectraHTTPStreamResponse::SetEOS()
```

Передаёт управление ResponseData.SetEOS без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–139

```
139 Вызывает ResponseData.SetEOS()
```

<a id="sym-450081"></a>

## FElectraHTTPStreamResponse::SetErrorMessage

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/ElectraHTTPStreamResponse.h, строка 141 · function

```
void FElectraHTTPStreamResponse::SetErrorMessage(const FString & InErrorMessage)
```

AST · строки 141–145

```
143 Объявляет — FScopeLock lock(&Lock);
144 Записывает в ErrorMessage значение InErrorMessage
```

<a id="sym-450082"></a>

## ElectraHTTPStreamGeneric::LogError

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 44 · function

```
void ElectraHTTPStreamGeneric::LogError(const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogElectraHTTPStream, Error, "%ls", *Message. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает UE_LOGF(LogElectraHTTPStream, Error, "%ls", *Message)
```

<a id="sym-450083"></a>

## FElectraHTTPStreamGeneric::~FElectraHTTPStreamGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 60 · prototype

```
FElectraHTTPStreamGeneric::~FElectraHTTPStreamGeneric()
```

[Разбор связанной реализации](symbols-0451.md#sym-450144)

<a id="sym-450084"></a>

## FElectraHTTPStreamGeneric::FElectraHTTPStreamGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 62 · prototype

```
FElectraHTTPStreamGeneric::FElectraHTTPStreamGeneric()
```

[Разбор связанной реализации](symbols-0451.md#sym-450143)

<a id="sym-450085"></a>

## FElectraHTTPStreamGeneric::Initialize

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 63 · prototype

```
bool FElectraHTTPStreamGeneric::Initialize(const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450145)

<a id="sym-450086"></a>

## FElectraHTTPStreamGeneric::AddThreadHandlerDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 65 · function

```
void FElectraHTTPStreamGeneric::AddThreadHandlerDelegate(FElectraHTTPStreamThreadHandlerDelegate InDelegate)
```

AST · строки 65–69

```
67 Объявляет — FScopeLock lock(&CallbackLock);
68 Записывает в ThreadHandlerCallback значение MoveTemp(InDelegate)
```

<a id="sym-450087"></a>

## FElectraHTTPStreamGeneric::RemoveThreadHandlerDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 70 · function

```
void FElectraHTTPStreamGeneric::RemoveThreadHandlerDelegate()
```

AST · строки 70–74

```
72 Объявляет — FScopeLock lock(&CallbackLock);
73 Вызывает ThreadHandlerCallback.Unbind()
```

<a id="sym-450088"></a>

## FElectraHTTPStreamGeneric::Close

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 76 · prototype

```
void FElectraHTTPStreamGeneric::Close()
```

[Разбор связанной реализации](symbols-0451.md#sym-450146)

<a id="sym-450089"></a>

## FElectraHTTPStreamGeneric::CreateRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 78 · prototype

```
IElectraHTTPStreamRequestPtr FElectraHTTPStreamGeneric::CreateRequest()
```

[Разбор связанной реализации](symbols-0451.md#sym-450147)

<a id="sym-450090"></a>

## FElectraHTTPStreamGeneric::AddRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 80 · prototype

```
void FElectraHTTPStreamGeneric::AddRequest(IElectraHTTPStreamRequestPtr Request)
```

[Разбор связанной реализации](symbols-0451.md#sym-450148)

<a id="sym-450091"></a>

## FElectraHTTPStreamGeneric::TriggerWorkSignal

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 82 · function

```
void FElectraHTTPStreamGeneric::TriggerWorkSignal()
```

Передаёт управление HaveWorkSignal.Signal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–83

```
83 Вызывает HaveWorkSignal.Signal()
```

<a id="sym-450092"></a>

## FElectraHTTPStreamGeneric::Run

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 87 · prototype

```
uint32 FElectraHTTPStreamGeneric::Run()
```

[Разбор связанной реализации](symbols-0451.md#sym-450150)

Комментарий исходника

```
Methods from FRunnable
```

<a id="sym-450093"></a>

## FElectraHTTPStreamGeneric::Stop

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 88 · prototype

```
void FElectraHTTPStreamGeneric::Stop()
```

[Разбор связанной реализации](symbols-0451.md#sym-450149)

<a id="sym-450094"></a>

## FElectraHTTPStreamGeneric::SetupNewRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 90 · prototype

```
void FElectraHTTPStreamGeneric::SetupNewRequests()
```

[Разбор связанной реализации](symbols-0451.md#sym-450151)

<a id="sym-450095"></a>

## FElectraHTTPStreamGeneric::UpdateActiveRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 91 · prototype

```
void FElectraHTTPStreamGeneric::UpdateActiveRequests()
```

[Разбор связанной реализации](symbols-0451.md#sym-450152)

<a id="sym-450096"></a>

## FElectraHTTPStreamGeneric::HandleCompletedRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 92 · prototype

```
void FElectraHTTPStreamGeneric::HandleCompletedRequests()
```

[Разбор связанной реализации](symbols-0451.md#sym-450153)

<a id="sym-450097"></a>

## FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 128 · prototype

```
FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric(TSharedPtr<FElectraHTTPStreamGeneric,ESPMode::ThreadSafe> InOwner)
```

[Разбор связанной реализации](symbols-0451.md#sym-450131)

<a id="sym-450098"></a>

## FElectraHTTPStreamRequestGeneric::~FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 129 · prototype

```
FElectraHTTPStreamRequestGeneric::~FElectraHTTPStreamRequestGeneric()
```

[Разбор связанной реализации](symbols-0451.md#sym-450132)

<a id="sym-450099"></a>

## FElectraHTTPStreamRequestGeneric::SetVerb

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 131 · function

```
void FElectraHTTPStreamRequestGeneric::SetVerb(const FString & InVerb)
```

Выполняет присваивание Verb из InVerb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–132

```
132 Записывает в Verb значение InVerb
```

<a id="sym-450100"></a>

## FElectraHTTPStreamRequestGeneric::EnableTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 134 · function

```
void FElectraHTTPStreamRequestGeneric::EnableTimingTraces()
```

Передаёт управление Response->SetEnableTimingTraces без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–135

```
135 Вызывает Response->SetEnableTimingTraces()
```

<a id="sym-450101"></a>

## FElectraHTTPStreamRequestGeneric::POSTDataBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 137 · function

```
IElectraHTTPStreamBuffer & FElectraHTTPStreamRequestGeneric::POSTDataBuffer()
```

Границы Ctags · строки 137–138

```
138 Возвращает PostData
```

<a id="sym-450102"></a>

## FElectraHTTPStreamRequestGeneric::SetUserAgent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 140 · function

```
void FElectraHTTPStreamRequestGeneric::SetUserAgent(const FString & InUserAgent)
```

Выполняет присваивание UserAgent из InUserAgent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–141

```
141 Записывает в UserAgent значение InUserAgent
```

<a id="sym-450103"></a>

## FElectraHTTPStreamRequestGeneric::SetURL

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 143 · function

```
void FElectraHTTPStreamRequestGeneric::SetURL(const FString & InURL)
```

Выполняет присваивание URL из InURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–144

```
144 Записывает в URL значение InURL
```

<a id="sym-450104"></a>

## FElectraHTTPStreamRequestGeneric::SetRange

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 145 · function

```
void FElectraHTTPStreamRequestGeneric::SetRange(const FString & InRange)
```

Выполняет присваивание Range из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–146

```
146 Записывает в Range значение InRange
```

<a id="sym-450105"></a>

## FElectraHTTPStreamRequestGeneric::AllowCompression

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 147 · function

```
void FElectraHTTPStreamRequestGeneric::AllowCompression(bool bInAllowCompression)
```

Выполняет присваивание bAllowCompression из bInAllowCompression. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–148

```
148 Записывает в bAllowCompression значение bInAllowCompression
```

<a id="sym-450106"></a>

## FElectraHTTPStreamRequestGeneric::AllowUnsafeRequestsForDebugging

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 150 · function

```
void FElectraHTTPStreamRequestGeneric::AllowUnsafeRequestsForDebugging()
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-450107"></a>

## FElectraHTTPStreamRequestGeneric::AddHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 153 · function

```
void FElectraHTTPStreamRequestGeneric::AddHeader(const FString & Header,const FString & Value,bool bAppendIfExists)
```

AST · строки 153–185

```
156 Если (Header.Equals(TEXT("User-Agent"), ESearchCase::IgnoreCase) || Header.Equals(TEXT("Accept-Encoding"), ESearchCase::IgnoreCase) || Header.Equals(TEXT("Transfer-Encoding"), ESearchCase::IgnoreCase) || Header.Equals(TEXT("Range"), ESearchCase::IgnoreCase) || Header.Equals(TEXT("Accept-Ranges"), ESearchCase::IgnoreCase))
162   Завершает вызов без значения
164 Объявляет — FString* ExistingHeader = AdditionalHeaders.Find(Header);
165 Если (ExistingHeader)
168   Если (Value.IsEmpty() && !bAppendIfExists)
170     Вызывает AdditionalHeaders.Remove(Header)
172   Иначе
172     Если (Value.Len())
174       Объявляет — FString NewValue = *ExistingHeader;
175       Вызывает NewValue.Append(TEXT(", "))
176       Вызывает NewValue.Append(Value)
177       Записывает в *ExistingHeader значение NewValue
181 Иначе
181   Если (Value.Len())
183     Вызывает AdditionalHeaders.Add(Header, Value)
```

<a id="sym-450108"></a>

## FElectraHTTPStreamRequestGeneric::NotificationDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 187 · function

```
FElectraHTTPStreamNotificationDelegate & FElectraHTTPStreamRequestGeneric::NotificationDelegate()
```

Границы Ctags · строки 187–188

```
188 Возвращает NotificationCallback
```

<a id="sym-450109"></a>

## FElectraHTTPStreamRequestGeneric::Cancel

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 190 · function

```
void FElectraHTTPStreamRequestGeneric::Cancel()
```

AST · строки 190–195

```
192 Записывает в bCancel значение true
193 Объявляет — FScopeLock lock(&NotificationLock);
194 Вызывает NotificationCallback.Unbind()
```

<a id="sym-450110"></a>

## FElectraHTTPStreamRequestGeneric::GetResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 197 · function

```
IElectraHTTPStreamResponsePtr FElectraHTTPStreamRequestGeneric::GetResponse()
```

AST · строки 197–198

```
198 Возвращает Response
```

<a id="sym-450111"></a>

## FElectraHTTPStreamRequestGeneric::HasCompleted

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 200 · function

```
bool FElectraHTTPStreamRequestGeneric::HasCompleted()
```

Результат определяет оператор == для левого операнда CurrentState и правого операнда EState::Finished.

AST · строки 200–201

```
201 Возвращает CurrentState == EState::Finished
```

<a id="sym-450112"></a>

## FElectraHTTPStreamRequestGeneric::HasFailed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 203 · function

```
bool FElectraHTTPStreamRequestGeneric::HasFailed()
```

AST · строки 203–204

```
204 Возвращает Response->GetErrorMessage().Len() > 0
```

<a id="sym-450113"></a>

## FElectraHTTPStreamRequestGeneric::GetErrorMessage

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 206 · function

```
FString FElectraHTTPStreamRequestGeneric::GetErrorMessage()
```

Возвращает результат Response->GetErrorMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–207

```
207 Возвращает Response->GetErrorMessage()
```

<a id="sym-450114"></a>

## FElectraHTTPStreamRequestGeneric::GetCurrentState

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 209 · function

```
EState FElectraHTTPStreamRequestGeneric::GetCurrentState()
```

AST · строки 209–210

```
210 Возвращает CurrentState
```

<a id="sym-450115"></a>

## FElectraHTTPStreamRequestGeneric::WasCanceled

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 212 · function

```
bool FElectraHTTPStreamRequestGeneric::WasCanceled()
```

AST · строки 212–213

```
213 Возвращает bCancel
```

<a id="sym-450116"></a>

## FElectraHTTPStreamRequestGeneric::CancelRunning

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 214 · function

```
void FElectraHTTPStreamRequestGeneric::CancelRunning()
```

AST · строки 214–221

```
216 Если (!bWasCanceled && RequestHandle.IsValid())
218   Вызывает RequestHandle->CancelRequest()
219   Записывает в bWasCanceled значение true
```

<a id="sym-450117"></a>

## FElectraHTTPStreamRequestGeneric::Setup

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 223 · prototype

```
bool FElectraHTTPStreamRequestGeneric::Setup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450133)

<a id="sym-450118"></a>

## FElectraHTTPStreamRequestGeneric::Execute

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 224 · prototype

```
bool FElectraHTTPStreamRequestGeneric::Execute()
```

[Разбор связанной реализации](symbols-0451.md#sym-450134)

<a id="sym-450119"></a>

## FElectraHTTPStreamRequestGeneric::ParseResponseHeaders

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 225 · prototype

```
bool FElectraHTTPStreamRequestGeneric::ParseResponseHeaders()
```

[Разбор связанной реализации](symbols-0451.md#sym-450135)

<a id="sym-450120"></a>

## FElectraHTTPStreamRequestGeneric::SetFinished

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 226 · prototype

```
void FElectraHTTPStreamRequestGeneric::SetFinished()
```

[Разбор связанной реализации](symbols-0451.md#sym-450138)

<a id="sym-450121"></a>

## FElectraHTTPStreamRequestGeneric::NotifyCallback

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 228 · function

```
void FElectraHTTPStreamRequestGeneric::NotifyCallback(EElectraHTTPStreamNotificationReason InReason,int64 InParam)
```

AST · строки 228–232

```
230 Объявляет — FScopeLock lock(&NotificationLock);
231 Вызывает NotificationCallback.ExecuteIfBound(AsShared(), InReason, InParam)
```

<a id="sym-450122"></a>

## FElectraHTTPStreamRequestGeneric::Close

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 234 · prototype

```
void FElectraHTTPStreamRequestGeneric::Close()
```

[Разбор связанной реализации](symbols-0451.md#sym-450136)

<a id="sym-450123"></a>

## FElectraHTTPStreamRequestGeneric::Terminate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 235 · prototype

```
void FElectraHTTPStreamRequestGeneric::Terminate()
```

[Разбор связанной реализации](symbols-0451.md#sym-450137)

<a id="sym-450124"></a>

## FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 238 · prototype

```
FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric()
```

Явное объявление · строки 238–238

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-450125"></a>

## FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 239 · prototype

```
FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric(const FElectraHTTPStreamRequestGeneric &)
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-450126"></a>

## FElectraHTTPStreamRequestGeneric::operator =

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 240 · prototype

```
FElectraHTTPStreamRequestGeneric & FElectraHTTPStreamRequestGeneric::operator =(const FElectraHTTPStreamRequestGeneric &)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-450127"></a>

## FElectraHTTPStreamRequestGeneric::OnProcessRequestComplete

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 242 · prototype

```
void FElectraHTTPStreamRequestGeneric::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

[Разбор связанной реализации](symbols-0451.md#sym-450139)

<a id="sym-450128"></a>

## FElectraHTTPStreamRequestGeneric::OnHeaderReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 243 · prototype

```
void FElectraHTTPStreamRequestGeneric::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

[Разбор связанной реализации](symbols-0451.md#sym-450140)

<a id="sym-450129"></a>

## FElectraHTTPStreamRequestGeneric::OnStatusCodeReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 244 · prototype

```
void FElectraHTTPStreamRequestGeneric::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

[Разбор связанной реализации](symbols-0451.md#sym-450141)

<a id="sym-450130"></a>

## FElectraHTTPStreamRequestGeneric::OnProcessRequestStream

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 245 · prototype

```
void FElectraHTTPStreamRequestGeneric::OnProcessRequestStream(void * InDataPtr,int64 & InLength)
```

[Разбор связанной реализации](symbols-0451.md#sym-450142)

<a id="sym-450131"></a>

## FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 283 · function

```
FElectraHTTPStreamRequestGeneric::FElectraHTTPStreamRequestGeneric(TSharedPtr<FElectraHTTPStreamGeneric,ESPMode::ThreadSafe> InOwner)
```

AST · строки 283–288

```
285 Записывает в Owner значение InOwner
286 Записывает в UserAgent значение ElectraHTTPStream::GetDefaultUserAgent()
287 Записывает в Response значение MakeShared<FElectraHTTPStreamResponse, ESPMode::ThreadSafe>()
```

<a id="sym-450132"></a>

## FElectraHTTPStreamRequestGeneric::~FElectraHTTPStreamRequestGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 290 · function

```
FElectraHTTPStreamRequestGeneric::~FElectraHTTPStreamRequestGeneric()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Close()
```

<a id="sym-450133"></a>

## FElectraHTTPStreamRequestGeneric::Setup

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 295 · function

```
bool FElectraHTTPStreamRequestGeneric::Setup()
```

AST · строки 295–362

```
298 Если (Verb.IsEmpty())
300   Записывает в Verb значение TEXT("GET")
302 Если (!(Verb.Equals(TEXT("GET")) || Verb.Equals(TEXT("POST")) || Verb.Equals(TEXT("HEAD"))))
304   Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Unsupported verb \"%s\""), *Verb))
305   Вызывает ElectraHTTPStreamGeneric::LogError(Response->GetErrorMessage())
306   Возвращает false
309 Объявляет — Electra::FURL_RFC3986 UrlParser;
310 Если (!UrlParser.Parse(URL))
312   Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Failed to parse URL \"%s\""), *URL))
313   Вызывает ElectraHTTPStreamGeneric::LogError(Response->GetErrorMessage())
314   Возвращает false
317 Записывает в EffectiveURL значение URL
319 Записывает в RequestHandle значение FHttpModule::Get().CreateRequest()
320 Вызывает RequestHandle->SetVerb(Verb)
321 Вызывает RequestHandle->SetURL(URL)
322 Вызывает RequestHandle->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
323 Вызывает RequestHandle->SetPriority(EHttpRequestPriority::High)
324 Вызывает RequestHandle->OnProcessRequestComplete().BindThreadSafeSP(AsShared(), &FElectraHTTPStreamRequestGeneric::OnProcessRequestComplete)
325 Вызывает RequestHandle->OnHeaderReceived().BindThreadSafeSP(AsShared(), &FElectraHTTPStreamRequestGeneric::OnHeaderReceived)
326 Вызывает RequestHandle->OnStatusCodeReceived().BindThreadSafeSP(AsShared(), &FElectraHTTPStreamRequestGeneric::OnStatusCodeReceived)
328 Объявляет — FHttpRequestStreamDelegateV2 StreamDelegate;
329 Вызывает StreamDelegate.BindThreadSafeSP(AsShared(), &FElectraHTTPStreamRequestGeneric::OnProcessRequestStream)
330 Объявляет — bool bOk = RequestHandle->SetResponseBodyReceiveStreamDelegateV2(StreamDelegate);
331 Операция — (void)bOk
331 Вызывает check(bOk)
334 Вызывает AdditionalHeaders.FindOrAdd(TEXT("User-Agent"), UserAgent)
336 Если (!bAllowCompression)
338   Вызывает AdditionalHeaders.FindOrAdd(TEXT("Accept-Encoding"), TEXT("identity"))
342 Если (Verb.Equals("GET") || Verb.Equals("HEAD"))
344   Если (Range.Len())
346     Объявляет — FString RangeHdr = Range;
347     Если (!RangeHdr.StartsWith(TEXT("bytes=")))
349       Вызывает RangeHdr.InsertAt(0, TEXT("bytes="))
351     Вызывает AdditionalHeaders.FindOrAdd(TEXT("Range"), RangeHdr)
356 Перебор — for(auto &Hdr : AdditionalHeaders)
358   Вызывает RequestHandle->SetHeader(Hdr.Key, Hdr.Value)
361 Возвращает true
```

<a id="sym-450134"></a>

## FElectraHTTPStreamRequestGeneric::Execute

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 364 · function

```
bool FElectraHTTPStreamRequestGeneric::Execute()
```

AST · строки 364–394

```
367 Записывает в Response->EffectiveURL значение EffectiveURL
368 Записывает в Response->StartTime значение FPlatformTime::Seconds()
369 Записывает в Response->CurrentStatus значение IElectraHTTPStreamResponse::EStatus::Running
371 Записывает в CurrentState значение EState::Started
373 Если (Verb.Equals("POST"))
376   Вызывает check(PostData.GetEOS())
377   Объявляет — const uint8* DataToSend;
378   Объявляет — int64 NumDataToSend;
379   Вызывает PostData.LockBuffer(DataToSend, NumDataToSend)
380   Вызывает PostData.UnlockBuffer(0)
382   Объявляет — TArray<uint8> UploadData(static_cast<const uint8*>(DataToSend), (int32)NumDataToSend);
383   Вызывает check(RequestHandle.IsValid())
384   Вызывает RequestHandle->SetContent(MoveTemp(UploadData))
387 Вызывает check(RequestHandle.IsValid())
388 Если (RequestHandle.IsValid())
390   Вызывает RequestHandle->ProcessRequest()
393 Возвращает true
```

<a id="sym-450135"></a>

## FElectraHTTPStreamRequestGeneric::ParseResponseHeaders

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 396 · function

```
bool FElectraHTTPStreamRequestGeneric::ParseResponseHeaders()
```

AST · строки 396–466

```
398 Вызывает check(Response.IsValid())
399 Если (!Response.IsValid())
401   Возвращает false
403 Перебор — for(auto &Hdr : Response->ResponseHeaders)
406   Если (Hdr.Header.Equals(TEXT("Content-Type"), ESearchCase::IgnoreCase))
408     Записывает в Response->ContentType значение Hdr.Value
410   Иначе
410     Если (Hdr.Header.Equals(TEXT("Content-Length"), ESearchCase::IgnoreCase))
412       Записывает в Response->ContentLength значение Hdr.Value
414     Иначе
414       Если (Hdr.Header.Equals(TEXT("Content-Range"), ESearchCase::IgnoreCase))
416         Записывает в Response->ContentRange значение Hdr.Value
418       Иначе
418         Если (Hdr.Header.Equals(TEXT("Accept-Ranges"), ESearchCase::IgnoreCase))
420           Записывает в Response->AcceptRanges значение Hdr.Value
422         Иначе
422           Если (Hdr.Header.Equals(TEXT("Transfer-Encoding"), ESearchCase::IgnoreCase))
424             Записывает в Response->TransferEncoding значение Hdr.Value
429 Записывает в Response->HTTPResponseCode значение ReceivedHttpStatusCode
435 Если (!Verb.Equals(TEXT("HEAD")))
438   Если (Response->ContentLength.Len())
440     Объявляет — int64 cl = -1;
441     Вызывает LexFromString(cl, *Response->ContentLength)
442     Если (cl >= 0)
444       Вызывает Response->ResponseData.SetLengthFromResponseHeader(cl)
448   Иначе
448     Если (Response->ContentRange.Len())
450       Объявляет — ElectraHTTPStream::FHttpRange ContentRange;
451       Если (ContentRange.ParseFromContentRangeResponse(Response->ContentRange))
453         Если (ContentRange.GetNumberOfBytes() >= 0)
455           Вызывает Response->ResponseData.SetLengthFromResponseHeader(ContentRange.GetNumberOfBytes())
462 Записывает в Response->CurrentState значение IElectraHTTPStreamResponse::EState::ReceivedResponseHeaders
463 Вызывает NotifyCallback(EElectraHTTPStreamNotificationReason::ReceivedHeaders, Response->ResponseHeaders.Num())
465 Возвращает true
```

<a id="sym-450136"></a>

## FElectraHTTPStreamRequestGeneric::Close

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 468 · function

```
void FElectraHTTPStreamRequestGeneric::Close()
```

AST · строки 468–472

```
470 Вызывает CancelRunning()
471 Вызывает RequestHandle.Reset()
```

<a id="sym-450137"></a>

## FElectraHTTPStreamRequestGeneric::Terminate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 474 · function

```
void FElectraHTTPStreamRequestGeneric::Terminate()
```

AST · строки 474–478

```
476 Вызывает Close()
477 Вызывает Response->SetErrorMessage(TEXT("Terminated due to HTTP module shutdown"))
```

<a id="sym-450138"></a>

## FElectraHTTPStreamRequestGeneric::SetFinished

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 480 · function

```
void FElectraHTTPStreamRequestGeneric::SetFinished()
```

AST · строки 480–489

```
482 Объявляет — double Now = FPlatformTime::Seconds();
483 Записывает в Response->TimeUntilFinished значение Now - Response->StartTime
484 Записывает в Response->CurrentStatus значение WasCanceled() ? IElectraHTTPStreamResponse::EStatus::Canceled : HasFailed() ? IElectraHTTPStreamResponse::EStatus::Failed : IElectraHTTPStreamResponse::EStatus::Completed
485 Записывает в Response->CurrentState значение IElectraHTTPStreamResponse::EState::Finished
486 Вызывает Response->SetEOS()
487 Записывает в CurrentState значение HasFailed() ? EState::Error : EState::Finished
488 Вызывает RequestHandle.Reset()
```

<a id="sym-450139"></a>

## FElectraHTTPStreamRequestGeneric::OnProcessRequestComplete

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 492 · function

```
void FElectraHTTPStreamRequestGeneric::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

AST · строки 492–549

```
495 Если (CurrentState < EState::ReadingResponseData)
497   Объявляет — double Now = FPlatformTime::Seconds();
498   Записывает в CurrentState значение EState::ReadingResponseData
499   Записывает в Response->TimeUntilFirstByte значение Now - Response->StartTime
501   Вызывает ParseResponseHeaders()
504 Если (InHttpResponse.IsValid())
506   Записывает в EffectiveURL значение InHttpResponse->GetEffectiveURL()
507   Записывает в Response->HTTPResponseCode значение InHttpResponse->GetResponseCode()
508   Записывает в Response->EffectiveURL значение EffectiveURL
510 Если (!bInSucceeded && !WasCanceled())
512   Если (Response->HTTPResponseCode)
514     Если (Response->HTTPResponseCode >= 400)
516       Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Failed with HTTP status %d"), Response->HTTPResponseCode))
518     Иначе
520       Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Failed due to connection error")))
523   Иначе
525     Объявляет — EHttpFailureReason fr = InHttpResponse.IsValid() ? InHttpResponse->GetFailureReason() : EHttpFailureReason::Other;
526     Выбор ветви — switch(fr)
528       Ветка EHttpFailureReason::ConnectionError
530         Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Failed due to connection error")))
531         Выходит из ближайшего цикла или switch — break;
533       Ветка default
535         Вызывает Response->SetErrorMessage(FString::Printf(TEXT("Connection failed")))
536         Выходит из ближайшего цикла или switch — break;
540   Вызывает ElectraHTTPStreamGeneric::LogError(Response->GetErrorMessage())
542 Записывает в CurrentState значение EState::Finished
544 Объявляет — TSharedPtr<FElectraHTTPStreamGeneric, ESPMode::ThreadSafe> PinnedOwner = Owner.Pin();
545 Если (PinnedOwner.IsValid())
547   Вызывает PinnedOwner->TriggerWorkSignal()
```

<a id="sym-450140"></a>

## FElectraHTTPStreamRequestGeneric::OnHeaderReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 551 · function

```
void FElectraHTTPStreamRequestGeneric::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

AST · строки 551–576

```
553 Если (WasCanceled())
555   Завершает вызов без значения
557 Объявляет — double Now = FPlatformTime::Seconds();
558 Если (CurrentState < EState::ReceivingHeaders)
560   Записывает в CurrentState значение EState::ReceivingHeaders
561   Записывает в Response->TimeUntilHeadersAvailable значение Now - Response->StartTime
564   Записывает в Response->TimeUntilNameResolved значение Response->TimeUntilHeadersAvailable * 0.25
565   Записывает в Response->TimeUntilConnected значение Response->TimeUntilHeadersAvailable * 0.5
566   Записывает в Response->TimeUntilRequestSent значение Response->TimeUntilHeadersAvailable * 0.75
568 Если (CurrentState == EState::ReceivingHeaders)
570   Объявляет — FElectraHTTPStreamHeader Hdr;
571   Записывает в Hdr.Header значение InHeaderName
572   Записывает в Hdr.Value значение InHeaderValue
573   Вызывает Response->ResponseHeaders.Emplace(MoveTemp(Hdr))
575 Записывает в Response->TimeOfMostRecentReceive значение Now
```

<a id="sym-450141"></a>

## FElectraHTTPStreamRequestGeneric::OnStatusCodeReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 578 · function

```
void FElectraHTTPStreamRequestGeneric::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

AST · строки 578–594

```
580 Если (InHttpStatusCode)
582   Записывает в ReceivedHttpStatusCode значение InHttpStatusCode
584 Если (WasCanceled())
586   Завершает вызов без значения
588 Если (InHttpStatusCode)
591   Объявляет — FString HeaderValue = FString::Printf(TEXT("HTTP/1.1 %d"), InHttpStatusCode);
592   Вызывает OnHeaderReceived(InSourceHttpRequest, FString(), HeaderValue)
```

<a id="sym-450142"></a>

## FElectraHTTPStreamRequestGeneric::OnProcessRequestStream

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 596 · function

```
void FElectraHTTPStreamRequestGeneric::OnProcessRequestStream(void * InDataPtr,int64 & InOutLength)
```

AST · строки 596–633

```
598 Если (InDataPtr == nullptr || InOutLength < 0)
600   Записывает в InOutLength значение 0
601   Завершает вызов без значения
603 Если (WasCanceled())
605   Завершает вызов без значения
607 Объявляет — double Now = FPlatformTime::Seconds();
608 Если (CurrentState < EState::ReadingResponseData)
610   Записывает в CurrentState значение EState::ReadingResponseData
611   Записывает в Response->TimeUntilFirstByte значение Now - Response->StartTime
613   Если (!ParseResponseHeaders())
615     Записывает в InOutLength значение 0
616     Завершает вызов без значения
621 Объявляет — TConstArrayView<const uint8> Data(static_cast<const uint8*>(InDataPtr), (int32)InOutLength);
622 Вызывает Response->AddResponseData(Data)
624 Вызывает NotifyCallback(EElectraHTTPStreamNotificationReason::ReadData, InOutLength)
626 Записывает в Response->TimeOfMostRecentReceive значение Now
628 Объявляет — TSharedPtr<FElectraHTTPStreamGeneric, ESPMode::ThreadSafe> PinnedOwner = Owner.Pin();
629 Если (PinnedOwner.IsValid())
631   Вызывает PinnedOwner->TriggerWorkSignal()
```

<a id="sym-450143"></a>

## FElectraHTTPStreamGeneric::FElectraHTTPStreamGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 640 · function

```
FElectraHTTPStreamGeneric::FElectraHTTPStreamGeneric()
```

AST · строки 640–642

```
641 Пустое тело функции.
```

<a id="sym-450144"></a>

## FElectraHTTPStreamGeneric::~FElectraHTTPStreamGeneric

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 644 · function

```
FElectraHTTPStreamGeneric::~FElectraHTTPStreamGeneric()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает Close()
```

<a id="sym-450145"></a>

## FElectraHTTPStreamGeneric::Initialize

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 649 · function

```
bool FElectraHTTPStreamGeneric::Initialize(const Electra::FParamDict & InOptions)
```

AST · строки 649–660

```
651 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
653 Записывает в Thread значение FRunnableThread::Create(this, TEXT("ElectraHTTPStream"), 128 * 1024, TPri_Normal)
654 Если (!Thread)
656   Вызывает UE_LOGF(LogElectraHTTPStream, Error, "Failed to create the ElectraHTTPStream worker thread")
657   Возвращает false
659 Возвращает true
```

<a id="sym-450146"></a>

## FElectraHTTPStreamGeneric::Close

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 662 · function

```
void FElectraHTTPStreamGeneric::Close()
```

AST · строки 662–671

```
664 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
665 Если (Thread)
667   Вызывает Thread->Kill(true)
668   Операция — delete Thread
669   Записывает в Thread значение nullptr
```

<a id="sym-450147"></a>

## FElectraHTTPStreamGeneric::CreateRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 674 · function

```
IElectraHTTPStreamRequestPtr FElectraHTTPStreamGeneric::CreateRequest()
```

AST · строки 674–678

```
676 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
677 Возвращает MakeShared<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe>(AsShared())
```

<a id="sym-450148"></a>

## FElectraHTTPStreamGeneric::AddRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 680 · function

```
void FElectraHTTPStreamGeneric::AddRequest(IElectraHTTPStreamRequestPtr InRequest)
```

AST · строки 680–697

```
682 Если (InRequest.IsValid())
684   Если (Thread)
686     Объявляет — FScopeLock lock(&RequestLock);
687     Вызывает NewRequests.Emplace(StaticCastSharedPtr<FElectraHTTPStreamRequestGeneric>(InRequest))
688     Вызывает TriggerWorkSignal()
690   Иначе
692     Объявляет — TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe> Req = StaticCastSharedPtr<FElectraHTTPStreamRequestGeneric>(InRequest);
693     Вызывает Req->Terminate()
694     Вызывает Req->NotifyCallback(EElectraHTTPStreamNotificationReason::Completed, 1)
```

<a id="sym-450149"></a>

## FElectraHTTPStreamGeneric::Stop

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 699 · function

```
void FElectraHTTPStreamGeneric::Stop()
```

Передаёт управление ExitRequest.Set с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает ExitRequest.Set(1)
```

<a id="sym-450150"></a>

## FElectraHTTPStreamGeneric::Run

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 704 · function

```
uint32 FElectraHTTPStreamGeneric::Run()
```

AST · строки 704–748

```
706 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
708 Цикл с условием — while(!ExitRequest.GetValue())
710   Вызывает HaveWorkSignal.WaitTimeoutAndReset(20)
713   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraHTTPThread_Process)
714   Вызывает SetupNewRequests()
715   Вызывает UpdateActiveRequests()
716   Вызывает HandleCompletedRequests()
721   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraHTTPThread_CustomHandler)
722   Объявляет — FScopeLock lock(&CallbackLock);
723   Вызывает ThreadHandlerCallback.ExecuteIfBound()
728 Вызывает RequestLock.Lock()
729 Цикл с условием — while(NewRequests.Num())
731   Объявляет — TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe> Req = NewRequests.Pop();
732   Вызывает Req->Terminate()
733   Вызывает CompletedRequests.Emplace(MoveTemp(Req))
735 Цикл с условием — while(ActiveRequests.Num())
737   Объявляет — TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe> Req = ActiveRequests.Pop();
738   Вызывает Req->Terminate()
739   Вызывает CanceledRequests.Emplace(MoveTemp(Req))
741 Вызывает RequestLock.Unlock()
742 Цикл с условием — while(CompletedRequests.Num() || CanceledRequests.Num())
744   Вызывает HandleCompletedRequests()
745   Вызывает FPlatformProcess::Sleep(0.1f)
747 Возвращает 0
```

<a id="sym-450151"></a>

## FElectraHTTPStreamGeneric::SetupNewRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 750 · function

```
void FElectraHTTPStreamGeneric::SetupNewRequests()
```

AST · строки 750–772

```
752 Вызывает RequestLock.Lock()
753 Объявляет — TArray<TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe>> NewReqs;
754 Вызывает Swap(NewReqs, NewRequests)
755 Вызывает RequestLock.Unlock()
756 Перебор — for(auto &Request : NewReqs)
758   Если (Request->Setup())
760     Вызывает ActiveRequests.Emplace(Request)
761     Если (Request->WasCanceled() || !Request->Execute())
763       Вызывает ActiveRequests.Remove(Request)
764       Вызывает CompletedRequests.Emplace(Request)
767   Иначе
769     Вызывает CompletedRequests.Emplace(Request)
```

<a id="sym-450152"></a>

## FElectraHTTPStreamGeneric::UpdateActiveRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 774 · function

```
void FElectraHTTPStreamGeneric::UpdateActiveRequests()
```

AST · строки 774–808

```
776 Цикл — for(int32 i=0; i<ActiveRequests.Num(); ++i)
778   Объявляет — TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe> Request = ActiveRequests[i];
779   Объявляет — bool bRemoveRequest = false;
780   Объявляет — bool bErrored = false;
784   Если (Request->HasCompleted())
786     Записывает в bRemoveRequest значение true
789   Иначе
789     Если (Request->HasFailed())
791       Записывает в bErrored значение true
792       Записывает в bRemoveRequest значение true
794     Иначе
794       Если (Request->WasCanceled())
796         Вызывает Request->CancelRunning()
797         Вызывает ActiveRequests.RemoveAt(i)
798         Операция — --i
799         Вызывает CanceledRequests.Emplace(MoveTemp(Request))
801   Если (bRemoveRequest)
803     Вызывает ActiveRequests.RemoveAt(i)
804     Операция — --i
805     Вызывает CompletedRequests.Emplace(MoveTemp(Request))
```

<a id="sym-450153"></a>

## FElectraHTTPStreamGeneric::HandleCompletedRequests

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 810 · function

```
void FElectraHTTPStreamGeneric::HandleCompletedRequests()
```

AST · строки 810–839

```
812 Цикл — for(int32 i=0; i<CanceledRequests.Num(); ++i)
814   Объявляет — TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe> Request = CanceledRequests[i];
815   Если (Request->HasCompleted())
817     Вызывает CanceledRequests.RemoveAt(i)
818     Операция — --i
819     Вызывает CompletedRequests.Emplace(MoveTemp(Request))
823 Если (CompletedRequests.Num())
825   Объявляет — TArray<TSharedPtr<FElectraHTTPStreamRequestGeneric, ESPMode::ThreadSafe>> TempRequests;
826   Вызывает Swap(CompletedRequests, TempRequests)
827   Перебор — for(auto &Finished : TempRequests)
829     Вызывает Finished->SetFinished()
830     Вызывает Finished->Close()
832     Объявляет — int64 Param = Finished->HasFailed() ? 1 : 0;
833     Если (!Finished->WasCanceled())
835       Вызывает Finished->NotifyCallback(EElectraHTTPStreamNotificationReason::Completed, Param)
```

<a id="sym-450154"></a>

## FPlatformElectraHTTPStreamGeneric::Startup

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 846 · function

```
void FPlatformElectraHTTPStreamGeneric::Startup()
```

AST · строки 846–848

```
847 Пустое тело функции.
```

<a id="sym-450155"></a>

## FPlatformElectraHTTPStreamGeneric::Shutdown

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 850 · function

```
void FPlatformElectraHTTPStreamGeneric::Shutdown()
```

AST · строки 850–852

```
851 Пустое тело функции.
```

<a id="sym-450156"></a>

## FPlatformElectraHTTPStreamGeneric::Create

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.cpp, строка 854 · function

```
TSharedPtr<IElectraHTTPStream,ESPMode::ThreadSafe> FPlatformElectraHTTPStreamGeneric::Create(const Electra::FParamDict & InOptions)
```

AST · строки 854–865

```
856 Объявляет — TSharedPtr<FElectraHTTPStreamGeneric, ESPMode::ThreadSafe> New = MakeShareable(new FElectraHTTPStreamGeneric);
857 Если (New.IsValid())
859   Если (!New->Initialize(InOptions))
861     Вызывает New.Reset()
864 Возвращает New
```

<a id="sym-450157"></a>

## FPlatformElectraHTTPStreamGeneric::Startup

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.h, строка 16 · prototype

```
UE_API void FPlatformElectraHTTPStreamGeneric::Startup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450154)

<a id="sym-450158"></a>

## FPlatformElectraHTTPStreamGeneric::Shutdown

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.h, строка 17 · prototype

```
UE_API void FPlatformElectraHTTPStreamGeneric::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450155)

<a id="sym-450159"></a>

## FPlatformElectraHTTPStreamGeneric::Create

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Generic/GenericElectraHTTPStream.h, строка 18 · prototype

```
UE_API TSharedPtr<IElectraHTTPStream,ESPMode::ThreadSafe> FPlatformElectraHTTPStreamGeneric::Create(const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450156)

<a id="sym-450160"></a>

## ElectraHTTPStream::EscapeString

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/DefaultHttpUserAgent.cpp, строка 12 · function

```
FString ElectraHTTPStream::EscapeString(const FString & UnescapedString)
```

AST · строки 12–25

```
14 Если (UnescapedString.Contains(" ") || UnescapedString.Contains("/"))
16   Объявляет — FString EscapedString = UnescapedString;
17   Вызывает EscapedString.ReplaceInline(TEXT(" "), TEXT(""))
18   Вызывает EscapedString.ReplaceInline(TEXT("/"), TEXT("+"))
19   Возвращает EscapedString
21 Иначе
23   Возвращает UnescapedString
```

<a id="sym-450161"></a>

## ElectraHTTPStream::GetDefaultUserAgent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/DefaultHttpUserAgent.cpp, строка 29 · function

```
FString ElectraHTTPStream::GetDefaultUserAgent()
```

AST · строки 29–38

```
32 Объявляет — static FString CachedUserAgent = FString::Printf(TEXT("%s/%s %s/%s"), *EscapeString(FApp::GetProjectName()), *EscapeString(FApp::GetBuildVersion()), *EscapeString(FString(FPlatformProperties::IniPlatformName())), *EscapeString(FPlatformMisc::GetOSVersion()));
37 Возвращает CachedUserAgent
```

<a id="sym-450162"></a>

## ElectraHTTPStream::GetDefaultUserAgent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/DefaultHttpUserAgent.h, строка 10 · prototype

```
FString ElectraHTTPStream::GetDefaultUserAgent()
```

[Разбор связанной реализации](symbols-0451.md#sym-450161)

<a id="sym-450163"></a>

## FTimeWaitableSignal::FTimeWaitableSignal

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 14 · function

```
FTimeWaitableSignal::FTimeWaitableSignal()
```

AST · строки 14–15

```
14 Инициализирует — : Event(FPlatformProcess::GetSynchEventFromPool(true))
15 Пустое тело функции.
```

<a id="sym-450164"></a>

## FTimeWaitableSignal::~FTimeWaitableSignal

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 17 · function

```
FTimeWaitableSignal::~FTimeWaitableSignal()
```

AST · строки 17–21

```
19 Вызывает Event->Trigger()
20 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-450165"></a>

## FTimeWaitableSignal::Wait

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 23 · function

```
void FTimeWaitableSignal::Wait()
```

Передаёт управление Event->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Event->Wait()
```

<a id="sym-450166"></a>

## FTimeWaitableSignal::WaitAndReset

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 28 · function

```
void FTimeWaitableSignal::WaitAndReset()
```

AST · строки 28–32

```
30 Вызывает Wait()
31 Вызывает Reset()
```

<a id="sym-450167"></a>

## FTimeWaitableSignal::Signal

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 34 · function

```
void FTimeWaitableSignal::Signal()
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Event->Trigger()
```

<a id="sym-450168"></a>

## FTimeWaitableSignal::Reset

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 39 · function

```
void FTimeWaitableSignal::Reset()
```

Передаёт управление Event->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Event->Reset()
```

<a id="sym-450169"></a>

## FTimeWaitableSignal::IsSignaled

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 44 · function

```
bool FTimeWaitableSignal::IsSignaled()
```

Возвращает результат Event->Wait с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Event->Wait(0)
```

<a id="sym-450170"></a>

## FTimeWaitableSignal::WaitTimeout

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 49 · function

```
bool FTimeWaitableSignal::WaitTimeout(int32 MilliSeconds)
```

AST · строки 49–52

```
51 Возвращает Event->Wait(FTimespan::FromMilliseconds(MilliSeconds))
```

<a id="sym-450171"></a>

## FTimeWaitableSignal::WaitTimeoutAndReset

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Private/Utilities/TimeWaitableSignal.h, строка 54 · function

```
bool FTimeWaitableSignal::WaitTimeoutAndReset(int32 MilliSeconds)
```

AST · строки 54–70

```
56 Если (MilliSeconds <= 0)
58   Вызывает WaitAndReset()
59   Возвращает true
61 Иначе
63   Объявляет — bool bGot = Event->Wait(FTimespan::FromMilliseconds(MilliSeconds));
64   Если (bGot)
66     Вызывает Event->Reset()
68   Возвращает bGot
```

<a id="sym-450172"></a>

## IElectraHTTPStreamBuffer::IElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 19 · prototype

```
IElectraHTTPStreamBuffer::IElectraHTTPStreamBuffer()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450173"></a>

## IElectraHTTPStreamBuffer::IElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 20 · prototype

```
IElectraHTTPStreamBuffer::IElectraHTTPStreamBuffer(const IElectraHTTPStreamBuffer &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-450174"></a>

## IElectraHTTPStreamBuffer::operator =

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 21 · prototype

```
IElectraHTTPStreamBuffer & IElectraHTTPStreamBuffer::operator =(const IElectraHTTPStreamBuffer &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-450175"></a>

## IElectraHTTPStreamBuffer::~IElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 22 · prototype

```
IElectraHTTPStreamBuffer::~IElectraHTTPStreamBuffer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450176"></a>

## IElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 24 · prototype

```
void IElectraHTTPStreamBuffer::AddData(const TArray<uint8> & InNewData)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450177"></a>

## IElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 25 · prototype

```
void IElectraHTTPStreamBuffer::AddData(TArray<uint8> && InNewData)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450178"></a>

## IElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 26 · prototype

```
void IElectraHTTPStreamBuffer::AddData(const TConstArrayView<const uint8> & InNewData)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450179"></a>

## IElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 27 · prototype

```
void IElectraHTTPStreamBuffer::AddData(const IElectraHTTPStreamBuffer & Other,int64 Offset,int64 NumBytes)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450180"></a>

## IElectraHTTPStreamBuffer::GetNumTotalBytesAdded

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 29 · prototype

```
int64 IElectraHTTPStreamBuffer::GetNumTotalBytesAdded() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450181"></a>

## IElectraHTTPStreamBuffer::GetNumTotalBytesHandedOut

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 30 · prototype

```
int64 IElectraHTTPStreamBuffer::GetNumTotalBytesHandedOut() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450182"></a>

## IElectraHTTPStreamBuffer::GetNumBytesAvailableForRead

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 31 · prototype

```
int64 IElectraHTTPStreamBuffer::GetNumBytesAvailableForRead() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450183"></a>

## IElectraHTTPStreamBuffer::LockBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 33 · prototype

```
void IElectraHTTPStreamBuffer::LockBuffer(const uint8 * & OutNextReadAddress,int64 & OutNumBytesAvailable)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450184"></a>

## IElectraHTTPStreamBuffer::UnlockBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 34 · prototype

```
void IElectraHTTPStreamBuffer::UnlockBuffer(int64 NumBytesConsumed)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450185"></a>

## IElectraHTTPStreamBuffer::RewindToBeginning

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 35 · prototype

```
bool IElectraHTTPStreamBuffer::RewindToBeginning()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450186"></a>

## IElectraHTTPStreamBuffer::GetEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 37 · prototype

```
bool IElectraHTTPStreamBuffer::GetEOS() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450187"></a>

## IElectraHTTPStreamBuffer::SetEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 38 · prototype

```
void IElectraHTTPStreamBuffer::SetEOS()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450188"></a>

## IElectraHTTPStreamBuffer::ClearEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 39 · prototype

```
void IElectraHTTPStreamBuffer::ClearEOS()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450189"></a>

## IElectraHTTPStreamBuffer::HasAllDataBeenConsumed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 41 · prototype

```
bool IElectraHTTPStreamBuffer::HasAllDataBeenConsumed() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450190"></a>

## IElectraHTTPStreamBuffer::IsCachable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 43 · prototype

```
bool IElectraHTTPStreamBuffer::IsCachable() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450191"></a>

## IElectraHTTPStreamBuffer::SetIsCachable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 44 · prototype

```
void IElectraHTTPStreamBuffer::SetIsCachable(bool bInIsCachable)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450192"></a>

## IElectraHTTPStreamBuffer::SetLengthFromResponseHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 46 · prototype

```
void IElectraHTTPStreamBuffer::SetLengthFromResponseHeader(int64 InLengthFromResponseHeader)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450193"></a>

## IElectraHTTPStreamBuffer::GetLengthFromResponseHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 47 · prototype

```
int64 IElectraHTTPStreamBuffer::GetLengthFromResponseHeader() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450194"></a>

## IElectraHTTPStreamBuffer::GetBaseBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 49 · prototype

```
void IElectraHTTPStreamBuffer::GetBaseBuffer(const uint8 * & OutBaseAddress,int64 & OutBytesInBuffer)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450195"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 62 · prototype

```
DECLARE_DELEGATE_ThreeParams(FElectraHTTPStreamNotificationDelegate,IElectraHTTPStreamRequestPtr,EElectraHTTPStreamNotificationReason,int64)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FElectraHTTPStreamNotificationDelegate,IElectraHTTPStreamRequestPtr,EElectraHTTPStreamNotificationReason,int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-450196"></a>

## IElectraHTTPStreamResponse::~IElectraHTTPStreamResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 74 · prototype

```
IElectraHTTPStreamResponse::~IElectraHTTPStreamResponse()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450197"></a>

## IElectraHTTPStreamResponse::GetStatus

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 106 · prototype

```
EStatus IElectraHTTPStreamResponse::GetStatus()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450198"></a>

## IElectraHTTPStreamResponse::GetState

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 107 · prototype

```
EState IElectraHTTPStreamResponse::GetState()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450199"></a>

## IElectraHTTPStreamResponse::GetErrorMessage

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 109 · prototype

```
FString IElectraHTTPStreamResponse::GetErrorMessage()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450200"></a>

## IElectraHTTPStreamResponse::GetHTTPResponseCode

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 111 · prototype

```
int32 IElectraHTTPStreamResponse::GetHTTPResponseCode()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450201"></a>

## IElectraHTTPStreamResponse::GetNumResponseBytesReceived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 113 · prototype

```
int64 IElectraHTTPStreamResponse::GetNumResponseBytesReceived()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450202"></a>

## IElectraHTTPStreamResponse::GetNumRequestBytesSent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 114 · prototype

```
int64 IElectraHTTPStreamResponse::GetNumRequestBytesSent()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450203"></a>

## IElectraHTTPStreamResponse::GetEffectiveURL

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 116 · prototype

```
FString IElectraHTTPStreamResponse::GetEffectiveURL()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450204"></a>

## IElectraHTTPStreamResponse::GetAllHeaders

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 118 · prototype

```
void IElectraHTTPStreamResponse::GetAllHeaders(TArray<FElectraHTTPStreamHeader> & OutHeaders)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450205"></a>

## IElectraHTTPStreamResponse::GetHTTPStatusLine

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 119 · prototype

```
FString IElectraHTTPStreamResponse::GetHTTPStatusLine()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450206"></a>

## IElectraHTTPStreamResponse::GetContentLengthHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 120 · prototype

```
FString IElectraHTTPStreamResponse::GetContentLengthHeader()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450207"></a>

## IElectraHTTPStreamResponse::GetContentRangeHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 121 · prototype

```
FString IElectraHTTPStreamResponse::GetContentRangeHeader()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450208"></a>

## IElectraHTTPStreamResponse::GetAcceptRangesHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 122 · prototype

```
FString IElectraHTTPStreamResponse::GetAcceptRangesHeader()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450209"></a>

## IElectraHTTPStreamResponse::GetTransferEncodingHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 123 · prototype

```
FString IElectraHTTPStreamResponse::GetTransferEncodingHeader()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450210"></a>

## IElectraHTTPStreamResponse::GetContentTypeHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 124 · prototype

```
FString IElectraHTTPStreamResponse::GetContentTypeHeader()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450211"></a>

## IElectraHTTPStreamResponse::GetResponseData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 126 · prototype

```
IElectraHTTPStreamBuffer & IElectraHTTPStreamResponse::GetResponseData()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450212"></a>

## IElectraHTTPStreamResponse::GetTimeElapsed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 128 · prototype

```
double IElectraHTTPStreamResponse::GetTimeElapsed()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450213"></a>

## IElectraHTTPStreamResponse::GetTimeSinceLastDataArrived

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 129 · prototype

```
double IElectraHTTPStreamResponse::GetTimeSinceLastDataArrived()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450214"></a>

## IElectraHTTPStreamResponse::GetTimeUntilNameResolved

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 132 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilNameResolved()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450215"></a>

## IElectraHTTPStreamResponse::GetTimeUntilConnected

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 133 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilConnected()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450216"></a>

## IElectraHTTPStreamResponse::GetTimeUntilRequestSent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 134 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilRequestSent()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450217"></a>

## IElectraHTTPStreamResponse::GetTimeUntilHeadersAvailable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 135 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilHeadersAvailable()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450218"></a>

## IElectraHTTPStreamResponse::GetTimeUntilFirstByte

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 136 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilFirstByte()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450219"></a>

## IElectraHTTPStreamResponse::GetTimeUntilFinished

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 137 · prototype

```
double IElectraHTTPStreamResponse::GetTimeUntilFinished()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450220"></a>

## IElectraHTTPStreamResponse::GetTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 143 · prototype

```
int32 IElectraHTTPStreamResponse::GetTimingTraces(TArray<FTimingTrace> * OutTraces,int32 InNumToRemove)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450221"></a>

## IElectraHTTPStreamResponse::SetEnableTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 144 · prototype

```
void IElectraHTTPStreamResponse::SetEnableTimingTraces()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450222"></a>

## IElectraHTTPStreamRequest::~IElectraHTTPStreamRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 155 · prototype

```
IElectraHTTPStreamRequest::~IElectraHTTPStreamRequest()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450223"></a>

## IElectraHTTPStreamRequest::SetVerb

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 158 · prototype

```
void IElectraHTTPStreamRequest::SetVerb(const FString & Verb)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450224"></a>

## IElectraHTTPStreamRequest::EnableTimingTraces

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 161 · prototype

```
void IElectraHTTPStreamRequest::EnableTimingTraces()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450225"></a>

## IElectraHTTPStreamRequest::POSTDataBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 167 · prototype

```
IElectraHTTPStreamBuffer & IElectraHTTPStreamRequest::POSTDataBuffer()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450226"></a>

## IElectraHTTPStreamRequest::SetUserAgent

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 170 · prototype

```
void IElectraHTTPStreamRequest::SetUserAgent(const FString & UserAgent)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450227"></a>

## IElectraHTTPStreamRequest::SetURL

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 173 · prototype

```
void IElectraHTTPStreamRequest::SetURL(const FString & URL)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450228"></a>

## IElectraHTTPStreamRequest::SetRange

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 176 · prototype

```
void IElectraHTTPStreamRequest::SetRange(const FString & Range)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450229"></a>

## IElectraHTTPStreamRequest::AllowCompression

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 179 · prototype

```
void IElectraHTTPStreamRequest::AllowCompression(bool bAllowCompression)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450230"></a>

## IElectraHTTPStreamRequest::AllowUnsafeRequestsForDebugging

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 182 · prototype

```
void IElectraHTTPStreamRequest::AllowUnsafeRequestsForDebugging()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450231"></a>

## IElectraHTTPStreamRequest::AddHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 190 · prototype

```
void IElectraHTTPStreamRequest::AddHeader(const FString & Header,const FString & Value,bool bAppendIfExists)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450232"></a>

## IElectraHTTPStreamRequest::NotificationDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 198 · prototype

```
FElectraHTTPStreamNotificationDelegate & IElectraHTTPStreamRequest::NotificationDelegate()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450233"></a>

## IElectraHTTPStreamRequest::Cancel

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 201 · prototype

```
void IElectraHTTPStreamRequest::Cancel()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450234"></a>

## IElectraHTTPStreamRequest::GetResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 204 · prototype

```
IElectraHTTPStreamResponsePtr IElectraHTTPStreamRequest::GetResponse()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450235"></a>

## IElectraHTTPStreamRequest::HasFailed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 211 · prototype

```
bool IElectraHTTPStreamRequest::HasFailed()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450236"></a>

## IElectraHTTPStreamRequest::GetErrorMessage

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 214 · prototype

```
FString IElectraHTTPStreamRequest::GetErrorMessage()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450237"></a>

## IElectraHTTPStream::Create

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 225 · prototype

```
TSharedPtr<IElectraHTTPStream,ESPMode::ThreadSafe> IElectraHTTPStream::Create(const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450043)

Комментарий исходника

```
Creates an instance of the HTTP streamer class.
```

<a id="sym-450238"></a>

## IElectraHTTPStream::~IElectraHTTPStream

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 227 · prototype

```
IElectraHTTPStream::~IElectraHTTPStream()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450239"></a>

## IElectraHTTPStream::DECLARE_DELEGATE

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 235 · prototype

```
IElectraHTTPStream::DECLARE_DELEGATE(FElectraHTTPStreamThreadHandlerDelegate)
```

Явное объявление · строки 235–235

```
Объявляет одноадресный делегат. Аргументы объявления — (FElectraHTTPStreamThreadHandlerDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-450240"></a>

## IElectraHTTPStream::AddThreadHandlerDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 236 · prototype

```
void IElectraHTTPStream::AddThreadHandlerDelegate(FElectraHTTPStreamThreadHandlerDelegate InDelegate)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450241"></a>

## IElectraHTTPStream::RemoveThreadHandlerDelegate

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 237 · prototype

```
void IElectraHTTPStream::RemoveThreadHandlerDelegate()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450242"></a>

## IElectraHTTPStream::TriggerWorkSignal

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 243 · prototype

```
void IElectraHTTPStream::TriggerWorkSignal()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450243"></a>

## IElectraHTTPStream::Close

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 249 · prototype

```
void IElectraHTTPStream::Close()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450244"></a>

## IElectraHTTPStream::CreateRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 255 · prototype

```
IElectraHTTPStreamRequestPtr IElectraHTTPStream::CreateRequest()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450245"></a>

## IElectraHTTPStream::AddRequest

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStream.h, строка 269 · prototype

```
void IElectraHTTPStream::AddRequest(IElectraHTTPStreamRequestPtr Request)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450246"></a>

## FElectraHTTPStreamBuffer::FElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 11 · prototype

```
FElectraHTTPStreamBuffer::FElectraHTTPStreamBuffer()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450247"></a>

## FElectraHTTPStreamBuffer::FElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 12 · prototype

```
FElectraHTTPStreamBuffer::FElectraHTTPStreamBuffer(const FElectraHTTPStreamBuffer &)
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-450248"></a>

## FElectraHTTPStreamBuffer::operator =

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 13 · prototype

```
FElectraHTTPStreamBuffer & FElectraHTTPStreamBuffer::operator =(const FElectraHTTPStreamBuffer &)
```

Явное объявление · строки 13–13

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-450249"></a>

## FElectraHTTPStreamBuffer::~FElectraHTTPStreamBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 14 · prototype

```
FElectraHTTPStreamBuffer::~FElectraHTTPStreamBuffer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450250"></a>

## FElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 16 · function

```
void FElectraHTTPStreamBuffer::AddData(const TArray<uint8> & InNewData)
```

AST · строки 16–21

```
18 Объявляет — FScopeLock lock(&Lock);
19 Обновляет NumBytesAdded операцией += с InNewData.Num()
20 Вызывает Buffer.Append(InNewData)
```

<a id="sym-450251"></a>

## FElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 23 · function

```
void FElectraHTTPStreamBuffer::AddData(TArray<uint8> && InNewData)
```

AST · строки 23–28

```
25 Объявляет — FScopeLock lock(&Lock);
26 Обновляет NumBytesAdded операцией += с InNewData.Num()
27 Вызывает Buffer.Append(MoveTemp(InNewData))
```

<a id="sym-450252"></a>

## FElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 30 · function

```
void FElectraHTTPStreamBuffer::AddData(const TConstArrayView<const uint8> & InNewData)
```

AST · строки 30–35

```
32 Объявляет — FScopeLock lock(&Lock);
33 Обновляет NumBytesAdded операцией += с InNewData.Num()
34 Вызывает Buffer.Append(InNewData.GetData(), InNewData.Num())
```

<a id="sym-450253"></a>

## FElectraHTTPStreamBuffer::AddData

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 37 · function

```
void FElectraHTTPStreamBuffer::AddData(const IElectraHTTPStreamBuffer & InOther,int64 Offset,int64 NumBytes)
```

AST · строки 37–50

```
39 Объявляет — const FElectraHTTPStreamBuffer& Other = static_cast<const FElectraHTTPStreamBuffer&>(InOther);
40 Объявляет — FScopeLock lockOther(&Other.Lock);
41 Вызывает check(Other.IsCachable())
42 Вызывает check(Offset < Other.GetNumTotalBytesAdded())
43 Вызывает check(Offset+NumBytes <= Other.GetNumTotalBytesAdded())
44 Если (Other.IsCachable() && Offset < Other.GetNumTotalBytesAdded() && Offset+NumBytes <= Other.GetNumTotalBytesAdded())
46   Объявляет — FScopeLock lock(&Lock);
47   Вызывает Buffer.Append(Other.Buffer.GetData() + Offset, NumBytes)
48   Обновляет NumBytesAdded операцией += с NumBytes
```

<a id="sym-450254"></a>

## FElectraHTTPStreamBuffer::GetNumTotalBytesAdded

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 52 · function

```
int64 FElectraHTTPStreamBuffer::GetNumTotalBytesAdded() const
```

AST · строки 52–55

```
54 Возвращает NumBytesAdded
```

<a id="sym-450255"></a>

## FElectraHTTPStreamBuffer::GetNumTotalBytesHandedOut

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 57 · function

```
int64 FElectraHTTPStreamBuffer::GetNumTotalBytesHandedOut() const
```

AST · строки 57–60

```
59 Возвращает NumBytesHandedOut
```

<a id="sym-450256"></a>

## FElectraHTTPStreamBuffer::GetNumBytesAvailableForRead

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 62 · function

```
int64 FElectraHTTPStreamBuffer::GetNumBytesAvailableForRead() const
```

AST · строки 62–67

```
64 Объявляет — FScopeLock lock(&Lock);
65 Объявляет — int64 NumInBuffer = Buffer.Num();
66 Возвращает NumInBuffer - NextReadPosInBuffer
```

<a id="sym-450257"></a>

## FElectraHTTPStreamBuffer::LockBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 69 · function

```
void FElectraHTTPStreamBuffer::LockBuffer(const uint8 * & OutNextReadAddress,int64 & OutNumBytesAvailable)
```

AST · строки 69–78

```
71 Вызывает Lock.Lock()
74 Вызывает check(!bIsBufferLocked)
75 Записывает в bIsBufferLocked значение true
76 Записывает в OutNextReadAddress значение Buffer.GetData() + NextReadPosInBuffer
77 Записывает в OutNumBytesAvailable значение Buffer.Num() - NextReadPosInBuffer
```

<a id="sym-450258"></a>

## FElectraHTTPStreamBuffer::UnlockBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 79 · function

```
void FElectraHTTPStreamBuffer::UnlockBuffer(int64 NumBytesConsumed)
```

AST · строки 79–99

```
81 Вызывает check(NumBytesConsumed >= 0 && NumBytesConsumed <= Buffer.Num() - NextReadPosInBuffer)
82 Если (NumBytesConsumed > 0)
84   Если (NumBytesConsumed > Buffer.Num() - NextReadPosInBuffer)
86     Записывает в NumBytesConsumed значение Buffer.Num() - NextReadPosInBuffer
88   Обновляет NextReadPosInBuffer операцией += с NumBytesConsumed
95   Обновляет NumBytesHandedOut операцией += с NumBytesConsumed
97 Записывает в bIsBufferLocked значение false
98 Вызывает Lock.Unlock()
```

<a id="sym-450259"></a>

## FElectraHTTPStreamBuffer::RewindToBeginning

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 101 · function

```
bool FElectraHTTPStreamBuffer::RewindToBeginning()
```

AST · строки 101–110

```
103 Если (bIsCachable)
105   Записывает в NextReadPosInBuffer значение 0
106   Записывает в NumBytesHandedOut значение 0
107   Возвращает true
109 Возвращает false
```

<a id="sym-450260"></a>

## FElectraHTTPStreamBuffer::GetEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 112 · function

```
bool FElectraHTTPStreamBuffer::GetEOS() const
```

AST · строки 112–113

```
113 Возвращает bEOSReceived
```

<a id="sym-450261"></a>

## FElectraHTTPStreamBuffer::SetEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 114 · function

```
void FElectraHTTPStreamBuffer::SetEOS()
```

Выполняет присваивание bEOSReceived из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–115

```
115 Записывает в bEOSReceived значение true
```

<a id="sym-450262"></a>

## FElectraHTTPStreamBuffer::ClearEOS

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 116 · function

```
void FElectraHTTPStreamBuffer::ClearEOS()
```

Выполняет присваивание bEOSReceived из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–117

```
117 Записывает в bEOSReceived значение false
```

<a id="sym-450263"></a>

## FElectraHTTPStreamBuffer::HasAllDataBeenConsumed

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 119 · function

```
bool FElectraHTTPStreamBuffer::HasAllDataBeenConsumed() const
```

AST · строки 119–120

```
120 Возвращает GetEOS() && GetNumBytesAvailableForRead() == 0
```

<a id="sym-450264"></a>

## FElectraHTTPStreamBuffer::IsCachable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 122 · function

```
bool FElectraHTTPStreamBuffer::IsCachable() const
```

AST · строки 122–123

```
123 Возвращает bIsCachable
```

<a id="sym-450265"></a>

## FElectraHTTPStreamBuffer::SetIsCachable

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 124 · function

```
void FElectraHTTPStreamBuffer::SetIsCachable(bool bInIsCachable)
```

Выполняет присваивание bIsCachable из bInIsCachable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–125

```
125 Записывает в bIsCachable значение bInIsCachable
```

<a id="sym-450266"></a>

## FElectraHTTPStreamBuffer::SetLengthFromResponseHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 127 · function

```
void FElectraHTTPStreamBuffer::SetLengthFromResponseHeader(int64 InLengthFromResponseHeader)
```

AST · строки 127–132

```
129 Объявляет — FScopeLock lock(&Lock);
130 Записывает в LengthFromResponseHeader значение InLengthFromResponseHeader
131 Вызывает Buffer.Reserve(LengthFromResponseHeader)
```

<a id="sym-450267"></a>

## FElectraHTTPStreamBuffer::GetLengthFromResponseHeader

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 133 · function

```
int64 FElectraHTTPStreamBuffer::GetLengthFromResponseHeader() const
```

AST · строки 133–134

```
134 Возвращает LengthFromResponseHeader
```

<a id="sym-450268"></a>

## FElectraHTTPStreamBuffer::GetBaseBuffer

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/ElectraHTTPStreamBuffer.h, строка 137 · function

```
void FElectraHTTPStreamBuffer::GetBaseBuffer(const uint8 * & OutBaseAddress,int64 & OutBytesInBuffer)
```

AST · строки 137–142

```
139 Объявляет — FScopeLock lock(&Lock);
140 Записывает в OutBaseAddress значение Buffer.GetData()
141 Записывает в OutBytesInBuffer значение Buffer.Num()
```

<a id="sym-450269"></a>

## IElectraHTTPStreamModule::~IElectraHTTPStreamModule

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/IElectraHTTPStreamModule.h, строка 14 · prototype

```
IElectraHTTPStreamModule::~IElectraHTTPStreamModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450270"></a>

## ElectraHTTPStream::FHttpRange::Reset

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 12 · function

```
void ElectraHTTPStream::FHttpRange::Reset()
```

AST · строки 12–17

```
14 Записывает в Start значение -1
15 Записывает в EndIncluding значение -1
16 Записывает в DocumentSize значение -1
```

<a id="sym-450271"></a>

## ElectraHTTPStream::FHttpRange::IsSet

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 18 · function

```
bool ElectraHTTPStream::FHttpRange::IsSet() const
```

AST · строки 18–21

```
20 Возвращает Start != -1 || EndIncluding != -1
```

<a id="sym-450272"></a>

## ElectraHTTPStream::FHttpRange::Equals

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 22 · function

```
bool ElectraHTTPStream::FHttpRange::Equals(const FHttpRange & Other)
```

AST · строки 22–25

```
24 Возвращает Start == Other.Start && EndIncluding == Other.EndIncluding
```

<a id="sym-450273"></a>

## ElectraHTTPStream::FHttpRange::IsEverything

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 27 · function

```
bool ElectraHTTPStream::FHttpRange::IsEverything() const
```

AST · строки 27–30

```
29 Возвращает Start <= 0 && EndIncluding < 0
```

<a id="sym-450274"></a>

## ElectraHTTPStream::FHttpRange::GetString

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 31 · function

```
FString ElectraHTTPStream::FHttpRange::GetString(bool bWithUnitPrefix=false) const
```

AST · строки 31–53

```
33 Объявляет — FString Hdr = bWithUnitPrefix ? TEXT("bytes=") : TEXT("");
34 Объявляет — FString s, e, d(TEXT("-"));
35 Если (Start >= 0)
38   Если (EndIncluding >= Start)
40     Вызывает Hdr.Append(FString::Printf(TEXT("%lld-%lld"), (long long int)Start, (long long int)EndIncluding))
41     Возвращает Hdr
44   Иначе
46     Вызывает Hdr.Append(FString::Printf(TEXT("%lld-"), (long long int)Start))
47     Возвращает Hdr
51 Вызывает Hdr.Append(TEXT("0-"))
52 Возвращает Hdr
```

<a id="sym-450275"></a>

## ElectraHTTPStream::FHttpRange::GetNumberOfBytes

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 55 · function

```
int64 ElectraHTTPStream::FHttpRange::GetNumberOfBytes() const
```

AST · строки 55–62

```
57 Если (Start >= 0 && EndIncluding >= 0)
59   Возвращает EndIncluding - Start + 1
61 Возвращает -1
```

<a id="sym-450276"></a>

## ElectraHTTPStream::FHttpRange::GetStart

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 63 · function

```
int64 ElectraHTTPStream::FHttpRange::GetStart() const
```

AST · строки 63–66

```
65 Возвращает Start
```

<a id="sym-450277"></a>

## ElectraHTTPStream::FHttpRange::GetEndIncluding

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 67 · function

```
int64 ElectraHTTPStream::FHttpRange::GetEndIncluding() const
```

AST · строки 67–70

```
69 Возвращает EndIncluding
```

<a id="sym-450278"></a>

## ElectraHTTPStream::FHttpRange::IsOpenEnded

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 71 · function

```
bool ElectraHTTPStream::FHttpRange::IsOpenEnded() const
```

AST · строки 71–74

```
73 Возвращает GetEndIncluding() < 0
```

<a id="sym-450279"></a>

## ElectraHTTPStream::FHttpRange::Set

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 75 · function

```
void ElectraHTTPStream::FHttpRange::Set(const FString & InString)
```

AST · строки 75–99

```
77 Объявляет — int32 DashPos = INDEX_NONE;
78 Если (InString.FindChar(TCHAR('-'), DashPos))
81   Если (DashPos == 0)
83     Записывает в Start значение 0
84     Вызывает LexFromString(EndIncluding, *InString + 1)
87   Иначе
87     Если (DashPos == InString.Len()-1)
89       Вызывает LexFromString(Start, *InString.Mid(0, DashPos))
90       Записывает в EndIncluding значение -1
93     Иначе
95       Вызывает LexFromString(Start, *InString.Mid(0, DashPos))
96       Вызывает LexFromString(EndIncluding, *InString + DashPos + 1)
```

<a id="sym-450280"></a>

## ElectraHTTPStream::FHttpRange::SetStart

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 100 · function

```
void ElectraHTTPStream::FHttpRange::SetStart(int64 InStart)
```

Выполняет присваивание Start из InStart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в Start значение InStart
```

<a id="sym-450281"></a>

## ElectraHTTPStream::FHttpRange::SetEndIncluding

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 104 · function

```
void ElectraHTTPStream::FHttpRange::SetEndIncluding(int64 InEndIncluding)
```

Выполняет присваивание EndIncluding из InEndIncluding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в EndIncluding значение InEndIncluding
```

<a id="sym-450282"></a>

## ElectraHTTPStream::FHttpRange::GetDocumentSize

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 108 · function

```
int64 ElectraHTTPStream::FHttpRange::GetDocumentSize() const
```

AST · строки 108–111

```
110 Возвращает DocumentSize
```

<a id="sym-450283"></a>

## ElectraHTTPStream::FHttpRange::ParseFromContentRangeResponse

Plugins/Media/ElectraUtil/Source/ElectraHTTPStream/Public/Utilities/HttpRangeHeader.h, строка 112 · function

```
bool ElectraHTTPStream::FHttpRange::ParseFromContentRangeResponse(const FString & ContentRangeHeader)
```

AST · строки 112–164

```
119 Записывает в Start значение -1
120 Записывает в EndIncluding значение -1
121 Записывает в DocumentSize значение -1
122 Объявляет — FString rh = ContentRangeHeader;
124 Вызывает rh.RemoveFromStart(TEXT("Content-Range: "), ESearchCase::CaseSensitive)
126 Объявляет — TArray<FString> Parts;
127 Объявляет — const TCHAR* const Delims[3] = {TEXT(" "),TEXT("-"),TEXT("/")};
128 Объявляет — int32 NumParts = rh.ParseIntoArray(Parts, Delims, 3);
129 Если (NumParts)
131   Если (Parts[0] == TEXT("bytes"))
133     Вызывает Parts.RemoveAt(0)
136   Если (Parts.Num() == 3)
138     Если (Parts[0].IsNumeric())
140       Вызывает LexFromString(Start, *Parts[0])
141       Если (Parts[1].IsNumeric())
143         Вызывает LexFromString(EndIncluding, *Parts[1])
144         Если (Parts[2].IsNumeric())
146           Вызывает LexFromString(DocumentSize, *Parts[2])
147           Возвращает true
149         Иначе
149           Если (Parts[2] == TEXT("*"))
151             Записывает в DocumentSize значение -1
152             Возвращает true
158   Иначе
158     Если (Parts.Num() == 2)
160       Возвращает false
163 Возвращает false
```

<a id="sym-450284"></a>

## __anon0bd0f2540111::CleanupImageResourcesJNI

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 71 · function

```
void __anon0bd0f2540111::CleanupImageResourcesJNI(jobject Resources,jmethodID ReleaseFN)
```

AST · строки 71–78

```
73 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandReleaseDecoderResources_Execute)
75 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
76 Вызывает JEnv->CallVoidMethod(Resources, ReleaseFN)
77 Вызывает JEnv->DeleteGlobalRef(Resources)
```

<a id="sym-450285"></a>

## UE::Jni::FElectraTextureSample::nativeSignalSurfaceReadEvent

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 90 · prototype

```
void JNICALL UE::Jni::FElectraTextureSample::nativeSignalSurfaceReadEvent(JNIEnv * env,jobject thiz,jlong InParentHandle)
```

[Разбор связанной реализации](symbols-0451.md#sym-450309)

<a id="sym-450286"></a>

## FElectraTextureSampleSupport::FElectraTextureSampleSupport

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 111 · prototype

```
FElectraTextureSampleSupport::FElectraTextureSampleSupport()
```

[Разбор связанной реализации](symbols-0451.md#sym-450299)

<a id="sym-450287"></a>

## FElectraTextureSampleSupport::~FElectraTextureSampleSupport

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 112 · prototype

```
FElectraTextureSampleSupport::~FElectraTextureSampleSupport()
```

[Разбор связанной реализации](symbols-0451.md#sym-450302)

<a id="sym-450288"></a>

## FElectraTextureSampleSupport::GetFrameData

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 114 · prototype

```
int32 FElectraTextureSampleSupport::GetFrameData(FElectraTextureSample * InTargetSample)
```

[Разбор связанной реализации](symbols-0451.md#sym-450305)

<a id="sym-450289"></a>

## FElectraTextureSampleSupport::GetCodecSurface

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 115 · prototype

```
jobject FElectraTextureSampleSupport::GetCodecSurface()
```

[Разбор связанной реализации](symbols-0451.md#sym-450306)

<a id="sym-450290"></a>

## FElectraTextureSampleSupport::GetImageResources_ReleaseFN

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 117 · function

```
jmethodID FElectraTextureSampleSupport::GetImageResources_ReleaseFN() const
```

AST · строки 117–120

```
119 Возвращает FImageResources_ReleaseFN
```

<a id="sym-450291"></a>

## FElectraTextureSampleSupport::SignalImageReaderSurfaceRead

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 122 · function

```
void FElectraTextureSampleSupport::SignalImageReaderSurfaceRead()
```

AST · строки 122–128

```
124 Если (CodecSurfaceReadEvent)
126   Вызывает CodecSurfaceReadEvent->Trigger()
```

<a id="sym-450292"></a>

## FElectraTextureSampleSupport::ImageResources_GetHardwareBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 130 · prototype

```
jobject FElectraTextureSampleSupport::ImageResources_GetHardwareBuffer(jobject ImageResources)
```

[Разбор связанной реализации](symbols-0451.md#sym-450307)

<a id="sym-450293"></a>

## FElectraTextureSampleSupport::ImageResources_GetScaleOffset

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 131 · prototype

```
void FElectraTextureSampleSupport::ImageResources_GetScaleOffset(jobject ImageResources,FVector2f & OutScale,FVector2f & OutOffset)
```

[Разбор связанной реализации](symbols-0451.md#sym-450308)

<a id="sym-450294"></a>

## FElectraTextureSampleSupport::UseGpuOutputPath

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 133 · function

```
bool FElectraTextureSampleSupport::UseGpuOutputPath() const
```

AST · строки 133–136

```
135 Возвращает bUseGpuOutputPath
```

<a id="sym-450295"></a>

## FElectraTextureSampleSupport::GetClassName

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 176 · function

```
FName FElectraTextureSampleSupport::GetClassName()
```

Возвращает результат FName с аргументами "com/epicgames/unreal/ElectraTextureSample". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FName("com/epicgames/unreal/ElectraTextureSample")
```

<a id="sym-450296"></a>

## FElectraTextureSampleSupport::FindField

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 181 · function

```
jfieldID FElectraTextureSampleSupport::FindField(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InFieldName,const ANSICHAR * InFieldType,bool bIsOptional)
```

AST · строки 181–186

```
183 Объявляет — jfieldID Field = InClass == nullptr ? nullptr : JEnv->GetFieldID(InClass, InFieldName, InFieldType);
184 Вызывает CHECK_JNI_RESULT(Field)
185 Возвращает Field
```

<a id="sym-450297"></a>

## FElectraTextureSampleSupport::FindMethod

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 188 · function

```
jmethodID FElectraTextureSampleSupport::FindMethod(JNIEnv * JEnv,jclass InClass,const ANSICHAR * InMethodName,const ANSICHAR * InMethodSignature,bool bIsOptional)
```

AST · строки 188–193

```
190 Объявляет — jmethodID Method = InClass == nullptr ? nullptr : JEnv->GetMethodID(InClass, InMethodName, InMethodSignature);
191 Вызывает CHECK_JNI_RESULT(Method)
192 Возвращает Method
```

<a id="sym-450298"></a>

## FElectraTextureSampleSupport::MakeJavaByteArray

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 196 · function

```
jbyteArray FElectraTextureSampleSupport::MakeJavaByteArray(const uint8 * InData,int32 InNumBytes)
```

AST · строки 196–202

```
198 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
199 Объявляет — jbyteArray RawBuffer = JEnv->NewByteArray(InNumBytes);
200 Вызывает JEnv->SetByteArrayRegion(RawBuffer, 0, InNumBytes, reinterpret_cast<const jbyte*>(InData))
201 Возвращает RawBuffer
```

<a id="sym-450299"></a>

## FElectraTextureSampleSupport::FElectraTextureSampleSupport

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 208 · function

```
FElectraTextureSampleSupport::FElectraTextureSampleSupport()
```

AST с фрагментами · строки 208–344

```
209 Инициализирует — : bUseGpuOutputPath(false) , InitializeFN(GetClassMethod("Initialize", "(ZZJ)V")) , ReleaseFN(GetClassMethod("Release", "()V")) , GetCodecSurfaceFN(GetClassMethod("GetCodecSurface", "()Landroid/view/Surface;")) , GetVideoFrameUpdateInfoFN(GetClassMethod("GetVideoFrameUpdateInfo", "(IIIZ)Lcom/epicgames/unreal/ElectraTextureSample$FFrameUpdateInfo;")) , CodecSurface(nullptr) , SurfaceInitEvent(nullptr) , CodecSurfaceToDelete(nullptr) , CodecSurfaceReadEvent(nullptr)
219 Если (FAndroidMisc::ShouldUseVulkan())
221   Если (CVarElectraAndroidUseGpuOutputPath.GetValueOnAnyThread() == 0)
223     Вызывает UE_LOGF(LogElectraSamples, Log, "Selecting CPU path because GPU path is disabled via Electra.AndroidUseGpuOutputPath = 0")
225   Иначе
227     Объявляет — IVulkanDynamicRHI* RHI = GetIVulkanDynamicRHI();
228     Объявляет — TArray<FAnsiString> LoadedDeviceExtensions = RHI->RHIGetLoadedDeviceExtensions();
229     Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME)))
231       Вызывает UE_LOG(LogElectraSamples, Log, TEXT("Selecting CPU path because GPU extension '" VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME "' is not available!"))
233     Иначе
233       Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME)))
235         Вызывает UE_LOG(LogElectraSamples, Log, TEXT("Selecting CPU path because GPU extension '" VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME "' is not available!"))
237       Иначе
239         Записывает в bUseGpuOutputPath значение true
240         Вызывает UE_LOGF(LogElectraSamples, Log, "Selecting GPU path because it is enabled via Electra.AndroidUseGpuOutputPath = 1")
244 Иначе
246   Вызывает UE_LOGF(LogElectraSamples, Log, "Selecting CPU path because we are on OES")
249 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
252 Объявляет — jclass localFrameUpdateInfoClass = FAndroidApplication::FindJavaClass("com/epicgames/unreal/ElectraTextureSample$FFrameUpdateInfo");
253 Записывает в FFrameUpdateInfoClass значение (jclass)JEnv->NewGlobalRef(localFrameUpdateInfoClass)
254 Вызывает JEnv->DeleteLocalRef(localFrameUpdateInfoClass)
255 Записывает в FFrameUpdateInfo_Buffer значение FindField(JEnv, FFrameUpdateInfoClass, "Buffer", "Ljava/nio/Buffer;", false)
256 Записывает в FFrameUpdateInfo_Timestamp значение FindField(JEnv, FFrameUpdateInfoClass, "Timestamp", "J", false)
257 Записывает в FFrameUpdateInfo_Duration значение FindField(JEnv, FFrameUpdateInfoClass, "Duration", "J", false)
258 Записывает в FFrameUpdateInfo_bFrameReady значение FindField(JEnv, FFrameUpdateInfoClass, "bFrameReady", "Z", false)
259 Записывает в FFrameUpdateInfo_bRegionChanged значение FindField(JEnv, FFrameUpdateInfoClass, "bRegionChanged", "Z", false)
260 Записывает в FFrameUpdateInfo_UScale значение FindField(JEnv, FFrameUpdateInfoClass, "UScale", "F", false)
261 Записывает в FFrameUpdateInfo_UOffset значение FindField(JEnv, FFrameUpdateInfoClass, "UOffset", "F", false)
262 Записывает в FFrameUpdateInfo_VScale значение FindField(JEnv, FFrameUpdateInfoClass, "VScale", "F", false)
263 Записывает в FFrameUpdateInfo_VOffset значение FindField(JEnv, FFrameUpdateInfoClass, "VOffset", "F", false)
264 Записывает в FFrameUpdateInfo_NumPending значение FindField(JEnv, FFrameUpdateInfoClass, "NumPending", "I", false)
265 Записывает в FFrameUpdateInfo_ImageResources значение FindField(JEnv, FFrameUpdateInfoClass, "ImageResources", "Lcom/epicgames/unreal/ElectraTextureSample$FImageResources;", false)
268 Объявляет — jclass localImageResourcesClass = FAndroidApplication::FindJavaClass("com/epicgames/unreal/ElectraTextureSample$FImageResources");
269 Записывает в FImageResourcesClass значение (jclass)JEnv->NewGlobalRef(localImageResourcesClass)
270 Вызывает JEnv->DeleteLocalRef(localImageResourcesClass)
271 Записывает в FImageResources_HardwareBufferHandle значение FindField(JEnv, FImageResourcesClass, "HardwareBuffer", "Landroid/hardware/HardwareBuffer;", false)
272 Записывает в FImageResources_UScale значение FindField(JEnv, FImageResourcesClass, "UScale", "F", false)
273 Записывает в FImageResources_UOffset значение FindField(JEnv, FImageResourcesClass, "UOffset", "F", false)
274 Записывает в FImageResources_VScale значение FindField(JEnv, FImageResourcesClass, "VScale", "F", false)
275 Записывает в FImageResources_VOffset значение FindField(JEnv, FImageResourcesClass, "VOffset", "F", false)
277 Записывает в FImageResources_ReleaseFN значение FindMethod(JEnv, FImageResourcesClass, "Release", "()V", false)
281 Объявляет — int32 SDKint = 0;
282 Объявляет — jclass localVersionClass = JEnv->FindClass("android/os/Build$VERSION");
283 Если (localVersionClass)
285   Объявляет — jfieldID SdkIntFieldID = JEnv->GetStaticFieldID(localVersionClass, "SDK_INT", "I");
286   Если (SdkIntFieldID)
288     Записывает в SDKint значение JEnv->GetStaticIntField(localVersionClass, SdkIntFieldID)
290   Иначе
292     Вызывает JEnv->ExceptionClear()
294   Вызывает JEnv->DeleteLocalRef(localVersionClass)
296 Иначе
298   Вызывает JEnv->ExceptionClear()
304 Если (SDKint < 31)
307   Записывает в CodecSurfaceReadEvent значение FPlatformProcess::GetSynchEventFromPool()
308   Вызывает ensure(CodecSurfaceReadEvent != nullptr)
309   Вызывает CodecSurfaceReadEvent->Trigger()
311 Иначе
314   Записывает в CodecSurfaceReadEvent значение nullptr
317 Ветка препроцессора — #if ELECTRA_INIT_ON_RENDERTHREAD
319   Записывает в SurfaceInitEvent значение FPlatformProcess::GetSynchEventFromPool(true)
320   Вызывает ENQUEUE_RENDER_COMMAND(InitElectraTextureSample)([this](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { JNIEnv* JEnv = FAndroidApplication::GetJavaEnv(); // Setup Java side of things JEnv->CallVoidMethod(Object, InitializeFN.Method, UseGpuOutputPath(), FAndroidMisc::ShouldUseVulkan(), (jlong)this); // Query surface to be used for decoder jobject Surface = JEnv->CallObjectMethod(Object, GetCodecSurfaceFN.Method); CodecSurface = JEnv->NewGlobalRef(Surface); JEnv->DeleteLocalRef(Surface); SurfaceInitEvent->Trigger(); }); })
334   Вызывает FlushRenderingCommands()
335   Ветка препроцессора — #else
337     Вызывает JEnv->CallVoidMethod(Object, InitializeFN.Method, UseGpuOutputPath(), FAndroidMisc::ShouldUseVulkan(), (jlong)this)
340     Объявляет — jobject Surface = JEnv->CallObjectMethod(Object, GetCodecSurfaceFN.Method);
341     Записывает в CodecSurface значение JEnv->NewGlobalRef(Surface)
342     Вызывает JEnv->DeleteLocalRef(Surface)
```

<a id="sym-450300"></a>

## FElectraTextureSampleSupport::FElectraTextureSampleSupport::__anon0bd0f2540202

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 321 · function

```
FElectraTextureSampleSupport::FElectraTextureSampleSupport::__anon0bd0f2540202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 321–333

```
320 Захват лямбды — [this]
322 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { JNIEnv* JEnv = FAndroidApplication::GetJavaEnv(); // Setup Java side of things JEnv->CallVoidMethod(Object, InitializeFN.Method, UseGpuOutputPath(), FAndroidMisc::ShouldUseVulkan(), (jlong)this); // Query surface to be used for decoder jobject Surface = JEnv->CallObjectMethod(Object, GetCodecSurfaceFN.Method); CodecSurface = JEnv->NewGlobalRef(Surface); JEnv->DeleteLocalRef(Surface); SurfaceInitEvent->Trigger(); })
```

<a id="sym-450301"></a>

## FElectraTextureSampleSupport::FElectraTextureSampleSupport::__anon0bd0f2540202::__anon0bd0f2540302

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 323 · function

```
FElectraTextureSampleSupport::FElectraTextureSampleSupport::__anon0bd0f2540202::__anon0bd0f2540302(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 323–332

```
322 Захват лямбды — [this]
324 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
326 Вызывает JEnv->CallVoidMethod(Object, InitializeFN.Method, UseGpuOutputPath(), FAndroidMisc::ShouldUseVulkan(), (jlong)this)
328 Объявляет — jobject Surface = JEnv->CallObjectMethod(Object, GetCodecSurfaceFN.Method);
329 Записывает в CodecSurface значение JEnv->NewGlobalRef(Surface)
330 Вызывает JEnv->DeleteLocalRef(Surface)
331 Вызывает SurfaceInitEvent->Trigger()
```

<a id="sym-450302"></a>

## FElectraTextureSampleSupport::~FElectraTextureSampleSupport

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 347 · function

```
FElectraTextureSampleSupport::~FElectraTextureSampleSupport()
```

AST · строки 347–409

```
350 Если (SurfaceInitEvent)
354   Если (!IsInRenderingThread())
356     Вызывает SurfaceInitEvent->Wait()
358   Вызывает FPlatformProcess::ReturnSynchEventToPool(SurfaceInitEvent)
359   Записывает в SurfaceInitEvent значение nullptr
362 Вызывает CodecSurfaceLock.Lock()
363 Записывает в CodecSurfaceToDelete значение CodecSurface
364 Записывает в CodecSurface значение nullptr
365 Вызывает CodecSurfaceLock.Unlock()
367 Если (CodecSurfaceReadEvent)
369   Вызывает FPlatformProcess::ReturnSynchEventToPool(CodecSurfaceReadEvent)
370   Записывает в CodecSurfaceReadEvent значение nullptr
373 Если (IsInGameThread())
376   Вызывает ENQUEUE_RENDER_COMMAND(DestroyElectraTextureSample)([this](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { JNIEnv* JEnv = FAndroidApplication::GetJavaEnv(); JEnv->CallVoidMethod(Object, ReleaseFN.Method); if (CodecSurfaceToDelete) { JEnv->DeleteGlobalRef(CodecSurfaceToDelete); } JEnv->DeleteGlobalRef(FImageResourcesClass); JEnv->DeleteGlobalRef(FFrameUpdateInfoClass); CodecSurfaceToDelete = nullptr; FImageResourcesClass = nullptr; FFrameUpdateInfoClass = nullptr; }); })
393   Вызывает FlushRenderingCommands()
395 Иначе
397   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
398   Вызывает JEnv->CallVoidMethod(Object, ReleaseFN.Method)
399   Если (CodecSurfaceToDelete)
401     Вызывает JEnv->DeleteGlobalRef(CodecSurfaceToDelete)
403   Вызывает JEnv->DeleteGlobalRef(FImageResourcesClass)
404   Вызывает JEnv->DeleteGlobalRef(FFrameUpdateInfoClass)
405   Записывает в CodecSurfaceToDelete значение nullptr
406   Записывает в FImageResourcesClass значение nullptr
407   Записывает в FFrameUpdateInfoClass значение nullptr
```

<a id="sym-450303"></a>

## FElectraTextureSampleSupport::~FElectraTextureSampleSupport::__anon0bd0f2540402

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 377 · function

```
FElectraTextureSampleSupport::~FElectraTextureSampleSupport::__anon0bd0f2540402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 377–392

```
376 Захват лямбды — [this]
378 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { JNIEnv* JEnv = FAndroidApplication::GetJavaEnv(); JEnv->CallVoidMethod(Object, ReleaseFN.Method); if (CodecSurfaceToDelete) { JEnv->DeleteGlobalRef(CodecSurfaceToDelete); } JEnv->DeleteGlobalRef(FImageResourcesClass); JEnv->DeleteGlobalRef(FFrameUpdateInfoClass); CodecSurfaceToDelete = nullptr; FImageResourcesClass = nullptr; FFrameUpdateInfoClass = nullptr; })
```

<a id="sym-450304"></a>

## FElectraTextureSampleSupport::~FElectraTextureSampleSupport::__anon0bd0f2540402::__anon0bd0f2540502

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 379 · function

```
FElectraTextureSampleSupport::~FElectraTextureSampleSupport::__anon0bd0f2540402::__anon0bd0f2540502(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 379–391

```
378 Захват лямбды — [this]
380 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
381 Вызывает JEnv->CallVoidMethod(Object, ReleaseFN.Method)
382 Если (CodecSurfaceToDelete)
384   Вызывает JEnv->DeleteGlobalRef(CodecSurfaceToDelete)
386 Вызывает JEnv->DeleteGlobalRef(FImageResourcesClass)
387 Вызывает JEnv->DeleteGlobalRef(FFrameUpdateInfoClass)
388 Записывает в CodecSurfaceToDelete значение nullptr
389 Записывает в FImageResourcesClass значение nullptr
390 Записывает в FFrameUpdateInfoClass значение nullptr
```

<a id="sym-450305"></a>

## FElectraTextureSampleSupport::GetFrameData

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 416 · function

```
int32 FElectraTextureSampleSupport::GetFrameData(FElectraTextureSample * InTargetSample)
```

AST · строки 416–465

```
420 Объявляет — int32 DestTexture = 0;
421 Если (FRHITexture* Texture = InTargetSample->GetTexture())
423   Записывает в DestTexture значение *reinterpret_cast<int32*>(Texture->GetNativeResource())
427 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
428 Объявляет — jobject OutputInfo = JEnv->CallObjectMethod(Object, GetVideoFrameUpdateInfoFN.Method, DestTexture, InTargetSample->GetDim().X, InTargetSample->GetDim().Y, InTargetSample->GetFormat() == EMediaTextureSampleFormat::CharBGR10A2);
429 Если (JEnv->ExceptionCheck())
431   Вызывает JEnv->ExceptionDescribe()
432   Вызывает JEnv->ExceptionClear()
435 Если (OutputInfo != nullptr)
437   Если (InTargetSample)
439     Если (UseGpuOutputPath())
441       Объявляет — jobject ImageResources = JEnv->GetObjectField(OutputInfo, FFrameUpdateInfo_ImageResources);
442       Если (ImageResources)
444         Вызывает InTargetSample->SetImageResources(ImageResources)
445         Вызывает JEnv->DeleteLocalRef(ImageResources)
448     Иначе
450       Объявляет — jobject buffer = JEnv->GetObjectField(OutputInfo, FFrameUpdateInfo_Buffer);
451       Если (buffer != nullptr)
453         Объявляет — const void* outPixels = JEnv->GetDirectBufferAddress(buffer);
454         Объявляет — const int32 outCount = JEnv->GetDirectBufferCapacity(buffer);
455         Вызывает InTargetSample->SetupFromBuffer(outPixels, outCount)
456         Вызывает JEnv->DeleteLocalRef(buffer)
461   Вызывает JEnv->DeleteLocalRef(OutputInfo)
462   Возвращает 0
464 Возвращает 1
```

<a id="sym-450306"></a>

## FElectraTextureSampleSupport::GetCodecSurface

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 468 · function

```
jobject FElectraTextureSampleSupport::GetCodecSurface()
```

AST · строки 468–498

```
470 Если (SurfaceInitEvent)
474   Если (!IsInRenderingThread())
478     Объявляет — bool bInitDone = SurfaceInitEvent->Wait(FTimespan::FromMilliseconds(2000.0));
479     Если (bInitDone)
482       Вызывает FPlatformProcess::ReturnSynchEventToPool(SurfaceInitEvent)
483       Записывает в SurfaceInitEvent значение nullptr
489 Объявляет — jobject NewSurfaceHandle = nullptr;
490 Вызывает CodecSurfaceLock.Lock()
491 Если (CodecSurface)
493   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
494   Записывает в NewSurfaceHandle значение JEnv->NewGlobalRef(CodecSurface)
496 Вызывает CodecSurfaceLock.Unlock()
497 Возвращает NewSurfaceHandle
```

<a id="sym-450307"></a>

## FElectraTextureSampleSupport::ImageResources_GetHardwareBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 500 · function

```
jobject FElectraTextureSampleSupport::ImageResources_GetHardwareBuffer(jobject ImageResources)
```

AST · строки 500–504

```
502 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
503 Возвращает JEnv->GetObjectField(ImageResources, FImageResources_HardwareBufferHandle)
```

<a id="sym-450308"></a>

## FElectraTextureSampleSupport::ImageResources_GetScaleOffset

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 507 · function

```
void FElectraTextureSampleSupport::ImageResources_GetScaleOffset(jobject ImageResources,FVector2f & OutScale,FVector2f & OutOffset)
```

AST · строки 507–514

```
509 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
510 Записывает в OutScale.X значение JEnv->GetFloatField(ImageResources, FImageResources_UScale)
511 Записывает в OutScale.Y значение JEnv->GetFloatField(ImageResources, FImageResources_VScale)
512 Записывает в OutOffset.X значение JEnv->GetFloatField(ImageResources, FImageResources_UOffset)
513 Записывает в OutOffset.Y значение JEnv->GetFloatField(ImageResources, FImageResources_VOffset)
```

<a id="sym-450309"></a>

## UE::Jni::FElectraTextureSample::nativeSignalSurfaceReadEvent

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 520 · function

```
void JNICALL UE::Jni::FElectraTextureSample::nativeSignalSurfaceReadEvent(JNIEnv * jenv,jobject thiz,jlong InParentHandle)
```

Границы Ctags · строки 520–527

```
522 Объявляет — auto Instance = reinterpret_cast<FElectraTextureSampleSupport*>(InParentHandle);
523 Если (Instance)
525   Вызывает Instance->SignalImageReaderSurfaceRead()
```

<a id="sym-450310"></a>

## FElectraTextureSamplePool::FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 533 · function

```
FElectraTextureSamplePool::FElectraTextureSamplePool()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 533–536

```
534 Инициализирует — : TMediaObjectPool<TextureSample, FElectraTextureSamplePool>(this) , Support(new FElectraTextureSampleSupport())
536 Пустое тело функции.
```

<a id="sym-450311"></a>

## FElectraTextureSamplePool::GetCodecSurface

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 539 · function

```
void * FElectraTextureSamplePool::GetCodecSurface()
```

AST · строки 539–542

```
541 Возвращает (void*)Support->GetCodecSurface()
```

<a id="sym-450312"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 550 · function

```
FElectraTextureSample::FElectraTextureSample(TSharedPtr<FElectraTextureSampleSupport,ESPMode::ThreadSafe> InSupport)
```

AST · строки 550–557

```
551 Инициализирует — : Support(InSupport) , ImageResources(nullptr) , Texture(nullptr) , Buffer(nullptr) , BufferSize(0)
556 Пустое тело функции.
```

<a id="sym-450313"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 559 · function

```
bool FElectraTextureSample::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

Возвращает результат IElectraTextureSampleBase::FinishInitialization без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает IElectraTextureSampleBase::FinishInitialization()
```

<a id="sym-450314"></a>

## FElectraTextureSample::Initialize

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 565 · function

```
bool FElectraTextureSample::Initialize()
```

AST с фрагментами · строки 565–600

```
567 Если (Support->UseGpuOutputPath())
569   Записывает в bQueuedForConversion значение false
570   Вызывает Support->GetFrameData(this)
571   Записывает в Texture значение nullptr
573 Иначе
575   Вызывает ENQUEUE_RENDER_COMMAND(InitTextureSample)([WeakThis{ AsWeak() }](FRHICommandListImmediate& RHICmdList)
576   Если (TSharedPtr<FElectraTextureSample, ESPMode::ThreadSafe> This = WeakThis.Pin())
578     Вызывает This->InitializeTexture(RHICmdList, This->GetPixelFormat())
580     Если (This->Texture)
582       Вызывает RHICmdList.EnqueueLambda([WeakThis](FRHICommandListImmediate& CmdList) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateDecoderExternaTexture_Execute); if (TSharedPtr<FElectraTextureSample, ESPMode::ThreadSafe> This = WeakThis.Pin()) { This->Support->GetFrameData(This.Get()); } })
591     Иначе
594       Вызывает This->Support->GetFrameData(This.Get())
597   Фрагмент с неоднозначным синтаксисом — )
597   Операция — ;
599 Возвращает true
```

<a id="sym-450315"></a>

## FElectraTextureSample::Initialize::__anon0bd0f2540602

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 575 · function

```
FElectraTextureSample::Initialize::__anon0bd0f2540602(FRHICommandListImmediate& RHICmdList)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-450315)

<a id="sym-450316"></a>

## FElectraTextureSample::Initialize::__anon0bd0f2540602::__anon0bd0f2540702

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 583 · function

```
FElectraTextureSample::Initialize::__anon0bd0f2540602::__anon0bd0f2540702(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 583–589

```
582 Захват лямбды — [WeakThis]
584 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateDecoderExternaTexture_Execute)
585 Если (TSharedPtr<FElectraTextureSample, ESPMode::ThreadSafe> This = WeakThis.Pin())
587   Вызывает This->Support->GetFrameData(This.Get())
```

<a id="sym-450317"></a>

## FElectraTextureSample::InitializeTextureOES

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 602 · function

```
FTextureRHIRef FElectraTextureSample::InitializeTextureOES(AHardwareBuffer * HardwareBuffer)
```

AST с фрагментами · строки 602–691

```
604 Вызывает check(HardwareBuffer)
605 Вызывает check(IsInRenderingThread() || IsInRHIThread())
606 Вызывает check(!FAndroidMisc::ShouldUseVulkan())
608 Ветка препроцессора — #if 0 // TODO this needs to run on the OpenGlContext thread, so it probably will have to go into RHI before it can work
610   Вызывает RHICmdList.EnqueueLambda([WeakThis{ AsWeak() }, &InDstTexture](FRHICommandListImmediate& CmdList)
612   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateDecoderExternaTexture_Execute)
613   Если (TSharedPtr<FElectraTextureSample, ESPMode::ThreadSafe> This = WeakThis.Pin())
615     Если (This->ImageResources == nullptr)
617       Записывает в This->Texture значение nullptr
618       Завершает вызов без значения
621     Объявляет — jobject HardwareBufferObj = This->Support->ImageResources_GetHardwareBuffer(This->ImageResources);
622     Объявляет — AHardwareBuffer* HardwareBuffer = AHardwareBuffer_fromHardwareBuffer(FAndroidApplication::GetJavaEnv(), HardwareBufferObj);
624     Объявляет — static PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC EglGetNativeClientBufferANDROID = nullptr;
625     Если (EglGetNativeClientBufferANDROID == nullptr)
627       Записывает в EglGetNativeClientBufferANDROID значение (PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC)((void*)eglGetProcAddress("eglGetNativeClientBufferANDROID"))
628       Вызывает ensure(EglGetNativeClientBufferANDROID != nullptr)
632     Объявляет — EGLClientBuffer NativeClientBuffer = EglGetNativeClientBufferANDROID(HardwareBuffer);
633     Если (NativeClientBuffer == nullptr)
635       Вызывает UE_LOGF(LogElectraSamples, Warning, "Could not get native client buffer!")
636       Завершает вызов без значения
639     Объявляет — static PFNEGLCREATEIMAGEKHRPROC EglCreateImageKHR = nullptr;
640     Если (EglCreateImageKHR == nullptr)
642       Записывает в EglCreateImageKHR значение (PFNEGLCREATEIMAGEKHRPROC)((void*)eglGetProcAddress("eglCreateImageKHR"))
643       Вызывает ensure(EglCreateImageKHR != nullptr)
647     Объявляет — EGLImageKHR EglImage = EglCreateImageKHR(eglGetCurrentDisplay(), EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, NativeClientBuffer, nullptr);
648     Если (EglImage == 0)
650       Вызывает UE_LOGF(LogElectraSamples, Warning, "Could not create EGLimage from native client buffer! B=0x%x E=0x%x", NativeClientBuffer, eglGetError())
651       Завершает вызов без значения
654     Объявляет — static PFNGLEGLIMAGETARGETTEXTURE2DOESPROC GlEGLImageTargetTexture2DOES = nullptr;
655     Если (GlEGLImageTargetTexture2DOES == nullptr)
657       Записывает в GlEGLImageTargetTexture2DOES значение (PFNGLEGLIMAGETARGETTEXTURE2DOESPROC)((void*)eglGetProcAddress("glEGLImageTargetTexture2DOES"))
658       Вызывает ensure(GlEGLImageTargetTexture2DOES != nullptr)
661     Вызывает GlEGLImageTargetTexture2DOES(GL_TEXTURE_EXTERNAL_OES, EglImage)
662     Вызывает check(eglGetError() == EGL_SUCCESS)
663     Вызывает check(glGetError() == 0)
666     Вызывает glBindTexture(GL_TEXTURE_EXTERNAL_OES, *reinterpret_cast<int32*>(This->Texture->GetNativeResource()))
667     Вызывает check(glGetError() == 0)
671   Фрагмент с неоднозначным синтаксисом — )
671   Операция — ;
673   Объявляет — FIntPoint Dim = VideoDecoderOutput->GetDim();
675   Если (Texture.IsValid() && (Texture->GetSizeXY() == Dim || (Texture->GetFlags() & ETextureCreateFlags::External) == ETextureCreateFlags::External))
678     Завершает вызов без значения
681   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FElectraTextureSampleExternalTexture"), 1, 1, PF_R8G8B8A8) .SetInitialState(ERHIAccess::SRVMask) .SetFlags(ETextureCreateFlags::External);
686   Возвращает RHICmdList.CreateTexture(Desc)
690 Возвращает nullptr
```

<a id="sym-450318"></a>

## FElectraTextureSample::InitializeTextureVulkan

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 693 · function

```
FTextureRHIRef FElectraTextureSample::InitializeTextureVulkan(AHardwareBuffer * HardwareBuffer)
```

AST · строки 693–700

```
695 Вызывает check(HardwareBuffer)
696 Вызывает check(FAndroidMisc::ShouldUseVulkan())
698 Объявляет — IVulkanDynamicRHI* RHI = GetIVulkanDynamicRHI();
699 Возвращает RHI->RHICreateTexture2DFromAndroidHardwareBuffer(HardwareBuffer)
```

<a id="sym-450319"></a>

## FElectraTextureSample::InitializeTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 703 · function

```
void FElectraTextureSample::InitializeTexture(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat)
```

AST · строки 703–732

```
705 Вызывает check(IsInRenderingThread() || IsInRHIThread())
707 Если (FAndroidMisc::ShouldUseVulkan())
710   Записывает в Texture значение nullptr
711   Завершает вызов без значения
714 Объявляет — const FIntPoint Dim = GetDim();
716 Если (Texture.IsValid() && (Texture->GetSizeXY() == Dim))
719   Завершает вызов без значения
723 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FElectraTextureSample")) .SetExtent(Dim) .SetInitialState(ERHIAccess::SRVMask) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetFormat(PixelFormat);
729 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
731 Завершает вызов без значения
```

<a id="sym-450320"></a>

## FElectraTextureSample::SetImageResources

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 734 · function

```
void FElectraTextureSample::SetImageResources(jobject InImageResources)
```

AST · строки 734–738

```
736 Вызывает CleanupImageResources()
737 Записывает в ImageResources значение FAndroidApplication::GetJavaEnv()->NewGlobalRef(InImageResources)
```

<a id="sym-450321"></a>

## FElectraTextureSample::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 741 · function

```
bool FElectraTextureSample::IsReadyForReuse()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 741–756

```
743 Если (Support->UseGpuOutputPath())
745   Если (bQueuedForConversion)
747     Если (Fence->Poll())
749       Записывает в bQueuedForConversion значение false
753   Возвращает !bQueuedForConversion
755 Возвращает true
```

<a id="sym-450322"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 758 · function

```
void FElectraTextureSample::ShutdownPoolable()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 758–783

```
760 Если (bWasShutDown)
762   Завершает вызов без значения
770 Если (Support->UseGpuOutputPath())
772   Записывает в Texture значение nullptr
775 Если (Fence)
777   Вызывает Fence->Clear()
780 Вызывает CleanupImageResources()
782 Вызывает IElectraTextureSampleBase::ShutdownPoolable()
```

<a id="sym-450323"></a>

## FElectraTextureSample::SetupFromBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 786 · function

```
void FElectraTextureSample::SetupFromBuffer(const void * InBuffer,int32 InBufferSize)
```

AST · строки 786–801

```
788 Если (BufferSize < InBufferSize)
790   Если (BufferSize == 0)
792     Записывает в Buffer значение FMemory::Malloc(InBufferSize)
794   Иначе
796     Записывает в Buffer значение FMemory::Realloc(Buffer, InBufferSize)
798   Записывает в BufferSize значение InBufferSize
800 Вызывает FMemory::Memcpy(Buffer, InBuffer, InBufferSize)
```

<a id="sym-450324"></a>

## FElectraTextureSample::CleanupImageResources

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 803 · function

```
void FElectraTextureSample::CleanupImageResources()
```

AST · строки 803–834

```
805 Если (ImageResources)
807   Объявляет — jmethodID ReleaseFN = Support->GetImageResources_ReleaseFN();
808   Объявляет — jobject Resources = ImageResources;
810   Если (Support->UseGpuOutputPath() || IsInRHIThread())
812     Вызывает CleanupImageResourcesJNI(Resources, ReleaseFN)
814   Иначе
814     Если (IsInRenderingThread())
816       Вызывает FRHICommandListImmediate::Get().EnqueueLambda([Resources, ReleaseFN](FRHICommandListImmediate&) { CleanupImageResourcesJNI(Resources, ReleaseFN); })
821     Иначе
823       Вызывает ENQUEUE_RENDER_COMMAND(ReleaseDecoderResources)([Resources, ReleaseFN](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([Resources, ReleaseFN](FRHICommandListImmediate&) { CleanupImageResourcesJNI(Resources, ReleaseFN); }); })
832   Записывает в ImageResources значение nullptr
```

<a id="sym-450325"></a>

## FElectraTextureSample::CleanupImageResources::__anon0bd0f2540802

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 817 · function

```
FElectraTextureSample::CleanupImageResources::__anon0bd0f2540802(FRHICommandListImmediate&)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — [Resources, ReleaseFN]
818 Вызывает CleanupImageResourcesJNI(Resources, ReleaseFN)
```

<a id="sym-450326"></a>

## FElectraTextureSample::CleanupImageResources::__anon0bd0f2540902

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 824 · function

```
FElectraTextureSample::CleanupImageResources::__anon0bd0f2540902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 824–829

```
823 Захват лямбды — [Resources, ReleaseFN]
825 Вызывает RHICmdList.EnqueueLambda([Resources, ReleaseFN](FRHICommandListImmediate&) { CleanupImageResourcesJNI(Resources, ReleaseFN); })
```

<a id="sym-450327"></a>

## FElectraTextureSample::CleanupImageResources::__anon0bd0f2540902::__anon0bd0f2540a02

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 826 · function

```
FElectraTextureSample::CleanupImageResources::__anon0bd0f2540902::__anon0bd0f2540a02(FRHICommandListImmediate&)
```

Лямбда AST · строки 826–828

```
825 Захват лямбды — [Resources, ReleaseFN]
827 Вызывает CleanupImageResourcesJNI(Resources, ReleaseFN)
```

<a id="sym-450328"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 837 · function

```
FElectraTextureSample::~FElectraTextureSample()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 837–847

```
839 Вызывает ShutdownPoolable()
841 Если (Buffer)
843   Вызывает FMemory::Free(Buffer)
846 Вызывает CleanupImageResources()
```

<a id="sym-450329"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 849 · function

```
const void * FElectraTextureSample::GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 849–852

```
851 Возвращает Buffer
```

<a id="sym-450330"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 855 · function

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает Texture.GetReference()
```

<a id="sym-450331"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 860 · function

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 860–863

```
862 Возвращает this
```

<a id="sym-450332"></a>

## FElectraTextureSample::GetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 865 · function

```
FIntPoint FElectraTextureSample::GetDim() const
```

Возвращает результат IElectraTextureSampleBase::GetDim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает IElectraTextureSampleBase::GetDim()
```

<a id="sym-450333"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 871 · function

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 871–874

```
873 Возвращает GetPixelFormat() == EPixelFormat::PF_A2B10G10R10 ? EMediaTextureSampleFormat::CharBGR10A2 : EMediaTextureSampleFormat::CharBGRA
```

<a id="sym-450334"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 877 · function

```
uint32 FElectraTextureSample::GetStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 877–881

```
880 Возвращает GetDim().X * sizeof(uint32)
```

<a id="sym-450335"></a>

## FElectraTextureSample::CopyFromExternalTextureOES

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 884 · function

```
void FElectraTextureSample::CopyFromExternalTextureOES(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,FTextureRHIRef & InSrcTexture,const FVector2f & InScale,const FVector2f & InOffset)
```

AST · строки 884–934

```
886 Объявляет — FLinearColor Offset = { InOffset.X, InOffset.Y, 0.f, 0.f };
887 Объявляет — FLinearColor ScaleRotation = { InScale.X, 0.f, 0.f, InScale.Y };
890 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
891 Объявляет — FRHITexture* RenderTarget = InDstTexture.GetReference();
893 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
895 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
896 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia_ExternalTexture"))
898 Объявляет — const FIntPoint OutputDim = GetOutputDim();
900 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
901 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
903 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
904 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
905 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
906 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
909 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
910 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
912 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
913 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
915 Объявляет — FSamplerStateInitializerRHI InSamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
916 Объявляет — FSamplerStateRHIRef InSamplerState = RHICreateSamplerState(InSamplerStateInitializer);
918 Объявляет — TShaderMapRef<FReadTextureExternalPS> CopyShader(ShaderMap);
919 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение CopyShader.GetPixelShader()
920 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
921 Вызывает SetShaderParametersLegacyPS(RHICmdList, CopyShader, InSrcTexture, InSamplerState, ScaleRotation, Offset)
924 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
925 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
927 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
929 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
931 Вызывает RHICmdList.EndRenderPass()
933 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-450336"></a>

## FElectraTextureSample::CopyFromExternalTextureVulkan

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 936 · function

```
void FElectraTextureSample::CopyFromExternalTextureVulkan(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,FTextureRHIRef & InSrcTexture,const FVector2f & InScale,const FVector2f & InOffset)
```

AST · строки 936–1011

```
938 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
939 Объявляет — FRHITexture* RenderTarget = InDstTexture;
941 Если (!Fence)
943   Записывает в Fence значение RHICreateGPUFence(TEXT("CopyFromExternalTextureVulkan"))
946 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
948 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
949 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia"))
951 Объявляет — const FIntPoint OutputDim = GetOutputDim();
953 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
954 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
956 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
957 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
958 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
959 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
962 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
963 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
965 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
966 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
968 Объявляет — auto YUVMtx = GetSampleToRGBMatrix();
969 Объявляет — FMatrix44f ColorSpaceMtx;
973 Объявляет — const UE::Color::FColorSpace& Working = UE::Color::FColorSpace::GetWorking();
975 Если (GetMediaTextureSampleColorConverter())
977   Записывает в ColorSpaceMtx значение FMatrix44f::Identity
979 Иначе
981   Записывает в ColorSpaceMtx значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(GetSourceColorSpace(), Working))
984 Объявляет — float NF = GetHDRNitsNormalizationFactor();
985 Если (NF != 1.0f)
987   Записывает в ColorSpaceMtx значение ColorSpaceMtx.ApplyScale(NF)
992 Объявляет — TShaderMapRef<FVYUConvertPS> ConvertShader(ShaderMap);
993 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
994 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
995 Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InSrcTexture, OutputDim, YUVMtx, GetEncodingType(), ColorSpaceMtx)
999 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
1000 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
1002 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
1004 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
1006 Вызывает RHICmdList.EndRenderPass()
1008 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
1010 Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-450337"></a>

## FElectraTextureSample::GetConverterInfoFlags

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 1014 · function

```
uint32 FElectraTextureSample::GetConverterInfoFlags() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 1014–1017

```
1016 Возвращает ConverterInfoFlags_Default
```

<a id="sym-450338"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 1019 · function

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_ANDROID
```

AST · строки 1019–1028

```
1021 Если (Support->UseGpuOutputPath())
1023   Записывает в bQueuedForConversion значение ConvertGpuOutputPath(RHICmdList, InDstTexture, Hints)
1024   Возвращает bQueuedForConversion
1026 Иначе
1027   Возвращает ConvertCpuOutputPath(RHICmdList, InDstTexture, Hints)
```

<a id="sym-450339"></a>

## FElectraTextureSample::ConvertGpuOutputPath

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 1030 · function

```
bool FElectraTextureSample::ConvertGpuOutputPath(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 1030–1076

```
1032 Вызывает check(IsInRenderingThread())
1034 Если (GDynamicRHI->RHIIsRenderingSuspended() || ImageResources == nullptr)
1036   Возвращает false
1039 Объявляет — jobject HardwareBufferObj = Support->ImageResources_GetHardwareBuffer(ImageResources);
1040 Объявляет — AHardwareBuffer* HardwareBuffer = AHardwareBuffer_fromHardwareBuffer(FAndroidApplication::GetJavaEnv(), HardwareBufferObj);
1041 Вызывает ensure(HardwareBuffer)
1042 Вызывает AHardwareBuffer_acquire(HardwareBuffer)
1045 Если (FAndroidMisc::ShouldUseVulkan())
1047   Записывает в Texture значение InitializeTextureVulkan(HardwareBuffer)
1049 Иначе
1051   Записывает в Texture значение InitializeTextureOES(HardwareBuffer)
1054 Вызывает ensure(Texture)
1056 Если (FAndroidMisc::ShouldUseVulkan())
1058   Объявляет — FVector2f Scale, Offset;
1059   Вызывает Support->ImageResources_GetScaleOffset(ImageResources, Scale, Offset)
1061   Вызывает CopyFromExternalTextureVulkan(RHICmdList, InDstTexture, Texture, Scale, Offset)
1063 Иначе
1065   Объявляет — FVector2f Scale, Offset;
1066   Вызывает Support->ImageResources_GetScaleOffset(ImageResources, Scale, Offset)
1070   Вызывает CopyFromExternalTextureOES(RHICmdList, InDstTexture, Texture, Scale, Offset)
1073 Вызывает AHardwareBuffer_release(HardwareBuffer)
1074 Вызывает FAndroidApplication::GetJavaEnv()->DeleteLocalRef(HardwareBufferObj)
1075 Возвращает true
```

<a id="sym-450340"></a>

## FElectraTextureSample::ConvertCpuOutputPath

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Android/ElectraTextureSample_Android.cpp, строка 1079 · function

```
bool FElectraTextureSample::ConvertCpuOutputPath(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 1079–1164

```
1081 Если (GDynamicRHI->RHIIsRenderingSuspended())
1083   Возвращает false
1086 Объявляет — TRefCountPtr<FRHITexture> InputTexture;
1089 Если (!Texture.IsValid())
1091   Объявляет — auto SampleDim = GetDim();
1094   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FMediaTextureResource"), SampleDim, GetPixelFormat()) .SetInitialState(ERHIAccess::SRVMask);
1097   Записывает в InputTexture значение RHICmdList.CreateTexture(Desc)
1098   Если (!InputTexture.IsValid())
1100     Возвращает false
1104   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, SampleDim.X, SampleDim.Y);
1105   Вызывает RHICmdList.UpdateTexture2D(InputTexture, 0, Region, GetStride(), (const uint8*)GetBuffer())
1107 Иначе
1109   Записывает в InputTexture значение Texture
1112 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaAndroidDecoder_Convert, "AndroidMediaOutputConvertTexture")
1114 Объявляет — const FIntPoint Dim = GetDim();
1115 Объявляет — const FIntPoint OutputDim = GetOutputDim();
1117 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
1118 Объявляет — FRHIRenderPassInfo RPInfo(InDstTexture, ERenderTargetActions::DontLoad_Store);
1120 Объявляет — FBufferRHIRef TempVB = CreateTempMediaVertexBuffer(RHICmdList);
1122 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("AndroidProcessVideo"))
1125 Вызывает RHICmdList.SetViewport(0, 0, 0.f, OutputDim.X, OutputDim.Y, 1.f)
1128 Объявляет — const UE::Color::FColorSpace& Working = UE::Color::FColorSpace::GetWorking();
1129 Объявляет — FMatrix44f ColorSpaceMtx = UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(GetSourceColorSpace(), Working));
1130 Если (GetEncodingType() == UE::Color::EEncoding::ST2084)
1133   Записывает в ColorSpaceMtx значение ColorSpaceMtx.ApplyScale(GetHDRNitsNormalizationFactor())
1137 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1138 Объявляет — TShaderMapRef<FRGBConvertPS> PixelShader(GlobalShaderMap);
1139 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(GlobalShaderMap);
1142 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1143 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1144 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1145 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
1146 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1147 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
1148 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
1149 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1150 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1151 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1154 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, InputTexture, OutputDim, GetEncodingType(), ColorSpaceMtx)
1156 Вызывает RHICmdList.SetStreamSource(0, TempVB, 0)
1158 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
1160 Вызывает RHICmdList.EndRenderPass()
1161 Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
1163 Возвращает true
```

<a id="sym-450341"></a>

## SafeReleaseMetalObject

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 28 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void SafeReleaseMetalObject(NS::Object * Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-450342"></a>

## FElectraMediaTexConvApple::FElectraMediaTexConvApple

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 35 · function

```
FElectraMediaTexConvApple::FElectraMediaTexConvApple()
```

AST · строки 35–40

```
37 Ветка препроцессора — #if WITH_ENGINE
38   Записывает в MetalTextureCache значение nullptr
```

<a id="sym-450343"></a>

## FElectraMediaTexConvApple::~FElectraMediaTexConvApple

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 42 · function

```
FElectraMediaTexConvApple::~FElectraMediaTexConvApple()
```

AST с фрагментами · строки 42–51

```
44 Ветка препроцессора — #if WITH_ENGINE
45   Если (MetalTextureCache)
47     Объявляет — CVMetalTextureCacheRef TextureCacheCopy = MetalTextureCache;
48     Вызывает SafeReleaseMetalObject((__bridge NS::Object*)TextureCacheCopy)
```

<a id="sym-450344"></a>

## FElectraMediaTexConvApple::ConvertTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 56 · function

```
void FElectraMediaTexConvApple::ConvertTexture(FTextureRHIRef & InDstTexture,CVImageBufferRef InImageBufferRef,bool bFullRange,EMediaTextureSampleFormat Format,const FMatrix44f & YUVMtx,const UE::Color::FColorSpace & SourceColorSpace,UE::Color::EEncoding EncodingType,float NormalizationFactor)
```

AST с фрагментами · строки 56–249

```
58 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
60 Объявляет — const int32 FrameHeight = CVPixelBufferGetHeight(InImageBufferRef);
61 Объявляет — const int32 FrameWidth = CVPixelBufferGetWidth(InImageBufferRef);
62 Объявляет — const int32 FrameStride = CVPixelBufferGetBytesPerRow(InImageBufferRef);
65 Вызывает check(IsMetalPlatform(GMaxRHIShaderPlatform))
67 Если (!MetalTextureCache)
69   Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
70   Вызывает check(Device)
72   Объявляет — CVReturn Return = CVMetalTextureCacheCreate(kCFAllocatorDefault, nullptr, Device, nullptr, &MetalTextureCache);
73   Вызывает check(Return == kCVReturnSuccess)
75 Вызывает check(MetalTextureCache)
77 Если (CVPixelBufferIsPlanar(InImageBufferRef))
81   Объявляет — bool bIs8Bit = (Format == EMediaTextureSampleFormat::CharNV12);
84   Вызывает check(CVPixelBufferGetPlaneCount(InImageBufferRef) == 2)
86   Объявляет — int32 YWidth = CVPixelBufferGetWidthOfPlane(InImageBufferRef, 0);
87   Объявляет — int32 YHeight = CVPixelBufferGetHeightOfPlane(InImageBufferRef, 0);
89   Объявляет — CVMetalTextureRef YTextureRef = nullptr;
90   Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, InImageBufferRef, nullptr, bIs8Bit ? MTLPixelFormatR8Unorm : MTLPixelFormatR16Unorm, YWidth, YHeight, 0, &YTextureRef);
91   Вызывает check(Result == kCVReturnSuccess)
92   Вызывает check(YTextureRef)
94   Объявляет — int32 UVWidth = CVPixelBufferGetWidthOfPlane(InImageBufferRef, 1);
95   Объявляет — int32 UVHeight = CVPixelBufferGetHeightOfPlane(InImageBufferRef, 1);
97   Объявляет — CVMetalTextureRef UVTextureRef = nullptr;
98   Записывает в Result значение CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, InImageBufferRef, nullptr, bIs8Bit ? MTLPixelFormatRG8Unorm : MTLPixelFormatRG16Unorm, UVWidth, UVHeight, 1, &UVTextureRef)
99   Вызывает check(Result == kCVReturnSuccess)
100   Вызывает check(UVTextureRef)
103   Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
105   Объявляет — TRefCountPtr<FRHITexture> YTex = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(bIs8Bit ? PF_G8 : PF_G16, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, YTextureRef);
106   Объявляет — TRefCountPtr<FRHITexture> UVTex = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(bIs8Bit ? PF_R8G8 : PF_G16R16, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, UVTextureRef);
110   Объявляет — auto GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
112   Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::SRVMask, ERHIAccess::RTV))
113   Объявляет — FRHIRenderPassInfo RPInfo(InDstTexture, ERenderTargetActions::DontLoad_Store);
114   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("AvfMediaSampler"))
116   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
117   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
119   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
120   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
121   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
122   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
123   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
126   Объявляет — const UE::Color::FColorSpace& Working = UE::Color::FColorSpace::GetWorking();
127   Объявляет — FMatrix44f ColorSpaceMtx = UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(SourceColorSpace, Working));
128   Записывает в ColorSpaceMtx значение ColorSpaceMtx.ApplyScale(NormalizationFactor)
130   Если (Format == EMediaTextureSampleFormat::CharNV12)
136     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(GlobalShaderMap);
137     Объявляет — TShaderMapRef<FNV12ConvertPS> PixelShader(GlobalShaderMap);
138     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
139     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
140     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
142     Объявляет — FShaderResourceViewRHIRef Y_SRV = RHICmdList.CreateShaderResourceView( YTex, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(YTex) .SetMipRange(0, 1) .SetFormat(PF_G8));
148     Объявляет — FShaderResourceViewRHIRef UV_SRV = RHICmdList.CreateShaderResourceView( UVTex, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(UVTex) .SetMipRange(0, 1) .SetFormat(PF_R8G8));
155     Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, FIntPoint(YWidth, YHeight), Y_SRV, UV_SRV, FIntPoint(YWidth, YHeight), YUVMtx, EncodingType, ColorSpaceMtx, false)
157   Иначе
163     Объявляет — TShaderMapRef<FP010ConvertPS> PixelShader(GlobalShaderMap);
164     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(GlobalShaderMap);
165     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
166     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
167     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
169     Объявляет — FShaderResourceViewRHIRef Y_SRV = RHICmdList.CreateShaderResourceView( YTex, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(YTex) .SetMipRange(0, 1) .SetFormat(PF_G16));
175     Объявляет — FShaderResourceViewRHIRef UV_SRV = RHICmdList.CreateShaderResourceView( UVTex, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(UVTex) .SetMipRange(0, 1) .SetFormat(PF_G16R16));
183     Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, FIntPoint(YWidth, YHeight), Y_SRV, UV_SRV, FIntPoint(YWidth, YHeight), YUVMtx, ColorSpaceMtx, EncodingType)
187   Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
188   Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
189   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, YWidth, YHeight, 1.0f)
191   Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
193   Вызывает RHICmdList.EndRenderPass()
194   Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
196   Вызывает CFRelease(YTextureRef)
197   Вызывает CFRelease(UVTextureRef)
199 Иначе
201   Если (Format == EMediaTextureSampleFormat::Y416)
211     Объявляет — int32 Width = CVPixelBufferGetWidth(InImageBufferRef);
212     Объявляет — int32 Height = CVPixelBufferGetHeight(InImageBufferRef);
214     Объявляет — CVMetalTextureRef TextureRef = nullptr;
215     Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, InImageBufferRef, nullptr, MTLPixelFormatRGBA16Unorm, Width, Height, 0, &TextureRef);
216     Вызывает check(Result == kCVReturnSuccess)
217     Вызывает check(TextureRef)
219     Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
221     Записывает в InDstTexture значение MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_R16G16B16A16_UNORM, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureRef)
222     Вызывает CFRelease(TextureRef)
224   Иначе
234     Объявляет — int32 Width = CVPixelBufferGetWidth(InImageBufferRef);
235     Объявляет — int32 Height = CVPixelBufferGetHeight(InImageBufferRef);
237     Объявляет — CVMetalTextureRef TextureRef = nullptr;
238     Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, InImageBufferRef, nullptr, MTLPixelFormatBGRA8Unorm_sRGB, Width, Height, 0, &TextureRef);
239     Вызывает check(Result == kCVReturnSuccess)
240     Вызывает check(TextureRef)
242     Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
244     Записывает в InDstTexture значение MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureRef)
245     Вызывает CFRelease(TextureRef)
```

<a id="sym-450345"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 256 · function

```
FElectraTextureSample::FElectraTextureSample(const TWeakPtr<FElectraMediaTexConvApple,ESPMode::ThreadSafe> & InTexConv)
```

AST · строки 256–259

```
257 Инициализирует — : TexConv(InTexConv)
258 Пустое тело функции.
```

<a id="sym-450346"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 261 · function

```
FElectraTextureSample::~FElectraTextureSample()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

Передаёт управление ShutdownPoolable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает ShutdownPoolable()
```

<a id="sym-450347"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 267 · function

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 267–270

```
269 Возвращает nullptr
```

<a id="sym-450348"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 272 · function

```
void FElectraTextureSample::ShutdownPoolable()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 272–285

```
274 Если (bWasShutDown)
276   Завершает вызов без значения
278 Вызывает Buffer.Reset()
279 Если (ImageBufferRef)
281   Вызывает CFRelease(ImageBufferRef)
282   Записывает в ImageBufferRef значение nullptr
284 Вызывает IElectraTextureSampleBase::ShutdownPoolable()
```

<a id="sym-450349"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 287 · function

```
bool FElectraTextureSample::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 287–367

```
289 Если (ImageBufferRef)
291   Объявляет — OSType PixelFormat = CVPixelBufferGetPixelFormatType(ImageBufferRef);
292   Выбор ветви — switch(PixelFormat)
294     Ветка kCVPixelFormatType_4444AYpCbCr16
296       Записывает в SampleFormat значение EMediaTextureSampleFormat::Y416
297       Выходит из ближайшего цикла или switch — break;
299     Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
300     Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
302       Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
303       Выходит из ближайшего цикла или switch — break;
305     Ветка default
307       Записывает в SampleFormat значение EMediaTextureSampleFormat::P010
308       Выходит из ближайшего цикла или switch — break;
311   Возвращает true
313 Иначе
315   Выбор ветви — switch(PixelFormat)
317     Ветка EPixelFormat::PF_DXT1
319       Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT1
320       Выходит из ближайшего цикла или switch — break;
322     Ветка EPixelFormat::PF_DXT5
324       Выбор ветви — switch(PixelFormatEncoding)
326         Ветка EElectraTextureSamplePixelEncoding::YCoCg
328           Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5
329           Выходит из ближайшего цикла или switch — break;
331         Ветка EElectraTextureSamplePixelEncoding::YCoCg_Alpha
333           Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
334           Выходит из ближайшего цикла или switch — break;
336         Ветка EElectraTextureSamplePixelEncoding::Native
338           Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT5
339           Выходит из ближайшего цикла или switch — break;
341         Ветка default
343           Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
344           Возвращает false
347       Выходит из ближайшего цикла или switch — break;
349     Ветка EPixelFormat::PF_BC4
351       Записывает в SampleFormat значение EMediaTextureSampleFormat::BC4
352       Выходит из ближайшего цикла или switch — break;
354     Ветка EPixelFormat::PF_NV12
356       Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
357       Выходит из ближайшего цикла или switch — break;
359     Ветка default
361       Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
362       Возвращает false
365   Возвращает true
```

<a id="sym-450350"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 370 · function

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 370–373

```
372 Возвращает SampleFormat
```

<a id="sym-450351"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 375 · function

```
const void * FElectraTextureSample::GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 375–378

```
377 Возвращает Buffer ? Buffer->GetData() : nullptr
```

<a id="sym-450352"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 380 · function

```
uint32 FElectraTextureSample::GetStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 380–383

```
382 Возвращает Stride
```

<a id="sym-450353"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 385 · function

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 385–388

```
387 Возвращает ImageBufferRef != nullptr ? this : nullptr
```

<a id="sym-450354"></a>

## FElectraTextureSample::GetConverterInfoFlags

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 390 · function

```
uint32 FElectraTextureSample::GetConverterInfoFlags() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 390–393

```
392 Возвращает ImageBufferRef && CVPixelBufferIsPlanar(ImageBufferRef) ? ConverterInfoFlags_Default : ConverterInfoFlags_WillCreateOutputTexture
```

<a id="sym-450355"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Apple/ElectraTextureSample_Apple.cpp, строка 395 · function

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC || PLATFORM_IOS
```

AST · строки 395–405

```
397 Если (TSharedPtr<FElectraMediaTexConvApple, ESPMode::ThreadSafe> PinnedTexConv = TexConv.Pin())
399   Вызывает PinnedTexConv->ConvertTexture(InDstTexture, ImageBufferRef, Colorimetry.IsValid() ? bIsFullRange : true, GetFormat(), GetSampleToRGBMatrix(), GetSourceColorSpace(), GetEncodingType(), GetHDRNitsNormalizationFactor())
402   Возвращает true
404 Возвращает false
```

<a id="sym-450356"></a>

## FElectraAudioSample::~FElectraAudioSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraAudioSample.cpp, строка 5 · function

```
FElectraAudioSample::~FElectraAudioSample()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает FMemory::Free(Buffer)
```

<a id="sym-450357"></a>

## FElectraAudioSample::AllocateFor

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraAudioSample.cpp, строка 10 · function

```
bool FElectraAudioSample::AllocateFor(EMediaAudioSampleFormat InFormat,uint32 InNumChannels,uint32 InNumFrames)
```

AST · строки 10–29

```
12 Вызывает check(InFormat == EMediaAudioSampleFormat::Float)
14 Объявляет — uint32 NumBytesNeeded = sizeof(float) * InNumChannels * InNumFrames;
15 Если (NumBytesNeeded > NumBytesAllocated)
17   Записывает в Buffer значение FMemory::Realloc(Buffer, NumBytesNeeded)
18   Если (!Buffer)
20     Записывает в NumBytesAllocated значение 0
21     Возвращает false
23   Записывает в NumBytesAllocated значение NumBytesNeeded
25 Записывает в MediaAudioSampleFormat значение InFormat
26 Записывает в NumChannels значение InNumChannels
27 Записывает в NumFrames значение InNumFrames
28 Возвращает true
```

<a id="sym-450358"></a>

## FElectraAudioSample::SetParameters

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraAudioSample.cpp, строка 31 · function

```
void FElectraAudioSample::SetParameters(uint32 InSampleRate,const FMediaTimeStamp & InTime,const FTimespan & InDuration)
```

AST · строки 31–36

```
33 Записывает в SampleRate значение InSampleRate
34 Записывает в MediaTimeStamp значение InTime
35 Записывает в Duration значение InDuration
```

<a id="sym-450359"></a>

## FElectraAudioSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraAudioSample.cpp, строка 39 · function

```
void FElectraAudioSample::ShutdownPoolable()
```

AST · строки 39–43

```
41 Вызывает ReleaseDelegate.ExecuteIfBound(this)
42 Вызывает ReleaseDelegate.Unbind()
```

<a id="sym-450360"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraSamplesModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraSamples)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450361"></a>

## FElectraSamplesModule::StartupModule

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraSamplesModule.cpp, строка 19 · function

```
void FElectraSamplesModule::StartupModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-450362"></a>

## FElectraSamplesModule::ShutdownModule

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraSamplesModule.cpp, строка 23 · function

```
void FElectraSamplesModule::ShutdownModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-450363"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraSamplesModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FElectraSamplesModule,ElectraSamples)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450364"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraSamplesModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraSamples,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450365"></a>

## __anon34d22b9f0111::CreateTimecodeFromMPEGDefinition

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 22 · function

```
TOptional<FTimecode> __anon34d22b9f0111::CreateTimecodeFromMPEGDefinition(TOptional<FFrameRate> & OutFramerate,const IVideoDecoderTimecode::FMPEGDefinition * InMPEGTimecode)
```

AST · строки 22–38

```
24 Если (InMPEGTimecode->timing_info_present_flag)
31   Объявляет — const double TotalSeconds = static_cast<double>(InMPEGTimecode->clockTimestamp) / static_cast<double>(InMPEGTimecode->time_scale);
32   Записывает в OutFramerate значение FFrameRate(InMPEGTimecode->time_scale, InMPEGTimecode->num_units_in_tick)
33   Объявляет — const FFrameTime FrameTime = OutFramerate.GetValue().AsFrameTime(TotalSeconds);
34   Объявляет — const bool bDropFrame = InMPEGTimecode->ct_type > 1;
35   Возвращает FTimecode::FromFrameTime(FrameTime, OutFramerate.GetValue(), bDropFrame)
37 Возвращает TOptional<FTimecode>()
```

<a id="sym-450366"></a>

## IElectraTextureSampleBase::InitializeCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 62 · function

```
void IElectraTextureSampleBase::InitializeCommon(const Electra::FParamDict & InParams)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 62–270

```
65 Если (InParams.HaveKey(IDecoderOutputOptionNames::HDRInfo))
67   Записывает в HDRInfo значение InParams.GetValue(IDecoderOutputOptionNames::HDRInfo).GetSharedPointer<const IVideoDecoderHDRInformation>()
70 Если (InParams.HaveKey(IDecoderOutputOptionNames::Colorimetry))
72   Записывает в Colorimetry значение InParams.GetValue(IDecoderOutputOptionNames::Colorimetry).GetSharedPointer<const IVideoDecoderColorimetry>()
75 Если (InParams.HaveKey(IDecoderOutputOptionNames::Timecode))
77   Записывает в Timecode значение CreateTimecodeFromMPEGDefinition(Framerate, InParams.GetValue(IDecoderOutputOptionNames::Timecode).GetSharedPointer<const IVideoDecoderTimecode>()->GetMPEGDefinition())
79 Иначе
79   Если (InParams.HaveKey(IDecoderOutputOptionNames::TMCDTimecode))
81     Записывает в Timecode значение InParams.GetValue(IDecoderOutputOptionNames::TMCDTimecode).GetTimecode()
82     Записывает в Framerate значение InParams.GetValue(IDecoderOutputOptionNames::TMCDFramerate).SafeGetFramerate()
86 Объявляет — uint8 ColorPrimaries = ElectraColorimetryUtils::DefaultMPEGColorPrimaries;
87 Объявляет — uint8 TransferCharacteristics = ElectraColorimetryUtils::DefaultMPEGMatrixCoefficients;
88 Объявляет — uint8 MatrixCoefficients = ElectraColorimetryUtils::DefaultMPEGTransferCharacteristics;
89 Если (Colorimetry.IsValid())
91   Записывает в bIsFullRange значение Colorimetry->GetMPEGDefinition()->VideoFullRangeFlag != 0
92   Записывает в ColorPrimaries значение Colorimetry->GetMPEGDefinition()->ColourPrimaries
93   Записывает в TransferCharacteristics значение Colorimetry->GetMPEGDefinition()->TransferCharacteristics
94   Записывает в MatrixCoefficients значение Colorimetry->GetMPEGDefinition()->MatrixCoefficients
97 Записывает в PixelFormat значение static_cast<EPixelFormat>(InParams.GetValue(IDecoderOutputOptionNames::PixelFormat).SafeGetInt64((int64)EPixelFormat::PF_Unknown))
98 Объявляет — uint8 NumBits = 8;
99 Если (!IsDXTCBlockCompressedTextureFormat(PixelFormat))
101   Если (PixelFormat == PF_NV12)
103     Записывает в NumBits значение 8
105   Иначе
105     Если (PixelFormat == PF_A2B10G10R10)
107       Записывает в NumBits значение 10
109     Иначе
109       Если (PixelFormat == PF_P010)
111         Записывает в NumBits значение 16
113       Иначе
115         Записывает в NumBits значение (8 * GPixelFormats[PixelFormat].BlockBytes) / GPixelFormats[PixelFormat].NumComponents
118 Записывает в PixelFormatEncoding значение static_cast<EElectraTextureSamplePixelEncoding>(InParams.GetValue(IDecoderOutputOptionNames::PixelEncoding).SafeGetInt64((int64)EElectraTextureSamplePixelEncoding::Native))
119 Записывает в PixelDataScale значение static_cast<float>(InParams.GetValue(IDecoderOutputOptionNames::PixelDataScale).SafeGetDouble(1.0))
121 Объявляет — FVector Off = FVector::Zero();
122 Объявляет — const FMatrix* Mtx = nullptr;
125 Вызывает DisplayMasteringColorSpace.Reset()
126 Записывает в DisplayMasteringLuminanceMin значение -1.0f
127 Записывает в DisplayMasteringLuminanceMax значение -1.0f
128 Записывает в MaxCLL значение 0
129 Записывает в MaxFALL значение 0
132 Если (HDRInfo.IsValid())
135   Если (auto ColorVolume = HDRInfo->GetMasteringDisplayColourVolume())
138     Если (ColorVolume->display_primaries_x[0] > FMath::Max(ColorVolume->display_primaries_x[1], ColorVolume->display_primaries_x[2]) && // Red has largest X ColorVolume->display_primaries_y[1] > FMath::Max(ColorVolume->display_primaries_y[0], ColorVolume->display_primaries_y[2]) && // Green has largest Y ColorVolume->display_primaries_x[2] <= ColorVolume->display_primaries_x[0] && // Blue's X is smaller than Red's ColorVolume->display_primaries_y[2] <= ColorVolume->display_primaries_y[0] && // Blue's Y is smaller than Red's ColorVolume->display_primaries_x[2] <= ColorVolume->display_primaries_x[1] && // Blue's X is smaller or same than Green's ColorVolume->display_primaries_x[1] <= ColorVolume->display_primaries_x[0])
145       Записывает в DisplayMasteringColorSpace значение UE::Color::FColorSpace(FVector2d(ColorVolume->display_primaries_x[0], ColorVolume->display_primaries_y[0]), FVector2d(ColorVolume->display_primaries_x[1], ColorVolume->display_primaries_y[1]), FVector2d(ColorVolume->display_primaries_x[2], ColorVolume->display_primaries_y[2]), FVector2d(ColorVolume->white_point_x, ColorVolume->white_point_y))
151     Записывает в DisplayMasteringLuminanceMin значение ColorVolume->min_display_mastering_luminance
152     Записывает в DisplayMasteringLuminanceMax значение ColorVolume->max_display_mastering_luminance
156   Если (auto ContentLightLevelInfo = HDRInfo->GetContentLightLevelInfo())
158     Записывает в MaxCLL значение ContentLightLevelInfo->max_content_light_level
159     Записывает в MaxFALL значение ContentLightLevelInfo->max_pic_average_light_level
164 Записывает в SourceColorSpace значение UE::Color::FColorSpace(ElectraColorimetryUtils::TranslateMPEGColorPrimaries(ColorPrimaries))
167 Выбор ветви — switch(ElectraColorimetryUtils::TranslateMPEGMatrixCoefficients(MatrixCoefficients))
169   Ветка UE::Color::EColorSpace::None
172     Выходит из ближайшего цикла или switch — break;
174   Ветка UE::Color::EColorSpace::sRGB
176     Записывает в Mtx значение bIsFullRange ? &MediaShaders::YuvToRgbRec709Unscaled : &MediaShaders::YuvToRgbRec709Scaled
177     Выходит из ближайшего цикла или switch — break;
179   Ветка UE::Color::EColorSpace::Rec2020
181     Записывает в Mtx значение bIsFullRange ? &MediaShaders::YuvToRgbRec2020Unscaled : &MediaShaders::YuvToRgbRec2020Scaled
182     Выходит из ближайшего цикла или switch — break;
184   Ветка default
186     Вызывает check(!"*** Unexpected matrix coefficients!")
187     Записывает в Mtx значение bIsFullRange ? &MediaShaders::YuvToRgbRec709Unscaled : &MediaShaders::YuvToRgbRec709Scaled
188     Выходит из ближайшего цикла или switch — break;
193 Записывает в ColorEncoding значение ElectraColorimetryUtils::TranslateMPEGTransferCharacteristics(TransferCharacteristics)
195 Если (Mtx)
198   Выбор ветви — switch(NumBits)
200     Ветка 8
202       Записывает в Off значение bIsFullRange ? MediaShaders::YUVOffsetNoScale8bits : MediaShaders::YUVOffset8bits
203       Выходит из ближайшего цикла или switch — break;
205     Ветка 10
207       Записывает в Off значение bIsFullRange ? MediaShaders::YUVOffsetNoScale10bits : MediaShaders::YUVOffset10bits
208       Выходит из ближайшего цикла или switch — break;
210     Ветка 16
212       Записывает в Off значение bIsFullRange ? MediaShaders::YUVOffsetNoScale16bits : MediaShaders::YUVOffset16bits
213       Выходит из ближайшего цикла или switch — break;
215     Ветка 32
217       Записывает в Off значение bIsFullRange ? MediaShaders::YUVOffsetNoScaleFloat : MediaShaders::YUVOffsetFloat
218       Выходит из ближайшего цикла или switch — break;
220     Ветка default
222       Вызывает check(!"Unexpected number of bits per channel!")
223       Выходит из ближайшего цикла или switch — break;
230 Объявляет — float DataScale = GetSampleDataScale(NumBits == 10);
233 Объявляет — float NormScale = PixelFormat == PF_P010 ? 65535.0f / 65472.0f : 1.0f;
236 Объявляет — FMatrix PreMtx = FMatrix::Identity;
237 Записывает в PreMtx.M[0][0] значение DataScale * NormScale
238 Записывает в PreMtx.M[1][1] значение DataScale * NormScale
239 Записывает в PreMtx.M[2][2] значение DataScale * NormScale
240 Записывает в PreMtx.M[0][3] значение -Off.X
241 Записывает в PreMtx.M[1][3] значение -Off.Y
242 Записывает в PreMtx.M[2][3] значение -Off.Z
245 Записывает в SampleToRgbMtx значение FMatrix44f(Mtx ? (*Mtx * PreMtx) : PreMtx)
248 Записывает в YuvToRgbMtx значение Mtx
252 Объявляет — Electra::FTimeValue PTS(InParams.GetValue(IDecoderOutputOptionNames::PTS).GetTimeValue());
253 Записывает в PresentationTimeStamp значение FMediaTimeStamp(PTS.GetAsTimespan(), PTS.GetSequenceIndex())
255 Записывает в Duration значение InParams.GetValue(IDecoderOutputOptionNames::Duration).GetTimeValue().GetAsTimespan()
257 Записывает в ImageOutputDim.X значение (int32)InParams.GetValue(IDecoderOutputOptionNames::Width).SafeGetInt64(0)
258 Записывает в ImageOutputDim.Y значение (int32)InParams.GetValue(IDecoderOutputOptionNames::Height).SafeGetInt64(0)
259 Записывает в AspectRatio значение ((double)ImageOutputDim.X / (double)ImageOutputDim.Y) * InParams.GetValue(IDecoderOutputOptionNames::AspectRatio).SafeGetDouble(1.0)
260 Записывает в Orientation значение (EMediaOrientation)InParams.GetValue(IDecoderOutputOptionNames::Orientation).SafeGetInt64((int64)EMediaOrientation::Original)
262 Записывает в CropLeft значение (int32)InParams.GetValue(IDecoderOutputOptionNames::CropLeft).SafeGetInt64(0)
263 Записывает в CropTop значение (int32)InParams.GetValue(IDecoderOutputOptionNames::CropTop).SafeGetInt64(0)
264 Записывает в CropRight значение (int32)InParams.GetValue(IDecoderOutputOptionNames::CropRight).SafeGetInt64(0)
265 Записывает в CropBottom значение (int32)InParams.GetValue(IDecoderOutputOptionNames::CropBottom).SafeGetInt64(0)
266 Записывает в ImageDim.X значение ImageOutputDim.X + (CropLeft + CropRight)
267 Записывает в ImageDim.Y значение ImageOutputDim.Y + (CropTop + CropBottom)
269 Записывает в bWasShutDown значение false
```

<a id="sym-450367"></a>

## IElectraTextureSampleBase::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 272 · function

```
bool IElectraTextureSampleBase::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–275

```
274 Возвращает true
```

<a id="sym-450368"></a>

## IElectraTextureSampleBase::GetReleaseDelegate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 277 · function

```
IElectraTextureSampleBase::FReleaseDelegate & IElectraTextureSampleBase::GetReleaseDelegate()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Границы Ctags · строки 277–280

```
279 Возвращает ReleaseDelegate
```

<a id="sym-450369"></a>

## IElectraTextureSampleBase::~IElectraTextureSampleBase

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 285 · function

```
IElectraTextureSampleBase::~IElectraTextureSampleBase()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Передаёт управление ShutdownPoolable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает ShutdownPoolable()
```

<a id="sym-450370"></a>

## IElectraTextureSampleBase::IsCacheable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 290 · function

```
bool IElectraTextureSampleBase::IsCacheable() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 290–293

```
292 Возвращает true
```

<a id="sym-450371"></a>

## IElectraTextureSampleBase::InitializePoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 295 · function

```
void IElectraTextureSampleBase::InitializePoolable()
```

AST · строки 295–297

```
296 Пустое тело функции.
```

<a id="sym-450372"></a>

## IElectraTextureSampleBase::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 299 · function

```
void IElectraTextureSampleBase::ShutdownPoolable()
```

AST · строки 299–308

```
301 Если (!bWasShutDown)
303   Вызывает ReleaseDelegate.ExecuteIfBound(this)
305   Вызывает ReleaseDelegate.Unbind()
306   Записывает в bWasShutDown значение true
```

<a id="sym-450373"></a>

## IElectraTextureSampleBase::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 310 · function

```
bool IElectraTextureSampleBase::IsReadyForReuse()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 310–313

```
312 Возвращает true
```

<a id="sym-450374"></a>

## IElectraTextureSampleBase::GetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 315 · function

```
FIntPoint IElectraTextureSampleBase::GetDim() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 315–318

```
317 Возвращает ImageDim
```

<a id="sym-450375"></a>

## IElectraTextureSampleBase::SetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 320 · function

```
void IElectraTextureSampleBase::SetDim(const FIntPoint & InDim)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Выполняет присваивание ImageDim из InDim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в ImageDim значение InDim
```

<a id="sym-450376"></a>

## IElectraTextureSampleBase::GetOutputDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 325 · function

```
FIntPoint IElectraTextureSampleBase::GetOutputDim() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 325–328

```
327 Возвращает ImageOutputDim
```

<a id="sym-450377"></a>

## IElectraTextureSampleBase::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 330 · function

```
FMediaTimeStamp IElectraTextureSampleBase::GetTime() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 330–333

```
332 Возвращает PresentationTimeStamp
```

<a id="sym-450378"></a>

## IElectraTextureSampleBase::SetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 335 · function

```
void IElectraTextureSampleBase::SetTime(const FMediaTimeStamp & InTime)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Выполняет присваивание PresentationTimeStamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в PresentationTimeStamp значение InTime
```

<a id="sym-450379"></a>

## IElectraTextureSampleBase::SetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 340 · function

```
void IElectraTextureSampleBase::SetDuration(const FTimespan & InDuration)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Выполняет присваивание Duration из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в Duration значение InDuration
```

<a id="sym-450380"></a>

## IElectraTextureSampleBase::GetColorimetry

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 345 · function

```
TSharedPtr<const IVideoDecoderColorimetry,ESPMode::ThreadSafe> IElectraTextureSampleBase::GetColorimetry() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 345–348

```
347 Возвращает Colorimetry
```

<a id="sym-450381"></a>

## IElectraTextureSampleBase::GetPixelFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 350 · function

```
EPixelFormat IElectraTextureSampleBase::GetPixelFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 350–353

```
352 Возвращает PixelFormat
```

<a id="sym-450382"></a>

## IElectraTextureSampleBase::GetPixelFormatEncoding

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 355 · function

```
EElectraTextureSamplePixelEncoding IElectraTextureSampleBase::GetPixelFormatEncoding() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 355–358

```
357 Возвращает PixelFormatEncoding
```

<a id="sym-450383"></a>

## IElectraTextureSampleBase::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 360 · function

```
FTimespan IElectraTextureSampleBase::GetDuration() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 360–363

```
362 Возвращает Duration
```

<a id="sym-450384"></a>

## IElectraTextureSampleBase::GetTimecode

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 365 · function

```
TOptional<FTimecode> IElectraTextureSampleBase::GetTimecode() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 365–368

```
367 Возвращает Timecode
```

<a id="sym-450385"></a>

## IElectraTextureSampleBase::GetFramerate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 370 · function

```
TOptional<FFrameRate> IElectraTextureSampleBase::GetFramerate() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 370–373

```
372 Возвращает Framerate
```

<a id="sym-450386"></a>

## IElectraTextureSampleBase::GetAspectRatio

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 375 · function

```
double IElectraTextureSampleBase::GetAspectRatio() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 375–378

```
377 Возвращает AspectRatio
```

<a id="sym-450387"></a>

## IElectraTextureSampleBase::GetOrientation

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 380 · function

```
EMediaOrientation IElectraTextureSampleBase::GetOrientation() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 380–383

```
382 Возвращает Orientation
```

<a id="sym-450388"></a>

## IElectraTextureSampleBase::IsOutputSrgb

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 385 · function

```
bool IElectraTextureSampleBase::IsOutputSrgb() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Результат определяет оператор == для левого операнда ColorEncoding и правого операнда UE::Color::EEncoding::sRGB.

AST · строки 385–388

```
387 Возвращает ColorEncoding == UE::Color::EEncoding::sRGB
```

<a id="sym-450389"></a>

## IElectraTextureSampleBase::GetYUVToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 390 · function

```
const FMatrix & IElectraTextureSampleBase::GetYUVToRGBMatrix() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Границы Ctags · строки 390–393

```
392 Возвращает YuvToRgbMtx ? *YuvToRgbMtx : FMatrix::Identity
```

<a id="sym-450390"></a>

## IElectraTextureSampleBase::GetFullRange

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 395 · function

```
bool IElectraTextureSampleBase::GetFullRange() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 395–398

```
397 Возвращает bIsFullRange
```

<a id="sym-450391"></a>

## IElectraTextureSampleBase::GetSampleToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 400 · function

```
FMatrix44f IElectraTextureSampleBase::GetSampleToRGBMatrix() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 400–403

```
402 Возвращает SampleToRgbMtx
```

<a id="sym-450392"></a>

## IElectraTextureSampleBase::GetSourceColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 405 · function

```
const UE::Color::FColorSpace & IElectraTextureSampleBase::GetSourceColorSpace() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

Границы Ctags · строки 405–408

```
407 Возвращает SourceColorSpace
```

<a id="sym-450393"></a>

## IElectraTextureSampleBase::GetEncodingType

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 410 · function

```
UE::Color::EEncoding IElectraTextureSampleBase::GetEncodingType() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 410–413

```
412 Возвращает ColorEncoding
```

<a id="sym-450394"></a>

## IElectraTextureSampleBase::GetHDRNitsNormalizationFactor

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 415 · function

```
float IElectraTextureSampleBase::GetHDRNitsNormalizationFactor() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 415–420

```
419 Возвращает UE::Color::GetReferenceWhiteLinearScale(GetEncodingType(), UE::Color::EReferenceWhite::BT2408)
```

<a id="sym-450395"></a>

## IElectraTextureSampleBase::GetDisplayMasteringLuminance

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 422 · function

```
bool IElectraTextureSampleBase::GetDisplayMasteringLuminance(float & OutMin,float & OutMax) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 422–431

```
424 Если (DisplayMasteringLuminanceMin < 0.0f && DisplayMasteringLuminanceMax < 0.0f)
426   Возвращает false
428 Записывает в OutMin значение DisplayMasteringLuminanceMin
429 Записывает в OutMax значение DisplayMasteringLuminanceMax
430 Возвращает true
```

<a id="sym-450396"></a>

## IElectraTextureSampleBase::GetDisplayMasteringColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 433 · function

```
TOptional<UE::Color::FColorSpace> IElectraTextureSampleBase::GetDisplayMasteringColorSpace() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 433–436

```
435 Возвращает DisplayMasteringColorSpace
```

<a id="sym-450397"></a>

## IElectraTextureSampleBase::GetMaxLuminanceLevels

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 438 · function

```
bool IElectraTextureSampleBase::GetMaxLuminanceLevels(uint16 & OutCLL,uint16 & OutFALL) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 438–447

```
440 Если (MaxCLL == 0 && MaxFALL == 0)
442   Возвращает false
444 Записывает в OutCLL значение MaxCLL
445 Записывает в OutFALL значение MaxFALL
446 Возвращает true
```

<a id="sym-450398"></a>

## IElectraTextureSampleBase::GetToneMapMethod

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 449 · function

```
MediaShaders::EToneMapMethod IElectraTextureSampleBase::GetToneMapMethod() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 449–461

```
451 Если (GetEncodingType() == UE::Color::EEncoding::sRGB || GetEncodingType() == UE::Color::EEncoding::Linear)
453   Возвращает MediaShaders::EToneMapMethod::None
455 Иначе
457   Объявляет — const int32 ToneMapMethod = FMath::Clamp(CVarElectraHdrToneMapMethod->GetInt(), 0, static_cast<int32>(MediaShaders::EToneMapMethod::MAX) - 1);
459   Возвращает static_cast<MediaShaders::EToneMapMethod>(ToneMapMethod)
```

<a id="sym-450399"></a>

## IElectraTextureSampleBase::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 463 · function

```
float IElectraTextureSampleBase::GetSampleDataScale(bool b10Bit) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 463–466

```
465 Возвращает PixelDataScale
```

<a id="sym-450400"></a>

## IElectraTextureSampleBase::~IElectraTextureSampleBase

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 471 · function

```
IElectraTextureSampleBase::~IElectraTextureSampleBase()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 471–472

```
472 Пустое тело функции.
```

<a id="sym-450401"></a>

## IElectraTextureSampleBase::InitializeCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 474 · function

```
void IElectraTextureSampleBase::InitializeCommon(const Electra::FParamDict & InParams)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 474–475

```
475 Пустое тело функции.
```

<a id="sym-450402"></a>

## IElectraTextureSampleBase::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 477 · function

```
bool IElectraTextureSampleBase::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 477–478

```
478 Возвращает true
```

<a id="sym-450403"></a>

## IElectraTextureSampleBase::GetReleaseDelegate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 480 · function

```
IElectraTextureSampleBase::FReleaseDelegate & IElectraTextureSampleBase::GetReleaseDelegate()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Границы Ctags · строки 480–481

```
481 Возвращает ReleaseDelegate
```

<a id="sym-450404"></a>

## IElectraTextureSampleBase::IsCacheable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 483 · function

```
bool IElectraTextureSampleBase::IsCacheable() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 483–484

```
484 Возвращает true
```

<a id="sym-450405"></a>

## IElectraTextureSampleBase::GetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 486 · function

```
FIntPoint IElectraTextureSampleBase::GetDim() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Возвращает результат FIntPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–487

```
487 Возвращает FIntPoint()
```

<a id="sym-450406"></a>

## IElectraTextureSampleBase::SetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 489 · function

```
void IElectraTextureSampleBase::SetDim(const FIntPoint & InDim)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 489–490

```
490 Пустое тело функции.
```

<a id="sym-450407"></a>

## IElectraTextureSampleBase::GetOutputDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 492 · function

```
FIntPoint IElectraTextureSampleBase::GetOutputDim() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Возвращает результат FIntPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–493

```
493 Возвращает FIntPoint()
```

<a id="sym-450408"></a>

## IElectraTextureSampleBase::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 495 · function

```
FMediaTimeStamp IElectraTextureSampleBase::GetTime() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Возвращает результат FMediaTimeStamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–496

```
496 Возвращает FMediaTimeStamp()
```

<a id="sym-450409"></a>

## IElectraTextureSampleBase::SetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 498 · function

```
void IElectraTextureSampleBase::SetTime(const FMediaTimeStamp & InTime)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 498–499

```
499 Пустое тело функции.
```

<a id="sym-450410"></a>

## IElectraTextureSampleBase::SetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 501 · function

```
void IElectraTextureSampleBase::SetDuration(const FTimespan & InDuration)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 501–502

```
502 Пустое тело функции.
```

<a id="sym-450411"></a>

## IElectraTextureSampleBase::GetColorimetry

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 504 · function

```
TSharedPtr<const IVideoDecoderColorimetry,ESPMode::ThreadSafe> IElectraTextureSampleBase::GetColorimetry() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 504–505

```
505 Возвращает nullptr
```

<a id="sym-450412"></a>

## IElectraTextureSampleBase::GetPixelFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 507 · function

```
EPixelFormat IElectraTextureSampleBase::GetPixelFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 507–508

```
508 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-450413"></a>

## IElectraTextureSampleBase::GetPixelFormatEncoding

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 510 · function

```
EElectraTextureSamplePixelEncoding IElectraTextureSampleBase::GetPixelFormatEncoding() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 510–511

```
511 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-450414"></a>

## IElectraTextureSampleBase::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 513 · function

```
FTimespan IElectraTextureSampleBase::GetDuration() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Возвращает результат FTimespan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–514

```
514 Возвращает FTimespan()
```

<a id="sym-450415"></a>

## IElectraTextureSampleBase::GetTimecode

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 516 · function

```
TOptional<FTimecode> IElectraTextureSampleBase::GetTimecode() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 516–517

```
517 Возвращает TOptional<FTimecode>()
```

<a id="sym-450416"></a>

## IElectraTextureSampleBase::GetFramerate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 519 · function

```
TOptional<FFrameRate> IElectraTextureSampleBase::GetFramerate() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 519–520

```
520 Возвращает TOptional<FFrameRate>()
```

<a id="sym-450417"></a>

## IElectraTextureSampleBase::GetAspectRatio

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 522 · function

```
double IElectraTextureSampleBase::GetAspectRatio() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 522–523

```
523 Возвращает 1.0
```

<a id="sym-450418"></a>

## IElectraTextureSampleBase::GetOrientation

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 525 · function

```
EMediaOrientation IElectraTextureSampleBase::GetOrientation() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 525–526

```
526 Возвращает EMediaOrientation::Original
```

<a id="sym-450419"></a>

## IElectraTextureSampleBase::IsOutputSrgb

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 528 · function

```
bool IElectraTextureSampleBase::IsOutputSrgb() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 528–529

```
529 Возвращает true
```

<a id="sym-450420"></a>

## IElectraTextureSampleBase::GetYUVToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 531 · function

```
const FMatrix & IElectraTextureSampleBase::GetYUVToRGBMatrix() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Границы Ctags · строки 531–532

```
532 Возвращает FMatrix::Identity
```

<a id="sym-450421"></a>

## IElectraTextureSampleBase::GetFullRange

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 534 · function

```
bool IElectraTextureSampleBase::GetFullRange() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 534–535

```
535 Возвращает false
```

<a id="sym-450422"></a>

## IElectraTextureSampleBase::GetSampleToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 537 · function

```
FMatrix44f IElectraTextureSampleBase::GetSampleToRGBMatrix() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 537–538

```
538 Возвращает SampleToRgbMtx
```

<a id="sym-450423"></a>

## IElectraTextureSampleBase::GetSourceColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 540 · function

```
const UE::Color::FColorSpace & IElectraTextureSampleBase::GetSourceColorSpace() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Границы Ctags · строки 540–541

```
541 Возвращает SourceColorSpace
```

<a id="sym-450424"></a>

## IElectraTextureSampleBase::GetEncodingType

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 543 · function

```
UE::Color::EEncoding IElectraTextureSampleBase::GetEncodingType() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 543–544

```
544 Возвращает ColorEncoding
```

<a id="sym-450425"></a>

## IElectraTextureSampleBase::GetHDRNitsNormalizationFactor

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 546 · function

```
float IElectraTextureSampleBase::GetHDRNitsNormalizationFactor() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 546–547

```
547 Возвращает 1.0f
```

<a id="sym-450426"></a>

## IElectraTextureSampleBase::GetDisplayMasteringLuminance

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 549 · function

```
bool IElectraTextureSampleBase::GetDisplayMasteringLuminance(float & OutMin,float & OutMax) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–550

```
550 Возвращает false
```

<a id="sym-450427"></a>

## IElectraTextureSampleBase::GetDisplayMasteringColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 552 · function

```
TOptional<UE::Color::FColorSpace> IElectraTextureSampleBase::GetDisplayMasteringColorSpace() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 552–553

```
553 Возвращает DisplayMasteringColorSpace
```

<a id="sym-450428"></a>

## IElectraTextureSampleBase::GetMaxLuminanceLevels

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 555 · function

```
bool IElectraTextureSampleBase::GetMaxLuminanceLevels(uint16 & OutCLL,uint16 & OutFALL) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 555–556

```
556 Возвращает false
```

<a id="sym-450429"></a>

## IElectraTextureSampleBase::GetToneMapMethod

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 558 · function

```
MediaShaders::EToneMapMethod IElectraTextureSampleBase::GetToneMapMethod() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 558–559

```
559 Возвращает MediaShaders::EToneMapMethod::None
```

<a id="sym-450430"></a>

## IElectraTextureSampleBase::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/ElectraTextureSampleBase.cpp, строка 561 · function

```
float IElectraTextureSampleBase::GetSampleDataScale(bool b10Bit) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER → #else
```

AST · строки 561–562

```
562 Возвращает 1.0f
```

<a id="sym-450431"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 7 · function

```
FElectraTextureSample::~FElectraTextureSample()
```

Передаёт управление ShutdownPoolable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает ShutdownPoolable()
```

<a id="sym-450432"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 12 · function

```
uint32 FElectraTextureSample::GetStride() const
```

AST · строки 12–15

```
14 Возвращает Stride
```

<a id="sym-450433"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 17 · function

```
const void * FElectraTextureSample::GetBuffer()
```

AST · строки 17–20

```
19 Возвращает Buffer ? Buffer->GetData() : nullptr
```

<a id="sym-450434"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 22 · function

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

AST · строки 22–25

```
24 Возвращает SampleFormat
```

<a id="sym-450435"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 27 · function

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-450436"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 32 · function

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–35

```
34 Возвращает nullptr
```

<a id="sym-450437"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 38 · function

```
void FElectraTextureSample::ShutdownPoolable()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_SERVER
```

AST · строки 38–46

```
40 Если (bWasShutDown)
42   Завершает вызов без значения
44 Вызывает Buffer.Reset()
45 Вызывает IElectraTextureSampleBase::ShutdownPoolable()
```

<a id="sym-450438"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Linux/ElectraTextureSample_Linux.cpp, строка 49 · function

```
bool FElectraTextureSample::FinishInitialization()
```

AST · строки 49–255

```
51 Выбор ветви — switch(PixelFormat)
53   Ветка PF_NV12
55     Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
56     Выходит из ближайшего цикла или switch — break;
58   Ветка PF_P010
60     Записывает в SampleFormat значение EMediaTextureSampleFormat::P010
61     Выходит из ближайшего цикла или switch — break;
63   Ветка PF_DXT1
65     Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT1
66     Выходит из ближайшего цикла или switch — break;
68   Ветка PF_DXT5
70     Выбор ветви — switch(PixelFormatEncoding)
72       Ветка EElectraTextureSamplePixelEncoding::YCoCg
74         Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5
75         Выходит из ближайшего цикла или switch — break;
77       Ветка EElectraTextureSamplePixelEncoding::YCoCg_Alpha
79         Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
80         Выходит из ближайшего цикла или switch — break;
82       Ветка EElectraTextureSamplePixelEncoding::Native
84         Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT5
85         Выходит из ближайшего цикла или switch — break;
87       Ветка default
89         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
90         Возвращает false
93     Выходит из ближайшего цикла или switch — break;
95   Ветка PF_BC4
97     Записывает в SampleFormat значение EMediaTextureSampleFormat::BC4
98     Выходит из ближайшего цикла или switch — break;
100   Ветка PF_A16B16G16R16
102     Выбор ветви — switch(PixelFormatEncoding)
104       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
106         Записывает в SampleFormat значение EMediaTextureSampleFormat::YUVv216
107         Выходит из ближайшего цикла или switch — break;
109       Ветка EElectraTextureSamplePixelEncoding::Y0CbY1Cr
112         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
113         Возвращает false
115       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
117         Записывает в SampleFormat значение EMediaTextureSampleFormat::Y416
118         Выходит из ближайшего цикла или switch — break;
120       Ветка EElectraTextureSamplePixelEncoding::ARGB_BigEndian
122         Записывает в SampleFormat значение EMediaTextureSampleFormat::ARGB16_BIG
123         Выходит из ближайшего цикла или switch — break;
125       Ветка EElectraTextureSamplePixelEncoding::Native
127         Записывает в SampleFormat значение EMediaTextureSampleFormat::ABGR16
128         Выходит из ближайшего цикла или switch — break;
130       Ветка default
132         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
133         Возвращает false
136     Выходит из ближайшего цикла или switch — break;
138   Ветка PF_R16G16B16A16_UNORM
140     Если (PixelFormatEncoding != EElectraTextureSamplePixelEncoding::Native)
142       Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
143       Возвращает false
145     Записывает в SampleFormat значение EMediaTextureSampleFormat::RGBA16
146     Выходит из ближайшего цикла или switch — break;
148   Ветка PF_A32B32G32R32F
150     Выбор ветви — switch(PixelFormatEncoding)
152       Ветка EElectraTextureSamplePixelEncoding::Native
154         Записывает в SampleFormat значение EMediaTextureSampleFormat::FloatRGBA
155         Выходит из ближайшего цикла или switch — break;
157       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
159         Записывает в SampleFormat значение EMediaTextureSampleFormat::R4FL
160         Выходит из ближайшего цикла или switch — break;
162       Ветка default
164         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
165         Возвращает false
168     Выходит из ближайшего цикла или switch — break;
170   Ветка PF_B8G8R8A8
172     Выбор ветви — switch(PixelFormatEncoding)
174       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
176         Записывает в SampleFormat значение EMediaTextureSampleFormat::Char2VUY
177         Выходит из ближайшего цикла или switch — break;
179       Ветка EElectraTextureSamplePixelEncoding::Y0CbY1Cr
181         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYUY2
182         Выходит из ближайшего цикла или switch — break;
184       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
186         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharAYUV
187         Выходит из ближайшего цикла или switch — break;
189       Ветка EElectraTextureSamplePixelEncoding::Native
191         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGRA
192         Выходит из ближайшего цикла или switch — break;
194       Ветка default
196         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
197         Возвращает false
200     Выходит из ближайшего цикла или switch — break;
202   Ветка PF_R8G8B8A8
204     Выбор ветви — switch(PixelFormatEncoding)
206       Ветка EElectraTextureSamplePixelEncoding::Native
208         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharRGBA
209         Выходит из ближайшего цикла или switch — break;
211       Ветка default
213         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
214         Возвращает false
217     Выходит из ближайшего цикла или switch — break;
219   Ветка PF_A2B10G10R10
221     Выбор ветви — switch(PixelFormatEncoding)
223       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
225         Записывает в SampleFormat значение EMediaTextureSampleFormat::YUVv210
226         Выходит из ближайшего цикла или switch — break;
228       Ветка EElectraTextureSamplePixelEncoding::Native
230         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGR10A2
231         Выходит из ближайшего цикла или switch — break;
233       Ветка default
235         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
236         Возвращает false
239     Выходит из ближайшего цикла или switch — break;
241   Ветка default
243     Вызывает check(!"Decoder sample format not supported in Electra texture sample!")
244     Возвращает false
248 Записывает в bCanUseSRGB значение (SampleFormat == EMediaTextureSampleFormat::CharBGRA || SampleFormat == EMediaTextureSampleFormat::CharRGBA || SampleFormat == EMediaTextureSampleFormat::CharBMP || SampleFormat == EMediaTextureSampleFormat::DXT1 || SampleFormat == EMediaTextureSampleFormat::DXT5)
254 Возвращает IElectraTextureSampleBase::FinishInitialization()
```

<a id="sym-450439"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 48 · function

```
FElectraTextureSample::~FElectraTextureSample()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 48–73

```
50 Вызывает ShutdownPoolable()
53 Если (GIsRunning && (TextureDX11.IsValid() || D3D11Device.IsValid()))
55   Операция — struct FRefCountedObjs { ~FRefCountedObjs() { TextureDX11.SafeRelease(); D3D11Device.SafeRelease(); } TRefCountPtr<ID3D11Texture2D> TextureDX11; TRefCountPtr<ID3D11Device> D3D11Device; }
65   Объявляет — FRefCountedObjs* rco = new FRefCountedObjs;
66   Записывает в rco->TextureDX11 значение MoveTemp(TextureDX11)
67   Записывает в rco->D3D11Device значение MoveTemp(D3D11Device)
68   Вызывает Async(EAsyncExecution::TaskGraph, [rco]() { delete rco; })
```

<a id="sym-450440"></a>

## FElectraTextureSample::~FElectraTextureSample::FRefCountedObjs::~FRefCountedObjs

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 57 · function

```
FElectraTextureSample::~FElectraTextureSample::FRefCountedObjs::~FRefCountedObjs()
```

AST · строки 57–61

```
59 Вызывает TextureDX11.SafeRelease()
60 Вызывает D3D11Device.SafeRelease()
```

<a id="sym-450441"></a>

## FElectraTextureSample::~FElectraTextureSample::__anond6285ea80102

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 69 · function

```
FElectraTextureSample::~FElectraTextureSample::__anond6285ea80102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [rco]
70 Операция — delete rco
```

<a id="sym-450442"></a>

## FElectraTextureSample::ClearDX11Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 76 · function

```
void FElectraTextureSample::ClearDX11Vars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 76–80

```
78 Записывает в TextureDX11 значение nullptr
79 Записывает в D3D11Device значение nullptr
```

<a id="sym-450443"></a>

## FElectraTextureSample::ClearDX12Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 82 · function

```
void FElectraTextureSample::ClearDX12Vars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 82–88

```
84 Записывает в TextureDX12 значение nullptr
85 Записывает в TextureDX12Dim.X значение TextureDX12Dim.Y = 0
86 Записывает в D3DFence значение nullptr
87 Записывает в FenceValue значение 0
```

<a id="sym-450444"></a>

## FElectraTextureSample::ClearBufferVars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 90 · function

```
void FElectraTextureSample::ClearBufferVars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

Передаёт управление Buffer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Buffer.Reset()
```

<a id="sym-450445"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 95 · function

```
bool FElectraTextureSample::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 95–300

```
97 Выбор ветви — switch(PixelFormat)
99   Ветка PF_NV12
101     Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
102     Выходит из ближайшего цикла или switch — break;
104   Ветка PF_P010
106     Записывает в SampleFormat значение EMediaTextureSampleFormat::P010
107     Выходит из ближайшего цикла или switch — break;
109   Ветка PF_DXT1
111     Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT1
112     Выходит из ближайшего цикла или switch — break;
114   Ветка PF_DXT5
116     Выбор ветви — switch(PixelFormatEncoding)
118       Ветка EElectraTextureSamplePixelEncoding::YCoCg
120         Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5
121         Выходит из ближайшего цикла или switch — break;
123       Ветка EElectraTextureSamplePixelEncoding::YCoCg_Alpha
125         Записывает в SampleFormat значение EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
126         Выходит из ближайшего цикла или switch — break;
128       Ветка EElectraTextureSamplePixelEncoding::Native
130         Записывает в SampleFormat значение EMediaTextureSampleFormat::DXT5
131         Выходит из ближайшего цикла или switch — break;
133       Ветка default
135         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
136         Возвращает false
139     Выходит из ближайшего цикла или switch — break;
141   Ветка PF_BC4
143     Записывает в SampleFormat значение EMediaTextureSampleFormat::BC4
144     Выходит из ближайшего цикла или switch — break;
146   Ветка PF_A16B16G16R16
148     Выбор ветви — switch(PixelFormatEncoding)
150       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
152         Записывает в SampleFormat значение EMediaTextureSampleFormat::YUVv216
153         Выходит из ближайшего цикла или switch — break;
155       Ветка EElectraTextureSamplePixelEncoding::Y0CbY1Cr
157         Записывает в SampleFormat значение EMediaTextureSampleFormat::ShortYUY2
158         Выходит из ближайшего цикла или switch — break;
160       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
162         Записывает в SampleFormat значение EMediaTextureSampleFormat::Y416
163         Выходит из ближайшего цикла или switch — break;
165       Ветка EElectraTextureSamplePixelEncoding::ARGB_BigEndian
167         Записывает в SampleFormat значение EMediaTextureSampleFormat::ARGB16_BIG
168         Выходит из ближайшего цикла или switch — break;
170       Ветка EElectraTextureSamplePixelEncoding::Native
172         Записывает в SampleFormat значение EMediaTextureSampleFormat::ABGR16
173         Выходит из ближайшего цикла или switch — break;
175       Ветка default
177         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
178         Возвращает false
181     Выходит из ближайшего цикла или switch — break;
183   Ветка PF_R16G16B16A16_UNORM
185     Если (PixelFormatEncoding != EElectraTextureSamplePixelEncoding::Native)
187       Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
188       Возвращает false
190     Записывает в SampleFormat значение EMediaTextureSampleFormat::RGBA16
191     Выходит из ближайшего цикла или switch — break;
193   Ветка PF_A32B32G32R32F
195     Выбор ветви — switch(PixelFormatEncoding)
197       Ветка EElectraTextureSamplePixelEncoding::Native
199         Записывает в SampleFormat значение EMediaTextureSampleFormat::FloatRGBA
200         Выходит из ближайшего цикла или switch — break;
202       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
204         Записывает в SampleFormat значение EMediaTextureSampleFormat::R4FL
205         Выходит из ближайшего цикла или switch — break;
207       Ветка default
209         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
210         Возвращает false
213     Выходит из ближайшего цикла или switch — break;
215   Ветка PF_B8G8R8A8
217     Выбор ветви — switch(PixelFormatEncoding)
219       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
221         Записывает в SampleFormat значение EMediaTextureSampleFormat::Char2VUY
222         Выходит из ближайшего цикла или switch — break;
224       Ветка EElectraTextureSamplePixelEncoding::Y0CbY1Cr
226         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYUY2
227         Выходит из ближайшего цикла или switch — break;
229       Ветка EElectraTextureSamplePixelEncoding::YCbCr_Alpha
231         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharAYUV
232         Выходит из ближайшего цикла или switch — break;
234       Ветка EElectraTextureSamplePixelEncoding::Native
236         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGRA
237         Выходит из ближайшего цикла или switch — break;
239       Ветка default
241         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
242         Возвращает false
245     Выходит из ближайшего цикла или switch — break;
247   Ветка PF_R8G8B8A8
249     Выбор ветви — switch(PixelFormatEncoding)
251       Ветка EElectraTextureSamplePixelEncoding::Native
253         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharRGBA
254         Выходит из ближайшего цикла или switch — break;
256       Ветка default
258         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
259         Возвращает false
262     Выходит из ближайшего цикла или switch — break;
264   Ветка PF_A2B10G10R10
266     Выбор ветви — switch(PixelFormatEncoding)
268       Ветка EElectraTextureSamplePixelEncoding::CbY0CrY1
270         Записывает в SampleFormat значение EMediaTextureSampleFormat::YUVv210
271         Выходит из ближайшего цикла или switch — break;
273       Ветка EElectraTextureSamplePixelEncoding::Native
275         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGR10A2
276         Выходит из ближайшего цикла или switch — break;
278       Ветка default
280         Записывает в SampleFormat значение EMediaTextureSampleFormat::Undefined
281         Возвращает false
284     Выходит из ближайшего цикла или switch — break;
286   Ветка default
288     Вызывает check(!"Decoder sample format not supported in Electra texture sample!")
289     Возвращает false
293 Записывает в bCanUseSRGB значение (SampleFormat == EMediaTextureSampleFormat::CharBGRA || SampleFormat == EMediaTextureSampleFormat::CharRGBA || SampleFormat == EMediaTextureSampleFormat::CharBMP || SampleFormat == EMediaTextureSampleFormat::DXT1 || SampleFormat == EMediaTextureSampleFormat::DXT5)
299 Возвращает IElectraTextureSampleBase::FinishInitialization()
```

<a id="sym-450446"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 304 · function

```
void FElectraTextureSample::ShutdownPoolable()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
#if !UE_SERVER
```

AST · строки 304–366

```
306 Если (bWasShutDown)
308   Завершает вызов без значения
311 Если (TextureDX12 && RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
313   Записывает в Texture значение nullptr
317 Записывает в D3DFence значение nullptr
320 Записывает в DecoderOutputResource значение nullptr
323 Вызывает Buffer.Reset()
326 Если (SourceType == ESourceType::SharedTextureDX11)
329   Объявляет — TRefCountPtr<IDXGIResource> OtherResource(nullptr);
330   Если (TextureDX11)
332     Вызывает TextureDX11->QueryInterface(__uuidof(IDXGIResource), (void**)&OtherResource)
335   Если (OtherResource)
337     Объявляет — HANDLE SharedHandle = nullptr;
338     Если (SUCCEEDED(OtherResource->GetSharedHandle(&SharedHandle)))
340       Объявляет — TRefCountPtr<ID3D11Resource> SharedResource;
341       Вызывает D3D11Device->OpenSharedResource(SharedHandle, __uuidof(ID3D11Texture2D), (void**)&SharedResource)
342       Если (SharedResource)
344         Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
345         Вызывает OtherResource->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
346         Если (KeyedMutex)
349           Если (KeyedMutex->AcquireSync(1, 0) == S_OK)
352             Вызывает KeyedMutex->ReleaseSync(0)
354           Иначе
354             Если (KeyedMutex->AcquireSync(2, 0) == S_OK)
357               Вызывает KeyedMutex->ReleaseSync(0)
365 Вызывает IElectraTextureSampleBase::ShutdownPoolable()
```

<a id="sym-450447"></a>

## FElectraTextureSample::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 368 · function

```
bool FElectraTextureSample::IsReadyForReuse()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
#if !UE_SERVER
```

AST · строки 368–373

```
372 Возвращает TextureDX12.IsValid() && D3DFence.IsValid() ? D3DFence->GetCompletedValue() >= FenceValue : true
```

<a id="sym-450448"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 379 · function

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
#if WITH_ENGINE
```

AST · строки 379–427

```
381 Вызывает check(IsInRenderingThread())
384 Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
387   Если (TRefCountPtr<IUnknown> TextureCommon = GetTextureD3D())
390     Если (!Texture.IsValid() || Texture->GetSizeX() != SampleDim.X || Texture->GetSizeY() != SampleDim.Y)
393       Объявляет — TRefCountPtr<ID3D12Resource> TextureCommonDX12;
394       Объявляет — HRESULT Result = TextureCommon->QueryInterface(__uuidof(ID3D12Resource), (void**)TextureCommonDX12.GetInitReference());
396       Если (FAILED(Result))
399         Объявляет — TRefCountPtr<IDXGIResource> DxgiResource;
400         Записывает в Result значение TextureCommon->QueryInterface(__uuidof(IDXGIResource), (void**)DxgiResource.GetInitReference())
401         Если (SUCCEEDED(Result))
403           Объявляет — HANDLE SharedHandle;
404           Записывает в Result значение DxgiResource->GetSharedHandle(&SharedHandle)
405           Если (SUCCEEDED(Result))
407             Записывает в Result значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->OpenSharedHandle(SharedHandle, __uuidof(ID3D12Resource), (void**)TextureCommonDX12.GetInitReference())
412       Если (ensure(SUCCEEDED(Result)))
415         Объявляет — ETextureCreateFlags Flags = ETextureCreateFlags::ShaderResource;
416         Если (IsOutputSrgb() && bCanUseSRGB)
418           Записывает в Flags значение Flags | ETextureCreateFlags::SRGB
420         Записывает в Texture значение static_cast<ID3D12DynamicRHI*>(GDynamicRHI->GetNonValidationRHI())->RHICreateTexture2DFromResource(GetPixelFormat(), Flags, FClearValueBinding(), TextureCommonDX12)
426 Возвращает Texture
```

<a id="sym-450449"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 431 · function

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 431–442

```
433 Объявляет — const bool bHaveTexture = TextureDX11 || TextureDX12;
436 Если (!bHaveTexture && SampleFormat == EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4)
438   Возвращает this
441 Возвращает bHaveTexture ? this : nullptr
```

<a id="sym-450450"></a>

## FRHICommandCopyResourceDX11::FRHICommandCopyResourceDX11

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 452 · function

```
FRHICommandCopyResourceDX11::FRHICommandCopyResourceDX11(ID3D11Texture2D * InSampleTexture,FRHITexture * InSampleDestinationTexture,bool bInCrossDevice)
```

AST · строки 452–457

```
453 Инициализирует — : SampleTexture(InSampleTexture) , SampleDestinationTexture(InSampleDestinationTexture) , bCrossDevice(bInCrossDevice)
456 Пустое тело функции.
```

<a id="sym-450451"></a>

## FRHICommandCopyResourceDX11::Execute

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 459 · function

```
void FRHICommandCopyResourceDX11::Execute(FRHICommandListBase & CmdList)
```

AST · строки 459–531

```
461 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
462 Объявляет — ID3D11Device* D3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
463 Объявляет — ID3D11DeviceContext* D3D11DeviceContext = nullptr;
465 Вызывает D3D11Device->GetImmediateContext(&D3D11DeviceContext)
466 Если (D3D11DeviceContext)
468   Объявляет — ID3D11Resource* DestinationTexture = reinterpret_cast<ID3D11Resource*>(SampleDestinationTexture->GetNativeResource());
469   Если (DestinationTexture)
471     Если (bCrossDevice)
473       Объявляет — TRefCountPtr<IDXGIResource> OtherResource(nullptr);
474       Вызывает SampleTexture->QueryInterface(__uuidof(IDXGIResource), (void**)OtherResource.GetInitReference())
476       Если (OtherResource)
481         Объявляет — HANDLE SharedHandle = nullptr;
482         Если (OtherResource->GetSharedHandle(&SharedHandle) == S_OK)
484           Если (SharedHandle != 0)
486             Объявляет — TRefCountPtr<ID3D11Resource> SharedResource;
487             Вызывает D3D11Device->OpenSharedResource(SharedHandle, __uuidof(ID3D11Texture2D), (void**)SharedResource.GetInitReference())
489             Если (SharedResource)
491               Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
492               Вызывает SharedResource->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)KeyedMutex.GetInitReference())
494               Если (KeyedMutex)
499                 Объявляет — HRESULT Result = KeyedMutex->AcquireSync(1, 0);
500                 Если (Result == S_OK)
503                   Вызывает D3D11DeviceContext->CopyResource(DestinationTexture, SharedResource)
504                   Вызывает KeyedMutex->ReleaseSync(2)
506                 Иначе
506                   Если (Result == ((HRESULT)WAIT_TIMEOUT))
509                     Вызывает UE_LOGF(LogElectraSamples, Warning, "AcquireSync timed out, DecoderOutput has likely been shut down already!")
511                   Иначе
513                     Вызывает UE_LOGF(LogElectraSamples, Warning, "AcquireSync failed with 0x%08x!", Result)
521     Иначе
526       Вызывает D3D11DeviceContext->CopyResource(DestinationTexture, SampleTexture)
529   Вызывает D3D11DeviceContext->Release()
```

<a id="sym-450452"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 538 · function

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST с фрагментами · строки 538–681

```
540 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
542 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaWinDecoder_Convert, "MediaWinDecoder_Convert")
545 Если (SampleFormat == EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4)
547   Вызывает UE_LOGF(LogElectraSamples, Error, "EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4 special conversion code not yet implemented!")
548   Возвращает false
551 Объявляет — const bool bHaveTexture = TextureDX11 || TextureDX12;
553 Если (bHaveTexture && (RHIGetInterfaceType() == ERHIInterfaceType::D3D12))
555   Объявляет — uint64 SyncFenceValue;
556   Объявляет — TSharedPtr<std::atomic<bool>> bFenceSignalled;
557   Объявляет — TRefCountPtr<IUnknown> SyncCommon = GetSync(SyncFenceValue, bFenceSignalled);
558   Если (SyncCommon)
563     Объявляет — TRefCountPtr<ID3D12Fence> SyncFence;
564     Объявляет — HRESULT Result = SyncCommon->QueryInterface(__uuidof(ID3D12Fence), (void**)SyncFence.GetInitReference());
565     Если (SUCCEEDED(Result))
567       Вызывает RHICmdList.EnqueueLambda([SyncFence, SyncFenceValue, bFenceSignalled](FRHICommandList& RHICmdList) { GetID3D12DynamicRHI()->RHIWaitManualFence(RHICmdList, SyncFence, SyncFenceValue, bFenceSignalled); })
571       Возвращает true
575     Если (Result == E_NOINTERFACE)
578       Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
579       Записывает в Result значение SyncCommon->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
580       Если (SUCCEEDED(Result))
585         Вызывает RHICmdList.EnqueueLambda([KeyedMutex](FRHICommandList& RHICmdList) { if (KeyedMutex) { // Should we limit the wait as a precaution? ex: 16 ms instead of infinite? if (KeyedMutex->AcquireSync(1, INFINITE) == S_OK) { KeyedMutex->ReleaseSync(2); } } })
596         Возвращает true
599     Возвращает SUCCEEDED(Result)
601   Возвращает true
605 Вызывает check(bHaveTexture)
607 Объявляет — bool bCrossDeviceCopy = false;
608 Объявляет — EPixelFormat Format = GetPixelFormat();
609 Если (SourceType != ESourceType::SharedTextureDX11)
615   Если (SourceType != ESourceType::ResourceDX12)
620     Вызывает check(Format == EPixelFormat::PF_NV12)
621     Записывает в Format значение EPixelFormat::PF_G8
622     Записывает в bCrossDeviceCopy значение false
624   Иначе
627     Записывает в bCrossDeviceCopy значение false
630 Иначе
636   Записывает в bCrossDeviceCopy значение true
640 Если (!Texture.IsValid() || Texture->GetSizeX() != SampleDim.X || Texture->GetSizeY() != SampleDim.Y)
642   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FElectraTextureSample"), SampleDim, Format) .SetFlags((bCanUseSRGB && IsOutputSrgb()) ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None);
646   Записывает в Texture значение RHICmdList.CreateTexture(Desc)
649 Объявляет — uint64 SyncValue = 0;
650 Объявляет — TSharedPtr<std::atomic<bool>> bFenceSignalled;
651 Объявляет — TRefCountPtr<IUnknown> TextureCommon = GetTextureD3D();
652 Объявляет — TRefCountPtr<IUnknown> SyncCommon = GetSync(SyncValue, bFenceSignalled);
654 Ветка препроцессора — #ifdef ELECTRA_HAVE_DX11
656   Объявляет — TRefCountPtr<ID3D11Texture2D> CommonTextureDX11;
657   Объявляет — HRESULT Result = TextureCommon->QueryInterface(__uuidof(ID3D11Texture2D), (void**)CommonTextureDX11.GetInitReference());
658   Если (SUCCEEDED(Result))
660     Вызывает check(RHIGetInterfaceType() == ERHIInterfaceType::D3D11)
663     Если (RHICmdList.Bypass())
665       Объявляет — FRHICommandCopyResourceDX11 Cmd(CommonTextureDX11, Texture, bCrossDeviceCopy);
666       Вызывает Cmd.Execute(RHICmdList)
668     Иначе
670       Операция — new (RHICmdList.AllocCommand<FRHICommandCopyResourceDX11>()) FRHICommandCopyResourceDX11(CommonTextureDX11, Texture, bCrossDeviceCopy)
673   Фрагмент с неоднозначным синтаксисом — else
677 Вызывает check(!"Unexpected call to conversion method from another RHI than the D3D11 one!")
678 Возвращает false
680 Возвращает true
```

<a id="sym-450453"></a>

## FElectraTextureSample::Convert::__anond6285ea80202

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 568 · function

```
FElectraTextureSample::Convert::__anond6285ea80202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 568–570

```
567 Захват лямбды — [SyncFence, SyncFenceValue, bFenceSignalled]
569 Вызывает GetID3D12DynamicRHI()->RHIWaitManualFence(RHICmdList, SyncFence, SyncFenceValue, bFenceSignalled)
```

<a id="sym-450454"></a>

## FElectraTextureSample::Convert::__anond6285ea80302

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 586 · function

```
FElectraTextureSample::Convert::__anond6285ea80302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 586–595

```
585 Захват лямбды — [KeyedMutex]
587 Если (KeyedMutex)
590   Если (KeyedMutex->AcquireSync(1, INFINITE) == S_OK)
592     Вызывает KeyedMutex->ReleaseSync(2)
```

<a id="sym-450455"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 684 · function

```
const void * FElectraTextureSample::GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 684–687

```
686 Возвращает Buffer ? Buffer->GetData() : nullptr
```

<a id="sym-450456"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 690 · function

```
uint32 FElectraTextureSample::GetStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 690–693

```
692 Возвращает Stride
```

<a id="sym-450457"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 695 · function

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 695–698

```
697 Возвращает SampleFormat
```

<a id="sym-450458"></a>

## FElectraTextureSample::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 701 · function

```
float FElectraTextureSample::GetSampleDataScale(bool b10Bit) const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

Возвращает результат IElectraTextureSampleBase::GetSampleDataScale с аргументами b10Bit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает IElectraTextureSampleBase::GetSampleDataScale(b10Bit)
```

<a id="sym-450459"></a>

## FElectraTextureSample::GetSync

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 707 · function

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetSync(uint64 & OutSyncValue,TSharedPtr<std::atomic<bool>> & OutFenceSignalled)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 707–724

```
709 Если (TextureDX11)
711   Объявляет — TRefCountPtr<IUnknown> KeyedMutex;
712   Вызывает TextureDX11->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
713   Записывает в OutSyncValue значение 0
714   Записывает в OutFenceSignalled значение nullptr
715   Возвращает KeyedMutex
717 Иначе
717   Если (TextureDX12)
719     Записывает в OutSyncValue значение FenceValue
720     Записывает в OutFenceSignalled значение FenceSignalled
721     Возвращает static_cast<IUnknown*>(D3DFence.GetReference())
723 Возвращает nullptr
```

<a id="sym-450460"></a>

## FElectraTextureSample::GetTextureD3D

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 726 · function

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetTextureD3D() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER
```

AST · строки 726–729

```
728 Возвращает TextureDX11 ? static_cast<IUnknown*>(TextureDX11.GetReference()) : static_cast<IUnknown*>(TextureDX12.GetReference())
```

<a id="sym-450461"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 734 · function

```
FElectraTextureSample::~FElectraTextureSample()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 734–735

```
735 Пустое тело функции.
```

<a id="sym-450462"></a>

## FElectraTextureSample::ClearDX11Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 737 · function

```
void FElectraTextureSample::ClearDX11Vars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 737–738

```
738 Пустое тело функции.
```

<a id="sym-450463"></a>

## FElectraTextureSample::ClearDX12Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 740 · function

```
void FElectraTextureSample::ClearDX12Vars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 740–741

```
741 Пустое тело функции.
```

<a id="sym-450464"></a>

## FElectraTextureSample::ClearBufferVars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 743 · function

```
void FElectraTextureSample::ClearBufferVars()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 743–744

```
744 Пустое тело функции.
```

<a id="sym-450465"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 746 · function

```
bool FElectraTextureSample::FinishInitialization()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 746–747

```
747 Возвращает false
```

<a id="sym-450466"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 750 · function

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
#if WITH_ENGINE
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 750–751

```
751 Возвращает nullptr
```

<a id="sym-450467"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 755 · function

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 755–756

```
756 Возвращает nullptr
```

<a id="sym-450468"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 758 · function

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 758–759

```
759 Возвращает false
```

<a id="sym-450469"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 761 · function

```
const void * FElectraTextureSample::GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 761–762

```
762 Возвращает nullptr
```

<a id="sym-450470"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 765 · function

```
uint32 FElectraTextureSample::GetStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 765–766

```
766 Возвращает 0
```

<a id="sym-450471"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 768 · function

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 768–769

```
769 Возвращает EMediaTextureSampleFormat::Undefined
```

<a id="sym-450472"></a>

## FElectraTextureSample::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 771 · function

```
float FElectraTextureSample::GetSampleDataScale(bool b10Bit) const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 771–772

```
772 Возвращает 1.0f
```

<a id="sym-450473"></a>

## FElectraTextureSample::GetSync

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 774 · function

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetSync(uint64 & OutSyncValue,TSharedPtr<std::atomic<bool>> & OutFenceSignalled)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

AST · строки 774–775

```
775 Записывает в OutSyncValue значение 0
775 Если (OutFenceSignalled)
775   Записывает в *OutFenceSignalled значение false
775 Возвращает nullptr
```

<a id="sym-450474"></a>

## FElectraTextureSample::GetTextureD3D

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/ElectraTextureSample_Windows.cpp, строка 777 · function

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetTextureD3D() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
#if !UE_SERVER → #else // !UE_SERVER
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 777–778

```
778 Возвращает nullptr
```

<a id="sym-450475"></a>

## SSE2MemCpy

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 15 · function

```
void SSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

AST · строки 15–46

```
17 Объявляет — __m128i* Dst = (__m128i*)InDst;
18 Объявляет — __m128i* Src = (__m128i*)InSrc;
20 Записывает в InSize значение InSize >> 7
21 Цикл — for(unsigned int i = 0; i < InSize; i++)
23   Вызывает _mm_prefetch((char*)(Src + 8), 0)
24   Вызывает _mm_prefetch((char*)(Src + 10), 0)
25   Вызывает _mm_prefetch((char*)(Src + 12), 0)
26   Вызывает _mm_prefetch((char*)(Src + 14), 0)
27   Объявляет — __m128i m0 = _mm_load_si128(Src + 0);
28   Объявляет — __m128i m1 = _mm_load_si128(Src + 1);
29   Объявляет — __m128i m2 = _mm_load_si128(Src + 2);
30   Объявляет — __m128i m3 = _mm_load_si128(Src + 3);
31   Объявляет — __m128i m4 = _mm_load_si128(Src + 4);
32   Объявляет — __m128i m5 = _mm_load_si128(Src + 5);
33   Объявляет — __m128i m6 = _mm_load_si128(Src + 6);
34   Объявляет — __m128i m7 = _mm_load_si128(Src + 7);
35   Вызывает _mm_stream_si128(Dst + 0, m0)
36   Вызывает _mm_stream_si128(Dst + 1, m1)
37   Вызывает _mm_stream_si128(Dst + 2, m2)
38   Вызывает _mm_stream_si128(Dst + 3, m3)
39   Вызывает _mm_stream_si128(Dst + 4, m4)
40   Вызывает _mm_stream_si128(Dst + 5, m5)
41   Вызывает _mm_stream_si128(Dst + 6, m6)
42   Вызывает _mm_stream_si128(Dst + 7, m7)
43   Обновляет Src операцией += с 8
44   Обновляет Dst операцией += с 8
```

<a id="sym-450476"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FResourceInfo::FResourceInfo

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 58 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::FResourceInfo::FResourceInfo(TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPool,uint32 InBlockIdx,uint32 InBufferIdx,TRefCountPtr<ID3D12Heap> InHeap)
```

AST · строки 58–58

```
58 Инициализирует — : Pool(InPool), BlockIdx(InBlockIdx), BufferIdx(InBufferIdx), Heap(InHeap)
58 Пустое тело функции.
```

<a id="sym-450477"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 68 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12(uint32 InBlockIdx,TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 Width,uint32 Height,uint32 BytesPerPixel,D3D12_HEAP_TYPE InD3D12HeapType)
```

AST · строки 68–82

```
69 Инициализирует — : D3D12Device(InD3D12Device) , D3D12HeapType(InD3D12HeapType) , MaxNumBuffers(InMaxNumBuffers) , FreeMask((uint32)((1ULL << InMaxNumBuffers) - 1)) , BlockIdx(InBlockIdx)
75 Вызывает check(InMaxNumBuffers <= 32)
78 Записывает в BufferPitch значение Align(Width * BytesPerPixel, D3D12_TEXTURE_DATA_PITCH_ALIGNMENT)
79 Записывает в BufferSize значение Align(BufferPitch * Height, FMath::Max(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT))
81 Вызывает InitCommon()
```

<a id="sym-450478"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 85 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12(uint32 InBlockIdx,TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 Width,uint32 Height,DXGI_FORMAT PixFmt,D3D12_HEAP_TYPE InD3D12HeapType)
```

AST · строки 85–111

```
86 Инициализирует — : D3D12Device(InD3D12Device) , D3D12HeapType(InD3D12HeapType) , MaxNumBuffers(InMaxNumBuffers) , FreeMask((uint32)((1ULL << InMaxNumBuffers) - 1)) , BlockIdx(InBlockIdx)
92 Вызывает check(InMaxNumBuffers <= 32)
95 Объявляет — D3D12_RESOURCE_DESC Desc = {};
96 Записывает в Desc.MipLevels значение 1
97 Записывает в Desc.Format значение PixFmt
98 Записывает в Desc.Width значение Width
99 Записывает в Desc.Height значение Height
100 Записывает в Desc.Flags значение D3D12_RESOURCE_FLAG_NONE
101 Записывает в Desc.DepthOrArraySize значение 1
102 Записывает в Desc.SampleDesc.Count значение 1
103 Записывает в Desc.SampleDesc.Quality значение 0
104 Записывает в Desc.Layout значение D3D12_TEXTURE_LAYOUT_UNKNOWN
105 Записывает в Desc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
106 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO AllocInfo = InD3D12Device->GetResourceAllocationInfo(0, 1, &Desc);
108 Записывает в BufferPitch значение 0
109 Записывает в BufferSize значение Align(AllocInfo.SizeInBytes, AllocInfo.Alignment)
110 Вызывает InitCommon()
```

<a id="sym-450479"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::~FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 113 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::~FElectraMediaDecoderOutputBufferPoolBlock_DX12()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-450480"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::GetMaxNumBuffers

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 117 · function

```
uint32 FElectraMediaDecoderOutputBufferPoolBlock_DX12::GetMaxNumBuffers() const
```

AST · строки 117–120

```
119 Возвращает MaxNumBuffers
```

<a id="sym-450481"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 123 · function

```
bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsBuffer(uint32 Width,uint32 Height,uint32 BytesPerPixel) const
```

AST · строки 123–128

```
125 Объявляет — uint32 NewBufferPitch = Align(Width * BytesPerPixel, D3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
126 Объявляет — uint64 NewBufferSize = Align(NewBufferPitch * Height, FMath::Max(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT));
127 Возвращает BufferSize >= NewBufferSize && BufferPitch == NewBufferPitch
```

<a id="sym-450482"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 131 · function

```
bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsTexture(uint32 Width,uint32 Height,DXGI_FORMAT PixFmt) const
```

AST · строки 131–149

```
134 Объявляет — D3D12_RESOURCE_DESC Desc = {};
135 Записывает в Desc.MipLevels значение 1
136 Записывает в Desc.Format значение PixFmt
137 Записывает в Desc.Width значение Width
138 Записывает в Desc.Height значение Height
139 Записывает в Desc.Flags значение D3D12_RESOURCE_FLAG_NONE
140 Записывает в Desc.DepthOrArraySize значение 1
141 Записывает в Desc.SampleDesc.Count значение 1
142 Записывает в Desc.SampleDesc.Quality значение 0
143 Записывает в Desc.Layout значение D3D12_TEXTURE_LAYOUT_UNKNOWN
144 Записывает в Desc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
145 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO AllocInfo = D3D12Device->GetResourceAllocationInfo(0, 1, &Desc);
147 Объявляет — uint64 NewBufferSize = Align(AllocInfo.SizeInBytes, AllocInfo.Alignment);
148 Возвращает BufferSize >= NewBufferSize
```

<a id="sym-450483"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::BufferAvailable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 152 · function

```
bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::BufferAvailable() const
```

AST · строки 152–155

```
154 Возвращает FPlatformAtomics::AtomicRead((const int32*)&FreeMask) != 0
```

<a id="sym-450484"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 158 · function

```
TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 & OutPitch)
```

AST · строки 158–174

```
160 Объявляет — TRefCountPtr<ID3D12Resource> Resource = AllocateBuffer(OutResult, OutMessage, InPoolWeakRef, OutPitch, [NumBytes = BufferSize](D3D12_RESOURCE_DESC& Desc) { Desc.MipLevels = 1; Desc.Format = DXGI_FORMAT_UNKNOWN; Desc.Width = NumBytes; Desc.Height = 1; Desc.Flags = D3D12_RESOURCE_FLAG_NONE; Desc.DepthOrArraySize = 1; Desc.SampleDesc.Count = 1; Desc.SampleDesc.Quality = 0; Desc.Layout = D3D12_TEXTURE_LAYOUT_ROW_MAJOR; Desc.Dimension = D3D12_RESOURCE_DIMENSION_BUFFER; });
173 Возвращает Resource
```

<a id="sym-450485"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer::__anon63e4888f0102

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 161 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer::__anon63e4888f0102(D3D12_RESOURCE_DESC& Desc)
```

Лямбда AST · строки 161–172

```
160 Захват лямбды — [NumBytes = BufferSize]
162 Записывает в Desc.MipLevels значение 1
163 Записывает в Desc.Format значение DXGI_FORMAT_UNKNOWN
164 Записывает в Desc.Width значение NumBytes
165 Записывает в Desc.Height значение 1
166 Записывает в Desc.Flags значение D3D12_RESOURCE_FLAG_NONE
167 Записывает в Desc.DepthOrArraySize значение 1
168 Записывает в Desc.SampleDesc.Count значение 1
169 Записывает в Desc.SampleDesc.Quality значение 0
170 Записывает в Desc.Layout значение D3D12_TEXTURE_LAYOUT_ROW_MAJOR
171 Записывает в Desc.Dimension значение D3D12_RESOURCE_DIMENSION_BUFFER
```

<a id="sym-450486"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 177 · function

```
TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt)
```

AST · строки 177–194

```
179 Объявляет — uint32 OutPitch;
180 Объявляет — TRefCountPtr<ID3D12Resource> Resource = AllocateBuffer(OutResult, OutMessage, InPoolWeakRef, OutPitch, [InWidth, InHeight, InPixFmt](D3D12_RESOURCE_DESC& Desc) { Desc.MipLevels = 1; Desc.Format = InPixFmt; Desc.Width = InWidth; Desc.Height = InHeight; Desc.Flags = D3D12_RESOURCE_FLAG_NONE; Desc.DepthOrArraySize = 1; Desc.SampleDesc.Count = 1; Desc.SampleDesc.Quality = 0; Desc.Layout = D3D12_TEXTURE_LAYOUT_UNKNOWN; Desc.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D; });
193 Возвращает Resource
```

<a id="sym-450487"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture::__anon63e4888f0202

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 181 · function

```
FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture::__anon63e4888f0202(D3D12_RESOURCE_DESC& Desc)
```

Лямбда AST · строки 181–192

```
180 Захват лямбды — [InWidth, InHeight, InPixFmt]
182 Записывает в Desc.MipLevels значение 1
183 Записывает в Desc.Format значение InPixFmt
184 Записывает в Desc.Width значение InWidth
185 Записывает в Desc.Height значение InHeight
186 Записывает в Desc.Flags значение D3D12_RESOURCE_FLAG_NONE
187 Записывает в Desc.DepthOrArraySize значение 1
188 Записывает в Desc.SampleDesc.Count значение 1
189 Записывает в Desc.SampleDesc.Quality значение 0
190 Записывает в Desc.Layout значение D3D12_TEXTURE_LAYOUT_UNKNOWN
191 Записывает в Desc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
```

<a id="sym-450488"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::InitCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 196 · function

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::InitCommon()
```

AST · строки 196–215

```
198 Объявляет — D3D12_HEAP_DESC HeapDesc = {};
199 Записывает в HeapDesc.Alignment значение 0
200 Записывает в HeapDesc.SizeInBytes значение BufferSize * MaxNumBuffers
201 Вызывает check(HeapDesc.SizeInBytes <= 0xffff0000U)
202 Записывает в HeapDesc.Properties значение CD3DX12_HEAP_PROPERTIES(D3D12HeapType)
203 Записывает в HeapDesc.Flags значение D3D12_HEAP_FLAG_CREATE_NOT_ZEROED | ((D3D12HeapType == D3D12_HEAP_TYPE_UPLOAD) ? D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS : D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES)
204 Объявляет — HRESULT Res = D3D12Device->CreateHeap(&HeapDesc, IID_PPV_ARGS(D3D12OutputHeap.GetInitReference()));
205 Если (Res != S_OK)
207   Записывает в FreeMask значение 0
209 Ветка препроцессора — #if !UE_BUILD_SHIPPING
210   Если (D3D12OutputHeap)
212     Вызывает D3D12OutputHeap->SetName(TEXT("ElectraOutputBufferPoolHeap"))
```

<a id="sym-450489"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 217 · function

```
TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateBuffer(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 & OutBufferPitch,TFunction<void (D3D12_RESOURCE_DESC & Desc)> && InitializeDesc)
```

AST · строки 217–286

```
219 Объявляет — TRefCountPtr<ID3D12Resource> Resource;
220 Записывает в OutResult значение S_OK
223 Объявляет — int32 BufferIdx, OldFreeMask, NewFreeMask;
224 Тело цикла — do
226   Записывает в OldFreeMask значение (int32)FreeMask
227   Если (OldFreeMask == 0)
229     Записывает в BufferIdx значение -1
230     Выходит из ближайшего цикла или switch — break;
232   Записывает в BufferIdx значение 31 - FMath::CountLeadingZeros(OldFreeMask)
233   Записывает в NewFreeMask значение OldFreeMask & ~(1 << BufferIdx)
224 Условие продолжения — (OldFreeMask != FPlatformAtomics::InterlockedCompareExchange((int32*)&FreeMask, NewFreeMask, OldFreeMask))
237 Если (BufferIdx >= 0)
240   Объявляет — D3D12_RESOURCE_DESC Desc = {};
241   Вызывает InitializeDesc(Desc)
242   Записывает в OutResult значение D3D12Device->CreatePlacedResource(D3D12OutputHeap, BufferSize * BufferIdx, &Desc, (D3D12HeapType == D3D12_HEAP_TYPE_UPLOAD) ? D3D12_RESOURCE_STATE_GENERIC_READ : D3D12_RESOURCE_STATE_COMMON, nullptr, IID_PPV_ARGS(Resource.GetInitReference()))
243   Если (OutResult == S_OK)
245     Ветка препроцессора — #if !UE_BUILD_SHIPPING
246       Вызывает Resource->SetName(TEXT("ElectraOutputBufferPoolBufferResource"))
249     Записывает в OutBufferPitch значение BufferPitch
252     Объявляет — TRefCountPtr<ID3DDestructionNotifier> Notifier;
253     Записывает в OutResult значение Resource->QueryInterface(__uuidof(ID3DDestructionNotifier), (void**)Notifier.GetInitReference())
254     Если (SUCCEEDED(OutResult))
257       Объявляет — UINT CallbackID;
258       Объявляет — TUniquePtr<FResourceInfo> ResourceInfo(new FResourceInfo(InPoolWeakRef, BlockIdx, BufferIdx, D3D12OutputHeap));
259       Записывает в OutResult значение Notifier->RegisterDestructionCallback(ResourceDestructionCallback, ResourceInfo.Get(), &CallbackID)
260       Если ((SUCCEEDED(OutResult)))
262         Операция — (void)ResourceInfo.Release()
264       Иначе
266         Записывает в Resource значение nullptr
267         Вызывает FreeBuffer(BufferIdx)
268         Записывает в OutMessage значение TEXT("Call to RegisterDestructionCallback() failed")
271     Иначе
273       Записывает в Resource значение nullptr
274       Вызывает FreeBuffer(BufferIdx)
275       Записывает в OutMessage значение TEXT("Call to QueryInterface(ID3DDestructionNotifier) failed")
278   Иначе
280     Записывает в OutMessage значение TEXT("Call to CreatePlacedResource() failed")
281     Вызывает FreeBuffer(BufferIdx)
285 Возвращает Resource
```

<a id="sym-450490"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FreeBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 288 · function

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::FreeBuffer(int32 InBufferIdx)
```

AST · строки 288–297

```
291 Объявляет — int32 OldFreeMask, NewFreeMask;
292 Тело цикла — do
294   Записывает в OldFreeMask значение (int32)FreeMask
295   Записывает в NewFreeMask значение OldFreeMask | (1 << InBufferIdx)
292 Условие продолжения — (OldFreeMask != FPlatformAtomics::InterlockedCompareExchange((int32*)&FreeMask, NewFreeMask, OldFreeMask))
```

<a id="sym-450491"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 301 · function

```
FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12(TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel,D3D12_HEAP_TYPE InD3D12HeapType)
```

AST · строки 301–314

```
302 Инициализирует — : D3D12Device(InD3D12Device) , LastFenceValue(0) , D3D12HeapType(InD3D12HeapType) , Width(InWidth) , Height(InHeight) , PixFmt(DXGI_FORMAT_UNKNOWN) , BytesPerPixel(InBytesPerPixel) , MaxNumBuffers(InMaxNumBuffers)
311 Записывает в MaxBufsPerBlock значение MaxNumBuffers < kMaxBufsPerBlock ? MaxNumBuffers : kMaxBufsPerBlock
312 Вызывает Blocks.Emplace(new FElectraMediaDecoderOutputBufferPoolBlock_DX12(0, D3D12Device, MaxBufsPerBlock, Width, Height, BytesPerPixel, D3D12HeapType))
313 Вызывает InitCommon()
```

<a id="sym-450492"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 317 · function

```
FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12(TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt,D3D12_HEAP_TYPE InD3D12HeapType)
```

AST · строки 317–330

```
318 Инициализирует — : D3D12Device(InD3D12Device) , LastFenceValue(0) , D3D12HeapType(InD3D12HeapType) , Width(InWidth) , Height(InHeight) , PixFmt(InPixFmt) , BytesPerPixel(0) , MaxNumBuffers(InMaxNumBuffers)
327 Записывает в MaxBufsPerBlock значение MaxNumBuffers < kMaxBufsPerBlock ? MaxNumBuffers : kMaxBufsPerBlock
328 Вызывает Blocks.Emplace(new FElectraMediaDecoderOutputBufferPoolBlock_DX12(0, D3D12Device, MaxBufsPerBlock, Width, Height, PixFmt, D3D12HeapType))
329 Вызывает InitCommon()
```

<a id="sym-450493"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::~FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 332 · function

```
FElectraMediaDecoderOutputBufferPool_DX12::~FElectraMediaDecoderOutputBufferPool_DX12()
```

AST · строки 332–338

```
334 Перебор — for(FElectraMediaDecoderOutputBufferPoolBlock_DX12* Block : Blocks)
336   Операция — delete Block
```

<a id="sym-450494"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 341 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsBuffer(uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel) const
```

AST · строки 341–344

```
343 Возвращает InMaxNumBuffers <= MaxNumBuffers ? Blocks[0]->IsCompatibleAsBuffer(InWidth, InHeight, InBytesPerPixel) : false
```

<a id="sym-450495"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 346 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsTexture(uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt) const
```

AST · строки 346–349

```
348 Возвращает PixFmt == InPixFmt && InMaxNumBuffers <= MaxNumBuffers ? Blocks[0]->IsCompatibleAsTexture(InWidth, InHeight, InPixFmt) : false
```

<a id="sym-450496"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::BufferAvailable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 352 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::BufferAvailable() const
```

AST · строки 352–371

```
355 Если (!PendingFreeQueue.IsEmpty())
357   Возвращает true
360 Объявляет — uint32 NumAllocatedBuffers = 0;
361 Перебор — for(FElectraMediaDecoderOutputBufferPoolBlock_DX12* Block : Blocks)
363   Обновляет NumAllocatedBuffers операцией += с Block->MaxNumBuffers
364   Если (Block->BufferAvailable())
366     Возвращает true
370 Возвращает NumAllocatedBuffers < MaxNumBuffers
```

<a id="sym-450497"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 373 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsBuffer(HRESULT & OutResult,FString & OutMessage,FOutputData & OutData,uint32 & OutPitch)
```

AST · строки 373–406

```
375 Вызывает check(BytesPerPixel != 0)
377 Записывает в OutResult значение S_OK
378 Записывает в OutData.Resource значение nullptr
379 Вызывает HandlePendingFrees()
380 Перебор — for(FElectraMediaDecoderOutputBufferPoolBlock_DX12* Block : Blocks)
382   Если (Block->BufferAvailable())
384     Записывает в OutData.Resource значение Block->AllocateOutputDataAsBuffer(OutResult, OutMessage, AsWeak(), OutPitch)
385     Если (OutResult != S_OK || OutData.Resource)
387       Выходит из ближайшего цикла или switch — break;
393 Если (!OutData.Resource.IsValid() && OutResult == S_OK)
395   Объявляет — const uint32 AdditionalBuffers = kMaxBufsPerBlock;
396   Вызывает Blocks.Emplace(new FElectraMediaDecoderOutputBufferPoolBlock_DX12(Blocks.Num(), D3D12Device, AdditionalBuffers, Width, Height, BytesPerPixel, D3D12HeapType))
397   Записывает в OutData.Resource значение Blocks.Last()->AllocateOutputDataAsBuffer(OutResult, OutMessage, AsWeak(), OutPitch)
400 Если (OutData.Resource.IsValid())
402   Записывает в OutData.Fence значение GetUpdatedBufferFence(OutData.FenceValue)
403   Возвращает true
405 Возвращает false
```

<a id="sym-450498"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 408 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsTexture(HRESULT & OutResult,FString & OutMessage,FOutputData & OutData,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt)
```

AST · строки 408–441

```
410 Вызывает check(PixFmt != DXGI_FORMAT_UNKNOWN)
412 Записывает в OutData.Resource значение nullptr
413 Записывает в OutResult значение S_OK
414 Вызывает HandlePendingFrees()
415 Перебор — for(FElectraMediaDecoderOutputBufferPoolBlock_DX12* Block : Blocks)
417   Если (Block->BufferAvailable())
419     Записывает в OutData.Resource значение Block->AllocateOutputDataAsTexture(OutResult, OutMessage, AsWeak(), InWidth, InHeight, InPixFmt)
420     Если (OutResult != S_OK || OutData.Resource)
422       Выходит из ближайшего цикла или switch — break;
428 Если (!OutData.Resource.IsValid() && OutResult == S_OK)
430   Объявляет — const uint32 AdditionalBuffers = kMaxBufsPerBlock;
431   Вызывает Blocks.Emplace(new FElectraMediaDecoderOutputBufferPoolBlock_DX12(Blocks.Num(), D3D12Device, AdditionalBuffers, Width, Height, PixFmt, D3D12HeapType))
432   Записывает в OutData.Resource значение Blocks.Last()->AllocateOutputDataAsTexture(OutResult, OutMessage, AsWeak(), InWidth, InHeight, InPixFmt)
435 Если (OutData.Resource.IsValid())
437   Записывает в OutData.Fence значение GetUpdatedBufferFence(OutData.FenceValue)
438   Возвращает true
440 Возвращает false
```

<a id="sym-450499"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::GetUpdatedBufferFence

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 443 · function

```
TRefCountPtr<ID3D12Fence> FElectraMediaDecoderOutputBufferPool_DX12::GetUpdatedBufferFence(uint64 & FenceValue)
```

AST · строки 443–447

```
445 Записывает в FenceValue значение ++LastFenceValue
446 Возвращает D3D12BufferFence
```

<a id="sym-450500"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 450 · function

```
void FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust(uint8 * Dst,uint32 DstPitch,const uint8 * Src,uint32 SrcPitch,uint32 NumRows)
```

AST с фрагментами · строки 450–475

```
452 Если (DstPitch != SrcPitch)
454   Цикл — for(uint32 Y = NumRows; Y > 0; --Y)
456     Вызывает FMemory::Memcpy(Dst, Src, SrcPitch)
457     Обновляет Src операцией += с SrcPitch
458     Обновляет Dst операцией += с DstPitch
461 Иначе
463   Объявляет — uint32 NumBytes = SrcPitch * NumRows;
464   Ветка препроцессора — #if ALLOW_USE_OF_SSEMEMCPY
465     Если ((NumBytes & 0x7f) == 0)
467       Вызывает SSE2MemCpy(Dst, Src, NumBytes)
469     Фрагмент с неоднозначным синтаксисом — else
472   Вызывает FMemory::Memcpy(Dst, Src, NumBytes)
```

<a id="sym-450501"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::InitCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 478 · function

```
void FElectraMediaDecoderOutputBufferPool_DX12::InitCommon()
```

AST · строки 478–487

```
480 Объявляет — HRESULT Res = D3D12Device->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(D3D12BufferFence.GetInitReference()));
481 Если (SUCCEEDED(Res))
483   Ветка препроцессора — #if !UE_BUILD_SHIPPING
484     Вызывает D3D12BufferFence->SetName(TEXT("ElectraOutputBufferPoolFence"))
```

<a id="sym-450502"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AddPendingFree

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 489 · function

```
void FElectraMediaDecoderOutputBufferPool_DX12::AddPendingFree(uint32 InBlockIndex,uint32 InBufferIndex)
```

AST · строки 489–493

```
491 Объявляет — FPendingFreeEntry pe { InBlockIndex, InBufferIndex };
492 Вызывает PendingFreeQueue.Enqueue(MoveTemp(pe))
```

<a id="sym-450503"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::HandlePendingFrees

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 495 · function

```
void FElectraMediaDecoderOutputBufferPool_DX12::HandlePendingFrees()
```

AST · строки 495–503

```
497 Объявляет — FPendingFreeEntry pe;
498 Цикл с условием — while(PendingFreeQueue.Dequeue(pe))
500   Вызывает check((uint32)Blocks.Num() > pe.BlockIndex)
501   Вызывает Blocks[pe.BlockIndex]->FreeBuffer(pe.BufferIndex)
```

<a id="sym-450504"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::ResourceDestructionCallback

Plugins/Media/ElectraUtil/Source/ElectraSamples/Private/Windows/WindowsElectraTextureSampleGPUBufferHelper.cpp, строка 505 · function

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::ResourceDestructionCallback(void * Context)
```

AST · строки 505–518

```
507 Объявляет — auto ResourceInfo = reinterpret_cast<FResourceInfo*>(Context);
509 Если (auto Pool = ResourceInfo->Pool.Pin())
511   Вызывает Pool->AddPendingFree(ResourceInfo->BlockIdx, ResourceInfo->BufferIdx)
517 Операция — delete ResourceInfo
```

<a id="sym-450505"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 32 · prototype

```
UE_API FElectraTextureSample::FElectraTextureSample(TSharedPtr<FElectraTextureSampleSupport,ESPMode::ThreadSafe> InSupport)
```

[Разбор связанной реализации](symbols-0451.md#sym-450312)

<a id="sym-450506"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 33 · prototype

```
UE_API FElectraTextureSample::~FElectraTextureSample()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450328) · [вариант 2](symbols-0451.md#sym-450346) · [вариант 3](symbols-0451.md#sym-450431) · [вариант 4](symbols-0451.md#sym-450439) · [вариант 5](symbols-0451.md#sym-450461)

<a id="sym-450507"></a>

## FElectraTextureSample::Initialize

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 35 · prototype

```
UE_API bool FElectraTextureSample::Initialize()
```

[Разбор связанной реализации](symbols-0451.md#sym-450314)

<a id="sym-450508"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 37 · prototype

```
UE_API bool FElectraTextureSample::FinishInitialization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450313) · [вариант 2](symbols-0451.md#sym-450349) · [вариант 3](symbols-0451.md#sym-450438) · [вариант 4](symbols-0451.md#sym-450445) · [вариант 5](symbols-0451.md#sym-450465)

<a id="sym-450509"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 40 · prototype

```
UE_API const void * FElectraTextureSample::GetBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450329) · [вариант 2](symbols-0451.md#sym-450351) · [вариант 3](symbols-0451.md#sym-450433) · [вариант 4](symbols-0451.md#sym-450455) · [вариант 5](symbols-0451.md#sym-450469)

Комментарий исходника

```
~ IMediaTextureSample interface
```

<a id="sym-450510"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 41 · prototype

```
UE_API uint32 FElectraTextureSample::GetStride() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450334) · [вариант 2](symbols-0451.md#sym-450352) · [вариант 3](symbols-0451.md#sym-450432) · [вариант 4](symbols-0451.md#sym-450456) · [вариант 5](symbols-0451.md#sym-450470)

<a id="sym-450511"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 42 · prototype

```
UE_API EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450333) · [вариант 2](symbols-0451.md#sym-450350) · [вариант 3](symbols-0451.md#sym-450434) · [вариант 4](symbols-0451.md#sym-450457) · [вариант 5](symbols-0451.md#sym-450471)

<a id="sym-450512"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 43 · prototype

```
UE_API FRHITexture * FElectraTextureSample::GetTexture() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450330) · [вариант 2](symbols-0451.md#sym-450347) · [вариант 3](symbols-0451.md#sym-450435) · [вариант 4](symbols-0451.md#sym-450448) · [вариант 5](symbols-0451.md#sym-450466)

<a id="sym-450513"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 44 · prototype

```
UE_API IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450331) · [вариант 2](symbols-0451.md#sym-450353) · [вариант 3](symbols-0451.md#sym-450436) · [вариант 4](symbols-0451.md#sym-450449) · [вариант 5](symbols-0451.md#sym-450467)

<a id="sym-450514"></a>

## FElectraTextureSample::GetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 45 · prototype

```
UE_API FIntPoint FElectraTextureSample::GetDim() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450332)

<a id="sym-450515"></a>

## FElectraTextureSample::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 47 · prototype

```
UE_API bool FElectraTextureSample::IsReadyForReuse()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450321) · [вариант 2](symbols-0451.md#sym-450447)

<a id="sym-450516"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 48 · prototype

```
UE_API void FElectraTextureSample::ShutdownPoolable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450322) · [вариант 2](symbols-0451.md#sym-450348) · [вариант 3](symbols-0451.md#sym-450437) · [вариант 4](symbols-0451.md#sym-450446)

Употребления имени в той же области · [строка 839](symbols-0451.md#sym-450328) · [строка 263](symbols-0451.md#sym-450346) · [строка 9](symbols-0451.md#sym-450431) · [строка 50](symbols-0451.md#sym-450439)

<a id="sym-450517"></a>

## FElectraTextureSample::GetConverterInfoFlags

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 51 · prototype

```
UE_API uint32 FElectraTextureSample::GetConverterInfoFlags() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450337) · [вариант 2](symbols-0451.md#sym-450354) · [вариант 3](symbols-0451.md#sym-450649)

<a id="sym-450518"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 52 · prototype

```
UE_API bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450338) · [вариант 2](symbols-0451.md#sym-450355) · [вариант 3](symbols-0451.md#sym-450452) · [вариант 4](symbols-0451.md#sym-450468)

<a id="sym-450519"></a>

## FElectraTextureSample::InitializeTextureOES

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 56 · prototype

```
UE_API FTextureRHIRef FElectraTextureSample::InitializeTextureOES(AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-0451.md#sym-450317)

<a id="sym-450520"></a>

## FElectraTextureSample::InitializeTextureVulkan

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 57 · prototype

```
UE_API FTextureRHIRef FElectraTextureSample::InitializeTextureVulkan(AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-0451.md#sym-450318)

<a id="sym-450521"></a>

## FElectraTextureSample::InitializeTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 59 · prototype

```
UE_API void FElectraTextureSample::InitializeTexture(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0451.md#sym-450319)

<a id="sym-450522"></a>

## FElectraTextureSample::SetupFromBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 60 · prototype

```
UE_API void FElectraTextureSample::SetupFromBuffer(const void * InBuffer,int32 InBufferSize)
```

[Разбор связанной реализации](symbols-0451.md#sym-450323)

<a id="sym-450523"></a>

## FElectraTextureSample::SetImageResources

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 61 · prototype

```
UE_API void FElectraTextureSample::SetImageResources(jobject InImageResources)
```

[Разбор связанной реализации](symbols-0451.md#sym-450320)

<a id="sym-450524"></a>

## FElectraTextureSample::CleanupImageResources

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 62 · prototype

```
UE_API void FElectraTextureSample::CleanupImageResources()
```

[Разбор связанной реализации](symbols-0451.md#sym-450324)

<a id="sym-450525"></a>

## FElectraTextureSample::CopyFromExternalTextureOES

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 63 · prototype

```
UE_API void FElectraTextureSample::CopyFromExternalTextureOES(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,FTextureRHIRef & InSrcTexture,const FVector2f & Scale,const FVector2f & Offset)
```

[Разбор связанной реализации](symbols-0451.md#sym-450335)

<a id="sym-450526"></a>

## FElectraTextureSample::CopyFromExternalTextureVulkan

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 64 · prototype

```
UE_API void FElectraTextureSample::CopyFromExternalTextureVulkan(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,FTextureRHIRef & InSrcTexture,const FVector2f & InScale,const FVector2f & InOffset)
```

[Разбор связанной реализации](symbols-0451.md#sym-450336)

<a id="sym-450527"></a>

## FElectraTextureSample::ConvertCpuOutputPath

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 66 · prototype

```
UE_API bool FElectraTextureSample::ConvertCpuOutputPath(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

[Разбор связанной реализации](symbols-0451.md#sym-450340)

<a id="sym-450528"></a>

## FElectraTextureSample::ConvertGpuOutputPath

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 67 · prototype

```
UE_API bool FElectraTextureSample::ConvertGpuOutputPath(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

[Разбор связанной реализации](symbols-0451.md#sym-450339)

<a id="sym-450529"></a>

## FElectraTextureSamplePool::FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 93 · prototype

```
UE_API FElectraTextureSamplePool::FElectraTextureSamplePool()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450310) · [вариант 2](symbols-0451.md#sym-450547) · [вариант 3](symbols-0451.md#sym-450634) · [вариант 4](symbols-0451.md#sym-450655)

<a id="sym-450530"></a>

## FElectraTextureSamplePool::Alloc

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 95 · function

```
TextureSample * FElectraTextureSamplePool::Alloc() const
```

AST · строки 95–98

```
97 Возвращает new TextureSample(Support)
```

<a id="sym-450531"></a>

## FElectraTextureSamplePool::GetCodecSurface

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Android/ElectraTextureSample.h, строка 100 · prototype

```
UE_API void * FElectraTextureSamplePool::GetCodecSurface()
```

[Разбор связанной реализации](symbols-0451.md#sym-450311)

<a id="sym-450532"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 26 · prototype

```
FElectraTextureSample::FElectraTextureSample(const TWeakPtr<FElectraMediaTexConvApple,ESPMode::ThreadSafe> & InTexConv)
```

[Разбор связанной реализации](symbols-0451.md#sym-450345)

<a id="sym-450533"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 27 · prototype

```
FElectraTextureSample::~FElectraTextureSample()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450328) · [вариант 2](symbols-0451.md#sym-450346) · [вариант 3](symbols-0451.md#sym-450431) · [вариант 4](symbols-0451.md#sym-450439) · [вариант 5](symbols-0451.md#sym-450461)

<a id="sym-450534"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 29 · prototype

```
bool FElectraTextureSample::FinishInitialization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450313) · [вариант 2](symbols-0451.md#sym-450349) · [вариант 3](symbols-0451.md#sym-450438) · [вариант 4](symbols-0451.md#sym-450445) · [вариант 5](symbols-0451.md#sym-450465)

<a id="sym-450535"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 32 · prototype

```
const void * FElectraTextureSample::GetBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450329) · [вариант 2](symbols-0451.md#sym-450351) · [вариант 3](symbols-0451.md#sym-450433) · [вариант 4](symbols-0451.md#sym-450455) · [вариант 5](symbols-0451.md#sym-450469)

Комментарий исходника

```
~ IMediaTextureSample interface
```

<a id="sym-450536"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 33 · prototype

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450333) · [вариант 2](symbols-0451.md#sym-450350) · [вариант 3](symbols-0451.md#sym-450434) · [вариант 4](symbols-0451.md#sym-450457) · [вариант 5](symbols-0451.md#sym-450471)

<a id="sym-450537"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 34 · prototype

```
uint32 FElectraTextureSample::GetStride() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450334) · [вариант 2](symbols-0451.md#sym-450352) · [вариант 3](symbols-0451.md#sym-450432) · [вариант 4](symbols-0451.md#sym-450456) · [вариант 5](symbols-0451.md#sym-450470)

<a id="sym-450538"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 35 · prototype

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450330) · [вариант 2](symbols-0451.md#sym-450347) · [вариант 3](symbols-0451.md#sym-450435) · [вариант 4](symbols-0451.md#sym-450448) · [вариант 5](symbols-0451.md#sym-450466)

<a id="sym-450539"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 36 · prototype

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450331) · [вариант 2](symbols-0451.md#sym-450353) · [вариант 3](symbols-0451.md#sym-450436) · [вариант 4](symbols-0451.md#sym-450449) · [вариант 5](symbols-0451.md#sym-450467)

<a id="sym-450540"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 38 · prototype

```
void FElectraTextureSample::ShutdownPoolable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450322) · [вариант 2](symbols-0451.md#sym-450348) · [вариант 3](symbols-0451.md#sym-450437) · [вариант 4](symbols-0451.md#sym-450446)

Употребления имени в той же области · [строка 839](symbols-0451.md#sym-450328) · [строка 263](symbols-0451.md#sym-450346) · [строка 9](symbols-0451.md#sym-450431) · [строка 50](symbols-0451.md#sym-450439)

<a id="sym-450541"></a>

## FElectraTextureSample::GetConverterInfoFlags

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 47 · prototype

```
uint32 FElectraTextureSample::GetConverterInfoFlags() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450337) · [вариант 2](symbols-0451.md#sym-450354) · [вариант 3](symbols-0451.md#sym-450649)

<a id="sym-450542"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 48 · prototype

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450338) · [вариант 2](symbols-0451.md#sym-450355) · [вариант 3](symbols-0451.md#sym-450452) · [вариант 4](symbols-0451.md#sym-450468)

<a id="sym-450543"></a>

## FElectraMediaTexConvApple::FElectraMediaTexConvApple

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 59 · prototype

```
FElectraMediaTexConvApple::FElectraMediaTexConvApple()
```

[Разбор связанной реализации](symbols-0451.md#sym-450342)

<a id="sym-450544"></a>

## FElectraMediaTexConvApple::~FElectraMediaTexConvApple

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 60 · prototype

```
FElectraMediaTexConvApple::~FElectraMediaTexConvApple()
```

[Разбор связанной реализации](symbols-0451.md#sym-450343)

<a id="sym-450545"></a>

## FElectraMediaTexConvApple::ConvertTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 63 · prototype

```
void FElectraMediaTexConvApple::ConvertTexture(FTextureRHIRef & InDstTexture,CVImageBufferRef InImageBufferRef,bool bFullRange,EMediaTextureSampleFormat Format,const FMatrix44f & YUVMtx,const UE::Color::FColorSpace & SourceColorSpace,UE::Color::EEncoding EncodingType,float NormalizationFactor)
```

[Разбор связанной реализации](symbols-0451.md#sym-450344)

<a id="sym-450546"></a>

## FElectraMediaTexConvApple::ConvertTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 66 · function

```
void FElectraMediaTexConvApple::ConvertTexture(FTextureRHIRef & InDstTexture,CVImageBufferRef InImageBufferRef,bool bFullRange,EMediaTextureSampleFormat Format,const FMatrix44f & YUVMtx,const FMatrix44d & GamutToXYZMtx,UE::Color::EEncoding EncodingType,float NormalizationFactor)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-450547"></a>

## FElectraTextureSamplePool::FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 81 · function

```
FElectraTextureSamplePool::FElectraTextureSamplePool()
```

AST · строки 81–84

```
82 Инициализирует — : TMediaObjectPool<TextureSample, FElectraTextureSamplePool>(this) , TexConv(new FElectraMediaTexConvApple())
84 Пустое тело функции.
```

<a id="sym-450548"></a>

## FElectraTextureSamplePool::Alloc

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Apple/ElectraTextureSample.h, строка 86 · function

```
TextureSample * FElectraTextureSamplePool::Alloc() const
```

AST · строки 86–89

```
88 Возвращает new TextureSample(TexConv)
```

<a id="sym-450549"></a>

## ElectraColorimetryUtils::TranslateMPEGColorPrimaries

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/ElectraTextureSampleUtils.h, строка 15 · function

```
UE::Color::EColorSpace ElectraColorimetryUtils::TranslateMPEGColorPrimaries(uint8 InPrimaries)
```

AST · строки 15–39

```
17 Выбор ветви — switch (InPrimaries)
19   Ветка 1
20   Ветка 2
22     Возвращает UE::Color::EColorSpace::sRGB
24   Ветка 6
25   Ветка 7
27     Возвращает UE::Color::EColorSpace::sRGB
29   Ветка 9
31     Возвращает UE::Color::EColorSpace::Rec2020
33   Ветка default
35     Выходит из ближайшего цикла или switch — break;
38 Возвращает UE::Color::EColorSpace::sRGB
```

<a id="sym-450550"></a>

## ElectraColorimetryUtils::TranslateMPEGMatrixCoefficients

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/ElectraTextureSampleUtils.h, строка 41 · function

```
UE::Color::EColorSpace ElectraColorimetryUtils::TranslateMPEGMatrixCoefficients(uint8 InMatrixCoefficients)
```

AST · строки 41–69

```
43 Выбор ветви — switch (InMatrixCoefficients)
45   Ветка 0
47     Возвращает UE::Color::EColorSpace::None
49   Ветка 1
50   Ветка 2
52     Возвращает UE::Color::EColorSpace::sRGB
54   Ветка 6
55   Ветка 7
57     Возвращает UE::Color::EColorSpace::sRGB
59   Ветка 9
61     Возвращает UE::Color::EColorSpace::Rec2020
63   Ветка default
65     Выходит из ближайшего цикла или switch — break;
68 Возвращает UE::Color::EColorSpace::sRGB
```

<a id="sym-450551"></a>

## ElectraColorimetryUtils::TranslateMPEGTransferCharacteristics

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/ElectraTextureSampleUtils.h, строка 71 · function

```
UE::Color::EEncoding ElectraColorimetryUtils::TranslateMPEGTransferCharacteristics(uint8 InTransferCharacteristics)
```

AST · строки 71–105

```
73 Выбор ветви — switch (InTransferCharacteristics)
75   Ветка 1
76   Ветка 6
77   Ветка 7
78   Ветка 14
79   Ветка 15
81     Возвращает UE::Color::EEncoding::sRGB
83   Ветка 18
85     Возвращает UE::Color::EEncoding::HLG
87   Ветка 2
89     Возвращает UE::Color::EEncoding::sRGB
91   Ветка 8
93     Возвращает UE::Color::EEncoding::Linear
95   Ветка 16
97     Возвращает UE::Color::EEncoding::ST2084
99   Ветка default
101     Выходит из ближайшего цикла или switch — break;
104 Возвращает UE::Color::EEncoding::sRGB
```

<a id="sym-450552"></a>

## FElectraAudioSample::~FElectraAudioSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 16 · prototype

```
UE_API FElectraAudioSample::~FElectraAudioSample()
```

[Разбор связанной реализации](symbols-0451.md#sym-450356)

<a id="sym-450553"></a>

## FElectraAudioSample::AllocateFor

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 18 · prototype

```
UE_API bool FElectraAudioSample::AllocateFor(EMediaAudioSampleFormat InFormat,uint32 InNumChannels,uint32 InNumFrames)
```

[Разбор связанной реализации](symbols-0451.md#sym-450357)

Комментарий исходника

```
Prepare the buffer to receive as many samples as specified for the given format, after which the data can be copied into the buffer.
```

<a id="sym-450554"></a>

## FElectraAudioSample::GetAllocatedSize

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 19 · function

```
uint32 FElectraAudioSample::GetAllocatedSize() const
```

AST · строки 19–20

```
20 Возвращает NumBytesAllocated
```

<a id="sym-450555"></a>

## FElectraAudioSample::GetWritableBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 21 · function

```
void * FElectraAudioSample::GetWritableBuffer()
```

AST · строки 21–22

```
22 Возвращает Buffer
```

<a id="sym-450556"></a>

## FElectraAudioSample::SetParameters

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 25 · prototype

```
UE_API void FElectraAudioSample::SetParameters(uint32 InSampleRate,const FMediaTimeStamp & InTime,const FTimespan & InDuration)
```

[Разбор связанной реализации](symbols-0451.md#sym-450358)

Комментарий исходника

```
Sets sample information of the data in the buffer.
```

<a id="sym-450557"></a>

## FElectraAudioSample::SetNumFrames

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 26 · function

```
void FElectraAudioSample::SetNumFrames(uint32 InNumFrames)
```

Выполняет присваивание NumFrames из InNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–27

```
27 Записывает в NumFrames значение InNumFrames
```

<a id="sym-450558"></a>

## FElectraAudioSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 30 · function

```
const void * FElectraAudioSample::GetBuffer()
```

AST · строки 30–31

```
31 Возвращает Buffer
```

<a id="sym-450559"></a>

## FElectraAudioSample::GetChannels

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 32 · function

```
uint32 FElectraAudioSample::GetChannels() const
```

AST · строки 32–33

```
33 Возвращает NumChannels
```

<a id="sym-450560"></a>

## FElectraAudioSample::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 34 · function

```
FTimespan FElectraAudioSample::GetDuration() const
```

AST · строки 34–35

```
35 Возвращает Duration
```

<a id="sym-450561"></a>

## FElectraAudioSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 36 · function

```
EMediaAudioSampleFormat FElectraAudioSample::GetFormat() const
```

AST · строки 36–37

```
37 Возвращает MediaAudioSampleFormat
```

<a id="sym-450562"></a>

## FElectraAudioSample::GetFrames

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 38 · function

```
uint32 FElectraAudioSample::GetFrames() const
```

AST · строки 38–39

```
39 Возвращает NumFrames
```

<a id="sym-450563"></a>

## FElectraAudioSample::GetSampleRate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 40 · function

```
uint32 FElectraAudioSample::GetSampleRate() const
```

AST · строки 40–41

```
41 Возвращает SampleRate
```

<a id="sym-450564"></a>

## FElectraAudioSample::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 42 · function

```
FMediaTimeStamp FElectraAudioSample::GetTime() const
```

AST · строки 42–43

```
43 Возвращает MediaTimeStamp
```

<a id="sym-450565"></a>

## FElectraAudioSample::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 47 · prototype

```
FElectraAudioSample::DECLARE_DELEGATE_OneParam(FReleaseDelegate,FElectraAudioSample *)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FReleaseDelegate,FElectraAudioSample *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-450566"></a>

## FElectraAudioSample::GetReleaseDelegate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 48 · function

```
FReleaseDelegate & FElectraAudioSample::GetReleaseDelegate()
```

Границы Ctags · строки 48–49

```
49 Возвращает ReleaseDelegate
```

<a id="sym-450567"></a>

## FElectraAudioSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 53 · prototype

```
UE_API void FElectraAudioSample::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-0451.md#sym-450359)

<a id="sym-450568"></a>

## FElectraAudioSamplePool::~FElectraAudioSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraAudioSample.h, строка 76 · prototype

```
FElectraAudioSamplePool::~FElectraAudioSamplePool()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450569"></a>

## IElectraBinarySample::GetSampleTypeGUID

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 17 · function

```
FGuid IElectraBinarySample::GetSampleTypeGUID()
```

AST · строки 17–21

```
19 Объявляет — static FGuid SampleTypeGUID(0xdfab9672, 0x754c459a, 0xa2831cb6, 0x332bab1d);
20 Возвращает SampleTypeGUID
```

<a id="sym-450570"></a>

## IElectraBinarySample::~IElectraBinarySample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 23 · prototype

```
IElectraBinarySample::~IElectraBinarySample()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450571"></a>

## IElectraBinarySample::GetData

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 24 · prototype

```
const void * IElectraBinarySample::GetData()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450572"></a>

## IElectraBinarySample::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 25 · prototype

```
FTimespan IElectraBinarySample::GetDuration() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450573"></a>

## IElectraBinarySample::GetSize

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 26 · prototype

```
uint32 IElectraBinarySample::GetSize() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450574"></a>

## IElectraBinarySample::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 27 · prototype

```
FMediaTimeStamp IElectraBinarySample::GetTime() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450575"></a>

## IElectraBinarySample::GetGUID

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 28 · prototype

```
FGuid IElectraBinarySample::GetGUID() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450576"></a>

## IElectraBinarySample::GetOrigin

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 44 · prototype

```
EOrigin IElectraBinarySample::GetOrigin() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450577"></a>

## IElectraBinarySample::GetDispatchedMode

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 47 · prototype

```
EDispatchedMode IElectraBinarySample::GetDispatchedMode() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450578"></a>

## IElectraBinarySample::GetSchemeIdUri

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 50 · prototype

```
const FString & IElectraBinarySample::GetSchemeIdUri() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450579"></a>

## IElectraBinarySample::GetValue

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 53 · prototype

```
const FString & IElectraBinarySample::GetValue() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450580"></a>

## IElectraBinarySample::GetID

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 56 · prototype

```
const FString & IElectraBinarySample::GetID() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450581"></a>

## IElectraBinarySample::GetTrackBaseTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraMetadataSample.h, строка 60 · prototype

```
TOptional<FMediaTimeStamp> IElectraBinarySample::GetTrackBaseTime() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-450582"></a>

## IElectraSamplesModule::~IElectraSamplesModule

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSamplesModule.h, строка 16 · prototype

```
IElectraSamplesModule::~IElectraSamplesModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450583"></a>

## FElectraSubtitleSample::~FElectraSubtitleSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 16 · prototype

```
FElectraSubtitleSample::~FElectraSubtitleSample()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450584"></a>

## FElectraSubtitleSample::GetGUID

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 18 · function

```
FGuid FElectraSubtitleSample::GetGUID() const
```

AST · строки 18–19

```
19 Объявляет — static FGuid SampleTypeGUID(0xC94C9B6F, 0x07DF4B88, 0xACE0B08A, 0x9EF6AA39);
19 Возвращает SampleTypeGUID
```

<a id="sym-450585"></a>

## FElectraSubtitleSample::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 20 · function

```
FMediaTimeStamp FElectraSubtitleSample::GetTime() const
```

AST · строки 20–21

```
21 Возвращает Timestamp
```

<a id="sym-450586"></a>

## FElectraSubtitleSample::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 22 · function

```
FTimespan FElectraSubtitleSample::GetDuration() const
```

AST · строки 22–23

```
23 Возвращает Duration
```

<a id="sym-450587"></a>

## FElectraSubtitleSample::GetPosition

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 24 · function

```
TOptional<FVector2D> FElectraSubtitleSample::GetPosition() const
```

AST · строки 24–25

```
25 Возвращает TOptional<FVector2D>()
```

<a id="sym-450588"></a>

## FElectraSubtitleSample::GetType

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 26 · function

```
EMediaOverlaySampleType FElectraSubtitleSample::GetType() const
```

AST · строки 26–27

```
27 Возвращает EMediaOverlaySampleType::Subtitle
```

<a id="sym-450589"></a>

## FElectraSubtitleSample::GetText

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraSubtitleSample.h, строка 28 · function

```
FText FElectraSubtitleSample::GetText() const
```

Возвращает результат FText::FromString с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–29

```
29 Возвращает FText::FromString(Text)
```

<a id="sym-450590"></a>

## IElectraTextureSampleBase::~IElectraTextureSampleBase

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 26 · prototype

```
UE_API IElectraTextureSampleBase::~IElectraTextureSampleBase()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450369) · [вариант 2](symbols-0451.md#sym-450400)

<a id="sym-450591"></a>

## IElectraTextureSampleBase::InitializeCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 28 · prototype

```
UE_API void IElectraTextureSampleBase::InitializeCommon(const Electra::FParamDict & InParams)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450366) · [вариант 2](symbols-0451.md#sym-450401)

<a id="sym-450592"></a>

## IElectraTextureSampleBase::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 29 · prototype

```
UE_API bool IElectraTextureSampleBase::FinishInitialization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450367) · [вариант 2](symbols-0451.md#sym-450402)

Употребления имени в той же области · [строка 561](symbols-0451.md#sym-450313) · [строка 254](symbols-0451.md#sym-450438) · [строка 299](symbols-0451.md#sym-450445)

<a id="sym-450593"></a>

## IElectraTextureSampleBase::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 31 · prototype

```
IElectraTextureSampleBase::DECLARE_DELEGATE_OneParam(FReleaseDelegate,IElectraTextureSampleBase *)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FReleaseDelegate,IElectraTextureSampleBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-450594"></a>

## IElectraTextureSampleBase::GetReleaseDelegate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 32 · prototype

```
UE_API FReleaseDelegate & IElectraTextureSampleBase::GetReleaseDelegate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450368) · [вариант 2](symbols-0451.md#sym-450403)

<a id="sym-450595"></a>

## IElectraTextureSampleBase::IsCacheable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 35 · prototype

```
UE_API bool IElectraTextureSampleBase::IsCacheable() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450370) · [вариант 2](symbols-0451.md#sym-450404)

<a id="sym-450596"></a>

## IElectraTextureSampleBase::InitializePoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 38 · prototype

```
UE_API void IElectraTextureSampleBase::InitializePoolable()
```

[Разбор связанной реализации](symbols-0451.md#sym-450371)

<a id="sym-450597"></a>

## IElectraTextureSampleBase::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 39 · prototype

```
UE_API void IElectraTextureSampleBase::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-0451.md#sym-450372)

<a id="sym-450598"></a>

## IElectraTextureSampleBase::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 40 · prototype

```
UE_API bool IElectraTextureSampleBase::IsReadyForReuse()
```

[Разбор связанной реализации](symbols-0451.md#sym-450373)

<a id="sym-450599"></a>

## IElectraTextureSampleBase::GetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 43 · prototype

```
UE_API FIntPoint IElectraTextureSampleBase::GetDim() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450374) · [вариант 2](symbols-0451.md#sym-450405)

Употребления имени в той же области · [строка 867](symbols-0451.md#sym-450332)

<a id="sym-450600"></a>

## IElectraTextureSampleBase::GetOutputDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 44 · prototype

```
UE_API FIntPoint IElectraTextureSampleBase::GetOutputDim() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450376) · [вариант 2](symbols-0451.md#sym-450407)

<a id="sym-450601"></a>

## IElectraTextureSampleBase::GetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 46 · prototype

```
UE_API FMediaTimeStamp IElectraTextureSampleBase::GetTime() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450377) · [вариант 2](symbols-0451.md#sym-450408)

<a id="sym-450602"></a>

## IElectraTextureSampleBase::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 47 · prototype

```
UE_API FTimespan IElectraTextureSampleBase::GetDuration() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450383) · [вариант 2](symbols-0451.md#sym-450414)

<a id="sym-450603"></a>

## IElectraTextureSampleBase::GetTimecode

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 49 · prototype

```
UE_API TOptional<FTimecode> IElectraTextureSampleBase::GetTimecode() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450384) · [вариант 2](symbols-0451.md#sym-450415)

<a id="sym-450604"></a>

## IElectraTextureSampleBase::GetFramerate

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 50 · prototype

```
UE_API TOptional<FFrameRate> IElectraTextureSampleBase::GetFramerate() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450385) · [вариант 2](symbols-0451.md#sym-450416)

<a id="sym-450605"></a>

## IElectraTextureSampleBase::GetAspectRatio

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 52 · prototype

```
UE_API double IElectraTextureSampleBase::GetAspectRatio() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450386) · [вариант 2](symbols-0451.md#sym-450417)

<a id="sym-450606"></a>

## IElectraTextureSampleBase::GetOrientation

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 53 · prototype

```
UE_API EMediaOrientation IElectraTextureSampleBase::GetOrientation() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450387) · [вариант 2](symbols-0451.md#sym-450418)

<a id="sym-450607"></a>

## IElectraTextureSampleBase::IsOutputSrgb

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 55 · prototype

```
UE_API bool IElectraTextureSampleBase::IsOutputSrgb() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450388) · [вариант 2](symbols-0451.md#sym-450419)

<a id="sym-450608"></a>

## IElectraTextureSampleBase::GetYUVToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 56 · prototype

```
UE_API const FMatrix & IElectraTextureSampleBase::GetYUVToRGBMatrix() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450389) · [вариант 2](symbols-0451.md#sym-450420)

<a id="sym-450609"></a>

## IElectraTextureSampleBase::GetFullRange

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 57 · prototype

```
UE_API bool IElectraTextureSampleBase::GetFullRange() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450390) · [вариант 2](symbols-0451.md#sym-450421)

<a id="sym-450610"></a>

## IElectraTextureSampleBase::GetSampleToRGBMatrix

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 59 · prototype

```
UE_API FMatrix44f IElectraTextureSampleBase::GetSampleToRGBMatrix() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450391) · [вариант 2](symbols-0451.md#sym-450422)

<a id="sym-450611"></a>

## IElectraTextureSampleBase::GetSourceColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 60 · prototype

```
UE_API const UE::Color::FColorSpace & IElectraTextureSampleBase::GetSourceColorSpace() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450392) · [вариант 2](symbols-0451.md#sym-450423)

<a id="sym-450612"></a>

## IElectraTextureSampleBase::GetEncodingType

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 61 · prototype

```
UE_API UE::Color::EEncoding IElectraTextureSampleBase::GetEncodingType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450393) · [вариант 2](symbols-0451.md#sym-450424)

<a id="sym-450613"></a>

## IElectraTextureSampleBase::GetHDRNitsNormalizationFactor

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 62 · prototype

```
UE_API float IElectraTextureSampleBase::GetHDRNitsNormalizationFactor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450394) · [вариант 2](symbols-0451.md#sym-450425)

<a id="sym-450614"></a>

## IElectraTextureSampleBase::GetDisplayMasteringLuminance

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 63 · prototype

```
UE_API bool IElectraTextureSampleBase::GetDisplayMasteringLuminance(float & OutMin,float & OutMax) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450395) · [вариант 2](symbols-0451.md#sym-450426)

<a id="sym-450615"></a>

## IElectraTextureSampleBase::GetDisplayMasteringColorSpace

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 64 · prototype

```
UE_API TOptional<UE::Color::FColorSpace> IElectraTextureSampleBase::GetDisplayMasteringColorSpace() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450396) · [вариант 2](symbols-0451.md#sym-450427)

<a id="sym-450616"></a>

## IElectraTextureSampleBase::GetMaxLuminanceLevels

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 65 · prototype

```
UE_API bool IElectraTextureSampleBase::GetMaxLuminanceLevels(uint16 & OutCLL,uint16 & OutFALL) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450397) · [вариант 2](symbols-0451.md#sym-450428)

<a id="sym-450617"></a>

## IElectraTextureSampleBase::GetToneMapMethod

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 66 · prototype

```
UE_API MediaShaders::EToneMapMethod IElectraTextureSampleBase::GetToneMapMethod() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450398) · [вариант 2](symbols-0451.md#sym-450429)

<a id="sym-450618"></a>

## IElectraTextureSampleBase::SetDim

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 68 · prototype

```
UE_API void IElectraTextureSampleBase::SetDim(const FIntPoint & InDim)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450375) · [вариант 2](symbols-0451.md#sym-450406)

<a id="sym-450619"></a>

## IElectraTextureSampleBase::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 69 · prototype

```
UE_API float IElectraTextureSampleBase::GetSampleDataScale(bool b10Bit) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450399) · [вариант 2](symbols-0451.md#sym-450430)

Употребления имени в той же области · [строка 703](symbols-0451.md#sym-450458)

<a id="sym-450620"></a>

## IElectraTextureSampleBase::SetTime

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 70 · prototype

```
UE_API void IElectraTextureSampleBase::SetTime(const FMediaTimeStamp & InTime)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450378) · [вариант 2](symbols-0451.md#sym-450409)

<a id="sym-450621"></a>

## IElectraTextureSampleBase::SetDuration

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 71 · prototype

```
UE_API void IElectraTextureSampleBase::SetDuration(const FTimespan & InDuration)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450379) · [вариант 2](symbols-0451.md#sym-450410)

<a id="sym-450622"></a>

## IElectraTextureSampleBase::GetColorimetry

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 72 · prototype

```
UE_API TSharedPtr<const IVideoDecoderColorimetry,ESPMode::ThreadSafe> IElectraTextureSampleBase::GetColorimetry() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450380) · [вариант 2](symbols-0451.md#sym-450411)

<a id="sym-450623"></a>

## IElectraTextureSampleBase::GetPixelFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 73 · prototype

```
UE_API EPixelFormat IElectraTextureSampleBase::GetPixelFormat() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450381) · [вариант 2](symbols-0451.md#sym-450412)

<a id="sym-450624"></a>

## IElectraTextureSampleBase::GetPixelFormatEncoding

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/IElectraTextureSample.h, строка 74 · prototype

```
UE_API EElectraTextureSamplePixelEncoding IElectraTextureSampleBase::GetPixelFormatEncoding() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450382) · [вариант 2](symbols-0451.md#sym-450413)

<a id="sym-450625"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 16 · prototype

```
FElectraTextureSample::FElectraTextureSample()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450626"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 17 · prototype

```
FElectraTextureSample::~FElectraTextureSample()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450328) · [вариант 2](symbols-0451.md#sym-450346) · [вариант 3](symbols-0451.md#sym-450431) · [вариант 4](symbols-0451.md#sym-450439) · [вариант 5](symbols-0451.md#sym-450461)

<a id="sym-450627"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 19 · prototype

```
bool FElectraTextureSample::FinishInitialization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450313) · [вариант 2](symbols-0451.md#sym-450349) · [вариант 3](symbols-0451.md#sym-450438) · [вариант 4](symbols-0451.md#sym-450445) · [вариант 5](symbols-0451.md#sym-450465)

<a id="sym-450628"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 21 · prototype

```
const void * FElectraTextureSample::GetBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450329) · [вариант 2](symbols-0451.md#sym-450351) · [вариант 3](symbols-0451.md#sym-450433) · [вариант 4](symbols-0451.md#sym-450455) · [вариант 5](symbols-0451.md#sym-450469)

<a id="sym-450629"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 22 · prototype

```
uint32 FElectraTextureSample::GetStride() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450334) · [вариант 2](symbols-0451.md#sym-450352) · [вариант 3](symbols-0451.md#sym-450432) · [вариант 4](symbols-0451.md#sym-450456) · [вариант 5](symbols-0451.md#sym-450470)

<a id="sym-450630"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 23 · prototype

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450333) · [вариант 2](symbols-0451.md#sym-450350) · [вариант 3](symbols-0451.md#sym-450434) · [вариант 4](symbols-0451.md#sym-450457) · [вариант 5](symbols-0451.md#sym-450471)

<a id="sym-450631"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 24 · prototype

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450330) · [вариант 2](symbols-0451.md#sym-450347) · [вариант 3](symbols-0451.md#sym-450435) · [вариант 4](symbols-0451.md#sym-450448) · [вариант 5](symbols-0451.md#sym-450466)

<a id="sym-450632"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 25 · prototype

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450331) · [вариант 2](symbols-0451.md#sym-450353) · [вариант 3](symbols-0451.md#sym-450436) · [вариант 4](symbols-0451.md#sym-450449) · [вариант 5](symbols-0451.md#sym-450467)

<a id="sym-450633"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 28 · prototype

```
void FElectraTextureSample::ShutdownPoolable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450322) · [вариант 2](symbols-0451.md#sym-450348) · [вариант 3](symbols-0451.md#sym-450437) · [вариант 4](symbols-0451.md#sym-450446)

Употребления имени в той же области · [строка 839](symbols-0451.md#sym-450328) · [строка 263](symbols-0451.md#sym-450346) · [строка 9](symbols-0451.md#sym-450431) · [строка 50](symbols-0451.md#sym-450439)

<a id="sym-450634"></a>

## FElectraTextureSamplePool::FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 44 · function

```
FElectraTextureSamplePool::FElectraTextureSamplePool()
```

AST · строки 44–46

```
45 Инициализирует — : TMediaObjectPool<TextureSample, FElectraTextureSamplePool>(this)
46 Пустое тело функции.
```

<a id="sym-450635"></a>

## FElectraTextureSamplePool::~FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 47 · prototype

```
FElectraTextureSamplePool::~FElectraTextureSamplePool()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450636"></a>

## FElectraTextureSamplePool::Alloc

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Linux/ElectraTextureSample.h, строка 48 · function

```
TextureSample * FElectraTextureSamplePool::Alloc() const
```

AST · строки 48–49

```
49 Возвращает new TextureSample()
```

<a id="sym-450637"></a>

## FElectraTextureSample::FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 39 · prototype

```
FElectraTextureSample::FElectraTextureSample()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450638"></a>

## FElectraTextureSample::~FElectraTextureSample

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 41 · prototype

```
FElectraTextureSample::~FElectraTextureSample()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450328) · [вариант 2](symbols-0451.md#sym-450346) · [вариант 3](symbols-0451.md#sym-450431) · [вариант 4](symbols-0451.md#sym-450439) · [вариант 5](symbols-0451.md#sym-450461)

<a id="sym-450639"></a>

## FElectraTextureSample::FinishInitialization

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 43 · prototype

```
bool FElectraTextureSample::FinishInitialization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450313) · [вариант 2](symbols-0451.md#sym-450349) · [вариант 3](symbols-0451.md#sym-450438) · [вариант 4](symbols-0451.md#sym-450445) · [вариант 5](symbols-0451.md#sym-450465)

<a id="sym-450640"></a>

## FElectraTextureSample::GetBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 49 · prototype

```
const void * FElectraTextureSample::GetBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450329) · [вариант 2](symbols-0451.md#sym-450351) · [вариант 3](symbols-0451.md#sym-450433) · [вариант 4](symbols-0451.md#sym-450455) · [вариант 5](symbols-0451.md#sym-450469)

<a id="sym-450641"></a>

## FElectraTextureSample::GetStride

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 50 · prototype

```
uint32 FElectraTextureSample::GetStride() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450334) · [вариант 2](symbols-0451.md#sym-450352) · [вариант 3](symbols-0451.md#sym-450432) · [вариант 4](symbols-0451.md#sym-450456) · [вариант 5](symbols-0451.md#sym-450470)

<a id="sym-450642"></a>

## FElectraTextureSample::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 51 · prototype

```
EMediaTextureSampleFormat FElectraTextureSample::GetFormat() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450333) · [вариант 2](symbols-0451.md#sym-450350) · [вариант 3](symbols-0451.md#sym-450434) · [вариант 4](symbols-0451.md#sym-450457) · [вариант 5](symbols-0451.md#sym-450471)

<a id="sym-450643"></a>

## FElectraTextureSample::GetTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 54 · prototype

```
FRHITexture * FElectraTextureSample::GetTexture() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450330) · [вариант 2](symbols-0451.md#sym-450347) · [вариант 3](symbols-0451.md#sym-450435) · [вариант 4](symbols-0451.md#sym-450448) · [вариант 5](symbols-0451.md#sym-450466)

<a id="sym-450644"></a>

## FElectraTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 57 · prototype

```
IMediaTextureSampleConverter * FElectraTextureSample::GetMediaTextureSampleConverter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450331) · [вариант 2](symbols-0451.md#sym-450353) · [вариант 3](symbols-0451.md#sym-450436) · [вариант 4](symbols-0451.md#sym-450449) · [вариант 5](symbols-0451.md#sym-450467)

<a id="sym-450645"></a>

## FElectraTextureSample::IsReadyForReuse

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 60 · prototype

```
bool FElectraTextureSample::IsReadyForReuse()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450321) · [вариант 2](symbols-0451.md#sym-450447)

<a id="sym-450646"></a>

## FElectraTextureSample::ShutdownPoolable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 61 · prototype

```
void FElectraTextureSample::ShutdownPoolable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450322) · [вариант 2](symbols-0451.md#sym-450348) · [вариант 3](symbols-0451.md#sym-450437) · [вариант 4](symbols-0451.md#sym-450446)

Употребления имени в той же области · [строка 839](symbols-0451.md#sym-450328) · [строка 263](symbols-0451.md#sym-450346) · [строка 9](symbols-0451.md#sym-450431) · [строка 50](symbols-0451.md#sym-450439)

<a id="sym-450647"></a>

## FElectraTextureSample::GetSampleDataScale

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 65 · prototype

```
float FElectraTextureSample::GetSampleDataScale(bool b10Bit) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450458) · [вариант 2](symbols-0451.md#sym-450472)

Комментарий исходника

```
private:
```

<a id="sym-450648"></a>

## FElectraTextureSample::Convert

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 67 · prototype

```
bool FElectraTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450338) · [вариант 2](symbols-0451.md#sym-450355) · [вариант 3](symbols-0451.md#sym-450452) · [вариант 4](symbols-0451.md#sym-450468)

<a id="sym-450649"></a>

## FElectraTextureSample::GetConverterInfoFlags

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 68 · function

```
uint32 FElectraTextureSample::GetConverterInfoFlags() const
```

AST · строки 68–71

```
70 Возвращает ConverterInfoFlags_PreprocessOnly
```

<a id="sym-450650"></a>

## FElectraTextureSample::GetSync

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 73 · prototype

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetSync(uint64 & OutSyncValue,TSharedPtr<std::atomic<bool>> & OutFenceSignalled)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450459) · [вариант 2](symbols-0451.md#sym-450473)

<a id="sym-450651"></a>

## FElectraTextureSample::GetTextureD3D

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 74 · prototype

```
TRefCountPtr<IUnknown> FElectraTextureSample::GetTextureD3D() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450460) · [вариант 2](symbols-0451.md#sym-450474)

<a id="sym-450652"></a>

## FElectraTextureSample::ClearDX11Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 118 · prototype

```
void FElectraTextureSample::ClearDX11Vars()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450442) · [вариант 2](symbols-0451.md#sym-450462)

<a id="sym-450653"></a>

## FElectraTextureSample::ClearDX12Vars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 119 · prototype

```
void FElectraTextureSample::ClearDX12Vars()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450443) · [вариант 2](symbols-0451.md#sym-450463)

<a id="sym-450654"></a>

## FElectraTextureSample::ClearBufferVars

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 120 · prototype

```
void FElectraTextureSample::ClearBufferVars()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0451.md#sym-450444) · [вариант 2](symbols-0451.md#sym-450464)

<a id="sym-450655"></a>

## FElectraTextureSamplePool::FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 130 · function

```
FElectraTextureSamplePool::FElectraTextureSamplePool()
```

AST · строки 130–132

```
131 Инициализирует — : TMediaObjectPool<TextureSample, FElectraTextureSamplePool>(this)
132 Пустое тело функции.
```

<a id="sym-450656"></a>

## FElectraTextureSamplePool::~FElectraTextureSamplePool

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 133 · prototype

```
FElectraTextureSamplePool::~FElectraTextureSamplePool()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450657"></a>

## FElectraTextureSamplePool::Alloc

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/ElectraTextureSample.h, строка 134 · function

```
TextureSample * FElectraTextureSamplePool::Alloc() const
```

AST · строки 134–135

```
135 Возвращает new TextureSample()
```

<a id="sym-450658"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 38 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12(uint32 InBlockIdx,TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 Width,uint32 Height,uint32 BytesPerPixel,D3D12_HEAP_TYPE InD3D12HeapType=D3D12_HEAP_TYPE_UPLOAD)
```

[Разбор связанной реализации](symbols-0451.md#sym-450477)

Комментарий исходника

```
Create instance for use with buffers (usually for uploading data)
```

<a id="sym-450659"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 41 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPoolBlock_DX12::FElectraMediaDecoderOutputBufferPoolBlock_DX12(uint32 InBlockIdx,TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 Width,uint32 Height,DXGI_FORMAT PixFmt,D3D12_HEAP_TYPE InD3D12HeapType=D3D12_HEAP_TYPE_DEFAULT)
```

[Разбор связанной реализации](symbols-0451.md#sym-450478)

Комментарий исходника

```
Create instance for use with textures (usually to receive any upload buffers or internal decoder texture data)
```

<a id="sym-450660"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::~FElectraMediaDecoderOutputBufferPoolBlock_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 43 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPoolBlock_DX12::~FElectraMediaDecoderOutputBufferPoolBlock_DX12()
```

[Разбор связанной реализации](symbols-0451.md#sym-450479)

<a id="sym-450661"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::GetMaxNumBuffers

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 45 · prototype

```
UE_API uint32 FElectraMediaDecoderOutputBufferPoolBlock_DX12::GetMaxNumBuffers() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450480)

<a id="sym-450662"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 48 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsBuffer(uint32 Width,uint32 Height,uint32 BytesPerPixel) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450481)

Комментарий исходника

```
Check if the current setup is compatible with the new parameters
```

<a id="sym-450663"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 51 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::IsCompatibleAsTexture(uint32 Width,uint32 Height,DXGI_FORMAT PixFmt) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450482)

Комментарий исходника

```
Check if the current setup is compatible with the new parameters
```

<a id="sym-450664"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::BufferAvailable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 54 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPoolBlock_DX12::BufferAvailable() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450483)

Комментарий исходника

```
Check if a buffer is available
```

<a id="sym-450665"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 57 · prototype

```
UE_API TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsBuffer(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 & OutPitch)
```

[Разбор связанной реализации](symbols-0451.md#sym-450484)

Комментарий исходника

```
Allocate a buffer resource and return suitable sync fence data
```

<a id="sym-450666"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 60 · prototype

```
UE_API TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateOutputDataAsTexture(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt)
```

[Разбор связанной реализации](symbols-0451.md#sym-450486)

Комментарий исходника

```
Allocate a texture resource and return suitable sync fence data
```

<a id="sym-450667"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::InitCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 64 · prototype

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::InitCommon()
```

[Разбор связанной реализации](symbols-0451.md#sym-450488)

<a id="sym-450668"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 66 · prototype

```
TRefCountPtr<ID3D12Resource> FElectraMediaDecoderOutputBufferPoolBlock_DX12::AllocateBuffer(HRESULT & OutResult,FString & OutMessage,TWeakPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> InPoolWeakRef,uint32 & OutBufferPitch,TFunction<void (D3D12_RESOURCE_DESC & Desc)> && InitializeDesc)
```

[Разбор связанной реализации](symbols-0451.md#sym-450489)

<a id="sym-450669"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::FreeBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 68 · prototype

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::FreeBuffer(int32 InBufferIdx)
```

[Разбор связанной реализации](symbols-0451.md#sym-450490)

<a id="sym-450670"></a>

## FElectraMediaDecoderOutputBufferPoolBlock_DX12::ResourceDestructionCallback

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 70 · prototype

```
void FElectraMediaDecoderOutputBufferPoolBlock_DX12::ResourceDestructionCallback(void * Context)
```

[Разбор связанной реализации](symbols-0451.md#sym-450504)

<a id="sym-450671"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 87 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12(TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel,D3D12_HEAP_TYPE InD3D12HeapType=D3D12_HEAP_TYPE_UPLOAD)
```

[Разбор связанной реализации](symbols-0451.md#sym-450491)

Комментарий исходника

```
Create instance for use with buffers (usually for uploading data)
```

<a id="sym-450672"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 90 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPool_DX12::FElectraMediaDecoderOutputBufferPool_DX12(TRefCountPtr<ID3D12Device> InD3D12Device,uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt,D3D12_HEAP_TYPE InD3D12HeapType=D3D12_HEAP_TYPE_DEFAULT)
```

[Разбор связанной реализации](symbols-0451.md#sym-450492)

Комментарий исходника

```
Create instance for use with textures (usually to receive any upload buffers or internal decoder texture data)
```

<a id="sym-450673"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::~FElectraMediaDecoderOutputBufferPool_DX12

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 92 · prototype

```
UE_API FElectraMediaDecoderOutputBufferPool_DX12::~FElectraMediaDecoderOutputBufferPool_DX12()
```

[Разбор связанной реализации](symbols-0451.md#sym-450493)

<a id="sym-450674"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 95 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsBuffer(uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450494)

Комментарий исходника

```
Check if the current setup is compatible with the new parameters
```

<a id="sym-450675"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 97 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPool_DX12::IsCompatibleAsTexture(uint32 InMaxNumBuffers,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450495)

<a id="sym-450676"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::BufferAvailable

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 100 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPool_DX12::BufferAvailable() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450496)

Комментарий исходника

```
Check if a buffer is available
```

<a id="sym-450677"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FOutputData::~FOutputData

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 105 · function

```
FElectraMediaDecoderOutputBufferPool_DX12::FOutputData::~FOutputData()
```

AST · строки 105–108

```
107 Вызывает check(ReadyToDestroy())
```

<a id="sym-450678"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::FOutputData::ReadyToDestroy

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 114 · function

```
bool FElectraMediaDecoderOutputBufferPool_DX12::FOutputData::ReadyToDestroy() const
```

AST · строки 114–125

```
116 Объявляет — bool bOk = true;
117 Ветка препроцессора — #if !UE_BUILD_SHIPPING
118   Если (Resource.IsValid())
120     Записывает в bOk значение Resource->AddRef() > 1 || Fence->GetCompletedValue() >= FenceValue
121     Вызывает Resource->Release()
124 Возвращает bOk
```

<a id="sym-450679"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsBuffer

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 128 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsBuffer(HRESULT & OutResult,FString & OutMessage,FOutputData & OutData,uint32 & OutPitch)
```

[Разбор связанной реализации](symbols-0451.md#sym-450497)

<a id="sym-450680"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsTexture

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 130 · prototype

```
UE_API bool FElectraMediaDecoderOutputBufferPool_DX12::AllocateOutputDataAsTexture(HRESULT & OutResult,FString & OutMessage,FOutputData & OutData,uint32 InWidth,uint32 InHeight,DXGI_FORMAT InPixFmt)
```

[Разбор связанной реализации](symbols-0451.md#sym-450498)

<a id="sym-450681"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::GetUpdatedBufferFence

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 132 · prototype

```
UE_API TRefCountPtr<ID3D12Fence> FElectraMediaDecoderOutputBufferPool_DX12::GetUpdatedBufferFence(uint64 & FenceValue)
```

[Разбор связанной реализации](symbols-0451.md#sym-450499)

<a id="sym-450682"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 135 · prototype

```
UE_API void FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust(uint8 * Dst,uint32 DstPitch,const uint8 * Src,uint32 SrcPitch,uint32 NumRows)
```

[Разбор связанной реализации](symbols-0451.md#sym-450500)

Комментарий исходника

```
Helper function to copy simple, linear texture data between differently picthed buffers
```

<a id="sym-450683"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::InitCommon

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 145 · prototype

```
void FElectraMediaDecoderOutputBufferPool_DX12::InitCommon()
```

[Разбор связанной реализации](symbols-0451.md#sym-450501)

<a id="sym-450684"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::AddPendingFree

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 153 · prototype

```
void FElectraMediaDecoderOutputBufferPool_DX12::AddPendingFree(uint32 InBlockIndex,uint32 InBufferIndex)
```

[Разбор связанной реализации](symbols-0451.md#sym-450502)

<a id="sym-450685"></a>

## FElectraMediaDecoderOutputBufferPool_DX12::HandlePendingFrees

Plugins/Media/ElectraUtil/Source/ElectraSamples/Public/Windows/WindowsElectraTextureSampleGPUBufferHelper.h, строка 154 · prototype

```
void FElectraMediaDecoderOutputBufferPool_DX12::HandlePendingFrees()
```

[Разбор связанной реализации](symbols-0451.md#sym-450503)

<a id="sym-450686"></a>

## FElectraAudioDecoderOutputFlac_Common::~FElectraAudioDecoderOutputFlac_Common

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 35 · function

```
FElectraAudioDecoderOutputFlac_Common::~FElectraAudioDecoderOutputFlac_Common()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FMemory::Free(Buffer)
```

<a id="sym-450687"></a>

## FElectraAudioDecoderOutputFlac_Common::GetPTS

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 40 · function

```
FTimespan FElectraAudioDecoderOutputFlac_Common::GetPTS() const
```

AST · строки 40–43

```
42 Возвращает PTS
```

<a id="sym-450688"></a>

## FElectraAudioDecoderOutputFlac_Common::GetUserValue

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 44 · function

```
uint64 FElectraAudioDecoderOutputFlac_Common::GetUserValue() const
```

AST · строки 44–47

```
46 Возвращает UserValue
```

<a id="sym-450689"></a>

## FElectraAudioDecoderOutputFlac_Common::GetNumChannels

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 49 · function

```
int32 FElectraAudioDecoderOutputFlac_Common::GetNumChannels() const
```

AST · строки 49–52

```
51 Возвращает NumChannels
```

<a id="sym-450690"></a>

## FElectraAudioDecoderOutputFlac_Common::GetSampleRate

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 53 · function

```
int32 FElectraAudioDecoderOutputFlac_Common::GetSampleRate() const
```

AST · строки 53–56

```
55 Возвращает SampleRate
```

<a id="sym-450691"></a>

## FElectraAudioDecoderOutputFlac_Common::GetNumFrames

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 57 · function

```
int32 FElectraAudioDecoderOutputFlac_Common::GetNumFrames() const
```

AST · строки 57–60

```
59 Возвращает NumFrames
```

<a id="sym-450692"></a>

## FElectraAudioDecoderOutputFlac_Common::IsInterleaved

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 61 · function

```
bool FElectraAudioDecoderOutputFlac_Common::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-450693"></a>

## FElectraAudioDecoderOutputFlac_Common::GetChannelPosition

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 65 · function

```
EChannelPosition FElectraAudioDecoderOutputFlac_Common::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 65–68

```
67 Возвращает InChannelNumber >= 0 && InChannelNumber < ChannelPositions.Num() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-450694"></a>

## FElectraAudioDecoderOutputFlac_Common::GetSampleFormat

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 69 · function

```
ESampleFormat FElectraAudioDecoderOutputFlac_Common::GetSampleFormat() const
```

AST · строки 69–72

```
71 Возвращает ESampleFormat::Float
```

<a id="sym-450695"></a>

## FElectraAudioDecoderOutputFlac_Common::GetBytesPerSample

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 73 · function

```
int32 FElectraAudioDecoderOutputFlac_Common::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает sizeof(float)
```

<a id="sym-450696"></a>

## FElectraAudioDecoderOutputFlac_Common::GetBytesPerFrame

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 77 · function

```
int32 FElectraAudioDecoderOutputFlac_Common::GetBytesPerFrame() const
```

AST · строки 77–80

```
79 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-450697"></a>

## FElectraAudioDecoderOutputFlac_Common::GetData

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 81 · function

```
const void * FElectraAudioDecoderOutputFlac_Common::GetData(int32 InChannelNumber) const
```

AST · строки 81–84

```
83 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber : nullptr
```

<a id="sym-450698"></a>

## FElectraFlacDecoder::GetConfigurationOptions

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 100 · function

```
void FElectraFlacDecoder::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-450699"></a>

## FElectraFlacDecoder::FElectraFlacDecoder

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 104 · prototype

```
FElectraFlacDecoder::FElectraFlacDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450746)

<a id="sym-450700"></a>

## FElectraFlacDecoder::~FElectraFlacDecoder

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 105 · prototype

```
FElectraFlacDecoder::~FElectraFlacDecoder()
```

[Разбор связанной реализации](symbols-0451.md#sym-450747)

<a id="sym-450701"></a>

## FElectraFlacDecoder::GetType

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 107 · function

```
IElectraDecoder::EType FElectraFlacDecoder::GetType() const
```

AST · строки 107–110

```
109 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-450702"></a>

## FElectraFlacDecoder::GetFeatures

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 112 · prototype

```
void FElectraFlacDecoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450751)

<a id="sym-450703"></a>

## FElectraFlacDecoder::GetError

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 114 · prototype

```
FError FElectraFlacDecoder::GetError() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450752)

<a id="sym-450704"></a>

## FElectraFlacDecoder::Close

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 116 · prototype

```
void FElectraFlacDecoder::Close()
```

[Разбор связанной реализации](symbols-0451.md#sym-450754)

<a id="sym-450705"></a>

## FElectraFlacDecoder::IsCompatibleWith

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 117 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraFlacDecoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450755)

<a id="sym-450706"></a>

## FElectraFlacDecoder::ResetToCleanStart

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 118 · prototype

```
bool FElectraFlacDecoder::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0451.md#sym-450756)

<a id="sym-450707"></a>

## FElectraFlacDecoder::DecodeAccessUnit

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 120 · prototype

```
EDecoderError FElectraFlacDecoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450763)

<a id="sym-450708"></a>

## FElectraFlacDecoder::SendEndOfData

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 121 · prototype

```
EDecoderError FElectraFlacDecoder::SendEndOfData()
```

[Разбор связанной реализации](symbols-0451.md#sym-450764)

<a id="sym-450709"></a>

## FElectraFlacDecoder::Flush

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 122 · prototype

```
EDecoderError FElectraFlacDecoder::Flush()
```

[Разбор связанной реализации](symbols-0451.md#sym-450765)

<a id="sym-450710"></a>

## FElectraFlacDecoder::HaveOutput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 123 · prototype

```
EOutputStatus FElectraFlacDecoder::HaveOutput()
```

[Разбор связанной реализации](symbols-0451.md#sym-450766)

<a id="sym-450711"></a>

## FElectraFlacDecoder::GetOutput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 124 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraFlacDecoder::GetOutput()
```

[Разбор связанной реализации](symbols-0451.md#sym-450767)

<a id="sym-450712"></a>

## FElectraFlacDecoder::CreateBitstreamProcessor

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 126 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraFlacDecoder::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–127

```
127 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-450713"></a>

## FElectraFlacDecoder::Suspend

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 129 · function

```
void FElectraFlacDecoder::Suspend()
```

AST · строки 129–130

```
130 Пустое тело функции.
```

<a id="sym-450714"></a>

## FElectraFlacDecoder::Resume

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 131 · function

```
void FElectraFlacDecoder::Resume()
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-450715"></a>

## FElectraFlacDecoder::FdfLaConfig::Reset

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 139 · function

```
void FElectraFlacDecoder::FdfLaConfig::Reset()
```

AST · строки 139–143

```
141 Записывает в SampleRate значение 0
142 Записывает в NumberOfChannels значение 0
```

<a id="sym-450716"></a>

## FElectraFlacDecoder::FdfLaConfig::SameAs

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 144 · function

```
bool FElectraFlacDecoder::FdfLaConfig::SameAs(const FdfLaConfig & rhs)
```

AST · строки 144–147

```
146 Возвращает SampleRate == rhs.SampleRate && NumberOfChannels == rhs.NumberOfChannels
```

<a id="sym-450717"></a>

## FElectraFlacDecoder::FCurrentInput::Reset

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 157 · function

```
void FElectraFlacDecoder::FCurrentInput::Reset()
```

AST · строки 157–164

```
159 Записывает в AccessUnit значение nullptr
160 Записывает в RemainingSize значение 0
161 Записывает в bAtEOS значение false
162 Записывает в bGotEOS значение false
163 Записывает в DecoderError значение FLAC__STREAM_DECODER_ERROR_STATUS_UNPARSEABLE_STREAM
```

<a id="sym-450718"></a>

## FElectraFlacDecoder::Parse_dfLa

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 167 · prototype

```
bool FElectraFlacDecoder::Parse_dfLa(FdfLaConfig & OutConfig,const TArray<uint8> & IndfLaBox,bool bFailOnError,bool bFullBox)
```

[Разбор связанной реализации](symbols-0451.md#sym-450748)

<a id="sym-450719"></a>

## FElectraFlacDecoder::PostError

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 169 · prototype

```
bool FElectraFlacDecoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0451.md#sym-450753)

<a id="sym-450720"></a>

## FElectraFlacDecoder::InternalDecoderCreate

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 171 · prototype

```
bool FElectraFlacDecoder::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0451.md#sym-450749)

<a id="sym-450721"></a>

## FElectraFlacDecoder::InternalDecoderDestroy

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 172 · prototype

```
void FElectraFlacDecoder::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0451.md#sym-450750)

<a id="sym-450722"></a>

## FElectraFlacDecoder::SetupChannelMap

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 174 · prototype

```
bool FElectraFlacDecoder::SetupChannelMap()
```

[Разбор связанной реализации](symbols-0451.md#sym-450757)

<a id="sym-450723"></a>

## FElectraFlacDecoder::ProcessInput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 175 · prototype

```
bool FElectraFlacDecoder::ProcessInput(const void * InData,int64 InDataSize,bool bGetResiduals)
```

[Разбор связанной реализации](symbols-0451.md#sym-450762)

<a id="sym-450724"></a>

## FElectraFlacDecoder::ReadCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 177 · prototype

```
FLAC__StreamDecoderReadStatus FElectraFlacDecoder::ReadCallback(const FLAC__StreamDecoder * InDecoder,FLAC__byte InBuffer[],size_t * InBytes)
```

[Разбор связанной реализации](symbols-0451.md#sym-450758)

<a id="sym-450725"></a>

## FElectraFlacDecoder::WriteCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 178 · prototype

```
FLAC__StreamDecoderWriteStatus FElectraFlacDecoder::WriteCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__Frame * InFrame,const FLAC__int32 * const InBuffer[])
```

[Разбор связанной реализации](symbols-0451.md#sym-450759)

<a id="sym-450726"></a>

## FElectraFlacDecoder::MetadataCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 179 · prototype

```
void FElectraFlacDecoder::MetadataCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__StreamMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0451.md#sym-450760)

<a id="sym-450727"></a>

## FElectraFlacDecoder::ErrorCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 180 · prototype

```
void FElectraFlacDecoder::ErrorCallback(const FLAC__StreamDecoder * InDecoder,FLAC__StreamDecoderErrorStatus InStatus)
```

[Разбор связанной реализации](symbols-0451.md#sym-450761)

<a id="sym-450728"></a>

## FElectraFlacDecoder::_ReadCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 181 · function

```
FLAC__StreamDecoderReadStatus FElectraFlacDecoder::_ReadCallback(const FLAC__StreamDecoder * InDecoder,FLAC__byte InBuffer[],size_t * InBytes,void * InClient_data)
```

AST · строки 181–182

```
182 Возвращает reinterpret_cast<FElectraFlacDecoder*>(InClient_data)->ReadCallback(InDecoder, InBuffer, InBytes)
```

<a id="sym-450729"></a>

## FElectraFlacDecoder::_WriteCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 183 · function

```
FLAC__StreamDecoderWriteStatus FElectraFlacDecoder::_WriteCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__Frame * InFrame,const FLAC__int32 * const InBuffer[],void * InClient_data)
```

AST · строки 183–184

```
184 Возвращает reinterpret_cast<FElectraFlacDecoder*>(InClient_data)->WriteCallback(InDecoder, InFrame, InBuffer)
```

<a id="sym-450730"></a>

## FElectraFlacDecoder::_MetadataCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 185 · function

```
void FElectraFlacDecoder::_MetadataCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__StreamMetadata * InMetadata,void * InClient_data)
```

AST · строки 185–186

```
186 Вызывает reinterpret_cast<FElectraFlacDecoder*>(InClient_data)->MetadataCallback(InDecoder, InMetadata)
```

<a id="sym-450731"></a>

## FElectraFlacDecoder::_ErrorCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 187 · function

```
void FElectraFlacDecoder::_ErrorCallback(const FLAC__StreamDecoder * InDecoder,FLAC__StreamDecoderErrorStatus InStatus,void * InClient_data)
```

AST · строки 187–188

```
188 Вызывает reinterpret_cast<FElectraFlacDecoder*>(InClient_data)->ErrorCallback(InDecoder, InStatus)
```

<a id="sym-450732"></a>

## FElectraCommonAudioFlacDecoderFactory::~FElectraCommonAudioFlacDecoderFactory

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 215 · function

```
FElectraCommonAudioFlacDecoderFactory::~FElectraCommonAudioFlacDecoderFactory()
```

AST · строки 215–216

```
216 Пустое тело функции.
```

<a id="sym-450733"></a>

## FElectraCommonAudioFlacDecoderFactory::FElectraCommonAudioFlacDecoderFactory

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 218 · function

```
FElectraCommonAudioFlacDecoderFactory::FElectraCommonAudioFlacDecoderFactory()
```

AST · строки 218–222

```
220 Записывает в LibName значение ANSI_TO_TCHAR(FLAC__VENDOR_STRING)
221 Записывает в LibVersion значение ANSI_TO_TCHAR(FLAC__VERSION_STRING)
```

<a id="sym-450734"></a>

## FElectraCommonAudioFlacDecoderFactory::GetListOfFactories

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 224 · function

```
void FElectraCommonAudioFlacDecoderFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 224–227

```
226 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-450735"></a>

## FElectraCommonAudioFlacDecoderFactory::GetConfigurationOptions

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 229 · function

```
void FElectraCommonAudioFlacDecoderFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FElectraFlacDecoder::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает FElectraFlacDecoder::GetConfigurationOptions(OutOptions)
```

<a id="sym-450736"></a>

## FElectraCommonAudioFlacDecoderFactory::SupportsDecoding

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 234 · function

```
int32 FElectraCommonAudioFlacDecoderFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 234–249

```
236 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
238   Возвращает 0
240 Если (!InCodecFormat.RFC6381.Equals(TEXT("flac"), ESearchCase::IgnoreCase))
242   Возвращает 0
244 Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
246   Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(FString(TEXT("Free Lossless Audio Codec (FLAC)"))))
248 Возвращает 5
```

<a id="sym-450737"></a>

## FElectraCommonAudioFlacDecoderFactory::CreateDecoder

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 251 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FElectraCommonAudioFlacDecoderFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 251–254

```
253 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? MakeShared<FElectraFlacDecoder, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-450738"></a>

## FElectraCommonAudioFlacDecoderFactory::GetProviderInformation

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 257 · function

```
const IProviderInformation & FElectraCommonAudioFlacDecoderFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 257–258

```
258 Возвращает *this
```

<a id="sym-450739"></a>

## FElectraCommonAudioFlacDecoderFactory::GetName

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 259 · function

```
FString FElectraCommonAudioFlacDecoderFactory::GetName() const
```

AST · строки 259–260

```
260 Возвращает FString(TEXT("libFLAC"))
```

<a id="sym-450740"></a>

## FElectraCommonAudioFlacDecoderFactory::GetVersion

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 261 · function

```
FString FElectraCommonAudioFlacDecoderFactory::GetVersion() const
```

AST · строки 261–262

```
262 Возвращает LibVersion
```

<a id="sym-450741"></a>

## FElectraCommonAudioFlacDecoderFactory::GetImplementation

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 263 · function

```
FString FElectraCommonAudioFlacDecoderFactory::GetImplementation() const
```

AST · строки 263–264

```
264 Возвращает LibName
```

<a id="sym-450742"></a>

## FElectraCommonAudioFlacDecoderFactory::GetVendor

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 265 · function

```
FString FElectraCommonAudioFlacDecoderFactory::GetVendor() const
```

AST · строки 265–266

```
266 Возвращает (FString())
```

<a id="sym-450743"></a>

## FElectraMediaFlacDecoder::Startup

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 278 · function

```
void FElectraMediaFlacDecoder::Startup()
```

AST · строки 278–288

```
281 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
284 Вызывает check(!FElectraCommonAudioFlacDecoderFactory::Self.IsValid())
285 Записывает в FElectraCommonAudioFlacDecoderFactory::Self значение MakeShared<FElectraCommonAudioFlacDecoderFactory, ESPMode::ThreadSafe>()
287 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioFlacDecoderFactory::Self.Get())
```

<a id="sym-450744"></a>

## FElectraMediaFlacDecoder::Shutdown

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 290 · function

```
void FElectraMediaFlacDecoder::Shutdown()
```

AST · строки 290–294

```
292 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioFlacDecoderFactory::Self.Get())
293 Вызывает FElectraCommonAudioFlacDecoderFactory::Self.Reset()
```

<a id="sym-450745"></a>

## FElectraMediaFlacDecoder::CreateFactory

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 296 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaFlacDecoder::CreateFactory()
```

AST · строки 296–299

```
298 Возвращает MakeShared<FElectraCommonAudioFlacDecoderFactory, ESPMode::ThreadSafe>()
298 Операция — ;
```

<a id="sym-450746"></a>

## FElectraFlacDecoder::FElectraFlacDecoder

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 305 · function

```
FElectraFlacDecoder::FElectraFlacDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 305–315

```
307 Если (InCodecFormat.DCR.Num())
309   Записывает в bHaveParseddfLa значение Parse_dfLa(DfLaConfig, InCodecFormat.DCR, false, false)
311 Если (!bHaveParseddfLa && InCodecFormat.ExtraBoxes.Contains(MP4Utilities::MakeBoxAtom('d','f','L','a')))
313   Записывает в bHaveParseddfLa значение Parse_dfLa(DfLaConfig, InCodecFormat.ExtraBoxes[MP4Utilities::MakeBoxAtom('d','f','L','a')], false, true)
```

<a id="sym-450747"></a>

## FElectraFlacDecoder::~FElectraFlacDecoder

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 317 · function

```
FElectraFlacDecoder::~FElectraFlacDecoder()
```

AST · строки 317–323

```
320 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
322 Вызывает Close()
```

<a id="sym-450748"></a>

## FElectraFlacDecoder::Parse_dfLa

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 325 · function

```
bool FElectraFlacDecoder::Parse_dfLa(FdfLaConfig & OutConfig,const TArray<uint8> & IndfLaBox,bool bFailOnError,bool bFullBox)
```

AST · строки 325–405

```
327 Если (IndfLaBox.Num() == 0)
329   Возвращает !bFailOnError ? false : PostError(0, TEXT("There is no 'dfLa' box to get FLAC information from"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
331 Иначе
331   Если (IndfLaBox.Num() < 8)
333     Возвращает !bFailOnError ? false : PostError(0, TEXT("Incomplete 'dfLa' box"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
336 Объявляет — MP4Utilities::FMP4AtomReader rd(IndfLaBox);
337 Объявляет — uint8 Value8 = 0;
338 Если (bFullBox)
340   Вызывает rd.Read(Value8)
341   Если (Value8 != 0)
343     Возвращает !bFailOnError ? false : PostError(0, TEXT("Unsupported 'dfLa' box version"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
345   Объявляет — uint64 Flags = 0;
346   Вызывает rd.ReadAsNumber(Flags, 3)
347   Если (Flags != 0)
349     Возвращает !bFailOnError ? false : PostError(0, TEXT("Unsupported 'dfLa' box flags"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
353 Объявляет — int32 LenToGo = IndfLaBox.Num() - (bFullBox ? 4 : 0);
354 Цикл с условием — while(1)
356   Если (LenToGo < 4)
358     Возвращает !bFailOnError ? false : PostError(0, TEXT("Incomplete 'dfLa' box"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
361   Вызывает rd.Read(Value8)
362   Объявляет — bool bIsLast = (Value8 & 0x80) != 0;
363   Объявляет — uint8 BlockType = Value8 & 0x7f;
364   Объявляет — uint64 l;
365   Вызывает rd.ReadAsNumber(l, 3)
366   Объявляет — int32 Length = (int32)l;
367   Объявляет — TArray<uint8> BlockData;
368   Вызывает BlockData.AddUninitialized(Length)
369   Обновляет LenToGo операцией -= с 4
370   Если (LenToGo < Length)
372     Возвращает !bFailOnError ? false : PostError(0, TEXT("Incomplete 'dfLa' box"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
374   Цикл — for(int32 i=0; i<Length; ++i)
376     Вызывает rd.Read(BlockData[i])
378   Обновляет LenToGo операцией -= с Length
381   Если (BlockType == 0)
383     Объявляет — Electra::FBitstreamReader si(BlockData.GetData(), BlockData.Num());
384     Объявляет — uint16 MinimumBlockSize = si.GetBits(16);
385     Объявляет — uint16 MaximumBlockSize = si.GetBits(16);
386     Объявляет — uint32 MinimumFrameSize = si.GetBits(24);
387     Объявляет — uint32 MaximumFrameSize = si.GetBits(24);
388     Объявляет — uint32 SampleRate = si.GetBits(20);
389     Объявляет — uint32 NumberOfChannels = si.GetBits(3) + 1;
390     Объявляет — uint32 BitsPerSample = si.GetBits(5) + 1;
391     Объявляет — uint64 TotalSamples = (((uint64)si.GetBits(4)) << 32) + si.GetBits(32);
394     Записывает в OutConfig.SampleRate значение (int32)SampleRate
395     Записывает в OutConfig.NumberOfChannels значение (int32)NumberOfChannels
398   Если (bIsLast || LenToGo <= 0)
400     Выходит из ближайшего цикла или switch — break;
404 Возвращает true
```

<a id="sym-450749"></a>

## FElectraFlacDecoder::InternalDecoderCreate

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 409 · function

```
bool FElectraFlacDecoder::InternalDecoderCreate()
```

AST · строки 409–427

```
411 Если (!DecoderHandle)
413   Записывает в DecoderHandle значение FLAC__stream_decoder_new()
414   Если (!DecoderHandle)
416     Возвращает PostError(0, TEXT("FLAC__stream_decoder_new() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
420   Объявляет — FLAC__StreamDecoderInitStatus Result = FLAC__stream_decoder_init_stream(DecoderHandle, &FElectraFlacDecoder::_ReadCallback, nullptr, nullptr, nullptr, nullptr, &FElectraFlacDecoder::_WriteCallback, &FElectraFlacDecoder::_MetadataCallback, &FElectraFlacDecoder::_ErrorCallback, this);
421   Если (Result != FLAC__STREAM_DECODER_INIT_STATUS_OK)
423     Возвращает PostError(Result, TEXT("FLAC__stream_decoder_init_stream() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
426 Возвращает true
```

<a id="sym-450750"></a>

## FElectraFlacDecoder::InternalDecoderDestroy

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 429 · function

```
void FElectraFlacDecoder::InternalDecoderDestroy()
```

AST · строки 429–437

```
431 Если (DecoderHandle)
433   Вызывает FLAC__stream_decoder_finish(DecoderHandle)
434   Вызывает FLAC__stream_decoder_delete(DecoderHandle)
435   Записывает в DecoderHandle значение nullptr
```

<a id="sym-450751"></a>

## FElectraFlacDecoder::GetFeatures

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 440 · function

```
void FElectraFlacDecoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-450752"></a>

## FElectraFlacDecoder::GetError

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 445 · function

```
IElectraDecoder::FError FElectraFlacDecoder::GetError() const
```

AST · строки 445–448

```
447 Возвращает LastError
```

<a id="sym-450753"></a>

## FElectraFlacDecoder::PostError

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 450 · function

```
bool FElectraFlacDecoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 450–456

```
452 Записывает в LastError.Code значение Code
453 Записывает в LastError.SdkCode значение ApiReturnValue
454 Записывает в LastError.Message значение MoveTemp(Message)
455 Возвращает false
```

<a id="sym-450754"></a>

## FElectraFlacDecoder::Close

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 458 · function

```
void FElectraFlacDecoder::Close()
```

AST · строки 458–463

```
460 Вызывает ResetToCleanStart()
462 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-450755"></a>

## FElectraFlacDecoder::IsCompatibleWith

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 465 · function

```
IElectraDecoder::ECSDCompatibility FElectraFlacDecoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 465–484

```
468 Если (!bHaveParseddfLa)
470   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
472 Объявляет — TArray<uint8> DCR = ElectraDecodersUtil::GetVariantValueUInt8Array(CSDAndAdditionalOptions, TEXT("dcr"));
473 Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(CSDAndAdditionalOptions, TEXT("csd"));
474 Объявляет — FdfLaConfig cfg;
475 Если (!Parse_dfLa(cfg, DCR.Num() ? DCR : CSD, false, false))
477   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
479 Если (cfg.SameAs(DfLaConfig))
481   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
483 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-450756"></a>

## FElectraFlacDecoder::ResetToCleanStart

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 486 · function

```
bool FElectraFlacDecoder::ResetToCleanStart()
```

AST · строки 486–496

```
488 Записывает в bFlushPending значение false
489 Вызывает CurrentOutput.Reset()
491 Записывает в bHaveParseddfLa значение false
492 Вызывает DfLaConfig.Reset()
493 Вызывает OutputChannelMap.Empty()
494 Вызывает InternalDecoderDestroy()
495 Возвращает true
```

<a id="sym-450757"></a>

## FElectraFlacDecoder::SetupChannelMap

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 498 · function

```
bool FElectraFlacDecoder::SetupChannelMap()
```

AST · строки 498–569

```
500 Если (OutputChannelMap.Num())
502   Возвращает true
505 Вызывает OutputChannelMap.Empty()
506 Вызывает OutputChannelMap.Init(IElectraDecoderAudioOutput::EChannelPosition::Disabled, DfLaConfig.NumberOfChannels)
507 Если (DfLaConfig.NumberOfChannels == 1)
509   Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::C
511 Иначе
511   Если (DfLaConfig.NumberOfChannels == 2)
513     Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
514     Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
516   Иначе
516     Если (DfLaConfig.NumberOfChannels == 3)
518       Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
519       Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
520       Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::C
522     Иначе
522       Если (DfLaConfig.NumberOfChannels == 4)
524         Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
525         Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
526         Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
527         Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
529       Иначе
529         Если (DfLaConfig.NumberOfChannels == 5)
531           Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
532           Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
533           Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::C
534           Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
535           Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
537         Иначе
537           Если (DfLaConfig.NumberOfChannels == 6)
539             Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
540             Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
541             Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::C
542             Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
543             Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
544             Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
546           Иначе
546             Если (DfLaConfig.NumberOfChannels == 7)
548               Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
549               Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
550               Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::C
551               Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
552               Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Cs
553               Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
554               Записывает в OutputChannelMap[6] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
556             Иначе
558               Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
559               Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
560               Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::C
561               Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
562               Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
563               Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
564               Записывает в OutputChannelMap[6] значение IElectraDecoderAudioOutput::EChannelPosition::Lsr
565               Записывает в OutputChannelMap[7] значение IElectraDecoderAudioOutput::EChannelPosition::Rsr
568 Возвращает true
```

<a id="sym-450758"></a>

## FElectraFlacDecoder::ReadCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 572 · function

```
FLAC__StreamDecoderReadStatus FElectraFlacDecoder::ReadCallback(const FLAC__StreamDecoder * InDecoder,FLAC__byte InBuffer[],size_t * InBytes)
```

AST · строки 572–589

```
574 Если (InDecoder == DecoderHandle)
576   Если (CurrentInput.RemainingSize <= 0)
578     Записывает в *InBytes значение 0
579     Возвращает CurrentInput.bAtEOS ? FLAC__STREAM_DECODER_READ_STATUS_END_OF_STREAM : FLAC__STREAM_DECODER_READ_STATUS_ABORT
581   Объявляет — int32 nb = (int32)(*InBytes) < CurrentInput.RemainingSize ? (int32)(*InBytes) : CurrentInput.RemainingSize;
582   Вызывает FMemory::Memcpy(InBuffer, CurrentInput.AccessUnit, nb)
583   Обновляет CurrentInput.RemainingSize операцией -= с nb
584   Записывает в CurrentInput.AccessUnit значение (const void*)(UPTRINT(CurrentInput.AccessUnit) + UPTRINT(nb))
585   Записывает в *InBytes значение nb
586   Возвращает FLAC__STREAM_DECODER_READ_STATUS_CONTINUE
588 Возвращает FLAC__STREAM_DECODER_READ_STATUS_ABORT
```

<a id="sym-450759"></a>

## FElectraFlacDecoder::WriteCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 591 · function

```
FLAC__StreamDecoderWriteStatus FElectraFlacDecoder::WriteCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__Frame * InFrame,const FLAC__int32 * const InBuffer[])
```

AST · строки 591–648

```
593 Если (InFrame->header.blocksize == 0)
595   Записывает в CurrentInput.bGotEOS значение true
596   Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_CONTINUE
599 Если (InFrame->header.channels != DfLaConfig.NumberOfChannels)
601   Вызывает PostError(0, TEXT("Mismatching number of channels between CSD and actual decoded output!"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
602   Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_ABORT
606 Если (CurrentOutput->NumFrames == 0)
608   Объявляет — uint64 AllocSize = sizeof(float) * InFrame->header.blocksize * InFrame->header.channels;
609   Записывает в CurrentOutput->Buffer значение (float*)FMemory::Malloc(AllocSize)
610   Записывает в CurrentOutput->NumChannels значение (int32) InFrame->header.channels
611   Записывает в CurrentOutput->SampleRate значение (int32) InFrame->header.sample_rate
613 Иначе
615   Если (CurrentOutput->NumChannels != (int32) InFrame->header.channels)
617     Вызывает PostError(0, TEXT("Mismatching number of decoded channels during decode sequence!"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
618     Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_ABORT
620   Если (CurrentOutput->SampleRate != (int32) InFrame->header.sample_rate)
622     Вызывает PostError(0, TEXT("Mismatching sample rate during decode sequence!"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
623     Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_ABORT
625   Объявляет — uint64 ReAllocSize = sizeof(float) * (InFrame->header.blocksize + CurrentOutput->NumFrames) * InFrame->header.channels;
626   Записывает в CurrentOutput->Buffer значение (float*)FMemory::Realloc(CurrentOutput->Buffer, ReAllocSize)
628 Если (!CurrentOutput->Buffer)
630   Вызывает PostError(0, TEXT("Failed to allocate output sample buffer!"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
631   Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_ABORT
634 Объявляет — float Scale = (InFrame->header.bits_per_sample >= 8 && InFrame->header.bits_per_sample <= 32) ? 1.0f / (int32)(1 << (InFrame->header.bits_per_sample - 1)) : 0.0;
635 Цикл — for(int32 ch=0; ch<CurrentOutput->NumChannels; ++ch)
637   Объявляет — const FLAC__int32* DecodedChannelBase = InBuffer[ch];
638   Объявляет — float* OutChannelBase = CurrentOutput->Buffer + (CurrentOutput->NumFrames * CurrentOutput->NumChannels) + ch;
639   Цикл — for(uint32 i=0; i<InFrame->header.blocksize; ++i)
641     Записывает в *OutChannelBase значение *DecodedChannelBase++ * Scale
642     Обновляет OutChannelBase операцией += с CurrentOutput->NumChannels
645 Обновляет CurrentOutput->NumFrames операцией += с (int32) InFrame->header.blocksize
647 Возвращает FLAC__STREAM_DECODER_WRITE_STATUS_CONTINUE
```

<a id="sym-450760"></a>

## FElectraFlacDecoder::MetadataCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 650 · function

```
void FElectraFlacDecoder::MetadataCallback(const FLAC__StreamDecoder * InDecoder,const FLAC__StreamMetadata * InMetadata)
```

AST · строки 650–653

```
651 Пустое тело функции.
```

<a id="sym-450761"></a>

## FElectraFlacDecoder::ErrorCallback

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 655 · function

```
void FElectraFlacDecoder::ErrorCallback(const FLAC__StreamDecoder * InDecoder,FLAC__StreamDecoderErrorStatus InStatus)
```

Выполняет присваивание CurrentInput.DecoderError из InStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 655–658

```
657 Записывает в CurrentInput.DecoderError значение InStatus
```

<a id="sym-450762"></a>

## FElectraFlacDecoder::ProcessInput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 661 · function

```
bool FElectraFlacDecoder::ProcessInput(const void * InData,int64 InDataSize,bool bGetResiduals)
```

AST · строки 661–699

```
663 Если (!DecoderHandle)
665   Возвращает false
668 Если (!bGetResiduals)
670   Вызывает CurrentInput.Reset()
671   Записывает в CurrentInput.AccessUnit значение InData
672   Записывает в CurrentInput.RemainingSize значение (int32)InDataSize
674 Иначе
676   Записывает в CurrentInput.bAtEOS значение true
679 Цикл с условием — while(CurrentInput.RemainingSize > 0 || bGetResiduals)
681   Объявляет — bool bOk = !!(bGetResiduals ? FLAC__stream_decoder_process_until_end_of_stream(DecoderHandle) : FLAC__stream_decoder_process_single(DecoderHandle));
682   Если (!bOk)
684     Возвращает PostError(CurrentInput.DecoderError, TEXT("FLAC__stream_decoder_process_single() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
686   Объявляет — FLAC__StreamDecoderState State = FLAC__stream_decoder_get_state(DecoderHandle);
687   Если (State == FLAC__STREAM_DECODER_END_OF_STREAM || State == FLAC__STREAM_DECODER_ABORTED || CurrentInput.bGotEOS)
690     Если (State == FLAC__STREAM_DECODER_END_OF_STREAM)
692       Вызывает FLAC__stream_decoder_flush(DecoderHandle)
694     Выходит из ближайшего цикла или switch — break;
697 Записывает в CurrentOutput->ChannelPositions значение OutputChannelMap
698 Возвращает true
```

<a id="sym-450763"></a>

## FElectraFlacDecoder::DecodeAccessUnit

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 701 · function

```
IElectraDecoder::EDecoderError FElectraFlacDecoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 701–767

```
704 Если (LastError.IsSet())
706   Возвращает IElectraDecoder::EDecoderError::Error
710 Если (bFlushPending)
712   Возвращает IElectraDecoder::EDecoderError::EndOfData
717 Если (CurrentOutput.IsValid())
719   Возвращает IElectraDecoder::EDecoderError::NoBuffer
723 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
726   Если (!bHaveParseddfLa)
728     Если (InAdditionalOptions.Contains(TEXT("dcr")))
730       Записывает в bHaveParseddfLa значение Parse_dfLa(DfLaConfig, ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("dcr")), true, false)
732     Если (!bHaveParseddfLa && InAdditionalOptions.Contains(TEXT("dfLa")))
734       Записывает в bHaveParseddfLa значение Parse_dfLa(DfLaConfig, ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("dfLa")), true, true)
736     Если (!bHaveParseddfLa)
738       Возвращает IElectraDecoder::EDecoderError::Error
742   Если (!SetupChannelMap())
745     Возвращает IElectraDecoder::EDecoderError::Error
748   Если (!DecoderHandle && !InternalDecoderCreate())
750     Возвращает IElectraDecoder::EDecoderError::Error
753   Если (!CurrentOutput.IsValid())
755     Записывает в CurrentOutput значение MakeShared<FElectraAudioDecoderOutputFlac_Common>()
756     Записывает в CurrentOutput->PTS значение InInputAccessUnit.PTS
757     Записывает в CurrentOutput->UserValue значение InInputAccessUnit.UserValue
760   Если (!ProcessInput(InInputAccessUnit.Data, InInputAccessUnit.DataSize, false))
762     Вызывает CurrentOutput.Reset()
763     Возвращает IElectraDecoder::EDecoderError::Error
766 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450764"></a>

## FElectraFlacDecoder::SendEndOfData

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 769 · function

```
IElectraDecoder::EDecoderError FElectraFlacDecoder::SendEndOfData()
```

AST · строки 769–783

```
772 Если (LastError.IsSet())
774   Возвращает IElectraDecoder::EDecoderError::Error
777 Если (bFlushPending)
779   Возвращает IElectraDecoder::EDecoderError::EndOfData
781 Записывает в bFlushPending значение true
782 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450765"></a>

## FElectraFlacDecoder::Flush

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 785 · function

```
IElectraDecoder::EDecoderError FElectraFlacDecoder::Flush()
```

AST · строки 785–794

```
788 Если (LastError.IsSet())
790   Возвращает IElectraDecoder::EDecoderError::Error
792 Вызывает ResetToCleanStart()
793 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450766"></a>

## FElectraFlacDecoder::HaveOutput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 796 · function

```
IElectraDecoder::EOutputStatus FElectraFlacDecoder::HaveOutput()
```

AST · строки 796–834

```
799 Если (LastError.IsSet())
801   Возвращает IElectraDecoder::EOutputStatus::Error
804 Если (CurrentOutput.IsValid())
806   Возвращает IElectraDecoder::EOutputStatus::Available
809 Если (bFlushPending)
811   Если (!CurrentOutput.IsValid())
813     Записывает в CurrentOutput значение MakeShared<FElectraAudioDecoderOutputFlac_Common>()
818   Если (!ProcessInput(nullptr, 0, true))
820     Вызывает CurrentOutput.Reset()
821     Возвращает IElectraDecoder::EOutputStatus::Error
828   Вызывает CurrentOutput.Reset()
830   Записывает в bFlushPending значение false
831   Возвращает IElectraDecoder::EOutputStatus::EndOfData
833 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-450767"></a>

## FElectraFlacDecoder::GetOutput

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.cpp, строка 836 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraFlacDecoder::GetOutput()
```

AST · строки 836–841

```
838 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
839 Вызывает CurrentOutput.Reset()
840 Возвращает Out
```

<a id="sym-450768"></a>

## FElectraMediaFlacDecoder::Startup

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.h, строка 11 · prototype

```
void FElectraMediaFlacDecoder::Startup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450743)

<a id="sym-450769"></a>

## FElectraMediaFlacDecoder::Shutdown

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.h, строка 12 · prototype

```
void FElectraMediaFlacDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450744)

<a id="sym-450770"></a>

## FElectraMediaFlacDecoder::CreateFactory

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoder/ElectraMediaFlacDecoder.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaFlacDecoder::CreateFactory()
```

[Разбор связанной реализации](symbols-0451.md#sym-450745)

<a id="sym-450771"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogFlacElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450772"></a>

## FFlacElectraDecoderModule::StartupModule

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.cpp, строка 14 · function

```
void FFlacElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaFlacDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaFlacDecoder::Startup()
```

<a id="sym-450773"></a>

## FFlacElectraDecoderModule::ShutdownModule

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.cpp, строка 19 · function

```
void FFlacElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaFlacDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaFlacDecoder::Shutdown()
```

<a id="sym-450774"></a>

## FFlacElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.cpp, строка 24 · function

```
bool FFlacElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-450775"></a>

## IMPLEMENT_MODULE

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FFlacElectraDecoderModule,FlacDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450776"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/FlacDecoderElectra/Source/FlacDecoderElectra/Private/FlacDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFlacElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450777"></a>

## FVideoDecoderOutputHAPElectra::~FVideoDecoderOutputHAPElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 37 · function

```
FVideoDecoderOutputHAPElectra::~FVideoDecoderOutputHAPElectra()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-450778"></a>

## FVideoDecoderOutputHAPElectra::GetPTS

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 41 · function

```
FTimespan FVideoDecoderOutputHAPElectra::GetPTS() const
```

AST · строки 41–44

```
43 Возвращает PTS
```

<a id="sym-450779"></a>

## FVideoDecoderOutputHAPElectra::GetUserValue

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 45 · function

```
uint64 FVideoDecoderOutputHAPElectra::GetUserValue() const
```

AST · строки 45–48

```
47 Возвращает UserValue
```

<a id="sym-450780"></a>

## FVideoDecoderOutputHAPElectra::GetOutputType

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 50 · function

```
EOutputType FVideoDecoderOutputHAPElectra::GetOutputType() const
```

AST · строки 50–53

```
52 Возвращает EOutputType::Output
```

<a id="sym-450781"></a>

## FVideoDecoderOutputHAPElectra::GetWidth

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 55 · function

```
int32 FVideoDecoderOutputHAPElectra::GetWidth() const
```

AST · строки 55–58

```
57 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-450782"></a>

## FVideoDecoderOutputHAPElectra::GetHeight

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 59 · function

```
int32 FVideoDecoderOutputHAPElectra::GetHeight() const
```

AST · строки 59–62

```
61 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-450783"></a>

## FVideoDecoderOutputHAPElectra::GetDecodedWidth

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 63 · function

```
int32 FVideoDecoderOutputHAPElectra::GetDecodedWidth() const
```

AST · строки 63–66

```
65 Возвращает Width
```

<a id="sym-450784"></a>

## FVideoDecoderOutputHAPElectra::GetDecodedHeight

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 67 · function

```
int32 FVideoDecoderOutputHAPElectra::GetDecodedHeight() const
```

AST · строки 67–70

```
69 Возвращает Height
```

<a id="sym-450785"></a>

## FVideoDecoderOutputHAPElectra::GetCropValues

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 71 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputHAPElectra::GetCropValues() const
```

AST · строки 71–74

```
73 Возвращает Crop
```

<a id="sym-450786"></a>

## FVideoDecoderOutputHAPElectra::GetAspectRatioW

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 75 · function

```
int32 FVideoDecoderOutputHAPElectra::GetAspectRatioW() const
```

AST · строки 75–78

```
77 Возвращает AspectW
```

<a id="sym-450787"></a>

## FVideoDecoderOutputHAPElectra::GetAspectRatioH

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 79 · function

```
int32 FVideoDecoderOutputHAPElectra::GetAspectRatioH() const
```

AST · строки 79–82

```
81 Возвращает AspectH
```

<a id="sym-450788"></a>

## FVideoDecoderOutputHAPElectra::GetFrameRateNumerator

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 83 · function

```
int32 FVideoDecoderOutputHAPElectra::GetFrameRateNumerator() const
```

AST · строки 83–86

```
85 Возвращает FrameRateN
```

<a id="sym-450789"></a>

## FVideoDecoderOutputHAPElectra::GetFrameRateDenominator

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 87 · function

```
int32 FVideoDecoderOutputHAPElectra::GetFrameRateDenominator() const
```

AST · строки 87–90

```
89 Возвращает FrameRateD
```

<a id="sym-450790"></a>

## FVideoDecoderOutputHAPElectra::GetNumberOfBits

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 91 · function

```
int32 FVideoDecoderOutputHAPElectra::GetNumberOfBits() const
```

AST · строки 91–94

```
93 Возвращает NumBits
```

<a id="sym-450791"></a>

## FVideoDecoderOutputHAPElectra::GetExtraValues

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 95 · function

```
void FVideoDecoderOutputHAPElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-450792"></a>

## FVideoDecoderOutputHAPElectra::GetPlatformOutputHandle

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 99 · function

```
void * FVideoDecoderOutputHAPElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 99–106

```
101 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
103   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputHAPElectra*>(this))
105 Возвращает nullptr
```

<a id="sym-450793"></a>

## FVideoDecoderOutputHAPElectra::CopyPlatformImage

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 107 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputHAPElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 107–110

```
109 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-450794"></a>

## FVideoDecoderOutputHAPElectra::GetCodec4CC

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 113 · function

```
uint32 FVideoDecoderOutputHAPElectra::GetCodec4CC() const
```

AST · строки 113–116

```
115 Возвращает Codec4CC
```

<a id="sym-450795"></a>

## FVideoDecoderOutputHAPElectra::GetNumberOfBuffers

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 117 · function

```
int32 FVideoDecoderOutputHAPElectra::GetNumberOfBuffers() const
```

AST · строки 117–120

```
119 Возвращает NumBuffers
```

<a id="sym-450796"></a>

## FVideoDecoderOutputHAPElectra::GetBufferDataByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 121 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputHAPElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 121–132

```
123 Если (InBufferIndex == 0)
125   Возвращает Buffer[Buffer_Color].Buffer
127 Иначе
127   Если (InBufferIndex == 1)
129     Возвращает Buffer[Buffer_Alpha].Buffer
131 Возвращает nullptr
```

<a id="sym-450797"></a>

## FVideoDecoderOutputHAPElectra::GetBufferTextureByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 133 · function

```
void * FVideoDecoderOutputHAPElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 133–146

```
135 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
136   Если (InBufferIndex == 0)
138     Возвращает Buffer[Buffer_Color].GPUBuffer.Resource.GetReference()
140   Если (InBufferIndex == 1)
142     Возвращает Buffer[Buffer_Alpha].GPUBuffer.Resource.GetReference()
145 Возвращает nullptr
```

<a id="sym-450798"></a>

## FVideoDecoderOutputHAPElectra::GetBufferTextureSyncByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 147 · function

```
bool FVideoDecoderOutputHAPElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 147–162

```
149 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
150   Если (InBufferIndex == 0)
152     Записывает в SyncObject значение { Buffer[Buffer_Color].GPUBuffer.Fence.GetReference(), Buffer[Buffer_Color].GPUBuffer.FenceValue, nullptr }
153     Возвращает true
155   Если (InBufferIndex == 1)
157     Записывает в SyncObject значение { Buffer[Buffer_Alpha].GPUBuffer.Fence.GetReference(), Buffer[Buffer_Alpha].GPUBuffer.FenceValue, nullptr }
158     Возвращает true
161 Возвращает false
```

<a id="sym-450799"></a>

## FVideoDecoderOutputHAPElectra::GetBufferFormatByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 164 · function

```
EPixelFormat FVideoDecoderOutputHAPElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 164–175

```
166 Если (InBufferIndex == 0)
168   Возвращает Buffer[Buffer_Color].BufferFormat
170 Иначе
170   Если (InBufferIndex == 1)
172     Возвращает Buffer[Buffer_Alpha].BufferFormat
174 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-450800"></a>

## FVideoDecoderOutputHAPElectra::GetBufferEncodingByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 176 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputHAPElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 176–187

```
178 Если (InBufferIndex == 0)
180   Возвращает Buffer[Buffer_Color].BufferEncoding
182 Иначе
182   Если (InBufferIndex == 1)
184     Возвращает Buffer[Buffer_Alpha].BufferEncoding
186 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-450801"></a>

## FVideoDecoderOutputHAPElectra::GetBufferPitchByIndex

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 188 · function

```
int32 FVideoDecoderOutputHAPElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 188–199

```
190 Если (InBufferIndex == 0)
192   Возвращает Buffer[Buffer_Color].Pitch
194 Иначе
194   Если (InBufferIndex == 1)
196     Возвращает Buffer[Buffer_Alpha].Pitch
198 Возвращает 0
```

<a id="sym-450802"></a>

## FVideoDecoderHAPElectra::GetConfigurationOptions

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 243 · function

```
void FVideoDecoderHAPElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 243–247

```
245 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
246 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-450803"></a>

## FVideoDecoderHAPElectra::FVideoDecoderHAPElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 249 · prototype

```
FVideoDecoderHAPElectra::FVideoDecoderHAPElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450833)

<a id="sym-450804"></a>

## FVideoDecoderHAPElectra::~FVideoDecoderHAPElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 250 · prototype

```
FVideoDecoderHAPElectra::~FVideoDecoderHAPElectra()
```

[Разбор связанной реализации](symbols-0451.md#sym-450834)

<a id="sym-450805"></a>

## FVideoDecoderHAPElectra::GetType

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 252 · function

```
IElectraDecoder::EType FVideoDecoderHAPElectra::GetType() const
```

AST · строки 252–255

```
254 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-450806"></a>

## FVideoDecoderHAPElectra::GetFeatures

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 257 · prototype

```
void FVideoDecoderHAPElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450835)

<a id="sym-450807"></a>

## FVideoDecoderHAPElectra::GetError

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 259 · prototype

```
FError FVideoDecoderHAPElectra::GetError() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450836)

<a id="sym-450808"></a>

## FVideoDecoderHAPElectra::Close

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 261 · prototype

```
void FVideoDecoderHAPElectra::Close()
```

[Разбор связанной реализации](symbols-0451.md#sym-450838)

<a id="sym-450809"></a>

## FVideoDecoderHAPElectra::IsCompatibleWith

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 262 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderHAPElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450839)

<a id="sym-450810"></a>

## FVideoDecoderHAPElectra::ResetToCleanStart

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 263 · prototype

```
bool FVideoDecoderHAPElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0451.md#sym-450840)

<a id="sym-450811"></a>

## FVideoDecoderHAPElectra::DecodeAccessUnit

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 265 · prototype

```
EDecoderError FVideoDecoderHAPElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0451.md#sym-450843)

<a id="sym-450812"></a>

## FVideoDecoderHAPElectra::SendEndOfData

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 266 · prototype

```
EDecoderError FVideoDecoderHAPElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0451.md#sym-450844)

<a id="sym-450813"></a>

## FVideoDecoderHAPElectra::Flush

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 267 · prototype

```
EDecoderError FVideoDecoderHAPElectra::Flush()
```

[Разбор связанной реализации](symbols-0451.md#sym-450845)

<a id="sym-450814"></a>

## FVideoDecoderHAPElectra::HaveOutput

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 268 · prototype

```
EOutputStatus FVideoDecoderHAPElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0451.md#sym-450846)

<a id="sym-450815"></a>

## FVideoDecoderHAPElectra::GetOutput

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 269 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderHAPElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0451.md#sym-450847)

<a id="sym-450816"></a>

## FVideoDecoderHAPElectra::CreateBitstreamProcessor

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 271 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderHAPElectra::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–272

```
272 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-450817"></a>

## FVideoDecoderHAPElectra::Suspend

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 274 · function

```
void FVideoDecoderHAPElectra::Suspend()
```

AST · строки 274–275

```
275 Пустое тело функции.
```

<a id="sym-450818"></a>

## FVideoDecoderHAPElectra::Resume

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 276 · function

```
void FVideoDecoderHAPElectra::Resume()
```

AST · строки 276–277

```
277 Пустое тело функции.
```

<a id="sym-450819"></a>

## FVideoDecoderHAPElectra::HapDecodeCallback

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 280 · function

```
void FVideoDecoderHAPElectra::HapDecodeCallback(HapDecodeWorkFunction InFunction,void * InParameter,unsigned int InCount,void * InInfo)
```

AST · строки 280–286

```
282 Цикл — for(unsigned int i=0; i<InCount; ++i)
284   Вызывает InFunction(InParameter, i)
```

<a id="sym-450820"></a>

## FVideoDecoderHAPElectra::PostError

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 288 · prototype

```
bool FVideoDecoderHAPElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0451.md#sym-450837)

<a id="sym-450821"></a>

## FHAPVideoDecoderElectraFactory::~FHAPVideoDecoderElectraFactory

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 325 · function

```
FHAPVideoDecoderElectraFactory::~FHAPVideoDecoderElectraFactory()
```

AST · строки 325–326

```
326 Пустое тело функции.
```

<a id="sym-450822"></a>

## FHAPVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 328 · function

```
void FHAPVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 328–331

```
330 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-450823"></a>

## FHAPVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 333 · function

```
void FHAPVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderHAPElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает FVideoDecoderHAPElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-450824"></a>

## FHAPVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 338 · function

```
int32 FHAPVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 338–399

```
340 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
342   Возвращает 0
344 Объявляет — bool bIsSupported = true;
345 Объявляет — FString Name;
347 Выбор ветви — switch(InCodecFormat.FourCC)
349   Ветка ElectraDecodersUtil::Make4CC('H','a','p','1')
351     Записывает в Name значение TEXT("Hap")
352     Выходит из ближайшего цикла или switch — break;
354   Ветка ElectraDecodersUtil::Make4CC('H','a','p','5')
356     Записывает в Name значение TEXT("Hap Alpha")
357     Выходит из ближайшего цикла или switch — break;
359   Ветка ElectraDecodersUtil::Make4CC('H','a','p','Y')
361     Записывает в Name значение TEXT("Hap Q")
362     Выходит из ближайшего цикла или switch — break;
364   Ветка ElectraDecodersUtil::Make4CC('H','a','p','M')
366     Записывает в Name значение TEXT("Hap Q Alpha")
367     Выходит из ближайшего цикла или switch — break;
369   Ветка ElectraDecodersUtil::Make4CC('H','a','p','7')
371     Записывает в Name значение TEXT("Hap R")
372     Выходит из ближайшего цикла или switch — break;
374   Ветка ElectraDecodersUtil::Make4CC('H','a','p','H')
376     Записывает в Name значение TEXT("Hap HDR")
377     Выходит из ближайшего цикла или switch — break;
379   Ветка default
381     Записывает в bIsSupported значение false
382     Выходит из ближайшего цикла или switch — break;
385 Если (bIsSupported)
387   Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
389     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(Name))
391   Иначе
393     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
395   Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
396   Возвращает 1
398 Возвращает 0
```

<a id="sym-450825"></a>

## FHAPVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 401 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FHAPVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 401–404

```
403 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderHAPElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-450826"></a>

## FHAPVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 407 · function

```
const IProviderInformation & FHAPVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 407–408

```
408 Возвращает *this
```

<a id="sym-450827"></a>

## FHAPVideoDecoderElectraFactory::GetName

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 409 · function

```
FString FHAPVideoDecoderElectraFactory::GetName() const
```

AST · строки 409–410

```
410 Возвращает FString(TEXT("HAPlib"))
```

<a id="sym-450828"></a>

## FHAPVideoDecoderElectraFactory::GetVersion

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 411 · function

```
FString FHAPVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 411–412

```
412 Возвращает (FString())
```

<a id="sym-450829"></a>

## FHAPVideoDecoderElectraFactory::GetImplementation

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 413 · function

```
FString FHAPVideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 413–414

```
414 Возвращает (FString())
```

<a id="sym-450830"></a>

## FHAPVideoDecoderElectraFactory::GetVendor

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 415 · function

```
FString FHAPVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 415–416

```
416 Возвращает (FString())
```

<a id="sym-450831"></a>

## FElectraMediaHAPDecoder::Startup

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 426 · function

```
void FElectraMediaHAPDecoder::Startup()
```

AST · строки 426–436

```
429 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
432 Вызывает check(!FHAPVideoDecoderElectraFactory::Self.IsValid())
433 Записывает в FHAPVideoDecoderElectraFactory::Self значение MakeShared<FHAPVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
435 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FHAPVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-450832"></a>

## FElectraMediaHAPDecoder::Shutdown

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 438 · function

```
void FElectraMediaHAPDecoder::Shutdown()
```

AST · строки 438–442

```
440 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FHAPVideoDecoderElectraFactory::Self.Get())
441 Вызывает FHAPVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-450833"></a>

## FVideoDecoderHAPElectra::FVideoDecoderHAPElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 448 · function

```
FVideoDecoderHAPElectra::FVideoDecoderHAPElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 448–493

```
449 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
452 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
453 Записывает в DisplayWidth значение (int32) vid.Width
454 Записывает в DisplayHeight значение (int32) vid.Height
456 Записывает в DecodedWidth значение Align(DisplayWidth, 4)
457 Записывает в DecodedHeight значение Align(DisplayHeight, 4)
458 Записывает в AspectW значение (int32) vid.AspectRatioW
459 Записывает в AspectH значение (int32) vid.AspectRatioH
461 Выбор ветви — switch(InitialCodecFormat.FourCC)
463   Ветка ElectraDecodersUtil::Make4CC('H','a','p','1')
464   Ветка ElectraDecodersUtil::Make4CC('H','a','p','A')
466     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocSize значение DecodedWidth * DecodedHeight / 2
467     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocSize значение DecodedWidth * DecodedHeight / 2
468     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocBlockSize значение 8
469     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocBlockSize значение 8
470     Выходит из ближайшего цикла или switch — break;
472   Ветка ElectraDecodersUtil::Make4CC('H','a','p','Y')
473   Ветка ElectraDecodersUtil::Make4CC('H','a','p','5')
475     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocSize значение DecodedWidth * DecodedHeight
476     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocSize значение DecodedWidth * DecodedHeight
477     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocBlockSize значение 16
478     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocBlockSize значение 16
479     Выходит из ближайшего цикла или switch — break;
481   Ветка default
483     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocSize значение DecodedWidth * DecodedHeight * 4
484     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocSize значение DecodedWidth * DecodedHeight * 4
485     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Color].AllocBlockSize значение 0
486     Записывает в InstanceBufferData[FVideoDecoderOutputHAPElectra::Buffer_Alpha].AllocBlockSize значение 0
487     Выходит из ближайшего цикла или switch — break;
491 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
492 Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-450834"></a>

## FVideoDecoderHAPElectra::~FVideoDecoderHAPElectra

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 495 · function

```
FVideoDecoderHAPElectra::~FVideoDecoderHAPElectra()
```

AST · строки 495–501

```
498 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
500 Вызывает Close()
```

<a id="sym-450835"></a>

## FVideoDecoderHAPElectra::GetFeatures

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 503 · function

```
void FVideoDecoderHAPElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-450836"></a>

## FVideoDecoderHAPElectra::GetError

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 508 · function

```
IElectraDecoder::FError FVideoDecoderHAPElectra::GetError() const
```

AST · строки 508–511

```
510 Возвращает LastError
```

<a id="sym-450837"></a>

## FVideoDecoderHAPElectra::PostError

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 513 · function

```
bool FVideoDecoderHAPElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 513–519

```
515 Записывает в LastError.Code значение Code
516 Записывает в LastError.SdkCode значение ApiReturnValue
517 Записывает в LastError.Message значение MoveTemp(Message)
518 Возвращает false
```

<a id="sym-450838"></a>

## FVideoDecoderHAPElectra::Close

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 521 · function

```
void FVideoDecoderHAPElectra::Close()
```

AST · строки 521–526

```
523 Вызывает ResetToCleanStart()
525 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-450839"></a>

## FVideoDecoderHAPElectra::IsCompatibleWith

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 528 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderHAPElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 528–531

```
530 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-450840"></a>

## FVideoDecoderHAPElectra::ResetToCleanStart

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 533 · function

```
bool FVideoDecoderHAPElectra::ResetToCleanStart()
```

AST · строки 533–538

```
535 Записывает в bFlushPending значение false
536 Вызывает CurrentOutput.Reset()
537 Возвращает true
```

<a id="sym-450841"></a>

## ConvertHapTextureFormat

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 540 · function

```
bool ConvertHapTextureFormat(HapTextureFormat HapFmt,EPixelFormat & Format,EElectraTextureSamplePixelEncoding & Encoding)
```

AST · строки 540–579

```
542 Выбор ветви — switch (HapFmt)
544   Ветка HapTextureFormat_RGB_DXT1
546     Записывает в Format значение EPixelFormat::PF_DXT1
547     Записывает в Encoding значение EElectraTextureSamplePixelEncoding::Native
548     Выходит из ближайшего цикла или switch — break;
550   Ветка HapTextureFormat_RGBA_DXT5
552     Записывает в Format значение EPixelFormat::PF_DXT5
553     Записывает в Encoding значение EElectraTextureSamplePixelEncoding::Native
554     Выходит из ближайшего цикла или switch — break;
556   Ветка HapTextureFormat_YCoCg_DXT5
558     Записывает в Format значение EPixelFormat::PF_DXT5
559     Записывает в Encoding значение EElectraTextureSamplePixelEncoding::YCoCg
560     Выходит из ближайшего цикла или switch — break;
562   Ветка HapTextureFormat_A_RGTC1
564     Записывает в Format значение EPixelFormat::PF_BC4
565     Записывает в Encoding значение EElectraTextureSamplePixelEncoding::Native
566     Выходит из ближайшего цикла или switch — break;
568   Ветка HapTextureFormat_RGBA_BPTC_UNORM
569   Ветка HapTextureFormat_RGB_BPTC_UNSIGNED_FLOAT
570   Ветка HapTextureFormat_RGB_BPTC_SIGNED_FLOAT
571   Ветка default
573     Записывает в Format значение EPixelFormat::PF_Unknown
574     Записывает в Encoding значение EElectraTextureSamplePixelEncoding::Native
575     Выходит из ближайшего цикла или switch — break;
578 Возвращает Format != EPixelFormat::PF_Unknown
```

<a id="sym-450842"></a>

## GetImageBufferPitch

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 581 · function

```
uint32 GetImageBufferPitch(HapTextureFormat HapFmt,uint32 Width)
```

AST · строки 581–601

```
583 Объявляет — uint32 Pitch = 0;
584 Выбор ветви — switch (HapFmt)
586   Ветка HapTextureFormat_RGB_DXT1
587   Ветка HapTextureFormat_A_RGTC1
588     Записывает в Pitch значение ((Width + 3) / 4) * 8
589     Выходит из ближайшего цикла или switch — break;
590   Ветка HapTextureFormat_RGBA_DXT5
591   Ветка HapTextureFormat_YCoCg_DXT5
592     Записывает в Pitch значение ((Width + 3) / 4) * 16
593     Выходит из ближайшего цикла или switch — break;
594   Ветка HapTextureFormat_RGBA_BPTC_UNORM
595   Ветка HapTextureFormat_RGB_BPTC_UNSIGNED_FLOAT
596   Ветка HapTextureFormat_RGB_BPTC_SIGNED_FLOAT
597   Ветка default
598     Выходит из ближайшего цикла или switch — break;
600 Возвращает Pitch
```

<a id="sym-450843"></a>

## FVideoDecoderHAPElectra::DecodeAccessUnit

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 603 · function

```
IElectraDecoder::EDecoderError FVideoDecoderHAPElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 603–789

```
606 Если (LastError.IsSet())
608   Возвращает IElectraDecoder::EDecoderError::Error
612 Если (bFlushPending)
614   Возвращает IElectraDecoder::EDecoderError::EndOfData
619 Если (CurrentOutput.IsValid())
621   Возвращает IElectraDecoder::EDecoderError::NoBuffer
624 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
626   Цикл — for (uint32 BufIdx = 0; BufIdx < FVideoDecoderOutputHAPElectra::Buffer_Max; ++BufIdx)
628     Если (InstanceBufferData[BufIdx].D3D12ResourcePool.IsValid() && !InstanceBufferData[BufIdx].D3D12ResourcePool->BufferAvailable())
630       Возвращает IElectraDecoder::EDecoderError::NoBuffer
636 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
638   Объявляет — unsigned int TextureCount = 0;
639   Объявляет — HapResult Result = static_cast<HapResult>(HapGetFrameTextureCount(InInputAccessUnit.Data, static_cast<unsigned long>(InInputAccessUnit.DataSize), &TextureCount));
640   Если (Result != HapResult_No_Error)
642     Вызывает PostError(Result, TEXT("HapGetFrameTextureCount() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
643     Возвращает IElectraDecoder::EDecoderError::Error
646   Объявляет — void* PlatformDevice = nullptr;
647   Объявляет — int32 PlatformDeviceVersion = 0;
648   Объявляет — bool bUseGPUBuffers = false;
649   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
650     Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
651     Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
654   Объявляет — TSharedPtr<FVideoDecoderOutputHAPElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputHAPElectra>();
655   Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
656   Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
658   Записывает в NewOutput->Width значение DecodedWidth
659   Записывает в NewOutput->Height значение DecodedHeight
660   Записывает в NewOutput->Crop.Right значение DecodedWidth - DisplayWidth
661   Записывает в NewOutput->Crop.Bottom значение DecodedHeight - DisplayHeight
662   Если (AspectW && AspectH)
664     Записывает в NewOutput->AspectW значение AspectW
665     Записывает в NewOutput->AspectH значение AspectH
668   Записывает в NewOutput->NumBits значение 8
669   Записывает в NewOutput->PixelFormat значение 0
671   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("hap")))
672   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
675   Объявляет — uint32 NumBuffers = FMath::Min(TextureCount, (uint32)FVideoDecoderOutputHAPElectra::Buffer_Max);
676   Цикл — for (uint32 BufIdx = 0; BufIdx < NumBuffers; ++BufIdx)
678     Объявляет — auto& BufferInfo = NewOutput->Buffer[BufIdx];
680     Объявляет — uint8* BufferAddr = nullptr;
681     Объявляет — uint32 BufferPitch = 0;
682     Объявляет — uint32 ResourcePitch = 0;
683     Объявляет — uint32 BlockSizeX = InstanceBufferData[BufIdx].AllocBlockSize ? 4 : 1;
684     Объявляет — uint32 BlockSizeY = InstanceBufferData[BufIdx].AllocBlockSize ? 4 : 1;
685     Объявляет — uint32 BlockBytes = InstanceBufferData[BufIdx].AllocBlockSize ? InstanceBufferData[BufIdx].AllocBlockSize : 4;
687     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
688       Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> TempBuffer;
689       Если (bUseGPUBuffers)
691         Объявляет — TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice));
692         Объявляет — HRESULT HResult;
693         Объявляет — FString HResultMsg;
696         Если (!InstanceBufferData[BufIdx].D3D12ResourcePool.IsValid())
699           Записывает в InstanceBufferData[BufIdx].D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, DecodedWidth / BlockSizeX, DecodedHeight / BlockSizeY, BlockBytes)
702         Если (InstanceBufferData[BufIdx].D3D12ResourcePool->AllocateOutputDataAsBuffer(HResult, HResultMsg, BufferInfo.GPUBuffer, ResourcePitch))
705           Записывает в TempBuffer значение MakeShared<TArray<uint8>, ESPMode::ThreadSafe>()
706           Если (!TempBuffer.IsValid())
708             Вызывает PostError(Result, TEXT("Could not allocate HAP decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
709             Возвращает IElectraDecoder::EDecoderError::Error
711           Вызывает TempBuffer->AddUninitialized(InstanceBufferData[BufIdx].AllocSize)
712           Записывает в BufferAddr значение TempBuffer->GetData()
713           Если (BufferAddr == nullptr)
715             Вызывает PostError(Result, TEXT("Could not allocate HAP decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
716             Возвращает IElectraDecoder::EDecoderError::Error
718           Записывает в BufferPitch значение (DecodedWidth / BlockSizeX) * BlockBytes
720         Иначе
722           Вызывает PostError(Result, FString::Printf(TEXT("Could not allocate D3D12 buffer (%s)"), *HResultMsg), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
723           Возвращает IElectraDecoder::EDecoderError::Error
726       Фрагмент с неоднозначным синтаксисом — else
729     Записывает в BufferInfo.Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
730     Вызывает BufferInfo.Buffer->AddUninitialized(InstanceBufferData[BufIdx].AllocSize)
731     Записывает в BufferAddr значение BufferInfo.Buffer->GetData()
732     Если (BufferAddr == nullptr)
734       Вызывает PostError(Result, TEXT("Could not allocate HAP decoder output buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
735       Возвращает IElectraDecoder::EDecoderError::Error
739     Объявляет — unsigned long BufferBytesUsed = 0;
740     Объявляет — unsigned int BufferTextureFormat = 0;
742     Записывает в Result значение static_cast<HapResult>(HapDecode(InInputAccessUnit.Data, static_cast<unsigned long>(InInputAccessUnit.DataSize), 0, HapDecodeCallback, nullptr, BufferAddr, InstanceBufferData[BufIdx].AllocSize, &BufferBytesUsed, &BufferTextureFormat))
745     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
746       Если (bUseGPUBuffers)
748         Если (Result == HapResult_No_Error)
750           Объявляет — uint8* DX12BufferAddr;
751           Объявляет — HRESULT Res = BufferInfo.GPUBuffer.Resource->Map(0, nullptr, (void**)&DX12BufferAddr);
752           Вызывает check(SUCCEEDED(Res))
754           Вызывает FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust(DX12BufferAddr, ResourcePitch, BufferAddr, BufferPitch, DecodedHeight / BlockSizeY)
756           Вызывает BufferInfo.GPUBuffer.Resource->Unmap(0, nullptr)
758           Вызывает BufferInfo.GPUBuffer.Fence->Signal(BufferInfo.GPUBuffer.FenceValue)
760           Записывает в BufferInfo.Pitch значение ResourcePitch
762         Вызывает TempBuffer.Reset()
764       Фрагмент с неоднозначным синтаксисом — else
767     Если (Result == HapResult_No_Error)
769       Вызывает BufferInfo.Buffer->SetNumUnsafeInternal((int32)BufferBytesUsed)
770       Записывает в BufferInfo.Pitch значение GetImageBufferPitch(static_cast<HapTextureFormat>(BufferTextureFormat), NewOutput->Width)
774     Если (Result != HapResult_No_Error)
776       Вызывает PostError(Result, TEXT("HapDecode() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
777       Возвращает IElectraDecoder::EDecoderError::Error
780     Вызывает ConvertHapTextureFormat(static_cast<HapTextureFormat>(BufferTextureFormat), BufferInfo.BufferFormat, BufferInfo.BufferEncoding)
782     Записывает в NewOutput->NumBuffers значение (int32)TextureCount
783     Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
786   Записывает в CurrentOutput значение MoveTemp(NewOutput)
788 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450844"></a>

## FVideoDecoderHAPElectra::SendEndOfData

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 791 · function

```
IElectraDecoder::EDecoderError FVideoDecoderHAPElectra::SendEndOfData()
```

AST · строки 791–805

```
794 Если (LastError.IsSet())
796   Возвращает IElectraDecoder::EDecoderError::Error
799 Если (bFlushPending)
801   Возвращает IElectraDecoder::EDecoderError::EndOfData
803 Записывает в bFlushPending значение true
804 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450845"></a>

## FVideoDecoderHAPElectra::Flush

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 807 · function

```
IElectraDecoder::EDecoderError FVideoDecoderHAPElectra::Flush()
```

AST · строки 807–816

```
810 Если (LastError.IsSet())
812   Возвращает IElectraDecoder::EDecoderError::Error
814 Вызывает ResetToCleanStart()
815 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-450846"></a>

## FVideoDecoderHAPElectra::HaveOutput

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 818 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderHAPElectra::HaveOutput()
```

AST · строки 818–837

```
821 Если (LastError.IsSet())
823   Возвращает IElectraDecoder::EOutputStatus::Error
826 Если (CurrentOutput.IsValid())
828   Возвращает IElectraDecoder::EOutputStatus::Available
831 Если (bFlushPending)
833   Записывает в bFlushPending значение false
834   Возвращает IElectraDecoder::EOutputStatus::EndOfData
836 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-450847"></a>

## FVideoDecoderHAPElectra::GetOutput

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.cpp, строка 839 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderHAPElectra::GetOutput()
```

AST · строки 839–844

```
841 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
842 Вызывает CurrentOutput.Reset()
843 Возвращает Out
```

<a id="sym-450848"></a>

## FElectraMediaHAPDecoder::Startup

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.h, строка 9 · prototype

```
void FElectraMediaHAPDecoder::Startup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450831)

<a id="sym-450849"></a>

## FElectraMediaHAPDecoder::Shutdown

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoder/ElectraMediaHAPDecoder.h, строка 10 · prototype

```
void FElectraMediaHAPDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450832)

<a id="sym-450850"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogHAPElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450851"></a>

## FHAPElectraDecoderModule::StartupModule

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.cpp, строка 14 · function

```
void FHAPElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaHAPDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaHAPDecoder::Startup()
```

<a id="sym-450852"></a>

## FHAPElectraDecoderModule::ShutdownModule

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.cpp, строка 19 · function

```
void FHAPElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaHAPDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaHAPDecoder::Shutdown()
```

<a id="sym-450853"></a>

## FHAPElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.cpp, строка 24 · function

```
bool FHAPElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-450854"></a>

## IMPLEMENT_MODULE

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FHAPElectraDecoderModule,HAPDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450855"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/HAPDecoderElectra/Source/HAPDecoderElectra/Private/HAPDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHAPElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450856"></a>

## MyHapDecodeCallback

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 17 · function

```
void MyHapDecodeCallback(HapDecodeWorkFunction InFunction,void * InParameter,unsigned int InCount,void * InInfo)
```

AST · строки 17–24

```
19 Объявляет — unsigned int i;
20 Цикл — for (i = 0; i < InCount; i++)
22   Вызывает InFunction(InParameter, i)
```

<a id="sym-450857"></a>

## WmfMediaHAPDecoder::IsSupported

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 31 · function

```
bool WmfMediaHAPDecoder::IsSupported(const GUID & InGuid)
```

AST · строки 31–37

```
33 Возвращает ((InGuid == DecoderGUID_HAP) || (InGuid == DecoderGUID_HAP_ALPHA) || (InGuid == DecoderGUID_HAP_Q) || (InGuid == DecoderGUID_HAP_Q_ALPHA))
```

<a id="sym-450858"></a>

## WmfMediaHAPDecoder::SetOutputFormat

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 40 · function

```
bool WmfMediaHAPDecoder::SetOutputFormat(const GUID & InGuid,GUID & OutVideoFormat)
```

AST · строки 40–57

```
43 Если ((InGuid == DecoderGUID_HAP) || (InGuid == DecoderGUID_HAP_Q))
45   Записывает в OutVideoFormat значение MFVideoFormat_NV12
46   Возвращает true
48 Иначе
48   Если ((InGuid == DecoderGUID_HAP_ALPHA) || (InGuid == DecoderGUID_HAP_Q_ALPHA))
50     Записывает в OutVideoFormat значение MFVideoFormat_ARGB32
51     Возвращает true
53   Иначе
55     Возвращает false
```

<a id="sym-450859"></a>

## WmfMediaHAPDecoder::WmfMediaHAPDecoder

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 59 · function

```
WmfMediaHAPDecoder::WmfMediaHAPDecoder()
```

AST · строки 59–63

```
60 Инициализирует — : WmfMediaDecoder(), InputSubType{ 0 }
62 Пустое тело функции.
```

<a id="sym-450860"></a>

## WmfMediaHAPDecoder::~WmfMediaHAPDecoder

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 66 · function

```
WmfMediaHAPDecoder::~WmfMediaHAPDecoder()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-450861"></a>

## WmfMediaHAPDecoder::QueryInterface

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 73 · function

```
HRESULT WmfMediaHAPDecoder::QueryInterface(REFIID riid,void ** ppv)
```

AST · строки 73–82

```
75 Объявляет — static const QITAB qit[] = { QITABENT(WmfMediaHAPDecoder, IMFTransform), { 0 } };
81 Возвращает QISearch(this, qit, riid, ppv)
```

<a id="sym-450862"></a>

## WmfMediaHAPDecoder::GetOutputAvailableType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 87 · function

```
HRESULT WmfMediaHAPDecoder::GetOutputAvailableType(DWORD dwOutputStreamID,DWORD dwTypeIndex,IMFMediaType ** ppType)
```

AST · строки 87–192

```
89 Если (ppType == NULL)
91   Возвращает E_INVALIDARG
94 Если (dwOutputStreamID != 0)
96   Возвращает MF_E_INVALIDSTREAMNUMBER
99 Если (dwTypeIndex != 0)
101   Возвращает MF_E_NO_MORE_TYPES
104 Объявляет — FScopeLock Lock(&CriticalSection);
106 Объявляет — HRESULT hr = S_OK;
108 Объявляет — TComPtr<IMFMediaType> TempOutputType;
110 Если (InputType == NULL)
112   Записывает в hr значение MF_E_TRANSFORM_TYPE_NOT_SET
115 Если (SUCCEEDED(hr))
117   Записывает в hr значение MFCreateMediaType(&TempOutputType)
120 Если (SUCCEEDED(hr))
122   Записывает в hr значение TempOutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
125 Если (SUCCEEDED(hr))
127   Вызывает check(bIsExternalBufferEnabled)
128   Записывает в hr значение TempOutputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_NV12)
129   Если (SUCCEEDED(hr))
131     Если (InputSubType == DecoderGUID_HAP)
133       Записывает в hr значение TempOutputType->SetGUID(UE_WMF_PrivateFormatGUID, MFVideoFormat_L8)
135     Иначе
135       Если (InputSubType == DecoderGUID_HAP_ALPHA)
137         Записывает в hr значение TempOutputType->SetGUID(UE_WMF_PrivateFormatGUID, MFVideoFormat_L16)
139       Иначе
139         Если (InputSubType == DecoderGUID_HAP_Q)
141           Записывает в hr значение TempOutputType->SetGUID(UE_WMF_PrivateFormatGUID, MFVideoFormat_RGB8)
143         Иначе
145           Записывает в hr значение TempOutputType->SetGUID(UE_WMF_PrivateFormatGUID, MFVideoFormat_D16)
150 Если (SUCCEEDED(hr))
152   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_FIXED_SIZE_SAMPLES, TRUE)
155 Если (SUCCEEDED(hr))
157   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)
160 Если (SUCCEEDED(hr))
162   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_SAMPLE_SIZE, OutputImageSize)
165 Если (SUCCEEDED(hr))
167   Записывает в hr значение MFSetAttributeSize(TempOutputType, MF_MT_FRAME_SIZE, ImageWidthInPixels, ImageHeightInPixels)
170 Если (SUCCEEDED(hr))
172   Записывает в hr значение MFSetAttributeRatio(TempOutputType, MF_MT_FRAME_RATE, FrameRate.Numerator, FrameRate.Denominator)
175 Если (SUCCEEDED(hr))
177   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive)
180 Если (SUCCEEDED(hr))
182   Записывает в hr значение MFSetAttributeRatio(TempOutputType, MF_MT_PIXEL_ASPECT_RATIO, 1, 1)
185 Если (SUCCEEDED(hr))
187   Записывает в *ppType значение TempOutputType
188   Вызывает (*ppType)->AddRef()
191 Возвращает hr
```

<a id="sym-450863"></a>

## WmfMediaHAPDecoder::GetAttributes

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 196 · function

```
HRESULT WmfMediaHAPDecoder::GetAttributes(IMFAttributes ** ppAttributes)
```

AST · строки 196–213

```
198 Объявляет — TComPtr<IMFAttributes> Attributes;
199 Объявляет — HRESULT hr = MFCreateAttributes(&Attributes, 1);
201 Если (SUCCEEDED(hr))
203   Объявляет — const GUID NoneEmptyDummyGUID = { 0x86c8d2ec, 0xa1e, 0x4637, {0xbe, 0x7a, 0x7f, 0xea, 0x0, 0xb2, 0xb3, 0xb1} };
204   Вызывает Attributes->SetUINT32(NoneEmptyDummyGUID, 0U)
205   Записывает в *ppAttributes значение Attributes
206   Вызывает (*ppAttributes)->AddRef()
207   Возвращает S_OK
209 Иначе
211   Возвращает E_NOTIMPL
```

<a id="sym-450864"></a>

## WmfMediaHAPDecoder::ProcessMessage

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 216 · function

```
HRESULT WmfMediaHAPDecoder::ProcessMessage(MFT_MESSAGE_TYPE eMessage,ULONG_PTR ulParam)
```

AST · строки 216–238

```
218 Объявляет — FScopeLock Lock(&CriticalSection);
220 Объявляет — HRESULT hr = S_OK;
222 Выбор ветви — switch (eMessage)
224   Ветка MFT_MESSAGE_COMMAND_FLUSH
225     Записывает в hr значение OnFlush()
226     Выходит из ближайшего цикла или switch — break;
228   Ветка MFT_MESSAGE_COMMAND_DRAIN
229   Ветка MFT_MESSAGE_NOTIFY_BEGIN_STREAMING
230     Записывает в hr значение OnDiscontinuity()
231     Выходит из ближайшего цикла или switch — break;
233   Ветка default
234     Выходит из ближайшего цикла или switch — break;
237 Возвращает hr
```

<a id="sym-450865"></a>

## WmfMediaHAPDecoder::ProcessOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 241 · function

```
HRESULT WmfMediaHAPDecoder::ProcessOutput(DWORD dwFlags,DWORD cOutputBufferCount,MFT_OUTPUT_DATA_BUFFER * pOutputSamples,DWORD * pdwStatus)
```

AST · строки 241–295

```
243 Если (dwFlags != 0)
245   Возвращает E_INVALIDARG
248 Если (pOutputSamples == NULL || pdwStatus == NULL)
250   Возвращает E_POINTER
253 Если (cOutputBufferCount != 1)
255   Возвращает E_INVALIDARG
258 Если (OutputQueue.IsEmpty())
260   Возвращает MF_E_TRANSFORM_NEED_MORE_INPUT
263 Объявляет — FScopeLock Lock(&CriticalSection);
265 Объявляет — HRESULT hr = S_OK;
267 Если (SUCCEEDED(hr))
269   Объявляет — TComPtr<IMFSample> Sample;
271   Вызывает MFCreateSample(&Sample)
273   Записывает в pOutputSamples[0].pSample значение Sample.Get()
274   Вызывает Sample->AddRef()
277   Если (!MediaBuffer.IsValid())
279     Вызывает MFCreateMemoryBuffer(OutputImageSize, &MediaBuffer)
280     Вызывает MediaBuffer->SetCurrentLength(OutputImageSize)
283   Вызывает Sample->AddBuffer(MediaBuffer)
286 Если (SUCCEEDED(hr))
288   Записывает в hr значение InternalProcessOutput(pOutputSamples[0].pSample)
291 Записывает в pOutputSamples[0].dwStatus значение 0
292 Записывает в *pdwStatus значение 0
294 Возвращает hr
```

<a id="sym-450866"></a>

## WmfMediaHAPDecoder::IsExternalBufferSupported

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 298 · function

```
bool WmfMediaHAPDecoder::IsExternalBufferSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–301

```
300 Возвращает true
```

<a id="sym-450867"></a>

## WmfMediaHAPDecoder::InternalProcessOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 304 · function

```
HRESULT WmfMediaHAPDecoder::InternalProcessOutput(IMFSample * InSample)
```

AST · строки 304–366

```
306 Если (OutputQueue.IsEmpty())
308   Возвращает MF_E_TRANSFORM_NEED_MORE_INPUT
311 Объявляет — DataBuffer OuputDataBuffer;
312 Вызывает OutputQueue.Dequeue(OuputDataBuffer)
314 Объявляет — LONGLONG TimeStamp = OuputDataBuffer.TimeStamp;
317 Вызывает check(bIsExternalBufferEnabled)
320 Объявляет — int32 BufferSize = ImageWidthInPixels * ImageHeightInPixels;
321 Объявляет — int32 AlphaBufferSize = 0;
324 Если (InputSubType == DecoderGUID_HAP_Q_ALPHA)
326   Записывает в AlphaBufferSize значение BufferSize / 2
330 Если (InputSubType == DecoderGUID_HAP)
332   Записывает в BufferSize значение BufferSize / 2
336 Объявляет — TArray<uint8>* pExternalBuffer = AllocateExternalBuffer(TimeStamp, BufferSize + AlphaBufferSize);
337 Если (pExternalBuffer == nullptr)
339   Возвращает 0
343 Вызывает pExternalBuffer->SetNum(BufferSize + AlphaBufferSize)
344 Вызывает FMemory::Memcpy(pExternalBuffer->GetData(), OuputDataBuffer.Color.GetData(), BufferSize)
346 Если (AlphaBufferSize > 0)
348   Вызывает FMemory::Memcpy(pExternalBuffer->GetData() + BufferSize, OuputDataBuffer.Alpha.GetData(), AlphaBufferSize)
351 Вызывает InputQueue.Enqueue(MoveTemp(OuputDataBuffer))
353 Объявляет — HRESULT hr = InSample->SetUINT32(MFSampleExtension_CleanPoint, TRUE);
355 Если (SUCCEEDED(hr))
357   Записывает в hr значение InSample->SetSampleTime(TimeStamp)
360 Если (SUCCEEDED(hr))
362   Записывает в hr значение InSample->SetSampleDuration(SampleDuration)
365 Возвращает hr
```

<a id="sym-450868"></a>

## WmfMediaHAPDecoder::OnCheckInputType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 369 · function

```
HRESULT WmfMediaHAPDecoder::OnCheckInputType(IMFMediaType * InMediaType)
```

AST · строки 369–430

```
371 Объявляет — HRESULT hr = S_OK;
373 Если (InputType)
375   Объявляет — DWORD dwFlags = 0;
376   Если (S_OK == InputType->IsEqual(InMediaType, &dwFlags))
378     Возвращает S_OK
380   Иначе
382     Возвращает MF_E_INVALIDTYPE
386 Объявляет — GUID MajorType = { 0 };
387 Объявляет — GUID SubType = { 0 };
388 Объявляет — UINT32 Width = 0;
389 Объявляет — UINT32 Height = 0;
390 Объявляет — MFRatio Fps = { 0 };
392 Записывает в hr значение InMediaType->GetMajorType(&MajorType)
394 Если (SUCCEEDED(hr))
396   Если (MajorType != MFMediaType_Video)
398     Записывает в hr значение MF_E_INVALIDTYPE
402 Если (SUCCEEDED(hr))
404   Записывает в hr значение InMediaType->GetGUID(MF_MT_SUBTYPE, &SubType)
407 Если (SUCCEEDED(hr))
409   Если (SubType != DecoderGUID_HAP && SubType != DecoderGUID_HAP_ALPHA && SubType != DecoderGUID_HAP_Q && SubType != DecoderGUID_HAP_Q_ALPHA)
414     Записывает в hr значение MF_E_INVALIDTYPE
419 Если (SUCCEEDED(hr))
421   Записывает в hr значение MFGetAttributeSize(InMediaType, MF_MT_FRAME_SIZE, &Width, &Height)
424 Если (SUCCEEDED(hr))
426   Записывает в hr значение MFGetAttributeRatio(InMediaType, MF_MT_FRAME_RATE, (UINT32*)&Fps.Numerator, (UINT32*)&Fps.Denominator)
429 Возвращает hr
```

<a id="sym-450869"></a>

## WmfMediaHAPDecoder::OnSetInputType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 433 · function

```
HRESULT WmfMediaHAPDecoder::OnSetInputType(IMFMediaType * InMediaType)
```

AST · строки 433–465

```
435 Объявляет — HRESULT hr = S_OK;
437 Записывает в hr значение MFGetAttributeSize(InMediaType, MF_MT_FRAME_SIZE, &ImageWidthInPixels, &ImageHeightInPixels)
439 Если (SUCCEEDED(hr))
441   Записывает в hr значение MFGetAttributeRatio(InMediaType, MF_MT_FRAME_RATE, (UINT32*)&FrameRate.Numerator, (UINT32*)&FrameRate.Denominator)
444 Если (SUCCEEDED(hr))
446   Записывает в hr значение MFFrameRateToAverageTimePerFrame( FrameRate.Numerator, FrameRate.Denominator, &SampleDuration )
453 Если (SUCCEEDED(hr))
455   Вызывает check(bIsExternalBufferEnabled)
456   Записывает в OutputImageSize значение InputImageSize = ImageWidthInPixels * ImageHeightInPixels * 4
458   Записывает в InputType значение InMediaType
459   Вызывает InputType->AddRef()
461   Вызывает InMediaType->GetGUID(MF_MT_SUBTYPE, &InputSubType)
464 Возвращает hr
```

<a id="sym-450870"></a>

## WmfMediaHAPDecoder::HasPendingOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 468 · function

```
bool WmfMediaHAPDecoder::HasPendingOutput() const
```

AST · строки 468–471

```
470 Возвращает !InputQueue.IsEmpty()
```

<a id="sym-450871"></a>

## WmfMediaHAPDecoder::InternalProcessInput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.cpp, строка 474 · function

```
HRESULT WmfMediaHAPDecoder::InternalProcessInput(LONGLONG InTimeStamp,BYTE * InData,DWORD InDataSize)
```

AST с фрагментами · строки 474–519

```
476 Вызывает check(InData)
478 Объявляет — unsigned OutputTextureCount = 0;
479 Объявляет — unsigned int Result = HapGetFrameTextureCount(InData, InDataSize, &OutputTextureCount);
481 Объявляет — int ChunkCount = 0;
482 Записывает в Result значение HapGetFrameTextureChunkCount(InData, InDataSize, 0, &ChunkCount)
484 Объявляет — unsigned int ColorOutputBufferTextureFormat = 0;
485 Объявляет — unsigned long ColorOutputBufferBytesUsed = 0;
487 Объявляет — unsigned int AlphaOutputBufferTextureFormat = 0;
488 Объявляет — unsigned long AlphaOutputBufferBytesUsed = 0;
490 Объявляет — DataBuffer InputDataBuffer;
492 Если (!InputQueue.IsEmpty())
494   Вызывает InputQueue.Dequeue(InputDataBuffer)
496 Иначе
498   Вызывает InputDataBuffer.Color.AddUninitialized(InputImageSize)
499   Если (InputSubType == DecoderGUID_HAP_Q_ALPHA)
501     Вызывает InputDataBuffer.Alpha.AddUninitialized(InputImageSize)
505 Записывает в Result значение HapDecode(InData, InDataSize, 0, MyHapDecodeCallback, nullptr, InputDataBuffer.Color.GetData(), InputImageSize, &ColorOutputBufferBytesUsed, &ColorOutputBufferTextureFormat)
507 Если (OutputTextureCount == 2 && InputSubType == DecoderGUID_HAP_Q_ALPHA)
509   Записывает в Result значение HapDecode(InData, InDataSize, 1, MyHapDecodeCallback, nullptr, InputDataBuffer.Alpha.GetData(), InputImageSize, &AlphaOutputBufferBytesUsed, &AlphaOutputBufferTextureFormat)
512 Если (Result == HapResult_No_Error)
514   Записывает в InputDataBuffer.TimeStamp значение InTimeStamp
515   Вызывает OutputQueue.Enqueue(MoveTemp(InputDataBuffer))
518 Возвращает S_OK
```

<a id="sym-450872"></a>

## WmfMediaHAPDecoder::WmfMediaHAPDecoder

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 14 · prototype

```
WmfMediaHAPDecoder::WmfMediaHAPDecoder()
```

[Разбор связанной реализации](symbols-0451.md#sym-450859)

<a id="sym-450873"></a>

## WmfMediaHAPDecoder::~WmfMediaHAPDecoder

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 15 · prototype

```
WmfMediaHAPDecoder::~WmfMediaHAPDecoder()
```

[Разбор связанной реализации](symbols-0451.md#sym-450860)

<a id="sym-450874"></a>

## WmfMediaHAPDecoder::QueryInterface

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 17 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaHAPDecoder::QueryInterface(REFIID iid,void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-450875"></a>

## WmfMediaHAPDecoder::GetOutputAvailableType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 18 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaHAPDecoder::GetOutputAvailableType(DWORD dwOutputStreamID,DWORD dwTypeIndex,IMFMediaType ** ppType)
```

Реализация для этой записи пока не установлена.

<a id="sym-450876"></a>

## WmfMediaHAPDecoder::ProcessMessage

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 19 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaHAPDecoder::ProcessMessage(MFT_MESSAGE_TYPE eMessage,ULONG_PTR ulParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-450877"></a>

## WmfMediaHAPDecoder::ProcessOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 20 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaHAPDecoder::ProcessOutput(DWORD dwFlags,DWORD cOutputBufferCount,MFT_OUTPUT_DATA_BUFFER * pOutputSamples,DWORD * pdwStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-450878"></a>

## WmfMediaHAPDecoder::GetAttributes

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 21 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaHAPDecoder::GetAttributes(IMFAttributes ** pAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-450879"></a>

## WmfMediaHAPDecoder::IsExternalBufferSupported

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 23 · prototype

```
bool WmfMediaHAPDecoder::IsExternalBufferSupported() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450866)

<a id="sym-450880"></a>

## WmfMediaHAPDecoder::IsSupported

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 25 · prototype

```
bool WmfMediaHAPDecoder::IsSupported(const GUID & InGuid)
```

[Разбор связанной реализации](symbols-0451.md#sym-450857)

<a id="sym-450881"></a>

## WmfMediaHAPDecoder::SetOutputFormat

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 26 · prototype

```
bool WmfMediaHAPDecoder::SetOutputFormat(const GUID & InGuid,GUID & OutVideoFormat)
```

[Разбор связанной реализации](symbols-0451.md#sym-450858)

<a id="sym-450882"></a>

## WmfMediaHAPDecoder::HasPendingOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 30 · prototype

```
bool WmfMediaHAPDecoder::HasPendingOutput() const
```

[Разбор связанной реализации](symbols-0451.md#sym-450870)

<a id="sym-450883"></a>

## WmfMediaHAPDecoder::InternalProcessOutput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 32 · prototype

```
HRESULT WmfMediaHAPDecoder::InternalProcessOutput(IMFSample * InSample)
```

[Разбор связанной реализации](symbols-0451.md#sym-450867)

<a id="sym-450884"></a>

## WmfMediaHAPDecoder::InternalProcessInput

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 33 · prototype

```
HRESULT WmfMediaHAPDecoder::InternalProcessInput(LONGLONG InTimeStamp,BYTE * InData,DWORD InDataSize)
```

[Разбор связанной реализации](symbols-0451.md#sym-450871)

<a id="sym-450885"></a>

## WmfMediaHAPDecoder::OnCheckInputType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 34 · prototype

```
HRESULT WmfMediaHAPDecoder::OnCheckInputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0451.md#sym-450868)

<a id="sym-450886"></a>

## WmfMediaHAPDecoder::OnSetInputType

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPDecoder/WmfMediaHAPDecoder.h, строка 35 · prototype

```
HRESULT WmfMediaHAPDecoder::OnSetInputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0451.md#sym-450869)

<a id="sym-450887"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogHAPMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450888"></a>

## FHAPMediaModule::FHAPMediaModule

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 18 · function

```
FHAPMediaModule::FHAPMediaModule()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-450889"></a>

## FHAPMediaModule::StartupModule

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 28 · function

```
void FHAPMediaModule::StartupModule()
```

AST · строки 28–52

```
30 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
33   Объявляет — HRESULT Result = MFStartup(MF_VERSION);
35   Если (FAILED(Result))
37     Вызывает UE_LOGF(LogHAPMedia, Log, "Failed to initialize Windows Media Foundation, Error %i", Result)
39     Завершает вызов без значения
42   Если (IWmfMediaModule* Module = IWmfMediaModule::Get())
44     Если (Module->IsInitialized())
46       Вызывает Module->GetCodecManager()->AddCodec(MakeUnique<WmfMediaCodecGenerator<WmfMediaHAPDecoder>>(true))
```

<a id="sym-450890"></a>

## FHAPMediaModule::ShutdownModule

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 54 · function

```
void FHAPMediaModule::ShutdownModule()
```

AST · строки 54–60

```
56 Ветка препроцессора — #if WMFMEDIA_SUPPORTED_PLATFORM
58   Вызывает MFShutdown()
```

<a id="sym-450891"></a>

## FHAPMediaModule::SupportsDynamicReloading

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 63 · function

```
bool FHAPMediaModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-450892"></a>

## IMPLEMENT_MODULE

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.cpp, строка 77 · prototype

```
IMPLEMENT_MODULE(FHAPMediaModule,HAPMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450893"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/HAPMedia/Source/HAPMedia/Private/HAPMediaModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHAPMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450894"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogEncoderAMF)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450895"></a>

## AVEncoder::FAmfCommon::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 23 · function

```
FAmfCommon & AVEncoder::FAmfCommon::Setup()
```

Границы Ctags · строки 23–32

```
25 Объявляет — FScopeLock Guard(&ProtectSingleton);
26 Если (!Singleton.bWasSetUp)
28   Записывает в Singleton.bWasSetUp значение true
29   Вызывает Singleton.SetupAmfFunctions()
31 Возвращает Singleton
```

<a id="sym-450896"></a>

## AVEncoder::FAmfCommon::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 35 · function

```
void AVEncoder::FAmfCommon::Shutdown()
```

AST · строки 35–57

```
37 Объявляет — FScopeLock Guard(&ProtectSingleton);
38 Если (Singleton.bWasSetUp)
40   Записывает в Singleton.bWasSetUp значение false
41   Записывает в Singleton.bIsAvailable значение false
43   Если (Singleton.AmfContext)
45     Вызывает Singleton.AmfContext->Terminate()
46     Записывает в Singleton.AmfContext значение nullptr
49   Записывает в Singleton.AmfFactory значение nullptr
51   Если (Singleton.DllHandle)
53     Вызывает FPlatformProcess::FreeDllHandle(Singleton.DllHandle)
54     Записывает в Singleton.DllHandle значение nullptr
```

<a id="sym-450897"></a>

## AVEncoder::FAmfCommon::CreateEncoder

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 59 · function

```
bool AVEncoder::FAmfCommon::CreateEncoder(amf::AMFComponentPtr & outEncoder)
```

AST · строки 59–68

```
61 Объявляет — AMF_RESULT res = AmfFactory->CreateComponent(AmfContext, AMFVideoEncoderVCE_AVC, &outEncoder);
62 Если (res != AMF_OK)
64   Вызывает UE_LOGF(LogEncoderAMF, Error, "AMF failed to create Encoder component with code: %d", res)
65   Возвращает false
67 Возвращает true
```

<a id="sym-450898"></a>

## AVEncoder::FAmfCommon::SetupAmfFunctions

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 70 · function

```
void AVEncoder::FAmfCommon::SetupAmfFunctions()
```

AST · строки 70–104

```
72 Вызывает check(!bIsAvailable)
74 Ветка препроцессора — #if PLATFORM_WINDOWS
76   Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
78     Завершает вызов без значения
82 Ветка препроцессора — #ifdef AMF_DLL_NAMEA
84   Ветка препроцессора — #if PLATFORM_LINUX && PLATFORM_DESKTOP
85     Записывает в DllHandle значение dlopen( AMF_DLL_NAMEA, RTLD_LAZY | RTLD_NOLOAD | RTLD_GLOBAL )
86     Ветка препроцессора — #else
87       Записывает в DllHandle значение FPlatformProcess::GetDllHandle(TEXT(AMF_DLL_NAMEA))
91 Если (DllHandle)
93   Объявляет — AMFInit_Fn AmfInitFn = (AMFInit_Fn)FPlatformProcess::GetDllExport(DllHandle, TEXT(AMF_INIT_FUNCTION_NAME));
95   Если (AmfInitFn == nullptr)
97     Завершает вызов без значения
100   Вызывает CHECK_AMF_RET(AmfInitFn(AMF_FULL_VERSION, &AmfFactory))
102   Записывает в bIsAvailable значение true
```

<a id="sym-450899"></a>

## AVEncoder::FAmfCommon::InitializeContext

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.cpp, строка 106 · function

```
bool AVEncoder::FAmfCommon::InitializeContext(ERHIInterfaceType RHIType,const FString & RHIName,void * NativeDevice,void * NativeInstance,void * NativePhysicalDevice)
```

AST · строки 106–150

```
108 Объявляет — AMF_RESULT Res = AMF_FAIL;
111 Записывает в Res значение AmfFactory->CreateContext(&AmfContext)
113 Если (RHIType == ERHIInterfaceType::D3D11)
115   Записывает в Res значение AmfContext->InitDX11(NativeDevice)
116   Вызывает UE_LOGF(LogEncoderAMF, Log, "Amf initialised with D3D11")
118 Иначе
118   Если (RHIType == ERHIInterfaceType::D3D12)
120     Записывает в Res значение AMFContext2Ptr(AmfContext)->InitDX12(NativeDevice)
121     Вызывает UE_LOGF(LogEncoderAMF, Log, "Amf initialised with D3D12")
123   Иначе
123     Если (RHIType == ERHIInterfaceType::Vulkan)
125       Объявляет — amf::AMFContext1Ptr pContext1(AmfContext);
127       Если (NativeDevice != NULL)
129         Записывает в AmfVulkanDevice значение {}
130         Записывает в AmfVulkanDevice.cbSizeof значение sizeof(AMFVulkanDevice)
131         Записывает в AmfVulkanDevice.hInstance значение (VkInstance)NativeInstance
132         Записывает в AmfVulkanDevice.hPhysicalDevice значение (VkPhysicalDevice)NativePhysicalDevice
133         Записывает в AmfVulkanDevice.hDevice значение (VkDevice)NativeDevice
135         Записывает в Res значение pContext1->InitVulkan(&AmfVulkanDevice)
137       Иначе
139         Записывает в Res значение pContext1->InitVulkan(NativeDevice)
141       Вызывает UE_LOGF(LogEncoderAMF, Log, "Amf initialised with Vulkan")
143     Иначе
145       Вызывает UE_LOGF(LogEncoderAMF, Fatal, "Currently %ls not supported by Amf as an RHI", *RHIName)
148 Записывает в bIsCtxInitialized значение (Res == AMF_OK)
149 Возвращает bIsCtxInitialized
```

<a id="sym-450900"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 28 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogEncoderAMF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-450901"></a>

## AVEncoder::FAmfCommon::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 55 · prototype

```
FAmfCommon & AVEncoder::FAmfCommon::Setup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450895)

Комментарий исходника

```
attempt to load Amf
```

<a id="sym-450902"></a>

## AVEncoder::FAmfCommon::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 58 · prototype

```
void AVEncoder::FAmfCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450896)

Комментарий исходника

```
shutdown - release loaded dll
```

<a id="sym-450903"></a>

## AVEncoder::FAmfCommon::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 60 · function

```
bool AVEncoder::FAmfCommon::GetIsAvailable() const
```

AST · строки 60–60

```
60 Возвращает bIsAvailable
```

<a id="sym-450904"></a>

## AVEncoder::FAmfCommon::GetIsCtxInitialized

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 62 · function

```
bool AVEncoder::FAmfCommon::GetIsCtxInitialized() const
```

AST · строки 62–62

```
62 Возвращает bIsCtxInitialized
```

<a id="sym-450905"></a>

## AVEncoder::FAmfCommon::CreateEncoder

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 64 · prototype

```
bool AVEncoder::FAmfCommon::CreateEncoder(amf::AMFComponentPtr & outEncoder)
```

[Разбор связанной реализации](symbols-0451.md#sym-450897)

<a id="sym-450906"></a>

## AVEncoder::FAmfCommon::GetContext

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 66 · function

```
AMFContextPtr AVEncoder::FAmfCommon::GetContext()
```

AST · строки 66–66

```
66 Возвращает AmfContext
```

<a id="sym-450907"></a>

## AVEncoder::FAmfCommon::InitializeContext

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 68 · prototype

```
bool AVEncoder::FAmfCommon::InitializeContext(ERHIInterfaceType RHIType,const FString & RHIName,void * NativeDevice,void * NativeInstance=nullptr,void * NativePhysicalDevice=nullptr)
```

[Разбор связанной реализации](symbols-0451.md#sym-450899)

<a id="sym-450908"></a>

## AVEncoder::FAmfCommon::DestroyContext

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 70 · function

```
void AVEncoder::FAmfCommon::DestroyContext()
```

AST · строки 70–78

```
72 Если (bIsCtxInitialized)
74   Вызывает AmfContext->Terminate()
75   Записывает в AmfContext значение nullptr
76   Записывает в bIsCtxInitialized значение false
```

<a id="sym-450909"></a>

## AVEncoder::FAmfCommon::FAmfCommon

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 81 · prototype

```
AVEncoder::FAmfCommon::FAmfCommon()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-450910"></a>

## AVEncoder::FAmfCommon::SetupAmfFunctions

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_Common.h, строка 83 · prototype

```
void AVEncoder::FAmfCommon::SetupAmfFunctions()
```

[Разбор связанной реализации](symbols-0451.md#sym-450898)

<a id="sym-450911"></a>

## __anon7701ff2a0111::ConvertRateControlModeAMF

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 28 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM __anon7701ff2a0111::ConvertRateControlModeAMF(AVEncoder::FVideoEncoder::RateControlMode mode)
```

AST · строки 28–37

```
30 Выбор ветви — switch (mode)
32   Ветка AVEncoder::FVideoEncoder::RateControlMode::CONSTQP
32     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CONSTANT_QP
33   Ветка AVEncoder::FVideoEncoder::RateControlMode::VBR
33     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_LATENCY_CONSTRAINED_VBR
34   Ветка default
35   Ветка AVEncoder::FVideoEncoder::RateControlMode::CBR
35     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CBR
```

<a id="sym-450912"></a>

## __anon7701ff2a0111::ConvertH264Profile

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 39 · function

```
AMF_VIDEO_ENCODER_PROFILE_ENUM __anon7701ff2a0111::ConvertH264Profile(AVEncoder::FVideoEncoder::H264Profile profile)
```

AST · строки 39–51

```
41 Выбор ветви — switch (profile)
43   Ветка AVEncoder::FVideoEncoder::H264Profile::CONSTRAINED_BASELINE
43     Возвращает AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_BASELINE
44   Ветка AVEncoder::FVideoEncoder::H264Profile::BASELINE
44     Возвращает AMF_VIDEO_ENCODER_PROFILE_BASELINE
45   Ветка AVEncoder::FVideoEncoder::H264Profile::MAIN
45     Возвращает AMF_VIDEO_ENCODER_PROFILE_MAIN
46   Ветка AVEncoder::FVideoEncoder::H264Profile::CONSTRAINED_HIGH
46     Возвращает AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_HIGH
47   Ветка AVEncoder::FVideoEncoder::H264Profile::HIGH
47     Возвращает AMF_VIDEO_ENCODER_PROFILE_HIGH
48   Ветка default
49   Ветка AVEncoder::FVideoEncoder::H264Profile::AUTO
49     Возвращает AMF_VIDEO_ENCODER_PROFILE_BASELINE
```

<a id="sym-450913"></a>

## AVEncoder::AMFCommandLineParseValue

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 65 · function

```
void AVEncoder::AMFCommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 65–72

```
67 Объявляет — T Value;
68 Если (FParse::Value(FCommandLine::Get(), Match, Value))
70   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-450914"></a>

## AVEncoder::AMFCommandLineParseOption

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 74 · function

```
void AVEncoder::AMFCommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 74–91

```
76 Объявляет — FString ValueMatch(Match);
77 Вызывает ValueMatch.Append(TEXT("="))
78 Объявляет — FString Value;
79 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
80   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
81     Вызывает CVar->Set(true, ECVF_SetByCommandline)
83   Иначе
83     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
84       Вызывает CVar->Set(false, ECVF_SetByCommandline)
87 Иначе
87   Если (FParse::Param(FCommandLine::Get(), Match))
89     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-450915"></a>

## AVEncoder::AMFParseCommandLineFlags

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 93 · function

```
void AVEncoder::AMFParseCommandLineFlags()
```

AST · строки 93–99

```
95 Вызывает AsyncTask(ENamedThreads::GameThread, []() { AMFCommandLineParseValue(TEXT("-AMFKeyframeInterval="), CVarAMFKeyframeInterval); })
```

<a id="sym-450916"></a>

## AVEncoder::AMFParseCommandLineFlags::__anon7701ff2a0202

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 96 · function

```
AVEncoder::AMFParseCommandLineFlags::__anon7701ff2a0202()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — []
97 Вызывает AMFCommandLineParseValue(TEXT("-AMFKeyframeInterval="), CVarAMFKeyframeInterval)
```

<a id="sym-450917"></a>

## AVEncoder::GetEncoderInfo

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 102 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderInfo(FAmfCommon & Amf,FVideoEncoderInfo & EncoderInfo)
```

[Разбор связанной реализации](symbols-0451.md#sym-450949)

<a id="sym-450918"></a>

## AVEncoder::FVideoEncoderAmf_H264::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 106 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderAmf_H264::GetIsAvailable(FVideoEncoderInputImpl & InInput,FVideoEncoderInfo & OutEncoderInfo)
```

AST с фрагментами · строки 106–119

```
109 Объявляет — FAmfCommon& Amf = FAmfCommon::Setup();
110 Объявляет — bool bIsAvailable = Amf.GetIsAvailable();
111 Если (bIsAvailable)
113   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutEncoderInfo.CodecType = ECodecType::H264;
115   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
118 Возвращает bIsAvailable
```

<a id="sym-450919"></a>

## AVEncoder::FVideoEncoderAmf_H264::Register

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 122 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::Register(FVideoEncoderFactory & InFactory)
```

AST с фрагментами · строки 122–140

```
125 Объявляет — FAmfCommon& Amf = FAmfCommon::Setup();
126 Если (Amf.GetIsAvailable() && IsRHIDeviceAMD())
128   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderInfo EncoderInfo;
130   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-450920"></a>

## AVEncoder::FVideoEncoderAmf_H264::Register::__anon7701ff2a0302

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 134 · function

```
AVEncoder::FVideoEncoderAmf_H264::Register::__anon7701ff2a0302()
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — []
135 Возвращает TUniquePtr<FVideoEncoder>(new FVideoEncoderAmf_H264())
```

<a id="sym-450921"></a>

## AVEncoder::FVideoEncoderAmf_H264::FVideoEncoderAmf_H264

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 143 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::FVideoEncoderAmf_H264()
```

AST · строки 143–147

```
144 Инициализирует — : Amf(FAmfCommon::Setup())
146 Вызывает AMFParseCommandLineFlags()
```

<a id="sym-450922"></a>

## AVEncoder::FVideoEncoderAmf_H264::~FVideoEncoderAmf_H264

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 151 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::~FVideoEncoderAmf_H264()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает Shutdown()
```

<a id="sym-450923"></a>

## AVEncoder::FVideoEncoderAmf_H264::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 155 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderAmf_H264::Setup(TSharedRef<FVideoEncoderInput> input,FLayerConfig const & config)
```

AST с фрагментами · строки 155–230

```
158 Если (!Amf.GetIsAvailable())
160   Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf not avaliable.")
161   Возвращает false
164 Объявляет — TSharedRef<FVideoEncoderInputImpl> Input(StaticCastSharedRef<FVideoEncoderInputImpl>(input));
166 Объявляет — ERHIInterfaceType RHIType = ERHIInterfaceType::Hidden;
169 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = input->GetFrameFormat();
171 Выбор ветви — switch (FrameFormat)
173   Ветка препроцессора — #if PLATFORM_WINDOWS
174     Ветка AVEncoder::EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
175       Записывает в EncoderDevice значение Input->GetD3D11EncoderDevice()
176       Записывает в RHIType значение ERHIInterfaceType::D3D11
177       Выходит из ближайшего цикла или switch — break;
178     Ветка AVEncoder::EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
179       Записывает в EncoderDevice значение Input->GetD3D12EncoderDevice()
180       Записывает в RHIType значение ERHIInterfaceType::D3D12
181       Выходит из ближайшего цикла или switch — break;
183   Ветка AVEncoder::EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
184     Записывает в EncoderDevice значение Input->GetVulkanEncoderDevice()
185     Записывает в RHIType значение ERHIInterfaceType::Vulkan
186     Выходит из ближайшего цикла или switch — break;
187   Ветка AVEncoder::EVideoFrameFormat::Undefined
188   Ветка default
189     Вызывает UE_LOGF(LogEncoderAMF, Error, "Frame format %ls is not currently supported by Amf Encoder on this platform.", *ToString(FrameFormat))
190     Возвращает false
192 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!EncoderDevice)
196 Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf needs an encoder device.")
197 Возвращает false
200 Если (!Amf.GetIsCtxInitialized())
202   Если (RHIType != ERHIInterfaceType::Vulkan)
204     Если (!Amf.InitializeContext(RHIGetInterfaceType(), GDynamicRHI->GetName(), EncoderDevice))
206       Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf component not initialised")
209   Иначе
211     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVulkanDataStruct* VulkanData = static_cast<FVulkanDataStruct*>(EncoderDevice);
213     Если (!Amf.InitializeContext(RHIGetInterfaceType(), GDynamicRHI->GetName(), VulkanData->VulkanDevice, VulkanData->VulkanInstance, VulkanData->VulkanPhysicalDevice))
215       Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf component not initialised")
217     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
221 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FLayerConfig MutableConfig = config;
223 Если (MutableConfig.MaxFramerate == 0)
225   Записывает в MutableConfig.MaxFramerate значение 60
228 Возвращает AddLayer(config)
229 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-450924"></a>

## AVEncoder::FVideoEncoderAmf_H264::CreateLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 233 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoder::FLayer * AVEncoder::FVideoEncoderAmf_H264::CreateLayer(uint32 layerIdx,FLayerConfig const & config)
```

AST · строки 233–244

```
236 Объявляет — auto const layer = new FAMFLayer(layerIdx, config, *this);
237 Если (!layer->Setup())
239   Операция — delete layer
240   Возвращает nullptr
243 Возвращает layer
```

<a id="sym-450925"></a>

## AVEncoder::FVideoEncoderAmf_H264::DestroyLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 247 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::DestroyLayer(FLayer * layer)
```

AST · строки 247–247

```
247 Операция — delete layer
```

<a id="sym-450926"></a>

## AVEncoder::FVideoEncoderAmf_H264::Encode

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 251 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::Encode(const TSharedPtr<FVideoEncoderInputFrame> frame,FEncodeOptions const & options)
```

AST с фрагментами · строки 251–266

```
254 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<FVideoEncoderInputFrameImpl> amfFrame = StaticCastSharedPtr<FVideoEncoderInputFrameImpl>(frame);
256 Перебор — for (auto& layer : Layers)
257   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { FAMFLayer* amfLayer = static_cast<FAMFLayer*>(layer)
260 Объявляет — AMF_RESULT Res = amfLayer->Encode(amfFrame, options);
261 Если (Res != AMF_OK)
263   Вызывает UE_LOGF(LogEncoderAMF, Error, "AMF failed to encode frame.")
```

<a id="sym-450927"></a>

## AVEncoder::FVideoEncoderAmf_H264::Flush

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 268 · function

```
void AVEncoder::FVideoEncoderAmf_H264::Flush()
```

AST с фрагментами · строки 268–277

```
270 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-450928"></a>

## AVEncoder::FVideoEncoderAmf_H264::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 279 · function

```
void AVEncoder::FVideoEncoderAmf_H264::Shutdown()
```

AST с фрагментами · строки 279–293

```
281 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
290 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Layers.Reset();
292 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-450929"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::FAMFLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 298 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::FAMFLayer(uint32 layerIdx,FLayerConfig const & config,FVideoEncoderAmf_H264 & encoder)
```

Границы Ctags · строки 298–304

```
303 Пустое тело функции.
```

<a id="sym-450930"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::~FAMFLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 308 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::~FAMFLayer()
```

Границы Ctags · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-450931"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 311 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Setup()
```

Границы Ctags · строки 311–314

```
313 Возвращает CreateSession() && CreateInitialConfig()
```

<a id="sym-450932"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSession

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 316 · function

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSession()
```

Границы Ctags · строки 316–324

```
318 Если (AmfEncoder == NULL)
320   Возвращает Amf.CreateEncoder(AmfEncoder) && AmfEncoder != NULL
323 Возвращает AmfEncoder != NULL
```

<a id="sym-450933"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateInitialConfig

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 326 · function

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateInitialConfig()
```

Границы Ctags с фрагментами · строки 326–374

```
328 Объявляет — AMF_RESULT Result = AMF_OK;
330 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_USAGE, AMF_VIDEO_ENCODER_USAGE_LOW_LATENCY)
332 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AMF_VIDEO_ENCODER_PROFILE_ENUM H264Profile = ConvertH264Profile(CurrentConfig.H264Profile);
334 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result = AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_PROFILE, H264Profile);
336 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_PROFILE_LEVEL, 51)
338 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AMFRate frameRate = { CurrentConfig.MaxFramerate, 1 };
340 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_FRAMERATE, frameRate)
341 Записывает в CurrentFrameRate значение CurrentConfig.MaxFramerate
343 Ветка препроцессора — #if PLATFORM_WINDOWS
344   Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD, ConvertRateControlModeAMF(CurrentConfig.RateControlMode))
345   Если (CurrentConfig.RateControlMode == RateControlMode::CBR)
347     Вызывает AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_FILLER_DATA_ENABLE, true)
349   Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_PEAK_BITRATE, CurrentConfig.MaxBitrate > -1 ? CurrentConfig.MaxBitrate : 10 * DEFAULT_BITRATE)
352 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_TARGET_BITRATE, CurrentConfig.TargetBitrate > -1 ? CurrentConfig.TargetBitrate : DEFAULT_BITRATE)
354 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_QUALITY_PRESET, AMF_VIDEO_ENCODER_QUALITY_PRESET_QUALITY)
355 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_B_PIC_PATTERN, 0)
357 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_MIN_QP, FMath::Clamp<amf_int64>(CurrentConfig.QPMin, 0, 51))
358 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_MAX_QP, CurrentConfig.QPMax > -1 ? FMath::Clamp<amf_int64>(CurrentConfig.QPMax, 0, 51) : 51)
360 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_QUERY_TIMEOUT, 16)
362 Объявляет — int32 IdrPeriod = CVarAMFKeyframeInterval.GetValueOnAnyThread();
363 Если (IdrPeriod > 0)
365   Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_IDR_PERIOD, IdrPeriod)
368 Записывает в Result значение AmfEncoder->Init(AMF_SURFACE_BGRA, CurrentConfig.Width, CurrentConfig.Height)
369 Записывает в CurrentWidth значение CurrentConfig.Width
370 Записывает в CurrentHeight значение CurrentConfig.Height
371 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Result == AMF_OK;
```

<a id="sym-450934"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::MaybeReconfigure

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 376 · function

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::MaybeReconfigure()
```

Границы Ctags с фрагментами · строки 376–461

```
378 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FScopeLock lock(&ConfigMutex);
380 Если (NeedsReconfigure)
381   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // Static properties - need ReInit PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CurrentConfig.Width != CurrentWidth || CurrentConfig.Height != CurrentHeight || CurrentConfig.MaxFramerate != CurrentFrameRate) { AMF_RESULT Result = AMF_OK
389 Объявляет — AMFRate frameRate = { CurrentConfig.MaxFramerate, 1 };
390 Записывает в Result значение AmfEncoder->SetProperty(AMF_VIDEO_ENCODER_FRAMERATE, frameRate)
391 Записывает в CurrentFrameRate значение CurrentConfig.MaxFramerate
393 Вызывает AmfEncoder->Flush()
394 Записывает в Result значение AmfEncoder->ReInit(CurrentConfig.Width, CurrentConfig.Height)
395 Записывает в CurrentWidth значение CurrentConfig.Width
396 Записывает в CurrentHeight значение CurrentConfig.Height
398 Если (Result != AMF_OK)
400   Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf failed to ReInit for config change")
```

<a id="sym-450935"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Encode

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 464 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AMF_RESULT AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Encode(const TSharedPtr<FVideoEncoderInputFrameImpl> frame,FEncodeOptions const & options)
```

Границы Ctags с фрагментами · строки 464–537

```
467 Объявляет — AMF_RESULT Result = AMF_FAIL;
468 Объявляет — TSharedPtr<FInputOutput> Buffer = GetOrCreateSurface(frame);
470 Если (Buffer)
472   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if(CurrentConfig.Width != frame->GetWidth() || CurrentConfig.Height != frame->GetHeight())
475   Записывает в CurrentConfig.Width значение frame->GetWidth()
476   Записывает в CurrentConfig.Height значение frame->GetHeight()
477   Записывает в NeedsReconfigure значение true
479   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MaybeReconfigure();
484   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Buffer->Surface->SetPts(frame->GetTimestampRTP());
486   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS amf_int64 Start_ts = FPlatformTime::Cycles64();
488   Вызывает Buffer->Surface->SetProperty(AMF_VIDEO_ENCODER_START_TS, Start_ts)
489   Вызывает Buffer->Surface->SetProperty(AMF_BUFFER_INPUT_FRAME, uintptr_t(frame.Get()))
491   Ветка препроцессора — #if PLATFORM_WINDOWS
492     Вызывает Buffer->Surface->SetProperty(AMF_VIDEO_ENCODER_STATISTICS_FEEDBACK, true)
495   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
515   Если (Buffer.IsValid())
517     Записывает в Result значение AmfEncoder->SubmitInput(Buffer->Surface)
519     Если (Result == AMF_NEED_MORE_INPUT)
522     Иначе
522       Если (Result != AMF_OK)
524         Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf submit error with %d", Result)
526         Вызывает frame->Release()
528       Иначе
531         Вызывает ProcessFrameBlocking()
536 Возвращает Result
```

<a id="sym-450936"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Flush

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 539 · function

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Flush()
```

Передаёт управление AmfEncoder->Flush без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 539–542

```
541 Вызывает AmfEncoder->Flush()
```

<a id="sym-450937"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 544 · function

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Shutdown()
```

Границы Ctags · строки 544–554

```
546 Вызывает Flush()
547 Вызывает CreatedSurfaces.Empty()
549 Если (AmfEncoder != NULL)
551   Вызывает AmfEncoder->Terminate()
552   Записывает в AmfEncoder значение NULL
```

<a id="sym-450938"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::ProcessFrameBlocking

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 556 · function

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::ProcessFrameBlocking()
```

Границы Ctags с фрагментами · строки 556–632

```
558 Вызывает checkf(!bIsProcessingFrame, TEXT("There is already a frame being processing in the AMF encoder. Only one thing should call encode at a time."))
560 Записывает в bIsProcessingFrame значение true
562 Цикл с условием — while(bIsProcessingFrame)
564   Объявляет — amf::AMFDataPtr data;
565   Объявляет — AMF_RESULT Result = AmfEncoder->QueryOutput(&data);
567   Если (Result != AMF_OK)
570     Переходит к следующей итерации — continue;
573   Объявляет — AMFBufferPtr OutBuffer(data);
576   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCodecPacket Packet = FCodecPacket::Create(static_cast<const uint8*>(OutBuffer->GetNative()), OutBuffer->GetSize());
578   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 PictureType = AMF_VIDEO_ENCODER_PICTURE_TYPE_NONE;
581   Если (OutBuffer->GetProperty(AMF_VIDEO_ENCODER_OUTPUT_DATA_TYPE, &PictureType) != AMF_OK)
583     Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf failed to get picture type.")
585   Иначе
585     Если (PictureType == AMF_VIDEO_ENCODER_OUTPUT_DATA_TYPE_IDR)
587       Вызывает UE_LOGF(LogEncoderAMF, Verbose, "Generated IDR Frame")
588       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Packet.IsKeyFrame = true;
590       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
594   Если (RHIGetInterfaceType() != ERHIInterfaceType::Vulkan)
596     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
604   Объявляет — amf_int64 StartTs;
605   Если (OutBuffer->GetProperty(AMF_VIDEO_ENCODER_START_TS, &StartTs) != AMF_OK)
607     Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf failed to get encode start time.")
610   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Packet.Timings.StartTs = FTimespan::FromSeconds(FPlatformTime::ToSeconds64(StartTs));
612   Записывает в Packet.Timings.FinishTs значение FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64()))
613   Записывает в Packet.Framerate значение GetConfig().MaxFramerate
614   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInputFrameImpl> SourceFrame;
617   Если (OutBuffer->GetProperty(AMF_BUFFER_INPUT_FRAME, (intptr_t*)&SourceFrame) != AMF_OK)
619     Вызывает UE_LOGF(LogEncoderAMF, Fatal, "Amf failed to get buffer input frame.")
622   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Encoder.OnEncodedPacket)
625   Вызывает Encoder.OnEncodedPacket(LayerIndex, SourceFrame, Packet)
627   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bIsProcessingFrame = false;
```

<a id="sym-450939"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetCapability

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 635 · function

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetCapability(const TCHAR * CapToQuery,T & OutCap) const
```

Границы Ctags · строки 635–650

```
637 Объявляет — amf::AMFCapsPtr EncoderCaps;
639 Если (AmfEncoder->GetCaps(&EncoderCaps) != AMF_OK)
641   Возвращает false
644 Если (EncoderCaps->GetProperty(CapToQuery, &OutCap))
646   Возвращает false
649 Возвращает true
```

<a id="sym-450940"></a>

## AVEncoder::CreateVulkanSurface

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 653 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS amf::AMFVulkanSurface * AVEncoder::CreateVulkanSurface(VkImage Image,VkDeviceMemory DeviceMemory,EVideoFrameFormat Format,uint32 Size,uint32 Width,uint32 Height)
```

AST с фрагментами · строки 653–685

```
656 Объявляет — amf_int32 pixelFormat = 0;
657 Объявляет — int pixelSize = 0;
658 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
666 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS amf::AMFVulkanSurface* SurfaceTexture = new amf::AMFVulkanSurface();
669 Записывает в SurfaceTexture->cbSizeof значение sizeof(amf::AMFVulkanSurface)
670 Записывает в SurfaceTexture->hImage значение Image
671 Записывает в SurfaceTexture->eUsage значение amf::AMF_SURFACE_USAGE_DEFAULT
672 Записывает в SurfaceTexture->hMemory значение DeviceMemory
673 Записывает в SurfaceTexture->iSize значение Size
674 Записывает в SurfaceTexture->eFormat значение pixelFormat
675 Записывает в SurfaceTexture->iWidth значение Width
676 Записывает в SurfaceTexture->iHeight значение Height
678 Записывает в SurfaceTexture->Sync.cbSizeof значение sizeof(SurfaceTexture->Sync)
679 Записывает в SurfaceTexture->Sync.hSemaphore значение VK_NULL_HANDLE
680 Записывает в SurfaceTexture->Sync.bSubmitted значение false
682 Записывает в SurfaceTexture->eCurrentLayout значение VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
684 Возвращает SurfaceTexture
```

<a id="sym-450941"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 687 · function

```
TSharedPtr<FVideoEncoderAmf_H264::FAMFLayer::FInputOutput> AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface(const TSharedPtr<FVideoEncoderInputFrameImpl> InFrame)
```

Границы Ctags с фрагментами · строки 687–772

```
689 Объявляет — void* TextureToCompress = nullptr;
691 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS switch (InFrame->GetFormat())
694 Ветка препроцессора — #if PLATFORM_WINDOWS
695   Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
696     Записывает в TextureToCompress значение InFrame->GetD3D11().EncoderTexture
697     Выходит из ближайшего цикла или switch — break;
698   Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
699     Записывает в TextureToCompress значение InFrame->GetD3D12().EncoderTexture
700     Выходит из ближайшего цикла или switch — break;
702 Ветка EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
704   Объявляет — const FVideoEncoderInputFrame::FVulkan& Frame = InFrame->GetVulkan();
705   Если (!Frame.EncoderSurface)
707     Записывает в Frame.EncoderSurface значение CreateVulkanSurface(Frame.EncoderTexture, Frame.EncoderDeviceMemory, InFrame->GetFormat(), Frame.EncoderMemorySize, InFrame->GetWidth(), InFrame->GetHeight() )
729   Записывает в TextureToCompress значение Frame.EncoderSurface
730   Записывает в InFrame->OnReleaseVulkanSurface значение [](void* Surface){ delete (amf::AMFVulkanSurface*) Surface; }
731   Выходит из ближайшего цикла или switch — break;
733 Ветка EVideoFrameFormat::Undefined
734 Ветка default
735   Вызывает UE_LOGF(LogEncoderAMF, Error, "Video Frame Format %ls not supported by Amf on this platform.", *ToString(InFrame->GetFormat()))
736   Выходит из ближайшего цикла или switch — break;
738 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!TextureToCompress)
742 Вызывает UE_LOGF(LogEncoderAMF, Fatal, "Got passed a null pointer.")
743 Возвращает nullptr
747 Объявляет — TSharedPtr<FInputOutput> Buffer = nullptr;
748 Перебор — for (TSharedPtr<FInputOutput> SearchBuffer : CreatedSurfaces)
750   Если (SearchBuffer->TextureToCompress == TextureToCompress)
752     Записывает в Buffer значение SearchBuffer
753     Выходит из ближайшего цикла или switch — break;
758 Если (!Buffer)
760   Если (!CreateSurface(Buffer, InFrame, TextureToCompress))
762     Вызывает InFrame->Release()
763     Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf failed to create buffer.")
765   Иначе
767     Вызывает CreatedSurfaces.Push(Buffer)
771 Возвращает Buffer
```

<a id="sym-450942"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface::__anon7701ff2a0402

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 730 · function

```
AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface::__anon7701ff2a0402(void* Surface)
```

Лямбда AST · строки 730–730

```
730 Захват лямбды — []
730 Операция — delete (amf::AMFVulkanSurface*) Surface
```

<a id="sym-450943"></a>

## AVEncoder::FSampleObserver::FSampleObserver

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 777 · function

```
AVEncoder::FSampleObserver::FSampleObserver(const TSharedPtr<FVideoEncoderInputFrameImpl> Frame)
```

AST · строки 777–777

```
777 Инициализирует — : SourceFrame(Frame)
777 Пустое тело функции.
```

<a id="sym-450944"></a>

## AVEncoder::FSampleObserver::~FSampleObserver

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 778 · function

```
AVEncoder::FSampleObserver::~FSampleObserver()
```

AST · строки 778–778

```
778 Пустое тело функции.
```

<a id="sym-450945"></a>

## AVEncoder::FSampleObserver::OnSurfaceDataRelease

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 781 · function

```
void AMF_STD_CALL AVEncoder::FSampleObserver::OnSurfaceDataRelease(AMFSurface * pSurface)
```

AST · строки 781–785

```
783 Вызывает SourceFrame->Release()
784 Операция — delete this
```

<a id="sym-450946"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSurface

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 791 · function

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSurface(TSharedPtr<FVideoEncoderAmf_H264::FAMFLayer::FInputOutput> & OutBuffer,const TSharedPtr<FVideoEncoderInputFrameImpl> SourceFrame,void * TextureToCompress)
```

Границы Ctags с фрагментами · строки 791–827

```
793 Объявляет — AMF_RESULT Result = AMF_OK;
795 Записывает в OutBuffer значение MakeShared<FInputOutput>()
797 Если (TextureToCompress)
799   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS switch (SourceFrame->GetFormat())
802   Ветка препроцессора — #if PLATFORM_WINDOWS
803     Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
804       Записывает в Result значение Amf.GetContext()->CreateSurfaceFromDX11Native(TextureToCompress, &(OutBuffer->Surface), new FSampleObserver(SourceFrame))
805       Выходит из ближайшего цикла или switch — break;
806     Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
807       Записывает в Result значение amf::AMFContext2Ptr(Amf.GetContext())->CreateSurfaceFromDX12Native(TextureToCompress, &(OutBuffer->Surface), new FSampleObserver(SourceFrame))
808       Выходит из ближайшего цикла или switch — break;
810   Ветка EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
811     Записывает в Result значение amf::AMFContext2Ptr(Amf.GetContext())->CreateSurfaceFromVulkanNative(TextureToCompress, &(OutBuffer->Surface), new FSampleObserver(SourceFrame))
812     Выходит из ближайшего цикла или switch — break;
813   Ветка EVideoFrameFormat::Undefined
814   Ветка default
815     Вызывает UE_LOGF(LogEncoderAMF, Error, "Video format %ls not inplemented for Amf on this platform", *ToString(SourceFrame->GetFormat()))
816     Выходит из ближайшего цикла или switch — break;
818   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
820 Иначе
822   Вызывает UE_LOGF(LogEncoderAMF, Error, "Amf received nullptr to texture.")
823   Возвращает false
826 Возвращает Result == AMF_OK
```

<a id="sym-450947"></a>

## AVEncoder::GetEncoderSupportedProfiles

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 829 · function

```
bool AVEncoder::GetEncoderSupportedProfiles(AMFCapsPtr EncoderCaps,uint32 & OutSupportedProfiles)
```

AST · строки 829–863

```
831 Объявляет — uint32 maxProfile;
832 Если (EncoderCaps->GetProperty(AMF_VIDEO_ENCODER_CAP_MAX_PROFILE, &maxProfile) != AMF_OK)
834   Возвращает false
837 Если (maxProfile >= AMF_VIDEO_ENCODER_PROFILE_BASELINE)
839   Обновляет OutSupportedProfiles операцией |= с H264Profile_Baseline
842 Если (maxProfile >= AMF_VIDEO_ENCODER_PROFILE_MAIN)
844   Обновляет OutSupportedProfiles операцией |= с H264Profile_Main
847 Если (maxProfile >= AMF_VIDEO_ENCODER_PROFILE_HIGH)
849   Обновляет OutSupportedProfiles операцией |= с H264Profile_High
852 Если (maxProfile >= AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_BASELINE)
854   Обновляет OutSupportedProfiles операцией |= с H264Profile_ConstrainedBaseline
857 Если (maxProfile >= AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_HIGH)
859   Обновляет OutSupportedProfiles операцией |= с H264Profile_ConstrainedHigh
862 Возвращает true
```

<a id="sym-450948"></a>

## AVEncoder::GetEncoderSupportedInputFormats

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 866 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderSupportedInputFormats(AMFIOCapsPtr IOCaps,TArray<EVideoFrameFormat> & OutSupportedInputFormats)
```

Границы Ctags с фрагментами · строки 866–879

```
870 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
871 Ветка препроцессора — #if PLATFORM_WINDOWS
872   Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::D3D11_R8G8B8A8_UNORM)
873   Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::D3D12_R8G8B8A8_UNORM)
875 Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM)
876 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-450949"></a>

## AVEncoder::GetEncoderInfo

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.cpp, строка 883 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderInfo(FAmfCommon & AMF,FVideoEncoderInfo & EncoderInfo)
```

AST с фрагментами · строки 883–937

```
886 Объявляет — bool bSuccess = true;
888 Вызывает AMF.InitializeContext(RHIGetInterfaceType(), GDynamicRHI->GetName(), NULL)
889 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInfo.CodecType = ECodecType::H264;
891 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Create temp component AMFComponentPtr TempEncoder;
895 Объявляет — bool bCreatedEncoder = AMF.CreateEncoder(TempEncoder);
897 Если (!bCreatedEncoder || TempEncoder == NULL)
899   Вызывает UE_LOGF(LogEncoderAMF, Warning, "Failed to created AMF encoder on AMD hardware. Consider trying a different driver version.")
900   Возвращает false
903 Объявляет — AMFCapsPtr EncoderCaps;
904 Вызывает TempEncoder->GetCaps(&EncoderCaps)
906 Объявляет — AMFIOCapsPtr InputCaps;
907 Вызывает EncoderCaps->GetInputCaps(&InputCaps)
909 Объявляет — uint32 LevelMax;
910 Если (EncoderCaps->GetProperty(AMF_VIDEO_ENCODER_CAP_MAX_LEVEL, &LevelMax) == AMF_OK)
912   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInfo.H264.MinLevel = 9;
914   Записывает в EncoderInfo.H264.MaxLevel значение (LevelMax < 9) ? 9 : (LevelMax > 52) ? 52 : LevelMax
915   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
917 Иначе
919   Вызывает UE_LOGF(LogEncoderAMF, Error, "Failed to query min/max h264 level supported by Amf (reported max=%d).", LevelMax)
920   Записывает в bSuccess значение false
923 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
931 Вызывает TempEncoder->Terminate()
932 Записывает в TempEncoder значение nullptr
934 Вызывает AMF.DestroyContext()
936 Возвращает bSuccess
```

<a id="sym-450950"></a>

## AVEncoder::FVideoEncoderAmf_H264::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 36 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderAmf_H264::GetIsAvailable(FVideoEncoderInputImpl & InInput,FVideoEncoderInfo & OutEncoderInfo)
```

[Разбор связанной реализации](symbols-0451.md#sym-450918)

<a id="sym-450951"></a>

## AVEncoder::FVideoEncoderAmf_H264::Register

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 40 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::Register(FVideoEncoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-0451.md#sym-450919)

Комментарий исходника

```
register encoder with video encoder factory
```

<a id="sym-450952"></a>

## AVEncoder::FVideoEncoderAmf_H264::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 43 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderAmf_H264::Setup(TSharedRef<FVideoEncoderInput> input,FLayerConfig const & config)
```

[Разбор связанной реализации](symbols-0451.md#sym-450923)

<a id="sym-450953"></a>

## AVEncoder::FVideoEncoderAmf_H264::Encode

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 44 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::Encode(const TSharedPtr<FVideoEncoderInputFrame> frame,FEncodeOptions const & options)
```

[Разбор связанной реализации](symbols-0451.md#sym-450926)

<a id="sym-450954"></a>

## AVEncoder::FVideoEncoderAmf_H264::Flush

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 46 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::Flush()
```

[Разбор связанной реализации](symbols-0451.md#sym-450927)

<a id="sym-450955"></a>

## AVEncoder::FVideoEncoderAmf_H264::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 47 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450928)

<a id="sym-450956"></a>

## AVEncoder::FVideoEncoderAmf_H264::CreateLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 51 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLayer * AVEncoder::FVideoEncoderAmf_H264::CreateLayer(uint32 layerIdx,FLayerConfig const & config)
```

[Разбор связанной реализации](symbols-0451.md#sym-450924)

<a id="sym-450957"></a>

## AVEncoder::FVideoEncoderAmf_H264::DestroyLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 52 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::DestroyLayer(FLayer * layer)
```

[Разбор связанной реализации](symbols-0451.md#sym-450925)

<a id="sym-450958"></a>

## AVEncoder::FVideoEncoderAmf_H264::FVideoEncoderAmf_H264

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 56 · prototype

```
AVEncoder::FVideoEncoderAmf_H264::FVideoEncoderAmf_H264()
```

[Разбор связанной реализации](symbols-0451.md#sym-450921)

<a id="sym-450959"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::FAMFLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 72 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::FAMFLayer(uint32 layerIdx,FLayerConfig const & config,FVideoEncoderAmf_H264 & encoder)
```

[Разбор связанной реализации](symbols-0451.md#sym-450929)

<a id="sym-450960"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::~FAMFLayer

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 74 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::~FAMFLayer()
```

[Разбор связанной реализации](symbols-0451.md#sym-450930)

<a id="sym-450961"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Setup

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 76 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Setup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450931)

<a id="sym-450962"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSession

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 77 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSession()
```

[Разбор связанной реализации](symbols-0451.md#sym-450932)

<a id="sym-450963"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateInitialConfig

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 78 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateInitialConfig()
```

[Разбор связанной реализации](symbols-0451.md#sym-450933)

<a id="sym-450964"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateConfig

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 79 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-450965"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetProperty

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 82 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetProperty(const TCHAR * PropertyToQuery,T & outProperty,const T & (* func)(const AMFVariantStruct *)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-450966"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetCapability

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 85 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetCapability(const TCHAR * CapToQuery,T & OutCap) const
```

[Разбор связанной реализации](symbols-0451.md#sym-450939)

<a id="sym-450967"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Encode

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 88 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AMF_RESULT AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Encode(const TSharedPtr<FVideoEncoderInputFrameImpl> frame,FEncodeOptions const & options)
```

[Разбор связанной реализации](symbols-0451.md#sym-450935)

<a id="sym-450968"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Flush

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 90 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Flush()
```

[Разбор связанной реализации](symbols-0451.md#sym-450936)

<a id="sym-450969"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 91 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450937)

<a id="sym-450970"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateBitrate

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 92 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateBitrate(uint32 InMaxBitRate,uint32 InTargetBitRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-450971"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateResolution

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 93 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::UpdateResolution(uint32 InMaxBitRate,uint32 InTargetBitRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-450972"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::MaybeReconfigure

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 94 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::MaybeReconfigure()
```

[Разбор связанной реализации](symbols-0451.md#sym-450934)

<a id="sym-450973"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::ProcessFrameBlocking

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 95 · prototype

```
void AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::ProcessFrameBlocking()
```

[Разбор связанной реализации](symbols-0451.md#sym-450938)

<a id="sym-450974"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 96 · prototype

```
TSharedPtr<FInputOutput> AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::GetOrCreateSurface(const TSharedPtr<FVideoEncoderInputFrameImpl> InFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-450975"></a>

## AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSurface

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderH264.h, строка 97 · prototype

```
bool AVEncoder::FVideoEncoderAmf_H264::FAMFLayer::CreateSurface(TSharedPtr<FInputOutput> & OutBuffer,const TSharedPtr<FVideoEncoderInputFrameImpl> SourceFrame,void * TextureToCompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-450976"></a>

## FAMFEncoderModule::StartupModule

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderModule.cpp, строка 18 · function

```
void FAMFEncoderModule::StartupModule()
```

AST с фрагментами · строки 18–69

```
20 Объявляет — using namespace AVEncoder;
21 Если (FApp::CanEverRender())
23   Объявляет — FAmfCommon& AMF = FAmfCommon::Setup();
25   Если (AMF.GetIsAvailable())
27     Ветка препроцессора — #if PLATFORM_WINDOWS
28       Объявляет — const TCHAR* DynamicRHIModuleName = GetSelectedDynamicRHIModuleName(false);
29       Ветка препроцессора — #elif PLATFORM_LINUX
30         Объявляет — const TCHAR* DynamicRHIModuleName = TEXT("VulkanRHI");
32     Если (FString("VulkanRHI") == FString(DynamicRHIModuleName))
34       Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
35         Вызывает UE_LOGF(LogEncoderAMF, Error, "Vulkan AMF is currently unsuported and has been disabled.")
36         Завершает вызов без значения
37         Ветка препроцессора — #else
38           Вызывает AMF.InitializeContext(ERHIInterfaceType::Vulkan, "Vulkan", NULL)
39           Объявляет — amf::AMFContext1Ptr pContext1(AMF.GetContext());
41           Объявляет — amf_size NumDeviceExtensions = 0;
42           Вызывает pContext1->GetVulkanDeviceExtensions(&NumDeviceExtensions, nullptr)
44           Объявляет — TArray<const ANSICHAR*> ExtentionsToAdd;
45           Вызывает ExtentionsToAdd.AddUninitialized(5)
47           Вызывает pContext1->GetVulkanDeviceExtensions(&NumDeviceExtensions, ExtentionsToAdd.GetData())
49           Вызывает AMF.DestroyContext()
51           Вызывает IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers(ExtentionsToAdd, TArray<const ANSICHAR*>())
55     Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { if (IsRHIDeviceAMD()) { PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderAmf_H264::Register(FVideoEncoderFactory::Get()); PRAGMA_ENABLE_DEPRECATION_WARNINGS } })
66     Записывает в AMFStarted значение true
```

<a id="sym-450977"></a>

## FAMFEncoderModule::StartupModule::__anona557908c0102

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderModule.cpp, строка 56 · function

```
FAMFEncoderModule::StartupModule::__anona557908c0102()
```

Лямбда AST с фрагментами · строки 56–64

```
55 Захват лямбды — []
57 Если (IsRHIDeviceAMD())
59   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderAmf_H264::Register(FVideoEncoderFactory::Get());
61   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-450978"></a>

## FAMFEncoderModule::ShutdownModule

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderModule.cpp, строка 71 · function

```
void FAMFEncoderModule::ShutdownModule()
```

AST · строки 71–80

```
73 Объявляет — using namespace AVEncoder;
74 Если (AMFStarted)
76   Объявляет — FAmfCommon& AMF = FAmfCommon::Setup();
77   Вызывает AMF.Shutdown()
78   Записывает в AMFStarted значение false
```

<a id="sym-450979"></a>

## IMPLEMENT_MODULE

Plugins/Media/HardwareEncoders/Source/EncoderAMF/Private/Amf_EncoderModule.cpp, строка 86 · prototype

```
IMPLEMENT_MODULE(FAMFEncoderModule,EncoderAMF)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-450980"></a>

## FNVENCStats::FNVENCStats

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 13 · function

```
FNVENCStats::FNVENCStats()
```

AST · строки 13–18

```
14 Инициализирует — : bOutputToLog(false) , bOutputToScreen(false)
16 Пустое тело функции.
```

<a id="sym-450981"></a>

## FNVENCStats::Get

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 20 · function

```
FNVENCStats & FNVENCStats::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FNVENCStats Stats;
23 Возвращает Stats
```

<a id="sym-450982"></a>

## FNVENCStats::Tick

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 26 · function

```
void FNVENCStats::Tick(float DeltaTime)
```

AST · строки 26–47

```
28 Если (!GEngine)
30   Завершает вызов без значения
33 Если (!bOutputToScreen && !bOutputToLog)
35   Завершает вызов без значения
38 Объявляет — int Id = 99;
39 Вызывает EmitStat(++Id, FString::Printf(TEXT("MaybeReconfigure(): %.5f ms"), ReconfigureMs.Get()))
40 Вызывает EmitStat(++Id, FString::Printf(TEXT("UnlockOutputBuffer(): %.5f ms"), UnlockOutputBufferMs.Get()))
41 Вызывает EmitStat(++Id, FString::Printf(TEXT("LockOutputBuffer(): %.5f ms"), LockOutputBufferMs.Get()))
42 Вызывает EmitStat(++Id, FString::Printf(TEXT("nvEncEncodePicture(): %.5f ms"), nvEncEncodePictureMs.Get()))
43 Вызывает EmitStat(++Id, FString::Printf(TEXT("ProcessFramesFunc(): %.5f ms"), ProcessFramesFuncMs.Get()))
44 Вызывает EmitStat(++Id, FString::Printf(TEXT("QueueEncode(): %.5f ms"), QueueEncodeMs.Get()))
45 Вызывает EmitStat(++Id, FString::Printf(TEXT("Total encoder latency: %.5f ms"), TotalEncoderLatencyMs.Get()))
46 Вызывает EmitStat(++Id, "------------ NVENC Stats ------------")
```

<a id="sym-450983"></a>

## FNVENCStats::GetStatId

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 49 · function

```
TStatId FNVENCStats::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNVENCStats, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNVENCStats, STATGROUP_Tickables)
```

<a id="sym-450984"></a>

## FNVENCStats::SetOutputToScreen

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 51 · function

```
void FNVENCStats::SetOutputToScreen(bool bInOutputToScreen)
```

AST · строки 51–55

```
53 Записывает в bOutputToScreen значение bInOutputToScreen
54 Записывает в GAreScreenMessagesEnabled значение bInOutputToScreen
```

<a id="sym-450985"></a>

## FNVENCStats::SetOutputToLog

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 57 · function

```
void FNVENCStats::SetOutputToLog(bool bInOutputToLog)
```

Выполняет присваивание bOutputToLog из bInOutputToLog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в bOutputToLog значение bInOutputToLog
```

<a id="sym-450986"></a>

## FNVENCStats::SetProcessFramesFuncLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 62 · function

```
void FNVENCStats::SetProcessFramesFuncLatency(double InProcessFramesFuncMs)
```

Передаёт управление this->ProcessFramesFuncMs.Update с аргументами InProcessFramesFuncMs. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает this->ProcessFramesFuncMs.Update(InProcessFramesFuncMs)
```

<a id="sym-450987"></a>

## FNVENCStats::SetTotalEncoderLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 67 · function

```
void FNVENCStats::SetTotalEncoderLatency(double InTotalEncoderLatencyMs)
```

Передаёт управление this->TotalEncoderLatencyMs.Update с аргументами InTotalEncoderLatencyMs. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает this->TotalEncoderLatencyMs.Update(InTotalEncoderLatencyMs)
```

<a id="sym-450988"></a>

## FNVENCStats::SetnvEncEncodePictureLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 72 · function

```
void FNVENCStats::SetnvEncEncodePictureLatency(double InnvEncEncodePictureMs)
```

Передаёт управление this->nvEncEncodePictureMs.Update с аргументами InnvEncEncodePictureMs. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает this->nvEncEncodePictureMs.Update(InnvEncEncodePictureMs)
```

<a id="sym-450989"></a>

## FNVENCStats::SetReconfigureLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 77 · function

```
void FNVENCStats::SetReconfigureLatency(double InReconfigureMs)
```

Передаёт управление this->ReconfigureMs.Update с аргументами InReconfigureMs. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает this->ReconfigureMs.Update(InReconfigureMs)
```

<a id="sym-450990"></a>

## FNVENCStats::SetQueueEncodeLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 82 · function

```
void FNVENCStats::SetQueueEncodeLatency(double InQueueEncodeMs)
```

Передаёт управление this->QueueEncodeMs.Update с аргументами InQueueEncodeMs. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает this->QueueEncodeMs.Update(InQueueEncodeMs)
```

<a id="sym-450991"></a>

## FNVENCStats::SetLockOutputBufferLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 87 · function

```
void FNVENCStats::SetLockOutputBufferLatency(double InLockOutputBufferMs)
```

Передаёт управление this->LockOutputBufferMs.Update с аргументами InLockOutputBufferMs. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает this->LockOutputBufferMs.Update(InLockOutputBufferMs)
```

<a id="sym-450992"></a>

## FNVENCStats::SetUnlockOutputBufferLatency

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 92 · function

```
void FNVENCStats::SetUnlockOutputBufferLatency(double InUnlockOutputBufferMs)
```

Передаёт управление this->UnlockOutputBufferMs.Update с аргументами InUnlockOutputBufferMs. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает this->UnlockOutputBufferMs.Update(InUnlockOutputBufferMs)
```

<a id="sym-450993"></a>

## FNVENCStats::EmitStat

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 98 · function

```
void FNVENCStats::EmitStat(int UniqueId,FString StringToEmit)
```

AST · строки 98–106

```
100 Вызывает GEngine->AddOnScreenDebugMessage(UniqueId, 0, FColor::Green, StringToEmit, false /* newer on top */)
102 Если (this->bOutputToLog)
104   Вызывает UE_LOGF(LogEncoderNVENC, Log, "%ls", *StringToEmit)
```

<a id="sym-450994"></a>

## FNVENCStats::FSmoothedValue::Get

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 114 · function

```
double FNVENCStats::FSmoothedValue::Get() const
```

AST · строки 114–117

```
116 Возвращает Value
```

<a id="sym-450995"></a>

## FNVENCStats::FSmoothedValue::Update

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 119 · function

```
void FNVENCStats::FSmoothedValue::Update(double NewValue)
```

AST · строки 119–122

```
121 Записывает в Value значение Value * (SmoothingPeriod - 1) / SmoothingPeriod + NewValue / SmoothingPeriod
```

<a id="sym-450996"></a>

## FNVENCStats::FSmoothedValue::Reset

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENCStats.h, строка 124 · function

```
void FNVENCStats::FSmoothedValue::Reset()
```

Выполняет присваивание Value из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в Value значение 0
```

<a id="sym-450997"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogEncoderNVENC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-450998"></a>

## AVEncoder::FNVENCCommon::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.cpp, строка 19 · function

```
FNVENCCommon & AVEncoder::FNVENCCommon::Setup()
```

Границы Ctags · строки 19–28

```
21 Объявляет — FScopeLock Guard(&ProtectSingleton);
22 Если (!Singleton.bWasSetUp)
24   Записывает в Singleton.bWasSetUp значение true
25   Вызывает Singleton.SetupNVENCFunctions()
27 Возвращает Singleton
```

<a id="sym-450999"></a>

## AVEncoder::FNVENCCommon::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.cpp, строка 31 · function

```
void AVEncoder::FNVENCCommon::Shutdown()
```

AST · строки 31–44

```
33 Объявляет — FScopeLock Guard(&ProtectSingleton);
34 Если (Singleton.bWasSetUp)
36   Записывает в Singleton.bWasSetUp значение false
37   Записывает в Singleton.bIsAvailable значение false
38   Если (Singleton.DllHandle)
40     Вызывает FPlatformProcess::FreeDllHandle(Singleton.DllHandle)
41     Записывает в Singleton.DllHandle значение nullptr
```

<a id="sym-451000"></a>

## AVEncoder::FNVENCCommon::SetupNVENCFunctions

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.cpp, строка 46 · function

```
void AVEncoder::FNVENCCommon::SetupNVENCFunctions()
```

AST · строки 46–93

```
48 Вызывает check(!bIsAvailable)
50 Ветка препроцессора — #if PLATFORM_WINDOWS
52   Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
54     Завершает вызов без значения
59 Вызывает FMemory::Memzero(static_cast<NV_ENCODE_API_FUNCTION_LIST*>(this), sizeof(NV_ENCODE_API_FUNCTION_LIST))
62 Ветка препроцессора — #if PLATFORM_WINDOWS
63   Ветка препроцессора — #if defined _WIN64
64     Объявляет — const TCHAR* DllName = TEXT("nvEncodeAPI64.dll");
65     Ветка препроцессора — #else
66       Объявляет — const TCHAR* DllName = TEXT("nvEncodeAPI.dll");
68   Ветка препроцессора — #elif PLATFORM_LINUX
69     Объявляет — const TCHAR* DllName = TEXT("libnvidia-encode.so.1");
70     Ветка препроцессора — #else
71       Объявляет — const TCHAR* DllName = nullptr;
73 Если (DllName)
75   Записывает в DllHandle значение FPlatformProcess::GetDllHandle(DllName)
76   Если (DllHandle)
78     Объявляет — NVENCAPIPROC NvEncodeAPICreateInstanceFunc = (NVENCAPIPROC)(FPlatformProcess::GetDllExport(DllHandle, TEXT("NvEncodeAPICreateInstance")));
80     Вызывает checkf(NvEncodeAPICreateInstanceFunc != nullptr, TEXT("NvEncodeAPICreateInstance failed"))
82     Если (NvEncodeAPICreateInstanceFunc)
84       Записывает в version значение NV_ENCODE_API_FUNCTION_LIST_VER
85       Объявляет — NVENCSTATUS Result = NvEncodeAPICreateInstanceFunc(this);
86       Если (ensureMsgf(Result == NV_ENC_SUCCESS, TEXT("Unable to create NvEnc API function list: error %d"), Result))
88         Записывает в bIsAvailable значение true
```

