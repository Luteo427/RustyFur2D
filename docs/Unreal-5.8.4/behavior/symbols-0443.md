# Записи 442001–443000

[По модулям](README.md) · [Предыдущий том](symbols-0442.md) · [Следующий том](symbols-0444.md)

<a id="sym-442001"></a>

## Electra::FMP4StaticDataReader::HaveParseData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 25 · function

```
bool Electra::FMP4StaticDataReader::HaveParseData() const
```

Возвращает результат ResponseBuffer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает ResponseBuffer.IsValid()
```

<a id="sym-442002"></a>

## Electra::FMP4StaticDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 33 · function

```
int64 Electra::FMP4StaticDataReader::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

AST · строки 33–45

```
35 Если (ResponseBuffer.IsValid() && NumBytesToRead <= DataSize - CurrentOffset)
37   Если (IntoBuffer)
39     Вызывает FMemory::Memcpy(IntoBuffer, Data+CurrentOffset, NumBytesToRead)
41   Обновляет CurrentOffset операцией += с NumBytesToRead
42   Возвращает NumBytesToRead
44 Возвращает -1
```

<a id="sym-442003"></a>

## Electra::FMP4StaticDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 46 · function

```
bool Electra::FMP4StaticDataReader::HasReachedEOF() const
```

AST · строки 46–49

```
48 Возвращает ResponseBuffer.IsValid() ? ResponseBuffer->GetEOD() && CurrentOffset >= DataSize : true
```

<a id="sym-442004"></a>

## Electra::FMP4StaticDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 50 · function

```
bool Electra::FMP4StaticDataReader::HasReadBeenAborted() const
```

AST · строки 50–53

```
52 Возвращает ResponseBuffer.IsValid() ? ResponseBuffer->WasAborted() : true
```

<a id="sym-442005"></a>

## Electra::FMP4StaticDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 54 · function

```
int64 Electra::FMP4StaticDataReader::GetCurrentOffset() const
```

AST · строки 54–57

```
56 Возвращает CurrentOffset
```

<a id="sym-442006"></a>

## Electra::FMP4StaticDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 58 · function

```
int64 Electra::FMP4StaticDataReader::GetTotalSize() const
```

AST · строки 58–62

```
60 Вызывает check(!"this should not be called")
61 Возвращает -1
```

<a id="sym-442007"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraMKVParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-442008"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraMKVParser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-442009"></a>

## Electra::IMKVFetcher::~IMKVFetcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 45 · function

```
Electra::IMKVFetcher::~IMKVFetcher()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-442010"></a>

## Electra::IMKVFetcher::FetchAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 47 · prototype

```
bool Electra::IMKVFetcher::FetchAtEOS()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442011"></a>

## Electra::IMKVFetcher::FetchCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 48 · prototype

```
int64 Electra::IMKVFetcher::FetchCurrentOffset()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442012"></a>

## Electra::IMKVFetcher::FetchElementID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 49 · prototype

```
bool Electra::IMKVFetcher::FetchElementID(uint32 & OutID)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442013"></a>

## Electra::IMKVFetcher::FetchElementLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 50 · prototype

```
bool Electra::IMKVFetcher::FetchElementLength(int64 & OutVal)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442014"></a>

## Electra::IMKVFetcher::FetchSkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 51 · prototype

```
bool Electra::IMKVFetcher::FetchSkipOver(int64 InNumToSkip)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442015"></a>

## Electra::IMKVFetcher::FetchUInt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 52 · prototype

```
bool Electra::IMKVFetcher::FetchUInt(uint64 & OutVal,int64 InNumBytes,uint64 InDefaultValue)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442016"></a>

## Electra::IMKVFetcher::FetchFloat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 53 · prototype

```
bool Electra::IMKVFetcher::FetchFloat(double & OutVal,int64 InNumBytes,double InDefaultValue)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442017"></a>

## Electra::IMKVFetcher::FetchByteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 54 · prototype

```
bool Electra::IMKVFetcher::FetchByteArray(TArray<uint8> & OutVal,int64 InNumBytes)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442018"></a>

## Electra::IMKVFetcher::FetchSeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 55 · prototype

```
bool Electra::IMKVFetcher::FetchSeekTo(int64 InAbsolutePosition)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442019"></a>

## Electra::IMKVElementReader::LastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 63 · prototype

```
FErrorDetail Electra::IMKVElementReader::LastError() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442020"></a>

## Electra::IMKVElementReader::CurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 64 · prototype

```
int64 Electra::IMKVElementReader::CurrentOffset() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442021"></a>

## Electra::IMKVElementReader::Prefetch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 65 · prototype

```
bool Electra::IMKVElementReader::Prefetch(int64 NumBytes)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442022"></a>

## Electra::IMKVElementReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 66 · prototype

```
bool Electra::IMKVElementReader::Read(uint8 & OutValue)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442023"></a>

## Electra::IMKVElementReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 67 · prototype

```
bool Electra::IMKVElementReader::Read(uint16 & OutValue)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442024"></a>

## Electra::IMKVElementReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 68 · prototype

```
bool Electra::IMKVElementReader::Read(uint32 & OutValue)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442025"></a>

## Electra::IMKVElementReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 69 · prototype

```
bool Electra::IMKVElementReader::Read(uint64 & OutValue)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442026"></a>

## Electra::IMKVElementReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 70 · prototype

```
bool Electra::IMKVElementReader::Read(TArray<uint8> & OutValue,int64 NumBytes)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442027"></a>

## Electra::IMKVElementReader::Skip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 71 · prototype

```
bool Electra::IMKVElementReader::Skip(int64 NumBytes)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442028"></a>

## Electra::FMKVEBMLReader::FMKVEBMLReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 77 · function

```
Electra::FMKVEBMLReader::FMKVEBMLReader(IMKVElementReader * InReader)
```

AST · строки 77–77

```
77 Инициализирует — : Reader(InReader)
77 Пустое тело функции.
```

<a id="sym-442029"></a>

## Electra::FMKVEBMLReader::ReadSVINT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 79 · function

```
int32 Electra::FMKVEBMLReader::ReadSVINT(int64 & OutVINT)
```

AST · строки 79–91

```
81 Объявляет — uint64 vint;
82 Объявляет — int32 nbits = ReadVINT(vint);
83 Если (nbits <= 0)
85   Записывает в OutVINT значение 0
86   Возвращает nbits
88 Объявляет — int32 nb = (nbits + 7) / 8;
89 Записывает в OutVINT значение vint - ((1LL << (7 * ((nbits + 7) / 8) - 1)) - 1)
90 Возвращает nbits
```

<a id="sym-442030"></a>

## Electra::FMKVEBMLReader::ReadVINT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 92 · function

```
int32 Electra::FMKVEBMLReader::ReadVINT(uint64 & OutVINT)
```

AST · строки 92–124

```
94 Объявляет — uint64 vint = 0;
95 Объявляет — uint8 nb;
96 Если (!Reader->Read(nb))
98   Записывает в LastError значение Reader->LastError()
99   Записывает в OutVINT значение 0
100   Возвращает -1
103 Если (nb == 0)
105   Вызывает LastError.SetError(UEMEDIA_ERROR_FORMAT_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Invalid VINT value starting with 0 at offset %lld"), (long long int)Reader->CurrentOffset()))
106   Записывает в OutVINT значение 0
107   Возвращает -1
109 Объявляет — int32 lz = kLeadingZeroTable8bit[nb];
110 Объявляет — int32 numBits = 7-lz + 8*lz;
111 Записывает в vint значение nb & (0x7f >> lz)
112 Цикл — for(; lz; --lz)
114   Если (!Reader->Read(nb))
116     Записывает в LastError значение Reader->LastError()
117     Записывает в OutVINT значение 0
118     Возвращает -1
120   Записывает в vint значение (vint << 8) | nb
122 Записывает в OutVINT значение vint
123 Возвращает numBits
```

<a id="sym-442031"></a>

## Electra::FMKVEBMLReader::ReadElementLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 125 · function

```
bool Electra::FMKVEBMLReader::ReadElementLength(int64 & OutLength)
```

AST · строки 125–147

```
127 Объявляет — uint64 vint;
128 Объявляет — int32 nb = ReadVINT(vint);
129 Если (nb > 0)
132   Если (vint == (1ULL << nb)-1)
134     Записывает в OutLength значение TNumericLimits<int64>::Max()
137     Возвращает true
139   Иначе
141     Записывает в OutLength значение (int64)vint
143   Возвращает true
145 Записывает в OutLength значение -1
146 Возвращает false
```

<a id="sym-442032"></a>

## Electra::FMKVEBMLReader::ReadElementID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 148 · function

```
bool Electra::FMKVEBMLReader::ReadElementID(uint32 & OutElementID)
```

AST · строки 148–160

```
150 Объявляет — uint64 vint;
151 Объявляет — int32 nb = ReadVINT(vint);
152 Если (nb > 0)
154   Записывает в OutElementID значение (uint32)vint
155   Обновляет OutElementID операцией |= с 1U << nb
156   Возвращает true
158 Записывает в OutElementID значение 0
159 Возвращает false
```

<a id="sym-442033"></a>

## Electra::FMKVEBMLReader::ReadEBMLuint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 161 · function

```
bool Electra::FMKVEBMLReader::ReadEBMLuint(uint64 & OutValue,int64 InElementLen,uint64 InDefaultValue)
```

AST · строки 161–181

```
163 Если (InElementLen == 0)
165   Записывает в OutValue значение InDefaultValue
166   Возвращает true
168 Записывает в OutValue значение 0
169 Вызывает Reader->Prefetch(InElementLen)
170 Цикл — for(int64 i=0; i<InElementLen; ++i)
172   Объявляет — uint8 b;
173   Если (!Reader->Read(b))
175     Записывает в LastError значение Reader->LastError()
176     Возвращает false
178   Записывает в OutValue значение (OutValue << 8) | b
180 Возвращает true
```

<a id="sym-442034"></a>

## Electra::FMKVEBMLReader::ReadEBMLint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 182 · function

```
bool Electra::FMKVEBMLReader::ReadEBMLint(int64 & OutValue,int64 InElementLen,int64 InDefaultValue)
```

AST · строки 182–204

```
184 Если (InElementLen == 0)
186   Записывает в OutValue значение InDefaultValue
187   Возвращает true
189 Записывает в OutValue значение 0
190 Вызывает Reader->Prefetch(InElementLen)
191 Цикл — for(int64 i=0; i<InElementLen; ++i)
193   Объявляет — uint8 b;
194   Если (!Reader->Read(b))
196     Записывает в LastError значение Reader->LastError()
197     Возвращает false
199   Записывает в OutValue значение (OutValue << 8) | b
201 Объявляет — int32 shift = 64 - InElementLen * 8;
202 Записывает в OutValue значение (OutValue << shift) >> shift
203 Возвращает true
```

<a id="sym-442035"></a>

## Electra::FMKVEBMLReader::ReadEBMLfloat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 205 · function

```
bool Electra::FMKVEBMLReader::ReadEBMLfloat(double & OutValue,int64 InElementLen,double InDefaultValue)
```

AST · строки 205–244

```
207 Если (InElementLen == 0)
209   Записывает в OutValue значение InDefaultValue
210   Возвращает true
212 Иначе
212   Если (InElementLen == 4)
214     Объявляет — union UF32 { float f; uint32 u; } uf32;
219     Если (!Reader->Read(uf32.u))
221       Записывает в LastError значение Reader->LastError()
222       Возвращает false
224     Записывает в OutValue значение uf32.f
225     Возвращает true
227   Иначе
227     Если (InElementLen == 8)
229       Объявляет — union UF64 { double d; uint64 u; } uf64;
234       Если (!Reader->Read(uf64.u))
236         Записывает в LastError значение Reader->LastError()
237         Возвращает false
239       Записывает в OutValue значение uf64.d
240       Возвращает true
242 Вызывает LastError.SetError(UEMEDIA_ERROR_FORMAT_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Unsupported size of floating point value at offset %lld"), (long long int)Reader->CurrentOffset()))
243 Возвращает false
```

<a id="sym-442036"></a>

## Electra::FMKVEBMLReader::ReadEBMLbyteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 245 · function

```
bool Electra::FMKVEBMLReader::ReadEBMLbyteArray(TArray<uint8> & OutValue,int64 InElementLen)
```

AST · строки 245–252

```
247 Если (InElementLen == 0)
249   Возвращает true
251 Возвращает Reader->Read(OutValue, InElementLen)
```

<a id="sym-442037"></a>

## Electra::FMKVEBMLReader::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 253 · function

```
FErrorDetail Electra::FMKVEBMLReader::GetError() const
```

AST · строки 253–254

```
254 Возвращает LastError
```

<a id="sym-442038"></a>

## Electra::FBufferedMKVReader::FBufferedMKVReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 275 · function

```
Electra::FBufferedMKVReader::FBufferedMKVReader(IDataProvider * InDataProvider)
```

AST · строки 275–275

```
275 Инициализирует — : FBufferedDataReader(InDataProvider), FMKVEBMLReader(this)
275 Пустое тело функции.
```

<a id="sym-442039"></a>

## Electra::FBufferedMKVReader::~FBufferedMKVReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 276 · function

```
Electra::FBufferedMKVReader::~FBufferedMKVReader()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-442040"></a>

## Electra::FBufferedMKVReader::FetchAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 278 · function

```
bool Electra::FBufferedMKVReader::FetchAtEOS()
```

Возвращает результат IsAtEOS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–279

```
279 Возвращает IsAtEOS()
```

<a id="sym-442041"></a>

## Electra::FBufferedMKVReader::FetchCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 280 · function

```
int64 Electra::FBufferedMKVReader::FetchCurrentOffset()
```

Возвращает результат CurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–281

```
281 Возвращает CurrentOffset()
```

<a id="sym-442042"></a>

## Electra::FBufferedMKVReader::FetchElementID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 282 · function

```
bool Electra::FBufferedMKVReader::FetchElementID(uint32 & OutID)
```

Возвращает результат ReadElementID с аргументами OutID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–283

```
283 Возвращает ReadElementID(OutID)
```

<a id="sym-442043"></a>

## Electra::FBufferedMKVReader::FetchElementLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 284 · function

```
bool Electra::FBufferedMKVReader::FetchElementLength(int64 & OutVal)
```

Возвращает результат ReadElementLength с аргументами OutVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–285

```
285 Возвращает ReadElementLength(OutVal)
```

<a id="sym-442044"></a>

## Electra::FBufferedMKVReader::FetchSkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 286 · function

```
bool Electra::FBufferedMKVReader::FetchSkipOver(int64 InNumToSkip)
```

Возвращает результат SkipOver с аргументами InNumToSkip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–287

```
287 Возвращает SkipOver(InNumToSkip)
```

<a id="sym-442045"></a>

## Electra::FBufferedMKVReader::FetchUInt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 288 · function

```
bool Electra::FBufferedMKVReader::FetchUInt(uint64 & OutVal,int64 InNumBytes,uint64 InDefaultValue)
```

Возвращает результат ReadEBMLuint с аргументами OutVal, InNumBytes, InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–289

```
289 Возвращает ReadEBMLuint(OutVal, InNumBytes, InDefaultValue)
```

<a id="sym-442046"></a>

## Electra::FBufferedMKVReader::FetchFloat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 290 · function

```
bool Electra::FBufferedMKVReader::FetchFloat(double & OutVal,int64 InNumBytes,double InDefaultValue)
```

Возвращает результат ReadEBMLfloat с аргументами OutVal, InNumBytes, InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–291

```
291 Возвращает ReadEBMLfloat(OutVal, InNumBytes, InDefaultValue)
```

<a id="sym-442047"></a>

## Electra::FBufferedMKVReader::FetchByteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 292 · function

```
bool Electra::FBufferedMKVReader::FetchByteArray(TArray<uint8> & OutVal,int64 InNumBytes)
```

Возвращает результат ReadEBMLbyteArray с аргументами OutVal, InNumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–293

```
293 Возвращает ReadEBMLbyteArray(OutVal, InNumBytes)
```

<a id="sym-442048"></a>

## Electra::FBufferedMKVReader::FetchSeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 294 · function

```
bool Electra::FBufferedMKVReader::FetchSeekTo(int64 InAbsolutePosition)
```

Возвращает результат SeekTo с аргументами InAbsolutePosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–295

```
295 Возвращает SeekTo(InAbsolutePosition)
```

<a id="sym-442049"></a>

## Electra::FBufferedMKVReader::LastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 298 · function

```
FErrorDetail Electra::FBufferedMKVReader::LastError() const
```

Возвращает результат FBufferedDataReader::GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает FBufferedDataReader::GetLastError()
```

<a id="sym-442050"></a>

## Electra::FBufferedMKVReader::CurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 299 · function

```
int64 Electra::FBufferedMKVReader::CurrentOffset() const
```

Возвращает результат FBufferedDataReader::GetCurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает FBufferedDataReader::GetCurrentOffset()
```

<a id="sym-442051"></a>

## Electra::FBufferedMKVReader::Prefetch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 300 · function

```
bool Electra::FBufferedMKVReader::Prefetch(int64 NumBytes)
```

Возвращает результат FBufferedDataReader::PrepareToRead с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает FBufferedDataReader::PrepareToRead(NumBytes)
```

<a id="sym-442052"></a>

## Electra::FBufferedMKVReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 301 · function

```
bool Electra::FBufferedMKVReader::Read(uint8 & OutValue)
```

Возвращает результат FBufferedDataReader::ReadU8 с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает FBufferedDataReader::ReadU8(OutValue)
```

<a id="sym-442053"></a>

## Electra::FBufferedMKVReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 302 · function

```
bool Electra::FBufferedMKVReader::Read(uint16 & OutValue)
```

Возвращает результат FBufferedDataReader::ReadU16BE с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает FBufferedDataReader::ReadU16BE(OutValue)
```

<a id="sym-442054"></a>

## Electra::FBufferedMKVReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 303 · function

```
bool Electra::FBufferedMKVReader::Read(uint32 & OutValue)
```

Возвращает результат FBufferedDataReader::ReadU32BE с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает FBufferedDataReader::ReadU32BE(OutValue)
```

<a id="sym-442055"></a>

## Electra::FBufferedMKVReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 304 · function

```
bool Electra::FBufferedMKVReader::Read(uint64 & OutValue)
```

Возвращает результат FBufferedDataReader::ReadU64BE с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает FBufferedDataReader::ReadU64BE(OutValue)
```

<a id="sym-442056"></a>

## Electra::FBufferedMKVReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 305 · function

```
bool Electra::FBufferedMKVReader::Read(TArray<uint8> & OutValue,int64 NumBytes)
```

Возвращает результат FBufferedDataReader::ReadByteArray с аргументами OutValue, NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает FBufferedDataReader::ReadByteArray(OutValue, NumBytes)
```

<a id="sym-442057"></a>

## Electra::FBufferedMKVReader::Skip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 306 · function

```
bool Electra::FBufferedMKVReader::Skip(int64 NumBytes)
```

Возвращает результат FBufferedDataReader::SkipOver с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает FBufferedDataReader::SkipOver(NumBytes)
```

<a id="sym-442058"></a>

## Electra::FParserMKV::MakeMKVElementPtr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 520 · function

```
TSharedRef<T,ESPMode::ThreadSafe> Electra::FParserMKV::MakeMKVElementPtr(ArgTypes &&...Args)
```

AST · строки 520–523

```
522 Возвращает MakeShared<T, ESPMode::ThreadSafe>(Forward<ArgTypes>(Args)...)
```

<a id="sym-442059"></a>

## Electra::FParserMKV::FParserMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 530 · prototype

```
Electra::FParserMKV::FParserMKV(IPlayerSessionServices * InPlayerSession)
```

[Разбор связанной реализации](symbols-0443.md#sym-442428)

<a id="sym-442060"></a>

## Electra::FParserMKV::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 532 · prototype

```
FErrorDetail Electra::FParserMKV::ParseHeader(IGenericDataReader * DataReader,EParserFlags ParseFlags)
```

[Разбор связанной реализации](symbols-0443.md#sym-442429)

<a id="sym-442061"></a>

## Electra::FParserMKV::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 533 · prototype

```
FErrorDetail Electra::FParserMKV::PrepareTracks()
```

[Разбор связанной реализации](symbols-0443.md#sym-442432)

<a id="sym-442062"></a>

## Electra::FParserMKV::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 534 · prototype

```
FTimeValue Electra::FParserMKV::GetDuration() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442433)

<a id="sym-442063"></a>

## Electra::FParserMKV::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 535 · prototype

```
int32 Electra::FParserMKV::GetNumberOfTracks() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442434)

<a id="sym-442064"></a>

## Electra::FParserMKV::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 536 · prototype

```
const ITrack * Electra::FParserMKV::GetTrackByIndex(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-442065"></a>

## Electra::FParserMKV::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 537 · prototype

```
const ITrack * Electra::FParserMKV::GetTrackByTrackID(uint64 TrackID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-442066"></a>

## Electra::FParserMKV::CreateClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 538 · prototype

```
TSharedPtrTS<IClusterParser> Electra::FParserMKV::CreateClusterParser(IGenericDataReader * DataReader,const TArray<uint64> & TrackIDsToParse,EClusterParseFlags ParseFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-442067"></a>

## Electra::FParserMKV::AddCue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 539 · prototype

```
void Electra::FParserMKV::AddCue(int64 InCueTimestamp,uint64 InTrackID,int64 InCueRelativePosition,uint64 InCueBlockNumber,int64 InClusterPosition)
```

[Разбор связанной реализации](symbols-0443.md#sym-442455)

<a id="sym-442068"></a>

## Electra::FParserMKV::OnReadAssetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 541 · prototype

```
int64 Electra::FParserMKV::OnReadAssetData(void * Destination,int64 NumBytes,int64 FromOffset,int64 * OutTotalSize)
```

[Разбор связанной реализации](symbols-0443.md#sym-442427)

<a id="sym-442069"></a>

## Electra::FParserMKV::FMKVEBMLElement::FMKVEBMLElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 583 · function

```
Electra::FParserMKV::FMKVEBMLElement::FMKVEBMLElement(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 583–583

```
583 Инициализирует — : ID(InID), ByteOffset(InByteOffset), ByteSize(InByteSize)
583 Пустое тело функции.
```

<a id="sym-442070"></a>

## Electra::FParserMKV::FMKVEBMLElement::~FMKVEBMLElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 584 · prototype

```
Electra::FParserMKV::FMKVEBMLElement::~FMKVEBMLElement()
```

Явное объявление · строки 584–584

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442071"></a>

## Electra::FParserMKV::FMKVEBMLElement::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 585 · function

```
uint32 Electra::FParserMKV::FMKVEBMLElement::GetID() const
```

AST · строки 585–586

```
586 Возвращает ID
```

<a id="sym-442072"></a>

## Electra::FParserMKV::FMKVEBMLElement::GetByteOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 587 · function

```
int64 Electra::FParserMKV::FMKVEBMLElement::GetByteOffset() const
```

AST · строки 587–588

```
588 Возвращает ByteOffset
```

<a id="sym-442073"></a>

## Electra::FParserMKV::FMKVEBMLElement::GetByteSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 589 · function

```
int64 Electra::FParserMKV::FMKVEBMLElement::GetByteSize() const
```

AST · строки 589–590

```
590 Возвращает ByteSize
```

<a id="sym-442074"></a>

## Electra::FParserMKV::FMKVEBMLElement::GetElementOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 591 · function

```
int64 Electra::FParserMKV::FMKVEBMLElement::GetElementOffset() const
```

AST · строки 591–592

```
592 Возвращает ByteOffset + ElementOffset
```

<a id="sym-442075"></a>

## Electra::FParserMKV::FMKVEBMLElement::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 594 · prototype

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::ParseElement(IMKVFetcher * InReader)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442076"></a>

## Electra::FParserMKV::FMKVEBMLElement::ParseNextElementFromList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 596 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::ParseNextElementFromList(uint32 InElementID,const FSyntaxElement * InListOfElements,IMKVFetcher * InReader)
```

AST · строки 596–622

```
598 Цикл — for(const FSyntaxElement* Elem=InListOfElements; Elem->Element; ++Elem)
600   Если (InElementID == Elem->Element->ID)
602     Объявляет — int64 StartOffset = InReader->FetchCurrentOffset();
603     Объявляет — uint32 ElementID;
604     Объявляет — int64 ElementLen;
605     Если (InReader->FetchAtEOS())
607       Возвращает EParseResult::StopParsing
609     Иначе
609       Если (!InReader->FetchElementID(ElementID) || !InReader->FetchElementLength(ElementLen))
611         Возвращает EParseResult::Error
614     Если (ElementID != InElementID)
616       Возвращает EParseResult::Error
618     Возвращает ParseOneElement(Elem, StartOffset, ElementLen, InReader)
621 Возвращает EParseResult::Error
```

<a id="sym-442077"></a>

## Electra::FParserMKV::FMKVEBMLElement::ParseElementList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 624 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::ParseElementList(const FSyntaxElement * InListOfElements,IMKVFetcher * InReader)
```

AST · строки 624–671

```
626 Цикл — for(int64 BytesToGo=ByteSize; BytesToGo>0; )
628   Объявляет — int64 StartOffset = InReader->FetchCurrentOffset();
629   Объявляет — uint32 ElementID;
630   Объявляет — int64 ElementLen;
631   Если (InReader->FetchAtEOS())
633     Возвращает EParseResult::StopParsing
635   Иначе
635     Если (!InReader->FetchElementID(ElementID) || !InReader->FetchElementLength(ElementLen))
637       Возвращает EParseResult::Error
640   Объявляет — bool bIgnore = ElementID == EBML_Void.ID || ElementID == EBML_CRC32.ID;
641   Если (!bIgnore)
643     Объявляет — const FSyntaxElement* Elem=InListOfElements;
644     Цикл — for(; Elem->Element; ++Elem)
646       Если (ElementID == Elem->Element->ID)
648         Объявляет — EParseResult Result = ParseOneElement(Elem, StartOffset, ElementLen, InReader);
649         Если (Result != EParseResult::Ok)
651           Возвращает Result
653         Выходит из ближайшего цикла или switch — break;
656     Если (Elem->Element == nullptr)
658       Записывает в bIgnore значение true
661   Если (bIgnore)
663     Если (!InReader->FetchSkipOver(ElementLen))
665       Возвращает EParseResult::Error
668   Обновляет BytesToGo операцией -= с InReader->FetchCurrentOffset() - StartOffset
670 Возвращает EParseResult::Ok
```

<a id="sym-442078"></a>

## Electra::FParserMKV::FMKVEBMLElement::CreateAndParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 675 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::CreateAndParseElement(IMKVFetcher * InReader,uint32 InID,int64 InByteOffset,int64 InByteSize,TArray<TMKVElementPtr<T>> & ElementList)
```

AST · строки 675–685

```
677 Объявляет — TMKVElementPtr<T> NewElement = MakeMKVElementPtr<T>(InID, InByteOffset, InByteSize);
678 Записывает в NewElement->ElementOffset значение InReader->FetchCurrentOffset() - InByteOffset
679 Объявляет — EParseResult Result = NewElement->ParseElement(InReader);
680 Если (Result == EParseResult::Ok)
682   Вызывает ElementList.Emplace(MoveTemp(NewElement))
684 Возвращает Result
```

<a id="sym-442079"></a>

## Electra::FParserMKV::FMKVEBMLElement::CreateAndParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 688 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::CreateAndParseElement(IMKVFetcher * InReader,uint32 InID,int64 InByteOffset,int64 InByteSize,TArray<TMKVUniquePtr<T>> & ElementList)
```

AST · строки 688–698

```
690 Объявляет — TMKVUniquePtr<T> NewElement = MakeMKVUniquePtr<T>(InID, InByteOffset, InByteSize);
691 Записывает в NewElement->ElementOffset значение InReader->FetchCurrentOffset() - InByteOffset
692 Объявляет — EParseResult Result = NewElement->ParseElement(InReader);
693 Если (Result == EParseResult::Ok)
695   Вызывает ElementList.Emplace(MoveTemp(NewElement))
697 Возвращает Result
```

<a id="sym-442080"></a>

## Electra::FParserMKV::FMKVEBMLElement::ParseOneElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 700 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLElement::ParseOneElement(const FSyntaxElement * Elem,int64 StartOffset,int64 ElementLen,IMKVFetcher * InReader)
```

AST · строки 700–775

```
702 Выбор ветви — switch(Elem->Element->Type)
704   Ветка EEBMLDataType::EBMLuint
706     Если (!InReader->FetchUInt(*reinterpret_cast<uint64*>(Elem->DataValue), ElementLen, Elem->Element->Default.u64))
708       Возвращает EParseResult::Error
710     Выходит из ближайшего цикла или switch — break;
712   Ветка EEBMLDataType::EBMLfloat
714     Если (!InReader->FetchFloat(*reinterpret_cast<double*>(Elem->DataValue), ElementLen, Elem->Element->Default.f64))
716       Возвращает EParseResult::Error
718     Выходит из ближайшего цикла или switch — break;
720   Ветка EEBMLDataType::EBMLansi
722     Объявляет — TArray<uint8> Chars;
723     Если (!InReader->FetchByteArray(Chars, ElementLen))
725       Возвращает EParseResult::Error
727     Вызывает Chars.Add(0)
728     Объявляет — auto Cnv = StringCast<TCHAR>((const ANSICHAR*)Chars.GetData());
729     Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length());
730     Записывает в *reinterpret_cast<FString*>(Elem->DataValue) значение MoveTemp(UTF8Text)
731     Выходит из ближайшего цикла или switch — break;
733   Ветка EEBMLDataType::EBMLutf8
735     Объявляет — TArray<uint8> Chars;
736     Если (!InReader->FetchByteArray(Chars, ElementLen))
738       Возвращает EParseResult::Error
740     Вызывает Chars.Add(0)
741     Объявляет — auto Cnv = StringCast<TCHAR>((const UTF8CHAR*)Chars.GetData());
742     Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(Cnv.Get(), Cnv.Length());
743     Записывает в *reinterpret_cast<FString*>(Elem->DataValue) значение MoveTemp(UTF8Text)
744     Выходит из ближайшего цикла или switch — break;
746   Ветка EEBMLDataType::EBMLbinary
748     Если (!InReader->FetchByteArray(*reinterpret_cast<TArray<uint8>*>(Elem->DataValue), ElementLen))
750       Возвращает EParseResult::Error
752     Выходит из ближайшего цикла или switch — break;
754   Ветка EEBMLDataType::EBMLstruct
756     Вызывает check(Elem->NewStructParseFN)
757     Объявляет — EParseResult Result = Elem->NewStructParseFN ? Elem->NewStructParseFN(InReader, Elem->Element->ID, StartOffset, ElementLen) : EParseResult::Error;
758     Если (Result != EParseResult::Ok)
760       Возвращает Result
762     Выходит из ближайшего цикла или switch — break;
764   Ветка EEBMLDataType::EBMLstop
766     Возвращает EParseResult::StopParsing
768   Ветка default
770     Вызывает check(!"Not handled yet")
771     Возвращает EParseResult::Error
774 Возвращает EParseResult::Ok
```

<a id="sym-442081"></a>

## Electra::FParserMKV::FMKVEBMLHeader::FMKVEBMLHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 790 · function

```
Electra::FParserMKV::FMKVEBMLHeader::FMKVEBMLHeader(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 790–790

```
790 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
790 Пустое тело функции.
```

<a id="sym-442082"></a>

## Electra::FParserMKV::FMKVEBMLHeader::~FMKVEBMLHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 791 · prototype

```
Electra::FParserMKV::FMKVEBMLHeader::~FMKVEBMLHeader()
```

Явное объявление · строки 791–791

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442083"></a>

## Electra::FParserMKV::FMKVEBMLHeader::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 792 · function

```
EParseResult Electra::FParserMKV::FMKVEBMLHeader::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–792

```
792 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442084"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 794 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetVersion() const
```

AST · строки 794–794

```
794 Возвращает Version
```

<a id="sym-442085"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetReadVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 795 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetReadVersion() const
```

AST · строки 795–795

```
795 Возвращает ReadVersion
```

<a id="sym-442086"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetMaxIDLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 796 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetMaxIDLength() const
```

AST · строки 796–796

```
796 Возвращает MaxIDLength
```

<a id="sym-442087"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetMaxSizeLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 797 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetMaxSizeLength() const
```

AST · строки 797–797

```
797 Возвращает MaxSizeLength
```

<a id="sym-442088"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetDocType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 798 · function

```
const FString & Electra::FParserMKV::FMKVEBMLHeader::GetDocType() const
```

Границы Ctags · строки 798–798

```
798 Возвращает DocType
```

<a id="sym-442089"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetDocTypeVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 799 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetDocTypeVersion() const
```

AST · строки 799–799

```
799 Возвращает DocTypeVersion
```

<a id="sym-442090"></a>

## Electra::FParserMKV::FMKVEBMLHeader::GetDocTypeReadVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 800 · function

```
uint64 Electra::FParserMKV::FMKVEBMLHeader::GetDocTypeReadVersion() const
```

AST · строки 800–800

```
800 Возвращает DocTypeReadVersion
```

<a id="sym-442091"></a>

## Electra::FParserMKV::FMKVSeek::FMKVSeek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 829 · function

```
Electra::FParserMKV::FMKVSeek::FMKVSeek(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 829–829

```
829 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
829 Пустое тело функции.
```

<a id="sym-442092"></a>

## Electra::FParserMKV::FMKVSeek::~FMKVSeek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 830 · prototype

```
Electra::FParserMKV::FMKVSeek::~FMKVSeek()
```

Явное объявление · строки 830–830

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442093"></a>

## Electra::FParserMKV::FMKVSeek::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 831 · function

```
EParseResult Electra::FParserMKV::FMKVSeek::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–831

```
831 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442094"></a>

## Electra::FParserMKV::FMKVSeek::GetSeekPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 833 · function

```
uint64 Electra::FParserMKV::FMKVSeek::GetSeekPosition() const
```

AST · строки 833–834

```
834 Возвращает SeekPosition
```

<a id="sym-442095"></a>

## Electra::FParserMKV::FMKVSeek::GetSeekID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 836 · function

```
uint32 Electra::FParserMKV::FMKVSeek::GetSeekID() const
```

AST · строки 836–847

```
838 Объявляет — uint32 id = 0;
839 Если (SeekID.Num() <= 4)
841   Цикл — for(int32 i=0; i<4; ++i)
843     Записывает в id значение (id << 8) | SeekID[i]
846 Возвращает id
```

<a id="sym-442096"></a>

## Electra::FParserMKV::FMKVSeekHead::FMKVSeekHead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 867 · function

```
Electra::FParserMKV::FMKVSeekHead::FMKVSeekHead(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 867–867

```
867 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
867 Пустое тело функции.
```

<a id="sym-442097"></a>

## Electra::FParserMKV::FMKVSeekHead::~FMKVSeekHead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 868 · prototype

```
Electra::FParserMKV::FMKVSeekHead::~FMKVSeekHead()
```

Явное объявление · строки 868–868

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442098"></a>

## Electra::FParserMKV::FMKVSeekHead::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 869 · function

```
EParseResult Electra::FParserMKV::FMKVSeekHead::ParseElement(IMKVFetcher * InReader)
```

AST · строки 869–876

```
871 Объявляет — EParseResult Result = ParseElementList(Elements, InReader);
874 Вызывает Seeks.Sort([](const TMKVElementPtr<FMKVSeek>& a, const TMKVElementPtr<FMKVSeek>& b){return a->GetSeekPosition() < b->GetSeekPosition();})
875 Возвращает Result
```

<a id="sym-442099"></a>

## Electra::FParserMKV::FMKVSeekHead::ParseElement::__anon557f57930102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 874 · function

```
Electra::FParserMKV::FMKVSeekHead::ParseElement::__anon557f57930102(const TMKVElementPtr<FMKVSeek>& a, const TMKVElementPtr<FMKVSeek>& b)
```

Лямбда AST · строки 874–874

```
874 Захват лямбды — []
874 Возвращает a->GetSeekPosition() < b->GetSeekPosition()
```

<a id="sym-442100"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 878 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveInfo() const
```

Возвращает результат HaveID с аргументами MKV_Info.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–879

```
879 Возвращает HaveID(MKV_Info.ID)
```

<a id="sym-442101"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 880 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveTracks() const
```

Возвращает результат HaveID с аргументами MKV_Tracks.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–881

```
881 Возвращает HaveID(MKV_Tracks.ID)
```

<a id="sym-442102"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 882 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveCues() const
```

Возвращает результат HaveID с аргументами MKV_Cues.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–883

```
883 Возвращает HaveID(MKV_Cues.ID)
```

<a id="sym-442103"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveAttachments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 884 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveAttachments() const
```

Возвращает результат HaveID с аргументами MKV_Attachments.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–885

```
885 Возвращает HaveID(MKV_Attachments.ID)
```

<a id="sym-442104"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveChapters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 886 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveChapters() const
```

Возвращает результат HaveID с аргументами MKV_Chapters.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–887

```
887 Возвращает HaveID(MKV_Chapters.ID)
```

<a id="sym-442105"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveTags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 888 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveTags() const
```

Возвращает результат HaveID с аргументами MKV_Tags.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–889

```
889 Возвращает HaveID(MKV_Tags.ID)
```

<a id="sym-442106"></a>

## Electra::FParserMKV::FMKVSeekHead::GetInfoPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 891 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetInfoPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Info.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–892

```
892 Возвращает GetPositionOfID(MKV_Info.ID)
```

<a id="sym-442107"></a>

## Electra::FParserMKV::FMKVSeekHead::GetTracksPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 893 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetTracksPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Tracks.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–894

```
894 Возвращает GetPositionOfID(MKV_Tracks.ID)
```

<a id="sym-442108"></a>

## Electra::FParserMKV::FMKVSeekHead::GetCuesPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 895 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetCuesPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Cues.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–896

```
896 Возвращает GetPositionOfID(MKV_Cues.ID)
```

<a id="sym-442109"></a>

## Electra::FParserMKV::FMKVSeekHead::GetAttachmentsPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 897 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetAttachmentsPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Attachments.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–898

```
898 Возвращает GetPositionOfID(MKV_Attachments.ID)
```

<a id="sym-442110"></a>

## Electra::FParserMKV::FMKVSeekHead::GetChaptersPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 899 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetChaptersPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Chapters.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–900

```
900 Возвращает GetPositionOfID(MKV_Chapters.ID)
```

<a id="sym-442111"></a>

## Electra::FParserMKV::FMKVSeekHead::GetTagsPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 901 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetTagsPosition() const
```

Возвращает результат GetPositionOfID с аргументами MKV_Tags.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–902

```
902 Возвращает GetPositionOfID(MKV_Tags.ID)
```

<a id="sym-442112"></a>

## Electra::FParserMKV::FMKVSeekHead::GetPositionOfID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 903 · function

```
uint64 Electra::FParserMKV::FMKVSeekHead::GetPositionOfID(uint32 InID) const
```

AST · строки 903–907

```
905 Объявляет — auto Seek = Seeks.FindByPredicate([InID](const TMKVElementPtr<const FMKVSeek>& InElem) { return InElem->GetSeekID() == InID; });
906 Возвращает Seek ? (*Seek)->GetSeekPosition() : 0
```

<a id="sym-442113"></a>

## Electra::FParserMKV::FMKVSeekHead::GetPositionOfID::__anon557f57930202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 905 · function

```
Electra::FParserMKV::FMKVSeekHead::GetPositionOfID::__anon557f57930202(const TMKVElementPtr<const FMKVSeek>& InElem)
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — [InID]
905 Возвращает InElem->GetSeekID() == InID
```

<a id="sym-442114"></a>

## Electra::FParserMKV::FMKVSeekHead::GetSeeks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 908 · function

```
const TArray<TMKVElementPtr<FMKVSeek>> & Electra::FParserMKV::FMKVSeekHead::GetSeeks() const
```

Границы Ctags · строки 908–909

```
909 Возвращает Seeks
```

<a id="sym-442115"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 911 · function

```
bool Electra::FParserMKV::FMKVSeekHead::HaveID(uint32 InID) const
```

AST · строки 911–912

```
912 Возвращает !!Seeks.FindByPredicate([InID](const TMKVElementPtr<const FMKVSeek>& InElem) { return InElem->GetSeekID() == InID; })
```

<a id="sym-442116"></a>

## Electra::FParserMKV::FMKVSeekHead::HaveID::__anon557f57930302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 912 · function

```
Electra::FParserMKV::FMKVSeekHead::HaveID::__anon557f57930302(const TMKVElementPtr<const FMKVSeek>& InElem)
```

Лямбда AST · строки 912–912

```
912 Захват лямбды — [InID]
912 Возвращает InElem->GetSeekID() == InID
```

<a id="sym-442117"></a>

## Electra::FParserMKV::FMKVInfo::FMKVInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 929 · function

```
Electra::FParserMKV::FMKVInfo::FMKVInfo(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 929–929

```
929 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
929 Пустое тело функции.
```

<a id="sym-442118"></a>

## Electra::FParserMKV::FMKVInfo::~FMKVInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 930 · prototype

```
Electra::FParserMKV::FMKVInfo::~FMKVInfo()
```

Явное объявление · строки 930–930

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442119"></a>

## Electra::FParserMKV::FMKVInfo::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 931 · function

```
EParseResult Electra::FParserMKV::FMKVInfo::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–931

```
931 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442120"></a>

## Electra::FParserMKV::FMKVInfo::GetTimestampScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 933 · function

```
uint64 Electra::FParserMKV::FMKVInfo::GetTimestampScale() const
```

AST · строки 933–934

```
934 Возвращает TimestampScale
```

<a id="sym-442121"></a>

## Electra::FParserMKV::FMKVInfo::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 935 · function

```
double Electra::FParserMKV::FMKVInfo::GetDuration() const
```

AST · строки 935–936

```
936 Возвращает Duration
```

<a id="sym-442122"></a>

## Electra::FParserMKV::FMKVBlockAdditionMapping::FMKVBlockAdditionMapping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 956 · function

```
Electra::FParserMKV::FMKVBlockAdditionMapping::FMKVBlockAdditionMapping(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 956–956

```
956 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
956 Пустое тело функции.
```

<a id="sym-442123"></a>

## Electra::FParserMKV::FMKVBlockAdditionMapping::~FMKVBlockAdditionMapping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 957 · prototype

```
Electra::FParserMKV::FMKVBlockAdditionMapping::~FMKVBlockAdditionMapping()
```

Явное объявление · строки 957–957

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442124"></a>

## Electra::FParserMKV::FMKVBlockAdditionMapping::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 958 · function

```
EParseResult Electra::FParserMKV::FMKVBlockAdditionMapping::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–958

```
958 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442125"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::FMKVMasteringMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 980 · function

```
Electra::FParserMKV::FMKVMasteringMetadata::FMKVMasteringMetadata(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 980–980

```
980 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
980 Пустое тело функции.
```

<a id="sym-442126"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::~FMKVMasteringMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 981 · prototype

```
Electra::FParserMKV::FMKVMasteringMetadata::~FMKVMasteringMetadata()
```

Явное объявление · строки 981–981

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442127"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 982 · function

```
EParseResult Electra::FParserMKV::FMKVMasteringMetadata::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–982

```
982 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442128"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryRChromaticityX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 984 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryRChromaticityX() const
```

AST · строки 984–984

```
984 Возвращает PrimaryRChromaticityX
```

<a id="sym-442129"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryRChromaticityY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 985 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryRChromaticityY() const
```

AST · строки 985–985

```
985 Возвращает PrimaryRChromaticityY
```

<a id="sym-442130"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryGChromaticityX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 986 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryGChromaticityX() const
```

AST · строки 986–986

```
986 Возвращает PrimaryGChromaticityX
```

<a id="sym-442131"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryGChromaticityY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 987 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryGChromaticityY() const
```

AST · строки 987–987

```
987 Возвращает PrimaryGChromaticityY
```

<a id="sym-442132"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryBChromaticityX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 988 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryBChromaticityX() const
```

AST · строки 988–988

```
988 Возвращает PrimaryBChromaticityX
```

<a id="sym-442133"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryBChromaticityY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 989 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetPrimaryBChromaticityY() const
```

AST · строки 989–989

```
989 Возвращает PrimaryBChromaticityY
```

<a id="sym-442134"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetWhitePointChromaticityX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 990 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetWhitePointChromaticityX() const
```

AST · строки 990–990

```
990 Возвращает WhitePointChromaticityX
```

<a id="sym-442135"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetWhitePointChromaticityY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 991 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetWhitePointChromaticityY() const
```

AST · строки 991–991

```
991 Возвращает WhitePointChromaticityY
```

<a id="sym-442136"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetLuminanceMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 992 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetLuminanceMax() const
```

AST · строки 992–992

```
992 Возвращает LuminanceMax
```

<a id="sym-442137"></a>

## Electra::FParserMKV::FMKVMasteringMetadata::GetLuminanceMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 993 · function

```
double Electra::FParserMKV::FMKVMasteringMetadata::GetLuminanceMin() const
```

AST · строки 993–993

```
993 Возвращает LuminanceMin
```

<a id="sym-442138"></a>

## Electra::FParserMKV::FMKVColour::FMKVColour

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1028 · function

```
Electra::FParserMKV::FMKVColour::FMKVColour(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1028–1028

```
1028 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1028 Пустое тело функции.
```

<a id="sym-442139"></a>

## Electra::FParserMKV::FMKVColour::~FMKVColour

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1029 · prototype

```
Electra::FParserMKV::FMKVColour::~FMKVColour()
```

Явное объявление · строки 1029–1029

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442140"></a>

## Electra::FParserMKV::FMKVColour::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1030 · function

```
EParseResult Electra::FParserMKV::FMKVColour::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1030

```
1030 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442141"></a>

## Electra::FParserMKV::FMKVColour::GetMatrixCoefficients

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1032 · function

```
int32 Electra::FParserMKV::FMKVColour::GetMatrixCoefficients() const
```

AST · строки 1032–1033

```
1033 Возвращает (int32)MatrixCoefficients
```

<a id="sym-442142"></a>

## Electra::FParserMKV::FMKVColour::GetBitsPerChannel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1034 · function

```
int32 Electra::FParserMKV::FMKVColour::GetBitsPerChannel() const
```

AST · строки 1034–1035

```
1035 Возвращает (int32)BitsPerChannel
```

<a id="sym-442143"></a>

## Electra::FParserMKV::FMKVColour::GetChromaSubsamplingHorz

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1036 · function

```
int32 Electra::FParserMKV::FMKVColour::GetChromaSubsamplingHorz() const
```

AST · строки 1036–1037

```
1037 Возвращает (int32)ChromaSubsamplingHorz
```

<a id="sym-442144"></a>

## Electra::FParserMKV::FMKVColour::GetChromaSubsamplingVert

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1038 · function

```
int32 Electra::FParserMKV::FMKVColour::GetChromaSubsamplingVert() const
```

AST · строки 1038–1039

```
1039 Возвращает (int32)ChromaSubsamplingVert
```

<a id="sym-442145"></a>

## Electra::FParserMKV::FMKVColour::GetCbSubsamplingHorz

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1040 · function

```
int32 Electra::FParserMKV::FMKVColour::GetCbSubsamplingHorz() const
```

AST · строки 1040–1041

```
1041 Возвращает (int32)CbSubsamplingHorz
```

<a id="sym-442146"></a>

## Electra::FParserMKV::FMKVColour::GetCbSubsamplingVert

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1042 · function

```
int32 Electra::FParserMKV::FMKVColour::GetCbSubsamplingVert() const
```

AST · строки 1042–1043

```
1043 Возвращает (int32)CbSubsamplingVert
```

<a id="sym-442147"></a>

## Electra::FParserMKV::FMKVColour::GetChromaSitingHorz

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1044 · function

```
int32 Electra::FParserMKV::FMKVColour::GetChromaSitingHorz() const
```

AST · строки 1044–1045

```
1045 Возвращает (int32)ChromaSitingHorz
```

<a id="sym-442148"></a>

## Electra::FParserMKV::FMKVColour::GetChromaSitingVert

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1046 · function

```
int32 Electra::FParserMKV::FMKVColour::GetChromaSitingVert() const
```

AST · строки 1046–1047

```
1047 Возвращает (int32)ChromaSitingVert
```

<a id="sym-442149"></a>

## Electra::FParserMKV::FMKVColour::GetRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1048 · function

```
int32 Electra::FParserMKV::FMKVColour::GetRange() const
```

AST · строки 1048–1049

```
1049 Возвращает (int32)Range
```

<a id="sym-442150"></a>

## Electra::FParserMKV::FMKVColour::GetTransferCharacteristics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1050 · function

```
int32 Electra::FParserMKV::FMKVColour::GetTransferCharacteristics() const
```

AST · строки 1050–1051

```
1051 Возвращает (int32)TransferCharacteristics
```

<a id="sym-442151"></a>

## Electra::FParserMKV::FMKVColour::GetPrimaries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1052 · function

```
int32 Electra::FParserMKV::FMKVColour::GetPrimaries() const
```

AST · строки 1052–1053

```
1053 Возвращает (int32)Primaries
```

<a id="sym-442152"></a>

## Electra::FParserMKV::FMKVColour::GetMaxCLL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1054 · function

```
uint16 Electra::FParserMKV::FMKVColour::GetMaxCLL() const
```

AST · строки 1054–1055

```
1055 Возвращает (uint16)MaxCLL
```

<a id="sym-442153"></a>

## Electra::FParserMKV::FMKVColour::GetMaxFALL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1056 · function

```
uint16 Electra::FParserMKV::FMKVColour::GetMaxFALL() const
```

AST · строки 1056–1057

```
1057 Возвращает (uint16)MaxFALL
```

<a id="sym-442154"></a>

## Electra::FParserMKV::FMKVColour::GetMasteringMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1058 · function

```
TMKVElementPtr<FMKVMasteringMetadata> Electra::FParserMKV::FMKVColour::GetMasteringMetadata() const
```

AST · строки 1058–1059

```
1059 Возвращает MasteringMetadatas.Num() ? MasteringMetadatas[0] : nullptr
```

<a id="sym-442155"></a>

## Electra::FParserMKV::FMKVVideo::FMKVVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1101 · function

```
Electra::FParserMKV::FMKVVideo::FMKVVideo(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1101–1101

```
1101 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1101 Пустое тело функции.
```

<a id="sym-442156"></a>

## Electra::FParserMKV::FMKVVideo::~FMKVVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1102 · prototype

```
Electra::FParserMKV::FMKVVideo::~FMKVVideo()
```

Явное объявление · строки 1102–1102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442157"></a>

## Electra::FParserMKV::FMKVVideo::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1103 · function

```
EParseResult Electra::FParserMKV::FMKVVideo::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1103

```
1103 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442158"></a>

## Electra::FParserMKV::FMKVVideo::GetInterlaced

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1105 · function

```
EMKVVideoInterlaceType Electra::FParserMKV::FMKVVideo::GetInterlaced() const
```

AST · строки 1105–1106

```
1106 Возвращает FlagInterlaced == 2 ? EMKVVideoInterlaceType::Progressive : FlagInterlaced == 1 ? EMKVVideoInterlaceType::Interlaced : EMKVVideoInterlaceType::Undetermined
```

<a id="sym-442159"></a>

## Electra::FParserMKV::FMKVVideo::GetDisplayWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1107 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetDisplayWidth() const
```

AST · строки 1107–1108

```
1108 Возвращает (int32)(PixelWidth - PixelCropLeft - PixelCropRight)
```

<a id="sym-442160"></a>

## Electra::FParserMKV::FMKVVideo::GetDisplayHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1109 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetDisplayHeight() const
```

AST · строки 1109–1110

```
1110 Возвращает (int32)(PixelHeight - PixelCropTop - PixelCropBottom)
```

<a id="sym-442161"></a>

## Electra::FParserMKV::FMKVVideo::GetCropLeft

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1111 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetCropLeft() const
```

AST · строки 1111–1112

```
1112 Возвращает (int32)PixelCropLeft
```

<a id="sym-442162"></a>

## Electra::FParserMKV::FMKVVideo::GetCropRight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1113 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetCropRight() const
```

AST · строки 1113–1114

```
1114 Возвращает (int32)PixelCropRight
```

<a id="sym-442163"></a>

## Electra::FParserMKV::FMKVVideo::GetCropTop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1115 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetCropTop() const
```

AST · строки 1115–1116

```
1116 Возвращает (int32)PixelCropTop
```

<a id="sym-442164"></a>

## Electra::FParserMKV::FMKVVideo::GetCropBottom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1117 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetCropBottom() const
```

AST · строки 1117–1118

```
1118 Возвращает (int32)PixelCropBottom
```

<a id="sym-442165"></a>

## Electra::FParserMKV::FMKVVideo::GetFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1119 · function

```
double Electra::FParserMKV::FMKVVideo::GetFrameRate() const
```

AST · строки 1119–1120

```
1120 Возвращает FrameRate
```

<a id="sym-442166"></a>

## Electra::FParserMKV::FMKVVideo::GetColours

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1121 · function

```
TMKVElementPtr<FMKVColour> Electra::FParserMKV::FMKVVideo::GetColours() const
```

AST · строки 1121–1122

```
1122 Возвращает Colours.Num() ? Colours[0] : nullptr
```

<a id="sym-442167"></a>

## Electra::FParserMKV::FMKVVideo::GetAlphaMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1123 · function

```
int32 Electra::FParserMKV::FMKVVideo::GetAlphaMode() const
```

AST · строки 1123–1124

```
1124 Возвращает (int32)AlphaMode
```

<a id="sym-442168"></a>

## Electra::FParserMKV::FMKVAudio::FMKVAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1171 · function

```
Electra::FParserMKV::FMKVAudio::FMKVAudio(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1171–1171

```
1171 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1171 Пустое тело функции.
```

<a id="sym-442169"></a>

## Electra::FParserMKV::FMKVAudio::~FMKVAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1172 · prototype

```
Electra::FParserMKV::FMKVAudio::~FMKVAudio()
```

Явное объявление · строки 1172–1172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442170"></a>

## Electra::FParserMKV::FMKVAudio::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1173 · function

```
EParseResult Electra::FParserMKV::FMKVAudio::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1173–1181

```
1175 Объявляет — EParseResult Result = ParseElementList(Elements, InReader);
1176 Если (OutputSamplingFrequency == 0.0)
1178   Записывает в OutputSamplingFrequency значение SamplingFrequency
1180 Возвращает Result
```

<a id="sym-442171"></a>

## Electra::FParserMKV::FMKVAudio::GetOutputSampleRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1183 · function

```
int32 Electra::FParserMKV::FMKVAudio::GetOutputSampleRate() const
```

AST · строки 1183–1184

```
1184 Возвращает (int32) OutputSamplingFrequency
```

<a id="sym-442172"></a>

## Electra::FParserMKV::FMKVAudio::GetNumberOfChannels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1185 · function

```
int32 Electra::FParserMKV::FMKVAudio::GetNumberOfChannels() const
```

AST · строки 1185–1186

```
1186 Возвращает (int32) Channels
```

<a id="sym-442173"></a>

## Electra::FParserMKV::FMKVContentEncAESSettings::FMKVContentEncAESSettings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1212 · function

```
Electra::FParserMKV::FMKVContentEncAESSettings::FMKVContentEncAESSettings(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1212–1212

```
1212 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1212 Пустое тело функции.
```

<a id="sym-442174"></a>

## Electra::FParserMKV::FMKVContentEncAESSettings::~FMKVContentEncAESSettings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1213 · prototype

```
Electra::FParserMKV::FMKVContentEncAESSettings::~FMKVContentEncAESSettings()
```

Явное объявление · строки 1213–1213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442175"></a>

## Electra::FParserMKV::FMKVContentEncAESSettings::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1214 · function

```
EParseResult Electra::FParserMKV::FMKVContentEncAESSettings::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1214

```
1214 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442176"></a>

## Electra::FParserMKV::FMKVContentEncAESSettings::GetAESSettingsCipherMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1216 · function

```
uint64 Electra::FParserMKV::FMKVContentEncAESSettings::GetAESSettingsCipherMode() const
```

AST · строки 1216–1217

```
1217 Возвращает AESSettingsCipherMode
```

<a id="sym-442177"></a>

## Electra::FParserMKV::FMKVContentEncryption::FMKVContentEncryption

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1234 · function

```
Electra::FParserMKV::FMKVContentEncryption::FMKVContentEncryption(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1234–1234

```
1234 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1234 Пустое тело функции.
```

<a id="sym-442178"></a>

## Electra::FParserMKV::FMKVContentEncryption::~FMKVContentEncryption

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1235 · prototype

```
Electra::FParserMKV::FMKVContentEncryption::~FMKVContentEncryption()
```

Явное объявление · строки 1235–1235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442179"></a>

## Electra::FParserMKV::FMKVContentEncryption::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1236 · function

```
EParseResult Electra::FParserMKV::FMKVContentEncryption::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1236

```
1236 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442180"></a>

## Electra::FParserMKV::FMKVContentEncryption::GetContentEncAlgo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1238 · function

```
uint64 Electra::FParserMKV::FMKVContentEncryption::GetContentEncAlgo() const
```

AST · строки 1238–1239

```
1239 Возвращает ContentEncAlgo
```

<a id="sym-442181"></a>

## Electra::FParserMKV::FMKVContentEncryption::GetContentEncKeyID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1240 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVContentEncryption::GetContentEncKeyID() const
```

Границы Ctags · строки 1240–1241

```
1241 Возвращает ContentEncKeyID
```

<a id="sym-442182"></a>

## Electra::FParserMKV::FMKVContentEncryption::GetContentEncAESSettings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1242 · function

```
TMKVElementPtr<FMKVContentEncAESSettings> Electra::FParserMKV::FMKVContentEncryption::GetContentEncAESSettings() const
```

AST · строки 1242–1243

```
1243 Возвращает ContentEncAESSettings.Num() ? ContentEncAESSettings[0] : nullptr
```

<a id="sym-442183"></a>

## Electra::FParserMKV::FMKVContentCompression::FMKVContentCompression

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1264 · function

```
Electra::FParserMKV::FMKVContentCompression::FMKVContentCompression(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1264–1264

```
1264 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1264 Пустое тело функции.
```

<a id="sym-442184"></a>

## Electra::FParserMKV::FMKVContentCompression::~FMKVContentCompression

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1265 · prototype

```
Electra::FParserMKV::FMKVContentCompression::~FMKVContentCompression()
```

Явное объявление · строки 1265–1265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442185"></a>

## Electra::FParserMKV::FMKVContentCompression::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1266 · function

```
EParseResult Electra::FParserMKV::FMKVContentCompression::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1266

```
1266 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442186"></a>

## Electra::FParserMKV::FMKVContentCompression::GetContentCompAlgo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1268 · function

```
uint64 Electra::FParserMKV::FMKVContentCompression::GetContentCompAlgo() const
```

AST · строки 1268–1269

```
1269 Возвращает ContentCompAlgo
```

<a id="sym-442187"></a>

## Electra::FParserMKV::FMKVContentCompression::GetContentCompSettings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1270 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVContentCompression::GetContentCompSettings() const
```

Границы Ctags · строки 1270–1271

```
1271 Возвращает ContentCompSettings
```

<a id="sym-442188"></a>

## Electra::FParserMKV::FMKVContentEncoding::FMKVContentEncoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1290 · function

```
Electra::FParserMKV::FMKVContentEncoding::FMKVContentEncoding(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1290–1290

```
1290 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1290 Пустое тело функции.
```

<a id="sym-442189"></a>

## Electra::FParserMKV::FMKVContentEncoding::~FMKVContentEncoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1291 · prototype

```
Electra::FParserMKV::FMKVContentEncoding::~FMKVContentEncoding()
```

Явное объявление · строки 1291–1291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442190"></a>

## Electra::FParserMKV::FMKVContentEncoding::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1292 · function

```
EParseResult Electra::FParserMKV::FMKVContentEncoding::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1292

```
1292 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442191"></a>

## Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingOrder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1294 · function

```
uint64 Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingOrder() const
```

AST · строки 1294–1295

```
1295 Возвращает ContentEncodingOrder
```

<a id="sym-442192"></a>

## Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingScope

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1296 · function

```
uint64 Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingScope() const
```

AST · строки 1296–1297

```
1297 Возвращает ContentEncodingScope
```

<a id="sym-442193"></a>

## Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1298 · function

```
uint64 Electra::FParserMKV::FMKVContentEncoding::GetContentEncodingType() const
```

AST · строки 1298–1299

```
1299 Возвращает ContentEncodingType
```

<a id="sym-442194"></a>

## Electra::FParserMKV::FMKVContentEncoding::GetContentCompression

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1300 · function

```
TMKVElementPtr<FMKVContentCompression> Electra::FParserMKV::FMKVContentEncoding::GetContentCompression() const
```

AST · строки 1300–1301

```
1301 Возвращает ContentCompression.Num() ? ContentCompression[0] : nullptr
```

<a id="sym-442195"></a>

## Electra::FParserMKV::FMKVContentEncoding::GetContentEncryption

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1302 · function

```
TMKVElementPtr<FMKVContentEncryption> Electra::FParserMKV::FMKVContentEncoding::GetContentEncryption() const
```

AST · строки 1302–1303

```
1303 Возвращает ContentEncryption.Num() ? ContentEncryption[0] : nullptr
```

<a id="sym-442196"></a>

## Electra::FParserMKV::FMKVContentEncodings::FMKVContentEncodings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1328 · function

```
Electra::FParserMKV::FMKVContentEncodings::FMKVContentEncodings(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1328–1328

```
1328 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1328 Пустое тело функции.
```

<a id="sym-442197"></a>

## Electra::FParserMKV::FMKVContentEncodings::~FMKVContentEncodings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1329 · prototype

```
Electra::FParserMKV::FMKVContentEncodings::~FMKVContentEncodings()
```

Явное объявление · строки 1329–1329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442198"></a>

## Electra::FParserMKV::FMKVContentEncodings::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1330 · function

```
EParseResult Electra::FParserMKV::FMKVContentEncodings::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1330–1337

```
1332 Объявляет — EParseResult Result = ParseElementList(Elements, InReader);
1335 Вызывает ContentEncoding.StableSort([](const TMKVElementPtr<FMKVContentEncoding>& a, const TMKVElementPtr<FMKVContentEncoding>& b){return a->GetContentEncodingOrder() > b->GetContentEncodingOrder();})
1336 Возвращает Result
```

<a id="sym-442199"></a>

## Electra::FParserMKV::FMKVContentEncodings::ParseElement::__anon557f57930402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1335 · function

```
Electra::FParserMKV::FMKVContentEncodings::ParseElement::__anon557f57930402(const TMKVElementPtr<FMKVContentEncoding>& a, const TMKVElementPtr<FMKVContentEncoding>& b)
```

Лямбда AST · строки 1335–1335

```
1335 Захват лямбды — []
1335 Возвращает a->GetContentEncodingOrder() > b->GetContentEncodingOrder()
```

<a id="sym-442200"></a>

## Electra::FParserMKV::FMKVContentEncodings::GetContentEncoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1338 · function

```
const TArray<TMKVElementPtr<FMKVContentEncoding>> & Electra::FParserMKV::FMKVContentEncodings::GetContentEncoding() const
```

Границы Ctags · строки 1338–1339

```
1339 Возвращает ContentEncoding
```

<a id="sym-442201"></a>

## Electra::FParserMKV::FMKVTrackEntry::FMKVTrackEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1357 · function

```
Electra::FParserMKV::FMKVTrackEntry::FMKVTrackEntry(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1357–1357

```
1357 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1357 Пустое тело функции.
```

<a id="sym-442202"></a>

## Electra::FParserMKV::FMKVTrackEntry::~FMKVTrackEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1358 · prototype

```
Electra::FParserMKV::FMKVTrackEntry::~FMKVTrackEntry()
```

Явное объявление · строки 1358–1358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442203"></a>

## Electra::FParserMKV::FMKVTrackEntry::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1359 · function

```
EParseResult Electra::FParserMKV::FMKVTrackEntry::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1359–1364

```
1361 Объявляет — EParseResult Result = ParseElementList(Elements, InReader);
1362 Вызывает BCP47::ParseRFC5646Tag(LanguageTag, GetLanguage())
1363 Возвращает Result
```

<a id="sym-442204"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetTrackNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1366 · function

```
uint64 Electra::FParserMKV::FMKVTrackEntry::GetTrackNumber() const
```

AST · строки 1366–1367

```
1367 Возвращает TrackNumber
```

<a id="sym-442205"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetTrackType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1368 · function

```
uint64 Electra::FParserMKV::FMKVTrackEntry::GetTrackType() const
```

AST · строки 1368–1369

```
1369 Возвращает TrackType
```

<a id="sym-442206"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1370 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsEnabled() const
```

AST · строки 1370–1371

```
1371 Возвращает !!FlagEnabled
```

<a id="sym-442207"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsDefault

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1372 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsDefault() const
```

AST · строки 1372–1373

```
1373 Возвращает !!FlagDefault
```

<a id="sym-442208"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsForced

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1374 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsForced() const
```

AST · строки 1374–1375

```
1375 Возвращает !!FlagForced
```

<a id="sym-442209"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsHearingImpaired

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1376 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsHearingImpaired() const
```

AST · строки 1376–1377

```
1377 Возвращает !!FlagHearingImpaired
```

<a id="sym-442210"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsVisualImpaired

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1378 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsVisualImpaired() const
```

AST · строки 1378–1379

```
1379 Возвращает !!FlagVisualImpaired
```

<a id="sym-442211"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsTextDescription

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1380 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsTextDescription() const
```

AST · строки 1380–1381

```
1381 Возвращает !!FlagTextDescriptions
```

<a id="sym-442212"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsOriginal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1382 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsOriginal() const
```

AST · строки 1382–1383

```
1383 Возвращает !!FlagOriginal
```

<a id="sym-442213"></a>

## Electra::FParserMKV::FMKVTrackEntry::IsCommentary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1384 · function

```
bool Electra::FParserMKV::FMKVTrackEntry::IsCommentary() const
```

AST · строки 1384–1385

```
1385 Возвращает !!FlagCommentary
```

<a id="sym-442214"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetDefaultDurationNanos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1386 · function

```
uint64 Electra::FParserMKV::FMKVTrackEntry::GetDefaultDurationNanos() const
```

AST · строки 1386–1387

```
1387 Возвращает DefaultDuration
```

<a id="sym-442215"></a>

## Electra::FParserMKV::FMKVTrackEntry::SetDefaultDurationNanos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1388 · function

```
void Electra::FParserMKV::FMKVTrackEntry::SetDefaultDurationNanos(uint64 InDefaultDuration)
```

Выполняет присваивание DefaultDuration из InDefaultDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1388–1389

```
1389 Записывает в DefaultDuration значение InDefaultDuration
```

<a id="sym-442216"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetCodecDelayNanos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1390 · function

```
uint64 Electra::FParserMKV::FMKVTrackEntry::GetCodecDelayNanos() const
```

AST · строки 1390–1391

```
1391 Возвращает CodecDelay
```

<a id="sym-442217"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1392 · function

```
const FString & Electra::FParserMKV::FMKVTrackEntry::GetName() const
```

Границы Ctags · строки 1392–1393

```
1393 Возвращает Name
```

<a id="sym-442218"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1394 · function

```
const FString & Electra::FParserMKV::FMKVTrackEntry::GetLanguage() const
```

Границы Ctags · строки 1394–1395

```
1395 Возвращает LanguageBCP47.Len() ? LanguageBCP47 : Language
```

<a id="sym-442219"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1396 · function

```
const BCP47::FLanguageTag & Electra::FParserMKV::FMKVTrackEntry::GetLanguageTag() const
```

Границы Ctags · строки 1396–1397

```
1397 Возвращает LanguageTag
```

<a id="sym-442220"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetCodecID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1398 · function

```
const FString & Electra::FParserMKV::FMKVTrackEntry::GetCodecID() const
```

Границы Ctags · строки 1398–1399

```
1399 Возвращает CodecID
```

<a id="sym-442221"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetCodecPrivate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1400 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVTrackEntry::GetCodecPrivate() const
```

Границы Ctags · строки 1400–1401

```
1401 Возвращает CodecPrivate
```

<a id="sym-442222"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1402 · function

```
TMKVElementPtr<FMKVVideo> Electra::FParserMKV::FMKVTrackEntry::GetVideo() const
```

AST · строки 1402–1403

```
1403 Возвращает Videos.Num() ? Videos[0] : nullptr
```

<a id="sym-442223"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1404 · function

```
TMKVElementPtr<FMKVAudio> Electra::FParserMKV::FMKVTrackEntry::GetAudio() const
```

AST · строки 1404–1405

```
1405 Возвращает Audios.Num() ? Audios[0] : nullptr
```

<a id="sym-442224"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetContentEncodings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1406 · function

```
TMKVElementPtr<FMKVContentEncodings> Electra::FParserMKV::FMKVTrackEntry::GetContentEncodings() const
```

AST · строки 1406–1407

```
1407 Возвращает ContentEncodings.Num() ? ContentEncodings[0] : nullptr
```

<a id="sym-442225"></a>

## Electra::FParserMKV::FMKVTrackEntry::GetTrackTimestampScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1408 · function

```
double Electra::FParserMKV::FMKVTrackEntry::GetTrackTimestampScale() const
```

AST · строки 1408–1409

```
1409 Возвращает TrackTimestampScale
```

<a id="sym-442226"></a>

## Electra::FParserMKV::FMKVTracks::FMKVTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1482 · function

```
Electra::FParserMKV::FMKVTracks::FMKVTracks(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1482–1482

```
1482 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1482 Пустое тело функции.
```

<a id="sym-442227"></a>

## Electra::FParserMKV::FMKVTracks::~FMKVTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1483 · prototype

```
Electra::FParserMKV::FMKVTracks::~FMKVTracks()
```

Явное объявление · строки 1483–1483

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442228"></a>

## Electra::FParserMKV::FMKVTracks::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1484 · function

```
EParseResult Electra::FParserMKV::FMKVTracks::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1484

```
1484 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442229"></a>

## Electra::FParserMKV::FMKVTracks::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1486 · function

```
int32 Electra::FParserMKV::FMKVTracks::GetNumberOfTracks() const
```

Возвращает результат Tracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1487

```
1487 Возвращает Tracks.Num()
```

<a id="sym-442230"></a>

## Electra::FParserMKV::FMKVTracks::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1488 · function

```
TMKVElementPtr<FMKVTrackEntry> Electra::FParserMKV::FMKVTracks::GetTrackByIndex(int32 InIndex) const
```

AST · строки 1488–1489

```
1489 Возвращает InIndex >= 0 && InIndex < GetNumberOfTracks() ? Tracks[InIndex] : nullptr
```

<a id="sym-442231"></a>

## Electra::FParserMKV::FMKVAttachedFile::FMKVAttachedFile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1505 · function

```
Electra::FParserMKV::FMKVAttachedFile::FMKVAttachedFile(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1505–1505

```
1505 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1505 Пустое тело функции.
```

<a id="sym-442232"></a>

## Electra::FParserMKV::FMKVAttachedFile::~FMKVAttachedFile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1506 · prototype

```
Electra::FParserMKV::FMKVAttachedFile::~FMKVAttachedFile()
```

Явное объявление · строки 1506–1506

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442233"></a>

## Electra::FParserMKV::FMKVAttachedFile::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1507 · function

```
EParseResult Electra::FParserMKV::FMKVAttachedFile::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1507–1507

```
1507 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442234"></a>

## Electra::FParserMKV::FMKVAttachments::FMKVAttachments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1533 · function

```
Electra::FParserMKV::FMKVAttachments::FMKVAttachments(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1533–1533

```
1533 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1533 Пустое тело функции.
```

<a id="sym-442235"></a>

## Electra::FParserMKV::FMKVAttachments::~FMKVAttachments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1534 · prototype

```
Electra::FParserMKV::FMKVAttachments::~FMKVAttachments()
```

Явное объявление · строки 1534–1534

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442236"></a>

## Electra::FParserMKV::FMKVAttachments::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1535 · function

```
EParseResult Electra::FParserMKV::FMKVAttachments::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1535

```
1535 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442237"></a>

## Electra::FParserMKV::FMKVChapters::FMKVChapters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1553 · function

```
Electra::FParserMKV::FMKVChapters::FMKVChapters(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1553–1553

```
1553 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1553 Пустое тело функции.
```

<a id="sym-442238"></a>

## Electra::FParserMKV::FMKVChapters::~FMKVChapters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1554 · prototype

```
Electra::FParserMKV::FMKVChapters::~FMKVChapters()
```

Явное объявление · строки 1554–1554

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442239"></a>

## Electra::FParserMKV::FMKVChapters::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1555 · function

```
EParseResult Electra::FParserMKV::FMKVChapters::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1555–1559

```
1558 Возвращает InReader->FetchSkipOver(ByteSize) ? EParseResult::Ok : EParseResult::Error
```

<a id="sym-442240"></a>

## Electra::FParserMKV::FMKVSimpleTag::FMKVSimpleTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1571 · function

```
Electra::FParserMKV::FMKVSimpleTag::FMKVSimpleTag(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1571–1571

```
1571 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1571 Пустое тело функции.
```

<a id="sym-442241"></a>

## Electra::FParserMKV::FMKVSimpleTag::~FMKVSimpleTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1572 · prototype

```
Electra::FParserMKV::FMKVSimpleTag::~FMKVSimpleTag()
```

Явное объявление · строки 1572–1572

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442242"></a>

## Electra::FParserMKV::FMKVSimpleTag::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1573 · function

```
EParseResult Electra::FParserMKV::FMKVSimpleTag::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1573–1573

```
1573 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442243"></a>

## Electra::FParserMKV::FMKVTargets::FMKVTargets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1601 · function

```
Electra::FParserMKV::FMKVTargets::FMKVTargets(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1601–1601

```
1601 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1601 Пустое тело функции.
```

<a id="sym-442244"></a>

## Electra::FParserMKV::FMKVTargets::~FMKVTargets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1602 · prototype

```
Electra::FParserMKV::FMKVTargets::~FMKVTargets()
```

Явное объявление · строки 1602–1602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442245"></a>

## Electra::FParserMKV::FMKVTargets::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1603 · function

```
EParseResult Electra::FParserMKV::FMKVTargets::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1603

```
1603 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442246"></a>

## Electra::FParserMKV::FMKVTag::FMKVTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1631 · function

```
Electra::FParserMKV::FMKVTag::FMKVTag(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1631–1631

```
1631 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1631 Пустое тело функции.
```

<a id="sym-442247"></a>

## Electra::FParserMKV::FMKVTag::~FMKVTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1632 · prototype

```
Electra::FParserMKV::FMKVTag::~FMKVTag()
```

Явное объявление · строки 1632–1632

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442248"></a>

## Electra::FParserMKV::FMKVTag::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1633 · function

```
EParseResult Electra::FParserMKV::FMKVTag::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1633

```
1633 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442249"></a>

## Electra::FParserMKV::FMKVTags::FMKVTags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1653 · function

```
Electra::FParserMKV::FMKVTags::FMKVTags(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1653–1653

```
1653 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1653 Пустое тело функции.
```

<a id="sym-442250"></a>

## Electra::FParserMKV::FMKVTags::~FMKVTags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1654 · prototype

```
Electra::FParserMKV::FMKVTags::~FMKVTags()
```

Явное объявление · строки 1654–1654

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442251"></a>

## Electra::FParserMKV::FMKVTags::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1655 · function

```
EParseResult Electra::FParserMKV::FMKVTags::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1655–1655

```
1655 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442252"></a>

## Electra::FParserMKV::FMKVCueReference::FMKVCueReference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1673 · function

```
Electra::FParserMKV::FMKVCueReference::FMKVCueReference(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1673–1673

```
1673 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1673 Пустое тело функции.
```

<a id="sym-442253"></a>

## Electra::FParserMKV::FMKVCueReference::~FMKVCueReference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1674 · prototype

```
Electra::FParserMKV::FMKVCueReference::~FMKVCueReference()
```

Явное объявление · строки 1674–1674

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442254"></a>

## Electra::FParserMKV::FMKVCueReference::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1675 · function

```
EParseResult Electra::FParserMKV::FMKVCueReference::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1675–1675

```
1675 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442255"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::FMKVCueTrackPositions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1693 · function

```
Electra::FParserMKV::FMKVCueTrackPositions::FMKVCueTrackPositions(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1693–1693

```
1693 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1693 Пустое тело функции.
```

<a id="sym-442256"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::~FMKVCueTrackPositions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1694 · prototype

```
Electra::FParserMKV::FMKVCueTrackPositions::~FMKVCueTrackPositions()
```

Явное объявление · строки 1694–1694

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442257"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1695 · function

```
EParseResult Electra::FParserMKV::FMKVCueTrackPositions::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1695–1695

```
1695 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442258"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::GetCueTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1697 · function

```
uint64 Electra::FParserMKV::FMKVCueTrackPositions::GetCueTrack() const
```

AST · строки 1697–1698

```
1698 Возвращает CueTrack
```

<a id="sym-442259"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::GetCueClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1699 · function

```
uint64 Electra::FParserMKV::FMKVCueTrackPositions::GetCueClusterPosition() const
```

AST · строки 1699–1700

```
1700 Возвращает CueClusterPosition
```

<a id="sym-442260"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::SetCueTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1701 · function

```
void Electra::FParserMKV::FMKVCueTrackPositions::SetCueTrack(uint64 InCueTrack)
```

Выполняет присваивание CueTrack из InCueTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1701–1702

```
1702 Записывает в CueTrack значение InCueTrack
```

<a id="sym-442261"></a>

## Electra::FParserMKV::FMKVCueTrackPositions::SetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1703 · function

```
void Electra::FParserMKV::FMKVCueTrackPositions::SetClusterPosition(uint64 InCueClusterPosition)
```

Выполняет присваивание CueClusterPosition из InCueClusterPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1703–1704

```
1704 Записывает в CueClusterPosition значение InCueClusterPosition
```

<a id="sym-442262"></a>

## Electra::FParserMKV::FMKVCuePoint::FMKVCuePoint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1733 · function

```
Electra::FParserMKV::FMKVCuePoint::FMKVCuePoint(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1733–1733

```
1733 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1733 Пустое тело функции.
```

<a id="sym-442263"></a>

## Electra::FParserMKV::FMKVCuePoint::~FMKVCuePoint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1734 · prototype

```
Electra::FParserMKV::FMKVCuePoint::~FMKVCuePoint()
```

Явное объявление · строки 1734–1734

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442264"></a>

## Electra::FParserMKV::FMKVCuePoint::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1735 · function

```
EParseResult Electra::FParserMKV::FMKVCuePoint::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1735–1735

```
1735 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442265"></a>

## Electra::FParserMKV::FMKVCuePoint::GetCueTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1737 · function

```
uint64 Electra::FParserMKV::FMKVCuePoint::GetCueTime() const
```

AST · строки 1737–1738

```
1738 Возвращает CueTime
```

<a id="sym-442266"></a>

## Electra::FParserMKV::FMKVCuePoint::SetCueTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1739 · function

```
void Electra::FParserMKV::FMKVCuePoint::SetCueTime(uint64 InCueTime)
```

Выполняет присваивание CueTime из InCueTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1739–1740

```
1740 Записывает в CueTime значение InCueTime
```

<a id="sym-442267"></a>

## Electra::FParserMKV::FMKVCuePoint::GetCueTrackPositions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1741 · function

```
const TArray<TMKVUniquePtr<FMKVCueTrackPositions>> & Electra::FParserMKV::FMKVCuePoint::GetCueTrackPositions() const
```

Границы Ctags · строки 1741–1742

```
1742 Возвращает CueTrackPositions
```

<a id="sym-442268"></a>

## Electra::FParserMKV::FMKVCuePoint::IsEmpty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1743 · function

```
bool Electra::FParserMKV::FMKVCuePoint::IsEmpty() const
```

Возвращает результат CueTrackPositions.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1743–1744

```
1744 Возвращает CueTrackPositions.IsEmpty()
```

<a id="sym-442269"></a>

## Electra::FParserMKV::FMKVCuePoint::GetUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1745 · function

```
uint32 Electra::FParserMKV::FMKVCuePoint::GetUniqueID() const
```

AST · строки 1745–1746

```
1746 Возвращает UniqueID
```

<a id="sym-442270"></a>

## Electra::FParserMKV::FMKVCuePoint::SetUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1747 · function

```
void Electra::FParserMKV::FMKVCuePoint::SetUniqueID(uint32 InID)
```

Выполняет присваивание UniqueID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1747–1748

```
1748 Записывает в UniqueID значение InID
```

<a id="sym-442271"></a>

## Electra::FParserMKV::FMKVCuePoint::MoveTrackPositionsTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1749 · function

```
void Electra::FParserMKV::FMKVCuePoint::MoveTrackPositionsTo(FMKVCuePoint * DestinationCuePoint)
```

AST · строки 1749–1757

```
1751 Объявляет — TArray<TMKVUniquePtr<FMKVCueTrackPositions>>& Destination = DestinationCuePoint->CueTrackPositions;
1752 Цикл — for(int32 i=0; i<CueTrackPositions.Num(); ++i)
1754   Вызывает Destination.Emplace(TMKVUniquePtr<FMKVCueTrackPositions>(CueTrackPositions[i].Release()))
1756 Вызывает CueTrackPositions.Empty()
```

<a id="sym-442272"></a>

## Electra::FParserMKV::FMKVCuePoint::AddCuePosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1758 · function

```
void Electra::FParserMKV::FMKVCuePoint::AddCuePosition(uint64 InTrackID,int64 InCueRelativePosition,uint64 InCueBlockNumber,int64 InClusterPosition)
```

AST · строки 1758–1773

```
1761 Цикл — for(int32 i=0; i<CueTrackPositions.Num(); ++i)
1763   Если (CueTrackPositions[i]->GetCueTrack() == InTrackID && CueTrackPositions[i]->GetCueClusterPosition() == InClusterPosition)
1766     Завершает вызов без значения
1769 Объявляет — TMKVUniquePtr<FMKVCueTrackPositions> ctp = MakeMKVUniquePtr<FMKVCueTrackPositions>(MKV_CueTrackPositions.ID, 0, 0);
1770 Вызывает ctp->SetCueTrack(InTrackID)
1771 Вызывает ctp->SetClusterPosition((uint64)InClusterPosition)
1772 Вызывает CueTrackPositions.Emplace(MoveTemp(ctp))
```

<a id="sym-442273"></a>

## Electra::FParserMKV::FMKVCues::FMKVCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1794 · function

```
Electra::FParserMKV::FMKVCues::FMKVCues(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1794–1794

```
1794 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1794 Пустое тело функции.
```

<a id="sym-442274"></a>

## Electra::FParserMKV::FMKVCues::~FMKVCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1795 · prototype

```
Electra::FParserMKV::FMKVCues::~FMKVCues()
```

Явное объявление · строки 1795–1795

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442275"></a>

## Electra::FParserMKV::FMKVCues::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1796 · function

```
EParseResult Electra::FParserMKV::FMKVCues::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1796–1804

```
1798 Объявляет — EParseResult Result = ParseElementList(Elements, InReader);
1799 Если (Result == EParseResult::Ok)
1801   Вызывает CombineCueTimes()
1803 Возвращает Result
```

<a id="sym-442276"></a>

## Electra::FParserMKV::FMKVCues::GetCuePoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1806 · function

```
const TArray<TMKVUniquePtr<FMKVCuePoint>> & Electra::FParserMKV::FMKVCues::GetCuePoints() const
```

Границы Ctags · строки 1806–1807

```
1807 Возвращает CuePoints
```

<a id="sym-442277"></a>

## Electra::FParserMKV::FMKVCues::AddCue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1808 · function

```
void Electra::FParserMKV::FMKVCues::AddCue(int64 InCueTimestamp,uint64 InTrackID,int64 InCueRelativePosition,uint64 InCueBlockNumber,int64 InClusterPosition,uint32 & InOutNextCueUniqueID)
```

AST · строки 1808–1839

```
1811 Объявляет — FMKVCuePoint* cp = nullptr;
1812 Объявляет — int32 Index = 0;
1813 Цикл — for(int32 iMax=CuePoints.Num(); Index<iMax; ++Index)
1815   Объявляет — const int64 ct = (int64) CuePoints[Index]->GetCueTime();
1816   Если (ct < InCueTimestamp)
1818     Переходит к следующей итерации — continue;
1820   Иначе
1820     Если (ct == InCueTimestamp)
1822       Записывает в cp значение CuePoints[Index].Get()
1823       Выходит из ближайшего цикла или switch — break;
1825     Иначе
1827       Выходит из ближайшего цикла или switch — break;
1830 Если (!cp)
1832   Объявляет — TMKVUniquePtr<FMKVCuePoint> NewCuePoint = MakeMKVUniquePtr<FMKVCuePoint>(MKV_CuePoint.ID, 0, 0);
1833   Записывает в cp значение NewCuePoint.Get()
1834   Вызывает cp->SetCueTime((uint64)InCueTimestamp)
1835   Вызывает cp->SetUniqueID(++InOutNextCueUniqueID)
1836   Вызывает CuePoints.Insert(MoveTemp(NewCuePoint), Index)
1838 Вызывает cp->AddCuePosition(InTrackID, InCueRelativePosition, InCueBlockNumber, InClusterPosition)
```

<a id="sym-442278"></a>

## Electra::FParserMKV::FMKVCues::DebugRemoveCuesByIndexRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1841 · function

```
void Electra::FParserMKV::FMKVCues::DebugRemoveCuesByIndexRange(const TRangeSet<int32> & InRanges)
```

AST · строки 1841–1851

```
1843 Цикл — for(int32 i=0; i<CuePoints.Num(); ++i)
1845   Если (InRanges.Contains(i))
1847     Вызывает CuePoints[i].Reset()
1850 Вызывает Compact()
```

<a id="sym-442279"></a>

## Electra::FParserMKV::FMKVCues::SortCuePoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1854 · function

```
void Electra::FParserMKV::FMKVCues::SortCuePoints()
```

AST · строки 1854–1857

```
1856 Вызывает CuePoints.StableSort([](const TMKVUniquePtr<FMKVCuePoint>& a, const TMKVUniquePtr<FMKVCuePoint>& b){return a->GetCueTime() < b->GetCueTime();})
```

<a id="sym-442280"></a>

## Electra::FParserMKV::FMKVCues::SortCuePoints::__anon557f57930502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1856 · function

```
Electra::FParserMKV::FMKVCues::SortCuePoints::__anon557f57930502(const TMKVUniquePtr<FMKVCuePoint>& a, const TMKVUniquePtr<FMKVCuePoint>& b)
```

Лямбда AST · строки 1856–1856

```
1856 Захват лямбды — []
1856 Возвращает a->GetCueTime() < b->GetCueTime()
```

<a id="sym-442281"></a>

## Electra::FParserMKV::FMKVCues::Compact

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1858 · function

```
void Electra::FParserMKV::FMKVCues::Compact()
```

AST · строки 1858–1868

```
1860 Цикл — for(int32 i=0; i<CuePoints.Num(); ++i)
1862   Если (!CuePoints[i].IsValid() || CuePoints[i]->IsEmpty())
1864     Вызывает CuePoints.RemoveAt(i)
1865     Операция — --i
```

<a id="sym-442282"></a>

## Electra::FParserMKV::FMKVCues::CombineCueTimes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1870 · function

```
void Electra::FParserMKV::FMKVCues::CombineCueTimes()
```

AST · строки 1870–1891

```
1873 Вызывает SortCuePoints()
1874 Цикл — for(int32 i=0; i<CuePoints.Num()-1; )
1876   Объявляет — int32 j = i + 1;
1877   Цикл — for(; j<CuePoints.Num(); ++j)
1879     Если (CuePoints[i]->GetCueTime() != CuePoints[j]->GetCueTime())
1881       Выходит из ближайшего цикла или switch — break;
1884     Вызывает CuePoints[j]->MoveTrackPositionsTo(CuePoints[i].Get())
1886   Записывает в i значение j
1890 Вызывает Compact()
```

<a id="sym-442283"></a>

## Electra::FParserMKV::FMKVBlockMore::FMKVBlockMore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1907 · function

```
Electra::FParserMKV::FMKVBlockMore::FMKVBlockMore(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1907–1907

```
1907 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1907 Пустое тело функции.
```

<a id="sym-442284"></a>

## Electra::FParserMKV::FMKVBlockMore::~FMKVBlockMore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1908 · prototype

```
Electra::FParserMKV::FMKVBlockMore::~FMKVBlockMore()
```

Явное объявление · строки 1908–1908

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442285"></a>

## Electra::FParserMKV::FMKVBlockMore::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1909 · function

```
EParseResult Electra::FParserMKV::FMKVBlockMore::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1909

```
1909 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442286"></a>

## Electra::FParserMKV::FMKVBlockMore::GetBlockAddID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1911 · function

```
uint64 Electra::FParserMKV::FMKVBlockMore::GetBlockAddID() const
```

AST · строки 1911–1912

```
1912 Возвращает BlockAddID
```

<a id="sym-442287"></a>

## Electra::FParserMKV::FMKVBlockMore::GetBlockAdditional

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1913 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVBlockMore::GetBlockAdditional() const
```

Границы Ctags · строки 1913–1914

```
1914 Возвращает BlockAdditional
```

<a id="sym-442288"></a>

## Electra::FParserMKV::FMKVBlockAdditions::FMKVBlockAdditions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1933 · function

```
Electra::FParserMKV::FMKVBlockAdditions::FMKVBlockAdditions(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1933–1933

```
1933 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1933 Пустое тело функции.
```

<a id="sym-442289"></a>

## Electra::FParserMKV::FMKVBlockAdditions::~FMKVBlockAdditions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1934 · prototype

```
Electra::FParserMKV::FMKVBlockAdditions::~FMKVBlockAdditions()
```

Явное объявление · строки 1934–1934

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442290"></a>

## Electra::FParserMKV::FMKVBlockAdditions::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1935 · function

```
EParseResult Electra::FParserMKV::FMKVBlockAdditions::ParseElement(IMKVFetcher * InReader)
```

Возвращает результат ParseElementList с аргументами Elements, InReader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1935–1935

```
1935 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442291"></a>

## Electra::FParserMKV::FMKVBlockAdditions::GetBlockMore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1937 · function

```
const TArray<TMKVUniquePtr<FMKVBlockMore>> & Electra::FParserMKV::FMKVBlockAdditions::GetBlockMore() const
```

Границы Ctags · строки 1937–1938

```
1938 Возвращает BlockMore
```

<a id="sym-442292"></a>

## Electra::FParserMKV::FMKVSegment::FMKVSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1955 · function

```
Electra::FParserMKV::FMKVSegment::FMKVSegment(uint32 InID,int64 InByteOffset,int64 InByteSize)
```

AST · строки 1955–1955

```
1955 Инициализирует — : FMKVEBMLElement(InID, InByteOffset, InByteSize)
1955 Пустое тело функции.
```

<a id="sym-442293"></a>

## Electra::FParserMKV::FMKVSegment::~FMKVSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1956 · prototype

```
Electra::FParserMKV::FMKVSegment::~FMKVSegment()
```

Явное объявление · строки 1956–1956

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442294"></a>

## Electra::FParserMKV::FMKVSegment::ParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1957 · function

```
EParseResult Electra::FParserMKV::FMKVSegment::ParseElement(IMKVFetcher * InReader)
```

AST · строки 1957–1961

```
1959 Записывает в ElementOffset значение InReader->FetchCurrentOffset() - ByteOffset
1960 Возвращает ParseElementList(Elements, InReader)
```

<a id="sym-442295"></a>

## Electra::FParserMKV::FMKVSegment::HaveSeekHead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1963 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveSeekHead() const
```

AST · строки 1963–1964

```
1964 Возвращает !!SeekHeads.Num()
```

<a id="sym-442296"></a>

## Electra::FParserMKV::FMKVSegment::HaveInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1965 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveInfo() const
```

AST · строки 1965–1966

```
1966 Возвращает !!Infos.Num()
```

<a id="sym-442297"></a>

## Electra::FParserMKV::FMKVSegment::HaveTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1967 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveTracks() const
```

AST · строки 1967–1968

```
1968 Возвращает !!Tracks.Num()
```

<a id="sym-442298"></a>

## Electra::FParserMKV::FMKVSegment::HaveCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1969 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveCues() const
```

AST · строки 1969–1970

```
1970 Возвращает !!Cues.Num()
```

<a id="sym-442299"></a>

## Electra::FParserMKV::FMKVSegment::HaveTags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1971 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveTags() const
```

AST · строки 1971–1972

```
1972 Возвращает !!Tags.Num()
```

<a id="sym-442300"></a>

## Electra::FParserMKV::FMKVSegment::HaveAttachments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1973 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveAttachments() const
```

AST · строки 1973–1974

```
1974 Возвращает !!Attachments.Num()
```

<a id="sym-442301"></a>

## Electra::FParserMKV::FMKVSegment::HaveChapters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1975 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveChapters() const
```

AST · строки 1975–1976

```
1976 Возвращает !!Chapters.Num()
```

<a id="sym-442302"></a>

## Electra::FParserMKV::FMKVSegment::GetSeekHead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1978 · function

```
TMKVElementPtr<const FMKVSeekHead> Electra::FParserMKV::FMKVSegment::GetSeekHead() const
```

AST · строки 1978–1979

```
1979 Возвращает HaveSeekHead() ? SeekHeads[0] : nullptr
```

<a id="sym-442303"></a>

## Electra::FParserMKV::FMKVSegment::GetInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1980 · function

```
TMKVElementPtr<const FMKVInfo> Electra::FParserMKV::FMKVSegment::GetInfo() const
```

AST · строки 1980–1981

```
1981 Возвращает HaveInfo() ? Infos[0] : nullptr
```

<a id="sym-442304"></a>

## Electra::FParserMKV::FMKVSegment::GetTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1982 · function

```
TMKVElementPtr<const FMKVTracks> Electra::FParserMKV::FMKVSegment::GetTracks() const
```

AST · строки 1982–1983

```
1983 Возвращает HaveTracks() ? Tracks[0] : nullptr
```

<a id="sym-442305"></a>

## Electra::FParserMKV::FMKVSegment::GetAttachments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1984 · function

```
TMKVElementPtr<const FMKVAttachments> Electra::FParserMKV::FMKVSegment::GetAttachments() const
```

AST · строки 1984–1985

```
1985 Возвращает HaveAttachments() ? Attachments[0] : nullptr
```

<a id="sym-442306"></a>

## Electra::FParserMKV::FMKVSegment::GetTags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1986 · function

```
TMKVElementPtr<const FMKVTags> Electra::FParserMKV::FMKVSegment::GetTags() const
```

AST · строки 1986–1987

```
1987 Возвращает HaveTags() ? Tags[0] : nullptr
```

<a id="sym-442307"></a>

## Electra::FParserMKV::FMKVSegment::GetCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1988 · function

```
TMKVElementPtr<const FMKVCues> Electra::FParserMKV::FMKVSegment::GetCues() const
```

AST · строки 1988–1989

```
1989 Возвращает HaveCues() ? Cues[0] : nullptr
```

<a id="sym-442308"></a>

## Electra::FParserMKV::FMKVSegment::GetCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1990 · function

```
TMKVElementPtr<FMKVCues> Electra::FParserMKV::FMKVSegment::GetCues()
```

AST · строки 1990–1991

```
1991 Возвращает HaveCues() ? Cues[0] : nullptr
```

<a id="sym-442309"></a>

## Electra::FParserMKV::FMKVSegment::LoadMissingElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1993 · prototype

```
EParseResult Electra::FParserMKV::FMKVSegment::LoadMissingElements(IMKVFetcher * InReader,EParserFlags InFlags)
```

[Разбор связанной реализации](symbols-0443.md#sym-442426)

<a id="sym-442310"></a>

## Electra::FParserMKV::FMKVSegment::GetOrCreateCues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 1994 · function

```
TMKVElementPtr<FMKVCues> Electra::FParserMKV::FMKVSegment::GetOrCreateCues()
```

AST · строки 1994–2001

```
1996 Если (Cues.IsEmpty())
1998   Вызывает Cues.Emplace(MakeMKVElementPtr<FMKVCues>(MKV_Cues.ID, 0, 0))
2000 Возвращает Cues[0]
```

<a id="sym-442311"></a>

## Electra::FParserMKV::FMKVSegment::LoadAndParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2003 · prototype

```
EParseResult Electra::FParserMKV::FMKVSegment::LoadAndParseElement(uint32 InElementID,IMKVFetcher * InReader)
```

[Разбор связанной реализации](symbols-0443.md#sym-442425)

<a id="sym-442312"></a>

## Electra::FParserMKV::FMKVSegment::HaveTopLevelElementByID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2004 · function

```
bool Electra::FParserMKV::FMKVSegment::HaveTopLevelElementByID(uint32 InID) const
```

AST · строки 2004–2013

```
2006 Если (InID == MKV_Info.ID)
2006   Возвращает HaveInfo()
2007 Иначе
2007   Если (InID == MKV_Tracks.ID)
2007     Возвращает HaveTracks()
2008   Иначе
2008     Если (InID == MKV_Attachments.ID)
2008       Возвращает HaveAttachments()
2009     Иначе
2009       Если (InID == MKV_Tags.ID)
2009         Возвращает HaveTags()
2010       Иначе
2010         Если (InID == MKV_Cues.ID)
2010           Возвращает HaveCues()
2011         Иначе
2011           Если (InID == MKV_Chapters.ID)
2011             Возвращает HaveChapters()
2012           Иначе
2012             Возвращает false
```

<a id="sym-442313"></a>

## Electra::FParserMKV::FMKVCueIterator::~FMKVCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2041 · function

```
Electra::FParserMKV::FMKVCueIterator::~FMKVCueIterator()
```

AST · строки 2041–2041

```
2041 Пустое тело функции.
```

<a id="sym-442314"></a>

## Electra::FParserMKV::FMKVCueIterator::FMKVCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2042 · function

```
Electra::FParserMKV::FMKVCueIterator::FMKVCueIterator(const FMKVTrack * InParentTrack,int64 InTotalFilesize)
```

AST · строки 2042–2048

```
2042 Инициализирует — : ParentTrack(InParentTrack), TotalFilesize(InTotalFilesize)
2044 Если (InParentTrack)
2046   Записывает в TrackID значение InParentTrack->QuickInfo.AlternateCueTrackID ? InParentTrack->QuickInfo.AlternateCueTrackID : InParentTrack->GetID()
```

<a id="sym-442315"></a>

## Electra::FParserMKV::FMKVCueIterator::FMKVCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2049 · function

```
Electra::FParserMKV::FMKVCueIterator::FMKVCueIterator(const FMKVCueIterator & rhs)
```

Передаёт управление AssignFrom с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 2049–2052

```
2051 Вызывает AssignFrom(rhs)
```

<a id="sym-442316"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2054 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode)
```

[Разбор связанной реализации](symbols-0443.md#sym-442443)

<a id="sym-442317"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2055 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtFirst()
```

[Разбор связанной реализации](symbols-0443.md#sym-442444)

<a id="sym-442318"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2056 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtUniqueID(uint32 CueUniqueID)
```

[Разбор связанной реализации](symbols-0443.md#sym-442445)

<a id="sym-442319"></a>

## Electra::FParserMKV::FMKVCueIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2057 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::Next()
```

[Разбор связанной реализации](symbols-0443.md#sym-442446)

<a id="sym-442320"></a>

## Electra::FParserMKV::FMKVCueIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2059 · prototype

```
bool Electra::FParserMKV::FMKVCueIterator::IsAtEOS() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442447)

<a id="sym-442321"></a>

## Electra::FParserMKV::FMKVCueIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2060 · prototype

```
const ITrack * Electra::FParserMKV::FMKVCueIterator::GetTrack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-442322"></a>

## Electra::FParserMKV::FMKVCueIterator::GetTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2061 · prototype

```
FTimeValue Electra::FParserMKV::FMKVCueIterator::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442449)

<a id="sym-442323"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2062 · prototype

```
int64 Electra::FParserMKV::FMKVCueIterator::GetClusterFileOffset() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442450)

<a id="sym-442324"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2063 · prototype

```
int64 Electra::FParserMKV::FMKVCueIterator::GetClusterFileSize() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442451)

<a id="sym-442325"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2064 · prototype

```
FTimeValue Electra::FParserMKV::FMKVCueIterator::GetClusterDuration() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442452)

<a id="sym-442326"></a>

## Electra::FParserMKV::FMKVCueIterator::IsLastCluster

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2065 · prototype

```
bool Electra::FParserMKV::FMKVCueIterator::IsLastCluster() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442453)

<a id="sym-442327"></a>

## Electra::FParserMKV::FMKVCueIterator::GetUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2066 · function

```
uint32 Electra::FParserMKV::FMKVCueIterator::GetUniqueID() const
```

AST · строки 2066–2067

```
2067 Возвращает ThisCueUniqueID
```

<a id="sym-442328"></a>

## Electra::FParserMKV::FMKVCueIterator::GetNextUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2068 · function

```
uint32 Electra::FParserMKV::FMKVCueIterator::GetNextUniqueID() const
```

AST · строки 2068–2069

```
2069 Возвращает NextCueUniqueID
```

<a id="sym-442329"></a>

## Electra::FParserMKV::FMKVCueIterator::IsValid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2071 · function

```
bool Electra::FParserMKV::FMKVCueIterator::IsValid() const
```

AST · строки 2071–2074

```
2073 Возвращает ThisCueUniqueID != ~0U
```

<a id="sym-442330"></a>

## Electra::FParserMKV::FMKVCueIterator::AssignFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2075 · function

```
void Electra::FParserMKV::FMKVCueIterator::AssignFrom(const FMKVCueIterator & rhs)
```

AST · строки 2075–2087

```
2077 Записывает в ParentTrack значение rhs.ParentTrack
2078 Записывает в TrackID значение rhs.TrackID
2079 Записывает в TimestampScale значение rhs.TimestampScale
2080 Записывает в ThisCueUniqueID значение rhs.ThisCueUniqueID
2081 Записывает в NextCueUniqueID значение rhs.NextCueUniqueID
2082 Записывает в CueTime значение rhs.CueTime
2083 Записывает в ClusterDuration значение rhs.ClusterDuration
2084 Записывает в ClusterFileOffset значение rhs.ClusterFileOffset
2085 Записывает в ClusterFileSize значение rhs.ClusterFileSize
2086 Записывает в TotalFilesize значение rhs.TotalFilesize
```

<a id="sym-442331"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2088 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode)
```

[Разбор связанной реализации](symbols-0443.md#sym-442441)

<a id="sym-442332"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2089 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtFirst()
```

[Разбор связанной реализации](symbols-0443.md#sym-442438)

<a id="sym-442333"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2090 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtUniqueID(uint32 InUniqueID)
```

[Разбор связанной реализации](symbols-0443.md#sym-442439)

<a id="sym-442334"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalNext

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2091 · prototype

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalNext()
```

[Разбор связанной реализации](symbols-0443.md#sym-442440)

<a id="sym-442335"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalSetupWithNextCluster

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2092 · prototype

```
void Electra::FParserMKV::FMKVCueIterator::InternalSetupWithNextCluster()
```

[Разбор связанной реализации](symbols-0443.md#sym-442442)

<a id="sym-442336"></a>

## Electra::FParserMKV::FMKVTrack::~FMKVTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2122 · function

```
Electra::FParserMKV::FMKVTrack::~FMKVTrack()
```

AST · строки 2122–2122

```
2122 Пустое тело функции.
```

<a id="sym-442337"></a>

## Electra::FParserMKV::FMKVTrack::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2123 · function

```
uint64 Electra::FParserMKV::FMKVTrack::GetID() const
```

Возвращает результат Track->GetTrackNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2123–2124

```
2124 Возвращает Track->GetTrackNumber()
```

<a id="sym-442338"></a>

## Electra::FParserMKV::FMKVTrack::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2125 · function

```
FString Electra::FParserMKV::FMKVTrack::GetName() const
```

Возвращает результат Track->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2125–2126

```
2126 Возвращает Track->GetName()
```

<a id="sym-442339"></a>

## Electra::FParserMKV::FMKVTrack::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2127 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVTrack::GetCodecSpecificData() const
```

Границы Ctags · строки 2127–2128

```
2128 Возвращает QuickInfo.CSD
```

<a id="sym-442340"></a>

## Electra::FParserMKV::FMKVTrack::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2129 · function

```
const FStreamCodecInformation & Electra::FParserMKV::FMKVTrack::GetCodecInformation() const
```

Границы Ctags · строки 2129–2130

```
2130 Возвращает QuickInfo.CodecInfo
```

<a id="sym-442341"></a>

## Electra::FParserMKV::FMKVTrack::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2131 · function

```
const FString Electra::FParserMKV::FMKVTrack::GetLanguage() const
```

Возвращает результат Track->GetLanguage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2131–2132

```
2132 Возвращает Track->GetLanguage()
```

<a id="sym-442342"></a>

## Electra::FParserMKV::FMKVTrack::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2133 · function

```
const BCP47::FLanguageTag Electra::FParserMKV::FMKVTrack::GetLanguageTag() const
```

Возвращает результат Track->GetLanguageTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2133–2134

```
2134 Возвращает Track->GetLanguageTag()
```

<a id="sym-442343"></a>

## Electra::FParserMKV::FMKVTrack::CreateCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2135 · prototype

```
IParserMKV::ICueIterator * Electra::FParserMKV::FMKVTrack::CreateCueIterator() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442437)

<a id="sym-442344"></a>

## Electra::FParserMKV::FMKVTrack::GetQuickInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2136 · function

```
const FQuickInfo Electra::FParserMKV::FMKVTrack::GetQuickInfo() const
```

AST · строки 2136–2137

```
2137 Возвращает QuickInfo
```

<a id="sym-442345"></a>

## Electra::FParserMKV::FMKVTrack::GetDefaultDurationNanos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2138 · function

```
int64 Electra::FParserMKV::FMKVTrack::GetDefaultDurationNanos() const
```

AST · строки 2138–2139

```
2139 Возвращает (int64)Track->GetDefaultDurationNanos()
```

<a id="sym-442346"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2153 · function

```
uint64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetTrackID() const
```

AST · строки 2153–2153

```
2153 Возвращает TrackID
```

<a id="sym-442347"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2154 · function

```
FTimeValue Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetPTS() const
```

AST · строки 2154–2154

```
2154 Возвращает PTS
```

<a id="sym-442348"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2155 · function

```
FTimeValue Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDTS() const
```

AST · строки 2155–2155

```
2155 Возвращает DTS
```

<a id="sym-442349"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2156 · function

```
FTimeValue Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDuration() const
```

AST · строки 2156–2156

```
2156 Возвращает SampleDuration
```

<a id="sym-442350"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::IsKeyFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2157 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FCombinedAction::IsKeyFrame() const
```

AST · строки 2157–2157

```
2157 Возвращает bIsKeyFrame
```

<a id="sym-442351"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2158 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetTimestamp() const
```

AST · строки 2158–2158

```
2158 Возвращает Timestamp
```

<a id="sym-442352"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetSegmentRelativePosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2159 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetSegmentRelativePosition() const
```

AST · строки 2159–2159

```
2159 Возвращает 0
```

<a id="sym-442353"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2160 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetClusterPosition() const
```

AST · строки 2160–2160

```
2160 Возвращает ClusterPosition
```

<a id="sym-442354"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetNumBytesToSkip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2161 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetNumBytesToSkip() const
```

AST · строки 2161–2161

```
2161 Возвращает NumBytesToSkip
```

<a id="sym-442355"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetPrependData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2162 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetPrependData() const
```

Границы Ctags · строки 2162–2162

```
2162 Возвращает TrackInfo.HeaderStrippedBytes
```

<a id="sym-442356"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetNumBytesToRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2163 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetNumBytesToRead() const
```

AST · строки 2163–2163

```
2163 Возвращает NumBytesToRead
```

<a id="sym-442357"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDecryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2164 · function

```
void Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetDecryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleDecryptionInfo) const
```

Выполняет присваивание OutSampleDecryptionInfo из TrackInfo.DecryptionInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2164–2164

```
2164 Записывает в OutSampleDecryptionInfo значение TrackInfo.DecryptionInfo
```

<a id="sym-442358"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetBlockAdditionalData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2165 · function

```
const TMap<uint64,TArray<uint8>> & Electra::FParserMKV::FMKVClusterParser::FCombinedAction::GetBlockAdditionalData() const
```

Границы Ctags · строки 2165–2165

```
2165 Возвращает BlockAdditionalData
```

<a id="sym-442359"></a>

## Electra::FParserMKV::FMKVClusterParser::FCombinedAction::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2167 · function

```
void Electra::FParserMKV::FMKVClusterParser::FCombinedAction::Clear()
```

AST · строки 2167–2178

```
2169 Записывает в TrackID значение 0
2170 Вызывает BlockAdditionalData.Empty()
2171 Вызывает DTS.SetToInvalid()
2172 Вызывает PTS.SetToInvalid()
2173 Вызывает SampleDuration.SetToInvalid()
2174 Записывает в bIsKeyFrame значение false
2175 Записывает в Timestamp значение -1
2176 Записывает в NumBytesToSkip значение 0
2177 Записывает в NumBytesToRead значение 0
```

<a id="sym-442360"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionSkipOver::FActionSkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2208 · function

```
OVERRIDE_BASE_ACTIONS Electra::FParserMKV::FMKVClusterParser::FActionSkipOver::FActionSkipOver(const FCombinedAction & InParams)
```

AST · строки 2208–2208

```
2208 Инициализирует — : ActionParams(InParams)
2208 Пустое тело функции.
```

<a id="sym-442361"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionSkipOver::GetNumBytesToSkip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2209 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FActionSkipOver::GetNumBytesToSkip() const
```

Возвращает результат ActionParams.GetNumBytesToSkip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2209–2209

```
2209 Возвращает ActionParams.GetNumBytesToSkip()
```

<a id="sym-442362"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionPrependData::FActionPrependData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2217 · function

```
OVERRIDE_BASE_ACTIONS Electra::FParserMKV::FMKVClusterParser::FActionPrependData::FActionPrependData(const FCombinedAction & InParams)
```

AST · строки 2217–2217

```
2217 Инициализирует — : ActionParams(InParams)
2217 Пустое тело функции.
```

<a id="sym-442363"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionPrependData::GetPrependData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2218 · function

```
const TArray<uint8> & Electra::FParserMKV::FMKVClusterParser::FActionPrependData::GetPrependData() const
```

Возвращает результат ActionParams.GetPrependData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2218–2218

```
2218 Возвращает ActionParams.GetPrependData()
```

<a id="sym-442364"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionReadFrameData::FActionReadFrameData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2226 · function

```
OVERRIDE_BASE_ACTIONS Electra::FParserMKV::FMKVClusterParser::FActionReadFrameData::FActionReadFrameData(const FCombinedAction & InParams)
```

AST · строки 2226–2226

```
2226 Инициализирует — : ActionParams(InParams)
2226 Пустое тело функции.
```

<a id="sym-442365"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionReadFrameData::GetNumBytesToRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2227 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FActionReadFrameData::GetNumBytesToRead() const
```

Возвращает результат ActionParams.GetNumBytesToRead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2227–2227

```
2227 Возвращает ActionParams.GetNumBytesToRead()
```

<a id="sym-442366"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionFrameDone::FActionFrameDone

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2235 · function

```
OVERRIDE_BASE_ACTIONS Electra::FParserMKV::FMKVClusterParser::FActionFrameDone::FActionFrameDone(const FCombinedAction & InParams)
```

AST · строки 2235–2235

```
2235 Инициализирует — : ActionParams(InParams)
2235 Пустое тело функции.
```

<a id="sym-442367"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionFrameDone::GetBlockAdditionalData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2236 · function

```
const TMap<uint64,TArray<uint8>> & Electra::FParserMKV::FMKVClusterParser::FActionFrameDone::GetBlockAdditionalData() const
```

Возвращает результат ActionParams.GetBlockAdditionalData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2236–2236

```
2236 Возвращает ActionParams.GetBlockAdditionalData()
```

<a id="sym-442368"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionDecryptData::FActionDecryptData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2244 · function

```
OVERRIDE_BASE_ACTIONS Electra::FParserMKV::FMKVClusterParser::FActionDecryptData::FActionDecryptData(const FCombinedAction & InParams)
```

AST · строки 2244–2244

```
2244 Инициализирует — : ActionParams(InParams)
2244 Пустое тело функции.
```

<a id="sym-442369"></a>

## Electra::FParserMKV::FMKVClusterParser::FActionDecryptData::GetDecryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2245 · function

```
void Electra::FParserMKV::FMKVClusterParser::FActionDecryptData::GetDecryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleDecryptionInfo) const
```

Передаёт управление ActionParams.GetDecryptionInfo с аргументами OutSampleDecryptionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 2245–2245

```
2245 Вызывает ActionParams.GetDecryptionInfo(OutSampleDecryptionInfo)
```

<a id="sym-442370"></a>

## Electra::FParserMKV::FMKVClusterParser::FMKVClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2249 · prototype

```
Electra::FParserMKV::FMKVClusterParser::FMKVClusterParser(TSharedPtrTS<const FParserMKV> InParentMKV,IGenericDataReader * InDataReader,const TArray<uint64> & InTrackIDsToParse,EClusterParseFlags InParseFlags)
```

[Разбор связанной реализации](symbols-0443.md#sym-442456)

<a id="sym-442371"></a>

## Electra::FParserMKV::FMKVClusterParser::~FMKVClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2250 · function

```
Electra::FParserMKV::FMKVClusterParser::~FMKVClusterParser()
```

AST · строки 2250–2250

```
2250 Пустое тело функции.
```

<a id="sym-442372"></a>

## Electra::FParserMKV::FMKVClusterParser::NextParseAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2251 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::NextParseAction()
```

[Разбор связанной реализации](symbols-0443.md#sym-442464)

<a id="sym-442373"></a>

## Electra::FParserMKV::FMKVClusterParser::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2252 · prototype

```
FErrorDetail Electra::FParserMKV::FMKVClusterParser::GetLastError() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442465)

<a id="sym-442374"></a>

## Electra::FParserMKV::FMKVClusterParser::GetAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2253 · prototype

```
const IAction * Electra::FParserMKV::FMKVClusterParser::GetAction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-442375"></a>

## Electra::FParserMKV::FMKVClusterParser::GetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2254 · prototype

```
int64 Electra::FParserMKV::FMKVClusterParser::GetClusterPosition() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442467)

<a id="sym-442376"></a>

## Electra::FParserMKV::FMKVClusterParser::GetClusterBlockPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2255 · prototype

```
int64 Electra::FParserMKV::FMKVClusterParser::GetClusterBlockPosition() const
```

[Разбор связанной реализации](symbols-0443.md#sym-442468)

<a id="sym-442377"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FClusterDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2260 · function

```
Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FClusterDataReader(IGenericDataReader * InReader)
```

AST · строки 2260–2260

```
2260 Инициализирует — : FMKVEBMLReader(this), Reader(InReader), StartOffset(InReader->GetCurrentOffset()), Offset(InReader->GetCurrentOffset())
2260 Пустое тело функции.
```

<a id="sym-442378"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::~FClusterDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2261 · function

```
Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::~FClusterDataReader()
```

AST · строки 2261–2261

```
2261 Пустое тело функции.
```

<a id="sym-442379"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetStartOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2262 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetStartOffset() const
```

AST · строки 2262–2262

```
2262 Возвращает StartOffset
```

<a id="sym-442380"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2263 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetCurrentOffset() const
```

Возвращает результат CurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2263–2263

```
2263 Возвращает CurrentOffset()
```

<a id="sym-442381"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2264 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetTotalSize() const
```

Возвращает результат Reader->GetTotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2264–2264

```
2264 Возвращает Reader->GetTotalSize()
```

<a id="sym-442382"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetEndOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2265 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::GetEndOffset() const
```

AST · строки 2265–2265

```
2265 Возвращает StartOffset + GetTotalSize()
```

<a id="sym-442383"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2266 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::HasReadBeenAborted() const
```

AST · строки 2266–2266

```
2266 Возвращает bWasAborted || Reader->HasReadBeenAborted()
```

<a id="sym-442384"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::ReachedEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2267 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::ReachedEOS() const
```

AST · строки 2267–2267

```
2267 Возвращает bReachedEOS
```

<a id="sym-442385"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::SkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2268 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::SkipOver(int64 NumBytes)
```

Возвращает результат Skip с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2268–2268

```
2268 Возвращает Skip(NumBytes)
```

<a id="sym-442386"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2270 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read(uint8 & OutValue)
```

AST · строки 2270–2271

```
2271 Возвращает Validate(Reader->ReadData(&OutValue, sizeof(OutValue), Offset), sizeof(OutValue))
```

<a id="sym-442387"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2272 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read(uint16 & OutValue)
```

Возвращает результат ReadValue с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2272–2273

```
2273 Возвращает ReadValue(OutValue)
```

<a id="sym-442388"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2274 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read(uint32 & OutValue)
```

Возвращает результат ReadValue с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2274–2275

```
2275 Возвращает ReadValue(OutValue)
```

<a id="sym-442389"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2276 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read(uint64 & OutValue)
```

Возвращает результат ReadValue с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2276–2277

```
2277 Возвращает ReadValue(OutValue)
```

<a id="sym-442390"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2278 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Read(TArray<uint8> & OutValue,int64 NumBytes)
```

AST · строки 2278–2279

```
2279 Вызывает OutValue.AddUninitialized((int32)NumBytes)
2279 Возвращает Validate(Reader->ReadData(OutValue.GetData(), NumBytes, Offset), NumBytes)
```

<a id="sym-442391"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Skip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2280 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Skip(int64 NumBytes)
```

AST · строки 2280–2281

```
2281 Возвращает Validate(Reader->ReadData(nullptr, NumBytes, Offset), NumBytes)
```

<a id="sym-442392"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::SetOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2283 · function

```
void Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::SetOffset(int64 InOffset)
```

Выполняет присваивание Offset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2283–2284

```
2284 Записывает в Offset значение InOffset
```

<a id="sym-442393"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2287 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchAtEOS()
```

Возвращает результат ReachedEOS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2287–2288

```
2288 Возвращает ReachedEOS()
```

<a id="sym-442394"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2289 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchCurrentOffset()
```

Возвращает результат GetCurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2289–2290

```
2290 Возвращает GetCurrentOffset()
```

<a id="sym-442395"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchElementID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2291 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchElementID(uint32 & OutID)
```

Возвращает результат ReadElementID с аргументами OutID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2291–2292

```
2292 Возвращает ReadElementID(OutID)
```

<a id="sym-442396"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchElementLength

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2293 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchElementLength(int64 & OutVal)
```

Возвращает результат ReadElementLength с аргументами OutVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2293–2294

```
2294 Возвращает ReadElementLength(OutVal)
```

<a id="sym-442397"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchSkipOver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2295 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchSkipOver(int64 InNumToSkip)
```

Возвращает результат SkipOver с аргументами InNumToSkip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2295–2296

```
2296 Возвращает SkipOver(InNumToSkip)
```

<a id="sym-442398"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchUInt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2297 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchUInt(uint64 & OutVal,int64 InNumBytes,uint64 InDefaultValue)
```

Возвращает результат ReadEBMLuint с аргументами OutVal, InNumBytes, InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2297–2298

```
2298 Возвращает ReadEBMLuint(OutVal, InNumBytes, InDefaultValue)
```

<a id="sym-442399"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchFloat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2299 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchFloat(double & OutVal,int64 InNumBytes,double InDefaultValue)
```

Возвращает результат ReadEBMLfloat с аргументами OutVal, InNumBytes, InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2299–2300

```
2300 Возвращает ReadEBMLfloat(OutVal, InNumBytes, InDefaultValue)
```

<a id="sym-442400"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchByteArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2301 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchByteArray(TArray<uint8> & OutVal,int64 InNumBytes)
```

Возвращает результат ReadEBMLbyteArray с аргументами OutVal, InNumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2301–2302

```
2302 Возвращает ReadEBMLbyteArray(OutVal, InNumBytes)
```

<a id="sym-442401"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchSeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2303 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::FetchSeekTo(int64 InAbsolutePosition)
```

AST · строки 2303–2304

```
2304 Вызывает check(!"not implemented")
2304 Возвращает false
```

<a id="sym-442402"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::LastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2306 · function

```
FErrorDetail Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::LastError() const
```

AST · строки 2306–2306

```
2306 Возвращает Error
```

<a id="sym-442403"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::CurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2307 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::CurrentOffset() const
```

Возвращает результат Reader->GetCurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2307–2307

```
2307 Возвращает Reader->GetCurrentOffset()
```

<a id="sym-442404"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Prefetch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2308 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Prefetch(int64 NumBytes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2308–2308

```
2308 Возвращает true
```

<a id="sym-442405"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::ReadValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2311 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::ReadValue(T & OutValue)
```

AST · строки 2311–2321

```
2313 Если (Validate(Reader->ReadData(&OutValue, sizeof(T), Offset), sizeof(T)))
2315   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
2316     Записывает в OutValue значение Utils::EndianSwap(OutValue)
2318   Возвращает true
2320 Возвращает false
```

<a id="sym-442406"></a>

## Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Validate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2323 · function

```
bool Electra::FParserMKV::FMKVClusterParser::FClusterDataReader::Validate(int64 InNumRead,int64 InExpected)
```

AST · строки 2323–2336

```
2325 Если (InNumRead == InExpected)
2327   Обновляет Offset операцией += с InNumRead
2328   Возвращает true
2330 Иначе
2330   Если (InNumRead == 0)
2332     Записывает в bReachedEOS значение true
2334 Записывает в bWasAborted значение Reader->HasReadBeenAborted()
2335 Возвращает false
```

<a id="sym-442407"></a>

## Electra::FParserMKV::FMKVClusterParser::SetReadError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2347 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::SetReadError()
```

AST · строки 2347–2358

```
2349 Если (Reader->ReachedEOS())
2351   Возвращает IParserMKV::IClusterParser::EParseAction::EndOfData
2353 Иначе
2355   Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Error reading at offset %lld."), (long long int)(Reader->GetCurrentOffset())))
2356   Возвращает IParserMKV::IClusterParser::EParseAction::Failure
```

<a id="sym-442408"></a>

## Electra::FParserMKV::FMKVClusterParser::SetErrorAndReturn

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2359 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::SetErrorAndReturn()
```

AST · строки 2359–2364

```
2361 Записывает в NextAction значение nullptr
2362 Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::Failure
2363 Возвращает PreviousActionType
```

<a id="sym-442409"></a>

## Electra::FParserMKV::FMKVClusterParser::ParseUntilStartOfBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2366 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::ParseUntilStartOfBlock(bool bFirstInCluster)
```

[Разбор связанной реализации](symbols-0443.md#sym-442457)

<a id="sym-442410"></a>

## Electra::FParserMKV::FMKVClusterParser::StartSimpleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2367 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::StartSimpleBlock()
```

[Разбор связанной реализации](symbols-0443.md#sym-442458)

<a id="sym-442411"></a>

## Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2368 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock()
```

[Разбор связанной реализации](symbols-0443.md#sym-442459)

<a id="sym-442412"></a>

## Electra::FParserMKV::FMKVClusterParser::StartBlockGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2369 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::StartBlockGroup()
```

[Разбор связанной реализации](symbols-0443.md#sym-442461)

<a id="sym-442413"></a>

## Electra::FParserMKV::FMKVClusterParser::ContinueBlockGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2370 · prototype

```
EParseAction Electra::FParserMKV::FMKVClusterParser::ContinueBlockGroup()
```

[Разбор связанной реализации](symbols-0443.md#sym-442463)

<a id="sym-442414"></a>

## Electra::FParserMKV::FMKVClusterParser::HandleBlockElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2371 · prototype

```
bool Electra::FParserMKV::FMKVClusterParser::HandleBlockElement(uint32 InElementID,int64 InElementSize)
```

[Разбор связанной реализации](symbols-0443.md#sym-442462)

<a id="sym-442415"></a>

## Electra::FParserMKV::FMKVClusterParser::FTrackWorkVars::FTrackWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2388 · function

```
Electra::FParserMKV::FMKVClusterParser::FTrackWorkVars::FTrackWorkVars()
```

Передаёт управление Restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2388–2391

```
2390 Вызывает Restart()
```

<a id="sym-442416"></a>

## Electra::FParserMKV::FMKVClusterParser::FTrackWorkVars::Restart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2392 · function

```
void Electra::FParserMKV::FMKVClusterParser::FTrackWorkVars::Restart()
```

AST · строки 2392–2400

```
2394 Вызывает BlockAdditions.Reset()
2395 Записывает в DTS значение 0
2396 Записывает в PTS значение 0
2397 Записывает в SampleDuration значение 0
2398 Записывает в DurationSumNanos значение 0
2399 Записывает в FrameNum значение 0
```

<a id="sym-442417"></a>

## Electra::FParserMKV::GetSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2435 · function

```
TSharedPtrTS<const FMKVSegment> Electra::FParserMKV::GetSegment() const
```

AST · строки 2435–2436

```
2436 Возвращает Segment
```

<a id="sym-442418"></a>

## Electra::FParserMKV::GetTimestampScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2437 · function

```
int32 Electra::FParserMKV::GetTimestampScale() const
```

AST · строки 2437–2438

```
2438 Возвращает TimestampScale
```

<a id="sym-442419"></a>

## Electra::FParserMKV::GetContentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2439 · function

```
FTimeValue Electra::FParserMKV::GetContentDuration() const
```

AST · строки 2439–2440

```
2440 Возвращает ContentDuration
```

<a id="sym-442420"></a>

## Electra::FParserMKV::GetTotalFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2441 · function

```
int64 Electra::FParserMKV::GetTotalFileSize() const
```

AST · строки 2441–2442

```
2442 Возвращает TotalFilesize
```

<a id="sym-442421"></a>

## Electra::FParserMKV::GetTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2443 · function

```
const TArray<TMKVElementPtr<FMKVTrack>> & Electra::FParserMKV::GetTracks() const
```

Границы Ctags · строки 2443–2444

```
2444 Возвращает Tracks
```

<a id="sym-442422"></a>

## Electra::FParserMKV::GetTrackByID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2445 · function

```
TMKVElementPtr<FMKVTrack> Electra::FParserMKV::GetTrackByID(uint64 InID) const
```

AST · строки 2445–2449

```
2447 Объявляет — auto Trk = Tracks.FindByPredicate([InID](const TMKVElementPtr<FMKVTrack>& InElem) { return InElem->GetID() == InID; });
2448 Возвращает Trk ? *Trk : nullptr
```

<a id="sym-442423"></a>

## Electra::FParserMKV::GetTrackByID::__anon557f57930602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2447 · function

```
Electra::FParserMKV::GetTrackByID::__anon557f57930602(const TMKVElementPtr<FMKVTrack>& InElem)
```

Лямбда AST · строки 2447–2447

```
2447 Захват лямбды — [InID]
2447 Возвращает InElem->GetID() == InID
```

<a id="sym-442424"></a>

## Electra::FParserMKV::SetupCodecInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2451 · prototype

```
bool Electra::FParserMKV::SetupCodecInfo(FStreamCodecInformation & OutCodecInformation,TMKVElementPtr<FMKVTrackEntry> InFromTrack)
```

[Разбор связанной реализации](symbols-0443.md#sym-442430)

<a id="sym-442425"></a>

## Electra::FParserMKV::FMKVSegment::LoadAndParseElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2490 · function

```
FParserMKV::EParseResult Electra::FParserMKV::FMKVSegment::LoadAndParseElement(uint32 InElementID,IMKVFetcher * InReader)
```

Границы Ctags · строки 2490–2505

```
2493 Объявляет — TMKVElementPtr<const FMKVSeekHead> SeekHead = GetSeekHead();
2494 Объявляет — uint64 FileOffset = SeekHead.IsValid() ? SeekHead->GetPositionOfID(InElementID) : 0;
2495 Если (FileOffset)
2497   Обновляет FileOffset операцией += с GetElementOffset()
2498   Если (!InReader->FetchSeekTo((int64)FileOffset))
2500     Возвращает FParserMKV::EParseResult::Error
2502   Возвращает ParseNextElementFromList(InElementID, Elements, InReader)
2504 Возвращает FParserMKV::EParseResult::Ok
```

<a id="sym-442426"></a>

## Electra::FParserMKV::FMKVSegment::LoadMissingElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2507 · function

```
FParserMKV::EParseResult Electra::FParserMKV::FMKVSegment::LoadMissingElements(IMKVFetcher * InReader,EParserFlags InFlags)
```

Границы Ctags · строки 2507–2553

```
2509 Объявляет — TMKVElementPtr<const FMKVSeekHead> SeekHead = GetSeekHead();
2510 Если (SeekHead.IsValid())
2512   Объявляет — TArray<uint32> Level1IDs;
2513   Если ((InFlags & EParserFlags::ParseFlag_OnlyTracks) != 0)
2515     Вызывает Level1IDs.Add(MKV_Info.ID)
2516     Вызывает Level1IDs.Add(MKV_Tracks.ID)
2518   Иначе
2518     Если ((InFlags & EParserFlags::ParseFlag_OnlyEssentialLevel1) != 0)
2520       Вызывает Level1IDs.Add(MKV_Info.ID)
2521       Вызывает Level1IDs.Add(MKV_Tracks.ID)
2522       Вызывает Level1IDs.Add(MKV_Cues.ID)
2524     Иначе
2526       Вызывает Level1IDs.Add(MKV_Info.ID)
2527       Вызывает Level1IDs.Add(MKV_Tracks.ID)
2528       Вызывает Level1IDs.Add(MKV_Cues.ID)
2529       Вызывает Level1IDs.Add(MKV_Attachments.ID)
2530       Вызывает Level1IDs.Add(MKV_Chapters.ID)
2531       Вызывает Level1IDs.Add(MKV_Tags.ID)
2534   Объявляет — const TArray<TMKVElementPtr<FMKVSeek>>& Seeks = SeekHead->GetSeeks();
2535   Цикл — for(int32 i=0; i<Seeks.Num(); ++i)
2537     Объявляет — uint32 SeekID = Seeks[i]->GetSeekID();
2538     Если (SeekID && SeekID != MKV_Cluster.ID && !HaveTopLevelElementByID(SeekID))
2540       Если (!Level1IDs.Contains(SeekID))
2542         Переходит к следующей итерации — continue;
2544       Объявляет — EParseResult Result = LoadAndParseElement(SeekID, InReader);
2545       Если (Result != EParseResult::Ok && Result != EParseResult::StopParsing)
2547         Возвращает Result
2552 Возвращает EParseResult::Ok
```

<a id="sym-442427"></a>

## Electra::FParserMKV::OnReadAssetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2555 · function

```
int64 Electra::FParserMKV::OnReadAssetData(void * Destination,int64 NumBytes,int64 FromOffset,int64 * OutTotalSize)
```

AST · строки 2555–2574

```
2557 Если (DataReader)
2559   Объявляет — int64 NumRead = DataReader->ReadData(Destination, NumBytes, FromOffset);
2560   Если (OutTotalSize)
2562     Записывает в *OutTotalSize значение DataReader->GetTotalSize()
2564   Если (DataReader->HasReadBeenAborted())
2566     Возвращает static_cast<int64>(FBufferedDataReader::IDataProvider::EError::Aborted)
2568   Иначе
2568     Если (NumRead >= 0)
2570       Возвращает NumRead
2573 Возвращает static_cast<int64>(FBufferedDataReader::IDataProvider::EError::Failed)
```

<a id="sym-442428"></a>

## Electra::FParserMKV::FParserMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2577 · function

```
Electra::FParserMKV::FParserMKV(IPlayerSessionServices * InPlayerSession)
```

Выполняет присваивание PlayerSessionServices из InPlayerSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2577–2580

```
2579 Записывает в PlayerSessionServices значение InPlayerSession
```

<a id="sym-442429"></a>

## Electra::FParserMKV::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2582 · function

```
FErrorDetail Electra::FParserMKV::ParseHeader(IGenericDataReader * InDataReader,EParserFlags ParseFlags)
```

AST · строки 2582–2728

```
2584 Записывает в DataReader значение InDataReader
2586 Записывает в Reader значение MakeUnique<FBufferedMKVReader>(this)
2589 Объявляет — uint32 Value32 = 0;
2590 Если (!Reader->PeekU32BE(Value32) || Value32 != EBML_Header.ID)
2592   Возвращает LastError.SetError(UEMEDIA_ERROR_FORMAT_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Invalid EBML header"))
2596 Объявляет — int64 ElementStartOffset = Reader->GetCurrentOffset();
2597 Объявляет — int64 ElementLen;
2598 Объявляет — uint32 ElementID;
2599 Если (!Reader->ReadElementID(ElementID) || !Reader->ReadElementLength(ElementLen))
2601   Возвращает LastError = Reader->GetError()
2603 Объявляет — FMKVEBMLHeader Hdr(ElementID, ElementStartOffset, ElementLen);
2604 Если (Hdr.ParseElement(Reader.Get()) != EParseResult::Ok)
2606   Возвращает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Could not parse EBML header"))
2609 Если (Hdr.GetVersion() > 1 || Hdr.GetReadVersion() > 1 || Hdr.GetMaxIDLength() > 4 || Hdr.GetMaxSizeLength() > 8 || Hdr.GetDocTypeReadVersion() > 4)
2611   Возвращает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT) .SetMessage(FString::Printf(TEXT("Unsupported EBML header version %lld, read version %lld, ID length %lld, size length %lld, doc type read version %lld"), (long long int)Hdr.GetVersion(), (long long int)Hdr.GetReadVersion(), (long long int)Hdr.GetMaxIDLength(), (long long int)Hdr.GetMaxSizeLength(), (long long int)Hdr.GetDocTypeReadVersion()))
2616 Если (!Hdr.GetDocType().Equals(TEXT("matroska")) && !Hdr.GetDocType().Equals(TEXT("webm")))
2618   Возвращает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Unsupported doc type \"%s\""), *Hdr.GetDocType()))
2622 Если (!Reader->PeekU32BE(Value32) || Value32 != MKV_Segment.ID)
2624   Возвращает LastError.SetError(UEMEDIA_ERROR_FORMAT_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Not a Matroska Segment following the EBML header"))
2626 Записывает в ElementStartOffset значение Reader->GetCurrentOffset()
2627 Если (!Reader->ReadElementID(ElementID) || !Reader->ReadElementLength(ElementLen))
2629   Возвращает LastError = Reader->GetError()
2631 Объявляет — TSharedPtrTS<FMKVSegment> Seg = MakeSharedTS<FMKVSegment>(ElementID, ElementStartOffset, ElementLen);
2632 Объявляет — EParseResult Result = Seg->ParseElement(Reader.Get());
2633 Если (Result != EParseResult::Ok && Result != EParseResult::StopParsing)
2635   Возвращает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Could not parse segment"))
2639 Записывает в Result значение Seg->LoadMissingElements(Reader.Get(), ParseFlags)
2640 Если (Result != EParseResult::Ok && Result != EParseResult::StopParsing)
2642   Возвращает LastError.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Could not load top level elements"))
2646 Объявляет — TMKVElementPtr<const FMKVInfo> Info = Seg->GetInfo();
2647 Если (Info.IsValid())
2649   Объявляет — uint64 tss = Info->GetTimestampScale();
2650   Вызывает check(TimestampScale < 0x7fffffffU)
2651   Записывает в TimestampScale значение (int32) tss
2652   Объявляет — double Duration = Info->GetDuration();
2653   Объявляет — int64 Nanos = (int64)( Duration * (int32)TimestampScale );
2654   Вызывает ContentDuration.SetFromND(Nanos, 1000000000U)
2659 Объявляет — bool bIsSeekable = false;
2660 Если (Seg->HaveCues())
2662   Объявляет — const TArray<TMKVUniquePtr<FMKVCuePoint>>& CuePoints = Seg->GetCues()->GetCuePoints();
2663   Цикл — for(int32 i=0; i<CuePoints.Num(); ++i)
2665     Вызывает CuePoints[i]->SetUniqueID(++NextCueUniqueID)
2668   Записывает в bIsSeekable значение true
2669   Если ((ParseFlags & EParserFlags::ParseFlag_SuppressCueWarning) == 0)
2673     Объявляет — uint32 CueDeltas[10] = {0};
2674     Объявляет — int64 PrevCueTime = 0;
2676     Цикл — for(int32 i=0; i<CuePoints.Num(); ++i)
2678       Объявляет — int64 ct = (int64)CuePoints[i]->GetCueTime();
2679       Объявляет — int64 deltaSecs = ((ct - PrevCueTime) * TimestampScale) / 1000000000L;
2680       Объявляет — int32 bucketIdx = deltaSecs / 5;
2681       Операция — ++CueDeltas[bucketIdx < 0 ? 0 : bucketIdx <= 4 ? bucketIdx : 4]
2682       Записывает в PrevCueTime значение ct
2685     Объявляет — int64 ds = (ContentDuration.GetAsHNS() * 100 - PrevCueTime * TimestampScale) / 1000000000L;
2686     Объявляет — int32 bucketIdx = ds / 5;
2687     Операция — ++CueDeltas[bucketIdx < 0 ? 0 : bucketIdx <= 4 ? bucketIdx : 4]
2690     Если (CueDeltas[4])
2692       Возвращает LastError.SetError(UEMEDIA_ERROR_NOT_SUPPORTED).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_CUE_DISTANCE).SetMessage(TEXT("Distance between Cues too great for seeking."))
2694     Иначе
2694       Если (CueDeltas[3])
2696         Вызывает UE_LOGF(LogElectraMKVParser, Warning, "Distance between neighboring Cues exceeds 15 seconds. Seek performance will be unacceptable!")
2698       Иначе
2698         Если (CueDeltas[2])
2700           Вызывает UE_LOGF(LogElectraMKVParser, Log, "Distance between neighboring Cues exceeds 10 seconds. Seek performance will be poor!")
2702         Иначе
2702           Если (CueDeltas[1])
2704             Вызывает UE_LOGF(LogElectraMKVParser, Log, "Distance between neighboring Cues exceeds 5 seconds. Seek performance will be impaired!")
2707   Ветка препроцессора — #if 0
2709     Объявляет — TRangeSet<int32> DbgDelete;
2710     Вызывает DbgDelete.Add(TRange<int32>::Inclusive(1, CuePoints.Num()))
2711     Вызывает Seg->GetCues()->DebugRemoveCuesByIndexRange(DbgDelete)
2714 Иначе
2714   Если ((ParseFlags & EParserFlags::ParseFlag_OnlyTracks) == 0)
2716     Возвращает LastError.SetError(UEMEDIA_ERROR_NOT_SUPPORTED).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_CUE_DISTANCE).SetMessage(TEXT("No Cues present. Seeking and locating the start is impossible."))
2719 Записывает в TotalFilesize значение Reader->GetTotalDataSize()
2723 Записывает в DataReader значение nullptr
2726 Записывает в Segment значение MoveTemp(Seg)
2727 Возвращает LastError
```

<a id="sym-442430"></a>

## Electra::FParserMKV::SetupCodecInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2731 · function

```
bool Electra::FParserMKV::SetupCodecInfo(FStreamCodecInformation & OutCodecInformation,TMKVElementPtr<FMKVTrackEntry> InFromTrack)
```

AST · строки 2731–3328

```
2733 Объявляет — const FString* Codec4CCPtr = CodecMapping.Find(InFromTrack->GetCodecID());
2734 Если (!Codec4CCPtr)
2737   Возвращает false
2739 Объявляет — FString Codec4CC(*Codec4CCPtr);
2741 Операция — struct FCodecVideoColorInfo { TOptional<int32> ColourPrimaries; TOptional<int32> TransferCharacteristics; TOptional<int32> MatrixCoefficients; TOptional<int32> VideoFullRangeFlag; TOptional<int32> VideoFormat; TOptional<int32> BitDepthLuma; TOptional<int32> ChromaSubsampling; }
2752 Объявляет — auto ParseColorInformation = [](FStreamCodecInformation& InOutCodecInformation, FCodecVideoColorInfo& InOutCodecVideoColorInfo, const TMKVElementPtr<FMKVColour>& InColours) -> void { if (InColours.IsValid()) { InOutCodecVideoColorInfo.ColourPrimaries = InColours->GetPrimaries(); InOutCodecVideoColorInfo.TransferCharacteristics = InColours->GetTransferCharacteristics(); InOutCodecVideoColorInfo.MatrixCoefficients = InColours->GetMatrixCoefficients(); if ((!InOutCodecVideoColorInfo.BitDepthLuma.IsSet() || InOutCodecVideoColorInfo.BitDepthLuma.GetValue() == 0) && InColours->GetBitsPerChannel()) { InOutCodecVideoColorInfo.BitDepthLuma = InColours->GetBitsPerChannel(); } ElectraDecodersUtil::MPEG::FCommonColorimetry colr; colr.video_format = 5; // unspecified colr.colour_primaries = InColours->GetPrimaries(); colr.transfer_characteristics = InColours->GetTransferCharacteristics(); colr.matrix_coeffs = InColours->GetMatrixCoefficients(); if (InColours->GetRange() == 2) { InOutCodecVideoColorInfo.VideoFullRangeFlag = 1; colr.video_full_range_flag = 1; } InOutCodecInformation.GetExtras().Set(TEXT("colr_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildCOLRBox(colr))); // Color light level values present? if (InColours->GetMaxCLL() && InColours->GetMaxFALL()) { ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info clli; clli.max_content_light_level = InColours->GetMaxCLL(); clli.max_pic_average_light_level = InColours->GetMaxFALL(); InOutCodecInformation.GetExtras().Set(TEXT("clli_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildCLLIBox(clli))); } // Mastering display color volume present? TMKVElementPtr<FMKVMasteringMetadata> MasteringMetadata = InColours->GetMasteringMetadata(); if (MasteringMetadata.IsValid()) { const double ST2086_Chroma_Scale = 50000.0f; const double ST2086_Luma_Scale = 10000.0f; ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume mdcv; mdcv.display_primaries_x[0] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryRChromaticityX() * ST2086_Chroma_Scale)); mdcv.display_primaries_y[0] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryRChromaticityY() * ST2086_Chroma_Scale)); mdcv.display_primaries_x[1] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryGChromaticityX() * ST2086_Chroma_Scale)); mdcv.display_primaries_y[1] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryGChromaticityY() * ST2086_Chroma_Scale)); mdcv.display_primaries_x[2] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryBChromaticityX() * ST2086_Chroma_Scale)); mdcv.display_primaries_y[2] = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryBChromaticityY() * ST2086_Chroma_Scale)); mdcv.white_point_x = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetWhitePointChromaticityX() * ST2086_Chroma_Scale)); mdcv.white_point_y = (uint16)(FMath::RoundToInt32(MasteringMetadata->GetWhitePointChromaticityY() * ST2086_Chroma_Scale)); mdcv.max_display_mastering_luminance = (uint32)(FMath::RoundToInt32(MasteringMetadata->GetLuminanceMax() * ST2086_Luma_Scale)); mdcv.min_display_mastering_luminance = (uint32)(FMath::RoundToInt32(MasteringMetadata->GetLuminanceMin() * ST2086_Luma_Scale)); InOutCodecInformation.GetExtras().Set(TEXT("mdcv_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildMDCVBox(mdcv))); } } };
2812 Если (InFromTrack->GetTrackType() == EMKVTrackType::Video && Codec4CC.Equals(TEXT("avc")))
2815   Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord CodecSpecificDataAVC;
2816   Если (!CodecSpecificDataAVC.Parse(InFromTrack->GetCodecPrivate()))
2818     Возвращает false
2821   Объявляет — TMKVElementPtr<FMKVVideo> Video = InFromTrack->GetVideo();
2823   Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::DecoderConfigurationRecord, FVariantValue(InFromTrack->GetCodecPrivate()))
2824   Вызывает OutCodecInformation.SetStreamType(EStreamType::Video)
2825   Вызывает OutCodecInformation.SetMimeType(TEXT("video/mp4"))
2826   Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::H264)
2827   Вызывает OutCodecInformation.SetCodecSpecificData(CodecSpecificDataAVC.GetCodecSpecificData())
2828   Вызывает OutCodecInformation.SetDecoderConfigRecord(InFromTrack->GetCodecPrivate())
2829   Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
2830   Если (CodecSpecificDataAVC.GetSequenceParameterSets().Num())
2832     Объявляет — ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet sps;
2833     Если (!ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(sps, CodecSpecificDataAVC.GetSequenceParameterSets()[0]))
2835       Возвращает false
2837     Объявляет — int32 CropL, CropR, CropT, CropB;
2838     Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
2839     Вызывает OutCodecInformation.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
2840     Вызывает OutCodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
2841     Объявляет — FStreamCodecInformation::FAspectRatio ar;
2842     Вызывает sps.GetAspect(ar.Width, ar.Height)
2843     Вызывает OutCodecInformation.SetAspectRatio(ar)
2844     Если (sps.GetTiming().Denom)
2846       Вызывает OutCodecInformation.SetFrameRate(FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom))
2848     Иначе
2848       Если (InFromTrack->GetDefaultDurationNanos())
2850         Вызывает OutCodecInformation.SetFrameRate(FTimeFraction(1000000000, InFromTrack->GetDefaultDurationNanos()))
2852     Вызывает OutCodecInformation.SetProfile(sps.profile_idc)
2853     Вызывает OutCodecInformation.SetProfileLevel(sps.level_idc)
2854     Объявляет — uint8 Constraints = (sps.constraint_set0_flag << 7) | (sps.constraint_set1_flag << 6) | (sps.constraint_set2_flag << 5) | (sps.constraint_set3_flag << 4) | (sps.constraint_set4_flag << 3) | (sps.constraint_set5_flag << 2);
2855     Вызывает OutCodecInformation.SetProfileConstraints(Constraints)
2856     Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("avc1.%02x%02x%02x"), sps.profile_idc, Constraints, sps.level_idc))
2858     Если (InFromTrack->GetDefaultDurationNanos() == 0 && OutCodecInformation.GetFrameRate().IsValid())
2860       Объявляет — FTimeFraction ooFPS(OutCodecInformation.GetFrameRate().GetDenominator(), OutCodecInformation.GetFrameRate().GetNumerator());
2861       Объявляет — int64 nanos = ooFPS.GetAsTimebase(1000000000);
2862       Если (nanos >= 0)
2864         Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
2868   Иначе
2870     Если (!Video.IsValid())
2872       Возвращает false
2875     Вызывает OutCodecInformation.SetProfile(CodecSpecificDataAVC.GetAVCProfileIndication())
2876     Вызывает OutCodecInformation.SetProfileLevel(CodecSpecificDataAVC.GetAVCLevelIndication())
2877     Вызывает OutCodecInformation.SetProfileConstraints(CodecSpecificDataAVC.GetProfileCompatibility())
2878     Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("avc3.%02x%02x%02x"), CodecSpecificDataAVC.GetAVCProfileIndication(), CodecSpecificDataAVC.GetProfileCompatibility(), CodecSpecificDataAVC.GetAVCLevelIndication()))
2879     Вызывает OutCodecInformation.SetResolution(FStreamCodecInformation::FResolution(Video->GetDisplayWidth(), Video->GetDisplayHeight()))
2880     Вызывает OutCodecInformation.SetCrop(FStreamCodecInformation::FCrop(Video->GetCropLeft(), Video->GetCropTop(), Video->GetCropRight(), Video->GetCropBottom()))
2881     Вызывает OutCodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio(1, 1))
2885   Если (InFromTrack->GetDefaultDurationNanos() == 0 && Video.IsValid() && Video->GetFrameRate() > 0.0)
2887     Объявляет — int64 nanos = (int64)(1000000000.0 / Video->GetFrameRate());
2888     Если (nanos >= 0)
2890       Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
2893   Возвращает true
2896 Иначе
2896   Если (InFromTrack->GetTrackType() == EMKVTrackType::Video && Codec4CC.Equals(TEXT("hevc")))
2899     Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord CodecSpecificDataHEVC;
2900     Если (!CodecSpecificDataHEVC.Parse(InFromTrack->GetCodecPrivate()))
2902       Возвращает false
2905     Объявляет — TMKVElementPtr<FMKVVideo> Video = InFromTrack->GetVideo();
2907     Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::DecoderConfigurationRecord, FVariantValue(InFromTrack->GetCodecPrivate()))
2908     Вызывает OutCodecInformation.SetStreamType(EStreamType::Video)
2909     Вызывает OutCodecInformation.SetMimeType(TEXT("video/mp4"))
2910     Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::H265)
2911     Вызывает OutCodecInformation.SetCodecSpecificData(CodecSpecificDataHEVC.GetCodecSpecificData())
2912     Вызывает OutCodecInformation.SetDecoderConfigRecord(InFromTrack->GetCodecPrivate())
2913     Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
2914     Если (CodecSpecificDataHEVC.GetParsedSequenceParameterSets().IsEmpty())
2916       Возвращает false
2918     Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& sps = CodecSpecificDataHEVC.GetParsedSequenceParameterSets()[0];
2919     Объявляет — int32 CropL, CropR, CropT, CropB;
2920     Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
2921     Вызывает OutCodecInformation.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
2922     Вызывает OutCodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
2923     Объявляет — FStreamCodecInformation::FAspectRatio ar;
2924     Вызывает sps.GetAspect(ar.Width, ar.Height)
2925     Вызывает OutCodecInformation.SetAspectRatio(ar)
2926     Вызывает OutCodecInformation.SetFrameRate(sps.GetTiming().Denom ? FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom) : FTimeFraction())
2927     Вызывает OutCodecInformation.SetProfileSpace(sps.profile_tier_level.general_profile_space)
2928     Вызывает OutCodecInformation.SetProfileTier(sps.profile_tier_level.general_tier_flag)
2929     Вызывает OutCodecInformation.SetProfile(sps.profile_tier_level.general_profile_idc)
2930     Вызывает OutCodecInformation.SetProfileLevel(sps.profile_tier_level.general_level_idc)
2931     Вызывает OutCodecInformation.SetProfileConstraints(sps.GetConstraintFlags())
2932     Вызывает OutCodecInformation.SetProfileCompatibilityFlags(sps.profile_tier_level.general_profile_compatibility_flags)
2933     Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(sps.GetRFC6381(TEXT("hvc1")))
2935     Если (InFromTrack->GetDefaultDurationNanos() == 0)
2937       Объявляет — ElectraDecodersUtil::FFractionalValue fv = sps.GetTiming();
2938       Объявляет — FTimeFraction fr(fv.Denom, fv.Num);
2939       Если (fr.IsValid())
2941         Объявляет — int64 nanos = fr.GetAsTimebase(1000000000);
2942         Вызывает check(nanos >= 0)
2943         Если (nanos >= 0)
2945           Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
2951     Если (InFromTrack->GetDefaultDurationNanos() == 0 && Video.IsValid() && Video->GetFrameRate() > 0.0)
2953       Объявляет — int64 nanos = (int64)(1000000000.0 / Video->GetFrameRate());
2954       Если (nanos >= 0)
2956         Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
2959     Возвращает true
2962   Иначе
2962     Если (InFromTrack->GetTrackType() == EMKVTrackType::Video && Codec4CC.Equals(TEXT("vp8")))
2964       Объявляет — TMKVElementPtr<FMKVVideo> Video = InFromTrack->GetVideo();
2965       Если (!Video.IsValid())
2967         Возвращает false
2971       Объявляет — FCodecVideoColorInfo CodecVideoColorInfo;
2972       Вызывает ParseColorInformation(OutCodecInformation, CodecVideoColorInfo, Video->GetColours())
2973       Вызывает OutCodecInformation.GetExtras().Set(TEXT("alphamode"), FVariantValue((int64) Video->GetAlphaMode()))
2975       Вызывает OutCodecInformation.SetStreamType(EStreamType::Video)
2976       Вызывает OutCodecInformation.SetMimeType(TEXT("video/VP8"))
2977       Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
2978       Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::Video4CC)
2979       Вызывает OutCodecInformation.SetCodec4CC(Utils::Make4CC('v','p','0','8'))
2980       Объявляет — FString crfc = FString::Printf(TEXT("vp08.%02d.%02d.%02d.%02d.%02d.%02d.%02d.%02d"), OutCodecInformation.GetProfile(), OutCodecInformation.GetProfileLevel(), CodecVideoColorInfo.BitDepthLuma.Get(8), CodecVideoColorInfo.ChromaSubsampling.Get(0), CodecVideoColorInfo.ColourPrimaries.Get(2), CodecVideoColorInfo.TransferCharacteristics.Get(2), CodecVideoColorInfo.MatrixCoefficients.Get(2), CodecVideoColorInfo.VideoFullRangeFlag.Get(0));
2988       Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(crfc)
2991       Объявляет — TArray<uint8> vpcC { 1,0,0,0, 0,0,0,0, 0,0,0,0 };
2992       Записывает в vpcC[4] значение (uint8)OutCodecInformation.GetProfile()
2993       Записывает в vpcC[5] значение (uint8)OutCodecInformation.GetProfileLevel()
2994       Записывает в vpcC[6] значение (uint8)((CodecVideoColorInfo.BitDepthLuma.Get(8) << 4) + (CodecVideoColorInfo.ChromaSubsampling.Get(0) << 1) + CodecVideoColorInfo.VideoFullRangeFlag.Get(0))
2997       Записывает в vpcC[7] значение (uint8)CodecVideoColorInfo.ColourPrimaries.Get(2)
2998       Записывает в vpcC[8] значение (uint8)CodecVideoColorInfo.TransferCharacteristics.Get(2)
2999       Записывает в vpcC[9] значение (uint8)CodecVideoColorInfo.MatrixCoefficients.Get(2)
3000       Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::VPccBox, FVariantValue(vpcC))
3002       Объявляет — int32 CropL = Video->GetCropLeft();
3003       Объявляет — int32 CropR = Video->GetCropRight();
3004       Объявляет — int32 CropT = Video->GetCropTop();
3005       Объявляет — int32 CropB = Video->GetCropBottom();
3006       Вызывает OutCodecInformation.SetResolution(FStreamCodecInformation::FResolution(Video->GetDisplayWidth(), Video->GetDisplayHeight()))
3007       Вызывает OutCodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
3008       Вызывает OutCodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio(1, 1))
3012       Если (InFromTrack->GetDefaultDurationNanos() == 0 && Video.IsValid() && Video->GetFrameRate() > 0.0)
3014         Объявляет — int64 nanos = (int64)(1000000000.0 / Video->GetFrameRate());
3015         Если (nanos >= 0)
3017           Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
3021       Если (InFromTrack->GetDefaultDurationNanos() > 0)
3023         Объявляет — FTimeFraction fr(1000000000, InFromTrack->GetDefaultDurationNanos());
3024         Вызывает OutCodecInformation.SetFrameRate(fr)
3026       Возвращает true
3029     Иначе
3029       Если (InFromTrack->GetTrackType() == EMKVTrackType::Video && Codec4CC.Equals(TEXT("vp9")))
3031         Объявляет — TMKVElementPtr<FMKVVideo> Video = InFromTrack->GetVideo();
3032         Если (!Video.IsValid())
3034           Возвращает false
3037         Объявляет — FCodecVideoColorInfo CodecVideoColorInfo;
3040         Если (InFromTrack->GetCodecPrivate().Num())
3042           Объявляет — const uint8* cp = InFromTrack->GetCodecPrivate().GetData();
3046           Если (InFromTrack->GetCodecPrivate().Num() == 8 && cp[6] == 0 && cp[7] == 0 && (((cp[2] >> 4) == 8) || ((cp[2] >> 4) == 10) || ((cp[2] >> 4) == 12)))
3048             Вызывает OutCodecInformation.SetProfile(cp[0])
3049             Вызывает OutCodecInformation.SetProfileLevel(cp[1])
3050             Записывает в CodecVideoColorInfo.BitDepthLuma значение cp[2] >> 4
3051             Записывает в CodecVideoColorInfo.ChromaSubsampling значение (cp[2] >> 3) & 7
3052             Записывает в CodecVideoColorInfo.VideoFullRangeFlag значение cp[2] & 1
3053             Записывает в CodecVideoColorInfo.ColourPrimaries значение cp[3]
3054             Записывает в CodecVideoColorInfo.TransferCharacteristics значение cp[4]
3055             Записывает в CodecVideoColorInfo.MatrixCoefficients значение cp[5]
3057           Иначе
3059             Объявляет — const uint8* cpe = cp + InFromTrack->GetCodecPrivate().Num();
3060             Цикл с условием — while(cp < cpe)
3062               Выбор ветви — switch(*cp++)
3065                 Ветка 1
3065                   Если (*cp++ == 1)
3065                     Вызывает OutCodecInformation.SetProfile(*cp++)
3065                   Иначе
3065                     Возвращает false
3065                   Выходит из ближайшего цикла или switch — break;
3067                 Ветка 2
3067                   Если (*cp++ == 1)
3067                     Вызывает OutCodecInformation.SetProfileLevel(*cp++)
3067                   Иначе
3067                     Возвращает false
3067                   Выходит из ближайшего цикла или switch — break;
3069                 Ветка 3
3069                   Если (*cp++ == 1)
3069                     Записывает в CodecVideoColorInfo.BitDepthLuma значение *cp++
3069                   Иначе
3069                     Возвращает false
3069                   Выходит из ближайшего цикла или switch — break;
3071                 Ветка 4
3071                   Если (*cp++ == 1)
3071                     Записывает в CodecVideoColorInfo.ChromaSubsampling значение *cp++
3071                   Иначе
3071                     Возвращает false
3071                   Выходит из ближайшего цикла или switch — break;
3072                 Ветка default
3074                   Объявляет — uint8 len = *cp++;
3075                   Обновляет cp операцией += с len
3076                   Выходит из ближайшего цикла или switch — break;
3084         Вызывает ParseColorInformation(OutCodecInformation, CodecVideoColorInfo, Video->GetColours())
3085         Вызывает OutCodecInformation.GetExtras().Set(TEXT("alphamode"), FVariantValue((int64) Video->GetAlphaMode()))
3087         Вызывает OutCodecInformation.SetStreamType(EStreamType::Video)
3088         Вызывает OutCodecInformation.SetMimeType(TEXT("video/VP9"))
3089         Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
3090         Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::Video4CC)
3091         Вызывает OutCodecInformation.SetCodec4CC(Utils::Make4CC('v','p','0','9'))
3092         Объявляет — FString crfc = FString::Printf(TEXT("vp09.%02d.%02d.%02d.%02d.%02d.%02d.%02d.%02d"), OutCodecInformation.GetProfile(), OutCodecInformation.GetProfileLevel(), CodecVideoColorInfo.BitDepthLuma.Get(8), CodecVideoColorInfo.ChromaSubsampling.Get(0), CodecVideoColorInfo.ColourPrimaries.Get(2), CodecVideoColorInfo.TransferCharacteristics.Get(2), CodecVideoColorInfo.MatrixCoefficients.Get(2), CodecVideoColorInfo.VideoFullRangeFlag.Get(0));
3100         Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(crfc)
3103         Объявляет — TArray<uint8> vpcC { 1,0,0,0, 0,0,0,0, 0,0,0,0 };
3104         Записывает в vpcC[4] значение (uint8)OutCodecInformation.GetProfile()
3105         Записывает в vpcC[5] значение (uint8)OutCodecInformation.GetProfileLevel()
3106         Записывает в vpcC[6] значение (uint8)((CodecVideoColorInfo.BitDepthLuma.Get(8) << 4) + (CodecVideoColorInfo.ChromaSubsampling.Get(0) << 1) + CodecVideoColorInfo.VideoFullRangeFlag.Get(0))
3109         Записывает в vpcC[7] значение (uint8)CodecVideoColorInfo.ColourPrimaries.Get(2)
3110         Записывает в vpcC[8] значение (uint8)CodecVideoColorInfo.TransferCharacteristics.Get(2)
3111         Записывает в vpcC[9] значение (uint8)CodecVideoColorInfo.MatrixCoefficients.Get(2)
3112         Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::VPccBox, FVariantValue(vpcC))
3114         Объявляет — int32 CropL = Video->GetCropLeft();
3115         Объявляет — int32 CropR = Video->GetCropRight();
3116         Объявляет — int32 CropT = Video->GetCropTop();
3117         Объявляет — int32 CropB = Video->GetCropBottom();
3118         Вызывает OutCodecInformation.SetResolution(FStreamCodecInformation::FResolution(Video->GetDisplayWidth(), Video->GetDisplayHeight()))
3119         Вызывает OutCodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
3120         Вызывает OutCodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio(1, 1))
3124         Если (InFromTrack->GetDefaultDurationNanos() == 0 && Video.IsValid() && Video->GetFrameRate() > 0.0)
3126           Объявляет — int64 nanos = (int64)(1000000000.0 / Video->GetFrameRate());
3127           Если (nanos >= 0)
3129             Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
3133         Если (InFromTrack->GetDefaultDurationNanos() > 0)
3135           Объявляет — FTimeFraction fr(1000000000, InFromTrack->GetDefaultDurationNanos());
3136           Вызывает OutCodecInformation.SetFrameRate(fr)
3138         Возвращает true
3141       Иначе
3141         Если (InFromTrack->GetTrackType() == EMKVTrackType::Audio && Codec4CC.Equals(TEXT("aac")))
3144           Объявляет — ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord AudioSpecificConfig;
3145           Если (!AudioSpecificConfig.ParseFrom(InFromTrack->GetCodecPrivate().GetData(), InFromTrack->GetCodecPrivate().Num()))
3147             Возвращает false
3150           Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::DecoderConfigurationRecord, FVariantValue(InFromTrack->GetCodecPrivate()))
3151           Вызывает OutCodecInformation.SetStreamType(EStreamType::Audio)
3152           Вызывает OutCodecInformation.SetMimeType(TEXT("audio/mp4"))
3153           Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::AAC)
3154           Вызывает OutCodecInformation.SetCodecSpecificData(AudioSpecificConfig.GetCodecSpecificData())
3155           Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
3156           Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.40.%d"), AudioSpecificConfig.ExtAOT ? AudioSpecificConfig.ExtAOT : AudioSpecificConfig.AOT))
3157           Вызывает OutCodecInformation.SetSamplingRate(AudioSpecificConfig.ExtSamplingFrequency ? AudioSpecificConfig.ExtSamplingFrequency : AudioSpecificConfig.SamplingRate)
3158           Вызывает OutCodecInformation.SetChannelConfiguration(AudioSpecificConfig.ChannelConfiguration)
3159           Вызывает OutCodecInformation.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(AudioSpecificConfig.ChannelConfiguration))
3162           Если (AudioSpecificConfig.ChannelConfiguration == 1 && AudioSpecificConfig.PSSignal > 0)
3164             Вызывает OutCodecInformation.SetNumberOfChannels(2)
3166           Объявляет — const int32 NumDecodedSamplesPerBlock = AudioSpecificConfig.SBRSignal > 0 ? 2048 : 1024;
3167           Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue((int64)NumDecodedSamplesPerBlock))
3169           Если (InFromTrack->GetDefaultDurationNanos() == 0)
3171             Объявляет — FTimeFraction fr(NumDecodedSamplesPerBlock, (uint32)OutCodecInformation.GetSamplingRate());
3172             Если (fr.IsValid())
3174               Объявляет — int64 nanos = fr.GetAsTimebase(1000000000);
3175               Вызывает check(nanos >= 0)
3176               Если (nanos >= 0)
3178                 Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
3182           Возвращает true
3185         Иначе
3185           Если (InFromTrack->GetTrackType() == EMKVTrackType::Audio && Codec4CC.Equals(TEXT("Opus")))
3191             Объявляет — TArray<uint8> OpusHead = InFromTrack->GetCodecPrivate();
3192             Объявляет — const TArray<uint8> MagicOpusHeader {'O','p','u','s','H','e','a','d'};
3193             Если (OpusHead.Num() < 8 || FMemory::Memcmp(OpusHead.GetData(), MagicOpusHeader.GetData(), MagicOpusHeader.Num()))
3195               Возвращает false
3198             Если (OpusHead.Num() < 19 || OpusHead[8]>15 || (OpusHead[18]!=0 && OpusHead[18]!=1 && OpusHead[18]!=255))
3200               Возвращает false
3205             Вызывает OpusHead.RemoveAt(0,8)
3208             Записывает в OpusHead[0] значение 0
3209             Объявляет — int16* PreSkip = (int16*)(OpusHead.GetData() + 2);
3210             Объявляет — uint32* InputSampleRate = (uint32*)(OpusHead.GetData() + 4);
3211             Объявляет — int16* OutputGain = (int16*)(OpusHead.GetData() + 8);
3212             Записывает в *PreSkip значение Utils::EndianSwap(*PreSkip)
3213             Записывает в *InputSampleRate значение Utils::EndianSwap(*InputSampleRate)
3214             Записывает в *OutputGain значение Utils::EndianSwap(*OutputGain)
3216             Объявляет — TMKVElementPtr<FMKVAudio> Audio = InFromTrack->GetAudio();
3217             Если (!Audio.IsValid())
3219               Возвращает false
3222             Вызывает OutCodecInformation.GetExtras().Set(StreamCodecInformationOptions::DOpsBox, FVariantValue(OpusHead))
3223             Вызывает OutCodecInformation.SetStreamType(EStreamType::Audio)
3224             Вызывает OutCodecInformation.SetMimeType(TEXT("audio/mp4"))
3225             Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
3226             Вызывает OutCodecInformation.SetCodec4CC(Utils::Make4CC('O','p','u','s'))
3227             Вызывает OutCodecInformation.SetDecoderConfigRecord(OpusHead)
3228             Вызывает OutCodecInformation.SetCodecSpecificData(OpusHead)
3229             Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
3230             Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(TEXT("Opus"))
3231             Вызывает OutCodecInformation.SetSamplingRate(Audio->GetOutputSampleRate())
3232             Вызывает OutCodecInformation.SetNumberOfChannels(Audio->GetNumberOfChannels())
3234             Если (InFromTrack->GetDefaultDurationNanos() == 0)
3236               Объявляет — FTimeFraction fr(20, 1000);
3237               Если (fr.IsValid())
3239                 Объявляет — int64 nanos = fr.GetAsTimebase(1000000000);
3240                 Вызывает check(nanos >= 0)
3241                 Если (nanos >= 0)
3243                   Вызывает InFromTrack->SetDefaultDurationNanos((uint64)nanos)
3247             Возвращает true
3250           Иначе
3250             Если (InFromTrack->GetTrackType() == EMKVTrackType::Audio && Codec4CC.Equals(TEXT("FLAC")))
3256               Объявляет — TArray<uint8> FlacHead = InFromTrack->GetCodecPrivate();
3257               Объявляет — const TArray<uint8> MagicFlacHeader {'f','L','a','C'};
3258               Если (FlacHead.Num() < 4 || FMemory::Memcmp(FlacHead.GetData(), MagicFlacHeader.GetData(), MagicFlacHeader.Num()))
3260                 Возвращает false
3265               Записывает в FlacHead[0] значение FlacHead[1] = FlacHead[2] = FlacHead[3] = 0
3267               Объявляет — TMKVElementPtr<FMKVAudio> Audio = InFromTrack->GetAudio();
3268               Если (!Audio.IsValid())
3270                 Возвращает false
3273               Вызывает OutCodecInformation.GetExtras().Set(TEXT("dfLa_box"), FVariantValue(FlacHead))
3274               Вызывает OutCodecInformation.SetStreamType(EStreamType::Audio)
3275               Вызывает OutCodecInformation.SetMimeType(TEXT("audio/mp4"))
3276               Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
3277               Вызывает OutCodecInformation.SetCodec4CC(Utils::Make4CC('f','L','a','C'))
3278               Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
3279               Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(TEXT("flac"))
3280               Вызывает OutCodecInformation.SetSamplingRate(Audio->GetOutputSampleRate())
3281               Вызывает OutCodecInformation.SetNumberOfChannels(Audio->GetNumberOfChannels())
3283               Вызывает FlacHead.RemoveAt(0, 4)
3284               Вызывает OutCodecInformation.SetDecoderConfigRecord(FlacHead)
3285               Вызывает OutCodecInformation.SetCodecSpecificData(FlacHead)
3287               Если (InFromTrack->GetDefaultDurationNanos() == 0)
3289                 Вызывает UE_LOGF(LogElectraMKVParser, Error, "A_FLAC requires a sample default duration specified in the track!")
3290                 Возвращает false
3292               Возвращает true
3295             Иначе
3295               Если (InFromTrack->GetTrackType() == EMKVTrackType::Audio && Codec4CC.Equals(TEXT("MPEG")))
3297                 Объявляет — TMKVElementPtr<FMKVAudio> Audio = InFromTrack->GetAudio();
3298                 Если (!Audio.IsValid())
3300                   Возвращает false
3303                 Вызывает OutCodecInformation.SetStreamType(EStreamType::Audio)
3304                 Вызывает OutCodecInformation.SetMimeType(TEXT("audio/mpeg"))
3305                 Вызывает OutCodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
3306                 Вызывает OutCodecInformation.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
3307                 Вызывает OutCodecInformation.SetProfile(1)
3308                 Объявляет — FString Layer = InFromTrack->GetCodecID().Mid(8);
3309                 Объявляет — int32 LayerValue = 3;
3310                 Если (Layer.Len())
3312                   Вызывает LexFromString(LayerValue, *Layer)
3314                 Вызывает OutCodecInformation.SetProfileLevel(LayerValue)
3315                 Вызывает OutCodecInformation.SetStreamLanguageTag(InFromTrack->GetLanguageTag())
3316                 Вызывает OutCodecInformation.SetCodecSpecifierRFC6381(TEXT("mp4a.6b"))
3317                 Вызывает OutCodecInformation.SetSamplingRate(Audio->GetOutputSampleRate())
3318                 Вызывает OutCodecInformation.SetNumberOfChannels(Audio->GetNumberOfChannels())
3320                 Если (InFromTrack->GetDefaultDurationNanos() == 0)
3322                   Вызывает UE_LOGF(LogElectraMKVParser, Error, "A_MPEG requires a sample default duration specified in the track!")
3323                   Возвращает false
3325                 Возвращает true
3327 Возвращает false
```

<a id="sym-442431"></a>

## Electra::FParserMKV::SetupCodecInfo::__anon557f57930702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 2753 · function

```
void Electra::FParserMKV::SetupCodecInfo::__anon557f57930702(FStreamCodecInformation& InOutCodecInformation, FCodecVideoColorInfo& InOutCodecVideoColorInfo, const TMKVElementPtr<FMKVColour>& InColours)
```

Лямбда AST · строки 2753–2804

```
2752 Захват лямбды — []
2754 Если (InColours.IsValid())
2756   Записывает в InOutCodecVideoColorInfo.ColourPrimaries значение InColours->GetPrimaries()
2757   Записывает в InOutCodecVideoColorInfo.TransferCharacteristics значение InColours->GetTransferCharacteristics()
2758   Записывает в InOutCodecVideoColorInfo.MatrixCoefficients значение InColours->GetMatrixCoefficients()
2759   Если ((!InOutCodecVideoColorInfo.BitDepthLuma.IsSet() || InOutCodecVideoColorInfo.BitDepthLuma.GetValue() == 0) && InColours->GetBitsPerChannel())
2761     Записывает в InOutCodecVideoColorInfo.BitDepthLuma значение InColours->GetBitsPerChannel()
2763   Объявляет — ElectraDecodersUtil::MPEG::FCommonColorimetry colr;
2764   Записывает в colr.video_format значение 5
2765   Записывает в colr.colour_primaries значение InColours->GetPrimaries()
2766   Записывает в colr.transfer_characteristics значение InColours->GetTransferCharacteristics()
2767   Записывает в colr.matrix_coeffs значение InColours->GetMatrixCoefficients()
2768   Если (InColours->GetRange() == 2)
2770     Записывает в InOutCodecVideoColorInfo.VideoFullRangeFlag значение 1
2771     Записывает в colr.video_full_range_flag значение 1
2773   Вызывает InOutCodecInformation.GetExtras().Set(TEXT("colr_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildCOLRBox(colr)))
2776   Если (InColours->GetMaxCLL() && InColours->GetMaxFALL())
2778     Объявляет — ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info clli;
2779     Записывает в clli.max_content_light_level значение InColours->GetMaxCLL()
2780     Записывает в clli.max_pic_average_light_level значение InColours->GetMaxFALL()
2781     Вызывает InOutCodecInformation.GetExtras().Set(TEXT("clli_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildCLLIBox(clli)))
2785   Объявляет — TMKVElementPtr<FMKVMasteringMetadata> MasteringMetadata = InColours->GetMasteringMetadata();
2786   Если (MasteringMetadata.IsValid())
2788     Объявляет — const double ST2086_Chroma_Scale = 50000.0f;
2789     Объявляет — const double ST2086_Luma_Scale = 10000.0f;
2790     Объявляет — ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume mdcv;
2791     Записывает в mdcv.display_primaries_x[0] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryRChromaticityX() * ST2086_Chroma_Scale))
2792     Записывает в mdcv.display_primaries_y[0] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryRChromaticityY() * ST2086_Chroma_Scale))
2793     Записывает в mdcv.display_primaries_x[1] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryGChromaticityX() * ST2086_Chroma_Scale))
2794     Записывает в mdcv.display_primaries_y[1] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryGChromaticityY() * ST2086_Chroma_Scale))
2795     Записывает в mdcv.display_primaries_x[2] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryBChromaticityX() * ST2086_Chroma_Scale))
2796     Записывает в mdcv.display_primaries_y[2] значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetPrimaryBChromaticityY() * ST2086_Chroma_Scale))
2797     Записывает в mdcv.white_point_x значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetWhitePointChromaticityX() * ST2086_Chroma_Scale))
2798     Записывает в mdcv.white_point_y значение (uint16)(FMath::RoundToInt32(MasteringMetadata->GetWhitePointChromaticityY() * ST2086_Chroma_Scale))
2799     Записывает в mdcv.max_display_mastering_luminance значение (uint32)(FMath::RoundToInt32(MasteringMetadata->GetLuminanceMax() * ST2086_Luma_Scale))
2800     Записывает в mdcv.min_display_mastering_luminance значение (uint32)(FMath::RoundToInt32(MasteringMetadata->GetLuminanceMin() * ST2086_Luma_Scale))
2801     Вызывает InOutCodecInformation.GetExtras().Set(TEXT("mdcv_box"), FVariantValue(ElectraDecodersUtil::MPEG::BuildMDCVBox(mdcv)))
```

<a id="sym-442432"></a>

## Electra::FParserMKV::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3331 · function

```
FErrorDetail Electra::FParserMKV::PrepareTracks()
```

AST · строки 3331–3453

```
3334 Если (!Segment.IsValid())
3336   Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("No valid stream loaded and parsed, cannot prepare tracks."))
3339 Если (!Segment->HaveInfo())
3341   Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("No segment info found, cannot prepare tracks."))
3344 Объявляет — TMKVElementPtr<const FMKVTracks> MkvTracks = Segment->GetTracks();
3345 Если (!MkvTracks.IsValid() || MkvTracks->GetNumberOfTracks() == 0)
3347   Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("No tracks found in stream."))
3349 Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSessionServices ? PlayerSessionServices->GetStreamFilter() : nullptr;
3350 Вызывает AlternateCueTrackNumbers.Empty()
3351 Записывает в NumVideoTracks значение 0
3352 Цикл — for(int32 nT=0, nTmax=MkvTracks->GetNumberOfTracks(); nT<nTmax; ++nT)
3354   Объявляет — TMKVElementPtr<FMKVTrackEntry> Track = MkvTracks->GetTrackByIndex(nT);
3355   Если (!Track.IsValid())
3357     Переходит к следующей итерации — continue;
3360   Объявляет — FStreamCodecInformation CodecInformation;
3362   Обновляет NumVideoTracks операцией += с Track->GetTrackType() == EMKVTrackType::Video ? 1 : 0
3363   Если (!SetupCodecInfo(CodecInformation, Track))
3365     Если (Track->GetTrackType() == EMKVTrackType::Video)
3367       Вызывает AlternateCueTrackNumbers.Emplace(Track->GetTrackNumber())
3369     Переходит к следующей итерации — continue;
3371   Если (StreamFilter && !StreamFilter->CanDecodeStream(CodecInformation))
3373     Если (Track->GetTrackType() == EMKVTrackType::Video)
3375       Вызывает AlternateCueTrackNumbers.Emplace(Track->GetTrackNumber())
3377     Переходит к следующей итерации — continue;
3380   Если (Track->GetTrackTimestampScale() != 1.0)
3382     Вызывает UE_LOGF(LogElectraMKVParser, Warning, "Track timestamp scale present and not 1.0. Playback will probably not be correct!")
3385   Объявляет — TMKVElementPtr<FMKVTrack> NewTrack = MakeMKVElementPtr<FMKVTrack>();
3386   Записывает в NewTrack->ParentMKV значение this
3387   Записывает в NewTrack->Track значение Track
3388   Записывает в NewTrack->QuickInfo.CodecInfo значение CodecInformation
3389   Записывает в NewTrack->QuickInfo.CSD значение CodecInformation.GetCodecSpecificData()
3390   Записывает в NewTrack->QuickInfo.DefaultDurationNanos значение Track->GetDefaultDurationNanos()
3391   Записывает в NewTrack->QuickInfo.CodecDelayNanos значение Track->GetCodecDelayNanos()
3393   Объявляет — TMKVElementPtr<FMKVContentEncodings> ContentEncoding = Track->GetContentEncodings();
3394   Если (ContentEncoding.IsValid())
3396     Объявляет — const TArray<TMKVElementPtr<FMKVContentEncoding>>& ContentEncodings = ContentEncoding->GetContentEncoding();
3397     Цикл — for(int32 i=0; i<ContentEncodings.Num(); ++i)
3399       Объявляет — const FMKVContentEncoding* ce = ContentEncodings[i].Get();
3400       Если (ce->GetContentEncodingScope() != 1)
3402         Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Unsupported content encoding scope."))
3404       Если (ce->GetContentEncodingType() > 1)
3406         Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Unsupported content encoding type."))
3409       Если (ce->GetContentEncodingType() == 0)
3411         Объявляет — TMKVElementPtr<FMKVContentCompression> ContentCompression = ce->GetContentCompression();
3412         Если (ContentCompression.IsValid() && ContentCompression->GetContentCompAlgo() != 3)
3414           Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Unsupported content compression algorithm."))
3416         Записывает в NewTrack->QuickInfo.HeaderStrippedBytes значение ContentCompression->GetContentCompSettings()
3419       Иначе
3421         Объявляет — TMKVElementPtr<FMKVContentEncryption> ContentEncryption = ce->GetContentEncryption();
3422         Если (ContentEncryption.IsValid() && ContentEncryption->GetContentEncAlgo() != 0 && ContentEncryption->GetContentEncAlgo() != 5)
3424           Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Unsupported content encryption algorithm."))
3426         Если (ContentEncryption->GetContentEncAlgo() == 5)
3428           Объявляет — TMKVElementPtr<FMKVContentEncAESSettings> AESSettings = ContentEncryption->GetContentEncAESSettings();
3429           Если (AESSettings.IsValid() && AESSettings->GetAESSettingsCipherMode() != 1 && AESSettings->GetAESSettingsCipherMode() != 2)
3431             Возвращает LastError.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Unsupported content encryption AES cipher."))
3433           Записывает в NewTrack->QuickInfo.bIsEncrypted значение true
3434           Записывает в NewTrack->QuickInfo.DecryptionInfo.DefaultKID значение ContentEncryption->GetContentEncKeyID()
3435           Записывает в NewTrack->QuickInfo.DecryptionInfo.Scheme4CC значение AESSettings->GetAESSettingsCipherMode() == 1 ? Utils::Make4CC('c','e','n','c') : Utils::Make4CC('c','b','c','s')
3440   Вызывает Tracks.Emplace(MoveTemp(NewTrack))
3444 Если (NumVideoTracks && NumVideoTracks == AlternateCueTrackNumbers.Num())
3446   Перебор — for(auto &Trk : Tracks)
3448     Записывает в Trk->QuickInfo.AlternateCueTrackID значение AlternateCueTrackNumbers[0]
3452 Возвращает LastError
```

<a id="sym-442433"></a>

## Electra::FParserMKV::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3455 · function

```
FTimeValue Electra::FParserMKV::GetDuration() const
```

AST · строки 3455–3458

```
3457 Возвращает ContentDuration
```

<a id="sym-442434"></a>

## Electra::FParserMKV::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3460 · function

```
int32 Electra::FParserMKV::GetNumberOfTracks() const
```

Возвращает результат Tracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3460–3463

```
3462 Возвращает Tracks.Num()
```

<a id="sym-442435"></a>

## Electra::FParserMKV::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3465 · function

```
const IParserMKV::ITrack * Electra::FParserMKV::GetTrackByIndex(int32 Index) const
```

AST · строки 3465–3468

```
3467 Возвращает Index >= 0 && Index < Tracks.Num() ? Tracks[Index].Get() : nullptr
```

<a id="sym-442436"></a>

## Electra::FParserMKV::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3470 · function

```
const IParserMKV::ITrack * Electra::FParserMKV::GetTrackByTrackID(uint64 TrackID) const
```

AST · строки 3470–3480

```
3472 Цикл — for(int32 i=0; i<Tracks.Num(); ++i)
3474   Если (Tracks[i]->GetID() == TrackID)
3476     Возвращает Tracks[i].Get()
3479 Возвращает nullptr
```

<a id="sym-442437"></a>

## Electra::FParserMKV::FMKVTrack::CreateCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3482 · function

```
IParserMKV::ICueIterator * Electra::FParserMKV::FMKVTrack::CreateCueIterator() const
```

Границы Ctags · строки 3482–3485

```
3484 Возвращает new FMKVCueIterator(this, ParentMKV->GetTotalFileSize())
```

<a id="sym-442438"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3488 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtFirst()
```

Границы Ctags · строки 3488–3530

```
3490 Записывает в ThisCueUniqueID значение ~0U
3491 Записывает в NextCueUniqueID значение ~0U
3492 Записывает в TimestampScale значение 0
3493 Записывает в ClusterFileOffset значение 0
3494 Вызывает CueTime.SetToInvalid()
3495 Если (!ParentTrack || !ParentTrack->ParentMKV)
3497   Возвращает UEMEDIA_ERROR_INTERNAL
3499 Объявляет — TSharedPtrTS<const FMKVSegment> ParentSegment = ParentTrack->ParentMKV->GetSegment();
3500 Если (!ParentSegment.IsValid() || !ParentSegment->HaveCues())
3502   Возвращает UEMEDIA_ERROR_END_OF_STREAM
3504 Записывает в TimestampScale значение ParentTrack->ParentMKV->GetTimestampScale()
3506 Объявляет — const TArray<TMKVUniquePtr<FMKVCuePoint>>& CuePoints = ParentSegment->GetCues()->GetCuePoints();
3508 Цикл — for(int32 CueIndex=0,LastCueIndex=CuePoints.Num(); CueIndex<LastCueIndex; ++CueIndex)
3510   Объявляет — const TArray<TMKVUniquePtr<FMKVCueTrackPositions>>& CueTrackPositions = CuePoints[CueIndex]->GetCueTrackPositions();
3511   Цикл — for(int32 j=0,jMax=CueTrackPositions.Num(); j<jMax; ++j)
3513     Если (CueTrackPositions[j]->GetCueTrack() == TrackID)
3515       Если (TimestampScale == DEFAULT_MATROSKA_TIMESCALE)
3517         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*10000, 10000000U)
3519       Иначе
3521         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*TimestampScale, 1000000000U)
3523       Записывает в ThisCueUniqueID значение CuePoints[CueIndex]->GetUniqueID()
3524       Записывает в ClusterFileOffset значение ParentSegment->GetElementOffset() + (int64)CueTrackPositions[j]->GetCueClusterPosition()
3525       Возвращает UEMEDIA_ERROR_OK
3529 Возвращает UEMEDIA_ERROR_END_OF_STREAM
```

<a id="sym-442439"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3532 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtUniqueID(uint32 InUniqueID)
```

Границы Ctags · строки 3532–3578

```
3534 Записывает в ThisCueUniqueID значение ~0U
3535 Записывает в NextCueUniqueID значение ~0U
3536 Записывает в TimestampScale значение 0
3537 Записывает в ClusterFileOffset значение 0
3538 Вызывает CueTime.SetToInvalid()
3539 Если (!ParentTrack || !ParentTrack->ParentMKV)
3541   Возвращает UEMEDIA_ERROR_INTERNAL
3543 Объявляет — TSharedPtrTS<const FMKVSegment> ParentSegment = ParentTrack->ParentMKV->GetSegment();
3544 Если (!ParentSegment.IsValid() || !ParentSegment->HaveCues())
3546   Возвращает UEMEDIA_ERROR_END_OF_STREAM
3548 Записывает в TimestampScale значение ParentTrack->ParentMKV->GetTimestampScale()
3550 Объявляет — const TArray<TMKVUniquePtr<FMKVCuePoint>>& CuePoints = ParentSegment->GetCues()->GetCuePoints();
3552 Цикл — for(int32 CueIndex=0,LastCueIndex=CuePoints.Num(); CueIndex<LastCueIndex; ++CueIndex)
3554   Если (CuePoints[CueIndex]->GetUniqueID() != InUniqueID)
3556     Переходит к следующей итерации — continue;
3558   Объявляет — const TArray<TMKVUniquePtr<FMKVCueTrackPositions>>& CueTrackPositions = CuePoints[CueIndex]->GetCueTrackPositions();
3559   Цикл — for(int32 j=0,jMax=CueTrackPositions.Num(); j<jMax; ++j)
3561     Если (CueTrackPositions[j]->GetCueTrack() == TrackID)
3563       Если (TimestampScale == DEFAULT_MATROSKA_TIMESCALE)
3565         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*10000, 10000000U)
3567       Иначе
3569         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*TimestampScale, 1000000000U)
3571       Записывает в ThisCueUniqueID значение CuePoints[CueIndex]->GetUniqueID()
3572       Записывает в ClusterFileOffset значение ParentSegment->GetElementOffset() + (int64)CueTrackPositions[j]->GetCueClusterPosition()
3573       Возвращает UEMEDIA_ERROR_OK
3577 Возвращает UEMEDIA_ERROR_END_OF_STREAM
```

<a id="sym-442440"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalNext

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3581 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalNext()
```

Границы Ctags · строки 3581–3631

```
3583 Если (IsAtEOS())
3585   Возвращает UEMEDIA_ERROR_END_OF_STREAM
3588 Если (!ParentTrack || !ParentTrack->ParentMKV)
3590   Возвращает UEMEDIA_ERROR_INTERNAL
3592 Объявляет — TSharedPtrTS<const FMKVSegment> ParentSegment = ParentTrack->ParentMKV->GetSegment();
3593 Если (!ParentSegment.IsValid() || !ParentSegment->HaveCues())
3595   Возвращает UEMEDIA_ERROR_END_OF_STREAM
3598 Объявляет — const TArray<TMKVUniquePtr<FMKVCuePoint>>& CuePoints = ParentSegment->GetCues()->GetCuePoints();
3599 Объявляет — bool bFoundCurrent = false;
3600 Цикл — for(int32 CueIndex=0,LastCueIndex=CuePoints.Num(); CueIndex<LastCueIndex; ++CueIndex)
3602   Если (ThisCueUniqueID == CuePoints[CueIndex]->GetUniqueID())
3604     Записывает в bFoundCurrent значение true
3605     Переходит к следующей итерации — continue;
3607   Если (!bFoundCurrent)
3609     Переходит к следующей итерации — continue;
3611   Объявляет — const TArray<TMKVUniquePtr<FMKVCueTrackPositions>>& CueTrackPositions = CuePoints[CueIndex]->GetCueTrackPositions();
3612   Цикл — for(int32 j=0,jMax=CueTrackPositions.Num(); j<jMax; ++j)
3614     Если (CueTrackPositions[j]->GetCueTrack() == TrackID)
3616       Если (TimestampScale == DEFAULT_MATROSKA_TIMESCALE)
3618         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*10000, 10000000U)
3620       Иначе
3622         Вызывает CueTime.SetFromND((int64)CuePoints[CueIndex]->GetCueTime()*TimestampScale, 1000000000U)
3624       Записывает в ThisCueUniqueID значение CuePoints[CueIndex]->GetUniqueID()
3625       Записывает в ClusterFileOffset значение ParentSegment->GetElementOffset() + (int64)CueTrackPositions[j]->GetCueClusterPosition()
3626       Возвращает UEMEDIA_ERROR_OK
3630 Возвращает UEMEDIA_ERROR_END_OF_STREAM
```

<a id="sym-442441"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalStartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3633 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::InternalStartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode)
```

Границы Ctags · строки 3633–3695

```
3635 Объявляет — UEMediaError Error = InternalStartAtFirst();
3636 Если (Error != UEMEDIA_ERROR_OK)
3638   Возвращает Error
3641 Объявляет — FMKVCueIterator Best(*this);
3642 Объявляет — int64 localTime = AtTime.GetAsHNS();
3643 Цикл — for(; Error == UEMEDIA_ERROR_OK; Error = InternalNext())
3646   Объявляет — int64 thisTime = GetTimestamp().GetAsHNS();
3647   Если (thisTime < localTime)
3649     Вызывает Best.AssignFrom(*this)
3651   Иначе
3654     Если (thisTime == localTime || SearchMode == IParserMKV::ICueIterator::ESearchMode::After)
3656       Возвращает UEMEDIA_ERROR_OK
3658     Иначе
3658       Если (SearchMode == IParserMKV::ICueIterator::ESearchMode::Before)
3661         Если (Best.GetTimestamp().GetAsHNS() <= localTime)
3664           Вызывает AssignFrom(Best)
3665           Возвращает UEMEDIA_ERROR_OK
3668         Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
3670       Иначе
3673         Если (localTime - Best.GetTimestamp().GetAsHNS() < thisTime - localTime)
3675           Вызывает AssignFrom(Best)
3677         Возвращает UEMEDIA_ERROR_OK
3681 Если (Best.IsValid())
3683   Если (Error == UEMEDIA_ERROR_END_OF_STREAM && SearchMode == IParserMKV::ICueIterator::ESearchMode::After)
3685     Возвращает Error
3687   Иначе
3687     Если (SearchMode == IParserMKV::ICueIterator::ESearchMode::Before && Best.GetTimestamp().GetAsHNS() > localTime)
3689       Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
3691   Вызывает AssignFrom(Best)
3692   Возвращает UEMEDIA_ERROR_OK
3694 Возвращает Error
```

<a id="sym-442442"></a>

## Electra::FParserMKV::FMKVCueIterator::InternalSetupWithNextCluster

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3697 · function

```
void Electra::FParserMKV::FMKVCueIterator::InternalSetupWithNextCluster()
```

Границы Ctags · строки 3697–3712

```
3699 Объявляет — FMKVCueIterator This(*this);
3700 Если (This.InternalNext() == UEMEDIA_ERROR_OK)
3702   Записывает в ClusterDuration значение This.CueTime - CueTime
3703   Записывает в ClusterFileSize значение This.ClusterFileOffset - ClusterFileOffset
3704   Записывает в NextCueUniqueID значение This.ThisCueUniqueID
3706 Иначе
3708   Записывает в ClusterDuration значение ParentTrack->ParentMKV->GetDuration() - CueTime
3709   Записывает в ClusterFileSize значение TotalFilesize - ClusterFileOffset
3710   Записывает в NextCueUniqueID значение ~0U
```

<a id="sym-442443"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3715 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode)
```

Границы Ctags · строки 3715–3723

```
3717 Объявляет — UEMediaError Error = InternalStartAtTime(AtTime, SearchMode);
3718 Если (Error == UEMEDIA_ERROR_OK)
3720   Вызывает InternalSetupWithNextCluster()
3722 Возвращает Error
```

<a id="sym-442444"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3724 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtFirst()
```

Границы Ctags · строки 3724–3732

```
3726 Объявляет — UEMediaError Error = InternalStartAtFirst();
3727 Если (Error == UEMEDIA_ERROR_OK)
3729   Вызывает InternalSetupWithNextCluster()
3731 Возвращает Error
```

<a id="sym-442445"></a>

## Electra::FParserMKV::FMKVCueIterator::StartAtUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3734 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::StartAtUniqueID(uint32 CueUniqueID)
```

Границы Ctags · строки 3734–3742

```
3736 Объявляет — UEMediaError Error = InternalStartAtUniqueID(CueUniqueID);
3737 Если (Error == UEMEDIA_ERROR_OK)
3739   Вызывает InternalSetupWithNextCluster()
3741 Возвращает Error
```

<a id="sym-442446"></a>

## Electra::FParserMKV::FMKVCueIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3744 · function

```
UEMediaError Electra::FParserMKV::FMKVCueIterator::Next()
```

Границы Ctags · строки 3744–3752

```
3746 Объявляет — UEMediaError Error = InternalNext();
3747 Если (Error == UEMEDIA_ERROR_OK)
3749   Вызывает InternalSetupWithNextCluster()
3751 Возвращает Error
```

<a id="sym-442447"></a>

## Electra::FParserMKV::FMKVCueIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3754 · function

```
bool Electra::FParserMKV::FMKVCueIterator::IsAtEOS() const
```

Границы Ctags · строки 3754–3757

```
3756 Возвращает ThisCueUniqueID == ~0U
```

<a id="sym-442448"></a>

## Electra::FParserMKV::FMKVCueIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3758 · function

```
const IParserMKV::ITrack * Electra::FParserMKV::FMKVCueIterator::GetTrack() const
```

Границы Ctags · строки 3758–3761

```
3760 Возвращает ParentTrack
```

<a id="sym-442449"></a>

## Electra::FParserMKV::FMKVCueIterator::GetTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3762 · function

```
FTimeValue Electra::FParserMKV::FMKVCueIterator::GetTimestamp() const
```

Границы Ctags · строки 3762–3765

```
3764 Возвращает CueTime
```

<a id="sym-442450"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3766 · function

```
int64 Electra::FParserMKV::FMKVCueIterator::GetClusterFileOffset() const
```

Границы Ctags · строки 3766–3769

```
3768 Возвращает ClusterFileOffset
```

<a id="sym-442451"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3771 · function

```
int64 Electra::FParserMKV::FMKVCueIterator::GetClusterFileSize() const
```

Границы Ctags · строки 3771–3774

```
3773 Возвращает ClusterFileSize
```

<a id="sym-442452"></a>

## Electra::FParserMKV::FMKVCueIterator::GetClusterDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3775 · function

```
FTimeValue Electra::FParserMKV::FMKVCueIterator::GetClusterDuration() const
```

Границы Ctags · строки 3775–3778

```
3777 Возвращает ClusterDuration
```

<a id="sym-442453"></a>

## Electra::FParserMKV::FMKVCueIterator::IsLastCluster

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3779 · function

```
bool Electra::FParserMKV::FMKVCueIterator::IsLastCluster() const
```

Границы Ctags · строки 3779–3782

```
3781 Возвращает NextCueUniqueID == ~0U
```

<a id="sym-442454"></a>

## Electra::FParserMKV::CreateClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3789 · function

```
TSharedPtrTS<IParserMKV::IClusterParser> Electra::FParserMKV::CreateClusterParser(IGenericDataReader * InDataReader,const TArray<uint64> & InTrackIDsToParse,EClusterParseFlags InParseFlags) const
```

AST · строки 3789–3793

```
3791 Объявляет — FMKVClusterParser* Parser = new FMKVClusterParser(AsShared(), InDataReader, InTrackIDsToParse, InParseFlags);
3792 Возвращает TSharedPtrTS<IParserMKV::IClusterParser>(Parser)
```

<a id="sym-442455"></a>

## Electra::FParserMKV::AddCue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3795 · function

```
void Electra::FParserMKV::AddCue(int64 InCueTimestamp,uint64 InTrackID,int64 InCueRelativePosition,uint64 InCueBlockNumber,int64 InClusterPosition)
```

AST · строки 3795–3802

```
3797 Если (InCueTimestamp < 0 || !Segment.IsValid())
3799   Завершает вызов без значения
3801 Вызывает Segment->GetOrCreateCues()->AddCue(InCueTimestamp / TimestampScale, InTrackID, InCueRelativePosition, InCueBlockNumber, InClusterPosition, NextCueUniqueID)
```

<a id="sym-442456"></a>

## Electra::FParserMKV::FMKVClusterParser::FMKVClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3804 · function

```
Electra::FParserMKV::FMKVClusterParser::FMKVClusterParser(TSharedPtrTS<const FParserMKV> InParentMKV,IGenericDataReader * InDataReader,const TArray<uint64> & InTrackIDsToParse,EClusterParseFlags InParseFlags)
```

Границы Ctags · строки 3804–3828

```
3807 Записывает в SegmentBaseOffset значение InParentMKV->GetSegment()->GetElementOffset()
3808 Записывает в ParseFlags значение InParseFlags
3809 Записывает в bCheckForClusterStart значение true
3810 Записывает в CurrentClusterSize значение 0
3811 Записывает в CurrentBlockTypeID значение 0
3812 Записывает в CurrentBlockSize значение 0
3813 Записывает в ClusterTimestamp значение 0
3814 Записывает в bIgnoreNonCluster значение (ParseFlags & EClusterParseFlags::ClusterParseFlag_AllowFullDocument) != 0
3817 Перебор — for(auto &TrkId : InTrackIDsToParse)
3819   Объявляет — TMKVElementPtr<FMKVTrack> Trk = InParentMKV->GetTrackByID(TrkId);
3820   Если (Trk.IsValid())
3822     Объявляет — FTrackWorkVars tv;
3823     Записывает в tv.TrackInfo значение Trk->GetQuickInfo()
3824     Вызывает TrackWorkVars.Emplace(TrkId, MoveTemp(tv))
3827 Записывает в TimestampScale значение InParentMKV->GetTimestampScale()
```

<a id="sym-442457"></a>

## Electra::FParserMKV::FMKVClusterParser::ParseUntilStartOfBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3831 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::ParseUntilStartOfBlock(bool bFirstInCluster)
```

Границы Ctags · строки 3831–3886

```
3833 Записывает в CurrentBlockTypeID значение 0
3834 Записывает в CurrentBlockSize значение 0
3835 Объявляет — bool bGotTimestamp = false;
3836 Если (bFirstInCluster)
3838   Записывает в ClusterTimestamp значение 0
3840 Иначе
3842   Записывает в bGotTimestamp значение true
3844 Цикл с условием — while(!Reader->HasReadBeenAborted() && Reader->GetCurrentOffset() < Reader->GetEndOffset())
3846   Объявляет — uint32 ElementID;
3847   Объявляет — int64 ElementLen;
3848   Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
3849   Если (!Reader->ReadElementID(ElementID) || !Reader->ReadElementLength(ElementLen))
3851     Возвращает SetReadError()
3854   Если (ElementID == MKV_Timestamp.ID)
3856     Если (!Reader->ReadEBMLuint(ClusterTimestamp, ElementLen, MKV_Timestamp.Default.u64))
3858       Возвращает SetReadError()
3860     Записывает в bGotTimestamp значение true
3862   Иначе
3862     Если (ElementID == MKV_SimpleBlock.ID || ElementID == MKV_BlockGroup.ID)
3864       Если (!bGotTimestamp)
3867         Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Cluster timestamp must come before the block."))
3868         Возвращает IClusterParser::EParseAction::Failure
3870       Записывает в CurrentBlockStartOffset значение CurrentOffset
3871       Записывает в CurrentBlockDataOffset значение Reader->GetCurrentOffset()
3872       Записывает в CurrentBlockTypeID значение ElementID
3873       Записывает в CurrentBlockSize значение ElementLen
3874       Записывает в CurrentBlockEndOffset значение CurrentBlockDataOffset + ElementLen
3875       Возвращает IClusterParser::EParseAction::ReadFrameData
3877     Иначе
3879       Если (!Reader->SkipOver(ElementLen))
3881         Возвращает SetReadError()
3885 Возвращает Reader->HasReadBeenAborted() ? IClusterParser::EParseAction::Failure : IClusterParser::EParseAction::EndOfData
```

<a id="sym-442458"></a>

## Electra::FParserMKV::FMKVClusterParser::StartSimpleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 3889 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::StartSimpleBlock()
```

Границы Ctags · строки 3889–4044

```
3892 Объявляет — uint64 BlkTrackId = 0;
3893 Объявляет — uint16 Value16 = 0;
3894 Записывает в CurrentBlockFlags значение 0
3895 Если (Reader->ReadVINT(BlkTrackId)<=0 || !Reader->Read(Value16) || !Reader->Read(CurrentBlockFlags))
3897   Возвращает SetReadError()
3899 Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
3900 Объявляет — int64 BlockDataSize = CurrentBlockSize - (CurrentOffset - CurrentBlockDataOffset);
3901 Записывает в CurrentBlockDataOffset значение CurrentOffset
3902 Вызывает CurrentBlockFrameSizes.Empty()
3903 Записывает в CurrentBlockFrameSizeIndex значение 0
3905 Записывает в CurrentTrackVars значение TrackWorkVars.Find(BlkTrackId)
3906 Если (CurrentTrackVars)
3908   Вызывает CurrentTrackVars->BlockAdditions.Reset()
3910   Объявляет — int16 BlkRelativeTimestamp = (int16)Value16;
3911   Объявляет — int32 LacingType = (CurrentBlockFlags >> 1) & 3;
3912   Выбор ветви — switch(LacingType)
3914     Ветка default
3916       Вызывает CurrentBlockFrameSizes.Emplace(BlockDataSize)
3917       Выходит из ближайшего цикла или switch — break;
3919     Ветка 1
3921       Объявляет — uint8 nf = 0;
3922       Если (!Reader->Read(nf))
3924         Возвращает SetReadError()
3926       Объявляет — int64 SizeSum = 0;
3927       Цикл — for(int32 i=0; i<nf; ++i)
3929         Объявляет — int32 SampleSize = 0;
3930         Объявляет — uint8 b;
3931         Тело цикла — do
3933           Если (!Reader->Read(b))
3935             Возвращает SetReadError()
3937           Обновляет SampleSize операцией += с b
3931         Условие продолжения — (b == 255)
3939         Вызывает CurrentBlockFrameSizes.Emplace(SampleSize)
3940         Обновляет SizeSum операцией += с SampleSize
3942       Записывает в CurrentOffset значение Reader->GetCurrentOffset()
3943       Вызывает CurrentBlockFrameSizes.Emplace(CurrentBlockEndOffset - CurrentOffset - SizeSum)
3944       Выходит из ближайшего цикла или switch — break;
3946     Ветка 3
3948       Объявляет — uint8 nf = 0;
3949       Если (!Reader->Read(nf))
3951         Возвращает SetReadError()
3953       Объявляет — int64 SizeSum = 0;
3954       Цикл — for(int32 i=0; i<nf; ++i)
3956         Если (i == 0)
3958           Объявляет — uint64 vint = 0;
3959           Если (Reader->ReadVINT(vint) <= 0)
3961             Возвращает SetReadError()
3963           Вызывает CurrentBlockFrameSizes.Emplace((int64)vint)
3965         Иначе
3967           Объявляет — int64 vint = 0;
3968           Если (Reader->ReadSVINT(vint) <= 0)
3970             Возвращает SetReadError()
3972           Вызывает CurrentBlockFrameSizes.Emplace(CurrentBlockFrameSizes.Last() + vint)
3974         Обновляет SizeSum операцией += с CurrentBlockFrameSizes.Last()
3976       Записывает в CurrentOffset значение Reader->GetCurrentOffset()
3977       Вызывает CurrentBlockFrameSizes.Emplace(CurrentBlockEndOffset - CurrentOffset - SizeSum)
3978       Выходит из ближайшего цикла или switch — break;
3980     Ветка 2
3982       Объявляет — uint8 nf = 0;
3983       Если (!Reader->Read(nf))
3985         Возвращает SetReadError()
3987       Операция — --BlockDataSize
3988       Операция — ++CurrentOffset
3989       Объявляет — int32 NumFrames = nf + 1;
3990       Если ((BlockDataSize % NumFrames) != 0)
3992         Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(TEXT("Remaining data size is not a multiple of the fixed size lacing."))
3993         Возвращает IParserMKV::IClusterParser::EParseAction::Failure
3995       Объявляет — int64 FrameSize = BlockDataSize / NumFrames;
3996       Цикл с условием — while(NumFrames--)
3998         Вызывает CurrentBlockFrameSizes.Add(FrameSize)
4000       Выходит из ближайшего цикла или switch — break;
4004   Записывает в CurrentBlockDataOffset значение CurrentOffset
4007   Записывает в Params.ClusterPosition значение CurrentClusterStartOffset - SegmentBaseOffset
4008   Записывает в Params.TrackInfo значение CurrentTrackVars->TrackInfo
4009   Записывает в Params.TrackID значение BlkTrackId
4010   Записывает в CurrentTrackVars->SampleDuration значение CurrentTrackVars->TrackInfo.DefaultDurationNanos
4011   Записывает в CurrentTrackVars->DTS значение (int64)ClusterTimestamp * TimestampScale + CurrentTrackVars->DurationSumNanos - CurrentTrackVars->TrackInfo.CodecDelayNanos
4012   Вызывает Params.DTS.SetFromHNS(CurrentTrackVars->DTS / 100)
4013   Записывает в CurrentTrackVars->PTS значение ((int64)ClusterTimestamp + BlkRelativeTimestamp) * TimestampScale - CurrentTrackVars->TrackInfo.CodecDelayNanos
4014   Вызывает Params.PTS.SetFromHNS(CurrentTrackVars->PTS / 100)
4015   Записывает в Params.Timestamp значение ((int64)ClusterTimestamp + BlkRelativeTimestamp) * TimestampScale - CurrentTrackVars->TrackInfo.CodecDelayNanos
4016   Вызывает Params.SampleDuration.SetFromHNS(CurrentTrackVars->SampleDuration / 100)
4017   Если (CurrentTrackVars->TrackInfo.DefaultDurationNanos > 0)
4019     Обновляет CurrentTrackVars->DurationSumNanos операцией += с CurrentTrackVars->TrackInfo.DefaultDurationNanos
4021   Записывает в Params.bIsKeyFrame значение !!(CurrentBlockFlags & 0x80)
4022   Записывает в Params.NumBytesToSkip значение 0
4023   Записывает в Params.NumBytesToRead значение CurrentBlockFrameSizes[CurrentBlockFrameSizeIndex]
4025   Если (Params.TrackInfo.HeaderStrippedBytes.Num())
4027     Записывает в NextAction значение &ActionPrepend
4028     Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::PrependData
4029     Возвращает PreviousActionType
4031   Записывает в NextAction значение &ActionRead
4032   Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::ReadFrameData
4033   Возвращает PreviousActionType
4035 Иначе
4038   Вызывает Params.Clear()
4039   Записывает в Params.NumBytesToSkip значение CurrentBlockEndOffset - Reader->GetCurrentOffset()
4040   Записывает в NextAction значение &ActionSkip
4041   Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::SkipOver
4042   Возвращает PreviousActionType
```

<a id="sym-442459"></a>

## Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4046 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock()
```

Границы Ctags · строки 4046–4180

```
4048 Объявляет — auto CheckEndOfFrameOrCluster = [this]() -> IParserMKV::IClusterParser::EParseAction { // End of the lace. Did we finish the cluster as well? int64 CurrentOffset = Reader->GetCurrentOffset(); check(CurrentOffset == CurrentBlockEndOffset); if (CurrentOffset >= CurrentClusterEndOffset) { NextAction = nullptr; PreviousActionType = IParserMKV::IClusterParser::EParseAction::EndOfData; return PreviousActionType; } else { IParserMKV::IClusterParser::EParseAction Result = ParseUntilStartOfBlock(false); if (Result == IClusterParser::EParseAction::EndOfData) { NextAction = nullptr; PreviousActionType = IParserMKV::IClusterParser::EParseAction::EndOfData; return PreviousActionType; } else if (Result != IClusterParser::EParseAction::ReadFrameData) { ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Failed to locate beginning of block around offset %lld."), (long long int)(Reader->GetCurrentOffset()))); return SetErrorAndReturn(); } return CurrentBlockTypeID == MKV_SimpleBlock.ID ? StartSimpleBlock() : StartBlockGroup(); } };
4077 Выбор ветви — switch(PreviousActionType)
4079   Ветка IParserMKV::IClusterParser::EParseAction::PrependData
4082     Записывает в NextAction значение &ActionRead
4083     Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::ReadFrameData
4084     Возвращает PreviousActionType
4086   Ветка IParserMKV::IClusterParser::EParseAction::ReadFrameData
4089     Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4090     Вызывает check(CurrentOffset == CurrentBlockDataOffset + Params.NumBytesToRead)
4091     Если (CurrentOffset != CurrentBlockDataOffset + Params.NumBytesToRead)
4093       Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_CLIENT_FAILED_TO_DO_WHAT_HE_WAS_TOLD).SetMessage(TEXT("Client code did not correctly read the requested amount of data."))
4094       Возвращает SetErrorAndReturn()
4096     Вызывает Reader->SetOffset(CurrentBlockDataOffset = CurrentOffset)
4099     Если (CurrentTrackVars->TrackInfo.bIsEncrypted)
4101       Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_UNSUPPORTED_FEATURE).SetMessage(TEXT("Encryption is not currently supported."))
4102       Возвращает SetErrorAndReturn()
4110     Записывает в NextAction значение &ActionFrameDone
4111     Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::FrameDone
4112     Возвращает PreviousActionType
4114   Ветка IParserMKV::IClusterParser::EParseAction::SkipOver
4117     Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4118     Вызывает check(CurrentOffset == CurrentBlockDataOffset + Params.NumBytesToSkip)
4119     Если (CurrentOffset != CurrentBlockDataOffset + Params.NumBytesToSkip)
4121       Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_CLIENT_FAILED_TO_DO_WHAT_HE_WAS_TOLD).SetMessage(TEXT("Client code did not correctly skip over the data."))
4122       Возвращает SetErrorAndReturn()
4124     Вызывает Reader->SetOffset(CurrentBlockDataOffset = CurrentOffset)
4125     Возвращает CheckEndOfFrameOrCluster()
4127   Ветка IParserMKV::IClusterParser::EParseAction::DecryptData
4130     Записывает в NextAction значение &ActionFrameDone
4131     Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::FrameDone
4132     Возвращает PreviousActionType
4134   Ветка IParserMKV::IClusterParser::EParseAction::FrameDone
4137     Операция — ++CurrentTrackVars->FrameNum
4138     Если (++CurrentBlockFrameSizeIndex >= CurrentBlockFrameSizes.Num())
4140       Возвращает CheckEndOfFrameOrCluster()
4142     Иначе
4145       Объявляет — int64 durns = CurrentTrackVars->SampleDuration;
4146       Если (durns <= 0)
4148         Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_UNSUPPORTED_FEATURE).SetMessage(TEXT("Lacing requires a default duration to advance the timestamp by."))
4149         Возвращает SetErrorAndReturn()
4151       Обновляет CurrentTrackVars->DurationSumNanos операцией += с durns
4152       Обновляет CurrentTrackVars->DTS операцией += с durns
4153       Обновляет CurrentTrackVars->PTS операцией += с durns
4154       Вызывает Params.DTS.SetFromHNS(CurrentTrackVars->DTS / 100)
4155       Вызывает Params.PTS.SetFromHNS(CurrentTrackVars->PTS / 100)
4156       Записывает в Params.bIsKeyFrame значение !!(CurrentBlockFlags & 0x80)
4157       Записывает в Params.Timestamp значение -1
4158       Записывает в Params.NumBytesToSkip значение 0
4159       Записывает в Params.NumBytesToRead значение CurrentBlockFrameSizes[CurrentBlockFrameSizeIndex]
4160       Если (Params.TrackInfo.HeaderStrippedBytes.Num())
4162         Записывает в NextAction значение &ActionPrepend
4163         Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::PrependData
4164         Возвращает PreviousActionType
4166       Записывает в NextAction значение &ActionRead
4167       Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::ReadFrameData
4168       Возвращает PreviousActionType
4171   Ветка default
4172   Ветка IParserMKV::IClusterParser::EParseAction::Failure
4174     Выходит из ближайшего цикла или switch — break;
4178 Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_UNHANDLED_CASE).SetMessage(TEXT("Internal error parsing during cluster parsing."))
4179 Возвращает SetErrorAndReturn()
```

<a id="sym-442460"></a>

## Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock::__anon557f57930802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4049 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::ContinueSimpleBlock::__anon557f57930802()
```

Лямбда AST · строки 4049–4075

```
4048 Захват лямбды — [this]
4051 Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4052 Вызывает check(CurrentOffset == CurrentBlockEndOffset)
4053 Если (CurrentOffset >= CurrentClusterEndOffset)
4055   Записывает в NextAction значение nullptr
4056   Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::EndOfData
4057   Возвращает PreviousActionType
4059 Иначе
4061   Объявляет — IParserMKV::IClusterParser::EParseAction Result = ParseUntilStartOfBlock(false);
4062   Если (Result == IClusterParser::EParseAction::EndOfData)
4064     Записывает в NextAction значение nullptr
4065     Записывает в PreviousActionType значение IParserMKV::IClusterParser::EParseAction::EndOfData
4066     Возвращает PreviousActionType
4068   Иначе
4068     Если (Result != IClusterParser::EParseAction::ReadFrameData)
4070       Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Failed to locate beginning of block around offset %lld."), (long long int)(Reader->GetCurrentOffset())))
4071       Возвращает SetErrorAndReturn()
4073   Возвращает CurrentBlockTypeID == MKV_SimpleBlock.ID ? StartSimpleBlock() : StartBlockGroup()
```

<a id="sym-442461"></a>

## Electra::FParserMKV::FMKVClusterParser::StartBlockGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4183 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::StartBlockGroup()
```

Границы Ctags · строки 4183–4218

```
4186 Цикл с условием — while(!Reader->HasReadBeenAborted() && Reader->GetCurrentOffset() < Reader->GetEndOffset())
4188   Объявляет — uint32 ElementID;
4189   Объявляет — int64 ElementLen;
4190   Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4191   Если (!Reader->ReadElementID(ElementID) || !Reader->ReadElementLength(ElementLen))
4193     Возвращает SetReadError()
4197   Если (ElementID == MKV_Block.ID)
4201     Записывает в CurrentBlockTypeID значение ElementID
4202     Записывает в CurrentBlockGroupBlockEndOffset значение CurrentBlockEndOffset
4203     Записывает в CurrentBlockSize значение ElementLen
4204     Записывает в CurrentBlockDataOffset значение Reader->GetCurrentOffset()
4205     Записывает в CurrentBlockEndOffset значение CurrentBlockDataOffset + ElementLen
4206     Записывает в CurrentBlockDuration значение 0
4207     Записывает в CurrentBlockReferenceCount значение 0
4208     Возвращает StartSimpleBlock()
4210   Иначе
4210     Если (!HandleBlockElement(ElementID, ElementLen))
4213       Возвращает SetErrorAndReturn()
4216 Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_UNHANDLED_CASE).SetMessage(TEXT("Internal error parsing during cluster parsing."))
4217 Возвращает SetErrorAndReturn()
```

<a id="sym-442462"></a>

## Electra::FParserMKV::FMKVClusterParser::HandleBlockElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4220 · function

```
bool Electra::FParserMKV::FMKVClusterParser::HandleBlockElement(uint32 InElementID,int64 InElementSize)
```

Границы Ctags · строки 4220–4267

```
4222 Если (InElementID == MKV_BlockDuration.ID)
4224   Объявляет — uint64 BlkDur = 0;
4225   Если (!Reader->ReadEBMLuint(BlkDur, InElementSize, 0U))
4227     Вызывает SetReadError()
4228     Возвращает false
4230   Записывает в CurrentBlockDuration значение (int64)BlkDur * TimestampScale
4231   Возвращает true
4233 Иначе
4233   Если (InElementID == MKV_ReferenceBlock.ID)
4235     Объявляет — int64 BlkRefTimeOffset = 0;
4236     Если (!Reader->ReadEBMLint(BlkRefTimeOffset, InElementSize, 0U))
4238       Вызывает SetReadError()
4239       Возвращает false
4241     Операция — ++CurrentBlockReferenceCount
4242     Возвращает true
4244   Иначе
4244     Если (InElementID == MKV_BlockAdditions.ID)
4247       Если (!CurrentTrackVars->BlockAdditions.IsValid())
4249         Записывает в CurrentTrackVars->BlockAdditions значение MakeUnique<FMKVBlockAdditions>(InElementID, CurrentBlockStartOffset, InElementSize)
4251       Объявляет — EParseResult BlkParseResult = CurrentTrackVars->BlockAdditions->ParseElement(Reader.Get());
4252       Если (BlkParseResult == EParseResult::Error)
4254         Вызывает SetReadError()
4255         Возвращает false
4258     Иначе
4260       Если (!Reader->SkipOver(InElementSize))
4262         Вызывает SetReadError()
4263         Возвращает false
4266 Возвращает true
```

<a id="sym-442463"></a>

## Electra::FParserMKV::FMKVClusterParser::ContinueBlockGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4269 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::ContinueBlockGroup()
```

Границы Ctags · строки 4269–4344

```
4271 Объявляет — IClusterParser::EParseAction Result = ContinueSimpleBlock();
4272 Выбор ветви — switch(Result)
4274   Ветка IParserMKV::IClusterParser::EParseAction::FrameDone
4281     Если (CurrentBlockFrameSizes.Num() > 1)
4283       Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_UNSUPPORTED_FEATURE).SetMessage(TEXT("Lacing in BlockGroup is not supported."))
4284       Возвращает SetErrorAndReturn()
4289     Цикл с условием — while(!Reader->HasReadBeenAborted() && Reader->GetCurrentOffset() < CurrentBlockGroupBlockEndOffset)
4291       Объявляет — uint32 ElementID;
4292       Объявляет — int64 ElementLen;
4293       Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4294       Если (!Reader->ReadElementID(ElementID) || !Reader->ReadElementLength(ElementLen))
4296         Возвращает SetReadError()
4298       Иначе
4298         Если (!HandleBlockElement(ElementID, ElementLen))
4301           Возвращает SetErrorAndReturn()
4306     Записывает в CurrentBlockEndOffset значение CurrentBlockGroupBlockEndOffset
4309     Если (CurrentBlockDuration > 0)
4311       Обновляет CurrentTrackVars->DurationSumNanos операцией += с CurrentBlockDuration
4312       Записывает в CurrentTrackVars->SampleDuration значение CurrentBlockDuration
4313       Записывает в CurrentBlockDuration значение 0
4318     Вызывает Params.SampleDuration.SetFromHNS(CurrentTrackVars->SampleDuration / 100)
4324     Записывает в Params.bIsKeyFrame значение CurrentBlockReferenceCount == 0
4327     Если (CurrentTrackVars->BlockAdditions.IsValid())
4329       Объявляет — const TArray<TMKVUniquePtr<FMKVBlockMore>>& BlocksMore = CurrentTrackVars->BlockAdditions->GetBlockMore();
4330       Цикл — for(int32 i=0; i<BlocksMore.Num(); ++i)
4332         Вызывает Params.BlockAdditionalData.Emplace(BlocksMore[i]->GetBlockAddID(), BlocksMore[i]->GetBlockAdditional())
4334       Вызывает CurrentTrackVars->BlockAdditions.Reset()
4336     Выходит из ближайшего цикла или switch — break;
4338   Ветка default
4340     Выходит из ближайшего цикла или switch — break;
4343 Возвращает Result
```

<a id="sym-442464"></a>

## Electra::FParserMKV::FMKVClusterParser::NextParseAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4347 · function

```
IParserMKV::IClusterParser::EParseAction Electra::FParserMKV::FMKVClusterParser::NextParseAction()
```

Границы Ctags · строки 4347–4461

```
4350 Если (bCheckForClusterStart)
4352   Цикл с условием — while(1)
4354     Записывает в CurrentClusterStartOffset значение Reader->GetCurrentOffset()
4356     Объявляет — uint32 ElementID = 0;
4357     Если (!Reader->ReadElementID(ElementID))
4359       Возвращает SetReadError()
4361     Если (ElementID == MKV_Cluster.ID)
4363       Выходит из ближайшего цикла или switch — break;
4365     Иначе
4367       Если ((ParseFlags & IParserMKV::EClusterParseFlags::ClusterParseFlag_AllowFullDocument) != 0)
4369         Если (ElementID == MKV_Segment.ID)
4371           Объявляет — int64 SegmentLen = 0;
4372           Если (!Reader->ReadElementLength(SegmentLen))
4374             Возвращает SetReadError()
4376           Переходит к следующей итерации — continue;
4378         Иначе
4380           Объявляет — int64 BytesToSkip = 0;
4381           Если (!Reader->ReadElementLength(BytesToSkip) || !Reader->Skip(BytesToSkip))
4383             Возвращает SetReadError()
4387       Иначе
4389         Если (!bIgnoreNonCluster)
4391           Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Not a Matroska cluster at offset %lld."), (long long int)(Reader->GetCurrentOffset()-4)))
4392           Возвращает SetErrorAndReturn()
4395         Иначе
4395           Если (ElementID == EBML_Header.ID || ElementID == MKV_Segment.ID)
4397             Возвращает IParserMKV::IClusterParser::EParseAction::EndOfData
4399           Иначе
4405             Объявляет — int64 BytesToSkip = 0;
4406             Если (!Reader->ReadElementLength(BytesToSkip) || !Reader->Skip(BytesToSkip))
4408               Возвращает SetReadError()
4416   Перебор — for(auto& tv : TrackWorkVars)
4418     Вызывает tv.Value.Restart()
4421   Записывает в CurrentClusterSize значение 0
4422   Записывает в CurrentBlockTypeID значение 0
4423   Записывает в CurrentBlockSize значение 0
4424   Записывает в ClusterTimestamp значение 0
4425   Если (!Reader->ReadElementLength(CurrentClusterSize))
4427     Возвращает SetReadError()
4429   Записывает в CurrentClusterEndOffset значение Reader->GetCurrentOffset() + CurrentClusterSize
4430   Если (ParseUntilStartOfBlock(true) != IClusterParser::EParseAction::ReadFrameData)
4432     Возвращает SetReadError()
4435   Записывает в bCheckForClusterStart значение false
4436   Объявляет — IParserMKV::IClusterParser::EParseAction Result = CurrentBlockTypeID == MKV_SimpleBlock.ID ? StartSimpleBlock() : StartBlockGroup();
4437   Если (Result == IParserMKV::IClusterParser::EParseAction::Failure)
4439     Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MKVParser).SetCode(ERRCODE_MKV_INTERNAL_BAD_FORMAT).SetMessage(FString::Printf(TEXT("Failed to parse cluster at offset %lld."), (long long int)CurrentClusterStartOffset))
4440     Возвращает SetErrorAndReturn()
4442   Возвращает Result
4444 Иначе
4447   Объявляет — IParserMKV::IClusterParser::EParseAction Result = CurrentBlockTypeID == MKV_SimpleBlock.ID ? ContinueSimpleBlock() : ContinueBlockGroup();
4448   Если (Result == IParserMKV::IClusterParser::EParseAction::EndOfData)
4451     Объявляет — int64 CurrentOffset = Reader->GetCurrentOffset();
4452     Если (CurrentOffset < Reader->GetEndOffset())
4454       Записывает в bCheckForClusterStart значение true
4455       Записывает в bIgnoreNonCluster значение true
4456       Возвращает NextParseAction()
4459   Возвращает Result
```

<a id="sym-442465"></a>

## Electra::FParserMKV::FMKVClusterParser::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4462 · function

```
FErrorDetail Electra::FParserMKV::FMKVClusterParser::GetLastError() const
```

Границы Ctags · строки 4462–4465

```
4464 Возвращает ErrorDetail
```

<a id="sym-442466"></a>

## Electra::FParserMKV::FMKVClusterParser::GetAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4466 · function

```
const IParserMKV::IClusterParser::IAction * Electra::FParserMKV::FMKVClusterParser::GetAction() const
```

Границы Ctags · строки 4466–4469

```
4468 Возвращает NextAction
```

<a id="sym-442467"></a>

## Electra::FParserMKV::FMKVClusterParser::GetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4471 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::GetClusterPosition() const
```

Границы Ctags · строки 4471–4474

```
4473 Возвращает CurrentClusterStartOffset
```

<a id="sym-442468"></a>

## Electra::FParserMKV::FMKVClusterParser::GetClusterBlockPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4476 · function

```
int64 Electra::FParserMKV::FMKVClusterParser::GetClusterBlockPosition() const
```

Границы Ctags · строки 4476–4479

```
4478 Возвращает CurrentBlockStartOffset
```

<a id="sym-442469"></a>

## Electra::IParserMKV::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.cpp, строка 4485 · function

```
TSharedPtrTS<IParserMKV> Electra::IParserMKV::CreateParser(IPlayerSessionServices * InPlayerSession)
```

AST · строки 4485–4488

```
4487 Возвращает MakeSharedTS<FParserMKV>(InPlayerSession)
```

<a id="sym-442470"></a>

## Electra::IParserMKV::~IParserMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 27 · prototype

```
Electra::IParserMKV::~IParserMKV()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442471"></a>

## Electra::IParserMKV::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 29 · prototype

```
TSharedPtrTS<IParserMKV> Electra::IParserMKV::CreateParser(IPlayerSessionServices * PlayerSession)
```

[Разбор связанной реализации](symbols-0443.md#sym-442469)

<a id="sym-442472"></a>

## Electra::IParserMKV::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 42 · prototype

```
FErrorDetail Electra::IParserMKV::ParseHeader(IGenericDataReader * DataReader,EParserFlags ParseFlags)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442473"></a>

## Electra::IParserMKV::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 48 · prototype

```
FErrorDetail Electra::IParserMKV::PrepareTracks()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442474"></a>

## Electra::IParserMKV::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 50 · prototype

```
FTimeValue Electra::IParserMKV::GetDuration() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442475"></a>

## Electra::IParserMKV::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 52 · prototype

```
int32 Electra::IParserMKV::GetNumberOfTracks() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442476"></a>

## Electra::IParserMKV::ICueIterator::~ICueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 57 · prototype

```
Electra::IParserMKV::ICueIterator::~ICueIterator()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442477"></a>

## Electra::IParserMKV::ICueIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 66 · prototype

```
UEMediaError Electra::IParserMKV::ICueIterator::StartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442478"></a>

## Electra::IParserMKV::ICueIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 67 · prototype

```
UEMediaError Electra::IParserMKV::ICueIterator::StartAtFirst()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442479"></a>

## Electra::IParserMKV::ICueIterator::StartAtUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 68 · prototype

```
UEMediaError Electra::IParserMKV::ICueIterator::StartAtUniqueID(uint32 CueUniqueID)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442480"></a>

## Electra::IParserMKV::ICueIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 69 · prototype

```
UEMediaError Electra::IParserMKV::ICueIterator::Next()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442481"></a>

## Electra::IParserMKV::ICueIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 70 · prototype

```
bool Electra::IParserMKV::ICueIterator::IsAtEOS() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442482"></a>

## Electra::IParserMKV::ICueIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 72 · prototype

```
const ITrack * Electra::IParserMKV::ICueIterator::GetTrack() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442483"></a>

## Electra::IParserMKV::ICueIterator::GetTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 73 · prototype

```
FTimeValue Electra::IParserMKV::ICueIterator::GetTimestamp() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442484"></a>

## Electra::IParserMKV::ICueIterator::GetClusterFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 74 · prototype

```
int64 Electra::IParserMKV::ICueIterator::GetClusterFileOffset() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442485"></a>

## Electra::IParserMKV::ICueIterator::GetClusterFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 75 · prototype

```
int64 Electra::IParserMKV::ICueIterator::GetClusterFileSize() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442486"></a>

## Electra::IParserMKV::ICueIterator::GetClusterDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 76 · prototype

```
FTimeValue Electra::IParserMKV::ICueIterator::GetClusterDuration() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442487"></a>

## Electra::IParserMKV::ICueIterator::IsLastCluster

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 77 · prototype

```
bool Electra::IParserMKV::ICueIterator::IsLastCluster() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442488"></a>

## Electra::IParserMKV::ICueIterator::GetUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 79 · prototype

```
uint32 Electra::IParserMKV::ICueIterator::GetUniqueID() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442489"></a>

## Electra::IParserMKV::ICueIterator::GetNextUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 80 · prototype

```
uint32 Electra::IParserMKV::ICueIterator::GetNextUniqueID() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442490"></a>

## Electra::IParserMKV::IClusterParser::~IClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 86 · prototype

```
Electra::IParserMKV::IClusterParser::~IClusterParser()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442491"></a>

## Electra::IParserMKV::IClusterParser::IAction::~IAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 102 · prototype

```
Electra::IParserMKV::IClusterParser::IAction::~IAction()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442492"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 103 · prototype

```
uint64 Electra::IParserMKV::IClusterParser::IAction::GetTrackID() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442493"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 104 · prototype

```
FTimeValue Electra::IParserMKV::IClusterParser::IAction::GetPTS() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442494"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 105 · prototype

```
FTimeValue Electra::IParserMKV::IClusterParser::IAction::GetDTS() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442495"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 106 · prototype

```
FTimeValue Electra::IParserMKV::IClusterParser::IAction::GetDuration() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442496"></a>

## Electra::IParserMKV::IClusterParser::IAction::IsKeyFrame

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 107 · prototype

```
bool Electra::IParserMKV::IClusterParser::IAction::IsKeyFrame() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442497"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 108 · prototype

```
int64 Electra::IParserMKV::IClusterParser::IAction::GetTimestamp() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442498"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetSegmentRelativePosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 109 · prototype

```
int64 Electra::IParserMKV::IClusterParser::IAction::GetSegmentRelativePosition() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442499"></a>

## Electra::IParserMKV::IClusterParser::IAction::GetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 110 · prototype

```
int64 Electra::IParserMKV::IClusterParser::IAction::GetClusterPosition() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442500"></a>

## Electra::IParserMKV::IClusterParser::IActionSkipOver::GetNumBytesToSkip

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 116 · prototype

```
int64 Electra::IParserMKV::IClusterParser::IActionSkipOver::GetNumBytesToSkip() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442501"></a>

## Electra::IParserMKV::IClusterParser::IActionPrependData::GetPrependData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 122 · prototype

```
const TArray<uint8> & Electra::IParserMKV::IClusterParser::IActionPrependData::GetPrependData() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442502"></a>

## Electra::IParserMKV::IClusterParser::IActionReadFrameData::GetNumBytesToRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 128 · prototype

```
int64 Electra::IParserMKV::IClusterParser::IActionReadFrameData::GetNumBytesToRead() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442503"></a>

## Electra::IParserMKV::IClusterParser::IActionDecryptData::GetDecryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 134 · prototype

```
void Electra::IParserMKV::IClusterParser::IActionDecryptData::GetDecryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleDecryptionInfo) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442504"></a>

## Electra::IParserMKV::IClusterParser::IActionFrameDone::GetBlockAdditionalData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 140 · prototype

```
const TMap<uint64,TArray<uint8>> & Electra::IParserMKV::IClusterParser::IActionFrameDone::GetBlockAdditionalData() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442505"></a>

## Electra::IParserMKV::IClusterParser::NextParseAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 148 · prototype

```
EParseAction Electra::IParserMKV::IClusterParser::NextParseAction()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442506"></a>

## Electra::IParserMKV::IClusterParser::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 153 · prototype

```
FErrorDetail Electra::IParserMKV::IClusterParser::GetLastError() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442507"></a>

## Electra::IParserMKV::IClusterParser::GetAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 161 · prototype

```
const IAction * Electra::IParserMKV::IClusterParser::GetAction() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442508"></a>

## Electra::IParserMKV::IClusterParser::GetClusterPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 167 · prototype

```
int64 Electra::IParserMKV::IClusterParser::GetClusterPosition() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442509"></a>

## Electra::IParserMKV::IClusterParser::GetClusterBlockPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 173 · prototype

```
int64 Electra::IParserMKV::IClusterParser::GetClusterBlockPosition() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442510"></a>

## Electra::IParserMKV::ITrack::~ITrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 180 · prototype

```
Electra::IParserMKV::ITrack::~ITrack()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442511"></a>

## Electra::IParserMKV::ITrack::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 182 · prototype

```
uint64 Electra::IParserMKV::ITrack::GetID() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442512"></a>

## Electra::IParserMKV::ITrack::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 183 · prototype

```
FString Electra::IParserMKV::ITrack::GetName() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442513"></a>

## Electra::IParserMKV::ITrack::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 184 · prototype

```
const TArray<uint8> & Electra::IParserMKV::ITrack::GetCodecSpecificData() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442514"></a>

## Electra::IParserMKV::ITrack::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 185 · prototype

```
const FStreamCodecInformation & Electra::IParserMKV::ITrack::GetCodecInformation() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442515"></a>

## Electra::IParserMKV::ITrack::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 186 · prototype

```
const FString Electra::IParserMKV::ITrack::GetLanguage() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442516"></a>

## Electra::IParserMKV::ITrack::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 187 · prototype

```
const BCP47::FLanguageTag Electra::IParserMKV::ITrack::GetLanguageTag() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442517"></a>

## Electra::IParserMKV::ITrack::CreateCueIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 189 · prototype

```
ICueIterator * Electra::IParserMKV::ITrack::CreateCueIterator() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442518"></a>

## Electra::IParserMKV::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 193 · prototype

```
const ITrack * Electra::IParserMKV::GetTrackByIndex(int32 Index) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442519"></a>

## Electra::IParserMKV::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 194 · prototype

```
const ITrack * Electra::IParserMKV::GetTrackByTrackID(uint64 TrackID) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442520"></a>

## Electra::IParserMKV::CreateClusterParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 207 · prototype

```
TSharedPtrTS<IClusterParser> Electra::IParserMKV::CreateClusterParser(IGenericDataReader * DataReader,const TArray<uint64> & TrackIDsToParse,EClusterParseFlags ParseFlags) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442521"></a>

## Electra::IParserMKV::AddCue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV.h, строка 212 · prototype

```
void Electra::IParserMKV::AddCue(int64 InCueTimestamp,uint64 InTrackID,int64 InCueRelativePosition,uint64 InCueBlockNumber,int64 InClusterPosition)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442522"></a>

## Electra::FMKVStaticDataReader::FMKVStaticDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 17 · prototype

```
Electra::FMKVStaticDataReader::FMKVStaticDataReader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442523"></a>

## Electra::FMKVStaticDataReader::~FMKVStaticDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 18 · prototype

```
Electra::FMKVStaticDataReader::~FMKVStaticDataReader()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442524"></a>

## Electra::FMKVStaticDataReader::SetParseData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 19 · function

```
void Electra::FMKVStaticDataReader::SetParseData(TSharedPtrTS<FWaitableBuffer> InResponseBuffer)
```

AST · строки 19–25

```
21 Записывает в ResponseBuffer значение InResponseBuffer
22 Записывает в DataSize значение ResponseBuffer->Num()
23 Записывает в Data значение (const uint8*)ResponseBuffer->GetLinearReadData()
24 Записывает в CurrentOffset значение 0
```

<a id="sym-442525"></a>

## Electra::FMKVStaticDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 27 · function

```
int64 Electra::FMKVStaticDataReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 27–44

```
29 Если (InFromOffset >= DataSize)
31   Возвращает 0
33 Записывает в InNumBytesToRead значение Utils::Min(DataSize - InFromOffset, InNumBytesToRead)
34 Если (InNumBytesToRead <= 0)
36   Возвращает 0
38 Записывает в CurrentOffset значение InFromOffset
39 Если (InDestinationBuffer)
41   Вызывает FMemory::Memcpy(InDestinationBuffer, Data+CurrentOffset, InNumBytesToRead)
43 Возвращает InNumBytesToRead
```

<a id="sym-442526"></a>

## Electra::FMKVStaticDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 45 · function

```
int64 Electra::FMKVStaticDataReader::GetCurrentOffset() const
```

AST · строки 45–46

```
46 Возвращает CurrentOffset
```

<a id="sym-442527"></a>

## Electra::FMKVStaticDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 47 · function

```
int64 Electra::FMKVStaticDataReader::GetTotalSize() const
```

AST · строки 47–48

```
48 Возвращает DataSize
```

<a id="sym-442528"></a>

## Electra::FMKVStaticDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 49 · function

```
bool Electra::FMKVStaticDataReader::HasReadBeenAborted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–50

```
50 Возвращает false
```

<a id="sym-442529"></a>

## Electra::FMKVStaticDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserMKV_Utils.h, строка 51 · function

```
bool Electra::FMKVStaticDataReader::HasReachedEOF() const
```

AST · строки 51–52

```
52 Вызывает check(!"this should not be called")
52 Возвращает false
```

<a id="sym-442530"></a>

## Electra::FErrorDetail::FErrorDetail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 15 · function

```
Electra::FErrorDetail::FErrorDetail()
```

AST · строки 15–18

```
16 Инициализирует — : Error(UEMEDIA_ERROR_OK), Component(Facility::EFacility::Unknown), Code(0)
17 Пустое тело функции.
```

<a id="sym-442531"></a>

## Electra::FErrorDetail::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 20 · function

```
void Electra::FErrorDetail::Clear()
```

AST · строки 20–27

```
22 Вызывает DetailMessage.Empty()
23 Вызывает PlatformMessage.Empty()
24 Записывает в Error значение UEMEDIA_ERROR_OK
25 Записывает в Component значение Facility::EFacility::Unknown
26 Записывает в Code значение 0
```

<a id="sym-442532"></a>

## Electra::FErrorDetail::IsTryAgain

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 29 · function

```
bool Electra::FErrorDetail::IsTryAgain() const
```

Результат определяет оператор == для левого операнда Error и правого операнда UEMEDIA_ERROR_TRY_AGAIN.

AST · строки 29–32

```
31 Возвращает Error == UEMEDIA_ERROR_TRY_AGAIN
```

<a id="sym-442533"></a>

## Electra::FErrorDetail::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 34 · function

```
bool Electra::FErrorDetail::IsSet() const
```

AST · строки 34–37

```
36 Возвращает Error != UEMEDIA_ERROR_OK || Code != 0 || Component != Facility::EFacility::Unknown || DetailMessage.Len() || PlatformMessage.Len()
```

<a id="sym-442534"></a>

## Electra::FErrorDetail::IsOK

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 39 · function

```
bool Electra::FErrorDetail::IsOK() const
```

AST · строки 39–43

```
42 Возвращает !IsSet()
```

<a id="sym-442535"></a>

## Electra::FErrorDetail::WasAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 45 · function

```
bool Electra::FErrorDetail::WasAborted() const
```

AST · строки 45–48

```
47 Возвращает GetError() == UEMEDIA_ERROR_ABORTED
```

<a id="sym-442536"></a>

## Electra::FErrorDetail::IsError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 50 · function

```
bool Electra::FErrorDetail::IsError() const
```

AST · строки 50–53

```
52 Возвращает IsSet() && !WasAborted()
```

<a id="sym-442537"></a>

## Electra::FErrorDetail::SetTryAgain

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 55 · function

```
FErrorDetail & Electra::FErrorDetail::SetTryAgain()
```

Границы Ctags · строки 55–59

```
57 Записывает в Error значение UEMEDIA_ERROR_TRY_AGAIN
58 Возвращает *this
```

<a id="sym-442538"></a>

## Electra::FErrorDetail::SetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 61 · function

```
FErrorDetail & Electra::FErrorDetail::SetError(UEMediaError InError)
```

Границы Ctags · строки 61–65

```
63 Записывает в Error значение InError
64 Возвращает *this
```

<a id="sym-442539"></a>

## Electra::FErrorDetail::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 67 · function

```
UEMediaError Electra::FErrorDetail::GetError() const
```

AST · строки 67–70

```
69 Возвращает Error
```

<a id="sym-442540"></a>

## Electra::FErrorDetail::SetFacility

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 72 · function

```
FErrorDetail & Electra::FErrorDetail::SetFacility(Facility::EFacility InFacility)
```

Границы Ctags · строки 72–76

```
74 Записывает в Component значение InFacility
75 Возвращает *this
```

<a id="sym-442541"></a>

## Electra::FErrorDetail::GetFacility

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 78 · function

```
Facility::EFacility Electra::FErrorDetail::GetFacility() const
```

AST · строки 78–81

```
80 Возвращает Component
```

<a id="sym-442542"></a>

## Electra::FErrorDetail::SetCode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 83 · function

```
FErrorDetail & Electra::FErrorDetail::SetCode(uint16 InCode)
```

Границы Ctags · строки 83–87

```
85 Записывает в Code значение InCode
86 Возвращает *this
```

<a id="sym-442543"></a>

## Electra::FErrorDetail::GetCode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 89 · function

```
uint16 Electra::FErrorDetail::GetCode() const
```

AST · строки 89–92

```
91 Возвращает Code
```

<a id="sym-442544"></a>

## Electra::FErrorDetail::SetMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 94 · function

```
FErrorDetail & Electra::FErrorDetail::SetMessage(const FString & InDetailMessage)
```

Границы Ctags · строки 94–98

```
96 Записывает в DetailMessage значение InDetailMessage
97 Возвращает *this
```

<a id="sym-442545"></a>

## Electra::FErrorDetail::GetMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 100 · function

```
const FString & Electra::FErrorDetail::GetMessage() const
```

Границы Ctags · строки 100–103

```
102 Возвращает DetailMessage
```

<a id="sym-442546"></a>

## Electra::FErrorDetail::SetPlatformMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 105 · function

```
FErrorDetail & Electra::FErrorDetail::SetPlatformMessage(const FString & InPlatformMessage)
```

Границы Ctags · строки 105–109

```
107 Записывает в PlatformMessage значение InPlatformMessage
108 Возвращает *this
```

<a id="sym-442547"></a>

## Electra::FErrorDetail::GetPlatformMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 111 · function

```
const FString & Electra::FErrorDetail::GetPlatformMessage() const
```

Границы Ctags · строки 111–114

```
113 Возвращает PlatformMessage
```

<a id="sym-442548"></a>

## Electra::FErrorDetail::GetPrintable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/ErrorDetail.h, строка 116 · function

```
FString Electra::FErrorDetail::GetPrintable() const
```

AST · строки 116–126

```
118 Если (PlatformMessage.Len())
120   Возвращает FString::Printf(TEXT("error=%d in %s: code %u, \"%s\"; platform message \"%s\""), (int32)Error, Facility::GetName(Component), Code, *DetailMessage, *PlatformMessage)
122 Иначе
124   Возвращает FString::Printf(TEXT("error=%d in %s: code %u, \"%s\""), (int32)Error, Facility::GetName(Component), Code, *DetailMessage)
```

<a id="sym-442549"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraHTTPManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-442550"></a>

## Electra::FElectraHttpManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 38 · prototype

```
TSharedPtrTS<FElectraHttpManager> Electra::FElectraHttpManager::Create()
```

[Разбор связанной реализации](symbols-0443.md#sym-442602)

<a id="sym-442551"></a>

## Electra::FElectraHttpManager::~FElectraHttpManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 40 · prototype

```
Electra::FElectraHttpManager::~FElectraHttpManager()
```

[Разбор связанной реализации](symbols-0443.md#sym-442603)

<a id="sym-442552"></a>

## Electra::FElectraHttpManager::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 41 · prototype

```
void Electra::FElectraHttpManager::Initialize()
```

[Разбор связанной реализации](symbols-0443.md#sym-442604)

<a id="sym-442553"></a>

## Electra::FElectraHttpManager::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 43 · prototype

```
void Electra::FElectraHttpManager::AddRequest(TSharedPtrTS<FRequest> Request,bool bAutoRemoveWhenComplete)
```

[Разбор связанной реализации](symbols-0443.md#sym-442605)

<a id="sym-442554"></a>

## Electra::FElectraHttpManager::RemoveRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 44 · prototype

```
void Electra::FElectraHttpManager::RemoveRequest(TSharedPtrTS<FRequest> Request,bool bDoNotWaitForRemoval)
```

[Разбор связанной реализации](symbols-0443.md#sym-442606)

<a id="sym-442555"></a>

## Electra::FElectraHttpManager::TDeleter::operator ()

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 50 · function

```
void Electra::FElectraHttpManager::TDeleter::operator ()(FElectraHttpManager * InInstanceToDelete)
```

AST · строки 50–57

```
52 Объявляет — TFunction<void()> DeleteTask = [InInstanceToDelete]() { delete InInstanceToDelete; };
56 Вызывает FMediaRunnable::EnqueueAsyncTask(MoveTemp(DeleteTask))
```

<a id="sym-442556"></a>

## Electra::FElectraHttpManager::TDeleter::operator ()::__anonad7b5ef90102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 53 · function

```
Electra::FElectraHttpManager::TDeleter::operator ()::__anonad7b5ef90102()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [InInstanceToDelete]
54 Операция — delete InInstanceToDelete
```

<a id="sym-442557"></a>

## Electra::FElectraHttpManager::FLocalByteStream::~FLocalByteStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 62 · prototype

```
Electra::FElectraHttpManager::FLocalByteStream::~FLocalByteStream()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442558"></a>

## Electra::FElectraHttpManager::FLocalByteStream::SetConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 63 · prototype

```
void Electra::FElectraHttpManager::FLocalByteStream::SetConnected(TSharedPtrTS<FRequest> Request)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442559"></a>

## Electra::FElectraHttpManager::FLocalByteStream::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 64 · prototype

```
int32 Electra::FElectraHttpManager::FLocalByteStream::Read(TSharedPtrTS<FWaitableBuffer> RcvBuffer,TSharedPtrTS<FRequest> Request)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442560"></a>

## Electra::FElectraHttpManager::FFileStream::~FFileStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 74 · prototype

```
Electra::FElectraHttpManager::FFileStream::~FFileStream()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442561"></a>

## Electra::FElectraHttpManager::FFileStream::SetConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 75 · prototype

```
void Electra::FElectraHttpManager::FFileStream::SetConnected(TSharedPtrTS<FRequest> Request)
```

[Разбор связанной реализации](symbols-0443.md#sym-442625)

<a id="sym-442562"></a>

## Electra::FElectraHttpManager::FFileStream::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 76 · prototype

```
int32 Electra::FElectraHttpManager::FFileStream::Read(TSharedPtrTS<FWaitableBuffer> RcvBuffer,TSharedPtrTS<FRequest> Request)
```

[Разбор связанной реализации](symbols-0443.md#sym-442626)

<a id="sym-442563"></a>

## Electra::FElectraHttpManager::FDataUrl::~FDataUrl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 83 · prototype

```
Electra::FElectraHttpManager::FDataUrl::~FDataUrl()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442564"></a>

## Electra::FElectraHttpManager::FDataUrl::SetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 84 · prototype

```
bool Electra::FElectraHttpManager::FDataUrl::SetData(const FString & InUrl)
```

[Разбор связанной реализации](symbols-0443.md#sym-442627)

<a id="sym-442565"></a>

## Electra::FElectraHttpManager::FDataUrl::SetConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 85 · prototype

```
void Electra::FElectraHttpManager::FDataUrl::SetConnected(TSharedPtrTS<FRequest> Request)
```

[Разбор связанной реализации](symbols-0443.md#sym-442628)

<a id="sym-442566"></a>

## Electra::FElectraHttpManager::FDataUrl::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 86 · prototype

```
int32 Electra::FElectraHttpManager::FDataUrl::Read(TSharedPtrTS<FWaitableBuffer> RcvBuffer,TSharedPtrTS<FRequest> Request)
```

[Разбор связанной реализации](symbols-0443.md#sym-442629)

<a id="sym-442567"></a>

## Electra::FElectraHttpManager::FHTTPCallbackWrapper::FHTTPCallbackWrapper

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 94 · function

```
Electra::FElectraHttpManager::FHTTPCallbackWrapper::FHTTPCallbackWrapper(TSharedPtrTS<FElectraHttpManager> InOwner)
```

AST · строки 94–94

```
94 Инициализирует — : Owner(InOwner)
94 Пустое тело функции.
```

<a id="sym-442568"></a>

## Electra::FElectraHttpManager::FHTTPCallbackWrapper::~FHTTPCallbackWrapper

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 95 · function

```
Electra::FElectraHttpManager::FHTTPCallbackWrapper::~FHTTPCallbackWrapper()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Unbind()
```

<a id="sym-442569"></a>

## Electra::FElectraHttpManager::FHTTPCallbackWrapper::ReportRequestNotification

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 100 · function

```
void Electra::FElectraHttpManager::FHTTPCallbackWrapper::ReportRequestNotification(IElectraHTTPStreamRequestPtr InRequest,EElectraHTTPStreamNotificationReason InReason,int64 InParam)
```

AST · строки 100–108

```
102 Объявляет — FScopeLock lock(&Lock);
103 Объявляет — TSharedPtrTS<FElectraHttpManager> That = Owner.Pin();
104 Если (That.IsValid())
106   Вызывает That->OnRequestNotification(InRequest, InReason, InParam)
```

<a id="sym-442570"></a>

## Electra::FElectraHttpManager::FHTTPCallbackWrapper::Unbind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 110 · function

```
void Electra::FElectraHttpManager::FHTTPCallbackWrapper::Unbind()
```

AST · строки 110–114

```
112 Объявляет — FScopeLock lock(&Lock);
113 Вызывает Owner.Reset()
```

<a id="sym-442571"></a>

## Electra::FElectraHttpManager::FHandle::~FHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 122 · function

```
Electra::FElectraHttpManager::FHandle::~FHandle()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Cleanup()
```

<a id="sym-442572"></a>

## Electra::FElectraHttpManager::FHandle::Cleanup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 127 · function

```
void Electra::FElectraHttpManager::FHandle::Cleanup()
```

AST · строки 127–151

```
129 Если (HandleType == EHandleType::LocalHandle)
131   Вызывает LocalByteStream.Reset()
133 Иначе
133   Если (HandleType == EHandleType::ExternalHandle)
135     Вызывает LocalByteStream.Reset()
137   Иначе
137     Если (HandleType == EHandleType::HTTPHandle)
139       Если (HttpsRequestCallbackWrapper.IsValid())
141         Вызывает HttpsRequestCallbackWrapper->Unbind()
143       Вызывает HttpsRequestCallbackWrapper.Reset()
145       Если (HttpRequest.IsValid() && !ActiveResponse.bHitCache && HttpRequest->GetResponse()->GetStatus() != IElectraHTTPStreamResponse::EStatus::Completed)
147         Вызывает HttpRequest->Cancel()
149       Вызывает HttpRequest.Reset()
```

<a id="sym-442573"></a>

## Electra::FElectraHttpManager::FHandle::NeedsFetchOfUncachedParts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 153 · function

```
bool Electra::FElectraHttpManager::FHandle::NeedsFetchOfUncachedParts()
```

AST · строки 153–202

```
155 Вызывает check(HandleType == EHandleType::HTTPHandle)
158 Если (HttpResponseCache.IsValid())
160   Объявляет — TSharedPtrTS<IHTTPResponseCache::FCacheItem> CacheItem;
161   Объявляет — IHTTPResponseCache::EScatterResult Result;
162   Записывает в Result значение HttpResponseCache->GetScatteredCacheEntity(CacheItem, ActiveResponse.URL, ActiveResponse.Range, ActiveResponse.Quality)
163   Если (Result == IHTTPResponseCache::EScatterResult::FullHit)
165     Вызывает check(CacheItem.IsValid())
166     Если (CacheItem.IsValid())
168       Записывает в ActiveResponse.CacheResponse значение MoveTemp(CacheItem)
170       Возвращает false
173   Иначе
173     Если (Result == IHTTPResponseCache::EScatterResult::PartialHit)
175       Вызывает check(CacheItem.IsValid())
176       Если (CacheItem.IsValid())
179         Записывает в ActiveResponse.bIsSubRangeRequest значение true
183         Если (CacheItem->Response.IsValid())
185           Записывает в ActiveResponse.CacheResponse значение MoveTemp(CacheItem)
186           Записывает в ActiveResponse.ReceivedContentRange значение ActiveResponse.CacheResponse->Range
188           Возвращает false
190         Иначе
194           Записывает в ActiveResponse.Range значение CacheItem->Range
195           Вызывает HttpRequest->SetRange(ActiveResponse.Range.GetString())
201 Возвращает true
```

<a id="sym-442574"></a>

## Electra::FElectraHttpManager::FHandle::FRequestResponse::SizeRemaining

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 228 · function

```
int64 Electra::FElectraHttpManager::FHandle::FRequestResponse::SizeRemaining() const
```

AST · строки 228–251

```
231 Если (bIsSubRangeRequest)
234   Объявляет — int64 ExpectedEndPos = OriginalRange.GetEndIncluding() >=0 ? OriginalRange.GetEndIncluding()+1 : ReceivedContentRange.GetDocumentSize();
237   Вызывает check(ExpectedEndPos >= 0)
238   Если (ExpectedEndPos >= 0)
240     Вызывает check(ReceivedContentRange.IsSet())
241     Объявляет — int64 SizeToGo = ExpectedEndPos - (ReceivedContentRange.GetEndIncluding() + 1);
242     Вызывает check(SizeToGo >= 0)
243     Возвращает SizeToGo
245   Иначе
247     Вызывает UE_LOGF(LogElectraHTTPManager, Error, "Unknown document size in sub ranged download")
250 Возвращает 0
```

<a id="sym-442575"></a>

## Electra::FElectraHttpManager::FHandle::FRequestResponse::ClearForNextSubRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 253 · function

```
void Electra::FElectraHttpManager::FHandle::FRequestResponse::ClearForNextSubRange()
```

AST · строки 253–258

```
255 Вызывает CacheResponse.Reset()
256 Записывает в bHitCache значение false
257 Записывает в bWasAddedToCache значение false
```

<a id="sym-442576"></a>

## Electra::FElectraHttpManager::FHandle::ClearForNextSubRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 299 · function

```
void Electra::FElectraHttpManager::FHandle::ClearForNextSubRange()
```

AST · строки 299–309

```
301 Вызывает LastTimeDataReceived.SetToInvalid()
302 Вызывает TimeAtConnectionTimeoutCheck.SetToInvalid()
303 Вызывает RequestStartTime.SetToInvalid()
304 Записывает в bHttpRequestFirstEvent значение true
305 Записывает в bResponseReceived значение false
306 Записывает в bIsConnected значение false
307 Записывает в bHaveResponseHeaders значение false
308 Вызывает ActiveResponse.ClearForNextSubRange()
```

<a id="sym-442577"></a>

## Electra::FElectraHttpManager::FTransportError::FTransportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 314 · function

```
Electra::FElectraHttpManager::FTransportError::FTransportError()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает Clear()
```

<a id="sym-442578"></a>

## Electra::FElectraHttpManager::FTransportError::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 318 · function

```
void Electra::FElectraHttpManager::FTransportError::Clear()
```

AST · строки 318–322

```
320 Вызывает Message.Empty()
321 Записывает в ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_OK
```

<a id="sym-442579"></a>

## Electra::FElectraHttpManager::FTransportError::Set

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 323 · function

```
void Electra::FElectraHttpManager::FTransportError::Set(int32 InCode,const char * InMessage)
```

AST · строки 323–327

```
325 Записывает в ErrorCode значение InCode
326 Записывает в Message значение FString(InMessage)
```

<a id="sym-442580"></a>

## Electra::FElectraHttpManager::FTransportError::Set

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 328 · function

```
void Electra::FElectraHttpManager::FTransportError::Set(int32 InCode,const FString & InMessage)
```

AST · строки 328–332

```
330 Записывает в ErrorCode значение InCode
331 Записывает в Message значение InMessage
```

<a id="sym-442581"></a>

## Electra::FElectraHttpManager::CreateLocalFileHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 338 · prototype

```
FHandle * Electra::FElectraHttpManager::CreateLocalFileHandle(const FTimeValue & Now,FTransportError & OutError,const TSharedPtrTS<FRequest> & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-442582"></a>

## Electra::FElectraHttpManager::CreateHTTPHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 339 · prototype

```
FHandle * Electra::FElectraHttpManager::CreateHTTPHandle(const FTimeValue & Now,FTransportError & OutError,const TSharedPtrTS<FRequest> & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-442583"></a>

## Electra::FElectraHttpManager::PrepareHTTPHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 340 · prototype

```
bool Electra::FElectraHttpManager::PrepareHTTPHandle(const FTimeValue & Now,FHandle * InHandle,const TSharedPtrTS<FRequest> & Request,bool bIsFirstSetup)
```

[Разбор связанной реализации](symbols-0443.md#sym-442609)

<a id="sym-442584"></a>

## Electra::FElectraHttpManager::AddPendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 341 · prototype

```
void Electra::FElectraHttpManager::AddPendingRequests(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442610)

<a id="sym-442585"></a>

## Electra::FElectraHttpManager::RemovePendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 342 · prototype

```
void Electra::FElectraHttpManager::RemovePendingRequests(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442611)

<a id="sym-442586"></a>

## Electra::FElectraHttpManager::HandleCompletedRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 343 · prototype

```
void Electra::FElectraHttpManager::HandleCompletedRequests()
```

[Разбор связанной реализации](symbols-0443.md#sym-442612)

<a id="sym-442587"></a>

## Electra::FElectraHttpManager::HandlePeriodicCallbacks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 344 · prototype

```
void Electra::FElectraHttpManager::HandlePeriodicCallbacks(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442613)

<a id="sym-442588"></a>

## Electra::FElectraHttpManager::HandleTimeouts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 345 · prototype

```
void Electra::FElectraHttpManager::HandleTimeouts(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442614)

<a id="sym-442589"></a>

## Electra::FElectraHttpManager::HandleLocalFileRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 346 · prototype

```
void Electra::FElectraHttpManager::HandleLocalFileRequests()
```

[Разбор связанной реализации](symbols-0443.md#sym-442619)

<a id="sym-442590"></a>

## Electra::FElectraHttpManager::HandleExternalDataRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 347 · prototype

```
void Electra::FElectraHttpManager::HandleExternalDataRequests()
```

[Разбор связанной реализации](symbols-0443.md#sym-442620)

<a id="sym-442591"></a>

## Electra::FElectraHttpManager::HandleCachedHTTPRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 348 · prototype

```
void Electra::FElectraHttpManager::HandleCachedHTTPRequests(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442621)

<a id="sym-442592"></a>

## Electra::FElectraHttpManager::HandleHTTPRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 349 · prototype

```
void Electra::FElectraHttpManager::HandleHTTPRequests(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442622)

<a id="sym-442593"></a>

## Electra::FElectraHttpManager::HandleHTTPResponses

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 350 · prototype

```
void Electra::FElectraHttpManager::HandleHTTPResponses(const FTimeValue & Now)
```

[Разбор связанной реализации](symbols-0443.md#sym-442623)

<a id="sym-442594"></a>

## Electra::FElectraHttpManager::RemoveAllRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 351 · prototype

```
void Electra::FElectraHttpManager::RemoveAllRequests()
```

[Разбор связанной реализации](symbols-0443.md#sym-442615)

<a id="sym-442595"></a>

## Electra::FElectraHttpManager::StartHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 353 · prototype

```
bool Electra::FElectraHttpManager::StartHTTPManager()
```

[Разбор связанной реализации](symbols-0443.md#sym-442616)

<a id="sym-442596"></a>

## Electra::FElectraHttpManager::StopHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 354 · prototype

```
void Electra::FElectraHttpManager::StopHTTPManager()
```

[Разбор связанной реализации](symbols-0443.md#sym-442617)

<a id="sym-442597"></a>

## Electra::FElectraHttpManager::ProcessHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 355 · prototype

```
void Electra::FElectraHttpManager::ProcessHTTPManager()
```

[Разбор связанной реализации](symbols-0443.md#sym-442618)

<a id="sym-442598"></a>

## Electra::FElectraHttpManager::OnRequestNotification

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 358 · prototype

```
void Electra::FElectraHttpManager::OnRequestNotification(IElectraHTTPStreamRequestPtr InRequest,EElectraHTTPStreamNotificationReason InReason,int64 InParam)
```

[Разбор связанной реализации](symbols-0443.md#sym-442624)

<a id="sym-442599"></a>

## Electra::FElectraHttpManager::FRemoveRequest::SignalDone

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 363 · function

```
void Electra::FElectraHttpManager::FRemoveRequest::SignalDone()
```

AST · строки 363–370

```
365 Если (WaitingEvent.IsValid())
367   Вызывает WaitingEvent->Signal()
368   Вызывает WaitingEvent.Reset()
```

<a id="sym-442600"></a>

## Electra::IElectraHttpManager::GetDefaultUserAgent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 403 · function

```
FString Electra::IElectraHttpManager::GetDefaultUserAgent()
```

AST · строки 403–406

```
405 Возвращает FString(TEXT("X-UnrealEngine-Agent"))
```

<a id="sym-442601"></a>

## Electra::IElectraHttpManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 409 · function

```
TSharedPtrTS<IElectraHttpManager> Electra::IElectraHttpManager::Create()
```

Возвращает результат FElectraHttpManager::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FElectraHttpManager::Create()
```

<a id="sym-442602"></a>

## Electra::FElectraHttpManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 414 · function

```
TSharedPtrTS<FElectraHttpManager> Electra::FElectraHttpManager::Create()
```

AST · строки 414–433

```
416 Объявляет — FScopeLock lock(&SingletonLock);
417 Объявляет — TSharedPtrTS<FElectraHttpManager> Self = SingletonSelf.Pin();
418 Если (!Self.IsValid())
420   Объявляет — FElectraHttpManager* Manager = new FElectraHttpManager;
421   Если (Manager)
427     Записывает в Self значение MakeShareable(Manager, TDeleter())
428     Вызывает Manager->Initialize()
430   Записывает в SingletonSelf значение Self
432 Возвращает Self
```

<a id="sym-442603"></a>

## Electra::FElectraHttpManager::~FElectraHttpManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 436 · function

```
Electra::FElectraHttpManager::~FElectraHttpManager()
```

AST · строки 436–443

```
438 Записывает в bTerminate значение true
439 Если (bManagerStarted)
441   Вызывает StopHTTPManager()
```

<a id="sym-442604"></a>

## Electra::FElectraHttpManager::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 445 · function

```
void Electra::FElectraHttpManager::Initialize()
```

AST · строки 445–449

```
447 Вызывает ProgressInterval.SetFromMilliseconds(100)
448 Записывает в bManagerStarted значение StartHTTPManager()
```

<a id="sym-442605"></a>

## Electra::FElectraHttpManager::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 451 · function

```
void Electra::FElectraHttpManager::AddRequest(TSharedPtrTS<FRequest> Request,bool bAutoRemoveWhenComplete)
```

AST · строки 451–489

```
453 Объявляет — FScopeLock lock(&Lock);
454 Если (!HTTPStreamHandler.IsValid())
456   Записывает в Request->ConnectionInfo.EffectiveURL значение Request->Parameters.URL
457   Записывает в Request->ConnectionInfo.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTPMODULE_FAILURE
458   Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail. SetError(UEMEDIA_ERROR_NOT_SUPPORTED). SetFacility(Facility::EFacility::HTTPReader). SetCode(HTTP::EStatusErrorCode::ERRCODE_HTTPMODULE_FAILURE). SetMessage(FString::Printf(TEXT("FElectraHttpManager did not initialize")))
463   Записывает в Request->ConnectionInfo.RequestEndTime значение MEDIAutcTime::Current()
464   Записывает в Request->ConnectionInfo.bHasFinished значение true
465   Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
466   Если (ReceiveBuffer.IsValid())
468     Вызывает ReceiveBuffer->SetEOD()
470   Объявляет — TSharedPtrTS<FProgressListener> ProgressListener = Request->ProgressListener.Pin();
471   Если (ProgressListener.IsValid())
473     Если (ProgressListener->CompletionDelegate.IsBound())
475       Вызывает ProgressListener->CallCompletionDelegate(Request.Get())
478   Завершает вызов без значения
480 Если (!bTerminate)
483   Вызывает check(bAutoRemoveWhenComplete == false)
485   Вызывает RequestsToAdd.Enqueue(Request)
486   Вызывает RequestChangesEvent.Signal()
487   Вызывает HTTPStreamHandler->TriggerWorkSignal()
```

<a id="sym-442606"></a>

## Electra::FElectraHttpManager::RemoveRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 491 · function

```
void Electra::FElectraHttpManager::RemoveRequest(TSharedPtrTS<FRequest> Request,bool bDoNotWaitForRemoval)
```

AST · строки 491–522

```
493 Если (!HTTPStreamHandler.IsValid())
495   Завершает вызов без значения
497 Если (bDoNotWaitForRemoval)
499   Вызывает Request->ReceiveBuffer.Reset()
500   Вызывает Request->ProgressListener.Reset()
501   Объявляет — FRemoveRequest Remove;
502   Записывает в Remove.Request значение Request
503   Вызывает Lock.Lock()
504   Вызывает RequestsToRemove.Enqueue(MoveTemp(Remove))
505   Вызывает RequestChangesEvent.Signal()
506   Вызывает Lock.Unlock()
507   Вызывает HTTPStreamHandler->TriggerWorkSignal()
509 Иначе
511   Объявляет — TSharedPtrTS<FMediaEvent> WaitingEvent = MakeSharedTS<FMediaEvent>();
512   Объявляет — FRemoveRequest Remove;
513   Записывает в Remove.Request значение Request
514   Записывает в Remove.WaitingEvent значение WaitingEvent
515   Вызывает Lock.Lock()
516   Вызывает RequestsToRemove.Enqueue(MoveTemp(Remove))
517   Вызывает RequestChangesEvent.Signal()
518   Вызывает Lock.Unlock()
519   Вызывает HTTPStreamHandler->TriggerWorkSignal()
520   Вызывает WaitingEvent->Wait()
```

<a id="sym-442607"></a>

## Electra::FElectraHttpManager::CreateLocalFileHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 524 · function

```
FElectraHttpManager::FHandle * Electra::FElectraHttpManager::CreateLocalFileHandle(const FTimeValue & Now,FTransportError & OutError,const TSharedPtrTS<IElectraHttpManager::FRequest> & Request)
```

AST · строки 524–557

```
526 Объявляет — TUniquePtr<FHandle> Handle(new FHandle);
527 Записывает в Handle->Owner значение this
528 Записывает в Handle->HandleType значение FHandle::EHandleType::LocalHandle
529 Если (Request->Parameters.URL.Left(5).Equals(TEXT("data:")))
531   Объявляет — FDataUrl* DataUrl = new FDataUrl;
532   Записывает в Handle->LocalByteStream значение MakeShareable<FLocalByteStream>(DataUrl)
533   Если (!DataUrl->SetData(Request->Parameters.URL))
535     Вызывает OutError.Set(HTTP::EStatusErrorCode::ERRCODE_HTTP_FILE_COULDNT_READ_FILE, FString::Printf(TEXT("Failed to use data URL \"%s\""), *Request->Parameters.URL))
536     Возвращает nullptr
539 Иначе
541   Объявляет — FString Filename;
543   Если (FURL_RFC3986::UrlDecode(Filename, Request->Parameters.URL))
545     Объявляет — FFileStream* FileStream = new FFileStream;
546     Записывает в Handle->LocalByteStream значение MakeShareable<FLocalByteStream>(FileStream)
547     Записывает в FileStream->Filename значение Filename.Mid(7)
548     Записывает в FileStream->Archive значение MakeShareable(IFileManager::Get().CreateFileReader(*FileStream->Filename))
550   Иначе
552     Вызывает OutError.Set(HTTP::EStatusErrorCode::ERRCODE_HTTP_FILE_COULDNT_READ_FILE, FString::Printf(TEXT("Failed to parse file name \"%s\""), *Request->Parameters.URL))
553     Возвращает nullptr
556 Возвращает Handle.Release()
```

<a id="sym-442608"></a>

## Electra::FElectraHttpManager::CreateHTTPHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 559 · function

```
FElectraHttpManager::FHandle * Electra::FElectraHttpManager::CreateHTTPHandle(const FTimeValue & Now,FTransportError & OutError,const TSharedPtrTS<IElectraHttpManager::FRequest> & Request)
```

AST · строки 559–579

```
561 Объявляет — TUniquePtr<FHandle> Handle(new FHandle);
562 Записывает в Handle->Owner значение this
563 Записывает в Handle->HandleType значение FHandle::EHandleType::HTTPHandle
564 Записывает в Handle->bHttpRequestFirstEvent значение true
565 Записывает в Handle->ActiveResponse.NumSubRangeRequest значение 0
566 Записывает в Handle->ActiveResponse.OriginalRange значение Request->Parameters.Range
567 Записывает в Handle->ActiveResponse.Quality.StreamType значение Request->Parameters.StreamType
568 Записывает в Handle->ActiveResponse.Quality.QualityIndex значение Request->Parameters.QualityIndex
569 Записывает в Handle->ActiveResponse.Quality.MaxQualityIndex значение Request->Parameters.MaxQualityIndex
571 Если (PrepareHTTPHandle(Now, Handle.Get(), Request, true))
573   Возвращает Handle.Release()
575 Иначе
577   Возвращает nullptr
```

<a id="sym-442609"></a>

## Electra::FElectraHttpManager::PrepareHTTPHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 582 · function

```
bool Electra::FElectraHttpManager::PrepareHTTPHandle(const FTimeValue & Now,FHandle * Handle,const TSharedPtrTS<FRequest> & Request,bool bIsFirstSetup)
```

AST · строки 582–693

```
584 Записывает в Handle->HttpsRequestCallbackWrapper значение MakeShared<FHTTPCallbackWrapper, ESPMode::ThreadSafe>(AsShared())
585 Записывает в Handle->ActiveResponse.URL значение Request->Parameters.URL
586 Записывает в Handle->RequestStartTime значение Now
587 Вызывает Handle->TimeAtConnectionTimeoutCheck.SetToPositiveInfinity()
588 Если (Request->Parameters.ConnectTimeout.IsValid())
590   Записывает в Handle->TimeAtConnectionTimeoutCheck значение Now + Request->Parameters.ConnectTimeout
594 Если (bIsFirstSetup)
596   Записывает в Request->ConnectionInfo.RequestStartTime значение Now
597   Записывает в Handle->TimeAtNextProgressCallback значение Now + ProgressInterval
598   Записывает в Handle->ActiveResponse.Range значение Handle->ActiveResponse.OriginalRange
599   Записывает в Handle->ActiveResponse.NumSubRangeRequest значение 0
600   Записывает в Handle->BytesReadSoFar значение 0
602 Иначе
605   Вызывает Handle->ActiveResponse.Range.SetStart(Handle->ActiveResponse.ReceivedContentRange.GetEndIncluding() + 1)
606   Если (Handle->ActiveResponse.OriginalRange.GetEndIncluding() >= 0)
608     Вызывает Handle->ActiveResponse.Range.SetEndIncluding(Handle->ActiveResponse.OriginalRange.GetEndIncluding())
610   Иначе
610     Если (Handle->ActiveResponse.ReceivedContentRange.GetDocumentSize() > 0)
612       Вызывает Handle->ActiveResponse.Range.SetEndIncluding(Handle->ActiveResponse.ReceivedContentRange.GetDocumentSize() - 1)
614     Иначе
616       Вызывает Handle->ActiveResponse.Range.SetEndIncluding(-1)
618   Операция — ++Handle->ActiveResponse.NumSubRangeRequest
619   Обновляет Handle->BytesReadSoFar операцией += с Handle->ActiveResponse.NumBytesPassedOut
620   Вызывает Handle->ClearForNextSubRange()
622 Записывает в Handle->ActiveResponse.NumBytesPassedOut значение 0
623 Вызывает Handle->ActiveResponse.ReceivedContentRange.Reset()
625 Вызывает Handle->ActiveResponse.Response.Reset()
628 Записывает в Handle->bResponseReceived значение false
631 Записывает в Handle->ActiveResponse.bWasAddedToCache значение false
633 Если (HTTPStreamHandler.IsValid())
635   Записывает в Handle->HttpRequest значение HTTPStreamHandler->CreateRequest()
636   Если (!Handle->HttpRequest.IsValid())
638     Возвращает false
640   Вызывает Handle->HttpRequest->SetVerb(TEXT("GET"))
641   Записывает в Handle->HttpResponseCache значение Request->ResponseCache
643   Если (!Request->Parameters.Verb.IsEmpty())
645     Вызывает Handle->HttpRequest->SetVerb(Request->Parameters.Verb)
647     Если (!Request->Parameters.Verb.Equals(TEXT("GET")))
649       Вызывает Handle->HttpResponseCache.Reset()
653     Если (Request->Parameters.Verb.Equals(TEXT("POST")))
655       Объявляет — IElectraHTTPStreamBuffer& pdb = Handle->HttpRequest->POSTDataBuffer();
656       Вызывает pdb.AddData(MoveTemp(Request->Parameters.PostData))
657       Вызывает pdb.SetEOS()
661   Если (Request->Parameters.bCollectTimingTraces)
663     Вызывает Handle->HttpRequest->EnableTimingTraces()
665   Вызывает Handle->HttpRequest->SetURL(Request->Parameters.URL)
666   Если (Request->Parameters.UserAgent.IsSet())
668     Вызывает Handle->HttpRequest->SetUserAgent(Request->Parameters.UserAgent.Value())
670   Иначе
672     Вызывает Handle->HttpRequest->SetUserAgent(GetDefaultUserAgent())
674   Вызывает Handle->HttpRequest->AllowCompression(!Request->Parameters.AcceptEncoding.GetWithDefault(TEXT("")).Equals(TEXT("identity")))
675   Если (Handle->ActiveResponse.Range.IsSet())
677     Вызывает Handle->HttpRequest->SetRange(Handle->ActiveResponse.Range.GetString())
680   Цикл — for(int32 i=0; i<Request->Parameters.RequestHeaders.Num(); ++i)
682     Вызывает Handle->HttpRequest->AddHeader(Request->Parameters.RequestHeaders[i].Header, Request->Parameters.RequestHeaders[i].Value, false)
685   Вызывает Handle->HttpRequest->NotificationDelegate().BindThreadSafeSP(Handle->HttpsRequestCallbackWrapper.ToSharedRef(), &FHTTPCallbackWrapper::ReportRequestNotification)
686   Возвращает true
688 Иначе
690   Вызывает UE_LOGF(LogElectraHTTPManager, Error, "FElectraHttpManager is not available, cannot create request.")
691   Возвращает false
```

<a id="sym-442610"></a>

## Electra::FElectraHttpManager::AddPendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 696 · function

```
void Electra::FElectraHttpManager::AddPendingRequests(const FTimeValue & Now)
```

AST · строки 696–753

```
698 Цикл с условием — while(!RequestsToAdd.IsEmpty())
700   Объявляет — TSharedPtrTS<FRequest> Request;
701   Вызывает RequestsToAdd.Dequeue(Request)
703   Объявляет — FTransportError HttpError;
704   Записывает в Request->ConnectionInfo.EffectiveURL значение Request->Parameters.URL
707   Если ((Request->Parameters.URL.Len() > 7 && Request->Parameters.URL.Left(7) == TEXT("file://")) || (Request->Parameters.URL.Len() > 5 && Request->Parameters.URL.Left(5) == TEXT("data:")))
710     Объявляет — FHandle* Handle = CreateLocalFileHandle(Now, HttpError, Request);
711     Если (Handle)
713       Вызывает ActiveRequests.Add(Handle, Request)
715       Записывает в Request->ConnectionInfo.RequestStartTime значение Now
716       Записывает в Handle->RequestStartTime значение Now
717       Записывает в Handle->TimeAtNextProgressCallback значение Now + ProgressInterval
718       Вызывает Handle->TimeAtConnectionTimeoutCheck.SetToPositiveInfinity()
720     Иначе
722       Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail.SetError(UEMEDIA_ERROR_INTERNAL).SetFacility(Facility::EFacility::HTTPReader).SetMessage(HttpError.Message).SetCode((uint16)HttpError.ErrorCode)
723       Вызывает RequestsCompleted.Enqueue(Request)
727   Иначе
729     Объявляет — FHandle* Handle = CreateHTTPHandle(Now, HttpError, Request);
730     Если (Handle)
732       Вызывает ActiveRequests.Add(Handle, Request)
733       Если (Handle->NeedsFetchOfUncachedParts())
735         Если (HTTPStreamHandler.IsValid())
737           Вызывает HTTPStreamHandler->AddRequest(Handle->HttpRequest)
739         Иначе
741           Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail.SetError(UEMEDIA_ERROR_INTERNAL).SetFacility(Facility::EFacility::HTTPReader).SetMessage(TEXT("HTTP request failed on ProcessRequest()"))
742           Вызывает RequestsCompleted.Enqueue(Request)
746     Иначе
748       Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail.SetError(UEMEDIA_ERROR_INTERNAL).SetFacility(Facility::EFacility::HTTPReader).SetMessage(HttpError.Message).SetCode((uint16)HttpError.ErrorCode)
749       Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442611"></a>

## Electra::FElectraHttpManager::RemovePendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 755 · function

```
void Electra::FElectraHttpManager::RemovePendingRequests(const FTimeValue & Now)
```

AST · строки 755–789

```
758 Цикл с условием — while(!RequestsToRemove.IsEmpty())
760   Объявляет — FRemoveRequest Next;
761   Если (RequestsToRemove.Dequeue(Next))
763     Объявляет — TSharedPtrTS<FRequest> Request = Next.Request;
766     Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
768       Если (It.Value() == Request)
770         Объявляет — FHandle* Handle = It.Key();
771         Вызывает It.RemoveCurrent()
772         Операция — delete Handle
773         Выходит из ближайшего цикла или switch — break;
778     Если (!Request->ConnectionInfo.bHasFinished && !Request->ConnectionInfo.StatusInfo.ErrorDetail.IsError())
780       Записывает в Request->ConnectionInfo.bWasAborted значение true
782     Если (!Request->ConnectionInfo.RequestEndTime.IsValid())
784       Записывает в Request->ConnectionInfo.RequestEndTime значение Now
786     Вызывает Next.SignalDone()
```

<a id="sym-442612"></a>

## Electra::FElectraHttpManager::HandleCompletedRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 791 · function

```
void Electra::FElectraHttpManager::HandleCompletedRequests()
```

AST · строки 791–831

```
794 Цикл с условием — while(!RequestsCompleted.IsEmpty())
796   Объявляет — TSharedPtrTS<FRequest> Request;
797   Вызывает RequestsCompleted.Dequeue(Request)
799   Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
801     Если (It.Value() == Request)
803       Объявляет — FHandle* Handle = It.Key();
804       Вызывает It.RemoveCurrent()
805       Операция — delete Handle
806       Выходит из ближайшего цикла или switch — break;
810   Записывает в Request->ConnectionInfo.bHasFinished значение true
811   Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
812   Если (ReceiveBuffer.IsValid())
814     Если (Request->ConnectionInfo.StatusInfo.ErrorCode)
816       Вызывает ReceiveBuffer->SetHasErrored()
818     Вызывает ReceiveBuffer->SetEOD()
822   Объявляет — TSharedPtrTS<FProgressListener> ProgressListener = Request->ProgressListener.Pin();
823   Если (ProgressListener.IsValid())
825     Если (ProgressListener->CompletionDelegate.IsBound())
827       Вызывает ProgressListener->CallCompletionDelegate(Request.Get())
```

<a id="sym-442613"></a>

## Electra::FElectraHttpManager::HandlePeriodicCallbacks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 834 · function

```
void Electra::FElectraHttpManager::HandlePeriodicCallbacks(const FTimeValue & Now)
```

AST · строки 834–864

```
836 Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
838   Объявляет — FHandle* Handle = It.Key();
840   Если (Now >= Handle->TimeAtNextProgressCallback)
842     Обновляет Handle->TimeAtNextProgressCallback операцией += с ProgressInterval - (Now - Handle->TimeAtNextProgressCallback)
843     Объявляет — TSharedPtrTS<FProgressListener> ProgressListener = It.Value()->ProgressListener.Pin();
844     Если (ProgressListener.IsValid())
846       Если (ProgressListener->ProgressDelegate.IsBound())
848         Объявляет — int32 Result = ProgressListener->CallProgressDelegate(It.Value().Get());
850         Если (Result)
852           Записывает в It.Value()->ConnectionInfo.bWasAborted значение true
853           Записывает в It.Value()->ConnectionInfo.RequestEndTime значение MEDIAutcTime::Current()
854           Если (Handle->HttpsRequestCallbackWrapper.IsValid())
856             Вызывает Handle->HttpsRequestCallbackWrapper->Unbind()
858           Вызывает RequestsCompleted.Enqueue(It.Value())
```

<a id="sym-442614"></a>

## Electra::FElectraHttpManager::HandleTimeouts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 867 · function

```
void Electra::FElectraHttpManager::HandleTimeouts(const FTimeValue & Now)
```

AST · строки 867–932

```
869 Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
871   Объявляет — FHandle* Handle = It.Key();
874   Если (Handle->HandleType == FHandle::EHandleType::LocalHandle)
876     Переходит к следующей итерации — continue;
879   Иначе
879     Если (Handle->HandleType == FHandle::EHandleType::HTTPHandle && (Handle->ActiveResponse.CacheResponse.IsValid() || (Handle->HttpRequest.IsValid() && Handle->HttpRequest->GetResponse()->GetState() == IElectraHTTPStreamResponse::EState::Finished)))
881       Переходит к следующей итерации — continue;
884   Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
887   Если (Now >= Handle->TimeAtConnectionTimeoutCheck)
890     Если (!Handle->bIsConnected || !Handle->bHaveResponseHeaders)
892       Записывает в Request->ConnectionInfo.StatusInfo.ConnectionTimeoutAfterMilliseconds значение (Now - Handle->RequestStartTime).GetAsMilliseconds()
893       Записывает в Request->ConnectionInfo.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT
894       Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail. SetError(UEMEDIA_ERROR_READ_ERROR). SetFacility(Facility::EFacility::HTTPReader). SetCode(HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT). SetMessage(FString::Printf(TEXT("Connection timeout after %d milliseconds, limit was %d"), Request->ConnectionInfo.StatusInfo.ConnectionTimeoutAfterMilliseconds, (int32)Request->Parameters.ConnectTimeout.GetAsMilliseconds()))
899       Записывает в Request->ConnectionInfo.RequestEndTime значение Now
900       Если (Handle->HttpsRequestCallbackWrapper.IsValid())
902         Вызывает Handle->HttpsRequestCallbackWrapper->Unbind()
904       Вызывает RequestsCompleted.Enqueue(Request)
906     Вызывает Handle->TimeAtConnectionTimeoutCheck.SetToPositiveInfinity()
910   Если (Handle->LastTimeDataReceived.IsValid() && Request->Parameters.NoDataTimeout.IsValid())
912     Объявляет — FTimeValue DeltaTime = Now - Handle->LastTimeDataReceived;
913     Если (DeltaTime >= Request->Parameters.NoDataTimeout)
915       Записывает в Request->ConnectionInfo.StatusInfo.NoDataTimeoutAfterMilliseconds значение DeltaTime.GetAsMilliseconds()
916       Записывает в Request->ConnectionInfo.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT
917       Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail. SetError(UEMEDIA_ERROR_READ_ERROR). SetFacility(Facility::EFacility::HTTPReader). SetCode(HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT). SetMessage(FString::Printf(TEXT("No data timeout after %d milliseconds, limit was %d. Received %lld of %lld bytes"), Request->ConnectionInfo.StatusInfo.NoDataTimeoutAfterMilliseconds, (int32)Request->Parameters.NoDataTimeout.GetAsMilliseconds() , (long long int)Request->ConnectionInfo.BytesReadSoFar, (long long int)Request->ConnectionInfo.ContentLength))
923       Записывает в Request->ConnectionInfo.RequestEndTime значение Now
924       Если (Handle->HttpsRequestCallbackWrapper.IsValid())
926         Вызывает Handle->HttpsRequestCallbackWrapper->Unbind()
928       Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442615"></a>

## Electra::FElectraHttpManager::RemoveAllRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 935 · function

```
void Electra::FElectraHttpManager::RemoveAllRequests()
```

AST · строки 935–954

```
937 Вызывает RequestsToAdd.Empty()
938 Цикл с условием — while(!RequestsToRemove.IsEmpty())
940   Объявляет — FRemoveRequest Next;
941   Если (RequestsToRemove.Dequeue(Next))
943     Вызывает Next.SignalDone()
946 Вызывает RequestsCompleted.Empty()
947 Цикл с условием — while(ActiveRequests.Num() != 0)
949   Объявляет — TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator();
950   Объявляет — FHandle* Handle = It.Key();
951   Вызывает It.RemoveCurrent()
952   Операция — delete Handle
```

<a id="sym-442616"></a>

## Electra::FElectraHttpManager::StartHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 957 · function

```
bool Electra::FElectraHttpManager::StartHTTPManager()
```

AST · строки 957–973

```
959 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
961 Объявляет — FParamDict HttpOptions;
962 Записывает в HTTPStreamHandler значение IElectraHTTPStream::Create(HttpOptions)
963 Если (HTTPStreamHandler.IsValid())
965   Вызывает HTTPStreamHandler->AddThreadHandlerDelegate(IElectraHTTPStream::FElectraHTTPStreamThreadHandlerDelegate::CreateThreadSafeSP(AsShared(), &FElectraHttpManager::ProcessHTTPManager))
966   Возвращает true
968 Иначе
970   Вызывает UE_LOGF(LogElectraHTTPManager, Error, "Failed to create an FElectraHttpManager instance.")
971   Возвращает false
```

<a id="sym-442617"></a>

## Electra::FElectraHttpManager::StopHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 975 · function

```
void Electra::FElectraHttpManager::StopHTTPManager()
```

AST · строки 975–991

```
977 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
979 Если (HTTPStreamHandler.IsValid())
981   Вызывает HTTPStreamHandler->RemoveThreadHandlerDelegate()
984 Вызывает RemoveAllRequests()
986 Если (HTTPStreamHandler.IsValid())
988   Вызывает HTTPStreamHandler->Close()
989   Вызывает HTTPStreamHandler.Reset()
```

<a id="sym-442618"></a>

## Electra::FElectraHttpManager::ProcessHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 993 · function

```
void Electra::FElectraHttpManager::ProcessHTTPManager()
```

AST · строки 993–1024

```
995 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
997 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_FElectraHttpManager_Worker)
998 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, ElectraHttpManager_Worker)
1000 Объявляет — FTimeValue Now = MEDIAutcTime::Current();
1002 Вызывает Lock.Lock()
1003 Вызывает AddPendingRequests(Now)
1004 Вызывает RemovePendingRequests(Now)
1005 Вызывает Lock.Unlock()
1008 Вызывает HandleLocalFileRequests()
1010 Вызывает HandleExternalDataRequests()
1012 Вызывает HandleCachedHTTPRequests(Now)
1015 Вызывает HandleHTTPRequests(Now)
1016 Вызывает HandleHTTPResponses(Now)
1019 Вызывает HandlePeriodicCallbacks(Now)
1021 Вызывает HandleTimeouts(Now)
1023 Вызывает HandleCompletedRequests()
```

<a id="sym-442619"></a>

## Electra::FElectraHttpManager::HandleLocalFileRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1028 · function

```
void Electra::FElectraHttpManager::HandleLocalFileRequests()
```

AST · строки 1028–1063

```
1030 Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
1032   Объявляет — FHandle* Handle = It.Key();
1033   Если (Handle->HandleType == FHandle::EHandleType::LocalHandle && Handle->LocalByteStream.IsValid())
1035     Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
1037     Вызывает Handle->LocalByteStream->SetConnected(Request)
1039     Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
1040     Если (ReceiveBuffer.IsValid())
1042       Объявляет — int32 NumBytesRead = Handle->LocalByteStream->Read(ReceiveBuffer, Request);
1043       Если (NumBytesRead > 0)
1045         Записывает в Handle->LastTimeDataReceived значение MEDIAutcTime::Current()
1048       Если (Handle->LocalByteStream->FileSizeToGo <= 0)
1050         Записывает в Request->ConnectionInfo.RequestEndTime значение Request->ConnectionInfo.StatusInfo.OccurredAtUTC = MEDIAutcTime::Current()
1051         Вызывает RequestsCompleted.Enqueue(Request)
1054     Иначе
1057       Записывает в Request->ConnectionInfo.bWasAborted значение true
1058       Записывает в Request->ConnectionInfo.RequestEndTime значение Request->ConnectionInfo.StatusInfo.OccurredAtUTC = MEDIAutcTime::Current()
1059       Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442620"></a>

## Electra::FElectraHttpManager::HandleExternalDataRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1065 · function

```
void Electra::FElectraHttpManager::HandleExternalDataRequests()
```

AST · строки 1065–1100

```
1067 Цикл — for (TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
1069   Объявляет — FHandle* Handle = It.Key();
1070   Если (Handle->HandleType == FHandle::EHandleType::ExternalHandle)
1072     Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
1074     Вызывает Handle->LocalByteStream->SetConnected(Request)
1076     Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
1077     Если (ReceiveBuffer.IsValid())
1079       Объявляет — int32 NumBytesRead = Handle->LocalByteStream->Read(ReceiveBuffer, Request);
1080       Если (NumBytesRead > 0)
1082         Записывает в Handle->LastTimeDataReceived значение MEDIAutcTime::Current()
1085       Если (Handle->LocalByteStream->FileSizeToGo <= 0)
1087         Записывает в Request->ConnectionInfo.RequestEndTime значение Request->ConnectionInfo.StatusInfo.OccurredAtUTC = MEDIAutcTime::Current()
1088         Вызывает RequestsCompleted.Enqueue(Request)
1091     Иначе
1094       Записывает в Request->ConnectionInfo.bWasAborted значение true
1095       Записывает в Request->ConnectionInfo.RequestEndTime значение Request->ConnectionInfo.StatusInfo.OccurredAtUTC = MEDIAutcTime::Current()
1096       Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442621"></a>

## Electra::FElectraHttpManager::HandleCachedHTTPRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1102 · function

```
void Electra::FElectraHttpManager::HandleCachedHTTPRequests(const FTimeValue & Now)
```

AST · строки 1102–1118

```
1104 Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
1106   Объявляет — FHandle* Handle = It.Key();
1107   Если (Handle->HandleType == FHandle::EHandleType::HTTPHandle)
1109     Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
1110     Если (Handle->ActiveResponse.CacheResponse.IsValid() && !Handle->ActiveResponse.bHitCache)
1112       Записывает в Handle->ActiveResponse.bHitCache значение true
1113       Объявляет — FScopeLock lock(&HTTPStreamEventLock);
1114       Вызывает NotifiedRequests.AddUnique(Handle->HttpRequest)
```

<a id="sym-442622"></a>

## Electra::FElectraHttpManager::HandleHTTPRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1121 · function

```
void Electra::FElectraHttpManager::HandleHTTPRequests(const FTimeValue & Now)
```

AST · строки 1121–1310

```
1124 Вызывает HTTPStreamEventLock.Lock()
1125 Объявляет — TArray<IElectraHTTPStreamRequestPtr> Notifieds = MoveTemp(NotifiedRequests);
1126 Вызывает HTTPStreamEventLock.Unlock()
1127 Перебор — for(auto &Notified : Notifieds)
1130   Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
1132     Объявляет — FHandle* Handle = It.Key();
1133     Если (Handle->HandleType == FHandle::EHandleType::HTTPHandle && Handle->HttpRequest == Notified)
1135       Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
1136       Объявляет — HTTP::FConnectionInfo& ci = Request->ConnectionInfo;
1138       Объявляет — IElectraHTTPStreamResponsePtr Response = Handle->HttpRequest->GetResponse();
1140       Если (Handle->ActiveResponse.CacheResponse.IsValid() && Handle->ActiveResponse.bHitCache)
1142         Записывает в Response значение Handle->ActiveResponse.CacheResponse->Response
1143         Вызывает Handle->ActiveResponse.CacheResponse.Reset()
1146       Если (Response->GetState() > IElectraHTTPStreamResponse::EState::Connecting && Handle->bHttpRequestFirstEvent)
1148         Если (Handle->ActiveResponse.NumSubRangeRequest == 0)
1150           Записывает в ci.bIsConnected значение true
1151           Записывает в ci.TimeForDNSResolve значение Response->GetTimeUntilNameResolved()
1152           Записывает в ci.TimeUntilConnected значение Response->GetTimeUntilConnected()
1154         Записывает в Handle->bIsConnected значение true
1155         Записывает в Handle->bHttpRequestFirstEvent значение false
1159       Если (Response->GetState() >= IElectraHTTPStreamResponse::EState::ReceivedResponseHeaders && !ci.bHaveResponseHeaders)
1161         Записывает в Handle->LastTimeDataReceived значение Now
1163         Объявляет — TArray<FElectraHTTPStreamHeader> Headers;
1164         Вызывает Response->GetAllHeaders(Headers)
1166         Перебор — for(auto &Header : Headers)
1168           Объявляет — HTTP::FHTTPHeader h;
1169           Записывает в h.Header значение Header.Header
1170           Записывает в h.Value значение Header.Value
1171           Вызывает ci.ResponseHeaders.Add(h)
1173         Записывает в ci.ContentLengthHeader значение Response->GetContentLengthHeader()
1174         Записывает в ci.ContentRangeHeader значение Response->GetContentRangeHeader()
1175         Записывает в ci.ContentType значение Response->GetContentTypeHeader()
1176         Записывает в ci.bIsChunked значение Response->GetTransferEncodingHeader().Find(TEXT("chunked"), ESearchCase::IgnoreCase) != INDEX_NONE
1177         Записывает в ci.HTTPVersionReceived значение Response->GetHTTPStatusLine().Find(TEXT("HTTP/1.1"), ESearchCase::IgnoreCase) != INDEX_NONE ? 11 : Response->GetHTTPStatusLine().Find(TEXT("HTTP/2"), ESearchCase::IgnoreCase) != INDEX_NONE ? 20 : Response->GetHTTPStatusLine().Find(TEXT("HTTP/1.0"), ESearchCase::IgnoreCase) != INDEX_NONE ? 10 : 11
1181         Записывает в ci.EffectiveURL значение Response->GetEffectiveURL()
1182         Записывает в ci.StatusInfo.HTTPStatus значение Response->GetHTTPResponseCode()
1183         Записывает в ci.NumberOfRedirections значение 0
1184         Объявляет — bool bContentRangeOk = ci.ContentRangeHeader.Len() ? Handle->ActiveResponse.ReceivedContentRange.ParseFromContentRangeResponse(ci.ContentRangeHeader) : true;
1187         Если (Handle->ActiveResponse.NumSubRangeRequest == 0)
1189           Объявляет — bool bHaveSize = false;
1191           Если (!ci.ContentRangeHeader.IsEmpty())
1193             Объявляет — ElectraHTTPStream::FHttpRange ContentRange;
1194             Если (ContentRange.ParseFromContentRangeResponse(ci.ContentRangeHeader))
1196               Объявляет — int64 ds = ContentRange.GetDocumentSize();
1198               Если (Handle->ActiveResponse.OriginalRange.IsEverything())
1200                 Записывает в ci.ContentLength значение ds
1202               Иначе
1205                 Если (Handle->ActiveResponse.OriginalRange.IsOpenEnded())
1208                   Записывает в ci.ContentLength значение ds >= 0 ? ds - Handle->ActiveResponse.OriginalRange.GetStart() : -1
1210                 Иначе
1213                   Объявляет — int64 end = Handle->ActiveResponse.OriginalRange.GetEndIncluding() + 1;
1214                   Если (ds >= 0 && end > ds)
1216                     Записывает в end значение ds
1218                   Записывает в ci.ContentLength значение end - Handle->ActiveResponse.OriginalRange.GetStart()
1221               Записывает в bHaveSize значение true
1224           Если (!bHaveSize)
1226             Если (!ci.ContentLengthHeader.IsEmpty())
1229               Вызывает LexFromString(ci.ContentLength, *ci.ContentLengthHeader)
1237         Если (Request->Parameters.Range.IsSet() && !Request->Parameters.Range.IsEverything())
1239           Если (ci.StatusInfo.HTTPStatus == 206 && ci.ContentRangeHeader.Len() && bContentRangeOk)
1245           Иначе
1245             Если (ci.StatusInfo.HTTPStatus == 200 && ci.ContentLength == Request->Parameters.Range.GetNumberOfBytes())
1249             Иначе
1252               Записывает в ci.bResponseNotRanged значение true
1256         Записывает в ci.bHaveResponseHeaders значение true
1257         Записывает в Handle->bHaveResponseHeaders значение true
1260         Объявляет — static const TArray<int32> GoodHTTPResponseCodes = { 200, 204, 206, 304 };
1261         Объявляет — bool bHTTPResponseOk = GoodHTTPResponseCodes.Contains(ci.StatusInfo.HTTPStatus);
1262         Объявляет — bool bFailed = false;
1263         Если (!bHTTPResponseOk || ci.bResponseNotRanged)
1265           Вызывает ci.StatusInfo.ErrorDetail.SetError(UEMEDIA_ERROR_READ_ERROR).SetFacility(Facility::EFacility::HTTPReader).SetCode(HTTP::EStatusErrorCode::ERRCODE_HTTPMODULE_FAILURE)
1266           Если (ci.StatusInfo.HTTPStatus >= 400)
1268             Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("HTTP returned status %d"), ci.StatusInfo.HTTPStatus))
1269             Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RETURNED_ERROR
1270             Записывает в bFailed значение true
1272           Иначе
1272             Если (ci.StatusInfo.HTTPStatus >= 300)
1274               Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("Reached HTTP redirection limit with returned status %d"), ci.StatusInfo.HTTPStatus))
1275               Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RETURNED_ERROR
1276               Записывает в bFailed значение true
1278             Иначе
1278               Если (ci.StatusInfo.HTTPStatus == 0)
1280                 Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("Failed to get response from server")))
1281                 Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RETURNED_ERROR
1282                 Записывает в bFailed значение true
1284               Иначе
1284                 Если (ci.bResponseNotRanged)
1286                   Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("Did not receive HTTP 206 for range request")))
1287                   Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RANGE_ERROR
1288                   Записывает в bFailed значение true
1295         Если (!Handle->HttpRequest->HasFailed() && !bFailed)
1297           Записывает в Handle->ActiveResponse.Response значение Response
1299         Иначе
1301           Записывает в ci.bHasFinished значение true
1302           Записывает в ci.RequestEndTime значение ci.StatusInfo.OccurredAtUTC = Now
1303           Вызывает Handle->HttpRequest->Cancel()
1304           Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442623"></a>

## Electra::FElectraHttpManager::HandleHTTPResponses

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1313 · function

```
void Electra::FElectraHttpManager::HandleHTTPResponses(const FTimeValue & Now)
```

AST · строки 1313–1498

```
1315 Цикл — for(TMap<FHandle*, TSharedPtrTS<FRequest>>::TIterator It = ActiveRequests.CreateIterator(); It; ++It)
1317   Объявляет — FHandle* Handle = It.Key();
1318   Если (Handle->HandleType == FHandle::EHandleType::HTTPHandle)
1320     Объявляет — TSharedPtrTS<FRequest> Request = It.Value();
1324     Объявляет — IElectraHTTPStreamResponsePtr Response = Handle->ActiveResponse.Response;
1325     Если (Response.IsValid())
1327       Объявляет — HTTP::FConnectionInfo& ci = Request->ConnectionInfo;
1328       Записывает в ci.bIsCachedResponse значение Handle->ActiveResponse.bHitCache
1331       Записывает в ci.EffectiveURL значение Response->GetEffectiveURL()
1333       Вызывает Response->GetTimingTraces(&ci.TimingTraces, TNumericLimits<int32>::Max())
1347       Если (Handle->HttpRequest->HasFailed() )
1349         Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_WRITE_ERROR
1350         Записывает в ci.StatusInfo.bReadError значение true
1351         Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("Read error after receiving %lld of %lld bytes"), (long long int)ci.BytesReadSoFar, (long long int)ci.ContentLength))
1352         Записывает в ci.bHasFinished значение true
1353         Записывает в ci.RequestEndTime значение ci.StatusInfo.OccurredAtUTC = Now
1354         Вызывает Handle->ActiveResponse.Response.Reset()
1355         Вызывает RequestsCompleted.Enqueue(Request)
1356         Переходит к следующей итерации — continue;
1359       Объявляет — bool bHasFinished = Response->GetResponseData().HasAllDataBeenConsumed();
1360       Объявляет — int64 NumDataAvailable = Response->GetResponseData().GetNumBytesAvailableForRead();
1361       Если (NumDataAvailable > 0)
1363         Если (ci.TimeUntilFirstByte <= 0.0)
1365           Записывает в ci.TimeUntilFirstByte значение Response->GetTimeUntilFirstByte()
1367         Записывает в Handle->LastTimeDataReceived значение Now
1370         Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
1371         Если (ReceiveBuffer.IsValid())
1373           Объявляет — int64 RequiredBufferSize = ci.ContentLength > 0 ? ci.ContentLength : 0;
1374           Объявляет — int64 BufferSizeAfterPush = ReceiveBuffer->Num() + NumDataAvailable;
1375           Если (BufferSizeAfterPush > RequiredBufferSize)
1377             Записывает в RequiredBufferSize значение BufferSizeAfterPush
1379           Объявляет — bool bBufferUsable = ReceiveBuffer->EnlargeTo(RequiredBufferSize);
1380           Объявляет — int64 BufferPushableSize = bBufferUsable ? NumDataAvailable : 0;
1381           Если (bBufferUsable)
1383             Если (BufferPushableSize)
1385               Объявляет — const uint8* NewDataPtr = nullptr;
1386               Объявляет — int64 NewDataSize = 0;
1387               Вызывает Response->GetResponseData().LockBuffer(NewDataPtr, NewDataSize)
1388               Объявляет — int64 NumToCopy = BufferPushableSize < NewDataSize ? BufferPushableSize : NewDataSize;
1389               Записывает в bBufferUsable значение ReceiveBuffer->PushData(NewDataPtr, NumToCopy)
1390               Вызывает Response->GetResponseData().UnlockBuffer(bBufferUsable ? NumToCopy : 0)
1391               Если (bBufferUsable)
1393                 Обновляет Handle->ActiveResponse.NumBytesPassedOut операцией += с NumToCopy
1394                 Обновляет ci.BytesReadSoFar операцией += с NumToCopy
1398           Если (!bBufferUsable)
1400             Записывает в ci.bWasAborted значение true
1401             Записывает в bHasFinished значение true
1404         Иначе
1407           Записывает в ci.bWasAborted значение true
1408           Если (Handle->HttpsRequestCallbackWrapper.IsValid())
1410             Вызывает Handle->HttpsRequestCallbackWrapper->Unbind()
1412           Записывает в bHasFinished значение true
1416       Если (bHasFinished)
1418         Если (!ci.bWasAborted && Response->GetResponseData().HasAllDataBeenConsumed())
1421           Если (Request->ResponseCache.IsValid() && Response->GetResponseData().IsCachable() && !Handle->ActiveResponse.bHitCache && !Handle->ActiveResponse.bWasAddedToCache)
1423             Записывает в Handle->ActiveResponse.bWasAddedToCache значение true
1424             Объявляет — TSharedPtrTS<IHTTPResponseCache::FCacheItem> CacheItem = MakeSharedTS<IHTTPResponseCache::FCacheItem>();
1425             Записывает в CacheItem->RequestedURL значение Request->Parameters.URL
1426             Записывает в CacheItem->EffectiveURL значение Response->GetEffectiveURL()
1427             Записывает в CacheItem->Range значение Handle->ActiveResponse.Range
1429             Записывает в CacheItem->Range.DocumentSize значение ci.ContentLength > Handle->ActiveResponse.ReceivedContentRange.GetDocumentSize() ? ci.ContentLength : Handle->ActiveResponse.ReceivedContentRange.GetDocumentSize()
1430             Если (CacheItem->Range.GetStart() < 0)
1432               Вызывает CacheItem->Range.SetStart(0)
1434             Если (CacheItem->Range.GetEndIncluding() < 0)
1436               Вызывает CacheItem->Range.SetEndIncluding(CacheItem->Range.DocumentSize - 1)
1438             Записывает в CacheItem->Response значение Response
1439             Записывает в CacheItem->Quality.QualityIndex значение Request->Parameters.QualityIndex
1440             Записывает в CacheItem->Quality.MaxQualityIndex значение Request->Parameters.MaxQualityIndex
1441             Записывает в CacheItem->Quality.StreamType значение Request->Parameters.StreamType
1442             Вызывает Request->ResponseCache->CacheEntity(CacheItem)
1446           Если (Handle->ActiveResponse.SizeRemaining() == 0)
1449             Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer = Request->ReceiveBuffer.Pin();
1450             Если (ReceiveBuffer.IsValid())
1452               Вызывает ReceiveBuffer->SetEOD()
1455           Иначе
1458             Если (PrepareHTTPHandle(Now, Handle, Request, false))
1461               Записывает в ci.bHaveResponseHeaders значение false
1462               Вызывает ci.ResponseHeaders.Empty()
1463               Если (HTTPStreamHandler.IsValid())
1465                 Если (Handle->NeedsFetchOfUncachedParts())
1467                   Вызывает HTTPStreamHandler->AddRequest(Handle->HttpRequest)
1469                 Записывает в bHasFinished значение false
1471               Иначе
1473                 Вызывает ci.StatusInfo.ErrorDetail.SetError(UEMEDIA_ERROR_INTERNAL).SetFacility(Facility::EFacility::HTTPReader).SetMessage(TEXT("HTTP sub request failed on AddRequest()"))
1476             Иначе
1479               Записывает в ci.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_WRITE_ERROR
1480               Записывает в ci.StatusInfo.bReadError значение true
1481               Вызывает ci.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("Error setting up the next sub range request")))
1486         Если (bHasFinished)
1488           Записывает в ci.bHasFinished значение true
1489           Записывает в ci.RequestEndTime значение ci.StatusInfo.OccurredAtUTC = Now
1491           Вызывает Handle->ActiveResponse.Response.Reset()
1492           Вызывает RequestsCompleted.Enqueue(Request)
```

<a id="sym-442624"></a>

## Electra::FElectraHttpManager::OnRequestNotification

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1502 · function

```
void Electra::FElectraHttpManager::OnRequestNotification(IElectraHTTPStreamRequestPtr InRequest,EElectraHTTPStreamNotificationReason InReason,int64 InParam)
```

AST · строки 1502–1510

```
1505 Если (InReason == EElectraHTTPStreamNotificationReason::ReceivedHeaders || InReason == EElectraHTTPStreamNotificationReason::Completed)
1507   Объявляет — FScopeLock lock(&HTTPStreamEventLock);
1508   Вызывает NotifiedRequests.AddUnique(MoveTemp(InRequest))
```

<a id="sym-442625"></a>

## Electra::FElectraHttpManager::FFileStream::SetConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1516 · function

```
void Electra::FElectraHttpManager::FFileStream::SetConnected(TSharedPtrTS<FRequest> Request)
```

Границы Ctags · строки 1516–1584

```
1518 Если (!bIsConnected)
1520   Записывает в bIsConnected значение true
1522   Записывает в Request->ConnectionInfo.bIsConnected значение true
1523   Записывает в Request->ConnectionInfo.bHaveResponseHeaders значение true
1524   Записывает в Request->ConnectionInfo.ContentType значение TEXT("application/octet-stream")
1525   Записывает в Request->ConnectionInfo.EffectiveURL значение Request->Parameters.URL
1526   Записывает в Request->ConnectionInfo.HTTPVersionReceived значение 11
1527   Записывает в Request->ConnectionInfo.bIsChunked значение false
1529   Если (Archive.IsValid())
1532     Если (!Request->Parameters.Range.IsSet())
1534       Записывает в Request->ConnectionInfo.ContentLength значение Archive->TotalSize()
1535       Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 200
1536       Записывает в FileStartOffset значение 0
1537       Записывает в FileSize значение Archive->TotalSize()
1538       Записывает в FileSizeToGo значение FileSize
1539       Записывает в Request->ConnectionInfo.ContentLengthHeader значение FString::Printf(TEXT("Content-Length: %lld"), (long long int)FileSize)
1541     Иначе
1543       Объявляет — int64 fs = Archive->TotalSize();
1544       Объявляет — int64 off = 0;
1545       Объявляет — int64 end = fs - 1;
1547       Вызывает check(Request->Parameters.Range.Start >= 0)
1548       Если (Request->Parameters.Range.Start >= 0)
1550         Записывает в off значение Request->Parameters.Range.Start
1551         Если (off < fs)
1553           Записывает в end значение Request->Parameters.Range.EndIncluding
1554           Если (end < 0 || end >= fs)
1556             Записывает в end значение fs - 1
1558           Объявляет — int64 numBytes = end - off + 1;
1560           Записывает в Request->ConnectionInfo.ContentLength значение numBytes
1561           Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 206
1562           Записывает в FileStartOffset значение off
1563           Записывает в FileSize значение Archive->TotalSize()
1564           Записывает в FileSizeToGo значение numBytes
1565           Записывает в Request->ConnectionInfo.ContentLengthHeader значение FString::Printf(TEXT("Content-Length: %lld"), (long long int)numBytes)
1566           Записывает в Request->ConnectionInfo.ContentRangeHeader значение FString::Printf(TEXT("Content-Range: bytes %lld-%lld/%lld"), (long long int)off, (long long int)end, (long long int)fs)
1567           Вызывает Archive->Seek(off)
1569         Иначе
1571           Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 416
1572           Записывает в Request->ConnectionInfo.ContentRangeHeader значение FString::Printf(TEXT("Content-Range: bytes */%lld"), (long long int)fs)
1577   Иначе
1579     Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 404
1580     Вызывает Request->ConnectionInfo.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("HTTP returned status 404")))
1581     Записывает в Request->ConnectionInfo.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RETURNED_ERROR
```

<a id="sym-442626"></a>

## Electra::FElectraHttpManager::FFileStream::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1586 · function

```
int32 Electra::FElectraHttpManager::FFileStream::Read(TSharedPtrTS<FWaitableBuffer> RcvBuffer,TSharedPtrTS<FRequest> Request)
```

Границы Ctags · строки 1586–1605

```
1588 Объявляет — int64 NumToRead = FileSizeToGo;
1589 Если (NumToRead)
1591   Объявляет — void* Dst = (void*) RcvBuffer->GetLinearWriteData(NumToRead);
1592   Если (Dst)
1594     Вызывает Archive->Serialize(Dst, NumToRead)
1595     Вызывает RcvBuffer->AppendedNewData(NumToRead)
1596     Обновляет Request->ConnectionInfo.BytesReadSoFar операцией += с NumToRead
1597     Обновляет FileSizeToGo операцией -= с NumToRead
1599   Иначе
1601     Записывает в NumToRead значение 0
1604 Возвращает NumToRead
```

<a id="sym-442627"></a>

## Electra::FElectraHttpManager::FDataUrl::SetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1608 · function

```
bool Electra::FElectraHttpManager::FDataUrl::SetData(const FString & InUrl)
```

Границы Ctags · строки 1608–1648

```
1611 Объявляет — FURL_RFC3986 du;
1612 Объявляет — TArray<FString> dp;
1613 Если (du.Parse(InUrl) && du.GetPathComponents(dp) && dp.Num() > 0)
1619   Объявляет — int32 base64Pos = INDEX_NONE;
1620   Если (dp.Find(TEXT("base64"), base64Pos))
1622     Если (!FBase64::Decode(dp.Last(), Data))
1624       Возвращает false
1627   Иначе
1629     Объявляет — FString unesc;
1630     Если (!FURL_RFC3986::UrlDecode(unesc, dp.Last()))
1632       Возвращает false
1634     Вызывает StringHelpers::StringToArray(Data, unesc)
1637   Если (base64Pos > 0)
1639     Записывает в MimeType значение dp[0]
1641   Иначе
1643     Записывает в MimeType значение TEXT("text/plain;charset=US-ASCII")
1645   Возвращает true
1647 Возвращает false
```

<a id="sym-442628"></a>

## Electra::FElectraHttpManager::FDataUrl::SetConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1650 · function

```
void Electra::FElectraHttpManager::FDataUrl::SetConnected(TSharedPtrTS<FRequest> Request)
```

Границы Ctags · строки 1650–1708

```
1652 Если (!bIsConnected)
1654   Записывает в bIsConnected значение true
1656   Записывает в Request->ConnectionInfo.bIsConnected значение true
1657   Записывает в Request->ConnectionInfo.bHaveResponseHeaders значение true
1658   Записывает в Request->ConnectionInfo.ContentType значение MimeType
1659   Вызывает Request->ConnectionInfo.EffectiveURL.Empty()
1660   Записывает в Request->ConnectionInfo.HTTPVersionReceived значение 11
1661   Записывает в Request->ConnectionInfo.bIsChunked значение false
1664   Если (!Request->Parameters.Range.IsSet())
1666     Записывает в Request->ConnectionInfo.ContentLength значение Data.Num()
1667     Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 200
1668     Записывает в FileStartOffset значение 0
1669     Записывает в FileSize значение Data.Num()
1670     Записывает в FileSizeToGo значение FileSize
1671     Записывает в Request->ConnectionInfo.ContentLengthHeader значение FString::Printf(TEXT("Content-Length: %lld"), (long long int)FileSize)
1673   Иначе
1675     Объявляет — int64 fs = Data.Num();
1676     Объявляет — int64 off = 0;
1677     Объявляет — int64 end = fs - 1;
1679     Вызывает check(Request->Parameters.Range.Start >= 0)
1680     Если (Request->Parameters.Range.Start >= 0)
1682       Записывает в off значение Request->Parameters.Range.Start
1683       Если (off < fs)
1685         Записывает в end значение Request->Parameters.Range.EndIncluding
1686         Если (end < 0 || end >= fs)
1688           Записывает в end значение fs - 1
1690         Объявляет — int64 numBytes = end - off + 1;
1692         Записывает в Request->ConnectionInfo.ContentLength значение numBytes
1693         Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 206
1694         Записывает в FileStartOffset значение off
1695         Записывает в FileSize значение Data.Num()
1696         Записывает в FileSizeToGo значение numBytes
1697         Записывает в Request->ConnectionInfo.ContentLengthHeader значение FString::Printf(TEXT("Content-Length: %lld"), (long long int)numBytes)
1698         Записывает в Request->ConnectionInfo.ContentRangeHeader значение FString::Printf(TEXT("Content-Range: bytes %lld-%lld/%lld"), (long long int)off, (long long int)end, (long long int)fs)
1700       Иначе
1702         Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение 416
1703         Записывает в Request->ConnectionInfo.ContentRangeHeader значение FString::Printf(TEXT("Content-Range: bytes */%lld"), (long long int)fs)
```

<a id="sym-442629"></a>

## Electra::FElectraHttpManager::FDataUrl::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.cpp, строка 1710 · function

```
int32 Electra::FElectraHttpManager::FDataUrl::Read(TSharedPtrTS<FWaitableBuffer> RcvBuffer,TSharedPtrTS<FRequest> Request)
```

Границы Ctags · строки 1710–1722

```
1712 Если (RcvBuffer->EnlargeTo(FileSizeToGo))
1714   Если (RcvBuffer->PushData(Data.GetData() + FileStartOffset, FileSizeToGo))
1716     Обновляет Request->ConnectionInfo.BytesReadSoFar операцией += с FileSizeToGo
1719 Объявляет — int32 NumRead = (int32) FileSizeToGo;
1720 Записывает в FileSizeToGo значение 0
1721 Возвращает NumRead
```

<a id="sym-442630"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraHTTPManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-442631"></a>

## Electra::HTTP::FStatusInfo::Empty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 39 · function

```
void Electra::HTTP::FStatusInfo::Empty()
```

AST · строки 39–49

```
41 Вызывает ErrorDetail.Clear()
42 Вызывает OccurredAtUTC.SetToInvalid()
43 Записывает в HTTPStatus значение 0
44 Записывает в ErrorCode значение 0
45 Записывает в ConnectionTimeoutAfterMilliseconds значение 0
46 Записывает в NoDataTimeoutAfterMilliseconds значение 0
47 Записывает в bRedirectionError значение false
48 Записывает в bReadError значение false
```

<a id="sym-442632"></a>

## Electra::HTTP::FHTTPHeader::FHTTPHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 62 · prototype

```
Electra::HTTP::FHTTPHeader::FHTTPHeader()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442633"></a>

## Electra::HTTP::FHTTPHeader::FHTTPHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 63 · function

```
Electra::HTTP::FHTTPHeader::FHTTPHeader(const FString & InHeader,const FString & InValue)
```

AST · строки 63–67

```
65 Записывает в Header значение InHeader
66 Записывает в Value значение InValue
```

<a id="sym-442634"></a>

## Electra::HTTP::FHTTPHeader::SetFromString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 68 · function

```
void Electra::HTTP::FHTTPHeader::SetFromString(const FString & InString)
```

AST · строки 68–76

```
70 Объявляет — int32 ColonPos;
71 Если (InString.FindChar(TCHAR(':'), ColonPos))
73   Записывает в Header значение InString.Left(ColonPos)
74   Записывает в Value значение InString.Mid(ColonPos + 2)
```

<a id="sym-442635"></a>

## Electra::HTTP::FHTTPHeader::ParseFromString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 77 · function

```
void Electra::HTTP::FHTTPHeader::ParseFromString(FHTTPHeader & OutHeader,const FString & InString)
```

Передаёт управление OutHeader.SetFromString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает OutHeader.SetFromString(InString)
```

<a id="sym-442636"></a>

## Electra::HTTP::FConnectionInfo::GetTimingTraces

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 111 · function

```
void Electra::HTTP::FConnectionInfo::GetTimingTraces(TArray<IElectraHTTPStreamResponse::FTimingTrace> & OutTimingTraces) const
```

AST · строки 111–115

```
113 Объявляет — FScopeLock lock(&Lock);
114 Записывает в OutTimingTraces значение TimingTraces
```

<a id="sym-442637"></a>

## Electra::HTTP::FConnectionInfo::FConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 117 · prototype

```
Electra::HTTP::FConnectionInfo::FConnectionInfo()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442638"></a>

## Electra::HTTP::FConnectionInfo::FConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 119 · function

```
Electra::HTTP::FConnectionInfo::FConnectionInfo(const FConnectionInfo & rhs)
```

Передаёт управление CopyFrom с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает CopyFrom(rhs)
```

<a id="sym-442639"></a>

## Electra::HTTP::FConnectionInfo::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 124 · function

```
FConnectionInfo & Electra::HTTP::FConnectionInfo::operator =(const FConnectionInfo & rhs)
```

Границы Ctags · строки 124–131

```
126 Если (this != &rhs)
128   Вызывает CopyFrom(rhs)
130 Возвращает *this
```

<a id="sym-442640"></a>

## Electra::HTTP::FConnectionInfo::CopyFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 134 · function

```
FConnectionInfo & Electra::HTTP::FConnectionInfo::CopyFrom(const FConnectionInfo & rhs)
```

Границы Ctags · строки 134–162

```
136 Объявляет — FScopeLock l1(&Lock);
137 Объявляет — FScopeLock l2(&rhs.Lock);
138 Записывает в ResponseHeaders значение rhs.ResponseHeaders
139 Записывает в EffectiveURL значение rhs.EffectiveURL
140 Записывает в ContentType значение rhs.ContentType
141 Записывает в ContentRangeHeader значение rhs.ContentRangeHeader
142 Записывает в ContentLengthHeader значение rhs.ContentLengthHeader
143 Записывает в RequestStartTime значение rhs.RequestStartTime
144 Записывает в RequestEndTime значение rhs.RequestEndTime
145 Записывает в TimeForDNSResolve значение rhs.TimeForDNSResolve
146 Записывает в TimeUntilConnected значение rhs.TimeUntilConnected
147 Записывает в TimeUntilFirstByte значение rhs.TimeUntilFirstByte
148 Записывает в ContentLength значение rhs.ContentLength
149 Записывает в BytesReadSoFar значение rhs.BytesReadSoFar
150 Записывает в NumberOfRedirections значение rhs.NumberOfRedirections
151 Записывает в HTTPVersionReceived значение rhs.HTTPVersionReceived
152 Записывает в bIsConnected значение rhs.bIsConnected
153 Записывает в bHaveResponseHeaders значение rhs.bHaveResponseHeaders
154 Записывает в bIsChunked значение rhs.bIsChunked
155 Записывает в bWasAborted значение rhs.bWasAborted
156 Записывает в bHasFinished значение rhs.bHasFinished
157 Записывает в bResponseNotRanged значение rhs.bResponseNotRanged
158 Записывает в bIsCachedResponse значение rhs.bIsCachedResponse
159 Записывает в StatusInfo значение rhs.StatusInfo
160 Записывает в TimingTraces значение rhs.TimingTraces
161 Возвращает *this
```

<a id="sym-442641"></a>

## Electra::IElectraHttpManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 171 · prototype

```
TSharedPtrTS<IElectraHttpManager> Electra::IElectraHttpManager::Create()
```

[Разбор связанной реализации](symbols-0443.md#sym-442601)

<a id="sym-442642"></a>

## Electra::IElectraHttpManager::GetDefaultUserAgent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 173 · prototype

```
FString Electra::IElectraHttpManager::GetDefaultUserAgent()
```

[Разбор связанной реализации](symbols-0443.md#sym-442600)

<a id="sym-442643"></a>

## Electra::IElectraHttpManager::~IElectraHttpManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 175 · prototype

```
Electra::IElectraHttpManager::~IElectraHttpManager()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442644"></a>

## Electra::IElectraHttpManager::FProgressListener::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 181 · prototype

```
Electra::IElectraHttpManager::FProgressListener::DECLARE_DELEGATE_RetVal_OneParam(int32,FProgressDelegate,const FRequest *)
```

Явное объявление · строки 181–181

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FProgressDelegate,const FRequest *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-442645"></a>

## Electra::IElectraHttpManager::FProgressListener::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 182 · prototype

```
Electra::IElectraHttpManager::FProgressListener::DECLARE_DELEGATE_OneParam(FCompletionDelegate,const FRequest *)
```

Явное объявление · строки 182–182

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompletionDelegate,const FRequest *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-442646"></a>

## Electra::IElectraHttpManager::FProgressListener::~FProgressListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 184 · function

```
Electra::IElectraHttpManager::FProgressListener::~FProgressListener()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Clear()
```

<a id="sym-442647"></a>

## Electra::IElectraHttpManager::FProgressListener::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 188 · function

```
void Electra::IElectraHttpManager::FProgressListener::Clear()
```

AST · строки 188–193

```
190 Объявляет — FScopeLock lock(&Lock);
191 Вызывает ProgressDelegate.Unbind()
192 Вызывает CompletionDelegate.Unbind()
```

<a id="sym-442648"></a>

## Electra::IElectraHttpManager::FProgressListener::CallProgressDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 194 · function

```
int32 Electra::IElectraHttpManager::FProgressListener::CallProgressDelegate(const FRequest * Request)
```

AST · строки 194–202

```
196 Объявляет — FScopeLock lock(&Lock);
197 Если (ProgressDelegate.IsBound())
199   Возвращает ProgressDelegate.Execute(Request)
201 Возвращает 0
```

<a id="sym-442649"></a>

## Electra::IElectraHttpManager::FProgressListener::CallCompletionDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 203 · function

```
void Electra::IElectraHttpManager::FProgressListener::CallCompletionDelegate(const FRequest * Request)
```

AST · строки 203–210

```
205 Объявляет — FScopeLock lock(&Lock);
206 Если (CompletionDelegate.IsBound())
208   Вызывает CompletionDelegate.Execute(Request)
```

<a id="sym-442650"></a>

## Electra::IElectraHttpManager::FParams::AddFromHeaderList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 218 · function

```
void Electra::IElectraHttpManager::FParams::AddFromHeaderList(const TArray<FString> & InHeaderList)
```

AST · строки 218–226

```
220 Цикл — for(int32 i=0; i<InHeaderList.Num(); ++i)
222   Объявляет — HTTP::FHTTPHeader h;
223   Вызывает h.SetFromString(InHeaderList[i])
224   Вызывает RequestHeaders.Emplace(MoveTemp(h))
```

<a id="sym-442651"></a>

## Electra::IElectraHttpManager::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 256 · prototype

```
void Electra::IElectraHttpManager::AddRequest(TSharedPtrTS<FRequest> Request,bool bAutoRemoveWhenComplete)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442652"></a>

## Electra::IElectraHttpManager::RemoveRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPManager.h, строка 257 · prototype

```
void Electra::IElectraHttpManager::RemoveRequest(TSharedPtrTS<FRequest> Request,bool bDoNotWaitForRemoval)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442653"></a>

## Electra::FHTTPResponseCache::FHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 13 · prototype

```
Electra::FHTTPResponseCache::FHTTPResponseCache(int64 InMaxByteCapacity,int32 InMaxEntries,TSharedPtr<IElectraPlayerDataCache,ESPMode::ThreadSafe> ExternalCache)
```

[Разбор связанной реализации](symbols-0443.md#sym-442749)

<a id="sym-442654"></a>

## Electra::FHTTPResponseCache::~FHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 14 · prototype

```
Electra::FHTTPResponseCache::~FHTTPResponseCache()
```

[Разбор связанной реализации](symbols-0443.md#sym-442750)

<a id="sym-442655"></a>

## Electra::FHTTPResponseCache::Disable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 16 · prototype

```
void Electra::FHTTPResponseCache::Disable()
```

[Разбор связанной реализации](symbols-0443.md#sym-442752)

<a id="sym-442656"></a>

## Electra::FHTTPResponseCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 17 · prototype

```
void Electra::FHTTPResponseCache::HandleEntityExpiration()
```

[Разбор связанной реализации](symbols-0443.md#sym-442753)

<a id="sym-442657"></a>

## Electra::FHTTPResponseCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 18 · prototype

```
void Electra::FHTTPResponseCache::CacheEntity(TSharedPtrTS<FCacheItem> EntityToAdd)
```

[Разбор связанной реализации](symbols-0443.md#sym-442754)

<a id="sym-442658"></a>

## Electra::FHTTPResponseCache::GetScatteredCacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 19 · prototype

```
EScatterResult Electra::FHTTPResponseCache::GetScatteredCacheEntity(TSharedPtrTS<FCacheItem> & OutScatteredCachedEntity,const FString & URL,const ElectraHTTPStream::FHttpRange & Range,const FQualityInfo & ForQuality)
```

[Разбор связанной реализации](symbols-0443.md#sym-442755)

<a id="sym-442659"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::FWrappedHTTPStreamBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 32 · function

```
Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::FWrappedHTTPStreamBuffer(IElectraHTTPStreamBuffer & InBufferToWrap)
```

AST · строки 32–36

```
33 Инициализирует — : WrappedBuffer(InBufferToWrap)
35 Вызывает InBufferToWrap.GetBaseBuffer(WrappedBufferBaseAddress, WrappedBufferSize)
```

<a id="sym-442660"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::~FWrappedHTTPStreamBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 37 · prototype

```
Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::~FWrappedHTTPStreamBuffer()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442661"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 39 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData(const TArray<uint8> & InNewData)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-442662"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 41 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData(TArray<uint8> && InNewData)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-442663"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 43 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData(const TConstArrayView<const uint8> & InNewData)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-442664"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 45 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::AddData(const IElectraHTTPStreamBuffer & Other,int64 Offset,int64 NumBytes)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-442665"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumTotalBytesAdded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 47 · function

```
int64 Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumTotalBytesAdded() const
```

Возвращает результат WrappedBuffer.GetNumTotalBytesAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–48

```
48 Возвращает WrappedBuffer.GetNumTotalBytesAdded()
```

<a id="sym-442666"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 49 · function

```
bool Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetEOS() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–50

```
50 Возвращает true
```

<a id="sym-442667"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 51 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetEOS()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-442668"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::ClearEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 53 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::ClearEOS()
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-442669"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::IsCachable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 55 · function

```
bool Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::IsCachable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–56

```
56 Возвращает false
```

<a id="sym-442670"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetIsCachable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 57 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetIsCachable(bool bInIsCachable)
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-442671"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetLengthFromResponseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 59 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::SetLengthFromResponseHeader(int64 InLengthFromResponseHeader)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-442672"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetLengthFromResponseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 61 · function

```
int64 Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetLengthFromResponseHeader() const
```

Возвращает результат WrappedBuffer.GetLengthFromResponseHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–62

```
62 Возвращает WrappedBuffer.GetLengthFromResponseHeader()
```

<a id="sym-442673"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumTotalBytesHandedOut

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 64 · function

```
int64 Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumTotalBytesHandedOut() const
```

AST · строки 64–67

```
66 Возвращает NumBytesHandedOut
```

<a id="sym-442674"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumBytesAvailableForRead

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 68 · function

```
int64 Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetNumBytesAvailableForRead() const
```

AST · строки 68–71

```
70 Возвращает WrappedBufferSize - NextReadPosInBuffer
```

<a id="sym-442675"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::LockBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 73 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::LockBuffer(const uint8 * & OutNextReadAddress,int64 & OutNumBytesAvailable)
```

AST · строки 73–77

```
75 Записывает в OutNextReadAddress значение WrappedBufferBaseAddress + NextReadPosInBuffer
76 Записывает в OutNumBytesAvailable значение WrappedBufferSize - NextReadPosInBuffer
```

<a id="sym-442676"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::UnlockBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 78 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::UnlockBuffer(int64 NumBytesConsumed)
```

AST · строки 78–90

```
80 Вызывает check(NumBytesConsumed >= 0 && NumBytesConsumed <= WrappedBufferSize - NextReadPosInBuffer)
81 Если (NumBytesConsumed > 0)
83   Если (NumBytesConsumed > WrappedBufferSize - NextReadPosInBuffer)
85     Записывает в NumBytesConsumed значение WrappedBufferSize - NextReadPosInBuffer
87   Обновляет NextReadPosInBuffer операцией += с NumBytesConsumed
88   Обновляет NumBytesHandedOut операцией += с NumBytesConsumed
```

<a id="sym-442677"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::RewindToBeginning

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 91 · function

```
bool Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::RewindToBeginning()
```

AST · строки 91–96

```
93 Записывает в NextReadPosInBuffer значение 0
94 Записывает в NumBytesHandedOut значение 0
95 Возвращает true
```

<a id="sym-442678"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::HasAllDataBeenConsumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 97 · function

```
bool Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::HasAllDataBeenConsumed() const
```

AST · строки 97–100

```
99 Возвращает WrappedBufferSize - NextReadPosInBuffer == 0
```

<a id="sym-442679"></a>

## Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetBaseBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 103 · function

```
void Electra::FHTTPResponseCache::FWrappedHTTPStreamBuffer::GetBaseBuffer(const uint8 * & OutBaseAddress,int64 & OutBytesInBuffer)
```

Передаёт управление check с аргументами !"Why do you get here?". Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает check(!"Why do you get here?")
```

<a id="sym-442680"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::FWrappedCacheResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 119 · function

```
Electra::FHTTPResponseCache::FWrappedCacheResponse::FWrappedCacheResponse(IElectraHTTPStreamResponsePtr InResponseToWrap)
```

AST · строки 119–124

```
120 Инициализирует — : WrappedResponse(InResponseToWrap) , WrappedBuffer(InResponseToWrap->GetResponseData())
123 Вызывает CopyHeadersExceptDateFrom(InResponseToWrap)
```

<a id="sym-442681"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::~FWrappedCacheResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 125 · prototype

```
Electra::FHTTPResponseCache::FWrappedCacheResponse::~FWrappedCacheResponse()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442682"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 127 · function

```
EStatus Electra::FHTTPResponseCache::FWrappedCacheResponse::GetStatus()
```

Возвращает результат WrappedResponse->GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–128

```
128 Возвращает WrappedResponse->GetStatus()
```

<a id="sym-442683"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 129 · function

```
EState Electra::FHTTPResponseCache::FWrappedCacheResponse::GetState()
```

Возвращает результат WrappedResponse->GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–130

```
130 Возвращает WrappedResponse->GetState()
```

<a id="sym-442684"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetErrorMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 131 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetErrorMessage()
```

Возвращает результат WrappedResponse->GetErrorMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–132

```
132 Возвращает WrappedResponse->GetErrorMessage()
```

<a id="sym-442685"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetHTTPResponseCode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 133 · function

```
int32 Electra::FHTTPResponseCache::FWrappedCacheResponse::GetHTTPResponseCode()
```

Возвращает результат WrappedResponse->GetHTTPResponseCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–134

```
134 Возвращает WrappedResponse->GetHTTPResponseCode()
```

<a id="sym-442686"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetNumResponseBytesReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 135 · function

```
int64 Electra::FHTTPResponseCache::FWrappedCacheResponse::GetNumResponseBytesReceived()
```

Возвращает результат WrappedResponse->GetNumResponseBytesReceived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–136

```
136 Возвращает WrappedResponse->GetNumResponseBytesReceived()
```

<a id="sym-442687"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetNumRequestBytesSent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 137 · function

```
int64 Electra::FHTTPResponseCache::FWrappedCacheResponse::GetNumRequestBytesSent()
```

Возвращает результат WrappedResponse->GetNumRequestBytesSent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–138

```
138 Возвращает WrappedResponse->GetNumRequestBytesSent()
```

<a id="sym-442688"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetEffectiveURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 139 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetEffectiveURL()
```

Возвращает результат WrappedResponse->GetEffectiveURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–140

```
140 Возвращает WrappedResponse->GetEffectiveURL()
```

<a id="sym-442689"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetHTTPStatusLine

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 141 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetHTTPStatusLine()
```

Возвращает результат WrappedResponse->GetHTTPStatusLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–142

```
142 Возвращает WrappedResponse->GetHTTPStatusLine()
```

<a id="sym-442690"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentLengthHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 143 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentLengthHeader()
```

Возвращает результат WrappedResponse->GetContentLengthHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–144

```
144 Возвращает WrappedResponse->GetContentLengthHeader()
```

<a id="sym-442691"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentRangeHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 145 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentRangeHeader()
```

Возвращает результат WrappedResponse->GetContentRangeHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–146

```
146 Возвращает WrappedResponse->GetContentRangeHeader()
```

<a id="sym-442692"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetAcceptRangesHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 147 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetAcceptRangesHeader()
```

Возвращает результат WrappedResponse->GetAcceptRangesHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–148

```
148 Возвращает WrappedResponse->GetAcceptRangesHeader()
```

<a id="sym-442693"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTransferEncodingHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 149 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTransferEncodingHeader()
```

Возвращает результат WrappedResponse->GetTransferEncodingHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–150

```
150 Возвращает WrappedResponse->GetTransferEncodingHeader()
```

<a id="sym-442694"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentTypeHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 151 · function

```
FString Electra::FHTTPResponseCache::FWrappedCacheResponse::GetContentTypeHeader()
```

Возвращает результат WrappedResponse->GetContentTypeHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–152

```
152 Возвращает WrappedResponse->GetContentTypeHeader()
```

<a id="sym-442695"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeElapsed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 153 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeElapsed()
```

Возвращает результат WrappedResponse->GetTimeElapsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–154

```
154 Возвращает WrappedResponse->GetTimeElapsed()
```

<a id="sym-442696"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeSinceLastDataArrived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 155 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeSinceLastDataArrived()
```

Возвращает результат WrappedResponse->GetTimeSinceLastDataArrived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–156

```
156 Возвращает WrappedResponse->GetTimeSinceLastDataArrived()
```

<a id="sym-442697"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilNameResolved

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 157 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilNameResolved()
```

Возвращает результат WrappedResponse->GetTimeUntilNameResolved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает WrappedResponse->GetTimeUntilNameResolved()
```

<a id="sym-442698"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 159 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilConnected()
```

Возвращает результат WrappedResponse->GetTimeUntilConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–160

```
160 Возвращает WrappedResponse->GetTimeUntilConnected()
```

<a id="sym-442699"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilRequestSent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 161 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilRequestSent()
```

Возвращает результат WrappedResponse->GetTimeUntilRequestSent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–162

```
162 Возвращает WrappedResponse->GetTimeUntilRequestSent()
```

<a id="sym-442700"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilHeadersAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 163 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilHeadersAvailable()
```

Возвращает результат WrappedResponse->GetTimeUntilHeadersAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–164

```
164 Возвращает WrappedResponse->GetTimeUntilHeadersAvailable()
```

<a id="sym-442701"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilFirstByte

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 165 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilFirstByte()
```

Возвращает результат WrappedResponse->GetTimeUntilFirstByte без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–166

```
166 Возвращает WrappedResponse->GetTimeUntilFirstByte()
```

<a id="sym-442702"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 167 · function

```
double Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimeUntilFinished()
```

Возвращает результат WrappedResponse->GetTimeUntilFinished без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–168

```
168 Возвращает WrappedResponse->GetTimeUntilFinished()
```

<a id="sym-442703"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimingTraces

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 170 · function

```
int32 Electra::FHTTPResponseCache::FWrappedCacheResponse::GetTimingTraces(TArray<FTimingTrace> * OutTraces,int32 InNumToRemove)
```

AST · строки 170–171

```
171 Возвращает /*WrappedResponse->GetTimeElapsed(OutTraces, 0);*/ 0
```

<a id="sym-442704"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::SetEnableTimingTraces

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 172 · function

```
void Electra::FHTTPResponseCache::FWrappedCacheResponse::SetEnableTimingTraces()
```

Передаёт управление WrappedResponse->SetEnableTimingTraces без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–173

```
173 Вызывает WrappedResponse->SetEnableTimingTraces()
```

<a id="sym-442705"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetAllHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 175 · function

```
void Electra::FHTTPResponseCache::FWrappedCacheResponse::GetAllHeaders(TArray<FElectraHTTPStreamHeader> & OutHeaders)
```

Выполняет присваивание OutHeaders из Headers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–176

```
176 Записывает в OutHeaders значение Headers
```

<a id="sym-442706"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::GetResponseData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 178 · function

```
IElectraHTTPStreamBuffer & Electra::FHTTPResponseCache::FWrappedCacheResponse::GetResponseData()
```

Границы Ctags · строки 178–179

```
179 Возвращает WrappedBuffer
```

<a id="sym-442707"></a>

## Electra::FHTTPResponseCache::FWrappedCacheResponse::CopyHeadersExceptDateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 182 · function

```
void Electra::FHTTPResponseCache::FWrappedCacheResponse::CopyHeadersExceptDateFrom(IElectraHTTPStreamResponsePtr CachedResponse)
```

AST · строки 182–198

```
184 Вызывает check(CachedResponse)
185 Если (CachedResponse.IsValid())
187   Объявляет — TArray<FElectraHTTPStreamHeader> CachedHeaders;
188   Вызывает CachedResponse->GetAllHeaders(CachedHeaders)
190   Перебор — for(auto &Header : CachedHeaders)
192     Если (!Header.Header.Equals(TEXT("Date"), ESearchCase::IgnoreCase))
194       Вызывает Headers.Emplace(Header)
```

<a id="sym-442708"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::~FSynthesizedCacheResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 209 · prototype

```
Electra::FHTTPResponseCache::FSynthesizedCacheResponse::~FSynthesizedCacheResponse()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442709"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::FSynthesizedCacheResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 210 · function

```
Electra::FHTTPResponseCache::FSynthesizedCacheResponse::FSynthesizedCacheResponse()
```

Передаёт управление Buffer.SetIsCachable с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 210–214

```
213 Вызывает Buffer.SetIsCachable(false)
```

<a id="sym-442710"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 216 · function

```
EStatus Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetStatus()
```

AST · строки 216–217

```
217 Возвращает EStatus::Completed
```

<a id="sym-442711"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 218 · function

```
EState Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetState()
```

AST · строки 218–219

```
219 Возвращает EState::Finished
```

<a id="sym-442712"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetErrorMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 220 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetErrorMessage()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–221

```
221 Возвращает FString()
```

<a id="sym-442713"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHTTPResponseCode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 222 · function

```
int32 Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHTTPResponseCode()
```

AST · строки 222–223

```
223 Возвращает HTTPResponseCode
```

<a id="sym-442714"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetNumResponseBytesReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 224 · function

```
int64 Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetNumResponseBytesReceived()
```

Возвращает результат Buffer.GetNumTotalBytesAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–225

```
225 Возвращает Buffer.GetNumTotalBytesAdded()
```

<a id="sym-442715"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetNumRequestBytesSent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 226 · function

```
int64 Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetNumRequestBytesSent()
```

AST · строки 226–227

```
227 Возвращает 0
```

<a id="sym-442716"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetEffectiveURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 228 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetEffectiveURL()
```

AST · строки 228–229

```
229 Возвращает URL
```

<a id="sym-442717"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetAllHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 231 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetAllHeaders(TArray<FElectraHTTPStreamHeader> & OutHeaders)
```

Выполняет присваивание OutHeaders из Headers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–232

```
232 Записывает в OutHeaders значение Headers
```

<a id="sym-442718"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHTTPStatusLine

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 233 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHTTPStatusLine()
```

AST · строки 233–234

```
234 Возвращает StatusLine
```

<a id="sym-442719"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentLengthHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 235 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentLengthHeader()
```

AST · строки 235–236

```
236 Возвращает GetHeader(TEXT("Content-Length"))
```

<a id="sym-442720"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentRangeHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 237 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentRangeHeader()
```

AST · строки 237–238

```
238 Возвращает GetHeader(TEXT("Content-Range"))
```

<a id="sym-442721"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetAcceptRangesHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 239 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetAcceptRangesHeader()
```

AST · строки 239–240

```
240 Возвращает GetHeader(TEXT("Accept-Ranges"))
```

<a id="sym-442722"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTransferEncodingHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 241 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTransferEncodingHeader()
```

AST · строки 241–242

```
242 Возвращает GetHeader(TEXT("Transfer-Encoding"))
```

<a id="sym-442723"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentTypeHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 243 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetContentTypeHeader()
```

AST · строки 243–244

```
244 Возвращает GetHeader(TEXT("Content-Type"))
```

<a id="sym-442724"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetResponseData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 246 · function

```
IElectraHTTPStreamBuffer & Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetResponseData()
```

Границы Ctags · строки 246–247

```
247 Возвращает Buffer
```

<a id="sym-442725"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeElapsed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 249 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeElapsed()
```

AST · строки 249–250

```
250 Возвращает 0.0
```

<a id="sym-442726"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeSinceLastDataArrived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 251 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeSinceLastDataArrived()
```

AST · строки 251–252

```
252 Возвращает 0.0
```

<a id="sym-442727"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilNameResolved

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 253 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilNameResolved()
```

AST · строки 253–254

```
254 Возвращает TimeUntilNameResolved
```

<a id="sym-442728"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 255 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilConnected()
```

AST · строки 255–256

```
256 Возвращает TimeUntilConnected
```

<a id="sym-442729"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilRequestSent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 257 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilRequestSent()
```

AST · строки 257–258

```
258 Возвращает TimeUntilRequestSent
```

<a id="sym-442730"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilHeadersAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 259 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilHeadersAvailable()
```

AST · строки 259–260

```
260 Возвращает TimeUntilHeadersAvailable
```

<a id="sym-442731"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilFirstByte

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 261 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilFirstByte()
```

AST · строки 261–262

```
262 Возвращает TimeUntilFirstByte
```

<a id="sym-442732"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 263 · function

```
double Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimeUntilFinished()
```

AST · строки 263–264

```
264 Возвращает TimeUntilFinished
```

<a id="sym-442733"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimingTraces

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 265 · function

```
int32 Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetTimingTraces(TArray<FTimingTrace> * OutTraces,int32 InNumToRemove)
```

AST · строки 265–266

```
266 Возвращает 0
```

<a id="sym-442734"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetEnableTimingTraces

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 267 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetEnableTimingTraces()
```

AST · строки 267–268

```
268 Пустое тело функции.
```

<a id="sym-442735"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilNameResolved

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 270 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilNameResolved(double InTimeUntilNameResolved)
```

Выполняет присваивание TimeUntilNameResolved из InTimeUntilNameResolved. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–271

```
271 Записывает в TimeUntilNameResolved значение InTimeUntilNameResolved
```

<a id="sym-442736"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilConnected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 272 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilConnected(double InTimeUntilConnected)
```

Выполняет присваивание TimeUntilConnected из InTimeUntilConnected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–273

```
273 Записывает в TimeUntilConnected значение InTimeUntilConnected
```

<a id="sym-442737"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilRequestSent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 274 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilRequestSent(double InTimeUntilRequestSent)
```

Выполняет присваивание TimeUntilRequestSent из InTimeUntilRequestSent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–275

```
275 Записывает в TimeUntilRequestSent значение InTimeUntilRequestSent
```

<a id="sym-442738"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilHeadersAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 276 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilHeadersAvailable(double InTimeUntilHeadersAvailable)
```

Выполняет присваивание TimeUntilHeadersAvailable из InTimeUntilHeadersAvailable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–277

```
277 Записывает в TimeUntilHeadersAvailable значение InTimeUntilHeadersAvailable
```

<a id="sym-442739"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilFirstByte

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 278 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilFirstByte(double InTimeUntilFirstByte)
```

Выполняет присваивание TimeUntilFirstByte из InTimeUntilFirstByte. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–279

```
279 Записывает в TimeUntilFirstByte значение InTimeUntilFirstByte
```

<a id="sym-442740"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 280 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetTimeUntilFinished(double InTimeUntilFinished)
```

Выполняет присваивание TimeUntilFinished из InTimeUntilFinished. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–281

```
281 Записывает в TimeUntilFinished значение InTimeUntilFinished
```

<a id="sym-442741"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::CopyHeadersExceptContentSizesAndDateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 283 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::CopyHeadersExceptContentSizesAndDateFrom(IElectraHTTPStreamResponsePtr CachedResponse)
```

AST · строки 283–301

```
285 Вызывает check(CachedResponse)
286 Если (CachedResponse.IsValid())
288   Объявляет — TArray<FElectraHTTPStreamHeader> CachedHeaders;
289   Вызывает CachedResponse->GetAllHeaders(CachedHeaders)
291   Перебор — for(auto &Header : CachedHeaders)
293     Если (!Header.Header.Equals(TEXT("Content-Length"), ESearchCase::IgnoreCase) && !Header.Header.Equals(TEXT("Content-Range"), ESearchCase::IgnoreCase) && !Header.Header.Equals(TEXT("Date"), ESearchCase::IgnoreCase))
297       Вызывает Headers.Emplace(Header)
```

<a id="sym-442742"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::AddHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 302 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::AddHeader(FString InHeader,FString InValue)
```

AST · строки 302–308

```
304 Объявляет — FElectraHTTPStreamHeader Hdr;
305 Записывает в Hdr.Header значение MoveTemp(InHeader)
306 Записывает в Hdr.Value значение MoveTemp(InValue)
307 Вызывает Headers.Emplace(MoveTemp(Hdr))
```

<a id="sym-442743"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 309 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetURL(const FString & InUrl)
```

Выполняет присваивание URL из InUrl. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–310

```
310 Записывает в URL значение InUrl
```

<a id="sym-442744"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetHTTPStatusLine

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 311 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetHTTPStatusLine(const FString & InStatusLine)
```

Выполняет присваивание StatusLine из InStatusLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–312

```
312 Записывает в StatusLine значение InStatusLine
```

<a id="sym-442745"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetHTTPResponseCode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 313 · function

```
void Electra::FHTTPResponseCache::FSynthesizedCacheResponse::SetHTTPResponseCode(int32 InResponseCode)
```

Выполняет присваивание HTTPResponseCode из InResponseCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–314

```
314 Записывает в HTTPResponseCode значение InResponseCode
```

<a id="sym-442746"></a>

## Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 316 · function

```
FString Electra::FHTTPResponseCache::FSynthesizedCacheResponse::GetHeader(const TCHAR * const InHeader)
```

AST · строки 316–326

```
318 Перебор — for(auto& Hdr : Headers)
320   Если (Hdr.Header.Equals(InHeader, ESearchCase::IgnoreCase))
322     Возвращает Hdr.Value
325 Возвращает FString()
```

<a id="sym-442747"></a>

## Electra::FHTTPResponseCache::EvictToAddSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 341 · prototype

```
void Electra::FHTTPResponseCache::EvictToAddSize(int64 ResponseSize)
```

[Разбор связанной реализации](symbols-0443.md#sym-442751)

<a id="sym-442748"></a>

## Electra::IHTTPResponseCache::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 357 · function

```
TSharedPtrTS<IHTTPResponseCache> Electra::IHTTPResponseCache::Create(int64 InMaxByteCapacity,int32 InMaxEntries,TSharedPtr<IElectraPlayerDataCache,ESPMode::ThreadSafe> ExternalCache)
```

AST · строки 357–360

```
359 Возвращает MakeSharedTS<FHTTPResponseCache>(InMaxByteCapacity, InMaxEntries, ExternalCache)
```

<a id="sym-442749"></a>

## Electra::FHTTPResponseCache::FHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 366 · function

```
Electra::FHTTPResponseCache::FHTTPResponseCache(int64 InMaxByteCapacity,int32 InMaxEntries,TSharedPtr<IElectraPlayerDataCache,ESPMode::ThreadSafe> InExternalCache)
```

AST · строки 366–375

```
367 Инициализирует — : ExternalCache(InExternalCache)
370 Если (!ExternalCache.IsValid())
372   Записывает в MaxElementSize значение InMaxByteCapacity >= 0 ? InMaxByteCapacity : 0
373   Записывает в MaxNumElements значение InMaxEntries >= 0 ? InMaxEntries : 0
```

<a id="sym-442750"></a>

## Electra::FHTTPResponseCache::~FHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 377 · function

```
Electra::FHTTPResponseCache::~FHTTPResponseCache()
```

AST · строки 377–381

```
379 Объявляет — FScopeLock ScopeLock(&Lock);
380 Вызывает Cache.Empty()
```

<a id="sym-442751"></a>

## Electra::FHTTPResponseCache::EvictToAddSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 384 · function

```
void Electra::FHTTPResponseCache::EvictToAddSize(int64 ResponseSize)
```

AST · строки 384–392

```
386 Объявляет — FScopeLock ScopeLock(&Lock);
387 Цикл с условием — while(Cache.Num() && (MaxElementSize - SizeInUse < ResponseSize || Cache.Num() >= MaxNumElements))
389   Объявляет — TSharedPtrTS<FCacheItem> Item = Cache.Pop();
390   Обновляет SizeInUse операцией -= с Item->Response->GetResponseData().GetNumTotalBytesAdded()
```

<a id="sym-442752"></a>

## Electra::FHTTPResponseCache::Disable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 395 · function

```
void Electra::FHTTPResponseCache::Disable()
```

AST · строки 395–403

```
397 Объявляет — FScopeLock ScopeLock(&Lock);
398 Вызывает Cache.Empty()
399 Вызывает ExternalCache.Reset()
400 Записывает в MaxElementSize значение 0
401 Записывает в MaxNumElements значение 0
402 Записывает в SizeInUse значение 0
```

<a id="sym-442753"></a>

## Electra::FHTTPResponseCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 406 · function

```
void Electra::FHTTPResponseCache::HandleEntityExpiration()
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-442754"></a>

## Electra::FHTTPResponseCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 411 · function

```
void Electra::FHTTPResponseCache::CacheEntity(TSharedPtrTS<FCacheItem> EntityToAdd)
```

AST · строки 411–467

```
413 Если (EntityToAdd.IsValid())
415   Если (EntityToAdd->EffectiveURL.Len())
417     Если (!ExternalCache.IsValid())
419       Объявляет — int64 SizeRequired = EntityToAdd->Response->GetResponseData().GetNumTotalBytesAdded();
420       Вызывает EvictToAddSize(SizeRequired)
421       Объявляет — FScopeLock ScopeLock(&Lock);
422       Если (SizeInUse + SizeRequired <= MaxElementSize && Cache.Num() < MaxNumElements)
424         Вызывает Cache.Insert(MoveTemp(EntityToAdd), 0)
425         Обновляет SizeInUse операцией += с SizeRequired
428     Иначе
430       Объявляет — IElectraPlayerDataCache::FItemInfo Info;
431       Записывает в Info.URI значение EntityToAdd->RequestedURL
432       Выбор ветви — switch(EntityToAdd->Quality.StreamType)
434         Ветка EStreamType::Video
435           Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Video
436           Выходит из ближайшего цикла или switch — break;
437         Ветка EStreamType::Audio
438           Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Audio
439           Выходит из ближайшего цикла или switch — break;
440         Ветка default
441           Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Other
442           Выходит из ближайшего цикла или switch — break;
444       Записывает в Info.QualityIndex значение EntityToAdd->Quality.QualityIndex
445       Записывает в Info.MaxQualityIndex значение EntityToAdd->Quality.MaxQualityIndex
447       Если (EntityToAdd->Range.GetStart() == 0 && EntityToAdd->Range.GetEndIncluding() + 1 == EntityToAdd->Range.GetDocumentSize())
449         Записывает в Info.Range.TotalSize значение EntityToAdd->Range.GetDocumentSize()
451       Иначе
453         Записывает в Info.Range.Start значение EntityToAdd->Range.GetStart()
454         Записывает в Info.Range.EndIncluding значение EntityToAdd->Range.GetEndIncluding()
455         Записывает в Info.Range.TotalSize значение EntityToAdd->Range.GetDocumentSize()
457       Объявляет — const uint8* Data = nullptr;
458       Объявляет — int64 DataSize = 0;
459       Вызывает EntityToAdd->Response->GetResponseData().GetBaseBuffer(Data, DataSize)
460       Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> Buf = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
461       Вызывает Buf->AddUninitialized(DataSize)
462       Вызывает FMemory::Memcpy(Buf->GetData(), Data, DataSize)
463       Вызывает ExternalCache->AddElementToCache(Info, Buf)
```

<a id="sym-442755"></a>

## Electra::FHTTPResponseCache::GetScatteredCacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 469 · function

```
FHTTPResponseCache::EScatterResult Electra::FHTTPResponseCache::GetScatteredCacheEntity(TSharedPtrTS<FCacheItem> & OutScatteredCachedEntity,const FString & URL,const ElectraHTTPStream::FHttpRange & InRange,const FQualityInfo & InForQuality)
```

AST · строки 469–726

```
471 Если (!ExternalCache.IsValid())
473   Объявляет — FScopeLock lock(&Lock);
475   Объявляет — TArray<TSharedPtrTS<FCacheItem>> CachedBlocks;
476   Перебор — for(auto &Entry : Cache)
478     Если (Entry->RequestedURL.Equals(URL) || Entry->EffectiveURL.Equals(URL))
480       Вызывает CachedBlocks.Add(Entry)
484   Объявляет — ElectraHTTPStream::FHttpRange Range(InRange);
488   Записывает в OutScatteredCachedEntity значение MakeSharedTS<IHTTPResponseCache::FCacheItem>()
489   Записывает в OutScatteredCachedEntity->RequestedURL значение URL
490   Записывает в OutScatteredCachedEntity->EffectiveURL значение URL
491   Записывает в OutScatteredCachedEntity->Range значение Range
494   Если (CachedBlocks.Num() == 0)
496     Возвращает EScatterResult::Miss
500   Записывает в Range.DocumentSize значение CachedBlocks[0]->Range.GetDocumentSize()
501   Если (Range.GetStart() < 0)
503     Вызывает Range.SetStart(0)
505   Если (Range.GetEndIncluding() < 0)
507     Вызывает Range.SetEndIncluding(Range.GetDocumentSize() - 1)
511   Вызывает CachedBlocks.Sort([](const TSharedPtrTS<FCacheItem>& e1, const TSharedPtrTS<FCacheItem>& e2) { return e1->Range.GetStart() < e2->Range.GetStart(); })
517   Объявляет — int64 rs = Range.GetStart();
518   Объявляет — int64 re = Range.GetEndIncluding();
519   Объявляет — int32 firstIndex;
520   Цикл — for(firstIndex=0; firstIndex<CachedBlocks.Num(); ++firstIndex)
523     Объявляет — const int64 cbstart = CachedBlocks[firstIndex]->Range.GetStart();
524     Объявляет — const int64 cbend = CachedBlocks[firstIndex]->Range.GetEndIncluding();
525     Если (re >= cbstart && rs <= cbend)
528       Если (rs < cbstart)
533         Записывает в OutScatteredCachedEntity->Range значение Range
534         Вызывает OutScatteredCachedEntity->Range.SetEndIncluding(cbstart - 1)
535         Записывает в OutScatteredCachedEntity->EffectiveURL значение CachedBlocks[firstIndex]->EffectiveURL
536         Возвращает EScatterResult::PartialHit
538       Иначе
540         Выходит из ближайшего цикла или switch — break;
545   Если (firstIndex == CachedBlocks.Num())
547     Возвращает EScatterResult::Miss
551   Если (rs == CachedBlocks[firstIndex]->Range.GetStart() && re == CachedBlocks[firstIndex]->Range.GetEndIncluding())
553     Записывает в OutScatteredCachedEntity->Response значение MakeShared<FWrappedCacheResponse, ESPMode::ThreadSafe>(CachedBlocks[firstIndex]->Response)
554     Записывает в OutScatteredCachedEntity->EffectiveURL значение CachedBlocks[firstIndex]->EffectiveURL
555     Вызывает Cache.Remove(CachedBlocks[firstIndex])
556     Вызывает Cache.Insert(CachedBlocks[firstIndex], 0)
557     Возвращает EScatterResult::FullHit
561   Объявляет — TSharedPtr<FSynthesizedCacheResponse, ESPMode::ThreadSafe> Response = MakeShared<FSynthesizedCacheResponse, ESPMode::ThreadSafe>();
562   Вызывает Response->SetURL(CachedBlocks[firstIndex]->EffectiveURL)
563   Записывает в OutScatteredCachedEntity->EffectiveURL значение CachedBlocks[firstIndex]->EffectiveURL
564   Вызывает Response->CopyHeadersExceptContentSizesAndDateFrom(CachedBlocks[firstIndex]->Response)
565   Вызывает Response->SetHTTPStatusLine(CachedBlocks[firstIndex]->Response->GetHTTPStatusLine())
568   Объявляет — TArray<TSharedPtrTS<FCacheItem>> TouchedBlocks;
569   Цикл с условием — while(1)
571     Объявляет — int64 cbstart = CachedBlocks[firstIndex]->Range.GetStart();
572     Объявляет — int64 cbend = CachedBlocks[firstIndex]->Range.GetEndIncluding();
573     Объявляет — int64 last = re < cbend ? re : cbend;
574     Объявляет — int64 offset = rs - cbstart;
575     Объявляет — int64 numAvail = last + 1 - cbstart - offset;
578     Вызывает Response->GetResponseData().AddData(CachedBlocks[firstIndex]->Response->GetResponseData(), offset, numAvail)
581     Вызывает TouchedBlocks.Add(CachedBlocks[firstIndex])
584     Записывает в rs значение last + 1
587     Если (re <= cbend)
589       Выходит из ближайшего цикла или switch — break;
592     Если (++firstIndex >= CachedBlocks.Num())
594       Выходит из ближайшего цикла или switch — break;
597     Если (CachedBlocks[firstIndex]->Range.GetStart() != rs)
599       Выходит из ближайшего цикла или switch — break;
604   Перебор — for(auto &Touched : TouchedBlocks)
606     Вызывает Cache.Remove(Touched)
607     Вызывает Cache.Insert(Touched, 0)
610   Вызывает Range.SetEndIncluding(rs - 1)
611   Если (InRange.IsSet())
613     Вызывает Response->AddHeader(TEXT("Content-Range"), FString::Printf(TEXT("bytes %lld-%lld/%lld"), (long long int)Range.GetStart(), (long long int)Range.GetEndIncluding(), (long long int)Range.GetDocumentSize()))
614     Вызывает Response->SetHTTPResponseCode(206)
615     Объявляет — FString StatusLine = Response->GetHTTPStatusLine();
616     Вызывает StatusLine.ReplaceInline(TEXT("200"), TEXT("206"))
617     Вызывает Response->SetHTTPStatusLine(StatusLine)
619   Вызывает Response->AddHeader(TEXT("Content-Length"), FString::Printf(TEXT("%lld"), (long long int)Response->GetResponseData().GetNumTotalBytesAdded()))
620   Вызывает Response->GetResponseData().SetLengthFromResponseHeader(Response->GetResponseData().GetNumTotalBytesAdded())
621   Вызывает Response->GetResponseData().SetEOS()
632   Записывает в OutScatteredCachedEntity->Response значение Response
633   Записывает в OutScatteredCachedEntity->Range значение Range
635   Возвращает EScatterResult::PartialHit
637 Иначе
639   Объявляет — IElectraPlayerDataCache::FItemInfo Info;
640   Записывает в Info.URI значение URL
641   Выбор ветви — switch(InForQuality.StreamType)
643     Ветка EStreamType::Video
644       Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Video
645       Выходит из ближайшего цикла или switch — break;
646     Ветка EStreamType::Audio
647       Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Audio
648       Выходит из ближайшего цикла или switch — break;
649     Ветка default
650       Записывает в Info.StreamType значение IElectraPlayerDataCache::FItemInfo::EStreamType::Other
651       Выходит из ближайшего цикла или switch — break;
653   Записывает в Info.QualityIndex значение InForQuality.QualityIndex
654   Записывает в Info.MaxQualityIndex значение InForQuality.MaxQualityIndex
655   Записывает в Info.Range.Start значение InRange.GetStart()
656   Записывает в Info.Range.EndIncluding значение InRange.GetEndIncluding()
657   Записывает в Info.Range.TotalSize значение -1
659   Операция — struct FResult { IElectraPlayerDataCache::ECacheResult Result; IElectraPlayerDataCache::FItemInfo ItemInfoFromCache; IElectraPlayerDataCache::FCacheDataPtr DataFromCache; FMediaEvent Event; }
666   Объявляет — TSharedPtrTS<FResult> CacheResult = MakeSharedTS<FResult>();
668   Объявляет — IElectraPlayerDataCache::FCachedDataReadCompleted FinishedDelegate;
669   Вызывает FinishedDelegate.BindLambda([CacheResult](IElectraPlayerDataCache::ECacheResult InResult, IElectraPlayerDataCache::FItemInfo InItemInfoFromCache, IElectraPlayerDataCache::FCacheDataPtr InDataFromCache) { CacheResult->Result = InResult; CacheResult->ItemInfoFromCache = InItemInfoFromCache; CacheResult->DataFromCache = InDataFromCache; CacheResult->Event.Signal(); })
676   Вызывает ExternalCache->GetElementFromCache(Info, FinishedDelegate)
677   Вызывает CacheResult->Event.Wait()
679   Записывает в OutScatteredCachedEntity значение MakeSharedTS<IHTTPResponseCache::FCacheItem>()
680   Записывает в OutScatteredCachedEntity->RequestedURL значение URL
681   Записывает в OutScatteredCachedEntity->EffectiveURL значение URL
682   Записывает в OutScatteredCachedEntity->Range значение InRange
684   Если (CacheResult->Result == IElectraPlayerDataCache::ECacheResult::Miss)
688     Возвращает EScatterResult::Miss
690   Иначе
692     Объявляет — TSharedPtr<FSynthesizedCacheResponse, ESPMode::ThreadSafe> Response = MakeShared<FSynthesizedCacheResponse, ESPMode::ThreadSafe>();
693     Вызывает Response->SetURL(URL)
696     Если (CacheResult->DataFromCache.IsValid())
698       Вызывает Response->GetResponseData().AddData(*CacheResult->DataFromCache.Get())
701     Объявляет — ElectraHTTPStream::FHttpRange Range(InRange);
702     Вызывает Range.SetStart(CacheResult->ItemInfoFromCache.Range.Start)
703     Вызывает Range.SetEndIncluding(CacheResult->ItemInfoFromCache.Range.EndIncluding)
704     Записывает в Range.DocumentSize значение CacheResult->ItemInfoFromCache.Range.TotalSize
705     Если (Range.IsSet())
707       Вызывает Response->AddHeader(TEXT("Content-Range"), FString::Printf(TEXT("bytes %lld-%lld/%lld"), (long long int)Range.GetStart(), (long long int)Range.GetEndIncluding(), (long long int)Range.GetDocumentSize()))
708       Вызывает Response->SetHTTPResponseCode(206)
709       Вызывает Response->SetHTTPStatusLine(TEXT("HTTP/1.1 206 Partial Content"))
711     Иначе
713       Вызывает Response->SetHTTPResponseCode(200)
714       Вызывает Response->SetHTTPStatusLine(TEXT("HTTP/1.1 200 OK"))
716     Вызывает Response->AddHeader(TEXT("Content-Length"), FString::Printf(TEXT("%lld"), (long long int)Response->GetResponseData().GetNumTotalBytesAdded()))
717     Вызывает Response->GetResponseData().SetLengthFromResponseHeader(Response->GetResponseData().GetNumTotalBytesAdded())
718     Вызывает Response->GetResponseData().SetEOS()
720     Записывает в OutScatteredCachedEntity->Response значение Response
721     Записывает в OutScatteredCachedEntity->Range значение Range
723     Возвращает EScatterResult::FullHit
```

<a id="sym-442756"></a>

## Electra::FHTTPResponseCache::GetScatteredCacheEntity::__anon588e5ee10102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 512 · function

```
Electra::FHTTPResponseCache::GetScatteredCacheEntity::__anon588e5ee10102(const TSharedPtrTS<FCacheItem>& e1, const TSharedPtrTS<FCacheItem>& e2)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — []
513 Возвращает e1->Range.GetStart() < e2->Range.GetStart()
```

<a id="sym-442757"></a>

## Electra::FHTTPResponseCache::GetScatteredCacheEntity::__anon588e5ee10202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.cpp, строка 670 · function

```
Electra::FHTTPResponseCache::GetScatteredCacheEntity::__anon588e5ee10202(IElectraPlayerDataCache::ECacheResult InResult, IElectraPlayerDataCache::FItemInfo InItemInfoFromCache, IElectraPlayerDataCache::FCacheDataPtr InDataFromCache)
```

Лямбда AST · строки 670–675

```
669 Захват лямбды — [CacheResult]
671 Записывает в CacheResult->Result значение InResult
672 Записывает в CacheResult->ItemInfoFromCache значение InItemInfoFromCache
673 Записывает в CacheResult->DataFromCache значение InDataFromCache
674 Вызывает CacheResult->Event.Signal()
```

<a id="sym-442758"></a>

## Electra::IHTTPResponseCache::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 35 · prototype

```
TSharedPtrTS<IHTTPResponseCache> Electra::IHTTPResponseCache::Create(int64 InMaxByteCapacity,int32 InMaxEntries,TSharedPtr<IElectraPlayerDataCache,ESPMode::ThreadSafe> ExternalCache)
```

[Разбор связанной реализации](symbols-0443.md#sym-442748)

<a id="sym-442759"></a>

## Electra::IHTTPResponseCache::~IHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 37 · prototype

```
Electra::IHTTPResponseCache::~IHTTPResponseCache()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442760"></a>

## Electra::IHTTPResponseCache::Disable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 42 · prototype

```
void Electra::IHTTPResponseCache::Disable()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442761"></a>

## Electra::IHTTPResponseCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 47 · prototype

```
void Electra::IHTTPResponseCache::HandleEntityExpiration()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442762"></a>

## Electra::IHTTPResponseCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 52 · prototype

```
void Electra::IHTTPResponseCache::CacheEntity(TSharedPtrTS<FCacheItem> EntityToAdd)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442763"></a>

## Electra::IHTTPResponseCache::GetScatteredCacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 70 · prototype

```
EScatterResult Electra::IHTTPResponseCache::GetScatteredCacheEntity(TSharedPtrTS<FCacheItem> & OutScatteredCachedEntity,const FString & URL,const ElectraHTTPStream::FHttpRange & Range,const FQualityInfo & ForQuality)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442764"></a>

## Electra::IHTTPResponseCache::IHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 73 · prototype

```
Electra::IHTTPResponseCache::IHTTPResponseCache()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442765"></a>

## Electra::IHTTPResponseCache::IHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 74 · prototype

```
Electra::IHTTPResponseCache::IHTTPResponseCache(const IHTTPResponseCache & other)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-442766"></a>

## Electra::IHTTPResponseCache::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/HTTP/HTTPResponseCache.h, строка 75 · prototype

```
IHTTPResponseCache & Electra::IHTTPResponseCache::operator =(const IHTTPResponseCache & other)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-442767"></a>

## Electra::IInfoLog::GetLevelName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/InfoLog.h, строка 28 · function

```
const TCHAR * Electra::IInfoLog::GetLevelName(ELevel InLevel)
```

AST · строки 28–42

```
30 Выбор ветви — switch (InLevel)
32   Ветка Verbose
33     Возвращает TEXT("Verbose")
34   Ветка Info
35     Возвращает TEXT("Info")
36   Ветка Warning
37     Возвращает TEXT("Warning")
38   Ветка Error
39     Возвращает TEXT("Error")
41 Возвращает TEXT("???")
```

<a id="sym-442768"></a>

## TMediaOptionalValue::TMediaOptionalValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 14 · function

```
TMediaOptionalValue::TMediaOptionalValue()
```

AST · строки 14–14

```
14 Инициализирует — : bValueIsSet(false)
14 Пустое тело функции.
```

<a id="sym-442769"></a>

## TMediaOptionalValue::TMediaOptionalValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 15 · function

```
TMediaOptionalValue::TMediaOptionalValue(const T & v)
```

AST · строки 15–15

```
15 Инициализирует — : OptionalValue(v), bValueIsSet(true)
15 Пустое тело функции.
```

<a id="sym-442770"></a>

## TMediaOptionalValue::Set

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 16 · function

```
void TMediaOptionalValue::Set(const T & v)
```

AST · строки 16–16

```
16 Записывает в OptionalValue значение v
16 Записывает в bValueIsSet значение true
```

<a id="sym-442771"></a>

## TMediaOptionalValue::SetIfNot

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 17 · function

```
void TMediaOptionalValue::SetIfNot(const T & v)
```

AST · строки 17–17

```
17 Если (!IsSet())
17   Вызывает Set(v)
```

<a id="sym-442772"></a>

## TMediaOptionalValue::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 18 · function

```
bool TMediaOptionalValue::IsSet() const
```

AST · строки 18–18

```
18 Возвращает bValueIsSet
```

<a id="sym-442773"></a>

## TMediaOptionalValue::Value

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 19 · function

```
const T & TMediaOptionalValue::Value() const
```

Границы Ctags · строки 19–19

```
19 Возвращает OptionalValue
```

<a id="sym-442774"></a>

## TMediaOptionalValue::GetWithDefault

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 20 · function

```
T TMediaOptionalValue::GetWithDefault(const T & Default) const
```

Выбирает возвращаемое выражение по условию bValueIsSet. При истинном условии вычисляется OptionalValue, при ложном — Default.

AST · строки 20–20

```
20 Возвращает bValueIsSet ? OptionalValue : Default
```

<a id="sym-442775"></a>

## TMediaOptionalValue::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 21 · function

```
void TMediaOptionalValue::Reset()
```

Выполняет присваивание bValueIsSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в bValueIsSet значение false
```

<a id="sym-442776"></a>

## TMediaOptionalValue::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OptionalValue.h, строка 24 · function

```
TMediaOptionalValue & TMediaOptionalValue::operator =(const T & v)
```

Границы Ctags · строки 24–24

```
24 Вызывает Set(v)
24 Возвращает (*this)
```

<a id="sym-442777"></a>

## Electra::IOutputHandlerBase::~IOutputHandlerBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 25 · prototype

```
Electra::IOutputHandlerBase::~IOutputHandlerBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442778"></a>

## Electra::IOutputHandlerBase::SetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 27 · function

```
void Electra::IOutputHandlerBase::SetMediaSamples(TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> InMediaSamples)
```

AST · строки 27–30

```
29 Записывает в CurrentMediaSamples значение MoveTemp(InMediaSamples)
```

<a id="sym-442779"></a>

## Electra::IOutputHandlerBase::PreparePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 32 · prototype

```
bool Electra::IOutputHandlerBase::PreparePool(const FParamDict & InParameters)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442780"></a>

## Electra::IOutputHandlerBase::ClosePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 33 · prototype

```
void Electra::IOutputHandlerBase::ClosePool()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442781"></a>

## Electra::IOutputHandlerBase::GetPoolProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 34 · prototype

```
const FParamDict & Electra::IOutputHandlerBase::GetPoolProperties()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442782"></a>

## Electra::IOutputHandlerBase::SetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 36 · prototype

```
void Electra::IOutputHandlerBase::SetClock(TSharedPtr<IMediaRenderClock,ESPMode::ThreadSafe> InClock)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442783"></a>

## Electra::IOutputHandlerBase::StartOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 38 · prototype

```
void Electra::IOutputHandlerBase::StartOutput()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442784"></a>

## Electra::IOutputHandlerBase::StopOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 39 · prototype

```
void Electra::IOutputHandlerBase::StopOutput()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442785"></a>

## Electra::IOutputHandlerBase::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 40 · prototype

```
void Electra::IOutputHandlerBase::Flush()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442786"></a>

## Electra::IOutputHandlerBase::GetEnqueuedSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 56 · prototype

```
FTimespan Electra::IOutputHandlerBase::GetEnqueuedSampleDuration()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442787"></a>

## Electra::IOutputHandlerBase::GetEnqueuedSampleInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 57 · prototype

```
void Electra::IOutputHandlerBase::GetEnqueuedSampleInfo(TArray<FEnqueuedSampleInfo> & OutOptionalSampleInfos)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442788"></a>

## Electra::FOutputHandlerVideo::FOutputHandlerVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 67 · prototype

```
Electra::FOutputHandlerVideo::FOutputHandlerVideo()
```

[Разбор связанной реализации](symbols-0443.md#sym-442886)

<a id="sym-442789"></a>

## Electra::FOutputHandlerVideo::~FOutputHandlerVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 68 · prototype

```
Electra::FOutputHandlerVideo::~FOutputHandlerVideo()
```

[Разбор связанной реализации](symbols-0443.md#sym-442887)

<a id="sym-442790"></a>

## Electra::FOutputHandlerVideo::SetOutputTexturePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 71 · prototype

```
void Electra::FOutputHandlerVideo::SetOutputTexturePool(TSharedPtr<FElectraTextureSamplePool,ESPMode::ThreadSafe> InOutputTexturePool)
```

[Разбор связанной реализации](symbols-0443.md#sym-442900)

Комментарий исходника

```
Sets the texture pool from where ObtainBuffer() will get an output sample.
```

<a id="sym-442791"></a>

## Electra::FOutputHandlerVideo::PreparePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 73 · prototype

```
bool Electra::FOutputHandlerVideo::PreparePool(const FParamDict & InParameters)
```

[Разбор связанной реализации](symbols-0443.md#sym-442888)

<a id="sym-442792"></a>

## Electra::FOutputHandlerVideo::ClosePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 74 · prototype

```
void Electra::FOutputHandlerVideo::ClosePool()
```

[Разбор связанной реализации](symbols-0443.md#sym-442889)

<a id="sym-442793"></a>

## Electra::FOutputHandlerVideo::GetPoolProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 75 · prototype

```
const FParamDict & Electra::FOutputHandlerVideo::GetPoolProperties()
```

[Разбор связанной реализации](symbols-0443.md#sym-442890)

<a id="sym-442794"></a>

## Electra::FOutputHandlerVideo::SetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 77 · prototype

```
void Electra::FOutputHandlerVideo::SetClock(TSharedPtr<IMediaRenderClock,ESPMode::ThreadSafe> InClock)
```

[Разбор связанной реализации](symbols-0443.md#sym-442891)

<a id="sym-442795"></a>

## Electra::FOutputHandlerVideo::StartOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 78 · prototype

```
void Electra::FOutputHandlerVideo::StartOutput()
```

[Разбор связанной реализации](symbols-0443.md#sym-442892)

<a id="sym-442796"></a>

## Electra::FOutputHandlerVideo::StopOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 79 · prototype

```
void Electra::FOutputHandlerVideo::StopOutput()
```

[Разбор связанной реализации](symbols-0443.md#sym-442893)

<a id="sym-442797"></a>

## Electra::FOutputHandlerVideo::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 80 · prototype

```
void Electra::FOutputHandlerVideo::Flush()
```

[Разбор связанной реализации](symbols-0443.md#sym-442894)

<a id="sym-442798"></a>

## Electra::FOutputHandlerVideo::GetEnqueuedSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 82 · prototype

```
FTimespan Electra::FOutputHandlerVideo::GetEnqueuedSampleDuration()
```

[Разбор связанной реализации](symbols-0443.md#sym-442898)

<a id="sym-442799"></a>

## Electra::FOutputHandlerVideo::GetEnqueuedSampleInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 83 · prototype

```
void Electra::FOutputHandlerVideo::GetEnqueuedSampleInfo(TArray<FEnqueuedSampleInfo> & OutOptionalSampleInfos)
```

[Разбор связанной реализации](symbols-0443.md#sym-442899)

<a id="sym-442800"></a>

## Electra::FOutputHandlerVideo::CanReceiveOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 85 · prototype

```
bool Electra::FOutputHandlerVideo::CanReceiveOutputSample()
```

[Разбор связанной реализации](symbols-0443.md#sym-442901)

<a id="sym-442801"></a>

## Electra::FOutputHandlerVideo::ObtainOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 86 · prototype

```
EBufferResult Electra::FOutputHandlerVideo::ObtainOutputSample(FElectraTextureSamplePtr & OutTextureSample)
```

[Разбор связанной реализации](symbols-0443.md#sym-442902)

<a id="sym-442802"></a>

## Electra::FOutputHandlerVideo::ReturnOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 94 · prototype

```
void Electra::FOutputHandlerVideo::ReturnOutputSample(FElectraTextureSamplePtr InTextureSampleToReturn,EReturnSampleType InSendToOutputQueueType)
```

[Разбор связанной реализации](symbols-0443.md#sym-442903)

<a id="sym-442803"></a>

## Electra::FOutputHandlerVideo::GetTotalAddedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 97 · prototype

```
uint64 Electra::FOutputHandlerVideo::GetTotalAddedSamples()
```

[Разбор связанной реализации](symbols-0443.md#sym-442895)

Комментарий исходника

```
Returns the total number of video samples added to the queue.
```

<a id="sym-442804"></a>

## Electra::FOutputHandlerVideo::GetTotalNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 99 · prototype

```
uint64 Electra::FOutputHandlerVideo::GetTotalNumDroppedSamples()
```

[Разбор связанной реализации](symbols-0443.md#sym-442896)

Комментарий исходника

```
Returns the total number of samples that were dropped from the queue.
```

<a id="sym-442805"></a>

## Electra::FOutputHandlerVideo::GetNewlyNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 101 · prototype

```
uint64 Electra::FOutputHandlerVideo::GetNewlyNumDroppedSamples(bool bInClear)
```

[Разбор связанной реализации](symbols-0443.md#sym-442897)

Комментарий исходника

```
Returns the number of dropped samples since the last time this methods was called.
```

<a id="sym-442806"></a>

## Electra::FOutputHandlerVideo::ReleaseSampleToPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 104 · prototype

```
void Electra::FOutputHandlerVideo::ReleaseSampleToPool(IElectraTextureSampleBase * InTextureSampleToReturn,uint64 InSampleID)
```

[Разбор связанной реализации](symbols-0443.md#sym-442905)

<a id="sym-442807"></a>

## Electra::FOutputHandlerVideo::SendAllPendingSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 105 · prototype

```
void Electra::FOutputHandlerVideo::SendAllPendingSamples()
```

[Разбор связанной реализации](symbols-0443.md#sym-442904)

<a id="sym-442808"></a>

## Electra::FOutputHandlerAudio::FOutputHandlerAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 135 · prototype

```
Electra::FOutputHandlerAudio::FOutputHandlerAudio()
```

[Разбор связанной реализации](symbols-0443.md#sym-442846)

<a id="sym-442809"></a>

## Electra::FOutputHandlerAudio::~FOutputHandlerAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 136 · prototype

```
Electra::FOutputHandlerAudio::~FOutputHandlerAudio()
```

[Разбор связанной реализации](symbols-0443.md#sym-442847)

<a id="sym-442810"></a>

## Electra::FOutputHandlerAudio::SetOutputAudioSamplePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 139 · prototype

```
void Electra::FOutputHandlerAudio::SetOutputAudioSamplePool(TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InOutputAudioSamplePool)
```

[Разбор связанной реализации](symbols-0443.md#sym-442857)

Комментарий исходника

```
Sets the sample pool from where ObtainBuffer() will get an output sample.
```

<a id="sym-442811"></a>

## Electra::FOutputHandlerAudio::PreparePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 141 · prototype

```
bool Electra::FOutputHandlerAudio::PreparePool(const FParamDict & InParameters)
```

[Разбор связанной реализации](symbols-0443.md#sym-442848)

<a id="sym-442812"></a>

## Electra::FOutputHandlerAudio::ClosePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 142 · prototype

```
void Electra::FOutputHandlerAudio::ClosePool()
```

[Разбор связанной реализации](symbols-0443.md#sym-442849)

<a id="sym-442813"></a>

## Electra::FOutputHandlerAudio::GetPoolProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 143 · prototype

```
const FParamDict & Electra::FOutputHandlerAudio::GetPoolProperties()
```

[Разбор связанной реализации](symbols-0443.md#sym-442850)

<a id="sym-442814"></a>

## Electra::FOutputHandlerAudio::SetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 145 · prototype

```
void Electra::FOutputHandlerAudio::SetClock(TSharedPtr<IMediaRenderClock,ESPMode::ThreadSafe> InClock)
```

[Разбор связанной реализации](symbols-0443.md#sym-442851)

<a id="sym-442815"></a>

## Electra::FOutputHandlerAudio::StartOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 146 · prototype

```
void Electra::FOutputHandlerAudio::StartOutput()
```

[Разбор связанной реализации](symbols-0443.md#sym-442852)

<a id="sym-442816"></a>

## Electra::FOutputHandlerAudio::StopOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 147 · prototype

```
void Electra::FOutputHandlerAudio::StopOutput()
```

[Разбор связанной реализации](symbols-0443.md#sym-442853)

<a id="sym-442817"></a>

## Electra::FOutputHandlerAudio::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 148 · prototype

```
void Electra::FOutputHandlerAudio::Flush()
```

[Разбор связанной реализации](symbols-0443.md#sym-442854)

<a id="sym-442818"></a>

## Electra::FOutputHandlerAudio::GetEnqueuedSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 150 · prototype

```
FTimespan Electra::FOutputHandlerAudio::GetEnqueuedSampleDuration()
```

[Разбор связанной реализации](symbols-0443.md#sym-442855)

<a id="sym-442819"></a>

## Electra::FOutputHandlerAudio::GetEnqueuedSampleInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 151 · prototype

```
void Electra::FOutputHandlerAudio::GetEnqueuedSampleInfo(TArray<FEnqueuedSampleInfo> & OutOptionalSampleInfos)
```

[Разбор связанной реализации](symbols-0443.md#sym-442856)

<a id="sym-442820"></a>

## Electra::FOutputHandlerAudio::CanReceiveOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 153 · prototype

```
bool Electra::FOutputHandlerAudio::CanReceiveOutputSample()
```

[Разбор связанной реализации](symbols-0443.md#sym-442858)

<a id="sym-442821"></a>

## Electra::FOutputHandlerAudio::ObtainOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 154 · prototype

```
EBufferResult Electra::FOutputHandlerAudio::ObtainOutputSample(FElectraAudioSamplePtr & OutTextureSample)
```

[Разбор связанной реализации](symbols-0443.md#sym-442859)

<a id="sym-442822"></a>

## Electra::FOutputHandlerAudio::ReturnOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 162 · prototype

```
void Electra::FOutputHandlerAudio::ReturnOutputSample(FElectraAudioSamplePtr InTextureSampleToReturn,EReturnSampleType InSendToOutputQueueType)
```

[Разбор связанной реализации](symbols-0443.md#sym-442860)

<a id="sym-442823"></a>

## Electra::FOutputHandlerAudio::SetPlaybackRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 164 · prototype

```
void Electra::FOutputHandlerAudio::SetPlaybackRate(double InCurrentPlaybackRate,double InIntendedPlaybackRate,bool bInCurrentlyPaused)
```

[Разбор связанной реализации](symbols-0443.md#sym-442863)

<a id="sym-442824"></a>

## Electra::FOutputHandlerAudio::GetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 165 · prototype

```
FTimeRange Electra::FOutputHandlerAudio::GetSupportedRenderRateScale()
```

[Разбор связанной реализации](symbols-0443.md#sym-442864)

<a id="sym-442825"></a>

## Electra::FOutputHandlerAudio::SetPlayRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 166 · prototype

```
void Electra::FOutputHandlerAudio::SetPlayRateScale(double InNewScale)
```

[Разбор связанной реализации](symbols-0443.md#sym-442865)

<a id="sym-442826"></a>

## Electra::FOutputHandlerAudio::GetPlayRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 167 · prototype

```
double Electra::FOutputHandlerAudio::GetPlayRateScale()
```

[Разбор связанной реализации](symbols-0443.md#sym-442866)

<a id="sym-442827"></a>

## Electra::FOutputHandlerAudio::ProcessSampleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 177 · prototype

```
void Electra::FOutputHandlerAudio::ProcessSampleBlock(TArray<FElectraAudioSamplePtr> & OutProcessedSampleBlocks,FElectraAudioSamplePtr InSampleBlock,double InRate)
```

[Разбор связанной реализации](symbols-0443.md#sym-442867)

<a id="sym-442828"></a>

## Electra::FOutputHandlerAudio::ReleaseSampleToPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 178 · prototype

```
void Electra::FOutputHandlerAudio::ReleaseSampleToPool(FElectraAudioSample * InTextureSampleToReturn,uint64 InSampleID)
```

[Разбор связанной реализации](symbols-0443.md#sym-442862)

<a id="sym-442829"></a>

## Electra::FOutputHandlerAudio::SendPendingSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandler.h, строка 179 · prototype

```
void Electra::FOutputHandlerAudio::SendPendingSamples()
```

[Разбор связанной реализации](symbols-0443.md#sym-442861)

<a id="sym-442830"></a>

## Electra::ITimestretcher::ITimestretcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 31 · prototype

```
Electra::ITimestretcher::ITimestretcher()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442831"></a>

## Electra::ITimestretcher::~ITimestretcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 32 · prototype

```
Electra::ITimestretcher::~ITimestretcher()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442832"></a>

## Electra::ITimestretcher::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 33 · function

```
void Electra::ITimestretcher::Initialize(FElectraAudioSamplePtr InReferenceSample)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-442833"></a>

## Electra::ITimestretcher::ProcessSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 34 · function

```
void Electra::ITimestretcher::ProcessSample(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,FElectraAudioSamplePtr InSample,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool,double InRate)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-442834"></a>

## Electra::ITimestretcher::Finalize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 35 · function

```
void Electra::ITimestretcher::Finalize(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-442835"></a>

## Electra::ITimestretcher::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 37 · prototype

```
TUniquePtr<ITimestretcher> Electra::ITimestretcher::Create()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0443.md#sym-442836) · [вариант 2](symbols-0443.md#sym-442878)

<a id="sym-442836"></a>

## Electra::ITimestretcher::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 39 · function

```
TUniquePtr<ITimestretcher> Electra::ITimestretcher::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_SOUNDTOUCHZ → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–40

```
40 Возвращает nullptr
```

<a id="sym-442837"></a>

## Electra::FOutputHandlerAudio::FAudioVars::FConfig::DiffersFromChannelCount

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 52 · function

```
bool Electra::FOutputHandlerAudio::FAudioVars::FConfig::DiffersFromChannelCount(FElectraAudioSamplePtr InSample)
```

AST · строки 52–53

```
53 Возвращает InSample->GetChannels() != NumChannels
```

<a id="sym-442838"></a>

## Electra::FOutputHandlerAudio::FAudioVars::FConfig::DiffersFromSampleRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 54 · function

```
bool Electra::FOutputHandlerAudio::FAudioVars::FConfig::DiffersFromSampleRate(FElectraAudioSamplePtr InSample)
```

AST · строки 54–55

```
55 Возвращает InSample->GetSampleRate() != SampleRate
```

<a id="sym-442839"></a>

## Electra::FOutputHandlerAudio::FAudioVars::FConfig::Update

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 56 · function

```
void Electra::FOutputHandlerAudio::FAudioVars::FConfig::Update(FElectraAudioSamplePtr InSample)
```

AST · строки 56–60

```
58 Записывает в SampleRate значение InSample->GetSampleRate()
59 Записывает в NumChannels значение InSample->GetChannels()
```

<a id="sym-442840"></a>

## Electra::FOutputHandlerAudio::FAudioVars::FConfig::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 61 · function

```
void Electra::FOutputHandlerAudio::FAudioVars::FConfig::Reset()
```

AST · строки 61–65

```
63 Записывает в SampleRate значение 0
64 Записывает в NumChannels значение 0
```

<a id="sym-442841"></a>

## Electra::FOutputHandlerAudio::FAudioVars::FAudioVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 80 · function

```
Electra::FOutputHandlerAudio::FAudioVars::FAudioVars()
```

AST · строки 80–85

```
82 Вызывает Reset()
83 Вызывает CurrentConfig.Reset()
84 Записывает в Timestretcher значение ITimestretcher::Create()
```

<a id="sym-442842"></a>

## Electra::FOutputHandlerAudio::FAudioVars::~FAudioVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 86 · function

```
Electra::FOutputHandlerAudio::FAudioVars::~FAudioVars()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-442843"></a>

## Electra::FOutputHandlerAudio::FAudioVars::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 89 · function

```
void Electra::FOutputHandlerAudio::FAudioVars::Reset()
```

AST · строки 89–93

```
91 Записывает в CurrentState значение EState::Disengaged
92 Вызывает FMemory::Memzero(LastSampleValuePerChannel)
```

<a id="sym-442844"></a>

## Electra::FOutputHandlerAudio::FAudioVars::UpdateLastSampleValues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 94 · function

```
void Electra::FOutputHandlerAudio::FAudioVars::UpdateLastSampleValues(const TArray<FElectraAudioSamplePtr> & InProcessedSampleBlocks)
```

AST · строки 94–108

```
96 Если (InProcessedSampleBlocks.Num())
98   Объявляет — FElectraAudioSamplePtr Sample = InProcessedSampleBlocks.Last();
99   Объявляет — const uint32 NumSamples = Sample->GetFrames();
100   Если (NumSamples)
102     Объявляет — const uint32 NumChannels = Sample->GetChannels();
103     Объявляет — const float* InSamples = (const float*)Sample->GetBuffer() + (NumSamples - 1) * NumChannels;
104     Вызывает check(NumChannels <= UE_ARRAY_COUNT(LastSampleValuePerChannel))
105     Вызывает FMemory::Memcpy(LastSampleValuePerChannel, InSamples, sizeof(float) * NumChannels)
```

<a id="sym-442845"></a>

## Electra::FOutputHandlerAudio::FAudioVars::InterpolateStartFromLastSampleValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 109 · function

```
void Electra::FOutputHandlerAudio::FAudioVars::InterpolateStartFromLastSampleValue(FElectraAudioSamplePtr InSample,uint32 NumInterpolationSamples)
```

AST · строки 109–132

```
111 Если (InSample)
114   Объявляет — const uint32 NumSamples = InSample->GetFrames();
115   Объявляет — uint32 NumInter = Utils::Min((uint32)(NumInterpolationSamples * (InSample->GetSampleRate() / 48000.0)), NumSamples);
116   Если (NumInter)
118     Объявляет — const uint32 NumChannels = InSample->GetChannels();
119     Объявляет — float* InSamples = (float *)InSample->GetWritableBuffer();
120     Объявляет — float *LastInterpSample = InSamples + (NumInter-1) * NumChannels;
121     Объявляет — const float Step = 1.0f / (NumInter-1);
122     Цикл — for(uint32 i=1; i<NumInter; ++i)
124       Цикл — for(uint32 j=0; j<NumChannels; ++j)
126         Записывает в InSamples[j] значение LastSampleValuePerChannel[j] + ((LastInterpSample[j] - LastSampleValuePerChannel[j]) * (i*Step))
128       Обновляет InSamples операцией += с NumChannels
```

<a id="sym-442846"></a>

## Electra::FOutputHandlerAudio::FOutputHandlerAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 141 · function

```
Electra::FOutputHandlerAudio::FOutputHandlerAudio()
```

AST · строки 141–144

```
143 Записывает в AudioVars значение MakePimpl<FAudioVars>()
```

<a id="sym-442847"></a>

## Electra::FOutputHandlerAudio::~FOutputHandlerAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 146 · function

```
Electra::FOutputHandlerAudio::~FOutputHandlerAudio()
```

Передаёт управление AudioVars.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает AudioVars.Reset()
```

<a id="sym-442848"></a>

## Electra::FOutputHandlerAudio::PreparePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 151 · function

```
bool Electra::FOutputHandlerAudio::PreparePool(const FParamDict & InParameters)
```

AST · строки 151–159

```
154 Записывает в NumOutputSamples значение (int32) InParameters.GetValue(OutputHandlerOptionKeys::NumBuffers).SafeGetInt64(0)
156 Вызывает PoolProperties.Set(OutputHandlerOptionKeys::NumBuffers, FVariantValue((int64)NumOutputSamples))
158 Возвращает true
```

<a id="sym-442849"></a>

## Electra::FOutputHandlerAudio::ClosePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 161 · function

```
void Electra::FOutputHandlerAudio::ClosePool()
```

AST · строки 161–166

```
163 Вызывает ensure(PendingOutputSamples.IsEmpty())
164 Записывает в NumOutputSamples значение 0
165 Вызывает PoolProperties.Clear()
```

<a id="sym-442850"></a>

## Electra::FOutputHandlerAudio::GetPoolProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 168 · function

```
const FParamDict & Electra::FOutputHandlerAudio::GetPoolProperties()
```

Границы Ctags · строки 168–171

```
170 Возвращает PoolProperties
```

<a id="sym-442851"></a>

## Electra::FOutputHandlerAudio::SetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 173 · function

```
void Electra::FOutputHandlerAudio::SetClock(TSharedPtr<IMediaRenderClock,ESPMode::ThreadSafe> InClock)
```

AST · строки 173–176

```
175 Записывает в Clock значение MoveTemp(InClock)
```

<a id="sym-442852"></a>

## Electra::FOutputHandlerAudio::StartOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 178 · function

```
void Electra::FOutputHandlerAudio::StartOutput()
```

AST · строки 178–182

```
180 Записывает в bSendOutput значение true
181 Вызывает SendPendingSamples()
```

<a id="sym-442853"></a>

## Electra::FOutputHandlerAudio::StopOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 184 · function

```
void Electra::FOutputHandlerAudio::StopOutput()
```

Выполняет присваивание bSendOutput из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в bSendOutput значение false
```

<a id="sym-442854"></a>

## Electra::FOutputHandlerAudio::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 189 · function

```
void Electra::FOutputHandlerAudio::Flush()
```

AST · строки 189–219

```
192 Вызывает PendingOutputSamplesLock.Lock()
193 Цикл с условием — while(PendingOutputSamples.Num())
195   Объявляет — FPendingSample ps = PendingOutputSamples[0];
196   Вызывает PendingOutputSamples.RemoveAt(0)
197   Вызывает ps.Sample->GetReleaseDelegate().Unbind()
198   Вызывает PendingOutputSamplesLock.Unlock()
199   Вызывает ps.Sample.Reset()
200   Вызывает PendingOutputSamplesLock.Lock()
202 Вызывает PendingOutputSamplesLock.Unlock()
205 Объявляет — auto MediaSamples = CurrentMediaSamples;
206 Если (MediaSamples.IsValid())
208   Объявляет — TRange<FTimespan> AllTime(FTimespan::MinValue(), FTimespan::MaxValue());
209   Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> FlushSample;
210   Цикл с условием — while(MediaSamples->FetchAudio(AllTime, FlushSample))
215 Вызывает EnqueuedSampleInfosLock.Lock()
216 Вызывает EnqueuedSampleInfos.Empty()
217 Записывает в EnqueuedSampleDuration значение FTimespan::Zero()
218 Вызывает EnqueuedSampleInfosLock.Unlock()
```

<a id="sym-442855"></a>

## Electra::FOutputHandlerAudio::GetEnqueuedSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 221 · function

```
FTimespan Electra::FOutputHandlerAudio::GetEnqueuedSampleDuration()
```

AST · строки 221–225

```
223 Объявляет — FScopeLock lock(&EnqueuedSampleInfosLock);
224 Возвращает EnqueuedSampleDuration
```

<a id="sym-442856"></a>

## Electra::FOutputHandlerAudio::GetEnqueuedSampleInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 227 · function

```
void Electra::FOutputHandlerAudio::GetEnqueuedSampleInfo(TArray<FEnqueuedSampleInfo> & OutOptionalSampleInfos)
```

AST · строки 227–231

```
229 Объявляет — FScopeLock lock(&EnqueuedSampleInfosLock);
230 Записывает в OutOptionalSampleInfos значение EnqueuedSampleInfos
```

<a id="sym-442857"></a>

## Electra::FOutputHandlerAudio::SetOutputAudioSamplePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 233 · function

```
void Electra::FOutputHandlerAudio::SetOutputAudioSamplePool(TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InOutputAudioSamplePool)
```

AST · строки 233–236

```
235 Записывает в OutputAudioSamplePool значение MoveTemp(InOutputAudioSamplePool)
```

<a id="sym-442858"></a>

## Electra::FOutputHandlerAudio::CanReceiveOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 238 · function

```
bool Electra::FOutputHandlerAudio::CanReceiveOutputSample()
```

AST · строки 238–255

```
240 Объявляет — auto MediaSamples = CurrentMediaSamples;
241 Если (!MediaSamples.IsValid())
243   Возвращает false
245 Объявляет — bool bCanRcv = true;
246 Вызывает PendingOutputSamplesLock.Lock()
247 Объявляет — int32 NumPendingOutputSamples = PendingOutputSamples.Num();
248 Вызывает PendingOutputSamplesLock.Unlock()
249 Если (1 + NumPendingOutputSamples > NumOutputSamples)
251   Возвращает false
253 Записывает в bCanRcv значение MediaSamples->CanReceiveAudioSamples(1 + NumPendingOutputSamples)
254 Возвращает bCanRcv
```

<a id="sym-442859"></a>

## Electra::FOutputHandlerAudio::ObtainOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 257 · function

```
IOutputHandlerBase::EBufferResult Electra::FOutputHandlerAudio::ObtainOutputSample(FElectraAudioSamplePtr & OutAudioSample)
```

AST · строки 257–265

```
259 Если (OutputAudioSamplePool)
261   Записывает в OutAudioSample значение OutputAudioSamplePool->AcquireShared()
262   Возвращает IOutputHandlerBase::EBufferResult::Ok
264 Возвращает IOutputHandlerBase::EBufferResult::NoBuffer
```

<a id="sym-442860"></a>

## Electra::FOutputHandlerAudio::ReturnOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 267 · function

```
void Electra::FOutputHandlerAudio::ReturnOutputSample(FElectraAudioSamplePtr InAudioSampleToReturn,EReturnSampleType InSendToOutputQueueType)
```

AST · строки 267–311

```
269 Объявляет — auto MediaSamples = CurrentMediaSamples;
270 Если (InAudioSampleToReturn && InSendToOutputQueueType != EReturnSampleType::DontSendToQueue && MediaSamples.IsValid())
272   Объявляет — TArray<FElectraAudioSamplePtr> ProcessedSampleBlocks;
273   Объявляет — double Rate = GetPlayRateScale();
275   Ветка препроцессора — #ifdef ENABLE_PLAYRATE_OVERRIDE_CVAR
276     Записывает в Rate значение Utils::Max(Utils::Min((double)CVarElectraPR.GetValueOnAnyThread(), MaxPlaybackSpeed), MinPlaybackSpeed)
279   Вызывает ProcessSampleBlock(ProcessedSampleBlocks, InAudioSampleToReturn, Rate)
280   Цикл с условием — while(!ProcessedSampleBlocks.IsEmpty())
282     Записывает в InAudioSampleToReturn значение ProcessedSampleBlocks[0]
283     Вызывает ProcessedSampleBlocks.RemoveAt(0)
285     Объявляет — uint64 SampleID = ++NextSampleID;
288     Объявляет — FEnqueuedSampleInfo si;
289     Записывает в si.Timestamp значение InAudioSampleToReturn->GetTime()
290     Записывает в si.Duration значение InAudioSampleToReturn->GetDuration()
291     Записывает в si.SampleID значение SampleID
292     Записывает в si.bIsDummy значение InSendToOutputQueueType == EReturnSampleType::DummySample
293     Вызывает EnqueuedSampleInfosLock.Lock()
294     Обновляет EnqueuedSampleDuration операцией += с si.Duration
295     Вызывает EnqueuedSampleInfos.Emplace(si)
296     Вызывает EnqueuedSampleInfosLock.Unlock()
299     Вызывает InAudioSampleToReturn->GetReleaseDelegate().BindThreadSafeSP(AsShared(), &FOutputHandlerAudio::ReleaseSampleToPool, SampleID)
301     Объявляет — FPendingSample ps;
302     Записывает в ps.SampleInfo значение si
303     Записывает в ps.Sample значение MoveTemp(InAudioSampleToReturn)
304     Вызывает PendingOutputSamplesLock.Lock()
305     Вызывает PendingOutputSamples.Emplace(MoveTemp(ps))
306     Вызывает PendingOutputSamplesLock.Unlock()
309   Вызывает SendPendingSamples()
```

<a id="sym-442861"></a>

## Electra::FOutputHandlerAudio::SendPendingSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 313 · function

```
void Electra::FOutputHandlerAudio::SendPendingSamples()
```

AST · строки 313–344

```
315 Объявляет — auto MediaSamples = CurrentMediaSamples;
316 Если (!MediaSamples.IsValid())
318   Завершает вызов без значения
320 Цикл с условием — while(bSendOutput)
322   Если (!MediaSamples->CanReceiveAudioSamples(1))
324     Завершает вызов без значения
326   Иначе
328     Вызывает PendingOutputSamplesLock.Lock()
329     Если (PendingOutputSamples.IsEmpty())
331       Вызывает PendingOutputSamplesLock.Unlock()
332       Завершает вызов без значения
334     Объявляет — FPendingSample ps = PendingOutputSamples[0];
335     Вызывает PendingOutputSamples.RemoveAt(0)
336     Вызывает PendingOutputSamplesLock.Unlock()
337     Если (!ps.SampleInfo.bIsDummy)
339       Вызывает MediaSamples->AddAudio(ps.Sample.ToSharedRef())
341     Вызывает ps.Sample.Reset()
```

<a id="sym-442862"></a>

## Electra::FOutputHandlerAudio::ReleaseSampleToPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 346 · function

```
void Electra::FOutputHandlerAudio::ReleaseSampleToPool(FElectraAudioSample * InAudioSampleToReturn,uint64 InSampleID)
```

AST · строки 346–374

```
348 Объявляет — FTimeValue RenderTime;
351 Объявляет — FEnqueuedSampleInfo si;
352 Вызывает EnqueuedSampleInfosLock.Lock()
353 Цикл — for(int32 i=0, iMax=EnqueuedSampleInfos.Num(); i<iMax; ++i)
355   Если (EnqueuedSampleInfos[i].SampleID == InSampleID)
357     Вызывает RenderTime.SetFromTimespan(EnqueuedSampleInfos[i].Timestamp.GetTime(), EnqueuedSampleInfos[i].Timestamp.GetIndexValue())
358     Обновляет EnqueuedSampleDuration операцией -= с EnqueuedSampleInfos[i].Duration
359     Вызывает EnqueuedSampleInfos.RemoveAt(i)
360     Выходит из ближайшего цикла или switch — break;
363 Вызывает EnqueuedSampleInfosLock.Unlock()
365 Если (Clock && RenderTime.IsValid())
367   Вызывает Clock->SetCurrentTime(IMediaRenderClock::ERendererType::Audio, RenderTime)
373 Вызывает SendPendingSamples()
```

<a id="sym-442863"></a>

## Electra::FOutputHandlerAudio::SetPlaybackRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 378 · function

```
void Electra::FOutputHandlerAudio::SetPlaybackRate(double InCurrentPlaybackRate,double InIntendedPlaybackRate,bool bInCurrentlyPaused)
```

AST · строки 378–382

```
380 Записывает в CurrentPlaybackRate значение bInCurrentlyPaused ? 0.0 : InCurrentPlaybackRate
381 Записывает в IntendedPlaybackRate значение bInCurrentlyPaused ? 0.0 : InIntendedPlaybackRate
```

<a id="sym-442864"></a>

## Electra::FOutputHandlerAudio::GetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 384 · function

```
FTimeRange Electra::FOutputHandlerAudio::GetSupportedRenderRateScale()
```

AST · строки 384–390

```
386 Объявляет — FTimeRange Range;
387 Вызывает Range.Start.SetFromSeconds(MinPlaybackSpeed)
388 Вызывает Range.End.SetFromSeconds(MaxPlaybackSpeed)
389 Возвращает Range
```

<a id="sym-442865"></a>

## Electra::FOutputHandlerAudio::SetPlayRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 392 · function

```
void Electra::FOutputHandlerAudio::SetPlayRateScale(double InNewScale)
```

AST · строки 392–398

```
395 Записывает в InNewScale значение Utils::Max(Utils::Min(InNewScale, MaxPlaybackSpeed), MinPlaybackSpeed)
397 Записывает в AudioVars->RateScale значение (double)((int32)(InNewScale * 200.0)) / 200.0
```

<a id="sym-442866"></a>

## Electra::FOutputHandlerAudio::GetPlayRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 400 · function

```
double Electra::FOutputHandlerAudio::GetPlayRateScale()
```

AST · строки 400–403

```
402 Возвращает AudioVars->RateScale
```

<a id="sym-442867"></a>

## Electra::FOutputHandlerAudio::ProcessSampleBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 405 · function

```
void Electra::FOutputHandlerAudio::ProcessSampleBlock(TArray<FElectraAudioSamplePtr> & OutProcessedSampleBlocks,FElectraAudioSamplePtr InSampleBlock,double InRate)
```

AST · строки 405–516

```
407 Если (!OutputAudioSamplePool)
409   Завершает вызов без значения
412 Объявляет — auto DisengageTimestretcher = [&]() -> void { AudioVars->Timestretcher->Finalize(OutProcessedSampleBlocks, OutputAudioSamplePool); AudioVars->CurrentState = FAudioVars::EState::Disengaged; AudioVars->UpdateLastSampleValues(OutProcessedSampleBlocks); AudioVars->InterpolateStartFromLastSampleValue(InSampleBlock, NumInterpolationSamplesAt48kHz); };
420 Если (InRate == 1.0)
423   Если (AudioVars->CurrentState == FAudioVars::EState::Engaged)
425     Вызывает DisengageTimestretcher()
428   Вызывает OutProcessedSampleBlocks.Emplace(MoveTemp(InSampleBlock))
430 Иначе
433   Ветка препроцессора — #if WITH_SOUNDTOUCHZ
434     Объявляет — bool bOnlyResample = InRate >= MinResampleSpeed && InRate <= MaxResampleSpeed;
435     Ветка препроцессора — #else
436       Объявляет — bool bOnlyResample = InRate >= MinPlaybackSpeed && InRate <= MaxPlaybackSpeed;
438   Если (bOnlyResample)
440     Если (AudioVars->CurrentState == FAudioVars::EState::Engaged)
442       Вызывает DisengageTimestretcher()
446     Объявляет — FElectraAudioSamplePtr Resampled = OutputAudioSamplePool->AcquireShared();
447     Если (!ensure(Resampled))
449       Завершает вызов без значения
451     Объявляет — const uint32 NumChannels = InSampleBlock->GetChannels();
452     Объявляет — uint32 NumFrames = InSampleBlock->GetFrames();
453     Объявляет — uint32 NumOutputFrames = (uint32) FMath::RoundToZero(NumFrames / InRate);
455     Если (Resampled->AllocateFor(EMediaAudioSampleFormat::Float, NumChannels, NumOutputFrames))
457       Вызывает Resampled->SetParameters(InSampleBlock->GetSampleRate(), InSampleBlock->GetTime(), InSampleBlock->GetDuration())
458       Объявляет — float Offset = 0.0f;
459       Объявляет — uint32 o = 0;
460       Объявляет — const float Step = (float)NumFrames / (float)NumOutputFrames;
461       Объявляет — const float* SourceSamples = (const float*)InSampleBlock->GetBuffer();
462       Объявляет — float* TargetSamples = (float*)Resampled->GetWritableBuffer();
463       Цикл с условием — while(o < NumOutputFrames)
465         Объявляет — uint32 I0 = (int32)Offset;
466         Если (I0+1 >= NumFrames)
468           Выходит из ближайшего цикла или switch — break;
470         Объявляет — float F0 = Offset - I0;
471         Цикл — for(uint32 nC=0; nC<NumChannels; ++nC)
473           Объявляет — float S0 = SourceSamples[I0 * NumChannels + nC];
474           Объявляет — float S1 = SourceSamples[(I0 + 1) * NumChannels + nC];
475           Объявляет — float S = S0 + (S1-S0) * F0;
476           Записывает в TargetSamples[o * NumChannels + nC] значение S
478         Операция — ++o
479         Обновляет Offset операцией += с Step
481       Вызывает Resampled->SetNumFrames(o)
482       Вызывает OutProcessedSampleBlocks.Emplace(MoveTemp(Resampled))
485   Иначе
485     Если (AudioVars->Timestretcher)
487       Если (AudioVars->CurrentState == FAudioVars::EState::Disengaged)
489         Вызывает AudioVars->Timestretcher->Initialize(InSampleBlock)
490         Вызывает AudioVars->CurrentConfig.Update(InSampleBlock)
491         Записывает в AudioVars->CurrentState значение FAudioVars::EState::Engaged
494       Иначе
494         Если (AudioVars->CurrentConfig.DiffersFromChannelCount(InSampleBlock) || AudioVars->CurrentConfig.DiffersFromSampleRate(InSampleBlock))
496           Вызывает AudioVars->Timestretcher->Finalize(OutProcessedSampleBlocks, OutputAudioSamplePool)
497           Записывает в AudioVars->CurrentState значение FAudioVars::EState::Disengaged
499           Если (!AudioVars->CurrentConfig.DiffersFromChannelCount(InSampleBlock))
501             Вызывает AudioVars->UpdateLastSampleValues(OutProcessedSampleBlocks)
502             Вызывает AudioVars->InterpolateStartFromLastSampleValue(InSampleBlock, NumInterpolationSamplesAt48kHz)
504           Вызывает AudioVars->Timestretcher->Initialize(InSampleBlock)
505           Вызывает AudioVars->CurrentConfig.Update(InSampleBlock)
507       Вызывает AudioVars->Timestretcher->ProcessSample(OutProcessedSampleBlocks, InSampleBlock, OutputAudioSamplePool, InRate)
509     Иначе
512       Вызывает OutProcessedSampleBlocks.Emplace(MoveTemp(InSampleBlock))
515 Вызывает AudioVars->UpdateLastSampleValues(OutProcessedSampleBlocks)
```

<a id="sym-442868"></a>

## Electra::FOutputHandlerAudio::ProcessSampleBlock::__anoncf4825900102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 413 · function

```
void Electra::FOutputHandlerAudio::ProcessSampleBlock::__anoncf4825900102()
```

Лямбда AST · строки 413–418

```
412 Захват лямбды — [&]
414 Вызывает AudioVars->Timestretcher->Finalize(OutProcessedSampleBlocks, OutputAudioSamplePool)
415 Записывает в AudioVars->CurrentState значение FAudioVars::EState::Disengaged
416 Вызывает AudioVars->UpdateLastSampleValues(OutProcessedSampleBlocks)
417 Вызывает AudioVars->InterpolateStartFromLastSampleValue(InSampleBlock, NumInterpolationSamplesAt48kHz)
```

<a id="sym-442869"></a>

## Electra::FTimestretcher::FTimestretcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 523 · prototype

```
Electra::FTimestretcher::FTimestretcher()
```

Явное объявление · строки 523–523

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442870"></a>

## Electra::FTimestretcher::~FTimestretcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 524 · prototype

```
Electra::FTimestretcher::~FTimestretcher()
```

[Разбор связанной реализации](symbols-0443.md#sym-442879)

<a id="sym-442871"></a>

## Electra::FTimestretcher::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 525 · prototype

```
void Electra::FTimestretcher::Initialize(FElectraAudioSamplePtr InReferenceSample)
```

[Разбор связанной реализации](symbols-0443.md#sym-442880)

<a id="sym-442872"></a>

## Electra::FTimestretcher::ProcessSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 526 · prototype

```
void Electra::FTimestretcher::ProcessSample(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,FElectraAudioSamplePtr InSample,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool,double InRate)
```

[Разбор связанной реализации](symbols-0443.md#sym-442882)

<a id="sym-442873"></a>

## Electra::FTimestretcher::Finalize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 527 · prototype

```
void Electra::FTimestretcher::Finalize(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool)
```

[Разбор связанной реализации](symbols-0443.md#sym-442885)

<a id="sym-442874"></a>

## Electra::FTimestretcher::GetNextBlockMarker

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 530 · function

```
uint32 Electra::FTimestretcher::GetNextBlockMarker()
```

AST · строки 530–538

```
532 Если (NextBlockNumber >= 1000)
534   Записывает в NextBlockNumber значение 0
536 Обновляет NextBlockNumber операцией += с 10
537 Возвращает NextBlockNumber
```

<a id="sym-442875"></a>

## Electra::FTimestretcher::PrepareInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 539 · prototype

```
void Electra::FTimestretcher::PrepareInput(FElectraAudioSamplePtr InSample,uint32 InBlockMarker)
```

[Разбор связанной реализации](symbols-0443.md#sym-442881)

<a id="sym-442876"></a>

## Electra::FTimestretcher::PullOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 540 · prototype

```
void Electra::FTimestretcher::PullOutput(FElectraAudioSamplePtr OutSample,uint32 InNumSamples)
```

[Разбор связанной реализации](symbols-0443.md#sym-442883)

<a id="sym-442877"></a>

## Electra::FTimestretcher::ProcessOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 541 · prototype

```
void Electra::FTimestretcher::ProcessOutput(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool,bool bFinalBlock)
```

[Разбор связанной реализации](symbols-0443.md#sym-442884)

<a id="sym-442878"></a>

## Electra::ITimestretcher::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 571 · function

```
TUniquePtr<ITimestretcher> Electra::ITimestretcher::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_SOUNDTOUCHZ
```

AST · строки 571–574

```
573 Возвращает MakeUnique<FTimestretcher>()
```

<a id="sym-442879"></a>

## Electra::FTimestretcher::~FTimestretcher

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 576 · function

```
Electra::FTimestretcher::~FTimestretcher()
```

AST · строки 576–580

```
578 Вызывает FMemory::Free(InputBuffer)
579 Вызывает FMemory::Free(OutputBuffer)
```

<a id="sym-442880"></a>

## Electra::FTimestretcher::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 582 · function

```
void Electra::FTimestretcher::Initialize(FElectraAudioSamplePtr InReferenceSample)
```

AST · строки 582–599

```
584 Если (ensure(InReferenceSample))
586   Вызывает SampleBlockInfos.Empty()
587   Записывает в SampleRate значение InReferenceSample->GetSampleRate()
588   Записывает в ChannelCount значение InReferenceSample->GetChannels()
589   Записывает в CurrentRate значение 1.0
590   Записывает в NextBlockNumber значение 0
591   Записывает в NumSamplesInOutput значение 0
592   Вызывает ST.Clear()
593   Вызывает ST.SetSampleRate(SampleRate)
594   Вызывает ST.SetChannels(ChannelCount + 1)
595   Вызывает ST.SetTempo(CurrentRate)
596   Вызывает ST.SetSetting(FSoundTouch::ESetting::UseQuickseek, 1)
597   Вызывает ST.SetSetting(FSoundTouch::ESetting::UseAAFilter, 0)
```

<a id="sym-442881"></a>

## Electra::FTimestretcher::PrepareInput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 601 · function

```
void Electra::FTimestretcher::PrepareInput(FElectraAudioSamplePtr InSample,uint32 InBlockMarker)
```

AST · строки 601–622

```
603 Объявляет — uint32 NumFrames = InSample->GetFrames();
604 Объявляет — uint32 BufferSize = NumFrames * (ChannelCount + 1) * sizeof(float);
605 Если (BufferSize > InputBufferSize)
607   Записывает в InputBuffer значение (float*)FMemory::Realloc(InputBuffer, BufferSize)
608   Записывает в InputBufferSize значение BufferSize
611 Объявляет — float* Flt = InputBuffer;
612 Объявляет — const float* Samples = (const float*)InSample->GetBuffer();
613 Объявляет — const float FltMarker = InBlockMarker;
614 Цикл — for(uint32 i=0; i<NumFrames; ++i)
616   Цикл — for(uint32 j=0; j<ChannelCount; ++j)
618     Записывает в *Flt++ значение *Samples++
620   Записывает в *Flt++ значение FltMarker
```

<a id="sym-442882"></a>

## Electra::FTimestretcher::ProcessSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 624 · function

```
void Electra::FTimestretcher::ProcessSample(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,FElectraAudioSamplePtr InSample,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool,double InRate)
```

AST · строки 624–650

```
626 Если (InSample)
628   Вызывает check(InSample->GetChannels() == ChannelCount && InSample->GetSampleRate() == SampleRate)
630   Объявляет — uint32 BlockMarker = GetNextBlockMarker();
632   Объявляет — FSampleBlockInfo si;
633   Записывает в si.Timestamp значение InSample->GetTime()
634   Записывает в si.Duration значение InSample->GetDuration()
635   Записывает в si.NumFrames значение InSample->GetFrames()
636   Записывает в si.SampleRate значение InSample->GetSampleRate()
637   Записывает в si.NumChannels значение InSample->GetChannels()
638   Записывает в si.SequenceMarker значение BlockMarker
640   Вызывает PrepareInput(InSample, BlockMarker)
641   Если (InRate != CurrentRate)
643     Вызывает ST.SetTempo(InRate)
644     Записывает в CurrentRate значение InRate
646   Вызывает ST.PutSamples(InputBuffer, InSample->GetFrames())
647   Вызывает SampleBlockInfos.Emplace(MoveTemp(si))
648   Вызывает ProcessOutput(OutProcessedSamples, InAudioSamplePool, false)
```

<a id="sym-442883"></a>

## Electra::FTimestretcher::PullOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 652 · function

```
void Electra::FTimestretcher::PullOutput(FElectraAudioSamplePtr OutSample,uint32 InNumSamples)
```

AST · строки 652–671

```
654 Объявляет — float* FltTarget = (float*)OutSample->GetWritableBuffer();
655 Объявляет — const float *FltSource = OutputBuffer;
656 Цикл — for(uint32 i=0; i<InNumSamples; ++i)
658   Цикл — for(uint32 j=0; j<ChannelCount; ++j)
660     Записывает в *FltTarget++ значение *FltSource++
662   Операция — ++FltSource
664 Вызывает check(InNumSamples <= NumSamplesInOutput)
665 Объявляет — uint32 NumRemaining = NumSamplesInOutput - InNumSamples;
666 Если (NumRemaining)
668   Вызывает FMemory::Memmove(OutputBuffer, FltSource, sizeof(float) * NumRemaining * (ChannelCount + 1))
670 Записывает в NumSamplesInOutput значение NumRemaining
```

<a id="sym-442884"></a>

## Electra::FTimestretcher::ProcessOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 673 · function

```
void Electra::FTimestretcher::ProcessOutput(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool,bool bFinalBlock)
```

AST · строки 673–774

```
675 Объявляет — uint32 NumAvail = ST.NumSamples();
676 Если (NumAvail == 0)
678   Завершает вызов без значения
680 Объявляет — uint32 nf = NumSamplesInOutput + NumAvail;
681 Если (nf >= MaxSamplesInOutputBuffer)
683   Записывает в OutputBuffer значение (float*)FMemory::Realloc(OutputBuffer, sizeof(float) * (ChannelCount + 1) * nf)
684   Записывает в MaxSamplesInOutputBuffer значение nf
687 Объявляет — uint32 NumGot = ST.ReceiveSamples(OutputBuffer + (NumSamplesInOutput * (ChannelCount + 1)), NumAvail);
688 Обновляет NumSamplesInOutput операцией += с NumGot
691 Цикл с условием — while(NumSamplesInOutput && SampleBlockInfos.Num() > 1)
693   Объявляет — const float* MarkerBufEnd = OutputBuffer + (ChannelCount + 1) * NumSamplesInOutput - 1;
694   Объявляет — const float* MarkerBufStart = OutputBuffer + ChannelCount;
695   Объявляет — float NextMarkerValue = SampleBlockInfos[1].SequenceMarker;
696   Объявляет — float NextMarkerValueMin = NextMarkerValue - 5.0f;
697   Объявляет — float NextMarkerValueMax = NextMarkerValue + 5.0f;
698   Объявляет — bool bFoundNextMarker = false;
699   Объявляет — bool bGotSample = false;
700   Цикл с условием — while(MarkerBufEnd > MarkerBufStart)
702     Если (*MarkerBufEnd >= NextMarkerValueMin && *MarkerBufEnd <= NextMarkerValueMax)
704       Если (bFoundNextMarker)
706         Объявляет — uint32 NumCurrentFrames = 1 + (MarkerBufEnd - MarkerBufStart) / (ChannelCount + 1);
708         Объявляет — FElectraAudioSamplePtr NewSample = InAudioSamplePool->AcquireShared();
709         Если (!ensure(NewSample))
711           Завершает вызов без значения
713         Если (NewSample->AllocateFor(EMediaAudioSampleFormat::Float, ChannelCount, NumCurrentFrames))
715           Объявляет — FSampleBlockInfo si = SampleBlockInfos[0];
716           Вызывает SampleBlockInfos.RemoveAt(0)
717           Вызывает NewSample->SetParameters(si.SampleRate, si.Timestamp, si.Duration)
719           Вызывает PullOutput(NewSample, NumCurrentFrames)
720           Вызывает OutProcessedSamples.Emplace(MoveTemp(NewSample))
721           Записывает в bGotSample значение true
722           Выходит из ближайшего цикла или switch — break;
725       Иначе
728         Записывает в bFoundNextMarker значение true
729         Записывает в NextMarkerValue значение SampleBlockInfos[0].SequenceMarker
730         Записывает в NextMarkerValueMin значение NextMarkerValue - 5.0f
731         Записывает в NextMarkerValueMax значение NextMarkerValue + 5.0f
734     Обновляет MarkerBufEnd операцией -= с ChannelCount + 1
736   Если (!bGotSample)
738     Выходит из ближайшего цикла или switch — break;
741 Если (bFinalBlock && SampleBlockInfos.Num())
743   Объявляет — const float* MarkerBufEnd = OutputBuffer + (ChannelCount + 1) * NumSamplesInOutput;
744   Объявляет — const float* MarkerBufStart = OutputBuffer + ChannelCount;
745   Объявляет — const float* CurrentMarkerPos = MarkerBufEnd - 1;
746   Объявляет — float NextMarkerValue = SampleBlockInfos[0].SequenceMarker;
747   Объявляет — float NextMarkerValueMin = NextMarkerValue - 5.0f;
748   Объявляет — float NextMarkerValueMax = NextMarkerValue + 5.0f;
749   Цикл с условием — while(CurrentMarkerPos > MarkerBufStart)
751     Если (*CurrentMarkerPos >= NextMarkerValueMin && *CurrentMarkerPos <= NextMarkerValueMax)
753       Объявляет — uint32 NumCurrentFrames = (CurrentMarkerPos - MarkerBufStart) / (ChannelCount + 1);
755       Объявляет — FElectraAudioSamplePtr NewSample = InAudioSamplePool->AcquireShared();
756       Если (!ensure(NewSample))
758         Завершает вызов без значения
760       Если (NewSample->AllocateFor(EMediaAudioSampleFormat::Float, ChannelCount, NumCurrentFrames))
762         Объявляет — FSampleBlockInfo si = SampleBlockInfos[0];
763         Вызывает SampleBlockInfos.RemoveAt(0)
764         Вызывает NewSample->SetParameters(si.SampleRate, si.Timestamp, si.Duration)
766         Вызывает PullOutput(NewSample, NumCurrentFrames)
767         Вызывает OutProcessedSamples.Emplace(MoveTemp(NewSample))
768         Выходит из ближайшего цикла или switch — break;
771     Обновляет CurrentMarkerPos операцией -= с ChannelCount + 1
```

<a id="sym-442885"></a>

## Electra::FTimestretcher::Finalize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerAudio.cpp, строка 776 · function

```
void Electra::FTimestretcher::Finalize(TArray<FElectraAudioSamplePtr> & OutProcessedSamples,TSharedPtr<FElectraAudioSamplePool,ESPMode::ThreadSafe> InAudioSamplePool)
```

AST · строки 776–784

```
782 Вызывает ST.Flush()
783 Вызывает ProcessOutput(OutProcessedSamples, InAudioSamplePool,true)
```

<a id="sym-442886"></a>

## Electra::FOutputHandlerVideo::FOutputHandlerVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 8 · function

```
Electra::FOutputHandlerVideo::FOutputHandlerVideo()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-442887"></a>

## Electra::FOutputHandlerVideo::~FOutputHandlerVideo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 12 · function

```
Electra::FOutputHandlerVideo::~FOutputHandlerVideo()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-442888"></a>

## Electra::FOutputHandlerVideo::PreparePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 16 · function

```
bool Electra::FOutputHandlerVideo::PreparePool(const FParamDict & InParameters)
```

AST · строки 16–24

```
19 Записывает в NumOutputSamples значение (int32) InParameters.GetValue(OutputHandlerOptionKeys::NumBuffers).SafeGetInt64(0)
21 Вызывает PoolProperties.Set(OutputHandlerOptionKeys::NumBuffers, FVariantValue((int64)NumOutputSamples))
23 Возвращает true
```

<a id="sym-442889"></a>

## Electra::FOutputHandlerVideo::ClosePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 26 · function

```
void Electra::FOutputHandlerVideo::ClosePool()
```

AST · строки 26–31

```
28 Вызывает ensure(PendingOutputSamples.IsEmpty())
29 Записывает в NumOutputSamples значение 0
30 Вызывает PoolProperties.Clear()
```

<a id="sym-442890"></a>

## Electra::FOutputHandlerVideo::GetPoolProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 33 · function

```
const FParamDict & Electra::FOutputHandlerVideo::GetPoolProperties()
```

Границы Ctags · строки 33–36

```
35 Возвращает PoolProperties
```

<a id="sym-442891"></a>

## Electra::FOutputHandlerVideo::SetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 38 · function

```
void Electra::FOutputHandlerVideo::SetClock(TSharedPtr<IMediaRenderClock,ESPMode::ThreadSafe> InClock)
```

AST · строки 38–41

```
40 Записывает в Clock значение MoveTemp(InClock)
```

<a id="sym-442892"></a>

## Electra::FOutputHandlerVideo::StartOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 43 · function

```
void Electra::FOutputHandlerVideo::StartOutput()
```

AST · строки 43–47

```
45 Вызывает SendAllPendingSamples()
46 Записывает в bSendOutput значение true
```

<a id="sym-442893"></a>

## Electra::FOutputHandlerVideo::StopOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 49 · function

```
void Electra::FOutputHandlerVideo::StopOutput()
```

Выполняет присваивание bSendOutput из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bSendOutput значение false
```

<a id="sym-442894"></a>

## Electra::FOutputHandlerVideo::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 54 · function

```
void Electra::FOutputHandlerVideo::Flush()
```

AST · строки 54–87

```
57 Вызывает PendingOutputSamplesLock.Lock()
58 Цикл с условием — while(PendingOutputSamples.Num())
60   Объявляет — FPendingSample ps = PendingOutputSamples[0];
61   Вызывает PendingOutputSamples.RemoveAt(0)
62   Вызывает ps.Sample->GetReleaseDelegate().Unbind()
63   Вызывает PendingOutputSamplesLock.Unlock()
64   Вызывает ps.Sample.Reset()
65   Вызывает PendingOutputSamplesLock.Lock()
67 Вызывает PendingOutputSamplesLock.Unlock()
70 Объявляет — auto MediaSamples = CurrentMediaSamples;
71 Если (MediaSamples.IsValid())
73   Объявляет — TRange<FTimespan> AllTime(FTimespan::MinValue(), FTimespan::MaxValue());
74   Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> FlushSample;
75   Цикл с условием — while(MediaSamples->FetchVideo(AllTime, FlushSample))
80 Вызывает EnqueuedSampleInfosLock.Lock()
81 Вызывает EnqueuedSampleInfos.Empty()
82 Записывает в EnqueuedSampleDuration значение FTimespan::Zero()
83 Вызывает EnqueuedSampleInfosLock.Unlock()
86 Записывает в bDidSendFirst значение false
```

<a id="sym-442895"></a>

## Electra::FOutputHandlerVideo::GetTotalAddedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 90 · function

```
uint64 Electra::FOutputHandlerVideo::GetTotalAddedSamples()
```

AST · строки 90–93

```
92 Возвращает NumTotalSamplesAdded
```

<a id="sym-442896"></a>

## Electra::FOutputHandlerVideo::GetTotalNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 95 · function

```
uint64 Electra::FOutputHandlerVideo::GetTotalNumDroppedSamples()
```

AST · строки 95–103

```
97 Объявляет — auto MediaSamples = CurrentMediaSamples;
98 Если (MediaSamples.IsValid())
100   Записывает в NumTotalSamplesDropped значение MediaSamples->GetNumDroppedVideoSamples(false)
102 Возвращает NumTotalSamplesDropped
```

<a id="sym-442897"></a>

## Electra::FOutputHandlerVideo::GetNewlyNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 105 · function

```
uint64 Electra::FOutputHandlerVideo::GetNewlyNumDroppedSamples(bool bInClear)
```

AST · строки 105–114

```
107 Объявляет — uint64 nd = GetTotalNumDroppedSamples();
108 Объявляет — uint64 Diff = (uint64)(nd - TotalSamplesDroppedAtLastCall);
109 Если (bInClear)
111   Записывает в TotalSamplesDroppedAtLastCall значение nd
113 Возвращает Diff
```

<a id="sym-442898"></a>

## Electra::FOutputHandlerVideo::GetEnqueuedSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 116 · function

```
FTimespan Electra::FOutputHandlerVideo::GetEnqueuedSampleDuration()
```

AST · строки 116–120

```
118 Объявляет — FScopeLock lock(&EnqueuedSampleInfosLock);
119 Возвращает EnqueuedSampleDuration
```

<a id="sym-442899"></a>

## Electra::FOutputHandlerVideo::GetEnqueuedSampleInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 122 · function

```
void Electra::FOutputHandlerVideo::GetEnqueuedSampleInfo(TArray<FEnqueuedSampleInfo> & OutOptionalSampleInfos)
```

AST · строки 122–126

```
124 Объявляет — FScopeLock lock(&EnqueuedSampleInfosLock);
125 Записывает в OutOptionalSampleInfos значение EnqueuedSampleInfos
```

<a id="sym-442900"></a>

## Electra::FOutputHandlerVideo::SetOutputTexturePool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 128 · function

```
void Electra::FOutputHandlerVideo::SetOutputTexturePool(TSharedPtr<FElectraTextureSamplePool,ESPMode::ThreadSafe> InOutputTexturePool)
```

AST · строки 128–131

```
130 Записывает в OutputTexturePool значение MoveTemp(InOutputTexturePool)
```

<a id="sym-442901"></a>

## Electra::FOutputHandlerVideo::CanReceiveOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 133 · function

```
bool Electra::FOutputHandlerVideo::CanReceiveOutputSample()
```

AST · строки 133–150

```
135 Объявляет — auto MediaSamples = CurrentMediaSamples;
136 Если (!MediaSamples.IsValid())
138   Возвращает false
140 Объявляет — bool bCanRcv = true;
141 Вызывает PendingOutputSamplesLock.Lock()
142 Объявляет — int32 NumPendingOutputSamples = PendingOutputSamples.Num();
143 Вызывает PendingOutputSamplesLock.Unlock()
144 Если (1 + NumPendingOutputSamples > NumOutputSamples)
146   Возвращает false
148 Записывает в bCanRcv значение MediaSamples->CanReceiveVideoSamples(1 + NumPendingOutputSamples)
149 Возвращает bCanRcv
```

<a id="sym-442902"></a>

## Electra::FOutputHandlerVideo::ObtainOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 152 · function

```
IOutputHandlerBase::EBufferResult Electra::FOutputHandlerVideo::ObtainOutputSample(FElectraTextureSamplePtr & OutTextureSample)
```

AST · строки 152–160

```
154 Если (OutputTexturePool)
156   Записывает в OutTextureSample значение OutputTexturePool->AcquireShared()
157   Возвращает IOutputHandlerBase::EBufferResult::Ok
159 Возвращает IOutputHandlerBase::EBufferResult::NoBuffer
```

<a id="sym-442903"></a>

## Electra::FOutputHandlerVideo::ReturnOutputSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 162 · function

```
void Electra::FOutputHandlerVideo::ReturnOutputSample(FElectraTextureSamplePtr InTextureSampleToReturn,EReturnSampleType InSendToOutputQueueType)
```

AST · строки 162–206

```
164 Объявляет — auto MediaSamples = CurrentMediaSamples;
165 Если (InTextureSampleToReturn && InSendToOutputQueueType != EReturnSampleType::DontSendToQueue && MediaSamples.IsValid())
167   Объявляет — uint64 SampleID = ++NextSampleID;
170   Объявляет — FEnqueuedSampleInfo si;
171   Записывает в si.Timestamp значение InTextureSampleToReturn->GetTime()
172   Записывает в si.Duration значение InTextureSampleToReturn->GetDuration()
173   Записывает в si.SampleID значение SampleID
174   Записывает в si.bIsDummy значение InSendToOutputQueueType == EReturnSampleType::DummySample
175   Вызывает EnqueuedSampleInfosLock.Lock()
176   Обновляет EnqueuedSampleDuration операцией += с si.Duration
177   Вызывает EnqueuedSampleInfos.Emplace(si)
178   Вызывает EnqueuedSampleInfosLock.Unlock()
181   Вызывает InTextureSampleToReturn->GetReleaseDelegate().BindThreadSafeSP(AsShared(), &FOutputHandlerVideo::ReleaseSampleToPool, SampleID)
184   Объявляет — bool bHoldBack = !bSendOutput && bDidSendFirst;
185   Если (!bHoldBack)
187     Записывает в bDidSendFirst значение true
190     Если (!si.bIsDummy)
192       Вызывает MediaSamples->AddVideo(InTextureSampleToReturn.ToSharedRef())
193       Операция — ++NumTotalSamplesAdded
196   Иначе
198     Объявляет — FPendingSample ps;
199     Записывает в ps.SampleInfo значение si
200     Записывает в ps.Sample значение MoveTemp(InTextureSampleToReturn)
201     Вызывает PendingOutputSamplesLock.Lock()
202     Вызывает PendingOutputSamples.Emplace(MoveTemp(ps))
203     Вызывает PendingOutputSamplesLock.Unlock()
```

<a id="sym-442904"></a>

## Electra::FOutputHandlerVideo::SendAllPendingSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 208 · function

```
void Electra::FOutputHandlerVideo::SendAllPendingSamples()
```

AST · строки 208–226

```
210 Объявляет — auto MediaSamples = CurrentMediaSamples;
211 Вызывает PendingOutputSamplesLock.Lock()
212 Цикл с условием — while(PendingOutputSamples.Num())
214   Объявляет — FPendingSample ps = PendingOutputSamples[0];
215   Вызывает PendingOutputSamples.RemoveAt(0)
216   Вызывает PendingOutputSamplesLock.Unlock()
217   Если (MediaSamples.IsValid() && !ps.SampleInfo.bIsDummy)
219     Вызывает MediaSamples->AddVideo(ps.Sample.ToSharedRef())
220     Операция — ++NumTotalSamplesAdded
222   Вызывает ps.Sample.Reset()
223   Вызывает PendingOutputSamplesLock.Lock()
225 Вызывает PendingOutputSamplesLock.Unlock()
```

<a id="sym-442905"></a>

## Electra::FOutputHandlerVideo::ReleaseSampleToPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/OutputHandlerVideo.cpp, строка 228 · function

```
void Electra::FOutputHandlerVideo::ReleaseSampleToPool(IElectraTextureSampleBase * InTextureSampleToReturn,uint64 InSampleID)
```

AST · строки 228–251

```
230 Объявляет — FTimeValue RenderTime;
233 Объявляет — FEnqueuedSampleInfo si;
234 Вызывает EnqueuedSampleInfosLock.Lock()
235 Цикл — for(int32 i=0, iMax=EnqueuedSampleInfos.Num(); i<iMax; ++i)
237   Если (EnqueuedSampleInfos[i].SampleID == InSampleID)
239     Вызывает RenderTime.SetFromTimespan(EnqueuedSampleInfos[i].Timestamp.GetTime(), EnqueuedSampleInfos[i].Timestamp.GetIndexValue())
240     Обновляет EnqueuedSampleDuration операцией -= с EnqueuedSampleInfos[i].Duration
241     Вызывает EnqueuedSampleInfos.RemoveAt(i)
242     Выходит из ближайшего цикла или switch — break;
245 Вызывает EnqueuedSampleInfosLock.Unlock()
247 Если (Clock && RenderTime.IsValid())
249   Вызывает Clock->SetCurrentTime(IMediaRenderClock::ERendererType::Video, RenderTime)
```

<a id="sym-442906"></a>

## Electra::Platform::GetPlatformID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Android/PlayerRuntime_Android.cpp, строка 11 · function

```
FString Electra::Platform::GetPlatformID()
```

AST · строки 11–14

```
13 Возвращает FString(TEXT("And"))
```

<a id="sym-442907"></a>

## Electra::MEDIAutcTime::CurrentMSec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Android/PlayerRuntime_Android.cpp, строка 19 · function

```
int64 Electra::MEDIAutcTime::CurrentMSec()
```

AST · строки 19–23

```
21 Объявляет — FTimespan localTime(FDateTime::UtcNow().GetTicks());
22 Возвращает (int64)localTime.GetTotalMilliseconds()
```

<a id="sym-442908"></a>

## Electra::Platform::GetPlatformID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Apple/PlayerRuntime_Apple.cpp, строка 11 · function

```
FString Electra::Platform::GetPlatformID()
```

AST · строки 11–18

```
13 Ветка препроцессора — #if PLATFORM_MAC
14   Возвращает FString(TEXT("Mac"))
15   Ветка препроцессора — #else
16     Возвращает FString(TEXT("iOS"))
```

<a id="sym-442909"></a>

## Electra::MEDIAutcTime::CurrentMSec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Apple/PlayerRuntime_Apple.cpp, строка 22 · function

```
int64 Electra::MEDIAutcTime::CurrentMSec()
```

AST · строки 22–26

```
24 Объявляет — FTimespan localTime(FDateTime::UtcNow().GetTicks());
25 Возвращает (int64)localTime.GetTotalMilliseconds()
```

<a id="sym-442910"></a>

## Electra::Platform::GetPlatformID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Linux/PlayerRuntime_Linux.cpp, строка 10 · function

```
FString Electra::Platform::GetPlatformID()
```

AST · строки 10–13

```
12 Возвращает FString(TEXT("Linux"))
```

<a id="sym-442911"></a>

## Electra::MEDIAutcTime::CurrentMSec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Linux/PlayerRuntime_Linux.cpp, строка 16 · function

```
int64 Electra::MEDIAutcTime::CurrentMSec()
```

AST · строки 16–20

```
18 Объявляет — FTimespan localTime(FDateTime::UtcNow().GetTicks());
19 Возвращает (int64)localTime.GetTotalMilliseconds()
```

<a id="sym-442912"></a>

## Electra::Platform::GetPlatformID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Windows/PlayerRuntime_PC.cpp, строка 11 · function

```
FString Electra::Platform::GetPlatformID()
```

AST · строки 11–14

```
13 Возвращает FString(TEXT("Win"))
```

<a id="sym-442913"></a>

## Electra::MEDIAutcTime::CurrentMSec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Platforms/Windows/PlayerRuntime_PC.cpp, строка 17 · function

```
int64 Electra::MEDIAutcTime::CurrentMSec()
```

AST · строки 17–21

```
19 Объявляет — FTimespan localTime(FDateTime::UtcNow().GetTicks());
20 Возвращает (int64)localTime.GetTotalMilliseconds()
```

<a id="sym-442914"></a>

## Electra::FABRFixedStream::FABRFixedStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 17 · prototype

```
Electra::FABRFixedStream::FABRFixedStream(IABRInfoInterface * InIInfo)
```

[Разбор связанной реализации](symbols-0443.md#sym-442939)

<a id="sym-442915"></a>

## Electra::FABRFixedStream::~FABRFixedStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 18 · prototype

```
Electra::FABRFixedStream::~FABRFixedStream()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442916"></a>

## Electra::FABRFixedStream::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 20 · prototype

```
FABRDownloadProgressDecision Electra::FABRFixedStream::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0443.md#sym-442940)

<a id="sym-442917"></a>

## Electra::FABRFixedStream::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 21 · prototype

```
void Electra::FABRFixedStream::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0443.md#sym-442941)

<a id="sym-442918"></a>

## Electra::FABRFixedStream::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 22 · function

```
void Electra::FABRFixedStream::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-442919"></a>

## Electra::FABRFixedStream::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 23 · function

```
void Electra::FABRFixedStream::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-442920"></a>

## Electra::FABRFixedStream::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 24 · function

```
void Electra::FABRFixedStream::ReportPlaybackPaused()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-442921"></a>

## Electra::FABRFixedStream::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 25 · function

```
void Electra::FABRFixedStream::ReportPlaybackResumed()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-442922"></a>

## Electra::FABRFixedStream::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 26 · function

```
void Electra::FABRFixedStream::ReportPlaybackEnded()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-442923"></a>

## Electra::FABRFixedStream::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 28 · function

```
FTimeValue Electra::FABRFixedStream::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–29

```
29 Возвращает FTimeValue()
```

<a id="sym-442924"></a>

## Electra::FABRFixedStream::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 30 · prototype

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABRFixedStream::GetRebufferAction()
```

[Разбор связанной реализации](symbols-0443.md#sym-442946)

<a id="sym-442925"></a>

## Electra::FABRFixedStream::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 31 · function

```
IAdaptiveStreamSelector::EHandlingAction Electra::FABRFixedStream::PeriodicHandle()
```

AST · строки 31–31

```
31 Возвращает IAdaptiveStreamSelector::EHandlingAction::None
```

<a id="sym-442926"></a>

## Electra::FABRFixedStream::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 32 · function

```
void Electra::FABRFixedStream::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-442927"></a>

## Electra::FABRFixedStream::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 34 · function

```
void Electra::FABRFixedStream::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-442928"></a>

## Electra::FABRFixedStream::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 35 · function

```
void Electra::FABRFixedStream::SetBandwidth(int64 bitsPerSecond)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-442929"></a>

## Electra::FABRFixedStream::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 36 · function

```
void Electra::FABRFixedStream::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-442930"></a>

## Electra::FABRFixedStream::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 37 · prototype

```
int64 Electra::FABRFixedStream::GetLastBandwidth()
```

[Разбор связанной реализации](symbols-0443.md#sym-442942)

<a id="sym-442931"></a>

## Electra::FABRFixedStream::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 38 · prototype

```
int64 Electra::FABRFixedStream::GetAverageBandwidth()
```

[Разбор связанной реализации](symbols-0443.md#sym-442943)

<a id="sym-442932"></a>

## Electra::FABRFixedStream::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 39 · prototype

```
int64 Electra::FABRFixedStream::GetAverageThroughput()
```

[Разбор связанной реализации](symbols-0443.md#sym-442944)

<a id="sym-442933"></a>

## Electra::FABRFixedStream::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 40 · prototype

```
double Electra::FABRFixedStream::GetAverageLatency()
```

[Разбор связанной реализации](symbols-0443.md#sym-442945)

<a id="sym-442934"></a>

## Electra::FABRFixedStream::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 42 · prototype

```
void Electra::FABRFixedStream::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0443.md#sym-442947)

<a id="sym-442935"></a>

## Electra::FABRFixedStream::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 43 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0443.md#sym-442948)

<a id="sym-442936"></a>

## Electra::FABRFixedStream::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 44 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0443.md#sym-442949)

<a id="sym-442937"></a>

## Electra::FABRFixedStream::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 45 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0443.md#sym-442950)

<a id="sym-442938"></a>

## Electra::IABRFixedStream::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 57 · function

```
IABRFixedStream * Electra::IABRFixedStream::Create(IABRInfoInterface * InIInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

AST · строки 57–60

```
59 Возвращает new FABRFixedStream(InIInfo)
```

<a id="sym-442939"></a>

## Electra::FABRFixedStream::FABRFixedStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 67 · function

```
Electra::FABRFixedStream::FABRFixedStream(IABRInfoInterface * InIInfo)
```

AST · строки 67–74

```
68 Инициализирует — : Info(InIInfo)
70 Объявляет — const int32 HistorySize = 3;
71 Вызывает AverageBandwidth.Resize(HistorySize)
72 Вызывает AverageLatency.Resize(HistorySize)
73 Вызывает AverageThroughput.Resize(HistorySize)
```

<a id="sym-442940"></a>

## Electra::FABRFixedStream::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 77 · function

```
FABRDownloadProgressDecision Electra::FABRFixedStream::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 77–82

```
79 Объявляет — FABRDownloadProgressDecision Decision;
80 Записывает в Decision.Flags значение FABRDownloadProgressDecision::eABR_EmitPartialData
81 Возвращает Decision
```

<a id="sym-442941"></a>

## Electra::FABRFixedStream::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 84 · function

```
void Electra::FABRFixedStream::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 84–105

```
86 Если (SegmentDownloadStats.SegmentType == Metrics::ESegmentType::Media && SegmentDownloadStats.StreamType == EStreamType::Video && (SegmentDownloadStats.bWasSuccessful || SegmentDownloadStats.NumBytesDownloaded))
89   Если (!SegmentDownloadStats.bIsCachedResponse)
91     Объявляет — double v = -1.0;
92     Если (SegmentDownloadStats.NumBytesDownloaded && SegmentDownloadStats.TimeToDownload > 0.0)
94       Записывает в v значение SegmentDownloadStats.NumBytesDownloaded * 8 / SegmentDownloadStats.TimeToDownload
96     Если (v > 0.0)
98       Объявляет — FScopeLock lock(&Lock);
99       Вызывает AverageBandwidth.AddValue(v)
100       Вызывает AverageLatency.AddValue(SegmentDownloadStats.TimeToFirstByte)
101       Вызывает AverageThroughput.AddValue((int64)v)
```

<a id="sym-442942"></a>

## Electra::FABRFixedStream::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 108 · function

```
int64 Electra::FABRFixedStream::GetLastBandwidth()
```

AST · строки 108–112

```
110 Объявляет — FScopeLock lock(&Lock);
111 Возвращает (int64)AverageBandwidth.GetLastSample()
```

<a id="sym-442943"></a>

## Electra::FABRFixedStream::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 114 · function

```
int64 Electra::FABRFixedStream::GetAverageBandwidth()
```

AST · строки 114–118

```
116 Объявляет — FScopeLock lock(&Lock);
117 Возвращает (int64)AverageBandwidth.GetSMA()
117 Операция — ;
```

<a id="sym-442944"></a>

## Electra::FABRFixedStream::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 120 · function

```
int64 Electra::FABRFixedStream::GetAverageThroughput()
```

AST · строки 120–124

```
122 Объявляет — FScopeLock lock(&Lock);
123 Возвращает AverageThroughput.GetSMA()
```

<a id="sym-442945"></a>

## Electra::FABRFixedStream::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 126 · function

```
double Electra::FABRFixedStream::GetAverageLatency()
```

AST · строки 126–130

```
128 Объявляет — FScopeLock lock(&Lock);
129 Возвращает AverageLatency.GetSMA()
```

<a id="sym-442946"></a>

## Electra::FABRFixedStream::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 133 · function

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABRFixedStream::GetRebufferAction()
```

AST · строки 133–149

```
135 Объявляет — IAdaptiveStreamSelector::FRebufferAction Action;
136 Если (Info->GetOptionValue(OptionThrowErrorWhenRebuffering).SafeGetBool(false))
138   Записывает в Action.Action значение IAdaptiveStreamSelector::FRebufferAction::EAction::ThrowError
140 Иначе
140   Если (Info->GetOptionValue(OptionRebufferingContinuesLoading).SafeGetBool(false))
142     Записывает в Action.Action значение IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading
144   Иначе
146     Записывает в Action.Action значение IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
148 Возвращает Action
```

<a id="sym-442947"></a>

## Electra::FABRFixedStream::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 152 · function

```
void Electra::FABRFixedStream::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

AST · строки 152–156

```
155 Записывает в OutCandidates значение Info->GetStreamInformations(StreamType)
```

<a id="sym-442948"></a>

## Electra::FABRFixedStream::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 158 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 158–184

```
160 Если (CurrentSegment.IsValid())
162   Объявляет — Metrics::FSegmentDownloadStats Stats;
163   Вызывает CurrentSegment->GetDownloadStats(Stats)
166   Объявляет — TSharedPtrTS<FABRStreamInformation> CurrentStreamInfo = Info->GetStreamInformation(Stats);
167   Если (CurrentStreamInfo.IsValid())
169     Если (!Stats.bWasSuccessful)
172       Если (Stats.RetryNumber >= 2)
174         Вызывает Info->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Exceeded permissable number of retries (%d). Failing now."), Stats.RetryNumber))
175         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
177       Возвращает Stats.bParseFailure ? IAdaptiveStreamSelector::ESegmentAction::Fail : IAdaptiveStreamSelector::ESegmentAction::Retry
180     Записывает в CurrentStreamInfo->Health.LastDownloadStats значение Stats
183 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-442949"></a>

## Electra::FABRFixedStream::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 187 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 187–190

```
189 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-442950"></a>

## Electra::FABRFixedStream::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.cpp, строка 193 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRFixedStream::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 193–196

```
195 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-442951"></a>

## Electra::IABRFixedStream::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.h, строка 13 · prototype

```
IABRFixedStream * Electra::IABRFixedStream::Create(IABRInfoInterface * InIInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

[Разбор связанной реализации](symbols-0443.md#sym-442938)

<a id="sym-442952"></a>

## Electra::IABRFixedStream::~IABRFixedStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRFixedStream.h, строка 14 · prototype

```
Electra::IABRFixedStream::~IABRFixedStream()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442953"></a>

## Electra::FABRStreamInformation::FStreamHealth::FStreamHealth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 20 · function

```
Electra::FABRStreamInformation::FStreamHealth::FStreamHealth()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Reset()
```

<a id="sym-442954"></a>

## Electra::FABRStreamInformation::FStreamHealth::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 24 · function

```
void Electra::FABRStreamInformation::FStreamHealth::Reset()
```

AST · строки 24–28

```
26 Вызывает BecomesAvailableAgainAtUTC.SetToZero()
27 Записывает в LastDownloadStats значение {}
```

<a id="sym-442955"></a>

## Electra::IABRInfoInterface::~IABRInfoInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 47 · prototype

```
Electra::IABRInfoInterface::~IABRInfoInterface()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442956"></a>

## Electra::IABRInfoInterface::HaveOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 48 · prototype

```
bool Electra::IABRInfoInterface::HaveOptionValue(const FName & InOption)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442957"></a>

## Electra::IABRInfoInterface::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 49 · prototype

```
const FVariantValue Electra::IABRInfoInterface::GetOptionValue(const FName & InOption)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442958"></a>

## Electra::IABRInfoInterface::GetStreamInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 51 · prototype

```
TSharedPtrTS<FABRStreamInformation> Electra::IABRInfoInterface::GetStreamInformation(const Metrics::FSegmentDownloadStats & FromDownloadStats)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442959"></a>

## Electra::IABRInfoInterface::GetStreamInformations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 52 · prototype

```
const TArray<TSharedPtrTS<FABRStreamInformation>> & Electra::IABRInfoInterface::GetStreamInformations(EStreamType InForStreamType)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442960"></a>

## Electra::IABRInfoInterface::GetMaxStreamResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 53 · prototype

```
FStreamCodecInformation::FResolution Electra::IABRInfoInterface::GetMaxStreamResolution()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442961"></a>

## Electra::IABRInfoInterface::GetBandwidthCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 54 · prototype

```
int32 Electra::IABRInfoInterface::GetBandwidthCeiling()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442962"></a>

## Electra::IABRInfoInterface::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 56 · prototype

```
void Electra::IABRInfoInterface::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442963"></a>

## Electra::IABRRule::~IABRRule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 63 · prototype

```
Electra::IABRRule::~IABRRule()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442964"></a>

## Electra::IABRRule::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 66 · prototype

```
FABRDownloadProgressDecision Electra::IABRRule::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442965"></a>

## Electra::IABRRule::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 67 · prototype

```
void Electra::IABRRule::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442966"></a>

## Electra::IABRRule::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 68 · prototype

```
void Electra::IABRRule::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442967"></a>

## Electra::IABRRule::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 69 · prototype

```
void Electra::IABRRule::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442968"></a>

## Electra::IABRRule::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 70 · prototype

```
void Electra::IABRRule::ReportPlaybackPaused()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442969"></a>

## Electra::IABRRule::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 71 · prototype

```
void Electra::IABRRule::ReportPlaybackResumed()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442970"></a>

## Electra::IABRRule::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 72 · prototype

```
void Electra::IABRRule::ReportPlaybackEnded()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442971"></a>

## Electra::IABRRule::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 74 · prototype

```
FTimeValue Electra::IABRRule::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442972"></a>

## Electra::IABRRule::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 75 · prototype

```
IAdaptiveStreamSelector::FRebufferAction Electra::IABRRule::GetRebufferAction()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442973"></a>

## Electra::IABRRule::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 76 · prototype

```
IAdaptiveStreamSelector::EHandlingAction Electra::IABRRule::PeriodicHandle()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442974"></a>

## Electra::IABRRule::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 77 · prototype

```
void Electra::IABRRule::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442975"></a>

## Electra::IABRRule::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 79 · prototype

```
void Electra::IABRRule::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442976"></a>

## Electra::IABRRule::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 80 · prototype

```
void Electra::IABRRule::SetBandwidth(int64 bitsPerSecond)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442977"></a>

## Electra::IABRRule::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 81 · prototype

```
void Electra::IABRRule::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442978"></a>

## Electra::IABRRule::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 82 · prototype

```
int64 Electra::IABRRule::GetLastBandwidth()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442979"></a>

## Electra::IABRRule::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 83 · prototype

```
int64 Electra::IABRRule::GetAverageBandwidth()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442980"></a>

## Electra::IABRRule::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 84 · prototype

```
int64 Electra::IABRRule::GetAverageThroughput()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442981"></a>

## Electra::IABRRule::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 85 · prototype

```
double Electra::IABRRule::GetAverageLatency()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442982"></a>

## Electra::IABRRule::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 87 · prototype

```
void Electra::IABRRule::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442983"></a>

## Electra::IABRRule::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 88 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::IABRRule::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442984"></a>

## Electra::IABRRule::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 89 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::IABRRule::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442985"></a>

## Electra::IABRRule::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRInternal.h, строка 90 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::IABRRule::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-442986"></a>

## Electra::FABRLiveStream::FABRLiveStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 31 · prototype

```
Electra::FABRLiveStream::FABRLiveStream(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443033)

<a id="sym-442987"></a>

## Electra::FABRLiveStream::~FABRLiveStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 32 · prototype

```
Electra::FABRLiveStream::~FABRLiveStream()
```

[Разбор связанной реализации](symbols-0444.md#sym-443034)

<a id="sym-442988"></a>

## Electra::FABRLiveStream::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 34 · prototype

```
FABRDownloadProgressDecision Electra::FABRLiveStream::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443038)

<a id="sym-442989"></a>

## Electra::FABRLiveStream::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 35 · prototype

```
void Electra::FABRLiveStream::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443039)

<a id="sym-442990"></a>

## Electra::FABRLiveStream::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 36 · prototype

```
void Electra::FABRLiveStream::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443040)

<a id="sym-442991"></a>

## Electra::FABRLiveStream::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 37 · prototype

```
void Electra::FABRLiveStream::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443041)

<a id="sym-442992"></a>

## Electra::FABRLiveStream::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 38 · prototype

```
void Electra::FABRLiveStream::ReportPlaybackPaused()
```

[Разбор связанной реализации](symbols-0444.md#sym-443042)

<a id="sym-442993"></a>

## Electra::FABRLiveStream::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 39 · prototype

```
void Electra::FABRLiveStream::ReportPlaybackResumed()
```

[Разбор связанной реализации](symbols-0444.md#sym-443043)

<a id="sym-442994"></a>

## Electra::FABRLiveStream::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 40 · prototype

```
void Electra::FABRLiveStream::ReportPlaybackEnded()
```

[Разбор связанной реализации](symbols-0444.md#sym-443044)

<a id="sym-442995"></a>

## Electra::FABRLiveStream::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 42 · prototype

```
FTimeValue Electra::FABRLiveStream::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

[Разбор связанной реализации](symbols-0444.md#sym-443058)

<a id="sym-442996"></a>

## Electra::FABRLiveStream::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 43 · prototype

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABRLiveStream::GetRebufferAction()
```

[Разбор связанной реализации](symbols-0444.md#sym-443059)

<a id="sym-442997"></a>

## Electra::FABRLiveStream::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 44 · prototype

```
IAdaptiveStreamSelector::EHandlingAction Electra::FABRLiveStream::PeriodicHandle()
```

[Разбор связанной реализации](symbols-0444.md#sym-443060)

<a id="sym-442998"></a>

## Electra::FABRLiveStream::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 45 · prototype

```
void Electra::FABRLiveStream::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

[Разбор связанной реализации](symbols-0444.md#sym-443063)

<a id="sym-442999"></a>

## Electra::FABRLiveStream::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 47 · prototype

```
void Electra::FABRLiveStream::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

[Разбор связанной реализации](symbols-0444.md#sym-443045)

<a id="sym-443000"></a>

## Electra::FABRLiveStream::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 48 · prototype

```
void Electra::FABRLiveStream::SetBandwidth(int64 bitsPerSecond)
```

[Разбор связанной реализации](symbols-0444.md#sym-443046)

