# Записи 449001–450000

[По модулям](README.md) · [Предыдущий том](symbols-0449.md) · [Следующий том](symbols-0451.md)

<a id="sym-449001"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::FTTMLXML_TTElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 278 · function

```
ElectraTTMLParser::FTTMLXML_TTElement::FTTMLXML_TTElement(const FString & InName,EType InType=EType::TT)
```

AST · строки 278–278

```
278 Инициализирует — : Super(InName, InType)
278 Пустое тело функции.
```

<a id="sym-449002"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::~FTTMLXML_TTElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 279 · prototype

```
ElectraTTMLParser::FTTMLXML_TTElement::~FTTMLXML_TTElement()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449003"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 280 · prototype

```
bool ElectraTTMLParser::FTTMLXML_TTElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448881)

<a id="sym-449004"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 281 · prototype

```
bool ElectraTTMLParser::FTTMLXML_TTElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448882)

<a id="sym-449005"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::GetTimeContainer

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 283 · function

```
FTTMLTimeContainer * ElectraTTMLParser::FTTMLXML_TTElement::GetTimeContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 283–284

```
284 Возвращает this
```

<a id="sym-449006"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::GetBody

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 286 · function

```
TSharedPtr<FTTMLXML_BodyElement,ESPMode::ThreadSafe> ElectraTTMLParser::FTTMLXML_TTElement::GetBody() const
```

AST · строки 286–287

```
287 Возвращает Body
```

<a id="sym-449007"></a>

## ElectraTTMLParser::FTTMLXML_RootElement::FTTMLXML_RootElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 297 · function

```
ElectraTTMLParser::FTTMLXML_RootElement::FTTMLXML_RootElement(const FString & InName,EType InType=EType::Other)
```

AST · строки 297–297

```
297 Инициализирует — : Super(InName, InType)
297 Пустое тело функции.
```

<a id="sym-449008"></a>

## ElectraTTMLParser::FTTMLXML_RootElement::~FTTMLXML_RootElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 298 · prototype

```
ElectraTTMLParser::FTTMLXML_RootElement::~FTTMLXML_RootElement()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449009"></a>

## ElectraTTMLParser::FTTMLXML_RootElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 299 · prototype

```
bool ElectraTTMLParser::FTTMLXML_RootElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448880)

<a id="sym-449010"></a>

## ElectraTTMLParser::FTTMLXML_RootElement::GetTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 301 · function

```
TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> ElectraTTMLParser::FTTMLXML_RootElement::GetTT() const
```

AST · строки 301–302

```
302 Возвращает TT
```

<a id="sym-449011"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 21 · function

```
uint8 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint8 value)
```

AST · строки 21–21

```
21 Возвращает value
```

<a id="sym-449012"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 22 · function

```
int8 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int8 value)
```

AST · строки 22–22

```
22 Возвращает value
```

<a id="sym-449013"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 23 · function

```
uint16 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint16 value)
```

AST · строки 23–23

```
23 Возвращает value
```

<a id="sym-449014"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 24 · function

```
int16 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int16 value)
```

AST · строки 24–24

```
24 Возвращает value
```

<a id="sym-449015"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 25 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int32 value)
```

AST · строки 25–25

```
25 Возвращает value
```

<a id="sym-449016"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 26 · function

```
uint32 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint32 value)
```

AST · строки 26–26

```
26 Возвращает value
```

<a id="sym-449017"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 27 · function

```
int64 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int64 value)
```

AST · строки 27–27

```
27 Возвращает value
```

<a id="sym-449018"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 28 · function

```
uint64 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint64 value)
```

AST · строки 28–28

```
28 Возвращает value
```

<a id="sym-449019"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 30 · function

```
uint16 ElectraSubtitleDecoderTX3GUtils::EndianSwap(uint16 value)
```

AST · строки 30–30

```
30 Возвращает (value >> 8) | (value << 8)
```

<a id="sym-449020"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 31 · function

```
int16 ElectraSubtitleDecoderTX3GUtils::EndianSwap(int16 value)
```

AST · строки 31–31

```
31 Возвращает int16(EndianSwap(uint16(value)))
```

<a id="sym-449021"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 32 · function

```
uint32 ElectraSubtitleDecoderTX3GUtils::EndianSwap(uint32 value)
```

AST · строки 32–32

```
32 Возвращает (value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24)
```

<a id="sym-449022"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 33 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::EndianSwap(int32 value)
```

AST · строки 33–33

```
33 Возвращает int32(EndianSwap(uint32(value)))
```

<a id="sym-449023"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 34 · function

```
uint64 ElectraSubtitleDecoderTX3GUtils::EndianSwap(uint64 value)
```

AST · строки 34–34

```
34 Возвращает (uint64(EndianSwap(uint32(value & 0xffffffffU))) << 32) | uint64(EndianSwap(uint32(value >> 32)))
```

<a id="sym-449024"></a>

## ElectraSubtitleDecoderTX3GUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 35 · function

```
int64 ElectraSubtitleDecoderTX3GUtils::EndianSwap(int64 value)
```

AST · строки 35–35

```
35 Возвращает int64(EndianSwap(uint64(value)))
```

<a id="sym-449025"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 36 · function

```
uint8 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint8 value)
```

AST · строки 36–36

```
36 Возвращает value
```

<a id="sym-449026"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 37 · function

```
int8 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int8 value)
```

AST · строки 37–37

```
37 Возвращает value
```

<a id="sym-449027"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 38 · function

```
uint16 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает EndianSwap(value)
```

<a id="sym-449028"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 39 · function

```
int16 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает EndianSwap(value)
```

<a id="sym-449029"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 40 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает EndianSwap(value)
```

<a id="sym-449030"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 41 · function

```
uint32 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает EndianSwap(value)
```

<a id="sym-449031"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 42 · function

```
int64 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(int64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает EndianSwap(value)
```

<a id="sym-449032"></a>

## ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 43 · function

```
uint64 ElectraSubtitleDecoderTX3GUtils::GetFromBigEndian(uint64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает EndianSwap(value)
```

<a id="sym-449033"></a>

## ElectraSubtitleDecoderTX3GUtils::ValueFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 47 · function

```
T ElectraSubtitleDecoderTX3GUtils::ValueFromBigEndian(const T value)
```

Возвращает результат GetFromBigEndian с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetFromBigEndian(value)
```

<a id="sym-449034"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::FDataReaderMP4

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 56 · function

```
ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::FDataReaderMP4(const TArray<uint8> & InDataBufferToReadFrom)
```

AST · строки 56–57

```
56 Инициализирует — : DataBufferRef(InDataBufferToReadFrom)
57 Пустое тело функции.
```

<a id="sym-449035"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::GetCurrentOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 59 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::GetCurrentOffset() const
```

AST · строки 59–60

```
60 Возвращает CurrentOffset
```

<a id="sym-449036"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::GetNumBytesRemaining

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 62 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::GetNumBytesRemaining() const
```

AST · строки 62–63

```
63 Возвращает DataBufferRef.Num() - GetCurrentOffset()
```

<a id="sym-449037"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::Read

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 66 · function

```
bool ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::Read(T & value)
```

AST · строки 66–76

```
68 Объявляет — T Temp = 0;
69 Объявляет — int64 NumRead = ReadData(&Temp, sizeof(T));
70 Если (NumRead == sizeof(T))
72   Записывает в value значение ElectraSubtitleDecoderTX3GUtils::ValueFromBigEndian(Temp)
73   Возвращает true
75 Возвращает false
```

<a id="sym-449038"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadString

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 78 · function

```
bool ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadString(FString & OutString,uint16 NumBytes)
```

AST · строки 78–100

```
80 Вызывает OutString.Empty()
81 Если (NumBytes == 0)
83   Возвращает true
85 Объявляет — TArray<uint8> Buf;
86 Вызывает Buf.AddUninitialized(NumBytes)
87 Если (ReadBytes(Buf.GetData(), NumBytes))
90   Если (NumBytes >= 2 && ((Buf[0] == 0xff && Buf[1] == 0xfe) || (Buf[0] == 0xfe && Buf[1] == 0xff)))
92     Вызывает UE_LOGF(LogElectraSubtitles, Error, "TX3G uses UTF16 which is not supported")
93     Возвращает false
95   Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)Buf.GetData(), NumBytes);
96   Записывает в OutString значение FString::ConstructFromPtrSize(cnv.Get(), cnv.Length())
97   Возвращает true
99 Возвращает false
```

<a id="sym-449039"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadBytes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 102 · function

```
bool ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadBytes(void * Buffer,int32 NumBytes)
```

AST · строки 102–106

```
104 Объявляет — int32 NumRead = ReadData(Buffer, NumBytes);
105 Возвращает NumRead == NumBytes
```

<a id="sym-449040"></a>

## ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 120 · function

```
int32 ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::ReadData(void * IntoBuffer,int32 NumBytesToRead)
```

AST · строки 120–137

```
122 Если (NumBytesToRead == 0)
124   Возвращает 0
126 Объявляет — int32 NumAvail = DataBufferRef.Num() - CurrentOffset;
127 Если (NumAvail >= NumBytesToRead)
129   Если (IntoBuffer)
131     Вызывает FMemory::Memcpy(IntoBuffer, DataBufferRef.GetData() + CurrentOffset, NumBytesToRead)
133   Обновляет CurrentOffset операцией += с NumBytesToRead
134   Возвращает NumBytesToRead
136 Возвращает -1
```

<a id="sym-449041"></a>

## FElectraSubtitleDecoderFactoryTX3G::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 150 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryTX3G::CreateDecoder(const FString & SubtitleCodecName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449043)

<a id="sym-449042"></a>

## FElectraSubtitleDecoderTX3G::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 154 · function

```
void FElectraSubtitleDecoderTX3G::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

AST · строки 154–159

```
156 Объявляет — static FElectraSubtitleDecoderFactoryTX3G Factory;
157 Объявляет — TArray<IElectraSubtitleDecoderFactoryRegistry::FCodecInfo> CodecInfos { { FString(TEXT("tx3g")), 0} };
158 Вызывает InRegistry.AddDecoderFactory(CodecInfos, &Factory)
```

<a id="sym-449043"></a>

## FElectraSubtitleDecoderFactoryTX3G::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 162 · function

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryTX3G::CreateDecoder(const FString & SubtitleCodecName)
```

AST · строки 162–165

```
164 Возвращает MakeShared<FElectraSubtitleDecoderTX3G, ESPMode::ThreadSafe>()
```

<a id="sym-449044"></a>

## FSubtitleDecoderOutputTX3G::~FSubtitleDecoderOutputTX3G

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 175 · prototype

```
FSubtitleDecoderOutputTX3G::~FSubtitleDecoderOutputTX3G()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449045"></a>

## FSubtitleDecoderOutputTX3G::SetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 177 · function

```
void FSubtitleDecoderOutputTX3G::SetText(const FString & InText)
```

AST · строки 177–182

```
179 Объявляет — FTCHARToUTF8 Converted(*InText);
180 Вызывает TextAsArray.Empty()
181 Вызывает TextAsArray.Append(reinterpret_cast<const uint8*>(Converted.Get()), Converted.Length())
```

<a id="sym-449046"></a>

## FSubtitleDecoderOutputTX3G::SetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 184 · function

```
void FSubtitleDecoderOutputTX3G::SetDuration(const Electra::FTimeValue & InDuration)
```

AST · строки 184–187

```
186 Записывает в Duration значение InDuration.GetAsTimespan()
```

<a id="sym-449047"></a>

## FSubtitleDecoderOutputTX3G::SetTimestamp

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 189 · function

```
void FSubtitleDecoderOutputTX3G::SetTimestamp(const Electra::FTimeValue & InTimestamp)
```

AST · строки 189–193

```
191 Записывает в Timestamp.Time значение InTimestamp.GetAsTimespan()
192 Записывает в Timestamp.SequenceIndex значение InTimestamp.GetSequenceIndex()
```

<a id="sym-449048"></a>

## FSubtitleDecoderOutputTX3G::SetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 195 · function

```
void FSubtitleDecoderOutputTX3G::SetID(const FString & InID)
```

Выполняет присваивание ID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в ID значение InID
```

<a id="sym-449049"></a>

## FSubtitleDecoderOutputTX3G::GetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 201 · function

```
const TArray<uint8> & FSubtitleDecoderOutputTX3G::GetData()
```

Границы Ctags · строки 201–204

```
203 Возвращает TextAsArray
```

<a id="sym-449050"></a>

## FSubtitleDecoderOutputTX3G::GetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 206 · function

```
FDecoderTimeStamp FSubtitleDecoderOutputTX3G::GetTime() const
```

AST · строки 206–209

```
208 Возвращает Timestamp
```

<a id="sym-449051"></a>

## FSubtitleDecoderOutputTX3G::SetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 211 · function

```
void FSubtitleDecoderOutputTX3G::SetTime(FDecoderTimeStamp & InTime)
```

Выполняет присваивание Timestamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в Timestamp значение InTime
```

<a id="sym-449052"></a>

## FSubtitleDecoderOutputTX3G::GetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 216 · function

```
FTimespan FSubtitleDecoderOutputTX3G::GetDuration() const
```

AST · строки 216–219

```
218 Возвращает Duration
```

<a id="sym-449053"></a>

## FSubtitleDecoderOutputTX3G::GetFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 221 · function

```
const FString & FSubtitleDecoderOutputTX3G::GetFormat() const
```

Границы Ctags · строки 221–225

```
223 Объявляет — static FString Format(TEXT("tx3g"));
224 Возвращает Format
```

<a id="sym-449054"></a>

## FSubtitleDecoderOutputTX3G::GetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 226 · function

```
const FString & FSubtitleDecoderOutputTX3G::GetID() const
```

Границы Ctags · строки 226–229

```
228 Возвращает ID
```

<a id="sym-449055"></a>

## FElectraSubtitleDecoderTX3G::FElectraSubtitleDecoderTX3G

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 240 · function

```
FElectraSubtitleDecoderTX3G::FElectraSubtitleDecoderTX3G()
```

AST · строки 240–242

```
241 Пустое тело функции.
```

<a id="sym-449056"></a>

## FElectraSubtitleDecoderTX3G::~FElectraSubtitleDecoderTX3G

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 244 · function

```
FElectraSubtitleDecoderTX3G::~FElectraSubtitleDecoderTX3G()
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-449057"></a>

## FElectraSubtitleDecoderTX3G::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 248 · function

```
bool FElectraSubtitleDecoderTX3G::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 248–323

```
250 Операция — #define RETURN_IF_ERROR(expr) \ if (!expr) \ { \ UE_LOGF(LogElectraSubtitles, Error, "Not enough CSD bytes to parse TX3G text sample entry"); \ return false; \ } \
259 Записывает в Width значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTX3GUtils::OptionKeys::Width).SafeGetInt64(0)
260 Записывает в Height значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTX3GUtils::OptionKeys::Height).SafeGetInt64(0)
261 Записывает в TranslationX значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTX3GUtils::OptionKeys::OffsetX).SafeGetInt64(0)
262 Записывает в TranslationY значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTX3GUtils::OptionKeys::OffsetY).SafeGetInt64(0)
263 Записывает в Timescale значение (uint32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTX3GUtils::OptionKeys::Timescale).SafeGetInt64(0)
265 Объявляет — ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4 r(InCSD);
270 Вызывает RETURN_IF_ERROR(r.ReadBytes(nullptr, 6))
271 Вызывает RETURN_IF_ERROR(r.Read(DataReferenceIndex))
273 Вызывает RETURN_IF_ERROR(r.Read(DisplayFlags))
274 Вызывает RETURN_IF_ERROR(r.Read(HorizontalJustification))
275 Вызывает RETURN_IF_ERROR(r.Read(VerticalJustification))
276 Вызывает RETURN_IF_ERROR(r.ReadBytes(BackgroundColorRGBA, 4))
279 Вызывает RETURN_IF_ERROR(r.Read(BoxRecord.Top))
280 Вызывает RETURN_IF_ERROR(r.Read(BoxRecord.Left))
281 Вызывает RETURN_IF_ERROR(r.Read(BoxRecord.Bottom))
282 Вызывает RETURN_IF_ERROR(r.Read(BoxRecord.Right))
285 Вызывает RETURN_IF_ERROR(r.Read(StyleRecord.StartChar))
286 Вызывает RETURN_IF_ERROR(r.Read(StyleRecord.EndChar))
287 Вызывает RETURN_IF_ERROR(r.Read(StyleRecord.FontID))
288 Вызывает RETURN_IF_ERROR(r.Read(StyleRecord.FaceStyleFlags))
289 Вызывает RETURN_IF_ERROR(r.Read(StyleRecord.FontSize))
290 Вызывает RETURN_IF_ERROR(r.ReadBytes(StyleRecord.TextColorRGBA, 4))
294 Объявляет — uint8 TempFTAB[8];
295 Вызывает RETURN_IF_ERROR(r.ReadBytes(TempFTAB, 8))
296 Если (TempFTAB[4] != 'f' || TempFTAB[5] != 't' || TempFTAB[6] != 'a' || TempFTAB[7] != 'b')
298   Вызывает UE_LOGF(LogElectraSubtitles, Error, "TX3G CSD is missing the ftab box!")
299   Возвращает false
303 Объявляет — uint16 EntryCount;
304 Вызывает RETURN_IF_ERROR(r.Read(EntryCount))
305 Вызывает FontRecords.Reserve(EntryCount)
306 Цикл — for(int32 nEntry=0; nEntry<EntryCount; ++nEntry)
308   Объявляет — FFontRecord& fr = FontRecords.AddDefaulted_GetRef();
309   Вызывает RETURN_IF_ERROR(r.Read(fr.FontID))
310   Объявляет — uint8 FontNameLength;
311   Вызывает RETURN_IF_ERROR(r.Read(FontNameLength))
312   Если (FontNameLength)
314     Если (!r.ReadString(fr.FontName, FontNameLength))
316       Возвращает false
321 Операция — #undef RETURN_IF_ERROR
322 Возвращает true
```

<a id="sym-449058"></a>

## FElectraSubtitleDecoderTX3G::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 325 · function

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderTX3G::GetParsedSubtitleReceiveDelegate()
```

Границы Ctags · строки 325–328

```
327 Возвращает ParsedSubtitleDelegate
```

<a id="sym-449059"></a>

## FElectraSubtitleDecoderTX3G::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 330 · function

```
Electra::FTimeValue FElectraSubtitleDecoderTX3G::GetStreamedDeliveryTimeOffset()
```

Возвращает результат Electra::FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает Electra::FTimeValue::GetZero()
```

<a id="sym-449060"></a>

## FElectraSubtitleDecoderTX3G::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 335 · function

```
void FElectraSubtitleDecoderTX3G::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 335–475

```
337 Операция — #define RETURN_IF_ERROR(expr) \ if (!expr) \ { \ UE_LOGF(LogElectraSubtitles, Error, "Bad TX3G text sample, ignoring."); \ return; \ } \
344 Объявляет — ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4 r(InData);
347 Объявляет — FSubtitleEntry Sub;
349 Записывает в Sub.Box значение BoxRecord
351 Объявляет — uint16 TextLen;
352 Вызывает RETURN_IF_ERROR(r.Read(TextLen))
353 Если (TextLen)
355   Если (r.ReadString(Sub.Text, TextLen))
358     Цикл с условием — while(r.GetNumBytesRemaining() > 0)
360       Объявляет — uint32 BoxLen, BoxType;
361       Если (!r.Read(BoxLen) || !r.Read(BoxType))
363         Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad TX3G text sample formatting box, ignoring.")
364         Выходит из ближайшего цикла или switch — break;
366       Если (BoxLen < 8 || (int32)(BoxLen-8 )> r.GetNumBytesRemaining())
368         Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad TX3G text sample formatting box, ignoring.")
369         Выходит из ближайшего цикла или switch — break;
371       Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_styl)
373         Объявляет — uint16 NumStyleRecords;
374         Вызывает RETURN_IF_ERROR(r.Read(NumStyleRecords))
375         Цикл — for(int32 i=0; i<NumStyleRecords; ++i)
377           Объявляет — FStyleRecord sr;
378           Вызывает RETURN_IF_ERROR(r.Read(sr.StartChar))
379           Вызывает RETURN_IF_ERROR(r.Read(sr.EndChar))
380           Вызывает RETURN_IF_ERROR(r.Read(sr.FontID))
381           Вызывает RETURN_IF_ERROR(r.Read(sr.FaceStyleFlags))
382           Вызывает RETURN_IF_ERROR(r.Read(sr.FontSize))
383           Вызывает RETURN_IF_ERROR(r.ReadBytes(sr.TextColorRGBA, 4))
384           Вызывает Sub.Styles.Emplace(MoveTemp(sr))
387       Иначе
387         Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_hlit)
389           Объявляет — FHighlight hl;
390           Вызывает RETURN_IF_ERROR(r.Read(hl.StartCharOffset))
391           Вызывает RETURN_IF_ERROR(r.Read(hl.EndCharOffset))
392           Вызывает Sub.Highlights.Emplace(MoveTemp(hl))
394         Иначе
394           Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_hclr)
396             Объявляет — FHighlightColor hc;
397             Вызывает RETURN_IF_ERROR(r.ReadBytes(hc.TextColorRGBA, 4))
398             Вызывает Sub.HighlightColor.Emplace(MoveTemp(hc))
400           Иначе
400             Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_krok)
402               Объявляет — FTextKaraoke kr;
403               Вызывает RETURN_IF_ERROR(r.Read(kr.HighlightStartTime))
404               Объявляет — uint16 NumEntries;
405               Вызывает RETURN_IF_ERROR(r.Read(NumEntries))
406               Вызывает kr.Entries.Reserve(NumEntries)
407               Цикл — for(int32 i=0; i<NumEntries; ++i)
409                 Объявляет — FTextKaraoke::FEntry& e=kr.Entries.AddDefaulted_GetRef();
410                 Вызывает RETURN_IF_ERROR(r.Read(e.HightlightEndTime))
411                 Вызывает RETURN_IF_ERROR(r.Read(e.StartCharOffset))
412                 Вызывает RETURN_IF_ERROR(r.Read(e.EndCharOffset))
414               Вызывает Sub.Karaoke.Emplace(MoveTemp(kr))
416             Иначе
416               Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_dlay)
418                 Вызывает RETURN_IF_ERROR(r.Read(Sub.ScrollDelay.ScrollDelay))
420               Иначе
420                 Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_href)
422                   Объявляет — uint8 Len;
423                   Объявляет — FHyperText ht;
424                   Вызывает RETURN_IF_ERROR(r.Read(ht.StartCharOffset))
425                   Вызывает RETURN_IF_ERROR(r.Read(ht.EndCharOffset))
426                   Вызывает RETURN_IF_ERROR(r.Read(Len))
427                   Вызывает RETURN_IF_ERROR(r.ReadString(ht.URL, Len))
428                   Вызывает RETURN_IF_ERROR(r.Read(Len))
429                   Вызывает RETURN_IF_ERROR(r.ReadString(ht.AltString, Len))
430                   Вызывает Sub.HyperTexts.Emplace(MoveTemp(ht))
432                 Иначе
432                   Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_tbox)
434                     Вызывает RETURN_IF_ERROR(r.Read(Sub.Box.Top))
435                     Вызывает RETURN_IF_ERROR(r.Read(Sub.Box.Left))
436                     Вызывает RETURN_IF_ERROR(r.Read(Sub.Box.Bottom))
437                     Вызывает RETURN_IF_ERROR(r.Read(Sub.Box.Right))
439                   Иначе
439                     Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_blnk)
441                       Объявляет — FBlink bk;
442                       Вызывает RETURN_IF_ERROR(r.Read(bk.StartCharOffset))
443                       Вызывает RETURN_IF_ERROR(r.Read(bk.EndCharOffset))
444                       Вызывает Sub.Blinks.Emplace(MoveTemp(bk))
446                     Иначе
446                       Если (BoxType == ElectraSubtitleDecoderTX3GUtils::FDataReaderMP4::BoxType_twrp)
448                         Объявляет — FTextWrap wr;
449                         Вызывает RETURN_IF_ERROR(r.Read(wr.WrapFlag))
450                         Вызывает Sub.TextWrap.Emplace(MoveTemp(wr))
452                       Иначе
454                         Если (!r.ReadBytes(nullptr, BoxLen - 8))
456                           Выходит из ближайшего цикла или switch — break;
462 Иначе
467 Объявляет — TSharedPtr<FSubtitleDecoderOutputTX3G, ESPMode::ThreadSafe> Out = MakeShared<FSubtitleDecoderOutputTX3G, ESPMode::ThreadSafe>();
468 Вызывает Out->SetTimestamp(InAbsoluteTimestamp)
469 Вызывает Out->SetDuration(InDuration)
470 Вызывает Out->SetText(Sub.Text)
471 Вызывает Out->SetID(LexToString(++NextID))
472 Вызывает ParsedSubtitleDelegate.Broadcast(Out)
474 Операция — #undef RETURN_IF_ERROR
```

<a id="sym-449061"></a>

## FElectraSubtitleDecoderTX3G::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 477 · function

```
void FElectraSubtitleDecoderTX3G::SignalStreamedSubtitleEOD()
```

AST · строки 477–479

```
478 Пустое тело функции.
```

<a id="sym-449062"></a>

## FElectraSubtitleDecoderTX3G::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 481 · function

```
void FElectraSubtitleDecoderTX3G::Flush()
```

AST · строки 481–483

```
482 Пустое тело функции.
```

<a id="sym-449063"></a>

## FElectraSubtitleDecoderTX3G::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 485 · function

```
void FElectraSubtitleDecoderTX3G::Start()
```

AST · строки 485–487

```
486 Пустое тело функции.
```

<a id="sym-449064"></a>

## FElectraSubtitleDecoderTX3G::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 489 · function

```
void FElectraSubtitleDecoderTX3G::Stop()
```

AST · строки 489–491

```
490 Пустое тело функции.
```

<a id="sym-449065"></a>

## FElectraSubtitleDecoderTX3G::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.cpp, строка 493 · function

```
void FElectraSubtitleDecoderTX3G::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

AST · строки 493–495

```
494 Пустое тело функции.
```

<a id="sym-449066"></a>

## FElectraSubtitleDecoderTX3G::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 15 · prototype

```
void FElectraSubtitleDecoderTX3G::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

[Разбор связанной реализации](symbols-0450.md#sym-449042)

<a id="sym-449067"></a>

## FElectraSubtitleDecoderTX3G::FElectraSubtitleDecoderTX3G

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 17 · prototype

```
FElectraSubtitleDecoderTX3G::FElectraSubtitleDecoderTX3G()
```

[Разбор связанной реализации](symbols-0450.md#sym-449055)

<a id="sym-449068"></a>

## FElectraSubtitleDecoderTX3G::~FElectraSubtitleDecoderTX3G

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 19 · prototype

```
FElectraSubtitleDecoderTX3G::~FElectraSubtitleDecoderTX3G()
```

[Разбор связанной реализации](symbols-0450.md#sym-449056)

<a id="sym-449069"></a>

## FElectraSubtitleDecoderTX3G::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 24 · prototype

```
bool FElectraSubtitleDecoderTX3G::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0450.md#sym-449057)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IElectraSubtitleDecoder
```

<a id="sym-449070"></a>

## FElectraSubtitleDecoderTX3G::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 25 · prototype

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderTX3G::GetParsedSubtitleReceiveDelegate()
```

[Разбор связанной реализации](symbols-0450.md#sym-449058)

<a id="sym-449071"></a>

## FElectraSubtitleDecoderTX3G::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 26 · prototype

```
Electra::FTimeValue FElectraSubtitleDecoderTX3G::GetStreamedDeliveryTimeOffset()
```

[Разбор связанной реализации](symbols-0450.md#sym-449059)

<a id="sym-449072"></a>

## FElectraSubtitleDecoderTX3G::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 27 · prototype

```
void FElectraSubtitleDecoderTX3G::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0450.md#sym-449060)

<a id="sym-449073"></a>

## FElectraSubtitleDecoderTX3G::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 28 · prototype

```
void FElectraSubtitleDecoderTX3G::SignalStreamedSubtitleEOD()
```

[Разбор связанной реализации](symbols-0450.md#sym-449061)

<a id="sym-449074"></a>

## FElectraSubtitleDecoderTX3G::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 29 · prototype

```
void FElectraSubtitleDecoderTX3G::Flush()
```

[Разбор связанной реализации](symbols-0450.md#sym-449062)

<a id="sym-449075"></a>

## FElectraSubtitleDecoderTX3G::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 30 · prototype

```
void FElectraSubtitleDecoderTX3G::Start()
```

[Разбор связанной реализации](symbols-0450.md#sym-449063)

<a id="sym-449076"></a>

## FElectraSubtitleDecoderTX3G::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 31 · prototype

```
void FElectraSubtitleDecoderTX3G::Stop()
```

[Разбор связанной реализации](symbols-0450.md#sym-449064)

<a id="sym-449077"></a>

## FElectraSubtitleDecoderTX3G::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/tx3g/ElectraSubtitleDecoder_TX3G.h, строка 32 · prototype

```
void FElectraSubtitleDecoderTX3G::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

[Разбор связанной реализации](symbols-0450.md#sym-449065)

<a id="sym-449078"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 24 · function

```
uint8 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint8 value)
```

AST · строки 24–24

```
24 Возвращает value
```

<a id="sym-449079"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 25 · function

```
int8 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int8 value)
```

AST · строки 25–25

```
25 Возвращает value
```

<a id="sym-449080"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 26 · function

```
uint16 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint16 value)
```

AST · строки 26–26

```
26 Возвращает value
```

<a id="sym-449081"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 27 · function

```
int16 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int16 value)
```

AST · строки 27–27

```
27 Возвращает value
```

<a id="sym-449082"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 28 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int32 value)
```

AST · строки 28–28

```
28 Возвращает value
```

<a id="sym-449083"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 29 · function

```
uint32 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint32 value)
```

AST · строки 29–29

```
29 Возвращает value
```

<a id="sym-449084"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 30 · function

```
int64 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int64 value)
```

AST · строки 30–30

```
30 Возвращает value
```

<a id="sym-449085"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 31 · function

```
uint64 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint64 value)
```

AST · строки 31–31

```
31 Возвращает value
```

<a id="sym-449086"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 33 · function

```
uint16 ElectraSubtitleDecoderWVTTUtils::EndianSwap(uint16 value)
```

AST · строки 33–33

```
33 Возвращает (value >> 8) | (value << 8)
```

<a id="sym-449087"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 34 · function

```
int16 ElectraSubtitleDecoderWVTTUtils::EndianSwap(int16 value)
```

AST · строки 34–34

```
34 Возвращает int16(EndianSwap(uint16(value)))
```

<a id="sym-449088"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 35 · function

```
uint32 ElectraSubtitleDecoderWVTTUtils::EndianSwap(uint32 value)
```

AST · строки 35–35

```
35 Возвращает (value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24)
```

<a id="sym-449089"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 36 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::EndianSwap(int32 value)
```

AST · строки 36–36

```
36 Возвращает int32(EndianSwap(uint32(value)))
```

<a id="sym-449090"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 37 · function

```
uint64 ElectraSubtitleDecoderWVTTUtils::EndianSwap(uint64 value)
```

AST · строки 37–37

```
37 Возвращает (uint64(EndianSwap(uint32(value & 0xffffffffU))) << 32) | uint64(EndianSwap(uint32(value >> 32)))
```

<a id="sym-449091"></a>

## ElectraSubtitleDecoderWVTTUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 38 · function

```
int64 ElectraSubtitleDecoderWVTTUtils::EndianSwap(int64 value)
```

AST · строки 38–38

```
38 Возвращает int64(EndianSwap(uint64(value)))
```

<a id="sym-449092"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 39 · function

```
uint8 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint8 value)
```

AST · строки 39–39

```
39 Возвращает value
```

<a id="sym-449093"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 40 · function

```
int8 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int8 value)
```

AST · строки 40–40

```
40 Возвращает value
```

<a id="sym-449094"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 41 · function

```
uint16 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает EndianSwap(value)
```

<a id="sym-449095"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 42 · function

```
int16 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает EndianSwap(value)
```

<a id="sym-449096"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 43 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает EndianSwap(value)
```

<a id="sym-449097"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 44 · function

```
uint32 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает EndianSwap(value)
```

<a id="sym-449098"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 45 · function

```
int64 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(int64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает EndianSwap(value)
```

<a id="sym-449099"></a>

## ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 46 · function

```
uint64 ElectraSubtitleDecoderWVTTUtils::GetFromBigEndian(uint64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает EndianSwap(value)
```

<a id="sym-449100"></a>

## ElectraSubtitleDecoderWVTTUtils::ValueFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 50 · function

```
T ElectraSubtitleDecoderWVTTUtils::ValueFromBigEndian(const T value)
```

Возвращает результат GetFromBigEndian с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetFromBigEndian(value)
```

<a id="sym-449101"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::FDataReaderMP4

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 59 · function

```
ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::FDataReaderMP4(const TArray<uint8> & InDataBufferToReadFrom)
```

AST · строки 59–60

```
59 Инициализирует — : DataBufferRef(InDataBufferToReadFrom)
60 Пустое тело функции.
```

<a id="sym-449102"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::GetCurrentOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 62 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::GetCurrentOffset() const
```

AST · строки 62–63

```
63 Возвращает CurrentOffset
```

<a id="sym-449103"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::GetNumBytesRemaining

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 65 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::GetNumBytesRemaining() const
```

AST · строки 65–66

```
66 Возвращает DataBufferRef.Num() - GetCurrentOffset()
```

<a id="sym-449104"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::Read

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 69 · function

```
bool ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::Read(T & value)
```

AST · строки 69–79

```
71 Объявляет — T Temp = 0;
72 Объявляет — int64 NumRead = ReadData(&Temp, sizeof(T));
73 Если (NumRead == sizeof(T))
75   Записывает в value значение ElectraSubtitleDecoderWVTTUtils::ValueFromBigEndian(Temp)
76   Возвращает true
78 Возвращает false
```

<a id="sym-449105"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadString

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 81 · function

```
bool ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadString(FString & OutString,uint16 NumBytes)
```

AST · строки 81–103

```
83 Вызывает OutString.Empty()
84 Если (NumBytes == 0)
86   Возвращает true
88 Объявляет — TArray<uint8> Buf;
89 Вызывает Buf.AddUninitialized(NumBytes)
90 Если (ReadBytes(Buf.GetData(), NumBytes))
93   Если (NumBytes >= 2 && ((Buf[0] == 0xff && Buf[1] == 0xfe) || (Buf[0] == 0xfe && Buf[1] == 0xff)))
95     Вызывает UE_LOGF(LogElectraSubtitles, Error, "WVTT uses UTF16 which is not supported")
96     Возвращает false
98   Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)Buf.GetData(), NumBytes);
99   Записывает в OutString значение FString::ConstructFromPtrSize(cnv.Get(), cnv.Length())
100   Возвращает true
102 Возвращает false
```

<a id="sym-449106"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadBytes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 105 · function

```
bool ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadBytes(void * Buffer,int32 NumBytes)
```

AST · строки 105–109

```
107 Объявляет — int32 NumRead = ReadData(Buffer, NumBytes);
108 Возвращает NumRead == NumBytes
```

<a id="sym-449107"></a>

## ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 124 · function

```
int32 ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::ReadData(void * IntoBuffer,int32 NumBytesToRead)
```

AST · строки 124–141

```
126 Если (NumBytesToRead == 0)
128   Возвращает 0
130 Объявляет — int32 NumAvail = DataBufferRef.Num() - CurrentOffset;
131 Если (NumAvail >= NumBytesToRead)
133   Если (IntoBuffer)
135     Вызывает FMemory::Memcpy(IntoBuffer, DataBufferRef.GetData() + CurrentOffset, NumBytesToRead)
137   Обновляет CurrentOffset операцией += с NumBytesToRead
138   Возвращает NumBytesToRead
140 Возвращает -1
```

<a id="sym-449108"></a>

## FElectraSubtitleDecoderFactoryWVTT::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 154 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryWVTT::CreateDecoder(const FString & SubtitleCodecName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449110)

<a id="sym-449109"></a>

## FElectraSubtitleDecoderWVTT::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 158 · function

```
void FElectraSubtitleDecoderWVTT::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

AST · строки 158–167

```
160 Объявляет — static FElectraSubtitleDecoderFactoryWVTT Factory;
161 Объявляет — TArray<IElectraSubtitleDecoderFactoryRegistry::FCodecInfo> CodecInfos { { FString(TEXT("wvtt")), 0}, // codec { FString(TEXT("text/vtt")), 0} // mimetype };
166 Вызывает InRegistry.AddDecoderFactory(CodecInfos, &Factory)
```

<a id="sym-449110"></a>

## FElectraSubtitleDecoderFactoryWVTT::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 170 · function

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryWVTT::CreateDecoder(const FString & SubtitleCodecName)
```

AST · строки 170–173

```
172 Возвращает MakeShared<FElectraSubtitleDecoderWVTT, ESPMode::ThreadSafe>()
```

<a id="sym-449111"></a>

## FSubtitleDecoderOutputWVTT::~FSubtitleDecoderOutputWVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 183 · prototype

```
FSubtitleDecoderOutputWVTT::~FSubtitleDecoderOutputWVTT()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449112"></a>

## FSubtitleDecoderOutputWVTT::SetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 185 · function

```
void FSubtitleDecoderOutputWVTT::SetText(const FString & InText)
```

AST · строки 185–190

```
187 Объявляет — FTCHARToUTF8 Converted(*InText);
188 Вызывает TextAsArray.Empty()
189 Вызывает TextAsArray.Append(reinterpret_cast<const uint8*>(Converted.Get()), Converted.Length())
```

<a id="sym-449113"></a>

## FSubtitleDecoderOutputWVTT::SetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 192 · function

```
void FSubtitleDecoderOutputWVTT::SetDuration(const Electra::FTimeValue & InDuration)
```

AST · строки 192–195

```
194 Записывает в Duration значение InDuration.GetAsTimespan()
```

<a id="sym-449114"></a>

## FSubtitleDecoderOutputWVTT::SetTimestamp

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 197 · function

```
void FSubtitleDecoderOutputWVTT::SetTimestamp(const Electra::FTimeValue & InTimestamp)
```

AST · строки 197–201

```
199 Записывает в Timestamp.Time значение InTimestamp.GetAsTimespan()
200 Записывает в Timestamp.SequenceIndex значение InTimestamp.GetSequenceIndex()
```

<a id="sym-449115"></a>

## FSubtitleDecoderOutputWVTT::SetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 203 · function

```
void FSubtitleDecoderOutputWVTT::SetID(const FString & InID,bool bInIsGeneratedID)
```

AST · строки 203–207

```
205 Записывает в ID значение InID
206 Записывает в bIsGeneratedID значение bInIsGeneratedID
```

<a id="sym-449116"></a>

## FSubtitleDecoderOutputWVTT::GetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 209 · function

```
const TArray<uint8> & FSubtitleDecoderOutputWVTT::GetData()
```

Границы Ctags · строки 209–212

```
211 Возвращает TextAsArray
```

<a id="sym-449117"></a>

## FSubtitleDecoderOutputWVTT::GetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 214 · function

```
FDecoderTimeStamp FSubtitleDecoderOutputWVTT::GetTime() const
```

AST · строки 214–217

```
216 Возвращает Timestamp
```

<a id="sym-449118"></a>

## FSubtitleDecoderOutputWVTT::SetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 219 · function

```
void FSubtitleDecoderOutputWVTT::SetTime(FDecoderTimeStamp & InTime)
```

Выполняет присваивание Timestamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в Timestamp значение InTime
```

<a id="sym-449119"></a>

## FSubtitleDecoderOutputWVTT::GetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 224 · function

```
FTimespan FSubtitleDecoderOutputWVTT::GetDuration() const
```

AST · строки 224–227

```
226 Возвращает Duration
```

<a id="sym-449120"></a>

## FSubtitleDecoderOutputWVTT::GetFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 229 · function

```
const FString & FSubtitleDecoderOutputWVTT::GetFormat() const
```

Границы Ctags · строки 229–233

```
231 Объявляет — static FString Format(TEXT("wvtt"));
232 Возвращает Format
```

<a id="sym-449121"></a>

## FSubtitleDecoderOutputWVTT::GetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 234 · function

```
const FString & FSubtitleDecoderOutputWVTT::GetID() const
```

Границы Ctags · строки 234–237

```
236 Возвращает ID
```

<a id="sym-449122"></a>

## FSubtitleDecoderOutputWVTT::operator ==

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 239 · function

```
bool FSubtitleDecoderOutputWVTT::operator ==(const FSubtitleDecoderOutputWVTT & Other) const
```

AST · строки 239–244

```
241 Возвращает Timestamp.Time == Other.Timestamp.Time && (bIsGeneratedID || Other.bIsGeneratedID || ID.Equals(Other.ID)) && Duration == Other.Duration && TextAsArray == Other.TextAsArray
```

<a id="sym-449123"></a>

## FSubtitleDecoderOutputWVTT::operator !=

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 246 · function

```
bool FSubtitleDecoderOutputWVTT::operator !=(const FSubtitleDecoderOutputWVTT & Other) const
```

AST с фрагментами · строки 246–249

```
248 Возвращает !(this->operator==(Other))
```

<a id="sym-449124"></a>

## FElectraSubtitleDecoderWVTT::FElectraSubtitleDecoderWVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 261 · function

```
FElectraSubtitleDecoderWVTT::FElectraSubtitleDecoderWVTT()
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-449125"></a>

## FElectraSubtitleDecoderWVTT::~FElectraSubtitleDecoderWVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 265 · function

```
FElectraSubtitleDecoderWVTT::~FElectraSubtitleDecoderWVTT()
```

AST · строки 265–267

```
266 Пустое тело функции.
```

<a id="sym-449126"></a>

## FElectraSubtitleDecoderWVTT::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 269 · function

```
bool FElectraSubtitleDecoderWVTT::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 269–344

```
272 Объявляет — bool bIsSideloaded = InCSD.IsEmpty();
274 Объявляет — bool bIsRaw = (InCSD.Num() >= 6 && InCSD[0] == 0x57 && InCSD[1] == 0x45 && InCSD[2] == 0x42 && InCSD[3] == 0x56 && InCSD[4] == 0x54 && InCSD[5] == 0x54) || (InCSD.Num() >= 9 && InCSD[0] == 0xef && InCSD[1] == 0xbb && InCSD[2] == 0xbf && InCSD[3] == 0x57 && InCSD[4] == 0x45 && InCSD[5] == 0x42 && InCSD[6] == 0x56 && InCSD[7] == 0x54 && InCSD[8] == 0x54);
276 Если (bIsSideloaded || bIsRaw)
278   Записывает в bNeedsParsing значение true
280 Иначе
282   Операция — #define RETURN_IF_ERROR(expr) \ if (!expr) \ { \ UE_LOGF(LogElectraSubtitles, Error, "Not enough CSD bytes to parse WVTT text sample entry"); \ return false; \ }
288   Объявляет — ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4 r(InCSD);
289   Объявляет — FString Configuration;
290   Объявляет — FString Label;
294   Вызывает RETURN_IF_ERROR(r.ReadBytes(nullptr, 6))
295   Объявляет — uint16 DataReferenceIndex = 0;
296   Вызывает RETURN_IF_ERROR(r.Read(DataReferenceIndex))
301   Цикл с условием — while(r.GetNumBytesRemaining() > 0)
303     Объявляет — uint32 BoxLen, BoxType;
304     Если (!r.Read(BoxLen) || !r.Read(BoxType))
306       Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT box in CSD, ignoring.")
307       Выходит из ближайшего цикла или switch — break;
309     Если (BoxLen < 8 || (int32)(BoxLen-8 )> r.GetNumBytesRemaining())
311       Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT box in CSD, ignoring.")
312       Выходит из ближайшего цикла или switch — break;
315     Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vttC)
317       Вызывает RETURN_IF_ERROR(r.ReadString(Configuration, BoxLen - 8))
319     Иначе
319       Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vlab)
321         Вызывает RETURN_IF_ERROR(r.ReadString(Label, BoxLen - 8))
323       Иначе
326         Если (!r.ReadBytes(nullptr, BoxLen - 8))
328           Выходит из ближайшего цикла или switch — break;
334   Если (Configuration.IsEmpty() || !Configuration.StartsWith(TEXT("WEBVTT")))
336     Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT configuration box 'vttC'!")
337     Возвращает false
339   Операция — #undef RETURN_IF_ERROR
342 Записывает в bSendEmptySubtitleDuringGaps значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderWVTTUtils::OptionKeys::SendEmptySubtitleDuringGaps).SafeGetBool()
343 Возвращает true
```

<a id="sym-449127"></a>

## FElectraSubtitleDecoderWVTT::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 346 · function

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderWVTT::GetParsedSubtitleReceiveDelegate()
```

Границы Ctags · строки 346–349

```
348 Возвращает ParsedSubtitleDelegate
```

<a id="sym-449128"></a>

## FElectraSubtitleDecoderWVTT::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 351 · function

```
Electra::FTimeValue FElectraSubtitleDecoderWVTT::GetStreamedDeliveryTimeOffset()
```

Возвращает результат Electra::FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает Electra::FTimeValue::GetZero()
```

<a id="sym-449129"></a>

## FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 356 · function

```
void FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 356–551

```
358 Если (bNeedsParsing)
361   Объявляет — FScopeLock lock(&ParsedTimerangeLock);
362   Цикл — for(int32 i=0; i<ParsedTimeranges.Num(); ++i)
364     Если (ParsedTimeranges[i]->SourceID.Equals(InAdditionalInfo.GetValue(ElectraSubtitleDecoderWVTTUtils::OptionKeys::SourceID).SafeGetFString()) && ParsedTimeranges[i]->AbsoluteStartTime == InAbsoluteTimestamp && ParsedTimeranges[i]->Duration == InDuration)
370       Вызывает ParsedTimeranges[i]->AbsoluteStartTime.SetSequenceIndex(InAbsoluteTimestamp.GetSequenceIndex())
371       Завершает вызов без значения
374   Вызывает lock.Unlock()
376   Объявляет — TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe> ParsedTimerange = MakeShared<FParsedTimerange, ESPMode::ThreadSafe>();
377   Записывает в ParsedTimerange->Parser значение ElectraWebVTTParser::IWebVTTParser::Create()
378   Записывает в ParsedTimerange->AbsoluteStartTime значение InAbsoluteTimestamp
379   Записывает в ParsedTimerange->Duration значение InDuration
380   Записывает в ParsedTimerange->SourceID значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderWVTTUtils::OptionKeys::SourceID).SafeGetFString()
381   Объявляет — Electra::FParamDict noOpts;
382   Если (ParsedTimerange->Parser->ParseWebVTT(InData, noOpts))
384     Объявляет — FScopeLock lock2(&ParsedTimerangeLock);
385     Вызывает ParsedTimeranges.Emplace(MoveTemp(ParsedTimerange))
386     Вызывает ParsedTimeranges.Sort([](const TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe>& a, const TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe>& b){ return a->AbsoluteStartTime < b->AbsoluteStartTime;})
389     Записывает в NextEvaluationAt значение FTimespan::MinValue()
391   Иначе
393     Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WebVTT document, ignoring.")
394     Завершает вызов без значения
397 Иначе
399   Операция — #define RETURN_IF_ERROR(expr) \ if (!expr) \ { \ UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT text sample box, ignoring."); \ return; \ }
406   Объявляет — ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4 r(InData);
408   Операция — struct FSubtitleEntry { FString Text; TOptional<int32> SourceID; TOptional<FString> CurrentTime; TOptional<FString> ID; TOptional<FString> Settings; bool bIsAdditionalCue = false; }
419   Объявляет — TArray<FSubtitleEntry> Subtitles;
421   Объявляет — FSubtitleEntry Sub;
423   Объявляет — bool bInsideCue = false;
424   Цикл с условием — while(r.GetNumBytesRemaining() > 0)
426     Объявляет — uint32 BoxLen, BoxType;
427     Если (!r.Read(BoxLen) || !r.Read(BoxType))
429       Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT text sample box, ignoring.")
430       Выходит из ближайшего цикла или switch — break;
432     Если (BoxLen < 8 || (int32)(BoxLen-8 )> r.GetNumBytesRemaining())
434       Вызывает UE_LOGF(LogElectraSubtitles, Error, "Bad WVTT text sample box, ignoring.")
435       Выходит из ближайшего цикла или switch — break;
439     Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vtte)
441       Если (bInsideCue)
443         Вызывает Subtitles.Emplace(MoveTemp(Sub))
445       Записывает в bInsideCue значение true
448       Выходит из ближайшего цикла или switch — break;
451     Иначе
451       Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vtta)
453         Если (bInsideCue)
455           Вызывает Subtitles.Emplace(MoveTemp(Sub))
457         Записывает в bInsideCue значение true
458         Записывает в Sub.bIsAdditionalCue значение true
459         Вызывает RETURN_IF_ERROR(r.ReadString(Sub.Text, BoxLen - 8))
462       Иначе
462         Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vttc)
464           Если (bInsideCue)
466             Вызывает Subtitles.Emplace(MoveTemp(Sub))
468           Записывает в bInsideCue значение true
470         Иначе
470           Если (bInsideCue)
473             Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_vsid)
475               Объявляет — int32 source_ID;
476               Вызывает RETURN_IF_ERROR(r.Read(source_ID))
477               Записывает в Sub.SourceID значение source_ID
480             Иначе
480               Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_ctim)
482                 Объявляет — FString s;
483                 Вызывает RETURN_IF_ERROR(r.ReadString(s, BoxLen - 8))
484                 Записывает в Sub.CurrentTime значение s
487               Иначе
487                 Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_iden)
489                   Объявляет — FString s;
490                   Вызывает RETURN_IF_ERROR(r.ReadString(s, BoxLen - 8))
491                   Записывает в Sub.ID значение s
494                 Иначе
494                   Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_sttg)
496                     Объявляет — FString s;
497                     Вызывает RETURN_IF_ERROR(r.ReadString(s, BoxLen - 8))
498                     Записывает в Sub.Settings значение s
501                   Иначе
501                     Если (BoxType == ElectraSubtitleDecoderWVTTUtils::FDataReaderMP4::BoxType_payl)
503                       Вызывает RETURN_IF_ERROR(r.ReadString(Sub.Text, BoxLen - 8))
505                       Цикл с условием — while(!Sub.Text.IsEmpty() && (Sub.Text[Sub.Text.Len()-1] == TCHAR('\n') || Sub.Text[Sub.Text.Len()-1] == TCHAR('\r')))
507                         Вызывает Sub.Text.LeftChopInline(1)
511                     Иначе
511                       Если (!r.ReadBytes(nullptr, BoxLen - 8))
513                         Выходит из ближайшего цикла или switch — break;
517           Иначе
517             Если (!r.ReadBytes(nullptr, BoxLen - 8))
519               Выходит из ближайшего цикла или switch — break;
523   Если (bInsideCue)
525     Вызывает Subtitles.Emplace(MoveTemp(Sub))
528   Перебор — for(auto &Cue : Subtitles)
530     Если (!Cue.bIsAdditionalCue)
532       Объявляет — TSharedPtr<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe> Out = MakeShared<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe>();
533       Вызывает Out->SetTimestamp(InAbsoluteTimestamp)
534       Вызывает Out->SetDuration(InDuration)
536       Вызывает Out->SetText(ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType(Cue.Text, ElectraWebVTTParser::IWebVTTParser::EWebVTTType::Subtitle))
537       Если (Cue.ID.IsSet())
539         Вызывает Out->SetID(Cue.ID.GetValue(), false)
541       Иначе
543         Вызывает Out->SetID(FString::Printf(TEXT("<%u>"), ++NextID), true)
545       Вызывает ParsedSubtitleDelegate.Broadcast(Out)
549   Операция — #undef RETURN_IF_ERROR
```

<a id="sym-449130"></a>

## FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData::__anoncc829c960102

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 386 · function

```
FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData::__anoncc829c960102(const TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe>& a, const TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe>& b)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает a->AbsoluteStartTime < b->AbsoluteStartTime
```

<a id="sym-449131"></a>

## FElectraSubtitleDecoderWVTT::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 553 · function

```
void FElectraSubtitleDecoderWVTT::SignalStreamedSubtitleEOD()
```

AST · строки 553–555

```
554 Пустое тело функции.
```

<a id="sym-449132"></a>

## FElectraSubtitleDecoderWVTT::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 557 · function

```
void FElectraSubtitleDecoderWVTT::Flush()
```

AST · строки 557–564

```
559 Объявляет — FScopeLock lock(&ParsedTimerangeLock);
560 Записывает в NextEvaluationAt значение FTimespan::MinValue()
561 Вызывает LastSentSubtitle.Reset()
562 Вызывает LastPlaybackUpdateAbsPos.SetToInvalid()
563 Записывает в SendEmptySubtitleAt значение FTimespan::MinValue()
```

<a id="sym-449133"></a>

## FElectraSubtitleDecoderWVTT::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 566 · function

```
void FElectraSubtitleDecoderWVTT::Start()
```

AST · строки 566–568

```
567 Пустое тело функции.
```

<a id="sym-449134"></a>

## FElectraSubtitleDecoderWVTT::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 570 · function

```
void FElectraSubtitleDecoderWVTT::Stop()
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-449135"></a>

## FElectraSubtitleDecoderWVTT::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.cpp, строка 574 · function

```
void FElectraSubtitleDecoderWVTT::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

AST · строки 574–714

```
576 Вызывает ParsedTimerangeLock.Lock()
577 Объявляет — TArray<TSharedPtr<FParsedTimerange, ESPMode::ThreadSafe>> TimeRanges;
578 Цикл — for(int32 i=0; i<ParsedTimeranges.Num(); ++i)
580   Если (InAbsolutePosition > ParsedTimeranges[i]->AbsoluteStartTime + ParsedTimeranges[i]->Duration && InAbsolutePosition.GetSequenceIndex() >= ParsedTimeranges[i]->AbsoluteStartTime.GetSequenceIndex())
583     Вызывает ParsedTimeranges.RemoveAt(i)
584     Операция — --i
586   Иначе
588     Вызывает TimeRanges.Emplace(ParsedTimeranges[i])
597 Если (!LastPlaybackUpdateAbsPos.IsValid() || LastPlaybackUpdateAbsPos.GetSequenceIndex() != InAbsolutePosition.GetSequenceIndex())
599   Записывает в NextEvaluationAt значение FTimespan::MinValue()
600   Записывает в SendEmptySubtitleAt значение FTimespan::MinValue()
601   Цикл — for(int32 i=0; i<ParsedTimeranges.Num(); ++i)
603     Вызывает ParsedTimeranges[i]->CurrentCueIterator.Reset()
606 Записывает в LastPlaybackUpdateAbsPos значение InAbsolutePosition
608 Объявляет — FTimespan ThisEvalTime = NextEvaluationAt;
609 Объявляет — FTimespan NextEval = NextEvaluationAt;
610 Объявляет — bool bWasForcedEval = NextEvaluationAt == FTimespan::MinValue();
611 Вызывает ParsedTimerangeLock.Unlock()
613 Если (InAbsolutePosition.GetAsTimespan() < NextEval)
615   Завершает вызов без значения
619 Объявляет — TArray<TUniquePtr<ElectraWebVTTParser::IWebVTTParser::ICue>> Cues;
620 Объявляет — FTimespan ChangesAt;
621 Записывает в NextEval значение FTimespan::MaxValue()
622 Цикл — for(int32 i=0; i<TimeRanges.Num(); ++i)
624   Вызывает TimeRanges[i]->Parser->GetCuesAtTime(Cues, ChangesAt, TimeRanges[i]->CurrentCueIterator, InAbsolutePosition.GetAsTimespan())
625   Записывает в NextEval значение FMath::Min(NextEval, ChangesAt)
627 Вызывает ParsedTimerangeLock.Lock()
628 Записывает в NextEvaluationAt значение NextEval
629 Вызывает ParsedTimerangeLock.Unlock()
630 Если (Cues.Num())
639   Объявляет — FTimespan LargestCueStartTime = ThisEvalTime;
640   Объявляет — FTimespan LargestCueEndTime = FTimespan::MinValue();
641   Объявляет — FString CombinedPlainText;
642   Цикл — for(int32 i=0; i<Cues.Num(); ++i)
646     Записывает в LargestCueStartTime значение FMath::Max(LargestCueStartTime, Cues[i]->GetStartTime())
647     Записывает в LargestCueEndTime значение FMath::Max(LargestCueStartTime, Cues[i]->GetEndTime())
648     Если (i > 0)
650       Вызывает CombinedPlainText.Append(TEXT("\n"))
652     Вызывает CombinedPlainText.Append(ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType(Cues[i]->GetText(), ElectraWebVTTParser::IWebVTTParser::EWebVTTType::Subtitle))
655   Объявляет — FString CueID = Cues.Num() == 1 ? Cues[0]->GetID() : FString();
657   Объявляет — TSharedPtr<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe> Out = MakeShared<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe>();
658   Вызывает Out->SetText(CombinedPlainText)
659   Объявляет — Electra::FTimeValue tv;
660   Вызывает tv.SetFromTimespan(LargestCueStartTime)
661   Вызывает tv.SetSequenceIndex(InAbsolutePosition.GetSequenceIndex())
662   Вызывает Out->SetTimestamp(tv)
663   Объявляет — Electra::FTimeValue dur;
666   Если (NextEval < FTimespan::MaxValue())
668     Вызывает dur.SetFromTimespan(NextEval - LargestCueStartTime)
670   Иначе
672     Вызывает dur.SetFromSeconds(0.5)
674   Вызывает Out->SetDuration(dur)
675   Вызывает Out->SetID(CueID.Len() ? CueID : FString::Printf(TEXT("<%u>"), ++NextID), CueID.IsEmpty())
679   Если (bWasForcedEval && LastSentSubtitle.IsValid() && *LastSentSubtitle == *Out)
681     Вызывает Out.Reset()
683   Если (Out.IsValid())
685     Вызывает ParsedSubtitleDelegate.Broadcast(Out)
686     Записывает в LastSentSubtitle значение Out
689   Если (bSendEmptySubtitleDuringGaps)
691     Записывает в SendEmptySubtitleAt значение LargestCueEndTime
694 Иначе
694   Если (bSendEmptySubtitleDuringGaps && SendEmptySubtitleAt != FTimespan::MinValue())
696     Объявляет — TSharedPtr<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe> Out = MakeShared<FSubtitleDecoderOutputWVTT, ESPMode::ThreadSafe>();
697     Объявляет — Electra::FTimeValue tv;
698     Вызывает tv.SetFromTimespan(SendEmptySubtitleAt)
699     Вызывает tv.SetSequenceIndex(InAbsolutePosition.GetSequenceIndex())
700     Вызывает Out->SetTimestamp(tv)
701     Объявляет — FTimespan d(NextEval - SendEmptySubtitleAt);
702     Если (d < FTimespan::Zero() || d.GetTicks() > ETimespan::TicksPerSecond)
704       Записывает в d значение FTimespan(ETimespan::TicksPerSecond)
706     Объявляет — Electra::FTimeValue dur;
707     Вызывает dur.SetFromTimespan(d)
708     Вызывает Out->SetDuration(dur)
709     Вызывает Out->SetID(FString::Printf(TEXT("<%u>"), ++NextID), true)
710     Вызывает ParsedSubtitleDelegate.Broadcast(Out)
712     Записывает в SendEmptySubtitleAt значение FTimespan::MinValue()
```

<a id="sym-449136"></a>

## FElectraSubtitleDecoderWVTT::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 19 · prototype

```
void FElectraSubtitleDecoderWVTT::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

[Разбор связанной реализации](symbols-0450.md#sym-449109)

<a id="sym-449137"></a>

## FElectraSubtitleDecoderWVTT::FElectraSubtitleDecoderWVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 21 · prototype

```
FElectraSubtitleDecoderWVTT::FElectraSubtitleDecoderWVTT()
```

[Разбор связанной реализации](symbols-0450.md#sym-449124)

<a id="sym-449138"></a>

## FElectraSubtitleDecoderWVTT::~FElectraSubtitleDecoderWVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 23 · prototype

```
FElectraSubtitleDecoderWVTT::~FElectraSubtitleDecoderWVTT()
```

[Разбор связанной реализации](symbols-0450.md#sym-449125)

<a id="sym-449139"></a>

## FElectraSubtitleDecoderWVTT::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 28 · prototype

```
bool FElectraSubtitleDecoderWVTT::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0450.md#sym-449126)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IElectraSubtitleDecoder
```

<a id="sym-449140"></a>

## FElectraSubtitleDecoderWVTT::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 29 · prototype

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderWVTT::GetParsedSubtitleReceiveDelegate()
```

[Разбор связанной реализации](symbols-0450.md#sym-449127)

<a id="sym-449141"></a>

## FElectraSubtitleDecoderWVTT::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 30 · prototype

```
Electra::FTimeValue FElectraSubtitleDecoderWVTT::GetStreamedDeliveryTimeOffset()
```

[Разбор связанной реализации](symbols-0450.md#sym-449128)

<a id="sym-449142"></a>

## FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 31 · prototype

```
void FElectraSubtitleDecoderWVTT::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0450.md#sym-449129)

<a id="sym-449143"></a>

## FElectraSubtitleDecoderWVTT::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 32 · prototype

```
void FElectraSubtitleDecoderWVTT::SignalStreamedSubtitleEOD()
```

[Разбор связанной реализации](symbols-0450.md#sym-449131)

<a id="sym-449144"></a>

## FElectraSubtitleDecoderWVTT::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 33 · prototype

```
void FElectraSubtitleDecoderWVTT::Flush()
```

[Разбор связанной реализации](symbols-0450.md#sym-449132)

<a id="sym-449145"></a>

## FElectraSubtitleDecoderWVTT::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 34 · prototype

```
void FElectraSubtitleDecoderWVTT::Start()
```

[Разбор связанной реализации](symbols-0450.md#sym-449133)

<a id="sym-449146"></a>

## FElectraSubtitleDecoderWVTT::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 35 · prototype

```
void FElectraSubtitleDecoderWVTT::Stop()
```

[Разбор связанной реализации](symbols-0450.md#sym-449134)

<a id="sym-449147"></a>

## FElectraSubtitleDecoderWVTT::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/ElectraSubtitleDecoder_WVTT.h, строка 36 · prototype

```
void FElectraSubtitleDecoderWVTT::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

[Разбор связанной реализации](symbols-0450.md#sym-449135)

<a id="sym-449148"></a>

## ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 23 · function

```
FString ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType(FStringView InText,EWebVTTType InType)
```

AST · строки 23–103

```
25 Если (InText.Len() == 0)
27   Возвращает FString()
29 Если (InType != EWebVTTType::Subtitle)
31   Возвращает FString(MoveTemp(InText))
35 Объявляет — int32 LtPos = INDEX_NONE;
36 Объявляет — int32 AmpPos = INDEX_NONE;
37 Если (!InText.FindChar(TCHAR('<'), LtPos) && !InText.FindChar(TCHAR('&'), AmpPos))
41   Возвращает FString(MoveTemp(InText))
43 Объявляет — TArray<TCHAR> New;
44 Вызывает New.Reserve(InText.Len())
45 Объявляет — const TCHAR* Text = &InText[0];
46 Объявляет — const TCHAR* TextEnd = Text + InText.Len();
47 Цикл с условием — while(Text < TextEnd)
49   Если (*Text == TCHAR('<'))
52     Цикл с условием — while(Text < TextEnd && *Text != TCHAR('>'))
54       Операция — ++Text
56     Операция — ++Text
58   Иначе
58     Если (*Text == TCHAR('&'))
60       Объявляет — const TCHAR* HtmlCharRef = Text + 1;
62       Цикл с условием — while(Text < TextEnd && *Text != TCHAR(';'))
64         Операция — ++Text
66       Если (Text < TextEnd)
68         Объявляет — FStringView CharRef = MakeStringView(HtmlCharRef, Text - HtmlCharRef);
69         Операция — ++Text
75         Если (CharRef.Equals(TEXT("lt"), ESearchCase::IgnoreCase))
77           Вызывает New.Add(TCHAR('<'))
79         Иначе
79           Если (CharRef.Equals(TEXT("gt"), ESearchCase::IgnoreCase))
81             Вызывает New.Add(TCHAR('>'))
83           Иначе
83             Если (CharRef.Equals(TEXT("amp"), ESearchCase::IgnoreCase))
85               Вызывает New.Add(TCHAR('&'))
87             Иначе
87               Если (CharRef.Equals(TEXT("quot"), ESearchCase::IgnoreCase))
89                 Вызывает New.Add(TCHAR('"'))
91               Иначе
91                 Если (CharRef.Equals(TEXT("nbsp"), ESearchCase::IgnoreCase))
93                   Вызывает New.Add(TCHAR(' '))
97     Иначе
99       Вызывает New.Add(*Text++)
102 Возвращает FString(MakeStringView(New.GetData(), New.Num()))
```

<a id="sym-449149"></a>

## ElectraWebVTTParser::FWebVTTParser::FWebVTTParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 110 · prototype

```
ElectraWebVTTParser::FWebVTTParser::FWebVTTParser()
```

[Разбор связанной реализации](symbols-0450.md#sym-449175)

<a id="sym-449150"></a>

## ElectraWebVTTParser::FWebVTTParser::~FWebVTTParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 111 · prototype

```
ElectraWebVTTParser::FWebVTTParser::~FWebVTTParser()
```

[Разбор связанной реализации](symbols-0450.md#sym-449176)

<a id="sym-449151"></a>

## ElectraWebVTTParser::FWebVTTParser::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 113 · function

```
const FString & ElectraWebVTTParser::FWebVTTParser::GetLastErrorMessage() const
```

Границы Ctags · строки 113–114

```
114 Возвращает LastErrorMsg
```

<a id="sym-449152"></a>

## ElectraWebVTTParser::FWebVTTParser::ParseWebVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 115 · prototype

```
bool ElectraWebVTTParser::FWebVTTParser::ParseWebVTT(const TArray<uint8> & InWebVTTData,const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0450.md#sym-449177)

<a id="sym-449153"></a>

## ElectraWebVTTParser::FWebVTTParser::GetCuesAtTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 116 · prototype

```
void ElectraWebVTTParser::FWebVTTParser::GetCuesAtTime(TArray<TUniquePtr<ICue>> & OutCues,FTimespan & OutNextChangeAt,TUniquePtr<ICueIterator> & InOutIterator,const FTimespan & InAtTime)
```

[Разбор связанной реализации](symbols-0450.md#sym-449179)

<a id="sym-449154"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::FPublicCue

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 212 · function

```
ElectraWebVTTParser::FWebVTTParser::FPublicCue::FPublicCue(const TSharedPtr<FWebVTTDocument::FCue,ESPMode::ThreadSafe> & InFromCue,const FTimespan & InTimeOffset)
```

AST · строки 212–214

```
213 Инициализирует — : Cue(InFromCue), TimeOffset(InTimeOffset)
214 Пустое тело функции.
```

<a id="sym-449155"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::~FPublicCue

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 215 · prototype

```
ElectraWebVTTParser::FWebVTTParser::FPublicCue::~FPublicCue()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449156"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetStartTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 216 · function

```
FTimespan ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetStartTime() const
```

AST · строки 216–219

```
218 Возвращает Cue->Start + TimeOffset
```

<a id="sym-449157"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetEndTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 220 · function

```
FTimespan ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetEndTime() const
```

AST · строки 220–223

```
222 Возвращает Cue->End + TimeOffset
```

<a id="sym-449158"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 224 · function

```
FString ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetID() const
```

AST · строки 224–227

```
226 Возвращает Cue->ID
```

<a id="sym-449159"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 228 · function

```
FString ElectraWebVTTParser::FWebVTTParser::FPublicCue::GetText() const
```

AST · строки 228–231

```
230 Возвращает Cue->Text
```

<a id="sym-449160"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCue::operator ==

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 232 · function

```
bool ElectraWebVTTParser::FWebVTTParser::FPublicCue::operator ==(const FPublicCue & Other) const
```

AST · строки 232–235

```
234 Возвращает Cue->Start == Other.Cue->Start && Cue->End == Other.Cue->End && Cue->ID.Equals(Other.Cue->ID) && Cue->Text.Equals(Other.Cue->Text)
```

<a id="sym-449161"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCueIterator::~FPublicCueIterator

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 244 · function

```
ElectraWebVTTParser::FWebVTTParser::FPublicCueIterator::~FPublicCueIterator()
```

AST · строки 244–245

```
245 Пустое тело функции.
```

<a id="sym-449162"></a>

## ElectraWebVTTParser::FWebVTTParser::FPublicCueIterator::Reset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 247 · function

```
void ElectraWebVTTParser::FWebVTTParser::FPublicCueIterator::Reset()
```

AST · строки 247–251

```
249 Записывает в CurrentTime значение FTimespan::MinValue()
250 Записывает в CurrentIndex значение 0
```

<a id="sym-449163"></a>

## ElectraWebVTTParser::FWebVTTParser::IsAllNumeric

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 260 · function

```
bool ElectraWebVTTParser::FWebVTTParser::IsAllNumeric(FStringView In)
```

AST · строки 260–270

```
262 Перебор — for(auto& Ch : In)
264   Если (!FChar::IsDigit(Ch))
266     Возвращает false
269 Возвращает true
```

<a id="sym-449164"></a>

## ElectraWebVTTParser::FWebVTTParser::IsAllNumericMaybeNeg

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 272 · function

```
bool ElectraWebVTTParser::FWebVTTParser::IsAllNumericMaybeNeg(FStringView In)
```

AST · строки 272–286

```
274 Если (In[0] == TCHAR('-'))
276   Цикл — for(int32 i=1; i<In.Len(); ++i)
278     Если (!FChar::IsDigit(In[i]))
280       Возвращает false
283   Возвращает true
285 Возвращает IsAllNumeric(In)
```

<a id="sym-449165"></a>

## ElectraWebVTTParser::FWebVTTParser::IsAllNumericDot

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 288 · function

```
bool ElectraWebVTTParser::FWebVTTParser::IsAllNumericDot(FStringView In)
```

AST · строки 288–300

```
290 Объявляет — int32 NumDots = 0;
291 Перебор — for(auto& Ch : In)
293   Обновляет NumDots операцией += с Ch == TCHAR('.') ? 1 : 0
294   Если (!FChar::IsDigit(Ch) && Ch != TCHAR('.'))
296     Возвращает false
299 Возвращает NumDots <= 1
```

<a id="sym-449166"></a>

## ElectraWebVTTParser::FWebVTTParser::IsAllNumericMaybeNegDot

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 302 · function

```
bool ElectraWebVTTParser::FWebVTTParser::IsAllNumericMaybeNegDot(FStringView In)
```

AST · строки 302–318

```
304 Объявляет — int32 NumDots = 0;
305 Цикл — for(int32 i=0; i<In.Len(); ++i)
307   Если (i == 0 && In[0] == TCHAR('-'))
309     Переходит к следующей итерации — continue;
311   Обновляет NumDots операцией += с In[i] == TCHAR('.') ? 1 : 0
312   Если (!FChar::IsDigit(In[i]) && In[i] != TCHAR('.'))
314     Возвращает false
317 Возвращает NumDots <= 1
```

<a id="sym-449167"></a>

## ElectraWebVTTParser::FWebVTTParser::IsNewline

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 320 · function

```
bool ElectraWebVTTParser::FWebVTTParser::IsNewline(const FString::TConstIterator & InIt)
```

AST · строки 320–323

```
322 Возвращает *InIt == TCHAR('\n') || *InIt == TCHAR('\r')
```

<a id="sym-449168"></a>

## ElectraWebVTTParser::FWebVTTParser::LocateEndOfLine

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 325 · function

```
bool ElectraWebVTTParser::FWebVTTParser::LocateEndOfLine(FString::TConstIterator & InOutIt)
```

AST · строки 325–334

```
327 Объявляет — bool bHasNonWS = false;
328 Цикл с условием — while(InOutIt && !IsNewline(InOutIt))
330   Записывает в bHasNonWS значение bHasNonWS || !FChar::IsWhitespace(*InOutIt)
331   Операция — ++InOutIt
333 Возвращает !bHasNonWS
```

<a id="sym-449169"></a>

## ElectraWebVTTParser::FWebVTTParser::SkipOverLinebreaks

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 336 · function

```
int32 ElectraWebVTTParser::FWebVTTParser::SkipOverLinebreaks(FString::TConstIterator & InOutIt)
```

AST · строки 336–361

```
338 Объявляет — int32 NumEOLs = 0;
339 Цикл с условием — while(InOutIt)
341   Если (*InOutIt == TCHAR('\r'))
343     Операция — ++NumEOLs
344     Операция — ++InOutIt
345     Если (InOutIt && *InOutIt == TCHAR('\n'))
347       Операция — ++InOutIt
350   Иначе
350     Если (*InOutIt == TCHAR('\n'))
352       Операция — ++NumEOLs
353       Операция — ++InOutIt
355     Иначе
357       Выходит из ближайшего цикла или switch — break;
360 Возвращает NumEOLs
```

<a id="sym-449170"></a>

## ElectraWebVTTParser::FWebVTTParser::CreateView

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 363 · function

```
FStringView ElectraWebVTTParser::FWebVTTParser::CreateView(const FString::TConstIterator & sIt,const FString::TConstIterator & eIt)
```

AST с фрагментами · строки 363–366

```
365 Возвращает MakeStringView(sIt.operator->(), eIt.GetIndex() - sIt.GetIndex())
```

<a id="sym-449171"></a>

## ElectraWebVTTParser::FWebVTTParser::SplitAtAndRemoveWhitespace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 368 · function

```
int32 ElectraWebVTTParser::FWebVTTParser::SplitAtAndRemoveWhitespace(TArray<FStringView> & OutParts,bool & bInOutContainsArrow,FStringView In)
```

AST · строки 368–396

```
370 Вызывает OutParts.Empty()
371 Записывает в bInOutContainsArrow значение false
372 Объявляет — int32 sIdx = -1;
373 Цикл — for(int32 i=0; i<In.Len(); ++i)
375   Если (!FChar::IsWhitespace(In[i]))
377     Если (sIdx < 0)
379       Записывает в sIdx значение i
382   Иначе
382     Если (sIdx >= 0)
384       Объявляет — int32 Len = i - sIdx;
385       Вызывает OutParts.Emplace(MakeStringView(&In[sIdx], Len))
386       Записывает в bInOutContainsArrow значение bInOutContainsArrow || OutParts.Last().Equals(ConstArrow)
387       Записывает в sIdx значение -1
390 Если (sIdx >= 0)
392   Вызывает OutParts.Emplace(MakeStringView(&In[sIdx], In.Len() - sIdx))
393   Записывает в bInOutContainsArrow значение bInOutContainsArrow || OutParts.Last().Equals(ConstArrow)
395 Возвращает OutParts.Num()
```

<a id="sym-449172"></a>

## ElectraWebVTTParser::FWebVTTParser::ParseLineIntoPartsAtWhitespace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 398 · function

```
bool ElectraWebVTTParser::FWebVTTParser::ParseLineIntoPartsAtWhitespace(TArray<FStringView> & OutParts,FString::TConstIterator & InOutIt)
```

AST · строки 398–405

```
400 Объявляет — FString::TConstIterator Start(InOutIt);
401 Вызывает LocateEndOfLine(InOutIt)
402 Объявляет — bool bContainsArrow;
403 Вызывает SplitAtAndRemoveWhitespace(OutParts, bContainsArrow, CreateView(Start, InOutIt))
404 Возвращает bContainsArrow
```

<a id="sym-449173"></a>

## ElectraWebVTTParser::FWebVTTParser::ParseTimestamp

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 407 · function

```
bool ElectraWebVTTParser::FWebVTTParser::ParseTimestamp(FTimespan & OutTime,FStringView In)
```

AST · строки 407–447

```
409 Объявляет — FString Time(In);
410 Объявляет — TArray<FString> Parts;
411 Вызывает Time.ParseIntoArray(Parts, TEXT(":"), false)
412 Если (Parts.Num() < 2 || Parts.Num() > 3)
414   Возвращает false
418 Если (Parts.Num() == 2)
420   Вызывает Parts.Insert(TEXT("0"), 0)
422 Если (!IsAllNumeric(Parts[0]) || !IsAllNumeric(Parts[1]) || !IsAllNumericDot(Parts[2]))
424   Возвращает false
426 Объявляет — int32 DotPos;
427 Если (!Parts[2].FindChar(TCHAR('.'), DotPos) || DotPos != 2)
429   Возвращает false
431 Вызывает Parts.Add(Parts[2].Mid(DotPos + 1))
432 Вызывает Parts[2].LeftInline(DotPos)
433 Если (Parts[1].Len() != 2 || Parts[2].Len() != 2 || Parts[3].Len() != 3)
435   Возвращает false
437 Объявляет — int32 h = FCString::Atoi(*Parts[0]);
438 Объявляет — int32 m = FCString::Atoi(*Parts[1]);
439 Объявляет — int32 s = FCString::Atoi(*Parts[2]);
440 Объявляет — int32 ms = FCString::Atoi(*Parts[3]);
441 Если (m > 59 || s > 59)
443   Возвращает false
445 Записывает в OutTime значение FTimespan(0, h, m, s, ms * 1000000)
446 Возвращает true
```

<a id="sym-449174"></a>

## ElectraWebVTTParser::IWebVTTParser::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 459 · function

```
TSharedPtr<IWebVTTParser,ESPMode::ThreadSafe> ElectraWebVTTParser::IWebVTTParser::Create()
```

AST · строки 459–462

```
461 Возвращает MakeShared<FWebVTTParser, ESPMode::ThreadSafe>()
```

<a id="sym-449175"></a>

## ElectraWebVTTParser::FWebVTTParser::FWebVTTParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 464 · function

```
ElectraWebVTTParser::FWebVTTParser::FWebVTTParser()
```

AST · строки 464–466

```
465 Пустое тело функции.
```

<a id="sym-449176"></a>

## ElectraWebVTTParser::FWebVTTParser::~FWebVTTParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 468 · function

```
ElectraWebVTTParser::FWebVTTParser::~FWebVTTParser()
```

AST · строки 468–470

```
469 Пустое тело функции.
```

<a id="sym-449177"></a>

## ElectraWebVTTParser::FWebVTTParser::ParseWebVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 475 · function

```
bool ElectraWebVTTParser::FWebVTTParser::ParseWebVTT(const TArray<uint8> & InWebVTTData,const Electra::FParamDict & InOptions)
```

AST · строки 475–959

```
477 Если (InWebVTTData.Num() < 6)
479   Возвращает false
481 Объявляет — bool bHaveBOM = InWebVTTData[0] == 0xef && InWebVTTData[1] == 0xbb && InWebVTTData[2] == 0xbf;
483 Объявляет — FString Document = FString::ConstructFromPtrSize((const UTF8CHAR*)InWebVTTData.GetData() + (bHaveBOM ? 3 : 0), InWebVTTData.Num() - (bHaveBOM ? 3 : 0));
484 Если (Document.Len() < 6)
486   Возвращает false
490 Объявляет — TArray<FStringView> Parts;
491 Объявляет — FString::TConstIterator It(Document.CreateConstIterator());
492 Вызывает ParseLineIntoPartsAtWhitespace(Parts, It)
493 Если (Parts.IsEmpty() || Parts.Num() > 1 || !Parts[0].Equals(ConstWEBVTT, ESearchCase::CaseSensitive))
495   Возвращает false
498 Объявляет — TUniquePtr<FWebVTTDocument> NewDoc = MakeUnique<FWebVTTDocument>();
501 Объявляет — FString PreviousUnknownLine;
502 Объявляет — bool bSkipUntilEmptyLine = false;
503 Цикл с условием — while(It)
505   Если (bSkipUntilEmptyLine)
511     Если (SkipOverLinebreaks(It) > 1 || LocateEndOfLine(It))
513       Записывает в bSkipUntilEmptyLine значение false
515     Переходит к следующей итерации — continue;
520   Объявляет — int32 NumLineBreaks = SkipOverLinebreaks(It);
521   Если (It)
524     Если (NumLineBreaks > 1)
526       Вызывает PreviousUnknownLine.Empty()
528     Объявляет — FString::TConstIterator LineStart(It);
529     Объявляет — bool bContainsArrow = ParseLineIntoPartsAtWhitespace(Parts, It);
530     Если (bContainsArrow)
532       Если (Parts.Num() < 3 || !Parts[1].Equals(ConstArrow))
534         Объявляет — FString cue(CreateView(LineStart, It));
535         Записывает в LastErrorMsg значение FString::Printf(TEXT("\"%s\" is not a cue"), *cue)
536         Возвращает false
538       Иначе
540         Записывает в bInCues значение true
542         Объявляет — TSharedPtr<FWebVTTDocument::FCue, ESPMode::ThreadSafe> NewCue = MakeShared<FWebVTTDocument::FCue, ESPMode::ThreadSafe>();
543         Записывает в NewCue->ID значение MoveTemp(PreviousUnknownLine)
544         Если (!ParseTimestamp(NewCue->Start, Parts[0]))
546           Записывает в LastErrorMsg значение FString::Printf(TEXT("\"%s\" is not a valid timestamp"), *FString(Parts[0]))
547           Возвращает false
549         Если (!ParseTimestamp(NewCue->End, Parts[2]))
551           Записывает в LastErrorMsg значение FString::Printf(TEXT("\"%s\" is not a valid timestamp"), *FString(Parts[1]))
552           Возвращает false
555         Цикл — for(int32 np=3; np<Parts.Num(); ++np)
557           Объявляет — int32 ColonPos = INDEX_NONE;
558           Если (Parts[np].FindChar(TCHAR(':'), ColonPos) && ColonPos > 0 && ColonPos+1 < Parts[np].Len())
560             Объявляет — auto Key = Parts[np].Left(ColonPos);
561             Объявляет — auto Value = Parts[np].Mid(ColonPos + 1);
562             Если (Key.Equals(TEXT("region"), ESearchCase::CaseSensitive))
564               Записывает в NewCue->Settings.region значение Value
566             Иначе
566               Если (Key.Equals(TEXT("vertical"), ESearchCase::CaseSensitive))
568                 Если (Value.Equals(TEXT("lr"), ESearchCase::CaseSensitive))
570                   Записывает в NewCue->Settings.layout значение FWebVTTDocument::FCue::FSettings::ELayout::VerticalGrowingRight
572                 Иначе
572                   Если (Value.Equals(TEXT("rl"), ESearchCase::CaseSensitive))
574                     Записывает в NewCue->Settings.layout значение FWebVTTDocument::FCue::FSettings::ELayout::VerticalGrowingLeft
577               Иначе
577                 Если (Key.Equals(TEXT("line"), ESearchCase::CaseSensitive))
579                   Объявляет — FString SubPart(Value);
580                   Объявляет — TArray<FString> SubParts;
581                   Вызывает SubPart.ParseIntoArray(SubParts, TEXT(","), true)
582                   Объявляет — bool bCont = false;
583                   Если (SubParts[0].EndsWith(TEXT("%")))
585                     Вызывает SubParts[0].LeftChopInline(1)
586                     Если (IsAllNumericDot(SubParts[0]))
588                       Объявляет — double Pct = FCString::Atod(*SubParts[0]);
589                       Если (Pct >= 0.0 && Pct <= 100.0)
591                         Записывает в NewCue->Settings.line.offset значение Pct
592                         Записывает в NewCue->Settings.line.bIsPercentage значение true
593                         Записывает в bCont значение true
597                   Иначе
597                     Если (IsAllNumericMaybeNegDot(SubParts[0]))
599                       Записывает в NewCue->Settings.line.offset значение FCString::Atod(*SubParts[0])
600                       Записывает в NewCue->Settings.line.bIsPercentage значение false
601                       Записывает в bCont значение true
603                   Если (bCont && SubParts.Num() > 1)
605                     Если (SubParts[1].Equals(TEXT("start"), ESearchCase::CaseSensitive))
607                       Записывает в NewCue->Settings.line.alignment значение FWebVTTDocument::FCue::FSettings::FLine::EAlignment::Start
609                     Иначе
609                       Если (SubParts[1].Equals(TEXT("center"), ESearchCase::CaseSensitive))
611                         Записывает в NewCue->Settings.line.alignment значение FWebVTTDocument::FCue::FSettings::FLine::EAlignment::Center
613                       Иначе
613                         Если (SubParts[1].Equals(TEXT("end"), ESearchCase::CaseSensitive))
615                           Записывает в NewCue->Settings.line.alignment значение FWebVTTDocument::FCue::FSettings::FLine::EAlignment::End
619                 Иначе
619                   Если (Key.Equals(TEXT("position"), ESearchCase::CaseSensitive))
621                     Объявляет — FString SubPart(Value);
622                     Объявляет — TArray<FString> SubParts;
623                     Вызывает SubPart.ParseIntoArray(SubParts, TEXT(","), true)
624                     Если (SubParts[0].EndsWith(TEXT("%")))
626                       Вызывает SubParts[0].LeftChopInline(1)
627                       Если (IsAllNumericDot(SubParts[0]))
629                         Объявляет — double Pct = FCString::Atod(*SubParts[0]);
630                         Если (Pct >= 0.0 && Pct <= 100.0)
632                           Записывает в NewCue->Settings.position.position значение Pct
633                           Если (SubParts.Num() > 1)
635                             Если (SubParts[1].Equals(TEXT("line-left"), ESearchCase::CaseSensitive))
637                               Записывает в NewCue->Settings.position.alignment значение FWebVTTDocument::FCue::FSettings::FPosition::EAlignment::LineLeft
639                             Иначе
639                               Если (SubParts[1].Equals(TEXT("center"), ESearchCase::CaseSensitive))
641                                 Записывает в NewCue->Settings.position.alignment значение FWebVTTDocument::FCue::FSettings::FPosition::EAlignment::Center
643                               Иначе
643                                 Если (SubParts[1].Equals(TEXT("line-right"), ESearchCase::CaseSensitive))
645                                   Записывает в NewCue->Settings.position.alignment значение FWebVTTDocument::FCue::FSettings::FPosition::EAlignment::LineRight
652                   Иначе
652                     Если (Key.Equals(TEXT("align"), ESearchCase::CaseSensitive))
654                       Если (Value.Equals(TEXT("start"), ESearchCase::CaseSensitive))
656                         Записывает в NewCue->Settings.alignment значение FWebVTTDocument::FCue::FSettings::EAlignment::Start
658                       Иначе
658                         Если (Value.Equals(TEXT("center"), ESearchCase::CaseSensitive))
660                           Записывает в NewCue->Settings.alignment значение FWebVTTDocument::FCue::FSettings::EAlignment::Center
662                         Иначе
662                           Если (Value.Equals(TEXT("end"), ESearchCase::CaseSensitive))
664                             Записывает в NewCue->Settings.alignment значение FWebVTTDocument::FCue::FSettings::EAlignment::Right
666                           Иначе
666                             Если (Value.Equals(TEXT("left"), ESearchCase::CaseSensitive))
668                               Записывает в NewCue->Settings.alignment значение FWebVTTDocument::FCue::FSettings::EAlignment::Left
670                             Иначе
670                               Если (Value.Equals(TEXT("right"), ESearchCase::CaseSensitive))
672                                 Записывает в NewCue->Settings.alignment значение FWebVTTDocument::FCue::FSettings::EAlignment::Right
675                     Иначе
675                       Если (Key.Equals(TEXT("size"), ESearchCase::CaseSensitive))
677                         Если (Value.EndsWith(TEXT("%")))
679                           Объявляет — FString Num(Value);
680                           Вызывает Num.LeftChopInline(1)
681                           Если (IsAllNumericDot(Num))
683                             Объявляет — double Pct = FCString::Atod(*Num);
684                             Если (Pct >= 0.0 && Pct <= 100.0)
686                               Записывает в NewCue->Settings.size значение Pct
695         Цикл с условием — while(1)
698           Если (SkipOverLinebreaks(It) > 1)
701             Выходит из ближайшего цикла или switch — break;
703           Объявляет — FString::TConstIterator CueLineStart(It);
705           Если (LocateEndOfLine(It))
707             Выходит из ближайшего цикла или switch — break;
710           Если (NewCue->Text.Len())
712             Вызывает NewCue->Text.Append(TEXT("\n"))
714           Объявляет — FStringView Text(CreateView(CueLineStart, It));
715           Вызывает NewCue->Text.Append(Text)
719         Если (NewCue->Start < NewDoc->SmallestCueStartTime)
721           Записывает в NewDoc->SmallestCueStartTime значение NewCue->Start
723         Если (NewCue->End > NewDoc->LargestCueEndTime)
725           Записывает в NewDoc->LargestCueEndTime значение NewCue->End
727         Вызывает NewDoc->Cues.Emplace(MoveTemp(NewCue))
730     Иначе
730       Если (Parts.Num())
732         Вызывает PreviousUnknownLine.Empty()
734         Если (Parts[0].Equals(ConstNOTE, ESearchCase::CaseSensitive))
737           Записывает в bSkipUntilEmptyLine значение true
740         Иначе
740           Если (Parts[0].Equals(ConstSTYLE, ESearchCase::CaseSensitive))
743             Если (SkipOverLinebreaks(It) > 1)
747             Иначе
751               Объявляет — FString::TConstIterator CSSStart(It);
752               Цикл с условием — while(1)
754                 Объявляет — bool bEmptyLine = LocateEndOfLine(It);
755                 Если (bEmptyLine || SkipOverLinebreaks(It) > 1)
757                   Выходит из ближайшего цикла или switch — break;
760               Если (It)
762                 Вызывает NewDoc->CSSStyles.Emplace(CreateView(CSSStart, It))
767           Иначе
767             Если (Parts[0].Equals(ConstREGION, ESearchCase::CaseSensitive))
770               Если (SkipOverLinebreaks(It) > 1)
774               Иначе
776                 Объявляет — FWebVTTDocument::FRegion NewRegion;
777                 Цикл с условием — while(1)
779                   Вызывает ParseLineIntoPartsAtWhitespace(Parts, It)
780                   Если (Parts.IsEmpty())
782                     Выходит из ближайшего цикла или switch — break;
784                   Цикл — for(int32 i=0; i<Parts.Num(); ++i)
786                     Объявляет — int32 ColonPos = INDEX_NONE;
787                     Если (Parts[i].FindChar(TCHAR(':'), ColonPos) && ColonPos > 0 && ColonPos+1 < Parts[i].Len())
789                       Объявляет — auto Key = Parts[i].Left(ColonPos);
790                       Объявляет — auto Value = Parts[i].Mid(ColonPos + 1);
791                       Если (Key.Equals(TEXT("id"), ESearchCase::CaseSensitive))
793                         Записывает в NewRegion.id значение Value
795                       Иначе
795                         Если (Key.Equals(TEXT("width"), ESearchCase::CaseSensitive))
797                           Если (Value[Value.Len() - 1] == TCHAR('%'))
799                             Объявляет — auto Num = Value.Left(Value.Len() - 1);
800                             Если (IsAllNumericDot(Num))
802                               Объявляет — double Pct = FCString::Atod(&Num[0]);
803                               Если (Pct >= 0.0 && Pct <= 100.0)
805                                 Записывает в NewRegion.width значение Pct
810                         Иначе
810                           Если (Key.Equals(TEXT("lines"), ESearchCase::CaseSensitive))
812                             Если (IsAllNumeric(Value))
814                               Записывает в NewRegion.lines значение FCString::Atoi(&Value[0])
817                           Иначе
817                             Если (Key.Equals(TEXT("regionanchor"), ESearchCase::CaseSensitive) || Key.Equals(TEXT("viewportanchor"), ESearchCase::CaseSensitive))
820                               Объявляет — FString SubPart(Value);
821                               Объявляет — TArray<FString> SubParts;
822                               Вызывает SubPart.ParseIntoArray(SubParts, TEXT(","), true)
823                               Если (SubParts.Num() == 2 && SubParts[0].EndsWith(TEXT("%")) && SubParts[1].EndsWith(TEXT("%")))
825                                 Вызывает SubParts[0].LeftChopInline(1)
826                                 Вызывает SubParts[1].LeftChopInline(1)
827                                 Если (IsAllNumericDot(SubParts[0]) && IsAllNumericDot(SubParts[1]))
829                                   Объявляет — double PctX = FCString::Atod(*SubParts[0]);
830                                   Объявляет — double PctY = FCString::Atod(*SubParts[1]);
831                                   Если (PctX >= 0.0 && PctX <= 100.0 && PctY >= 0.0 && PctY <= 100.0)
833                                     Если (Key[0] == TCHAR('r'))
835                                       Записывает в NewRegion.regionAnchor.x значение PctX
836                                       Записывает в NewRegion.regionAnchor.y значение PctY
838                                     Иначе
840                                       Записывает в NewRegion.viewportAnchor.x значение PctX
841                                       Записывает в NewRegion.viewportAnchor.y значение PctY
847                             Иначе
847                               Если (Key.Equals(TEXT("scroll"), ESearchCase::CaseSensitive))
849                                 Записывает в NewRegion.bScrollUp значение Value.Equals(TEXT("up"), ESearchCase::CaseSensitive)
853                   Если (SkipOverLinebreaks(It) > 1)
855                     Выходит из ближайшего цикла или switch — break;
858                 Вызывает NewDoc->Regions.Emplace(MoveTemp(NewRegion))
861             Иначе
866               Объявляет — auto Line(CreateView(LineStart, It));
884               Объявляет — int32 ColonPos, EqualsPos;
885               Вызывает Line.FindChar(TCHAR('='), EqualsPos)
886               Вызывает Line.FindChar(TCHAR(':'), ColonPos)
888               Если (!bInCues && (ColonPos != INDEX_NONE || EqualsPos != INDEX_NONE))
890                 Объявляет — int32 HeaderSepPos = (ColonPos != INDEX_NONE && EqualsPos != INDEX_NONE) ? (EqualsPos < ColonPos ? EqualsPos : ColonPos) : (ColonPos != INDEX_NONE ? ColonPos : EqualsPos);
893                 Операция — FWebVTTDocument::FMetadataHeader& Hdr(NewDoc->MetadataHeaders.Emplace_GetRef())
894                 Записывает в Hdr.Header значение Line.Left(HeaderSepPos)
895                 Записывает в Hdr.Value значение Line.Mid(HeaderSepPos + 1)
897               Иначе
899                 Записывает в PreviousUnknownLine значение Line
900                 Вызывает PreviousUnknownLine.TrimStartAndEndInline()
908 Если (InOptions.GetValue(ElectraWebVTTParser::ConstHLSHandleTimestampMapping).SafeGetBool())
917   Объявляет — const FWebVTTDocument::FMetadataHeader* HLSTimestampMapping = NewDoc->MetadataHeaders.FindByPredicate([](const FWebVTTDocument::FMetadataHeader& h){ return h.Header.Equals(ConstHLSTimestampMap); });
918   Если (HLSTimestampMapping)
920     Объявляет — TArray<FString> MappingParts;
921     Вызывает HLSTimestampMapping->Value.ParseIntoArray(MappingParts, TEXT(","), true)
922     Если (MappingParts.Num() == 2)
924       Объявляет — int32 ColonPos1, ColonPos2;
925       Вызывает MappingParts[0].FindChar(TCHAR(':'), ColonPos1)
926       Вызывает MappingParts[1].FindChar(TCHAR(':'), ColonPos2)
927       Если (ColonPos1 != INDEX_NONE && ColonPos2 != INDEX_NONE)
929         Объявляет — TArray<FString> Values[2];
930         Вызывает Values[0].Emplace(MappingParts[0].Left(ColonPos1))
931         Вызывает Values[0].Emplace(MappingParts[0].Mid(ColonPos1 + 1))
932         Вызывает Values[1].Emplace(MappingParts[1].Left(ColonPos2))
933         Вызывает Values[1].Emplace(MappingParts[1].Mid(ColonPos2 + 1))
934         Объявляет — int32 LocalIdx = Values[0][0].Equals(ConstHLSTimestampLOCAL) ? 0 : Values[1][0].Equals(ConstHLSTimestampLOCAL) ? 1 : -1;
935         Объявляет — int32 MpegIdx = Values[0][0].Equals(ConstHLSTimestampMPEGTS) ? 0 : Values[1][0].Equals(ConstHLSTimestampMPEGTS) ? 1 : -1;
936         Если (LocalIdx != -1 && MpegIdx != -1)
938           Объявляет — FTimespan LocalTime;
940           Если (ParseTimestamp(LocalTime, Values[LocalIdx][1]) && IsAllNumeric(Values[MpegIdx][1]))
943             Объявляет — FTimespan MpegTS90(FCString::Atoi64(*Values[MpegIdx][1]) * 1000 / 9);
948             Записывает в NewDoc->TimestampOffset значение MpegTS90 - LocalTime
957 Записывает в CurrentDoc значение MoveTemp(NewDoc)
958 Возвращает true
```

<a id="sym-449178"></a>

## ElectraWebVTTParser::FWebVTTParser::ParseWebVTT::__anon7dde26e90102

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 917 · function

```
ElectraWebVTTParser::FWebVTTParser::ParseWebVTT::__anon7dde26e90102(const FWebVTTDocument::FMetadataHeader& h)
```

Лямбда AST · строки 917–917

```
917 Захват лямбды — []
917 Возвращает h.Header.Equals(ConstHLSTimestampMap)
```

<a id="sym-449179"></a>

## ElectraWebVTTParser::FWebVTTParser::GetCuesAtTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.cpp, строка 963 · function

```
void ElectraWebVTTParser::FWebVTTParser::GetCuesAtTime(TArray<TUniquePtr<ICue>> & OutCues,FTimespan & OutNextChangeAt,TUniquePtr<ICueIterator> & InOutIterator,const FTimespan & InAtTime)
```

AST · строки 963–1053

```
965 Если (!CurrentDoc.IsValid() || InAtTime > CurrentDoc->LargestCueEndTime + CurrentDoc->TimestampOffset)
967   Вызывает InOutIterator.Reset()
968   Записывает в OutNextChangeAt значение FTimespan::MaxValue()
969   Завершает вызов без значения
971 Иначе
971   Если (InAtTime < CurrentDoc->SmallestCueStartTime + CurrentDoc->TimestampOffset)
973     Вызывает InOutIterator.Reset()
974     Записывает в OutNextChangeAt значение CurrentDoc->SmallestCueStartTime + CurrentDoc->TimestampOffset
975     Завершает вызов без значения
979 Если (!InOutIterator.IsValid())
981   Записывает в InOutIterator значение MakeUnique<FPublicCueIterator>()
983 Объявляет — FPublicCueIterator* It = static_cast<FPublicCueIterator*>(InOutIterator.Get());
984 Если (InAtTime < It->CurrentTime)
986   Вызывает It->Reset()
988 Если (It->CurrentTime == FTimespan::MinValue())
990   Цикл — for(int32 i=0,iMax=CurrentDoc->Cues.Num(); i<iMax; ++i)
992     Объявляет — TRange<FTimespan> CueRange(CurrentDoc->Cues[i]->Start + CurrentDoc->TimestampOffset, CurrentDoc->Cues[i]->End + CurrentDoc->TimestampOffset);
993     Если (CueRange.Contains(InAtTime))
995       Записывает в It->CurrentTime значение CueRange.GetLowerBoundValue() + CurrentDoc->TimestampOffset
996       Записывает в It->CurrentIndex значение i
997       Выходит из ближайшего цикла или switch — break;
1000   Вызывает check(It->CurrentIndex >= 0)
1001   Если (It->CurrentIndex < 0)
1003     Завершает вызов без значения
1007 Объявляет — TArray<FTimespan> CueTimes;
1008 Цикл — for(int32 i=It->CurrentIndex,iMax=CurrentDoc->Cues.Num(); i<iMax; ++i)
1010   Объявляет — TRange<FTimespan> CueRange(CurrentDoc->Cues[i]->Start + CurrentDoc->TimestampOffset, CurrentDoc->Cues[i]->End + CurrentDoc->TimestampOffset);
1011   Если (CueRange.Contains(InAtTime))
1013     Объявляет — TUniquePtr<ICue> Cue(new FPublicCue(CurrentDoc->Cues[i], CurrentDoc->TimestampOffset));
1014     Объявляет — bool bIsDuplicate = false;
1015     Цикл — for(int nd=0, ndMax=OutCues.Num(); nd<ndMax; ++nd)
1017       Если (*static_cast<const FPublicCue*>(OutCues[nd].Get()) == *static_cast<const FPublicCue*>(Cue.Get()))
1019         Записывает в bIsDuplicate значение true
1020         Выходит из ближайшего цикла или switch — break;
1023     Если (!bIsDuplicate)
1025       Вызывает OutCues.AddUnique(MoveTemp(Cue))
1029     Вызывает CueTimes.Add(CueRange.GetLowerBoundValue())
1030     Вызывает CueTimes.Add(CueRange.GetUpperBoundValue())
1032   Иначе
1032     Если (CueRange.GetLowerBoundValue() > InAtTime)
1034       Вызывает CueTimes.Add(CueRange.GetLowerBoundValue())
1035       Выходит из ближайшего цикла или switch — break;
1039 Вызывает CueTimes.Sort()
1040 Цикл с условием — while(!CueTimes.IsEmpty() && CueTimes[0] <= InAtTime)
1042   Вызывает CueTimes.RemoveAt(0)
1045 Записывает в OutNextChangeAt значение CueTimes.Num() ? CueTimes[0] : FTimespan::MaxValue()
1048 Цикл с условием — while(It->CurrentIndex < CurrentDoc->Cues.Num() && CurrentDoc->Cues[It->CurrentIndex]->End + CurrentDoc->TimestampOffset < InAtTime)
1050   Операция — ++It->CurrentIndex
1051   Записывает в It->CurrentTime значение (It->CurrentIndex < CurrentDoc->Cues.Num() ? CurrentDoc->Cues[It->CurrentIndex]->Start : CurrentDoc->LargestCueEndTime) + CurrentDoc->TimestampOffset
```

<a id="sym-449180"></a>

## ElectraWebVTTParser::IWebVTTParser::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 16 · prototype

```
TSharedPtr<IWebVTTParser,ESPMode::ThreadSafe> ElectraWebVTTParser::IWebVTTParser::Create()
```

[Разбор связанной реализации](symbols-0450.md#sym-449174)

<a id="sym-449181"></a>

## ElectraWebVTTParser::IWebVTTParser::~IWebVTTParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 18 · prototype

```
ElectraWebVTTParser::IWebVTTParser::~IWebVTTParser()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449182"></a>

## ElectraWebVTTParser::IWebVTTParser::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 23 · prototype

```
const FString & ElectraWebVTTParser::IWebVTTParser::GetLastErrorMessage() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449183"></a>

## ElectraWebVTTParser::IWebVTTParser::ParseWebVTT

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 30 · prototype

```
bool ElectraWebVTTParser::IWebVTTParser::ParseWebVTT(const TArray<uint8> & InWebVTTData,const Electra::FParamDict & InOptions)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449184"></a>

## ElectraWebVTTParser::IWebVTTParser::ICue::~ICue

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 36 · prototype

```
ElectraWebVTTParser::IWebVTTParser::ICue::~ICue()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449185"></a>

## ElectraWebVTTParser::IWebVTTParser::ICue::GetStartTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 37 · prototype

```
FTimespan ElectraWebVTTParser::IWebVTTParser::ICue::GetStartTime() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449186"></a>

## ElectraWebVTTParser::IWebVTTParser::ICue::GetEndTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 38 · prototype

```
FTimespan ElectraWebVTTParser::IWebVTTParser::ICue::GetEndTime() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449187"></a>

## ElectraWebVTTParser::IWebVTTParser::ICue::GetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 39 · prototype

```
FString ElectraWebVTTParser::IWebVTTParser::ICue::GetID() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449188"></a>

## ElectraWebVTTParser::IWebVTTParser::ICue::GetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 40 · prototype

```
FString ElectraWebVTTParser::IWebVTTParser::ICue::GetText() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449189"></a>

## ElectraWebVTTParser::IWebVTTParser::ICueIterator::~ICueIterator

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 46 · prototype

```
ElectraWebVTTParser::IWebVTTParser::ICueIterator::~ICueIterator()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449190"></a>

## ElectraWebVTTParser::IWebVTTParser::GetCuesAtTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 49 · prototype

```
void ElectraWebVTTParser::IWebVTTParser::GetCuesAtTime(TArray<TUniquePtr<ICue>> & OutCues,FTimespan & OutNextChangeAt,TUniquePtr<ICueIterator> & InOutIterator,const FTimespan & InAtTime)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449191"></a>

## ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/wvtt/WebVTTParser.h, строка 58 · prototype

```
FString ElectraWebVTTParser::IWebVTTParser::ProcessCueTextForType(FStringView InText,EWebVTTType InType)
```

[Разбор связанной реализации](symbols-0450.md#sym-449148)

<a id="sym-449192"></a>

## IElectraSubtitleDecoder::~IElectraSubtitleDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 18 · prototype

```
IElectraSubtitleDecoder::~IElectraSubtitleDecoder()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449193"></a>

## IElectraSubtitleDecoder::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 24 · prototype

```
bool IElectraSubtitleDecoder::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449194"></a>

## IElectraSubtitleDecoder::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 29 · prototype

```
IElectraSubtitleDecoder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSubtitleReceivedDelegate,ISubtitleDecoderOutputPtr)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubtitleReceivedDelegate,ISubtitleDecoderOutputPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-449195"></a>

## IElectraSubtitleDecoder::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 30 · prototype

```
FOnSubtitleReceivedDelegate & IElectraSubtitleDecoder::GetParsedSubtitleReceiveDelegate()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449196"></a>

## IElectraSubtitleDecoder::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 36 · prototype

```
Electra::FTimeValue IElectraSubtitleDecoder::GetStreamedDeliveryTimeOffset()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449197"></a>

## IElectraSubtitleDecoder::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 38 · prototype

```
void IElectraSubtitleDecoder::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449198"></a>

## IElectraSubtitleDecoder::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 40 · prototype

```
void IElectraSubtitleDecoder::SignalStreamedSubtitleEOD()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449199"></a>

## IElectraSubtitleDecoder::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 42 · prototype

```
void IElectraSubtitleDecoder::Flush()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449200"></a>

## IElectraSubtitleDecoder::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 48 · prototype

```
void IElectraSubtitleDecoder::Start()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449201"></a>

## IElectraSubtitleDecoder::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 49 · prototype

```
void IElectraSubtitleDecoder::Stop()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449202"></a>

## IElectraSubtitleDecoder::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleDecoder.h, строка 50 · prototype

```
void IElectraSubtitleDecoder::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449203"></a>

## IElectraSubtitleModularFeature::~IElectraSubtitleModularFeature

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 16 · prototype

```
IElectraSubtitleModularFeature::~IElectraSubtitleModularFeature()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449204"></a>

## IElectraSubtitleModularFeature::SupportsFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 23 · prototype

```
bool IElectraSubtitleModularFeature::SupportsFormat(const FString & SubtitleCodecName) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449205"></a>

## IElectraSubtitleModularFeature::GetSupportedFormats

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 28 · prototype

```
void IElectraSubtitleModularFeature::GetSupportedFormats(TArray<FString> & OutSupportedCodecNames) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449206"></a>

## IElectraSubtitleModularFeature::GetPriorityForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 37 · prototype

```
int32 IElectraSubtitleModularFeature::GetPriorityForFormat(const FString & SubtitleCodecName) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449207"></a>

## IElectraSubtitleModularFeature::CreateDecoderForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 42 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> IElectraSubtitleModularFeature::CreateDecoderForFormat(const FString & SubtitleCodecName)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449208"></a>

## IElectraSubtitlesModule::~IElectraSubtitlesModule

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 53 · prototype

```
IElectraSubtitlesModule::~IElectraSubtitlesModule()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449209"></a>

## IElectraSubtitlesModule::GetModularFeatureName

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Public/IElectraSubtitleModule.h, строка 55 · function

```
FName IElectraSubtitlesModule::GetModularFeatureName()
```

AST · строки 55–59

```
57 Объявляет — static FName FeatureName = FName(TEXT("ElectraSubtitles"));
58 Возвращает FeatureName
```

<a id="sym-449210"></a>

## MediaRunnablePrivate::AsyncWorkerThreadFN

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 16 · function

```
void MediaRunnablePrivate::AsyncWorkerThreadFN()
```

AST · строки 16–26

```
18 Цикл с условием — while(!bEndForShutdown)
20   Объявляет — TFunction<void()> AsyncRunFN = AsyncFunctionsToRun.ReceiveMessage();
21   Если (AsyncRunFN)
23     Вызывает AsyncRunFN()
```

<a id="sym-449211"></a>

## FMediaRunnable::Startup

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 30 · function

```
void FMediaRunnable::Startup()
```

AST · строки 30–35

```
32 Записывает в MediaRunnablePrivate::bEndForShutdown значение false
33 Записывает в MediaRunnablePrivate::AsyncExecutionThread значение new FMediaThread("Electra::ExecAsync")
34 Вызывает MediaRunnablePrivate::AsyncExecutionThread->ThreadStart(FMediaRunnable::FStartDelegate::CreateStatic(&MediaRunnablePrivate::AsyncWorkerThreadFN))
```

<a id="sym-449212"></a>

## FMediaRunnable::Shutdown

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 37 · function

```
void FMediaRunnable::Shutdown()
```

AST · строки 37–50

```
39 Вызывает check(MediaRunnablePrivate::AsyncExecutionThread)
41 Объявляет — TFunction<void()> FinishTask = []() { MediaRunnablePrivate::bEndForShutdown = true; };
45 Вызывает EnqueueAsyncTask(MoveTemp(FinishTask))
47 Вызывает MediaRunnablePrivate::AsyncExecutionThread->ThreadWaitDone()
48 Операция — delete MediaRunnablePrivate::AsyncExecutionThread
49 Записывает в MediaRunnablePrivate::AsyncExecutionThread значение nullptr
```

<a id="sym-449213"></a>

## FMediaRunnable::Shutdown::__anon89f7387a0102

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 42 · function

```
FMediaRunnable::Shutdown::__anon89f7387a0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Записывает в MediaRunnablePrivate::bEndForShutdown значение true
```

<a id="sym-449214"></a>

## FMediaRunnable::EnqueueAsyncTask

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 52 · function

```
void FMediaRunnable::EnqueueAsyncTask(TFunction<void ()> && InFunctionToExecuteOnAsyncThread)
```

AST · строки 52–55

```
54 Вызывает MediaRunnablePrivate::AsyncFunctionsToRun.SendMessage(MoveTemp(InFunctionToExecuteOnAsyncThread))
```

<a id="sym-449215"></a>

## FMediaRunnable::Create

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 71 · function

```
FMediaRunnable * FMediaRunnable::Create(int32 InCoreAffinityMask,EThreadPriority InPriority,uint32 InStackSize,const FString & InThreadName)
```

AST · строки 71–89

```
73 Объявляет — uint64 AffinityMask = (uint32)InCoreAffinityMask;
74 Если (InCoreAffinityMask == 0 || InCoreAffinityMask == -1)
76   Записывает в AffinityMask значение FPlatformAffinity::GetNoAffinityMask()
79 Объявляет — FMediaRunnable* t = new FMediaRunnable;
80 Если (t)
82   Записывает в t->ThreadPriority значение InPriority
83   Записывает в t->InitialCoreAffinity значение AffinityMask
84   Записывает в t->StackSize значение Align((uint32)InStackSize, 16384)
85   Записывает в t->ThreadName значение InThreadName
86   Записывает в t->bIsStarted значение false
88 Возвращает t
```

<a id="sym-449216"></a>

## FMediaRunnable::Destroy

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 95 · function

```
void FMediaRunnable::Destroy(FMediaRunnable * InMediaRunnable)
```

AST · строки 95–98

```
97 Операция — delete InMediaRunnable
```

<a id="sym-449217"></a>

## FMediaRunnable::Start

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 107 · function

```
void FMediaRunnable::Start(FMediaRunnable::FStartDelegate Entry,bool bWaitRunning)
```

AST · строки 107–119

```
110 Записывает в EntryFunction значение Entry
112 Вызывает StartInternal()
115 Если (bWaitRunning)
117   Вызывает SignalRunning->Wait()
```

<a id="sym-449218"></a>

## FMediaRunnable::SetDoneSignal

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 129 · function

```
void FMediaRunnable::SetDoneSignal(FMediaEvent * InDoneSignal)
```

AST · строки 129–133

```
131 Объявляет — FScopeLock Lock(&StateAccessMutex);
132 Записывает в DoneSignal значение InDoneSignal
```

<a id="sym-449219"></a>

## FMediaRunnable::StartInternal

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 140 · function

```
void FMediaRunnable::StartInternal()
```

AST · строки 140–150

```
144 Записывает в MediaThreadRunnable значение FRunnableThread::Create(this, *ThreadName)
145 Вызывает checkf(MediaThreadRunnable, TEXT("Could not create RunnableThread!"))
146 Если (MediaThreadRunnable)
148   Записывает в bIsStarted значение true
```

<a id="sym-449220"></a>

## FMediaRunnable::Run

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 158 · function

```
uint32 FMediaRunnable::Run()
```

AST · строки 158–163

```
160 Вызывает SignalRunning->Trigger()
161 Вызывает EntryFunction.Execute()
162 Возвращает 0
```

<a id="sym-449221"></a>

## FMediaRunnable::Exit

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 172 · function

```
void FMediaRunnable::Exit()
```

AST · строки 172–183

```
174 Вызывает StateAccessMutex.Lock()
175 Записывает в bIsStarted значение false
176 Объявляет — FMediaEvent* Sig = DoneSignal;
177 Записывает в DoneSignal значение nullptr
178 Вызывает StateAccessMutex.Unlock()
179 Если (Sig)
181   Вызывает Sig->Signal()
```

<a id="sym-449222"></a>

## FMediaRunnable::FMediaRunnable

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 190 · function

```
FMediaRunnable::FMediaRunnable()
```

AST · строки 190–202

```
192 Записывает в MediaThreadRunnable значение nullptr
194 Записывает в ThreadPriority значение TPri_Normal
195 Записывает в StackSize значение 0
197 Записывает в DoneSignal значение nullptr
198 Записывает в bIsStarted значение false
200 Записывает в InitialCoreAffinity значение FPlatformAffinity::GetNoAffinityMask()
201 Записывает в SignalRunning значение FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-449223"></a>

## FMediaRunnable::~FMediaRunnable

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 210 · function

```
FMediaRunnable::~FMediaRunnable()
```

AST · строки 210–214

```
212 Операция — delete MediaThreadRunnable
213 Вызывает FPlatformProcess::ReturnSynchEventToPool(SignalRunning)
```

<a id="sym-449224"></a>

## FMediaRunnable::ChangePriority

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 229 · function

```
EThreadPriority FMediaRunnable::ChangePriority(EThreadPriority newPriority)
```

AST · строки 229–235

```
231 Вызывает checkf(!bIsStarted, TEXT("FMediaRunnable::ChangePriority: Missing interface how to change thread priortity when thread was already started"))
232 Объявляет — EThreadPriority prevPrio = ThreadPriority;
233 Записывает в ThreadPriority значение newPriority
234 Возвращает prevPrio
```

<a id="sym-449225"></a>

## FMediaRunnable::SetName

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 244 · function

```
void FMediaRunnable::SetName(const FString & InThreadName)
```

AST · строки 244–248

```
246 Вызывает checkf(!bIsStarted, TEXT("FMediaRunnable::Name: Cannot set name when thread is already running"))
247 Записывает в ThreadName значение InThreadName
```

<a id="sym-449226"></a>

## FMediaThread::FMediaThread

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 258 · function

```
FMediaThread::FMediaThread(const char * AnsiName)
```

AST · строки 258–267

```
259 Инициализирует — : MediaRunnable(nullptr) , Priority(TPri_Normal) , StackSize(0) , CoreAffinity(0) , bIsStarted(false) , bWaitDoneOnDelete(false)
266 Вызывает ThreadSetName(AnsiName)
```

<a id="sym-449227"></a>

## FMediaThread::~FMediaThread

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 275 · function

```
FMediaThread::~FMediaThread()
```

AST · строки 275–285

```
277 Если (bWaitDoneOnDelete && bIsStarted)
279   Вызывает SigDone.Wait()
281 Если (MediaRunnable)
283   Вызывает FMediaRunnable::Destroy(MediaRunnable)
```

<a id="sym-449228"></a>

## FMediaThread::ThreadSetPriority

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 294 · function

```
void FMediaThread::ThreadSetPriority(EThreadPriority InPriority)
```

AST · строки 294–301

```
296 Записывает в Priority значение InPriority
297 Если (MediaRunnable)
299   Вызывает MediaRunnable->ChangePriority(Priority)
```

<a id="sym-449229"></a>

## FMediaThread::ThreadSetCoreAffinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 311 · function

```
void FMediaThread::ThreadSetCoreAffinity(int32 coreAffinity)
```

AST · строки 311–315

```
313 Вызывает checkf(!bIsStarted, TEXT("not while the thread is already running!"))
314 Записывает в CoreAffinity значение coreAffinity
```

<a id="sym-449230"></a>

## FMediaThread::ThreadSetStackSize

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 325 · function

```
void FMediaThread::ThreadSetStackSize(uint32 stackSize)
```

AST · строки 325–329

```
327 Вызывает checkf(!bIsStarted, TEXT("not while the thread is already running!"))
328 Записывает в StackSize значение stackSize
```

<a id="sym-449231"></a>

## FMediaThread::ThreadSetName

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 339 · function

```
void FMediaThread::ThreadSetName(const char * InAnsiThreadName)
```

AST · строки 339–343

```
341 Вызывает checkf(!bIsStarted, TEXT("not while the thread is already running!"))
342 Записывает в ThreadName значение FString(InAnsiThreadName)
```

<a id="sym-449232"></a>

## FMediaThread::ThreadRename

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 353 · function

```
void FMediaThread::ThreadRename(const char * InAnsiThreadName)
```

AST · строки 353–358

```
355 Вызывает checkf(bIsStarted, TEXT("only while the thread is already running!"))
356 Записывает в ThreadName значение FString(InAnsiThreadName)
357 Вызывает MediaRunnable->SetName(ThreadName)
```

<a id="sym-449233"></a>

## FMediaThread::ThreadWaitDoneOnDelete

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 368 · function

```
void FMediaThread::ThreadWaitDoneOnDelete(bool bWait)
```

Выполняет присваивание bWaitDoneOnDelete из bWait. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в bWaitDoneOnDelete значение bWait
```

<a id="sym-449234"></a>

## FMediaThread::ThreadWaitDone

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 379 · function

```
void FMediaThread::ThreadWaitDone(void)
```

AST · строки 379–383

```
381 Вызывает checkf(bIsStarted, TEXT("thread not started"))
382 Вызывает SigDone.Wait()
```

<a id="sym-449235"></a>

## FMediaThread::ThreadStart

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 393 · function

```
void FMediaThread::ThreadStart(FMediaRunnable::FStartDelegate EntryFunction)
```

AST · строки 393–399

```
395 Записывает в MediaRunnable значение FMediaRunnable::Create(CoreAffinity, Priority, StackSize, ThreadName)
396 Вызывает MediaRunnable->SetDoneSignal(&SigDone)
397 Записывает в bIsStarted значение true
398 Вызывает MediaRunnable->Start(EntryFunction, false)
```

<a id="sym-449236"></a>

## FMediaThread::ThreadReset

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Core/MediaThreads.cpp, строка 407 · function

```
void FMediaThread::ThreadReset()
```

AST · строки 407–417

```
409 Вызывает check(!bIsStarted || (bIsStarted && SigDone.IsSignaled()))
410 Если (MediaRunnable)
412   Вызывает FMediaRunnable::Destroy(MediaRunnable)
414 Записывает в MediaRunnable значение nullptr
415 Записывает в bIsStarted значение false
416 Вызывает SigDone.Reset()
```

<a id="sym-449237"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ElectraBaseModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraBase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-449238"></a>

## FElectraBaseModule::StartupModule

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ElectraBaseModule.cpp, строка 23 · function

```
void FElectraBaseModule::StartupModule()
```

AST · строки 23–30

```
25 Если (!bInitialized)
27   Записывает в bInitialized значение true
28   Вызывает FMediaRunnable::Startup()
```

<a id="sym-449239"></a>

## FElectraBaseModule::ShutdownModule

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ElectraBaseModule.cpp, строка 32 · function

```
void FElectraBaseModule::ShutdownModule()
```

AST · строки 32–38

```
34 Если (bInitialized)
36   Вызывает FMediaRunnable::Shutdown()
```

<a id="sym-449240"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ElectraBaseModule.cpp, строка 44 · prototype

```
IMPLEMENT_MODULE(FElectraBaseModule,ElectraBase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-449241"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ElectraBaseModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-449242"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 8 · function

```
Electra::FVariantValue::FVariantValue()
```

AST · строки 8–11

```
9 Инициализирует — : DataType(EDataType::TypeUninitialized)
10 Пустое тело функции.
```

<a id="sym-449243"></a>

## Electra::FVariantValue::~FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 13 · function

```
Electra::FVariantValue::~FVariantValue()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Clear()
```

<a id="sym-449244"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 18 · function

```
Electra::FVariantValue::FVariantValue(const FVariantValue & rhs)
```

AST · строки 18–22

```
19 Инициализирует — : DataType(EDataType::TypeUninitialized)
21 Вызывает CopyInternal(rhs)
```

<a id="sym-449245"></a>

## Electra::FVariantValue::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 24 · function

```
FVariantValue & Electra::FVariantValue::operator =(const FVariantValue & rhs)
```

Границы Ctags · строки 24–31

```
26 Если (this != &rhs)
28   Вызывает CopyInternal(rhs)
30 Возвращает *this
```

<a id="sym-449246"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 34 · function

```
Electra::FVariantValue::FVariantValue(const FString & StringValue)
```

AST · строки 34–38

```
35 Инициализирует — : DataType(EDataType::TypeUninitialized)
37 Вызывает Set(StringValue)
```

<a id="sym-449247"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 40 · function

```
Electra::FVariantValue::FVariantValue(const double DoubleValue)
```

AST · строки 40–44

```
41 Инициализирует — : DataType(EDataType::TypeUninitialized)
43 Вызывает Set(DoubleValue)
```

<a id="sym-449248"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 46 · function

```
Electra::FVariantValue::FVariantValue(const int64 Int64Value)
```

AST · строки 46–50

```
47 Инициализирует — : DataType(EDataType::TypeUninitialized)
49 Вызывает Set(Int64Value)
```

<a id="sym-449249"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 52 · function

```
Electra::FVariantValue::FVariantValue(const bool BoolValue)
```

AST · строки 52–56

```
53 Инициализирует — : DataType(EDataType::TypeUninitialized)
55 Вызывает Set(BoolValue)
```

<a id="sym-449250"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 58 · function

```
Electra::FVariantValue::FVariantValue(const FTimeValue & TimeValue)
```

AST · строки 58–62

```
59 Инициализирует — : DataType(EDataType::TypeUninitialized)
61 Вызывает Set(TimeValue)
```

<a id="sym-449251"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 64 · function

```
Electra::FVariantValue::FVariantValue(const FTimespan & TimespanValue)
```

AST · строки 64–68

```
65 Инициализирует — : DataType(EDataType::TypeUninitialized)
67 Вызывает Set(TimespanValue)
```

<a id="sym-449252"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 70 · function

```
Electra::FVariantValue::FVariantValue(const FTimecode & TimecodeValue)
```

AST · строки 70–74

```
71 Инициализирует — : DataType(EDataType::TypeUninitialized)
73 Вызывает Set(TimecodeValue)
```

<a id="sym-449253"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 76 · function

```
Electra::FVariantValue::FVariantValue(const FFrameRate & FramerateValue)
```

AST · строки 76–80

```
77 Инициализирует — : DataType(EDataType::TypeUninitialized)
79 Вызывает Set(FramerateValue)
```

<a id="sym-449254"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 82 · function

```
Electra::FVariantValue::FVariantValue(void * PointerValue)
```

AST · строки 82–86

```
83 Инициализирует — : DataType(EDataType::TypeUninitialized)
85 Вызывает Set(PointerValue)
```

<a id="sym-449255"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 88 · function

```
Electra::FVariantValue::FVariantValue(const TArray<uint8> & ArrayValue)
```

AST · строки 88–92

```
89 Инициализирует — : DataType(EDataType::TypeUninitialized)
91 Вызывает Set(ArrayValue)
```

<a id="sym-449256"></a>

## Electra::FVariantValue::CopyInternal

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 95 · function

```
void Electra::FVariantValue::CopyInternal(const FVariantValue & FromOther)
```

AST · строки 95–170

```
97 Выбор ветви — switch(FromOther.DataType)
99   Ветка EDataType::TypeUninitialized
101     Вызывает Clear()
102     Выходит из ближайшего цикла или switch — break;
104   Ветка EDataType::TypeFString
106     Вызывает Set(FromOther.GetFString())
107     Выходит из ближайшего цикла или switch — break;
109   Ветка EDataType::TypeDouble
111     Вызывает Set(FromOther.GetDouble())
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EDataType::TypeInt64
116     Вызывает Set(FromOther.GetInt64())
117     Выходит из ближайшего цикла или switch — break;
119   Ветка EDataType::TypeBoolean
121     Вызывает Set(FromOther.GetBool())
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EDataType::TypeTimeValue
126     Вызывает Set(FromOther.GetTimeValue())
127     Выходит из ближайшего цикла или switch — break;
129   Ветка EDataType::TypeTimespanValue
131     Вызывает Set(FromOther.GetTimespan())
132     Выходит из ближайшего цикла или switch — break;
134   Ветка EDataType::TypeTimecodeValue
136     Вызывает Set(FromOther.GetTimecode())
137     Выходит из ближайшего цикла или switch — break;
139   Ветка EDataType::TypeFramerateValue
141     Вызывает Set(FromOther.GetFramerate())
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EDataType::TypeVoidPointer
146     Вызывает Set(FromOther.GetPointer())
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EDataType::TypeSharedPointer
151     Вызывает Clear()
152     Объявляет — FSharedPtrHolderBase* Pointer = reinterpret_cast<FSharedPtrHolderBase*>(&DataBuffer);
153     Объявляет — const FSharedPtrHolderBase* OtherPointer = reinterpret_cast<const FSharedPtrHolderBase*>(&FromOther.DataBuffer);
154     Вызывает OtherPointer->SetValueOn(Pointer)
155     Записывает в DataType значение FromOther.DataType
156     Выходит из ближайшего цикла или switch — break;
158   Ветка EDataType::TypeU8Array
160     Вызывает Set(FromOther.GetArray())
161     Выходит из ближайшего цикла или switch — break;
163   Ветка default
165     Вызывает Clear()
166     Вызывает check(!"Whoops")
167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-449257"></a>

## Electra::FVariantValue::ToFVariant

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 172 · function

```
FVariant Electra::FVariantValue::ToFVariant() const
```

AST · строки 172–217

```
174 Выбор ветви — switch(GetDataType())
176   Ветка EDataType::TypeFString
178     Возвращает FVariant(GetFString())
180   Ветка EDataType::TypeDouble
182     Возвращает FVariant(GetDouble())
184   Ветка EDataType::TypeInt64
186     Возвращает FVariant(GetInt64())
188   Ветка EDataType::TypeBoolean
190     Возвращает FVariant(GetBool())
192   Ветка EDataType::TypeTimeValue
194     Возвращает FVariant(GetTimeValue().GetAsTimespan())
196   Ветка EDataType::TypeTimespanValue
198     Возвращает FVariant(GetTimespan())
200   Ветка EDataType::TypeVoidPointer
202     Возвращает FVariant(reinterpret_cast<uint64>(GetPointer()))
204   Ветка EDataType::TypeU8Array
206     Возвращает FVariant(GetArray())
209   Ветка EDataType::TypeTimecodeValue
210   Ветка EDataType::TypeFramerateValue
211   Ветка EDataType::TypeSharedPointer
212   Ветка default
214     Возвращает FVariant()
```

<a id="sym-449258"></a>

## Electra::FVariantValue::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 219 · function

```
void Electra::FVariantValue::Clear()
```

AST с фрагментами · строки 219–280

```
221 Выбор ветви — switch(DataType)
223   Ветка EDataType::TypeFString
225     Объявляет — FString* Str = reinterpret_cast<FString*>(&DataBuffer);
226     Вызывает Str->~FString()
227     Выходит из ближайшего цикла или switch — break;
229   Ветка EDataType::TypeTimeValue
231     Объявляет — FTimeValue* Time = reinterpret_cast<FTimeValue*>(&DataBuffer);
232     Вызывает Time->~FTimeValue()
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EDataType::TypeTimespanValue
237     Объявляет — FTimespan* Timespan = reinterpret_cast<FTimespan*>(&DataBuffer);
238     Вызывает Timespan->~FTimespan()
239     Выходит из ближайшего цикла или switch — break;
241   Ветка EDataType::TypeTimecodeValue
243     Объявляет — FTimecode* Timecode = reinterpret_cast<FTimecode*>(&DataBuffer);
244     Вызывает Timecode->~FTimecode()
245     Выходит из ближайшего цикла или switch — break;
247   Ветка EDataType::TypeFramerateValue
249     Объявляет — FFrameRate* Framerate = reinterpret_cast<FFrameRate*>(&DataBuffer);
250     Вызывает Framerate->~FFrameRate()
251     Выходит из ближайшего цикла или switch — break;
253   Ветка EDataType::TypeUninitialized
254   Ветка EDataType::TypeDouble
255   Ветка EDataType::TypeInt64
256   Ветка EDataType::TypeBoolean
257   Ветка EDataType::TypeVoidPointer
259     Выходит из ближайшего цикла или switch — break;
261   Ветка EDataType::TypeSharedPointer
263     Объявляет — FSharedPtrHolderBase* Pointer = reinterpret_cast<FSharedPtrHolderBase*>(&DataBuffer);
264     Вызывает Pointer->~FSharedPtrHolderBase()
265     Выходит из ближайшего цикла или switch — break;
267   Ветка EDataType::TypeU8Array
269     Объявляет — TArray<uint8>* Array = reinterpret_cast<TArray<uint8>*>(&DataBuffer);
270     Операция — Array->~TArray<uint8>()
271     Выходит из ближайшего цикла или switch — break;
273   Ветка default
275     Вызывает check(!"Whoops")
276     Выходит из ближайшего цикла или switch — break;
279 Записывает в DataType значение EDataType::TypeUninitialized
```

<a id="sym-449259"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 283 · function

```
FVariantValue & Electra::FVariantValue::Set(const FString & StringValue)
```

Границы Ctags · строки 283–290

```
285 Вызывает Clear()
286 Объявляет — FString* Str = reinterpret_cast<FString*>(&DataBuffer);
287 Операция — new ((void *)Str) FString(StringValue)
288 Записывает в DataType значение EDataType::TypeFString
289 Возвращает *this
```

<a id="sym-449260"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 292 · function

```
FVariantValue & Electra::FVariantValue::Set(const double DoubleValue)
```

Границы Ctags · строки 292–299

```
294 Вызывает Clear()
295 Объявляет — double* ValuePtr = reinterpret_cast<double*>(&DataBuffer);
296 Записывает в *ValuePtr значение DoubleValue
297 Записывает в DataType значение EDataType::TypeDouble
298 Возвращает *this
```

<a id="sym-449261"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 301 · function

```
FVariantValue & Electra::FVariantValue::Set(const int64 Int64Value)
```

Границы Ctags · строки 301–308

```
303 Вызывает Clear()
304 Объявляет — int64* ValuePtr = reinterpret_cast<int64*>(&DataBuffer);
305 Записывает в *ValuePtr значение Int64Value
306 Записывает в DataType значение EDataType::TypeInt64
307 Возвращает *this
```

<a id="sym-449262"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 310 · function

```
FVariantValue & Electra::FVariantValue::Set(const bool BoolValue)
```

Границы Ctags · строки 310–317

```
312 Вызывает Clear()
313 Объявляет — bool* ValuePtr = reinterpret_cast<bool*>(&DataBuffer);
314 Записывает в *ValuePtr значение BoolValue
315 Записывает в DataType значение EDataType::TypeBoolean
316 Возвращает *this
```

<a id="sym-449263"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 319 · function

```
FVariantValue & Electra::FVariantValue::Set(const FTimeValue & TimeValue)
```

Границы Ctags · строки 319–326

```
321 Вызывает Clear()
322 Объявляет — FTimeValue* ValuePtr = reinterpret_cast<FTimeValue*>(&DataBuffer);
323 Записывает в *ValuePtr значение TimeValue
324 Записывает в DataType значение EDataType::TypeTimeValue
325 Возвращает *this
```

<a id="sym-449264"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 328 · function

```
FVariantValue & Electra::FVariantValue::Set(const FTimespan & TimespanValue)
```

Границы Ctags · строки 328–335

```
330 Вызывает Clear()
331 Объявляет — FTimespan* ValuePtr = reinterpret_cast<FTimespan*>(&DataBuffer);
332 Записывает в *ValuePtr значение TimespanValue
333 Записывает в DataType значение EDataType::TypeTimespanValue
334 Возвращает *this
```

<a id="sym-449265"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 337 · function

```
FVariantValue & Electra::FVariantValue::Set(const FTimecode & TimecodeValue)
```

Границы Ctags · строки 337–344

```
339 Вызывает Clear()
340 Объявляет — FTimecode* ValuePtr = reinterpret_cast<FTimecode*>(&DataBuffer);
341 Записывает в *ValuePtr значение TimecodeValue
342 Записывает в DataType значение EDataType::TypeTimecodeValue
343 Возвращает *this
```

<a id="sym-449266"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 346 · function

```
FVariantValue & Electra::FVariantValue::Set(const FFrameRate & FramerateValue)
```

Границы Ctags · строки 346–353

```
348 Вызывает Clear()
349 Объявляет — FFrameRate* ValuePtr = reinterpret_cast<FFrameRate*>(&DataBuffer);
350 Записывает в *ValuePtr значение FramerateValue
351 Записывает в DataType значение EDataType::TypeFramerateValue
352 Возвращает *this
```

<a id="sym-449267"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 355 · function

```
FVariantValue & Electra::FVariantValue::Set(void * PointerValue)
```

Границы Ctags · строки 355–362

```
357 Вызывает Clear()
358 Объявляет — void** ValuePtr = reinterpret_cast<void**>(&DataBuffer);
359 Записывает в *ValuePtr значение PointerValue
360 Записывает в DataType значение EDataType::TypeVoidPointer
361 Возвращает *this
```

<a id="sym-449268"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 364 · function

```
FVariantValue & Electra::FVariantValue::Set(const TArray<uint8> & ArrayValue)
```

Границы Ctags · строки 364–371

```
366 Вызывает Clear()
367 Объявляет — TArray<uint8>* ValuePtr = reinterpret_cast<TArray<uint8>*>(&DataBuffer);
368 Операция — new(ValuePtr) TArray<uint8>(ArrayValue)
369 Записывает в DataType значение EDataType::TypeU8Array
370 Возвращает *this
```

<a id="sym-449269"></a>

## Electra::FVariantValue::GetFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 373 · function

```
const FString & Electra::FVariantValue::GetFString() const
```

Границы Ctags · строки 373–385

```
375 Если (ensure(DataType == EDataType::TypeFString))
377   Объявляет — const FString* Str = reinterpret_cast<const FString*>(&DataBuffer);
378   Возвращает *Str
380 Иначе
382   Объявляет — static FString Empty;
383   Возвращает Empty
```

<a id="sym-449270"></a>

## Electra::FVariantValue::GetDouble

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 387 · function

```
const double & Electra::FVariantValue::GetDouble() const
```

Границы Ctags · строки 387–399

```
389 Если (ensure(DataType == EDataType::TypeDouble))
391   Объявляет — const double* Dbl = reinterpret_cast<const double*>(&DataBuffer);
392   Возвращает *Dbl
394 Иначе
396   Объявляет — static double Empty = 0.0;
397   Возвращает Empty
```

<a id="sym-449271"></a>

## Electra::FVariantValue::GetInt64

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 401 · function

```
const int64 & Electra::FVariantValue::GetInt64() const
```

Границы Ctags · строки 401–413

```
403 Если (ensure(DataType == EDataType::TypeInt64))
405   Объявляет — const int64* Int = reinterpret_cast<const int64*>(&DataBuffer);
406   Возвращает *Int
408 Иначе
410   Объявляет — static int64 Empty = 0;
411   Возвращает Empty
```

<a id="sym-449272"></a>

## Electra::FVariantValue::GetBool

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 415 · function

```
const bool & Electra::FVariantValue::GetBool() const
```

Границы Ctags · строки 415–427

```
417 Если (ensure(DataType == EDataType::TypeBoolean))
419   Объявляет — const bool* Bool = reinterpret_cast<const bool*>(&DataBuffer);
420   Возвращает *Bool
422 Иначе
424   Объявляет — static bool Empty = false;
425   Возвращает Empty
```

<a id="sym-449273"></a>

## Electra::FVariantValue::GetTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 429 · function

```
const FTimeValue & Electra::FVariantValue::GetTimeValue() const
```

Границы Ctags · строки 429–441

```
431 Если (ensure(DataType == EDataType::TypeTimeValue))
433   Объявляет — const FTimeValue* Time = reinterpret_cast<const FTimeValue*>(&DataBuffer);
434   Возвращает *Time
436 Иначе
438   Объявляет — static FTimeValue Empty;
439   Возвращает Empty
```

<a id="sym-449274"></a>

## Electra::FVariantValue::GetTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 443 · function

```
const FTimespan & Electra::FVariantValue::GetTimespan() const
```

Границы Ctags · строки 443–455

```
445 Если (ensure(DataType == EDataType::TypeTimespanValue))
447   Объявляет — const FTimespan* Timespan = reinterpret_cast<const FTimespan*>(&DataBuffer);
448   Возвращает *Timespan
450 Иначе
452   Объявляет — static FTimespan Empty;
453   Возвращает Empty
```

<a id="sym-449275"></a>

## Electra::FVariantValue::GetTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 457 · function

```
const FTimecode & Electra::FVariantValue::GetTimecode() const
```

Границы Ctags · строки 457–469

```
459 Если (ensure(DataType == EDataType::TypeTimecodeValue))
461   Объявляет — const FTimecode* Timecode = reinterpret_cast<const FTimecode*>(&DataBuffer);
462   Возвращает *Timecode
464 Иначе
466   Объявляет — static FTimecode Empty;
467   Возвращает Empty
```

<a id="sym-449276"></a>

## Electra::FVariantValue::GetFramerate

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 471 · function

```
const FFrameRate & Electra::FVariantValue::GetFramerate() const
```

Границы Ctags · строки 471–483

```
473 Если (ensure(DataType == EDataType::TypeFramerateValue))
475   Объявляет — const FFrameRate* Framerate = reinterpret_cast<const FFrameRate*>(&DataBuffer);
476   Возвращает *Framerate
478 Иначе
480   Объявляет — static FFrameRate Empty;
481   Возвращает Empty
```

<a id="sym-449277"></a>

## Electra::FVariantValue::GetPointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 485 · function

```
void * const & Electra::FVariantValue::GetPointer() const
```

Границы Ctags · строки 485–497

```
487 Если (ensure(DataType == EDataType::TypeVoidPointer))
489   Объявляет — void** Pointer = (void**)&DataBuffer;
490   Возвращает *Pointer
492 Иначе
494   Объявляет — static void* Empty = nullptr;
495   Возвращает Empty
```

<a id="sym-449278"></a>

## Electra::FVariantValue::GetArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 499 · function

```
const TArray<uint8> & Electra::FVariantValue::GetArray() const
```

Границы Ctags · строки 499–511

```
501 Если (ensure(DataType == EDataType::TypeU8Array))
503   Объявляет — const TArray<uint8>* Array = reinterpret_cast<const TArray<uint8>*>(&DataBuffer);
504   Возвращает *Array
506 Иначе
508   Объявляет — static TArray<uint8> Empty;
509   Возвращает Empty
```

<a id="sym-449279"></a>

## Electra::FVariantValue::SafeGetFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 514 · function

```
const FString & Electra::FVariantValue::SafeGetFString(const FString & Default) const
```

Границы Ctags · строки 514–522

```
516 Если (DataType == EDataType::TypeFString)
518   Объявляет — const FString* Str = reinterpret_cast<const FString*>(&DataBuffer);
519   Возвращает *Str
521 Возвращает Default
```

<a id="sym-449280"></a>

## Electra::FVariantValue::SafeGetDouble

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 524 · function

```
double Electra::FVariantValue::SafeGetDouble(double Default) const
```

AST · строки 524–532

```
526 Если (DataType == EDataType::TypeDouble)
528   Объявляет — const double* Dbl = reinterpret_cast<const double*>(&DataBuffer);
529   Возвращает *Dbl
531 Возвращает Default
```

<a id="sym-449281"></a>

## Electra::FVariantValue::SafeGetInt64

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 534 · function

```
int64 Electra::FVariantValue::SafeGetInt64(int64 Default) const
```

AST · строки 534–542

```
536 Если (DataType == EDataType::TypeInt64)
538   Объявляет — const int64* Int = reinterpret_cast<const int64*>(&DataBuffer);
539   Возвращает *Int
541 Возвращает Default
```

<a id="sym-449282"></a>

## Electra::FVariantValue::SafeGetBool

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 544 · function

```
bool Electra::FVariantValue::SafeGetBool(bool Default) const
```

AST · строки 544–552

```
546 Если (DataType == EDataType::TypeBoolean)
548   Объявляет — const bool* Bool = reinterpret_cast<const bool*>(&DataBuffer);
549   Возвращает *Bool
551 Возвращает Default
```

<a id="sym-449283"></a>

## Electra::FVariantValue::SafeGetTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 554 · function

```
FTimeValue Electra::FVariantValue::SafeGetTimeValue(const FTimeValue & Default) const
```

AST · строки 554–562

```
556 Если (DataType == EDataType::TypeTimeValue)
558   Объявляет — const FTimeValue* Time = reinterpret_cast<const FTimeValue*>(&DataBuffer);
559   Возвращает *Time
561 Возвращает Default
```

<a id="sym-449284"></a>

## Electra::FVariantValue::SafeGetTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 564 · function

```
FTimespan Electra::FVariantValue::SafeGetTimespan(const FTimespan & Default) const
```

AST · строки 564–572

```
566 Если (DataType == EDataType::TypeTimespanValue)
568   Объявляет — const FTimespan* Timespan = reinterpret_cast<const FTimespan*>(&DataBuffer);
569   Возвращает *Timespan
571 Возвращает Default
```

<a id="sym-449285"></a>

## Electra::FVariantValue::SafeGetTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 574 · function

```
FTimecode Electra::FVariantValue::SafeGetTimecode(const FTimecode & Default) const
```

AST · строки 574–582

```
576 Если (DataType == EDataType::TypeTimecodeValue)
578   Объявляет — const FTimecode* Timecode = reinterpret_cast<const FTimecode*>(&DataBuffer);
579   Возвращает *Timecode
581 Возвращает Default
```

<a id="sym-449286"></a>

## Electra::FVariantValue::SafeGetFramerate

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 584 · function

```
FFrameRate Electra::FVariantValue::SafeGetFramerate(const FFrameRate & Default) const
```

AST · строки 584–592

```
586 Если (DataType == EDataType::TypeFramerateValue)
588   Объявляет — const FFrameRate* Framerate = reinterpret_cast<const FFrameRate*>(&DataBuffer);
589   Возвращает *Framerate
591 Возвращает Default
```

<a id="sym-449287"></a>

## Electra::FVariantValue::SafeGetPointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 595 · function

```
void * Electra::FVariantValue::SafeGetPointer(void * Default) const
```

AST · строки 595–603

```
597 Если (DataType == EDataType::TypeVoidPointer)
599   Объявляет — void** Pointer = (void**)&DataBuffer;
600   Возвращает *Pointer
602 Возвращает Default
```

<a id="sym-449288"></a>

## Electra::FVariantValue::SafeGetArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 605 · function

```
const TArray<uint8> & Electra::FVariantValue::SafeGetArray() const
```

Границы Ctags · строки 605–617

```
607 Если (DataType == EDataType::TypeU8Array)
609   Объявляет — const TArray<uint8>* Array = reinterpret_cast<const TArray<uint8>*>(&DataBuffer);
610   Возвращает *Array
612 Иначе
614   Объявляет — static TArray<uint8> Empty;
615   Возвращает Empty
```

<a id="sym-449289"></a>

## Electra::FParamDict::FParamDict

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 624 · function

```
Electra::FParamDict::FParamDict(const FParamDict & Other)
```

Передаёт управление InternalCopy с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает InternalCopy(Other)
```

<a id="sym-449290"></a>

## Electra::FParamDict::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 629 · function

```
FParamDict & Electra::FParamDict::operator =(const FParamDict & Other)
```

Границы Ctags · строки 629–636

```
631 Если (&Other != this)
633   Вызывает InternalCopy(Other)
635 Возвращает *this
```

<a id="sym-449291"></a>

## Electra::FParamDict::InternalCopy

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 638 · function

```
void Electra::FParamDict::InternalCopy(const FParamDict & Other)
```

Выполняет присваивание Dictionary из Other.Dictionary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 638–641

```
640 Записывает в Dictionary значение Other.Dictionary
```

<a id="sym-449292"></a>

## Electra::FParamDict::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 643 · function

```
void Electra::FParamDict::Clear()
```

Передаёт управление Dictionary.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 643–646

```
645 Вызывает Dictionary.Empty()
```

<a id="sym-449293"></a>

## Electra::FParamDict::HaveKey

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 648 · function

```
bool Electra::FParamDict::HaveKey(const FName & Key) const
```

AST · строки 648–651

```
650 Возвращает Dictionary.Find(Key) != nullptr
```

<a id="sym-449294"></a>

## Electra::FParamDict::GetValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 653 · function

```
FVariantValue Electra::FParamDict::GetValue(const FName & Key) const
```

AST · строки 653–658

```
655 Объявляет — static FVariantValue Empty;
656 Объявляет — const FVariantValue* VariantValue = Dictionary.Find(Key);
657 Возвращает VariantValue ? *VariantValue : Empty
```

<a id="sym-449295"></a>

## Electra::FParamDict::Remove

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 660 · function

```
void Electra::FParamDict::Remove(const FName & Key)
```

Передаёт управление Dictionary.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает Dictionary.Remove(Key)
```

<a id="sym-449296"></a>

## Electra::FParamDict::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 665 · function

```
void Electra::FParamDict::Set(const FName & Key,const FVariantValue & Value)
```

Передаёт управление Dictionary.Emplace с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает Dictionary.Emplace(Key, Value)
```

<a id="sym-449297"></a>

## Electra::FParamDict::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 670 · function

```
void Electra::FParamDict::Set(const FName & Key,FVariantValue && Value)
```

AST · строки 670–673

```
672 Вызывает Dictionary.Emplace(Key, MoveTemp(Value))
```

<a id="sym-449298"></a>

## Electra::FParamDict::GetKeys

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 675 · function

```
void Electra::FParamDict::GetKeys(TArray<FName> & OutKeys) const
```

AST · строки 675–679

```
677 Вызывает OutKeys.Empty()
678 Вызывает Dictionary.GenerateKeyArray(OutKeys)
```

<a id="sym-449299"></a>

## Electra::FParamDict::SetValueFrom

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 681 · function

```
bool Electra::FParamDict::SetValueFrom(FName InKey,const FParamDict & InOther)
```

AST · строки 681–690

```
683 Объявляет — FVariantValue OtherValue = InOther.GetValue(InKey);
684 Объявляет — const bool bOtherHasKey = OtherValue.IsValid();
685 Если (bOtherHasKey)
687   Вызывает Set(InKey, MoveTemp(OtherValue))
689 Возвращает bOtherHasKey
```

<a id="sym-449300"></a>

## Electra::FParamDict::ConvertKeysStartingWithTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 692 · function

```
void Electra::FParamDict::ConvertKeysStartingWithTo(TMap<FString,FVariant> & OutVariantMap,const FString & InKeyStartsWith,const FString & InAddPrefixToKey) const
```

AST · строки 692–714

```
694 Вызывает OutVariantMap.Reserve(Dictionary.Num())
695 Объявляет — FString NewKey;
696 Вызывает NewKey.Reserve(64)
697 Перебор — for(const TPair<FName, FVariantValue>& Pair : Dictionary)
699   Объявляет — FString s(Pair.Key.ToString());
700   Если (!InKeyStartsWith.IsEmpty() && !s.StartsWith(InKeyStartsWith, ESearchCase::CaseSensitive))
702     Переходит к следующей итерации — continue;
705   Записывает в NewKey значение InAddPrefixToKey
706   Вызывает NewKey.Append(s)
708   Объявляет — FVariant ConvertedValue = Pair.Value.ToFVariant();
709   Если (!ConvertedValue.IsEmpty())
711     Вызывает OutVariantMap.Emplace(NewKey, MoveTemp(ConvertedValue))
```

<a id="sym-449301"></a>

## Electra::FParamDict::ConvertTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/ParameterDictionary.cpp, строка 716 · function

```
void Electra::FParamDict::ConvertTo(TMap<FString,FVariant> & OutVariantMap,const FString & InAddPrefixToKey) const
```

AST · строки 716–719

```
718 Вызывает ConvertKeysStartingWithTo(OutVariantMap, FString(), InAddPrefixToKey)
```

<a id="sym-449302"></a>

## Electra::FTimeValue::SetFromTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/PlayerTime.cpp, строка 9 · function

```
FTimeValue & Electra::FTimeValue::SetFromTimeFraction(const FTimeFraction & TimeFraction,int64 InSequenceIndex)
```

Границы Ctags · строки 9–30

```
11 Если (TimeFraction.IsValid())
13   Если (TimeFraction.IsPositiveInfinity())
15     Вызывает SetToPositiveInfinity()
17   Иначе
19     Записывает в HNS значение TimeFraction.GetAsTimebase(10000000)
20     Записывает в bIsInfinity значение false
21     Записывает в bIsValid значение true
22     Записывает в SequenceIndex значение InSequenceIndex
25 Иначе
27   Вызывает SetToInvalid()
29 Возвращает *this
```

<a id="sym-449303"></a>

## Electra::FTimeValue::SetFromND

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/PlayerTime.cpp, строка 32 · function

```
FTimeValue & Electra::FTimeValue::SetFromND(int64 Numerator,uint32 Denominator,int64 InSequenceIndex)
```

Границы Ctags · строки 32–61

```
34 Если (Denominator != 0)
36   Если (Denominator == 10000000)
38     Записывает в HNS значение Numerator
39     Записывает в bIsValid значение true
40     Записывает в bIsInfinity значение HNS == 0x7fffffffffffffffLL || HNS == -0x7fffffffffffffffLL
42   Иначе
42     Если (Numerator >= -922337203685LL && Numerator <= 922337203685LL)
44       Записывает в HNS значение Numerator * 10000000 / Denominator
45       Записывает в bIsValid значение true
46       Записывает в bIsInfinity значение false
48     Иначе
50       Вызывает SetFromTimeFraction(FTimeFraction(Numerator, Denominator))
53 Иначе
55   Записывает в HNS значение Numerator>=0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL
56   Записывает в bIsValid значение true
57   Записывает в bIsInfinity значение true
59 Записывает в SequenceIndex значение InSequenceIndex
60 Возвращает *this
```

<a id="sym-449304"></a>

## Electra::FTimeValue::GetAsTimebase

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/PlayerTime.cpp, строка 71 · function

```
int64 Electra::FTimeValue::GetAsTimebase(uint32 CustomTimebase) const
```

AST · строки 71–97

```
74 Если (!bIsValid)
76   Возвращает 0
78 Иначе
78   Если (bIsInfinity)
80     Возвращает HNS >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL
82   Иначе
82     Если (HNS == 0)
84       Возвращает 0
87 Объявляет — bool bIsNeg = HNS < 0;
88 Объявляет — TBigInt<128> n(bIsNeg ? -HNS : HNS);
89 Объявляет — TBigInt<128> d(10000000);
90 Объявляет — TBigInt<128> s(CustomTimebase);
92 Обновляет n операцией *= с s
93 Обновляет n операцией /= с d
95 Объявляет — int64 r = n.ToInt();
96 Возвращает bIsNeg ? -r : r
```

<a id="sym-449305"></a>

## Electra::StringHelpers::ISO_8859_1_ToFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 10 · function

```
FString Electra::StringHelpers::ISO_8859_1_ToFString(const uint8 * InStringToConvert,int32 InNumCharsToConvert)
```

AST · строки 10–42

```
12 Если (InNumCharsToConvert == 0)
14   Возвращает FString()
16 Иначе
16   Если (InNumCharsToConvert < 0)
18     Цикл — for(InNumCharsToConvert=0; InNumCharsToConvert < 16384 && InStringToConvert[InNumCharsToConvert]; ++InNumCharsToConvert)
21 Объявляет — TArray<uint8> ConvBuf;
22 Вызывает ConvBuf.Reserve(InNumCharsToConvert*2)
23 Цикл — for(int32 i=0; i<InNumCharsToConvert; ++i, ++InStringToConvert)
25   Если (*InStringToConvert == 0x00)
27     Выходит из ближайшего цикла или switch — break;
29   Если (*InStringToConvert >= 0x20 && *InStringToConvert < 0x7f)
31     Вызывает ConvBuf.Add(*InStringToConvert)
33   Иначе
33     Если (*InStringToConvert >= 0xa0)
36       Вызывает ConvBuf.Add(0xc0 | (*InStringToConvert >> 6))
37       Вызывает ConvBuf.Add(0x80 | (*InStringToConvert & 0x3f))
40 Объявляет — auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(ConvBuf.GetData()), ConvBuf.Num());
41 Возвращает FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length())
```

<a id="sym-449306"></a>

## Electra::StringHelpers::FindFirstOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 44 · function

```
int32 Electra::StringHelpers::FindFirstOf(const FString & InString,const FString & SplitAt,int32 FirstPos)
```

AST · строки 44–72

```
46 Если (SplitAt.Len() == 1)
49   Объявляет — const TCHAR& FindMe = SplitAt[0];
50   Цикл — for (int32 i = FirstPos; i < InString.Len(); ++i)
52     Если (InString[i] == FindMe)
54       Возвращает i
58 Иначе
60   Цикл — for (int32 i = FirstPos; i < InString.Len(); ++i)
62     Цикл — for (int32 j = 0; j < SplitAt.Len(); ++j)
64       Если (InString[i] == SplitAt[j])
66         Возвращает i
71 Возвращает INDEX_NONE
```

<a id="sym-449307"></a>

## Electra::StringHelpers::FindFirstNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 75 · function

```
int32 Electra::StringHelpers::FindFirstNotOf(const FString & InString,const FString & InNotOfChars,int32 FirstPos)
```

AST · строки 75–96

```
77 Цикл — for (int32 i = FirstPos; i < InString.Len(); ++i)
79   Объявляет — bool bFoundCharFromNotOfChars = false;
80   Цикл — for (int32 j = 0; j < InNotOfChars.Len(); ++j)
82     Если (InString[i] == InNotOfChars[j])
85       Записывает в bFoundCharFromNotOfChars значение true
86       Выходит из ближайшего цикла или switch — break;
89   Если (!bFoundCharFromNotOfChars)
92     Возвращает i
95 Возвращает INDEX_NONE
```

<a id="sym-449308"></a>

## Electra::StringHelpers::FindLastNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 99 · function

```
int32 Electra::StringHelpers::FindLastNotOf(const FString & InString,const FString & InNotOfChars,int32 InStartPos)
```

AST · строки 99–121

```
101 Записывает в InStartPos значение FMath::Min(InStartPos, InString.Len() - 1)
102 Цикл — for (int32 i = InStartPos; i >= 0; --i)
104   Объявляет — bool bFoundCharFromNotOfChars = false;
105   Цикл — for (int32 j = 0; j < InNotOfChars.Len(); ++j)
107     Если (InString[i] == InNotOfChars[j])
110       Записывает в bFoundCharFromNotOfChars значение true
111       Выходит из ближайшего цикла или switch — break;
114   Если (!bFoundCharFromNotOfChars)
117     Возвращает i
120 Возвращает INDEX_NONE
```

<a id="sym-449309"></a>

## Electra::StringHelpers::SplitByDelimiter

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 124 · function

```
void Electra::StringHelpers::SplitByDelimiter(TArray<FString> & OutSplits,const FString & InString,const FString & SplitAt)
```

AST · строки 124–144

```
126 Если (InString.Len())
128   Объявляет — int32 FirstPos = 0;
129   Цикл с условием — while (1)
131     Объявляет — int32 SplitPos = InString.Find(SplitAt, ESearchCase::IgnoreCase, ESearchDir::FromStart, FirstPos);
132     Объявляет — FString subs = InString.Mid(FirstPos, SplitPos == INDEX_NONE ? MAX_int32 : SplitPos - FirstPos);
133     Если (subs.Len())
135       Вызывает OutSplits.Push(subs)
137     Записывает в FirstPos значение SplitPos + SplitAt.Len()
138     Если (SplitPos == INDEX_NONE || FirstPos >= InString.Len())
140       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-449310"></a>

## Electra::StringHelpers::StringEquals

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 147 · function

```
bool Electra::StringHelpers::StringEquals(const TCHAR * const s1,const TCHAR * const s2)
```

AST · строки 147–150

```
149 Возвращает FPlatformString::Strcmp(s1, s2) == 0
```

<a id="sym-449311"></a>

## Electra::StringHelpers::StringStartsWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 152 · function

```
bool Electra::StringHelpers::StringStartsWith(const TCHAR * const s1,const TCHAR * const s2,SIZE_T n)
```

AST · строки 152–155

```
154 Возвращает FPlatformString::Strncmp(s1, s2, n) == 0
```

<a id="sym-449312"></a>

## Electra::StringHelpers::StringToArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 157 · function

```
void Electra::StringHelpers::StringToArray(TArray<uint8> & OutArray,const FString & InString)
```

AST · строки 157–163

```
159 Объявляет — FTCHARToUTF8 cnv(*InString);
160 Объявляет — int32 Len = cnv.Length();
161 Вызывает OutArray.AddUninitialized(Len)
162 Вызывает FMemory::Memcpy(OutArray.GetData(), cnv.Get(), Len)
```

<a id="sym-449313"></a>

## Electra::StringHelpers::ArrayToString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 165 · function

```
FString Electra::StringHelpers::ArrayToString(const TArray<uint8> & InArray)
```

AST · строки 165–170

```
167 Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)InArray.GetData(), InArray.Num());
168 Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(cnv.Get(), cnv.Length());
169 Возвращает MoveTemp(UTF8Text)
```

<a id="sym-449314"></a>

## Electra::StringHelpers::ArrayToString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 172 · function

```
bool Electra::StringHelpers::ArrayToString(FString & OutString,const TConstArrayView<const uint8> & InArray)
```

AST · строки 172–210

```
174 Объявляет — int32 nb = InArray.Num();
175 Объявляет — const uint8* Data = InArray.GetData();
177 Если (nb > 3 && Data[0] == 0xEF && Data[1] == 0xBB && Data[2] == 0xBF)
180   Обновляет nb операцией -= с 3
181   Обновляет Data операцией += с 3
183 Иначе
183   Если (nb >= 2 && Data[0] == 0xFE && Data[1] == 0xFF)
186     Возвращает false
188   Иначе
188     Если (nb >= 2 && Data[0] == 0xFF && Data[1] == 0xFE)
191       Объявляет — auto cnv = StringCast<TCHAR>(reinterpret_cast<const UCS2CHAR*>(Data+2), nb/2-1);
192       Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(cnv.Get(), cnv.Length());
193       Записывает в OutString значение MoveTemp(UTF8Text)
194       Возвращает true
196     Иначе
196       Если (nb >= 4 && Data[0] == 0x00 && Data[1] == 0x00 && Data[2] == 0xFE && Data[3] == 0xFF)
199         Возвращает false
201       Иначе
201         Если (nb >= 4 && Data[0] == 0xFF && Data[1] == 0xFE && Data[2] == 0x00 && Data[3] == 0x00)
204           Возвращает false
206 Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)Data, nb);
207 Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(cnv.Get(), cnv.Length());
208 Записывает в OutString значение MoveTemp(UTF8Text)
209 Возвращает true
```

<a id="sym-449315"></a>

## Electra::StringHelpers::GetLongestCommonPrefix

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/StringHelpers.cpp, строка 213 · function

```
FString Electra::StringHelpers::GetLongestCommonPrefix(TArray<FString> & InOutTempArrayOfInputs)
```

AST · строки 213–235

```
215 Если (InOutTempArrayOfInputs.IsEmpty())
217   Возвращает FString()
219 Иначе
219   Если (InOutTempArrayOfInputs.Num() == 1)
221     Возвращает InOutTempArrayOfInputs[0]
223 Вызывает InOutTempArrayOfInputs.Sort()
224 Объявляет — const int32 l1 =InOutTempArrayOfInputs[0].Len();
225 Объявляет — const int32 l2 =InOutTempArrayOfInputs.Last().Len();
226 Объявляет — const int32 CommonSize = l1 < l2 ? l1 : l2;
227 Объявляет — const TCHAR* s1 = *InOutTempArrayOfInputs[0];
228 Объявляет — const TCHAR* s2 = *InOutTempArrayOfInputs.Last();
229 Объявляет — int32 NumSame = 0;
230 Цикл с условием — while(NumSame < CommonSize && s1[NumSame] == s2[NumSame])
232   Операция — ++NumSame
234 Возвращает FString::ConstructFromPtrSize(s1, NumSame)
```

<a id="sym-449316"></a>

## Electra::TimeStringHelpers::FindFirstNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeFraction.cpp, строка 12 · function

```
int32 Electra::TimeStringHelpers::FindFirstNotOf(const FString & InString,const FString & InNotOfChars,int32 FirstPos=0)
```

AST · строки 12–33

```
14 Цикл — for (int32 i = FirstPos; i < InString.Len(); ++i)
16   Объявляет — bool bFoundCharFromNotOfChars = false;
17   Цикл — for (int32 j = 0; j < InNotOfChars.Len(); ++j)
19     Если (InString[i] == InNotOfChars[j])
22       Записывает в bFoundCharFromNotOfChars значение true
23       Выходит из ближайшего цикла или switch — break;
26   Если (!bFoundCharFromNotOfChars)
29     Возвращает i
32 Возвращает INDEX_NONE
```

<a id="sym-449317"></a>

## Electra::TimeStringHelpers::FindLastNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeFraction.cpp, строка 35 · function

```
int32 Electra::TimeStringHelpers::FindLastNotOf(const FString & InString,const FString & InNotOfChars,int32 InStartPos=MAX_int32)
```

AST · строки 35–57

```
37 Записывает в InStartPos значение FMath::Min(InStartPos, InString.Len() - 1)
38 Цикл — for (int32 i = InStartPos; i >= 0; --i)
40   Объявляет — bool bFoundCharFromNotOfChars = false;
41   Цикл — for (int32 j = 0; j < InNotOfChars.Len(); ++j)
43     Если (InString[i] == InNotOfChars[j])
46       Записывает в bFoundCharFromNotOfChars значение true
47       Выходит из ближайшего цикла или switch — break;
50   Если (!bFoundCharFromNotOfChars)
53     Возвращает i
56 Возвращает INDEX_NONE
```

<a id="sym-449318"></a>

## Electra::FTimeFraction::SetFromFloatString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeFraction.cpp, строка 61 · function

```
FTimeFraction & Electra::FTimeFraction::SetFromFloatString(const FString & InString)
```

Границы Ctags · строки 61–127

```
64 Объявляет — static const FString kTextDigitsEtc(TEXT("0123456789.-+"));
65 Объявляет — static const FString kTextZero(TEXT("0"));
66 Если (TimeStringHelpers::FindFirstNotOf(InString, kTextDigitsEtc) == INDEX_NONE)
68   Записывает в Denominator значение 1
69   Объявляет — int32 DotIndex;
70   Вызывает InString.FindChar(TCHAR('.'), DotIndex)
71   Если (DotIndex == INDEX_NONE)
73     Вызывает LexFromString(Numerator, *InString)
74     Записывает в bIsValid значение true
76   Иначе
78     Вызывает LexFromString(Numerator, *(InString.Mid(0, DotIndex)))
79     Объявляет — FString frc = InString.Mid(DotIndex + 1);
80     Объявляет — bool bIsNeg = Numerator < 0;
81     Если (bIsNeg)
83       Записывает в Numerator значение -Numerator
86     Объявляет — int32 last0 = TimeStringHelpers::FindLastNotOf(frc, kTextZero);
87     Если (last0 != INDEX_NONE)
89       Вызывает frc.MidInline(0, last0 + 1)
91       Цикл — for(int32 i = 0; i < frc.Len() && i<7; ++i)
93         Записывает в Numerator значение Numerator * 10 + (frc[i] - TCHAR('0'))
94         Обновляет Denominator операцией *= с 10
97     Если (bIsNeg)
99       Записывает в Numerator значение -Numerator
101     Записывает в bIsValid значение true
104 Иначе
106   Объявляет — static const FString kInf0(TEXT("INF"));
107   Объявляет — static const FString kInf1(TEXT("+INF"));
108   Объявляет — static const FString kInf2(TEXT("-INF"));
109   Если (InString.Equals(kInf0, ESearchCase::IgnoreCase) || InString.Equals(kInf1, ESearchCase::IgnoreCase))
111     Записывает в Numerator значение 1
112     Записывает в Denominator значение 0
113     Записывает в bIsValid значение true
115   Иначе
115     Если (InString.Equals(kInf2, ESearchCase::IgnoreCase))
117       Записывает в Numerator значение -1
118       Записывает в Denominator значение 0
119       Записывает в bIsValid значение true
121     Иначе
123       Записывает в bIsValid значение false
126 Возвращает *this
```

<a id="sym-449319"></a>

## Electra::FTimeFraction::GetAsTimebase

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeFraction.cpp, строка 130 · function

```
int64 Electra::FTimeFraction::GetAsTimebase(uint32 CustomTimebase) const
```

AST · строки 130–161

```
133 Если (!bIsValid)
135   Возвращает 0
137 Иначе
137   Если (CustomTimebase == Denominator)
139     Возвращает Numerator
141   Иначе
141     Если (Numerator == 0)
143       Возвращает 0
146     Иначе
146       Если (Denominator == 0 || CustomTimebase == 0)
148         Возвращает Numerator >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL
151 Объявляет — bool bIsNeg = Numerator < 0;
152 Объявляет — TBigInt<128> n(bIsNeg ? -Numerator : Numerator);
153 Объявляет — TBigInt<128> d(Denominator);
154 Объявляет — TBigInt<128> s(CustomTimebase);
156 Обновляет n операцией *= с s
157 Обновляет n операцией /= с d
159 Объявляет — int64 r = n.ToInt();
160 Возвращает bIsNeg ? -r : r
```

<a id="sym-449320"></a>

## Electra::FTimeFraction::GetAsTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeFraction.cpp, строка 163 · function

```
FTimespan Electra::FTimeFraction::GetAsTimespan() const
```

AST · строки 163–203

```
165 Объявляет — int64 Ticks = 0;
166 Если (bIsValid)
168   Если (Denominator)
170     Если (Numerator != 0)
172       Если (Denominator == ETimespan::TicksPerSecond)
174         Записывает в Ticks значение Numerator
176       Иначе
176         Если (Numerator >= -922337203685LL && Numerator <= 922337203685LL)
178           Операция — static_assert(ETimespan::TicksPerSecond == 10000000);
179           Записывает в Ticks значение Numerator * ETimespan::TicksPerSecond / Denominator
181         Иначе
183           Объявляет — bool bIsNeg = Numerator < 0;
184           Объявляет — TBigInt<128> n(bIsNeg ? -Numerator : Numerator);
185           Объявляет — TBigInt<128> d(Denominator);
186           Объявляет — TBigInt<128> s(ETimespan::TicksPerSecond);
187           Обновляет n операцией *= с s
188           Обновляет n операцией /= с d
189           Записывает в Ticks значение n.ToInt()
190           Если (bIsNeg)
192             Записывает в Ticks значение -Ticks
197   Иначе
199     Записывает в Ticks значение Numerator < 0 ? ETimespan::MinTicks : ETimespan::MaxTicks
202 Возвращает FTimespan(Ticks)
```

<a id="sym-449321"></a>

## Electra::__anond8ee71e20111::FTimeComponents::FTimeComponents

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 13 · function

```
Electra::__anond8ee71e20111::FTimeComponents::FTimeComponents()
```

AST · строки 13–23

```
14 Инициализирует — : Years(0) , Months(0) , Days(0) , Hours(0) , Minutes(0) , Seconds(0) , Milliseconds(0) , TimezoneMinutes(0)
22 Пустое тело функции.
```

<a id="sym-449322"></a>

## Electra::__anond8ee71e20111::FTimeComponents::IsValidUTC

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 33 · function

```
bool Electra::__anond8ee71e20111::FTimeComponents::IsValidUTC() const
```

AST · строки 33–39

```
35 Возвращает Years >= 1970 && Years < 2200 /* arbitrary choice in the future */ && Months >= 1 && Months <= 12 && Days >= 1 && Days <= 31 && Hours >= 0 && Hours <= 23 && Minutes >= 0 && Minutes <= 59 && Seconds >= 0 && Seconds <= 60 /*allow for leap second*/ && Milliseconds >= 0 && Milliseconds <= 999 && TimezoneMinutes >= -14 * 60 && TimezoneMinutes <= 14 * 60 /* +/- 14 hours*/
```

<a id="sym-449323"></a>

## Electra::__anond8ee71e20111::FTimeComponents::IsDigit

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 41 · function

```
bool Electra::__anond8ee71e20111::FTimeComponents::IsDigit(const TCHAR c)
```

AST · строки 41–44

```
43 Возвращает c >= TCHAR('0') && c <= TCHAR('9')
```

<a id="sym-449324"></a>

## Electra::__anond8ee71e20111::FTimeComponents::IsLeapYear

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 46 · function

```
bool Electra::__anond8ee71e20111::FTimeComponents::IsLeapYear(int32 InYear)
```

AST · строки 46–49

```
48 Возвращает (InYear % 4) == 0 && ((InYear % 100) != 0 || (InYear % 400) == 0)
```

<a id="sym-449325"></a>

## Electra::__anond8ee71e20111::FTimeComponents::ToUTC

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 51 · function

```
FTimeValue Electra::__anond8ee71e20111::FTimeComponents::ToUTC() const
```

AST · строки 51–75

```
53 Объявляет — static const uint8 DaysInMonths[2][12] = { {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31}, {31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31} };
54 Объявляет — int64 Sum = 0;
55 Цикл — for (int32 y = 1970; y < Years; ++y)
57   Обновляет Sum операцией += с IsLeapYear(y) ? 366 : 365
59 Объявляет — const uint8* const DaysPerMonth = DaysInMonths[IsLeapYear(Years) ? 1 : 0];
60 Цикл — for (int32 m = 1; m < Months; ++m)
62   Обновляет Sum операцией += с DaysPerMonth[m - 1]
64 Обновляет Sum операцией += с Days - 1
65 Обновляет Sum операцией *= с 24
66 Обновляет Sum операцией += с Hours
67 Обновляет Sum операцией *= с 60
68 Обновляет Sum операцией += с Minutes
69 Обновляет Sum операцией *= с 60
70 Обновляет Sum операцией += с Seconds
71 Обновляет Sum операцией -= с TimezoneMinutes * 60
72 Обновляет Sum операцией *= с 1000
73 Обновляет Sum операцией += с Milliseconds
74 Возвращает FTimeValue().SetFromMilliseconds(Sum)
```

<a id="sym-449326"></a>

## Electra::__anond8ee71e20111::ParseSubStringToInt

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 79 · function

```
int64 Electra::__anond8ee71e20111::ParseSubStringToInt(TCHAR * InFrom,int32 NumChars)
```

AST · строки 79–88

```
81 Объявляет — TCHAR* last = InFrom + NumChars;
82 Объявляет — TCHAR c = *last;
83 Записывает в *last значение TCHAR('\0')
84 Объявляет — int64 v;
85 Вызывает LexFromString(v, InFrom)
86 Записывает в *last значение c
87 Возвращает v
```

<a id="sym-449327"></a>

## Electra::ISO8601::ParseDateTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 100 · function

```
bool Electra::ISO8601::ParseDateTime(FTimeValue & OutTimeValue,const FString & DateTime)
```

AST · строки 100–215

```
104 Если (DateTime.Len() >= 19 && DateTime[10] == TCHAR('T') && DateTime[4] == TCHAR('-') && DateTime[7] == TCHAR('-') && DateTime[13] == TCHAR(':') && DateTime[16] == TCHAR(':'))
107   Объявляет — FString tempString(DateTime);
108   Объявляет — TCHAR* tempBuf = GetData(tempString);
110   Объявляет — FTimeComponents TimeComponents;
112   Если (FTimeComponents::IsDigit(tempBuf[0]) && FTimeComponents::IsDigit(tempBuf[1]) && FTimeComponents::IsDigit(tempBuf[2]) && FTimeComponents::IsDigit(tempBuf[3]))
114     Записывает в TimeComponents.Years значение ParseSubStringToInt(tempBuf, 4)
115     Если (FTimeComponents::IsDigit(tempBuf[5]) && FTimeComponents::IsDigit(tempBuf[6]))
117       Записывает в TimeComponents.Months значение ParseSubStringToInt(tempBuf + 5, 2)
118       Если (FTimeComponents::IsDigit(tempBuf[8]) && FTimeComponents::IsDigit(tempBuf[9]))
120         Записывает в TimeComponents.Days значение ParseSubStringToInt(tempBuf + 8, 2)
121         Если (FTimeComponents::IsDigit(tempBuf[11]) && FTimeComponents::IsDigit(tempBuf[12]))
123           Записывает в TimeComponents.Hours значение ParseSubStringToInt(tempBuf + 11, 2)
124           Если (FTimeComponents::IsDigit(tempBuf[14]) && FTimeComponents::IsDigit(tempBuf[15]))
126             Записывает в TimeComponents.Minutes значение ParseSubStringToInt(tempBuf + 14, 2)
127             Если (FTimeComponents::IsDigit(tempBuf[17]) && FTimeComponents::IsDigit(tempBuf[18]))
129               Записывает в TimeComponents.Seconds значение ParseSubStringToInt(tempBuf + 17, 2)
131               Объявляет — int32 milliSeconds = 0;
133               Объявляет — TCHAR* Suffix = tempBuf + 19;
134               Если (Suffix[0] == TCHAR('.'))
136                 Объявляет — uint32 secFractionalScale = 3;
137                 Цикл — for (++Suffix; FTimeComponents::IsDigit(*Suffix); ++Suffix)
140                   Если (secFractionalScale)
142                     Операция — --secFractionalScale
143                     Записывает в milliSeconds значение milliSeconds * 10 + (*Suffix - TCHAR('0'))
146                 Цикл с условием — while (secFractionalScale)
148                   Операция — --secFractionalScale
149                   Обновляет milliSeconds операцией *= с 10
152               Записывает в TimeComponents.Milliseconds значение milliSeconds
155               Если (Suffix[0] == TCHAR('+') || Suffix[0] == TCHAR('-'))
158                 Объявляет — int32 tzLen = FCString::Strlen(Suffix);
159                 Объявляет — TCHAR tzSign = Suffix[0];
160                 Если (tzLen >= 3)
162                   Объявляет — int32 offM = 0;
163                   Объявляет — int32 offH = ParseSubStringToInt(Suffix + 1, 2);
164                   Обновляет Suffix операцией += с 3
165                   Обновляет tzLen операцией -= с 3
167                   Если (tzLen)
169                     Если (Suffix[0] == TCHAR(':'))
171                       Обновляет Suffix операцией += с 1
172                       Обновляет tzLen операцией -= с 1
175                     Если (tzLen >= 2)
177                       Записывает в offM значение ParseSubStringToInt(Suffix, 2)
178                       Обновляет Suffix операцией += с 2
181                   Записывает в TimeComponents.TimezoneMinutes значение offH * 60 + offM
182                   Если (tzSign == TCHAR('-'))
184                     Записывает в TimeComponents.TimezoneMinutes значение -TimeComponents.TimezoneMinutes
187                 Иначе
189                   Возвращает false
192               Иначе
192                 Если (Suffix[0] == TCHAR('Z'))
195                   Операция — ++Suffix
197               Если (Suffix[0] != TCHAR('\0'))
199                 Возвращает false
208   Если (TimeComponents.IsValidUTC())
210     Записывает в OutTimeValue значение TimeComponents.ToUTC()
211     Возвращает true
214 Возвращает false
```

<a id="sym-449328"></a>

## Electra::ISO8601::ParseDuration

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 218 · function

```
bool Electra::ISO8601::ParseDuration(FTimeValue & OutTimeValue,const TCHAR * InDuration)
```

AST · строки 218–410

```
224 Объявляет — FString tempString(InDuration);
226 Если ((tempString.Len() && InDuration[0] == TCHAR('P')) || (tempString.Len() > 1 && InDuration[0] == TCHAR('-') && InDuration[1] == TCHAR('P')))
229   Объявляет — TCHAR* tempBuf = GetData(tempString);
231   Объявляет — bool bHaveT = false;
232   Объявляет — bool bHaveY = false;
233   Объявляет — bool bHaveM = false;
234   Объявляет — bool bHaveD = false;
235   Объявляет — bool bHaveH = false;
236   Объявляет — bool bHaveS = false;
237   Объявляет — bool bIsNegative = InDuration[0] == TCHAR('-');
238   Объявляет — TCHAR* Start = bIsNegative ? tempBuf+2 : tempBuf+1;
239   Объявляет — TCHAR* Anchor = nullptr;
240   Объявляет — TCHAR* Decimal = nullptr;
241   Объявляет — int64 TotalSeconds = 0;
242   Объявляет — int64 HNSFraction = 0;
243   Цикл с условием — while(*Start)
246     Если (FTimeComponents::IsDigit(*Start))
248       Если (!Anchor)
250         Записывает в Anchor значение Start
252       Операция — ++Start
255     Иначе
255       Если (*Start == TCHAR('T'))
257         Если (!Anchor && !bHaveT)
259           Записывает в bHaveT значение true
260           Записывает в bHaveM значение false
261           Операция — ++Start
263         Иначе
265           Возвращает false
269       Иначе
269         Если (*Start == TCHAR('Y'))
271           Если (Anchor && !bHaveT && !bHaveY)
273             Объявляет — int64 Years = ParseSubStringToInt(Anchor, Start-Anchor);
274             Обновляет TotalSeconds операцией += с Years * (12 * 30 * 24 * 60 * 60)
275             Записывает в Anchor значение nullptr
276             Операция — ++Start
277             Записывает в bHaveY значение true
279           Иначе
281             Возвращает false
285         Иначе
285           Если (*Start == TCHAR('M'))
287             Если (Anchor && !bHaveM)
289               Объявляет — int64 Value = ParseSubStringToInt(Anchor, Start-Anchor);
290               Если (!bHaveT)
292                 Обновляет TotalSeconds операцией += с Value * (30 * 24 * 60 * 60)
294               Иначе
296                 Обновляет TotalSeconds операцией += с Value * 60
298               Записывает в Anchor значение nullptr
299               Операция — ++Start
300               Записывает в bHaveM значение true
302             Иначе
304               Возвращает false
308           Иначе
308             Если (*Start == TCHAR('D'))
310               Если (Anchor && !bHaveT && !bHaveD)
312                 Объявляет — int64 Days = ParseSubStringToInt(Anchor, Start-Anchor);
313                 Обновляет TotalSeconds операцией += с Days * (24 * 60 * 60)
314                 Записывает в Anchor значение nullptr
315                 Операция — ++Start
316                 Записывает в bHaveD значение true
318               Иначе
320                 Возвращает false
324             Иначе
324               Если (*Start == TCHAR('H'))
326                 Если (Anchor && bHaveT && !bHaveH)
328                   Объявляет — int64 Hours = ParseSubStringToInt(Anchor, Start-Anchor);
329                   Обновляет TotalSeconds операцией += с Hours * (60 * 60)
330                   Записывает в Anchor значение nullptr
331                   Операция — ++Start
332                   Записывает в bHaveH значение true
334                 Иначе
336                   Возвращает false
340               Иначе
340                 Если (*Start == TCHAR('S'))
342                   Если (Anchor && bHaveT && !bHaveS)
345                     Если (!Decimal)
347                       Объявляет — int64 Seconds = ParseSubStringToInt(Anchor, Start-Anchor);
348                       Обновляет TotalSeconds операцией += с Seconds
350                     Иначе
353                       Объявляет — int32 nd = Anchor-Decimal-1;
354                       Если (nd > 0)
356                         Объявляет — int64 Seconds = ParseSubStringToInt(Decimal, nd);
357                         Обновляет TotalSeconds операцией += с Seconds
360                       Записывает в nd значение Start - Anchor
361                       Вызывает check(nd > 0)
362                       Если (nd > 7)
364                         Записывает в nd значение 7
366                       Записывает в HNSFraction значение ParseSubStringToInt(Anchor, nd)
367                       Цикл с условием — while(++nd <= 7)
369                         Обновляет HNSFraction операцией *= с 10
372                     Записывает в Anchor значение nullptr
373                     Записывает в Decimal значение nullptr
374                     Операция — ++Start
375                     Записывает в bHaveS значение true
377                   Иначе
379                     Возвращает false
383                 Иначе
383                   Если (*Start == TCHAR('.') || *Start == TCHAR(','))
386                     Если (bHaveT && !bHaveS && !Decimal)
389                       Записывает в Decimal значение Anchor ? Anchor : Start
390                       Записывает в Anchor значение nullptr
391                       Операция — ++Start
393                     Иначе
395                       Возвращает false
398                   Иначе
400                     Возвращает false
403   Если (Anchor == nullptr && Decimal == nullptr)
405     Вызывает OutTimeValue.SetFromHNS(TotalSeconds * 10000000L + HNSFraction)
406     Возвращает true
409 Возвращает false
```

<a id="sym-449329"></a>

## Electra::RFC7231::ParseDateTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 424 · function

```
bool Electra::RFC7231::ParseDateTime(FTimeValue & OutTimeValue,const FString & DateTime)
```

AST · строки 424–533

```
426 Объявляет — static const TCHAR* const MonthNames[] = { TEXT("Jan"), TEXT("Feb"), TEXT("Mar"), TEXT("Apr"), TEXT("May"), TEXT("Jun"), TEXT("Jul"), TEXT("Aug"), TEXT("Sep"), TEXT("Oct"), TEXT("Nov"), TEXT("Dec") };
431 Объявляет — TCHAR Groups[6][16];
432 Объявляет — const TCHAR* s = GetData(DateTime);
433 Объявляет — int32 NumGroups = 0;
434 Цикл с условием — while (*s)
436   Если (*s == TCHAR(' ') || *s == TCHAR(','))
438     Операция — ++s
440   Иначе
442     Объявляет — TCHAR* Group = Groups[NumGroups];
443     Если (++NumGroups > 6)
445       Возвращает false
447     Объявляет — int32 GroupLen = 0;
448     Цикл с условием — while (*s && *s != TCHAR(' ') && *s != TCHAR(','))
450       Записывает в *Group++ значение *s++
452       Если (++GroupLen == sizeof(Groups[0]) - 1)
454         Возвращает false
458     Записывает в *Group значение TCHAR('\0')
462 Объявляет — FTimeComponents TimeComponents;
465 Если (NumGroups == 6)
467   Записывает в TimeComponents.Hours значение ParseSubStringToInt(Groups[4], 2)
468   Записывает в TimeComponents.Minutes значение ParseSubStringToInt(Groups[4] + 3, 2)
469   Записывает в TimeComponents.Seconds значение ParseSubStringToInt(Groups[4] + 6, 2)
470   Вызывает LexFromString(TimeComponents.Days, Groups[1])
471   Вызывает LexFromString(TimeComponents.Years, Groups[3])
472   Цикл — for (int32 Month = 0; Month < UE_ARRAY_COUNT(MonthNames); ++Month)
474     Если (FCString::Strcmp(Groups[2], MonthNames[Month]) == 0)
476       Записывает в TimeComponents.Months значение Month + 1
477       Выходит из ближайшего цикла или switch — break;
482 Иначе
482   Если (NumGroups == 4)
484     Записывает в TimeComponents.Hours значение ParseSubStringToInt(Groups[2], 2)
485     Записывает в TimeComponents.Minutes значение ParseSubStringToInt(Groups[2] + 3, 2)
486     Записывает в TimeComponents.Seconds значение ParseSubStringToInt(Groups[2] + 6, 2)
488     Если (FCString::Strlen(Groups[1]) != 9)
490       Возвращает false
492     Записывает в TimeComponents.Days значение ParseSubStringToInt(Groups[1], 2)
493     Записывает в TimeComponents.Years значение ParseSubStringToInt(Groups[1] + 7, 2)
495     Обновляет TimeComponents.Years операцией += с TimeComponents.Years >= 70 ? 1900 : 2000
496     Цикл — for (int32 Month = 0; Month < UE_ARRAY_COUNT(MonthNames); ++Month)
498       Если (FCString::Strncmp(Groups[1] + 3, MonthNames[Month], 3) == 0)
500         Записывает в TimeComponents.Months значение Month + 1
501         Выходит из ближайшего цикла или switch — break;
506   Иначе
506     Если (NumGroups == 5)
508       Записывает в TimeComponents.Hours значение ParseSubStringToInt(Groups[3], 2)
509       Записывает в TimeComponents.Minutes значение ParseSubStringToInt(Groups[3] + 3, 2)
510       Записывает в TimeComponents.Seconds значение ParseSubStringToInt(Groups[3] + 6, 2)
511       Вызывает LexFromString(TimeComponents.Days, Groups[2])
512       Вызывает LexFromString(TimeComponents.Years, Groups[4])
513       Цикл — for (int32 Month = 0; Month < UE_ARRAY_COUNT(MonthNames); ++Month)
515         Если (FCString::Strcmp(Groups[1], MonthNames[Month]) == 0)
517           Записывает в TimeComponents.Months значение Month + 1
518           Выходит из ближайшего цикла или switch — break;
522     Иначе
524       Возвращает false
527 Если (TimeComponents.IsValidUTC())
529   Записывает в OutTimeValue значение TimeComponents.ToUTC()
530   Возвращает true
532 Возвращает false
```

<a id="sym-449330"></a>

## Electra::RFC2326::ParseNPTTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 540 · function

```
bool Electra::RFC2326::ParseNPTTime(FTimeValue & OutTimeValue,const FString & NPTtime)
```

AST · строки 540–568

```
544 Объявляет — TArray<FString> NPTparts;
545 Объявляет — const TCHAR* const NPTDelimiter = TEXT(":");
546 Вызывает NPTtime.ParseIntoArray(NPTparts, NPTDelimiter, false)
547 Если (NPTparts.Num() < 4)
551   Объявляет — int64 h=0, m=0;
552   Если (NPTparts.Num() == 3)
555     Вызывает LexFromString(h, *NPTparts[0])
556     Вызывает LexFromString(m, *NPTparts[1])
558   Иначе
558     Если (NPTparts.Num() == 2)
561       Вызывает LexFromString(m, *NPTparts[1])
564   Записывает в OutTimeValue значение FTimeValue().SetFromMilliseconds((h * 3600 + m * 60) * 1000) + FTimeValue().SetFromTimeFraction(FTimeFraction().SetFromFloatString(NPTparts.Last()))
565   Возвращает true
567 Возвращает false
```

<a id="sym-449331"></a>

## Electra::UnixEpoch::ParseFloatString

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 575 · function

```
bool Electra::UnixEpoch::ParseFloatString(FTimeValue & OutTimeValue,const FString & Seconds)
```

AST · строки 575–584

```
577 Объявляет — FTimeFraction t;
578 Если (t.SetFromFloatString(Seconds).IsValid())
580   Вызывает OutTimeValue.SetFromTimeFraction(t)
581   Возвращает true
583 Возвращает false
```

<a id="sym-449332"></a>

## Electra::RFC5905::ParseNTPTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/TimeUtilities.cpp, строка 590 · function

```
bool Electra::RFC5905::ParseNTPTime(FTimeValue & OutTimeValue,uint64 NtpTimestampFormat)
```

AST · строки 590–602

```
592 Если (NtpTimestampFormat)
595   Объявляет — uint64 Seconds = (NtpTimestampFormat >> 32) - 2208988800UL;
596   Объявляет — uint64 Nanos = ((NtpTimestampFormat & 0xffffffff) * 1000000) >> 32;
597   Объявляет — int64 HNS = Seconds * 10000000 + Nanos * 10;
598   Вызывает OutTimeValue.SetFromHNS(HNS)
599   Возвращает true
601 Возвращает false
```

<a id="sym-449333"></a>

## Electra::_SwapStrings

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 35 · function

```
void Electra::_SwapStrings(FString & a,FString & b)
```

AST · строки 35–40

```
37 Объявляет — FString s = MoveTemp(a);
38 Записывает в a значение MoveTemp(b)
39 Записывает в b значение MoveTemp(s)
```

<a id="sym-449334"></a>

## Electra::FURL_RFC3986::Empty

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 42 · function

```
void Electra::FURL_RFC3986::Empty()
```

AST · строки 42–53

```
44 Вызывает Scheme.Empty()
45 Вызывает UserInfo.Empty()
46 Вызывает Host.Empty()
47 Вызывает Port.Empty()
48 Вызывает Path.Empty()
49 Вызывает Query.Empty()
50 Вызывает Fragment.Empty()
51 Записывает в bIsFile значение false
52 Записывает в bIsData значение false
```

<a id="sym-449335"></a>

## Electra::FURL_RFC3986::Swap

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 55 · function

```
void Electra::FURL_RFC3986::Swap(FURL_RFC3986 & Other)
```

AST · строки 55–66

```
57 Вызывает _SwapStrings(Scheme, Other.Scheme)
58 Вызывает _SwapStrings(UserInfo, Other.UserInfo)
59 Вызывает _SwapStrings(Host, Other.Host)
60 Вызывает _SwapStrings(Port, Other.Port)
61 Вызывает _SwapStrings(Path, Other.Path)
62 Вызывает _SwapStrings(Query, Other.Query)
63 Вызывает _SwapStrings(Fragment, Other.Fragment)
64 Объявляет — bool b = bIsFile;
64 Записывает в bIsFile значение Other.bIsFile
64 Записывает в Other.bIsFile значение b
65 Записывает в b значение bIsData
65 Записывает в bIsData значение Other.bIsData
65 Записывает в Other.bIsData значение b
```

<a id="sym-449336"></a>

## Electra::FURL_RFC3986::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 68 · function

```
bool Electra::FURL_RFC3986::Parse(const FString & InURL)
```

AST · строки 68–182

```
70 Вызывает Empty()
71 Если (InURL.IsEmpty())
73   Возвращает true
76 Если (InURL.StartsWith(URLComponents::URN))
78   Возвращает false
82 Если (InURL.StartsWith(URLComponents::Data))
84   Записывает в bIsData значение true
85   Записывает в Scheme значение URLComponents::SchemeData
86   Записывает в Path значение InURL.Mid(5)
87   Возвращает true
98 Объявляет — StringHelpers::FStringIterator it(InURL);
99 Если (InURL.StartsWith(URLComponents::SlashSlash))
101   Обновляет it операцией += с 2
102   Если (ParseAuthority(it))
104     Возвращает ParsePathAndQueryFragment(it)
106   Возвращает false
109 Иначе
109   Если (IsPathSeparator(*it) || IsQueryOrFragmentSeparator(*it) || *it == TCHAR('.'))
111     Возвращает ParsePathAndQueryFragment(it)
113   Иначе
117     Объявляет — FString Component;
118     Вызывает Component.Reserve(InURL.Len())
120     Цикл с условием — while(it && !IsColonSeparator(*it) && !IsQueryOrFragmentSeparator(*it) && !IsPathSeparator(*it))
122       Обновляет Component операцией += с *it++
125     Если (it && IsColonSeparator(*it))
127       Операция — ++it
128       Если (!it)
131         Возвращает false
134       Записывает в Scheme значение MoveTemp(Component)
135       Вызывает Scheme.ToLowerInline()
136       Записывает в bIsFile значение Scheme.Equals(URLComponents::SchemeFile)
139       Если (IsPathSeparator(*it))
141         Операция — ++it
143         Если (it && IsPathSeparator(*it))
145           Операция — ++it
148           Если (bIsFile && it.GetRemainingLength() > 3 && IsPathSeparator(*it))
150             Объявляет — const TCHAR* Next = it.GetRemainder();
151             Если (Next[2] == TCHAR(':') && Next[3] == TCHAR('/'))
153               Операция — ++it
158           Если (!ParseAuthority(it))
160             Возвращает false
163         Иначе
166           Операция — --it
169       Если (!ParsePathAndQueryFragment(it))
171         Возвращает false
174     Иначе
177       Вызывает it.Reset()
178       Возвращает ParsePathAndQueryFragment(it)
181 Возвращает true
```

<a id="sym-449337"></a>

## Electra::FURL_RFC3986::SetScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 185 · function

```
void Electra::FURL_RFC3986::SetScheme(const FString & InNewScheme)
```

AST · строки 185–190

```
187 Записывает в Scheme значение InNewScheme.ToLower()
188 Записывает в bIsFile значение Scheme.Equals(URLComponents::SchemeFile)
189 Записывает в bIsData значение Scheme.Equals(URLComponents::SchemeData)
```

<a id="sym-449338"></a>

## Electra::FURL_RFC3986::SetHost

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 191 · function

```
void Electra::FURL_RFC3986::SetHost(const FString & InNewHost)
```

AST · строки 191–194

```
193 Записывает в Host значение InNewHost.ToLower()
```

<a id="sym-449339"></a>

## Electra::FURL_RFC3986::SetPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 195 · function

```
void Electra::FURL_RFC3986::SetPort(const FString & InNewPort)
```

Выполняет присваивание Port из InNewPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в Port значение InNewPort
```

<a id="sym-449340"></a>

## Electra::FURL_RFC3986::SetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 199 · function

```
void Electra::FURL_RFC3986::SetPath(const FString & InNewPath)
```

Выполняет присваивание Path из InNewPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в Path значение InNewPath
```

<a id="sym-449341"></a>

## Electra::FURL_RFC3986::SetQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 203 · function

```
void Electra::FURL_RFC3986::SetQuery(const FString & InNewQuery)
```

Выполняет присваивание Query из InNewQuery. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в Query значение InNewQuery
```

<a id="sym-449342"></a>

## Electra::FURL_RFC3986::SetFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 207 · function

```
void Electra::FURL_RFC3986::SetFragment(const FString & InNewFragment)
```

Выполняет присваивание Fragment из InNewFragment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в Fragment значение InNewFragment
```

<a id="sym-449343"></a>

## Electra::FURL_RFC3986::GetScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 213 · function

```
FString Electra::FURL_RFC3986::GetScheme() const
```

AST · строки 213–216

```
215 Возвращает Scheme
```

<a id="sym-449344"></a>

## Electra::FURL_RFC3986::GetHost

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 218 · function

```
FString Electra::FURL_RFC3986::GetHost() const
```

AST · строки 218–221

```
220 Возвращает Host
```

<a id="sym-449345"></a>

## Electra::FURL_RFC3986::GetPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 223 · function

```
FString Electra::FURL_RFC3986::GetPort() const
```

AST · строки 223–226

```
225 Возвращает Port
```

<a id="sym-449346"></a>

## Electra::FURL_RFC3986::GetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 228 · function

```
FString Electra::FURL_RFC3986::GetPath() const
```

AST · строки 228–231

```
230 Возвращает Path
```

<a id="sym-449347"></a>

## Electra::FURL_RFC3986::GetQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 233 · function

```
FString Electra::FURL_RFC3986::GetQuery() const
```

AST · строки 233–236

```
235 Возвращает Query
```

<a id="sym-449348"></a>

## Electra::FURL_RFC3986::GetFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 238 · function

```
FString Electra::FURL_RFC3986::GetFragment() const
```

AST · строки 238–241

```
240 Возвращает Fragment
```

<a id="sym-449349"></a>

## Electra::FURL_RFC3986::Get

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 243 · function

```
FString Electra::FURL_RFC3986::Get(bool bIncludeQuery,bool bIncludeFragment)
```

AST · строки 243–289

```
245 Если (bIsData)
247   Возвращает FString::Printf(TEXT("%s%s"), *URLComponents::Data, *Path)
249 Объявляет — FString URL;
250 Вызывает URL.Reserve(Scheme.Len() + UserInfo.Len() + Host.Len() + Port.Len() + Path.Len() + Query.Len() + Fragment.Len() + 32)
251 Если (IsAbsolute())
253   Объявляет — FString Authority = GetAuthority();
254   Записывает в URL значение Scheme
255   Обновляет URL операцией += с URLComponents::Colon
256   Если (Authority.Len() || bIsFile)
258     Обновляет URL операцией += с URLComponents::SlashSlash
259     Обновляет URL операцией += с Authority
261   Если (Path.Len())
263     Если (Authority.Len() && !IsPathSeparator(Path[0]))
265       Обновляет URL операцией += с URLComponents::Slash
267     Вызывает UrlEncode(URL, Path, URLComponents::KeepCharsPath)
269   Иначе
269     Если ((Query.Len() && bIncludeQuery) || (Fragment.Len() && bIncludeFragment))
271       Обновляет URL операцией += с URLComponents::Slash
274 Иначе
276   Вызывает UrlEncode(URL, Path, URLComponents::KeepCharsPath)
278 Если (Query.Len() && bIncludeQuery)
280   Обновляет URL операцией += с URLComponents::QuestionMark
281   Обновляет URL операцией += с Query
283 Если (Fragment.Len() && bIncludeFragment)
285   Обновляет URL операцией += с URLComponents::HashTag
286   Вызывает UrlEncode(URL, Fragment, URLComponents::KeepCharsFragment)
288 Возвращает URL
```

<a id="sym-449350"></a>

## Electra::FURL_RFC3986::GetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 291 · function

```
FString Electra::FURL_RFC3986::GetPath(bool bIncludeQuery,bool bIncludeFragment)
```

AST · строки 291–329

```
293 Если (bIsData)
295   Возвращает Path
297 Объявляет — FString URL;
298 Вызывает URL.Reserve(Path.Len() + Query.Len() + Fragment.Len() + 32)
299 Если (IsAbsolute())
301   Если (Path.Len())
303     Если (GetAuthority().Len() && !IsPathSeparator(Path[0]))
305       Обновляет URL операцией += с URLComponents::Slash
307     Вызывает UrlEncode(URL, Path, URLComponents::KeepCharsPath)
309   Иначе
309     Если ((Query.Len() && bIncludeQuery) || (Fragment.Len() && bIncludeFragment))
311       Обновляет URL операцией += с URLComponents::Slash
314 Иначе
316   Вызывает UrlEncode(URL, Path, URLComponents::KeepCharsPath)
318 Если (Query.Len() && bIncludeQuery)
320   Обновляет URL операцией += с URLComponents::QuestionMark
321   Обновляет URL операцией += с Query
323 Если (Fragment.Len() && bIncludeFragment)
325   Обновляет URL операцией += с URLComponents::HashTag
326   Вызывает UrlEncode(URL, Fragment, URLComponents::KeepCharsFragment)
328 Возвращает URL
```

<a id="sym-449351"></a>

## Electra::FURL_RFC3986::GetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 331 · function

```
void Electra::FURL_RFC3986::GetQueryParams(TArray<FQueryParam> & OutQueryParams,const FString & InQueryParameters,bool bPerformUrlDecoding,bool bSameNameReplacesValue)
```

AST · строки 331–386

```
333 Объявляет — TArray<FString> ValuePairs;
334 Вызывает InQueryParameters.ParseIntoArray(ValuePairs, *URLComponents::Ampersand, true)
335 Цикл — for(int32 i=0; i<ValuePairs.Num(); ++i)
337   Объявляет — int32 EqPos = 0;
338   Вызывает ValuePairs[i].FindChar(TCHAR('='), EqPos)
339   Объявляет — FQueryParam qp;
340   Объявляет — bool bOk = true;
341   Объявляет — FString k, v;
342   Если (EqPos != INDEX_NONE)
344     Записывает в k значение ValuePairs[i].Mid(0, EqPos)
345     Записывает в v значение ValuePairs[i].Mid(EqPos+1)
347   Иначе
349     Записывает в k значение ValuePairs[i]
352   Если (bPerformUrlDecoding)
354     Записывает в bOk значение UrlDecode(qp.Name, k) && UrlDecode(qp.Value, v)
356   Иначе
358     Записывает в qp.Name значение MoveTemp(k)
359     Записывает в qp.Value значение MoveTemp(v)
361   Если (bOk)
363     Если (!bSameNameReplacesValue)
365       Вызывает OutQueryParams.Emplace(MoveTemp(qp))
367     Иначе
369       Объявляет — bool bFound = false;
370       Цикл — for(int32 j=0; j<OutQueryParams.Num(); ++j)
372         Если (OutQueryParams[j].Name.Equals(qp.Name))
374           Записывает в OutQueryParams[j] значение MoveTemp(qp)
375           Записывает в bFound значение true
376           Выходит из ближайшего цикла или switch — break;
379       Если (!bFound)
381         Вызывает OutQueryParams.Emplace(MoveTemp(qp))
```

<a id="sym-449352"></a>

## Electra::FURL_RFC3986::GetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 388 · function

```
void Electra::FURL_RFC3986::GetQueryParams(TArray<FQueryParam> & OutQueryParams,bool bPerformUrlDecoding,bool bSameNameReplacesValue)
```

Передаёт управление GetQueryParams с аргументами OutQueryParams, Query, bPerformUrlDecoding, bSameNameReplacesValue. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает GetQueryParams(OutQueryParams, Query, bPerformUrlDecoding, bSameNameReplacesValue)
```

<a id="sym-449353"></a>

## Electra::FURL_RFC3986::SetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 393 · function

```
void Electra::FURL_RFC3986::SetQueryParams(const TArray<FQueryParam> & InQueryParams)
```

AST · строки 393–415

```
395 Вызывает Query.Empty()
396 Если (bIsData)
398   Завершает вызов без значения
401 Объявляет — int32 Len=0;
402 Цикл — for(int32 i=0; i<InQueryParams.Num(); ++i)
404   Обновляет Len операцией += с InQueryParams[i].Name.Len() + InQueryParams[i].Value.Len() + 2
406 Вызывает Query.Reserve(Len)
407 Цикл — for(int32 i=0; i<InQueryParams.Num(); ++i)
409   Обновляет Query операцией += с InQueryParams[i].Name + '=' + InQueryParams[i].Value
410   Если (i != InQueryParams.Num()-1)
412     Вызывает Query.AppendChar(TCHAR('&'))
```

<a id="sym-449354"></a>

## Electra::FURL_RFC3986::AddOrUpdateQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 418 · function

```
void Electra::FURL_RFC3986::AddOrUpdateQueryParams(const TArray<FQueryParam> & InQueryParams)
```

AST · строки 418–444

```
420 Если (bIsData)
422   Завершает вызов без значения
424 Объявляет — TArray<FQueryParam> Current;
425 Вызывает GetQueryParams(Current, false, true)
426 Цикл — for(int32 i=0; i<InQueryParams.Num(); ++i)
428   Объявляет — bool bUpdated = false;
429   Цикл — for(int32 j=0; j<Current.Num(); ++j)
431     Если (Current[j].Name.Equals(InQueryParams[i].Name))
433       Записывает в Current[j].Value значение InQueryParams[i].Value
434       Записывает в bUpdated значение true
435       Выходит из ближайшего цикла или switch — break;
438   Если (!bUpdated)
440     Вызывает Current.Emplace(InQueryParams[i])
443 Вызывает SetQueryParams(Current)
```

<a id="sym-449355"></a>

## Electra::FURL_RFC3986::AddOrUpdateQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 446 · function

```
void Electra::FURL_RFC3986::AddOrUpdateQueryParams(const FString & InQueryParameters)
```

AST · строки 446–463

```
448 Если (InQueryParameters.Len() > 0)
450   Объявляет — FString _Query(InQueryParameters);
451   Если (_Query[0] == TCHAR('?') || _Query[0] == TCHAR('&'))
453     Вызывает _Query.RightChopInline(1, EAllowShrinking::No)
455   Если (_Query.Len() && _Query[_Query.Len()-1] == TCHAR('&'))
457     Вызывает _Query.LeftChopInline(1, EAllowShrinking::No)
459   Объявляет — TArray<FQueryParam> qp;
460   Вызывает GetQueryParams(qp, _Query, false, true)
461   Вызывает AddOrUpdateQueryParams(qp)
```

<a id="sym-449356"></a>

## Electra::FURL_RFC3986::IsAbsolute

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 465 · function

```
bool Electra::FURL_RFC3986::IsAbsolute() const
```

AST · строки 465–468

```
467 Возвращает Scheme.Len() > 0
```

<a id="sym-449357"></a>

## Electra::FURL_RFC3986::GetPathComponents

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 470 · function

```
bool Electra::FURL_RFC3986::GetPathComponents(TArray<FString> & OutPathComponents) const
```

AST · строки 470–486

```
472 Если (bIsData)
474   Объявляет — int32 CommaPos = INDEX_NONE;
475   Если (Path.FindChar(TCHAR(','), CommaPos))
477     Объявляет — FString MediaType = Path.Mid(0, CommaPos);
478     Вызывает MediaType.ParseIntoArray(OutPathComponents, TEXT(";"), true)
479     Вызывает OutPathComponents.Emplace(Path.Mid(CommaPos + 1))
480     Возвращает true
482   Возвращает false
484 Вызывает GetPathComponents(OutPathComponents, GetPath())
485 Возвращает true
```

<a id="sym-449358"></a>

## Electra::FURL_RFC3986::GetLastPathComponent

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 488 · function

```
FString Electra::FURL_RFC3986::GetLastPathComponent() const
```

AST · строки 488–493

```
490 Объявляет — TArray<FString> Components;
491 Вызывает GetPathComponents(Components, GetPath())
492 Возвращает Components.Num() ? Components.Last() : FString()
```

<a id="sym-449359"></a>

## Electra::FURL_RFC3986::GetAuthority

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 495 · function

```
FString Electra::FURL_RFC3986::GetAuthority() const
```

AST · строки 495–530

```
497 Объявляет — FString Authority;
498 Вызывает Authority.Reserve(Scheme.Len() + UserInfo.Len() + Host.Len() + Port.Len() + 32)
499 Если (UserInfo.Len())
501   Обновляет Authority операцией += с UserInfo
502   Обновляет Authority операцией += с URLComponents::At
504 Если (bIsFile)
506   Обновляет Authority операцией += с Host
508 Иначе
511   Объявляет — int32 DummyPos = 0;
512   Если (Host.FindChar(TCHAR(':'), DummyPos))
514     Обновляет Authority операцией += с URLComponents::BracketOpen
515     Обновляет Authority операцией += с Host
516     Обновляет Authority операцией += с URLComponents::BracketClose
518   Иначе
520     Обновляет Authority операцией += с Host
523   Если (Port.Len())
525     Обновляет Authority операцией += с URLComponents::Colon
526     Обновляет Authority операцией += с Port
529 Возвращает Authority
```

<a id="sym-449360"></a>

## Electra::FURL_RFC3986::HasSameOriginAs

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 532 · function

```
bool Electra::FURL_RFC3986::HasSameOriginAs(const FURL_RFC3986 & Other)
```

AST · строки 532–545

```
544 Возвращает Scheme.Equals(Other.Scheme) && Host.Equals(Other.Host) && Port.Equals(Other.Port)
```

<a id="sym-449361"></a>

## Electra::FURL_RFC3986::ParseAuthority

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 547 · function

```
bool Electra::FURL_RFC3986::ParseAuthority(StringHelpers::FStringIterator & it)
```

AST · строки 547–569

```
549 Вызывает UserInfo.Empty()
550 Объявляет — FString Component;
551 Вызывает Component.Reserve(it.GetRemainingLength())
552 Цикл с условием — while(it && !IsPathSeparator(*it) && !IsQueryOrFragmentSeparator(*it))
555   Если (*it == TCHAR('@'))
558     Записывает в UserInfo значение Component
559     Вызывает Component.Empty()
561   Иначе
563     Обновляет Component операцией += с *it
565   Операция — ++it
567 Объявляет — StringHelpers::FStringIterator SubIt(Component);
568 Возвращает ParseHostAndPort(SubIt)
```

<a id="sym-449362"></a>

## Electra::FURL_RFC3986::ParseHostAndPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 571 · function

```
bool Electra::FURL_RFC3986::ParseHostAndPort(StringHelpers::FStringIterator & it)
```

AST · строки 571–625

```
573 Если (!it)
575   Возвращает true
577 Вызывает Host.Empty()
578 Вызывает Host.Reserve(it.GetRemainingLength())
579 Если (bIsFile)
583   Цикл с условием — while(it)
585     Обновляет Host операцией += с *it++
588 Иначе
591   Если (*it == TCHAR('['))
593     Операция — ++it
594     Цикл с условием — while(it && *it != TCHAR(']'))
596       Обновляет Host операцией += с *it++
598     Если (!it)
601       Возвращает false
603     Операция — ++it
605   Иначе
607     Цикл с условием — while(it && !IsColonSeparator(*it))
609       Обновляет Host операцией += с *it++
612   Если (it && IsColonSeparator(*it))
614     Операция — ++it
615     Вызывает Port.Empty()
616     Вызывает Port.Reserve(16)
617     Цикл с условием — while(it)
619       Обновляет Port операцией += с *it++
622   Вызывает Host.ToLowerInline()
624 Возвращает true
```

<a id="sym-449363"></a>

## Electra::FURL_RFC3986::ParsePathAndQueryFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 627 · function

```
bool Electra::FURL_RFC3986::ParsePathAndQueryFragment(StringHelpers::FStringIterator & it)
```

AST · строки 627–651

```
629 Если (it)
631   Если (!IsQueryOrFragmentSeparator(*it))
633     Если (!ParsePath(it))
635       Возвращает false
638   Если (it && IsQuerySeparator(*it))
640     Если (!ParseQuery(++it))
642       Возвращает false
645   Если (it && IsFragmentSeparator(*it))
647     Возвращает ParseFragment(++it)
650 Возвращает true
```

<a id="sym-449364"></a>

## Electra::FURL_RFC3986::ParsePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 653 · function

```
bool Electra::FURL_RFC3986::ParsePath(StringHelpers::FStringIterator & it)
```

AST · строки 653–669

```
655 Вызывает Path.Empty()
656 Вызывает Path.Reserve(it.GetRemainingLength())
657 Цикл с условием — while(it && !IsQueryOrFragmentSeparator(*it))
659   Обновляет Path операцией += с *it++
662 Объявляет — FString Decoded;
663 Если (UrlDecode(Decoded, Path))
665   Записывает в Path значение Decoded
666   Возвращает true
668 Возвращает false
```

<a id="sym-449365"></a>

## Electra::FURL_RFC3986::ParseQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 671 · function

```
bool Electra::FURL_RFC3986::ParseQuery(StringHelpers::FStringIterator & it)
```

AST · строки 671–681

```
673 Вызывает Query.Empty()
674 Вызывает Query.Reserve(it.GetRemainingLength())
676 Цикл с условием — while(it && !IsFragmentSeparator(*it))
678   Обновляет Query операцией += с *it++
680 Возвращает true
```

<a id="sym-449366"></a>

## Electra::FURL_RFC3986::ParseFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 683 · function

```
bool Electra::FURL_RFC3986::ParseFragment(StringHelpers::FStringIterator & it)
```

AST · строки 683–696

```
686 Записывает в Fragment значение it.GetRemainder()
687 Вызывает it.SetToEnd()
689 Объявляет — FString Decoded;
690 Если (UrlDecode(Decoded, Fragment))
692   Записывает в Fragment значение Decoded
693   Возвращает true
695 Возвращает false
```

<a id="sym-449367"></a>

## Electra::FURL_RFC3986::UrlDecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 698 · function

```
bool Electra::FURL_RFC3986::UrlDecode(FString & OutResult,const FString & InUrlToDecode)
```

AST · строки 698–744

```
700 Объявляет — TArray<uint8> AsciiString;
701 Вызывает AsciiString.Reserve(InUrlToDecode.Len() + 1)
702 Объявляет — auto IsHexChar = [](ANSICHAR In) ->bool { return (In >= ANSICHAR('0') && In <= ANSICHAR('9')) || (In >= ANSICHAR('a') && In <= ANSICHAR('f')) || (In >= ANSICHAR('A') && In <= ANSICHAR('F')); };
706 Объявляет — auto HexVal = [](ANSICHAR In) -> uint8 { if (In >= ANSICHAR('0') && In <= ANSICHAR('9')) { return In - ANSICHAR('0'); } else if (In >= ANSICHAR('a') && In <= ANSICHAR('f')) { return In - ANSICHAR('a') + 10; } else { return In - ANSICHAR('A') + 10; } };
725 Объявляет — FTCHARToUTF8 UTF8String(*InUrlToDecode);
726 Цикл — for(const ANSICHAR* InUTF8Bytes=UTF8String.Get(); *InUTF8Bytes; ++InUTF8Bytes)
729   Если (*InUTF8Bytes == ANSICHAR('%') && InUTF8Bytes[1] && IsHexChar(InUTF8Bytes[1]) && InUTF8Bytes[2] && IsHexChar(InUTF8Bytes[2]))
731     Объявляет — uint8 hi = HexVal(*(++InUTF8Bytes));
732     Объявляет — uint8 lo = HexVal(*(++InUTF8Bytes));
733     Вызывает AsciiString.Add((uint8)(hi * 16 + lo))
735   Иначе
737     Вызывает AsciiString.Add((uint8)*InUTF8Bytes)
740 Вызывает AsciiString.Add((uint8)0)
742 Записывает в OutResult значение UTF8_TO_TCHAR((const ANSICHAR*)AsciiString.GetData())
743 Возвращает true
```

<a id="sym-449368"></a>

## Electra::FURL_RFC3986::UrlDecode::__anon89799bf70102

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 703 · function

```
bool Electra::FURL_RFC3986::UrlDecode::__anon89799bf70102(ANSICHAR In)
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — []
704 Возвращает (In >= ANSICHAR('0') && In <= ANSICHAR('9')) || (In >= ANSICHAR('a') && In <= ANSICHAR('f')) || (In >= ANSICHAR('A') && In <= ANSICHAR('F'))
```

<a id="sym-449369"></a>

## Electra::FURL_RFC3986::UrlDecode::__anon89799bf70202

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 707 · function

```
uint8 Electra::FURL_RFC3986::UrlDecode::__anon89799bf70202(ANSICHAR In)
```

Лямбда AST · строки 707–720

```
706 Захват лямбды — []
708 Если (In >= ANSICHAR('0') && In <= ANSICHAR('9'))
710   Возвращает In - ANSICHAR('0')
712 Иначе
712   Если (In >= ANSICHAR('a') && In <= ANSICHAR('f'))
714     Возвращает In - ANSICHAR('a') + 10
716   Иначе
718     Возвращает In - ANSICHAR('A') + 10
```

<a id="sym-449370"></a>

## Electra::FURL_RFC3986::UrlEncode

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 746 · function

```
bool Electra::FURL_RFC3986::UrlEncode(FString & OutResult,const FString & InUrlToEncode,const FString & InCharsToKeep)
```

AST · строки 746–793

```
748 Объявляет — auto AnsiString = StringCast<ANSICHAR>(*InCharsToKeep);
749 Объявляет — const ANSICHAR* InKeepCharsASCII = AnsiString.Get();
750 Объявляет — auto KeepUnchanged = [InKeepCharsASCII](ANSICHAR In) -> bool { for(const ANSICHAR* Res=InKeepCharsASCII; *Res; ++Res) { if (*Res == In) { return true; } } return false; };
761 Объявляет — auto IsHexChar = [](ANSICHAR In) ->bool { return (In >= ANSICHAR('0') && In <= ANSICHAR('9')) || (In >= ANSICHAR('a') && In <= ANSICHAR('f')) || (In >= ANSICHAR('A') && In <= ANSICHAR('F')); };
766 Вызывает OutResult.Reserve(InUrlToEncode.Len() * 3)
767 Объявляет — FTCHARToUTF8 UTF8String(*InUrlToEncode);
768 Цикл — for(const ANSICHAR* InUTF8Bytes=UTF8String.Get(); *InUTF8Bytes; ++InUTF8Bytes)
770   Объявляет — uint8 c = (uint8)(*InUTF8Bytes);
772   Если ((c >= uint8('a') && c <= uint8('z')) || (c >= uint8('0') && c <= uint8('9')) || (c >= uint8('A') && c <= uint8('Z')) || c == uint8('-') || c == uint8('_') || c == uint8('.') || c == uint8('~'))
774     Обновляет OutResult операцией += с TCHAR(c)
777   Иначе
777     Если (c == uint8('%') && InUTF8Bytes[1] && IsHexChar(InUTF8Bytes[1]) && InUTF8Bytes[2] && IsHexChar(InUTF8Bytes[2]))
779       Обновляет OutResult операцией += с TCHAR(c)
780       Обновляет OutResult операцией += с TCHAR(*(++InUTF8Bytes))
781       Обновляет OutResult операцией += с TCHAR(*(++InUTF8Bytes))
783     Иначе
783       Если (KeepUnchanged(*InUTF8Bytes))
785         Обновляет OutResult операцией += с TCHAR(c)
787       Иначе
789         Обновляет OutResult операцией += с FString::Printf(TEXT("%%%02X"), c)
792 Возвращает true
```

<a id="sym-449371"></a>

## Electra::FURL_RFC3986::UrlEncode::__anon89799bf70302

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 751 · function

```
bool Electra::FURL_RFC3986::UrlEncode::__anon89799bf70302(ANSICHAR In)
```

Лямбда AST · строки 751–760

```
750 Захват лямбды — [InKeepCharsASCII]
752 Цикл — for(const ANSICHAR* Res=InKeepCharsASCII; *Res; ++Res)
754   Если (*Res == In)
756     Возвращает true
759 Возвращает false
```

<a id="sym-449372"></a>

## Electra::FURL_RFC3986::UrlEncode::__anon89799bf70402

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 762 · function

```
bool Electra::FURL_RFC3986::UrlEncode::__anon89799bf70402(ANSICHAR In)
```

Лямбда AST · строки 762–764

```
761 Захват лямбды — []
763 Возвращает (In >= ANSICHAR('0') && In <= ANSICHAR('9')) || (In >= ANSICHAR('a') && In <= ANSICHAR('f')) || (In >= ANSICHAR('A') && In <= ANSICHAR('F'))
```

<a id="sym-449373"></a>

## Electra::FURL_RFC3986::GetStandardPortForScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 795 · function

```
FString Electra::FURL_RFC3986::GetStandardPortForScheme(const FString & InScheme,bool bIgnoreCase)
```

AST · строки 795–806

```
797 Если (InScheme.Equals(URLComponents::SchemeHttp, bIgnoreCase ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive))
799   Возвращает URLComponents::Port80
801 Иначе
801   Если (InScheme.Equals(URLComponents::SchemeHttps, bIgnoreCase ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive))
803     Возвращает URLComponents::Port443
805 Возвращает FString()
```

<a id="sym-449374"></a>

## Electra::FURL_RFC3986::GetUrlEncodeSubDelimsChars

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 809 · function

```
FString Electra::FURL_RFC3986::GetUrlEncodeSubDelimsChars()
```

AST · строки 809–812

```
811 Возвращает FString(TEXT("!$&'()*+,;="))
```

<a id="sym-449375"></a>

## Electra::FURL_RFC3986::GetPathComponents

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 814 · function

```
void Electra::FURL_RFC3986::GetPathComponents(TArray<FString> & OutPathComponents,const FString & InPath)
```

AST · строки 814–820

```
816 Объявляет — TArray<FString> Components;
818 Вызывает InPath.ParseIntoArray(Components, *URLComponents::Slash, true)
819 Вызывает OutPathComponents.Append(Components)
```

<a id="sym-449376"></a>

## Electra::FURL_RFC3986::ResolveWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 822 · function

```
FURL_RFC3986 & Electra::FURL_RFC3986::ResolveWith(const FString & InChildURL)
```

Границы Ctags · строки 822–830

```
824 Объявляет — FURL_RFC3986 Other;
825 Если (Other.Parse(InChildURL))
827   Вызывает ResolveWith(Other)
829 Возвращает *this
```

<a id="sym-449377"></a>

## Electra::FURL_RFC3986::ResolveAgainst

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 832 · function

```
FURL_RFC3986 & Electra::FURL_RFC3986::ResolveAgainst(const FString & InParentURL)
```

Границы Ctags · строки 832–841

```
834 Объявляет — FURL_RFC3986 Parent;
835 Если (Parent.Parse(InParentURL))
837   Вызывает Parent.ResolveWith(*this)
838   Вызывает Swap(Parent)
840 Возвращает *this
```

<a id="sym-449378"></a>

## Electra::FURL_RFC3986::ResolveWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 846 · function

```
void Electra::FURL_RFC3986::ResolveWith(const FURL_RFC3986 & Other)
```

AST · строки 846–908

```
849 Если (Other.bIsData)
851   Вызывает Empty()
852   Записывает в Scheme значение Other.Scheme
853   Записывает в Path значение Other.Path
855 Иначе
855   Если (bIsData && Other.Scheme.IsEmpty())
858     Завершает вызов без значения
860   Иначе
860     Если (!Other.Scheme.IsEmpty())
862       Записывает в Scheme значение Other.Scheme
863       Записывает в UserInfo значение Other.UserInfo
864       Записывает в Host значение Other.Host
865       Записывает в Port значение Other.Port
866       Записывает в Path значение Other.Path
867       Записывает в Query значение Other.Query
868       Вызывает RemoveDotSegments()
870     Иначе
872       Если (!Other.Host.IsEmpty())
874         Записывает в UserInfo значение Other.UserInfo
875         Записывает в Host значение Other.Host
876         Записывает в Port значение Other.Port
877         Записывает в Path значение Other.Path
878         Записывает в Query значение Other.Query
879         Вызывает RemoveDotSegments()
881       Иначе
883         Если (Other.Path.IsEmpty())
885           Если (!Other.Query.IsEmpty())
887             Записывает в Query значение Other.Query
890         Иначе
892           Если (IsPathSeparator(Other.Path[0]))
894             Записывает в Path значение Other.Path
896           Иначе
898             Вызывает MergePath(Other.Path)
900           Вызывает RemoveDotSegments()
901           Записывает в Query значение Other.Query
905 Записывает в Fragment значение Other.Fragment
906 Записывает в bIsFile значение Scheme.Equals(URLComponents::SchemeFile)
907 Записывает в bIsData значение Scheme.Equals(URLComponents::SchemeData)
```

<a id="sym-449379"></a>

## Electra::FURL_RFC3986::BuildPathFromSegments

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 910 · function

```
void Electra::FURL_RFC3986::BuildPathFromSegments(const TArray<FString> & Components,bool bAddLeadingSlash,bool bAddTrailingSlash)
```

AST · строки 910–951

```
912 Вызывает Path.Empty()
913 Объявляет — int32 ComponentLen = 0;
914 Цикл — for(int32 i=0, iMax=Components.Num(); i<iMax; ++i)
916   Обновляет ComponentLen операцией += с Components[i].Len() + 1
918 Вызывает Path.Reserve(ComponentLen + 8)
919 Объявляет — int32 DummyPos = 0;
920 Цикл — for(int32 i=0, iMax=Components.Num(); i<iMax; ++i)
922   Если (i == 0)
924     Если (bAddLeadingSlash)
926       Записывает в Path значение URLComponents::Slash
936     Иначе
936       Если (Scheme.IsEmpty() && Components[0].FindChar(TCHAR(':'), DummyPos))
938         Записывает в Path значение URLComponents::DotSlash
941   Иначе
943     Обновляет Path операцией += с TCHAR('/')
945   Обновляет Path операцией += с Components[i]
947 Если (bAddTrailingSlash)
949   Обновляет Path операцией += с TCHAR('/')
```

<a id="sym-449380"></a>

## Electra::FURL_RFC3986::MergePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 953 · function

```
void Electra::FURL_RFC3986::MergePath(const FString & InPathToMerge)
```

AST · строки 953–979

```
956 Если (Host.Len() && Path.IsEmpty())
958   Вызывает Path.Reserve(InPathToMerge.Len() + 1)
959   Записывает в Path значение URLComponents::Slash
960   Обновляет Path операцией += с InPathToMerge
962 Иначе
964   Объявляет — int32 LastSlashPos = INDEX_NONE;
966   Если (Path.FindLastChar(TCHAR('/'), LastSlashPos))
968     Если (LastSlashPos != Path.Len()-1)
970       Вызывает Path.LeftInline(LastSlashPos+1)
972     Обновляет Path операцией += с InPathToMerge
974   Иначе
976     Записывает в Path значение InPathToMerge
```

<a id="sym-449381"></a>

## Electra::FURL_RFC3986::RemoveDotSegments

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 981 · function

```
void Electra::FURL_RFC3986::RemoveDotSegments()
```

AST · строки 981–1010

```
983 Если (Path.Len())
985   Объявляет — TArray<FString> NewSegments;
987   Объявляет — bool bHasLeadingSlash = IsPathSeparator(Path[0]);
988   Объявляет — bool bHasTrailingSlash = Path.EndsWith(URLComponents::Slash);
990   Объявляет — TArray<FString> Segments;
991   Вызывает GetPathComponents(Segments)
992   Цикл — for(int32 i=0; i<Segments.Num(); ++i)
995     Если (Segments[i].Equals(URLComponents::DotDot))
997       Если (NewSegments.Num())
999         Вызывает NewSegments.Pop()
1003     Иначе
1003       Если (!Segments[i].Equals(URLComponents::Dot))
1005         Вызывает NewSegments.Add(Segments[i])
1008   Вызывает BuildPathFromSegments(NewSegments, bHasLeadingSlash, bHasTrailingSlash)
```

<a id="sym-449382"></a>

## Electra::FURL_RFC3986::MakeRelativePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 1013 · function

```
bool Electra::FURL_RFC3986::MakeRelativePath(FString & OutRelativePath,const FString & InAbsoluteURLToMakeRelativeToThis) const
```

AST · строки 1013–1081

```
1015 Объявляет — FURL_RFC3986 Other;
1016 Если (!Other.Parse(InAbsoluteURLToMakeRelativeToThis))
1018   Возвращает false
1021 Если (!Scheme.Equals(Other.Scheme) || !UserInfo.Equals(Other.UserInfo) || !Host.Equals(Other.Host) || !Port.Equals(Other.Port))
1023   Возвращает false
1026 Если (Path.EndsWith(URLComponents::Slash) || Other.Path.EndsWith(URLComponents::Slash))
1028   Возвращает false
1031 Объявляет — TArray<FString> ThisPaths, OtherPaths;
1032 Вызывает GetPathComponents(ThisPaths, Path)
1033 Вызывает GetPathComponents(OtherPaths, Other.Path)
1034 Цикл с условием — while(ThisPaths.Num() && OtherPaths.Num() && ThisPaths[0].Equals(OtherPaths[0]))
1036   Вызывает ThisPaths.RemoveAt(0)
1037   Вызывает OtherPaths.RemoveAt(0)
1040 Объявляет — auto AssemblePaths = [](const TArray<FString>& InPaths) -> FString { FString p; for(int32 i=0,iMax=InPaths.Num(); i<iMax; ++i) { if (i) { p.Append(URLComponents::Slash); } p.Append(InPaths[i]); } return p; };
1054 Объявляет — FString RelPath;
1056 Если (ThisPaths.Num() == 1)
1058   Записывает в RelPath значение TEXT("./")
1060 Иначе
1062   Цикл — for(int32 i=1; i<ThisPaths.Num(); ++i)
1064     Вызывает RelPath.Append(TEXT("../"))
1067 Вызывает RelPath.Append(AssemblePaths(OtherPaths))
1069 Если (Other.Query.Len())
1071   Обновляет RelPath операцией += с URLComponents::QuestionMark
1072   Обновляет RelPath операцией += с Other.Query
1074 Если (Other.Fragment.Len())
1076   Обновляет RelPath операцией += с URLComponents::HashTag
1077   Вызывает UrlEncode(RelPath, Other.Fragment, URLComponents::KeepCharsFragment)
1079 Записывает в OutRelativePath значение MoveTemp(RelPath)
1080 Возвращает true
```

<a id="sym-449383"></a>

## Electra::FURL_RFC3986::MakeRelativePath::__anon89799bf70502

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/URLParser.cpp, строка 1041 · function

```
FString Electra::FURL_RFC3986::MakeRelativePath::__anon89799bf70502(const TArray<FString>& InPaths)
```

Лямбда AST · строки 1041–1052

```
1040 Захват лямбды — []
1042 Объявляет — FString p;
1043 Цикл — for(int32 i=0,iMax=InPaths.Num(); i<iMax; ++i)
1045   Если (i)
1047     Вызывает p.Append(URLComponents::Slash)
1049   Вызывает p.Append(InPaths[i])
1051 Возвращает p
```

<a id="sym-449384"></a>

## Electra::BCP47::Regexes::WholePrivateUse

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 55 · function

```
const FRegexPattern & Electra::BCP47::Regexes::WholePrivateUse()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static const FRegexPattern pu(TEXT(R"(^([xX](?:-[a-zA-Z0-9]{1,8})+)$)"));
58 Возвращает pu
```

<a id="sym-449385"></a>

## Electra::BCP47::Regexes::Language

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 60 · function

```
const FRegexPattern & Electra::BCP47::Regexes::Language()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static const FRegexPattern la(TEXT(R"(^((?:(?:[a-zA-Z]{2,3}(?:(?:-[a-zA-Z]{3}){0,3})|(?:[a-zA-Z]{4})|(?:[a-zA-Z]{5,8}))(?=-|$))))"));
63 Возвращает la
```

<a id="sym-449386"></a>

## Electra::BCP47::Regexes::Script

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 65 · function

```
const FRegexPattern & Electra::BCP47::Regexes::Script()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static const FRegexPattern sc(TEXT(R"(^-([a-zA-Z]{4})(?=-|$))"));
68 Возвращает sc
```

<a id="sym-449387"></a>

## Electra::BCP47::Regexes::Region

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 70 · function

```
const FRegexPattern & Electra::BCP47::Regexes::Region()
```

Границы Ctags · строки 70–74

```
72 Объявляет — static const FRegexPattern re(TEXT(R"(^-([a-zA-Z]{2}|[0-9]{3})(?=-|$))"));
73 Возвращает re
```

<a id="sym-449388"></a>

## Electra::BCP47::Regexes::Variant

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 75 · function

```
const FRegexPattern & Electra::BCP47::Regexes::Variant()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static const FRegexPattern va(TEXT(R"(^-([a-zA-Z0-9]{5,8}(?=-|$)|(?:[0-9][a-zA-Z0-9]{3}(?=-|$))))"));
78 Возвращает va
```

<a id="sym-449389"></a>

## Electra::BCP47::Regexes::Extension

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 80 · function

```
const FRegexPattern & Electra::BCP47::Regexes::Extension()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const FRegexPattern ex(TEXT(R"(^-([0-9a-wyzA-WYZ](?:(?:-[a-zA-Z0-9]{2,8})+)(?=-|$)))"));
83 Возвращает ex
```

<a id="sym-449390"></a>

## Electra::BCP47::Regexes::PrivateUse

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 85 · function

```
const FRegexPattern & Electra::BCP47::Regexes::PrivateUse()
```

Границы Ctags · строки 85–89

```
87 Объявляет — static const FRegexPattern pu(TEXT(R"(^-([xX](?:-[a-zA-Z0-9]{1,8})+))"));
88 Возвращает pu
```

<a id="sym-449391"></a>

## Electra::BCP47::ParseInternal

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 93 · function

```
bool Electra::BCP47::ParseInternal(FLanguageTag & OutTag,FString & OutError,const FString & InRFC5646)
```

AST · строки 93–247

```
96 Объявляет — FRegexMatcher WholePrivateUse(Regexes::WholePrivateUse(), InRFC5646);
97 Если (WholePrivateUse.FindNext())
99   Записывает в OutTag.FullLanguage значение OutTag.PrimaryLanguage = WholePrivateUse.GetCaptureGroup(1)
100   Возвращает true
103 Объявляет — auto CheckGrandfathered = [](FLanguageTag& Out, const FString& InTag, const TArray<const FString>& InList) -> bool { for(auto& i : InList) { // If it matches set the language from the list so the capitalization is as it should be,. if (i.Equals(InTag, ESearchCase::IgnoreCase)) { Out.FullLanguage = Out.PrimaryLanguage = i; return true; } } return false; };
116 Если (CheckGrandfathered(OutTag, InRFC5646, Irregulars) || CheckGrandfathered(OutTag, InRFC5646, Regulars))
118   Возвращает true
121 Операция — enum class ESubPart { None, Language, Script, Region, Variant, Extension, PrivateUse }
131 Объявляет — static const TCHAR* const SubPartNames[] = { TEXT("none"), TEXT("language"), TEXT("script"), TEXT("region"), TEXT("variant"), TEXT("extension"), TEXT("privateuse") };
141 Объявляет — ESubPart LastSuccessfulSubPart = ESubPart::None;
142 Объявляет — int32 ParsePos = 0;
143 Объявляет — FString Remainder(InRFC5646);
144 Объявляет — FRegexMatcher Language(Regexes::Language(), Remainder);
145 Если (!Language.FindNext())
147   Записывает в OutError значение TEXT("Language not found at beginning")
148   Возвращает false
150 Записывает в OutTag.FullLanguage значение Language.GetCaptureGroup(1)
151 Если (OutTag.FullLanguage.Len() == 4)
153   Записывает в OutError значение TEXT("Four letter language is reserved for future use")
154   Возвращает false
156 Вызывает Remainder.MidInline(OutTag.FullLanguage.Len())
157 Обновляет ParsePos операцией += с OutTag.FullLanguage.Len()
158 Записывает в LastSuccessfulSubPart значение ESubPart::Language
159 Объявляет — int32 PrimLangPos;
160 Если (OutTag.FullLanguage.FindChar(TCHAR('-'), PrimLangPos))
163   Записывает в OutTag.PrimaryLanguage значение ISO639::MapTo639_1(OutTag.FullLanguage.Mid(0, PrimLangPos))
164   Записывает в OutTag.ExtendedLanguage значение OutTag.FullLanguage.Mid(PrimLangPos + 1)
166   Записывает в OutTag.FullLanguage значение FString::Printf(TEXT("%s-%s"), *OutTag.PrimaryLanguage, *OutTag.ExtendedLanguage)
168 Иначе
170   Записывает в OutTag.FullLanguage значение ISO639::MapTo639_1(OutTag.FullLanguage)
171   Записывает в OutTag.PrimaryLanguage значение OutTag.FullLanguage
174 Объявляет — FRegexMatcher Script(Regexes::Script(), Remainder);
175 Если (Script.FindNext())
177   Записывает в OutTag.Script значение Script.GetCaptureGroup(1)
178   Записывает в OutTag.Script[0] значение FChar::ToUpper(OutTag.Script[0])
179   Вызывает Remainder.MidInline(1 + OutTag.Script.Len())
180   Обновляет ParsePos операцией += с 1 + OutTag.Script.Len()
181   Записывает в LastSuccessfulSubPart значение ESubPart::Script
184 Объявляет — FRegexMatcher Region(Regexes::Region(), Remainder);
185 Если (Region.FindNext())
187   Записывает в OutTag.Region значение Region.GetCaptureGroup(1).ToUpper()
188   Вызывает Remainder.MidInline(1 + OutTag.Region.Len())
189   Обновляет ParsePos операцией += с 1 + OutTag.Region.Len()
190   Записывает в LastSuccessfulSubPart значение ESubPart::Region
193 Цикл с условием — while(1)
195   Объявляет — FRegexMatcher Variant(Regexes::Variant(), Remainder);
196   Если (Variant.FindNext())
198     Объявляет — FString V(Variant.GetCaptureGroup(1));
199     Если (OutTag.Variants.ContainsByPredicate([&v=V](const FString& e){ return e.Equals(v, ESearchCase::IgnoreCase); }))
201       Записывает в OutError значение FString::Printf(TEXT("Variant %s appears more than once"), *V)
202       Возвращает false
204     Вызывает OutTag.Variants.Emplace(V)
205     Вызывает Remainder.MidInline(1 + V.Len())
206     Обновляет ParsePos операцией += с 1 + V.Len()
207     Записывает в LastSuccessfulSubPart значение ESubPart::Variant
209   Иначе
211     Выходит из ближайшего цикла или switch — break;
215 Цикл с условием — while(1)
217   Объявляет — FRegexMatcher Extension(Regexes::Extension(), Remainder);
218   Если (Extension.FindNext())
220     Вызывает OutTag.Extensions.Emplace(Extension.GetCaptureGroup(1))
221     Вызывает Remainder.MidInline(1 + OutTag.Extensions.Last().Len())
222     Обновляет ParsePos операцией += с 1 + OutTag.Extensions.Last().Len()
223     Записывает в LastSuccessfulSubPart значение ESubPart::Extension
225   Иначе
227     Выходит из ближайшего цикла или switch — break;
231 Объявляет — FRegexMatcher PrivateUse(Regexes::PrivateUse(), Remainder);
232 Если (PrivateUse.FindNext())
234   Записывает в OutTag.PrivateUse значение PrivateUse.GetCaptureGroup(1)
235   Вызывает Remainder.MidInline(1 + OutTag.PrivateUse.Len())
236   Обновляет ParsePos операцией += с 1 + OutTag.PrivateUse.Len()
237   Записывает в LastSuccessfulSubPart значение ESubPart::PrivateUse
241 Если (!Remainder.IsEmpty())
243   Записывает в OutError значение FString::Printf(TEXT("Error after %s sub tag at position %d: \"%s\""), SubPartNames[(int32)LastSuccessfulSubPart], ParsePos+1, *Remainder)
244   Возвращает false
246 Возвращает true
```

<a id="sym-449392"></a>

## Electra::BCP47::ParseInternal::__anon3241ee020102

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 104 · function

```
bool Electra::BCP47::ParseInternal::__anon3241ee020102(FLanguageTag& Out, const FString& InTag, const TArray<const FString>& InList)
```

Лямбда AST · строки 104–115

```
103 Захват лямбды — []
105 Перебор — for(auto& i : InList)
108   Если (i.Equals(InTag, ESearchCase::IgnoreCase))
110     Записывает в Out.FullLanguage значение Out.PrimaryLanguage = i
111     Возвращает true
114 Возвращает false
```

<a id="sym-449393"></a>

## Electra::BCP47::ParseInternal::__anon3241ee020202

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 199 · function

```
Electra::BCP47::ParseInternal::__anon3241ee020202(const FString& e)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [&v=V]
199 Возвращает e.Equals(v, ESearchCase::IgnoreCase)
```

<a id="sym-449394"></a>

## Electra::BCP47::ParseRFC5646Tag

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 251 · function

```
bool Electra::BCP47::ParseRFC5646Tag(FLanguageTag & OutTag,const FString & InRFC5646)
```

AST · строки 251–255

```
253 Объявляет — FString ErrorMsg;
254 Возвращает ParseInternal(OutTag, ErrorMsg, InRFC5646.ToLower())
```

<a id="sym-449395"></a>

## Electra::BCP47::FindExtendedFilteringMatch

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/BCP47-Helpers.cpp, строка 257 · function

```
TArray<int32> Electra::BCP47::FindExtendedFilteringMatch(const TArray<FLanguageTag> & InTagsToCheck,const FString & InRFC4647Ranges)
```

AST · строки 257–398

```
259 Объявляет — TArray<FString> RangesToTest;
260 Вызывает InRFC4647Ranges.ParseIntoArray(RangesToTest, TEXT(","), true)
262 Если (RangesToTest.IsEmpty())
264   Возвращает TArray<int32>()
267 Объявляет — TArray<int32> ResultIndices;
268 Цикл — for(int32 nCand=0; nCand<InTagsToCheck.Num(); ++nCand)
271   Объявляет — TArray<FString> CandidateParts;
272   Вызывает InTagsToCheck[nCand].Get().ParseIntoArray(CandidateParts, TEXT("-"), true)
274   Объявляет — bool bFoundMatch = false;
275   Цикл — for(int32 nRange=0; !bFoundMatch && nRange<RangesToTest.Num(); ++nRange)
277     Объявляет — TArray<FString> RangeParts;
278     Вызывает RangesToTest[nRange].ParseIntoArray(RangeParts, TEXT("-"), true)
279     Вызывает check(!RangeParts.IsEmpty())
281     Объявляет — bool bFirstIsWildcard = RangeParts[0].Equals(TEXT("*"));
282     Если (CandidateParts.IsEmpty())
284       Если (bFirstIsWildcard)
286         Записывает в bFoundMatch значение true
287         Вызывает ResultIndices.AddUnique(nCand)
289       Переходит к следующей итерации — continue;
291     Иначе
291       Если (bFirstIsWildcard || RangeParts[0].Equals(CandidateParts[0], ESearchCase::IgnoreCase))
293         Объявляет — int32 candPartIdx = 1;
294         Объявляет — int32 rngPartIdx = 1;
295         Объявляет — bool bMatches = true;
297         Цикл с условием — while(rngPartIdx < RangeParts.Num())
300           Если (RangeParts[rngPartIdx].Equals(TEXT("*")))
302             Операция — ++rngPartIdx
303             Переходит к следующей итерации — continue;
306           Если (candPartIdx >= CandidateParts.Num())
308             Записывает в bMatches значение false
309             Выходит из ближайшего цикла или switch — break;
312           Если (RangeParts[rngPartIdx].Equals(CandidateParts[candPartIdx], ESearchCase::IgnoreCase))
314             Операция — ++rngPartIdx
315             Операция — ++candPartIdx
316             Переходит к следующей итерации — continue;
319           Если (CandidateParts[candPartIdx].Len() == 1)
321             Записывает в bMatches значение false
322             Выходит из ближайшего цикла или switch — break;
325           Операция — ++candPartIdx
327         Если (bMatches)
329           Записывает в bFoundMatch значение true
330           Вызывает ResultIndices.AddUnique(nCand)
337 Если (ResultIndices.IsEmpty())
339   Объявляет — int32 BestMatchPos = 0;
340   Объявляет — int32 BestMatchIndex = -1;
342   Перебор — for(auto& testRange : RangesToTest)
345     Если (testRange.Contains(TEXT("*")))
347       Переходит к следующей итерации — continue;
350     Объявляет — FLanguageTag testTag;
351     Объявляет — FString parseError;
352     Если (!ParseInternal(testTag, parseError, testRange))
354       Переходит к следующей итерации — continue;
358     Цикл — for(int32 nCand=0; nCand<InTagsToCheck.Num(); ++nCand)
361       Объявляет — int32 MatchPos = 0;
362       Если (testTag.PrimaryLanguage.Equals(InTagsToCheck[nCand].PrimaryLanguage, ESearchCase::IgnoreCase))
364         Операция — ++MatchPos
365         Если (testTag.ExtendedLanguage.Equals(InTagsToCheck[nCand].ExtendedLanguage, ESearchCase::IgnoreCase))
367           Операция — ++MatchPos
368           Если (testTag.Script.Equals(InTagsToCheck[nCand].Script, ESearchCase::IgnoreCase))
370             Операция — ++MatchPos
371             Если (testTag.Region.Equals(InTagsToCheck[nCand].Region, ESearchCase::IgnoreCase))
373               Операция — ++MatchPos
379       Если (MatchPos > BestMatchPos)
381         Записывает в BestMatchPos значение MatchPos
382         Записывает в BestMatchIndex значение nCand
389     Если (BestMatchIndex >= 0)
391       Вызывает ResultIndices.Emplace(BestMatchIndex)
392       Выходит из ближайшего цикла или switch — break;
397 Возвращает ResultIndices
```

<a id="sym-449396"></a>

## Electra::ISO639::Get639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 212 · function

```
const TCHAR * Electra::ISO639::Get639_1(const FString & InFrom639_1_2_3)
```

AST · строки 212–254

```
215 Если (InFrom639_1_2_3.Len() == 2)
218   Объявляет — int32 Index = CodeMap.IndexOfByPredicate([&](const FCodeEntry& Entry) { return InFrom639_1_2_3.Equals(Entry._1); });
219   Если (Index != INDEX_NONE)
221     Возвращает CodeMap[Index]._1
224 Иначе
224   Если (InFrom639_1_2_3.Len() == 3)
227     Объявляет — int32 Index = CodeMap.IndexOfByPredicate([&](const FCodeEntry& Entry) { return InFrom639_1_2_3.Equals(Entry._3); });
228     Если (Index == INDEX_NONE)
230       Записывает в Index значение CodeMap.IndexOfByPredicate([&](const FCodeEntry& Entry) { return InFrom639_1_2_3.Equals(Entry._2B); })
232     Если (Index != INDEX_NONE)
234       Возвращает CodeMap[Index]._1
236     Иначе
246       Если (InFrom639_1_2_3.Equals(TEXT("mis")) || InFrom639_1_2_3.Equals(TEXT("zxx")) || InFrom639_1_2_3.Equals(TEXT("mul")))
249         Возвращает CodeUnd
253 Возвращает nullptr
```

<a id="sym-449397"></a>

## Electra::ISO639::Get639_1::__anon5ea454fa0102

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 218 · function

```
Electra::ISO639::Get639_1::__anon5ea454fa0102(const FCodeEntry& Entry)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [&]
218 Возвращает InFrom639_1_2_3.Equals(Entry._1)
```

<a id="sym-449398"></a>

## Electra::ISO639::Get639_1::__anon5ea454fa0202

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 227 · function

```
Electra::ISO639::Get639_1::__anon5ea454fa0202(const FCodeEntry& Entry)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [&]
227 Возвращает InFrom639_1_2_3.Equals(Entry._3)
```

<a id="sym-449399"></a>

## Electra::ISO639::Get639_1::__anon5ea454fa0302

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 230 · function

```
Electra::ISO639::Get639_1::__anon5ea454fa0302(const FCodeEntry& Entry)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [&]
230 Возвращает InFrom639_1_2_3.Equals(Entry._2B)
```

<a id="sym-449400"></a>

## Electra::ISO639::MapTo639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 257 · function

```
FString Electra::ISO639::MapTo639_1(const FString & InFrom639_1_2_3)
```

AST · строки 257–261

```
259 Объявляет — const TCHAR* Mapped = Get639_1(InFrom639_1_2_3);
260 Возвращает Mapped ? Mapped : InFrom639_1_2_3
```

<a id="sym-449401"></a>

## Electra::ISO639::RFC5646To639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/ISO639-Map.cpp, строка 264 · function

```
FString Electra::ISO639::RFC5646To639_1(const FString & InFromRFC5646)
```

AST · строки 264–275

```
266 Объявляет — FString s(InFromRFC5646);
269 Объявляет — int32 DashPos = INDEX_NONE;
270 Если (s.FindChar(TCHAR('-'), DashPos))
272   Вызывает s.LeftInline(DashPos)
274 Возвращает MapTo639_1(s)
```

<a id="sym-449402"></a>

## Electra::MPEG::FMP4BitReader::FMP4BitReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 14 · function

```
Electra::MPEG::FMP4BitReader::FMP4BitReader(const void * pData,int64 nData)
```

AST · строки 14–17

```
15 Инициализирует — : FBitstreamReader(pData, nData)
16 Пустое тело функции.
```

<a id="sym-449403"></a>

## Electra::MPEG::FMP4BitReader::ReadMP4Length

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 18 · function

```
int32 Electra::MPEG::FMP4BitReader::ReadMP4Length()
```

AST · строки 18–29

```
20 Объявляет — int32 Length = 0;
21 Цикл — for (int32 i = 0; i < 4; ++i)
23   Объявляет — uint32 Bits = GetBits(8);
24   Записывает в Length значение (Length << 7) + (Bits & 0x7f)
25   Если ((Bits & 0x80) == 0)
26     Выходит из ближайшего цикла или switch — break;
28 Возвращает Length
```

<a id="sym-449404"></a>

## Electra::MPEG::FESDescriptor::FESDescriptor

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 33 · function

```
Electra::MPEG::FESDescriptor::FESDescriptor()
```

AST · строки 33–44

```
34 Инициализирует — : ObjectTypeID(FObjectTypeID::Unknown) , StreamTypeID(FStreamType::Unknown) , BufferSize(0) , MaxBitrate(0) , AvgBitrate(0) , ESID(0) , DependsOnStreamESID(0) , StreamPriority(16) , bDependsOnStream(false)
43 Пустое тело функции.
```

<a id="sym-449405"></a>

## Electra::MPEG::FESDescriptor::SetRawData

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 46 · function

```
void Electra::MPEG::FESDescriptor::SetRawData(const void * Data,int64 Size)
```

AST · строки 46–55

```
48 Вызывает RawData.Empty()
49 Если (Size)
51   Вызывает RawData.Reserve((uint32)Size)
52   Вызывает RawData.SetNumUninitialized((uint32)Size)
53   Вызывает FMemory::Memcpy(RawData.GetData(), Data, Size)
```

<a id="sym-449406"></a>

## Electra::MPEG::FESDescriptor::GetRawData

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 57 · function

```
const TArray<uint8> & Electra::MPEG::FESDescriptor::GetRawData() const
```

Границы Ctags · строки 57–60

```
59 Возвращает RawData
```

<a id="sym-449407"></a>

## Electra::MPEG::FESDescriptor::GetCodecSpecificData

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 62 · function

```
const TArray<uint8> & Electra::MPEG::FESDescriptor::GetCodecSpecificData() const
```

Границы Ctags · строки 62–65

```
64 Возвращает CodecSpecificData
```

<a id="sym-449408"></a>

## Electra::MPEG::FESDescriptor::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 68 · function

```
bool Electra::MPEG::FESDescriptor::Parse()
```

AST · строки 68–147

```
70 Вызывает CodecSpecificData.Empty()
72 Объявляет — FMP4BitReader BitReader(RawData.GetData(), RawData.Num());
74 Если (BitReader.GetBits(8) != 3)
76   Возвращает false
79 Объявляет — int32 ESSize = BitReader.ReadMP4Length();
81 Записывает в ESID значение (uint16)BitReader.GetBits(16)
82 Записывает в bDependsOnStream значение BitReader.GetBits(1) != 0
83 Объявляет — bool bURLFlag = BitReader.GetBits(1) != 0;
84 Объявляет — bool bOCRflag = BitReader.GetBits(1) != 0;
85 Записывает в StreamPriority значение (uint8)BitReader.GetBits(5)
86 Если (bDependsOnStream)
88   Записывает в DependsOnStreamESID значение BitReader.GetBits(16)
90 Если (bURLFlag)
93   Объявляет — uint32 urlLen = BitReader.GetBits(8);
94   Вызывает BitReader.SkipBytes(urlLen)
96 Если (bOCRflag)
99   Вызывает BitReader.SkipBits(16)
103 Если (BitReader.GetBits(8) != 4)
105   Возвращает false
107 Объявляет — int32 ConfigDescrSize = BitReader.ReadMP4Length();
108 Записывает в ObjectTypeID значение static_cast<FObjectTypeID>(BitReader.GetBits(8))
109 Записывает в StreamTypeID значение static_cast<FStreamType>(BitReader.GetBits(6))
111 Вызывает BitReader.SkipBits(1)
112 Вызывает BitReader.SkipBits(1)
113 Записывает в BufferSize значение BitReader.GetBits(24)
114 Записывает в MaxBitrate значение BitReader.GetBits(32)
115 Записывает в AvgBitrate значение BitReader.GetBits(32)
116 Если (ConfigDescrSize > 13)
119   Если (BitReader.GetBits(8) != 5)
121     Возвращает false
123   Объявляет — int32 CodecSize = BitReader.ReadMP4Length();
124   Вызывает CodecSpecificData.Reserve(CodecSize)
125   Цикл — for (int32 i = 0; i < CodecSize; ++i)
127     Вызывает CodecSpecificData.Push(BitReader.GetBits(8))
132 Если (BitReader.GetBits(8) != 6)
134   Возвращает false
136 Объявляет — int32 nSLSize = BitReader.ReadMP4Length();
137 Если (nSLSize != 1)
139   Возвращает false
141 Если (BitReader.GetBits(8) != 2)
143   Возвращает false
146 Возвращает true
```

<a id="sym-449409"></a>

## Electra::MPEG::FID3V2Metadata::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 153 · function

```
bool Electra::MPEG::FID3V2Metadata::Parse(const uint8 * InData,int64 InDataSize)
```

AST · строки 153–387

```
155 Если (!(InData[0] == 'I' && InData[1] == 'D' && InData[2] == '3' && InData[3] != 0xff && InData[4] != 0xff && InData[6] < 0x80 && InData[7] < 0x80 && InData[8] < 0x80 && InData[9] < 0x80))
158   Возвращает false
160 Объявляет — auto GetID3Size = [](const uint8* InAddr) -> int32 { return (int32) (10U + (static_cast<uint32>(InAddr[0]) << 21) + (static_cast<uint32>(InAddr[1]) << 14) + (static_cast<uint32>(InAddr[2]) << 7) + InAddr[3]); };
164 Объявляет — auto GetTagSize = [](const uint8* InAddr) -> int32 { return (int32) (10U + (static_cast<uint32>(InAddr[0]) << 24) + (static_cast<uint32>(InAddr[1]) << 16) + (static_cast<uint32>(InAddr[2]) << 8) + InAddr[3]); };
168 Если (GetID3Size(InData + 6) > InDataSize)
170   Возвращает false
173 Если ((InData[5] & 0x80) != 0)
175   Вызывает check(!"unsynchronization not currently supported")
176   Возвращает false
179 Если ((InData[5] & 0x20) != 0)
181   Возвращает false
183 Объявляет — int32 HeaderSize = 10;
184 Если ((InData[5] & 0x40) != 0)
186   Вызывает check(!"extended header not currently supported")
187   Возвращает false
190 Объявляет — const uint8* InDataEnd = InData + InDataSize;
191 Обновляет InData операцией += с HeaderSize
192 Объявляет — auto GetString = [](const uint8* InStr, int32 NumBytes, const uint8** OutPtr=nullptr, int32* InOutEncoding=nullptr) -> FString { if (InStr && NumBytes > 0) { int32 Encoding = (!InOutEncoding || (InOutEncoding && *InOutEncoding<0)) ? *InStr++ : *InOutEncoding; if (InOutEncoding) { *InOutEncoding = Encoding; } if (Encoding == 0) { // ISO 8859-1 encoding TArray<uint8> ConvBuf; ConvBuf.Reserve(NumBytes*2); const uint8* SrcPtr = reinterpret_cast<const uint8*>(InStr); int32 NumSrcChars = NumBytes - 1; for(int32 i=0; i<NumSrcChars; ++i, ++SrcPtr) { if (*SrcPtr == 0x00) { ++SrcPtr; break; } // Permitted whitespaces if (*SrcPtr == 0x0a || *SrcPtr == 0x09) { ConvBuf.Add(*SrcPtr); } else if (*SrcPtr >= 0x20 && *SrcPtr < 0x80) { ConvBuf.Add(*SrcPtr); } else if (*SrcPtr >= 0xa0) { // We can convert straight from ISO 8859-1 to UTF8 by doing this: ConvBuf.Add(0xc0 | (*SrcPtr >> 6)); ConvBuf.Add(0x80 | (*SrcPtr & 0x3f)); } } if (OutPtr) { *OutPtr = SrcPtr; } auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(ConvBuf.GetData()), ConvBuf.Num()); return FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length()); } else if (Encoding == 1 && NumBytes > 1) { const uint8* SrcPtr = reinterpret_cast<const uint8*>(InStr); if (OutPtr) { *OutPtr = SrcPtr + NumBytes; } int32 NumSrcChars = NumBytes - 1; uint16 BOM = ((uint16)SrcPtr[0] << 8) | SrcPtr[1]; // Have BOM? if (BOM == 0xfffe) { auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UCS2CHAR*>(SrcPtr+2), NumSrcChars/2-1); return FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length()); } else if (BOM == 0xfeff) { TArray<uint8> be; be.AddUninitialized(NumSrcChars); for(int32 k=0; k<NumSrcChars; k+=2) { be[k+0] = SrcPtr[k+1]; be[k+1] = SrcPtr[k+0]; } auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UCS2CHAR*>(be.GetData()+2), NumSrcChars/2-1); return FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length()); } } } return FString(); };
269 Цикл с условием — while(InData+10 < InDataEnd)
271   Если (((InData[0] >= 'A' && InData[0] <= 'Z') || (InData[0] >= '0' && InData[0] <= '9')) && ((InData[1] >= 'A' && InData[1] <= 'Z') || (InData[1] >= '0' && InData[1] <= '9')) && ((InData[2] >= 'A' && InData[2] <= 'Z') || (InData[2] >= '0' && InData[2] <= '9')) && ((InData[3] >= 'A' && InData[3] <= 'Z') || (InData[3] >= '0' && InData[3] <= '9')))
276     Объявляет — uint32 FrameID = (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]);
277     Объявляет — int32 FrameSize = (int32)GetTagSize(InData + 4);
278     Если (FrameSize <= 10)
280       Возвращает false
282     Объявляет — const uint8* const FrameEnd = InData + FrameSize;
283     Объявляет — uint16 Flags = (InData[8] << 8) | InData[9];
285     Если ((Flags & 0xc0) != 0)
287       Обновляет InData операцией += с FrameSize
288       Переходит к следующей итерации — continue;
290     Выбор ветви — switch(FrameID)
292       Ветка default
294         Выходит из ближайшего цикла или switch — break;
297       Ветка Utils::Make4CC('T','L','E','N')
299         Объявляет — FString ms(GetString(InData + 10, FrameSize - 10));
300         Объявляет — int64 dur = -1;
301         Вызывает LexFromString(dur, *ms)
302         Если (dur > 0)
304           Объявляет — FTimespan Duration = FTimespan::FromMilliseconds((double)dur);
305           Объявляет — FItem Item {.Value = FVariant(Duration) };
306           Вызывает Tags.Emplace(FrameID, MoveTemp(Item))
308         Выходит из ближайшего цикла или switch — break;
311       Ветка Utils::Make4CC('M','L','L','T')
313         Объявляет — TArray<uint8> Blob(InData + 10, FrameSize - 10);
314         Объявляет — FItem Item {.Value = FVariant(MoveTemp(Blob)) };
315         Вызывает Tags.Emplace(FrameID, MoveTemp(Item))
316         Выходит из ближайшего цикла или switch — break;
319       Ветка Utils::Make4CC('A','P','I','C')
321         Объявляет — const uint8* NextData = InData + 10;
322         Объявляет — int32 TextEncoding = -1;
323         Объявляет — FString MimeType(GetString(NextData, FrameEnd - NextData, &NextData, &TextEncoding));
324         Если (NextData < FrameEnd)
326           Объявляет — uint8 PictureType = *NextData++;
327           Объявляет — FString Description(GetString(NextData, FrameEnd - NextData, &NextData, &TextEncoding));
328           Объявляет — int32 ImageSize = FrameEnd - NextData;
329           Объявляет — TArray<uint8> PicData(NextData, ImageSize);
330           Объявляет — FItem Item {.MimeType = MoveTemp(MimeType), .Value = FVariant(MoveTemp(PicData)), .ItemType = PictureType };
331           Вызывает Tags.Emplace(FrameID, MoveTemp(Item))
333         Выходит из ближайшего цикла или switch — break;
336       Ветка Utils::Make4CC('P','R','I','V')
338         Объявляет — int32 TextEncoding = 0;
339         Объявляет — const uint8* NextData = InData + 10;
340         Объявляет — FString Owner(GetString(NextData, FrameEnd - NextData, &NextData, &TextEncoding));
341         Объявляет — int32 PrivateSize = FrameEnd - NextData;
342         Объявляет — TArray<uint8> PrivateData(NextData, PrivateSize);
343         Объявляет — FItem& Item = PrivateItems.Emplace_GetRef();
344         Записывает в Item.MimeType значение MoveTemp(Owner)
345         Записывает в Item.Value значение FVariant(MoveTemp(PrivateData))
346         Выходит из ближайшего цикла или switch — break;
349       Ветка Utils::Make4CC('T','A','L','B')
350       Ветка Utils::Make4CC('T','C','O','M')
351       Ветка Utils::Make4CC('T','C','O','N')
352       Ветка Utils::Make4CC('T','C','O','P')
353       Ветка Utils::Make4CC('T','D','A','T')
354       Ветка Utils::Make4CC('T','E','N','C')
355       Ветка Utils::Make4CC('T','E','X','T')
356       Ветка Utils::Make4CC('T','I','M','E')
357       Ветка Utils::Make4CC('T','I','T','1')
358       Ветка Utils::Make4CC('T','I','T','2')
359       Ветка Utils::Make4CC('T','I','T','3')
360       Ветка Utils::Make4CC('T','L','A','N')
361       Ветка Utils::Make4CC('T','P','E','1')
362       Ветка Utils::Make4CC('T','P','E','2')
363       Ветка Utils::Make4CC('T','P','E','3')
364       Ветка Utils::Make4CC('T','P','E','4')
365       Ветка Utils::Make4CC('T','P','O','S')
366       Ветка Utils::Make4CC('T','P','U','B')
367       Ветка Utils::Make4CC('T','R','C','K')
368       Ветка Utils::Make4CC('T','Y','E','R')
370         Объявляет — FString s(GetString(InData + 10, FrameSize - 10));
371         Если (s.Len())
373           Объявляет — FItem Item {.Value = FVariant(MoveTemp(s)) };
374           Вызывает Tags.Emplace(FrameID, MoveTemp(Item))
376         Выходит из ближайшего цикла или switch — break;
379     Обновляет InData операцией += с FrameSize
381   Иначе
383     Возвращает InData[0] == 0
386 Возвращает true
```

<a id="sym-449410"></a>

## Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0102

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 161 · function

```
int32 Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0102(const uint8* InAddr)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает (int32) (10U + (static_cast<uint32>(InAddr[0]) << 21) + (static_cast<uint32>(InAddr[1]) << 14) + (static_cast<uint32>(InAddr[2]) << 7) + InAddr[3])
```

<a id="sym-449411"></a>

## Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0202

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 165 · function

```
int32 Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0202(const uint8* InAddr)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Возвращает (int32) (10U + (static_cast<uint32>(InAddr[0]) << 24) + (static_cast<uint32>(InAddr[1]) << 16) + (static_cast<uint32>(InAddr[2]) << 8) + InAddr[3])
```

<a id="sym-449412"></a>

## Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0302

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 193 · function

```
FString Electra::MPEG::FID3V2Metadata::Parse::__anon19138c9c0302(const uint8* InStr, int32 NumBytes, const uint8** OutPtr=nullptr, int32* InOutEncoding=nullptr)
```

Лямбда AST · строки 193–268

```
192 Захват лямбды — []
194 Если (InStr && NumBytes > 0)
196   Объявляет — int32 Encoding = (!InOutEncoding || (InOutEncoding && *InOutEncoding<0)) ? *InStr++ : *InOutEncoding;
197   Если (InOutEncoding)
199     Записывает в *InOutEncoding значение Encoding
201   Если (Encoding == 0)
204     Объявляет — TArray<uint8> ConvBuf;
205     Вызывает ConvBuf.Reserve(NumBytes*2)
206     Объявляет — const uint8* SrcPtr = reinterpret_cast<const uint8*>(InStr);
207     Объявляет — int32 NumSrcChars = NumBytes - 1;
208     Цикл — for(int32 i=0; i<NumSrcChars; ++i, ++SrcPtr)
210       Если (*SrcPtr == 0x00)
212         Операция — ++SrcPtr
213         Выходит из ближайшего цикла или switch — break;
216       Если (*SrcPtr == 0x0a || *SrcPtr == 0x09)
218         Вызывает ConvBuf.Add(*SrcPtr)
220       Иначе
220         Если (*SrcPtr >= 0x20 && *SrcPtr < 0x80)
222           Вызывает ConvBuf.Add(*SrcPtr)
224         Иначе
224           Если (*SrcPtr >= 0xa0)
227             Вызывает ConvBuf.Add(0xc0 | (*SrcPtr >> 6))
228             Вызывает ConvBuf.Add(0x80 | (*SrcPtr & 0x3f))
231     Если (OutPtr)
233       Записывает в *OutPtr значение SrcPtr
235     Объявляет — auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(ConvBuf.GetData()), ConvBuf.Num());
236     Возвращает FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length())
238   Иначе
238     Если (Encoding == 1 && NumBytes > 1)
240       Объявляет — const uint8* SrcPtr = reinterpret_cast<const uint8*>(InStr);
241       Если (OutPtr)
243         Записывает в *OutPtr значение SrcPtr + NumBytes
245       Объявляет — int32 NumSrcChars = NumBytes - 1;
246       Объявляет — uint16 BOM = ((uint16)SrcPtr[0] << 8) | SrcPtr[1];
248       Если (BOM == 0xfffe)
250         Объявляет — auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UCS2CHAR*>(SrcPtr+2), NumSrcChars/2-1);
251         Возвращает FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length())
253       Иначе
253         Если (BOM == 0xfeff)
255           Объявляет — TArray<uint8> be;
256           Вызывает be.AddUninitialized(NumSrcChars)
257           Цикл — for(int32 k=0; k<NumSrcChars; k+=2)
259             Записывает в be[k+0] значение SrcPtr[k+1]
260             Записывает в be[k+1] значение SrcPtr[k+0]
262           Объявляет — auto Cnv = StringCast<TCHAR>(reinterpret_cast<const UCS2CHAR*>(be.GetData()+2), NumSrcChars/2-1);
263           Возвращает FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length())
267 Возвращает FString()
```

<a id="sym-449413"></a>

## Electra::MPEG::FID3V2Metadata::HaveTag

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 388 · function

```
bool Electra::MPEG::FID3V2Metadata::HaveTag(uint32 InTag)
```

AST · строки 388–392

```
390 Объявляет — const FItem* v = Tags.Find(InTag);
391 Возвращает !!v
```

<a id="sym-449414"></a>

## Electra::MPEG::FID3V2Metadata::GetTag

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 393 · function

```
bool Electra::MPEG::FID3V2Metadata::GetTag(FItem & OutValue,uint32 InTag)
```

AST · строки 393–401

```
395 Объявляет — const FItem* v = Tags.Find(InTag);
396 Если (v)
398   Записывает в OutValue значение *v
400 Возвращает !!v
```

<a id="sym-449415"></a>

## Electra::MPEG::FID3V2Metadata::GetTags

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 402 · function

```
const TMap<uint32,FID3V2Metadata::FItem> & Electra::MPEG::FID3V2Metadata::GetTags() const
```

Границы Ctags · строки 402–405

```
404 Возвращает Tags
```

<a id="sym-449416"></a>

## Electra::MPEG::FID3V2Metadata::GetTags

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 407 · function

```
TMap<uint32,FID3V2Metadata::FItem> & Electra::MPEG::FID3V2Metadata::GetTags()
```

Границы Ctags · строки 407–410

```
409 Возвращает Tags
```

<a id="sym-449417"></a>

## Electra::MPEG::FID3V2Metadata::GetPrivateItems

Plugins/Media/ElectraUtil/Source/ElectraBase/Private/Utilities/UtilsMPEG.cpp, строка 412 · function

```
const TArray<FID3V2Metadata::FItem> & Electra::MPEG::FID3V2Metadata::GetPrivateItems() const
```

Границы Ctags · строки 412–415

```
414 Возвращает PrivateItems
```

<a id="sym-449418"></a>

## Electra::FCodecTypeFormat::FTMCDTimecode::IsDropFrame

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 114 · function

```
bool Electra::FCodecTypeFormat::FTMCDTimecode::IsDropFrame() const
```

AST · строки 114–115

```
115 Возвращает !!(Flags & EFlags::DropFrame)
```

<a id="sym-449419"></a>

## Electra::FCodecTypeFormat::FTMCDTimecode::WrapsAfter24Hours

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 117 · function

```
bool Electra::FCodecTypeFormat::FTMCDTimecode::WrapsAfter24Hours() const
```

AST · строки 117–118

```
118 Возвращает !!(Flags & EFlags::Max24Hour)
```

<a id="sym-449420"></a>

## Electra::FCodecTypeFormat::FTMCDTimecode::SupportsNegativeTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 120 · function

```
bool Electra::FCodecTypeFormat::FTMCDTimecode::SupportsNegativeTime() const
```

AST · строки 120–121

```
121 Возвращает !!(Flags & EFlags::AllowNegativeTimes)
```

<a id="sym-449421"></a>

## Electra::FCodecTypeFormat::FTMCDTimecode::GetFrameRate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 123 · function

```
FFrameRate Electra::FCodecTypeFormat::FTMCDTimecode::GetFrameRate() const
```

AST · строки 123–124

```
124 Возвращает IsDropFrame() ? FFrameRate(Timescale, FrameDuration) : FFrameRate(NumberOfFrames, 1)
```

<a id="sym-449422"></a>

## Electra::FCodecTypeFormat::FTMCDTimecode::ConvertToTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 126 · function

```
FTimecode Electra::FCodecTypeFormat::FTMCDTimecode::ConvertToTimecode(uint32 InSampleTimecode) const
```

AST · строки 126–133

```
129 Вызывает check(InSampleTimecode <= 0x7fffffffU)
130 Объявляет — const FFrameRate FrameRate = GetFrameRate();
132 Возвращает FTimecode(FrameRate.AsSeconds(FFrameTime(FFrameNumber(static_cast<int32>(InSampleTimecode)))), FrameRate, IsDropFrame(), WrapsAfter24Hours())
```

<a id="sym-449423"></a>

## Electra::FDRMTypeFormat::IsEncrypted

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/CodecTypeFormat.h, строка 190 · function

```
bool Electra::FDRMTypeFormat::IsEncrypted() const
```

AST · строки 190–191

```
191 Возвращает !EncryptionInfo.IsType<FNullEncryptionInfo>()
```

<a id="sym-449424"></a>

## FMediaEvent::FMediaEvent

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 14 · function

```
FMediaEvent::FMediaEvent()
```

AST · строки 14–15

```
14 Инициализирует — : Event(FPlatformProcess::GetSynchEventFromPool(true))
15 Пустое тело функции.
```

<a id="sym-449425"></a>

## FMediaEvent::~FMediaEvent

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 17 · function

```
FMediaEvent::~FMediaEvent()
```

AST · строки 17–21

```
19 Вызывает Event->Trigger()
20 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-449426"></a>

## FMediaEvent::Wait

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 26 · function

```
void FMediaEvent::Wait()
```

Передаёт управление Event->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Event->Wait()
```

<a id="sym-449427"></a>

## FMediaEvent::WaitAndReset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 34 · function

```
void FMediaEvent::WaitAndReset()
```

AST · строки 34–38

```
36 Вызывает Event->Wait()
37 Вызывает Event->Reset()
```

<a id="sym-449428"></a>

## FMediaEvent::Signal

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 43 · function

```
void FMediaEvent::Signal()
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Event->Trigger()
```

<a id="sym-449429"></a>

## FMediaEvent::Reset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 51 · function

```
void FMediaEvent::Reset()
```

Передаёт управление Event->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Event->Reset()
```

<a id="sym-449430"></a>

## FMediaEvent::IsSignaled

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 59 · function

```
bool FMediaEvent::IsSignaled() const
```

Возвращает результат Event->Wait с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Event->Wait(0)
```

<a id="sym-449431"></a>

## FMediaEvent::WaitTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 68 · function

```
bool FMediaEvent::WaitTimeout(int64 MicroSeconds)
```

AST · строки 68–71

```
70 Возвращает Event->Wait(FTimespan::FromMicroseconds(MicroSeconds))
```

<a id="sym-449432"></a>

## FMediaEvent::WaitTimeoutAndReset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaEventSignal.h, строка 77 · function

```
bool FMediaEvent::WaitTimeoutAndReset(int64 MicroSeconds)
```

AST · строки 77–86

```
79 Вызывает check(MicroSeconds > 0)
80 Объявляет — bool bGot = Event->Wait(FTimespan::FromMicroseconds(MicroSeconds));
81 Если (bGot)
83   Вызывает Event->Reset()
85 Возвращает bGot
```

<a id="sym-449433"></a>

## FMediaInterlockedRead

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 10 · function

```
uint32 FMediaInterlockedRead(uint32 volatile & variable)
```

AST · строки 10–13

```
12 Возвращает (uint32)FPlatformAtomics::AtomicRead_Relaxed((volatile const int32*)&variable)
```

<a id="sym-449434"></a>

## FMediaInterlockedIncrement

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 15 · function

```
uint32 FMediaInterlockedIncrement(uint32 volatile & variable)
```

AST · строки 15–19

```
18 Возвращает (uint32)(FPlatformAtomics::InterlockedIncrement((volatile int32*)&variable) - 1)
```

<a id="sym-449435"></a>

## FMediaInterlockedDecrement

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 21 · function

```
uint32 FMediaInterlockedDecrement(uint32 volatile & variable)
```

AST · строки 21–25

```
24 Возвращает (uint32)(FPlatformAtomics::InterlockedDecrement((volatile int32*)&variable) + 1)
```

<a id="sym-449436"></a>

## FMediaInterlockedAdd

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 27 · function

```
uint32 FMediaInterlockedAdd(uint32 volatile & variable,uint32 value)
```

AST · строки 27–30

```
29 Возвращает (uint32)FPlatformAtomics::InterlockedAdd((volatile int32*)&variable, (int32)value)
```

<a id="sym-449437"></a>

## FMediaInterlockedExchange

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 32 · function

```
uint32 FMediaInterlockedExchange(uint32 volatile & variable,uint32 exchangeValue)
```

AST · строки 32–35

```
34 Возвращает (uint32)FPlatformAtomics::InterlockedExchange((volatile int32*)&variable, (int32)exchangeValue)
```

<a id="sym-449438"></a>

## FMediaInterlockedExchangePointerVoid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 37 · function

```
void * FMediaInterlockedExchangePointerVoid(void * volatile & variable,void * pExchangeValue)
```

AST · строки 37–40

```
39 Возвращает FPlatformAtomics::InterlockedExchangePtr((void**)&variable, pExchangeValue)
```

<a id="sym-449439"></a>

## FMediaInterlockedCompareExchange

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 42 · function

```
uint32 FMediaInterlockedCompareExchange(uint32 volatile & variable,uint32 exchangeValue,uint32 compareValue)
```

AST · строки 42–45

```
44 Возвращает (uint32)FPlatformAtomics::InterlockedCompareExchange((volatile int32*)&variable, (int32)exchangeValue, (int32)compareValue)
```

<a id="sym-449440"></a>

## FMediaInterlockedCompareExchangePointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 47 · function

```
void * FMediaInterlockedCompareExchangePointer(void * volatile & variable,void * pExchangeValue,void * pCompareValue)
```

AST · строки 47–50

```
49 Возвращает (void*)FPlatformAtomics::InterlockedCompareExchange((volatile int64*)&variable, (int64)pExchangeValue, (int64)pCompareValue)
```

<a id="sym-449441"></a>

## FMediaInterlockedRead64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 52 · function

```
uint64 FMediaInterlockedRead64(uint64 volatile & variable)
```

AST · строки 52–55

```
54 Возвращает (uint64)FPlatformAtomics::AtomicRead_Relaxed((volatile const int64*)&variable)
```

<a id="sym-449442"></a>

## FMediaInterlockedAdd64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 57 · function

```
uint64 FMediaInterlockedAdd64(uint64 volatile & variable,uint64 value)
```

AST · строки 57–60

```
59 Возвращает (uint64)FPlatformAtomics::InterlockedAdd((volatile int64*)&variable, (int64)value)
```

<a id="sym-449443"></a>

## FMediaInterlockedRead

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 62 · function

```
int32 FMediaInterlockedRead(int32 volatile & variable)
```

Возвращает результат FPlatformAtomics::AtomicRead_Relaxed с аргументами &variable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FPlatformAtomics::AtomicRead_Relaxed(&variable)
```

<a id="sym-449444"></a>

## FMediaInterlockedIncrement

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 67 · function

```
int32 FMediaInterlockedIncrement(int32 volatile & variable)
```

AST · строки 67–71

```
70 Возвращает FPlatformAtomics::InterlockedIncrement(&variable) - 1
```

<a id="sym-449445"></a>

## FMediaInterlockedDecrement

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 73 · function

```
int32 FMediaInterlockedDecrement(int32 volatile & variable)
```

AST · строки 73–77

```
76 Возвращает FPlatformAtomics::InterlockedDecrement(&variable) + 1
```

<a id="sym-449446"></a>

## FMediaInterlockedAdd

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 79 · function

```
int32 FMediaInterlockedAdd(int32 volatile & variable,int32 value)
```

Возвращает результат FPlatformAtomics::InterlockedAdd с аргументами &variable, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FPlatformAtomics::InterlockedAdd(&variable, value)
```

<a id="sym-449447"></a>

## FMediaInterlockedExchange

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 84 · function

```
int32 FMediaInterlockedExchange(int32 volatile & variable,int32 exchangeValue)
```

Возвращает результат FPlatformAtomics::InterlockedExchange с аргументами &variable, exchangeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FPlatformAtomics::InterlockedExchange(&variable, exchangeValue)
```

<a id="sym-449448"></a>

## FMediaInterlockedCompareExchange

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 89 · function

```
int32 FMediaInterlockedCompareExchange(int32 volatile & variable,int32 exchangeValue,int32 compareValue)
```

Возвращает результат FPlatformAtomics::InterlockedCompareExchange с аргументами &variable, exchangeValue, compareValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FPlatformAtomics::InterlockedCompareExchange(&variable, exchangeValue, compareValue)
```

<a id="sym-449449"></a>

## TMediaInterlockedExchangePointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaInterlocked.h, строка 95 · function

```
T * TMediaInterlockedExchangePointer(T * volatile & variable,X * pExchangeValue)
```

AST · строки 95–98

```
97 Возвращает ((T*)FMediaInterlockedExchangePointerVoid((void* volatile&)variable, (void*)pExchangeValue))
```

<a id="sym-449450"></a>

## FMediaLockNone::Lock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 15 · function

```
void FMediaLockNone::Lock() const
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-449451"></a>

## FMediaLockNone::Unlock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 16 · function

```
void FMediaLockNone::Unlock() const
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-449452"></a>

## FMediaLockNone::ScopedLock::ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 21 · function

```
FMediaLockNone::ScopedLock::ScopedLock(const FMediaLockNone & lock)
```

AST · строки 21–22

```
21 Инициализирует — : LockToUse(lock)
22 Пустое тело функции.
```

<a id="sym-449453"></a>

## FMediaLockNone::ScopedLock::~ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 23 · prototype

```
FMediaLockNone::ScopedLock::~ScopedLock()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449454"></a>

## FMediaLockNone::ScopedLock::ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 25 · prototype

```
FMediaLockNone::ScopedLock::ScopedLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-449455"></a>

## FMediaLockCriticalSection::FMediaLockCriticalSection

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 38 · function

```
FMediaLockCriticalSection::FMediaLockCriticalSection()
```

AST · строки 38–42

```
40 Вызывает CriticalSection.Lock()
41 Вызывает CriticalSection.Unlock()
```

<a id="sym-449456"></a>

## FMediaLockCriticalSection::Lock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 44 · function

```
void FMediaLockCriticalSection::Lock() const
```

Передаёт управление CriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает CriticalSection.Lock()
```

<a id="sym-449457"></a>

## FMediaLockCriticalSection::Unlock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 48 · function

```
void FMediaLockCriticalSection::Unlock() const
```

Передаёт управление CriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает CriticalSection.Unlock()
```

<a id="sym-449458"></a>

## FMediaLockCriticalSection::ScopedLock::ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 56 · function

```
FMediaLockCriticalSection::ScopedLock::ScopedLock(const FMediaLockCriticalSection & lock)
```

AST · строки 56–59

```
56 Инициализирует — : LockToUse(lock)
58 Вызывает LockToUse.Lock()
```

<a id="sym-449459"></a>

## FMediaLockCriticalSection::ScopedLock::~ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 60 · function

```
FMediaLockCriticalSection::ScopedLock::~ScopedLock()
```

Передаёт управление LockToUse.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает LockToUse.Unlock()
```

<a id="sym-449460"></a>

## FMediaLockCriticalSection::ScopedLock::ScopedLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaLock.h, строка 65 · prototype

```
FMediaLockCriticalSection::ScopedLock::ScopedLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-449461"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 18 · function

```
uint16 MEDIA_ENDIAN_SWAP(uint16 value)
```

AST · строки 18–21

```
20 Возвращает ((value >> 8) | (value << 8))
```

<a id="sym-449462"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 23 · function

```
int16 MEDIA_ENDIAN_SWAP(int16 value)
```

AST · строки 23–26

```
25 Возвращает (int16(MEDIA_ENDIAN_SWAP(uint16(value))))
```

<a id="sym-449463"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 28 · function

```
uint32 MEDIA_ENDIAN_SWAP(uint32 value)
```

AST · строки 28–31

```
30 Возвращает ((value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24))
```

<a id="sym-449464"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 33 · function

```
int32 MEDIA_ENDIAN_SWAP(int32 value)
```

AST · строки 33–36

```
35 Возвращает (int32(MEDIA_ENDIAN_SWAP(uint32(value))))
```

<a id="sym-449465"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 38 · function

```
uint64 MEDIA_ENDIAN_SWAP(uint64 value)
```

AST · строки 38–41

```
40 Возвращает ((uint64(MEDIA_ENDIAN_SWAP(uint32(value & 0xffffffffU))) << 32) | uint64(MEDIA_ENDIAN_SWAP(uint32(value >> 32))))
```

<a id="sym-449466"></a>

## MEDIA_ENDIAN_SWAP

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 43 · function

```
int64 MEDIA_ENDIAN_SWAP(int64 value)
```

AST · строки 43–46

```
45 Возвращает (int64(MEDIA_ENDIAN_SWAP(uint64(value))))
```

<a id="sym-449467"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 50 · function

```
uint8 MEDIA_TO_BIG_ENDIAN(uint8 value)
```

AST · строки 50–50

```
50 Возвращает (value)
```

<a id="sym-449468"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 51 · function

```
int8 MEDIA_TO_BIG_ENDIAN(int8 value)
```

AST · строки 51–51

```
51 Возвращает (value)
```

<a id="sym-449469"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 52 · function

```
uint8 MEDIA_TO_LITTLE_ENDIAN(uint8 value)
```

AST · строки 52–52

```
52 Возвращает (value)
```

<a id="sym-449470"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 53 · function

```
int8 MEDIA_TO_LITTLE_ENDIAN(int8 value)
```

AST · строки 53–53

```
53 Возвращает (value)
```

<a id="sym-449471"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 54 · function

```
uint8 MEDIA_FROM_BIG_ENDIAN(uint8 value)
```

AST · строки 54–54

```
54 Возвращает (value)
```

<a id="sym-449472"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 55 · function

```
int8 MEDIA_FROM_BIG_ENDIAN(int8 value)
```

AST · строки 55–55

```
55 Возвращает (value)
```

<a id="sym-449473"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 56 · function

```
uint8 MEDIA_FROM_LITTLE_ENDIAN(uint8 value)
```

AST · строки 56–56

```
56 Возвращает (value)
```

<a id="sym-449474"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 57 · function

```
int8 MEDIA_FROM_LITTLE_ENDIAN(int8 value)
```

AST · строки 57–57

```
57 Возвращает (value)
```

<a id="sym-449475"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 62 · function

```
uint16 MEDIA_TO_BIG_ENDIAN(uint16 value)
```

AST · строки 62–62

```
62 Возвращает (value)
```

<a id="sym-449476"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 63 · function

```
int16 MEDIA_TO_BIG_ENDIAN(int16 value)
```

AST · строки 63–63

```
63 Возвращает (value)
```

<a id="sym-449477"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 64 · function

```
int32 MEDIA_TO_BIG_ENDIAN(int32 value)
```

AST · строки 64–64

```
64 Возвращает (value)
```

<a id="sym-449478"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 65 · function

```
uint32 MEDIA_TO_BIG_ENDIAN(uint32 value)
```

AST · строки 65–65

```
65 Возвращает (value)
```

<a id="sym-449479"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 66 · function

```
int64 MEDIA_TO_BIG_ENDIAN(int64 value)
```

AST · строки 66–66

```
66 Возвращает (value)
```

<a id="sym-449480"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 67 · function

```
uint64 MEDIA_TO_BIG_ENDIAN(uint64 value)
```

AST · строки 67–67

```
67 Возвращает (value)
```

<a id="sym-449481"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 69 · function

```
uint16 MEDIA_TO_LITTLE_ENDIAN(uint16 value)
```

AST · строки 69–69

```
69 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449482"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 70 · function

```
int16 MEDIA_TO_LITTLE_ENDIAN(int16 value)
```

AST · строки 70–70

```
70 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449483"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 71 · function

```
int32 MEDIA_TO_LITTLE_ENDIAN(int32 value)
```

AST · строки 71–71

```
71 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449484"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 72 · function

```
uint32 MEDIA_TO_LITTLE_ENDIAN(uint32 value)
```

AST · строки 72–72

```
72 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449485"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 73 · function

```
int64 MEDIA_TO_LITTLE_ENDIAN(int64 value)
```

AST · строки 73–73

```
73 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449486"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 74 · function

```
uint64 MEDIA_TO_LITTLE_ENDIAN(uint64 value)
```

AST · строки 74–74

```
74 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449487"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 76 · function

```
uint16 MEDIA_FROM_BIG_ENDIAN(uint16 value)
```

AST · строки 76–76

```
76 Возвращает (value)
```

<a id="sym-449488"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 77 · function

```
int16 MEDIA_FROM_BIG_ENDIAN(int16 value)
```

AST · строки 77–77

```
77 Возвращает (value)
```

<a id="sym-449489"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 78 · function

```
int32 MEDIA_FROM_BIG_ENDIAN(int32 value)
```

AST · строки 78–78

```
78 Возвращает (value)
```

<a id="sym-449490"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 79 · function

```
uint32 MEDIA_FROM_BIG_ENDIAN(uint32 value)
```

AST · строки 79–79

```
79 Возвращает (value)
```

<a id="sym-449491"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 80 · function

```
int64 MEDIA_FROM_BIG_ENDIAN(int64 value)
```

AST · строки 80–80

```
80 Возвращает (value)
```

<a id="sym-449492"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 81 · function

```
uint64 MEDIA_FROM_BIG_ENDIAN(uint64 value)
```

AST · строки 81–81

```
81 Возвращает (value)
```

<a id="sym-449493"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 83 · function

```
uint16 MEDIA_FROM_LITTLE_ENDIAN(uint16 value)
```

AST · строки 83–83

```
83 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449494"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 84 · function

```
int16 MEDIA_FROM_LITTLE_ENDIAN(int16 value)
```

AST · строки 84–84

```
84 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449495"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 85 · function

```
int32 MEDIA_FROM_LITTLE_ENDIAN(int32 value)
```

AST · строки 85–85

```
85 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449496"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 86 · function

```
uint32 MEDIA_FROM_LITTLE_ENDIAN(uint32 value)
```

AST · строки 86–86

```
86 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449497"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 87 · function

```
int64 MEDIA_FROM_LITTLE_ENDIAN(int64 value)
```

AST · строки 87–87

```
87 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449498"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 88 · function

```
uint64 MEDIA_FROM_LITTLE_ENDIAN(uint64 value)
```

AST · строки 88–88

```
88 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449499"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 93 · function

```
uint16 MEDIA_TO_BIG_ENDIAN(uint16 value)
```

AST · строки 93–93

```
93 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449500"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 94 · function

```
int16 MEDIA_TO_BIG_ENDIAN(int16 value)
```

AST · строки 94–94

```
94 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449501"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 95 · function

```
int32 MEDIA_TO_BIG_ENDIAN(int32 value)
```

AST · строки 95–95

```
95 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449502"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 96 · function

```
uint32 MEDIA_TO_BIG_ENDIAN(uint32 value)
```

AST · строки 96–96

```
96 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449503"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 97 · function

```
int64 MEDIA_TO_BIG_ENDIAN(int64 value)
```

AST · строки 97–97

```
97 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449504"></a>

## MEDIA_TO_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 98 · function

```
uint64 MEDIA_TO_BIG_ENDIAN(uint64 value)
```

AST · строки 98–98

```
98 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449505"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 100 · function

```
uint16 MEDIA_TO_LITTLE_ENDIAN(uint16 value)
```

AST · строки 100–100

```
100 Возвращает (value)
```

<a id="sym-449506"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 101 · function

```
int16 MEDIA_TO_LITTLE_ENDIAN(int16 value)
```

AST · строки 101–101

```
101 Возвращает (value)
```

<a id="sym-449507"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 102 · function

```
int32 MEDIA_TO_LITTLE_ENDIAN(int32 value)
```

AST · строки 102–102

```
102 Возвращает (value)
```

<a id="sym-449508"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 103 · function

```
uint32 MEDIA_TO_LITTLE_ENDIAN(uint32 value)
```

AST · строки 103–103

```
103 Возвращает (value)
```

<a id="sym-449509"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 104 · function

```
int64 MEDIA_TO_LITTLE_ENDIAN(int64 value)
```

AST · строки 104–104

```
104 Возвращает (value)
```

<a id="sym-449510"></a>

## MEDIA_TO_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 105 · function

```
uint64 MEDIA_TO_LITTLE_ENDIAN(uint64 value)
```

AST · строки 105–105

```
105 Возвращает (value)
```

<a id="sym-449511"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 107 · function

```
uint16 MEDIA_FROM_BIG_ENDIAN(uint16 value)
```

AST · строки 107–107

```
107 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449512"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 108 · function

```
int16 MEDIA_FROM_BIG_ENDIAN(int16 value)
```

AST · строки 108–108

```
108 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449513"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 109 · function

```
int32 MEDIA_FROM_BIG_ENDIAN(int32 value)
```

AST · строки 109–109

```
109 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449514"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 110 · function

```
uint32 MEDIA_FROM_BIG_ENDIAN(uint32 value)
```

AST · строки 110–110

```
110 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449515"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 111 · function

```
int64 MEDIA_FROM_BIG_ENDIAN(int64 value)
```

AST · строки 111–111

```
111 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449516"></a>

## MEDIA_FROM_BIG_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 112 · function

```
uint64 MEDIA_FROM_BIG_ENDIAN(uint64 value)
```

AST · строки 112–112

```
112 Возвращает (MEDIA_ENDIAN_SWAP(value))
```

<a id="sym-449517"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 114 · function

```
uint16 MEDIA_FROM_LITTLE_ENDIAN(uint16 value)
```

AST · строки 114–114

```
114 Возвращает (value)
```

<a id="sym-449518"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 115 · function

```
int16 MEDIA_FROM_LITTLE_ENDIAN(int16 value)
```

AST · строки 115–115

```
115 Возвращает (value)
```

<a id="sym-449519"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 116 · function

```
int32 MEDIA_FROM_LITTLE_ENDIAN(int32 value)
```

AST · строки 116–116

```
116 Возвращает (value)
```

<a id="sym-449520"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 117 · function

```
uint32 MEDIA_FROM_LITTLE_ENDIAN(uint32 value)
```

AST · строки 117–117

```
117 Возвращает (value)
```

<a id="sym-449521"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 118 · function

```
int64 MEDIA_FROM_LITTLE_ENDIAN(int64 value)
```

AST · строки 118–118

```
118 Возвращает (value)
```

<a id="sym-449522"></a>

## MEDIA_FROM_LITTLE_ENDIAN

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMacros.h, строка 119 · function

```
uint64 MEDIA_FROM_LITTLE_ENDIAN(uint64 value)
```

AST · строки 119–119

```
119 Возвращает (value)
```

<a id="sym-449523"></a>

## TMediaMessageQueueNoTimeout::TMediaMessageQueueNoTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 28 · function

```
TMediaMessageQueueNoTimeout::TMediaMessageQueueNoTimeout(SIZE_T MaxMessages=0)
```

AST · строки 28–32

```
29 Инициализирует — : Messages(MaxMessages) , AvailSema(MaxMessages)
31 Пустое тело функции.
```

<a id="sym-449524"></a>

## TMediaMessageQueueNoTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 40 · function

```
T TMediaMessageQueueNoTimeout::ReceiveMessage()
```

AST · строки 40–46

```
42 Вызывает ReadySema.Obtain()
43 Объявляет — T Msg = Messages.Pop();
44 Вызывает AvailSema.Release()
45 Возвращает Msg
```

<a id="sym-449525"></a>

## TMediaMessageQueueNoTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 56 · function

```
bool TMediaMessageQueueNoTimeout::ReceiveMessage(T & Message)
```

AST · строки 56–67

```
58 Объявляет — bool bHave;
59 Записывает в bHave значение ReadySema.TryToObtain()
60 Если (bHave)
62   Записывает в Message значение Messages.Pop()
63   Вызывает AvailSema.Release()
64   Возвращает true
66 Возвращает false
```

<a id="sym-449526"></a>

## TMediaMessageQueueNoTimeout::SendMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 78 · function

```
bool TMediaMessageQueueNoTimeout::SendMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 78–88

```
80 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
81 Если (bOk)
83   Вызывает Messages.Push(Message)
84   Вызывает ReadySema.Release()
85   Возвращает true
87 Возвращает false
```

<a id="sym-449527"></a>

## TMediaMessageQueueNoTimeout::JamMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 99 · function

```
bool TMediaMessageQueueNoTimeout::JamMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 99–109

```
101 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
102 Если (bOk)
104   Вызывает Messages.PushFront(Message)
105   Вызывает ReadySema.Release()
106   Возвращает true
108 Возвращает false
```

<a id="sym-449528"></a>

## TMediaMessageQueueNoTimeout::HaveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 117 · function

```
bool TMediaMessageQueueNoTimeout::HaveMessage() const
```

AST · строки 117–120

```
119 Возвращает !Messages.IsEmpty()
```

<a id="sym-449529"></a>

## TMediaMessageQueueNoTimeout::NumWaitingMessages

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 128 · function

```
SIZE_T TMediaMessageQueueNoTimeout::NumWaitingMessages() const
```

Возвращает результат Messages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Messages.Num()
```

<a id="sym-449530"></a>

## TMediaMessageQueueNoTimeout::Resize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 143 · function

```
void TMediaMessageQueueNoTimeout::Resize(SIZE_T MaxMessages)
```

AST · строки 143–148

```
145 Вызывает ReadySema.SetCount(0)
146 Вызывает AvailSema.SetCount(MaxMessages)
147 Вызывает Messages.Resize(MaxMessages)
```

<a id="sym-449531"></a>

## TMediaMessageQueueWithTimeout::TMediaMessageQueueWithTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 175 · function

```
TMediaMessageQueueWithTimeout::TMediaMessageQueueWithTimeout(SIZE_T MaxMessages=0)
```

AST · строки 175–179

```
176 Инициализирует — : Messages(MaxMessages) , AvailSema(MaxMessages)
178 Пустое тело функции.
```

<a id="sym-449532"></a>

## TMediaMessageQueueWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 187 · function

```
T TMediaMessageQueueWithTimeout::ReceiveMessage()
```

AST · строки 187–193

```
189 Вызывает ReadySema.Obtain()
190 Объявляет — T Msg = Messages.Pop();
191 Вызывает AvailSema.Release()
192 Возвращает Msg
```

<a id="sym-449533"></a>

## TMediaMessageQueueWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 203 · function

```
bool TMediaMessageQueueWithTimeout::ReceiveMessage(T & Message)
```

AST · строки 203–214

```
205 Объявляет — bool bHave;
206 Записывает в bHave значение ReadySema.TryToObtain()
207 Если (bHave)
209   Записывает в Message значение Messages.Pop()
210   Вызывает AvailSema.Release()
211   Возвращает true
213 Возвращает false
```

<a id="sym-449534"></a>

## TMediaMessageQueueWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 225 · function

```
bool TMediaMessageQueueWithTimeout::ReceiveMessage(T & Message,int64 MaxWaitMicroseconds)
```

AST · строки 225–237

```
227 Вызывает check(MaxWaitMicroseconds >= 0)
228 Объявляет — bool bHave;
229 Записывает в bHave значение ReadySema.Obtain(MaxWaitMicroseconds)
230 Если (bHave)
232   Записывает в Message значение Messages.Pop()
233   Вызывает AvailSema.Release()
234   Возвращает true
236 Возвращает false
```

<a id="sym-449535"></a>

## TMediaMessageQueueWithTimeout::SendMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 248 · function

```
bool TMediaMessageQueueWithTimeout::SendMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 248–258

```
250 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
251 Если (bOk)
253   Вызывает Messages.Push(Message)
254   Вызывает ReadySema.Release()
255   Возвращает true
257 Возвращает false
```

<a id="sym-449536"></a>

## TMediaMessageQueueWithTimeout::JamMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 269 · function

```
bool TMediaMessageQueueWithTimeout::JamMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 269–279

```
271 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
272 Если (bOk)
274   Вызывает Messages.PushFront(Message)
275   Вызывает ReadySema.Release()
276   Возвращает true
278 Возвращает false
```

<a id="sym-449537"></a>

## TMediaMessageQueueWithTimeout::HaveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 287 · function

```
bool TMediaMessageQueueWithTimeout::HaveMessage() const
```

AST · строки 287–290

```
289 Возвращает !Messages.IsEmpty()
```

<a id="sym-449538"></a>

## TMediaMessageQueueWithTimeout::NumWaitingMessages

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 298 · function

```
SIZE_T TMediaMessageQueueWithTimeout::NumWaitingMessages() const
```

Возвращает результат Messages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает Messages.Num()
```

<a id="sym-449539"></a>

## TMediaMessageQueueWithTimeout::Resize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 313 · function

```
void TMediaMessageQueueWithTimeout::Resize(SIZE_T MaxMessages)
```

AST · строки 313–318

```
315 Вызывает ReadySema.SetCount(0)
316 Вызывает AvailSema.SetCount(MaxMessages)
317 Вызывает Messages.Resize(MaxMessages)
```

<a id="sym-449540"></a>

## TMediaMessageQueueStaticNoTimeout::TMediaMessageQueueStaticNoTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 345 · function

```
TMediaMessageQueueStaticNoTimeout::TMediaMessageQueueStaticNoTimeout()
```

AST · строки 345–348

```
346 Инициализирует — : TMediaMessageQueueNoTimeout<T>(CAPACITY)
347 Пустое тело функции.
```

<a id="sym-449541"></a>

## TMediaMessageQueueStaticWithTimeout::TMediaMessageQueueStaticWithTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 367 · function

```
TMediaMessageQueueStaticWithTimeout::TMediaMessageQueueStaticWithTimeout()
```

AST · строки 367–370

```
368 Инициализирует — : TMediaMessageQueueWithTimeout<T>(CAPACITY)
369 Пустое тело функции.
```

<a id="sym-449542"></a>

## TMediaMessageQueueDynamicNoTimeout::TMediaMessageQueueDynamicNoTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 399 · function

```
TMediaMessageQueueDynamicNoTimeout::TMediaMessageQueueDynamicNoTimeout()
```

AST · строки 399–402

```
400 Инициализирует — : AvailSema(0x7fffffff)
401 Пустое тело функции.
```

<a id="sym-449543"></a>

## TMediaMessageQueueDynamicNoTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 410 · function

```
T TMediaMessageQueueDynamicNoTimeout::ReceiveMessage()
```

AST · строки 410–416

```
412 Вызывает ReadySema.Obtain()
413 Объявляет — T Msg = Messages.Pop();
414 Вызывает AvailSema.Release()
415 Возвращает Msg
```

<a id="sym-449544"></a>

## TMediaMessageQueueDynamicNoTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 426 · function

```
bool TMediaMessageQueueDynamicNoTimeout::ReceiveMessage(T & Message)
```

AST · строки 426–437

```
428 Объявляет — bool bHave;
429 Записывает в bHave значение ReadySema.TryToObtain()
430 Если (bHave)
432   Записывает в Message значение Messages.Pop()
433   Вызывает AvailSema.Release()
434   Возвращает true
436 Возвращает false
```

<a id="sym-449545"></a>

## TMediaMessageQueueDynamicNoTimeout::SendMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 448 · function

```
bool TMediaMessageQueueDynamicNoTimeout::SendMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 448–458

```
450 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
451 Если (bOk)
453   Вызывает Messages.Push(Message)
454   Вызывает ReadySema.Release()
455   Возвращает true
457 Возвращает false
```

<a id="sym-449546"></a>

## TMediaMessageQueueDynamicNoTimeout::JamMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 469 · function

```
bool TMediaMessageQueueDynamicNoTimeout::JamMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 469–479

```
471 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
472 Если (bOk)
474   Вызывает Messages.PushFront(Message)
475   Вызывает ReadySema.Release()
476   Возвращает true
478 Возвращает false
```

<a id="sym-449547"></a>

## TMediaMessageQueueDynamicNoTimeout::HaveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 487 · function

```
bool TMediaMessageQueueDynamicNoTimeout::HaveMessage() const
```

AST · строки 487–490

```
489 Возвращает !Messages.IsEmpty()
```

<a id="sym-449548"></a>

## TMediaMessageQueueDynamicNoTimeout::NumWaitingMessages

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 498 · function

```
SIZE_T TMediaMessageQueueDynamicNoTimeout::NumWaitingMessages() const
```

Возвращает результат Messages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает Messages.Num()
```

<a id="sym-449549"></a>

## TMediaMessageQueueDynamicWithTimeout::TMediaMessageQueueDynamicWithTimeout

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 531 · function

```
TMediaMessageQueueDynamicWithTimeout::TMediaMessageQueueDynamicWithTimeout()
```

AST · строки 531–534

```
532 Инициализирует — : AvailSema(0x7fffffff)
533 Пустое тело функции.
```

<a id="sym-449550"></a>

## TMediaMessageQueueDynamicWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 542 · function

```
T TMediaMessageQueueDynamicWithTimeout::ReceiveMessage()
```

AST · строки 542–548

```
544 Вызывает ReadySema.Obtain()
545 Объявляет — T Msg = Messages.Pop();
546 Вызывает AvailSema.Release()
547 Возвращает Msg
```

<a id="sym-449551"></a>

## TMediaMessageQueueDynamicWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 558 · function

```
bool TMediaMessageQueueDynamicWithTimeout::ReceiveMessage(T & Message)
```

AST · строки 558–569

```
560 Объявляет — bool bHave;
561 Записывает в bHave значение ReadySema.TryToObtain()
562 Если (bHave)
564   Записывает в Message значение Messages.Pop()
565   Вызывает AvailSema.Release()
566   Возвращает true
568 Возвращает false
```

<a id="sym-449552"></a>

## TMediaMessageQueueDynamicWithTimeout::ReceiveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 580 · function

```
bool TMediaMessageQueueDynamicWithTimeout::ReceiveMessage(T & Message,int64 MaxWaitMicroseconds)
```

AST · строки 580–592

```
582 Вызывает check(MaxWaitMicroseconds >= 0)
583 Объявляет — bool bHave;
584 Записывает в bHave значение ReadySema.Obtain(MaxWaitMicroseconds)
585 Если (bHave)
587   Записывает в Message значение Messages.Pop()
588   Вызывает AvailSema.Release()
589   Возвращает true
591 Возвращает false
```

<a id="sym-449553"></a>

## TMediaMessageQueueDynamicWithTimeout::SendMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 603 · function

```
bool TMediaMessageQueueDynamicWithTimeout::SendMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 603–613

```
605 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
606 Если (bOk)
608   Вызывает Messages.Push(Message)
609   Вызывает ReadySema.Release()
610   Возвращает true
612 Возвращает false
```

<a id="sym-449554"></a>

## TMediaMessageQueueDynamicWithTimeout::JamMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 624 · function

```
bool TMediaMessageQueueDynamicWithTimeout::JamMessage(const T & Message,bool bWaitIfFull=true)
```

AST · строки 624–634

```
626 Объявляет — bool bOk = bWaitIfFull ? AvailSema.Obtain() : AvailSema.TryToObtain();
627 Если (bOk)
629   Вызывает Messages.PushFront(Message)
630   Вызывает ReadySema.Release()
631   Возвращает true
633 Возвращает false
```

<a id="sym-449555"></a>

## TMediaMessageQueueDynamicWithTimeout::HaveMessage

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 642 · function

```
bool TMediaMessageQueueDynamicWithTimeout::HaveMessage() const
```

AST · строки 642–645

```
644 Возвращает !Messages.IsEmpty()
```

<a id="sym-449556"></a>

## TMediaMessageQueueDynamicWithTimeout::NumWaitingMessages

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaMessageQueue.h, строка 653 · function

```
SIZE_T TMediaMessageQueueDynamicWithTimeout::NumWaitingMessages() const
```

Возвращает результат Messages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает Messages.Num()
```

<a id="sym-449557"></a>

## TMediaNoncopyable::TMediaNoncopyable

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaNoncopyable.h, строка 9 · prototype

```
TMediaNoncopyable::TMediaNoncopyable()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449558"></a>

## TMediaNoncopyable::~TMediaNoncopyable

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaNoncopyable.h, строка 10 · prototype

```
TMediaNoncopyable::~TMediaNoncopyable()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449559"></a>

## TMediaNoncopyable::TMediaNoncopyable

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaNoncopyable.h, строка 12 · prototype

```
TMediaNoncopyable::TMediaNoncopyable(const TMediaNoncopyable &)
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449560"></a>

## TMediaNoncopyable::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaNoncopyable.h, строка 13 · prototype

```
TMediaNoncopyable & TMediaNoncopyable::operator =(const TMediaNoncopyable &)
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449561"></a>

## TMediaQueueAllocator::Allocate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 19 · function

```
T * TMediaQueueAllocator::Allocate(uint32 NumElements)
```

AST · строки 19–22

```
21 Возвращает reinterpret_cast<T*>(FMemory::Malloc(NumElements * sizeof(T), __alignof(T)))
```

<a id="sym-449562"></a>

## TMediaQueueAllocator::Deallocate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 23 · function

```
void TMediaQueueAllocator::Deallocate(T * Address)
```

AST · строки 23–29

```
25 Если (Address)
27   Вызывает FMemory::Free((void*)Address)
```

<a id="sym-449563"></a>

## TMediaQueue::TMediaQueue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 55 · function

```
TMediaQueue::TMediaQueue(int32 InitialCapacity=0)
```

Передаёт управление Resize с аргументами InitialCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Resize(InitialCapacity)
```

<a id="sym-449564"></a>

## TMediaQueue::TMediaQueue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 61 · prototype

```
TMediaQueue::TMediaQueue(const MyType & rhs)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449565"></a>

## TMediaQueue::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 62 · prototype

```
MyType & TMediaQueue::operator =(const MyType & rhs)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449566"></a>

## TMediaQueue::~TMediaQueue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 64 · function

```
TMediaQueue::~TMediaQueue()
```

Передаёт управление Resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Resize(0)
```

<a id="sym-449567"></a>

## TMediaQueue::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 69 · function

```
void TMediaQueue::Clear()
```

AST · строки 69–82

```
71 Вызывает L::Lock()
72 Цикл — for(int32 i=0; i<NumIn; ++i)
74   Вызывает Elements[IdxOut].~T()
75   Если (++IdxOut == MaxNum)
77     Обновляет IdxOut операцией -= с MaxNum
80 Записывает в IdxIn значение IdxOut = NumIn = 0
81 Вызывает L::Unlock()
```

<a id="sym-449568"></a>

## TMediaQueue::Resize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 84 · function

```
void TMediaQueue::Resize(int32 newCapacity)
```

AST · строки 84–102

```
86 Вызывает L::Lock()
87 Вызывает Clear()
88 Если (newCapacity != MaxNum)
90   Вызывает M::Deallocate(Elements)
91   Если (newCapacity)
93     Записывает в Elements значение M::Allocate(newCapacity)
95   Иначе
97     Записывает в Elements значение nullptr
99   Записывает в MaxNum значение newCapacity
101 Вызывает L::Unlock()
```

<a id="sym-449569"></a>

## TMediaQueue::Swap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 104 · function

```
void TMediaQueue::Swap(MyType & rhs)
```

AST · строки 104–126

```
106 Вызывает L::Lock()
108 Объявляет — T* pElements = Elements;
109 Объявляет — int32 nCapacity = MaxNum;
110 Объявляет — int32 nNumIn = NumIn;
111 Объявляет — int32 nIdxIn = IdxIn;
112 Объявляет — int32 nIdxOut = IdxOut;
114 Записывает в Elements значение rhs.Elements
115 Записывает в MaxNum значение rhs.MaxNum
116 Записывает в NumIn значение rhs.NumIn
117 Записывает в IdxIn значение rhs.IdxIn
118 Записывает в IdxOut значение rhs.IdxOut
120 Записывает в rhs.Elements значение pElements
121 Записывает в rhs.MaxNum значение nCapacity
122 Записывает в rhs.NumIn значение nNumIn
123 Записывает в rhs.IdxIn значение nIdxIn
124 Записывает в rhs.IdxOut значение nIdxOut
125 Вызывает L::Unlock()
```

<a id="sym-449570"></a>

## TMediaQueue::Capacity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 128 · function

```
int32 TMediaQueue::Capacity() const
```

AST · строки 128–131

```
130 Возвращает MaxNum
```

<a id="sym-449571"></a>

## TMediaQueue::Num

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 133 · function

```
int32 TMediaQueue::Num() const
```

AST · строки 133–136

```
135 Возвращает NumIn
```

<a id="sym-449572"></a>

## TMediaQueue::IsEmpty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 138 · function

```
bool TMediaQueue::IsEmpty() const
```

AST · строки 138–141

```
140 Возвращает Num() == 0
```

<a id="sym-449573"></a>

## TMediaQueue::IsFull

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 143 · function

```
bool TMediaQueue::IsFull() const
```

AST · строки 143–146

```
145 Возвращает Num() == Capacity()
```

<a id="sym-449574"></a>

## TMediaQueue::Push

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 148 · function

```
void TMediaQueue::Push(const T & Element)
```

AST · строки 148–161

```
150 Вызывает L::Lock()
151 Вызывает check(!IsFull())
152 Объявляет — int32 pos = IdxIn;
153 Если (++IdxIn == MaxNum)
155   Записывает в IdxIn значение 0
157 Операция — ++NumIn
159 Операция — new ((void*)(Elements + pos)) T(Element)
160 Вызывает L::Unlock()
```

<a id="sym-449575"></a>

## TMediaQueue::PushFront

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 163 · function

```
void TMediaQueue::PushFront(const T & Element)
```

AST · строки 163–180

```
165 Вызывает L::Lock()
166 Вызывает check(!IsFull())
167 Если (IdxOut == 0)
169   Записывает в IdxOut значение MaxNum - 1
171 Иначе
173   Операция — --IdxOut
175 Объявляет — int32 pos = IdxOut;
176 Операция — ++NumIn
178 Операция — new ((void*)(Elements + pos)) T(Element)
179 Вызывает L::Unlock()
```

<a id="sym-449576"></a>

## TMediaQueue::Pop

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 182 · function

```
T TMediaQueue::Pop()
```

AST · строки 182–195

```
184 Вызывает L::Lock()
185 Вызывает check(!IsEmpty())
186 Объявляет — T r(Elements[IdxOut]);
187 Вызывает Elements[IdxOut].~T()
188 Если (++IdxOut == MaxNum)
190   Записывает в IdxOut значение 0
192 Операция — --NumIn
193 Вызывает L::Unlock()
194 Возвращает r
```

<a id="sym-449577"></a>

## TMediaQueue::Front

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 197 · function

```
T TMediaQueue::Front() const
```

AST · строки 197–204

```
199 Вызывает L::Lock()
200 Вызывает check(!IsEmpty())
201 Объявляет — T r(Elements[IdxOut]);
202 Вызывает L::Unlock()
203 Возвращает r
```

<a id="sym-449578"></a>

## TMediaQueueNoLock::TMediaQueueNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 231 · function

```
TMediaQueueNoLock::TMediaQueueNoLock()
```

AST · строки 231–231

```
231 Инициализирует — : B()
231 Пустое тело функции.
```

<a id="sym-449579"></a>

## TMediaQueueNoLock::~TMediaQueueNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 232 · prototype

```
TMediaQueueNoLock::~TMediaQueueNoLock()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449580"></a>

## TMediaQueueNoLock::PushRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 234 · function

```
T & TMediaQueueNoLock::PushRef()
```

Границы Ctags · строки 234–245

```
236 Вызывает check(!B::IsFull())
237 Объявляет — int32 pos = B::IdxIn;
238 Если (++B::IdxIn == B::Capacity())
240   Записывает в B::IdxIn значение 0
242 Операция — ++B::NumIn
243 Операция — new ((void*)(B::Elements + pos)) T()
244 Возвращает B::Elements[pos]
```

<a id="sym-449581"></a>

## TMediaQueueNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 247 · function

```
const T & TMediaQueueNoLock::FrontRef() const
```

Границы Ctags · строки 247–251

```
249 Вызывает check(!B::IsEmpty())
250 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449582"></a>

## TMediaQueueNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 253 · function

```
T & TMediaQueueNoLock::FrontRef()
```

Границы Ctags · строки 253–257

```
255 Вызывает check(!B::IsEmpty())
256 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449583"></a>

## TMediaQueueNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 259 · function

```
const T & TMediaQueueNoLock::BackRef() const
```

Границы Ctags · строки 259–263

```
261 Вызывает check(!B::IsEmpty())
262 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449584"></a>

## TMediaQueueNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 265 · function

```
T & TMediaQueueNoLock::BackRef()
```

Границы Ctags · строки 265–269

```
267 Вызывает check(!B::IsEmpty())
268 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449585"></a>

## TMediaQueueNoLock::Erase

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 271 · function

```
void TMediaQueueNoLock::Erase(int32 i)
```

AST · строки 271–296

```
273 Вызывает check(!B::IsEmpty())
274 Вызывает check(i < B::NumIn)
275 Операция — --B::NumIn
276 Объявляет — int32 i0 = (i + B::IdxOut) % B::Capacity();
277 Объявляет — int32 i1 = (i + B::IdxOut + 1) % B::Capacity();
278 Цикл — for(; i < B::NumIn; ++i)
280   Записывает в B::Elements[i0] значение B::Elements[i1]
281   Записывает в i0 значение i1++
282   Если (i1 >= B::Capacity())
284     Обновляет i1 операцией -= с B::Capacity()
287 Вызывает B::Elements[i0].~T()
288 Если (B::IdxIn == 0)
290   Записывает в B::IdxIn значение B::Capacity() - 1
292 Иначе
294   Операция — --B::IdxIn
```

<a id="sym-449586"></a>

## TMediaQueueNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 298 · function

```
const T & TMediaQueueNoLock::operator [](int32 i) const
```

Границы Ctags · строки 298–308

```
300 Вызывает check(!B::IsEmpty())
301 Вызывает check(i < B::NumIn)
302 Обновляет i операцией += с B::IdxOut
303 Если (i >= B::Capacity())
305   Обновляет i операцией -= с B::Capacity()
307 Возвращает B::Elements[i]
```

<a id="sym-449587"></a>

## TMediaQueueNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 310 · function

```
T & TMediaQueueNoLock::operator [](int32 i)
```

Границы Ctags · строки 310–320

```
312 Вызывает check(!B::IsEmpty())
313 Вызывает check(i < B::NumIn)
314 Обновляет i операцией += с B::IdxOut
315 Если (i >= B::Capacity())
317   Обновляет i операцией -= с B::Capacity()
319 Возвращает B::Elements[i]
```

<a id="sym-449588"></a>

## TMediaQueueNoLock::AppendFirstElements

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 322 · function

```
void TMediaQueueNoLock::AppendFirstElements(const MyType & FromOther,int32 MaxElements=~int32 (0))
```

AST · строки 322–340

```
326 Объявляет — int32 NumAvail = B::Capacity() - B::Num();
327 Объявляет — int32 NumToAppend = FromOther.Num();
328 Если (NumToAppend > NumAvail)
330   Записывает в NumToAppend значение NumAvail
332 Если (NumToAppend > MaxElements)
334   Записывает в NumToAppend значение MaxElements
336 Цикл — for(int32 i = 0; i < NumToAppend; ++i)
338   Вызывает B::Push(FromOther[i])
```

<a id="sym-449589"></a>

## TMediaQueueNoLock::AppendLastElements

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 342 · function

```
void TMediaQueueNoLock::AppendLastElements(const MyType & FromOther,int32 MaxElements=~int32 (0))
```

AST · строки 342–360

```
346 Объявляет — int32 NumAvail = B::Capacity() - B::Num();
347 Объявляет — int32 NumToAppend = FromOther.Num();
348 Если (NumToAppend > NumAvail)
350   Записывает в NumToAppend значение NumAvail
352 Если (NumToAppend > MaxElements)
354   Записывает в NumToAppend значение MaxElements
356 Цикл — for(int32 i = 0, j = FromOther.Num() - NumToAppend; i < NumToAppend; ++i, ++j)
358   Вызывает B::Push(FromOther[j])
```

<a id="sym-449590"></a>

## TMediaQueueFixedStatic::TMediaQueueFixedStatic

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 390 · prototype

```
TMediaQueueFixedStatic::TMediaQueueFixedStatic()
```

Явное объявление · строки 390–390

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449591"></a>

## TMediaQueueFixedStatic::TMediaQueueFixedStatic

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 393 · prototype

```
TMediaQueueFixedStatic::TMediaQueueFixedStatic(const MyType & rhs)
```

Явное объявление · строки 393–393

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449592"></a>

## TMediaQueueFixedStatic::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 394 · prototype

```
MyType & TMediaQueueFixedStatic::operator =(const MyType & rhs)
```

Явное объявление · строки 394–394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-449593"></a>

## TMediaQueueFixedStatic::~TMediaQueueFixedStatic

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 396 · function

```
TMediaQueueFixedStatic::~TMediaQueueFixedStatic()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает Clear()
```

<a id="sym-449594"></a>

## TMediaQueueFixedStatic::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 401 · function

```
void TMediaQueueFixedStatic::Clear()
```

AST · строки 401–414

```
403 Вызывает L::Lock()
404 Цикл — for(int32 i=0; i<NumIn; ++i)
406   Вызывает Elements[IdxOut].~T()
407   Если (++IdxOut == CAPACITY)
409     Обновляет IdxOut операцией -= с CAPACITY
412 Записывает в IdxIn значение IdxOut = NumIn = 0
413 Вызывает L::Unlock()
```

<a id="sym-449595"></a>

## TMediaQueueFixedStatic::Capacity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 416 · function

```
int32 TMediaQueueFixedStatic::Capacity() const
```

AST · строки 416–419

```
418 Возвращает CAPACITY
```

<a id="sym-449596"></a>

## TMediaQueueFixedStatic::Num

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 421 · function

```
int32 TMediaQueueFixedStatic::Num() const
```

AST · строки 421–424

```
423 Возвращает NumIn
```

<a id="sym-449597"></a>

## TMediaQueueFixedStatic::IsEmpty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 426 · function

```
bool TMediaQueueFixedStatic::IsEmpty() const
```

AST · строки 426–429

```
428 Возвращает Num() == 0
```

<a id="sym-449598"></a>

## TMediaQueueFixedStatic::IsFull

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 431 · function

```
bool TMediaQueueFixedStatic::IsFull() const
```

AST · строки 431–434

```
433 Возвращает Num() == Capacity()
```

<a id="sym-449599"></a>

## TMediaQueueFixedStatic::Push

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 436 · function

```
void TMediaQueueFixedStatic::Push(const T & element)
```

AST · строки 436–449

```
438 Вызывает L::Lock()
439 Вызывает check(!IsFull())
440 Объявляет — int32 pos = IdxIn;
441 Если (++IdxIn == CAPACITY)
443   Записывает в IdxIn значение 0
445 Операция — ++NumIn
447 Операция — new ((void*)(Elements + pos)) T(element)
448 Вызывает L::Unlock()
```

<a id="sym-449600"></a>

## TMediaQueueFixedStatic::PushFront

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 451 · function

```
void TMediaQueueFixedStatic::PushFront(const T & element)
```

AST · строки 451–468

```
453 Вызывает L::Lock()
454 Вызывает check(!IsFull())
455 Если (IdxOut == 0)
457   Записывает в IdxOut значение CAPACITY - 1
459 Иначе
461   Операция — --IdxOut
463 Объявляет — int32 pos = IdxOut;
464 Операция — ++NumIn
466 Операция — new ((void*)(Elements + pos)) T(element)
467 Вызывает L::Unlock()
```

<a id="sym-449601"></a>

## TMediaQueueFixedStatic::Pop

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 470 · function

```
T TMediaQueueFixedStatic::Pop()
```

AST · строки 470–483

```
472 Вызывает L::Lock()
473 Вызывает check(!IsEmpty())
474 Объявляет — T r(Elements[IdxOut]);
475 Вызывает Elements[IdxOut].~T()
476 Если (++IdxOut == CAPACITY)
478   Записывает в IdxOut значение 0
480 Операция — --NumIn
481 Вызывает L::Unlock()
482 Возвращает r
```

<a id="sym-449602"></a>

## TMediaQueueFixedStatic::Front

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 485 · function

```
T TMediaQueueFixedStatic::Front() const
```

AST · строки 485–492

```
487 Вызывает L::Lock()
488 Вызывает check(!IsEmpty())
489 Объявляет — T r(Elements[IdxOut]);
490 Вызывает L::Unlock()
491 Возвращает r
```

<a id="sym-449603"></a>

## TMediaQueueFixedStaticNoLock::TMediaQueueFixedStaticNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 515 · function

```
TMediaQueueFixedStaticNoLock::TMediaQueueFixedStaticNoLock()
```

AST · строки 515–515

```
515 Инициализирует — : B()
515 Пустое тело функции.
```

<a id="sym-449604"></a>

## TMediaQueueFixedStaticNoLock::~TMediaQueueFixedStaticNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 516 · prototype

```
TMediaQueueFixedStaticNoLock::~TMediaQueueFixedStaticNoLock()
```

Явное объявление · строки 516–516

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449605"></a>

## TMediaQueueFixedStaticNoLock::PushRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 518 · function

```
T & TMediaQueueFixedStaticNoLock::PushRef()
```

Границы Ctags · строки 518–529

```
520 Вызывает check(!B::IsFull())
521 Объявляет — int32 pos = B::IdxIn;
522 Если (++B::IdxIn == CAPACITY)
524   Записывает в B::IdxIn значение 0
526 Операция — ++B::NumIn
527 Операция — new ((void*)(B::Elements + pos)) T()
528 Возвращает B::Elements[pos]
```

<a id="sym-449606"></a>

## TMediaQueueFixedStaticNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 531 · function

```
const T & TMediaQueueFixedStaticNoLock::FrontRef() const
```

Границы Ctags · строки 531–535

```
533 Вызывает check(!B::IsEmpty())
534 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449607"></a>

## TMediaQueueFixedStaticNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 537 · function

```
T & TMediaQueueFixedStaticNoLock::FrontRef()
```

Границы Ctags · строки 537–541

```
539 Вызывает check(!B::IsEmpty())
540 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449608"></a>

## TMediaQueueFixedStaticNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 543 · function

```
const T & TMediaQueueFixedStaticNoLock::BackRef() const
```

Границы Ctags · строки 543–547

```
545 Вызывает check(!B::IsEmpty())
546 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449609"></a>

## TMediaQueueFixedStaticNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 549 · function

```
T & TMediaQueueFixedStaticNoLock::BackRef()
```

Границы Ctags · строки 549–553

```
551 Вызывает check(!B::IsEmpty())
552 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449610"></a>

## TMediaQueueFixedStaticNoLock::Erase

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 555 · function

```
void TMediaQueueFixedStaticNoLock::Erase(int32 i)
```

AST · строки 555–580

```
557 Вызывает check(!B::IsEmpty())
558 Вызывает check(i < B::NumIn)
559 Операция — --B::NumIn
560 Объявляет — int32 i0 = (i + B::IdxOut) % CAPACITY;
561 Объявляет — int32 i1 = (i + B::IdxOut + 1) % CAPACITY;
562 Цикл — for(; i < B::NumIn; ++i)
564   Записывает в B::Elements[i0] значение B::Elements[i1]
565   Записывает в i0 значение i1++
566   Если (i1 >= CAPACITY)
568     Обновляет i1 операцией -= с CAPACITY
571 Вызывает B::Elements[i0].~T()
572 Если (B::IdxIn == 0)
574   Записывает в B::IdxIn значение CAPACITY - 1
576 Иначе
578   Операция — --B::IdxIn
```

<a id="sym-449611"></a>

## TMediaQueueFixedStaticNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 582 · function

```
const T & TMediaQueueFixedStaticNoLock::operator [](int32 i) const
```

Границы Ctags · строки 582–592

```
584 Вызывает check(!B::IsEmpty())
585 Вызывает check(i < B::NumIn)
586 Обновляет i операцией += с B::IdxOut
587 Если (i >= CAPACITY)
589   Обновляет i операцией -= с CAPACITY
591 Возвращает B::Elements[i]
```

<a id="sym-449612"></a>

## TMediaQueueFixedStaticNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 594 · function

```
T & TMediaQueueFixedStaticNoLock::operator [](int32 i)
```

Границы Ctags · строки 594–604

```
596 Вызывает check(!B::IsEmpty())
597 Вызывает check(i < B::NumIn)
598 Обновляет i операцией += с B::IdxOut
599 Если (i >= CAPACITY)
601   Обновляет i операцией -= с CAPACITY
603 Возвращает B::Elements[i]
```

<a id="sym-449613"></a>

## TMediaQueueDynamic::TMediaQueueDynamic

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 624 · function

```
TMediaQueueDynamic::TMediaQueueDynamic(int32 initialCapacity=0,int32 increment=32)
```

AST · строки 624–628

```
625 Инициализирует — : IncrementBy(increment)
627 Вызывает Resize(initialCapacity)
```

<a id="sym-449614"></a>

## TMediaQueueDynamic::~TMediaQueueDynamic

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 630 · function

```
TMediaQueueDynamic::~TMediaQueueDynamic()
```

AST · строки 630–635

```
632 Вызывает L::Lock()
633 Вызывает Resize(0)
634 Вызывает L::Unlock()
```

<a id="sym-449615"></a>

## TMediaQueueDynamic::SetIncrement

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 637 · function

```
void TMediaQueueDynamic::SetIncrement(int32 newIncrement)
```

AST · строки 637–642

```
639 Вызывает L::Lock()
640 Записывает в IncrementBy значение newIncrement
641 Вызывает L::Unlock()
```

<a id="sym-449616"></a>

## TMediaQueueDynamic::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 644 · function

```
void TMediaQueueDynamic::Clear()
```

AST · строки 644–657

```
646 Вызывает L::Lock()
647 Цикл — for(int32 i=0; i<NumIn; ++i)
649   Вызывает Elements[IdxOut].~T()
650   Если (++IdxOut == MaxNum)
652     Обновляет IdxOut операцией -= с MaxNum
655 Записывает в IdxIn значение IdxOut = NumIn = 0
656 Вызывает L::Unlock()
```

<a id="sym-449617"></a>

## TMediaQueueDynamic::Resize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 659 · function

```
void TMediaQueueDynamic::Resize(int32 newCapacity)
```

AST · строки 659–690

```
661 Вызывает L::Lock()
662 Если (newCapacity == 0)
664   Вызывает Clear()
665   Вызывает M::Deallocate(Elements)
666   Записывает в Elements значение nullptr
667   Записывает в MaxNum значение 0
669 Иначе
672   Вызывает checkf(newCapacity >= Num(), TEXT("Cannot shrink the dynamic queue to %u with %u elements currently managed!"), (uint32)newCapacity, (uint32)Num())
673   Объявляет — T* pNewElements = M::Allocate(newCapacity);
674   Цикл — for(int32 i = 0, j = IdxOut; i < NumIn; ++i)
676     Операция — new ((void*)(pNewElements + i)) T(Elements[j])
677     Вызывает Elements[j].~T()
678     Если (++j == MaxNum)
680       Записывает в j значение 0
683   Вызывает M::Deallocate(Elements)
684   Записывает в Elements значение pNewElements
685   Записывает в IdxIn значение NumIn
686   Записывает в IdxOut значение 0
687   Записывает в MaxNum значение newCapacity
689 Вызывает L::Unlock()
```

<a id="sym-449618"></a>

## TMediaQueueDynamic::Increment

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 692 · function

```
int32 TMediaQueueDynamic::Increment() const
```

AST · строки 692–695

```
694 Возвращает IncrementBy
```

<a id="sym-449619"></a>

## TMediaQueueDynamic::Capacity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 697 · function

```
int32 TMediaQueueDynamic::Capacity() const
```

AST · строки 697–700

```
699 Возвращает MaxNum
```

<a id="sym-449620"></a>

## TMediaQueueDynamic::Num

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 702 · function

```
int32 TMediaQueueDynamic::Num() const
```

AST · строки 702–705

```
704 Возвращает NumIn
```

<a id="sym-449621"></a>

## TMediaQueueDynamic::IsEmpty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 707 · function

```
bool TMediaQueueDynamic::IsEmpty() const
```

AST · строки 707–710

```
709 Возвращает Num() == 0
```

<a id="sym-449622"></a>

## TMediaQueueDynamic::IsFull

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 712 · function

```
bool TMediaQueueDynamic::IsFull() const
```

AST · строки 712–715

```
714 Возвращает Num() == Capacity()
```

<a id="sym-449623"></a>

## TMediaQueueDynamic::Push

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 717 · function

```
void TMediaQueueDynamic::Push(const T & element)
```

AST · строки 717–733

```
719 Вызывает L::Lock()
720 Если (IsFull())
722   Вызывает Resize(Capacity() + Increment())
724 Объявляет — int32 pos = IdxIn;
725 Если (++IdxIn == MaxNum)
727   Записывает в IdxIn значение 0
729 Операция — ++NumIn
731 Операция — new ((void*)(Elements + pos)) T(element)
732 Вызывает L::Unlock()
```

<a id="sym-449624"></a>

## TMediaQueueDynamic::PushFront

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 735 · function

```
void TMediaQueueDynamic::PushFront(const T & element)
```

AST · строки 735–755

```
737 Вызывает L::Lock()
738 Если (IsFull())
740   Вызывает Resize(Capacity() + Increment())
742 Если (IdxOut == 0)
744   Записывает в IdxOut значение MaxNum - 1
746 Иначе
748   Операция — --IdxOut
750 Объявляет — int32 pos = IdxOut;
751 Операция — ++NumIn
753 Операция — new ((void*)(Elements + pos)) T(element)
754 Вызывает L::Unlock()
```

<a id="sym-449625"></a>

## TMediaQueueDynamic::Pop

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 757 · function

```
T TMediaQueueDynamic::Pop()
```

AST · строки 757–770

```
759 Вызывает L::Lock()
760 Вызывает check(!IsEmpty())
761 Объявляет — T r(Elements[IdxOut]);
762 Вызывает Elements[IdxOut].~T()
763 Если (++IdxOut == MaxNum)
765   Записывает в IdxOut значение 0
767 Операция — --NumIn
768 Вызывает L::Unlock()
769 Возвращает r
```

<a id="sym-449626"></a>

## TMediaQueueDynamic::Front

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 772 · function

```
T TMediaQueueDynamic::Front() const
```

AST · строки 772–779

```
774 Вызывает L::Lock()
775 Вызывает check(!IsEmpty())
776 Объявляет — T r(Elements[IdxOut]);
777 Вызывает L::Unlock()
778 Возвращает r
```

<a id="sym-449627"></a>

## TMediaQueueDynamicNoLock::TMediaQueueDynamicNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 802 · function

```
TMediaQueueDynamicNoLock::TMediaQueueDynamicNoLock()
```

AST · строки 802–802

```
802 Инициализирует — : B()
802 Пустое тело функции.
```

<a id="sym-449628"></a>

## TMediaQueueDynamicNoLock::~TMediaQueueDynamicNoLock

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 803 · prototype

```
TMediaQueueDynamicNoLock::~TMediaQueueDynamicNoLock()
```

Явное объявление · строки 803–803

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449629"></a>

## TMediaQueueDynamicNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 805 · function

```
const T & TMediaQueueDynamicNoLock::FrontRef() const
```

Границы Ctags · строки 805–809

```
807 Вызывает check(!B::IsEmpty())
808 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449630"></a>

## TMediaQueueDynamicNoLock::FrontRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 811 · function

```
T & TMediaQueueDynamicNoLock::FrontRef()
```

Границы Ctags · строки 811–815

```
813 Вызывает check(!B::IsEmpty())
814 Возвращает B::Elements[B::IdxOut]
```

<a id="sym-449631"></a>

## TMediaQueueDynamicNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 817 · function

```
const T & TMediaQueueDynamicNoLock::BackRef() const
```

Границы Ctags · строки 817–821

```
819 Вызывает check(!B::IsEmpty())
820 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449632"></a>

## TMediaQueueDynamicNoLock::BackRef

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 823 · function

```
T & TMediaQueueDynamicNoLock::BackRef()
```

Границы Ctags · строки 823–827

```
825 Вызывает check(!B::IsEmpty())
826 Возвращает B::Elements[(B::IdxIn + B::Capacity() - 1) % B::Capacity()]
```

<a id="sym-449633"></a>

## TMediaQueueDynamicNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 829 · function

```
const T & TMediaQueueDynamicNoLock::operator [](int32 i) const
```

Границы Ctags · строки 829–839

```
831 Вызывает check(!B::IsEmpty())
832 Вызывает check(i < B::NumIn)
833 Обновляет i операцией += с B::IdxOut
834 Если (i >= B::MaxNum)
836   Обновляет i операцией -= с B::MaxNum
838 Возвращает B::Elements[i]
```

<a id="sym-449634"></a>

## TMediaQueueDynamicNoLock::operator []

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaQueue.h, строка 841 · function

```
T & TMediaQueueDynamicNoLock::operator [](int32 i)
```

Границы Ctags · строки 841–851

```
843 Вызывает check(!B::IsEmpty())
844 Вызывает check(i < B::NumIn)
845 Обновляет i операцией += с B::IdxOut
846 Если (i >= B::MaxNum)
848   Обновляет i операцией -= с B::MaxNum
850 Возвращает B::Elements[i]
```

<a id="sym-449635"></a>

## FMediaSemaphore::FMediaSemaphore

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 16 · function

```
FMediaSemaphore::FMediaSemaphore(int32 InitialCount=0)
```

AST · строки 16–19

```
17 Инициализирует — : Event(FPlatformProcess::GetSynchEventFromPool(true)) , Count(InitialCount)
19 Пустое тело функции.
```

<a id="sym-449636"></a>

## FMediaSemaphore::~FMediaSemaphore

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 21 · function

```
FMediaSemaphore::~FMediaSemaphore()
```

AST · строки 21–29

```
23 Вызывает CriticalSection.Lock()
24 Вызывает Event->Trigger()
25 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
26 Записывает в Event значение nullptr
27 Вызывает CriticalSection.Unlock()
28 Записывает в Count значение 0
```

<a id="sym-449637"></a>

## FMediaSemaphore::Obtain

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 31 · function

```
bool FMediaSemaphore::Obtain()
```

AST · строки 31–55

```
33 Вызывает CriticalSection.Lock()
37 Цикл с условием — while(FPlatformAtomics::InterlockedDecrement(&Count) <= -1)
40   Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
43   Вызывает Event->Reset()
46   Вызывает CriticalSection.Unlock()
47   Если (!Event->Wait())
49     Возвращает false
51   Вызывает CriticalSection.Lock()
53 Вызывает CriticalSection.Unlock()
54 Возвращает true
```

<a id="sym-449638"></a>

## FMediaSemaphore::Obtain

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 57 · function

```
bool FMediaSemaphore::Obtain(int64 WaitMicroSeconds)
```

AST · строки 57–101

```
59 Вызывает CriticalSection.Lock()
61 Объявляет — FTimespan WaitTime = FTimespan::FromMicroseconds(WaitMicroSeconds);
62 Объявляет — int64 TicksStart = FDateTime::Now().GetTicks();
65 Цикл с условием — while(FPlatformAtomics::InterlockedDecrement(&Count) <= -1)
68   Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
71   Вызывает Event->Reset()
74   Вызывает CriticalSection.Unlock()
77   Если (WaitTime <= FTimespan::Zero())
79     Возвращает false
83   Если (!Event->Wait(WaitTime))
86     Возвращает false
90   Вызывает CriticalSection.Lock()
93   Объявляет — int64 TicksUntilHere = FDateTime::Now().GetTicks();
94   Объявляет — FTimespan DeltaWaiting(TicksUntilHere - TicksStart);
96   Обновляет WaitTime операцией -= с DeltaWaiting
97   Записывает в TicksStart значение TicksUntilHere
99 Вызывает CriticalSection.Unlock()
100 Возвращает true
```

<a id="sym-449639"></a>

## FMediaSemaphore::TryToObtain

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 103 · function

```
bool FMediaSemaphore::TryToObtain()
```

AST · строки 103–114

```
105 Объявляет — FScopeLock Lock(&CriticalSection);
107 Если (FPlatformAtomics::InterlockedDecrement(&Count) <= -1)
110   Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
111   Возвращает false
113 Возвращает true
```

<a id="sym-449640"></a>

## FMediaSemaphore::Release

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 116 · function

```
void FMediaSemaphore::Release()
```

AST · строки 116–121

```
118 Объявляет — FScopeLock Lock(&CriticalSection);
119 Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
120 Вызывает Event->Trigger()
```

<a id="sym-449641"></a>

## FMediaSemaphore::CurrentCount

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 123 · function

```
int32 FMediaSemaphore::CurrentCount() const
```

AST · строки 123–127

```
125 Объявляет — FScopeLock Lock(&CriticalSection);
126 Возвращает Count
```

<a id="sym-449642"></a>

## FMediaSemaphore::SetCount

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaSemaphore.h, строка 129 · function

```
void FMediaSemaphore::SetCount(int32 NewCurrentCount)
```

AST · строки 129–133

```
131 Объявляет — FScopeLock Lock(&CriticalSection);
132 Записывает в Count значение NewCurrentCount
```

<a id="sym-449643"></a>

## FMediaRunnable::DECLARE_DELEGATE

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 27 · prototype

```
FMediaRunnable::DECLARE_DELEGATE(FStartDelegate)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FStartDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-449644"></a>

## FMediaRunnable::Startup

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 40 · prototype

```
UE_API void FMediaRunnable::Startup()
```

[Разбор связанной реализации](symbols-0450.md#sym-449211)

<a id="sym-449645"></a>

## FMediaRunnable::Shutdown

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 41 · prototype

```
UE_API void FMediaRunnable::Shutdown()
```

[Разбор связанной реализации](symbols-0450.md#sym-449212)

<a id="sym-449646"></a>

## FMediaRunnable::EnqueueAsyncTask

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 42 · prototype

```
UE_API void FMediaRunnable::EnqueueAsyncTask(TFunction<void ()> && InFunctionToExecuteOnAsyncThread)
```

[Разбор связанной реализации](symbols-0450.md#sym-449214)

<a id="sym-449647"></a>

## FMediaRunnable::Create

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 44 · prototype

```
UE_API FMediaRunnable * FMediaRunnable::Create(int32 CoreAffinityMask,EThreadPriority Priority,uint32 StackSize,const FString & InThreadName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449215)

<a id="sym-449648"></a>

## FMediaRunnable::Destroy

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 45 · prototype

```
UE_API void FMediaRunnable::Destroy(FMediaRunnable * Thread)
```

[Разбор связанной реализации](symbols-0450.md#sym-449216)

<a id="sym-449649"></a>

## FMediaRunnable::Start

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 47 · prototype

```
UE_API void FMediaRunnable::Start(FStartDelegate Entry,bool bWaitRunning=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-449650"></a>

## FMediaRunnable::SetDoneSignal

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 49 · prototype

```
UE_API void FMediaRunnable::SetDoneSignal(FMediaEvent * DoneSignal)
```

[Разбор связанной реализации](symbols-0450.md#sym-449218)

<a id="sym-449651"></a>

## FMediaRunnable::SetName

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 51 · prototype

```
UE_API void FMediaRunnable::SetName(const FString & InThreadName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449225)

<a id="sym-449652"></a>

## FMediaRunnable::ChangePriority

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 53 · prototype

```
UE_API EThreadPriority FMediaRunnable::ChangePriority(EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-0450.md#sym-449224)

<a id="sym-449653"></a>

## FMediaRunnable::PriorityGet

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 55 · function

```
EThreadPriority FMediaRunnable::PriorityGet() const
```

AST · строки 55–58

```
57 Возвращает ThreadPriority
```

<a id="sym-449654"></a>

## FMediaRunnable::StackSizeGet

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 60 · function

```
uint32 FMediaRunnable::StackSizeGet() const
```

AST · строки 60–63

```
62 Возвращает StackSize
```

<a id="sym-449655"></a>

## FMediaRunnable::StackSizeGetDefault

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 65 · function

```
uint32 FMediaRunnable::StackSizeGetDefault()
```

AST · строки 65–68

```
67 Возвращает 0
```

<a id="sym-449656"></a>

## FMediaRunnable::SleepSeconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 70 · function

```
void FMediaRunnable::SleepSeconds(uint32 Seconds)
```

AST · строки 70–73

```
72 Вызывает FPlatformProcess::Sleep((float)Seconds)
```

<a id="sym-449657"></a>

## FMediaRunnable::SleepMilliseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 75 · function

```
void FMediaRunnable::SleepMilliseconds(uint32 Milliseconds)
```

Передаёт управление FPlatformProcess::Sleep с аргументами Milliseconds / 1000.0f. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает FPlatformProcess::Sleep(Milliseconds / 1000.0f)
```

<a id="sym-449658"></a>

## FMediaRunnable::SleepMicroseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 80 · function

```
void FMediaRunnable::SleepMicroseconds(uint32 Microseconds)
```

Передаёт управление FPlatformProcess::Sleep с аргументами Microseconds / 1000000.0f. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает FPlatformProcess::Sleep(Microseconds / 1000000.0f)
```

<a id="sym-449659"></a>

## FMediaRunnable::FMediaRunnable

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 97 · prototype

```
UE_API FMediaRunnable::FMediaRunnable()
```

[Разбор связанной реализации](symbols-0450.md#sym-449222)

<a id="sym-449660"></a>

## FMediaRunnable::~FMediaRunnable

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 98 · prototype

```
UE_API FMediaRunnable::~FMediaRunnable()
```

[Разбор связанной реализации](symbols-0450.md#sym-449223)

<a id="sym-449661"></a>

## FMediaRunnable::StartInternal

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 100 · prototype

```
UE_API void FMediaRunnable::StartInternal()
```

[Разбор связанной реализации](symbols-0450.md#sym-449219)

<a id="sym-449662"></a>

## FMediaRunnable::Run

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 101 · prototype

```
UE_API uint32 FMediaRunnable::Run()
```

[Разбор связанной реализации](symbols-0450.md#sym-449220)

<a id="sym-449663"></a>

## FMediaRunnable::Exit

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 102 · prototype

```
UE_API void FMediaRunnable::Exit()
```

[Разбор связанной реализации](symbols-0450.md#sym-449221)

<a id="sym-449664"></a>

## FMediaThread::~FMediaThread

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 127 · prototype

```
UE_API FMediaThread::~FMediaThread()
```

[Разбор связанной реализации](symbols-0450.md#sym-449227)

<a id="sym-449665"></a>

## FMediaThread::FMediaThread

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 130 · prototype

```
UE_API FMediaThread::FMediaThread(const char * AnsiName=nullptr)
```

[Разбор связанной реализации](symbols-0450.md#sym-449226)

Комментарий исходника

```
Default constructor. Uses system defaults if no values given.
```

<a id="sym-449666"></a>

## FMediaThread::ThreadSetPriority

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 133 · prototype

```
UE_API void FMediaThread::ThreadSetPriority(EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-0450.md#sym-449228)

Комментарий исходника

```
Set a thread priority other than the one given to the constructor before starting the thread.
```

<a id="sym-449667"></a>

## FMediaThread::ThreadSetCoreAffinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 136 · prototype

```
UE_API void FMediaThread::ThreadSetCoreAffinity(int32 CoreAffinity)
```

[Разбор связанной реализации](symbols-0450.md#sym-449229)

Комментарий исходника

```
Set a core affinity before starting the thread. Defaults to -1 for no affinity (run on any core).
```

<a id="sym-449668"></a>

## FMediaThread::ThreadSetStackSize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 139 · prototype

```
UE_API void FMediaThread::ThreadSetStackSize(uint32 StackSize)
```

[Разбор связанной реализации](symbols-0450.md#sym-449230)

Комментарий исходника

```
Set a thread stack size other than the one given to the constructor before starting the thread.
```

<a id="sym-449669"></a>

## FMediaThread::ThreadSetName

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 142 · prototype

```
UE_API void FMediaThread::ThreadSetName(const char * InAnsiThreadName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449231)

Комментарий исходника

```
Set a thread name other than the one given to the constructor before starting the thread.
```

<a id="sym-449670"></a>

## FMediaThread::ThreadRename

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 145 · prototype

```
UE_API void FMediaThread::ThreadRename(const char * InAnsiThreadName)
```

[Разбор связанной реализации](symbols-0450.md#sym-449232)

Комментарий исходника

```
Sets a new thread name once the thread is running.
```

<a id="sym-449671"></a>

## FMediaThread::ThreadWaitDoneOnDelete

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 148 · prototype

```
UE_API void FMediaThread::ThreadWaitDoneOnDelete(bool bWait)
```

[Разбор связанной реализации](symbols-0450.md#sym-449233)

Комментарий исходника

```
Sets whether or not the destructor needs to wait for the thread to have finished. Defaults to false. Useful when using this as a member variable.
```

<a id="sym-449672"></a>

## FMediaThread::ThreadWaitDone

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 151 · prototype

```
UE_API void FMediaThread::ThreadWaitDone()
```

Комментарий исходника

```
Waits for the thread to have finished.
```

<a id="sym-449673"></a>

## FMediaThread::ThreadStart

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 154 · prototype

```
UE_API void FMediaThread::ThreadStart(FMediaRunnable::FStartDelegate EntryFunction)
```

[Разбор связанной реализации](symbols-0450.md#sym-449235)

Комментарий исходника

```
Starts the thread at the given function void(*)(void)
```

<a id="sym-449674"></a>

## FMediaThread::ThreadReset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaThreads.h, строка 157 · prototype

```
UE_API void FMediaThread::ThreadReset()
```

[Разбор связанной реализации](symbols-0450.md#sym-449236)

Комментарий исходника

```
Resets the thread to be started again. Must have waited for thread termination using ThreadWaitDone() first!
```

<a id="sym-449675"></a>

## Electra::MakeSharedTS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Core/MediaTypes.h, строка 40 · function

```
TSharedRef<T,ESPMode::ThreadSafe> Electra::MakeSharedTS(ArgTypes &&...Args)
```

AST · строки 40–43

```
42 Возвращает MakeShared<T, ESPMode::ThreadSafe>(Forward<ArgTypes>(Args)...)
```

<a id="sym-449676"></a>

## IElectraBaseModule::~IElectraBaseModule

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/IElectraBaseModule.h, строка 16 · prototype

```
IElectraBaseModule::~IElectraBaseModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449677"></a>

## FDecoderTimeStamp::FDecoderTimeStamp

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaDecoderOutput.h, строка 10 · function

```
FDecoderTimeStamp::FDecoderTimeStamp()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-449678"></a>

## FDecoderTimeStamp::FDecoderTimeStamp

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaDecoderOutput.h, строка 11 · function

```
FDecoderTimeStamp::FDecoderTimeStamp(FTimespan InTime,int64 InSequenceIndex)
```

AST · строки 11–11

```
11 Инициализирует — : Time(InTime), SequenceIndex(InSequenceIndex)
11 Пустое тело функции.
```

<a id="sym-449679"></a>

## IMetaDataDecoderOutput::~IMetaDataDecoderOutput

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 13 · prototype

```
IMetaDataDecoderOutput::~IMetaDataDecoderOutput()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449680"></a>

## IMetaDataDecoderOutput::GetData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 15 · prototype

```
const void * IMetaDataDecoderOutput::GetData()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449681"></a>

## IMetaDataDecoderOutput::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 16 · prototype

```
FTimespan IMetaDataDecoderOutput::GetDuration() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449682"></a>

## IMetaDataDecoderOutput::GetSize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 17 · prototype

```
uint32 IMetaDataDecoderOutput::GetSize() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449683"></a>

## IMetaDataDecoderOutput::GetTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 18 · prototype

```
FDecoderTimeStamp IMetaDataDecoderOutput::GetTime() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449684"></a>

## IMetaDataDecoderOutput::GetOrigin

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 34 · prototype

```
EOrigin IMetaDataDecoderOutput::GetOrigin() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449685"></a>

## IMetaDataDecoderOutput::GetDispatchedMode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 37 · prototype

```
EDispatchedMode IMetaDataDecoderOutput::GetDispatchedMode() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449686"></a>

## IMetaDataDecoderOutput::GetSchemeIdUri

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 40 · prototype

```
const FString & IMetaDataDecoderOutput::GetSchemeIdUri() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449687"></a>

## IMetaDataDecoderOutput::GetValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 43 · prototype

```
const FString & IMetaDataDecoderOutput::GetValue() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449688"></a>

## IMetaDataDecoderOutput::GetID

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 46 · prototype

```
const FString & IMetaDataDecoderOutput::GetID() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449689"></a>

## IMetaDataDecoderOutput::GetTrackBaseTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 50 · prototype

```
TOptional<FDecoderTimeStamp> IMetaDataDecoderOutput::GetTrackBaseTime() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449690"></a>

## IMetaDataDecoderOutput::SetTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaMetaDataDecoderOutput.h, строка 52 · prototype

```
void IMetaDataDecoderOutput::SetTime(FDecoderTimeStamp & InTime)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449691"></a>

## ISubtitleDecoderOutput::~ISubtitleDecoderOutput

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 13 · prototype

```
ISubtitleDecoderOutput::~ISubtitleDecoderOutput()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449692"></a>

## ISubtitleDecoderOutput::GetData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 15 · prototype

```
const TArray<uint8> & ISubtitleDecoderOutput::GetData()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449693"></a>

## ISubtitleDecoderOutput::GetTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 16 · prototype

```
FDecoderTimeStamp ISubtitleDecoderOutput::GetTime() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449694"></a>

## ISubtitleDecoderOutput::GetDuration

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 17 · prototype

```
FTimespan ISubtitleDecoderOutput::GetDuration() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449695"></a>

## ISubtitleDecoderOutput::GetFormat

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 19 · prototype

```
const FString & ISubtitleDecoderOutput::GetFormat() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449696"></a>

## ISubtitleDecoderOutput::GetID

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 20 · prototype

```
const FString & ISubtitleDecoderOutput::GetID() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449697"></a>

## ISubtitleDecoderOutput::SetTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaSubtitleDecoderOutput.h, строка 22 · prototype

```
void ISubtitleDecoderOutput::SetTime(FDecoderTimeStamp & InTime)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449698"></a>

## Electra::FMediaURL::Empty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaURLType.h, строка 39 · function

```
void Electra::FMediaURL::Empty()
```

AST · строки 39–45

```
41 Вызывает URL.Empty()
42 Вызывает CDN.Empty()
43 Записывает в DVBweight значение 1
44 Записывает в DVBpriority значение 1
```

<a id="sym-449699"></a>

## IVideoDecoderTimecode::~IVideoDecoderTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 37 · prototype

```
IVideoDecoderTimecode::~IVideoDecoderTimecode()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449700"></a>

## IVideoDecoderTimecode::GetMPEGDefinition

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 38 · prototype

```
FMPEGDefinition const * IVideoDecoderTimecode::GetMPEGDefinition() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449701"></a>

## IVideoDecoderColorimetry::~IVideoDecoderColorimetry

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 55 · prototype

```
IVideoDecoderColorimetry::~IVideoDecoderColorimetry()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449702"></a>

## IVideoDecoderColorimetry::GetMPEGDefinition

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 56 · prototype

```
FMPEGDefinition const * IVideoDecoderColorimetry::GetMPEGDefinition() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449703"></a>

## IVideoDecoderHDRInformation::~IVideoDecoderHDRInformation

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 91 · prototype

```
IVideoDecoderHDRInformation::~IVideoDecoderHDRInformation()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449704"></a>

## IVideoDecoderHDRInformation::GetHDRType

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 94 · prototype

```
EType IVideoDecoderHDRInformation::GetHDRType() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449705"></a>

## IVideoDecoderHDRInformation::GetMasteringDisplayColourVolume

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 97 · prototype

```
const FVideoDecoderHDRMetadata_mastering_display_colour_volume * IVideoDecoderHDRInformation::GetMasteringDisplayColourVolume() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449706"></a>

## IVideoDecoderHDRInformation::GetContentLightLevelInfo

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/MediaVideoDecoderOutput.h, строка 100 · prototype

```
const FVideoDecoderHDRMetadata_content_light_level_info * IVideoDecoderHDRInformation::GetContentLightLevelInfo() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449707"></a>

## Electra::FVariantValue::FSharedPtrHolderBase::~FSharedPtrHolderBase

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 26 · prototype

```
Electra::FVariantValue::FSharedPtrHolderBase::~FSharedPtrHolderBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449708"></a>

## Electra::FVariantValue::FSharedPtrHolderBase::SetValueOn

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 27 · prototype

```
void Electra::FVariantValue::FSharedPtrHolderBase::SetValueOn(FSharedPtrHolderBase * Dst) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449709"></a>

## Electra::FVariantValue::TSharedPtrHolder::TSharedPtrHolder

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 35 · function

```
Electra::FVariantValue::TSharedPtrHolder::TSharedPtrHolder(const SharedPtrType & InPointer)
```

AST · строки 35–37

```
36 Инициализирует — : Pointer(InPointer)
37 Пустое тело функции.
```

<a id="sym-449710"></a>

## Electra::FVariantValue::TSharedPtrHolder::SetValueOn

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 41 · function

```
void Electra::FVariantValue::TSharedPtrHolder::SetValueOn(FSharedPtrHolderBase * Dst) const
```

AST · строки 41–44

```
43 Операция — new(Dst) TSharedPtrHolder<T>(reinterpret_cast<const SharedPtrType&>(Pointer))
```

<a id="sym-449711"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 48 · prototype

```
UE_API Electra::FVariantValue::FVariantValue()
```

[Разбор связанной реализации](symbols-0450.md#sym-449242)

<a id="sym-449712"></a>

## Electra::FVariantValue::~FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 49 · prototype

```
UE_API Electra::FVariantValue::~FVariantValue()
```

[Разбор связанной реализации](symbols-0450.md#sym-449243)

<a id="sym-449713"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 50 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FVariantValue & rhs)
```

[Разбор связанной реализации](symbols-0450.md#sym-449244)

<a id="sym-449714"></a>

## Electra::FVariantValue::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 51 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::operator =(const FVariantValue & rhs)
```

[Разбор связанной реализации](symbols-0450.md#sym-449245)

<a id="sym-449715"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 53 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FString & StringValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449246)

<a id="sym-449716"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 54 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(double DoubleValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449247)

<a id="sym-449717"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 55 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(int64 Int64Value)
```

[Разбор связанной реализации](symbols-0450.md#sym-449248)

<a id="sym-449718"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 56 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(bool BoolValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449249)

<a id="sym-449719"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 57 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FTimeValue & TimeValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449250)

<a id="sym-449720"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 58 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FTimespan & TimespanValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449251)

<a id="sym-449721"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 59 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FTimecode & TimecodeValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449252)

<a id="sym-449722"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 60 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const FFrameRate & FramerateValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449253)

<a id="sym-449723"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 61 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(void * PointerValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449254)

<a id="sym-449724"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 62 · function

```
Electra::FVariantValue::FVariantValue(const TSharedPtr<T,ESPMode::ThreadSafe> & PointerValue)
```

AST · строки 62–66

```
63 Инициализирует — : DataType(EDataType::TypeUninitialized)
65 Вызывает Set(PointerValue)
```

<a id="sym-449725"></a>

## Electra::FVariantValue::FVariantValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 67 · prototype

```
UE_API Electra::FVariantValue::FVariantValue(const TArray<uint8> & ArrayValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449255)

<a id="sym-449726"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 69 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const FString & StringValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449259)

<a id="sym-449727"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 70 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(double DoubleValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449260)

<a id="sym-449728"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 71 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(int64 Int64Value)
```

[Разбор связанной реализации](symbols-0450.md#sym-449261)

<a id="sym-449729"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 72 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(bool BoolValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449262)

<a id="sym-449730"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 73 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const FTimeValue & TimeValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449263)

<a id="sym-449731"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 74 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const FTimespan & TimespanValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449264)

<a id="sym-449732"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 75 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const FTimecode & TimecodeValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449265)

<a id="sym-449733"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 76 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const FFrameRate & FramerateValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449266)

<a id="sym-449734"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 77 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(void * PointerValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449267)

<a id="sym-449735"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 78 · function

```
FVariantValue & Electra::FVariantValue::Set(const TSharedPtr<T,ESPMode::ThreadSafe> & PointerValue)
```

Границы Ctags · строки 78–84

```
80 Вызывает Clear()
81 Операция — new(&DataBuffer) TSharedPtrHolder<T>(PointerValue)
82 Записывает в DataType значение EDataType::TypeSharedPointer
83 Возвращает *this
```

<a id="sym-449736"></a>

## Electra::FVariantValue::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 85 · prototype

```
UE_API FVariantValue & Electra::FVariantValue::Set(const TArray<uint8> & ArrayValue)
```

[Разбор связанной реализации](symbols-0450.md#sym-449268)

<a id="sym-449737"></a>

## Electra::FVariantValue::GetFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 88 · prototype

```
UE_API const FString & Electra::FVariantValue::GetFString() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449269)

Комментарий исходника

```
Returns variant value. Type *must* match. Otherwise an empty/zero value is returned.
```

<a id="sym-449738"></a>

## Electra::FVariantValue::GetDouble

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 89 · prototype

```
UE_API const double & Electra::FVariantValue::GetDouble() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449270)

<a id="sym-449739"></a>

## Electra::FVariantValue::GetInt64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 90 · prototype

```
UE_API const int64 & Electra::FVariantValue::GetInt64() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449271)

<a id="sym-449740"></a>

## Electra::FVariantValue::GetBool

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 91 · prototype

```
UE_API const bool & Electra::FVariantValue::GetBool() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449272)

<a id="sym-449741"></a>

## Electra::FVariantValue::GetTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 92 · prototype

```
UE_API const FTimeValue & Electra::FVariantValue::GetTimeValue() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449273)

<a id="sym-449742"></a>

## Electra::FVariantValue::GetTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 93 · prototype

```
UE_API const FTimespan & Electra::FVariantValue::GetTimespan() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449274)

<a id="sym-449743"></a>

## Electra::FVariantValue::GetTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 94 · prototype

```
UE_API const FTimecode & Electra::FVariantValue::GetTimecode() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449275)

<a id="sym-449744"></a>

## Electra::FVariantValue::GetFramerate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 95 · prototype

```
UE_API const FFrameRate & Electra::FVariantValue::GetFramerate() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449276)

<a id="sym-449745"></a>

## Electra::FVariantValue::GetPointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 96 · prototype

```
UE_API void * const & Electra::FVariantValue::GetPointer() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449277)

<a id="sym-449746"></a>

## Electra::FVariantValue::GetSharedPointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 97 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> Electra::FVariantValue::GetSharedPointer() const
```

AST · строки 97–108

```
99 Если (ensure(DataType == EDataType::TypeSharedPointer))
101   Объявляет — const TSharedPtrHolder<T>* Pointer = reinterpret_cast<const TSharedPtrHolder<T>*>(&DataBuffer);
102   Возвращает Pointer->Pointer
104 Иначе
106   Возвращает TSharedPtr<T, ESPMode::ThreadSafe>()
```

<a id="sym-449747"></a>

## Electra::FVariantValue::GetArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 109 · prototype

```
UE_API const TArray<uint8> & Electra::FVariantValue::GetArray() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449278)

<a id="sym-449748"></a>

## Electra::FVariantValue::SafeGetFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 112 · prototype

```
UE_API const FString & Electra::FVariantValue::SafeGetFString(const FString & Default=FString ()) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449279)

Комментарий исходника

```
Returns variant value. If type does not match the specified default will be returned.
```

<a id="sym-449749"></a>

## Electra::FVariantValue::SafeGetDouble

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 113 · prototype

```
UE_API double Electra::FVariantValue::SafeGetDouble(double Default=0.0) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449280)

<a id="sym-449750"></a>

## Electra::FVariantValue::SafeGetInt64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 114 · prototype

```
UE_API int64 Electra::FVariantValue::SafeGetInt64(int64 Default=0) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449281)

<a id="sym-449751"></a>

## Electra::FVariantValue::SafeGetBool

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 115 · prototype

```
UE_API bool Electra::FVariantValue::SafeGetBool(bool Default=false) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449282)

<a id="sym-449752"></a>

## Electra::FVariantValue::SafeGetTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 116 · prototype

```
UE_API FTimeValue Electra::FVariantValue::SafeGetTimeValue(const FTimeValue & Default=FTimeValue ()) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449283)

<a id="sym-449753"></a>

## Electra::FVariantValue::SafeGetTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 117 · prototype

```
UE_API FTimespan Electra::FVariantValue::SafeGetTimespan(const FTimespan & Default=FTimespan ()) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449284)

<a id="sym-449754"></a>

## Electra::FVariantValue::SafeGetTimecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 118 · prototype

```
UE_API FTimecode Electra::FVariantValue::SafeGetTimecode(const FTimecode & Default=FTimecode ()) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449285)

<a id="sym-449755"></a>

## Electra::FVariantValue::SafeGetFramerate

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 119 · prototype

```
UE_API FFrameRate Electra::FVariantValue::SafeGetFramerate(const FFrameRate & Default=FFrameRate ()) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449286)

<a id="sym-449756"></a>

## Electra::FVariantValue::SafeGetPointer

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 120 · prototype

```
UE_API void * Electra::FVariantValue::SafeGetPointer(void * Default=nullptr) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449287)

<a id="sym-449757"></a>

## Electra::FVariantValue::SafeGetArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 121 · prototype

```
UE_API const TArray<uint8> & Electra::FVariantValue::SafeGetArray() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449288)

<a id="sym-449758"></a>

## Electra::FVariantValue::GetDataType

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 138 · function

```
EDataType Electra::FVariantValue::GetDataType() const
```

AST · строки 138–141

```
140 Возвращает DataType
```

<a id="sym-449759"></a>

## Electra::FVariantValue::IsValid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 143 · function

```
bool Electra::FVariantValue::IsValid() const
```

Результат определяет оператор != для левого операнда DataType и правого операнда EDataType::TypeUninitialized.

AST · строки 143–146

```
145 Возвращает DataType != EDataType::TypeUninitialized
```

<a id="sym-449760"></a>

## Electra::FVariantValue::IsType

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 148 · function

```
bool Electra::FVariantValue::IsType(EDataType type) const
```

Результат определяет оператор == для левого операнда DataType и правого операнда type.

AST · строки 148–151

```
150 Возвращает DataType == type
```

<a id="sym-449761"></a>

## Electra::FVariantValue::ToFVariant

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 153 · prototype

```
UE_API FVariant Electra::FVariantValue::ToFVariant() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449257)

<a id="sym-449762"></a>

## Electra::FVariantValue::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 172 · prototype

```
UE_API void Electra::FVariantValue::Clear()
```

[Разбор связанной реализации](symbols-0450.md#sym-449258)

<a id="sym-449763"></a>

## Electra::FVariantValue::CopyInternal

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 173 · prototype

```
UE_API void Electra::FVariantValue::CopyInternal(const FVariantValue & FromOther)
```

[Разбор связанной реализации](symbols-0450.md#sym-449256)

<a id="sym-449764"></a>

## Electra::FParamDict::FParamDict

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 184 · function

```
Electra::FParamDict::FParamDict()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-449765"></a>

## Electra::FParamDict::FParamDict

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 185 · prototype

```
UE_API Electra::FParamDict::FParamDict(const FParamDict & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449289)

<a id="sym-449766"></a>

## Electra::FParamDict::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 186 · prototype

```
UE_API FParamDict & Electra::FParamDict::operator =(const FParamDict & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449290)

<a id="sym-449767"></a>

## Electra::FParamDict::~FParamDict

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 187 · prototype

```
Electra::FParamDict::~FParamDict()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449768"></a>

## Electra::FParamDict::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 188 · prototype

```
UE_API void Electra::FParamDict::Clear()
```

[Разбор связанной реализации](symbols-0450.md#sym-449292)

<a id="sym-449769"></a>

## Electra::FParamDict::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 189 · prototype

```
UE_API void Electra::FParamDict::Set(const FName & Key,const FVariantValue & Value)
```

[Разбор связанной реализации](symbols-0450.md#sym-449296)

<a id="sym-449770"></a>

## Electra::FParamDict::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 190 · prototype

```
UE_API void Electra::FParamDict::Set(const FName & Key,FVariantValue && Value)
```

[Разбор связанной реализации](symbols-0450.md#sym-449297)

<a id="sym-449771"></a>

## Electra::FParamDict::GetKeys

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 191 · prototype

```
UE_API void Electra::FParamDict::GetKeys(TArray<FName> & OutKeys) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449298)

<a id="sym-449772"></a>

## Electra::FParamDict::HaveKey

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 192 · prototype

```
UE_API bool Electra::FParamDict::HaveKey(const FName & Key) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449293)

<a id="sym-449773"></a>

## Electra::FParamDict::GetValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 193 · prototype

```
UE_API FVariantValue Electra::FParamDict::GetValue(const FName & Key) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449294)

<a id="sym-449774"></a>

## Electra::FParamDict::Remove

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 194 · prototype

```
UE_API void Electra::FParamDict::Remove(const FName & Key)
```

[Разбор связанной реализации](symbols-0450.md#sym-449295)

<a id="sym-449775"></a>

## Electra::FParamDict::SetValueFrom

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 195 · prototype

```
UE_API bool Electra::FParamDict::SetValueFrom(FName InKey,const FParamDict & InOther)
```

[Разбор связанной реализации](symbols-0450.md#sym-449299)

<a id="sym-449776"></a>

## Electra::FParamDict::ConvertTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 197 · prototype

```
UE_API void Electra::FParamDict::ConvertTo(TMap<FString,FVariant> & OutVariantMap,const FString & InAddPrefixToKey) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449301)

<a id="sym-449777"></a>

## Electra::FParamDict::ConvertKeysStartingWithTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 198 · prototype

```
UE_API void Electra::FParamDict::ConvertKeysStartingWithTo(TMap<FString,FVariant> & OutVariantMap,const FString & InKeyStartsWith,const FString & InAddPrefixToKey) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449300)

<a id="sym-449778"></a>

## Electra::FParamDict::InternalCopy

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 200 · prototype

```
UE_API void Electra::FParamDict::InternalCopy(const FParamDict & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449291)

<a id="sym-449779"></a>

## Electra::FParamDictTS::FParamDictTS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 207 · function

```
Electra::FParamDictTS::FParamDictTS()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-449780"></a>

## Electra::FParamDictTS::FParamDictTS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 208 · function

```
Electra::FParamDictTS::FParamDictTS(const FParamDictTS & Other)
```

Выполняет присваивание Dictionary из Other.Dictionary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в Dictionary значение Other.Dictionary
```

<a id="sym-449781"></a>

## Electra::FParamDictTS::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 212 · function

```
FParamDictTS & Electra::FParamDictTS::operator =(const FParamDictTS & Other)
```

Границы Ctags · строки 212–220

```
214 Если (&Other != this)
216   Объявляет — FScopeLock lock(&Lock);
217   Записывает в Dictionary значение Other.Dictionary
219 Возвращает *this
```

<a id="sym-449782"></a>

## Electra::FParamDictTS::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 221 · function

```
FParamDictTS & Electra::FParamDictTS::operator =(const FParamDict & Other)
```

Границы Ctags · строки 221–226

```
223 Объявляет — FScopeLock lock(&Lock);
224 Записывает в Dictionary значение Other
225 Возвращает *this
```

<a id="sym-449783"></a>

## Electra::FParamDictTS::~FParamDictTS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 228 · prototype

```
Electra::FParamDictTS::~FParamDictTS()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449784"></a>

## Electra::FParamDictTS::GetDictionary

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 230 · function

```
FParamDict Electra::FParamDictTS::GetDictionary() const
```

AST · строки 230–234

```
232 Объявляет — FScopeLock lock(&Lock);
233 Возвращает Dictionary
```

<a id="sym-449785"></a>

## Electra::FParamDictTS::Clear

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 236 · function

```
void Electra::FParamDictTS::Clear()
```

AST · строки 236–240

```
238 Объявляет — FScopeLock lock(&Lock);
239 Вызывает Dictionary.Clear()
```

<a id="sym-449786"></a>

## Electra::FParamDictTS::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 241 · function

```
void Electra::FParamDictTS::Set(const FName & Key,const FVariantValue & Value)
```

AST · строки 241–245

```
243 Объявляет — FScopeLock lock(&Lock);
244 Вызывает Dictionary.Set(Key, Value)
```

<a id="sym-449787"></a>

## Electra::FParamDictTS::Set

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 246 · function

```
void Electra::FParamDictTS::Set(const FName & Key,FVariantValue && Value)
```

AST · строки 246–250

```
248 Объявляет — FScopeLock lock(&Lock);
249 Вызывает Dictionary.Set(Key, MoveTemp(Value))
```

<a id="sym-449788"></a>

## Electra::FParamDictTS::GetKeys

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 251 · function

```
void Electra::FParamDictTS::GetKeys(TArray<FName> & OutKeys) const
```

AST · строки 251–255

```
253 Объявляет — FScopeLock lock(&Lock);
254 Вызывает Dictionary.GetKeys(OutKeys)
```

<a id="sym-449789"></a>

## Electra::FParamDictTS::HaveKey

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 256 · function

```
bool Electra::FParamDictTS::HaveKey(const FName & Key) const
```

AST · строки 256–260

```
258 Объявляет — FScopeLock lock(&Lock);
259 Возвращает Dictionary.HaveKey(Key)
```

<a id="sym-449790"></a>

## Electra::FParamDictTS::GetValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 261 · function

```
FVariantValue Electra::FParamDictTS::GetValue(const FName & Key) const
```

AST · строки 261–265

```
263 Объявляет — FScopeLock lock(&Lock);
264 Возвращает Dictionary.GetValue(Key)
```

<a id="sym-449791"></a>

## Electra::FParamDictTS::Remove

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 266 · function

```
void Electra::FParamDictTS::Remove(const FName & Key)
```

AST · строки 266–270

```
268 Объявляет — FScopeLock lock(&Lock);
269 Вызывает Dictionary.Remove(Key)
```

<a id="sym-449792"></a>

## Electra::FParamDictTS::SetValueFrom

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 271 · function

```
bool Electra::FParamDictTS::SetValueFrom(FName InKey,const FParamDict & InOther)
```

AST · строки 271–275

```
273 Объявляет — FScopeLock lock(&Lock);
274 Возвращает Dictionary.SetValueFrom(InKey, InOther)
```

<a id="sym-449793"></a>

## Electra::FParamDictTS::ConvertTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 276 · function

```
void Electra::FParamDictTS::ConvertTo(TMap<FString,FVariant> & OutVariantMap,const FString & InAddPrefixToKey) const
```

AST · строки 276–280

```
278 Объявляет — FScopeLock lock(&Lock);
279 Вызывает Dictionary.ConvertTo(OutVariantMap, InAddPrefixToKey)
```

<a id="sym-449794"></a>

## Electra::FParamDictTS::ConvertKeysStartingWithTo

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/ParameterDictionary.h, строка 281 · function

```
void Electra::FParamDictTS::ConvertKeysStartingWithTo(TMap<FString,FVariant> & OutVariantMap,const FString & InKeyStartsWith,const FString & InAddPrefixToKey) const
```

AST · строки 281–285

```
283 Объявляет — FScopeLock lock(&Lock);
284 Вызывает Dictionary.ConvertKeysStartingWithTo(OutVariantMap, InKeyStartsWith, InAddPrefixToKey)
```

<a id="sym-449795"></a>

## Electra::FTimeValue::GetInvalid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 19 · function

```
FTimeValue Electra::FTimeValue::GetInvalid()
```

AST · строки 19–23

```
21 Объявляет — static FTimeValue kInvalid;
22 Возвращает kInvalid
```

<a id="sym-449796"></a>

## Electra::FTimeValue::GetZero

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 25 · function

```
FTimeValue Electra::FTimeValue::GetZero()
```

AST · строки 25–29

```
27 Объявляет — static FTimeValue kZero((int64)0);
28 Возвращает kZero
```

<a id="sym-449797"></a>

## Electra::FTimeValue::GetPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 31 · function

```
FTimeValue Electra::FTimeValue::GetPositiveInfinity()
```

AST · строки 31–35

```
33 Объявляет — static FTimeValue kPosInf(std::numeric_limits<double>::infinity());
34 Возвращает kPosInf
```

<a id="sym-449798"></a>

## Electra::FTimeValue::GetNegativeInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 37 · function

```
FTimeValue Electra::FTimeValue::GetNegativeInfinity()
```

AST · строки 37–41

```
39 Объявляет — static FTimeValue kNegInf(-std::numeric_limits<double>::infinity());
40 Возвращает kNegInf
```

<a id="sym-449799"></a>

## Electra::FTimeValue::MillisecondsToHNS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 43 · function

```
int64 Electra::FTimeValue::MillisecondsToHNS(int64 InMilliseconds)
```

AST · строки 43–46

```
45 Возвращает InMilliseconds * 10000
```

<a id="sym-449800"></a>

## Electra::FTimeValue::MicrosecondsToHNS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 48 · function

```
int64 Electra::FTimeValue::MicrosecondsToHNS(int64 InMicroseconds)
```

AST · строки 48–51

```
50 Возвращает InMicroseconds * 10
```

<a id="sym-449801"></a>

## Electra::FTimeValue::NinetykHzToHNS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 53 · function

```
int64 Electra::FTimeValue::NinetykHzToHNS(int64 In90kHz)
```

AST · строки 53–56

```
55 Возвращает In90kHz * 1000 / 9
```

<a id="sym-449802"></a>

## Electra::FTimeValue::FTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 58 · function

```
Electra::FTimeValue::FTimeValue()
```

AST · строки 58–64

```
59 Инициализирует — : HNS(0) , SequenceIndex(0) , bIsValid(false) , bIsInfinity(false)
63 Пустое тело функции.
```

<a id="sym-449803"></a>

## Electra::FTimeValue::FTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 66 · function

```
Electra::FTimeValue::FTimeValue(const FTimeValue & rhs)
```

AST · строки 66–72

```
67 Инициализирует — : HNS(rhs.HNS) , SequenceIndex(rhs.SequenceIndex) , bIsValid(rhs.bIsValid) , bIsInfinity(rhs.bIsInfinity)
71 Пустое тело функции.
```

<a id="sym-449804"></a>

## Electra::FTimeValue::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 74 · function

```
FTimeValue & Electra::FTimeValue::operator =(const FTimeValue & rhs)
```

Границы Ctags · строки 74–81

```
76 Записывает в HNS значение rhs.HNS
77 Записывает в SequenceIndex значение rhs.SequenceIndex
78 Записывает в bIsValid значение rhs.bIsValid
79 Записывает в bIsInfinity значение rhs.bIsInfinity
80 Возвращает *this
```

<a id="sym-449805"></a>

## Electra::FTimeValue::FTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 83 · function

```
Electra::FTimeValue::FTimeValue(int64 InHNS,int64 InSequenceIndex=0)
```

AST · строки 83–85

```
83 Инициализирует — : HNS(InHNS), SequenceIndex(InSequenceIndex), bIsValid(true), bIsInfinity(false)
84 Пустое тело функции.
```

<a id="sym-449806"></a>

## Electra::FTimeValue::FTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 86 · function

```
Electra::FTimeValue::FTimeValue(double Seconds,int64 InSequenceIndex=0)
```

Передаёт управление SetFromSeconds с аргументами Seconds, InSequenceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает SetFromSeconds(Seconds, InSequenceIndex)
```

<a id="sym-449807"></a>

## Electra::FTimeValue::FTimeValue

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 90 · function

```
Electra::FTimeValue::FTimeValue(int64 Numerator,uint32 Denominator,int64 InSequenceIndex=0)
```

Передаёт управление SetFromND с аргументами Numerator, Denominator, InSequenceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает SetFromND(Numerator, Denominator, InSequenceIndex)
```

<a id="sym-449808"></a>

## Electra::FTimeValue::IsValid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 95 · function

```
bool Electra::FTimeValue::IsValid() const
```

AST · строки 95–98

```
97 Возвращает bIsValid
```

<a id="sym-449809"></a>

## Electra::FTimeValue::IsZero

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 100 · function

```
bool Electra::FTimeValue::IsZero() const
```

AST · строки 100–103

```
102 Возвращает bIsValid && HNS == 0
```

<a id="sym-449810"></a>

## Electra::FTimeValue::IsInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 105 · function

```
bool Electra::FTimeValue::IsInfinity() const
```

AST · строки 105–108

```
107 Возвращает bIsInfinity
```

<a id="sym-449811"></a>

## Electra::FTimeValue::IsPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 110 · function

```
bool Electra::FTimeValue::IsPositiveInfinity() const
```

AST · строки 110–113

```
112 Возвращает bIsInfinity && HNS >= 0
```

<a id="sym-449812"></a>

## Electra::FTimeValue::IsNegativeInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 115 · function

```
bool Electra::FTimeValue::IsNegativeInfinity() const
```

AST · строки 115–118

```
117 Возвращает bIsInfinity && HNS < 0
```

<a id="sym-449813"></a>

## Electra::FTimeValue::GetAsSeconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 121 · function

```
double Electra::FTimeValue::GetAsSeconds(double DefaultIfInvalid=0.0) const
```

AST · строки 121–124

```
123 Возвращает bIsValid ? (bIsInfinity ? (HNS >= 0 ? std::numeric_limits<double>::infinity() : -std::numeric_limits<double>::infinity()) : HNS / 10000000.0) : DefaultIfInvalid
```

<a id="sym-449814"></a>

## Electra::FTimeValue::GetAsMilliseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 126 · function

```
int64 Electra::FTimeValue::GetAsMilliseconds(int64 DefaultIfInvalid=0) const
```

AST · строки 126–129

```
128 Возвращает bIsValid ? (bIsInfinity ? (HNS >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL) : HNS / 10000) : DefaultIfInvalid
```

<a id="sym-449815"></a>

## Electra::FTimeValue::GetAsMicroseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 131 · function

```
int64 Electra::FTimeValue::GetAsMicroseconds(int64 DefaultIfInvalid=0) const
```

AST · строки 131–134

```
133 Возвращает bIsValid ? (bIsInfinity ? (HNS >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL) : HNS / 10) : DefaultIfInvalid
```

<a id="sym-449816"></a>

## Electra::FTimeValue::GetAsHNS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 136 · function

```
int64 Electra::FTimeValue::GetAsHNS(int64 DefaultIfInvalid=0) const
```

AST · строки 136–139

```
138 Возвращает bIsValid ? (bIsInfinity ? (HNS >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL) : HNS) : DefaultIfInvalid
```

<a id="sym-449817"></a>

## Electra::FTimeValue::GetAs90kHz

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 141 · function

```
int64 Electra::FTimeValue::GetAs90kHz(int64 DefaultIfInvalid=0) const
```

AST · строки 141–144

```
143 Возвращает bIsValid ? (bIsInfinity ? (HNS >= 0 ? 0x7fffffffffffffffLL : -0x7fffffffffffffffLL) : HNS * 9 / 1000) : DefaultIfInvalid
```

<a id="sym-449818"></a>

## Electra::FTimeValue::GetAsTimebase

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 147 · prototype

```
int64 Electra::FTimeValue::GetAsTimebase(uint32 CustomTimebase) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449304)

Комментарий исходника

```
! Returns this time value in a custom timebase. Requires internal bigint conversion and is therefor SLOW!
```

<a id="sym-449819"></a>

## Electra::FTimeValue::GetAsTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 149 · function

```
FTimespan Electra::FTimeValue::GetAsTimespan() const
```

AST · строки 149–160

```
151 Если (!bIsValid)
153   Возвращает FTimespan::MinValue()
155 Если (IsInfinity())
157   Возвращает HNS >= 0 ? FTimespan::MaxValue() : FTimespan::MinValue()
159 Возвращает FTimespan(HNS)
```

<a id="sym-449820"></a>

## Electra::FTimeValue::SetToInvalid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 162 · function

```
FTimeValue & Electra::FTimeValue::SetToInvalid()
```

Границы Ctags · строки 162–169

```
164 Записывает в HNS значение 0
165 Записывает в SequenceIndex значение 0
166 Записывает в bIsValid значение false
167 Записывает в bIsInfinity значение false
168 Возвращает *this
```

<a id="sym-449821"></a>

## Electra::FTimeValue::SetToZero

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 171 · function

```
FTimeValue & Electra::FTimeValue::SetToZero(int64 InSequenceIndex=0)
```

Границы Ctags · строки 171–178

```
173 Записывает в HNS значение 0
174 Записывает в SequenceIndex значение InSequenceIndex
175 Записывает в bIsValid значение true
176 Записывает в bIsInfinity значение false
177 Возвращает *this
```

<a id="sym-449822"></a>

## Electra::FTimeValue::SetToPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 180 · function

```
FTimeValue & Electra::FTimeValue::SetToPositiveInfinity(int64 InSequenceIndex=0)
```

Границы Ctags · строки 180–187

```
182 Записывает в HNS значение 0x7fffffffffffffffLL
183 Записывает в SequenceIndex значение InSequenceIndex
184 Записывает в bIsValid значение true
185 Записывает в bIsInfinity значение true
186 Возвращает *this
```

<a id="sym-449823"></a>

## Electra::FTimeValue::SetToNegativeInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 189 · function

```
FTimeValue & Electra::FTimeValue::SetToNegativeInfinity(int64 InSequenceIndex=0)
```

Границы Ctags · строки 189–196

```
191 Записывает в HNS значение -0x7fffffffffffffffLL
192 Записывает в SequenceIndex значение InSequenceIndex
193 Записывает в bIsValid значение true
194 Записывает в bIsInfinity значение true
195 Возвращает *this
```

<a id="sym-449824"></a>

## Electra::FTimeValue::SetFromSeconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 198 · function

```
FTimeValue & Electra::FTimeValue::SetFromSeconds(double Seconds,int64 InSequenceIndex=0)
```

Границы Ctags · строки 198–219

```
200 Если ((bIsInfinity = (Seconds == std::numeric_limits<double>::infinity() || Seconds == -std::numeric_limits<double>::infinity())) == true)
202   Записывает в HNS значение Seconds < 0.0 ? -0x7fffffffffffffffLL : 0x7fffffffffffffffLL
203   Записывает в bIsValid значение true
205 Иначе
207   Если ((bIsValid = Seconds >= -922337203685.0 && Seconds <= 922337203685.0) == true)
209     Записывает в HNS значение (int64)(Seconds * 10000000.0)
211   Иначе
213     Вызывает check(!"Value cannot be represented!")
214     Записывает в HNS значение 0
217 Записывает в SequenceIndex значение InSequenceIndex
218 Возвращает *this
```

<a id="sym-449825"></a>

## Electra::FTimeValue::SetFromMilliseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 222 · function

```
FTimeValue & Electra::FTimeValue::SetFromMilliseconds(int64 Milliseconds,int64 InSequenceIndex=0)
```

Границы Ctags · строки 222–236

```
224 Записывает в bIsInfinity значение false
225 Если ((bIsValid = Milliseconds >= -922337203685477 && Milliseconds <= 922337203685477) == true)
227   Записывает в HNS значение Milliseconds * 10000
229 Иначе
231   Вызывает check(!"Value cannot be represented!")
232   Записывает в HNS значение 0
234 Записывает в SequenceIndex значение InSequenceIndex
235 Возвращает *this
```

<a id="sym-449826"></a>

## Electra::FTimeValue::SetFromMicroseconds

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 238 · function

```
FTimeValue & Electra::FTimeValue::SetFromMicroseconds(int64 Microseconds,int64 InSequenceIndex=0)
```

Границы Ctags · строки 238–252

```
240 Записывает в bIsInfinity значение false
241 Если ((bIsValid = Microseconds >= -922337203685477580 && Microseconds <= 922337203685477580) == true)
243   Записывает в HNS значение Microseconds * 10
245 Иначе
247   Вызывает check(!"Value cannot be represented!")
248   Записывает в HNS значение 0
250 Записывает в SequenceIndex значение InSequenceIndex
251 Возвращает *this
```

<a id="sym-449827"></a>

## Electra::FTimeValue::SetFromHNS

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 254 · function

```
FTimeValue & Electra::FTimeValue::SetFromHNS(int64 InHNS,int64 InSequenceIndex=0)
```

Границы Ctags · строки 254–261

```
256 Записывает в HNS значение InHNS
257 Записывает в bIsValid значение true
258 Записывает в bIsInfinity значение false
259 Записывает в SequenceIndex значение InSequenceIndex
260 Возвращает *this
```

<a id="sym-449828"></a>

## Electra::FTimeValue::SetFrom90kHz

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 263 · function

```
FTimeValue & Electra::FTimeValue::SetFrom90kHz(int64 Ticks,int64 InSequenceIndex=0)
```

Границы Ctags · строки 263–270

```
265 Записывает в HNS значение Ticks * 1000 / 9
266 Записывает в bIsValid значение true
267 Записывает в bIsInfinity значение false
268 Записывает в SequenceIndex значение InSequenceIndex
269 Возвращает *this
```

<a id="sym-449829"></a>

## Electra::FTimeValue::SetFromND

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 272 · prototype

```
FTimeValue & Electra::FTimeValue::SetFromND(int64 Numerator,uint32 Denominator,int64 InSequenceIndex=0)
```

[Разбор связанной реализации](symbols-0450.md#sym-449303)

<a id="sym-449830"></a>

## Electra::FTimeValue::SetFromTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 274 · prototype

```
FTimeValue & Electra::FTimeValue::SetFromTimeFraction(const FTimeFraction & TimeFraction,int64 InSequenceIndex=0)
```

[Разбор связанной реализации](symbols-0450.md#sym-449302)

<a id="sym-449831"></a>

## Electra::FTimeValue::SetFromTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 277 · function

```
FTimeValue & Electra::FTimeValue::SetFromTimespan(const FTimespan & InTimespan,int64 InSequenceIndex=0)
```

Границы Ctags · строки 277–292

```
279 Записывает в SequenceIndex значение InSequenceIndex
280 Записывает в bIsValid значение true
281 Если (InTimespan == FTimespan::MaxValue())
283   Записывает в HNS значение 0x7fffffffffffffffLL
284   Записывает в bIsInfinity значение true
286 Иначе
288   Записывает в HNS значение InTimespan.GetTicks()
289   Записывает в bIsInfinity значение false
291 Возвращает *this
```

<a id="sym-449832"></a>

## Electra::FTimeValue::SetSequenceIndex

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 294 · function

```
void Electra::FTimeValue::SetSequenceIndex(int64 InSequenceIndex)
```

Выполняет присваивание SequenceIndex из InSequenceIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–297

```
296 Записывает в SequenceIndex значение InSequenceIndex
```

<a id="sym-449833"></a>

## Electra::FTimeValue::GetSequenceIndex

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 299 · function

```
int64 Electra::FTimeValue::GetSequenceIndex() const
```

AST · строки 299–302

```
301 Возвращает SequenceIndex
```

<a id="sym-449834"></a>

## Electra::FTimeValue::operator ==

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 313 · function

```
bool Electra::FTimeValue::operator ==(const FTimeValue & rhs) const
```

AST · строки 313–316

```
315 Возвращает (!bIsValid && !rhs.bIsValid) || (bIsValid == rhs.bIsValid && bIsInfinity == rhs.bIsInfinity && HNS == rhs.HNS)
```

<a id="sym-449835"></a>

## Electra::FTimeValue::operator !=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 318 · function

```
bool Electra::FTimeValue::operator !=(const FTimeValue & rhs) const
```

AST · строки 318–321

```
320 Возвращает !(*this == rhs)
```

<a id="sym-449836"></a>

## Electra::FTimeValue::operator <

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 323 · function

```
bool Electra::FTimeValue::operator <(const FTimeValue & rhs) const
```

AST · строки 323–337

```
325 Если (bIsValid && rhs.bIsValid)
327   Если (!bIsInfinity)
329     Возвращает !rhs.bIsInfinity ? HNS < rhs.HNS : rhs.HNS > 0
331   Иначе
333     Возвращает rhs.bIsInfinity ? HNS < rhs.HNS : HNS < 0
336 Возвращает false
```

<a id="sym-449837"></a>

## Electra::FTimeValue::operator <=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 339 · function

```
bool Electra::FTimeValue::operator <=(const FTimeValue & rhs) const
```

AST · строки 339–342

```
341 Возвращает (!bIsValid || !rhs.bIsValid) ? false : (*this < rhs || *this == rhs)
```

<a id="sym-449838"></a>

## Electra::FTimeValue::operator >

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 344 · function

```
bool Electra::FTimeValue::operator >(const FTimeValue & rhs) const
```

AST · строки 344–347

```
346 Возвращает (!bIsValid || !rhs.bIsValid) ? false : !(*this <= rhs)
```

<a id="sym-449839"></a>

## Electra::FTimeValue::operator >=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 349 · function

```
bool Electra::FTimeValue::operator >=(const FTimeValue & rhs) const
```

AST · строки 349–352

```
351 Возвращает (!bIsValid || !rhs.bIsValid) ? false : !(*this < rhs)
```

<a id="sym-449840"></a>

## Electra::FTimeValue::operator +=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 354 · function

```
FTimeValue & Electra::FTimeValue::operator +=(const FTimeValue & rhs)
```

Границы Ctags · строки 354–378

```
356 Если (bIsValid)
358   Если (rhs.bIsValid)
360     Если (!bIsInfinity && !rhs.bIsInfinity)
362       Если (WillOverflow(HNS, HNS, rhs.HNS))
364         Вызывает SetToPositiveInfinity()
367     Иначе
369       Вызывает SetToPositiveInfinity()
372   Иначе
374     Вызывает SetToInvalid()
377 Возвращает *this
```

<a id="sym-449841"></a>

## Electra::FTimeValue::operator -=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 380 · function

```
FTimeValue & Electra::FTimeValue::operator -=(const FTimeValue & rhs)
```

Границы Ctags · строки 380–401

```
382 Если (bIsValid)
384   Если (rhs.bIsValid)
386     Если (!bIsInfinity && !rhs.bIsInfinity)
388       Обновляет HNS операцией -= с rhs.HNS
390     Иначе
392       Вызывает SetToPositiveInfinity()
395   Иначе
397     Вызывает SetToInvalid()
400 Возвращает *this
```

<a id="sym-449842"></a>

## Electra::FTimeValue::operator /=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 403 · function

```
FTimeValue & Electra::FTimeValue::operator /=(int32 Scale)
```

Границы Ctags · строки 403–417

```
405 Если (bIsValid && !bIsInfinity)
407   Если (Scale)
409     Обновляет HNS операцией /= с Scale
411   Иначе
413     Вызывает SetToPositiveInfinity()
416 Возвращает *this
```

<a id="sym-449843"></a>

## Electra::FTimeValue::operator *=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 419 · function

```
FTimeValue & Electra::FTimeValue::operator *=(int32 Scale)
```

Границы Ctags · строки 419–427

```
421 Если (bIsValid && !bIsInfinity)
424   Обновляет HNS операцией *= с Scale
426 Возвращает *this
```

<a id="sym-449844"></a>

## Electra::FTimeValue::operator +

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 429 · function

```
FTimeValue Electra::FTimeValue::operator +(const FTimeValue & rhs) const
```

AST · строки 429–448

```
431 Объявляет — FTimeValue Result;
432 Если (bIsValid && rhs.bIsValid)
434   Если (!bIsInfinity && !rhs.bIsInfinity)
436     Записывает в Result.bIsValid значение true
437     Если (WillOverflow(Result.HNS, HNS, rhs.HNS))
439       Вызывает Result.SetToPositiveInfinity()
442   Иначе
444     Вызывает Result.SetToPositiveInfinity()
447 Возвращает Result
```

<a id="sym-449845"></a>

## Electra::FTimeValue::operator -

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 450 · function

```
FTimeValue Electra::FTimeValue::operator -(const FTimeValue & rhs) const
```

AST · строки 450–466

```
452 Объявляет — FTimeValue Result;
453 Если (bIsValid && rhs.bIsValid)
455   Если (!bIsInfinity && !rhs.bIsInfinity)
457     Записывает в Result.HNS значение HNS - rhs.HNS
458     Записывает в Result.bIsValid значение true
460   Иначе
462     Вызывает Result.SetToPositiveInfinity()
465 Возвращает Result
```

<a id="sym-449846"></a>

## Electra::FTimeValue::operator <<

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 468 · function

```
FTimeValue Electra::FTimeValue::operator <<(int32 Shift) const
```

AST · строки 468–483

```
470 Объявляет — FTimeValue Result(*this);
471 Если (bIsValid)
473   Если (!bIsInfinity)
475     Обновляет Result.HNS операцией <<= с Shift
477   Иначе
479     Вызывает Result.SetToPositiveInfinity()
482 Возвращает Result
```

<a id="sym-449847"></a>

## Electra::FTimeValue::operator >>

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 485 · function

```
FTimeValue Electra::FTimeValue::operator >>(int32 Shift) const
```

AST · строки 485–500

```
487 Объявляет — FTimeValue Result(*this);
488 Если (bIsValid)
490   Если (!bIsInfinity)
492     Обновляет Result.HNS операцией >>= с Shift
494   Иначе
496     Вызывает Result.SetToPositiveInfinity()
499 Возвращает Result
```

<a id="sym-449848"></a>

## Electra::FTimeValue::operator *

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 502 · function

```
FTimeValue Electra::FTimeValue::operator *(int32 Scale) const
```

AST · строки 502–517

```
504 Объявляет — FTimeValue Result(*this);
505 Если (bIsValid)
507   Если (!bIsInfinity)
509     Обновляет Result.HNS операцией *= с Scale
511   Иначе
513     Вызывает Result.SetToPositiveInfinity()
516 Возвращает Result
```

<a id="sym-449849"></a>

## Electra::FTimeValue::operator /

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 519 · function

```
FTimeValue Electra::FTimeValue::operator /(int32 Scale) const
```

AST · строки 519–531

```
521 Объявляет — FTimeValue Result(*this);
522 Если (Scale)
524   Обновляет Result.HNS операцией /= с Scale
526 Иначе
528   Вызывает Result.SetToPositiveInfinity()
530 Возвращает Result
```

<a id="sym-449850"></a>

## Electra::FTimeValue::operator -

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 533 · function

```
FTimeValue Electra::FTimeValue::operator -() const
```

AST · строки 533–538

```
535 Объявляет — FTimeValue Result(*this);
536 Записывает в Result.HNS значение -Result.HNS
537 Возвращает Result
```

<a id="sym-449851"></a>

## Electra::FTimeValue::Abs

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 540 · function

```
FTimeValue Electra::FTimeValue::Abs() const
```

AST · строки 540–548

```
542 Объявляет — FTimeValue Result(*this);
543 Если (Result.HNS < 0)
545   Записывает в Result.HNS значение -Result.HNS
547 Возвращает Result
```

<a id="sym-449852"></a>

## Electra::FTimeValue::WillOverflow

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 551 · function

```
bool Electra::FTimeValue::WillOverflow(int64 & OutTemp,const int64 InA,const int64 InB)
```

AST · строки 551–556

```
553 Объявляет — int64 Temp = InA + InB;
554 Записывает в OutTemp значение Temp
555 Возвращает (InA >= 0 && InB >= 0 && Temp < 0) || (InA < 0 && InB < 0 && Temp >= 0)
```

<a id="sym-449853"></a>

## Electra::FTimeRange::Reset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 567 · function

```
void Electra::FTimeRange::Reset()
```

AST · строки 567–571

```
569 Вызывает Start.SetToInvalid()
570 Вызывает End.SetToInvalid()
```

<a id="sym-449854"></a>

## Electra::FTimeRange::IsValid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 572 · function

```
bool Electra::FTimeRange::IsValid() const
```

AST · строки 572–575

```
574 Возвращает Start.IsValid() && End.IsValid()
```

<a id="sym-449855"></a>

## Electra::FTimeRange::Contains

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 577 · function

```
bool Electra::FTimeRange::Contains(const FTimeValue & Value)
```

AST · строки 577–580

```
579 Возвращает Value >= Start && (!End.IsValid() || Value < End)
```

<a id="sym-449856"></a>

## Electra::FTimeRange::Overlaps

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/PlayerTime.h, строка 582 · function

```
bool Electra::FTimeRange::Overlaps(const FTimeRange & OtherRange)
```

AST · строки 582–585

```
584 Возвращает End > OtherRange.Start && Start < OtherRange.End
```

<a id="sym-449857"></a>

## Electra::FTimeFraction::GetInvalid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 18 · function

```
const FTimeFraction & Electra::FTimeFraction::GetInvalid()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FTimeFraction Invalid;
21 Возвращает Invalid
```

<a id="sym-449858"></a>

## Electra::FTimeFraction::GetZero

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 24 · function

```
const FTimeFraction & Electra::FTimeFraction::GetZero()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FTimeFraction Zero(0, 1);
27 Возвращает Zero
```

<a id="sym-449859"></a>

## Electra::FTimeFraction::GetPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 30 · function

```
const FTimeFraction & Electra::FTimeFraction::GetPositiveInfinity()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FTimeFraction Inf(0, 0);
33 Возвращает Inf
```

<a id="sym-449860"></a>

## Electra::FTimeFraction::FTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 36 · prototype

```
Electra::FTimeFraction::FTimeFraction()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449861"></a>

## Electra::FTimeFraction::FTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 38 · function

```
Electra::FTimeFraction::FTimeFraction(int64 n,uint32 d)
```

AST · строки 38–39

```
38 Инициализирует — : Numerator(n), Denominator(d), bIsValid(true)
39 Пустое тело функции.
```

<a id="sym-449862"></a>

## Electra::FTimeFraction::FTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 41 · function

```
Electra::FTimeFraction::FTimeFraction(const FTimeFraction & rhs)
```

AST · строки 41–42

```
41 Инициализирует — : Numerator(rhs.Numerator), Denominator(rhs.Denominator), bIsValid(rhs.bIsValid)
42 Пустое тело функции.
```

<a id="sym-449863"></a>

## Electra::FTimeFraction::FTimeFraction

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 44 · function

```
Electra::FTimeFraction::FTimeFraction(const FTimespan & tv)
```

Передаёт управление SetFromTimespan с аргументами tv. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SetFromTimespan(tv)
```

<a id="sym-449864"></a>

## Electra::FTimeFraction::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 49 · function

```
FTimeFraction & Electra::FTimeFraction::operator =(const FTimeFraction & rhs)
```

Границы Ctags · строки 49–55

```
51 Записывает в Numerator значение rhs.Numerator
52 Записывает в Denominator значение rhs.Denominator
53 Записывает в bIsValid значение rhs.bIsValid
54 Возвращает *this
```

<a id="sym-449865"></a>

## Electra::FTimeFraction::IsValid

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 57 · function

```
bool Electra::FTimeFraction::IsValid() const
```

AST · строки 57–60

```
59 Возвращает bIsValid
```

<a id="sym-449866"></a>

## Electra::FTimeFraction::IsPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 62 · function

```
bool Electra::FTimeFraction::IsPositiveInfinity() const
```

AST · строки 62–65

```
64 Возвращает bIsValid && Denominator==0 && Numerator>=0
```

<a id="sym-449867"></a>

## Electra::FTimeFraction::GetNumerator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 67 · function

```
int64 Electra::FTimeFraction::GetNumerator() const
```

AST · строки 67–70

```
69 Возвращает Numerator
```

<a id="sym-449868"></a>

## Electra::FTimeFraction::GetDenominator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 72 · function

```
uint32 Electra::FTimeFraction::GetDenominator() const
```

AST · строки 72–75

```
74 Возвращает Denominator
```

<a id="sym-449869"></a>

## Electra::FTimeFraction::GetAsDouble

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 77 · function

```
double Electra::FTimeFraction::GetAsDouble() const
```

AST · строки 77–80

```
79 Возвращает Numerator / (double)Denominator
```

<a id="sym-449870"></a>

## Electra::FTimeFraction::GetAsTimebase

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 83 · prototype

```
int64 Electra::FTimeFraction::GetAsTimebase(uint32 CustomTimebase) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449319)

Комментарий исходника

```
Returns this time value in a custom timebase. Requires internal bigint conversion and is therefor slow!
```

<a id="sym-449871"></a>

## Electra::FTimeFraction::GetAsTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 86 · prototype

```
FTimespan Electra::FTimeFraction::GetAsTimespan() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449320)

Комментарий исходника

```
Returns this time value as a FTimespan. Requires internal bigint conversion and is therefor slow!
```

<a id="sym-449872"></a>

## Electra::FTimeFraction::SetFromND

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 88 · function

```
FTimeFraction & Electra::FTimeFraction::SetFromND(int64 InNumerator,uint32 InDenominator)
```

Границы Ctags · строки 88–94

```
90 Записывает в Numerator значение InNumerator
91 Записывает в Denominator значение InDenominator
92 Записывает в bIsValid значение true
93 Возвращает *this
```

<a id="sym-449873"></a>

## Electra::FTimeFraction::SetNumerator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 96 · function

```
FTimeFraction & Electra::FTimeFraction::SetNumerator(int64 InNumerator)
```

Границы Ctags · строки 96–101

```
98 Записывает в Numerator значение InNumerator
99 Записывает в bIsValid значение true
100 Возвращает *this
```

<a id="sym-449874"></a>

## Electra::FTimeFraction::SetDenominator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 103 · function

```
FTimeFraction & Electra::FTimeFraction::SetDenominator(uint32 InDenominator)
```

Границы Ctags · строки 103–108

```
105 Записывает в Denominator значение InDenominator
106 Записывает в bIsValid значение true
107 Возвращает *this
```

<a id="sym-449875"></a>

## Electra::FTimeFraction::SetToPositiveInfinity

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 110 · function

```
FTimeFraction & Electra::FTimeFraction::SetToPositiveInfinity()
```

Границы Ctags · строки 110–116

```
112 Записывает в Numerator значение 0
113 Записывает в Denominator значение 0
114 Записывает в bIsValid значение true
115 Возвращает *this
```

<a id="sym-449876"></a>

## Electra::FTimeFraction::SetFromTimespan

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 118 · function

```
FTimeFraction & Electra::FTimeFraction::SetFromTimespan(const FTimespan & tv)
```

Границы Ctags · строки 118–124

```
120 Записывает в Numerator значение tv.GetTicks()
121 Записывает в Denominator значение (Numerator == ETimespan::MinTicks || Numerator == ETimespan::MaxTicks) ? 0U : (uint32)ETimespan::TicksPerSecond
122 Записывает в bIsValid значение true
123 Возвращает *this
```

<a id="sym-449877"></a>

## Electra::FTimeFraction::SetFromFloatString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 126 · prototype

```
FTimeFraction & Electra::FTimeFraction::SetFromFloatString(const FString & In)
```

[Разбор связанной реализации](symbols-0450.md#sym-449318)

<a id="sym-449878"></a>

## Electra::FTimeFraction::operator ==

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 129 · function

```
bool Electra::FTimeFraction::operator ==(const FTimeFraction & rhs) const
```

AST · строки 129–132

```
131 Возвращает bIsValid == rhs.bIsValid && Numerator == rhs.Numerator && Denominator == rhs.Denominator
```

<a id="sym-449879"></a>

## Electra::FTimeFraction::operator !=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/TimeFraction.h, строка 134 · function

```
bool Electra::FTimeFraction::operator !=(const FTimeFraction & rhs) const
```

AST · строки 134–137

```
136 Возвращает !(*this == rhs)
```

<a id="sym-449880"></a>

## Electra::BCP47::FLanguageTag::Empty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/BCP47-Helpers.h, строка 36 · function

```
void Electra::BCP47::FLanguageTag::Empty()
```

AST · строки 36–46

```
38 Вызывает FullLanguage.Empty()
39 Вызывает PrimaryLanguage.Empty()
40 Вызывает ExtendedLanguage.Empty()
41 Вызывает Script.Empty()
42 Вызывает Region.Empty()
43 Вызывает Variants.Empty()
44 Вызывает Extensions.Empty()
45 Вызывает PrivateUse.Empty()
```

<a id="sym-449881"></a>

## Electra::BCP47::FLanguageTag::Get

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/BCP47-Helpers.h, строка 48 · function

```
FString Electra::BCP47::FLanguageTag::Get(bool bAddExtended,bool bAddScript,bool bAddRegion,bool bAddVariants,bool bAddExtensions,bool bAddPrivateUse) const
```

AST · строки 48–88

```
50 Объявляет — FString r(PrimaryLanguage);
51 Если (bAddExtended && !ExtendedLanguage.IsEmpty())
53   Вызывает r.AppendChar(TCHAR('-'))
54   Вызывает r.Append(ExtendedLanguage)
56 Если (bAddScript && !Script.IsEmpty())
58   Вызывает r.AppendChar(TCHAR('-'))
59   Вызывает r.Append(Script)
61 Если (bAddRegion && !Region.IsEmpty())
63   Вызывает r.AppendChar(TCHAR('-'))
64   Вызывает r.Append(Region)
66 Если (bAddVariants && !Variants.IsEmpty())
68   Перебор — for(auto& v : Variants)
70     Вызывает r.AppendChar(TCHAR('-'))
71     Вызывает r.Append(v)
74 Если (bAddExtensions && !Extensions.IsEmpty())
76   Перебор — for(auto& e : Extensions)
78     Вызывает r.AppendChar(TCHAR('-'))
79     Вызывает r.Append(e)
82 Если (bAddPrivateUse && !PrivateUse.IsEmpty())
84   Вызывает r.AppendChar(TCHAR('-'))
85   Вызывает r.Append(PrivateUse)
87 Возвращает r
```

<a id="sym-449882"></a>

## Electra::BCP47::FLanguageTag::Get

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/BCP47-Helpers.h, строка 90 · function

```
FString Electra::BCP47::FLanguageTag::Get() const
```

Возвращает результат Get с аргументами true, true, true, true, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Get(true, true, true, true, true, true)
```

<a id="sym-449883"></a>

## Electra::BCP47::ParseRFC5646Tag

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/BCP47-Helpers.h, строка 102 · prototype

```
bool Electra::BCP47::ParseRFC5646Tag(FLanguageTag & OutTag,const FString & InRFC5646)
```

[Разбор связанной реализации](symbols-0450.md#sym-449394)

Комментарий исходника

```
Parse a single RFC-5646 language tag into its components.
This will change the language code to the shorter 2 letter ISO-639-1 code if possible
and change the capitalization of the elements to their recommended case.
It does NOT canonicalize the tag.
```

<a id="sym-449884"></a>

## Electra::BCP47::FindExtendedFilteringMatch

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/BCP47-Helpers.h, строка 129 · prototype

```
TArray<int32> Electra::BCP47::FindExtendedFilteringMatch(const TArray<FLanguageTag> & InTagsToCheck,const FString & InRFC4647Ranges)
```

[Разбор связанной реализации](symbols-0450.md#sym-449395)

Комментарий исходника

```
Checks an RFC-4647 language priority list for a match against the given language tags
through RFC-4647 section 3.3.2 "extended filtering".
Returns the indices into the given language tags that match the language priority list.

If this filtering produces no match, "lookup" is performed (see RFC-4647 section 3.4)
with the following differences:
- only language ranges not containing a '*' wildcard are considered because the language
range must be parseable as a language tag for element-wise comparison.
- instead of progressibely truncating the language range from the end the search
is performed forward and stops on the first mismatch.
- variants, extensions and private use tags are NOT considered!
- there is no "default" value to fall back on. The result list will be empty if
lookup fails to produce a match.

The point of performing an additional "lookup" step is to return a better-than-nothing
result if the language range is over-specified with regard to the given language tags.
For example, if the language tag is "es" a filter search with only "es-419" will not return
a match. The search should be "es-419,es-*,es" but constructing this is sometimes difficult.
This is why a lookup is performed because searching "es-419" will match "es".


May be an empty list if there are no matches.
```

<a id="sym-449885"></a>

## Electra::FBitstreamReader::FBitstreamReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 18 · prototype

```
Electra::FBitstreamReader::FBitstreamReader()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449886"></a>

## Electra::FBitstreamReader::FBitstreamReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 20 · function

```
Electra::FBitstreamReader::FBitstreamReader(const void * InData,uint64 InDataSize,uint64 StartBytePosition=0,uint32 StartBitPosition=0)
```

Передаёт управление SetData с аргументами InData, InDataSize, StartBytePosition, StartBitPosition. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает SetData(InData, InDataSize, StartBytePosition, StartBitPosition)
```

<a id="sym-449887"></a>

## Electra::FBitstreamReader::FBitstreamReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 25 · function

```
Electra::FBitstreamReader::FBitstreamReader(const FBitstreamReader & rhs)
```

AST · строки 25–31

```
27 Записывает в Data значение rhs.Data
28 Записывает в DataSize значение rhs.DataSize
29 Записывает в BytePosition значение rhs.BytePosition
30 Записывает в BitPosition значение rhs.BitPosition
```

<a id="sym-449888"></a>

## Electra::FBitstreamReader::operator =

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 33 · function

```
FBitstreamReader & Electra::FBitstreamReader::operator =(const FBitstreamReader & rhs)
```

Границы Ctags · строки 33–40

```
35 Записывает в Data значение rhs.Data
36 Записывает в DataSize значение rhs.DataSize
37 Записывает в BytePosition значение rhs.BytePosition
38 Записывает в BitPosition значение rhs.BitPosition
39 Возвращает *this
```

<a id="sym-449889"></a>

## Electra::FBitstreamReader::SetData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 42 · function

```
void Electra::FBitstreamReader::SetData(const void * InData,uint64 InDataSize,uint64 StartBytePosition=0,uint32 StartBitPosition=0)
```

AST · строки 42–49

```
44 Вызывает check(InData && InDataSize)
45 Записывает в Data значение (const uint8*)InData
46 Записывает в DataSize значение InDataSize
47 Записывает в BytePosition значение StartBytePosition
48 Записывает в BitPosition значение StartBitPosition
```

<a id="sym-449890"></a>

## Electra::FBitstreamReader::IsByteAligned

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 51 · function

```
bool Electra::FBitstreamReader::IsByteAligned() const
```

AST · строки 51–54

```
53 Возвращает (BitPosition & 7) == 0
```

<a id="sym-449891"></a>

## Electra::FBitstreamReader::GetRemainingData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 56 · function

```
const void * Electra::FBitstreamReader::GetRemainingData() const
```

AST · строки 56–59

```
58 Возвращает Data + BytePosition
```

<a id="sym-449892"></a>

## Electra::FBitstreamReader::GetRemainingByteLength

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 61 · function

```
uint64 Electra::FBitstreamReader::GetRemainingByteLength() const
```

AST · строки 61–64

```
63 Возвращает DataSize - BytePosition
```

<a id="sym-449893"></a>

## Electra::FBitstreamReader::GetBytePosition

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 66 · function

```
uint32 Electra::FBitstreamReader::GetBytePosition() const
```

AST · строки 66–69

```
68 Возвращает BytePosition
```

<a id="sym-449894"></a>

## Electra::FBitstreamReader::GetBitPosition

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 71 · function

```
uint32 Electra::FBitstreamReader::GetBitPosition() const
```

AST · строки 71–74

```
73 Возвращает BitPosition
```

<a id="sym-449895"></a>

## Electra::FBitstreamReader::GetRemainingBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 76 · function

```
uint64 Electra::FBitstreamReader::GetRemainingBits() const
```

AST · строки 76–79

```
78 Возвращает GetRemainingByteLength() * 8 - BitPosition
```

<a id="sym-449896"></a>

## Electra::FBitstreamReader::GetAlignedBytes

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 81 · function

```
bool Electra::FBitstreamReader::GetAlignedBytes(uint8 * To,uint64 nBytes)
```

AST · строки 81–91

```
83 Вызывает check(IsByteAligned())
84 Если (IsByteAligned() && GetRemainingByteLength() >= nBytes)
86   Вызывает FMemory::Memcpy(To, GetRemainingData(), nBytes)
87   Обновляет BytePosition операцией += с nBytes
88   Возвращает true
90 Возвращает false
```

<a id="sym-449897"></a>

## Electra::FBitstreamReader::SkipBytes

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 93 · function

```
void Electra::FBitstreamReader::SkipBytes(uint64 nBytes)
```

AST · строки 93–100

```
95 Обновляет BytePosition операцией += с nBytes
96 Если (BytePosition > DataSize)
98   Записывает в BytePosition значение DataSize
```

<a id="sym-449898"></a>

## Electra::FBitstreamReader::SkipBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 102 · function

```
void Electra::FBitstreamReader::SkipBits(uint64 nBits)
```

AST · строки 102–106

```
104 Вызывает SkipBytes(nBits >> 3)
105 Вызывает GetBits(nBits & 7)
```

<a id="sym-449899"></a>

## Electra::FBitstreamReader::GetBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 108 · function

```
uint32 Electra::FBitstreamReader::GetBits(uint64 nBits)
```

AST · строки 108–128

```
110 Если (nBits == 0)
112   Возвращает 0
114 Иначе
114   Если (nBits > GetRemainingBits())
116     Записывает в BytePosition значение DataSize
117     Записывает в BitPosition значение 0
118     Возвращает 0
120   Иначе
122     Объявляет — uint32 rv = PeekBits(nBits);
123     Объявляет — uint32 bp = BitPosition + nBits;
124     Обновляет BytePosition операцией += с bp >> 3
125     Записывает в BitPosition значение bp & 7
126     Возвращает rv
```

<a id="sym-449900"></a>

## Electra::FBitstreamReader::PeekBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 130 · function

```
uint32 Electra::FBitstreamReader::PeekBits(uint64 nBits)
```

AST · строки 130–199

```
132 Вызывает checkf(nBits <= 32, TEXT("This function can return at most 32 bits!"))
133 Если (nBits == 0)
135   Возвращает 0
137 Иначе
137   Если (nBits > GetRemainingBits())
139     Возвращает 0
141   Иначе
143     Объявляет — uint32 bytePos = BytePosition + (BitPosition >> 3);
144     Объявляет — uint32 bitPos = BitPosition & 7;
146     Объявляет — uint32 w;
147     Объявляет — uint64 rl = GetRemainingByteLength();
148     Если (rl >= 4)
150       Ветка препроцессора — #if defined(_MSC_VER)
151         Записывает в w значение _byteswap_ulong(*(const uint32*)(Data + bytePos))
152         Ветка препроцессора — #else
153           Записывает в w значение __builtin_bswap32(*(const uint32*)(Data + bytePos))
156     Иначе
158       Если (rl == 3)
160         Записывает в w значение ((uint32)Data[bytePos + 0] << 24) | ((uint32)Data[bytePos + 1] << 16) | ((uint32)Data[bytePos + 2] << 8)
162       Иначе
162         Если (rl == 2)
164           Записывает в w значение ((uint32)Data[bytePos + 0] << 24) | ((uint32)Data[bytePos + 1] << 16)
166         Иначе
166           Если (rl == 1)
168             Записывает в w значение ((uint32)Data[bytePos + 0] << 24)
170           Иначе
172             Записывает в w значение 0
177     Если (bitPos == 0)
179       Записывает в w значение w >> (32 - nBits)
180       Возвращает w
182     Иначе
184       Объявляет — uint32 w0 = w;
185       Объявляет — uint8 w1;
186       Если (rl > 4)
188         Записывает в w1 значение *(const uint8*)(Data + bytePos + 4)
190       Иначе
192         Записывает в w1 значение 0
194       Записывает в w значение (w0 << bitPos) | uint32(w1 >> (8 - bitPos))
195       Записывает в w значение w >> (32 - nBits)
196       Возвращает w
```

<a id="sym-449901"></a>

## Electra::FBitstreamReader::GetBits64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 201 · function

```
uint64 Electra::FBitstreamReader::GetBits64(uint64 nBits)
```

AST · строки 201–213

```
203 Если (nBits <= 32)
205   Возвращает GetBits(nBits)
207 Иначе
209   Объявляет — uint32 upper = GetBits(nBits - 32);
210   Объявляет — uint32 lower = GetBits(32);
211   Возвращает (uint64(upper) << 32ULL) | uint64(lower)
```

<a id="sym-449902"></a>

## Electra::FElectraByteReader::FElectraByteReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 228 · function

```
Electra::FElectraByteReader::FElectraByteReader(const void * InData,int64 DataSize)
```

AST · строки 228–231

```
229 Инициализирует — : Data((const uint8*)InData) , NumBytesToGo(DataSize)
231 Пустое тело функции.
```

<a id="sym-449903"></a>

## Electra::FElectraByteReader::ReadByte

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 233 · function

```
bool Electra::FElectraByteReader::ReadByte(uint8 & To)
```

AST · строки 233–242

```
235 Если (NumBytesToGo)
237   Записывает в To значение *Data++
238   Операция — --NumBytesToGo
239   Возвращает true
241 Возвращает false
```

<a id="sym-449904"></a>

## Electra::FElectraByteReader::ReadByte

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 244 · function

```
bool Electra::FElectraByteReader::ReadByte(uint16 & To)
```

AST · строки 244–255

```
246 Если (NumBytesToGo >= sizeof(uint16))
248   Объявляет — uint16 hi = *Data++;
249   Объявляет — uint16 lo = *Data++;
250   Обновляет NumBytesToGo операцией -= с sizeof(uint16)
251   Записывает в To значение (hi << 8) | lo
252   Возвращает true
254 Возвращает false
```

<a id="sym-449905"></a>

## Electra::FElectraByteReader::ReadBytes

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 257 · function

```
bool Electra::FElectraByteReader::ReadBytes(uint8 * To,int64 num)
```

AST · строки 257–267

```
259 Если (NumBytesToGo >= num)
261   Вызывает FMemory::Memcpy(To, Data, num)
262   Обновляет Data операцией += с num
263   Обновляет NumBytesToGo операцией -= с num
264   Возвращает true
266 Возвращает false
```

<a id="sym-449906"></a>

## Electra::FElectraByteReader::BytesRemaining

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 269 · function

```
int64 Electra::FElectraByteReader::BytesRemaining() const
```

AST · строки 269–272

```
271 Возвращает NumBytesToGo
```

<a id="sym-449907"></a>

## Electra::FBitstreamWriter::FBitstreamWriter

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 283 · function

```
Electra::FBitstreamWriter::FBitstreamWriter()
```

Передаёт управление Buffer.SetNumZeroed с аргументами 256. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает Buffer.SetNumZeroed(256)
```

<a id="sym-449908"></a>

## Electra::FBitstreamWriter::PutBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 287 · function

```
void Electra::FBitstreamWriter::PutBits(uint32 InValue,uint32 InNumBits)
```

AST · строки 287–297

```
289 Вызывает check(InNumBits != 0)
290 Вызывает check(InNumBits <= 32)
291 Объявляет — uint32 Mask = 1U << (InNumBits-1);
292 Цикл с условием — while(Mask)
294   Вызывает PutBit((InValue & Mask) != 0 ? 1 : 0)
295   Обновляет Mask операцией >>= с 1
```

<a id="sym-449909"></a>

## Electra::FBitstreamWriter::PutBits64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 298 · function

```
void Electra::FBitstreamWriter::PutBits64(uint64 InValue,uint32 InNumBits)
```

AST · строки 298–309

```
300 Объявляет — uint32 Upper = static_cast<uint32>(InValue >> 32U);
301 Объявляет — uint32 Lower = static_cast<uint32>(InValue);
302 Если (InNumBits > 32)
304   Объявляет — const uint32 nb = InNumBits - 32;
305   Вызывает PutBits(Upper, nb)
306   Обновляет InNumBits операцией -= с nb
308 Вызывает PutBits(Lower, InNumBits)
```

<a id="sym-449910"></a>

## Electra::FBitstreamWriter::AlignToBytes

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 310 · function

```
void Electra::FBitstreamWriter::AlignToBytes(uint32 InFillBitsWith)
```

AST · строки 310–319

```
312 Если (BitPosition)
314   Тело цикла — do
316     Вызывает PutBit(InFillBitsWith)
314   Условие продолжения — (BitPosition)
```

<a id="sym-449911"></a>

## Electra::FBitstreamWriter::GetNumBits

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 320 · function

```
uint32 Electra::FBitstreamWriter::GetNumBits() const
```

AST · строки 320–323

```
322 Возвращает BytePosition * 8 + BitPosition
```

<a id="sym-449912"></a>

## Electra::FBitstreamWriter::GetNumBytesUsed

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 324 · function

```
uint32 Electra::FBitstreamWriter::GetNumBytesUsed() const
```

AST · строки 324–327

```
326 Возвращает (GetNumBits() + 7) / 8
```

<a id="sym-449913"></a>

## Electra::FBitstreamWriter::IsByteAligned

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 328 · function

```
bool Electra::FBitstreamWriter::IsByteAligned() const
```

Результат определяет оператор == для левого операнда BitPosition и правого операнда 0.

AST · строки 328–331

```
330 Возвращает BitPosition == 0
```

<a id="sym-449914"></a>

## Electra::FBitstreamWriter::GetArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 332 · function

```
void Electra::FBitstreamWriter::GetArray(TArray<uint8> & OutArray)
```

AST · строки 332–338

```
334 Вызывает Buffer.SetNum(GetNumBytesUsed())
335 Записывает в OutArray значение MoveTemp(Buffer)
336 Записывает в BytePosition значение 0
337 Записывает в BitPosition значение 0
```

<a id="sym-449915"></a>

## Electra::FBitstreamWriter::PutBit

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ElectraBitstream.h, строка 340 · function

```
void Electra::FBitstreamWriter::PutBit(uint32 InBit)
```

AST · строки 340–353

```
342 Обновляет InBit операцией <<= с (7 - BitPosition)
343 Вызывает check(Buffer.Num())
344 Обновляет Buffer[BytePosition] операцией |= с (uint8)InBit
345 Если (++BitPosition == 8)
347   Записывает в BitPosition значение 0
348   Если (++BytePosition > (uint32)Buffer.Num())
350     Вызывает Buffer.SetNumZeroed(Buffer.Num() + 256)
```

<a id="sym-449916"></a>

## Electra::IBaseDataReader::~IBaseDataReader

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 18 · prototype

```
Electra::IBaseDataReader::~IBaseDataReader()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-449917"></a>

## Electra::IBaseDataReader::DECLARE_DELEGATE_RetVal

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 31 · prototype

```
Electra::IBaseDataReader::DECLARE_DELEGATE_RetVal(bool,FCancellationCheckDelegate)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCancellationCheckDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-449918"></a>

## Electra::IBaseDataReader::ReadData

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 45 · prototype

```
int64 Electra::IBaseDataReader::ReadData(void * InOutBuffer,int64 InNumBytes,int64 InFromOffset,FCancellationCheckDelegate InCheckCancellationDelegate)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449919"></a>

## Electra::IBaseDataReader::GetTotalFileSize

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 52 · prototype

```
int64 Electra::IBaseDataReader::GetTotalFileSize()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449920"></a>

## Electra::IBaseDataReader::GetCurrentFileOffset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 59 · prototype

```
int64 Electra::IBaseDataReader::GetCurrentFileOffset()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449921"></a>

## Electra::IBaseDataReader::HasReachedEOF

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 66 · prototype

```
bool Electra::IBaseDataReader::HasReachedEOF()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449922"></a>

## Electra::IBaseDataReader::GetLastError

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/IElectraBaseDataReader.h, строка 72 · prototype

```
FString Electra::IBaseDataReader::GetLastError()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-449923"></a>

## Electra::ISO639::Get639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ISO639-Map.h, строка 13 · prototype

```
const TCHAR * Electra::ISO639::Get639_1(const FString & InFrom639_1_2_3)
```

[Разбор связанной реализации](symbols-0450.md#sym-449396)

<a id="sym-449924"></a>

## Electra::ISO639::MapTo639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ISO639-Map.h, строка 14 · prototype

```
FString Electra::ISO639::MapTo639_1(const FString & InFrom639_1_2_3)
```

[Разбор связанной реализации](symbols-0450.md#sym-449400)

<a id="sym-449925"></a>

## Electra::ISO639::RFC5646To639_1

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/ISO639-Map.h, строка 16 · prototype

```
FString Electra::ISO639::RFC5646To639_1(const FString & InFromRFC5646)
```

[Разбор связанной реализации](symbols-0450.md#sym-449401)

<a id="sym-449926"></a>

## Electra::LexFromStringHex

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 11 · function

```
void Electra::LexFromStringHex(int32 & OutValue,const TCHAR * Buffer)
```

AST · строки 11–11

```
11 Записывает в OutValue значение FCString::Strtoi(Buffer, nullptr, 16)
```

<a id="sym-449927"></a>

## Electra::LexFromStringHex64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 12 · function

```
void Electra::LexFromStringHex64(int64 & OutValue,const TCHAR * Buffer)
```

AST · строки 12–12

```
12 Записывает в OutValue значение FCString::Strtoi64(Buffer, nullptr, 16)
```

<a id="sym-449928"></a>

## Electra::LexFromStringHexU64

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 13 · function

```
void Electra::LexFromStringHexU64(uint64 & OutValue,const TCHAR * Buffer)
```

AST · строки 13–13

```
13 Записывает в OutValue значение FCString::Strtoui64(Buffer, nullptr, 16)
```

<a id="sym-449929"></a>

## Electra::StringHelpers::ISO_8859_1_ToFString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 17 · prototype

```
FString Electra::StringHelpers::ISO_8859_1_ToFString(const uint8 * InStringToConvert,int32 InNumCharsToConvert=-1)
```

[Разбор связанной реализации](symbols-0450.md#sym-449305)

<a id="sym-449930"></a>

## Electra::StringHelpers::FindFirstOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 19 · prototype

```
int32 Electra::StringHelpers::FindFirstOf(const FString & InString,const FString & SplitAt,int32 FirstPos=0)
```

[Разбор связанной реализации](symbols-0450.md#sym-449306)

<a id="sym-449931"></a>

## Electra::StringHelpers::FindFirstNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 21 · prototype

```
int32 Electra::StringHelpers::FindFirstNotOf(const FString & InString,const FString & InNotOfChars,int32 FirstPos=0)
```

[Разбор связанной реализации](symbols-0450.md#sym-449307)

<a id="sym-449932"></a>

## Electra::StringHelpers::FindLastNotOf

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 23 · prototype

```
int32 Electra::StringHelpers::FindLastNotOf(const FString & InString,const FString & InNotOfChars,int32 StartPos=MAX_int32)
```

[Разбор связанной реализации](symbols-0450.md#sym-449308)

<a id="sym-449933"></a>

## Electra::StringHelpers::SplitByDelimiter

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 25 · prototype

```
void Electra::StringHelpers::SplitByDelimiter(TArray<FString> & OutSplits,const FString & InString,const FString & SplitAt)
```

[Разбор связанной реализации](symbols-0450.md#sym-449309)

<a id="sym-449934"></a>

## Electra::StringHelpers::StringEquals

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 27 · prototype

```
bool Electra::StringHelpers::StringEquals(const TCHAR * const s1,const TCHAR * const s2)
```

[Разбор связанной реализации](symbols-0450.md#sym-449310)

<a id="sym-449935"></a>

## Electra::StringHelpers::StringStartsWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 29 · prototype

```
bool Electra::StringHelpers::StringStartsWith(const TCHAR * const s1,const TCHAR * const s2,SIZE_T n)
```

[Разбор связанной реализации](symbols-0450.md#sym-449311)

<a id="sym-449936"></a>

## Electra::StringHelpers::StringToArray

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 31 · prototype

```
void Electra::StringHelpers::StringToArray(TArray<uint8> & OutArray,const FString & InString)
```

[Разбор связанной реализации](symbols-0450.md#sym-449312)

<a id="sym-449937"></a>

## Electra::StringHelpers::ArrayToString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 33 · prototype

```
FString Electra::StringHelpers::ArrayToString(const TArray<uint8> & InArray)
```

[Разбор связанной реализации](symbols-0450.md#sym-449313)

<a id="sym-449938"></a>

## Electra::StringHelpers::ArrayToString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 35 · prototype

```
bool Electra::StringHelpers::ArrayToString(FString & OutString,const TConstArrayView<const uint8> & InArray)
```

[Разбор связанной реализации](symbols-0450.md#sym-449314)

<a id="sym-449939"></a>

## Electra::StringHelpers::GetLongestCommonPrefix

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 37 · prototype

```
FString Electra::StringHelpers::GetLongestCommonPrefix(TArray<FString> & InOutTempArrayOfInputs)
```

[Разбор связанной реализации](symbols-0450.md#sym-449315)

<a id="sym-449940"></a>

## Electra::StringHelpers::FStringIterator::FStringIterator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 46 · function

```
Electra::StringHelpers::FStringIterator::FStringIterator(const FString & InString,int32 StartIndex=0)
```

AST · строки 46–50

```
47 Инициализирует — : StringToIterate(InString) , Index(StartIndex)
49 Пустое тело функции.
```

<a id="sym-449941"></a>

## Electra::StringHelpers::FStringIterator::operator ++

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 53 · function

```
FStringIterator & Electra::StringHelpers::FStringIterator::operator ++()
```

Границы Ctags · строки 53–57

```
55 Операция — ++Index
56 Возвращает *this
```

<a id="sym-449942"></a>

## Electra::StringHelpers::FStringIterator::operator ++

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 58 · function

```
FStringIterator Electra::StringHelpers::FStringIterator::operator ++(int)
```

AST · строки 58–63

```
60 Объявляет — FStringIterator Tmp(*this);
61 Операция — ++Index
62 Возвращает Tmp
```

<a id="sym-449943"></a>

## Electra::StringHelpers::FStringIterator::operator --

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 66 · function

```
FStringIterator & Electra::StringHelpers::FStringIterator::operator --()
```

Границы Ctags · строки 66–70

```
68 Операция — --Index
69 Возвращает *this
```

<a id="sym-449944"></a>

## Electra::StringHelpers::FStringIterator::operator --

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 71 · function

```
FStringIterator Electra::StringHelpers::FStringIterator::operator --(int)
```

AST · строки 71–76

```
73 Объявляет — FStringIterator Tmp(*this);
74 Операция — --Index
75 Возвращает Tmp
```

<a id="sym-449945"></a>

## Electra::StringHelpers::FStringIterator::operator +=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 79 · function

```
FStringIterator & Electra::StringHelpers::FStringIterator::operator +=(int32 Offset)
```

Границы Ctags · строки 79–83

```
81 Обновляет Index операцией += с Offset
82 Возвращает *this
```

<a id="sym-449946"></a>

## Electra::StringHelpers::FStringIterator::operator +

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 85 · function

```
FStringIterator Electra::StringHelpers::FStringIterator::operator +(int32 Offset) const
```

AST · строки 85–89

```
87 Объявляет — FStringIterator Tmp(*this);
88 Возвращает Tmp += Offset
```

<a id="sym-449947"></a>

## Electra::StringHelpers::FStringIterator::operator -=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 91 · function

```
FStringIterator & Electra::StringHelpers::FStringIterator::operator -=(int32 Offset)
```

Границы Ctags · строки 91–94

```
93 Возвращает *this += -Offset
```

<a id="sym-449948"></a>

## Electra::StringHelpers::FStringIterator::operator -

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 96 · function

```
FStringIterator Electra::StringHelpers::FStringIterator::operator -(int32 Offset) const
```

AST · строки 96–100

```
98 Объявляет — FStringIterator Tmp(*this);
99 Возвращает Tmp -= Offset
```

<a id="sym-449949"></a>

## Electra::StringHelpers::FStringIterator::operator *

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 102 · function

```
const TCHAR & Electra::StringHelpers::FStringIterator::operator *() const
```

Возвращает результат индексирования StringToIterate значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StringToIterate.

Границы Ctags · строки 102–105

```
104 Возвращает StringToIterate[Index]
```

<a id="sym-449950"></a>

## Electra::StringHelpers::FStringIterator::operator ->

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 107 · function

```
const TCHAR * Electra::StringHelpers::FStringIterator::operator ->() const
```

AST · строки 107–110

```
109 Возвращает &StringToIterate[Index]
```

<a id="sym-449951"></a>

## Electra::StringHelpers::FStringIterator::operator bool

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 113 · function

```
Electra::StringHelpers::FStringIterator::operator bool() const
```

Границы Ctags · строки 113–116

```
115 Возвращает Index >= 0 && Index < StringToIterate.Len()
```

<a id="sym-449952"></a>

## Electra::StringHelpers::FStringIterator::GetRemainder

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 118 · function

```
const TCHAR * Electra::StringHelpers::FStringIterator::GetRemainder() const
```

AST · строки 118–121

```
120 Возвращает &StringToIterate[Index]
```

<a id="sym-449953"></a>

## Electra::StringHelpers::FStringIterator::GetRemainingLength

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 123 · function

```
int32 Electra::StringHelpers::FStringIterator::GetRemainingLength() const
```

AST · строки 123–126

```
125 Возвращает StringToIterate.Len() - Index
```

<a id="sym-449954"></a>

## Electra::StringHelpers::FStringIterator::GetIndex

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 129 · function

```
int32 Electra::StringHelpers::FStringIterator::GetIndex() const
```

AST · строки 129–132

```
131 Возвращает Index
```

<a id="sym-449955"></a>

## Electra::StringHelpers::FStringIterator::Reset

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 135 · function

```
void Electra::StringHelpers::FStringIterator::Reset()
```

Выполняет присваивание Index из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в Index значение 0
```

<a id="sym-449956"></a>

## Electra::StringHelpers::FStringIterator::SetToEnd

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 141 · function

```
void Electra::StringHelpers::FStringIterator::SetToEnd()
```

AST · строки 141–144

```
143 Записывает в Index значение StringToIterate.Len()
```

<a id="sym-449957"></a>

## Electra::StringHelpers::operator ==

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 146 · function

```
bool Electra::StringHelpers::operator ==(const FStringIterator & Lhs,const FStringIterator & Rhs)
```

AST · строки 146–146

```
146 Возвращает &Lhs.StringToIterate == &Rhs.StringToIterate && Lhs.Index == Rhs.Index
```

<a id="sym-449958"></a>

## Electra::StringHelpers::operator !=

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/StringHelpers.h, строка 147 · function

```
bool Electra::StringHelpers::operator !=(const FStringIterator & Lhs,const FStringIterator & Rhs)
```

AST · строки 147–147

```
147 Возвращает &Lhs.StringToIterate != &Rhs.StringToIterate || Lhs.Index != Rhs.Index
```

<a id="sym-449959"></a>

## Electra::ISO8601::ParseDateTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 14 · prototype

```
bool Electra::ISO8601::ParseDateTime(FTimeValue & OutTimeValue,const FString & DateTime)
```

[Разбор связанной реализации](symbols-0450.md#sym-449327)

<a id="sym-449960"></a>

## Electra::ISO8601::ParseDuration

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 15 · prototype

```
bool Electra::ISO8601::ParseDuration(FTimeValue & OutTimeValue,const TCHAR * InDuration)
```

[Разбор связанной реализации](symbols-0450.md#sym-449328)

<a id="sym-449961"></a>

## Electra::RFC7231::ParseDateTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 20 · prototype

```
bool Electra::RFC7231::ParseDateTime(FTimeValue & OutTimeValue,const FString & DateTime)
```

[Разбор связанной реализации](symbols-0450.md#sym-449329)

<a id="sym-449962"></a>

## Electra::RFC2326::ParseNPTTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 25 · prototype

```
bool Electra::RFC2326::ParseNPTTime(FTimeValue & OutTimeValue,const FString & NPTtime)
```

[Разбор связанной реализации](symbols-0450.md#sym-449330)

<a id="sym-449963"></a>

## Electra::UnixEpoch::ParseFloatString

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 30 · prototype

```
bool Electra::UnixEpoch::ParseFloatString(FTimeValue & OutTimeValue,const FString & Seconds)
```

[Разбор связанной реализации](symbols-0450.md#sym-449331)

<a id="sym-449964"></a>

## Electra::RFC5905::ParseNTPTime

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/TimeUtilities.h, строка 35 · prototype

```
bool Electra::RFC5905::ParseNTPTime(FTimeValue & OutTimeValue,uint64 NtpTimestampFormat)
```

[Разбор связанной реализации](symbols-0450.md#sym-449332)

<a id="sym-449965"></a>

## Electra::FURL_RFC3986::Parse

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 20 · prototype

```
UE_API bool Electra::FURL_RFC3986::Parse(const FString & InURL)
```

[Разбор связанной реализации](symbols-0450.md#sym-449336)

Комментарий исходника

```
Parses the given URL.
```

<a id="sym-449966"></a>

## Electra::FURL_RFC3986::GetScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 22 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetScheme() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449343)

Комментарий исходника

```
Returns the scheme, if present. Does not include the :// sequence.
```

<a id="sym-449967"></a>

## Electra::FURL_RFC3986::GetHost

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 24 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetHost() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449344)

Комментарий исходника

```
Returns the host, if present.
```

<a id="sym-449968"></a>

## Electra::FURL_RFC3986::GetPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 26 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetPort() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449345)

Комментарий исходника

```
Returns the port, if present.
```

<a id="sym-449969"></a>

## Electra::FURL_RFC3986::GetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 28 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetPath() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449346)

Комментарий исходника

```
Returns the path. Escape sequences will already be decoded.
```

<a id="sym-449970"></a>

## Electra::FURL_RFC3986::GetQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 30 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetQuery() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449347)

Комментарий исходника

```
Returns the entire query string, if any, without the leading '?'. Escape sequences will still be present!
```

<a id="sym-449971"></a>

## Electra::FURL_RFC3986::GetFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 32 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetFragment() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449348)

Комментарий исходника

```
Returns the fragment, if any, without the leading '#'. Escape sequences will already be decoded.
```

<a id="sym-449972"></a>

## Electra::FURL_RFC3986::Get

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 34 · prototype

```
UE_API FString Electra::FURL_RFC3986::Get(bool bIncludeQuery=true,bool bIncludeFragment=true)
```

[Разбор связанной реализации](symbols-0450.md#sym-449349)

Комментарий исходника

```
Returns the full URL with or without query and fragment parts. Characters will be escaped if necessary.
```

<a id="sym-449973"></a>

## Electra::FURL_RFC3986::GetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 36 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetPath(bool bIncludeQuery,bool bIncludeFragment)
```

[Разбор связанной реализации](symbols-0450.md#sym-449350)

Комментарий исходника

```
Returns the path (no scheme or host) with or without query and fragment parts. Characters will be escaped if necessary.
```

<a id="sym-449974"></a>

## Electra::FURL_RFC3986::IsAbsolute

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 38 · prototype

```
UE_API bool Electra::FURL_RFC3986::IsAbsolute() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449356)

Комментарий исходника

```
Returns whether or not this URL is absolute (the scheme not being empty).
```

<a id="sym-449975"></a>

## Electra::FURL_RFC3986::GetPathComponents

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 40 · prototype

```
UE_API bool Electra::FURL_RFC3986::GetPathComponents(TArray<FString> & OutPathComponents) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449357)

Комментарий исходника

```
Returns the path as individual components. Like GetPath() the components will have escape sequences already decoded.
```

<a id="sym-449976"></a>

## Electra::FURL_RFC3986::GetLastPathComponent

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 42 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetLastPathComponent() const
```

[Разбор связанной реализации](symbols-0450.md#sym-449358)

Комментарий исходника

```
Returns the last path component (the "filename").
```

<a id="sym-449977"></a>

## Electra::FURL_RFC3986::ResolveWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 44 · prototype

```
UE_API void Electra::FURL_RFC3986::ResolveWith(const FURL_RFC3986 & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449378)

Комментарий исходника

```
Resolves the given (relative) URL against this one, which will be modified.
```

<a id="sym-449978"></a>

## Electra::FURL_RFC3986::ResolveWith

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 46 · prototype

```
UE_API FURL_RFC3986 & Electra::FURL_RFC3986::ResolveWith(const FString & InChildURL)
```

[Разбор связанной реализации](symbols-0450.md#sym-449376)

Комментарий исходника

```
Resolves a relative URL against this one.
```

<a id="sym-449979"></a>

## Electra::FURL_RFC3986::ResolveAgainst

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 48 · prototype

```
UE_API FURL_RFC3986 & Electra::FURL_RFC3986::ResolveAgainst(const FString & InParentURL)
```

[Разбор связанной реализации](symbols-0450.md#sym-449377)

Комментарий исходника

```
Resolves this URL (which should be relative) against the specified URL.
```

<a id="sym-449980"></a>

## Electra::FURL_RFC3986::MakeRelativePath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 51 · prototype

```
UE_API bool Electra::FURL_RFC3986::MakeRelativePath(FString & OutRelativePath,const FString & InAbsoluteURLToMakeRelativeToThis) const
```

[Разбор связанной реализации](symbols-0450.md#sym-449382)

Комментарий исходника

```
Attempts to make an absolute URL relative to this one.
```

<a id="sym-449981"></a>

## Electra::FURL_RFC3986::SetScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 53 · prototype

```
UE_API void Electra::FURL_RFC3986::SetScheme(const FString & InNewScheme)
```

[Разбор связанной реализации](symbols-0450.md#sym-449337)

<a id="sym-449982"></a>

## Electra::FURL_RFC3986::SetHost

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 54 · prototype

```
UE_API void Electra::FURL_RFC3986::SetHost(const FString & InNewHost)
```

[Разбор связанной реализации](symbols-0450.md#sym-449338)

<a id="sym-449983"></a>

## Electra::FURL_RFC3986::SetPort

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 55 · prototype

```
UE_API void Electra::FURL_RFC3986::SetPort(const FString & InNewPort)
```

[Разбор связанной реализации](symbols-0450.md#sym-449339)

<a id="sym-449984"></a>

## Electra::FURL_RFC3986::SetPath

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 56 · prototype

```
UE_API void Electra::FURL_RFC3986::SetPath(const FString & InNewPath)
```

[Разбор связанной реализации](symbols-0450.md#sym-449340)

<a id="sym-449985"></a>

## Electra::FURL_RFC3986::SetQuery

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 57 · prototype

```
UE_API void Electra::FURL_RFC3986::SetQuery(const FString & InNewQuery)
```

[Разбор связанной реализации](symbols-0450.md#sym-449341)

<a id="sym-449986"></a>

## Electra::FURL_RFC3986::SetFragment

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 58 · prototype

```
UE_API void Electra::FURL_RFC3986::SetFragment(const FString & InNewFragment)
```

[Разбор связанной реализации](symbols-0450.md#sym-449342)

<a id="sym-449987"></a>

## Electra::FURL_RFC3986::HasSameOriginAs

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 61 · prototype

```
UE_API bool Electra::FURL_RFC3986::HasSameOriginAs(const FURL_RFC3986 & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449360)

Комментарий исходника

```
Returns if this URL has the same origin as another one as per RFC 6454.
```

<a id="sym-449988"></a>

## Electra::FURL_RFC3986::GetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 69 · prototype

```
UE_API void Electra::FURL_RFC3986::GetQueryParams(TArray<FQueryParam> & OutQueryParams,bool bPerformUrlDecoding,bool bSameNameReplacesValue=true)
```

[Разбор связанной реализации](symbols-0450.md#sym-449352)

Комментарий исходника

```
Returns the query parameters as a list of name/value pairs.
```

<a id="sym-449989"></a>

## Electra::FURL_RFC3986::GetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 72 · prototype

```
UE_API void Electra::FURL_RFC3986::GetQueryParams(TArray<FQueryParam> & OutQueryParams,const FString & InQueryParameters,bool bPerformUrlDecoding,bool bSameNameReplacesValue=true)
```

[Разбор связанной реализации](symbols-0450.md#sym-449351)

Комментарий исходника

```
Returns the given query parameter string as a list of name/value pairs.
The parameter string MUST NOT start with a '?'.
```

<a id="sym-449990"></a>

## Electra::FURL_RFC3986::SetQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 75 · prototype

```
UE_API void Electra::FURL_RFC3986::SetQueryParams(const TArray<FQueryParam> & InQueryParams)
```

[Разбор связанной реализации](symbols-0450.md#sym-449353)

Комментарий исходника

```
Replaces query parameters in the URL.
```

<a id="sym-449991"></a>

## Electra::FURL_RFC3986::AddOrUpdateQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 78 · prototype

```
UE_API void Electra::FURL_RFC3986::AddOrUpdateQueryParams(const TArray<FQueryParam> & InQueryParams)
```

[Разбор связанной реализации](symbols-0450.md#sym-449354)

Комментарий исходника

```
Updates existing parameters with new value or adds new parameters.
```

<a id="sym-449992"></a>

## Electra::FURL_RFC3986::AddOrUpdateQueryParams

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 79 · prototype

```
UE_API void Electra::FURL_RFC3986::AddOrUpdateQueryParams(const FString & InQueryParameters)
```

[Разбор связанной реализации](symbols-0450.md#sym-449355)

<a id="sym-449993"></a>

## Electra::FURL_RFC3986::UrlDecode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 82 · prototype

```
UE_API bool Electra::FURL_RFC3986::UrlDecode(FString & OutResult,const FString & InUrlToDecode)
```

[Разбор связанной реализации](symbols-0450.md#sym-449367)

Комментарий исходника

```
Decodes %XX escaped sequences into their original characters. Appends to the output. Hence in and out must not be the same.
```

<a id="sym-449994"></a>

## Electra::FURL_RFC3986::UrlEncode

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 86 · prototype

```
UE_API bool Electra::FURL_RFC3986::UrlEncode(FString & OutResult,const FString & InUrlToEncode,const FString & InCharsToKeep)
```

[Разбор связанной реализации](symbols-0450.md#sym-449370)

Комментарий исходника

```
Encodes characters not permitted in a URL into %XX escaped sequences. Appends to the output. Hence in and out must not be the same.
A list of characters that should NOT be escaped, even if they normally would, can be passed. These characters must be strictly ASCII
characters only. This is useful to prevent '/' path delimiters to be escaped if the string to be encoded represents a path.
```

<a id="sym-449995"></a>

## Electra::FURL_RFC3986::GetStandardPortForScheme

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 89 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetStandardPortForScheme(const FString & InScheme,bool bIgnoreCase=true)
```

[Разбор связанной реализации](symbols-0450.md#sym-449373)

Комментарий исходника

```
Returns the standard port for the given scheme. An empty string is returned if none is known.
```

<a id="sym-449996"></a>

## Electra::FURL_RFC3986::GetUrlEncodeSubDelimsChars

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 93 · prototype

```
UE_API FString Electra::FURL_RFC3986::GetUrlEncodeSubDelimsChars()
```

[Разбор связанной реализации](symbols-0450.md#sym-449374)

Комментарий исходника

```
Returns a string containing the "sub-delims" chars that are permitted in the query string that do not
need to be escaped.
```

<a id="sym-449997"></a>

## Electra::FURL_RFC3986::GetPathComponents

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 106 · prototype

```
void Electra::FURL_RFC3986::GetPathComponents(TArray<FString> & OutPathComponents,const FString & InPath)
```

[Разбор связанной реализации](symbols-0450.md#sym-449375)

<a id="sym-449998"></a>

## Electra::FURL_RFC3986::Empty

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 108 · prototype

```
void Electra::FURL_RFC3986::Empty()
```

[Разбор связанной реализации](symbols-0450.md#sym-449334)

<a id="sym-449999"></a>

## Electra::FURL_RFC3986::Swap

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 109 · prototype

```
void Electra::FURL_RFC3986::Swap(FURL_RFC3986 & Other)
```

[Разбор связанной реализации](symbols-0450.md#sym-449335)

<a id="sym-450000"></a>

## Electra::FURL_RFC3986::IsColonSeparator

Plugins/Media/ElectraUtil/Source/ElectraBase/Public/Utilities/URLParser.h, строка 110 · function

```
bool Electra::FURL_RFC3986::IsColonSeparator(TCHAR c)
```

AST · строки 110–111

```
111 Возвращает c == TCHAR(':')
```

