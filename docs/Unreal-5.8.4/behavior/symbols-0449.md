# Записи 448001–449000

[По модулям](README.md) · [Предыдущий том](symbols-0448.md) · [Следующий том](symbols-0450.md)

<a id="sym-448001"></a>

## Electra::FWaitableBuffer::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 17 · prototype

```
FWaitableBuffer & Electra::FWaitableBuffer::operator =(const FWaitableBuffer &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-448002"></a>

## Electra::FWaitableBuffer::~FWaitableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 19 · function

```
Electra::FWaitableBuffer::~FWaitableBuffer()
```

AST · строки 19–23

```
21 Объявляет — FScopeLock Lock(&AccessLock);
22 Вызывает Deallocate()
```

<a id="sym-448003"></a>

## Electra::FWaitableBuffer::SetExternalBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 25 · function

```
void Electra::FWaitableBuffer::SetExternalBuffer(uint8 * InExternalBuffer,int64 InExternalBufferSize)
```

AST · строки 25–31

```
27 Объявляет — FScopeLock Lock(&AccessLock);
28 Вызывает Deallocate()
29 Записывает в ExternalBuffer значение InExternalBuffer
30 Записывает в DataSize значение (uint64) InExternalBufferSize
```

<a id="sym-448004"></a>

## Electra::FWaitableBuffer::Reserve

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 34 · function

```
bool Electra::FWaitableBuffer::Reserve(int64 InNumBytes)
```

AST · строки 34–48

```
36 Объявляет — FScopeLock Lock(&AccessLock);
37 Если (ExternalBuffer)
39   Возвращает false
41 Вызывает Deallocate()
42 Если (Allocate(InNumBytes))
44   Вызывает Reset()
45   Возвращает true
47 Возвращает false
```

<a id="sym-448005"></a>

## Electra::FWaitableBuffer::EnlargeTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 51 · function

```
bool Electra::FWaitableBuffer::EnlargeTo(int64 InNewNumBytes)
```

AST · строки 51–64

```
53 Объявляет — FScopeLock Lock(&AccessLock);
54 Если (ExternalBuffer)
56   Возвращает InNewNumBytes <= Capacity()
59 Если (InNewNumBytes > Capacity())
61   Возвращает IsEmpty() ? Reserve(InNewNumBytes) : InternalGrowTo(InNewNumBytes)
63 Возвращает true
```

<a id="sym-448006"></a>

## Electra::FWaitableBuffer::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 67 · function

```
void Electra::FWaitableBuffer::Reset()
```

AST · строки 67–78

```
69 Объявляет — FScopeLock Lock(&AccessLock);
70 Записывает в WritePos значение 0
71 Записывает в bEOD значение false
72 Записывает в bWasAborted значение false
73 Записывает в bHasErrored значение false
```

<a id="sym-448007"></a>

## Electra::FWaitableBuffer::Capacity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 81 · function

```
int64 Electra::FWaitableBuffer::Capacity() const
```

AST · строки 81–85

```
83 Объявляет — FScopeLock Lock(&AccessLock);
84 Возвращает DataSize
```

<a id="sym-448008"></a>

## Electra::FWaitableBuffer::Num

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 88 · function

```
int64 Electra::FWaitableBuffer::Num() const
```

AST · строки 88–92

```
90 Объявляет — FScopeLock Lock(&AccessLock);
91 Возвращает WritePos
```

<a id="sym-448009"></a>

## Electra::FWaitableBuffer::Avail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 95 · function

```
int64 Electra::FWaitableBuffer::Avail() const
```

AST · строки 95–99

```
97 Объявляет — FScopeLock Lock(&AccessLock);
98 Возвращает DataSize - WritePos
```

<a id="sym-448010"></a>

## Electra::FWaitableBuffer::IsEmpty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 102 · function

```
bool Electra::FWaitableBuffer::IsEmpty() const
```

AST · строки 102–105

```
104 Возвращает Num() == 0
```

<a id="sym-448011"></a>

## Electra::FWaitableBuffer::IsFull

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 108 · function

```
bool Electra::FWaitableBuffer::IsFull() const
```

AST · строки 108–111

```
110 Возвращает Avail() == 0
```

<a id="sym-448012"></a>

## Electra::FWaitableBuffer::IsEndOfData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 114 · function

```
bool Electra::FWaitableBuffer::IsEndOfData() const
```

AST · строки 114–117

```
116 Возвращает IsEmpty() && bEOD
```

<a id="sym-448013"></a>

## Electra::FWaitableBuffer::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 120 · function

```
bool Electra::FWaitableBuffer::GetEOD() const
```

AST · строки 120–123

```
122 Возвращает bEOD
```

<a id="sym-448014"></a>

## Electra::FWaitableBuffer::WaitUntilSizeAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 130 · function

```
bool Electra::FWaitableBuffer::WaitUntilSizeAvailable(int64 SizeNeeded,int32 TimeoutMicroseconds)
```

AST · строки 130–162

```
134 Если (!bEOD && SizeNeeded > Num())
136   Вызывает AccessLock.Lock()
139   Если (SizeNeeded > Num())
141     Вызывает SizeAvailableSignal.Reset()
142     Записывает в WaitingForSize значение SizeNeeded
144   Иначе
146     Вызывает SizeAvailableSignal.Signal()
147     Записывает в WaitingForSize значение 0
149   Вызывает AccessLock.Unlock()
150   Если (TimeoutMicroseconds > 0)
152     Возвращает SizeAvailableSignal.WaitTimeout(TimeoutMicroseconds)
154   Иначе
157     Вызывает check(TimeoutMicroseconds == 0)
158     Возвращает SizeAvailableSignal.IsSignaled()
161 Возвращает true
```

<a id="sym-448015"></a>

## Electra::FWaitableBuffer::PushData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 166 · function

```
bool Electra::FWaitableBuffer::PushData(const uint8 * InData,int64 NumElements)
```

AST · строки 166–193

```
168 Объявляет — FScopeLock Lock(&AccessLock);
169 Вызывает check(!bEOD)
172 Если (NumElements == 0)
174   Возвращает true
176 Если (Avail() >= NumElements)
178   Если (InData)
180     Вызывает CopyData(GetBufferBase() + WritePos, InData, NumElements)
182   Обновляет WritePos операцией += с NumElements
183   Если (WritePos >= WaitingForSize)
185     Вызывает SizeAvailableSignal.Signal()
187   Возвращает true
189 Иначе
191   Возвращает false
```

<a id="sym-448016"></a>

## Electra::FWaitableBuffer::SetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 196 · function

```
void Electra::FWaitableBuffer::SetEOD()
```

AST · строки 196–202

```
198 Объявляет — FScopeLock Lock(&AccessLock);
199 Записывает в bEOD значение true
201 Вызывает SizeAvailableSignal.Signal()
```

<a id="sym-448017"></a>

## Electra::FWaitableBuffer::RemoveFromBeginning

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 204 · function

```
void Electra::FWaitableBuffer::RemoveFromBeginning(int64 InNumBytesToRemove)
```

AST · строки 204–218

```
206 Объявляет — FScopeLock Lock(&AccessLock);
207 Вызывает check(ExternalBuffer == nullptr)
208 Вызывает check(InNumBytesToRemove >= 0)
209 Вызывает check(InNumBytesToRemove <= (int64)WritePos)
210 Объявляет — const int64 InNow = WritePos;
211 Вызывает check(InNow - InNumBytesToRemove >= 0)
212 Если (InNumBytesToRemove > 0)
214   Объявляет — uint8 *Base = GetBufferBase();
215   Вызывает FMemory::Memmove(Base, Base + InNumBytesToRemove, InNow - InNumBytesToRemove)
216   Обновляет WritePos операцией -= с (uint64)InNumBytesToRemove
```

<a id="sym-448018"></a>

## Electra::FWaitableBuffer::Lock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 220 · function

```
void Electra::FWaitableBuffer::Lock()
```

Передаёт управление AccessLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает AccessLock.Lock()
```

<a id="sym-448019"></a>

## Electra::FWaitableBuffer::Unlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 225 · function

```
void Electra::FWaitableBuffer::Unlock()
```

Передаёт управление AccessLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает AccessLock.Unlock()
```

<a id="sym-448020"></a>

## Electra::FWaitableBuffer::GetLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 231 · function

```
FCriticalSection * Electra::FWaitableBuffer::GetLock()
```

Применяет унарный оператор & к AccessLock и возвращает результат.

AST · строки 231–234

```
233 Возвращает &AccessLock
```

<a id="sym-448021"></a>

## Electra::FWaitableBuffer::GetLinearReadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 236 · function

```
int64 Electra::FWaitableBuffer::GetLinearReadSize() const
```

AST · строки 236–240

```
238 Объявляет — FScopeLock Lock(&AccessLock);
239 Возвращает WritePos
```

<a id="sym-448022"></a>

## Electra::FWaitableBuffer::SetLinearReadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 242 · function

```
void Electra::FWaitableBuffer::SetLinearReadSize(int64 InNewSize)
```

AST · строки 242–246

```
244 Объявляет — FScopeLock Lock(&AccessLock);
245 Записывает в WritePos значение InNewSize
```

<a id="sym-448023"></a>

## Electra::FWaitableBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 249 · function

```
const uint8 * Electra::FWaitableBuffer::GetLinearReadData() const
```

AST · строки 249–252

```
251 Возвращает GetBufferBase() ? GetBufferBase() : nullptr
```

<a id="sym-448024"></a>

## Electra::FWaitableBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 253 · function

```
uint8 * Electra::FWaitableBuffer::GetLinearReadData()
```

AST · строки 253–256

```
255 Возвращает GetBufferBase() ? GetBufferBase() : nullptr
```

<a id="sym-448025"></a>

## Electra::FWaitableBuffer::GetLinearWriteData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 258 · function

```
uint8 * Electra::FWaitableBuffer::GetLinearWriteData(int64 InNumBytesToAppend)
```

AST · строки 258–268

```
260 Объявляет — FScopeLock Lock(&AccessLock);
261 Объявляет — int64 Av = Avail();
262 Если (InNumBytesToAppend > Av)
264   Объявляет — bool bOk = IsEmpty() ? Allocate(InNumBytesToAppend) : InternalGrowTo(DataSize + InNumBytesToAppend - Av);
265   Вызывает check(bOk)
265   Операция — (void)bOk
267 Возвращает GetBufferBase() ? GetBufferBase() + WritePos : nullptr
```

<a id="sym-448026"></a>

## Electra::FWaitableBuffer::AppendedNewData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 269 · function

```
void Electra::FWaitableBuffer::AppendedNewData(int64 InNumAppended)
```

AST · строки 269–281

```
271 Объявляет — FScopeLock Lock(&AccessLock);
272 Вызывает check(!bEOD)
273 Если (InNumAppended > 0)
275   Обновляет WritePos операцией += с InNumAppended
276   Если (WritePos >= WaitingForSize)
278     Вызывает SizeAvailableSignal.Signal()
```

<a id="sym-448027"></a>

## Electra::FWaitableBuffer::SetExternalData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 283 · function

```
void Electra::FWaitableBuffer::SetExternalData(TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> InExternalBuffer)
```

AST · строки 283–297

```
285 Объявляет — FScopeLock Lock(&AccessLock);
286 Вызывает Deallocate()
287 Записывает в Buffer значение MoveTemp(InExternalBuffer)
288 Если (Buffer.IsValid())
290   Записывает в DataSize значение Buffer->Num()
291   Обновляет WritePos операцией += с DataSize
292   Если (WritePos >= WaitingForSize)
294     Вызывает SizeAvailableSignal.Signal()
```

<a id="sym-448028"></a>

## Electra::FWaitableBuffer::Abort

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 299 · function

```
void Electra::FWaitableBuffer::Abort()
```

AST · строки 299–304

```
301 Объявляет — FScopeLock Lock(&AccessLock);
302 Записывает в bWasAborted значение true
303 Вызывает SizeAvailableSignal.Signal()
```

<a id="sym-448029"></a>

## Electra::FWaitableBuffer::WasAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 306 · function

```
bool Electra::FWaitableBuffer::WasAborted() const
```

AST · строки 306–309

```
308 Возвращает bWasAborted
```

<a id="sym-448030"></a>

## Electra::FWaitableBuffer::SetHasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 311 · function

```
void Electra::FWaitableBuffer::SetHasErrored()
```

Выполняет присваивание bHasErrored из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в bHasErrored значение true
```

<a id="sym-448031"></a>

## Electra::FWaitableBuffer::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 316 · function

```
bool Electra::FWaitableBuffer::HasErrored() const
```

AST · строки 316–319

```
318 Возвращает bHasErrored
```

<a id="sym-448032"></a>

## Electra::FWaitableBuffer::GetBufferBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 322 · function

```
uint8 * Electra::FWaitableBuffer::GetBufferBase() const
```

AST · строки 322–325

```
324 Возвращает Buffer.IsValid() ? Buffer->GetData() : ExternalBuffer ? ExternalBuffer : nullptr
```

<a id="sym-448033"></a>

## Electra::FWaitableBuffer::Allocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 327 · function

```
bool Electra::FWaitableBuffer::Allocate(int64 InSize)
```

AST · строки 327–342

```
329 Если (ExternalBuffer)
331   Возвращает false
333 Если (InSize)
335   Записывает в DataSize значение InSize
336   Вызывает Buffer.Reset()
337   Записывает в Buffer значение MakeShared<TArray<uint8>, ESPMode::ThreadSafe>()
338   Вызывает Buffer->AddUninitialized(InSize)
339   Записывает в WritePos значение 0
341 Возвращает true
```

<a id="sym-448034"></a>

## Electra::FWaitableBuffer::Deallocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 344 · function

```
void Electra::FWaitableBuffer::Deallocate()
```

AST · строки 344–350

```
346 Вызывает Buffer.Reset()
347 Записывает в DataSize значение 0
348 Записывает в WritePos значение 0
349 Записывает в ExternalBuffer значение nullptr
```

<a id="sym-448035"></a>

## Electra::FWaitableBuffer::InternalGrowTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 352 · function

```
bool Electra::FWaitableBuffer::InternalGrowTo(int64 InNewNumBytes)
```

AST · строки 352–360

```
355 Вызывает check(Buffer.IsValid() && InNewNumBytes)
357 Вызывает Buffer->Reserve(InNewNumBytes)
358 Записывает в DataSize значение InNewNumBytes
359 Возвращает true
```

<a id="sym-448036"></a>

## Electra::FWaitableBuffer::CopyData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 362 · function

```
void Electra::FWaitableBuffer::CopyData(uint8 * CopyTo,const uint8 * CopyFrom,int64 NumElements)
```

AST · строки 362–368

```
364 Если (NumElements && CopyTo && CopyFrom)
366   Вызывает FMemory::Memcpy(CopyTo, CopyFrom, NumElements)
```

<a id="sym-448037"></a>

## Electra::__anonb5bf8a900111::Printable4CC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 22 · function

```
FString Electra::__anonb5bf8a900111::Printable4CC(const uint32 In4CC)
```

AST · строки 22–40

```
24 Объявляет — FString Out;
26 Цикл — for(uint32 i=0, Atom=In4CC; i<4; ++i, Atom<<=8)
28   Объявляет — int32 v = Atom >> 24;
29   Если ((v >= 'A' && v <= 'Z') || (v >= 'a' && v <= 'z') || (v >= '0' && v <= '9') || v == '_'|| v == '.')
31     Вызывает Out.AppendChar(v)
33   Иначе
36     Возвращает FString::Printf(TEXT("%08x"), In4CC)
39 Возвращает Out
```

<a id="sym-448038"></a>

## Electra::FStreamCodecInformation::ToCodecTypeFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 44 · function

```
FCodecTypeFormat Electra::FStreamCodecInformation::ToCodecTypeFormat() const
```

AST · строки 44–128

```
46 Объявляет — FCodecTypeFormat fmt;
47 Объявляет — auto SetCommon = [&](FCodecTypeFormat& InOut) -> void { InOut.LanguageTag = StreamLanguageTag; InOut.HumanReadableFormatInfo = GetHumanReadableCodecName(); InOut.RFC6381 = GetCodecSpecifierRFC6381(); InOut.MimeType = GetMimeType(); TMap<FString, FVariant> Boxes; GetExtras().ConvertTo(Boxes, FString()); for(auto &It : Boxes) { if (It.Key.EndsWith(TEXT("_box")) && It.Value.GetType() == EVariantTypes::ByteArray) { TArray<uint8> BoxData = It.Value.GetValue<TArray<uint8>>(); if (BoxData.Num()) { FString BoxName(It.Key); BoxName.LeftChopInline(4); if (BoxName.Len() == 4) { uint32 Box4CC = ElectraDecodersUtil::Make4CC((uint8)BoxName[0], (uint8)BoxName[1], (uint8)BoxName[2], (uint8)BoxName[3]); fmt.ExtraBoxes.Add(Box4CC, BoxData); } } } } InOut.DCR = DCR; InOut.CSD = CSD; InOut.FourCC = GetCodec4CC(); InOut.Bitrate = InOut.AverageBitrate = GetBitrate(); };
78 Выбор ветви — switch(GetStreamType())
80   Ветка EStreamType::Video
82     Записывает в fmt.Type значение FCodecTypeFormat::EType::Video
83     Вызывает fmt.Properties.Emplace<FCodecTypeFormat::FVideo>()
84     Объявляет — FCodecTypeFormat::FVideo& vid = fmt.Properties.Get<FCodecTypeFormat::FVideo>();
85     Записывает в vid.Width значение (uint32) Resolution.Width
86     Записывает в vid.Height значение (uint32) Resolution.Height
87     Записывает в vid.BitDepth значение 0
88     Записывает в vid.AspectRatioW значение AspectRatio.IsSet() ? (uint32) AspectRatio.Width : 1U
89     Записывает в vid.AspectRatioH значение AspectRatio.IsSet() ? (uint32) AspectRatio.Height : 1U
90     Записывает в vid.Profile.Tier значение (uint32) GetProfileTier()
91     Записывает в vid.Profile.ProfileSpace значение (uint32) GetProfileSpace()
92     Записывает в vid.Profile.Profile значение (uint32) GetProfile()
93     Записывает в vid.Profile.Level значение (uint32) GetProfileLevel()
94     Записывает в vid.Profile.Constraints значение GetProfileConstraints()
95     Записывает в vid.Profile.CompatibilityFlags значение GetProfileCompatibilityFlags()
96     Записывает в vid.FrameRate.Numerator значение (int32) FrameRate.GetNumerator()
97     Записывает в vid.FrameRate.Denominator значение (int32) FrameRate.GetDenominator()
98     Вызывает SetCommon(fmt)
99     Если (!fmt.FourCC && GetCodec() == ECodec::H264)
101       Записывает в fmt.FourCC значение ElectraDecodersUtil::Make4CC('a','v','c','1')
103     Иначе
103       Если (!fmt.FourCC && GetCodec() == ECodec::H265)
105         Записывает в fmt.FourCC значение ElectraDecodersUtil::Make4CC('h','v','c','1')
107     Вызывает ElectraDecodersUtil::PrepareCodecTypeFormat(fmt)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка EStreamType::Audio
112     Записывает в fmt.Type значение FCodecTypeFormat::EType::Audio
113     Вызывает fmt.Properties.Emplace<FCodecTypeFormat::FAudio>()
114     Объявляет — FCodecTypeFormat::FAudio& aud = fmt.Properties.Get<FCodecTypeFormat::FAudio>();
115     Записывает в aud.NumChannels значение (uint32) GetNumberOfChannels()
116     Записывает в aud.ChannelConfiguration значение GetChannelConfiguration()
117     Записывает в aud.SampleRate значение (uint32) GetSamplingRate()
118     Вызывает SetCommon(fmt)
119     Если (!fmt.FourCC && GetCodec() == ECodec::AAC)
121       Записывает в fmt.FourCC значение ElectraDecodersUtil::Make4CC('m','p','4','a')
123     Вызывает ElectraDecodersUtil::PrepareCodecTypeFormat(fmt)
124     Выходит из ближайшего цикла или switch — break;
127 Возвращает fmt
```

<a id="sym-448039"></a>

## Electra::FStreamCodecInformation::ToCodecTypeFormat::__anonb5bf8a900202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 48 · function

```
void Electra::FStreamCodecInformation::ToCodecTypeFormat::__anonb5bf8a900202(FCodecTypeFormat& InOut)
```

Лямбда AST · строки 48–77

```
47 Захват лямбды — [&]
49 Записывает в InOut.LanguageTag значение StreamLanguageTag
50 Записывает в InOut.HumanReadableFormatInfo значение GetHumanReadableCodecName()
51 Записывает в InOut.RFC6381 значение GetCodecSpecifierRFC6381()
52 Записывает в InOut.MimeType значение GetMimeType()
54 Объявляет — TMap<FString, FVariant> Boxes;
55 Вызывает GetExtras().ConvertTo(Boxes, FString())
56 Перебор — for(auto &It : Boxes)
58   Если (It.Key.EndsWith(TEXT("_box")) && It.Value.GetType() == EVariantTypes::ByteArray)
60     Объявляет — TArray<uint8> BoxData = It.Value.GetValue<TArray<uint8>>();
61     Если (BoxData.Num())
63       Объявляет — FString BoxName(It.Key);
64       Вызывает BoxName.LeftChopInline(4)
65       Если (BoxName.Len() == 4)
67         Объявляет — uint32 Box4CC = ElectraDecodersUtil::Make4CC((uint8)BoxName[0], (uint8)BoxName[1], (uint8)BoxName[2], (uint8)BoxName[3]);
68         Вызывает fmt.ExtraBoxes.Add(Box4CC, BoxData)
73 Записывает в InOut.DCR значение DCR
74 Записывает в InOut.CSD значение CSD
75 Записывает в InOut.FourCC значение GetCodec4CC()
76 Записывает в InOut.Bitrate значение InOut.AverageBitrate = GetBitrate()
```

<a id="sym-448040"></a>

## Electra::FStreamCodecInformation::FStreamCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 131 · function

```
Electra::FStreamCodecInformation::FStreamCodecInformation(const FCodecTypeFormat & InFromCodecTypeFormat)
```

AST · строки 131–246

```
133 Вызывает Clear()
134 Объявляет — auto SetCommon = [&]() -> void { SetMimeType(InFromCodecTypeFormat.MimeType); SetCodec4CC(InFromCodecTypeFormat.FourCC); SetCodecSpecifierRFC6381(InFromCodecTypeFormat.RFC6381); SetBitrate(InFromCodecTypeFormat.Bitrate); SetCodecSpecificData(InFromCodecTypeFormat.CSD); SetDecoderConfigRecord(InFromCodecTypeFormat.DCR); SetStreamLanguageTag(InFromCodecTypeFormat.LanguageTag); for(auto &It : InFromCodecTypeFormat.ExtraBoxes) { FString BoxName = Printable4CC(It.Key); BoxName.Append(TEXT("_box")); GetExtras().Set(FName(BoxName), FVariantValue(It.Value)); } };
150 Выбор ветви — switch(InFromCodecTypeFormat.Type)
152   Ветка FCodecTypeFormat::EType::Video
154     Объявляет — const FCodecTypeFormat::FVideo& cvid = InFromCodecTypeFormat.Properties.Get<FCodecTypeFormat::FVideo>();
156     Вызывает SetStreamType(EStreamType::Video)
157     Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','1') || InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','3'))
159       Вызывает SetCodec(ECodec::H264)
161     Иначе
161       Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('h','v','c','1') || InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('h','e','v','1'))
163         Вызывает SetCodec(ECodec::H265)
165       Иначе
167         Вызывает SetCodec(ECodec::Video4CC)
169     Вызывает SetCommon()
171     Вызывает SetResolution(FResolution((int32)cvid.Width, (int32)cvid.Height))
172     Вызывает SetFrameRate(FTimeFraction(cvid.FrameRate.Numerator, cvid.FrameRate.Denominator))
173     Вызывает SetAspectRatio(FAspectRatio(cvid.AspectRatioW, cvid.AspectRatioH))
175     Вызывает SetProfileTier((int32) cvid.Profile.Tier)
176     Вызывает SetProfileSpace((int32) cvid.Profile.ProfileSpace)
177     Вызывает SetProfile((int32) cvid.Profile.Profile)
178     Вызывает SetProfileLevel((int32) cvid.Profile.Level)
179     Вызывает SetProfileConstraints(cvid.Profile.Constraints)
180     Вызывает SetProfileCompatibilityFlags((uint32) cvid.Profile.CompatibilityFlags)
182     Вызывает SetHumanReadableCodecName(InFromCodecTypeFormat.HumanReadableFormatInfo)
183     Выходит из ближайшего цикла или switch — break;
185   Ветка FCodecTypeFormat::EType::Audio
187     Объявляет — const FCodecTypeFormat::FAudio& caud = InFromCodecTypeFormat.Properties.Get<FCodecTypeFormat::FAudio>();
189     Вызывает SetStreamType(EStreamType::Audio)
190     Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('m','p','4','a'))
192       Вызывает SetCodec(ECodec::AAC)
194     Иначе
194       Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('e','c','-','3'))
196         Вызывает SetCodec(ECodec::EAC3)
198       Иначе
198         Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('a','c','-','3'))
200           Вызывает SetCodec(ECodec::AC3)
202         Иначе
204           Вызывает SetCodec(ECodec::Audio4CC)
206     Вызывает SetCommon()
208     Вызывает SetSamplingRate((int32) caud.SampleRate)
209     Вызывает SetNumberOfChannels((int32) caud.NumChannels)
210     Вызывает SetChannelConfiguration(caud.ChannelConfiguration)
212     Вызывает SetHumanReadableCodecName(InFromCodecTypeFormat.HumanReadableFormatInfo)
213     Выходит из ближайшего цикла или switch — break;
215   Ветка FCodecTypeFormat::EType::Subtitle
217     Объявляет — const FCodecTypeFormat::FSubtitle& csub = InFromCodecTypeFormat.Properties.Get<FCodecTypeFormat::FSubtitle>();
219     Вызывает SetStreamType(EStreamType::Subtitle)
220     Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('w','v','t','t'))
222       Вызывает SetCodec(ECodec::WebVTT)
224     Иначе
224       Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('s','t','p','p') || InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('t','t','m','l'))
226         Вызывает SetCodec(ECodec::TTML)
228       Иначе
228         Если (InFromCodecTypeFormat.FourCC == ElectraDecodersUtil::Make4CC('t','x','3','g'))
230           Вызывает SetCodec(ECodec::TX3G)
232         Иначе
234           Вызывает SetCodec(ECodec::OtherSubtitle)
236     Вызывает SetCommon()
238     Вызывает SetHumanReadableCodecName(InFromCodecTypeFormat.HumanReadableFormatInfo)
239     Выходит из ближайшего цикла или switch — break;
241   Ветка default
243     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-448041"></a>

## Electra::FStreamCodecInformation::FStreamCodecInformation::__anonb5bf8a900302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 135 · function

```
void Electra::FStreamCodecInformation::FStreamCodecInformation::__anonb5bf8a900302()
```

Лямбда AST · строки 135–149

```
134 Захват лямбды — [&]
136 Вызывает SetMimeType(InFromCodecTypeFormat.MimeType)
137 Вызывает SetCodec4CC(InFromCodecTypeFormat.FourCC)
138 Вызывает SetCodecSpecifierRFC6381(InFromCodecTypeFormat.RFC6381)
139 Вызывает SetBitrate(InFromCodecTypeFormat.Bitrate)
140 Вызывает SetCodecSpecificData(InFromCodecTypeFormat.CSD)
141 Вызывает SetDecoderConfigRecord(InFromCodecTypeFormat.DCR)
142 Вызывает SetStreamLanguageTag(InFromCodecTypeFormat.LanguageTag)
143 Перебор — for(auto &It : InFromCodecTypeFormat.ExtraBoxes)
145   Объявляет — FString BoxName = Printable4CC(It.Key);
146   Вызывает BoxName.Append(TEXT("_box"))
147   Вызывает GetExtras().Set(FName(BoxName), FVariantValue(It.Value))
```

<a id="sym-448042"></a>

## Electra::FStreamCodecInformation::GetMimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 252 · function

```
FString Electra::FStreamCodecInformation::GetMimeType() const
```

AST · строки 252–288

```
254 Если (!MimeType.IsEmpty())
256   Возвращает MimeType
258 Выбор ветви — switch(GetCodec())
260   Ветка ECodec::H264
262     Возвращает FString(TEXT("video/mp4"))
264   Ветка ECodec::H265
266     Возвращает FString(TEXT("video/mp4"))
268   Ветка ECodec::AAC
270     Возвращает FString(TEXT("audio/mp4"))
272   Ветка ECodec::EAC3
274     Возвращает FString(TEXT("audio/mp4"))
276   Ветка ECodec::WebVTT
277   Ветка ECodec::TTML
278   Ветка ECodec::TX3G
279   Ветка ECodec::OtherSubtitle
281     Возвращает FString(TEXT("application/mp4"))
283   Ветка default
285     Возвращает FString(TEXT("application/octet-stream"))
```

<a id="sym-448043"></a>

## Electra::FStreamCodecInformation::GetMimeTypeWithCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 290 · function

```
FString Electra::FStreamCodecInformation::GetMimeTypeWithCodec() const
```

AST · строки 290–293

```
292 Возвращает GetMimeType() + FString::Printf(TEXT("; codecs=\"%s\""), *GetCodecSpecifierRFC6381())
```

<a id="sym-448044"></a>

## Electra::FStreamCodecInformation::GetMimeTypeWithCodecAndFeatures

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 295 · function

```
FString Electra::FStreamCodecInformation::GetMimeTypeWithCodecAndFeatures() const
```

AST · строки 295–302

```
297 Если (GetStreamType() == EStreamType::Video && GetResolution().Width && GetResolution().Height)
299   Возвращает GetMimeTypeWithCodec() + FString::Printf(TEXT("; resolution=%dx%d"), GetResolution().Width, GetResolution().Height)
301 Возвращает GetMimeTypeWithCodec()
```

<a id="sym-448045"></a>

## Electra::FStreamCodecInformation::ParseFromRFC6381

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 305 · function

```
bool Electra::FStreamCodecInformation::ParseFromRFC6381(const FString & CodecOTI)
```

AST с фрагментами · строки 305–441

```
307 Объявляет — FCodecTypeFormat fmt;
308 Записывает в fmt.RFC6381 значение CodecOTI
309 Записывает в fmt.DCR значение DCR
310 Объявляет — TMap<FString, FVariant> Boxes;
311 Вызывает GetExtras().ConvertTo(Boxes, FString())
312 Перебор — for(auto &It : Boxes)
314   Если (It.Key.EndsWith(TEXT("_box")) && It.Value.GetType() == EVariantTypes::ByteArray)
316     Объявляет — TArray<uint8> BoxData = It.Value.GetValue<TArray<uint8>>();
317     Если (BoxData.Num())
319       Объявляет — FString BoxName(It.Key);
320       Вызывает BoxName.LeftChopInline(4)
321       Если (BoxName.Len() == 4)
323         Объявляет — uint32 Box4CC = ElectraDecodersUtil::Make4CC((uint8)BoxName[0], (uint8)BoxName[1], (uint8)BoxName[2], (uint8)BoxName[3]);
324         Вызывает fmt.ExtraBoxes.Add(Box4CC, BoxData)
329 Если (!ElectraDecodersUtil::PrepareCodecTypeFormat(fmt))
331   Записывает в StreamType значение EStreamType::Unsupported
332   Записывает в CodecSpecifier значение CodecOTI
333   Записывает в Codec значение ECodec::Unknown
334   Возвращает false
336 Вызывает SetMimeType(fmt.MimeType)
337 Вызывает SetCodec4CC(fmt.FourCC)
338 Вызывает SetCodecSpecifierRFC6381(fmt.RFC6381)
339 Вызывает SetCodecSpecificData(fmt.CSD)
340 Выбор ветви — switch(fmt.Type)
342   Ветка FCodecTypeFormat::EType::Video
344     Вызывает SetStreamType(EStreamType::Video)
345     Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','1') || fmt.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','3'))
347       Вызывает SetCodec(ECodec::H264)
349     Иначе
349       Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('h','v','c','1') || fmt.FourCC == ElectraDecodersUtil::Make4CC('h','e','v','1'))
351         Вызывает SetCodec(ECodec::H265)
353       Иначе
355         Вызывает SetCodec(ECodec::Video4CC)
357     Объявляет — const FCodecTypeFormat::FVideo& cvid = fmt.Properties.Get<FCodecTypeFormat::FVideo>();
358     Вызывает SetResolution(FResolution((int32)cvid.Width, (int32)cvid.Height))
359     Вызывает SetFrameRate(FTimeFraction(cvid.FrameRate.Numerator, cvid.FrameRate.Denominator))
360     Вызывает SetAspectRatio(FAspectRatio(cvid.AspectRatioW, cvid.AspectRatioH))
361     Вызывает SetProfileTier((int32) cvid.Profile.Tier)
362     Вызывает SetProfileSpace((int32) cvid.Profile.ProfileSpace)
363     Вызывает SetProfile((int32) cvid.Profile.Profile)
364     Вызывает SetProfileLevel((int32) cvid.Profile.Level)
365     Вызывает SetProfileConstraints(cvid.Profile.Constraints)
366     Вызывает SetProfileCompatibilityFlags((uint32) cvid.Profile.CompatibilityFlags)
367     Вызывает SetHumanReadableCodecName(fmt.HumanReadableFormatInfo)
368     Выходит из ближайшего цикла или switch — break;
370   Ветка FCodecTypeFormat::EType::Audio
372     Вызывает SetStreamType(EStreamType::Audio)
373     Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('m','p','4','a'))
375       Вызывает SetCodec(ECodec::AAC)
377     Иначе
377       Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('e','c','-','3'))
379         Вызывает SetCodec(ECodec::EAC3)
381       Иначе
381         Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('a','c','-','3'))
383           Вызывает SetCodec(ECodec::AC3)
385         Иначе
387           Вызывает SetCodec(ECodec::Audio4CC)
389     Объявляет — const FCodecTypeFormat::FAudio& caud = fmt.Properties.Get<FCodecTypeFormat::FAudio>();
390     Вызывает SetSamplingRate((int32) caud.SampleRate)
391     Вызывает SetNumberOfChannels((int32) caud.NumChannels)
392     Вызывает SetChannelConfiguration(caud.ChannelConfiguration)
393     Если (caud.ObjectType.IsType<FCodecTypeFormat::FAudio::FMPEGObjectType>())
395       Объявляет — const FCodecTypeFormat::FAudio::FMPEGObjectType& ot(caud.ObjectType.Get<FCodecTypeFormat::FAudio::FMPEGObjectType>());
396       Если (ot.MPEG == 0)
398         Вызывает SetProfile(ot.AudioObjectType)
400       Иначе
402         Вызывает SetProfile(1)
403         Вызывает SetProfileLevel(ot.Layer)
406     Вызывает SetHumanReadableCodecName(fmt.HumanReadableFormatInfo)
407     Выходит из ближайшего цикла или switch — break;
409   Ветка FCodecTypeFormat::EType::Subtitle
411     Вызывает SetStreamType(EStreamType::Subtitle)
412     Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('w','v','t','t'))
414       Вызывает SetCodec(ECodec::WebVTT)
416     Иначе
416       Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('s','t','p','p') || fmt.FourCC == ElectraDecodersUtil::Make4CC('t','t','m','l'))
418         Вызывает SetCodec(ECodec::TTML)
420       Иначе
420         Если (fmt.FourCC == ElectraDecodersUtil::Make4CC('t','x','3','g'))
422           Вызывает SetCodec(ECodec::TX3G)
424         Иначе
426           Вызывает SetCodec(ECodec::OtherSubtitle)
429     Вызывает SetHumanReadableCodecName(fmt.HumanReadableFormatInfo)
430     Выходит из ближайшего цикла или switch — break;
432   Ветка default
434     Записывает в StreamType значение EStreamType::Unsupported
435     Записывает в CodecSpecifier значение CodecOTI
436     Записывает в Codec значение ECodec::Unknown
437     Возвращает false
440 Возвращает true
```

<a id="sym-448046"></a>

## Electra::FStreamCodecInformation::UpdateFromExtraBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 443 · function

```
void Electra::FStreamCodecInformation::UpdateFromExtraBoxes()
```

AST · строки 443–469

```
445 Выбор ветви — switch(GetCodec4CC())
447   Ветка ElectraDecodersUtil::Make4CC('v','p','0','8')
448   Ветка ElectraDecodersUtil::Make4CC('v','p','0','9')
450     Если (Extras.HaveKey(StreamCodecInformationOptions::VPccBox))
452       Вызывает ParseFromRFC6381(CodecSpecifier)
454     Выходит из ближайшего цикла или switch — break;
456   Ветка ElectraDecodersUtil::Make4CC('a','v','0','1')
458     Если (Extras.HaveKey(StreamCodecInformationOptions::AV1cBox))
460       Вызывает ParseFromRFC6381(CodecSpecifier)
462     Выходит из ближайшего цикла или switch — break;
464   Ветка default
466     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-448047"></a>

## Electra::FStreamCodecInformation::GetCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 471 · function

```
FString Electra::FStreamCodecInformation::GetCodecName() const
```

AST · строки 471–517

```
473 Выбор ветви — switch(Codec)
475   Ветка FStreamCodecInformation::ECodec::H264
477     Возвращает FString(TEXT("avc"))
479   Ветка FStreamCodecInformation::ECodec::H265
481     Возвращает FString(TEXT("hevc"))
483   Ветка FStreamCodecInformation::ECodec::AAC
485     Возвращает FString(TEXT("aac"))
487   Ветка FStreamCodecInformation::ECodec::EAC3
489     Возвращает FString(TEXT("eac3"))
491   Ветка FStreamCodecInformation::ECodec::WebVTT
493     Возвращает FString(TEXT("wvtt"))
495   Ветка FStreamCodecInformation::ECodec::TTML
497     Возвращает FString(TEXT("stpp"))
499   Ветка FStreamCodecInformation::ECodec::TX3G
501     Возвращает FString(TEXT("tx3g"))
503   Ветка FStreamCodecInformation::ECodec::OtherSubtitle
505     Возвращает FString(TEXT("subt"))
507   Ветка FStreamCodecInformation::ECodec::Video4CC
508   Ветка FStreamCodecInformation::ECodec::Audio4CC
510     Возвращает Printable4CC(Codec4CC)
512   Ветка default
514     Возвращает FString(TEXT("unknown"))
```

<a id="sym-448048"></a>

## Electra::FStreamCodecInformation::GetHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 519 · function

```
const FString & Electra::FStreamCodecInformation::GetHumanReadableCodecName() const
```

Границы Ctags · строки 519–529

```
521 Если (HumanReadableCodecName.IsEmpty())
523   Если (!TryConstructHumanReadableCodecName())
525     Записывает в HumanReadableCodecName значение CodecSpecifier
528 Возвращает HumanReadableCodecName
```

<a id="sym-448049"></a>

## Electra::FStreamCodecInformation::TryConstructHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 531 · function

```
bool Electra::FStreamCodecInformation::TryConstructHumanReadableCodecName() const
```

AST · строки 531–705

```
533 Выбор ветви — switch(GetCodec())
535   Ветка ECodec::H264
537     Записывает в HumanReadableCodecName значение TEXT("AVC, ")
538     Вызывает HumanReadableCodecName.Append(ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo(ProfileLevel.Profile, ProfileLevel.Level, ProfileLevel.Constraints))
539     Возвращает true
541   Ветка ECodec::H265
543     Записывает в HumanReadableCodecName значение TEXT("HEVC, ")
544     Вызывает HumanReadableCodecName.Append(ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo(ProfileLevel.Profile, ProfileLevel.Level, ProfileLevel.Constraints))
545     Возвращает true
547   Ветка ECodec::Video4CC
549     Выбор ветви — switch(GetCodec4CC())
551       Ветка ElectraDecodersUtil::Make4CC('v','p','0','8')
553         Записывает в HumanReadableCodecName значение TEXT("VP8")
554         Возвращает true
556       Ветка ElectraDecodersUtil::Make4CC('v','p','0','9')
558         Если (ProfileLevel.Level)
560           Записывает в HumanReadableCodecName значение TEXT("VP9, ")
561           Вызывает HumanReadableCodecName.Append(ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo(ProfileLevel.Profile, ProfileLevel.Level))
563         Иначе
565           Записывает в HumanReadableCodecName значение TEXT("VP9")
567         Возвращает true
569       Ветка ElectraDecodersUtil::Make4CC('a','v','0','1')
571         Записывает в HumanReadableCodecName значение TEXT("AV1, ")
572         Вызывает HumanReadableCodecName.Append(ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo(ProfileLevel.Profile, ProfileLevel.Level))
573         Возвращает true
576       Ветка ElectraDecodersUtil::Make4CC('a','p','c','h')
578         Записывает в HumanReadableCodecName значение TEXT("Apple ProRes 422 High Quality")
579         Возвращает true
581       Ветка ElectraDecodersUtil::Make4CC('a','p','c','n')
583         Записывает в HumanReadableCodecName значение TEXT("Apple ProRes 422 Standard Definition")
584         Возвращает true
586       Ветка ElectraDecodersUtil::Make4CC('a','p','c','s')
588         Записывает в HumanReadableCodecName значение TEXT("Apple ProRes 422 LT")
589         Возвращает true
591       Ветка ElectraDecodersUtil::Make4CC('a','p','c','o')
593         Записывает в HumanReadableCodecName значение TEXT("Apple ProRes 422 Proxy")
594         Возвращает true
596       Ветка ElectraDecodersUtil::Make4CC('a','p','4','h')
598         Записывает в HumanReadableCodecName значение TEXT("Apple ProRes 4444")
599         Возвращает true
602       Ветка ElectraDecodersUtil::Make4CC('H','a','p','1')
604         Записывает в HumanReadableCodecName значение TEXT("Hap")
605         Возвращает true
607       Ветка ElectraDecodersUtil::Make4CC('H','a','p','5')
609         Записывает в HumanReadableCodecName значение TEXT("Hap Alpha")
610         Возвращает true
612       Ветка ElectraDecodersUtil::Make4CC('H','a','p','Y')
614         Записывает в HumanReadableCodecName значение TEXT("Hap Q")
615         Возвращает true
617       Ветка ElectraDecodersUtil::Make4CC('H','a','p','M')
619         Записывает в HumanReadableCodecName значение TEXT("Hap Q Alpha")
620         Возвращает true
622       Ветка ElectraDecodersUtil::Make4CC('H','a','p','7')
624         Записывает в HumanReadableCodecName значение TEXT("Hap R")
625         Возвращает true
627       Ветка ElectraDecodersUtil::Make4CC('H','a','p','H')
629         Записывает в HumanReadableCodecName значение TEXT("Hap HDR")
630         Возвращает true
633       Ветка ElectraDecodersUtil::Make4CC('A','V','d','h')
635         Записывает в HumanReadableCodecName значение TEXT("Avid DNxHD")
636         Возвращает true
639       Ветка ElectraDecodersUtil::Make4CC('a','p','v','1')
641         Записывает в HumanReadableCodecName значение TEXT("Advanced Professional Video (APV)")
642         Возвращает true
645     Записывает в HumanReadableCodecName значение Printable4CC(GetCodec4CC())
646     Возвращает true
648   Ветка ECodec::AAC
650     Записывает в HumanReadableCodecName значение TEXT("MPEG AAC")
651     Возвращает true
653   Ветка ECodec::EAC3
655     Записывает в HumanReadableCodecName значение TEXT("Dolby Digital")
656     Возвращает true
658   Ветка ECodec::Audio4CC
660     Выбор ветви — switch(GetCodec4CC())
662       Ветка ElectraDecodersUtil::Make4CC('O','p','u','s')
664         Записывает в HumanReadableCodecName значение TEXT("Opus")
665         Возвращает true
667       Ветка ElectraDecodersUtil::Make4CC('f','L','a','C')
669         Записывает в HumanReadableCodecName значение TEXT("Free Lossless Audio Codec (FLAC)")
670         Возвращает true
672       Ветка ElectraDecodersUtil::Make4CC('m','p','g','a')
674         Если (GetProfileLevel())
676           Записывает в HumanReadableCodecName значение FString::Printf(TEXT("MPEG%d Layer %d"), GetProfile(), GetProfileLevel())
678         Иначе
680           Записывает в HumanReadableCodecName значение FString::Printf(TEXT("MPEG%d audio"), GetProfile())
682         Возвращает true
685     Записывает в HumanReadableCodecName значение Printable4CC(GetCodec4CC())
686     Возвращает true
688   Ветка ECodec::WebVTT
690     Записывает в HumanReadableCodecName значение TEXT("WebVTT")
691     Возвращает true
693   Ветка ECodec::TTML
695     Записывает в HumanReadableCodecName значение TEXT("TTML")
696     Возвращает true
698   Ветка ECodec::TX3G
700     Записывает в HumanReadableCodecName значение TEXT("SRT/TX3G")
701     Возвращает true
704 Возвращает false
```

<a id="sym-448050"></a>

## Electra::FCodecSelectionPriorities::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 710 · function

```
bool Electra::FCodecSelectionPriorities::Initialize(const FString & ConfigurationString)
```

AST · строки 710–719

```
712 Вызывает ClassPriorities.Empty()
713 Если (ConfigurationString.Len() && !ParseInternal(ConfigurationString))
715   Вызывает ClassPriorities.Empty()
716   Возвращает false
718 Возвращает true
```

<a id="sym-448051"></a>

## Electra::FCodecSelectionPriorities::ParseInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 720 · function

```
bool Electra::FCodecSelectionPriorities::ParseInternal(const FString & ConfigurationString)
```

AST · строки 720–847

```
722 Объявляет — auto SkipWhiteSpaces = [](StringHelpers::FStringIterator& it) -> void { while(it && TChar<TCHAR>::IsWhitespace(*it)) { ++it; } };
730 Объявляет — auto ParsePriority = [](int32& OutPrio, StringHelpers::FStringIterator& it, bool bInClass) -> bool { int64 Prio = 0; bool bEmpty = true; while(it && TChar<TCHAR>::IsDigit(*it)) { bEmpty = false; Prio *= 10; Prio += *it - TCHAR('0'); ++it; } while(it && TChar<TCHAR>::IsWhitespace(*it)) { ++it; } // Did we end the priority properly? if (!bEmpty && (!it || *it == TCHAR(',') || (bInClass && *it == TCHAR('{')))) { OutPrio = Prio; return true; } // Unexpected next character. Fail! return false; };
755 Объявляет — const TCHAR* const CommaDelimiter = TEXT(",");
756 Объявляет — StringHelpers::FStringIterator it(ConfigurationString);
757 Цикл с условием — while(it)
759   Объявляет — FClassPriority ClassPriority;
760   Вызывает SkipWhiteSpaces(it)
761   Цикл с условием — while(it && *it != TCHAR('=') && *it != TCHAR('{') && *it != TCHAR(','))
763     Обновляет ClassPriority.Prefix операцией += с *it++
765   Если (ClassPriority.Prefix.Len() == 0)
767     Возвращает false
771   Если (it && *it == TCHAR('='))
774     Операция — ++it
775     Если (!ParsePriority(ClassPriority.Priority, it, true))
777       Возвращает false
781   Иначе
781     Если (!it || *it != TCHAR('{'))
783       Возвращает false
786   Если (it && *it == TCHAR('{'))
788     Объявляет — int32 GroupStart = it.GetIndex();
790     Цикл с условием — while(it && *it != TCHAR('}'))
792       Операция — ++it
794     Если (!it || *it != TCHAR('}'))
796       Возвращает false
798     Операция — ++it
799     Объявляет — FString Group = ConfigurationString.Mid(GroupStart+1, it.GetIndex()-GroupStart-2);
800     Объявляет — TArray<FString> StreamPriorities;
801     Вызывает Group.ParseIntoArray(StreamPriorities, CommaDelimiter, true)
802     Если (StreamPriorities.Num() == 0)
804       Возвращает false
806     Перебор — for(auto &sp : StreamPriorities)
808       Объявляет — FStreamPriority StreamPriority;
809       Объявляет — StringHelpers::FStringIterator spIt(sp);
810       Цикл с условием — while(spIt)
812         Вызывает SkipWhiteSpaces(spIt)
813         Цикл с условием — while(spIt && *spIt != TCHAR('=') && *spIt != TCHAR('{') && *spIt != TCHAR(','))
815           Обновляет StreamPriority.Prefix операцией += с *spIt++
817         Если (StreamPriority.Prefix.Len() == 0)
819           Возвращает false
821         Если (spIt && *spIt == TCHAR('='))
823           Операция — ++spIt
824           Если (!ParsePriority(StreamPriority.Priority, spIt, false))
826             Возвращает false
829         Иначе
831           Возвращает false
834       Вызывает ClassPriority.StreamPriorities.Emplace(MoveTemp(StreamPriority))
838   Вызывает SkipWhiteSpaces(it)
839   Если (it && *it != TCHAR(','))
841     Возвращает false
843   Операция — ++it
844   Вызывает ClassPriorities.Emplace(MoveTemp(ClassPriority))
846 Возвращает true
```

<a id="sym-448052"></a>

## Electra::FCodecSelectionPriorities::ParseInternal::__anonb5bf8a900402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 723 · function

```
void Electra::FCodecSelectionPriorities::ParseInternal::__anonb5bf8a900402(StringHelpers::FStringIterator& it)
```

Лямбда AST · строки 723–728

```
722 Захват лямбды — []
724 Цикл с условием — while(it && TChar<TCHAR>::IsWhitespace(*it))
726   Операция — ++it
```

<a id="sym-448053"></a>

## Electra::FCodecSelectionPriorities::ParseInternal::__anonb5bf8a900502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 731 · function

```
bool Electra::FCodecSelectionPriorities::ParseInternal::__anonb5bf8a900502(int32& OutPrio, StringHelpers::FStringIterator& it, bool bInClass)
```

Лямбда AST · строки 731–753

```
730 Захват лямбды — []
732 Объявляет — int64 Prio = 0;
733 Объявляет — bool bEmpty = true;
734 Цикл с условием — while(it && TChar<TCHAR>::IsDigit(*it))
736   Записывает в bEmpty значение false
737   Обновляет Prio операцией *= с 10
738   Обновляет Prio операцией += с *it - TCHAR('0')
739   Операция — ++it
741 Цикл с условием — while(it && TChar<TCHAR>::IsWhitespace(*it))
743   Операция — ++it
746 Если (!bEmpty && (!it || *it == TCHAR(',') || (bInClass && *it == TCHAR('{'))))
748   Записывает в OutPrio значение Prio
749   Возвращает true
752 Возвращает false
```

<a id="sym-448054"></a>

## Electra::FCodecSelectionPriorities::GetClassPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 849 · function

```
int32 Electra::FCodecSelectionPriorities::GetClassPriority(const FString & CodecSpecifierRFC6381) const
```

AST · строки 849–865

```
852 Если (!ClassPriorities.Num())
854   Возвращает 0
857 Перебор — for(auto &CodecClass : ClassPriorities)
859   Если (CodecSpecifierRFC6381.StartsWith(CodecClass.Prefix, ESearchCase::IgnoreCase))
861     Возвращает CodecClass.Priority
864 Возвращает -1
```

<a id="sym-448055"></a>

## Electra::FCodecSelectionPriorities::GetStreamPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.cpp, строка 867 · function

```
int32 Electra::FCodecSelectionPriorities::GetStreamPriority(const FString & CodecSpecifierRFC6381) const
```

AST · строки 867–883

```
869 Перебор — for(auto &CodecClass : ClassPriorities)
871   Если (CodecSpecifierRFC6381.StartsWith(CodecClass.Prefix, ESearchCase::IgnoreCase))
873     Перебор — for(auto &CodecStream : CodecClass.StreamPriorities)
875       Если (CodecSpecifierRFC6381.StartsWith(CodecStream.Prefix, ESearchCase::IgnoreCase))
877         Возвращает CodecStream.Priority
882 Возвращает -1
```

<a id="sym-448056"></a>

## Electra::GetStreamTypeName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 24 · function

```
const TCHAR * Electra::GetStreamTypeName(EStreamType StreamType)
```

AST · строки 24–38

```
26 Выбор ветви — switch(StreamType)
28   Ветка EStreamType::Video
29     Возвращает TEXT("Video")
30   Ветка EStreamType::Audio
31     Возвращает TEXT("Audio")
32   Ветка EStreamType::Subtitle
33     Возвращает TEXT("Subtitle")
34   Ветка EStreamType::Unsupported
35     Возвращает TEXT("Unsupported")
37 Возвращает TEXT("n/a")
```

<a id="sym-448057"></a>

## Electra::StreamTypeToArrayIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 40 · function

```
int32 Electra::StreamTypeToArrayIndex(EStreamType StreamType)
```

AST · строки 40–45

```
42 Возвращает StreamType == EStreamType::Video ? 0 : StreamType == EStreamType::Audio ? 1 : StreamType == EStreamType::Subtitle ? 2 : 3
```

<a id="sym-448058"></a>

## Electra::StreamTypeToArrayIndex0

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 47 · function

```
int32 Electra::StreamTypeToArrayIndex0(EStreamType StreamType)
```

AST · строки 47–51

```
49 Вызывает check(StreamType != EStreamType::Unsupported)
50 Возвращает StreamType == EStreamType::Audio ? 1 : StreamType == EStreamType::Subtitle ? 2 : 0
```

<a id="sym-448059"></a>

## Electra::StreamArrayIndexToType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 53 · function

```
EStreamType Electra::StreamArrayIndexToType(int32 InIndex)
```

AST · строки 53–58

```
55 Возвращает InIndex == 0 ? EStreamType::Video : InIndex == 1 ? EStreamType::Audio : InIndex == 2 ? EStreamType::Subtitle : EStreamType::Unsupported
```

<a id="sym-448060"></a>

## Electra::FStreamCodecInformation::FStreamCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 63 · function

```
Electra::FStreamCodecInformation::FStreamCodecInformation()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Clear()
```

<a id="sym-448061"></a>

## Electra::FStreamCodecInformation::FStreamCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 67 · prototype

```
Electra::FStreamCodecInformation::FStreamCodecInformation(const FCodecTypeFormat & InFromCodecTypeFormat)
```

[Разбор связанной реализации](symbols-0449.md#sym-448040)

<a id="sym-448062"></a>

## Electra::FStreamCodecInformation::ToCodecTypeFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 68 · prototype

```
FCodecTypeFormat Electra::FStreamCodecInformation::ToCodecTypeFormat() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448038)

<a id="sym-448063"></a>

## Electra::FStreamCodecInformation::GetStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 90 · function

```
EStreamType Electra::FStreamCodecInformation::GetStreamType() const
```

AST · строки 90–93

```
92 Возвращает StreamType
```

<a id="sym-448064"></a>

## Electra::FStreamCodecInformation::SetMimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 95 · function

```
void Electra::FStreamCodecInformation::SetMimeType(const FString & InMimeType)
```

Выполняет присваивание MimeType из InMimeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в MimeType значение InMimeType
```

<a id="sym-448065"></a>

## Electra::FStreamCodecInformation::GetMimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 99 · prototype

```
FString Electra::FStreamCodecInformation::GetMimeType() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448042)

<a id="sym-448066"></a>

## Electra::FStreamCodecInformation::GetMimeTypeWithCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 100 · prototype

```
FString Electra::FStreamCodecInformation::GetMimeTypeWithCodec() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448043)

<a id="sym-448067"></a>

## Electra::FStreamCodecInformation::GetMimeTypeWithCodecAndFeatures

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 101 · prototype

```
FString Electra::FStreamCodecInformation::GetMimeTypeWithCodecAndFeatures() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448044)

<a id="sym-448068"></a>

## Electra::FStreamCodecInformation::ParseFromRFC6381

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 103 · prototype

```
bool Electra::FStreamCodecInformation::ParseFromRFC6381(const FString & CodecOTI)
```

[Разбор связанной реализации](symbols-0449.md#sym-448045)

<a id="sym-448069"></a>

## Electra::FStreamCodecInformation::SetStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 105 · function

```
void Electra::FStreamCodecInformation::SetStreamType(EStreamType InStreamType)
```

Выполняет присваивание StreamType из InStreamType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в StreamType значение InStreamType
```

<a id="sym-448070"></a>

## Electra::FStreamCodecInformation::GetCodec4CC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 110 · function

```
uint32 Electra::FStreamCodecInformation::GetCodec4CC() const
```

AST · строки 110–113

```
112 Возвращает Codec4CC
```

<a id="sym-448071"></a>

## Electra::FStreamCodecInformation::SetCodec4CC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 115 · function

```
void Electra::FStreamCodecInformation::SetCodec4CC(uint32 In4CC)
```

AST · строки 115–119

```
117 Записывает в Codec4CC значение In4CC
118 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448072"></a>

## Electra::FStreamCodecInformation::GetCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 121 · function

```
ECodec Electra::FStreamCodecInformation::GetCodec() const
```

AST · строки 121–124

```
123 Возвращает Codec
```

<a id="sym-448073"></a>

## Electra::FStreamCodecInformation::SetCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 126 · function

```
void Electra::FStreamCodecInformation::SetCodec(ECodec InCodec)
```

AST · строки 126–130

```
128 Записывает в Codec значение InCodec
129 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448074"></a>

## Electra::FStreamCodecInformation::GetCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 132 · prototype

```
FString Electra::FStreamCodecInformation::GetCodecName() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448047)

<a id="sym-448075"></a>

## Electra::FStreamCodecInformation::UpdateFromExtraBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 134 · prototype

```
void Electra::FStreamCodecInformation::UpdateFromExtraBoxes()
```

[Разбор связанной реализации](symbols-0449.md#sym-448046)

<a id="sym-448076"></a>

## Electra::FStreamCodecInformation::IsVideoCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 136 · function

```
bool Electra::FStreamCodecInformation::IsVideoCodec() const
```

AST · строки 136–147

```
138 Выбор ветви — switch(GetCodec())
140   Ветка ECodec::H264
141   Ветка ECodec::H265
142   Ветка ECodec::Video4CC
143     Возвращает true
144   Ветка default
145     Возвращает false
```

<a id="sym-448077"></a>

## Electra::FStreamCodecInformation::IsAudioCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 149 · function

```
bool Electra::FStreamCodecInformation::IsAudioCodec() const
```

AST · строки 149–161

```
151 Выбор ветви — switch(GetCodec())
153   Ветка ECodec::AAC
154   Ветка ECodec::EAC3
155   Ветка ECodec::AC3
156   Ветка ECodec::Audio4CC
157     Возвращает true
158   Ветка default
159     Возвращает false
```

<a id="sym-448078"></a>

## Electra::FStreamCodecInformation::IsSubtitleCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 163 · function

```
bool Electra::FStreamCodecInformation::IsSubtitleCodec() const
```

AST · строки 163–175

```
165 Выбор ветви — switch(GetCodec())
167   Ветка ECodec::WebVTT
168   Ветка ECodec::TTML
169   Ветка ECodec::TX3G
170   Ветка ECodec::OtherSubtitle
171     Возвращает true
172   Ветка default
173     Возвращает false
```

<a id="sym-448079"></a>

## Electra::FStreamCodecInformation::IsCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 177 · function

```
bool Electra::FStreamCodecInformation::IsCodec(EStreamType InType) const
```

AST · строки 177–195

```
179 Выбор ветви — switch(InType)
181   Ветка EStreamType::Video
183     Возвращает IsVideoCodec()
185   Ветка EStreamType::Audio
187     Возвращает IsAudioCodec()
189   Ветка EStreamType::Subtitle
191     Возвращает IsSubtitleCodec()
194 Возвращает false
```

<a id="sym-448080"></a>

## Electra::FStreamCodecInformation::GetCodecSpecifierRFC6381

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 197 · function

```
const FString & Electra::FStreamCodecInformation::GetCodecSpecifierRFC6381() const
```

Границы Ctags · строки 197–200

```
199 Возвращает CodecSpecifier
```

<a id="sym-448081"></a>

## Electra::FStreamCodecInformation::SetCodecSpecifierRFC6381

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 202 · function

```
void Electra::FStreamCodecInformation::SetCodecSpecifierRFC6381(const FString & InCodecSpecifier)
```

AST · строки 202–206

```
204 Записывает в CodecSpecifier значение InCodecSpecifier
205 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448082"></a>

## Electra::FStreamCodecInformation::GetHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 208 · prototype

```
const FString & Electra::FStreamCodecInformation::GetHumanReadableCodecName() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448048)

<a id="sym-448083"></a>

## Electra::FStreamCodecInformation::SetHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 210 · function

```
void Electra::FStreamCodecInformation::SetHumanReadableCodecName(const FString & InHumanReadableCodecName)
```

Выполняет присваивание HumanReadableCodecName из InHumanReadableCodecName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в HumanReadableCodecName значение InHumanReadableCodecName
```

<a id="sym-448084"></a>

## Electra::FStreamCodecInformation::FResolution::FResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 217 · function

```
Electra::FStreamCodecInformation::FResolution::FResolution(int32 w=0,int32 h=0)
```

AST · строки 217–221

```
218 Инициализирует — : Width(w) , Height(h)
220 Пустое тело функции.
```

<a id="sym-448085"></a>

## Electra::FStreamCodecInformation::FResolution::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 222 · function

```
void Electra::FStreamCodecInformation::FResolution::Clear()
```

AST · строки 222–225

```
224 Записывает в Width значение Height = 0
```

<a id="sym-448086"></a>

## Electra::FStreamCodecInformation::FResolution::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 226 · function

```
bool Electra::FStreamCodecInformation::FResolution::IsSet() const
```

AST · строки 226–229

```
228 Возвращает Width != 0 || Height != 0
```

<a id="sym-448087"></a>

## Electra::FStreamCodecInformation::FResolution::ExceedsLimit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 230 · function

```
bool Electra::FStreamCodecInformation::FResolution::ExceedsLimit(int32 LimitWidth,int32 LimitHeight) const
```

AST · строки 230–241

```
232 Если (LimitWidth && Width > LimitWidth)
234   Возвращает true
236 Если (LimitHeight && Height > LimitHeight)
238   Возвращает true
240 Возвращает false
```

<a id="sym-448088"></a>

## Electra::FStreamCodecInformation::FResolution::ExceedsLimit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 242 · function

```
bool Electra::FStreamCodecInformation::FResolution::ExceedsLimit(const FResolution & Limit) const
```

Возвращает результат ExceedsLimit с аргументами Limit.Width, Limit.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает ExceedsLimit(Limit.Width, Limit.Height)
```

<a id="sym-448089"></a>

## Electra::FStreamCodecInformation::FResolution::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 247 · function

```
bool Electra::FStreamCodecInformation::FResolution::operator ==(const FResolution & rhs) const
```

AST · строки 247–250

```
249 Возвращает Width == rhs.Width && Height == rhs.Height
```

<a id="sym-448090"></a>

## Electra::FStreamCodecInformation::FResolution::operator !=

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 252 · function

```
bool Electra::FStreamCodecInformation::FResolution::operator !=(const FResolution & rhs) const
```

AST · строки 252–255

```
254 Возвращает !(*this == rhs)
```

<a id="sym-448091"></a>

## Electra::FStreamCodecInformation::GetResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 261 · function

```
const FResolution & Electra::FStreamCodecInformation::GetResolution() const
```

Границы Ctags · строки 261–264

```
263 Возвращает Resolution
```

<a id="sym-448092"></a>

## Electra::FStreamCodecInformation::SetResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 266 · function

```
void Electra::FStreamCodecInformation::SetResolution(const FResolution & InResolution)
```

AST · строки 266–270

```
268 Записывает в Resolution значение InResolution
269 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448093"></a>

## Electra::FStreamCodecInformation::FTranslation::FTranslation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 275 · function

```
Electra::FStreamCodecInformation::FTranslation::FTranslation(int32 x=0,int32 y=0)
```

AST · строки 275–279

```
276 Инициализирует — : Left(x) , Top(y)
278 Пустое тело функции.
```

<a id="sym-448094"></a>

## Electra::FStreamCodecInformation::FTranslation::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 280 · function

```
void Electra::FStreamCodecInformation::FTranslation::Clear()
```

AST · строки 280–283

```
282 Записывает в Left значение Top = 0
```

<a id="sym-448095"></a>

## Electra::FStreamCodecInformation::FTranslation::GetX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 284 · function

```
int32 Electra::FStreamCodecInformation::FTranslation::GetX() const
```

AST · строки 284–287

```
286 Возвращает Left
```

<a id="sym-448096"></a>

## Electra::FStreamCodecInformation::FTranslation::GetY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 288 · function

```
int32 Electra::FStreamCodecInformation::FTranslation::GetY() const
```

AST · строки 288–291

```
290 Возвращает Top
```

<a id="sym-448097"></a>

## Electra::FStreamCodecInformation::FTranslation::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 293 · function

```
bool Electra::FStreamCodecInformation::FTranslation::operator ==(const FTranslation & rhs) const
```

AST · строки 293–296

```
295 Возвращает Left == rhs.Left && Top == rhs.Top
```

<a id="sym-448098"></a>

## Electra::FStreamCodecInformation::FTranslation::operator !=

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 298 · function

```
bool Electra::FStreamCodecInformation::FTranslation::operator !=(const FTranslation & rhs) const
```

AST · строки 298–301

```
300 Возвращает !(*this == rhs)
```

<a id="sym-448099"></a>

## Electra::FStreamCodecInformation::GetTranslation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 307 · function

```
const FTranslation & Electra::FStreamCodecInformation::GetTranslation() const
```

Границы Ctags · строки 307–310

```
309 Возвращает Translation
```

<a id="sym-448100"></a>

## Electra::FStreamCodecInformation::SetTranslation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 312 · function

```
void Electra::FStreamCodecInformation::SetTranslation(const FTranslation & InTranslation)
```

Выполняет присваивание Translation из InTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в Translation значение InTranslation
```

<a id="sym-448101"></a>

## Electra::FStreamCodecInformation::FAspectRatio::FAspectRatio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 320 · function

```
Electra::FStreamCodecInformation::FAspectRatio::FAspectRatio(int32 w=0,int32 h=0)
```

AST · строки 320–324

```
321 Инициализирует — : Width(w) , Height(h)
323 Пустое тело функции.
```

<a id="sym-448102"></a>

## Electra::FStreamCodecInformation::FAspectRatio::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 325 · function

```
void Electra::FStreamCodecInformation::FAspectRatio::Clear()
```

AST · строки 325–328

```
327 Записывает в Width значение Height = 0
```

<a id="sym-448103"></a>

## Electra::FStreamCodecInformation::FAspectRatio::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 329 · function

```
bool Electra::FStreamCodecInformation::FAspectRatio::IsSet() const
```

AST · строки 329–332

```
331 Возвращает Width != 0 || Height != 0
```

<a id="sym-448104"></a>

## Electra::FStreamCodecInformation::FAspectRatio::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 334 · function

```
bool Electra::FStreamCodecInformation::FAspectRatio::operator ==(const FAspectRatio & rhs) const
```

AST · строки 334–337

```
336 Возвращает Width == rhs.Width && Height == rhs.Height
```

<a id="sym-448105"></a>

## Electra::FStreamCodecInformation::FAspectRatio::operator !=

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 339 · function

```
bool Electra::FStreamCodecInformation::FAspectRatio::operator !=(const FAspectRatio & rhs) const
```

AST · строки 339–342

```
341 Возвращает !(*this == rhs)
```

<a id="sym-448106"></a>

## Electra::FStreamCodecInformation::FCrop::FCrop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 350 · function

```
Electra::FStreamCodecInformation::FCrop::FCrop(int32 InLeft=0,int32 InTop=0,int32 InRight=0,int32 InBottom=0)
```

AST · строки 350–356

```
351 Инициализирует — : Left(InLeft) , Top(InTop) , Right(InRight) , Bottom(InBottom)
355 Пустое тело функции.
```

<a id="sym-448107"></a>

## Electra::FStreamCodecInformation::FCrop::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 358 · function

```
void Electra::FStreamCodecInformation::FCrop::Clear()
```

AST · строки 358–361

```
360 Записывает в Left значение Top = Right = Bottom = 0
```

<a id="sym-448108"></a>

## Electra::FStreamCodecInformation::FCrop::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 363 · function

```
bool Electra::FStreamCodecInformation::FCrop::operator ==(const FCrop & rhs) const
```

AST · строки 363–366

```
365 Возвращает Left == rhs.Left && Top == rhs.Top && Right == rhs.Right && Bottom == rhs.Bottom
```

<a id="sym-448109"></a>

## Electra::FStreamCodecInformation::FCrop::operator !=

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 368 · function

```
bool Electra::FStreamCodecInformation::FCrop::operator !=(const FCrop & rhs) const
```

AST · строки 368–371

```
370 Возвращает !(*this == rhs)
```

<a id="sym-448110"></a>

## Electra::FStreamCodecInformation::GetCrop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 379 · function

```
const FCrop & Electra::FStreamCodecInformation::GetCrop() const
```

Границы Ctags · строки 379–382

```
381 Возвращает Crop
```

<a id="sym-448111"></a>

## Electra::FStreamCodecInformation::SetCrop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 384 · function

```
void Electra::FStreamCodecInformation::SetCrop(const FCrop & InCrop)
```

Выполняет присваивание Crop из InCrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в Crop значение InCrop
```

<a id="sym-448112"></a>

## Electra::FStreamCodecInformation::GetAspectRatio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 389 · function

```
const FAspectRatio & Electra::FStreamCodecInformation::GetAspectRatio() const
```

Границы Ctags · строки 389–392

```
391 Возвращает AspectRatio
```

<a id="sym-448113"></a>

## Electra::FStreamCodecInformation::SetAspectRatio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 394 · function

```
void Electra::FStreamCodecInformation::SetAspectRatio(const FAspectRatio & InAspectRatio)
```

Выполняет присваивание AspectRatio из InAspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в AspectRatio значение InAspectRatio
```

<a id="sym-448114"></a>

## Electra::FStreamCodecInformation::GetFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 399 · function

```
const FTimeFraction & Electra::FStreamCodecInformation::GetFrameRate() const
```

Границы Ctags · строки 399–402

```
401 Возвращает FrameRate
```

<a id="sym-448115"></a>

## Electra::FStreamCodecInformation::SetFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 404 · function

```
void Electra::FStreamCodecInformation::SetFrameRate(const FTimeFraction & InFrameRate)
```

AST · строки 404–411

```
407 Если (InFrameRate.IsValid() && InFrameRate.GetAsDouble() <= 120.5)
409   Записывает в FrameRate значение InFrameRate
```

<a id="sym-448116"></a>

## Electra::FStreamCodecInformation::SetProfileSpace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 413 · function

```
void Electra::FStreamCodecInformation::SetProfileSpace(int32 InProfileSpace)
```

AST · строки 413–417

```
415 Записывает в ProfileLevel.ProfileSpace значение InProfileSpace
416 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448117"></a>

## Electra::FStreamCodecInformation::GetProfileSpace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 419 · function

```
int32 Electra::FStreamCodecInformation::GetProfileSpace() const
```

AST · строки 419–422

```
421 Возвращает ProfileLevel.ProfileSpace
```

<a id="sym-448118"></a>

## Electra::FStreamCodecInformation::SetProfile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 424 · function

```
void Electra::FStreamCodecInformation::SetProfile(int32 InProfile)
```

AST · строки 424–428

```
426 Записывает в ProfileLevel.Profile значение InProfile
427 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448119"></a>

## Electra::FStreamCodecInformation::GetProfile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 430 · function

```
int32 Electra::FStreamCodecInformation::GetProfile() const
```

AST · строки 430–433

```
432 Возвращает ProfileLevel.Profile
```

<a id="sym-448120"></a>

## Electra::FStreamCodecInformation::SetProfileLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 435 · function

```
void Electra::FStreamCodecInformation::SetProfileLevel(int32 InLevel)
```

AST · строки 435–439

```
437 Записывает в ProfileLevel.Level значение InLevel
438 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448121"></a>

## Electra::FStreamCodecInformation::GetProfileLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 441 · function

```
int32 Electra::FStreamCodecInformation::GetProfileLevel() const
```

AST · строки 441–444

```
443 Возвращает ProfileLevel.Level
```

<a id="sym-448122"></a>

## Electra::FStreamCodecInformation::SetProfileCompatibilityFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 446 · function

```
void Electra::FStreamCodecInformation::SetProfileCompatibilityFlags(uint32 InCompatibilityFlags)
```

AST · строки 446–450

```
448 Записывает в ProfileLevel.CompatibilityFlags значение InCompatibilityFlags
449 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448123"></a>

## Electra::FStreamCodecInformation::GetProfileCompatibilityFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 452 · function

```
uint32 Electra::FStreamCodecInformation::GetProfileCompatibilityFlags() const
```

AST · строки 452–455

```
454 Возвращает ProfileLevel.CompatibilityFlags
```

<a id="sym-448124"></a>

## Electra::FStreamCodecInformation::SetProfileConstraints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 457 · function

```
void Electra::FStreamCodecInformation::SetProfileConstraints(uint64 InConstraints)
```

AST · строки 457–461

```
459 Записывает в ProfileLevel.Constraints значение InConstraints
460 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448125"></a>

## Electra::FStreamCodecInformation::GetProfileConstraints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 463 · function

```
uint64 Electra::FStreamCodecInformation::GetProfileConstraints() const
```

AST · строки 463–466

```
465 Возвращает ProfileLevel.Constraints
```

<a id="sym-448126"></a>

## Electra::FStreamCodecInformation::SetProfileTier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 468 · function

```
void Electra::FStreamCodecInformation::SetProfileTier(int32 InTier)
```

AST · строки 468–472

```
470 Записывает в ProfileLevel.Tier значение InTier
471 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448127"></a>

## Electra::FStreamCodecInformation::GetProfileTier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 474 · function

```
int32 Electra::FStreamCodecInformation::GetProfileTier() const
```

AST · строки 474–477

```
476 Возвращает ProfileLevel.Tier
```

<a id="sym-448128"></a>

## Electra::FStreamCodecInformation::SetSamplingRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 479 · function

```
void Electra::FStreamCodecInformation::SetSamplingRate(int32 InSamplingRate)
```

AST · строки 479–483

```
481 Записывает в SampleRate значение InSamplingRate
482 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448129"></a>

## Electra::FStreamCodecInformation::GetSamplingRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 485 · function

```
int32 Electra::FStreamCodecInformation::GetSamplingRate() const
```

AST · строки 485–488

```
487 Возвращает SampleRate
```

<a id="sym-448130"></a>

## Electra::FStreamCodecInformation::SetNumberOfChannels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 490 · function

```
void Electra::FStreamCodecInformation::SetNumberOfChannels(int32 InNumberOfChannels)
```

AST · строки 490–494

```
492 Записывает в NumChannels значение InNumberOfChannels
493 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448131"></a>

## Electra::FStreamCodecInformation::GetNumberOfChannels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 496 · function

```
int32 Electra::FStreamCodecInformation::GetNumberOfChannels() const
```

AST · строки 496–499

```
498 Возвращает NumChannels
```

<a id="sym-448132"></a>

## Electra::FStreamCodecInformation::SetChannelConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 501 · function

```
void Electra::FStreamCodecInformation::SetChannelConfiguration(uint32 InChannelConfiguration)
```

AST · строки 501–505

```
503 Записывает в ChannelConfiguration значение InChannelConfiguration
504 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448133"></a>

## Electra::FStreamCodecInformation::GetChannelConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 507 · function

```
uint32 Electra::FStreamCodecInformation::GetChannelConfiguration() const
```

AST · строки 507–510

```
509 Возвращает ChannelConfiguration
```

<a id="sym-448134"></a>

## Electra::FStreamCodecInformation::SetAudioDecodingComplexity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 512 · function

```
void Electra::FStreamCodecInformation::SetAudioDecodingComplexity(int InAudioDecodingComplexity)
```

AST · строки 512–516

```
514 Записывает в AudioDecodingComplexity значение InAudioDecodingComplexity
515 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448135"></a>

## Electra::FStreamCodecInformation::GetAudioDecodingComplexity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 518 · function

```
int32 Electra::FStreamCodecInformation::GetAudioDecodingComplexity() const
```

AST · строки 518–521

```
520 Возвращает AudioDecodingComplexity
```

<a id="sym-448136"></a>

## Electra::FStreamCodecInformation::SetAudioAccessibility

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 523 · function

```
void Electra::FStreamCodecInformation::SetAudioAccessibility(int32 InAudioAccessibility)
```

AST · строки 523–527

```
525 Записывает в AudioAccessibility значение InAudioAccessibility
526 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448137"></a>

## Electra::FStreamCodecInformation::GetAudioAccessibility

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 529 · function

```
int32 Electra::FStreamCodecInformation::GetAudioAccessibility() const
```

AST · строки 529–532

```
531 Возвращает AudioAccessibility
```

<a id="sym-448138"></a>

## Electra::FStreamCodecInformation::SetNumberOfAudioObjects

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 534 · function

```
void Electra::FStreamCodecInformation::SetNumberOfAudioObjects(int32 InNumberOfAudioObjects)
```

AST · строки 534–538

```
536 Записывает в NumberOfAudioObjects значение InNumberOfAudioObjects
537 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448139"></a>

## Electra::FStreamCodecInformation::GetNumberOfAudioObjects

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 540 · function

```
int32 Electra::FStreamCodecInformation::GetNumberOfAudioObjects() const
```

AST · строки 540–543

```
542 Возвращает NumberOfAudioObjects
```

<a id="sym-448140"></a>

## Electra::FStreamCodecInformation::SetStreamLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 545 · function

```
void Electra::FStreamCodecInformation::SetStreamLanguageTag(const BCP47::FLanguageTag & InStreamLanguageTag)
```

Выполняет присваивание StreamLanguageTag из InStreamLanguageTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 545–548

```
547 Записывает в StreamLanguageTag значение InStreamLanguageTag
```

<a id="sym-448141"></a>

## Electra::FStreamCodecInformation::SetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 550 · function

```
void Electra::FStreamCodecInformation::SetCodecSpecificData(const TArray<uint8> & InCSD)
```

Выполняет присваивание CSD из InCSD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–553

```
552 Записывает в CSD значение InCSD
```

<a id="sym-448142"></a>

## Electra::FStreamCodecInformation::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 555 · function

```
const TArray<uint8> & Electra::FStreamCodecInformation::GetCodecSpecificData() const
```

Границы Ctags · строки 555–558

```
557 Возвращает CSD
```

<a id="sym-448143"></a>

## Electra::FStreamCodecInformation::SetDecoderConfigRecord

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 560 · function

```
void Electra::FStreamCodecInformation::SetDecoderConfigRecord(const TArray<uint8> & InDCR)
```

Выполняет присваивание DCR из InDCR. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в DCR значение InDCR
```

<a id="sym-448144"></a>

## Electra::FStreamCodecInformation::GetDecoderConfigRecord

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 565 · function

```
const TArray<uint8> & Electra::FStreamCodecInformation::GetDecoderConfigRecord() const
```

Границы Ctags · строки 565–568

```
567 Возвращает DCR
```

<a id="sym-448145"></a>

## Electra::FStreamCodecInformation::SetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 570 · function

```
void Electra::FStreamCodecInformation::SetBitrate(int32 InBitrate)
```

Выполняет присваивание Bitrate из InBitrate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 570–573

```
572 Записывает в Bitrate значение InBitrate
```

<a id="sym-448146"></a>

## Electra::FStreamCodecInformation::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 575 · function

```
int32 Electra::FStreamCodecInformation::GetBitrate() const
```

AST · строки 575–578

```
577 Возвращает Bitrate
```

<a id="sym-448147"></a>

## Electra::FStreamCodecInformation::GetExtras

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 580 · function

```
FParamDict & Electra::FStreamCodecInformation::GetExtras()
```

Границы Ctags · строки 580–583

```
582 Возвращает Extras
```

<a id="sym-448148"></a>

## Electra::FStreamCodecInformation::GetExtras

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 585 · function

```
const FParamDict & Electra::FStreamCodecInformation::GetExtras() const
```

Границы Ctags · строки 585–588

```
587 Возвращает Extras
```

<a id="sym-448149"></a>

## Electra::FStreamCodecInformation::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 590 · function

```
void Electra::FStreamCodecInformation::Clear()
```

AST · строки 590–615

```
592 Записывает в StreamType значение EStreamType::Unsupported
593 Вызывает CodecSpecifier.Empty()
594 Вызывает MimeType.Empty()
595 Записывает в Codec значение ECodec::Unknown
596 Вызывает Resolution.Clear()
597 Вызывает Crop.Clear()
598 Вызывает Translation.Clear()
599 Вызывает AspectRatio.Clear()
600 Записывает в FrameRate значение FTimeFraction::GetInvalid()
601 Вызывает ProfileLevel.Clear()
602 Вызывает StreamLanguageTag.Empty()
603 Записывает в Bitrate значение 0
604 Записывает в SampleRate значение 0
605 Записывает в NumChannels значение 0
606 Записывает в ChannelConfiguration значение 0
607 Записывает в AudioDecodingComplexity значение 0
608 Записывает в AudioAccessibility значение 0
609 Записывает в NumberOfAudioObjects значение 0
610 Записывает в Codec4CC значение 0
611 Вызывает Extras.Clear()
612 Вызывает CSD.Empty()
613 Вызывает DCR.Empty()
614 Вызывает ResetHumanReadableCodecName()
```

<a id="sym-448150"></a>

## Electra::FStreamCodecInformation::Equals

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 617 · function

```
bool Electra::FStreamCodecInformation::Equals(const FStreamCodecInformation & Other) const
```

AST · строки 617–646

```
619 Если (StreamType == Other.StreamType && Codec == Other.Codec && CodecSpecifier.Equals(Other.CodecSpecifier) && StreamLanguageTag.Get(true, true, true, false, false, false).Equals(Other.StreamLanguageTag.Get(true, true, true, false, false, false)))
621   Если (StreamType == EStreamType::Video)
623     Возвращает Resolution == Other.Resolution && Crop == Other.Crop && AspectRatio == Other.AspectRatio && FrameRate == Other.FrameRate && ProfileLevel == Other.ProfileLevel
629   Иначе
629     Если (StreamType == EStreamType::Audio)
631       Возвращает SampleRate == Other.SampleRate && NumChannels == Other.NumChannels && ChannelConfiguration == Other.ChannelConfiguration && AudioDecodingComplexity == Other.AudioDecodingComplexity && AudioAccessibility == Other.AudioAccessibility && NumberOfAudioObjects == Other.NumberOfAudioObjects
638     Иначе
638       Если (StreamType == EStreamType::Subtitle)
640         Возвращает Resolution == Other.Resolution && Translation == Other.Translation && FrameRate == Other.FrameRate
645 Возвращает false
```

<a id="sym-448151"></a>

## Electra::FStreamCodecInformation::ResetHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 649 · function

```
void Electra::FStreamCodecInformation::ResetHumanReadableCodecName()
```

Передаёт управление HumanReadableCodecName.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает HumanReadableCodecName.Empty()
```

<a id="sym-448152"></a>

## Electra::FStreamCodecInformation::TryConstructHumanReadableCodecName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 653 · prototype

```
bool Electra::FStreamCodecInformation::TryConstructHumanReadableCodecName() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448049)

<a id="sym-448153"></a>

## Electra::FStreamCodecInformation::FProfileLevel::FProfileLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 657 · function

```
Electra::FStreamCodecInformation::FProfileLevel::FProfileLevel()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает Clear()
```

<a id="sym-448154"></a>

## Electra::FStreamCodecInformation::FProfileLevel::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 661 · function

```
void Electra::FStreamCodecInformation::FProfileLevel::Clear()
```

AST · строки 661–669

```
663 Записывает в ProfileSpace значение 0
664 Записывает в Profile значение 0
665 Записывает в Level значение 0
666 Записывает в CompatibilityFlags значение 0
667 Записывает в Constraints значение 0
668 Записывает в Tier значение 0
```

<a id="sym-448155"></a>

## Electra::FStreamCodecInformation::FProfileLevel::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 677 · function

```
bool Electra::FStreamCodecInformation::FProfileLevel::operator ==(const FProfileLevel & rhs) const
```

AST · строки 677–680

```
679 Возвращает ProfileSpace == rhs.ProfileSpace && Profile == rhs.Profile && Level == rhs.Level && Constraints == rhs.Constraints && Tier == rhs.Tier
```

<a id="sym-448156"></a>

## Electra::FStreamCodecInformation::FProfileLevel::operator !=

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 682 · function

```
bool Electra::FStreamCodecInformation::FProfileLevel::operator !=(const FProfileLevel & rhs) const
```

AST · строки 682–685

```
684 Возвращает !(*this == rhs)
```

<a id="sym-448157"></a>

## Electra::FStreamMetadata::Equals

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 743 · function

```
bool Electra::FStreamMetadata::Equals(const FStreamMetadata & Other) const
```

AST · строки 743–746

```
745 Возвращает ID == Other.ID && Bandwidth == Other.Bandwidth && QualityIndex == Other.QualityIndex && CodecInformation.Equals(Other.CodecInformation)
```

<a id="sym-448158"></a>

## Electra::FTrackMetadata::Equals

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 768 · function

```
bool Electra::FTrackMetadata::Equals(const FTrackMetadata & Other) const
```

AST · строки 768–786

```
770 Объявляет — bool bEquals = ID.Equals(Other.ID) && Kind.Equals(Other.Kind) && LanguageTagRFC5646.Get(true, true, true, false, false, false).Equals(Other.LanguageTagRFC5646.Get(true, true, true, false, false, false));
771 Если (bEquals)
773   Если (StreamDetails.Num() == Other.StreamDetails.Num())
775     Цикл — for(int32 i=0; i<StreamDetails.Num(); ++i)
777       Если (!StreamDetails[i].Equals(Other.StreamDetails[i]))
779         Возвращает false
782     Возвращает true
785 Возвращает false
```

<a id="sym-448159"></a>

## Electra::FStreamSelectionAttributes::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 811 · function

```
bool Electra::FStreamSelectionAttributes::IsSet() const
```

AST · строки 811–814

```
813 Возвращает Kind.IsSet() || Language_RFC4647.IsSet() || Codec.IsSet() || OverrideIndex.IsSet()
```

<a id="sym-448160"></a>

## Electra::FStreamSelectionAttributes::IsCompatibleWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 816 · function

```
bool Electra::FStreamSelectionAttributes::IsCompatibleWith(const FStreamSelectionAttributes & Other)
```

AST · строки 816–836

```
818 Если (OverrideIndex.IsSet() && Other.OverrideIndex.IsSet() && OverrideIndex.GetValue() >= 0 && Other.OverrideIndex.GetValue() >= 0 && OverrideIndex.GetValue() != Other.OverrideIndex.GetValue())
820   Возвращает false
822 Объявляет — FString Kind1 = Kind.Get(FString());
823 Объявляет — FString Kind2 = Other.Kind.Get(FString());
825 Объявляет — FString Lang1 = Language_RFC4647.Get(FString());
826 Объявляет — FString Lang2 = Other.Language_RFC4647.Get(FString());
828 Объявляет — FString Codec1 = Codec.Get(FString());
829 Объявляет — FString Codec2 = Other.Codec.Get(FString());
831 Если (Kind1.IsEmpty() || Kind2.IsEmpty() || Kind1.Equals(Kind2))
833   Возвращает Lang1.Equals(Lang2) && Codec1.Equals(Codec2)
835 Возвращает false
```

<a id="sym-448161"></a>

## Electra::FStreamSelectionAttributes::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 838 · function

```
void Electra::FStreamSelectionAttributes::Reset()
```

AST · строки 838–844

```
840 Вызывает Kind.Reset()
841 Вызывает Language_RFC4647.Reset()
842 Вызывает Codec.Reset()
843 Вызывает OverrideIndex.Reset()
```

<a id="sym-448162"></a>

## Electra::FStreamSelectionAttributes::UpdateWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 845 · function

```
void Electra::FStreamSelectionAttributes::UpdateWith(const FString & InKind,const BCP47::FLanguageTag & InLanguageTag,const FString & InCodec,int32 InOverrideIndex)
```

AST · строки 845–869

```
847 Вызывает Reset()
848 Если (!InKind.IsEmpty())
850   Записывает в Kind значение InKind
852 Объявляет — FString Lang5646 = InLanguageTag.Get();
853 Если (!Lang5646.IsEmpty())
855   Записывает в Language_RFC4647 значение MoveTemp(Lang5646)
857 Иначе
859   Вызывает Language_RFC4647.Reset()
861 Если (!InCodec.IsEmpty())
863   Записывает в Codec значение InCodec
865 Если (InOverrideIndex >= 0)
867   Записывает в OverrideIndex значение InOverrideIndex
```

<a id="sym-448163"></a>

## Electra::FStreamSelectionAttributes::UpdateIfOverrideSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 870 · function

```
void Electra::FStreamSelectionAttributes::UpdateIfOverrideSet(const FString & InKind,const BCP47::FLanguageTag & InLanguageTag,const FString & InCodec)
```

AST · строки 870–879

```
872 Если (OverrideIndex.IsSet())
874   Вызывает ClearOverrideIndex()
875   Записывает в Kind значение InKind
876   Записывает в Language_RFC4647 значение InLanguageTag.Get()
877   Записывает в Codec значение InCodec
```

<a id="sym-448164"></a>

## Electra::FStreamSelectionAttributes::ClearOverrideIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 880 · function

```
void Electra::FStreamSelectionAttributes::ClearOverrideIndex()
```

Передаёт управление OverrideIndex.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 880–883

```
882 Вызывает OverrideIndex.Reset()
```

<a id="sym-448165"></a>

## Electra::FCodecSelectionPriorities::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 918 · prototype

```
bool Electra::FCodecSelectionPriorities::Initialize(const FString & ConfigurationString)
```

[Разбор связанной реализации](symbols-0449.md#sym-448050)

Комментарий исходника

```
Initializes this selector with a priority string in the following FORMAT:
  FORMAT = CLASSPRIO 0*[COMMA CLASSPRIO]
  COMMA = ,
  EQ = =
  PRIO = 1*DIGIT
  PREFIX = 1*VCHAR    ; except , = { }
  CLASS = PREFIX
  CODECPRIO = CLASS EQ PRIO
  CLASSWITHPRIO = CODECPRIO 0*[ { CODECPRIO 0*[ COMMA CODECPRIO ] } ]
  CLASSWITHOUTPRIO = CLASS 1*[ { CODECPRIO 0*[ COMMA CODECPRIO ] } ]
  CLASSPRIO = CLASSWITHPRIO / CLASSWITHOUTPRIO

Examples: hvc=2,hev=2,avc=1
          mp4a{mp4a.40.5=0,mp4a.40.2=1}

First codec priorities are given for an entire codec class (eg. "hvc").
Within each class, where it makes sense, individual streams can be prioritized.
Say within a class "mp4a" there are two AAC streams. One LC and one HE.
To use the LC over the HE stream the "mp4a" class gives more detailed codec
prefixes and their priorities like the above example.

If used with DASH streams the class priority can be thought of the priority
of an AdaptationSet and the stream priority of that of a Representation.
User defined priorities override the @selectionPriority attribute of a
DASH AdaptationSet or Representation.
```

<a id="sym-448166"></a>

## Electra::FCodecSelectionPriorities::GetClassPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 919 · prototype

```
int32 Electra::FCodecSelectionPriorities::GetClassPriority(const FString & CodecSpecifierRFC6381) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448054)

<a id="sym-448167"></a>

## Electra::FCodecSelectionPriorities::GetStreamPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 920 · prototype

```
int32 Electra::FCodecSelectionPriorities::GetStreamPriority(const FString & CodecSpecifierRFC6381) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448055)

<a id="sym-448168"></a>

## Electra::FCodecSelectionPriorities::ParseInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 922 · prototype

```
bool Electra::FCodecSelectionPriorities::ParseInternal(const FString & ConfigurationString)
```

[Разбор связанной реализации](symbols-0449.md#sym-448051)

<a id="sym-448169"></a>

## Electra::FPlayerSequenceState::FPlayerSequenceState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 941 · function

```
Electra::FPlayerSequenceState::FPlayerSequenceState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 941–944

```
943 Вызывает Reset()
```

<a id="sym-448170"></a>

## Electra::FPlayerSequenceState::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 945 · function

```
void Electra::FPlayerSequenceState::Reset()
```

AST · строки 945–949

```
947 Записывает в PrimaryIndex значение 0
948 Записывает в SecondaryIndex значение 0
```

<a id="sym-448171"></a>

## Electra::FPlayerSequenceState::GetSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 950 · function

```
int64 Electra::FPlayerSequenceState::GetSequenceIndex() const
```

AST · строки 950–953

```
952 Возвращает (int64(PrimaryIndex) << 32) + int64(SecondaryIndex)
```

<a id="sym-448172"></a>

## Electra::FPlayerSequenceState::SetSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamTypes.h, строка 954 · function

```
void Electra::FPlayerSequenceState::SetSequenceIndex(int64 SequenceIndex)
```

AST · строки 954–959

```
956 Вызывает check(SequenceIndex >= 0)
957 Записывает в PrimaryIndex значение int32(SequenceIndex >> 32)
958 Записывает в SecondaryIndex значение int32(SequenceIndex)
```

<a id="sym-448173"></a>

## Electra::FSynchronizedUTCTime::FSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 13 · prototype

```
Electra::FSynchronizedUTCTime::FSynchronizedUTCTime()
```

[Разбор связанной реализации](symbols-0449.md#sym-448180)

<a id="sym-448174"></a>

## Electra::FSynchronizedUTCTime::~FSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 14 · prototype

```
Electra::FSynchronizedUTCTime::~FSynchronizedUTCTime()
```

[Разбор связанной реализации](symbols-0449.md#sym-448181)

<a id="sym-448175"></a>

## Electra::FSynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 16 · prototype

```
void Electra::FSynchronizedUTCTime::SetTime(const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0449.md#sym-448182)

<a id="sym-448176"></a>

## Electra::FSynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 17 · prototype

```
void Electra::FSynchronizedUTCTime::SetTime(const FTimeValue & LocalTime,const FTimeValue & UTCTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448183)

<a id="sym-448177"></a>

## Electra::FSynchronizedUTCTime::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 18 · prototype

```
FTimeValue Electra::FSynchronizedUTCTime::GetTime()
```

[Разбор связанной реализации](symbols-0449.md#sym-448184)

<a id="sym-448178"></a>

## Electra::FSynchronizedUTCTime::MapToSyncTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 19 · prototype

```
FTimeValue Electra::FSynchronizedUTCTime::MapToSyncTime(const FTimeValue & InTimeToMap)
```

[Разбор связанной реализации](symbols-0449.md#sym-448185)

<a id="sym-448179"></a>

## Electra::ISynchronizedUTCTime::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 28 · function

```
ISynchronizedUTCTime * Electra::ISynchronizedUTCTime::Create()
```

AST · строки 28–31

```
30 Возвращает new FSynchronizedUTCTime
```

<a id="sym-448180"></a>

## Electra::FSynchronizedUTCTime::FSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 35 · function

```
Electra::FSynchronizedUTCTime::FSynchronizedUTCTime()
```

AST · строки 35–38

```
37 Записывает в BaseSystemTime значение MEDIAutcTime::CurrentMSec()
```

<a id="sym-448181"></a>

## Electra::FSynchronizedUTCTime::~FSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 40 · function

```
Electra::FSynchronizedUTCTime::~FSynchronizedUTCTime()
```

AST · строки 40–44

```
42 Вызывает Lock.Lock()
43 Вызывает Lock.Unlock()
```

<a id="sym-448182"></a>

## Electra::FSynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 46 · function

```
void Electra::FSynchronizedUTCTime::SetTime(const FTimeValue & TimeNow)
```

AST · строки 46–53

```
48 Объявляет — int64 NowSystem = MEDIAutcTime::CurrentMSec();
49 Вызывает Lock.Lock()
50 Записывает в BaseUTCTime значение TimeNow
51 Записывает в BaseSystemTime значение NowSystem
52 Вызывает Lock.Unlock()
```

<a id="sym-448183"></a>

## Electra::FSynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 55 · function

```
void Electra::FSynchronizedUTCTime::SetTime(const FTimeValue & LocalTime,const FTimeValue & UTCTime)
```

AST · строки 55–61

```
57 Вызывает Lock.Lock()
58 Записывает в BaseUTCTime значение UTCTime
59 Записывает в BaseSystemTime значение LocalTime.GetAsMilliseconds()
60 Вызывает Lock.Unlock()
```

<a id="sym-448184"></a>

## Electra::FSynchronizedUTCTime::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 63 · function

```
FTimeValue Electra::FSynchronizedUTCTime::GetTime()
```

AST · строки 63–71

```
65 Объявляет — int64 NowSystem = MEDIAutcTime::CurrentMSec();
66 Вызывает Lock.Lock()
67 Объявляет — FTimeValue LastBaseUTC = BaseUTCTime;
68 Объявляет — int64 LastBaseSystem = BaseSystemTime;
69 Вызывает Lock.Unlock()
70 Возвращает LastBaseUTC + FTimeValue(FTimeValue::MillisecondsToHNS(NowSystem - LastBaseSystem))
```

<a id="sym-448185"></a>

## Electra::FSynchronizedUTCTime::MapToSyncTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.cpp, строка 73 · function

```
FTimeValue Electra::FSynchronizedUTCTime::MapToSyncTime(const FTimeValue & InTimeToMap)
```

AST · строки 73–80

```
75 Вызывает Lock.Lock()
76 Объявляет — FTimeValue LastBaseUTC = BaseUTCTime;
77 Объявляет — int64 LastBaseSystem = BaseSystemTime;
78 Вызывает Lock.Unlock()
79 Возвращает LastBaseUTC + FTimeValue(FTimeValue::MillisecondsToHNS(InTimeToMap.GetAsMilliseconds() - LastBaseSystem))
```

<a id="sym-448186"></a>

## Electra::ISynchronizedUTCTime::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 17 · prototype

```
ISynchronizedUTCTime * Electra::ISynchronizedUTCTime::Create()
```

[Разбор связанной реализации](symbols-0449.md#sym-448179)

<a id="sym-448187"></a>

## Electra::ISynchronizedUTCTime::~ISynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 18 · prototype

```
Electra::ISynchronizedUTCTime::~ISynchronizedUTCTime()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448188"></a>

## Electra::ISynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 23 · prototype

```
void Electra::ISynchronizedUTCTime::SetTime(const FTimeValue & TimeNow)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448189"></a>

## Electra::ISynchronizedUTCTime::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 25 · prototype

```
void Electra::ISynchronizedUTCTime::SetTime(const FTimeValue & LocalTime,const FTimeValue & UTCTime)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448190"></a>

## Electra::ISynchronizedUTCTime::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 30 · prototype

```
FTimeValue Electra::ISynchronizedUTCTime::GetTime()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448191"></a>

## Electra::ISynchronizedUTCTime::MapToSyncTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 35 · prototype

```
FTimeValue Electra::ISynchronizedUTCTime::MapToSyncTime(const FTimeValue & InTimeToMap)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448192"></a>

## Electra::MEDIAutcTime::Current

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 45 · function

```
Electra::FTimeValue Electra::MEDIAutcTime::Current()
```

AST · строки 45–48

```
47 Возвращает Electra::FTimeValue(Electra::FTimeValue::MillisecondsToHNS(CurrentMSec()))
```

<a id="sym-448193"></a>

## Electra::MEDIAutcTime::CurrentMSec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/SynchronizedClock.h, строка 49 · prototype

```
int64 Electra::MEDIAutcTime::CurrentMSec()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0443.md#sym-442907) · [вариант 2](symbols-0443.md#sym-442909) · [вариант 3](symbols-0443.md#sym-442911) · [вариант 4](symbols-0443.md#sym-442913)

<a id="sym-448194"></a>

## Electra::HashFunctions::CRC::Update32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.cpp, строка 129 · function

```
uint32 Electra::HashFunctions::CRC::Update32(uint32 InitialCrc,const void * Data,int64 NumBytes)
```

AST · строки 129–138

```
131 Объявляет — const uint8* Buf = reinterpret_cast<const uint8*>(Data);
132 Объявляет — uint32 c = InitialCrc;
133 Цикл — for (uint32 n = 0; n < NumBytes; ++n)
135   Записывает в c значение kCrc32Table[(c ^ Buf[n]) & 0xff] ^ (c >> 8)
137 Возвращает c
```

<a id="sym-448195"></a>

## Electra::HashFunctions::CRC::Calc32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.cpp, строка 148 · function

```
uint32 Electra::HashFunctions::CRC::Calc32(const void * Data,int64 NumBytes)
```

AST · строки 148–151

```
150 Возвращает ~Update32(uint32(~0U), Data, NumBytes)
```

<a id="sym-448196"></a>

## Electra::HashFunctions::CRC::Update64

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.cpp, строка 164 · function

```
uint64 Electra::HashFunctions::CRC::Update64(uint64 InitialCrc,const void * Data,int64 NumBytes)
```

AST · строки 164–173

```
166 Объявляет — const uint8* Buf = reinterpret_cast<const uint8*>(Data);
167 Объявляет — uint64 c = InitialCrc;
168 Цикл — for (uint32 n = 0; n < NumBytes; ++n)
170   Записывает в c значение kCrc64Table[(uint8(c) & 0xff) ^ Buf[n]] ^ (c >> 8)
172 Возвращает c
```

<a id="sym-448197"></a>

## Electra::HashFunctions::CRC::Calc64

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.cpp, строка 183 · function

```
uint64 Electra::HashFunctions::CRC::Calc64(const void * Data,int64 NumBytes)
```

AST · строки 183–186

```
185 Возвращает ~Update64(uint64(~(0LLU)), Data, NumBytes)
```

<a id="sym-448198"></a>

## Electra::HashFunctions::CRC::Update32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.h, строка 14 · prototype

```
uint32 Electra::HashFunctions::CRC::Update32(uint32 InitialCrc,const void * Data,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448194)

<a id="sym-448199"></a>

## Electra::HashFunctions::CRC::Calc32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.h, строка 15 · prototype

```
uint32 Electra::HashFunctions::CRC::Calc32(const void * Data,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448195)

<a id="sym-448200"></a>

## Electra::HashFunctions::CRC::Update64

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.h, строка 17 · prototype

```
uint64 Electra::HashFunctions::CRC::Update64(uint64 InitialCrc,const void * Data,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448196)

<a id="sym-448201"></a>

## Electra::HashFunctions::CRC::Calc64

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/HashFunctions.h, строка 18 · prototype

```
uint64 Electra::HashFunctions::CRC::Calc64(const void * Data,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448197)

<a id="sym-448202"></a>

## Electra::FMP4DataLoader::~FMP4DataLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 11 · function

```
Electra::FMP4DataLoader::~FMP4DataLoader()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает Close()
```

<a id="sym-448203"></a>

## Electra::FMP4DataLoader::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 16 · function

```
void Electra::FMP4DataLoader::Open(const FString & InURL,const FHttpParams & InHttpParams)
```

AST · строки 16–55

```
18 Записывает в URL значение InURL
20 Если (URL.StartsWith(TEXT("file://")))
22   Объявляет — FString Filename;
23   Вызывает FURL_RFC3986::UrlDecode(Filename, InURL)
24   Вызывает Filename.RightChopInline(7)
25   Записывает в ConnectionInfo.bIsConnected значение true
26   Записывает в ConnectionInfo.bHaveResponseHeaders значение true
27   Записывает в ConnectionInfo.ContentType значение TEXT("application/octet-stream")
28   Записывает в ConnectionInfo.EffectiveURL значение InURL
29   Записывает в ConnectionInfo.HTTPVersionReceived значение 11
30   Записывает в ConnectionInfo.bIsChunked значение false
32   Записывает в Archive значение IFileManager::Get().CreateFileReader(*Filename, 0)
33   Если (Archive)
35     Записывает в FileSize значение Archive->TotalSize()
36     Записывает в ConnectionInfo.ContentLength значение FileSize
37     Записывает в ConnectionInfo.StatusInfo.HTTPStatus значение 200
38     Записывает в ConnectionInfo.ContentLengthHeader значение FString::Printf(TEXT("Content-Length: %lld"), (long long int)FileSize)
40   Иначе
42     Записывает в bHasErrored значение true
43     Записывает в LastError значение FString::Printf(TEXT("Failed to open file \"%s\""), *URL)
44     Записывает в ConnectionInfo.StatusInfo.HTTPStatus значение 404
45     Вызывает ConnectionInfo.StatusInfo.ErrorDetail.SetMessage(FString::Printf(TEXT("HTTP returned status 404")))
46     Записывает в ConnectionInfo.StatusInfo.ErrorCode значение HTTP::EStatusErrorCode::ERRCODE_HTTP_RETURNED_ERROR
49 Иначе
51   Записывает в HttpParams значение InHttpParams
52   Записывает в ProgressListener значение MakeShared<IElectraHttpManager::FProgressListener, ESPMode::ThreadSafe>()
53   Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateThreadSafeSP(AsShared(), &FMP4DataLoader::HTTPCompletionHandle)
```

<a id="sym-448204"></a>

## Electra::FMP4DataLoader::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 57 · function

```
void Electra::FMP4DataLoader::Close()
```

AST · строки 57–68

```
59 Если (Archive)
61   Вызывает Archive->Close()
62   Операция — delete Archive
63   Записывает в Archive значение nullptr
65 Вызывает HttpParams.HTTPManager.Reset()
66 Вызывает HttpParams.HTTPResponseCache.Reset()
67 Вызывает ProgressListener.Reset()
```

<a id="sym-448205"></a>

## Electra::FMP4DataLoader::HTTPCompletionHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 70 · function

```
void Electra::FMP4DataLoader::HTTPCompletionHandle(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 70–92

```
72 Объявляет — bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError();
73 Записывает в ConnectionInfo значение InRequest->ConnectionInfo
74 Если (!bFailed)
77   Если (FileSize < 0)
79     Объявляет — ElectraHTTPStream::FHttpRange crh;
80     Если (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader))
82       Записывает в FileSize значение crh.GetDocumentSize()
85   Если (ConnectionInfo.EffectiveURL.Len())
87     Записывает в URL значение ConnectionInfo.EffectiveURL
90 Записывает в bHasErrored значение bFailed
91 Вызывает ReadCompleted.Signal()
```

<a id="sym-448206"></a>

## Electra::FMP4DataLoader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 95 · function

```
int64 Electra::FMP4DataLoader::ReadData(void * InOutBuffer,int64 InNumBytes,int64 InFromOffset,FCancellationCheckDelegate InCheckCancellationDelegate)
```

AST · строки 95–230

```
97 Если (bHasErrored)
99   Возвращает EResult::ReadError
101 Если (InNumBytes <= 0)
103   Возвращает 0
105 Если (Archive)
107   Если (CurrentOffset != InFromOffset)
109     Записывает в CurrentOffset значение InFromOffset >= 0 ? InFromOffset <= FileSize ? InFromOffset : FileSize : 0
110     Вызывает Archive->Seek(CurrentOffset)
112   Если (InNumBytes + CurrentOffset > FileSize)
114     Записывает в InNumBytes значение FileSize - CurrentOffset
116   Если (InOutBuffer)
118     Вызывает Archive->Serialize(InOutBuffer, InNumBytes)
120   Иначе
122     Вызывает Archive->Seek(CurrentOffset + InNumBytes)
124   Обновляет CurrentOffset операцией += с InNumBytes
125   Возвращает InNumBytes
127 Иначе
130   Если (!InOutBuffer)
132     Записывает в CurrentOffset значение InFromOffset + InNumBytes
133     Возвращает InNumBytes
136   Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateLambda([&](const IElectraHttpManager::FRequest* InRequest)->int32 { bWasAborted = InCheckCancellationDelegate.Execute(); return bWasAborted ? 1 : 0; })
143   Объявляет — constexpr int32 kSmallReadChunkSize = 4096;
145   Объявляет — bool bForceFirstReadAsSmall = false;
146   Цикл с условием — while(1)
148     Объявляет — TSharedPtr<FWaitableBuffer, ESPMode::ThreadSafe> TargetBuffer = MakeShared<FWaitableBuffer, ESPMode::ThreadSafe>();
149     Объявляет — bool bIsSmallRead = !bForceFirstReadAsSmall && InNumBytes < kSmallReadChunkSize;
150     Объявляет — bool bReadViaTempBuffer = false;
151     Объявляет — int64 NumBytesToRead = InNumBytes;
152     Если (bIsSmallRead)
155       Если (InFromOffset + InNumBytes <= CurrentEndOffsetIncluding)
157         Вызывает TargetBuffer->SetExternalBuffer(static_cast<uint8*>(InOutBuffer), NumBytesToRead)
159       Иначе
161         Записывает в NumBytesToRead значение kSmallReadChunkSize
162         Вызывает TargetBuffer->Reserve(NumBytesToRead)
163         Записывает в bReadViaTempBuffer значение true
166     Иначе
168       Вызывает TargetBuffer->SetExternalBuffer(static_cast<uint8*>(InOutBuffer), NumBytesToRead)
171     Объявляет — TSharedPtr<IElectraHttpManager::FRequest, ESPMode::ThreadSafe> Request = MakeShared<IElectraHttpManager::FRequest, ESPMode::ThreadSafe>();
172     Записывает в Request->Parameters.URL значение URL
173     Вызывает Request->Parameters.Range.SetStart(InFromOffset)
174     Объявляет — int64 LastByte = InFromOffset + NumBytesToRead - 1;
175     Если (FileSize >= 0 && LastByte > FileSize-1)
177       Записывает в LastByte значение FileSize - 1
179     Записывает в CurrentEndOffsetIncluding значение LastByte > CurrentEndOffsetIncluding ? LastByte : CurrentEndOffsetIncluding
180     Вызывает Request->Parameters.Range.SetEndIncluding(LastByte)
181     Записывает в Request->Parameters.ConnectTimeout значение FTimeValue().SetFromMilliseconds(HttpParams.ConnectTimeoutMillis)
182     Записывает в Request->Parameters.NoDataTimeout значение FTimeValue().SetFromMilliseconds(HttpParams.NoDataTimeoutMillis)
183     Вызывает Request->Parameters.AcceptEncoding.Set(TEXT("identity"))
184     Записывает в Request->Parameters.RequestHeaders значение HttpParams.RequestHeaders
185     Записывает в Request->ProgressListener значение ProgressListener
186     Записывает в Request->ResponseCache значение HttpParams.HTTPResponseCache
187     Записывает в Request->ReceiveBuffer значение TargetBuffer
189     Вызывает HttpParams.HTTPManager->AddRequest(Request, false)
190     Вызывает ReadCompleted.WaitAndReset()
191     Вызывает HttpParams.HTTPManager->RemoveRequest(Request, false)
192     Записывает в LastError значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
193     Вызывает Request.Reset()
197     Если (bIsFirstRead && bHasErrored && ConnectionInfo.StatusInfo.HTTPStatus == 416)
199       Записывает в bIsFirstRead значение false
200       Записывает в bForceFirstReadAsSmall значение true
201       Записывает в CurrentEndOffsetIncluding значение -1
202       Записывает в bHasErrored значение false
203       Записывает в ConnectionInfo значение HTTP::FConnectionInfo()
204       Переходит к следующей итерации — continue;
207     Если (bHasErrored)
209       Возвращает EResult::ReadError
211     Иначе
211       Если (bWasAborted)
213         Возвращает EResult::Canceled
216     Если (TargetBuffer->Num() < InNumBytes)
218       Записывает в LastError значение FString::Printf(TEXT("Got only %lld bytes instead of %lld"), TargetBuffer->Num(), (long long int)InNumBytes)
219       Возвращает EResult::ReadError
221     Если (bReadViaTempBuffer)
223       Вызывает FMemory::Memcpy(InOutBuffer, TargetBuffer->GetLinearReadData(), InNumBytes)
225     Выходит из ближайшего цикла или switch — break;
227   Записывает в CurrentOffset значение InFromOffset + InNumBytes
228   Возвращает InNumBytes
```

<a id="sym-448207"></a>

## Electra::FMP4DataLoader::ReadData::__anon0d1e127e0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 137 · function

```
int32 Electra::FMP4DataLoader::ReadData::__anon0d1e127e0102(const IElectraHttpManager::FRequest* InRequest)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [&]
138 Записывает в bWasAborted значение InCheckCancellationDelegate.Execute()
139 Возвращает bWasAborted ? 1 : 0
```

<a id="sym-448208"></a>

## Electra::FMP4DataLoader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.cpp, строка 232 · function

```
bool Electra::FMP4DataLoader::HasReachedEOF()
```

AST · строки 232–236

```
234 Объявляет — bool bEOS = FileSize >= 0 && CurrentOffset >= FileSize;
235 Возвращает bEOS
```

<a id="sym-448209"></a>

## Electra::FMP4DataLoader::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 18 · function

```
TSharedPtr<FMP4DataLoader,ESPMode::ThreadSafe> Electra::FMP4DataLoader::Create()
```

Возвращает результат MakeShareable с аргументами new FMP4DataLoader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–19

```
19 Возвращает MakeShareable(new FMP4DataLoader)
```

<a id="sym-448210"></a>

## Electra::FMP4DataLoader::~FMP4DataLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 20 · prototype

```
Electra::FMP4DataLoader::~FMP4DataLoader()
```

[Разбор связанной реализации](symbols-0449.md#sym-448202)

<a id="sym-448211"></a>

## Electra::FMP4DataLoader::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 30 · prototype

```
void Electra::FMP4DataLoader::Open(const FString & InURL,const FHttpParams & InHttpParams)
```

[Разбор связанной реализации](symbols-0449.md#sym-448203)

<a id="sym-448212"></a>

## Electra::FMP4DataLoader::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 31 · prototype

```
void Electra::FMP4DataLoader::Close()
```

[Разбор связанной реализации](symbols-0449.md#sym-448204)

<a id="sym-448213"></a>

## Electra::FMP4DataLoader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 34 · prototype

```
int64 Electra::FMP4DataLoader::ReadData(void * InOutBuffer,int64 InNumBytes,int64 InFromOffset,FCancellationCheckDelegate InCheckCancellationDelegate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448206)

Комментарий исходника

```
! Methods from MP4Utilities::IMP4DataReaderBase
```

<a id="sym-448214"></a>

## Electra::FMP4DataLoader::GetTotalFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 35 · function

```
int64 Electra::FMP4DataLoader::GetTotalFileSize()
```

AST · строки 35–36

```
36 Возвращает FileSize
```

<a id="sym-448215"></a>

## Electra::FMP4DataLoader::GetCurrentFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 37 · function

```
int64 Electra::FMP4DataLoader::GetCurrentFileOffset()
```

AST · строки 37–38

```
38 Возвращает CurrentOffset
```

<a id="sym-448216"></a>

## Electra::FMP4DataLoader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 39 · prototype

```
bool Electra::FMP4DataLoader::HasReachedEOF()
```

[Разбор связанной реализации](symbols-0449.md#sym-448208)

<a id="sym-448217"></a>

## Electra::FMP4DataLoader::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 40 · function

```
FString Electra::FMP4DataLoader::GetLastError()
```

AST · строки 40–41

```
41 Возвращает LastError
```

<a id="sym-448218"></a>

## Electra::FMP4DataLoader::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 43 · function

```
const HTTP::FConnectionInfo & Electra::FMP4DataLoader::GetConnectionInfo() const
```

Границы Ctags · строки 43–44

```
44 Возвращает ConnectionInfo
```

<a id="sym-448219"></a>

## Electra::FMP4DataLoader::FMP4DataLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 47 · prototype

```
Electra::FMP4DataLoader::FMP4DataLoader()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448220"></a>

## Electra::FMP4DataLoader::HTTPCompletionHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/MP4Helpers.h, строка 48 · prototype

```
void Electra::FMP4DataLoader::HTTPCompletionHandle(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0449.md#sym-448205)

<a id="sym-448221"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::~FMP4RootBoxLocator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 12 · function

```
Electra::UtilsMP4::FMP4RootBoxLocator::~FMP4RootBoxLocator()
```

Границы Ctags · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-448222"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 16 · function

```
bool Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes(TArray<FBoxInfo> & OutBoxInfos,const TSharedPtrTS<IElectraHttpManager> & InHTTPManager,const FString & InURL,const TArray<HTTP::FHTTPHeader> & InRequestHeaders,const TArray<uint32> & InFirstBoxes,const TArray<uint32> & InStopAfterBoxes,const TArray<uint32> & InReadDataOfBoxes,FCancellationCheckDelegate InCheckCancellationDelegate)
```

Границы Ctags · строки 16–209

```
18 Объявляет — FMediaEvent ReadCompleted;
19 Объявляет — FString URL(InURL);
20 Объявляет — volatile bool bAbort = false;
21 Записывает в FileSize значение -1
22 Записывает в bHasErrored значение false
25 Объявляет — TSharedPtrTS<IHTTPResponseCache> LocalCache = IHTTPResponseCache::Create(1024*1024, 32, nullptr);
27 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener = MakeSharedTS<IElectraHttpManager::FProgressListener>();
28 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateLambda([&](const IElectraHttpManager::FRequest* InRequest)->int32 { bAbort = InCheckCancellationDelegate.Execute(); return bAbort ? 1 : 0; })
33 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateLambda([&](const IElectraHttpManager::FRequest* InRequest) { bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError(); ConnectionInfo = InRequest->ConnectionInfo; if (!bFailed) { // Set the size of the resource if we don't have it yet. if (FileSize < 0) { ElectraHTTPStream::FHttpRange crh; if (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader)) { FileSize = crh.GetDocumentSize(); } } if (ConnectionInfo.EffectiveURL.Len()) { URL = ConnectionInfo.EffectiveURL; } } bHasErrored = bFailed; ReadCompleted.Signal(); })
59 Объявляет — auto CreateReadRequestAndBuffer = [&](TSharedPtrTS<FWaitableBuffer>& OutReceiveBuffer, int64 InFromOffset, int64 InNumBytes) -> TSharedPtrTS<IElectraHttpManager::FRequest> { TSharedPtrTS<IElectraHttpManager::FRequest> Req = MakeSharedTS<IElectraHttpManager::FRequest>(); Req->Parameters.URL = URL; Req->Parameters.Range.SetStart(InFromOffset); int64 LastByte = InFromOffset + InNumBytes - 1; if (FileSize >= 0 && LastByte > FileSize-1) { LastByte = FileSize - 1; } Req->Parameters.Range.SetEndIncluding(LastByte); Req->Parameters.ConnectTimeout = FTimeValue().SetFromMilliseconds(1000 * 8); Req->Parameters.NoDataTimeout = FTimeValue().SetFromMilliseconds(1000 * 6); Req->Parameters.AcceptEncoding.Set(TEXT("identity")); Req->Parameters.RequestHeaders = InRequestHeaders; OutReceiveBuffer = MakeSharedTS<FWaitableBuffer>(); OutReceiveBuffer->Reserve(InNumBytes); Req->ReceiveBuffer = OutReceiveBuffer; Req->ProgressListener = ProgressListener; Req->ResponseCache = LocalCache; return Req; };
82 Объявляет — const int32 MinRequiredReadSize = 32;
83 Объявляет — const int32 ChunkSize = 4096;
84 Объявляет — int64 StartOffset = 0;
85 Объявляет — int64 CurrentEndOffset = -1;
86 Объявляет — bool bSuccess = false;
87 Объявляет — bool bIsFirst = true;
88 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> Request;
89 Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer;
90 Цикл с условием — while(1)
92   Объявляет — int64 SizeToRead = CurrentEndOffset < StartOffset+MinRequiredReadSize ? ChunkSize : MinRequiredReadSize;
93   Записывает в Request значение CreateReadRequestAndBuffer(ReceiveBuffer, StartOffset, SizeToRead)
94   Вызывает InHTTPManager->AddRequest(Request, false)
95   Вызывает ReadCompleted.WaitAndReset()
96   Если (bAbort || bHasErrored)
98     Выходит из ближайшего цикла или switch — break;
100   Объявляет — TSharedPtrTS<FWaitableBuffer> DataBuffer(MoveTemp(ReceiveBuffer));
101   Вызывает InHTTPManager->RemoveRequest(Request, false)
102   Вызывает Request.Reset()
104   Если (DataBuffer.IsValid() && DataBuffer->Num() >= 8)
106     Объявляет — const int64 End = StartOffset + DataBuffer->Num();
107     Записывает в CurrentEndOffset значение CurrentEndOffset < End ? End : CurrentEndOffset
109     Объявляет — FBoxInfo bi;
110     Объявляет — const uint32* Data = reinterpret_cast<const uint32*>(DataBuffer->GetLinearReadData());
111     Записывает в bi.Size значение (int64) MEDIA_FROM_BIG_ENDIAN(Data[0])
112     Записывает в bi.Type значение MEDIA_FROM_BIG_ENDIAN(Data[1])
113     Записывает в bi.Offset значение StartOffset
114     Объявляет — uint32 BoxInternalOffset = 8;
115     Если (bIsFirst)
119       Если (FileSize < 0)
121         Записывает в ErrorMsg значение TEXT("Invalid mp4 file: Unknown file size. Cannot parse the file.")
122         Выходит из ближайшего цикла или switch — break;
125       Если (InFirstBoxes.Num() && !InFirstBoxes.Contains(bi.Type))
127         Записывает в ErrorMsg значение TEXT("Invalid mp4 file: First box is not of expected type")
128         Выходит из ближайшего цикла или switch — break;
130       Записывает в bIsFirst значение false
134     Если (bi.Size == 0)
137       Записывает в bi.Size значение FileSize - StartOffset
139     Иначе
139       Если (bi.Size == 1)
142         Если (DataBuffer->Num() < 16)
144           Записывает в ErrorMsg значение TEXT("Invalid mp4 file: Box requiring 64 bit size value is truncated")
145           Выходит из ближайшего цикла или switch — break;
147         Записывает в bi.Size значение (int64) MEDIA_FROM_BIG_ENDIAN(reinterpret_cast<const uint64*>(Data)[1])
148         Обновляет BoxInternalOffset операцией += с 8
151     Если (bi.Type == MP4Utilities::MakeBoxAtom('u','u','i','d'))
153       Если (DataBuffer->Num() < BoxInternalOffset + 16)
155         Записывает в ErrorMsg значение TEXT("Invalid mp4 file: UUID box is truncated")
156         Выходит из ближайшего цикла или switch — break;
158       Вызывает FMemory::Memcpy(bi.UUID, reinterpret_cast<const uint8*>(Data) + BoxInternalOffset, 16)
162     Если (!bAbort && InReadDataOfBoxes.Contains(bi.Type))
164       Записывает в Request значение CreateReadRequestAndBuffer(bi.DataBuffer, bi.Offset, bi.Size)
165       Вызывает InHTTPManager->AddRequest(Request, false)
166       Вызывает ReadCompleted.WaitAndReset()
167       Если (bAbort || bHasErrored)
169         Выходит из ближайшего цикла или switch — break;
171       Вызывает InHTTPManager->RemoveRequest(Request, false)
172       Вызывает Request.Reset()
175     Обновляет StartOffset операцией += с bi.Size
176     Объявляет — bool bStopNow = InStopAfterBoxes.Contains(bi.Type);
177     Вызывает OutBoxInfos.Emplace(MoveTemp(bi))
180     Если (bStopNow || StartOffset >= FileSize)
182       Если (StartOffset > FileSize)
184         Записывает в ErrorMsg значение TEXT("Invalid mp4 file: File shorter than box sizes indicate")
185         Выходит из ближайшего цикла или switch — break;
187       Иначе
189         Записывает в bSuccess значение true
191       Выходит из ближайшего цикла или switch — break;
194   Иначе
196     Выходит из ближайшего цикла или switch — break;
200 Если (Request.IsValid())
202   Вызывает InHTTPManager->RemoveRequest(Request, false)
203   Вызывает Request.Reset()
205 Вызывает ProgressListener.Reset()
206 Вызывает ReceiveBuffer.Reset()
208 Возвращает bSuccess
```

<a id="sym-448223"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 29 · function

```
int32 Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0102(const IElectraHttpManager::FRequest* InRequest)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [&]
30 Записывает в bAbort значение InCheckCancellationDelegate.Execute()
31 Возвращает bAbort ? 1 : 0
```

<a id="sym-448224"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 34 · function

```
Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0202(const IElectraHttpManager::FRequest* InRequest)
```

Лямбда AST · строки 34–56

```
33 Захват лямбды — [&]
35 Объявляет — bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError();
36 Записывает в ConnectionInfo значение InRequest->ConnectionInfo
37 Если (!bFailed)
40   Если (FileSize < 0)
42     Объявляет — ElectraHTTPStream::FHttpRange crh;
43     Если (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader))
45       Записывает в FileSize значение crh.GetDocumentSize()
49   Если (ConnectionInfo.EffectiveURL.Len())
51     Записывает в URL значение ConnectionInfo.EffectiveURL
54 Записывает в bHasErrored значение bFailed
55 Вызывает ReadCompleted.Signal()
```

<a id="sym-448225"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 60 · function

```
TSharedPtrTS<IElectraHttpManager::FRequest> Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes::__anon2b4bdb1c0302(TSharedPtrTS<FWaitableBuffer>& OutReceiveBuffer, int64 InFromOffset, int64 InNumBytes)
```

Лямбда AST · строки 60–80

```
59 Захват лямбды — [&]
61 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> Req = MakeSharedTS<IElectraHttpManager::FRequest>();
62 Записывает в Req->Parameters.URL значение URL
63 Вызывает Req->Parameters.Range.SetStart(InFromOffset)
64 Объявляет — int64 LastByte = InFromOffset + InNumBytes - 1;
65 Если (FileSize >= 0 && LastByte > FileSize-1)
67   Записывает в LastByte значение FileSize - 1
69 Вызывает Req->Parameters.Range.SetEndIncluding(LastByte)
70 Записывает в Req->Parameters.ConnectTimeout значение FTimeValue().SetFromMilliseconds(1000 * 8)
71 Записывает в Req->Parameters.NoDataTimeout значение FTimeValue().SetFromMilliseconds(1000 * 6)
72 Вызывает Req->Parameters.AcceptEncoding.Set(TEXT("identity"))
73 Записывает в Req->Parameters.RequestHeaders значение InRequestHeaders
74 Записывает в OutReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
75 Вызывает OutReceiveBuffer->Reserve(InNumBytes)
76 Записывает в Req->ReceiveBuffer значение OutReceiveBuffer
77 Записывает в Req->ProgressListener значение ProgressListener
78 Записывает в Req->ResponseCache значение LocalCache
79 Возвращает Req
```

<a id="sym-448226"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 211 · function

```
TSharedPtrTS<FWaitableBuffer> Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk(const int64 InOffset,const int64 InSize,const TSharedPtrTS<IElectraHttpManager> & InHTTPManager,const TSharedPtrTS<IHTTPResponseCache> & InHttpResponseCache,const FString & InURL,FCancellationCheckDelegate InCheckCancellationDelegate)
```

Границы Ctags · строки 211–278

```
213 Объявляет — FMediaEvent ReadCompleted;
214 Объявляет — FString URL(InURL);
215 Объявляет — volatile bool bAbort = false;
216 Записывает в FileSize значение -1
217 Записывает в bHasErrored значение false
219 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener = MakeSharedTS<IElectraHttpManager::FProgressListener>();
220 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateLambda([&](const IElectraHttpManager::FRequest* InRequest)->int32 { bAbort = InCheckCancellationDelegate.Execute(); return bAbort ? 1 : 0; })
225 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateLambda([&](const IElectraHttpManager::FRequest* InRequest) { const bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError(); ConnectionInfo = InRequest->ConnectionInfo; if (!bFailed) { // Set the size of the resource if we don't have it yet. if (FileSize < 0) { ElectraHTTPStream::FHttpRange crh; if (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader)) { FileSize = crh.GetDocumentSize(); } } if (ConnectionInfo.EffectiveURL.Len()) { URL = ConnectionInfo.EffectiveURL; } } bHasErrored = bFailed; ReadCompleted.Signal(); })
250 Объявляет — auto CreateReadRequestAndBuffer = [&](TSharedPtrTS<FWaitableBuffer>& OutReceiveBuffer, int64 InFromOffset, int64 InNumBytes) -> TSharedPtrTS<IElectraHttpManager::FRequest> { TSharedPtrTS<IElectraHttpManager::FRequest> Req = MakeSharedTS<IElectraHttpManager::FRequest>(); Req->Parameters.URL = URL; Req->Parameters.Range.SetStart(InFromOffset); int64 LastByte = InFromOffset + InNumBytes - 1; if (FileSize >= 0 && LastByte > FileSize-1) { LastByte = FileSize - 1; } Req->Parameters.Range.SetEndIncluding(LastByte); Req->Parameters.ConnectTimeout = FTimeValue().SetFromMilliseconds(1000 * 8); Req->Parameters.NoDataTimeout = FTimeValue().SetFromMilliseconds(1000 * 6); OutReceiveBuffer = MakeSharedTS<FWaitableBuffer>(); OutReceiveBuffer->Reserve(InNumBytes); Req->ReceiveBuffer = OutReceiveBuffer; Req->ProgressListener = ProgressListener; Req->ResponseCache = InHttpResponseCache; return Req; };
271 Объявляет — TSharedPtrTS<FWaitableBuffer> ReceiveBuffer;
272 Объявляет — const TSharedPtrTS<IElectraHttpManager::FRequest> Request = CreateReadRequestAndBuffer(ReceiveBuffer, InOffset, InSize);
273 Вызывает InHTTPManager->AddRequest(Request, false)
274 Вызывает ReadCompleted.WaitAndReset()
275 Вызывает InHTTPManager->RemoveRequest(Request, false)
277 Возвращает !(bAbort || bHasErrored) ? ReceiveBuffer : nullptr
```

<a id="sym-448227"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 221 · function

```
int32 Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0402(const IElectraHttpManager::FRequest* InRequest)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [&]
222 Записывает в bAbort значение InCheckCancellationDelegate.Execute()
223 Возвращает bAbort ? 1 : 0
```

<a id="sym-448228"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 226 · function

```
Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0502(const IElectraHttpManager::FRequest* InRequest)
```

Лямбда AST · строки 226–248

```
225 Захват лямбды — [&]
227 Объявляет — const bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError();
228 Записывает в ConnectionInfo значение InRequest->ConnectionInfo
229 Если (!bFailed)
232   Если (FileSize < 0)
234     Объявляет — ElectraHTTPStream::FHttpRange crh;
235     Если (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader))
237       Записывает в FileSize значение crh.GetDocumentSize()
241   Если (ConnectionInfo.EffectiveURL.Len())
243     Записывает в URL значение ConnectionInfo.EffectiveURL
246 Записывает в bHasErrored значение bFailed
247 Вызывает ReadCompleted.Signal()
```

<a id="sym-448229"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.cpp, строка 251 · function

```
TSharedPtrTS<IElectraHttpManager::FRequest> Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk::__anon2b4bdb1c0602(TSharedPtrTS<FWaitableBuffer>& OutReceiveBuffer, int64 InFromOffset, int64 InNumBytes)
```

Лямбда AST · строки 251–269

```
250 Захват лямбды — [&]
252 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> Req = MakeSharedTS<IElectraHttpManager::FRequest>();
253 Записывает в Req->Parameters.URL значение URL
254 Вызывает Req->Parameters.Range.SetStart(InFromOffset)
255 Объявляет — int64 LastByte = InFromOffset + InNumBytes - 1;
256 Если (FileSize >= 0 && LastByte > FileSize-1)
258   Записывает в LastByte значение FileSize - 1
260 Вызывает Req->Parameters.Range.SetEndIncluding(LastByte)
261 Записывает в Req->Parameters.ConnectTimeout значение FTimeValue().SetFromMilliseconds(1000 * 8)
262 Записывает в Req->Parameters.NoDataTimeout значение FTimeValue().SetFromMilliseconds(1000 * 6)
263 Записывает в OutReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
264 Вызывает OutReceiveBuffer->Reserve(InNumBytes)
265 Записывает в Req->ReceiveBuffer значение OutReceiveBuffer
266 Записывает в Req->ProgressListener значение ProgressListener
267 Записывает в Req->ResponseCache значение InHttpResponseCache
268 Возвращает Req
```

<a id="sym-448230"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::FMP4RootBoxLocator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 26 · prototype

```
Electra::UtilsMP4::FMP4RootBoxLocator::FMP4RootBoxLocator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448231"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::~FMP4RootBoxLocator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 27 · prototype

```
Electra::UtilsMP4::FMP4RootBoxLocator::~FMP4RootBoxLocator()
```

[Разбор связанной реализации](symbols-0449.md#sym-448221)

<a id="sym-448232"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::DECLARE_DELEGATE_RetVal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 28 · prototype

```
Electra::UtilsMP4::FMP4RootBoxLocator::DECLARE_DELEGATE_RetVal(bool,FCancellationCheckDelegate)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCancellationCheckDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-448233"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 29 · prototype

```
bool Electra::UtilsMP4::FMP4RootBoxLocator::LocateRootBoxes(TArray<FBoxInfo> & OutBoxInfos,const TSharedPtrTS<IElectraHttpManager> & InHTTPManager,const FString & InURL,const TArray<HTTP::FHTTPHeader> & InRequestHeaders,const TArray<uint32> & InFirstBoxes,const TArray<uint32> & InStopAfterBoxes,const TArray<uint32> & InReadDataOfBoxes,FCancellationCheckDelegate InCheckCancellationDelegate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448222)

<a id="sym-448234"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::GetFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 31 · function

```
int64 Electra::UtilsMP4::FMP4RootBoxLocator::GetFileSize() const
```

AST · строки 31–32

```
32 Возвращает FileSize
```

<a id="sym-448235"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::DidDownloadFail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 33 · function

```
bool Electra::UtilsMP4::FMP4RootBoxLocator::DidDownloadFail() const
```

AST · строки 33–34

```
34 Возвращает bHasErrored
```

<a id="sym-448236"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 35 · function

```
const HTTP::FConnectionInfo & Electra::UtilsMP4::FMP4RootBoxLocator::GetConnectionInfo() const
```

Границы Ctags · строки 35–36

```
36 Возвращает ConnectionInfo
```

<a id="sym-448237"></a>

## Electra::UtilsMP4::FMP4RootBoxLocator::GetErrorMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 38 · function

```
const FString & Electra::UtilsMP4::FMP4RootBoxLocator::GetErrorMessage() const
```

Границы Ctags · строки 38–39

```
39 Возвращает ErrorMsg
```

<a id="sym-448238"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::FMP4ChunkLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 50 · prototype

```
Electra::UtilsMP4::FMP4ChunkLoader::FMP4ChunkLoader()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448239"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::~FMP4ChunkLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 51 · prototype

```
Electra::UtilsMP4::FMP4ChunkLoader::~FMP4ChunkLoader()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448240"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::DECLARE_DELEGATE_RetVal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 53 · prototype

```
Electra::UtilsMP4::FMP4ChunkLoader::DECLARE_DELEGATE_RetVal(bool,FCancellationCheckDelegate)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCancellationCheckDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-448241"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 54 · prototype

```
TSharedPtrTS<FWaitableBuffer> Electra::UtilsMP4::FMP4ChunkLoader::LoadChunk(const int64 InOffset,const int64 InSize,const TSharedPtrTS<IElectraHttpManager> & InHTTPManager,const TSharedPtrTS<IHTTPResponseCache> & InHttpResponseCache,const FString & InURL,FCancellationCheckDelegate InCheckCancellationDelegate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448226)

<a id="sym-448242"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::GetFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 56 · function

```
int64 Electra::UtilsMP4::FMP4ChunkLoader::GetFileSize() const
```

AST · строки 56–57

```
57 Возвращает FileSize
```

<a id="sym-448243"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::DidDownloadFail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 58 · function

```
bool Electra::UtilsMP4::FMP4ChunkLoader::DidDownloadFail() const
```

AST · строки 58–59

```
59 Возвращает bHasErrored
```

<a id="sym-448244"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 60 · function

```
const HTTP::FConnectionInfo & Electra::UtilsMP4::FMP4ChunkLoader::GetConnectionInfo() const
```

Границы Ctags · строки 60–61

```
61 Возвращает ConnectionInfo
```

<a id="sym-448245"></a>

## Electra::UtilsMP4::FMP4ChunkLoader::GetErrorMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Utilities/UtilsMP4.h, строка 63 · function

```
const FString & Electra::UtilsMP4::FMP4ChunkLoader::GetErrorMessage() const
```

Границы Ctags · строки 63–64

```
64 Возвращает ErrorMsg
```

<a id="sym-448246"></a>

## IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Android/ElectraPlayerResourceDelegate.h, строка 11 · prototype

```
IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448248)

<a id="sym-448247"></a>

## IElectraPlayerResourceDelegate::GetCodecSurface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Android/ElectraPlayerResourceDelegate.h, строка 13 · prototype

```
jobject IElectraPlayerResourceDelegate::GetCodecSurface()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448248"></a>

## IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Apple/ElectraPlayerResourceDelegate.h, строка 7 · function

```
IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate()
```

AST · строки 7–7

```
7 Пустое тело функции.
```

<a id="sym-448249"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/ElectraPlayerMisc.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraPlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the ElectraPlayer module.
```

<a id="sym-448250"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/ElectraPlayerMisc.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraPlayerStats,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-448251"></a>

## IElectraPlayerDataCache::~IElectraPlayerDataCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerDataCache.h, строка 9 · prototype

```
IElectraPlayerDataCache::~IElectraPlayerDataCache()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448252"></a>

## IElectraPlayerDataCache::AddElementToCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerDataCache.h, строка 87 · prototype

```
void IElectraPlayerDataCache::AddElementToCache(const FItemInfo & ItemInfoToCache,FCacheDataPtr DataToCache)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448253"></a>

## IElectraPlayerDataCache::DECLARE_DELEGATE_ThreeParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerDataCache.h, строка 97 · prototype

```
IElectraPlayerDataCache::DECLARE_DELEGATE_ThreeParams(FCachedDataReadCompleted,ECacheResult,FItemInfo,FCacheDataPtr)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FCachedDataReadCompleted,ECacheResult,FItemInfo,FCacheDataPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-448254"></a>

## IElectraPlayerDataCache::GetElementFromCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerDataCache.h, строка 105 · prototype

```
void IElectraPlayerDataCache::GetElementFromCache(const FItemInfo & ItemToGetFromCache,FCachedDataReadCompleted CompletionDelegate)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448255"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 20 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FElectraPlayerSendAnalyticMetricsDelegate,const TSharedPtr<IAnalyticsProviderET> &,const FGuid &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-448256"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 21 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FElectraPlayerSendAnalyticMetricsPerMinuteDelegate,const TSharedPtr<IAnalyticsProviderET> &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-448257"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 22 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FElectraPlayerReportVideoStreamingErrorDelegate,const FGuid &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-448258"></a>

## DECLARE_TS_MULTICAST_DELEGATE_FourParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 23 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_FourParams(FElectraPlayerReportSubtitlesMetricsDelegate,const FGuid &,const FString &,double,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-376)

<a id="sym-448259"></a>

## IElectraSafeMediaOptionInterface::~IElectraSafeMediaOptionInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 42 · prototype

```
IElectraSafeMediaOptionInterface::~IElectraSafeMediaOptionInterface()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448260"></a>

## IElectraSafeMediaOptionInterface::Lock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 43 · prototype

```
void IElectraSafeMediaOptionInterface::Lock()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448261"></a>

## IElectraSafeMediaOptionInterface::Unlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 44 · prototype

```
void IElectraSafeMediaOptionInterface::Unlock()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448262"></a>

## IElectraSafeMediaOptionInterface::GetMediaOptionInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 45 · prototype

```
IMediaOptions * IElectraSafeMediaOptionInterface::GetMediaOptionInterface()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448263"></a>

## IElectraSafeMediaOptionInterface::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 50 · function

```
IElectraSafeMediaOptionInterface::FScopedLock::FScopedLock(const TSharedPtr<IElectraSafeMediaOptionInterface,ESPMode::ThreadSafe> & InSafeMediaOptionInterface)
```

AST · строки 50–57

```
51 Инициализирует — : SafeMediaOptionInterface(InSafeMediaOptionInterface)
53 Если (SafeMediaOptionInterface.IsValid())
55   Вызывает SafeMediaOptionInterface->Lock()
```

<a id="sym-448264"></a>

## IElectraSafeMediaOptionInterface::FScopedLock::~FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 58 · function

```
IElectraSafeMediaOptionInterface::FScopedLock::~FScopedLock()
```

AST · строки 58–64

```
60 Если (SafeMediaOptionInterface.IsValid())
62   Вызывает SafeMediaOptionInterface->Unlock()
```

<a id="sym-448265"></a>

## FElectraSafeMediaOptionInterface::FElectraSafeMediaOptionInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 78 · function

```
FElectraSafeMediaOptionInterface::FElectraSafeMediaOptionInterface(IMediaOptions * InOwner)
```

AST · строки 78–81

```
79 Инициализирует — : Owner(InOwner) , OwnerObject(InOwner ? InOwner->ToUObject() : nullptr)
81 Пустое тело функции.
```

<a id="sym-448266"></a>

## FElectraSafeMediaOptionInterface::~FElectraSafeMediaOptionInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 82 · function

```
FElectraSafeMediaOptionInterface::~FElectraSafeMediaOptionInterface()
```

Передаёт управление ClearOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ClearOwner()
```

<a id="sym-448267"></a>

## FElectraSafeMediaOptionInterface::ClearOwner

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 86 · function

```
void FElectraSafeMediaOptionInterface::ClearOwner()
```

AST · строки 86–91

```
88 Объявляет — FScopeLock lock(&OwnerLock);
89 Записывает в Owner значение nullptr
90 Вызывает OwnerObject.Reset()
```

<a id="sym-448268"></a>

## FElectraSafeMediaOptionInterface::Lock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 92 · function

```
void FElectraSafeMediaOptionInterface::Lock()
```

Передаёт управление OwnerLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает OwnerLock.Lock()
```

<a id="sym-448269"></a>

## FElectraSafeMediaOptionInterface::Unlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 96 · function

```
void FElectraSafeMediaOptionInterface::Unlock()
```

Передаёт управление OwnerLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает OwnerLock.Unlock()
```

<a id="sym-448270"></a>

## FElectraSafeMediaOptionInterface::GetMediaOptionInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 100 · function

```
IMediaOptions * FElectraSafeMediaOptionInterface::GetMediaOptionInterface()
```

AST · строки 100–103

```
102 Возвращает OwnerObject.IsStale(true, true) ? nullptr : Owner
```

<a id="sym-448271"></a>

## FElectraSeekablePositions::FElectraSeekablePositions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 116 · function

```
FElectraSeekablePositions::FElectraSeekablePositions(const TArray<FTimespan> & InData)
```

AST · строки 116–116

```
116 Инициализирует — : Data(InData)
116 Пустое тело функции.
```

<a id="sym-448272"></a>

## FElectraSeekablePositions::~FElectraSeekablePositions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 117 · prototype

```
FElectraSeekablePositions::~FElectraSeekablePositions()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448273"></a>

## FElectraPlayerRuntimeFactory::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerInterface.h, строка 126 · prototype

```
UE_API TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FElectraPlayerRuntimeFactory::CreatePlayer(IMediaEventSink & InEventSink,FElectraPlayerSendAnalyticMetricsDelegate & InSendAnalyticMetricsDelegate,FElectraPlayerSendAnalyticMetricsPerMinuteDelegate & InSendAnalyticMetricsPerMinuteDelegate,FElectraPlayerReportVideoStreamingErrorDelegate & InReportVideoStreamingErrorDelegate,FElectraPlayerReportSubtitlesMetricsDelegate & InReportSubtitlesFileMetricsDelegate)
```

[Разбор связанной реализации](symbols-0441.md#sym-440530)

<a id="sym-448274"></a>

## IElectraPlayerRuntimeModule::IsInitialized

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerRuntimeModule.h, строка 20 · prototype

```
bool IElectraPlayerRuntimeModule::IsInitialized() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448275"></a>

## IElectraPlayerRuntimeModule::~IElectraPlayerRuntimeModule

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/IElectraPlayerRuntimeModule.h, строка 22 · prototype

```
IElectraPlayerRuntimeModule::~IElectraPlayerRuntimeModule()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448276"></a>

## IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Linux/ElectraPlayerResourceDelegate.h, строка 7 · prototype

```
IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448248)

<a id="sym-448277"></a>

## IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Windows/ElectraPlayerResourceDelegate.h, строка 11 · prototype

```
IElectraPlayerResourceDelegate::~IElectraPlayerResourceDelegate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448248)

<a id="sym-448278"></a>

## IElectraPlayerResourceDelegate::ExecuteCodeWithCopyCommandQueueUsage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Public/Windows/ElectraPlayerResourceDelegate.h, строка 13 · prototype

```
void IElectraPlayerResourceDelegate::ExecuteCodeWithCopyCommandQueueUsage(TFunction<void (ID3D12CommandQueue *)> && CodeToRun)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448279"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/ElectraProtronModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraProtron)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-448280"></a>

## FElectraProtronModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/ElectraProtronModule.cpp, строка 17 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FElectraProtronModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 17–20

```
19 Возвращает MakeShared<FElectraProtronPlayer, ESPMode::ThreadSafe>(EventSink)
```

<a id="sym-448281"></a>

## FElectraProtronModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/ElectraProtronModule.cpp, строка 22 · function

```
void FElectraProtronModule::StartupModule()
```

AST · строки 22–29

```
26 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraBase"))
27 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraSamples"))
28 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
```

<a id="sym-448282"></a>

## FElectraProtronModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/ElectraProtronModule.cpp, строка 30 · function

```
void FElectraProtronModule::ShutdownModule()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-448283"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/ElectraProtronPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraProtron,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-448284"></a>

## FElectraProtronPlayer::FElectraProtronPlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 13 · function

```
FElectraProtronPlayer::FElectraProtronPlayer(IMediaEventSink & InEventSink)
```

AST · строки 13–18

```
14 Инициализирует — : EventSink(InEventSink)
16 Записывает в CurrentState значение EMediaState::Closed
17 Записывает в CurrentStatus значение EMediaStatus::None
```

<a id="sym-448285"></a>

## FElectraProtronPlayer::~FElectraProtronPlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 20 · function

```
FElectraProtronPlayer::~FElectraProtronPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Close()
```

<a id="sym-448286"></a>

## FElectraProtronPlayer::Close

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 25 · function

```
void FElectraProtronPlayer::Close()
```

AST · строки 25–42

```
27 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> ToClose;
28 Вызывает Swap(CurrentPlayer, ToClose)
29 Записывает в CurrentState значение EMediaState::Closed
30 Записывает в CurrentStatus значение EMediaStatus::None
31 Вызывает CurrentURL.Empty()
32 Записывает в CurrentInternalState значение EInternalState::Closed
33 Если (ToClose.IsValid())
35   Вызывает ToClose->Close(FImpl::FCompletionDelegate())
36   Вызывает ToClose.Reset()
37   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
38   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
40 Вызывает CurrentTexturePool.Reset()
41 Вызывает CurrentAudioSamplePool.Reset()
```

<a id="sym-448287"></a>

## FElectraProtronPlayer::GetCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 44 · function

```
IMediaCache & FElectraProtronPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 44–47

```
46 Возвращает *this
```

<a id="sym-448288"></a>

## FElectraProtronPlayer::GetControls

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 49 · function

```
IMediaControls & FElectraProtronPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 49–52

```
51 Возвращает *this
```

<a id="sym-448289"></a>

## FElectraProtronPlayer::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 54 · function

```
FGuid FElectraProtronPlayer::GetPlayerPluginGUID() const
```

AST · строки 54–59

```
57 Объявляет — static FGuid PlayerPluginGUID(0x2899727b, 0xfc934ccb, 0x94119db7, 0x185741d8);
58 Возвращает PlayerPluginGUID
```

<a id="sym-448290"></a>

## FElectraProtronPlayer::GetSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 61 · function

```
IMediaSamples & FElectraProtronPlayer::GetSamples()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 61–64

```
63 Возвращает *this
```

<a id="sym-448291"></a>

## FElectraProtronPlayer::GetTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 66 · function

```
IMediaTracks & FElectraProtronPlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 66–69

```
68 Возвращает *this
```

<a id="sym-448292"></a>

## FElectraProtronPlayer::GetUrl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 71 · function

```
FString FElectraProtronPlayer::GetUrl() const
```

AST · строки 71–74

```
73 Возвращает CurrentURL
```

<a id="sym-448293"></a>

## FElectraProtronPlayer::GetView

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 76 · function

```
IMediaView & FElectraProtronPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 76–79

```
78 Возвращает *this
```

<a id="sym-448294"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 81 · function

```
bool FElectraProtronPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

AST · строки 81–128

```
85 Если (!InUrl.StartsWith(TEXT("file://")))
87   Записывает в LastError значение FString::Printf(TEXT("File to open does not start with the file:// scheme"))
88   Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastError)
89   Возвращает false
92 Если (CurrentPlayer.IsValid())
94   Вызывает Close()
97 Записывает в CurrentURL значение InUrl
100 Объявляет — FString Filename = CurrentURL.RightChop(7);
103 Записывает в CurrentPlayer значение MakeShared<FImpl, ESPMode::ThreadSafe>()
104 Записывает в CurrentState значение EMediaState::Preparing
105 Записывает в CurrentStatus значение EMediaStatus::Connecting
106 Записывает в CurrentInternalState значение EInternalState::Opening
107 Записывает в CurrentSequenceIndex значение 0
109 Записывает в CurrentTexturePool значение MakeShareable(new FElectraTextureSamplePool)
110 Записывает в CurrentAudioSamplePool значение MakeShareable(new FElectraAudioSamplePool)
112 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
113 Объявляет — FImpl::FOpenParam op;
114 Записывает в op.Filename значение Filename
115 Записывает в op.TexturePool значение CurrentTexturePool
116 Записывает в op.AudioSamplePool значение CurrentAudioSamplePool
117 Записывает в op.InitialPlaybackRange значение CurrentPlaybackRange
118 Вызывает CurrentPlayer->Open(op, FImpl::FCompletionDelegate::CreateSPLambda(AsShared(), [this](FImpl::ImplPointer InImpl) { if (InImpl == CurrentPlayer) { // Change the state to opened, whether successful or not, and let // the media thread do the state transition. CurrentInternalState = EInternalState::Opened; } }))
127 Возвращает true
```

<a id="sym-448295"></a>

## FElectraProtronPlayer::Open::__anon96a654dc0102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 119 · function

```
FElectraProtronPlayer::Open::__anon96a654dc0102(FImpl::ImplPointer InImpl)
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [this]
120 Если (InImpl == CurrentPlayer)
124   Записывает в CurrentInternalState значение EInternalState::Opened
```

<a id="sym-448296"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 130 · function

```
bool FElectraProtronPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-448297"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 135 · function

```
bool FElectraProtronPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

Возвращает результат Open с аргументами InUrl, InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–139

```
138 Возвращает Open(InUrl, InOptions)
```

<a id="sym-448298"></a>

## FElectraProtronPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 141 · function

```
FVariant FElectraProtronPlayer::GetMediaInfo(FName InInfoName) const
```

AST · строки 141–145

```
143 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
144 Возвращает Player.IsValid() ? Player->GetMediaInfo(InInfoName) : FVariant()
```

<a id="sym-448299"></a>

## FElectraProtronPlayer::GetPlayerFeatureFlag

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 148 · function

```
bool FElectraProtronPlayer::GetPlayerFeatureFlag(EFeatureFlag InWhichFeature) const
```

AST · строки 148–166

```
150 Выбор ветви — switch(InWhichFeature)
152   Ветка EFeatureFlag::AllowShutdownOnClose
153   Ветка EFeatureFlag::UsePlaybackTimingV2
154   Ветка EFeatureFlag::PlayerUsesInternalFlushOnSeek
155   Ветка EFeatureFlag::IsTrackSwitchSeamless
156   Ветка EFeatureFlag::PlayerSelectsDefaultTracks
158     Возвращает true
160   Ветка default
162     Возвращает IMediaPlayer::GetPlayerFeatureFlag(InWhichFeature)
```

<a id="sym-448300"></a>

## FElectraProtronPlayer::CheckForStateChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 169 · function

```
void FElectraProtronPlayer::CheckForStateChanges()
```

AST · строки 169–242

```
172 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
173 Если (CurrentInternalState == EInternalState::Opened)
176   Записывает в LastError значение Player->GetLastError()
177   Если (LastError.IsEmpty())
179     Записывает в CurrentInternalState значение EInternalState::Ready
180     Записывает в CurrentState значение EMediaState::Stopped
181     Записывает в CurrentStatus значение EMediaStatus::None
182     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
183     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
185   Иначе
187     Записывает в CurrentInternalState значение EInternalState::Failed
188     Записывает в CurrentState значение EMediaState::Error
189     Записывает в CurrentStatus значение EMediaStatus::None
190     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
191     Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastError)
196 Если (CurrentInternalState == EInternalState::Ready)
199   Если (LastError.IsEmpty())
201     Записывает в LastError значение Player->GetLastError()
202     Если (!LastError.IsEmpty())
204       Записывает в CurrentInternalState значение EInternalState::Failed
205       Записывает в CurrentState значение EMediaState::Error
206       Записывает в CurrentStatus значение EMediaStatus::None
207       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
208       Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastError)
209       Завершает вызов без значения
214   Объявляет — float CurrentRate = Player->GetRate();
215   Если (CurrentRate == 0.0f && (CurrentState == EMediaState::Playing || CurrentState == EMediaState::Stopped))
217     Объявляет — const EMediaState PreviousState = CurrentState;
218     Записывает в CurrentState значение EMediaState::Paused
219     Если (PreviousState == EMediaState::Playing)
221       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
224   Иначе
224     Если (CurrentRate != 0.0f && (CurrentState == EMediaState::Paused || CurrentState == EMediaState::Stopped))
226       Записывает в CurrentState значение EMediaState::Playing
227       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
231   Если (CurrentState == EMediaState::Playing)
233     Если (Player->HasReachedEnd())
235       Вызывает Player->SetRate(0.0f)
236       Записывает в CurrentState значение EMediaState::Paused
237       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackEndReached)
238       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
```

<a id="sym-448301"></a>

## FElectraProtronPlayer::TickFetch

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 245 · function

```
void FElectraProtronPlayer::TickFetch(FTimespan InDeltaTime,FTimespan InTimecode)
```

AST · строки 245–252

```
247 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
248 Если (Player.IsValid())
250   Вызывает Player->TickFetch(InDeltaTime, InTimecode)
```

<a id="sym-448302"></a>

## FElectraProtronPlayer::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 254 · function

```
void FElectraProtronPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

AST · строки 254–262

```
256 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
257 Если (Player.IsValid())
259   Вызывает Player->TickInput(InDeltaTime, InTimecode)
261 Вызывает CheckForStateChanges()
```

<a id="sym-448303"></a>

## FElectraProtronPlayer::GetInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 264 · function

```
FString FElectraProtronPlayer::GetInfo() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FString()
```

<a id="sym-448304"></a>

## FElectraProtronPlayer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 269 · function

```
FString FElectraProtronPlayer::GetStats() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает FString()
```

<a id="sym-448305"></a>

## FElectraProtronPlayer::CanControl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 274 · function

```
bool FElectraProtronPlayer::CanControl(EMediaControl InControl) const
```

AST · строки 274–297

```
276 Если (InControl == EMediaControl::BlockOnFetch)
278   Возвращает CurrentState == EMediaState::Playing || CurrentState == EMediaState::Paused
280 Иначе
280   Если (InControl == EMediaControl::Pause)
282     Возвращает CurrentState == EMediaState::Playing
284   Иначе
284     Если (InControl == EMediaControl::Resume)
286       Возвращает CurrentState == EMediaState::Paused || CurrentState == EMediaState::Stopped
288     Иначе
288       Если (InControl == EMediaControl::Seek || InControl == EMediaControl::Scrub)
290         Возвращает CurrentState == EMediaState::Playing || CurrentState == EMediaState::Paused || CurrentState == EMediaState::Stopped
292       Иначе
292         Если (InControl == EMediaControl::PlaybackRange)
294           Возвращает true
296 Возвращает false
```

<a id="sym-448306"></a>

## FElectraProtronPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 299 · function

```
FTimespan FElectraProtronPlayer::GetDuration() const
```

AST · строки 299–303

```
301 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
302 Возвращает Player.IsValid() ? Player->GetDuration() : FTimespan()
```

<a id="sym-448307"></a>

## FElectraProtronPlayer::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 305 · function

```
float FElectraProtronPlayer::GetRate() const
```

AST · строки 305–309

```
307 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
308 Возвращает Player.IsValid() ? Player->GetRate() : 0.0f
```

<a id="sym-448308"></a>

## FElectraProtronPlayer::GetState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 311 · function

```
EMediaState FElectraProtronPlayer::GetState() const
```

AST · строки 311–314

```
313 Возвращает CurrentState
```

<a id="sym-448309"></a>

## FElectraProtronPlayer::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 316 · function

```
EMediaStatus FElectraProtronPlayer::GetStatus() const
```

AST · строки 316–319

```
318 Возвращает CurrentStatus
```

<a id="sym-448310"></a>

## FElectraProtronPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 321 · function

```
TRangeSet<float> FElectraProtronPlayer::GetSupportedRates(EMediaRateThinning InThinning) const
```

AST · строки 321–325

```
323 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
324 Возвращает Player.IsValid() ? Player->GetSupportedRates(InThinning) : TRangeSet<float>()
```

<a id="sym-448311"></a>

## FElectraProtronPlayer::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 327 · function

```
FTimespan FElectraProtronPlayer::GetTime() const
```

AST · строки 327–331

```
329 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
330 Возвращает Player.IsValid() ? Player->GetTime() : FTimespan()
```

<a id="sym-448312"></a>

## FElectraProtronPlayer::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 333 · function

```
bool FElectraProtronPlayer::IsLooping() const
```

AST · строки 333–337

```
335 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
336 Возвращает Player.IsValid() ? Player->IsLooping() : false
```

<a id="sym-448313"></a>

## FElectraProtronPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 339 · function

```
bool FElectraProtronPlayer::Seek(const FTimespan & InTime,const FMediaSeekParams & InAdditionalParams)
```

AST · строки 339–356

```
341 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
342 Если (!Player.IsValid())
344   Возвращает false
346 Вызывает check(InAdditionalParams.NewSequenceIndex.IsSet())
347 Записывает в CurrentSequenceIndex значение InAdditionalParams.NewSequenceIndex.GetValue()
348 Объявляет — TOptional<int32> NewLoopIndex = 0;
349 Вызывает Player->Seek(InTime, CurrentSequenceIndex, NewLoopIndex)
354 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::SeekCompleted)
355 Возвращает true
```

<a id="sym-448314"></a>

## FElectraProtronPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 358 · function

```
bool FElectraProtronPlayer::SetLooping(bool bInLooping)
```

AST · строки 358–362

```
360 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
361 Возвращает Player.IsValid() ? Player->SetLooping(bInLooping) : false
```

<a id="sym-448315"></a>

## FElectraProtronPlayer::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 364 · function

```
bool FElectraProtronPlayer::SetRate(float InRate)
```

AST · строки 364–368

```
366 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
367 Возвращает Player.IsValid() ? Player->SetRate(InRate) : false
```

<a id="sym-448316"></a>

## FElectraProtronPlayer::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 370 · function

```
TRange<FTimespan> FElectraProtronPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

AST · строки 370–374

```
372 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
373 Возвращает Player.IsValid() ? Player->GetPlaybackTimeRange(InRangeToGet) : (InRangeToGet == EMediaTimeRangeType::Current && CurrentPlaybackRange.IsSet()) ? CurrentPlaybackRange.GetValue() :TRange<FTimespan>(FTimespan(0), GetDuration())
```

<a id="sym-448317"></a>

## FElectraProtronPlayer::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 376 · function

```
bool FElectraProtronPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

AST · строки 376–381

```
378 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
379 Записывает в CurrentPlaybackRange значение InTimeRange
380 Возвращает Player.IsValid() ? Player->SetPlaybackTimeRange(InTimeRange) : false
```

<a id="sym-448318"></a>

## FElectraProtronPlayer::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 383 · function

```
int32 FElectraProtronPlayer::GetNumTracks(EMediaTrackType InTrackType) const
```

AST · строки 383–387

```
385 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
386 Возвращает Player.IsValid() ? Player->GetNumTracks(InTrackType) : 0
```

<a id="sym-448319"></a>

## FElectraProtronPlayer::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 389 · function

```
int32 FElectraProtronPlayer::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 389–393

```
391 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
392 Возвращает Player.IsValid() ? Player->GetNumTrackFormats(InTrackType, InTrackIndex) : 0
```

<a id="sym-448320"></a>

## FElectraProtronPlayer::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 395 · function

```
int32 FElectraProtronPlayer::GetSelectedTrack(EMediaTrackType InTrackType) const
```

AST · строки 395–399

```
397 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
398 Возвращает Player.IsValid() ? Player->GetSelectedTrack(InTrackType) : -1
```

<a id="sym-448321"></a>

## FElectraProtronPlayer::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 401 · function

```
FText FElectraProtronPlayer::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 401–405

```
403 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
404 Возвращает Player.IsValid() ? Player->GetTrackDisplayName(InTrackType, InTrackIndex) : FText()
```

<a id="sym-448322"></a>

## FElectraProtronPlayer::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 407 · function

```
int32 FElectraProtronPlayer::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 407–411

```
409 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
410 Возвращает Player.IsValid() ? Player->GetTrackFormat(InTrackType, InTrackIndex) : 0
```

<a id="sym-448323"></a>

## FElectraProtronPlayer::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 413 · function

```
FString FElectraProtronPlayer::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 413–417

```
415 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
416 Возвращает Player.IsValid() ? Player->GetTrackLanguage(InTrackType, InTrackIndex) : FString()
```

<a id="sym-448324"></a>

## FElectraProtronPlayer::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 419 · function

```
FString FElectraProtronPlayer::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 419–423

```
421 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
422 Возвращает Player.IsValid() ? Player->GetTrackName(InTrackType, InTrackIndex) : FString()
```

<a id="sym-448325"></a>

## FElectraProtronPlayer::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 425 · function

```
bool FElectraProtronPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 425–429

```
427 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
428 Возвращает Player.IsValid() ? Player->GetVideoTrackFormat(InTrackIndex, InFormatIndex, OutFormat) : false
```

<a id="sym-448326"></a>

## FElectraProtronPlayer::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 431 · function

```
bool FElectraProtronPlayer::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 431–435

```
433 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
434 Возвращает Player.IsValid() ? Player->GetAudioTrackFormat(InTrackIndex, InFormatIndex, OutFormat) : false
```

<a id="sym-448327"></a>

## FElectraProtronPlayer::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 437 · function

```
bool FElectraProtronPlayer::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

AST · строки 437–441

```
439 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
440 Возвращает Player.IsValid() ? Player->SelectTrack(InTrackType, InTrackIndex) : false
```

<a id="sym-448328"></a>

## FElectraProtronPlayer::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 443 · function

```
bool FElectraProtronPlayer::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

AST · строки 443–447

```
445 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
446 Возвращает Player.IsValid() ? Player->SetTrackFormat(InTrackType, InTrackIndex, InFormatIndex) : false
```

<a id="sym-448329"></a>

## FElectraProtronPlayer::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 449 · function

```
TOptional<FTimespan> FElectraProtronPlayer::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

AST · строки 449–453

```
451 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
452 Возвращает Player.IsValid() ? Player->GetTrackDuration(InTrackType, InTrackIndex) : TOptional<FTimespan>()
```

<a id="sym-448330"></a>

## FElectraProtronPlayer::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 455 · function

```
bool FElectraProtronPlayer::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 455–459

```
457 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
458 Возвращает Player.IsValid() ? Player->QueryCacheState(InState, OutTimeRanges) : false
```

<a id="sym-448331"></a>

## FElectraProtronPlayer::GetSampleCount

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 461 · function

```
int32 FElectraProtronPlayer::GetSampleCount(EMediaCacheState InState) const
```

AST · строки 461–465

```
463 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
464 Возвращает Player.IsValid() ? Player->GetSampleCount(InState) : 0
```

<a id="sym-448332"></a>

## FElectraProtronPlayer::FetchBestVideoSampleForTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 469 · function

```
IMediaSamples::EFetchBestSampleResult FElectraProtronPlayer::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & InTimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bInReverse,bool bInConsistentResult)
```

AST · строки 469–473

```
471 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
472 Возвращает Player.IsValid() ? Player->FetchBestVideoSampleForTimeRange(InTimeRange, OutSample, bInReverse, bInConsistentResult) : IMediaSamples::EFetchBestSampleResult::NoSample
```

<a id="sym-448333"></a>

## FElectraProtronPlayer::FetchAudio

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 474 · function

```
bool FElectraProtronPlayer::FetchAudio(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 474–478

```
476 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
477 Возвращает Player.IsValid() ? Player->FetchAudio(InTimeRange, OutSample) : false
```

<a id="sym-448334"></a>

## FElectraProtronPlayer::FetchCaption

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 479 · function

```
bool FElectraProtronPlayer::FetchCaption(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 479–483

```
481 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
482 Возвращает Player.IsValid() ? Player->FetchCaption(InTimeRange, OutSample) : false
```

<a id="sym-448335"></a>

## FElectraProtronPlayer::FetchMetadata

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 484 · function

```
bool FElectraProtronPlayer::FetchMetadata(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 484–488

```
486 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
487 Возвращает Player.IsValid() ? Player->FetchMetadata(InTimeRange, OutSample) : false
```

<a id="sym-448336"></a>

## FElectraProtronPlayer::FetchSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 489 · function

```
bool FElectraProtronPlayer::FetchSubtitle(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 489–493

```
491 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
492 Возвращает Player.IsValid() ? Player->FetchSubtitle(InTimeRange, OutSample) : false
```

<a id="sym-448337"></a>

## FElectraProtronPlayer::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 494 · function

```
void FElectraProtronPlayer::FlushSamples()
```

AST · строки 494–501

```
496 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
497 Если (Player.IsValid())
499   Вызывает Player->FlushSamples()
```

<a id="sym-448338"></a>

## FElectraProtronPlayer::SetMinExpectedNextSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 502 · function

```
void FElectraProtronPlayer::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

AST · строки 502–509

```
504 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
505 Если (Player.IsValid())
507   Вызывает Player->SetMinExpectedNextSequenceIndex(InNextSequenceIndex)
```

<a id="sym-448339"></a>

## FElectraProtronPlayer::PeekVideoSampleTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 510 · function

```
bool FElectraProtronPlayer::PeekVideoSampleTime(FMediaTimeStamp & OutTimeStamp)
```

AST · строки 510–514

```
512 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
513 Возвращает Player.IsValid() ? Player->PeekVideoSampleTime(OutTimeStamp) : false
```

<a id="sym-448340"></a>

## FElectraProtronPlayer::CanReceiveVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 515 · function

```
bool FElectraProtronPlayer::CanReceiveVideoSamples(uint32 Num) const
```

AST · строки 515–519

```
517 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
518 Возвращает Player.IsValid() ? Player->CanReceiveVideoSamples(Num) : false
```

<a id="sym-448341"></a>

## FElectraProtronPlayer::CanReceiveAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 520 · function

```
bool FElectraProtronPlayer::CanReceiveAudioSamples(uint32 Num) const
```

AST · строки 520–524

```
522 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
523 Возвращает Player.IsValid() ? Player->CanReceiveAudioSamples(Num) : false
```

<a id="sym-448342"></a>

## FElectraProtronPlayer::CanReceiveSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 525 · function

```
bool FElectraProtronPlayer::CanReceiveSubtitleSamples(uint32 Num) const
```

AST · строки 525–529

```
527 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
528 Возвращает Player.IsValid() ? Player->CanReceiveSubtitleSamples(Num) : false
```

<a id="sym-448343"></a>

## FElectraProtronPlayer::CanReceiveCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 530 · function

```
bool FElectraProtronPlayer::CanReceiveCaptionSamples(uint32 Num) const
```

AST · строки 530–534

```
532 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
533 Возвращает Player.IsValid() ? Player->CanReceiveCaptionSamples(Num) : false
```

<a id="sym-448344"></a>

## FElectraProtronPlayer::CanReceiveMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 535 · function

```
bool FElectraProtronPlayer::CanReceiveMetadataSamples(uint32 Num) const
```

AST · строки 535–539

```
537 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
538 Возвращает Player.IsValid() ? Player->CanReceiveMetadataSamples(Num) : false
```

<a id="sym-448345"></a>

## FElectraProtronPlayer::NumAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 540 · function

```
int32 FElectraProtronPlayer::NumAudioSamples() const
```

AST · строки 540–544

```
542 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
543 Возвращает Player.IsValid() ? Player->NumAudioSamples() : 0
```

<a id="sym-448346"></a>

## FElectraProtronPlayer::NumCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 545 · function

```
int32 FElectraProtronPlayer::NumCaptionSamples() const
```

AST · строки 545–549

```
547 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
548 Возвращает Player.IsValid() ? Player->NumCaptionSamples() : 0
```

<a id="sym-448347"></a>

## FElectraProtronPlayer::NumMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 550 · function

```
int32 FElectraProtronPlayer::NumMetadataSamples() const
```

AST · строки 550–554

```
552 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
553 Возвращает Player.IsValid() ? Player->NumMetadataSamples() : 0
```

<a id="sym-448348"></a>

## FElectraProtronPlayer::NumSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 555 · function

```
int32 FElectraProtronPlayer::NumSubtitleSamples() const
```

AST · строки 555–559

```
557 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
558 Возвращает Player.IsValid() ? Player->NumSubtitleSamples() : 0
```

<a id="sym-448349"></a>

## FElectraProtronPlayer::NumVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.cpp, строка 560 · function

```
int32 FElectraProtronPlayer::NumVideoSamples() const
```

AST · строки 560–564

```
562 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> Player(GetCurrentPlayer());
563 Возвращает Player.IsValid() ? Player->NumVideoSamples() : 0
```

<a id="sym-448350"></a>

## FElectraProtronPlayer::FElectraProtronPlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 42 · prototype

```
FElectraProtronPlayer::FElectraProtronPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0449.md#sym-448284)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-448351"></a>

## FElectraProtronPlayer::~FElectraProtronPlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 45 · prototype

```
FElectraProtronPlayer::~FElectraProtronPlayer()
```

[Разбор связанной реализации](symbols-0449.md#sym-448285)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-448352"></a>

## FElectraProtronPlayer::Close

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 51 · prototype

```
void FElectraProtronPlayer::Close()
```

[Разбор связанной реализации](symbols-0449.md#sym-448286)

<a id="sym-448353"></a>

## FElectraProtronPlayer::GetCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 52 · prototype

```
IMediaCache & FElectraProtronPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0449.md#sym-448287)

<a id="sym-448354"></a>

## FElectraProtronPlayer::GetControls

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 53 · prototype

```
IMediaControls & FElectraProtronPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0449.md#sym-448288)

<a id="sym-448355"></a>

## FElectraProtronPlayer::GetInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 54 · prototype

```
FString FElectraProtronPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448303)

<a id="sym-448356"></a>

## FElectraProtronPlayer::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 55 · prototype

```
FGuid FElectraProtronPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448289)

<a id="sym-448357"></a>

## FElectraProtronPlayer::GetSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 56 · prototype

```
IMediaSamples & FElectraProtronPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0449.md#sym-448290)

<a id="sym-448358"></a>

## FElectraProtronPlayer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 57 · prototype

```
FString FElectraProtronPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448304)

<a id="sym-448359"></a>

## FElectraProtronPlayer::GetTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 58 · prototype

```
IMediaTracks & FElectraProtronPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0449.md#sym-448291)

<a id="sym-448360"></a>

## FElectraProtronPlayer::GetUrl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 59 · prototype

```
FString FElectraProtronPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448292)

<a id="sym-448361"></a>

## FElectraProtronPlayer::GetView

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 60 · prototype

```
IMediaView & FElectraProtronPlayer::GetView()
```

[Разбор связанной реализации](symbols-0449.md#sym-448293)

<a id="sym-448362"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 61 · prototype

```
bool FElectraProtronPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0449.md#sym-448294)

<a id="sym-448363"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 62 · prototype

```
bool FElectraProtronPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive,const FString & InOriginalUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0449.md#sym-448296)

<a id="sym-448364"></a>

## FElectraProtronPlayer::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 63 · prototype

```
bool FElectraProtronPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions)
```

[Разбор связанной реализации](symbols-0449.md#sym-448297)

<a id="sym-448365"></a>

## FElectraProtronPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 64 · prototype

```
FVariant FElectraProtronPlayer::GetMediaInfo(FName InInfoName) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448298)

<a id="sym-448366"></a>

## FElectraProtronPlayer::GetPlayerFeatureFlag

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 65 · prototype

```
bool FElectraProtronPlayer::GetPlayerFeatureFlag(EFeatureFlag InWhichFeature) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448299)

<a id="sym-448367"></a>

## FElectraProtronPlayer::TickFetch

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 66 · prototype

```
void FElectraProtronPlayer::TickFetch(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0449.md#sym-448301)

<a id="sym-448368"></a>

## FElectraProtronPlayer::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 67 · prototype

```
void FElectraProtronPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0449.md#sym-448302)

<a id="sym-448369"></a>

## FElectraProtronPlayer::CanControl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 71 · prototype

```
bool FElectraProtronPlayer::CanControl(EMediaControl InControl) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448305)

Комментарий исходника

```
~ IMediaControls interface
```

<a id="sym-448370"></a>

## FElectraProtronPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 72 · prototype

```
FTimespan FElectraProtronPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448306)

<a id="sym-448371"></a>

## FElectraProtronPlayer::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 73 · prototype

```
float FElectraProtronPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448307)

<a id="sym-448372"></a>

## FElectraProtronPlayer::GetState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 74 · prototype

```
EMediaState FElectraProtronPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448308)

<a id="sym-448373"></a>

## FElectraProtronPlayer::GetStatus

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 75 · prototype

```
EMediaStatus FElectraProtronPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448309)

<a id="sym-448374"></a>

## FElectraProtronPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 76 · prototype

```
TRangeSet<float> FElectraProtronPlayer::GetSupportedRates(EMediaRateThinning InThinning) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448310)

<a id="sym-448375"></a>

## FElectraProtronPlayer::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 77 · prototype

```
FTimespan FElectraProtronPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448311)

<a id="sym-448376"></a>

## FElectraProtronPlayer::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 78 · prototype

```
bool FElectraProtronPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448312)

<a id="sym-448377"></a>

## FElectraProtronPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 79 · function

```
bool FElectraProtronPlayer::Seek(const FTimespan & Time)
```

AST · строки 79–80

```
80 Вызывает check(!"You have to call the override with additional options!")
80 Возвращает false
```

<a id="sym-448378"></a>

## FElectraProtronPlayer::Seek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 81 · prototype

```
bool FElectraProtronPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

[Разбор связанной реализации](symbols-0449.md#sym-448313)

<a id="sym-448379"></a>

## FElectraProtronPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 82 · prototype

```
bool FElectraProtronPlayer::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-0449.md#sym-448314)

<a id="sym-448380"></a>

## FElectraProtronPlayer::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 83 · prototype

```
bool FElectraProtronPlayer::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448315)

<a id="sym-448381"></a>

## FElectraProtronPlayer::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 84 · prototype

```
TRange<FTimespan> FElectraProtronPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448316)

<a id="sym-448382"></a>

## FElectraProtronPlayer::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 85 · prototype

```
bool FElectraProtronPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448317)

<a id="sym-448383"></a>

## FElectraProtronPlayer::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 89 · prototype

```
bool FElectraProtronPlayer::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448326)

Комментарий исходника

```
~ IMediaTracks interface
```

<a id="sym-448384"></a>

## FElectraProtronPlayer::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 90 · prototype

```
int32 FElectraProtronPlayer::GetNumTracks(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448318)

<a id="sym-448385"></a>

## FElectraProtronPlayer::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 91 · prototype

```
int32 FElectraProtronPlayer::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448319)

<a id="sym-448386"></a>

## FElectraProtronPlayer::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 92 · prototype

```
int32 FElectraProtronPlayer::GetSelectedTrack(EMediaTrackType InTrackType) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448320)

<a id="sym-448387"></a>

## FElectraProtronPlayer::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 93 · prototype

```
FText FElectraProtronPlayer::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448321)

<a id="sym-448388"></a>

## FElectraProtronPlayer::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 94 · prototype

```
int32 FElectraProtronPlayer::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448322)

<a id="sym-448389"></a>

## FElectraProtronPlayer::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 95 · prototype

```
FString FElectraProtronPlayer::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448323)

<a id="sym-448390"></a>

## FElectraProtronPlayer::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 96 · prototype

```
FString FElectraProtronPlayer::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448324)

<a id="sym-448391"></a>

## FElectraProtronPlayer::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 97 · prototype

```
bool FElectraProtronPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448325)

<a id="sym-448392"></a>

## FElectraProtronPlayer::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 98 · prototype

```
bool FElectraProtronPlayer::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448327)

<a id="sym-448393"></a>

## FElectraProtronPlayer::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 99 · prototype

```
bool FElectraProtronPlayer::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448328)

<a id="sym-448394"></a>

## FElectraProtronPlayer::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 100 · prototype

```
TOptional<FTimespan> FElectraProtronPlayer::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448329)

<a id="sym-448395"></a>

## FElectraProtronPlayer::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 103 · prototype

```
bool FElectraProtronPlayer::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448330)

Комментарий исходника

```
~ IMediaCache interface
```

<a id="sym-448396"></a>

## FElectraProtronPlayer::GetSampleCount

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 104 · prototype

```
int32 FElectraProtronPlayer::GetSampleCount(EMediaCacheState InState) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448331)

<a id="sym-448397"></a>

## FElectraProtronPlayer::FetchBestVideoSampleForTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 107 · prototype

```
EFetchBestSampleResult FElectraProtronPlayer::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & InTimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bInReverse,bool bInConsistentResult)
```

[Разбор связанной реализации](symbols-0449.md#sym-448332)

Комментарий исходника

```
~ IMediaSamples interface
```

<a id="sym-448398"></a>

## FElectraProtronPlayer::FetchAudio

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 108 · prototype

```
bool FElectraProtronPlayer::FetchAudio(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448333)

<a id="sym-448399"></a>

## FElectraProtronPlayer::FetchCaption

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 109 · prototype

```
bool FElectraProtronPlayer::FetchCaption(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448334)

<a id="sym-448400"></a>

## FElectraProtronPlayer::FetchMetadata

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 110 · prototype

```
bool FElectraProtronPlayer::FetchMetadata(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448335)

<a id="sym-448401"></a>

## FElectraProtronPlayer::FetchSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 111 · prototype

```
bool FElectraProtronPlayer::FetchSubtitle(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448336)

<a id="sym-448402"></a>

## FElectraProtronPlayer::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 112 · prototype

```
void FElectraProtronPlayer::FlushSamples()
```

[Разбор связанной реализации](symbols-0449.md#sym-448337)

<a id="sym-448403"></a>

## FElectraProtronPlayer::SetMinExpectedNextSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 113 · prototype

```
void FElectraProtronPlayer::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448338)

<a id="sym-448404"></a>

## FElectraProtronPlayer::PeekVideoSampleTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 114 · prototype

```
bool FElectraProtronPlayer::PeekVideoSampleTime(FMediaTimeStamp & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0449.md#sym-448339)

<a id="sym-448405"></a>

## FElectraProtronPlayer::CanReceiveVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 115 · prototype

```
bool FElectraProtronPlayer::CanReceiveVideoSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448340)

<a id="sym-448406"></a>

## FElectraProtronPlayer::CanReceiveAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 116 · prototype

```
bool FElectraProtronPlayer::CanReceiveAudioSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448341)

<a id="sym-448407"></a>

## FElectraProtronPlayer::CanReceiveSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 117 · prototype

```
bool FElectraProtronPlayer::CanReceiveSubtitleSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448342)

<a id="sym-448408"></a>

## FElectraProtronPlayer::CanReceiveCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 118 · prototype

```
bool FElectraProtronPlayer::CanReceiveCaptionSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448343)

<a id="sym-448409"></a>

## FElectraProtronPlayer::CanReceiveMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 119 · prototype

```
bool FElectraProtronPlayer::CanReceiveMetadataSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448344)

<a id="sym-448410"></a>

## FElectraProtronPlayer::NumAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 120 · prototype

```
int32 FElectraProtronPlayer::NumAudioSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448345)

<a id="sym-448411"></a>

## FElectraProtronPlayer::NumCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 121 · prototype

```
int32 FElectraProtronPlayer::NumCaptionSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448346)

<a id="sym-448412"></a>

## FElectraProtronPlayer::NumMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 122 · prototype

```
int32 FElectraProtronPlayer::NumMetadataSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448347)

<a id="sym-448413"></a>

## FElectraProtronPlayer::NumSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 123 · prototype

```
int32 FElectraProtronPlayer::NumSubtitleSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448348)

<a id="sym-448414"></a>

## FElectraProtronPlayer::NumVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 124 · prototype

```
int32 FElectraProtronPlayer::NumVideoSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448349)

<a id="sym-448415"></a>

## FElectraProtronPlayer::GetCurrentPlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 129 · function

```
TSharedPtr<FImpl,ESPMode::ThreadSafe> FElectraProtronPlayer::GetCurrentPlayer() const
```

AST · строки 129–132

```
131 Возвращает CurrentPlayer
```

<a id="sym-448416"></a>

## FElectraProtronPlayer::CheckForStateChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayer.h, строка 142 · prototype

```
void FElectraProtronPlayer::CheckForStateChanges()
```

[Разбор связанной реализации](symbols-0449.md#sym-448300)

<a id="sym-448417"></a>

## FProtronVideoCache::FProtronVideoCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 5 · function

```
FProtronVideoCache::FProtronVideoCache()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-448418"></a>

## FProtronVideoCache::SetMaxFramesToCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 9 · function

```
void FProtronVideoCache::SetMaxFramesToCache(int32 InNumVideoFramesToCacheAhead,int32 InNumVideoFramesToCacheBehind)
```

AST · строки 9–15

```
11 Записывает в NumVideoFramesToCacheAhead значение InNumVideoFramesToCacheAhead
12 Записывает в NumVideoFramesToCacheBehind значение InNumVideoFramesToCacheBehind
13 Записывает в MaxFramesToCache значение NumVideoFramesToCacheAhead + NumVideoFramesToCacheBehind
14 Вызывает Empty()
```

<a id="sym-448419"></a>

## FProtronVideoCache::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 17 · function

```
void FProtronVideoCache::SetPlaybackRange(TRange<FTimespan> InRange)
```

AST · строки 17–31

```
19 Объявляет — FScopeLock lock(&Lock);
20 Записывает в PlaybackRange значение MoveTemp(InRange)
21 Записывает в PlaybackRangeEndInclusive значение PlaybackRange.GetUpperBoundValue() - FTimespan(1)
22 Цикл с условием — while(Entries.Num() && !Entries[0].RawRange.Overlaps(PlaybackRange))
24   Вызывает Entries.RemoveAt(0)
26 Объявляет — TRange<FTimespan> TempInclusiveRange(PlaybackRange.GetLowerBoundValue(), PlaybackRange.GetUpperBoundValue() + FTimespan(1));
27 Цикл с условием — while(Entries.Num() && !Entries.Last().RawRange.Overlaps(TempInclusiveRange))
29   Вызывает Entries.Pop()
```

<a id="sym-448420"></a>

## FProtronVideoCache::SeekIssuedTo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 33 · function

```
void FProtronVideoCache::SeekIssuedTo(FTimespan InNewPosition)
```

AST · строки 33–56

```
35 Объявляет — FScopeLock lock(&Lock);
36 Вызывает CurrentReadTime.Reset()
39 Объявляет — int32 Idx = INDEX_NONE;
40 Цикл — for(int32 i=0,iMax=Entries.Num(); i<iMax; ++i)
42   Если (Entries[i].RawRange.Contains(InNewPosition))
44     Записывает в Idx значение i
45     Выходит из ближайшего цикла или switch — break;
48 Если (Idx != INDEX_NONE)
50   Вызывает PerformMaintenance(Idx, true, false)
52 Иначе
54   Вызывает Entries.Empty()
```

<a id="sym-448421"></a>

## FProtronVideoCache::SetPlaybackRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 58 · function

```
void FProtronVideoCache::SetPlaybackRate(float InNewRate)
```

AST · строки 58–62

```
60 Объявляет — FScopeLock lock(&Lock);
61 Записывает в PlaybackRate значение InNewRate
```

<a id="sym-448422"></a>

## FProtronVideoCache::Find

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 64 · function

```
int32 FProtronVideoCache::Find(FTimespan InPTS)
```

AST · строки 64–75

```
66 Объявляет — FScopeLock lock(&Lock);
67 Цикл — for(int32 i=0,iMax=Entries.Num(); i<iMax; ++i)
69   Если (Entries[i].RawRange.GetLowerBoundValue() == InPTS)
71     Возвращает i
74 Возвращает INDEX_NONE
```

<a id="sym-448423"></a>

## FProtronVideoCache::Contains

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 77 · function

```
bool FProtronVideoCache::Contains(FTimespan InPTS)
```

AST · строки 77–80

```
79 Возвращает Find(InPTS) != INDEX_NONE
```

<a id="sym-448424"></a>

## FProtronVideoCache::CanAccept

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 82 · function

```
bool FProtronVideoCache::CanAccept(FTimespan InPTS)
```

AST · строки 82–121

```
84 Объявляет — FScopeLock lock(&Lock);
87 Если (!CurrentReadTime.IsSet())
89   Возвращает true
93 Если (Contains(InPTS))
95   Возвращает true
99 Если (Entries.Num() >= MaxFramesToCache)
101   Возвращает false
105 Объявляет — int32 CurrentReadTimeIndex = Find(CurrentReadTime.GetValue());
106 Вызывает check(CurrentReadTimeIndex != INDEX_NONE)
109 Объявляет — TArray<int32> DummyIndices;
110 Объявляет — int32 DummyWrapIndex;
111 Если (PlaybackRate >= 0.0f)
113   Объявляет — int32 HaveFuture = GetConsecutiveFutureSamples(DummyIndices, DummyWrapIndex, CurrentReadTimeIndex, true);
114   Возвращает HaveFuture < NumVideoFramesToCacheAhead
116 Иначе
118   Объявляет — int32 HavePrevious = GetConsecutivePreviousSamples(DummyIndices, DummyWrapIndex, CurrentReadTimeIndex, true);
119   Возвращает HavePrevious < NumVideoFramesToCacheAhead
```

<a id="sym-448425"></a>

## FProtronVideoCache::Empty

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 123 · function

```
void FProtronVideoCache::Empty()
```

AST · строки 123–128

```
125 Объявляет — FScopeLock lock(&Lock);
126 Вызывает Entries.Empty()
127 Вызывает CurrentReadTime.Reset()
```

<a id="sym-448426"></a>

## FProtronVideoCache::GetFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 130 · function

```
FProtronVideoCache::EGetResult FProtronVideoCache::GetFrame(TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutFrame,const TRange<FMediaTimeStamp> & InTimeRange,bool bIsLooping,bool bInReverse,bool bInUseFirstMatch)
```

AST · строки 130–339

```
132 Объявляет — auto WrappedModulo = [](FTimespan InTime, FTimespan InDuration) -> FTimespan { return (InTime >= FTimespan::Zero()) ? (InTime % InDuration) : (InDuration + (InTime % InDuration)); };
142 Объявляет — TRange<FMediaTimeStamp> AdjustedTimeRange(InTimeRange);
143 Если (AdjustedTimeRange.GetLowerBoundValue().GetTime() < PlaybackRange.GetLowerBoundValue())
145   Вызывает check(!"not handled")
149 Если (AdjustedTimeRange.GetLowerBoundValue().GetTime() > PlaybackRangeEndInclusive || AdjustedTimeRange.GetUpperBoundValue().GetTime() > PlaybackRangeEndInclusive)
151   Вызывает check(!bInReverse)
152   Объявляет — FTimespan s0 = WrappedModulo(AdjustedTimeRange.GetLowerBoundValue().GetTime(), PlaybackRange.GetUpperBoundValue());
153   Объявляет — FTimespan s1 = WrappedModulo(AdjustedTimeRange.GetUpperBoundValue().GetTime(), PlaybackRange.GetUpperBoundValue());
154   Если (s0 < AdjustedTimeRange.GetLowerBoundValue().GetTime())
156     Вызывает AdjustedTimeRange.SetLowerBoundValue(FMediaTimeStamp(s0, AdjustedTimeRange.GetLowerBoundValue().GetSequenceIndex(), AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex() + 1))
158   Если (s1 < AdjustedTimeRange.GetUpperBoundValue().GetTime())
160     Вызывает AdjustedTimeRange.SetUpperBoundValue(FMediaTimeStamp(s1, AdjustedTimeRange.GetUpperBoundValue().GetSequenceIndex(), AdjustedTimeRange.GetUpperBoundValue().GetLoopIndex() + 1))
164 Объявляет — TArray<TRange<FTimespan>> RangesToCheck;
165 Объявляет — TArray<int32> LoopIndices;
167 Если (AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex() == AdjustedTimeRange.GetUpperBoundValue().GetLoopIndex())
170   Вызывает RangesToCheck.Emplace(TRange<FTimespan>(AdjustedTimeRange.GetLowerBoundValue().GetTime(), AdjustedTimeRange.GetUpperBoundValue().GetTime()))
171   Вызывает LoopIndices.Emplace(AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex())
174 Иначе
174   Если (AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex() < AdjustedTimeRange.GetUpperBoundValue().GetLoopIndex())
176     Вызывает RangesToCheck.Emplace(TRange<FTimespan>(AdjustedTimeRange.GetLowerBoundValue().GetTime(), PlaybackRange.GetUpperBoundValue()))
177     Вызывает RangesToCheck.Emplace(TRange<FTimespan>(FTimespan::Zero(), AdjustedTimeRange.GetUpperBoundValue().GetTime()))
178     Вызывает LoopIndices.Emplace(AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex())
179     Вызывает LoopIndices.Emplace(AdjustedTimeRange.GetUpperBoundValue().GetLoopIndex())
182   Иначе
184     Вызывает RangesToCheck.Emplace(TRange<FTimespan>(FTimespan::Zero(), AdjustedTimeRange.GetLowerBoundValue().GetTime()))
185     Вызывает RangesToCheck.Emplace(TRange<FTimespan>(AdjustedTimeRange.GetUpperBoundValue().GetTime(), PlaybackRange.GetUpperBoundValue()))
186     Вызывает LoopIndices.Emplace(AdjustedTimeRange.GetLowerBoundValue().GetLoopIndex())
187     Вызывает LoopIndices.Emplace(AdjustedTimeRange.GetUpperBoundValue().GetLoopIndex())
190 Объявляет — FScopeLock lock(&Lock);
192 Объявляет — FTimespan OverlapDuration(FTimespan::Zero());
193 Объявляет — int32 BestIndex = INDEX_NONE;
194 Объявляет — TOptional<int32> LoopIndex;
197 Если (!bInReverse)
200   Если (!bInUseFirstMatch)
204     Цикл — for(int32 nSubRangeIdx=RangesToCheck.Num()-1; nSubRangeIdx>=0; --nSubRangeIdx)
206       Объявляет — const TRange<FTimespan>& TimeRange(RangesToCheck[nSubRangeIdx]);
207       Цикл — for(int32 SmpIdx=Entries.Num()-1; SmpIdx>=0; --SmpIdx)
209         Если (TimeRange.Overlaps(Entries[SmpIdx].RawRange))
211           Объявляет — FTimespan Overlap(TRange<FTimespan>::Intersection(Entries[SmpIdx].RawRange, TimeRange).Size<FTimespan>());
213           Если (BestIndex == INDEX_NONE || Overlap > OverlapDuration)
215             Записывает в OverlapDuration значение Overlap
216             Записывает в BestIndex значение SmpIdx
217             Записывает в LoopIndex значение LoopIndices[nSubRangeIdx]
219           Иначе
221             Выходит из ближайшего цикла или switch — break;
227   Иначе
230     Цикл — for(int32 nSubRangeIdx=0; nSubRangeIdx<RangesToCheck.Num(); ++nSubRangeIdx)
232       Объявляет — const TRange<FTimespan>& TimeRange(RangesToCheck[nSubRangeIdx]);
233       Цикл — for(int32 SmpIdx=0; SmpIdx<Entries.Num(); ++SmpIdx)
235         Если (TimeRange.Overlaps(Entries[SmpIdx].RawRange))
237           Объявляет — FTimespan Overlap(TRange<FTimespan>::Intersection(Entries[SmpIdx].RawRange, TimeRange).Size<FTimespan>());
239           Если (BestIndex == INDEX_NONE || Overlap > OverlapDuration)
241             Записывает в OverlapDuration значение Overlap
242             Записывает в BestIndex значение SmpIdx
243             Записывает в LoopIndex значение LoopIndices[nSubRangeIdx]
245           Иначе
247             Выходит из ближайшего цикла или switch — break;
255 Иначе
258   Если (!bInUseFirstMatch)
262     Цикл — for(int32 nSubRangeIdx=RangesToCheck.Num()-1; nSubRangeIdx>=0; --nSubRangeIdx)
264       Объявляет — const TRange<FTimespan>& TimeRange(RangesToCheck[nSubRangeIdx]);
265       Цикл — for(int32 SmpIdx=0; SmpIdx<Entries.Num(); ++SmpIdx)
267         Если (TimeRange.Overlaps(Entries[SmpIdx].RawRange))
269           Объявляет — FTimespan Overlap(TRange<FTimespan>::Intersection(Entries[SmpIdx].RawRange, TimeRange).Size<FTimespan>());
271           Если (BestIndex == INDEX_NONE || Overlap > OverlapDuration)
273             Записывает в OverlapDuration значение Overlap
274             Записывает в BestIndex значение SmpIdx
275             Записывает в LoopIndex значение LoopIndices[nSubRangeIdx]
277           Иначе
279             Выходит из ближайшего цикла или switch — break;
285   Иначе
289     Цикл — for(int32 nSubRangeIdx=0; nSubRangeIdx<RangesToCheck.Num(); ++nSubRangeIdx)
291       Объявляет — const TRange<FTimespan>& TimeRange(RangesToCheck[nSubRangeIdx]);
292       Цикл — for(int32 SmpIdx=Entries.Num()-1; SmpIdx>=0; --SmpIdx)
294         Если (TimeRange.Overlaps(Entries[SmpIdx].RawRange))
296           Объявляет — FTimespan Overlap(TRange<FTimespan>::Intersection(Entries[SmpIdx].RawRange, TimeRange).Size<FTimespan>());
298           Если (BestIndex == INDEX_NONE || Overlap > OverlapDuration)
300             Записывает в OverlapDuration значение Overlap
301             Записывает в BestIndex значение SmpIdx
302             Записывает в LoopIndex значение LoopIndices[nSubRangeIdx]
304           Иначе
306             Выходит из ближайшего цикла или switch — break;
316 Если (BestIndex != INDEX_NONE)
318   Записывает в OutFrame значение Entries[BestIndex].Frame
320   Вызывает check(LoopIndex.IsSet())
321   Вызывает static_cast<FElectraTextureSample*>(OutFrame.Get())->SetTime(FMediaTimeStamp(OutFrame->GetTime().GetTime(), AdjustedTimeRange.GetLowerBoundValue().GetSequenceIndex(), LoopIndex.GetValue()))
323   Записывает в CurrentReadTime значение Entries[BestIndex].RawRange.GetLowerBoundValue()
325   Вызывает PerformMaintenance(BestIndex, bIsLooping, bInReverse)
326   Возвращает EGetResult::Hit
329 Иначе
332   Если (Entries.Num())
334     Вызывает Empty()
335     Возвращает EGetResult::PurgedEmpty
337   Возвращает EGetResult::Miss
```

<a id="sym-448427"></a>

## FProtronVideoCache::GetFrame::__anon627b97300102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 133 · function

```
FTimespan FProtronVideoCache::GetFrame::__anon627b97300102(FTimespan InTime, FTimespan InDuration)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает (InTime >= FTimespan::Zero()) ? (InTime % InDuration) : (InDuration + (InTime % InDuration))
```

<a id="sym-448428"></a>

## FProtronVideoCache::PerformMaintenance

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 342 · function

```
void FProtronVideoCache::PerformMaintenance(int32 InAtIndex,bool bIsLooping,bool bInReverse)
```

AST · строки 342–416

```
344 Объявляет — TArray<int32> NextIndices, PrevIndices;
345 Объявляет — int32 NextIndexWrap, PrevIndexWrap;
346 Вызывает GetConsecutiveFutureSamples(NextIndices, NextIndexWrap, InAtIndex, bIsLooping)
347 Вызывает GetConsecutivePreviousSamples(PrevIndices, PrevIndexWrap, InAtIndex, bIsLooping)
352 Если (NextIndices.Num() && PrevIndices.Num() && NextIndices.Contains(PrevIndices.Last()))
354   Завершает вызов без значения
358 Если (!bInReverse)
360   Если (PrevIndices.Num() > NumVideoFramesToCacheBehind)
363     Вызывает PrevIndices.RemoveAt(0, NumVideoFramesToCacheBehind)
365     Если (PrevIndices[0] >= PrevIndices.Last())
367       Вызывает Entries.RemoveAt(PrevIndices.Last(), PrevIndices[0] - PrevIndices.Last() + 1)
369     Иначе
371       Вызывает check(PrevIndexWrap != INDEX_NONE)
372       Обновляет PrevIndexWrap операцией -= с NumVideoFramesToCacheBehind
373       Если (PrevIndexWrap < 0)
375         Записывает в PrevIndexWrap значение 0
378       Вызывает Entries.RemoveAt(PrevIndices.Last(), PrevIndices[PrevIndexWrap] - PrevIndices.Last() + 1)
381       Если (PrevIndexWrap > 0)
383         Вызывает Entries.RemoveAt(PrevIndices[PrevIndexWrap - 1], PrevIndices[0] - PrevIndices[PrevIndexWrap - 1] + 1)
388 Иначе
390   Если (NextIndices.Num() > NumVideoFramesToCacheBehind)
393     Вызывает NextIndices.RemoveAt(0, NumVideoFramesToCacheBehind)
395     Если (NextIndices[0] <= NextIndices.Last())
397       Вызывает Entries.RemoveAt(NextIndices[0], NextIndices.Last() - NextIndices[0] + 1)
399     Иначе
401       Вызывает check(NextIndexWrap != INDEX_NONE)
402       Обновляет NextIndexWrap операцией -= с NumVideoFramesToCacheBehind
403       Если (NextIndexWrap < 0)
405         Записывает в NextIndexWrap значение 0
408       Если (NextIndexWrap > 0)
410         Вызывает Entries.RemoveAt(NextIndices[0], NextIndices[NextIndexWrap - 1] - NextIndices[0] + 1)
412       Вызывает Entries.RemoveAt(NextIndices[NextIndexWrap], NextIndices.Last() - NextIndices[NextIndexWrap] + 1)
```

<a id="sym-448429"></a>

## FProtronVideoCache::GetConsecutiveFutureSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 419 · function

```
int32 FProtronVideoCache::GetConsecutiveFutureSamples(TArray<int32> & OutIndices,int32 & OutWrapIndex,int32 InStartFrameIndex,bool bInLooping)
```

AST · строки 419–470

```
421 Объявляет — TRange<FTimespan> SampleRange(Entries[InStartFrameIndex].RawRange);
422 Объявляет — int32 curIdx = InStartFrameIndex;
423 Записывает в OutWrapIndex значение INDEX_NONE
424 Цикл — for(int32 i=1,iMax=Entries.Num(); i<iMax; ++i)
426   Объявляет — int32 nextIdx = (curIdx + 1) % iMax;
427   Объявляет — TRange<FTimespan> NextSampleRange(Entries[nextIdx].RawRange);
429   Если (nextIdx < curIdx)
432     Если (!bInLooping)
434       Выходит из ближайшего цикла или switch — break;
438     Если (!SampleRange.Contains(PlaybackRangeEndInclusive))
440       Выходит из ближайшего цикла или switch — break;
445     Если (!NextSampleRange.Contains(PlaybackRange.GetLowerBoundValue()))
447       Выходит из ближайшего цикла или switch — break;
449     Иначе
451       Записывает в OutWrapIndex значение OutIndices.Num()
452       Вызывает OutIndices.Emplace(nextIdx)
455   Иначе
457     Если (NextSampleRange.Adjoins(SampleRange))
459       Вызывает OutIndices.Emplace(nextIdx)
461     Иначе
463       Выходит из ближайшего цикла или switch — break;
466   Записывает в curIdx значение nextIdx
467   Записывает в SampleRange значение MoveTemp(NextSampleRange)
469 Возвращает OutIndices.Num()
```

<a id="sym-448430"></a>

## FProtronVideoCache::GetConsecutivePreviousSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 473 · function

```
int32 FProtronVideoCache::GetConsecutivePreviousSamples(TArray<int32> & OutIndices,int32 & OutWrapIndex,int32 InStartFrameIndex,bool bInLooping)
```

AST · строки 473–528

```
475 Объявляет — TRange<FTimespan> SampleRange(Entries[InStartFrameIndex].RawRange);
476 Объявляет — int32 curIdx = InStartFrameIndex;
477 Записывает в OutWrapIndex значение INDEX_NONE
478 Цикл — for(int32 i=1,iMax=Entries.Num(); i<iMax; ++i)
480   Объявляет — int32 nextIdx = curIdx - 1;
481   Если (nextIdx < 0)
483     Обновляет nextIdx операцией += с iMax
485   Объявляет — TRange<FTimespan> PrevSampleRange(Entries[nextIdx].RawRange);
487   Если (nextIdx > curIdx)
490     Если (!bInLooping)
492       Выходит из ближайшего цикла или switch — break;
496     Если (!SampleRange.Contains(PlaybackRange.GetLowerBoundValue()))
498       Выходит из ближайшего цикла или switch — break;
503     Если (!PrevSampleRange.Contains(PlaybackRangeEndInclusive))
505       Выходит из ближайшего цикла или switch — break;
507     Иначе
509       Записывает в OutWrapIndex значение OutIndices.Num()
510       Вызывает OutIndices.Emplace(nextIdx)
513   Иначе
515     Если (PrevSampleRange.Adjoins(SampleRange))
517       Вызывает OutIndices.Emplace(nextIdx)
519     Иначе
521       Выходит из ближайшего цикла или switch — break;
524   Записывает в curIdx значение nextIdx
525   Записывает в SampleRange значение MoveTemp(PrevSampleRange)
527 Возвращает OutIndices.Num()
```

<a id="sym-448431"></a>

## FProtronVideoCache::AddFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 531 · function

```
void FProtronVideoCache::AddFrame(TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> InFrame,FTimespan InRawPTS,FTimespan InRawDuration)
```

AST · строки 531–558

```
539 Объявляет — FScopeLock lock(&Lock);
544 Если (!CurrentReadTime.IsSet())
546   Записывает в CurrentReadTime значение InRawPTS
549 Объявляет — int32 Idx = Find(InRawPTS);
550 Если (Idx == INDEX_NONE)
552   Объявляет — FEntry ne;
553   Записывает в ne.RawRange значение TRange<FTimespan>(InRawPTS, InRawPTS + InRawDuration)
554   Записывает в ne.Frame значение MoveTemp(InFrame)
555   Вызывает Entries.Emplace(MoveTemp(ne))
556   Вызывает Entries.Sort([](const FEntry& a, const FEntry& b) { return a.RawRange.GetLowerBoundValue() < b.RawRange.GetLowerBoundValue(); })
```

<a id="sym-448432"></a>

## FProtronVideoCache::AddFrame::__anon627b97300202

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 556 · function

```
FProtronVideoCache::AddFrame::__anon627b97300202(const FEntry& a, const FEntry& b)
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — []
556 Возвращает a.RawRange.GetLowerBoundValue() < b.RawRange.GetLowerBoundValue()
```

<a id="sym-448433"></a>

## FProtronVideoCache::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.cpp, строка 561 · function

```
void FProtronVideoCache::QueryCacheState(TRangeSet<FTimespan> & OutTimeRanges)
```

AST · строки 561–568

```
563 Объявляет — FScopeLock lock(&Lock);
564 Перебор — for(auto &e : Entries)
566   Вызывает OutTimeRanges.Add(e.RawRange)
```

<a id="sym-448434"></a>

## FProtronVideoCache::FProtronVideoCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 17 · prototype

```
FProtronVideoCache::FProtronVideoCache()
```

[Разбор связанной реализации](symbols-0449.md#sym-448417)

<a id="sym-448435"></a>

## FProtronVideoCache::SetMaxFramesToCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 18 · prototype

```
void FProtronVideoCache::SetMaxFramesToCache(int32 InNumVideoFramesToCacheAhead,int32 InNumVideoFramesToCacheBehind)
```

[Разбор связанной реализации](symbols-0449.md#sym-448418)

<a id="sym-448436"></a>

## FProtronVideoCache::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 19 · prototype

```
void FProtronVideoCache::SetPlaybackRange(TRange<FTimespan> InRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448419)

<a id="sym-448437"></a>

## FProtronVideoCache::SeekIssuedTo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 20 · prototype

```
void FProtronVideoCache::SeekIssuedTo(FTimespan InNewPosition)
```

[Разбор связанной реализации](symbols-0449.md#sym-448420)

<a id="sym-448438"></a>

## FProtronVideoCache::SetPlaybackRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 21 · prototype

```
void FProtronVideoCache::SetPlaybackRate(float InNewRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448421)

<a id="sym-448439"></a>

## FProtronVideoCache::Contains

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 23 · prototype

```
bool FProtronVideoCache::Contains(FTimespan InPTS)
```

[Разбор связанной реализации](symbols-0449.md#sym-448423)

<a id="sym-448440"></a>

## FProtronVideoCache::Find

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 24 · prototype

```
int32 FProtronVideoCache::Find(FTimespan InPTS)
```

[Разбор связанной реализации](symbols-0449.md#sym-448422)

<a id="sym-448441"></a>

## FProtronVideoCache::CanAccept

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 25 · prototype

```
bool FProtronVideoCache::CanAccept(FTimespan InPTS)
```

[Разбор связанной реализации](symbols-0449.md#sym-448424)

<a id="sym-448442"></a>

## FProtronVideoCache::Empty

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 26 · prototype

```
void FProtronVideoCache::Empty()
```

[Разбор связанной реализации](symbols-0449.md#sym-448425)

<a id="sym-448443"></a>

## FProtronVideoCache::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 28 · prototype

```
void FProtronVideoCache::QueryCacheState(TRangeSet<FTimespan> & OutTimeRanges)
```

[Разбор связанной реализации](symbols-0449.md#sym-448433)

<a id="sym-448444"></a>

## FProtronVideoCache::GetFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 37 · prototype

```
EGetResult FProtronVideoCache::GetFrame(TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutFrame,const TRange<FMediaTimeStamp> & InTimeRange,bool bIsLooping,bool bInReverse,bool bInUseFirstMatch)
```

[Разбор связанной реализации](symbols-0449.md#sym-448426)

<a id="sym-448445"></a>

## FProtronVideoCache::PerformMaintenance

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 39 · prototype

```
void FProtronVideoCache::PerformMaintenance(int32 InAtIndex,bool bIsLooping,bool bInReverse)
```

[Разбор связанной реализации](symbols-0449.md#sym-448428)

<a id="sym-448446"></a>

## FProtronVideoCache::AddFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 41 · prototype

```
void FProtronVideoCache::AddFrame(TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> InFrame,FTimespan InRawPTS,FTimespan InRawDuration)
```

[Разбор связанной реализации](symbols-0449.md#sym-448431)

<a id="sym-448447"></a>

## FProtronVideoCache::GetConsecutiveFutureSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 51 · prototype

```
int32 FProtronVideoCache::GetConsecutiveFutureSamples(TArray<int32> & OutIndices,int32 & OutWrapIndex,int32 InStartFrameIndex,bool bInLooping)
```

[Разбор связанной реализации](symbols-0449.md#sym-448429)

<a id="sym-448448"></a>

## FProtronVideoCache::GetConsecutivePreviousSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerCache.h, строка 52 · prototype

```
int32 FProtronVideoCache::GetConsecutivePreviousSamples(TArray<int32> & OutIndices,int32 & OutWrapIndex,int32 InStartFrameIndex,bool bInLooping)
```

[Разбор связанной реализации](symbols-0449.md#sym-448430)

<a id="sym-448449"></a>

## FElectraProtronPlayer::FImpl::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerControls.cpp, строка 11 · function

```
TRangeSet<float> FElectraProtronPlayer::FImpl::GetSupportedRates(EMediaRateThinning InThinning)
```

Границы Ctags · строки 11–45

```
16 Если (!bAreRatesValid)
18   Записывает в bAreRatesValid значение true
20   Объявляет — TRangeSet<float> TempRates;
22   Вызывает TempRates.Add(TRange<float>(0.0f))
23   Вызывает TempRates.Add(TRange<float>(1.0f))
26   Если (TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)] == -1)
29     Объявляет — const auto TypeIdx = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video);
30     Если (TrackSelection.SelectedTrackIndex[TypeIdx] != -1)
32       Объявляет — auto Track = Tracks[UsableTrackArrayIndicesByType[TypeIdx][TrackSelection.SelectedTrackIndex[TypeIdx]]];
33       Если (Track.IsValid() && Track->bIsKeyframeOnlyFormat)
35         Вызывает TempRates.Add(TRange<float>::Inclusive(0.0f, 8.0f))
36         Вызывает TempRates.Add(TRange<float>::Inclusive(-8.0f, 0.0f))
41   Записывает в ThinnedRates значение TempRates
42   Записывает в UnthinnedRates значение TempRates
44 Возвращает InThinning == EMediaRateThinning::Unthinned ? UnthinnedRates : ThinnedRates
```

<a id="sym-448450"></a>

## FElectraProtronPlayer::FImpl::HandleActiveTrackChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerControls.cpp, строка 47 · function

```
void FElectraProtronPlayer::FImpl::HandleActiveTrackChanges()
```

Границы Ctags · строки 47–121

```
49 Если (TrackSelection.bChanged)
51   Объявляет — auto ChangeTrack = [&](int32 InCodecType, FDecoderThread& InDecoderThread, FLoaderThread& InLoaderThread) { if (TrackSelection.SelectedTrackIndex[InCodecType] != TrackSelection.ActiveTrackIndex[InCodecType]) { if (TrackSelection.SelectedTrackIndex[InCodecType] >= 0) { // Select. auto Track = Tracks[UsableTrackArrayIndicesByType[InCodecType][TrackSelection.SelectedTrackIndex[InCodecType]]]; check(Track.IsValid()); if (Track.IsValid() && TrackSampleBuffers.Contains(Track->TrackID)) { auto tsb = TrackSampleBuffers[Track->TrackID]; if (tsb.IsValid()) { if (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)) { CurrentSampleQueueInterface->SetVideoTrackEnabled(true); } else if (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)) { CurrentSampleQueueInterface->SetAudioTrackEnabled(true); } InDecoderThread.SetSampleBuffer(tsb, FGetSampleDlg::CreateRaw(&InLoaderThread, &FLoaderThread::GetSample)); TrackSelection.ActiveTrackIndex[InCodecType] = TrackSelection.SelectedTrackIndex[InCodecType]; } } } else { // Deselect. if (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)) { CurrentSampleQueueInterface->SetVideoTrackEnabled(false); } else if (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)) { CurrentSampleQueueInterface->SetAudioTrackEnabled(false); } InDecoderThread.DisconnectSampleBuffer(); TrackSelection.ActiveTrackIndex[InCodecType] = TrackSelection.SelectedTrackIndex[InCodecType]; } } };
95   Объявляет — auto videoCI = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video);
96   Объявляет — auto audioCI = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio);
99   Если (CurrentRate < 0.0f || SharedPlayParams->PlaybackDirection < 0.0f)
101     Объявляет — bool bReversePossible = false;
102     Если (TrackSelection.SelectedTrackIndex[audioCI] == -1 && TrackSelection.SelectedTrackIndex[videoCI] != -1)
104       Объявляет — auto Track = Tracks[UsableTrackArrayIndicesByType[videoCI][TrackSelection.SelectedTrackIndex[videoCI]]];
105       Записывает в bReversePossible значение Track.IsValid() && Track->bIsKeyframeOnlyFormat
107     Если (!bReversePossible)
109       Вызывает UE_LOGF(LogElectraProtron, Warning, "New track selection disallows reverse playback. Switching to pause.")
111       Записывает в IntendedRate значение 0.0f
112       Вызывает HandleRateChanges()
116   Вызывает ChangeTrack(videoCI, VideoDecoderThread, VideoLoaderThread)
117   Вызывает ChangeTrack(audioCI, AudioDecoderThread, AudioLoaderThread)
118   Записывает в TrackSelection.bChanged значение !(TrackSelection.SelectedTrackIndex[videoCI] == TrackSelection.ActiveTrackIndex[videoCI] && TrackSelection.SelectedTrackIndex[audioCI] == TrackSelection.ActiveTrackIndex[audioCI])
```

<a id="sym-448451"></a>

## FElectraProtronPlayer::FImpl::HandleActiveTrackChanges::__anon74d171d00102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerControls.cpp, строка 52 · function

```
FElectraProtronPlayer::FImpl::HandleActiveTrackChanges::__anon74d171d00102(int32 InCodecType, FDecoderThread& InDecoderThread, FLoaderThread& InLoaderThread)
```

Лямбда AST · строки 52–93

```
51 Захват лямбды — [&]
53 Если (TrackSelection.SelectedTrackIndex[InCodecType] != TrackSelection.ActiveTrackIndex[InCodecType])
55   Если (TrackSelection.SelectedTrackIndex[InCodecType] >= 0)
58     Объявляет — auto Track = Tracks[UsableTrackArrayIndicesByType[InCodecType][TrackSelection.SelectedTrackIndex[InCodecType]]];
59     Вызывает check(Track.IsValid())
60     Если (Track.IsValid() && TrackSampleBuffers.Contains(Track->TrackID))
62       Объявляет — auto tsb = TrackSampleBuffers[Track->TrackID];
63       Если (tsb.IsValid())
65         Если (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
67           Вызывает CurrentSampleQueueInterface->SetVideoTrackEnabled(true)
69         Иначе
69           Если (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
71             Вызывает CurrentSampleQueueInterface->SetAudioTrackEnabled(true)
73         Вызывает InDecoderThread.SetSampleBuffer(tsb, FGetSampleDlg::CreateRaw(&InLoaderThread, &FLoaderThread::GetSample))
74         Записывает в TrackSelection.ActiveTrackIndex[InCodecType] значение TrackSelection.SelectedTrackIndex[InCodecType]
78   Иначе
81     Если (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
83       Вызывает CurrentSampleQueueInterface->SetVideoTrackEnabled(false)
85     Иначе
85       Если (InCodecType == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
87         Вызывает CurrentSampleQueueInterface->SetAudioTrackEnabled(false)
89     Вызывает InDecoderThread.DisconnectSampleBuffer()
90     Записывает в TrackSelection.ActiveTrackIndex[InCodecType] значение TrackSelection.SelectedTrackIndex[InCodecType]
```

<a id="sym-448452"></a>

## FElectraProtronPlayer::FImpl::HandleRateChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerControls.cpp, строка 123 · function

```
void FElectraProtronPlayer::FImpl::HandleRateChanges()
```

Границы Ctags · строки 123–147

```
125 Если (IntendedRate != CurrentRate)
131   Если (IntendedRate == 0.0f && CurrentRate != 0.0f)
133     Записывает в SharedPlayParams->PlaybackDirection значение CurrentRate
135   Иначе
135     Если (IntendedRate != 0.0f)
137       Записывает в SharedPlayParams->PlaybackDirection значение IntendedRate
139   Записывает в SharedPlayParams->DesiredPlayRate значение IntendedRate
141   Вызывает CurrentSampleQueueInterface->SetPlaybackRate(IntendedRate)
142   Вызывает VideoDecoderThread.SetRate(IntendedRate)
143   Вызывает AudioDecoderThread.SetRate(IntendedRate)
145   Записывает в CurrentRate значение IntendedRate
```

<a id="sym-448453"></a>

## FElectraProtronPlayer::FImpl::HandleSeekRequest

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerControls.cpp, строка 149 · function

```
void FElectraProtronPlayer::FImpl::HandleSeekRequest(const FSeekRequest & InSeekRequest)
```

Границы Ctags · строки 149–173

```
152 Объявляет — TSharedPtr<FMediaEvent, ESPMode::ThreadSafe> VidFlushed = MakeShared<FMediaEvent, ESPMode::ThreadSafe>();
153 Объявляет — TSharedPtr<FMediaEvent, ESPMode::ThreadSafe> AudFlushed = MakeShared<FMediaEvent, ESPMode::ThreadSafe>();
155 Вызывает VideoDecoderThread.PauseForSeek()
156 Вызывает AudioDecoderThread.PauseForSeek()
158 Вызывает VideoDecoderThread.Flush(VidFlushed)
159 Вызывает AudioDecoderThread.Flush(AudFlushed)
160 Вызывает VidFlushed->Wait()
161 Вызывает AudFlushed->Wait()
164 Записывает в CurrentPlayPosTime значение InSeekRequest.NewTime
165 Вызывает UpdateTrackLoader(CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
166 Вызывает UpdateTrackLoader(CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
168 Вызывает VideoDecoderThread.SetTime(InSeekRequest.NewTime, InSeekRequest.NewSequenceIndex, InSeekRequest.NewLoopIndex)
169 Вызывает VideoDecoderThread.ResumeAfterSeek()
171 Вызывает AudioDecoderThread.SetTime(InSeekRequest.NewTime, InSeekRequest.NewSequenceIndex, InSeekRequest.NewLoopIndex)
172 Вызывает AudioDecoderThread.ResumeAfterSeek()
```

<a id="sym-448454"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 26 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StartThread(const FOpenParam & InParam,const TSharedPtr<FSharedPlayParams,ESPMode::ThreadSafe> & InSharedPlayParams)
```

Границы Ctags · строки 26–45

```
28 Записывает в Params значение InParam
29 Записывает в SharedPlayParams значение InSharedPlayParams
31 Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
33   Вызывает Params.AudioSamplePool.Reset()
36 Иначе
36   Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
38     Вызывает Params.TexturePool.Reset()
41 Если (!Thread)
43   Записывает в Thread значение FRunnableThread::Create(this, TEXT("Electra Protron Decoder"), 0, TPri_Normal)
```

<a id="sym-448455"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 47 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StopThread()
```

Границы Ctags · строки 47–56

```
49 Если (Thread)
51   Записывает в bTerminate значение true
52   Вызывает Thread->WaitForCompletion()
53   Операция — delete Thread
54   Записывает в Thread значение nullptr
```

<a id="sym-448456"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 58 · function

```
uint32 FElectraProtronPlayer::FImpl::FDecoderThread::Run()
```

Границы Ctags · строки 58–215

```
60 Объявляет — double PreviousTime = FPlatformTime::Seconds();
61 Объявляет — const double kDefaultMinLoopSleepTime = 0.005;
62 Записывает в MinLoopSleepTime значение kDefaultMinLoopSleepTime
63 Цикл с условием — while(!bTerminate)
67   Если (SeekTimeToHandleTo.IsSet())
69     Вызывает FPlatformProcess::YieldThread()
71   Иначе
73     Объявляет — double TimeNow = FPlatformTime::Seconds();
74     Объявляет — double ElapsedTime = TimeNow - PreviousTime;
75     Если (ElapsedTime < MinLoopSleepTime)
77       Вызывает FPlatformProcess::Sleep(MinLoopSleepTime - ElapsedTime)
79     Записывает в PreviousTime значение TimeNow
80     Записывает в MinLoopSleepTime значение kDefaultMinLoopSleepTime
82   Если (bFlushPending)
84     Записывает в bFlushPending значение false
85     Вызывает PerformFlush()
86     Вызывает FlushedSignal->Signal()
88   Цикл с условием — while(HandleOutputFrame())
93   Если (!LastErrorMessage.IsEmpty())
95     Переходит к следующей итерации — continue;
99   Если (PendingBufferChange.bIsSet)
101     Объявляет — FScopeLock lock(&PendingBufferChange.Lock);
102     Записывает в PendingBufferChange.bIsSet значение false
103     Если (PendingBufferChange.NewTrackSampleBuffer.IsValid())
105       Объявляет — TSharedPtr<FMP4TrackSampleBuffer, ESPMode::ThreadSafe> NewTrackSampleBuffer(MoveTemp(PendingBufferChange.NewTrackSampleBuffer));
106       Объявляет — FGetSampleDlg NewGetSampleDelegate(MoveTemp(PendingBufferChange.NewGetSampleDelegate));
107       Вызывает lock.Unlock()
108       Вызывает DestroyDecoder()
109       Записывает в TrackSampleBuffer значение MoveTemp(NewTrackSampleBuffer)
110       Записывает в GetSampleDelegate значение MoveTemp(NewGetSampleDelegate)
111       Вызывает UpdateTrackSampleDurationMap()
112       Вызывает FirstRangeSampleIt.Reset()
113       Вызывает LastRangeSampleIt.Reset()
114       Вызывает HandlePlaybackRangeChanges()
115       Вызывает TimeLock.Lock()
116       Записывает в CurrentTime значение ClampTimeIntoPlaybackRange(CurrentTime)
117       Объявляет — FTimespan Time = CurrentTime;
118       Вызывает TimeLock.Unlock()
119       Вызывает UpdateTrackIterator(Time)
121       Записывает в SeekTimeToDecodeTo значение SeekTimeToHandleTo = Time
122       Записывает в SeekTimeNumFramesDecoded значение SeekTimeNumFramesSkipped = 0
124     Иначе
126       Вызывает lock.Unlock()
127       Вызывает PerformFlush()
128       Вызывает TrackSampleBuffer.Reset()
129       Вызывает GetSampleDelegate.Unbind()
130       Вызывает TrackIterator.Reset()
131       Записывает в bReachedEnd значение true
132       Переходит к следующей итерации — continue;
137   Если (IntendedRate != CurrentRate)
139     Объявляет — const bool bDirectionChange = (IntendedRate < 0.0f && PlaybackDirection >= 0.0f) || (IntendedRate > 0.0f && PlaybackDirection < 0.0f);
140     Объявляет — FTimespan NewTime;
141     Если (bDirectionChange)
143       Вызывает TimeLock.Lock()
144       Записывает в NewTime значение CurrentTime
145       Вызывает TimeLock.Unlock()
146       Вызывает PerformFlush()
150     Если (IntendedRate == 0.0f)
152       Если (CurrentRate != 0.0f)
154         Записывает в PlaybackDirection значение CurrentRate
156       Если (!IsPaused())
158         Вызывает Pause()
161     Иначе
163       Записывает в PlaybackDirection значение IntendedRate
164       Если (IsPaused())
166         Вызывает Resume()
169     Записывает в CurrentRate значение IntendedRate
171     Если (bDirectionChange)
173       Вызывает UpdateTrackIterator(NewTime)
178   Если (!TrackSampleBuffer.IsValid() || IsPausedForSeek() || (IsPaused() && !SeekTimeToHandleTo.IsSet() && !PendingSeek.bIsSet))
180     Переходит к следующей итерации — continue;
184   Если (PendingSeek.bIsSet)
186     Вызывает PendingSeek.Lock.Lock()
187     Объявляет — FTimespan NewTime = PendingSeek.NewTime;
188     Объявляет — int32 NewSequenceIndex = PendingSeek.NewSeqIdx;
189     Объявляет — TOptional<int32> NewLoopIndex = PendingSeek.NewLoopIdx;
190     Записывает в PendingSeek.bIsSet значение false
191     Вызывает PendingSeek.Lock.Unlock()
193     Вызывает TimeLock.Lock()
194     Записывает в CurrentTime значение NewTime
195     Записывает в SequenceIndex значение NewSequenceIndex
196     Записывает в LoopIndex значение NewLoopIndex.Get(LoopIndex)
197     Вызывает TimeLock.Unlock()
199     Вызывает UpdateTrackIterator(NewTime)
201     Записывает в SeekTimeToHandleTo значение NewTime
202     Записывает в SeekTimeToDecodeTo значение NewTime
203     Записывает в SeekTimeNumFramesDecoded значение 0
204     Записывает в SeekTimeNumFramesSkipped значение 0
208   Вызывает HandlePlaybackRangeChanges()
211   Вызывает DecodeOneFrame()
213 Вызывает DestroyDecoder()
214 Возвращает 0
```

<a id="sym-448457"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 218 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetRate(float InNewRate)
```

Границы Ctags · строки 218–226

```
220 Объявляет — bool bChange = IntendedRate != InNewRate;
221 Записывает в IntendedRate значение InNewRate
222 Если (bChange)
224   Вызывает WorkSignal.Signal()
```

<a id="sym-448458"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 228 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::SetLooping(bool bInLooping)
```

Границы Ctags · строки 228–247

```
230 Если (bInLooping && !bShouldLoop)
233   Если ((PlaybackDirection < 0.0f || CurrentRate < 0.0f) && TrackSampleBuffer.IsValid() && !TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat)
235     Вызывает UE_LOGF(LogElectraProtron, Warning, "Cannot enable looping while playing in reverse for tracks that use a non-keyframe-only codec!")
236     Возвращает false
239   Записывает в bShouldLoop значение true
241 Иначе
241   Если (!bInLooping && bShouldLoop)
244     Записывает в bShouldLoop значение false
246 Возвращает true
```

<a id="sym-448459"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 249 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetPlaybackRange(TRange<FTimespan> InRange)
```

Границы Ctags · строки 249–254

```
251 Объявляет — FScopeLock lock(&PendingPlayRangeChange.Lock);
252 Записывает в PendingPlayRangeChange.NewRange значение MoveTemp(InRange)
253 Записывает в PendingPlayRangeChange.bIsSet значение true
```

<a id="sym-448460"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HasReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 257 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::HasReachedEnd()
```

Границы Ctags · строки 257–260

```
259 Возвращает bReachedEnd
```

<a id="sym-448461"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Pause

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 262 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Pause()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 262–265

```
264 Записывает в bIsPaused значение true
```

<a id="sym-448462"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Resume

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 267 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Resume()
```

Выполняет присваивание bIsPaused из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 267–270

```
269 Записывает в bIsPaused значение false
```

<a id="sym-448463"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::IsPaused

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 272 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::IsPaused()
```

Границы Ctags · строки 272–275

```
274 Возвращает bIsPaused
```

<a id="sym-448464"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::PauseForSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 277 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::PauseForSeek()
```

Выполняет присваивание bPausedForSeek из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 277–280

```
279 Записывает в bPausedForSeek значение true
```

<a id="sym-448465"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::ResumeAfterSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 282 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::ResumeAfterSeek()
```

Выполняет присваивание bPausedForSeek из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 282–285

```
284 Записывает в bPausedForSeek значение false
```

<a id="sym-448466"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::IsPausedForSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 287 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::IsPausedForSeek()
```

Границы Ctags · строки 287–290

```
289 Возвращает bPausedForSeek
```

<a id="sym-448467"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetSampleBuffer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 292 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetSampleBuffer(const TSharedPtr<FElectraProtronPlayer::FImpl::FMP4TrackSampleBuffer,ESPMode::ThreadSafe> & InTrackSampleBuffer,FElectraProtronPlayer::FImpl::FGetSampleDlg InGetSampleDelegate)
```

Границы Ctags · строки 292–299

```
294 Объявляет — FScopeLock lock(&PendingBufferChange.Lock);
295 Вызывает check(InGetSampleDelegate.IsBound())
296 Записывает в PendingBufferChange.NewTrackSampleBuffer значение InTrackSampleBuffer
297 Записывает в PendingBufferChange.NewGetSampleDelegate значение MoveTemp(InGetSampleDelegate)
298 Записывает в PendingBufferChange.bIsSet значение true
```

<a id="sym-448468"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DisconnectSampleBuffer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 301 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DisconnectSampleBuffer()
```

Границы Ctags · строки 301–306

```
303 Объявляет — FScopeLock lock(&PendingBufferChange.Lock);
304 Записывает в PendingBufferChange.NewTrackSampleBuffer значение nullptr
305 Записывает в PendingBufferChange.bIsSet значение true
```

<a id="sym-448469"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 309 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetTime(FTimespan InTime,int32 InSeqIdx,TOptional<int32> InLoopIdx)
```

Границы Ctags · строки 309–317

```
311 Вызывает check(IsPausedForSeek())
312 Объявляет — FScopeLock lock(&PendingSeek.Lock);
313 Записывает в PendingSeek.NewTime значение InTime
314 Записывает в PendingSeek.NewSeqIdx значение InSeqIdx
315 Записывает в PendingSeek.NewLoopIdx значение InLoopIdx
316 Записывает в PendingSeek.bIsSet значение true
```

<a id="sym-448470"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetEstimatedPlaybackTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 319 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetEstimatedPlaybackTime(FTimespan InTime)
```

Границы Ctags · строки 319–323

```
321 Объявляет — FScopeLock lock(&TimeLock);
322 Записывает в CurrentTime значение InTime
```

<a id="sym-448471"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::GetEstimatedPlaybackTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 325 · function

```
FTimespan FElectraProtronPlayer::FImpl::FDecoderThread::GetEstimatedPlaybackTime()
```

Границы Ctags · строки 325–329

```
327 Объявляет — FScopeLock lock(&TimeLock);
328 Возвращает CurrentTime
```

<a id="sym-448472"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Flush

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 332 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Flush(const TSharedPtr<FMediaEvent,ESPMode::ThreadSafe> & InFlushedSignal)
```

Границы Ctags · строки 332–336

```
334 Записывает в FlushedSignal значение InFlushedSignal
335 Записывает в bFlushPending значение true
```

<a id="sym-448473"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 338 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap()
```

Границы Ctags · строки 338–378

```
341 Если (DecoderTypeIndex != CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
343   Завершает вызов без значения
347 Вызывает Params.SampleQueueInterface->GetVideoCache().Empty()
351 Объявляет — FTimespan ClipDur(TrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetFullMovieDuration().GetAsTimespan());
352 Операция — struct FSampleTimes { FTimespan PTS; FTimespan Duration; }
357 Объявляет — TArray<FSampleTimes> SampleTimeDurations;
358 Объявляет — TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> TkIt = TrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIterator();
359 Вызывает SampleTimeDurations.Reserve(TkIt->GetNumSamples())
360 Объявляет — auto It = TrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIterator();
361 Тело цикла — do
363   Вызывает SampleTimeDurations.Emplace(FSampleTimes({.PTS=It->GetEffectivePTS().GetAsTimespan()}))
361 Условие продолжения — (It->Next())
365 Вызывает SampleTimeDurations.Sort([](const FSampleTimes& a, const FSampleTimes& b){return a.PTS < b.PTS;})
366 Цикл — for(int32 i=1,iMax=SampleTimeDurations.Num(); i<iMax; ++i)
368   Записывает в SampleTimeDurations[i-1].Duration значение SampleTimeDurations[i].PTS - SampleTimeDurations[i-1].PTS
371 Записывает в SampleTimeDurations.Last().Duration значение ClipDur - SampleTimeDurations.Last().PTS
373 Вызывает SampleTimeToDurationMap.Empty()
374 Перебор — for(auto& st : SampleTimeDurations)
376   Вызывает SampleTimeToDurationMap.Emplace(st.PTS, st.Duration)
```

<a id="sym-448474"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap::__anon2f4e83120102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 365 · function

```
FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap::__anon2f4e83120102(const FSampleTimes& a, const FSampleTimes& b)
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — []
365 Возвращает a.PTS < b.PTS
```

<a id="sym-448475"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 380 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackIterator(const FTimespan & InForTime)
```

Границы Ctags · строки 380–415

```
382 Если (!TrackSampleBuffer.IsValid())
384   Завершает вызов без значения
387 Объявляет — TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> TkIt = TrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIteratorAtKeyframe(InForTime, FTimespan::FromMilliseconds(TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat ? 0 : Config.NextKeyframeThresholdMillis));
388 Если (!TkIt.IsValid())
390   Записывает в LastErrorMessage значение TrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetLastError()
391   Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
392   Завершает вызов без значения
396 Если (PlaybackDirection < 0.0f && TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat)
398   Объявляет — auto NextIt = TkIt->Clone();
399   Вызывает NextIt->NextEffective()
400   Объявляет — int64 t0 = FMath::Abs((TkIt->GetEffectivePTS().GetAsTimespan() - InForTime).GetTicks());
401   Объявляет — int64 t1 = FMath::Abs((NextIt->GetEffectivePTS().GetAsTimespan() - InForTime).GetTicks());
402   Если (t1 < t0)
404     Записывает в TkIt значение MoveTemp(NextIt)
409 Записывает в TrackIterator значение MoveTemp(TkIt)
410 Записывает в bReachedEnd значение false
412 Вызывает FirstRangeSampleIt.Reset()
413 Вызывает LastRangeSampleIt.Reset()
414 Вызывает HandlePlaybackRangeChanges()
```

<a id="sym-448476"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::ClampTimeIntoPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 418 · function

```
FTimespan FElectraProtronPlayer::FImpl::FDecoderThread::ClampTimeIntoPlaybackRange(const FTimespan & InTime)
```

Границы Ctags · строки 418–429

```
420 Если (InTime < PlaybackRange.GetLowerBoundValue())
422   Возвращает PlaybackRange.GetLowerBoundValue()
424 Иначе
424   Если (InTime > PlaybackRange.GetUpperBoundValue())
426     Возвращает PlaybackRange.GetUpperBoundValue()
428 Возвращает InTime
```

<a id="sym-448477"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HandlePlaybackRangeChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 432 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::HandlePlaybackRangeChanges()
```

Границы Ctags · строки 432–484

```
435 Если (!TrackSampleBuffer.IsValid())
437   Завершает вызов без значения
441 Если (PendingPlayRangeChange.bIsSet)
443   Объявляет — FScopeLock lock(&TimeLock);
444   Записывает в PendingPlayRangeChange.bIsSet значение false
445   Если (PlaybackRange != PendingPlayRangeChange.NewRange)
447     Записывает в PlaybackRange значение MoveTemp(PendingPlayRangeChange.NewRange)
448     Вызывает FirstRangeSampleIt.Reset()
449     Вызывает LastRangeSampleIt.Reset()
453 Если (PlaybackRange.IsEmpty() || PlaybackRange.IsDegenerate() || !PlaybackRange.HasLowerBound() || !PlaybackRange.HasUpperBound() || PlaybackRange.GetLowerBoundValue() > PlaybackRange.GetUpperBoundValue())
455   Записывает в PlaybackRange значение TRange<FTimespan>(FTimespan(0), Params.SampleQueueInterface->GetMovieDuration())
458 Если (!FirstRangeSampleIt.IsValid())
461   Объявляет — FTrackIterator RangeIt = TrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIteratorAtKeyframe(PlaybackRange.GetLowerBoundValue(), FTimespan(0));
462   Если (!RangeIt.IsValid())
464     Записывает в LastErrorMessage значение TrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetLastError()
465     Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
466     Завершает вызов без значения
468   Записывает в FirstRangeSampleIt значение RangeIt->Clone()
471   Цикл с условием — while(!RangeIt->IsLastEffective())
473     Если (RangeIt->GetEffectiveDTS().GetAsTimespan() >= PlaybackRange.GetUpperBoundValue() && RangeIt->GetEffectivePTS().GetAsTimespan() >= PlaybackRange.GetUpperBoundValue())
477       Вызывает RangeIt->PrevEffective()
478       Выходит из ближайшего цикла или switch — break;
480     Вызывает RangeIt->NextEffective()
482   Записывает в LastRangeSampleIt значение MoveTemp(RangeIt)
```

<a id="sym-448478"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::PerformFlush

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 488 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::PerformFlush()
```

Границы Ctags · строки 488–511

```
490 Вызывает CurrentDecoderOutput.Reset()
491 Вызывает CurrentInputSample.Reset()
492 Вызывает InputForCurrentDecoderOutput.Reset()
493 Вызывает InDecoderInput.Empty()
494 Вызывает TrackIterator.Reset()
495 Вызывает SeekTimeToHandleTo.Reset()
496 Вызывает SeekTimeToDecodeTo.Reset()
497 Записывает в SeekTimeNumFramesDecoded значение 0
498 Записывает в SeekTimeNumFramesSkipped значение 0
499 Записывает в bIsDrainingAtEOS значение false
500 Записывает в bReachedEnd значение false
501 Записывает в bWaitForSyncSample значение true
502 Записывает в bWarnedMissingSyncSample значение false
503 Если (DecoderInstance.IsValid())
505   Вызывает DecoderInstance->ResetToCleanStart()
507 Если (DecoderBitstreamProcessor.IsValid())
509   Вызывает DecoderBitstreamProcessor->Clear()
```

<a id="sym-448479"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::FlushForEndOrLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 514 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::FlushForEndOrLooping()
```

Границы Ctags · строки 514–539

```
518 Объявляет — bool bNeedsDrain = true;
519 Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video) && TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat)
522   Записывает в bNeedsDrain значение false
525 Если (bNeedsDrain && DecoderInstance.IsValid())
527   Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->SendEndOfData();
528   Если (ensure(DecErr == IElectraDecoder::EDecoderError::None))
530     Записывает в bIsDrainingAtEOS значение true
531     Записывает в bWaitForSyncSample значение true
532     Записывает в bWarnedMissingSyncSample значение false
534   Иначе
536     Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to flush decoder at the end of the stream"))
```

<a id="sym-448480"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DecodeOneFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 542 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DecodeOneFrame()
```

Границы Ctags · строки 542–706

```
545 Если (bIsDrainingAtEOS)
547   Завершает вызов без значения
552 Если (CurrentDecoderOutput.IsValid())
554   Завершает вызов без значения
558 Если (bReachedEnd)
560   Завершает вызов без значения
563 Если (TrackSampleBuffer.IsValid())
565   Если (!CreateDecoder())
567     Завершает вызов без значения
569   Если (TrackIterator.IsValid())
571     Объявляет — bool bSkipDecoding = false;
573     Если (!CurrentInputSample.IsValid())
575       Записывает в CurrentInputSample значение MakeUnique<FInDecoder>()
577     Если (!CurrentInputSample->Sample.IsValid())
580       Объявляет — FMP4SamplePtr Sample = GetSampleDelegate.Execute(TrackSampleBuffer, TrackIterator, 0);
581       Если (!Sample.IsValid())
583         Завершает вызов без значения
586       Записывает в CurrentInputSample->Sample значение MoveTemp(Sample)
588       Если (DecoderBitstreamProcessor.IsValid() && DecoderBitstreamProcessor->WillModifyBitstreamInPlace())
590         Записывает в CurrentInputSample->DataCopy значение CurrentInputSample->Sample->Data
591         Записывает в CurrentInputSample->DecAU.Data значение CurrentInputSample->DataCopy.GetData()
592         Записывает в CurrentInputSample->DecAU.DataSize значение CurrentInputSample->DataCopy.Num()
594       Иначе
596         Записывает в CurrentInputSample->DecAU.Data значение CurrentInputSample->Sample->Data.GetData()
597         Записывает в CurrentInputSample->DecAU.DataSize значение CurrentInputSample->Sample->Data.Num()
599       Записывает в CurrentInputSample->DecAU.DTS значение CurrentInputSample->Sample->DTS
600       Записывает в CurrentInputSample->DecAU.PTS значение CurrentInputSample->Sample->PTS
601       Объявляет — const FTimespan* DurFromMap = SampleTimeToDurationMap.Find(CurrentInputSample->Sample->EffectivePTS);
602       Записывает в CurrentInputSample->DecAU.Duration значение DurFromMap ? *DurFromMap : CurrentInputSample->Sample->Duration
603       Записывает в CurrentInputSample->DecAU.UserValue значение NextUserValue
604       Записывает в CurrentInputSample->DecAU.Flags значение CurrentInputSample->Sample->bIsSyncOrRap ? EElectraDecoderFlags::IsSyncSample : EElectraDecoderFlags::None
605       Если (CurrentInputSample->Sample->bIsSyncOrRap)
607         Записывает в CurrentInputSample->CSDOptions значение CurrentCodecSpecificData
609       Если (DecoderBitstreamProcessor.IsValid())
611         Объявляет — IElectraDecoderBitstreamProcessor::EProcessResult BSResult = DecoderBitstreamProcessor->ProcessInputForDecoding(CurrentInputSample->BSI, CurrentInputSample->DecAU, CurrentInputSample->CSDOptions);
612         Если (BSResult == IElectraDecoderBitstreamProcessor::EProcessResult::Error)
614           Записывает в LastErrorMessage значение DecoderBitstreamProcessor->GetLastError()
615           Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
616           Завершает вызов без значения
621       Если (SeekTimeToDecodeTo.IsSet())
623         Объявляет — FTimespan Start = CurrentInputSample->Sample->EffectivePTS;
624         Объявляет — FTimespan End = Start + CurrentInputSample->DecAU.Duration;
625         Объявляет — FTimespan X = SeekTimeToDecodeTo.GetValue();
626         Если (X >= Start && X < End)
628           Вызывает SeekTimeToDecodeTo.Reset()
630         Иначе
630           Если ((CurrentInputSample->DecAU.Flags & EElectraDecoderFlags::IsDiscardable) != EElectraDecoderFlags::None)
632             Записывает в bSkipDecoding значение true
633             Вызывает CurrentInputSample.Reset()
634             Операция — ++SeekTimeNumFramesSkipped
640     Если (!bSkipDecoding && bWaitForSyncSample && (CurrentInputSample->DecAU.Flags & EElectraDecoderFlags::IsSyncSample) == EElectraDecoderFlags::None)
642       Если (!bWarnedMissingSyncSample)
644         Записывает в bWarnedMissingSyncSample значение true
645         Вызывает UE_LOGF(LogElectraProtron, Warning, "Expected a sync sample at PTS %lld, but did not get one. The stream may be packaged incorrectly. Dropping frames until one arrives, which may take a while. Please wait!", (long long int)CurrentInputSample->Sample->EffectivePTS.GetTicks())
647       Записывает в bSkipDecoding значение true
648       Вызывает CurrentInputSample.Reset()
651     Если (!bSkipDecoding)
653       Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->DecodeAccessUnit(CurrentInputSample->DecAU, CurrentInputSample->CSDOptions);
654       Если (DecErr == IElectraDecoder::EDecoderError::None)
656         Если ((CurrentInputSample->DecAU.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::None)
659           Вызывает CurrentInputSample->DataCopy.Empty()
661           Записывает в CurrentInputSample->SequenceIndex значение SequenceIndex
662           Записывает в CurrentInputSample->LoopIndex значение LoopIndex
663           Вызывает InDecoderInput.Emplace(NextUserValue, MoveTemp(CurrentInputSample))
664           Операция — ++NextUserValue
666         Записывает в bWaitForSyncSample значение false
667         Записывает в bWarnedMissingSyncSample значение false
669       Иначе
669         Если (DecErr == IElectraDecoder::EDecoderError::NoBuffer)
672           Завершает вызов без значения
674         Иначе
674           Если (DecErr == IElectraDecoder::EDecoderError::LostDecoder)
676             Если (DecoderInstance->GetError().IsSet())
678               Записывает в LastErrorMessage значение DecoderInstance->GetError().GetMessage()
680             Иначе
682               Записывает в LastErrorMessage значение FString::Printf(TEXT("Lost the decoder"))
684             Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
685             Завершает вызов без значения
687           Иначе
689             Если (DecoderInstance->GetError().IsSet())
691               Записывает в LastErrorMessage значение DecoderInstance->GetError().GetMessage()
693             Иначе
695               Записывает в LastErrorMessage значение FString::Printf(TEXT("Decoder error"))
697             Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
698             Завершает вызов без значения
703     Вызывает StepTrackIterator()
```

<a id="sym-448481"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StepTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 708 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StepTrackIterator()
```

Границы Ctags · строки 708–761

```
710 Если (!TrackSampleBuffer.IsValid() || !TrackIterator.IsValid() || !FirstRangeSampleIt.IsValid() || !LastRangeSampleIt.IsValid())
712   Завершает вызов без значения
716 Если (PlaybackDirection >= 0.0f)
720   Если (TrackIterator->GetSampleNumber() == LastRangeSampleIt->GetSampleNumber() || !TrackIterator->NextEffective())
722     Вызывает FlushForEndOrLooping()
723     Если (bShouldLoop)
725       Записывает в TrackIterator значение FirstRangeSampleIt->Clone()
726       Операция — ++LoopIndex
728     Иначе
730       Записывает в bReachedEnd значение true
734 Иначе
738   Если (TrackIterator->GetSampleNumber() == FirstRangeSampleIt->GetSampleNumber() || !TrackIterator->PrevEffective())
740     Вызывает FlushForEndOrLooping()
741     Если (bShouldLoop)
745       Если (TrackSampleBuffer.IsValid() && TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat)
747         Записывает в TrackIterator значение LastRangeSampleIt->Clone()
748         Операция — --LoopIndex
750       Иначе
752         Записывает в bReachedEnd значение true
755     Иначе
757       Записывает в bReachedEnd значение true
```

<a id="sym-448482"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 764 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame()
```

Границы Ctags с фрагментами · строки 764–1107

```
766 Если (!DecoderInstance.IsValid())
768   Возвращает false
770 Объявляет — bool bGetNext = false;
773 Если (!CurrentDecoderOutput.IsValid())
775   Вызывает InputForCurrentDecoderOutput.Reset()
777   Объявляет — IElectraDecoder::EOutputStatus OutputStatus = DecoderInstance->HaveOutput();
778   Если (OutputStatus == IElectraDecoder::EOutputStatus::Available)
780     Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = DecoderInstance->GetOutput();
781     Если (!Out.IsValid())
784       Возвращает false
786     Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video) && Out->GetType() == IElectraDecoderOutput::EType::Video)
788       Записывает в CurrentDecoderOutput значение MoveTemp(Out)
790     Иначе
790       Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio) && Out->GetType() == IElectraDecoderOutput::EType::Audio)
792         Записывает в CurrentDecoderOutput значение MoveTemp(Out)
795     Если (Out.IsValid())
797       Вызывает Out.Reset()
798       Возвращает false
801     Если (!InDecoderInput.RemoveAndCopyValue(CurrentDecoderOutput->GetUserValue(), InputForCurrentDecoderOutput))
803       Вызывает check(!"no input for this output?")
804       Вызывает CurrentDecoderOutput.Reset()
805       Возвращает false
808   Иначе
808     Если (OutputStatus == IElectraDecoder::EOutputStatus::EndOfData)
810       Вызывает check(bIsDrainingAtEOS)
811       Записывает в bIsDrainingAtEOS значение false
814       Записывает в SeekTimeToDecodeTo значение SeekTimeToHandleTo = PlaybackRange.GetLowerBoundValue()
815       Записывает в SeekTimeNumFramesDecoded значение SeekTimeNumFramesSkipped = 0
819 Если (CurrentDecoderOutput.IsValid() && InputForCurrentDecoderOutput.IsValid() && Params.SampleQueueInterface.IsValid())
821   Объявляет — TOptional<FTimespan> AdjustToTime;
822   Объявляет — bool bSendToOutput = true;
824   Объявляет — auto AdjustForSeek = [&]() -> void { // Is this the frame we were supposed to decode up to? if (SeekTimeToHandleTo.IsSet()) { FTimespan Start = InputForCurrentDecoderOutput->Sample->EffectivePTS; FTimespan End = InputForCurrentDecoderOutput->Sample->EffectivePTS + InputForCurrentDecoderOutput->DecAU.Duration; FTimespan X = SeekTimeToHandleTo.GetValue(); if (X >= Start && X < End) { AdjustToTime = X; SeekTimeToHandleTo.Reset(); if (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video) && (SeekTimeNumFramesDecoded + SeekTimeNumFramesSkipped) > 1) { UE_LOGF(LogElectraProtron, Log, "Processed %d frames to reach seek point, of which %d could be skipped", SeekTimeNumFramesDecoded + SeekTimeNumFramesSkipped, SeekTimeNumFramesSkipped); } } else { bSendToOutput = false; ++SeekTimeNumFramesDecoded; } } };
850   Объявляет — FTimespan FirstSampleEffectiveStartTime = PlaybackRange.GetLowerBoundValue();
851   Объявляет — FTimespan LatestSampleEffectiveEndTime = PlaybackRange.GetUpperBoundValue();
853   Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
855     Вызывает AdjustForSeek()
857     Объявляет — FTimespan RawPTS(InputForCurrentDecoderOutput->Sample->EffectivePTS);
858     Объявляет — FTimespan RawDur(InputForCurrentDecoderOutput->DecAU.Duration);
862     Если (bSendToOutput)
864       Вызывает Params.SampleQueueInterface->VideoSampleWillBeReady()
866     Если (!bSendToOutput || (Params.SampleQueueInterface->CanEnqueueVideoSample(RawPTS) && Params.SampleQueueInterface->AreRequiredSamplesReady()))
871       Если (DecoderBitstreamProcessor.IsValid())
873         Объявляет — TMap<FString, FVariant> BSIProperties;
874         Вызывает DecoderBitstreamProcessor->SetPropertiesOnOutput(BSIProperties, InputForCurrentDecoderOutput->BSI)
875         Если (BSIProperties.Num())
878           Объявляет — TArray<uint8> CommonColorimetry(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::CommonColorimetry));
879           Если (CommonColorimetry.Num() == sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry))
881             Объявляет — const ElectraDecodersUtil::MPEG::FCommonColorimetry& Colorimetry(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FCommonColorimetry*>(CommonColorimetry.GetData()));
882             Если (!CurrentColorimetry.IsSet())
884               Записывает в CurrentColorimetry значение Electra::MPEG::FColorimetryHelper()
886             Вызывает CurrentColorimetry.GetValue().Update(Colorimetry.colour_primaries, Colorimetry.transfer_characteristics, Colorimetry.matrix_coeffs, Colorimetry.video_full_range_flag, Colorimetry.video_format)
890           Объявляет — TArray<uint8> Mdcv(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume));
891           Если (Mdcv.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume))
893             Если (!CurrentHDR.IsSet())
895               Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
897             Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume*>(Mdcv.GetData()))
899           Объявляет — TArray<uint8> Clli(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo));
900           Если (Clli.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info))
902             Если (!CurrentHDR.IsSet())
904               Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
906             Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info*>(Clli.GetData()))
908           Объявляет — TArray<uint8> Altc(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiAlternateTransferCharacteristics));
909           Если (Altc.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics))
911             Если (!CurrentHDR.IsSet())
913               Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
915             Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics*>(Altc.GetData()))
920       Объявляет — FTimespan PTS(RawPTS);
921       Объявляет — FTimespan Dur(RawDur);
922       Если (AdjustToTime.IsSet())
924         Объявляет — FTimespan Diff(AdjustToTime.GetValue() - RawPTS);
925         Обновляет PTS операцией += с Diff
926         Обновляет Dur операцией -= с Diff
929       Иначе
929         Если (PTS < FirstSampleEffectiveStartTime)
931           Объявляет — FTimespan Diff = FirstSampleEffectiveStartTime - PTS;
932           Обновляет PTS операцией += с Diff
933           Обновляет Dur операцией -= с Diff
936       Если (PTS + Dur > LatestSampleEffectiveEndTime)
938         Объявляет — FTimespan Diff = PTS + Dur - LatestSampleEffectiveEndTime;
939         Обновляет Dur операцией -= с Diff
942       Если (Dur <= FTimespan::Zero())
944         Записывает в bSendToOutput значение false
948       Если (bSendToOutput)
950         Объявляет — auto VideoDecoderOutput = StaticCastSharedPtr<IElectraDecoderVideoOutput>(CurrentDecoderOutput);
952         Объявляет — FElectraTextureSamplePtr OutputTextureSample = VideoDecoderOutputPool->AcquireShared();
955         Объявляет — TSharedPtr<Electra::FParamDict, ESPMode::ThreadSafe> BufferProperties = MakeShared<Electra::FParamDict, ESPMode::ThreadSafe>();
957         Объявляет — Electra::FTimeValue OutputPTS, OutputDur;
958         Вызывает OutputDur.SetFromTimespan(Dur)
959         Объявляет — uint64 seqIdx = (uint32) InputForCurrentDecoderOutput->LoopIndex;
960         Обновляет seqIdx операцией |= с (uint64)((uint32)InputForCurrentDecoderOutput->SequenceIndex) << 32U
961         Вызывает OutputPTS.SetFromTimespan(PTS, (int64) seqIdx)
962         Вызывает BufferProperties->Set(IDecoderOutputOptionNames::PTS, Electra::FVariantValue(OutputPTS))
963         Вызывает BufferProperties->Set(IDecoderOutputOptionNames::Duration, Electra::FVariantValue(OutputDur))
964         Если (InputForCurrentDecoderOutput->Sample->AssociatedTimecode.IsSet())
966           Вызывает BufferProperties->Set(IDecoderOutputOptionNames::TMCDTimecode, Electra::FVariantValue(InputForCurrentDecoderOutput->Sample->AssociatedTimecode.GetValue()))
967           Вызывает BufferProperties->Set(IDecoderOutputOptionNames::TMCDFramerate, Electra::FVariantValue(InputForCurrentDecoderOutput->Sample->AssociatedTimecodeFramerate.Get(FFrameRate())))
971         Если (CurrentColorimetry.IsSet())
973           Вызывает CurrentColorimetry.GetValue().UpdateParamDict(*BufferProperties)
975           Если (CurrentHDR.IsSet())
977             Вызывает CurrentHDR.GetValue().SetHDRType(VideoDecoderOutput->GetNumberOfBits(), CurrentColorimetry.GetValue())
978             Вызывает CurrentHDR.GetValue().UpdateParamDict(*BufferProperties)
982         Объявляет — FString DecoderOutputErrorMsg;
983         Если (ensure(FElectraDecodersPlatformResources::SetupOutputTextureSample(DecoderOutputErrorMsg, OutputTextureSample, VideoDecoderOutput, BufferProperties, DecoderPlatformResource)))
985           Вызывает Params.SampleQueueInterface->EnqueueVideoSample(OutputTextureSample.ToSharedRef(), RawPTS, RawDur)
988       Вызывает CurrentDecoderOutput.Reset()
989       Вызывает InputForCurrentDecoderOutput.Reset()
990       Записывает в bGetNext значение true
993   Иначе
993     Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
995       Вызывает AdjustForSeek()
999       Если (bSendToOutput)
1001         Вызывает Params.SampleQueueInterface->AudioSampleWillBeReady()
1004       Если (!bSendToOutput || (Params.SampleQueueInterface->CanEnqueueAudioSample() && Params.SampleQueueInterface->AreRequiredSamplesReady()))
1006         Объявляет — TSharedPtr<IElectraDecoderAudioOutput, ESPMode::ThreadSafe> AudioDecoderOutput = StaticCastSharedPtr<IElectraDecoderAudioOutput>(CurrentDecoderOutput);
1009         Если (AudioDecoderOutput->GetType() == IElectraDecoderOutput::EType::Audio && AudioDecoderOutput->IsInterleaved() && AudioDecoderOutput->GetSampleFormat() == IElectraDecoderAudioOutput::ESampleFormat::Float)
1013           Объявляет — const float* PCMBuffer = reinterpret_cast<const float*>(AudioDecoderOutput->GetData(0));
1014           Объявляет — const int32 SamplingRate = AudioDecoderOutput->GetSampleRate();
1015           Объявляет — const int32 NumberOfChannels = AudioDecoderOutput->GetNumChannels();
1016           Объявляет — const int32 NumBytesPerFrame = AudioDecoderOutput->GetBytesPerFrame();
1017           Объявляет — const int32 NumBytesPerSample = AudioDecoderOutput->GetBytesPerSample();
1018           Объявляет — int32 NumSamplesProduced = AudioDecoderOutput->GetNumFrames();
1020           Если (AudioChannelMapper.IsInitialized() || (!AudioChannelMapper.IsInitialized() && AudioChannelMapper.Initialize(AudioDecoderOutput)))
1022             Объявляет — int32 ByteOffsetToFirstSample = 0;
1023             Объявляет — FElectraAudioSampleRef AudioSample = Params.AudioSamplePool->AcquireShared();
1024             Объявляет — FMediaTimeStamp PTS(InputForCurrentDecoderOutput->Sample->EffectivePTS, InputForCurrentDecoderOutput->SequenceIndex, InputForCurrentDecoderOutput->LoopIndex);
1025             Объявляет — FTimespan Dur(InputForCurrentDecoderOutput->Sample->Duration);
1026             Объявляет — FTimespan TrimDurAtStart, TrimDurAtEnd;
1027             Если (AdjustToTime.IsSet())
1029               Записывает в TrimDurAtStart значение AdjustToTime.GetValue() - InputForCurrentDecoderOutput->Sample->EffectivePTS
1030               Обновляет PTS операцией += с TrimDurAtStart
1031               Обновляет Dur операцией -= с TrimDurAtStart
1034             Иначе
1034               Если (PTS.Time < FirstSampleEffectiveStartTime)
1036                 Записывает в TrimDurAtStart значение FirstSampleEffectiveStartTime - PTS.Time
1037                 Обновляет PTS операцией += с TrimDurAtStart
1038                 Обновляет Dur операцией -= с TrimDurAtStart
1041             Если (PTS.Time + Dur > LatestSampleEffectiveEndTime)
1043               Записывает в TrimDurAtEnd значение PTS.Time + Dur - LatestSampleEffectiveEndTime
1044               Обновляет Dur операцией -= с TrimDurAtEnd
1050             Вызывает TimeLock.Lock()
1051             Записывает в CurrentTime значение PTS.Time + (PlaybackDirection >= 0.0f ? Dur : FTimespan(0))
1052             Вызывает TimeLock.Unlock()
1055             Если (bSendToOutput)
1057               Объявляет — int32 SkipStartSampleNum = (int32) (TrimDurAtStart.GetTicks() * SamplingRate / ETimespan::TicksPerSecond);
1058               Объявляет — int32 SkipEndSampleNum = (int32) (TrimDurAtEnd.GetTicks() * SamplingRate / ETimespan::TicksPerSecond);
1060               Если (SkipStartSampleNum + SkipEndSampleNum < NumSamplesProduced)
1062                 Записывает в ByteOffsetToFirstSample значение SkipStartSampleNum * NumBytesPerFrame
1063                 Обновляет NumSamplesProduced операцией -= с SkipStartSampleNum
1064                 Обновляет NumSamplesProduced операцией -= с SkipEndSampleNum
1066               Иначе
1068                 Записывает в NumSamplesProduced значение 0
1072               Если (NumSamplesProduced)
1075                 Если (AudioSample->AllocateFor(EMediaAudioSampleFormat::Float, (uint32)NumberOfChannels, (uint32)NumSamplesProduced))
1078                   Вызывает AudioSample->SetParameters((uint32)SamplingRate, PTS, Dur)
1079                   Вызывает AudioChannelMapper.MapChannels(AudioSample->GetWritableBuffer(), (int32)AudioSample->GetAllocatedSize(), ElectraDecodersUtil::AdvancePointer(PCMBuffer, ByteOffsetToFirstSample), NumSamplesProduced * NumBytesPerFrame, NumSamplesProduced)
1081                   Вызывает Params.SampleQueueInterface->EnqueueAudioSample(AudioSample)
1083                 Иначе
1090           Иначе
1092             Записывает в LastErrorMessage значение FString::Printf(TEXT("Could not initialize the channel mapper"))
1093             Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
1096         Иначе
1098           Записывает в LastErrorMessage значение FString::Printf(TEXT("Unsupported audio output format"))
1099           Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
1101         Вызывает CurrentDecoderOutput.Reset()
1102         Вызывает InputForCurrentDecoderOutput.Reset()
1106 Возвращает bGetNext
```

<a id="sym-448483"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame::__anon2f4e83120202

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 825 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame::__anon2f4e83120202()
```

Лямбда AST · строки 825–847

```
824 Захват лямбды — [&]
827 Если (SeekTimeToHandleTo.IsSet())
829   Объявляет — FTimespan Start = InputForCurrentDecoderOutput->Sample->EffectivePTS;
830   Объявляет — FTimespan End = InputForCurrentDecoderOutput->Sample->EffectivePTS + InputForCurrentDecoderOutput->DecAU.Duration;
831   Объявляет — FTimespan X = SeekTimeToHandleTo.GetValue();
832   Если (X >= Start && X < End)
834     Записывает в AdjustToTime значение X
835     Вызывает SeekTimeToHandleTo.Reset()
836     Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video) && (SeekTimeNumFramesDecoded + SeekTimeNumFramesSkipped) > 1)
838       Вызывает UE_LOGF(LogElectraProtron, Log, "Processed %d frames to reach seek point, of which %d could be skipped", SeekTimeNumFramesDecoded + SeekTimeNumFramesSkipped, SeekTimeNumFramesSkipped)
841   Иначе
843     Записывает в bSendToOutput значение false
844     Операция — ++SeekTimeNumFramesDecoded
```

<a id="sym-448484"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DestroyDecoder

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 1111 · function

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DestroyDecoder()
```

Границы Ctags · строки 1111–1134

```
1113 Вызывает PerformFlush()
1114 Вызывает CurrentCodecSpecificData.Empty()
1115 Вызывает CurrentColorimetry.Reset()
1116 Вызывает CurrentHDR.Reset()
1117 Вызывает AudioChannelMapper.Reset()
1119 Если (DecoderInstance.IsValid())
1121   Вызывает DecoderInstance->Close()
1122   Вызывает DecoderInstance.Reset()
1124 Если (DecoderBitstreamProcessor.IsValid())
1126   Вызывает DecoderBitstreamProcessor->Clear()
1127   Вызывает DecoderBitstreamProcessor.Reset()
1129 Если (DecoderPlatformResource)
1131   Вызывает FElectraDecodersPlatformResources::ReleasePlatformVideoResource(this, DecoderPlatformResource)
1132   Записывает в DecoderPlatformResource значение nullptr
```

<a id="sym-448485"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerDecoder.cpp, строка 1137 · function

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::CreateDecoder()
```

Границы Ctags с фрагментами · строки 1137–1229

```
1139 Если (DecoderInstance.IsValid())
1141   Возвращает true
1143 Вызывает check(TrackSampleBuffer.IsValid())
1144 Если (!TrackSampleBuffer.IsValid())
1146   Записывает в LastErrorMessage значение FString::Printf(TEXT("Internal error, no track sample buffer is set when creating a decoder."))
1147   Возвращает false
1151 Объявляет — IElectraCodecFactoryModule* FactoryModule = static_cast<IElectraCodecFactoryModule*>(FModuleManager::Get().GetModule(TEXT("ElectraCodecFactory")));
1152 Вызывает check(FactoryModule)
1154 Вызывает CurrentCodecSpecificData.Empty()
1155 Вызывает CurrentColorimetry.Reset()
1156 Вызывает CurrentHDR.Reset()
1157 Объявляет — TMap<FString, FVariant> DecoderCfgParams;
1158 Объявляет — const Electra::FCodecTypeFormat& ci(TrackSampleBuffer->TrackAndCodecInfo->CodecInfo);
1159 Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
1161   Вызывает check(ci.Type == Electra::FCodecTypeFormat::EType::Video)
1162   Объявляет — const Electra::FCodecTypeFormat::FVideo& vi(ci.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
1163   Объявляет — uint32 kNumBufs = Params.SampleQueueInterface->GetMaxVideoFramesToCache() > 0 ? (uint32)Params.SampleQueueInterface->GetMaxVideoFramesToCache() : 8U;
1167   Если (!TrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat)
1169     Обновляет kNumBufs операцией += с 5
1171   Вызывает DecoderCfgParams.Add(TEXT("max_output_buffers"), FVariant(kNumBufs))
1172   Вызывает DecoderCfgParams.Add(TEXT("max_width"), FVariant((uint32) vi.Width))
1173   Вызывает DecoderCfgParams.Add(TEXT("max_height"), FVariant((uint32) vi.Height))
1176 Если (ci.DCR.Num())
1178   Вызывает CurrentCodecSpecificData.Add(TEXT("dcr"), FVariant(ci.DCR))
1180 Если (ci.CSD.Num())
1182   Вызывает CurrentCodecSpecificData.Add(TEXT("csd"), FVariant(ci.CSD))
1185 Перебор — for(auto& boxIt : ci.ExtraBoxes)
1187   Объявляет — FString BoxName = FString::Printf(TEXT("%s"), *MP4Utilities::Printable4CC(boxIt.Key));
1188   Вызывает CurrentCodecSpecificData.Add(BoxName, FVariant(boxIt.Value))
1193 Объявляет — TMap<FString, FVariant> FormatInfo;
1194 Объявляет — TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> DecoderFactory = FactoryModule->GetBestDecoderFactoryForFormat(FormatInfo, ci, DecoderCfgParams);
1195 Вызывает check(DecoderFactory.IsValid())
1196 Если (!DecoderFactory.IsValid())
1198   Записывает в LastErrorMessage значение FString::Printf(TEXT("No decoder factory found for format \"%s\"."), *ci.RFC6381)
1199   Возвращает false
1204 Вызывает check(DecoderPlatformResource == nullptr)
1205 Если (DecoderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
1207   Записывает в DecoderPlatformResource значение FElectraDecodersPlatformResources::CreatePlatformVideoResource(this, DecoderCfgParams)
1211 Записывает в DecoderInstance значение DecoderFactory->CreateDecoder(ci, DecoderCfgParams)
1212 Если (!DecoderInstance.IsValid())
1214   Вызывает FElectraDecodersPlatformResources::ReleasePlatformVideoResource(this, DecoderPlatformResource)
1215   Записывает в DecoderPlatformResource значение nullptr
1216   Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to create decoder for format \"%s\"."), *ci.RFC6381)
1217   Возвращает false
1219 Если (DecoderInstance->GetError().IsSet())
1221   Вызывает FElectraDecodersPlatformResources::ReleasePlatformVideoResource(this, DecoderPlatformResource)
1222   Записывает в DecoderPlatformResource значение nullptr
1223   Записывает в LastErrorMessage значение DecoderInstance->GetError().GetMessage()
1224   Возвращает false
1227 Записывает в DecoderBitstreamProcessor значение DecoderInstance->CreateBitstreamProcessor()
1228 Возвращает true
```

<a id="sym-448486"></a>

## FElectraProtronPlayer::FImpl::FImpl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 29 · function

```
FElectraProtronPlayer::FImpl::FImpl()
```

Границы Ctags · строки 29–42

```
33 Записывает в SharedPlayParams значение MakeShared<FSharedPlayParams, ESPMode::ThreadSafe>()
36 Вызывает UsableTrackArrayIndicesByType.SetNum(UE_ARRAY_COUNT(kCodecTrackIndexMap))
39 Объявляет — const int32 kVideoFramesToCacheAhead = 8;
40 Объявляет — const int32 kVideoFramesToCacheBehind = 8;
41 Записывает в CurrentSampleQueueInterface значение MakeShared<FSampleQueueInterface, ESPMode::ThreadSafe>(kVideoFramesToCacheAhead, kVideoFramesToCacheBehind)
```

<a id="sym-448487"></a>

## FElectraProtronPlayer::FImpl::~FImpl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 44 · function

```
FElectraProtronPlayer::FImpl::~FImpl()
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-448488"></a>

## FElectraProtronPlayer::FImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 48 · function

```
void FElectraProtronPlayer::FImpl::StartThread()
```

Границы Ctags · строки 48–54

```
50 Если (!Thread)
52   Записывает в Thread значение FRunnableThread::Create(this, TEXT("Electra Protron"), 0, TPri_Normal)
```

<a id="sym-448489"></a>

## FElectraProtronPlayer::FImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 57 · function

```
void FElectraProtronPlayer::FImpl::Open(const FOpenParam & InParam,FElectraProtronPlayer::FImpl::FCompletionDelegate InCompletionDelegate)
```

Границы Ctags · строки 57–68

```
59 Объявляет — FWorkerThreadMessage Msg;
60 Объявляет — FWorkerThreadMessage::FParamOpen open { InParam };
61 Записывает в open.Param.SampleQueueInterface значение CurrentSampleQueueInterface
62 Вызывает Msg.Param.Emplace<FWorkerThreadMessage::FParamOpen>(MoveTemp(open))
63 Записывает в Msg.Self значение AsShared()
64 Записывает в Msg.Type значение FWorkerThreadMessage::EType::Open
65 Записывает в Msg.CompletionDelegate значение MoveTemp(InCompletionDelegate)
66 Вызывает SendWorkerThreadMessage(MoveTemp(Msg))
67 Вызывает StartThread()
```

<a id="sym-448490"></a>

## FElectraProtronPlayer::FImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 70 · function

```
void FElectraProtronPlayer::FImpl::Close(FElectraProtronPlayer::FImpl::FCompletionDelegate InCompletionDelegate)
```

Границы Ctags · строки 70–86

```
72 Записывает в bAbort значение true
73 Если (Thread)
75   Объявляет — FWorkerThreadMessage Msg;
76   Вызывает Msg.Param.Emplace<FWorkerThreadMessage::FParamTerminate>(FWorkerThreadMessage::FParamTerminate())
77   Записывает в Msg.Self значение AsShared()
78   Записывает в Msg.Type значение FWorkerThreadMessage::EType::Terminate
79   Записывает в Msg.CompletionDelegate значение MoveTemp(InCompletionDelegate)
80   Вызывает SendWorkerThreadMessage(MoveTemp(Msg))
82 Иначе
84   Вызывает InCompletionDelegate.ExecuteIfBound(AsShared())
```

<a id="sym-448491"></a>

## FElectraProtronPlayer::FImpl::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 88 · function

```
FString FElectraProtronPlayer::FImpl::GetLastError()
```

Границы Ctags · строки 88–91

```
90 Возвращает LastErrorMessage
```

<a id="sym-448492"></a>

## FElectraProtronPlayer::FImpl::HasReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 93 · function

```
bool FElectraProtronPlayer::FImpl::HasReachedEnd()
```

Границы Ctags · строки 93–108

```
95 Объявляет — const bool bIsVideoActive = TrackSelection.ActiveTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)] != -1;
96 Объявляет — const bool bIsAudioActive = TrackSelection.ActiveTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)] != -1;
98 Объявляет — bool bAllReachedEnd = true;
99 Если (bIsVideoActive && !VideoDecoderThread.HasReachedEnd())
101   Записывает в bAllReachedEnd значение false
103 Если (bIsAudioActive && !AudioDecoderThread.HasReachedEnd())
105   Записывает в bAllReachedEnd значение false
107 Возвращает bAllReachedEnd
```

<a id="sym-448493"></a>

## FElectraProtronPlayer::FImpl::SendWorkerThreadMessage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 111 · function

```
void FElectraProtronPlayer::FImpl::SendWorkerThreadMessage(FElectraProtronPlayer::FImpl::FWorkerThreadMessage && InMessage)
```

Границы Ctags · строки 111–115

```
113 Вызывает WorkMessages.Enqueue(MoveTemp(InMessage))
114 Вызывает WorkMessageSignal.Signal()
```

<a id="sym-448494"></a>

## FElectraProtronPlayer::FImpl::Exit

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 117 · function

```
void FElectraProtronPlayer::FImpl::Exit()
```

Границы Ctags · строки 117–135

```
121 Если (GIsRunning)
123   Вызывает FMediaRunnable::EnqueueAsyncTask([this]() { Thread->WaitForCompletion(); delete Thread; SelfDuringTerminate.Reset(); })
130 Иначе
133   Вызывает SelfDuringTerminate.Reset()
```

<a id="sym-448495"></a>

## FElectraProtronPlayer::FImpl::Exit::__anon65c7c18e0102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 124 · function

```
FElectraProtronPlayer::FImpl::Exit::__anon65c7c18e0102()
```

Лямбда AST · строки 124–128

```
123 Захват лямбды — [this]
125 Вызывает Thread->WaitForCompletion()
126 Операция — delete Thread
127 Вызывает SelfDuringTerminate.Reset()
```

<a id="sym-448496"></a>

## FElectraProtronPlayer::FImpl::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 137 · function

```
uint32 FElectraProtronPlayer::FImpl::Run()
```

Границы Ctags с фрагментами · строки 137–213

```
139 Объявляет — bool bDone = false;
140 Цикл с условием — while(!bDone)
142   Вызывает WorkMessageSignal.WaitTimeoutAndReset(1000 * 20)
143   Объявляет — FWorkerThreadMessage Msg;
144   Цикл с условием — while(WorkMessages.Dequeue(Msg))
146     Выбор ветви — switch(Msg.Type)
148       Ветка FWorkerThreadMessage::EType::Open
150         Объявляет — const FWorkerThreadMessage::FParamOpen& open(Msg.Param.Get<FWorkerThreadMessage::FParamOpen>());
151         Вызывает InternalOpen(open.Param.Filename)
153         Если (LastErrorMessage.IsEmpty())
156           Вызывает CurrentSampleQueueInterface->SetMovieDuration(Duration)
158           Вызывает SetPlaybackTimeRange(open.Param.InitialPlaybackRange.Get(TRange<FTimespan>::Empty()))
160           Записывает в CurrentPlayPosTime значение CurrentPlaybackRange.GetLowerBoundValue()
162           Вызывает VideoLoaderThread.StartThread(open.Param.Filename, SharedPlayParams)
163           Вызывает AudioLoaderThread.StartThread(open.Param.Filename, SharedPlayParams)
165           Вызывает VideoDecoderThread.StartThread(open.Param, SharedPlayParams)
166           Вызывает AudioDecoderThread.StartThread(open.Param, SharedPlayParams)
169           Записывает в TrackSelection значение FTrackSelection()
172           Вызывает SelectTrack(EMediaTrackType::Video, 0)
173           Вызывает SelectTrack(EMediaTrackType::Audio, 0)
175         Выходит из ближайшего цикла или switch — break;
177       Ветка FWorkerThreadMessage::EType::Terminate
179         Записывает в bDone значение true
182         Записывает в SelfDuringTerminate значение AsShared()
185         Вызывает AudioDecoderThread.StopThread()
186         Вызывает VideoDecoderThread.StopThread()
189         Вызывает AudioLoaderThread.StopThread()
190         Вызывает VideoLoaderThread.StopThread()
191         Выходит из ближайшего цикла или switch — break;
193       Ветка default
195         Вызывает unimplemented()
196         Выходит из ближайшего цикла или switch — break;
199     Вызывает Msg.CompletionDelegate.ExecuteIfBound(AsShared())
203   Вызывает SeekRequestLock.Lock()
204   Объявляет — TOptional<FSeekRequest> NewSeekRequest(PendingSeekRequest);
205   Вызывает PendingSeekRequest.Reset()
206   Вызывает SeekRequestLock.Unlock()
207   Если (NewSeekRequest.IsSet())
209     Вызывает HandleSeekRequest(NewSeekRequest.GetValue())
212 Возвращает 0
```

<a id="sym-448497"></a>

## FElectraProtronPlayer::FImpl::InternalOpen

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 219 · function

```
void FElectraProtronPlayer::FImpl::InternalOpen(const FString & InFilename)
```

Границы Ctags · строки 219–690

```
222 Объявляет — TSharedPtr<MP4Utilities::FMP4FileDataReader, ESPMode::ThreadSafe> Reader = MP4Utilities::FMP4FileDataReader::Create();
223 Если (!Reader->Open(InFilename))
225   Записывает в LastErrorMessage значение Reader->GetLastError()
226   Завершает вызов без значения
230 Объявляет — MP4Utilities::FMP4BoxLocator BoxLocator;
231 Объявляет — const TArray<uint32> FirstBoxes { MP4Utilities::MakeBoxAtom('f','t','y','p'), MP4Utilities::MakeBoxAtom('s','t','y','p'), MP4Utilities::MakeBoxAtom('s','i','d','x'), MP4Utilities::MakeBoxAtom('f','r','e','e'), MP4Utilities::MakeBoxAtom('s','k','i','p') };
232 Объявляет — const TArray<uint32> ReadBoxes;
233 Объявляет — const TArray<uint32> StopAfterBoxes;
234 Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> RootBoxes;
235 Если (!BoxLocator.LocateAndReadRootBoxes(RootBoxes, Reader, FirstBoxes, StopAfterBoxes, false, ReadBoxes, MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate::CreateLambda([&](){return bAbort;})))
237   Записывает в LastErrorMessage значение BoxLocator.GetLastError()
238   Завершает вызов без значения
242 Если (!RootBoxes.FindByPredicate([](const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In){ return In->Type == MP4Utilities::MakeBoxAtom('m','o','o','v'); }))
244   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `moov` box found in this file. It does not appear to be an mp4/mov file."))
245   Завершает вызов без значения
249 Вызывает ParsedRootBoxes.SetNum(RootBoxes.Num())
250 Цикл — for(int32 i=0; i<RootBoxes.Num(); ++i)
252   Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
253   Если (!tp.ParseBoxTree(RootBoxes[i]))
255     Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to parse the file's box structure."))
256     Завершает вызов без значения
258   Записывает в ParsedRootBoxes[i] значение tp.GetBoxTree()
260 Объявляет — auto FindRootBox = [&](uint32 InType) -> TSharedPtr<MP4Boxes::FMP4BoxBase> { auto rb = ParsedRootBoxes.FindByPredicate([Type=InType](const TSharedPtr<MP4Boxes::FMP4BoxBase>& In) { return In->GetType() == Type;}); return rb ? *rb : nullptr; };
269 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMOOV, ESPMode::ThreadSafe> MoovBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOV>(FindRootBox(MP4Utilities::MakeBoxAtom('m','o','o','v')));
271 Объявляет — auto MvhdBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVHD>(MP4Utilities::MakeBoxAtom('m','v','h','d'), 0);
272 Если (!MvhdBox.IsValid())
274   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `mvhd` box found. This is not a usable mp4/mov file."))
275   Завершает вызов без значения
279 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMOOF, ESPMode::ThreadSafe> FirstMoofBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOF>(FindRootBox(MP4Utilities::MakeBoxAtom('m','o','o','f')));
280 Объявляет — auto MvexBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVEX>(MP4Utilities::MakeBoxAtom('m','v','e','x'), 0);
281 Если (FirstMoofBox && !MvexBox)
283   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `mvex` box present in a file containing `moof` fragment boxes."))
284   Завершает вызов без значения
286 Объявляет — const bool bIsFragmented = MvexBox || FirstMoofBox;
288 Записывает в MovieDuration значение MvhdBox->GetDuration()
289 Если (!MovieDuration.IsValid())
291   Записывает в LastErrorMessage значение FString::Printf(TEXT("Duration in `mvhd` box is set to indefinite or is not valid. This is not a usable mp4/mov file."))
292   Завершает вызов без значения
295 Если (bIsFragmented && MvexBox)
297   Объявляет — auto MehdBox = MvexBox->FindBoxRecursive<MP4Boxes::FMP4BoxMEHD>(MP4Utilities::MakeBoxAtom('m','e','h','d'), 0);
303   Если (MehdBox)
305     Вызывает MovieDuration.SetNumerator(MehdBox->GetFragmentDuration())
307   Иначе
307     Если (MovieDuration.GetNumerator() == 0)
309       Записывает в LastErrorMessage значение FString::Printf(TEXT("Duration in `mvhd` box is set to zero in a fragmented file that is missing a `mehd` box. This is not a usable mp4/mov file."))
310       Завершает вызов без значения
315 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> AllTracks;
316 Вызывает MoovBox->GetAllBoxInstances(AllTracks, MP4Utilities::MakeBoxAtom('t','r','a','k'))
318 Вызывает Tracks.SetNum(AllTracks.Num())
319 Объявляет — int32 NumTimecodeTracks = 0;
320 Объявляет — int64 LongestTrackDuration = -1;
321 Объявляет — int64 LongestSupportedTrackDuration = -1;
322 Объявляет — int64 ShortestSupportedTrackDuration = TNumericLimits<int64>::Max();
323 Цикл — for(int32 i=0; i<AllTracks.Num(); ++i)
325   Объявляет — const TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>& ThisTrakBox(AllTracks[i]);
327   Записывает в Tracks[i] значение MakeShared<FTrackInfo>()
328   Записывает в Tracks[i]->TrackBox значение ThisTrakBox
330   Объявляет — auto Tkhd = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'), 1);
331   Объявляет — auto Mdhd = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 3);
332   Если (!Tkhd)
334     Записывает в LastErrorMessage значение FString::Printf(TEXT("No `tkhd` box found on track %d. This file cannot be used."), i)
335     Вызывает Tracks.Empty()
336     Завершает вызов без значения
338   Если (!Mdhd)
340     Записывает в LastErrorMessage значение FString::Printf(TEXT("No `mdhd` box found on track %d. This file cannot be used."), i)
341     Вызывает Tracks.Empty()
342     Завершает вызов без значения
344   Объявляет — uint32 TrackID = Tracks[i]->TrackID = Tkhd->GetTrackID();
345   Объявляет — const bool bIsTrackEnabled = Tkhd->IsEnabled();
348   Объявляет — int64 TrackDuration = Tkhd->GetDuration();
349   Если (TrackDuration == TNumericLimits<int64>::Max())
351     Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u has indefinite duration, ignoring this track.", TrackID)
352     Переходит к следующей итерации — continue;
356   Если (bIsFragmented)
358     Записывает в Tracks[i]->FragmentInfo значение MakeShared<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe>()
359     Если (!Tracks[i]->FragmentInfo->Prepare(ThisTrakBox, MvexBox, ParsedRootBoxes))
361       Вызывает UE_LOGF(LogElectraProtron, Warning, "Fragmented track #%u could not be prepared, ignoring this track.", TrackID)
362       Переходит к следующей итерации — continue;
366     Объявляет — Electra::FTimeFraction MediaDur(Tracks[i]->FragmentInfo->GetTotalDuration(), Mdhd->GetTimescale());
367     Записывает в TrackDuration значение MediaDur.GetAsTimebase(MovieDuration.GetDenominator())
370     Если (MovieDuration.GetNumerator() < TrackDuration)
372       Вызывает MovieDuration.SetNumerator(TrackDuration)
378   Объявляет — bool bIsEmptyTrack = TrackDuration <= 0;
379   Если (!bIsFragmented)
381     Объявляет — auto Stsz = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxSTSZ>(MP4Utilities::MakeBoxAtom('s','t','s','z'), 3);
382     Обновляет bIsEmptyTrack операцией |= с Stsz.IsValid() && Stsz->GetNumberOfSamples() == 0
384   Если (bIsEmptyTrack)
386     Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u contains no samples, ignoring this track.", TrackID)
387     Переходит к следующей итерации — continue;
391   Записывает в LongestTrackDuration значение LongestTrackDuration < TrackDuration ? TrackDuration : LongestTrackDuration
393   Операция — Electra::FCodecTypeFormat& CodecInfo(Tracks[i]->CodecInfo)
394   Операция — Electra::FDRMTypeFormat& DrmFormat(Tracks[i]->DrmFormat)
395   Операция — Electra::FDecoderInformation& DecoderInformation(Tracks[i]->DecoderInformation)
396   Объявляет — FString Msg;
397   Если (!ElectraDecodersUtil::MP4::GetTrackFormatInfo(Msg, CodecInfo, DrmFormat, DecoderInformation, ThisTrakBox, TrackID, true))
399     Вызывает UE_LOGF(LogElectraProtron, Warning, "%ls", *Msg)
400     Переходит к следующей итерации — continue;
402   Если (DrmFormat.IsEncrypted())
404     Вызывает UE_LOGF(LogElectraProtron, Verbose, "Encrypted tracks are not handled right now, ignoring track #%u.", TrackID)
405     Переходит к следующей итерации — continue;
415   Если (!bIsTrackEnabled && CodecInfo.Type != Electra::FCodecTypeFormat::EType::Timecode)
417     Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u is flagged as disabled, ignoring this track.", TrackID)
418     Переходит к следующей итерации — continue;
422   Если (CodecInfo.Type == Electra::FCodecTypeFormat::EType::Timecode)
424     Записывает в Tracks[i]->bIsUsable значение true
425     Записывает в Tracks[i]->bIsKeyframeOnlyFormat значение true
426     Операция — ++NumTimecodeTracks
429   Иначе
429     Если (CodecInfo.Type == Electra::FCodecTypeFormat::EType::Video || CodecInfo.Type == Electra::FCodecTypeFormat::EType::Audio)
431       Если (DecoderInformation.bIsDecodable)
433         Записывает в Tracks[i]->bIsUsable значение true
434         Записывает в Tracks[i]->bIsKeyframeOnlyFormat значение CodecInfo.KeyframeMode == Electra::FCodecTypeFormat::EKeyframeMode::OnlyKeyframes
436         Записывает в LongestSupportedTrackDuration значение LongestSupportedTrackDuration < TrackDuration ? TrackDuration : LongestSupportedTrackDuration
438         Записывает в ShortestSupportedTrackDuration значение ShortestSupportedTrackDuration > TrackDuration ? TrackDuration : ShortestSupportedTrackDuration
440       Иначе
442         Вызывает UE_LOGF(LogElectraProtron, Warning, "No decoder to handle sample type \"%ls\" of track #%u, ignoring this track.", *CodecInfo.RFC6381, TrackID)
445     Иначе
445       Если (CodecInfo.Type == Electra::FCodecTypeFormat::EType::Subtitle)
447         Вызывает UE_LOGF(LogElectraProtron, Verbose, "Subtitles in track #%u are not handled right now, ignoring this track.", TrackID)
451 Записывает в Duration значение MovieDuration.GetAsTimespan()
453 Объявляет — int64 MvhdDur = MovieDuration.GetNumerator();
455 Если (MvhdDur > LongestTrackDuration)
457   Вызывает UE_LOGF(LogElectraProtron, Warning, "Movie duration in `mvhd` box (%lld) is larger than the longest track (%lld) in the file, adjusting movie duration down.", (long long int)MvhdDur, (long long int)LongestTrackDuration)
458   Вызывает MovieDuration.SetFromND(LongestTrackDuration, MovieDuration.GetDenominator())
459   Записывает в Duration значение MovieDuration.GetAsTimespan()
460   Записывает в MvhdDur значение LongestTrackDuration
462 Объявляет — MP4Utilities::FFractionalTime EntireMovieDuration(MovieDuration);
464 Если (CVarProtronForceShortestDuration.GetValueOnAnyThread())
467   Если (ShortestSupportedTrackDuration < TNumericLimits<int64>::Max() && MvhdDur > ShortestSupportedTrackDuration)
469     Вызывает UE_LOGF(LogElectraProtron, Warning, "Movie duration in `mvhd` box (%lld) is larger than the shortest supported track (%lld) in the file, adjusting movie duration down.", (long long int)MvhdDur, (long long int)ShortestSupportedTrackDuration)
470     Вызывает MovieDuration.SetFromND(ShortestSupportedTrackDuration, MovieDuration.GetDenominator())
471     Записывает в Duration значение MovieDuration.GetAsTimespan()
478 Если (NumTimecodeTracks)
480   Объявляет — bool bAnyTrackReferencesTimecodeExplicitly = false;
481   Цикл — for(int32 TrkNum=0; TrkNum<Tracks.Num(); ++TrkNum)
486     Если (Tracks[TrkNum]->CodecInfo.Type != Electra::FCodecTypeFormat::EType::Timecode)
488       Объявляет — auto Tref = Tracks[TrkNum]->TrackBox->FindBoxRecursive<MP4Boxes::FMP4BoxTREF>(MP4Utilities::MakeBoxAtom('t','r','e','f'), 1);
489       Если (Tref.IsValid())
492         Объявляет — auto References = Tref->GetEntriesOfType(MP4Utilities::MakeBoxAtom('t','m','c','d'));
493         Если (References.Num())
495           Если (References.Num() > 1)
497             Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u contains more than one `tmcd` reference box. Using first reference only.", Tracks[TrkNum]->TrackID)
499           Если (References[0].TrackIDs.Num())
501             Если (References[0].TrackIDs.Num() > 1)
503               Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u references more than one timecode track. Using first reference only.", Tracks[TrkNum]->TrackID)
507             Записывает в bAnyTrackReferencesTimecodeExplicitly значение true
509             Перебор — for(auto& RefTkId : References[0].TrackIDs)
511               Объявляет — TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>* ReferencedTrack = Tracks.FindByPredicate([RefTkId](const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& e){ return e->TrackID == RefTkId; });
512               Если (ReferencedTrack)
514                 Если (!Tracks[TrkNum]->ReferencedTimecodeTrack.IsValid())
516                   Записывает в Tracks[TrkNum]->ReferencedTimecodeTrack значение *ReferencedTrack
518                 Вызывает (*ReferencedTrack)->IsReferencedByTracks.Add(Tracks[TrkNum])
520               Иначе
522                 Вызывает UE_LOGF(LogElectraProtron, Warning, "Track #%u references a non-existing timecode track #%u. Ignoring.", Tracks[TrkNum]->TrackID, RefTkId)
523                 Вызывает Tracks[TrkNum]->ReferencedTimecodeTrack.Reset()
534   Если (!bAnyTrackReferencesTimecodeExplicitly)
536     Если (NumTimecodeTracks == 1)
539       Объявляет — TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>* TimecodeTrack = Tracks.FindByPredicate([](const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& In){ return In->CodecInfo.Type == Electra::FCodecTypeFormat::EType::Timecode; });
540       Вызывает check(TimecodeTrack)
541       Если (TimecodeTrack)
544         Цикл — for(int32 i=0; i<Tracks.Num(); ++i)
546           Если (Tracks[i]->CodecInfo.Type != Electra::FCodecTypeFormat::EType::Video)
548             Переходит к следующей итерации — continue;
550           Записывает в Tracks[i]->ReferencedTimecodeTrack значение *TimecodeTrack
551           Вызывает (*TimecodeTrack)->IsReferencedByTracks.Add(Tracks[i])
555     Иначе
557       Вызывает UE_LOGF(LogElectraProtron, Warning, "There are %d timecode tracks that are not referenced by any other track. Ignoring all of them.", NumTimecodeTracks)
561 Иначе
564   Объявляет — auto UdtaBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 0);
565   Если (UdtaBox.IsValid())
567     Объявляет — auto CTIMBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','I','M'), 0);
568     Объявляет — auto CTSCBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','S','C'), 0);
569     Объявляет — auto CTSZBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','S','Z'), 0);
570     Если (CTIMBox.IsValid() && CTSCBox.IsValid() && CTSZBox.IsValid())
572       Объявляет — auto GetValue = [](const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox) -> FString { MP4Utilities::FMP4AtomReader timReader(InBox->GetBoxData()); FString String; uint16 StringLength, UnknownValue; if (timReader.Read(StringLength)&& timReader.Read(UnknownValue)) { if (timReader.ReadString(String, StringLength)) { return String; } } return FString(); };
586       Объявляет — FTrackInfo::FFirstSampleTimecode tc;
587       Объявляет — FFrameRate fr;
588       Записывает в tc.Timecode значение GetValue(CTIMBox)
589       Записывает в tc.Framerate значение FString::Printf(TEXT("%s/%s"), *GetValue(CTSCBox), *GetValue(CTSZBox))
590       Объявляет — TOptional<FTimecode> ptc = FTimecode::ParseTimecode(tc.Timecode);
591       Если (ptc.IsSet() && TryParseString(fr, *tc.Framerate))
593         Объявляет — FFrameNumber fn = ptc.GetValue().ToFrameNumber(fr);
594         Записывает в tc.TimecodeValue значение (uint32) fn.Value
596       Цикл — for(int32 i=0; i<Tracks.Num(); ++i)
598         Если (Tracks[i]->bIsUsable)
600           Записывает в Tracks[i]->FirstSampleTimecode значение tc
608 Цикл — for(int32 TkTypIdx=0; TkTypIdx<UE_ARRAY_COUNT(kCodecTrackIndexMap); ++TkTypIdx)
610   Цикл — for(int32 TkIdx=0; TkIdx<Tracks.Num(); ++TkIdx)
612     Если (Tracks[TkIdx]->bIsUsable && TkTypIdx==(int32) Tracks[TkIdx]->CodecInfo.Type)
614       Вызывает UsableTrackArrayIndicesByType[TkTypIdx].Emplace(TkIdx)
620 Если (UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num() == 0 && UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num() == 0)
623   Записывает в LastErrorMessage значение FString::Printf(TEXT("This file contains no playable video or audio tracks."))
624   Завершает вызов без значения
628 Цикл — for(int32 i=0; i<Tracks.Num(); ++i)
630   Если (!Tracks[i]->bIsUsable)
632     Переходит к следующей итерации — continue;
634   Записывает в Tracks[i]->MP4Track значение MP4Boxes::FMP4Track::Create(Tracks[i]->TrackBox, Tracks[i]->FragmentInfo)
635   Если (!Tracks[i]->MP4Track->Prepare(EntireMovieDuration, MovieDuration))
637     Записывает в LastErrorMessage значение Tracks[i]->MP4Track->GetLastError()
638     Вызывает check(!LastErrorMessage.IsEmpty())
639     Завершает вызов без значения
641   Записывает в Tracks[i]->Duration значение Tracks[i]->MP4Track->GetMappedTrackDuration().GetAsTimespan()
644   Если (Config.bReadFirstTimecode && Tracks[i]->CodecInfo.Type == Electra::FCodecTypeFormat::EType::Timecode && Tracks[i]->CodecInfo.FourCC == MP4Utilities::MakeBoxAtom('t','m','c','d'))
647     Объявляет — auto It = Tracks[i]->MP4Track->CreateIterator();
648     Если (!It.IsValid())
650       Записывает в LastErrorMessage значение Tracks[i]->MP4Track->GetLastError()
651       Вызывает check(!LastErrorMessage.IsEmpty())
652       Завершает вызов без значения
655     Объявляет — int64 SampleSize = It->GetSampleSize();
656     Объявляет — int64 SampleFileOffset = It->GetSampleFileOffset();
657     Если (SampleSize != 4)
660       Записывает в LastErrorMessage значение FString::Printf(TEXT("Invalid timecode sample size."))
661       Завершает вызов без значения
663     Объявляет — TArray<uint32> TimecodeBuffer;
664     Вызывает TimecodeBuffer.SetNumUninitialized(Align(SampleSize, sizeof(uint32)))
665     Объявляет — int64 NumRead = Reader->ReadData(TimecodeBuffer.GetData(), SampleSize, SampleFileOffset, MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate::CreateLambda([&](){return bAbort;}));
666     Если (NumRead != SampleSize)
668       Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to read first timecode sample."))
669       Завершает вызов без значения
672     Объявляет — Electra::FCodecTypeFormat::FTMCDTimecode TimecodeInfo(Tracks[i]->CodecInfo.Properties.Get<Electra::FCodecTypeFormat::FTMCDTimecode>());
674     Объявляет — FTrackInfo::FFirstSampleTimecode firstTC;
675     Записывает в firstTC.TimecodeValue значение MP4Utilities::GetFromBigEndian(TimecodeBuffer[0])
676     Записывает в firstTC.Framerate значение TimecodeInfo.GetFrameRate().ToPrettyText().ToString()
677     Записывает в firstTC.Timecode значение TimecodeInfo.ConvertToTimecode(firstTC.TimecodeValue).ToString()
678     Вызывает Tracks[i]->FirstSampleTimecode.Emplace(MoveTemp(firstTC))
681     Перебор — for(auto ReferencingTrack : Tracks[i]->IsReferencedByTracks)
683       Если (auto PinnedRefTrk = ReferencingTrack.Pin())
685         Записывает в PinnedRefTrk->FirstSampleTimecode значение Tracks[i]->FirstSampleTimecode
```

<a id="sym-448498"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0202

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 235 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0202()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [&]
235 Возвращает bAbort
```

<a id="sym-448499"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0302

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 242 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0302(const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Возвращает In->Type == MP4Utilities::MakeBoxAtom('m','o','o','v')
```

<a id="sym-448500"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0402

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 261 · function

```
TSharedPtr<MP4Boxes::FMP4BoxBase> FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0402(uint32 InType)
```

Лямбда AST · строки 261–264

```
260 Захват лямбды — [&]
262 Объявляет — auto rb = ParsedRootBoxes.FindByPredicate([Type=InType](const TSharedPtr<MP4Boxes::FMP4BoxBase>& In) { return In->GetType() == Type;});
263 Возвращает rb ? *rb : nullptr
```

<a id="sym-448501"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0402::__anon65c7c18e0502

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 262 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0402::__anon65c7c18e0502(const TSharedPtr<MP4Boxes::FMP4BoxBase>& In)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [Type=InType]
262 Возвращает In->GetType() == Type
```

<a id="sym-448502"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0602

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 511 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0602(const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& e)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [RefTkId]
511 Возвращает e->TrackID == RefTkId
```

<a id="sym-448503"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0702

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 539 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0702(const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — []
539 Возвращает In->CodecInfo.Type == Electra::FCodecTypeFormat::EType::Timecode
```

<a id="sym-448504"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0802

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 573 · function

```
FString FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0802(const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox)
```

Лямбда AST · строки 573–585

```
572 Захват лямбды — []
574 Объявляет — MP4Utilities::FMP4AtomReader timReader(InBox->GetBoxData());
575 Объявляет — FString String;
576 Объявляет — uint16 StringLength, UnknownValue;
577 Если (timReader.Read(StringLength)&& timReader.Read(UnknownValue))
579   Если (timReader.ReadString(String, StringLength))
581     Возвращает String
584 Возвращает FString()
```

<a id="sym-448505"></a>

## FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0902

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 665 · function

```
FElectraProtronPlayer::FImpl::InternalOpen::__anon65c7c18e0902()
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [&]
665 Возвращает bAbort
```

<a id="sym-448506"></a>

## FElectraProtronPlayer::FImpl::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 692 · function

```
FVariant FElectraProtronPlayer::FImpl::GetMediaInfo(FName InInfoName)
```

Границы Ctags с фрагментами · строки 692–735

```
694 Если (InInfoName == ElectraProtronOptionNames::StartTimecodeValue || InInfoName == ElectraProtronOptionNames::StartTimecodeFrameRate || InInfoName == ElectraProtronOptionNames::KeyframeInterval || InInfoName == ElectraProtronOptionNames::VideoDecoderProvider)
697   Объявляет — auto ci = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video);
698   Объявляет — int32 SelectedVideoTrackIndex = TrackSelection.SelectedTrackIndex[ci];
699   Если (SelectedVideoTrackIndex >= 0 && SelectedVideoTrackIndex < UsableTrackArrayIndicesByType[ci].Num())
701     Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[ci][SelectedVideoTrackIndex]]);
703     Если (InInfoName == ElectraProtronOptionNames::StartTimecodeValue && ti.FirstSampleTimecode.IsSet())
705       Возвращает FVariant(ti.FirstSampleTimecode.GetValue().Timecode)
707     Иначе
707       Если (InInfoName == ElectraProtronOptionNames::StartTimecodeFrameRate && ti.FirstSampleTimecode.IsSet())
709         Возвращает FVariant(ti.FirstSampleTimecode.GetValue().Framerate)
711       Иначе
711         Если (InInfoName == ElectraProtronOptionNames::KeyframeInterval)
713           Возвращает FVariant(ti.bIsKeyframeOnlyFormat ? (int32)1 : (int32)0)
715         Иначе
715           Если (InInfoName == ElectraProtronOptionNames::VideoDecoderProvider && ti.DecoderInformation.ProviderInfo.Name.Len())
717             Возвращает FVariant(ti.DecoderInformation.ProviderInfo.Name)
721 Иначе
721   Если (InInfoName == ElectraProtronOptionNames::AudioDecoderProvider)
723     Объявляет — auto ci = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio);
724     Объявляет — int32 SelectedAudioTrackIndex = TrackSelection.SelectedTrackIndex[ci];
725     Если (SelectedAudioTrackIndex >= 0 && SelectedAudioTrackIndex < UsableTrackArrayIndicesByType[ci].Num())
727       Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[ci][SelectedAudioTrackIndex]]);
728       Если (InInfoName == ElectraProtronOptionNames::AudioDecoderProvider && ti.DecoderInformation.ProviderInfo.Name.Len())
730         Возвращает FVariant(ti.DecoderInformation.ProviderInfo.Name)
734 Возвращает FVariant()
```

<a id="sym-448507"></a>

## FElectraProtronPlayer::FImpl::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 739 · function

```
int32 FElectraProtronPlayer::FImpl::GetNumTracks(EMediaTrackType InTrackType)
```

Границы Ctags · строки 739–753

```
741 Выбор ветви — switch(InTrackType)
743   Ветка EMediaTrackType::Video
745     Возвращает UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num()
747   Ветка EMediaTrackType::Audio
749     Возвращает UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num()
752 Возвращает 0
```

<a id="sym-448508"></a>

## FElectraProtronPlayer::FImpl::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 754 · function

```
int32 FElectraProtronPlayer::FImpl::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 754–772

```
756 Если (InTrackIndex >= 0)
759   Выбор ветви — switch(InTrackType)
761     Ветка EMediaTrackType::Video
763       Возвращает InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num() ? 1 : 0
765     Ветка EMediaTrackType::Audio
767       Возвращает InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num() ? 1 : 0
771 Возвращает 0
```

<a id="sym-448509"></a>

## FElectraProtronPlayer::FImpl::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 774 · function

```
int32 FElectraProtronPlayer::FImpl::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 774–792

```
776 Если (InTrackIndex >= 0)
779   Выбор ветви — switch(InTrackType)
781     Ветка EMediaTrackType::Video
783       Возвращает InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num() ? 0 : -1
785     Ветка EMediaTrackType::Audio
787       Возвращает InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num() ? 0 : -1
791 Возвращает -1
```

<a id="sym-448510"></a>

## FElectraProtronPlayer::FImpl::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 794 · function

```
FText FElectraProtronPlayer::FImpl::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags с фрагментами · строки 794–831

```
796 Если (InTrackIndex >= 0)
798   Выбор ветви — switch(InTrackType)
800     Ветка EMediaTrackType::Video
802       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num())
804         Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)][InTrackIndex]]);
805         Объявляет — FString Name(ti.MP4Track->GetCommonMetadata().Name);
806         Если (Name.IsEmpty())
808           Записывает в Name значение FString::Printf(TEXT("Video track #%u"), ti.TrackID)
810         Возвращает FText::FromString(Name)
812       Выходит из ближайшего цикла или switch — break;
814     Ветка EMediaTrackType::Audio
816       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num())
818         Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)][InTrackIndex]]);
819         Объявляет — FString Name(ti.MP4Track->GetCommonMetadata().Name);
820         Если (Name.IsEmpty())
822           Записывает в Name значение FString::Printf(TEXT("Audio track #%u"), ti.TrackID)
824         Возвращает FText::FromString(Name)
826       Выходит из ближайшего цикла или switch — break;
830 Возвращает FText()
```

<a id="sym-448511"></a>

## FElectraProtronPlayer::FImpl::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 833 · function

```
FString FElectraProtronPlayer::FImpl::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 833–858

```
835 Если (InTrackIndex >= 0)
837   Выбор ветви — switch(InTrackType)
839     Ветка EMediaTrackType::Video
841       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num())
843         Возвращает Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)][InTrackIndex]]->CodecInfo.LanguageTag.Get()
845       Выходит из ближайшего цикла или switch — break;
847     Ветка EMediaTrackType::Audio
849       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num())
851         Возвращает Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)][InTrackIndex]]->CodecInfo.LanguageTag.Get()
853       Выходит из ближайшего цикла или switch — break;
857 Возвращает FString()
```

<a id="sym-448512"></a>

## FElectraProtronPlayer::FImpl::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 860 · function

```
FString FElectraProtronPlayer::FImpl::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 860–885

```
862 Если (InTrackIndex >= 0)
864   Выбор ветви — switch(InTrackType)
866     Ветка EMediaTrackType::Video
868       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num())
870         Возвращает FString::Printf(TEXT("%u"), Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)][InTrackIndex]]->TrackID)
872       Выходит из ближайшего цикла или switch — break;
874     Ветка EMediaTrackType::Audio
876       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num())
878         Возвращает FString::Printf(TEXT("%u"), Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)][InTrackIndex]]->TrackID)
880       Выходит из ближайшего цикла или switch — break;
884 Возвращает FString()
```

<a id="sym-448513"></a>

## FElectraProtronPlayer::FImpl::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 887 · function

```
bool FElectraProtronPlayer::FImpl::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat)
```

Границы Ctags с фрагментами · строки 887–909

```
889 Если (InTrackIndex >= 0 && InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num() && InFormatIndex == 0)
891   Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)][InTrackIndex]]);
892   Объявляет — const Electra::FCodecTypeFormat::FVideo& vi(ti.CodecInfo.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
893   Записывает в OutFormat.Dim.X значение (int32) vi.Width
894   Записывает в OutFormat.Dim.Y значение (int32) vi.Height
895   Если (vi.FrameRate.IsValid())
897     Записывает в OutFormat.FrameRate значение (float) vi.FrameRate.AsDecimal()
898     Записывает в OutFormat.FrameRates значение TRange<float>{ OutFormat.FrameRate }
900   Иначе
902     Записывает в OutFormat.FrameRate значение 0.0f
903     Записывает в OutFormat.FrameRates значение TRange<float>{ OutFormat.FrameRate }
905   Записывает в OutFormat.TypeName значение ti.CodecInfo.HumanReadableFormatInfo
906   Возвращает true
908 Возвращает false
```

<a id="sym-448514"></a>

## FElectraProtronPlayer::FImpl::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 911 · function

```
bool FElectraProtronPlayer::FImpl::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat)
```

Границы Ctags с фрагментами · строки 911–924

```
913 Если (InTrackIndex >= 0 && InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num() && InFormatIndex == 0)
915   Объявляет — const FTrackInfo& ti(*Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)][InTrackIndex]]);
916   Объявляет — const Electra::FCodecTypeFormat::FAudio& ai(ti.CodecInfo.Properties.Get<Electra::FCodecTypeFormat::FAudio>());
917   Записывает в OutFormat.BitsPerSample значение 16
918   Записывает в OutFormat.NumChannels значение ai.NumChannels
919   Записывает в OutFormat.SampleRate значение ai.SampleRate
920   Записывает в OutFormat.TypeName значение ti.CodecInfo.HumanReadableFormatInfo
921   Возвращает true
923 Возвращает false
```

<a id="sym-448515"></a>

## FElectraProtronPlayer::FImpl::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 926 · function

```
int32 FElectraProtronPlayer::FImpl::GetSelectedTrack(EMediaTrackType InTrackType)
```

Границы Ctags · строки 926–940

```
928 Выбор ветви — switch(InTrackType)
930   Ветка EMediaTrackType::Video
932     Возвращает TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)]
934   Ветка EMediaTrackType::Audio
936     Возвращает TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)]
939 Возвращает -1
```

<a id="sym-448516"></a>

## FElectraProtronPlayer::FImpl::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 943 · function

```
bool FElectraProtronPlayer::FImpl::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 943–991

```
945 Если (InTrackIndex < -1)
947   Записывает в InTrackIndex значение -1
949 Выбор ветви — switch(InTrackType)
951   Ветка EMediaTrackType::Video
953     Объявляет — const auto TypeIndex = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video);
954     Если (InTrackIndex < UsableTrackArrayIndicesByType[TypeIndex].Num())
956       Если (TrackSelection.SelectedTrackIndex[TypeIndex] != InTrackIndex)
958         Записывает в TrackSelection.SelectedTrackIndex[TypeIndex] значение InTrackIndex
959         Записывает в TrackSelection.bChanged значение true
960         Записывает в bAreRatesValid значение false
961         Вызывает UpdateTrackLoader(TypeIndex)
962         Вызывает HandleActiveTrackChanges()
964       Возвращает true
966     Выходит из ближайшего цикла или switch — break;
968   Ветка EMediaTrackType::Audio
970     Объявляет — const auto TypeIndex = CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio);
971     Если (InTrackIndex < UsableTrackArrayIndicesByType[TypeIndex].Num())
973       Если (TrackSelection.SelectedTrackIndex[TypeIndex] != InTrackIndex)
975         Записывает в TrackSelection.SelectedTrackIndex[TypeIndex] значение InTrackIndex
976         Записывает в TrackSelection.bChanged значение true
977         Записывает в bAreRatesValid значение false
978         Вызывает UpdateTrackLoader(TypeIndex)
979         Вызывает HandleActiveTrackChanges()
981       Возвращает true
983     Выходит из ближайшего цикла или switch — break;
985   Ветка default
987     Выходит из ближайшего цикла или switch — break;
990 Возвращает false
```

<a id="sym-448517"></a>

## FElectraProtronPlayer::FImpl::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 993 · function

```
bool FElectraProtronPlayer::FImpl::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 993–996

```
995 Возвращает false
```

<a id="sym-448518"></a>

## FElectraProtronPlayer::FImpl::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 998 · function

```
TOptional<FTimespan> FElectraProtronPlayer::FImpl::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex)
```

Границы Ctags · строки 998–1027

```
1000 Если (InTrackIndex >= 0)
1002   Выбор ветви — switch(InTrackType)
1004     Ветка EMediaTrackType::Video
1006       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)].Num())
1008         Возвращает Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)][InTrackIndex]]->Duration
1010       Выходит из ближайшего цикла или switch — break;
1012     Ветка EMediaTrackType::Audio
1014       Если (InTrackIndex < UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)].Num())
1016         Возвращает Tracks[UsableTrackArrayIndicesByType[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)][InTrackIndex]]->Duration
1018       Выходит из ближайшего цикла или switch — break;
1020     Ветка default
1022       Выходит из ближайшего цикла или switch — break;
1026 Возвращает TOptional<FTimespan>()
```

<a id="sym-448519"></a>

## FElectraProtronPlayer::FImpl::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1030 · function

```
bool FElectraProtronPlayer::FImpl::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges)
```

Границы Ctags · строки 1030–1058

```
1032 Если (InState == EMediaCacheState::Loading)
1034   Если (TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)] >= 0)
1036     Записывает в OutTimeRanges значение VideoLoaderThread.GetTimeRangesToLoad()
1037     Возвращает true
1039   Иначе
1039     Если (TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)] >= 0)
1041       Записывает в OutTimeRanges значение AudioLoaderThread.GetTimeRangesToLoad()
1042       Возвращает true
1045 Иначе
1045   Если (InState == EMediaCacheState::Loaded)
1047     Если (TrackSelection.SelectedTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)] >= 0)
1049       Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1050       Если (sqi.IsValid())
1052         Вызывает sqi->GetVideoCache().QueryCacheState(OutTimeRanges)
1053         Возвращает true
1057 Возвращает false
```

<a id="sym-448520"></a>

## FElectraProtronPlayer::FImpl::GetSampleCount

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1060 · function

```
int32 FElectraProtronPlayer::FImpl::GetSampleCount(EMediaCacheState InState)
```

Границы Ctags · строки 1060–1063

```
1062 Возвращает 0
```

<a id="sym-448521"></a>

## FElectraProtronPlayer::FImpl::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1065 · function

```
float FElectraProtronPlayer::FImpl::GetRate()
```

Границы Ctags · строки 1065–1068

```
1067 Возвращает CurrentRate
```

<a id="sym-448522"></a>

## FElectraProtronPlayer::FImpl::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1070 · function

```
bool FElectraProtronPlayer::FImpl::SetRate(float InRate)
```

Границы Ctags · строки 1070–1078

```
1072 Вызывает HandleActiveTrackChanges()
1074 Записывает в IntendedRate значение InRate
1075 Вызывает HandleRateChanges()
1077 Возвращает true
```

<a id="sym-448523"></a>

## FElectraProtronPlayer::FImpl::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1080 · function

```
FTimespan FElectraProtronPlayer::FImpl::GetTime()
```

Границы Ctags · строки 1080–1083

```
1082 Возвращает CurrentPlayPosTime
```

<a id="sym-448524"></a>

## FElectraProtronPlayer::FImpl::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1085 · function

```
bool FElectraProtronPlayer::FImpl::SetLooping(bool bInLooping)
```

Границы Ctags · строки 1085–1098

```
1087 Объявляет — bool bOk = true;
1088 Если (bOk && !VideoDecoderThread.SetLooping(bInLooping))
1090   Записывает в bOk значение false
1092 Если (bOk && !AudioDecoderThread.SetLooping(bInLooping))
1094   Записывает в bOk значение false
1096 Записывает в SharedPlayParams->bShouldLoop значение bInLooping && bOk
1097 Возвращает bOk
```

<a id="sym-448525"></a>

## FElectraProtronPlayer::FImpl::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1100 · function

```
bool FElectraProtronPlayer::FImpl::IsLooping()
```

Границы Ctags · строки 1100–1103

```
1102 Возвращает SharedPlayParams->bShouldLoop
```

<a id="sym-448526"></a>

## FElectraProtronPlayer::FImpl::Seek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1105 · function

```
void FElectraProtronPlayer::FImpl::Seek(const FTimespan & InTime,int32 InNewSequenceIndex,const TOptional<int32> & InNewLoopIndex)
```

Границы Ctags · строки 1105–1119

```
1107 Объявляет — FSeekRequest sr;
1108 Записывает в sr.NewTime значение InTime
1109 Записывает в sr.NewSequenceIndex значение InNewSequenceIndex
1110 Записывает в sr.NewLoopIndex значение InNewLoopIndex
1111 Если (CurrentSampleQueueInterface.IsValid())
1113   Вызывает CurrentSampleQueueInterface->SeekIssuedTo(InTime, TOptional<int32>(InNewSequenceIndex))
1115 Вызывает SeekRequestLock.Lock()
1116 Записывает в PendingSeekRequest значение MoveTemp(sr)
1117 Вызывает SeekRequestLock.Unlock()
1118 Вызывает WorkMessageSignal.Signal()
```

<a id="sym-448527"></a>

## FElectraProtronPlayer::FImpl::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1121 · function

```
TRange<FTimespan> FElectraProtronPlayer::FImpl::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet)
```

Границы Ctags · строки 1121–1124

```
1123 Возвращает InRangeToGet == EMediaTimeRangeType::Absolute ? TRange<FTimespan>(FTimespan(0), GetDuration()) : CurrentPlaybackRange
```

<a id="sym-448528"></a>

## FElectraProtronPlayer::FImpl::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1126 · function

```
bool FElectraProtronPlayer::FImpl::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

Границы Ctags · строки 1126–1159

```
1129 Если (Duration <= FTimespan::Zero() || InTimeRange.IsDegenerate() || !InTimeRange.HasLowerBound() || !InTimeRange.HasUpperBound() || InTimeRange.GetLowerBoundValue() > InTimeRange.GetUpperBoundValue())
1131   Возвращает false
1134 Если (InTimeRange.IsEmpty())
1136   Записывает в CurrentPlaybackRange значение TRange<FTimespan>(FTimespan(0), GetDuration())
1138 Иначе
1140   Объявляет — TRange<FTimespan> r(InTimeRange);
1141   Если (r.GetLowerBoundValue() < FTimespan::Zero())
1143     Вызывает UE_LOGF(LogElectraProtron, Warning, "Clamping start of playback range to zero as it was set negative.")
1144     Вызывает r.SetLowerBoundValue(FTimespan::Zero())
1146   Если (r.GetUpperBoundValue() > Duration)
1148     Вызывает UE_LOGF(LogElectraProtron, Warning, "Clamping end of playback range to movie duration as it was set larger.")
1149     Вызывает r.SetUpperBoundValue(Duration)
1151   Записывает в CurrentPlaybackRange значение MoveTemp(r)
1153 Вызывает CurrentSampleQueueInterface->SetPlaybackRange(CurrentPlaybackRange)
1154 Вызывает VideoLoaderThread.SetPlaybackRange(CurrentPlaybackRange)
1155 Вызывает AudioLoaderThread.SetPlaybackRange(CurrentPlaybackRange)
1156 Вызывает VideoDecoderThread.SetPlaybackRange(CurrentPlaybackRange)
1157 Вызывает AudioDecoderThread.SetPlaybackRange(CurrentPlaybackRange)
1158 Возвращает true
```

<a id="sym-448529"></a>

## FElectraProtronPlayer::FImpl::TickFetch

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1161 · function

```
void FElectraProtronPlayer::FImpl::TickFetch(FTimespan InDeltaTime,FTimespan InTimecode)
```

Границы Ctags · строки 1161–1163

```
1162 Пустое тело функции.
```

<a id="sym-448530"></a>

## FElectraProtronPlayer::FImpl::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1165 · function

```
void FElectraProtronPlayer::FImpl::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

Границы Ctags · строки 1165–1213

```
1167 Если (LastErrorMessage.IsEmpty())
1169   Если (!VideoDecoderThread.GetLastError().IsEmpty())
1171     Записывает в LastErrorMessage значение VideoDecoderThread.GetLastError()
1173   Иначе
1173     Если (!AudioDecoderThread.GetLastError().IsEmpty())
1175       Записывает в LastErrorMessage значение AudioDecoderThread.GetLastError()
1177     Иначе
1177       Если (!VideoLoaderThread.GetLastError().IsEmpty())
1179         Записывает в LastErrorMessage значение VideoLoaderThread.GetLastError()
1181       Иначе
1181         Если (!AudioLoaderThread.GetLastError().IsEmpty())
1183           Записывает в LastErrorMessage значение AudioLoaderThread.GetLastError()
1187 Объявляет — auto sqi = GetCurrentSampleQueueInterface();
1188 Если (sqi.IsValid())
1190   Объявляет — FMediaTimeStamp ts = sqi->GetLastHandedOutTimestamp();
1191   Объявляет — const bool bIsVideoActive = TrackSelection.ActiveTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video)] != -1;
1192   Объявляет — const bool bIsAudioActive = TrackSelection.ActiveTrackIndex[CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio)] != -1;
1193   Если (ts.IsValid())
1195     Объявляет — FTimespan NewPos = ts.GetTime();
1196     Если (bIsVideoActive)
1198       Вызывает VideoDecoderThread.SetEstimatedPlaybackTime(NewPos)
1199       Записывает в CurrentPlayPosTime значение NewPos
1201     Если (!bIsAudioActive)
1203       Вызывает AudioDecoderThread.SetEstimatedPlaybackTime(NewPos)
1206   Иначе
1206     Если (bIsAudioActive)
1208       Объявляет — FTimespan NewPos = AudioDecoderThread.GetEstimatedPlaybackTime();
1209       Вызывает VideoDecoderThread.SetEstimatedPlaybackTime(NewPos)
1210       Записывает в CurrentPlayPosTime значение NewPos
```

<a id="sym-448531"></a>

## FElectraProtronPlayer::FImpl::UpdateTrackLoader

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1216 · function

```
void FElectraProtronPlayer::FImpl::UpdateTrackLoader(int32 InCodecTypeIndex)
```

Границы Ctags · строки 1216–1244

```
1218 Если (TrackSelection.SelectedTrackIndex[InCodecTypeIndex] >= 0)
1220   Объявляет — auto Track = Tracks[UsableTrackArrayIndicesByType[InCodecTypeIndex][TrackSelection.SelectedTrackIndex[InCodecTypeIndex]]];
1221   Вызывает check(Track.IsValid())
1222   Если (Track.IsValid())
1225     Если (!TrackSampleBuffers.Contains(Track->TrackID))
1228       Объявляет — TSharedPtr<FMP4TrackSampleBuffer, ESPMode::ThreadSafe> tsb = MakeShared<FMP4TrackSampleBuffer, ESPMode::ThreadSafe>();
1229       Записывает в tsb->TrackAndCodecInfo значение Track
1230       Записывает в tsb->TrackID значение Track->TrackID
1231       Вызывает TrackSampleBuffers.Emplace(Track->TrackID, MoveTemp(tsb))
1234     Если (InCodecTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
1236       Вызывает VideoLoaderThread.RequestLoad(TrackSampleBuffers[Track->TrackID], CurrentPlayPosTime)
1238     Иначе
1238       Если (InCodecTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Audio))
1240         Вызывает AudioLoaderThread.RequestLoad(TrackSampleBuffers[Track->TrackID], CurrentPlayPosTime)
```

<a id="sym-448532"></a>

## FElectraProtronPlayer::FImpl::FetchBestVideoSampleForTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1248 · function

```
IMediaSamples::EFetchBestSampleResult FElectraProtronPlayer::FImpl::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & InTimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bInReverse,bool bInConsistentResult)
```

Границы Ctags · строки 1248–1267

```
1250 Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1251 Если (sqi.IsValid())
1253   Объявляет — FProtronVideoCache::EGetResult gr = sqi->GetVideoCache().GetFrame(OutSample, InTimeRange, IsLooping(), bInReverse, bInConsistentResult);
1254   Если (gr == FProtronVideoCache::EGetResult::Hit)
1256     Вызывает sqi->UpdateNextExpectedTimestamp(OutSample, bInReverse, IsLooping())
1257     Вызывает sqi->UpdateLastHandedOutTimestamp(OutSample)
1258     Возвращает IMediaSamples::EFetchBestSampleResult::Ok
1260   Иначе
1260     Если (gr == FProtronVideoCache::EGetResult::PurgedEmpty)
1262       Вызывает sqi->ResetCurrentTimestamps()
1263       Возвращает IMediaSamples::EFetchBestSampleResult::PurgedToEmpty
1266 Возвращает IMediaSamples::EFetchBestSampleResult::NoSample
```

<a id="sym-448533"></a>

## FElectraProtronPlayer::FImpl::FetchAudio

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1268 · function

```
bool FElectraProtronPlayer::FImpl::FetchAudio(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Границы Ctags · строки 1268–1272

```
1270 Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1271 Возвращает sqi.IsValid() ? sqi->GetCurrentSampleQueue()->FetchAudio(InTimeRange, OutSample) : false
```

<a id="sym-448534"></a>

## FElectraProtronPlayer::FImpl::FetchCaption

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1273 · function

```
bool FElectraProtronPlayer::FImpl::FetchCaption(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1273–1276

```
1275 Возвращает false
```

<a id="sym-448535"></a>

## FElectraProtronPlayer::FImpl::FetchMetadata

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1277 · function

```
bool FElectraProtronPlayer::FImpl::FetchMetadata(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1277–1280

```
1279 Возвращает false
```

<a id="sym-448536"></a>

## FElectraProtronPlayer::FImpl::FetchSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1281 · function

```
bool FElectraProtronPlayer::FImpl::FetchSubtitle(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1281–1284

```
1283 Возвращает false
```

<a id="sym-448537"></a>

## FElectraProtronPlayer::FImpl::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1285 · function

```
void FElectraProtronPlayer::FImpl::FlushSamples()
```

Границы Ctags · строки 1285–1287

```
1286 Пустое тело функции.
```

<a id="sym-448538"></a>

## FElectraProtronPlayer::FImpl::SetMinExpectedNextSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1288 · function

```
void FElectraProtronPlayer::FImpl::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

Границы Ctags · строки 1288–1295

```
1290 Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1291 Если (sqi.IsValid())
1293   Вызывает sqi->GetCurrentSampleQueue()->SetMinExpectedNextSequenceIndex(InNextSequenceIndex)
```

<a id="sym-448539"></a>

## FElectraProtronPlayer::FImpl::PeekVideoSampleTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1296 · function

```
bool FElectraProtronPlayer::FImpl::PeekVideoSampleTime(FMediaTimeStamp & OutTimeStamp)
```

Границы Ctags · строки 1296–1300

```
1298 Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1299 Возвращает sqi.IsValid() ? sqi->PeekVideoSampleTime(OutTimeStamp) : false
```

<a id="sym-448540"></a>

## FElectraProtronPlayer::FImpl::CanReceiveVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1301 · function

```
bool FElectraProtronPlayer::FImpl::CanReceiveVideoSamples(uint32 InNum) const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 1301–1304

```
1303 Возвращает true
```

<a id="sym-448541"></a>

## FElectraProtronPlayer::FImpl::CanReceiveAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1305 · function

```
bool FElectraProtronPlayer::FImpl::CanReceiveAudioSamples(uint32 InNum) const
```

Границы Ctags · строки 1305–1309

```
1307 Объявляет — TSharedPtr<FSampleQueueInterface, ESPMode::ThreadSafe> sqi(GetCurrentSampleQueueInterface());
1308 Возвращает sqi.IsValid() ? sqi->CanEnqueueAudioSample() : true
```

<a id="sym-448542"></a>

## FElectraProtronPlayer::FImpl::CanReceiveSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1310 · function

```
bool FElectraProtronPlayer::FImpl::CanReceiveSubtitleSamples(uint32 InNum) const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 1310–1313

```
1312 Возвращает true
```

<a id="sym-448543"></a>

## FElectraProtronPlayer::FImpl::CanReceiveCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1314 · function

```
bool FElectraProtronPlayer::FImpl::CanReceiveCaptionSamples(uint32 InNum) const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 1314–1317

```
1316 Возвращает true
```

<a id="sym-448544"></a>

## FElectraProtronPlayer::FImpl::CanReceiveMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1318 · function

```
bool FElectraProtronPlayer::FImpl::CanReceiveMetadataSamples(uint32 InNum) const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 1318–1321

```
1320 Возвращает true
```

<a id="sym-448545"></a>

## FElectraProtronPlayer::FImpl::NumAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1322 · function

```
int32 FElectraProtronPlayer::FImpl::NumAudioSamples() const
```

Границы Ctags · строки 1322–1325

```
1324 Возвращает 0
```

<a id="sym-448546"></a>

## FElectraProtronPlayer::FImpl::NumCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1326 · function

```
int32 FElectraProtronPlayer::FImpl::NumCaptionSamples() const
```

Границы Ctags · строки 1326–1329

```
1328 Возвращает 0
```

<a id="sym-448547"></a>

## FElectraProtronPlayer::FImpl::NumMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1330 · function

```
int32 FElectraProtronPlayer::FImpl::NumMetadataSamples() const
```

Границы Ctags · строки 1330–1333

```
1332 Возвращает 0
```

<a id="sym-448548"></a>

## FElectraProtronPlayer::FImpl::NumSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1334 · function

```
int32 FElectraProtronPlayer::FImpl::NumSubtitleSamples() const
```

Границы Ctags · строки 1334–1337

```
1336 Возвращает 0
```

<a id="sym-448549"></a>

## FElectraProtronPlayer::FImpl::NumVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.cpp, строка 1338 · function

```
int32 FElectraProtronPlayer::FImpl::NumVideoSamples() const
```

Границы Ctags · строки 1338–1341

```
1340 Возвращает 0
```

<a id="sym-448550"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::FSampleQueueInterface

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 39 · function

```
FElectraProtronPlayer::FImpl::FSampleQueueInterface::FSampleQueueInterface(int32 InNumVideoFramesToCacheAhead,int32 InNumVideoFramesToCacheBehind)
```

AST · строки 39–48

```
40 Инициализирует — : SampleQueue(MakeShared<FMediaSamples, ESPMode::ThreadSafe>()) , NumVideoFramesToCache(InNumVideoFramesToCacheAhead + InNumVideoFramesToCacheBehind)
44 Вызывает check(InNumVideoFramesToCacheAhead >= 4)
46 Вызывает check(InNumVideoFramesToCacheBehind >= 4)
47 Вызывает VideoCache.SetMaxFramesToCache(InNumVideoFramesToCacheAhead, InNumVideoFramesToCacheBehind)
```

<a id="sym-448551"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetMaxVideoFramesToCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 50 · function

```
int32 FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetMaxVideoFramesToCache()
```

AST · строки 50–53

```
52 Возвращает NumVideoFramesToCache
```

<a id="sym-448552"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 55 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetMovieDuration(FTimespan InDuration)
```

AST · строки 55–59

```
57 Записывает в Duration значение InDuration
58 Вызывает VideoCache.SetPlaybackRange(TRange<FTimespan>(FTimespan(0), InDuration))
```

<a id="sym-448553"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 61 · function

```
FTimespan FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetMovieDuration()
```

AST · строки 61–64

```
63 Возвращает Duration
```

<a id="sym-448554"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 66 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetPlaybackRange(TRange<FTimespan> InRange)
```

AST · строки 66–69

```
68 Записывает в PlaybackRange значение MoveTemp(InRange)
```

<a id="sym-448555"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 71 · function

```
TRange<FTimespan> FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetPlaybackRange()
```

AST · строки 71–74

```
73 Возвращает PlaybackRange
```

<a id="sym-448556"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetPlaybackRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 76 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetPlaybackRate(float InNewRate)
```

AST · строки 76–80

```
78 Записывает в PlaybackRate значение InNewRate
79 Вызывает VideoCache.SetPlaybackRate(InNewRate)
```

<a id="sym-448557"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SeekIssuedTo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 82 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SeekIssuedTo(FTimespan InToTime,TOptional<int32> InNextSequenceIndex)
```

AST · строки 82–92

```
84 Записывает в MinSeqIdx значение InNextSequenceIndex
85 Вызывает SampleQueue->SetMinExpectedNextSequenceIndex(InNextSequenceIndex)
86 Вызывает VideoCache.SeekIssuedTo(InToTime)
87 Объявляет — FScopeLock lock(&TimestampLock);
88 Вызывает NextExpectedTimestamp.Invalidate()
89 Вызывает LastHandedOutTimestamp.Invalidate()
90 Записывает в bVideoSampleWillBeReady значение false
91 Записывает в bAudioSampleWillBeReady значение false
```

<a id="sym-448558"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetVideoTrackEnabled

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 94 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetVideoTrackEnabled(bool bInEnabled)
```

Выполняет присваивание bIsVideoTrackEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в bIsVideoTrackEnabled значение bInEnabled
```

<a id="sym-448559"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetAudioTrackEnabled

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 98 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::SetAudioTrackEnabled(bool bInEnabled)
```

Выполняет присваивание bIsAudioTrackEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в bIsAudioTrackEnabled значение bInEnabled
```

<a id="sym-448560"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::IsVideoTrackEnabled

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 102 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::IsVideoTrackEnabled() const
```

AST · строки 102–105

```
104 Возвращает bIsVideoTrackEnabled
```

<a id="sym-448561"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::IsAudioTrackEnabled

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 106 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::IsAudioTrackEnabled() const
```

AST · строки 106–109

```
108 Возвращает bIsAudioTrackEnabled
```

<a id="sym-448562"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::VideoSampleWillBeReady

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 110 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::VideoSampleWillBeReady()
```

Выполняет присваивание bVideoSampleWillBeReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в bVideoSampleWillBeReady значение true
```

<a id="sym-448563"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::AudioSampleWillBeReady

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 114 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::AudioSampleWillBeReady()
```

Выполняет присваивание bAudioSampleWillBeReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в bAudioSampleWillBeReady значение true
```

<a id="sym-448564"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::AreRequiredSamplesReady

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 118 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::AreRequiredSamplesReady() const
```

AST · строки 118–122

```
120 Возвращает (!bIsVideoTrackEnabled || (bIsVideoTrackEnabled && bVideoSampleWillBeReady)) && (!bIsAudioTrackEnabled || (bIsAudioTrackEnabled && bAudioSampleWillBeReady))
```

<a id="sym-448565"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::CanEnqueueVideoSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 124 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::CanEnqueueVideoSample(FTimespan InPTS)
```

Возвращает результат VideoCache.CanAccept с аргументами InPTS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает VideoCache.CanAccept(InPTS)
```

<a id="sym-448566"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::CanEnqueueAudioSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 129 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::CanEnqueueAudioSample()
```

Возвращает результат SampleQueue->CanReceiveAudioSamples с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает SampleQueue->CanReceiveAudioSamples(1)
```

<a id="sym-448567"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::EnqueueVideoSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 134 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::EnqueueVideoSample(const TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> & InSample,FTimespan InRawPTS,FTimespan InRawDuration)
```

AST · строки 134–147

```
136 Если (InSample->GetTime().GetSequenceIndex() < MinSeqIdx.Get(0))
138   Завершает вызов без значения
140 Вызывает VideoCache.AddFrame(InSample, InRawPTS, InRawDuration)
142 Объявляет — FScopeLock lock(&TimestampLock);
143 Если (!NextExpectedTimestamp.IsValid())
145   Записывает в NextExpectedTimestamp значение InSample->GetTime()
```

<a id="sym-448568"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::EnqueueAudioSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 149 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::EnqueueAudioSample(const TSharedRef<IMediaAudioSample,ESPMode::ThreadSafe> & InSample)
```

Передаёт управление SampleQueue->AddAudio с аргументами InSample. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает SampleQueue->AddAudio(InSample)
```

<a id="sym-448569"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetCurrentSampleQueue

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 154 · function

```
TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetCurrentSampleQueue()
```

AST · строки 154–157

```
156 Возвращает SampleQueue
```

<a id="sym-448570"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::PeekVideoSampleTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 159 · function

```
bool FElectraProtronPlayer::FImpl::FSampleQueueInterface::PeekVideoSampleTime(FMediaTimeStamp & OutTimeStamp)
```

AST · строки 159–168

```
161 Объявляет — FScopeLock lock(&TimestampLock);
162 Если (NextExpectedTimestamp.IsValid())
164   Записывает в OutTimeStamp значение NextExpectedTimestamp
165   Возвращает true
167 Возвращает false
```

<a id="sym-448571"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::UpdateLastHandedOutTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 170 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::UpdateLastHandedOutTimestamp(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & InSample)
```

AST · строки 170–174

```
172 Объявляет — FScopeLock lock(&TimestampLock);
173 Записывает в LastHandedOutTimestamp значение InSample->GetTime()
```

<a id="sym-448572"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetLastHandedOutTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 176 · function

```
FMediaTimeStamp FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetLastHandedOutTimestamp()
```

AST · строки 176–180

```
178 Объявляет — FScopeLock lock(&TimestampLock);
179 Возвращает LastHandedOutTimestamp
```

<a id="sym-448573"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::UpdateNextExpectedTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 182 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::UpdateNextExpectedTimestamp(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & InSample,bool bInReverse,bool bInIsLooping)
```

AST · строки 182–220

```
184 Объявляет — FScopeLock lock(&TimestampLock);
185 Если (!bInReverse)
187   Записывает в NextExpectedTimestamp значение InSample->GetTime() + InSample->GetDuration()
188   Если (NextExpectedTimestamp.GetTime() >= PlaybackRange.GetUpperBoundValue())
190     Если (bInIsLooping)
192       Обновляет NextExpectedTimestamp операцией -= с PlaybackRange.GetUpperBoundValue() - PlaybackRange.GetLowerBoundValue()
193       Вызывает NextExpectedTimestamp.AdjustLoopIndex(1)
195     Иначе
199       Вызывает NextExpectedTimestamp.SetTime(InSample->GetTime().GetTime())
203 Иначе
205   Записывает в NextExpectedTimestamp значение InSample->GetTime() - InSample->GetDuration()
206   Если (NextExpectedTimestamp.GetTime() < PlaybackRange.GetLowerBoundValue())
208     Если (bInIsLooping)
210       Обновляет NextExpectedTimestamp операцией += с PlaybackRange.GetUpperBoundValue() - PlaybackRange.GetLowerBoundValue()
211       Вызывает NextExpectedTimestamp.AdjustLoopIndex(-1)
213     Иначе
216       Вызывает NextExpectedTimestamp.SetTime(PlaybackRange.GetLowerBoundValue())
```

<a id="sym-448574"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::ResetCurrentTimestamps

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 222 · function

```
void FElectraProtronPlayer::FImpl::FSampleQueueInterface::ResetCurrentTimestamps()
```

AST · строки 222–227

```
224 Объявляет — FScopeLock lock(&TimestampLock);
225 Вызывает LastHandedOutTimestamp.Invalidate()
226 Вызывает NextExpectedTimestamp.Invalidate()
```

<a id="sym-448575"></a>

## FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetVideoCache

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 229 · function

```
FProtronVideoCache & FElectraProtronPlayer::FImpl::FSampleQueueInterface::GetVideoCache()
```

Границы Ctags · строки 229–232

```
231 Возвращает VideoCache
```

<a id="sym-448576"></a>

## FElectraProtronPlayer::FImpl::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 254 · prototype

```
FElectraProtronPlayer::FImpl::DECLARE_DELEGATE_OneParam(FCompletionDelegate,ImplPointer)
```

Явное объявление · строки 254–254

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompletionDelegate,ImplPointer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-448577"></a>

## FElectraProtronPlayer::FImpl::FImpl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 256 · prototype

```
FElectraProtronPlayer::FImpl::FImpl()
```

[Разбор связанной реализации](symbols-0449.md#sym-448486)

<a id="sym-448578"></a>

## FElectraProtronPlayer::FImpl::~FImpl

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 257 · prototype

```
FElectraProtronPlayer::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0449.md#sym-448487)

<a id="sym-448579"></a>

## FElectraProtronPlayer::FImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 266 · prototype

```
void FElectraProtronPlayer::FImpl::Open(const FOpenParam & InParam,FCompletionDelegate InCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-448580"></a>

## FElectraProtronPlayer::FImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 267 · prototype

```
void FElectraProtronPlayer::FImpl::Close(FCompletionDelegate InCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-448581"></a>

## FElectraProtronPlayer::FImpl::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 268 · prototype

```
FString FElectraProtronPlayer::FImpl::GetLastError()
```

[Разбор связанной реализации](symbols-0449.md#sym-448491)

<a id="sym-448582"></a>

## FElectraProtronPlayer::FImpl::HasReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 269 · prototype

```
bool FElectraProtronPlayer::FImpl::HasReachedEnd()
```

[Разбор связанной реализации](symbols-0449.md#sym-448492)

<a id="sym-448583"></a>

## FElectraProtronPlayer::FImpl::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 272 · function

```
FTimespan FElectraProtronPlayer::FImpl::GetDuration()
```

AST · строки 272–273

```
273 Возвращает Duration
```

<a id="sym-448584"></a>

## FElectraProtronPlayer::FImpl::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 274 · prototype

```
FVariant FElectraProtronPlayer::FImpl::GetMediaInfo(FName InInfoName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448506)

<a id="sym-448585"></a>

## FElectraProtronPlayer::FImpl::GetAudioTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 275 · prototype

```
bool FElectraProtronPlayer::FImpl::GetAudioTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaAudioTrackFormat & OutFormat)
```

[Разбор связанной реализации](symbols-0449.md#sym-448514)

<a id="sym-448586"></a>

## FElectraProtronPlayer::FImpl::GetNumTracks

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 276 · prototype

```
int32 FElectraProtronPlayer::FImpl::GetNumTracks(EMediaTrackType InTrackType)
```

[Разбор связанной реализации](symbols-0449.md#sym-448507)

<a id="sym-448587"></a>

## FElectraProtronPlayer::FImpl::GetNumTrackFormats

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 277 · prototype

```
int32 FElectraProtronPlayer::FImpl::GetNumTrackFormats(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448508)

<a id="sym-448588"></a>

## FElectraProtronPlayer::FImpl::GetSelectedTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 278 · prototype

```
int32 FElectraProtronPlayer::FImpl::GetSelectedTrack(EMediaTrackType InTrackType)
```

[Разбор связанной реализации](symbols-0449.md#sym-448515)

<a id="sym-448589"></a>

## FElectraProtronPlayer::FImpl::GetTrackDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 279 · prototype

```
FText FElectraProtronPlayer::FImpl::GetTrackDisplayName(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448510)

<a id="sym-448590"></a>

## FElectraProtronPlayer::FImpl::GetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 280 · prototype

```
int32 FElectraProtronPlayer::FImpl::GetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448509)

<a id="sym-448591"></a>

## FElectraProtronPlayer::FImpl::GetTrackLanguage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 281 · prototype

```
FString FElectraProtronPlayer::FImpl::GetTrackLanguage(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448511)

<a id="sym-448592"></a>

## FElectraProtronPlayer::FImpl::GetTrackName

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 282 · prototype

```
FString FElectraProtronPlayer::FImpl::GetTrackName(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448512)

<a id="sym-448593"></a>

## FElectraProtronPlayer::FImpl::GetVideoTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 283 · prototype

```
bool FElectraProtronPlayer::FImpl::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat)
```

[Разбор связанной реализации](symbols-0449.md#sym-448513)

<a id="sym-448594"></a>

## FElectraProtronPlayer::FImpl::SelectTrack

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 284 · prototype

```
bool FElectraProtronPlayer::FImpl::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448516)

<a id="sym-448595"></a>

## FElectraProtronPlayer::FImpl::SetTrackFormat

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 285 · prototype

```
bool FElectraProtronPlayer::FImpl::SetTrackFormat(EMediaTrackType InTrackType,int32 InTrackIndex,int32 InFormatIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448517)

<a id="sym-448596"></a>

## FElectraProtronPlayer::FImpl::GetTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 286 · prototype

```
TOptional<FTimespan> FElectraProtronPlayer::FImpl::GetTrackDuration(EMediaTrackType InTrackType,int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448518)

<a id="sym-448597"></a>

## FElectraProtronPlayer::FImpl::QueryCacheState

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 287 · prototype

```
bool FElectraProtronPlayer::FImpl::QueryCacheState(EMediaCacheState InState,TRangeSet<FTimespan> & OutTimeRanges)
```

[Разбор связанной реализации](symbols-0449.md#sym-448519)

<a id="sym-448598"></a>

## FElectraProtronPlayer::FImpl::GetSampleCount

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 288 · prototype

```
int32 FElectraProtronPlayer::FImpl::GetSampleCount(EMediaCacheState InState)
```

[Разбор связанной реализации](symbols-0449.md#sym-448520)

<a id="sym-448599"></a>

## FElectraProtronPlayer::FImpl::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 290 · prototype

```
TRangeSet<float> FElectraProtronPlayer::FImpl::GetSupportedRates(EMediaRateThinning InThinning)
```

[Разбор связанной реализации](symbols-0449.md#sym-448449)

<a id="sym-448600"></a>

## FElectraProtronPlayer::FImpl::GetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 291 · prototype

```
float FElectraProtronPlayer::FImpl::GetRate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448521)

<a id="sym-448601"></a>

## FElectraProtronPlayer::FImpl::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 292 · prototype

```
bool FElectraProtronPlayer::FImpl::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448522)

<a id="sym-448602"></a>

## FElectraProtronPlayer::FImpl::GetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 293 · prototype

```
FTimespan FElectraProtronPlayer::FImpl::GetTime()
```

[Разбор связанной реализации](symbols-0449.md#sym-448523)

<a id="sym-448603"></a>

## FElectraProtronPlayer::FImpl::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 294 · prototype

```
bool FElectraProtronPlayer::FImpl::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-0449.md#sym-448524)

<a id="sym-448604"></a>

## FElectraProtronPlayer::FImpl::IsLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 295 · prototype

```
bool FElectraProtronPlayer::FImpl::IsLooping()
```

[Разбор связанной реализации](symbols-0449.md#sym-448525)

<a id="sym-448605"></a>

## FElectraProtronPlayer::FImpl::Seek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 296 · prototype

```
void FElectraProtronPlayer::FImpl::Seek(const FTimespan & InTime,int32 InNewSequenceIndex,const TOptional<int32> & InNewLoopIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448526)

<a id="sym-448606"></a>

## FElectraProtronPlayer::FImpl::GetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 297 · prototype

```
TRange<FTimespan> FElectraProtronPlayer::FImpl::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet)
```

[Разбор связанной реализации](symbols-0449.md#sym-448527)

<a id="sym-448607"></a>

## FElectraProtronPlayer::FImpl::SetPlaybackTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 298 · prototype

```
bool FElectraProtronPlayer::FImpl::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448528)

<a id="sym-448608"></a>

## FElectraProtronPlayer::FImpl::TickFetch

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 300 · prototype

```
void FElectraProtronPlayer::FImpl::TickFetch(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0449.md#sym-448529)

<a id="sym-448609"></a>

## FElectraProtronPlayer::FImpl::TickInput

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 301 · prototype

```
void FElectraProtronPlayer::FImpl::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

[Разбор связанной реализации](symbols-0449.md#sym-448530)

<a id="sym-448610"></a>

## FElectraProtronPlayer::FImpl::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 304 · prototype

```
uint32 FElectraProtronPlayer::FImpl::Run()
```

[Разбор связанной реализации](symbols-0449.md#sym-448496)

Комментарий исходника

```
Inherited from FRunnable
```

<a id="sym-448611"></a>

## FElectraProtronPlayer::FImpl::Exit

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 305 · prototype

```
void FElectraProtronPlayer::FImpl::Exit()
```

[Разбор связанной реализации](symbols-0449.md#sym-448494)

<a id="sym-448612"></a>

## FElectraProtronPlayer::FImpl::FetchBestVideoSampleForTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 308 · prototype

```
EFetchBestSampleResult FElectraProtronPlayer::FImpl::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bInReverse,bool bInConsistentResult)
```

[Разбор связанной реализации](symbols-0449.md#sym-448532)

Комментарий исходника

```
Forwarded IMediaSamples interface methods from the enclosing FElectraProtronPlayer
```

<a id="sym-448613"></a>

## FElectraProtronPlayer::FImpl::FetchAudio

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 309 · prototype

```
bool FElectraProtronPlayer::FImpl::FetchAudio(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448533)

<a id="sym-448614"></a>

## FElectraProtronPlayer::FImpl::FetchCaption

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 310 · prototype

```
bool FElectraProtronPlayer::FImpl::FetchCaption(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448534)

<a id="sym-448615"></a>

## FElectraProtronPlayer::FImpl::FetchMetadata

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 311 · prototype

```
bool FElectraProtronPlayer::FImpl::FetchMetadata(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448535)

<a id="sym-448616"></a>

## FElectraProtronPlayer::FImpl::FetchSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 312 · prototype

```
bool FElectraProtronPlayer::FImpl::FetchSubtitle(TRange<FMediaTimeStamp> InTimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0449.md#sym-448536)

<a id="sym-448617"></a>

## FElectraProtronPlayer::FImpl::FlushSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 313 · prototype

```
void FElectraProtronPlayer::FImpl::FlushSamples()
```

[Разбор связанной реализации](symbols-0449.md#sym-448537)

<a id="sym-448618"></a>

## FElectraProtronPlayer::FImpl::SetMinExpectedNextSequenceIndex

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 314 · prototype

```
void FElectraProtronPlayer::FImpl::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448538)

<a id="sym-448619"></a>

## FElectraProtronPlayer::FImpl::PeekVideoSampleTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 315 · prototype

```
bool FElectraProtronPlayer::FImpl::PeekVideoSampleTime(FMediaTimeStamp & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0449.md#sym-448539)

<a id="sym-448620"></a>

## FElectraProtronPlayer::FImpl::CanReceiveVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 316 · prototype

```
bool FElectraProtronPlayer::FImpl::CanReceiveVideoSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448540)

<a id="sym-448621"></a>

## FElectraProtronPlayer::FImpl::CanReceiveAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 317 · prototype

```
bool FElectraProtronPlayer::FImpl::CanReceiveAudioSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448541)

<a id="sym-448622"></a>

## FElectraProtronPlayer::FImpl::CanReceiveSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 318 · prototype

```
bool FElectraProtronPlayer::FImpl::CanReceiveSubtitleSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448542)

<a id="sym-448623"></a>

## FElectraProtronPlayer::FImpl::CanReceiveCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 319 · prototype

```
bool FElectraProtronPlayer::FImpl::CanReceiveCaptionSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448543)

<a id="sym-448624"></a>

## FElectraProtronPlayer::FImpl::CanReceiveMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 320 · prototype

```
bool FElectraProtronPlayer::FImpl::CanReceiveMetadataSamples(uint32 InNum) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448544)

<a id="sym-448625"></a>

## FElectraProtronPlayer::FImpl::NumAudioSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 321 · prototype

```
int32 FElectraProtronPlayer::FImpl::NumAudioSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448545)

<a id="sym-448626"></a>

## FElectraProtronPlayer::FImpl::NumCaptionSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 322 · prototype

```
int32 FElectraProtronPlayer::FImpl::NumCaptionSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448546)

<a id="sym-448627"></a>

## FElectraProtronPlayer::FImpl::NumMetadataSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 323 · prototype

```
int32 FElectraProtronPlayer::FImpl::NumMetadataSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448547)

<a id="sym-448628"></a>

## FElectraProtronPlayer::FImpl::NumSubtitleSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 324 · prototype

```
int32 FElectraProtronPlayer::FImpl::NumSubtitleSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448548)

<a id="sym-448629"></a>

## FElectraProtronPlayer::FImpl::NumVideoSamples

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 325 · prototype

```
int32 FElectraProtronPlayer::FImpl::NumVideoSamples() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448549)

<a id="sym-448630"></a>

## FElectraProtronPlayer::FImpl::CodecTypeIndex

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 328 · function

```
int32 FElectraProtronPlayer::FImpl::CodecTypeIndex(const Electra::FCodecTypeFormat::EType InType)
```

AST · строки 328–329

```
329 Возвращает (int32) InType
```

<a id="sym-448631"></a>

## FElectraProtronPlayer::FImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 443 · prototype

```
void FElectraProtronPlayer::FImpl::StartThread()
```

[Разбор связанной реализации](symbols-0449.md#sym-448488)

<a id="sym-448632"></a>

## FElectraProtronPlayer::FImpl::SendWorkerThreadMessage

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 444 · prototype

```
void FElectraProtronPlayer::FImpl::SendWorkerThreadMessage(FWorkerThreadMessage && InMessage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-0449.md#sym-448489) · [строка 80](symbols-0449.md#sym-448490)

<a id="sym-448633"></a>

## FElectraProtronPlayer::FImpl::InternalOpen

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 446 · prototype

```
void FElectraProtronPlayer::FImpl::InternalOpen(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0449.md#sym-448497)

<a id="sym-448634"></a>

## FElectraProtronPlayer::FImpl::UpdateTrackLoader

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 448 · prototype

```
void FElectraProtronPlayer::FImpl::UpdateTrackLoader(int32 InCodecTypeIndex)
```

[Разбор связанной реализации](symbols-0449.md#sym-448531)

<a id="sym-448635"></a>

## FElectraProtronPlayer::FImpl::HandleActiveTrackChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 450 · prototype

```
void FElectraProtronPlayer::FImpl::HandleActiveTrackChanges()
```

[Разбор связанной реализации](symbols-0449.md#sym-448450)

<a id="sym-448636"></a>

## FElectraProtronPlayer::FImpl::HandleRateChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 451 · prototype

```
void FElectraProtronPlayer::FImpl::HandleRateChanges()
```

[Разбор связанной реализации](symbols-0449.md#sym-448452)

<a id="sym-448637"></a>

## FElectraProtronPlayer::FImpl::HandleSeekRequest

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 452 · prototype

```
void FElectraProtronPlayer::FImpl::HandleSeekRequest(const FSeekRequest & InSeekRequest)
```

[Разбор связанной реализации](symbols-0449.md#sym-448453)

<a id="sym-448638"></a>

## FElectraProtronPlayer::FImpl::GetCurrentSampleQueueInterface

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 493 · function

```
TSharedPtr<FSampleQueueInterface,ESPMode::ThreadSafe> FElectraProtronPlayer::FImpl::GetCurrentSampleQueueInterface() const
```

AST · строки 493–496

```
495 Возвращает CurrentSampleQueueInterface
```

<a id="sym-448639"></a>

## FElectraProtronPlayer::FImpl::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 501 · prototype

```
FElectraProtronPlayer::FImpl::DECLARE_DELEGATE_RetVal_ThreeParams(FMP4SamplePtr,FGetSampleDlg,FMP4TrackSampleBufferPtr,const FTrackIterator &,int32)
```

Явное объявление · строки 501–501

```
Объявляет одноадресный делегат. Аргументы объявления — (FMP4SamplePtr,FGetSampleDlg,FMP4TrackSampleBufferPtr,const FTrackIterator &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-448640"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::FLoaderThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 506 · function

```
FElectraProtronPlayer::FImpl::FLoaderThread::FLoaderThread(const FConfig & InConfig,int32 InCodecTypeIndex)
```

AST · строки 506–508

```
507 Инициализирует — : Config(InConfig), LoaderTypeIndex(InCodecTypeIndex)
508 Пустое тело функции.
```

<a id="sym-448641"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 510 · function

```
FString FElectraProtronPlayer::FImpl::FLoaderThread::GetLastError()
```

AST · строки 510–511

```
511 Возвращает LastErrorMessage
```

<a id="sym-448642"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 514 · prototype

```
uint32 FElectraProtronPlayer::FImpl::FLoaderThread::Run()
```

[Разбор связанной реализации](symbols-0449.md#sym-448688)

Комментарий исходника

```
Inherited from FRunnable
```

<a id="sym-448643"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 517 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::StartThread(const FString & InFilename,const TSharedPtr<FSharedPlayParams,ESPMode::ThreadSafe> & InSharedPlayParams)
```

[Разбор связанной реализации](symbols-0449.md#sym-448686)

Комментарий исходника

```
Thread start/stop
```

<a id="sym-448644"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 518 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::StopThread()
```

[Разбор связанной реализации](symbols-0449.md#sym-448687)

<a id="sym-448645"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 521 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::SetPlaybackRange(TRange<FTimespan> InRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448693)

Комментарий исходника

```
Called by the player
```

<a id="sym-448646"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::RequestLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 522 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::RequestLoad(FMP4TrackSampleBufferPtr InTrackSampleBuffer,FTimespan InTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448694)

<a id="sym-448647"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetTimeRangesToLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 523 · prototype

```
TRangeSet<FTimespan> FElectraProtronPlayer::FImpl::FLoaderThread::GetTimeRangesToLoad()
```

[Разбор связанной реализации](symbols-0449.md#sym-448692)

<a id="sym-448648"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 526 · prototype

```
FMP4SamplePtr FElectraProtronPlayer::FImpl::FLoaderThread::GetSample(FMP4TrackSampleBufferPtr InFromBuffer,const FTrackIterator & InAtIterator,int32 InWaitMicroseconds)
```

[Разбор связанной реализации](symbols-0449.md#sym-448691)

Комментарий исходника

```
Called by the decoder
```

<a id="sym-448649"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::FLoadRequest::Empty

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 535 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::FLoadRequest::Empty()
```

AST · строки 535–540

```
537 Вызывает TrackSampleBuffer.Reset()
538 Вызывает StartAtIterator.Reset()
539 Вызывает UpdateAtIterator.Reset()
```

<a id="sym-448650"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::Load

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 573 · prototype

```
ELoadResult FElectraProtronPlayer::FImpl::FLoaderThread::Load(FMP4TrackSampleBufferPtr InTrackSampleBuffer,FTrackIterator InAtIterator)
```

[Разбор связанной реализации](symbols-0449.md#sym-448695)

<a id="sym-448651"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 574 · prototype

```
FMP4SamplePtr FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample(const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FTrackIterator & InSampleIt,const FTrackIterator & InOptionalTimecodeIt,const Electra::FCodecTypeFormat::FTMCDTimecode & InTimecodeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-448652"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::CalcRangeToLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 585 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::CalcRangeToLoad(FSampleRange & OutRange,const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FTrackIterator & InSampleIt)
```

[Разбор связанной реализации](symbols-0449.md#sym-448689)

<a id="sym-448653"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetUnreferencedFrames

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 587 · prototype

```
void FElectraProtronPlayer::FImpl::FLoaderThread::GetUnreferencedFrames(TArray<uint32> & OutFramesToRemove,const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FSampleRange & InActiveSampleRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448690)

<a id="sym-448654"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::FDecoderThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 593 · function

```
FElectraProtronPlayer::FImpl::FDecoderThread::FDecoderThread(const FConfig & InConfig,int32 InCodecTypeIndex)
```

AST · строки 593–597

```
594 Инициализирует — : Config(InConfig), DecoderTypeIndex(InCodecTypeIndex)
596 Записывает в VideoDecoderOutputPool значение MakeShareable(new FElectraTextureSamplePool)
```

<a id="sym-448655"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 600 · prototype

```
uint32 FElectraProtronPlayer::FImpl::FDecoderThread::Run()
```

[Разбор связанной реализации](symbols-0449.md#sym-448456)

Комментарий исходника

```
Inherited from FRunnable
```

<a id="sym-448656"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 602 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StartThread(const FOpenParam & InParam,const TSharedPtr<FSharedPlayParams,ESPMode::ThreadSafe> & InSharedPlayParams)
```

[Разбор связанной реализации](symbols-0449.md#sym-448454)

<a id="sym-448657"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 603 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StopThread()
```

[Разбор связанной реализации](symbols-0449.md#sym-448455)

<a id="sym-448658"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 605 · function

```
FString FElectraProtronPlayer::FImpl::FDecoderThread::GetLastError()
```

AST · строки 605–606

```
606 Возвращает LastErrorMessage
```

<a id="sym-448659"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetRate

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 609 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetRate(float InNewRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448457)

Комментарий исходника

```
Sets playback rate.
```

<a id="sym-448660"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 611 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-0449.md#sym-448458)

Комментарий исходника

```
Whether or not to loop.
```

<a id="sym-448661"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 614 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetPlaybackRange(TRange<FTimespan> InRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448459)

Комментарий исходника

```
Sets the active playback range.
```

<a id="sym-448662"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HasReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 617 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::HasReachedEnd()
```

[Разбор связанной реализации](symbols-0449.md#sym-448460)

Комментарий исходника

```
Did decoding reach the last sample (or first sample when going in reverse)?
```

<a id="sym-448663"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Pause

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 620 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Pause()
```

[Разбор связанной реализации](symbols-0449.md#sym-448461)

Комментарий исходника

```
Pauses decoding. Used when switching buffers or setting a new position.
```

<a id="sym-448664"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Resume

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 622 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Resume()
```

[Разбор связанной реализации](symbols-0449.md#sym-448462)

Комментарий исходника

```
Resumes decoding. Decoder starts in paused state and needs to be resumed after setting buffer and time.
```

<a id="sym-448665"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetSampleBuffer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 624 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetSampleBuffer(const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,FGetSampleDlg InGetSampleDelegate)
```

Комментарий исходника

```
Set the buffer to get the samples to decode from.
```

<a id="sym-448666"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DisconnectSampleBuffer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 625 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DisconnectSampleBuffer()
```

[Разбор связанной реализации](symbols-0449.md#sym-448468)

<a id="sym-448667"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::IsPaused

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 627 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::IsPaused()
```

[Разбор связанной реализации](symbols-0449.md#sym-448463)

<a id="sym-448668"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::PauseForSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 628 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::PauseForSeek()
```

[Разбор связанной реализации](symbols-0449.md#sym-448464)

<a id="sym-448669"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::ResumeAfterSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 629 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::ResumeAfterSeek()
```

[Разбор связанной реализации](symbols-0449.md#sym-448465)

<a id="sym-448670"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::IsPausedForSeek

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 630 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::IsPausedForSeek()
```

[Разбор связанной реализации](symbols-0449.md#sym-448466)

<a id="sym-448671"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 631 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetTime(FTimespan InTime,int32 InSeqIdx,TOptional<int32> InLoopIdx)
```

[Разбор связанной реализации](symbols-0449.md#sym-448469)

<a id="sym-448672"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::SetEstimatedPlaybackTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 632 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::SetEstimatedPlaybackTime(FTimespan InTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448470)

<a id="sym-448673"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::GetEstimatedPlaybackTime

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 633 · prototype

```
FTimespan FElectraProtronPlayer::FImpl::FDecoderThread::GetEstimatedPlaybackTime()
```

[Разбор связанной реализации](symbols-0449.md#sym-448471)

<a id="sym-448674"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::Flush

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 635 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::Flush(const TSharedPtr<FMediaEvent,ESPMode::ThreadSafe> & InFlushedSignal)
```

[Разбор связанной реализации](symbols-0449.md#sym-448472)

<a id="sym-448675"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 638 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackSampleDurationMap()
```

[Разбор связанной реализации](symbols-0449.md#sym-448473)

<a id="sym-448676"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HandlePlaybackRangeChanges

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 639 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::HandlePlaybackRangeChanges()
```

[Разбор связанной реализации](symbols-0449.md#sym-448477)

<a id="sym-448677"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::ClampTimeIntoPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 640 · prototype

```
FTimespan FElectraProtronPlayer::FImpl::FDecoderThread::ClampTimeIntoPlaybackRange(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448476)

<a id="sym-448678"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 641 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::UpdateTrackIterator(const FTimespan & InForTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448475)

<a id="sym-448679"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::StepTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 642 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::StepTrackIterator()
```

[Разбор связанной реализации](symbols-0449.md#sym-448481)

<a id="sym-448680"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 643 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::CreateDecoder()
```

[Разбор связанной реализации](symbols-0449.md#sym-448485)

<a id="sym-448681"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DestroyDecoder

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 644 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DestroyDecoder()
```

[Разбор связанной реализации](symbols-0449.md#sym-448484)

<a id="sym-448682"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::DecodeOneFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 645 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::DecodeOneFrame()
```

[Разбор связанной реализации](symbols-0449.md#sym-448480)

<a id="sym-448683"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 646 · prototype

```
bool FElectraProtronPlayer::FImpl::FDecoderThread::HandleOutputFrame()
```

[Разбор связанной реализации](symbols-0449.md#sym-448482)

<a id="sym-448684"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::FlushForEndOrLooping

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 647 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::FlushForEndOrLooping()
```

[Разбор связанной реализации](symbols-0449.md#sym-448479)

<a id="sym-448685"></a>

## FElectraProtronPlayer::FImpl::FDecoderThread::PerformFlush

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerImpl.h, строка 648 · prototype

```
void FElectraProtronPlayer::FImpl::FDecoderThread::PerformFlush()
```

[Разбор связанной реализации](symbols-0449.md#sym-448478)

<a id="sym-448686"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 12 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::StartThread(const FString & InFilename,const TSharedPtr<FSharedPlayParams,ESPMode::ThreadSafe> & InSharedPlayParams)
```

Границы Ctags · строки 12–22

```
14 Если (!Thread)
16   Записывает в bTerminateThread значение false
17   Записывает в OpenRequest.Filename значение InFilename
18   Записывает в OpenRequest.SharedPlayParams значение InSharedPlayParams
19   Вызывает WorkSignal.Signal()
20   Записывает в Thread значение FRunnableThread::Create(this, TEXT("Electra Protron Loader"), 0, TPri_Normal)
```

<a id="sym-448687"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 24 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::StopThread()
```

Границы Ctags · строки 24–31

```
26 Если (Thread)
28   Записывает в bTerminateThread значение true
29   Вызывает Thread->WaitForCompletion()
```

<a id="sym-448688"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::Run

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 33 · function

```
uint32 FElectraProtronPlayer::FImpl::FLoaderThread::Run()
```

Границы Ctags · строки 33–97

```
36 Цикл с условием — while(!bTerminateThread)
38   Вызывает WorkSignal.WaitTimeoutAndReset(1000 * 20)
40   Объявляет — bool bNeedToLoad = false;
42   Объявляет — FScopeLock lock(&LoadRequestLock);
44   Если (!OpenRequest.Filename.IsEmpty())
46     Записывает в SharedPlayParams значение MoveTemp(OpenRequest.SharedPlayParams)
47     Вызывает check(SharedPlayParams.IsValid())
48     Записывает в Reader значение MP4Utilities::FMP4FileDataReader::Create()
49     Объявляет — FString Filename = MoveTemp(OpenRequest.Filename);
50     Если (!Reader->Open(Filename))
54       Вызывает check(!"how could this fail?")
55       Записывает в LastErrorMessage значение Reader->GetLastError()
56       Вызывает Reader.Reset()
60   Иначе
60     Если (PendingLoadRequest.StartAtIterator.IsValid())
63       Если (LastErrorMessage.IsEmpty())
65         Записывает в ActiveLoadRequest значение MoveTemp(PendingLoadRequest)
66         Записывает в bNeedToLoad значение true
70     Иначе
70       Если (ActiveLoadRequest.UpdateAtIterator.IsValid())
72         Вызывает check(!ActiveLoadRequest.StartAtIterator.IsValid())
73         Записывает в ActiveLoadRequest.StartAtIterator значение MoveTemp(ActiveLoadRequest.UpdateAtIterator)
74         Записывает в bNeedToLoad значение true
77   Если (bNeedToLoad)
79     Объявляет — FMP4TrackSampleBufferPtr TrackSampleBuffer = ActiveLoadRequest.TrackSampleBuffer;
80     Объявляет — FTrackIterator StartAtIterator = MoveTemp(ActiveLoadRequest.StartAtIterator);
81     Записывает в LoadRequestDirty значение -1
82     Вызывает check(StartAtIterator.IsValid())
83     Вызывает lock.Unlock()
84     Объявляет — ELoadResult Result = Load(TrackSampleBuffer, StartAtIterator);
85     Если (Result == ELoadResult::Error)
87       Если (LastErrorMessage.IsEmpty())
89         Записывает в LastErrorMessage значение FString::Printf(TEXT("Error loading media samples"))
94 Вызывает PendingLoadRequest.Empty()
95 Вызывает ActiveLoadRequest.Empty()
96 Возвращает 0
```

<a id="sym-448689"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::CalcRangeToLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 100 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::CalcRangeToLoad(FSampleRange & OutRange,const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FTrackIterator & InSampleIt)
```

Границы Ctags · строки 100–199

```
102 Записывает в OutRange.NumSamplesAfter значение 0
103 Записывает в OutRange.NumSamplesBefore значение 0
104 Записывает в OutRange.NumRemainingToLoadAfter значение 0
105 Записывает в OutRange.NumRemainingToLoadBefore значение 0
108 Вызывает check(InSampleIt->IsValid())
109 Вызывает check(InTrackSampleBuffer->FirstRangeSampleIt.IsValid() && InTrackSampleBuffer->LastRangeSampleIt.IsValid())
110 Если (!InSampleIt->IsValid() || !InTrackSampleBuffer->FirstRangeSampleIt.IsValid() || !InTrackSampleBuffer->LastRangeSampleIt.IsValid())
112   Завершает вызов без значения
115 Объявляет — const uint32 TrackTimescale = InSampleIt->GetTimescale();
116 Вызывает check(TrackTimescale)
118 Объявляет — int64 FwdDurNeeded = Electra::FTimeFraction(Config.DurationCacheAhead).GetAsTimebase(TrackTimescale);
119 Объявляет — int64 RevDurNeeded = Electra::FTimeFraction(Config.DurationCacheBehind).GetAsTimebase(TrackTimescale);
121 Если (FwdDurNeeded + RevDurNeeded >= InTrackSampleBuffer->LastRangeSampleIt->GetEffectiveDTS().GetNumerator() - InTrackSampleBuffer->FirstRangeSampleIt->GetEffectiveDTS().GetNumerator())
123   Объявляет — const uint32 NumTrackSamples = InTrackSampleBuffer->LastRangeSampleIt->GetSampleNumber() + 1 - InTrackSampleBuffer->FirstRangeSampleIt->GetSampleNumber();
124   Записывает в OutRange.NumSamplesAfter значение SharedPlayParams->PlaybackDirection >= 0.0f ? NumTrackSamples * 3 / 4 : NumTrackSamples / 4
125   Записывает в OutRange.NumSamplesBefore значение NumTrackSamples - OutRange.NumSamplesAfter
126   Вызывает OutRange.TimeRanges.Add(InTrackSampleBuffer->CurrentPlaybackRange)
127   Вызывает OutRange.SampleRanges.Add(TRange<uint32>(InTrackSampleBuffer->FirstRangeSampleIt->GetSampleNumber(), InTrackSampleBuffer->LastRangeSampleIt->GetSampleNumber() + 1))
128   Завершает вызов без значения
131 Если (SharedPlayParams->PlaybackDirection < 0.0f)
133   Вызывает Swap(FwdDurNeeded, RevDurNeeded)
136 Объявляет — uint32 StartSampleNum = InSampleIt->GetSampleNumber();
137 Объявляет — int64 DurHandled = 0;
138 Объявляет — FTrackIterator FwdTkIt(InSampleIt->Clone());
139 Объявляет — int64 StartDTS = FwdTkIt->GetEffectiveDTS().GetNumerator();
140 Цикл с условием — while(DurHandled < FwdDurNeeded)
142   Объявляет — const int64 dur = FwdTkIt->GetDuration().GetNumerator();
143   Обновляет DurHandled операцией += с dur
144   Операция — ++OutRange.NumSamplesAfter
145   Если (!FwdTkIt->NextEffective() || FwdTkIt->GetSampleNumber() >= InTrackSampleBuffer->LastRangeSampleIt->GetSampleNumber())
147     Вызывает OutRange.TimeRanges.Add(TRange<FTimespan>(Electra::FTimeFraction(StartDTS, TrackTimescale).GetAsTimespan(), Electra::FTimeFraction(FwdTkIt->GetEffectiveDTS().GetNumerator() + dur, TrackTimescale).GetAsTimespan()))
148     Вызывает OutRange.SampleRanges.Add(TRange<uint32>(StartSampleNum, FwdTkIt->GetSampleNumber()+1))
149     Записывает в FwdTkIt значение InTrackSampleBuffer->FirstRangeSampleIt->Clone()
150     Записывает в StartDTS значение FwdTkIt->GetEffectiveDTS().GetNumerator()
151     Записывает в StartSampleNum значение FwdTkIt->GetSampleNumber()
154 Вызывает OutRange.TimeRanges.Add(TRange<FTimespan>(Electra::FTimeFraction(StartDTS, TrackTimescale).GetAsTimespan(), Electra::FTimeFraction(FwdTkIt->GetEffectiveDTS().GetNumerator(), TrackTimescale).GetAsTimespan()))
155 Вызывает OutRange.SampleRanges.Add(TRange<uint32>(StartSampleNum, FwdTkIt->GetSampleNumber()))
158 Объявляет — const bool bNeedKeyframe = !InTrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat;
159 Записывает в DurHandled значение 0
160 Объявляет — FTrackIterator RevTkIt(InSampleIt->Clone());
161 Объявляет — int64 EndDTS = RevTkIt->GetEffectiveDTS().GetNumerator();
162 Объявляет — uint32 EndSampleNum = RevTkIt->GetSampleNumber();
163 Объявляет — bool bHaveEnough = DurHandled >= RevDurNeeded;
164 Цикл с условием — while(!bHaveEnough)
166   Если (RevTkIt->GetSampleNumber() <= InTrackSampleBuffer->FirstRangeSampleIt->GetSampleNumber() || !RevTkIt->PrevEffective())
168     Объявляет — TRange<uint32> SmpRng(RevTkIt->GetSampleNumber(), EndSampleNum);
169     Если (!SmpRng.IsEmpty())
171       Объявляет — int64 DTS = RevTkIt->GetEffectiveDTS().GetNumerator();
172       Объявляет — FTimespan ts = Electra::FTimeFraction(DTS, TrackTimescale).GetAsTimespan();
173       Объявляет — FTimespan te = Electra::FTimeFraction(EndDTS, TrackTimescale).GetAsTimespan();
174       Вызывает OutRange.TimeRanges.Add(TRange<FTimespan>(ts, te))
175       Вызывает OutRange.SampleRanges.Add(SmpRng)
177     Записывает в RevTkIt значение InTrackSampleBuffer->LastRangeSampleIt->Clone()
178     Записывает в EndDTS значение RevTkIt->GetEffectiveDTS().GetNumerator() + RevTkIt->GetDuration().GetNumerator()
179     Записывает в EndSampleNum значение RevTkIt->GetSampleNumber() + 1
181   Объявляет — const int64 dur = RevTkIt->GetDuration().GetNumerator();
182   Обновляет DurHandled операцией += с dur
183   Операция — ++OutRange.NumSamplesBefore
184   Записывает в bHaveEnough значение DurHandled >= RevDurNeeded
185   Если (bHaveEnough && bNeedKeyframe)
187     Записывает в bHaveEnough значение RevTkIt->IsSyncOrRAPSample()
190 Объявляет — TRange<uint32> SmpRng(RevTkIt->GetSampleNumber(), EndSampleNum);
191 Если (!SmpRng.IsEmpty())
193   Объявляет — int64 DTS = RevTkIt->GetEffectiveDTS().GetNumerator();
194   Объявляет — FTimespan ts = Electra::FTimeFraction(DTS, TrackTimescale).GetAsTimespan();
195   Объявляет — FTimespan te = Electra::FTimeFraction(EndDTS, TrackTimescale).GetAsTimespan();
196   Вызывает OutRange.TimeRanges.Add(TRange<FTimespan>(ts, te))
197   Вызывает OutRange.SampleRanges.Add(TRange<uint32>(RevTkIt->GetSampleNumber(), EndSampleNum))
```

<a id="sym-448690"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetUnreferencedFrames

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 202 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::GetUnreferencedFrames(TArray<uint32> & OutFramesToRemove,const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FSampleRange & InActiveSampleRange)
```

Границы Ctags · строки 202–216

```
204 Объявляет — TArray<uint32> FramesInMap;
205 Вызывает InTrackSampleBuffer->Lock.Lock()
206 Вызывает FramesInMap.Reserve(InTrackSampleBuffer->SampleMap.Num())
207 Вызывает InTrackSampleBuffer->SampleMap.GenerateKeyArray(FramesInMap)
208 Вызывает InTrackSampleBuffer->Lock.Unlock()
209 Цикл — for(int32 i=0, iMax=FramesInMap.Num(); i<iMax; ++i)
211   Если (!InActiveSampleRange.SampleRanges.Contains(FramesInMap[i]))
213     Вызывает OutFramesToRemove.Add(FramesInMap[i])
```

<a id="sym-448691"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 219 · function

```
FElectraProtronPlayer::FImpl::FMP4SamplePtr FElectraProtronPlayer::FImpl::FLoaderThread::GetSample(FMP4TrackSampleBufferPtr InFromBuffer,const FTrackIterator & InAtIterator,int32 InWaitMicroseconds)
```

Границы Ctags · строки 219–239

```
221 Вызывает InFromBuffer->Lock.Lock()
222 Объявляет — uint32 SampleNum = InAtIterator->GetSampleNumber();
223 Объявляет — FMP4SamplePtr Sample = InFromBuffer->SampleMap.FindRef(SampleNum);
224 Вызывает InFromBuffer->Lock.Unlock()
229 Вызывает LoadRequestLock.Lock()
230 Если (ActiveLoadRequest.TrackSampleBuffer == InFromBuffer)
232   Записывает в ActiveLoadRequest.UpdateAtIterator значение InAtIterator->Clone()
233   Записывает в LoadRequestDirty значение (int32) SampleNum
234   Вызывает WorkSignal.Signal()
236 Вызывает LoadRequestLock.Unlock()
238 Возвращает Sample
```

<a id="sym-448692"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::GetTimeRangesToLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 241 · function

```
TRangeSet<FTimespan> FElectraProtronPlayer::FImpl::FLoaderThread::GetTimeRangesToLoad()
```

Границы Ctags · строки 241–245

```
243 Объявляет — FScopeLock lock(&TimeRangeLock);
244 Возвращает TimeRangesToLoad
```

<a id="sym-448693"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 247 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::SetPlaybackRange(TRange<FTimespan> InRange)
```

Границы Ctags · строки 247–252

```
249 Вызывает TimeRangeLock.Lock()
250 Записывает в PlaybackRange значение MoveTemp(InRange)
251 Вызывает TimeRangeLock.Unlock()
```

<a id="sym-448694"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::RequestLoad

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 254 · function

```
void FElectraProtronPlayer::FImpl::FLoaderThread::RequestLoad(FMP4TrackSampleBufferPtr InTrackSampleBuffer,FTimespan InTime)
```

Границы Ctags · строки 254–309

```
256 Если (!Reader.IsValid() || !InTrackSampleBuffer.IsValid())
258   Завершает вызов без значения
262 Вызывает TimeRangeLock.Lock()
263 Объявляет — TRange<FTimespan> RangeNow(PlaybackRange);
264 Вызывает TimeRangeLock.Unlock()
265 Если (RangeNow != InTrackSampleBuffer->CurrentPlaybackRange)
267   Записывает в InTrackSampleBuffer->CurrentPlaybackRange значение RangeNow
269   Объявляет — FTrackIterator RangeIt = InTrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIteratorAtKeyframe(RangeNow.GetLowerBoundValue(), FTimespan(0));
270   Если (!RangeIt.IsValid())
272     Записывает в LastErrorMessage значение InTrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetLastError()
273     Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
274     Завершает вызов без значения
276   Записывает в InTrackSampleBuffer->FirstRangeSampleIt значение RangeIt->Clone()
280   Цикл с условием — while(!RangeIt->IsLastEffective())
282     Если (RangeIt->GetEffectiveDTS().GetAsTimespan() >= RangeNow.GetUpperBoundValue() && RangeIt->GetEffectivePTS().GetAsTimespan() >= RangeNow.GetUpperBoundValue())
286       Вызывает RangeIt->PrevEffective()
287       Выходит из ближайшего цикла или switch — break;
289     Вызывает RangeIt->NextEffective()
291   Записывает в InTrackSampleBuffer->LastRangeSampleIt значение MoveTemp(RangeIt)
294 Объявляет — FTrackIterator TkIt = InTrackSampleBuffer->TrackAndCodecInfo->MP4Track->CreateIteratorAtKeyframe(InTime, FTimespan::FromMilliseconds(InTrackSampleBuffer->TrackAndCodecInfo->bIsKeyframeOnlyFormat ? 0 : Config.NextKeyframeThresholdMillis));
295 Если (!TkIt.IsValid())
297   Записывает в LastErrorMessage значение InTrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetLastError()
298   Вызывает UE_LOGF(LogElectraProtron, Error, "%ls", *LastErrorMessage)
299   Завершает вызов без значения
302 Вызывает LoadRequestLock.Lock()
303 Вызывает PendingLoadRequest.Empty()
304 Записывает в PendingLoadRequest.TrackSampleBuffer значение MoveTemp(InTrackSampleBuffer)
305 Записывает в PendingLoadRequest.StartAtIterator значение MoveTemp(TkIt)
306 Записывает в LoadRequestDirty значение -2
307 Вызывает WorkSignal.Signal()
308 Вызывает LoadRequestLock.Unlock()
```

<a id="sym-448695"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::Load

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 311 · function

```
FElectraProtronPlayer::FImpl::FLoaderThread::ELoadResult FElectraProtronPlayer::FImpl::FLoaderThread::Load(FMP4TrackSampleBufferPtr InTrackSampleBuffer,FTrackIterator InAtIterator)
```

Границы Ctags · строки 311–453

```
314 Вызывает check(InAtIterator.IsValid())
315 Вызывает check(InTrackSampleBuffer.IsValid())
316 Объявляет — FSampleRange RangeToLoad;
317 Вызывает CalcRangeToLoad(RangeToLoad, InTrackSampleBuffer, InAtIterator)
319 Вызывает check(RangeToLoad.NumSamplesAfter || RangeToLoad.NumSamplesBefore)
320 Если (!(RangeToLoad.NumSamplesAfter || RangeToLoad.NumSamplesBefore))
322   Возвращает ELoadResult::Ok
325 Вызывает TimeRangeLock.Lock()
326 Записывает в TimeRangesToLoad значение RangeToLoad.TimeRanges
327 Вызывает TimeRangeLock.Unlock()
330 Объявляет — TArray<uint32> FramesToRemove;
331 Вызывает GetUnreferencedFrames(FramesToRemove, InTrackSampleBuffer, RangeToLoad)
334 Объявляет — FTrackIterator FwdTkItTC, RevTkItTC;
335 Объявляет — Electra::FCodecTypeFormat::FTMCDTimecode TimecodeInfo;
336 Если (Config.bReadSampleTimecode && LoaderTypeIndex == CodecTypeIndex(Electra::FCodecTypeFormat::EType::Video))
338   Если (auto TimecodeTrack = InTrackSampleBuffer->TrackAndCodecInfo->ReferencedTimecodeTrack.Pin())
342     Если (TimecodeTrack->MP4Track->GetNumberOfSamples() == InTrackSampleBuffer->TrackAndCodecInfo->MP4Track->GetNumberOfSamples())
345       Записывает в TimecodeInfo значение TimecodeTrack->CodecInfo.Properties.Get<Electra::FCodecTypeFormat::FTMCDTimecode>()
346       Записывает в FwdTkItTC значение TimecodeTrack->MP4Track->CreateIterator(InAtIterator->GetSampleNumber())
347       Если (FwdTkItTC.IsValid())
349         Записывает в RevTkItTC значение FwdTkItTC->Clone()
362 Объявляет — double fwd = RangeToLoad.NumSamplesAfter;
363 Объявляет — double rev = RangeToLoad.NumSamplesBefore;
364 Объявляет — int32 RatioF = (fwd > rev && rev > 0.0) ? FMath::CeilToInt(fwd / rev) : 1;
365 Объявляет — int32 RatioR = (rev > fwd && fwd > 0.0) ? FMath::CeilToInt(rev / fwd) : 1;
367 Объявляет — FTrackIterator FwdTkIt(InAtIterator->Clone());
368 Объявляет — FTrackIterator RevTkIt(InAtIterator->Clone());
370 Записывает в RangeToLoad.NumRemainingToLoadAfter значение RangeToLoad.NumSamplesAfter
371 Записывает в RangeToLoad.NumRemainingToLoadBefore значение RangeToLoad.NumSamplesBefore
372 Объявляет — const int32 kMinFramesToLoad = 2;
373 Цикл с условием — while(RangeToLoad.NumRemainingToLoadAfter || RangeToLoad.NumRemainingToLoadBefore)
376   Если (FramesToRemove.Num())
378     Вызывает InTrackSampleBuffer->Lock.Lock()
379     Вызывает InTrackSampleBuffer->SampleMap.Remove(FramesToRemove.Last())
380     Вызывает InTrackSampleBuffer->Lock.Unlock()
381     Вызывает FramesToRemove.Pop(EAllowShrinking::No)
384   Цикл — for(int32 i=RatioF; i>0 && RangeToLoad.NumRemainingToLoadAfter; --i)
386     Объявляет — FMP4SamplePtr Sample = RetrieveSample(InTrackSampleBuffer, FwdTkIt, FwdTkItTC, TimecodeInfo);
388     Если (LoadRequestDirty < -1 || (LoadRequestDirty >= 0 && (-RangeToLoad.NumRemainingToLoadAfter + RangeToLoad.NumSamplesAfter > kMinFramesToLoad)))
391       Возвращает ELoadResult::Canceled
393     Если (!Sample.IsValid())
395       Возвращает ELoadResult::Error
398     Если (FwdTkItTC.IsValid())
400       Вызывает FwdTkItTC->Next()
402     Если (FwdTkIt->GetSampleNumber() >= InTrackSampleBuffer->LastRangeSampleIt->GetSampleNumber() || !FwdTkIt->NextEffective())
404       Записывает в FwdTkIt значение InTrackSampleBuffer->FirstRangeSampleIt->Clone()
405       Вызывает FwdTkItTC.Reset()
406       Если (auto TimecodeTrack = InTrackSampleBuffer->TrackAndCodecInfo->ReferencedTimecodeTrack.Pin())
408         Записывает в FwdTkItTC значение TimecodeTrack->MP4Track->CreateIterator(FwdTkIt->GetSampleNumber())
411     Операция — --RangeToLoad.NumRemainingToLoadAfter
414   Цикл — for(int32 i=RatioR; i>0 && RangeToLoad.NumRemainingToLoadBefore; --i)
416     Если (RevTkItTC.IsValid())
418       Вызывает RevTkItTC->Prev()
420     Если (RevTkIt->GetSampleNumber() <= InTrackSampleBuffer->FirstRangeSampleIt->GetSampleNumber() || !RevTkIt->PrevEffective())
422       Записывает в RevTkIt значение InTrackSampleBuffer->LastRangeSampleIt->Clone()
423       Вызывает RevTkItTC.Reset()
424       Если (auto TimecodeTrack = InTrackSampleBuffer->TrackAndCodecInfo->ReferencedTimecodeTrack.Pin())
426         Записывает в RevTkItTC значение TimecodeTrack->MP4Track->CreateIterator(RevTkIt->GetSampleNumber())
430     Объявляет — FMP4SamplePtr Sample = RetrieveSample(InTrackSampleBuffer, RevTkIt, RevTkItTC, TimecodeInfo);
432     Если (LoadRequestDirty < -1 || (LoadRequestDirty >= 0 && (-RangeToLoad.NumRemainingToLoadBefore + RangeToLoad.NumSamplesBefore > kMinFramesToLoad)))
435       Возвращает ELoadResult::Canceled
437     Если (!Sample.IsValid())
439       Возвращает ELoadResult::Error
441     Операция — --RangeToLoad.NumRemainingToLoadBefore
445 Вызывает InTrackSampleBuffer->Lock.Lock()
446 Цикл — for(int32 i=0,iMax=FramesToRemove.Num(); i<iMax; ++i)
448   Вызывает InTrackSampleBuffer->SampleMap.Remove(FramesToRemove[i])
450 Вызывает InTrackSampleBuffer->Lock.Unlock()
452 Возвращает ELoadResult::Ok
```

<a id="sym-448696"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 455 · function

```
TSharedPtr<FElectraProtronPlayer::FImpl::FMP4Sample,ESPMode::ThreadSafe> FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample(const FMP4TrackSampleBufferPtr & InTrackSampleBuffer,const FTrackIterator & InSampleIt,const FTrackIterator & InOptionalTimecodeIt,const Electra::FCodecTypeFormat::FTMCDTimecode & InTimecodeInfo)
```

Границы Ctags · строки 455–521

```
457 Вызывает InTrackSampleBuffer->Lock.Lock()
458 Объявляет — FMP4SamplePtr* CurrentSample = InTrackSampleBuffer->SampleMap.Find(InSampleIt->GetSampleNumber());
459 Вызывает InTrackSampleBuffer->Lock.Unlock()
460 Если (CurrentSample)
462   Вызывает check((*CurrentSample)->DTS == InSampleIt->GetDTS().GetAsTimespan())
463   Вызывает check((*CurrentSample)->PTS == InSampleIt->GetPTS().GetAsTimespan())
464   Вызывает check((*CurrentSample)->EffectiveDTS == InSampleIt->GetEffectiveDTS().GetAsTimespan())
465   Вызывает check((*CurrentSample)->EffectivePTS == InSampleIt->GetEffectivePTS().GetAsTimespan())
466   Вызывает check((*CurrentSample)->Duration == InSampleIt->GetDurationAsTimespan())
467   Вызывает check((*CurrentSample)->SizeInBytes == InSampleIt->GetSampleSize())
468   Вызывает check((*CurrentSample)->OffsetInFile == InSampleIt->GetSampleFileOffset())
469   Вызывает check((*CurrentSample)->TrackID == InSampleIt->GetTrackID())
470   Вызывает check((*CurrentSample)->SampleNumber == InSampleIt->GetSampleNumber())
471   Вызывает check((*CurrentSample)->bIsSyncOrRap == InSampleIt->IsSyncOrRAPSample())
472   Возвращает *CurrentSample
475 Объявляет — auto CheckAbort = MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate::CreateLambda([&]() { // We do NOT abort loading of a frame! return false; });
481 Объявляет — FMP4SamplePtr Sample = MakeShared<FMP4Sample, ESPMode::ThreadSafe>();
482 Записывает в Sample->DTS значение InSampleIt->GetDTS().GetAsTimespan()
483 Записывает в Sample->PTS значение InSampleIt->GetPTS().GetAsTimespan()
484 Записывает в Sample->EffectiveDTS значение InSampleIt->GetEffectiveDTS().GetAsTimespan()
485 Записывает в Sample->EffectivePTS значение InSampleIt->GetEffectivePTS().GetAsTimespan()
486 Записывает в Sample->Duration значение InSampleIt->GetDurationAsTimespan()
487 Записывает в Sample->SizeInBytes значение InSampleIt->GetSampleSize()
488 Записывает в Sample->OffsetInFile значение InSampleIt->GetSampleFileOffset()
489 Записывает в Sample->TrackID значение InSampleIt->GetTrackID()
490 Записывает в Sample->SampleNumber значение InSampleIt->GetSampleNumber()
491 Записывает в Sample->bIsSyncOrRap значение InSampleIt->IsSyncOrRAPSample()
492 Вызывает Sample->Data.SetNumUninitialized(Sample->SizeInBytes)
493 Объявляет — int64 NumRead = Reader->ReadData(Sample->Data.GetData(), Sample->SizeInBytes, Sample->OffsetInFile, CheckAbort);
494 Если (NumRead != Sample->SizeInBytes)
496   Возвращает nullptr
500 Если (InOptionalTimecodeIt.IsValid())
502   Объявляет — int64 tcSampleSize = InOptionalTimecodeIt->GetSampleSize();
503   Если (tcSampleSize == 4)
505     Объявляет — TArray<uint32> TimecodeBuffer;
506     Вызывает TimecodeBuffer.SetNumUninitialized(Align(tcSampleSize, 4))
507     Записывает в NumRead значение Reader->ReadData(TimecodeBuffer.GetData(), tcSampleSize, InOptionalTimecodeIt->GetSampleFileOffset(), CheckAbort)
508     Если (NumRead == tcSampleSize)
510       Записывает в Sample->AssociatedTimecode значение InTimecodeInfo.ConvertToTimecode(MP4Utilities::GetFromBigEndian(TimecodeBuffer[0]))
511       Записывает в Sample->AssociatedTimecodeFramerate значение InTimecodeInfo.GetFrameRate()
516 Объявляет — uint32 SampleNumber = Sample->SampleNumber;
517 Объявляет — FScopeLock lock(&InTrackSampleBuffer->Lock);
518 Вызывает InTrackSampleBuffer->SampleRanges.Add(TRange<uint32>(SampleNumber, SampleNumber+1))
519 Вызывает InTrackSampleBuffer->SampleMap.Emplace(SampleNumber, Sample)
520 Возвращает Sample
```

<a id="sym-448697"></a>

## FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample::__anon2d6063f30102

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Private/Player/ElectraProtronPlayerLoader.cpp, строка 476 · function

```
FElectraProtronPlayer::FImpl::FLoaderThread::RetrieveSample::__anon2d6063f30102()
```

Лямбда AST · строки 476–479

```
475 Захват лямбды — [&]
478 Возвращает false
```

<a id="sym-448698"></a>

## IElectraProtronModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Public/IElectraProtronModule.h, строка 25 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IElectraProtronModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448699"></a>

## IElectraProtronModule::~IElectraProtronModule

Plugins/Media/ElectraPlayer/Source/ElectraProtron/Public/IElectraProtronModule.h, строка 30 · prototype

```
IElectraProtronModule::~IElectraProtronModule()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448700"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraProtronFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-448701"></a>

## ElectraProtronFactoryModule::ElectraProtronFactoryModule

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 35 · function

```
ElectraProtronFactoryModule::ElectraProtronFactoryModule()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-448702"></a>

## ElectraProtronFactoryModule::CanPlayUrl

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 40 · function

```
bool ElectraProtronFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 40–43

```
42 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-448703"></a>

## ElectraProtronFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 45 · function

```
int32 ElectraProtronFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 45–97

```
48 Объявляет — Electra::FURL_RFC3986 UrlParser;
49 Если (!UrlParser.Parse(Url))
51   Если (OutErrors != nullptr)
53     Вызывает OutErrors->Add(FText::Format(LOCTEXT("MalformedURI", "The URI '{0}' could not be parsed"), FText::FromString(Url)))
57 Объявляет — FString Scheme = UrlParser.GetScheme();
58 Если (Scheme.IsEmpty())
60   Если (OutErrors != nullptr)
62     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
64   Возвращает 0
66 Если (!SupportedUriSchemes.Contains(Scheme))
68   Если (OutErrors != nullptr)
70     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
72   Возвращает 0
76 Объявляет — TArray<FString> PathComponents;
77 Вызывает UrlParser.GetPathComponents(PathComponents)
78 Объявляет — FString LowerCaseExtension = PathComponents.Num() ? FPaths::GetExtension(PathComponents.Last().ToLower()) : FString();
82 Если (SupportedFileExtensions.Contains(LowerCaseExtension))
85   Объявляет — const UElectraProtronFactorySettings* Settings = GetDefault<UElectraProtronFactorySettings>();
86   Объявляет — const bool bIsInGame = !GIsEditor || IsRunningGame();
87   Если (Settings && ((bIsInGame && Settings->bPreferProtronInGame) || (!bIsInGame && Settings->bPreferProtronInEditor)))
90     Возвращает 101
94   Возвращает 1
96 Возвращает 0
```

<a id="sym-448704"></a>

## ElectraProtronFactoryModule::CreatePlayer

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 99 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> ElectraProtronFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 99–103

```
101 Объявляет — auto PlayerModule = FModuleManager::LoadModulePtr<IElectraProtronModule>("ElectraProtron");
102 Возвращает (PlayerModule != nullptr) ? PlayerModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-448705"></a>

## ElectraProtronFactoryModule::GetDisplayName

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 105 · function

```
FText ElectraProtronFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Electra Protron mp4 playback". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает LOCTEXT("MediaPlayerDisplayName", "Electra Protron mp4 playback")
```

<a id="sym-448706"></a>

## ElectraProtronFactoryModule::GetPlayerName

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 110 · function

```
FName ElectraProtronFactoryModule::GetPlayerName() const
```

AST · строки 110–114

```
112 Объявляет — static FName PlayerName(TEXT("ElectraProtron"));
113 Возвращает PlayerName
```

<a id="sym-448707"></a>

## ElectraProtronFactoryModule::GetPlayerPluginGUID

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 116 · function

```
FGuid ElectraProtronFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 116–120

```
118 Объявляет — static FGuid PlayerPluginGUID(0x2899727b, 0xfc934ccb, 0x94119db7, 0x185741d8);
119 Возвращает PlayerPluginGUID
```

<a id="sym-448708"></a>

## ElectraProtronFactoryModule::GetSupportedPlatforms

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 122 · function

```
const TArray<FString> & ElectraProtronFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 122–125

```
124 Возвращает SupportedPlatforms
```

<a id="sym-448709"></a>

## ElectraProtronFactoryModule::SupportsFeature

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 127 · function

```
bool ElectraProtronFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 127–133

```
129 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::AudioTracks) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-448710"></a>

## ElectraProtronFactoryModule::StartupModule

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 139 · function

```
void ElectraProtronFactoryModule::StartupModule()
```

AST · строки 139–173

```
142 Записывает в MediaModule значение FModuleManager::GetModulePtr<IMediaModule>("Media")
143 Вызывает check(MediaModule)
145 Вызывает AddSupportedPlatform(FGuid(0xd1d5f296, 0xff834a87, 0xb20faaa9, 0xd6b8e9a6))
146 Вызывает AddSupportedPlatform(FGuid(0x003be296, 0x17004f0c, 0x8e1f7860, 0x81efbb1f))
149 Вызывает SupportedUriSchemes.Add(TEXT("file"))
152 Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
153 Вызывает SupportedFileExtensions.Add(TEXT("m4v"))
154 Вызывает SupportedFileExtensions.Add(TEXT("m4a"))
155 Вызывает SupportedFileExtensions.Add(TEXT("mov"))
158 Вызывает MediaModule->RegisterPlayerFactory(*this)
160 Ветка препроцессора — #if WITH_EDITOR
162   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
164   Если (SettingsModule != nullptr)
166     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "ElectraProtronFactory", LOCTEXT("ElectraProtronFactorySettingsName", "Electra Protron Factory"), LOCTEXT("ElectraProtronFactorySettingsDescription", "Configure the Electra Protron Factory."), GetMutableDefault<UElectraProtronFactorySettings>() );
```

<a id="sym-448711"></a>

## ElectraProtronFactoryModule::ShutdownModule

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 175 · function

```
void ElectraProtronFactoryModule::ShutdownModule()
```

AST · строки 175–195

```
177 Ветка препроцессора — #if WITH_EDITOR
179   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
181   Если (SettingsModule != nullptr)
183     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "ElectraProtronFactory")
188 Записывает в MediaModule значение FModuleManager::GetModulePtr<IMediaModule>("Media")
191 Если (MediaModule != nullptr)
193   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-448712"></a>

## ElectraProtronFactoryModule::AddSupportedPlatform

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 198 · function

```
void ElectraProtronFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 198–205

```
200 Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
201 Если (!PlatformName.IsNone())
203   Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-448713"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryModule.cpp, строка 223 · prototype

```
IMPLEMENT_MODULE(ElectraProtronFactoryModule,ElectraProtronFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-448714"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraProtronFactory/Private/ElectraProtronFactoryPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraProtronFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category
```

<a id="sym-448715"></a>

## IElectraSubtitleDecoderFactory::~IElectraSubtitleDecoderFactory

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleDecoderFactory.h, строка 12 · prototype

```
IElectraSubtitleDecoderFactory::~IElectraSubtitleDecoderFactory()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448716"></a>

## IElectraSubtitleDecoderFactory::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleDecoderFactory.h, строка 13 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> IElectraSubtitleDecoderFactory::CreateDecoder(const FString & SubtitleCodecName)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448717"></a>

## IElectraSubtitleDecoderFactoryRegistry::~IElectraSubtitleDecoderFactoryRegistry

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleDecoderFactory.h, строка 20 · prototype

```
IElectraSubtitleDecoderFactoryRegistry::~IElectraSubtitleDecoderFactoryRegistry()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448718"></a>

## IElectraSubtitleDecoderFactoryRegistry::AddDecoderFactory

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleDecoderFactory.h, строка 28 · prototype

```
void IElectraSubtitleDecoderFactoryRegistry::AddDecoderFactory(const TArray<FCodecInfo> & InCodecInformation,IElectraSubtitleDecoderFactory * InDecoderFactory)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448719"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraSubtitles)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-448720"></a>

## FElectraSubtitleModularFeature::~FElectraSubtitleModularFeature

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 24 · prototype

```
FElectraSubtitleModularFeature::~FElectraSubtitleModularFeature()
```

[Разбор связанной реализации](symbols-0449.md#sym-448731)

<a id="sym-448721"></a>

## FElectraSubtitleModularFeature::SupportsFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 29 · prototype

```
bool FElectraSubtitleModularFeature::SupportsFormat(const FString & SubtitleCodecName) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448732)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IElectraSubtitleModularFeature
```

<a id="sym-448722"></a>

## FElectraSubtitleModularFeature::GetSupportedFormats

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 31 · prototype

```
void FElectraSubtitleModularFeature::GetSupportedFormats(TArray<FString> & OutSupportedCodecNames) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448733)

<a id="sym-448723"></a>

## FElectraSubtitleModularFeature::GetPriorityForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 33 · prototype

```
int32 FElectraSubtitleModularFeature::GetPriorityForFormat(const FString & SubtitleCodecName) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448734)

<a id="sym-448724"></a>

## FElectraSubtitleModularFeature::CreateDecoderForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 35 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleModularFeature::CreateDecoderForFormat(const FString & SubtitleCodecName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448735)

<a id="sym-448725"></a>

## FElectraSubtitleModularFeature::AddDecoderFactory

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 40 · prototype

```
void FElectraSubtitleModularFeature::AddDecoderFactory(const TArray<FCodecInfo> & InCodecInformation,IElectraSubtitleDecoderFactory * InDecoderFactory)
```

[Разбор связанной реализации](symbols-0449.md#sym-448730)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IElectraSubtitleDecoderFactoryRegistry
```

<a id="sym-448726"></a>

## FElectraSubtitlesModule::StartupModule

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 58 · function

```
void FElectraSubtitlesModule::StartupModule()
```

AST · строки 58–66

```
61 Вызывает FElectraSubtitleDecoderTX3G::RegisterCodecs(ModularFeature)
62 Вызывает FElectraSubtitleDecoderWVTT::RegisterCodecs(ModularFeature)
63 Вызывает FElectraSubtitleDecoderTTML::RegisterCodecs(ModularFeature)
65 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), &ModularFeature)
```

<a id="sym-448727"></a>

## FElectraSubtitlesModule::ShutdownModule

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 68 · function

```
void FElectraSubtitlesModule::ShutdownModule()
```

AST · строки 68–71

```
70 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), &ModularFeature)
```

<a id="sym-448728"></a>

## FElectraSubtitlesModule::SupportsDynamicReloading

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 73 · function

```
bool FElectraSubtitlesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-448729"></a>

## IMPLEMENT_MODULE

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 82 · prototype

```
IMPLEMENT_MODULE(FElectraSubtitlesModule,ElectraSubtitles)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-448730"></a>

## FElectraSubtitleModularFeature::AddDecoderFactory

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 86 · function

```
void FElectraSubtitleModularFeature::AddDecoderFactory(const TArray<FCodecInfo> & InCodecInformation,IElectraSubtitleDecoderFactory * InDecoderFactory)
```

AST · строки 86–108

```
88 Объявляет — FScopeLock lock(&Lock);
92 Перебор — for(auto &ci : InCodecInformation)
94   Объявляет — bool bAdd = true;
95   Перебор — for(auto &Codec : SupportedCodecs)
97     Если (Codec.Key.Equals(ci.CodecName) && Codec.Value.Priority > ci.Priority)
99       Записывает в bAdd значение false
100       Выходит из ближайшего цикла или switch — break;
103   Если (bAdd)
105     Вызывает SupportedCodecs.Emplace(ci.CodecName, FSupportedCodec( {ci.Priority, InDecoderFactory} ))
```

<a id="sym-448731"></a>

## FElectraSubtitleModularFeature::~FElectraSubtitleModularFeature

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 111 · function

```
FElectraSubtitleModularFeature::~FElectraSubtitleModularFeature()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-448732"></a>

## FElectraSubtitleModularFeature::SupportsFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 115 · function

```
bool FElectraSubtitleModularFeature::SupportsFormat(const FString & SubtitleCodecName) const
```

AST · строки 115–119

```
117 Объявляет — FScopeLock lock(&Lock);
118 Возвращает SupportedCodecs.Contains(SubtitleCodecName)
```

<a id="sym-448733"></a>

## FElectraSubtitleModularFeature::GetSupportedFormats

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 121 · function

```
void FElectraSubtitleModularFeature::GetSupportedFormats(TArray<FString> & OutSupportedCodecNames) const
```

AST · строки 121–125

```
123 Объявляет — FScopeLock lock(&Lock);
124 Вызывает SupportedCodecs.GenerateKeyArray(OutSupportedCodecNames)
```

<a id="sym-448734"></a>

## FElectraSubtitleModularFeature::GetPriorityForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 127 · function

```
int32 FElectraSubtitleModularFeature::GetPriorityForFormat(const FString & SubtitleCodecName) const
```

AST · строки 127–132

```
129 Объявляет — FScopeLock lock(&Lock);
130 Объявляет — const FSupportedCodec* Codec = SupportedCodecs.Find(SubtitleCodecName);
131 Возвращает Codec ? Codec->Priority : -1
```

<a id="sym-448735"></a>

## FElectraSubtitleModularFeature::CreateDecoderForFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.cpp, строка 134 · function

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleModularFeature::CreateDecoderForFormat(const FString & SubtitleCodecName)
```

AST · строки 134–139

```
136 Объявляет — FScopeLock lock(&Lock);
137 Объявляет — const FSupportedCodec* Codec = SupportedCodecs.Find(SubtitleCodecName);
138 Возвращает Codec ? Codec->Factory->CreateDecoder(SubtitleCodecName) : nullptr
```

<a id="sym-448736"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraSubtitles,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-448737"></a>

## ElectraSubtitleUtils::StringEquals

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 10 · function

```
bool ElectraSubtitleUtils::StringEquals(const TCHAR * const s1,const TCHAR * const s2)
```

AST · строки 10–13

```
12 Возвращает FPlatformString::Strcmp(s1, s2) == 0
```

<a id="sym-448738"></a>

## ElectraSubtitleUtils::StringStartsWith

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 15 · function

```
bool ElectraSubtitleUtils::StringStartsWith(const TCHAR * const s1,const TCHAR * const s2,SIZE_T n)
```

AST · строки 15–18

```
17 Возвращает FPlatformString::Strncmp(s1, s2, n) == 0
```

<a id="sym-448739"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 23 · function

```
uint8 ElectraSubtitleUtils::GetFromBigEndian(uint8 value)
```

AST · строки 23–23

```
23 Возвращает value
```

<a id="sym-448740"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 24 · function

```
int8 ElectraSubtitleUtils::GetFromBigEndian(int8 value)
```

AST · строки 24–24

```
24 Возвращает value
```

<a id="sym-448741"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 25 · function

```
uint16 ElectraSubtitleUtils::GetFromBigEndian(uint16 value)
```

AST · строки 25–25

```
25 Возвращает value
```

<a id="sym-448742"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 26 · function

```
int16 ElectraSubtitleUtils::GetFromBigEndian(int16 value)
```

AST · строки 26–26

```
26 Возвращает value
```

<a id="sym-448743"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 27 · function

```
int32 ElectraSubtitleUtils::GetFromBigEndian(int32 value)
```

AST · строки 27–27

```
27 Возвращает value
```

<a id="sym-448744"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 28 · function

```
uint32 ElectraSubtitleUtils::GetFromBigEndian(uint32 value)
```

AST · строки 28–28

```
28 Возвращает value
```

<a id="sym-448745"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 29 · function

```
int64 ElectraSubtitleUtils::GetFromBigEndian(int64 value)
```

AST · строки 29–29

```
29 Возвращает value
```

<a id="sym-448746"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 30 · function

```
uint64 ElectraSubtitleUtils::GetFromBigEndian(uint64 value)
```

AST · строки 30–30

```
30 Возвращает value
```

<a id="sym-448747"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 32 · function

```
uint16 ElectraSubtitleUtils::EndianSwap(uint16 value)
```

AST · строки 32–32

```
32 Возвращает (value >> 8) | (value << 8)
```

<a id="sym-448748"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 33 · function

```
int16 ElectraSubtitleUtils::EndianSwap(int16 value)
```

AST · строки 33–33

```
33 Возвращает int16(EndianSwap(uint16(value)))
```

<a id="sym-448749"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 34 · function

```
uint32 ElectraSubtitleUtils::EndianSwap(uint32 value)
```

AST · строки 34–34

```
34 Возвращает (value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24)
```

<a id="sym-448750"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 35 · function

```
int32 ElectraSubtitleUtils::EndianSwap(int32 value)
```

AST · строки 35–35

```
35 Возвращает int32(EndianSwap(uint32(value)))
```

<a id="sym-448751"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 36 · function

```
uint64 ElectraSubtitleUtils::EndianSwap(uint64 value)
```

AST · строки 36–36

```
36 Возвращает (uint64(EndianSwap(uint32(value & 0xffffffffU))) << 32) | uint64(EndianSwap(uint32(value >> 32)))
```

<a id="sym-448752"></a>

## ElectraSubtitleUtils::EndianSwap

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 37 · function

```
int64 ElectraSubtitleUtils::EndianSwap(int64 value)
```

AST · строки 37–37

```
37 Возвращает int64(EndianSwap(uint64(value)))
```

<a id="sym-448753"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 38 · function

```
uint8 ElectraSubtitleUtils::GetFromBigEndian(uint8 value)
```

AST · строки 38–38

```
38 Возвращает value
```

<a id="sym-448754"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 39 · function

```
int8 ElectraSubtitleUtils::GetFromBigEndian(int8 value)
```

AST · строки 39–39

```
39 Возвращает value
```

<a id="sym-448755"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 40 · function

```
uint16 ElectraSubtitleUtils::GetFromBigEndian(uint16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает EndianSwap(value)
```

<a id="sym-448756"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 41 · function

```
int16 ElectraSubtitleUtils::GetFromBigEndian(int16 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает EndianSwap(value)
```

<a id="sym-448757"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 42 · function

```
int32 ElectraSubtitleUtils::GetFromBigEndian(int32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает EndianSwap(value)
```

<a id="sym-448758"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 43 · function

```
uint32 ElectraSubtitleUtils::GetFromBigEndian(uint32 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает EndianSwap(value)
```

<a id="sym-448759"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 44 · function

```
int64 ElectraSubtitleUtils::GetFromBigEndian(int64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает EndianSwap(value)
```

<a id="sym-448760"></a>

## ElectraSubtitleUtils::GetFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 45 · function

```
uint64 ElectraSubtitleUtils::GetFromBigEndian(uint64 value)
```

Возвращает результат EndianSwap с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает EndianSwap(value)
```

<a id="sym-448761"></a>

## ElectraSubtitleUtils::ValueFromBigEndian

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ElectraSubtitleUtils.h, строка 49 · function

```
T ElectraSubtitleUtils::ValueFromBigEndian(const T value)
```

Возвращает результат GetFromBigEndian с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GetFromBigEndian(value)
```

<a id="sym-448762"></a>

## FElectraSubtitleDecoderFactoryTTML::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 14 · prototype

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryTTML::CreateDecoder(const FString & SubtitleCodecName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448764)

<a id="sym-448763"></a>

## FElectraSubtitleDecoderTTML::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 18 · function

```
void FElectraSubtitleDecoderTTML::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

AST · строки 18–31

```
20 Объявляет — static FElectraSubtitleDecoderFactoryTTML Factory;
21 Объявляет — TArray<IElectraSubtitleDecoderFactoryRegistry::FCodecInfo> CodecInfos { { FString(TEXT("stpp")), 0}, { FString(TEXT("application/ttml+xml")), 0}, // See: https://www.w3.org/TR/ttml-profile-registry/#registry-profile-designator-specifications { FString(TEXT("stpp.ttml.im1t")), 0}, { FString(TEXT("stpp.ttml.im2t")), 0}, { FString(TEXT("stpp.ttml.im3t")), 0} };
30 Вызывает InRegistry.AddDecoderFactory(CodecInfos, &Factory)
```

<a id="sym-448764"></a>

## FElectraSubtitleDecoderFactoryTTML::CreateDecoder

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 34 · function

```
TSharedPtr<IElectraSubtitleDecoder,ESPMode::ThreadSafe> FElectraSubtitleDecoderFactoryTTML::CreateDecoder(const FString & SubtitleCodecName)
```

AST · строки 34–37

```
36 Возвращает MakeShared<FElectraSubtitleDecoderTTML, ESPMode::ThreadSafe>(SubtitleCodecName)
```

<a id="sym-448765"></a>

## FSubtitleDecoderOutputTTML::~FSubtitleDecoderOutputTTML

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 47 · prototype

```
FSubtitleDecoderOutputTTML::~FSubtitleDecoderOutputTTML()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448766"></a>

## FSubtitleDecoderOutputTTML::SetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 49 · function

```
void FSubtitleDecoderOutputTTML::SetText(const FString & InText)
```

AST · строки 49–54

```
51 Объявляет — FTCHARToUTF8 Converted(*InText);
52 Вызывает TextAsArray.Empty()
53 Вызывает TextAsArray.Append(reinterpret_cast<const uint8*>(Converted.Get()), Converted.Length())
```

<a id="sym-448767"></a>

## FSubtitleDecoderOutputTTML::SetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 56 · function

```
void FSubtitleDecoderOutputTTML::SetDuration(const Electra::FTimeValue & InDuration)
```

AST · строки 56–59

```
58 Записывает в Duration значение InDuration.GetAsTimespan()
```

<a id="sym-448768"></a>

## FSubtitleDecoderOutputTTML::SetTimestamp

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 61 · function

```
void FSubtitleDecoderOutputTTML::SetTimestamp(const Electra::FTimeValue & InTimestamp)
```

AST · строки 61–65

```
63 Записывает в Timestamp.Time значение InTimestamp.GetAsTimespan()
64 Записывает в Timestamp.SequenceIndex значение InTimestamp.GetSequenceIndex()
```

<a id="sym-448769"></a>

## FSubtitleDecoderOutputTTML::SetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 67 · function

```
void FSubtitleDecoderOutputTTML::SetID(const FString & InID)
```

Выполняет присваивание ID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в ID значение InID
```

<a id="sym-448770"></a>

## FSubtitleDecoderOutputTTML::GetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 73 · function

```
const TArray<uint8> & FSubtitleDecoderOutputTTML::GetData()
```

Границы Ctags · строки 73–76

```
75 Возвращает TextAsArray
```

<a id="sym-448771"></a>

## FSubtitleDecoderOutputTTML::GetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 78 · function

```
FDecoderTimeStamp FSubtitleDecoderOutputTTML::GetTime() const
```

AST · строки 78–81

```
80 Возвращает Timestamp
```

<a id="sym-448772"></a>

## FSubtitleDecoderOutputTTML::SetTime

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 83 · function

```
void FSubtitleDecoderOutputTTML::SetTime(FDecoderTimeStamp & InTime)
```

Выполняет присваивание Timestamp из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в Timestamp значение InTime
```

<a id="sym-448773"></a>

## FSubtitleDecoderOutputTTML::GetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 88 · function

```
FTimespan FSubtitleDecoderOutputTTML::GetDuration() const
```

AST · строки 88–91

```
90 Возвращает Duration
```

<a id="sym-448774"></a>

## FSubtitleDecoderOutputTTML::GetFormat

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 93 · function

```
const FString & FSubtitleDecoderOutputTTML::GetFormat() const
```

Границы Ctags · строки 93–97

```
95 Объявляет — static FString Format(TEXT("stpp"));
96 Возвращает Format
```

<a id="sym-448775"></a>

## FSubtitleDecoderOutputTTML::GetID

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 98 · function

```
const FString & FSubtitleDecoderOutputTTML::GetID() const
```

Границы Ctags · строки 98–101

```
100 Возвращает ID
```

<a id="sym-448776"></a>

## FElectraSubtitleDecoderTTML::FElectraSubtitleDecoderTTML

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 126 · function

```
FElectraSubtitleDecoderTTML::FElectraSubtitleDecoderTTML(const FString & CodecOrMimetype)
```

AST · строки 126–138

```
128 Если (CodecOrMimetype.Equals(TEXT("application/ttml+xml")))
130   Записывает в DocumentType значение EDocumentType::TTMLXML
132 Иначе
134   Записывает в DocumentType значение EDocumentType::STPP
136 Вызывает DurationOfEmptySubtitle.SetFromSeconds(1.0)
137 Вызывает DurationWindow.SetFromSeconds(0.001)
```

<a id="sym-448777"></a>

## FElectraSubtitleDecoderTTML::~FElectraSubtitleDecoderTTML

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 140 · function

```
FElectraSubtitleDecoderTTML::~FElectraSubtitleDecoderTTML()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-448778"></a>

## FElectraSubtitleDecoderTTML::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 144 · function

```
bool FElectraSubtitleDecoderTTML::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 144–155

```
147 Записывает в Width значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::Width).SafeGetInt64(0)
148 Записывает в Height значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::Height).SafeGetInt64(0)
149 Записывает в TranslationX значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::OffsetX).SafeGetInt64(0)
150 Записывает в TranslationY значение (int32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::OffsetY).SafeGetInt64(0)
151 Записывает в Timescale значение (uint32) InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::Timescale).SafeGetInt64(0)
152 Записывает в bSendEmptySubtitleDuringGaps значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::SendEmptySubtitleDuringGaps).SafeGetBool()
154 Возвращает true
```

<a id="sym-448779"></a>

## FElectraSubtitleDecoderTTML::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 157 · function

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderTTML::GetParsedSubtitleReceiveDelegate()
```

Границы Ctags · строки 157–160

```
159 Возвращает ParsedSubtitleDelegate
```

<a id="sym-448780"></a>

## FElectraSubtitleDecoderTTML::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 162 · function

```
Electra::FTimeValue FElectraSubtitleDecoderTTML::GetStreamedDeliveryTimeOffset()
```

Возвращает результат Electra::FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Electra::FTimeValue::GetZero()
```

<a id="sym-448781"></a>

## FElectraSubtitleDecoderTTML::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 167 · function

```
void FElectraSubtitleDecoderTTML::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

AST · строки 167–248

```
169 Вызывает ClearLastError()
171 Объявляет — TSharedPtr<ElectraTTMLParser::ITTMLSubtitleHandler, ESPMode::ThreadSafe> SubtitleHandler;
172 Объявляет — FString SourceID;
173 Если (DocumentType == EDocumentType::TTMLXML)
176   Вызывает AccessLock.Lock()
177   Вызывает TimelineHandlers.Empty()
178   Вызывает AccessLock.Unlock()
182   Записывает в SourceID значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::SourceID).SafeGetFString()
183   Если (SideloadedHandler.ContentID.Equals(SourceID) && SideloadedHandler.Handler.IsValid())
185     Записывает в SubtitleHandler значение SideloadedHandler.Handler
187     Объявляет — FScopeLock Lock(&AccessLock);
188     Объявляет — FTimelineHandlers NewTimelineHandler;
189     Записывает в NewTimelineHandler.Handler значение SubtitleHandler
190     Записывает в NewTimelineHandler.AbsoluteTimeRange.Start значение InAbsoluteTimestamp
191     Записывает в NewTimelineHandler.AbsoluteTimeRange.End значение InAbsoluteTimestamp + InDuration
192     Записывает в NewTimelineHandler.MediaLocalPTO значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::PresentationTimeOffset).SafeGetTimeValue(Electra::FTimeValue::GetZero())
193     Вызывает TimelineHandlers.Emplace(MoveTemp(NewTimelineHandler))
196 Если (!SubtitleHandler.IsValid())
198   Объявляет — TSharedPtr<ElectraTTMLParser::ITTMLParser, ESPMode::ThreadSafe> Parser = ElectraTTMLParser::ITTMLParser::Create();
199   Если (Parser->ParseXMLDocument(InData, Electra::FParamDict()))
201     Объявляет — Electra::FTimeValue Start = Electra::FTimeValue::GetZero();
202     Объявляет — Electra::FTimeValue Duration = Electra::FTimeValue::GetPositiveInfinity();
203     Объявляет — Electra::FParamDict Options;
204     Если (DocumentType == EDocumentType::TTMLXML)
207       Вызывает Options.Set(ElectraSubtitleDecoderTTMLOptions::SendEmptySubtitleDuringGaps, Electra::FVariantValue(bSendEmptySubtitleDuringGaps))
209     Иначе
214     Если (Parser->BuildSubtitleList(Start, Duration, Options))
216       Записывает в SubtitleHandler значение Parser->GetSubtitleHandler()
218       Если (DocumentType == EDocumentType::TTMLXML)
220         Записывает в SideloadedHandler.Handler значение SubtitleHandler
221         Записывает в SideloadedHandler.ContentID значение SourceID
224       Объявляет — FScopeLock Lock(&AccessLock);
225       Объявляет — FTimelineHandlers NewTimelineHandler;
226       Записывает в NewTimelineHandler.Handler значение SubtitleHandler
227       Записывает в NewTimelineHandler.AbsoluteTimeRange.Start значение InAbsoluteTimestamp
228       Записывает в NewTimelineHandler.AbsoluteTimeRange.End значение InAbsoluteTimestamp + InDuration
229       Записывает в NewTimelineHandler.MediaLocalPTO значение InAdditionalInfo.GetValue(ElectraSubtitleDecoderTTMLOptions::PresentationTimeOffset).SafeGetTimeValue(Electra::FTimeValue::GetZero())
230       Вызывает TimelineHandlers.Emplace(MoveTemp(NewTimelineHandler))
231       Вызывает TimelineHandlers.StableSort([](const FTimelineHandlers& e1, const FTimelineHandlers& e2) { return e1.AbsoluteTimeRange.Start < e2.AbsoluteTimeRange.Start; })
236     Иначе
238       Записывает в LastErrorMsg значение Parser->GetLastErrorMessage()
239       Вызывает UE_LOGF(LogElectraSubtitles, Error, "TTML error: %ls", *LastErrorMsg)
242   Иначе
244     Записывает в LastErrorMsg значение Parser->GetLastErrorMessage()
245     Вызывает UE_LOGF(LogElectraSubtitles, Error, "%ls", *LastErrorMsg)
```

<a id="sym-448782"></a>

## FElectraSubtitleDecoderTTML::AddStreamedSubtitleData::__anonbd6cc56e0102

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 232 · function

```
FElectraSubtitleDecoderTTML::AddStreamedSubtitleData::__anonbd6cc56e0102(const FTimelineHandlers& e1, const FTimelineHandlers& e2)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Возвращает e1.AbsoluteTimeRange.Start < e2.AbsoluteTimeRange.Start
```

<a id="sym-448783"></a>

## FElectraSubtitleDecoderTTML::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 250 · function

```
void FElectraSubtitleDecoderTTML::SignalStreamedSubtitleEOD()
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-448784"></a>

## FElectraSubtitleDecoderTTML::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 254 · function

```
void FElectraSubtitleDecoderTTML::Flush()
```

AST · строки 254–264

```
256 Если (SideloadedHandler.Handler.IsValid())
258   Вызывает SideloadedHandler.Handler->ClearActiveRange()
261 Объявляет — FScopeLock Lock(&AccessLock);
262 Вызывает TimelineHandlers.Empty()
263 Вызывает LastPlaybackUpdateAbsPos.SetToInvalid()
```

<a id="sym-448785"></a>

## FElectraSubtitleDecoderTTML::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 266 · function

```
void FElectraSubtitleDecoderTTML::Start()
```

AST · строки 266–268

```
267 Пустое тело функции.
```

<a id="sym-448786"></a>

## FElectraSubtitleDecoderTTML::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 270 · function

```
void FElectraSubtitleDecoderTTML::Stop()
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-448787"></a>

## FElectraSubtitleDecoderTTML::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 274 · function

```
void FElectraSubtitleDecoderTTML::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

AST · строки 274–391

```
276 Объявляет — TArray<FTimelineHandlers> ActiveTimelineHandlers;
283 Если (!LastPlaybackUpdateAbsPos.IsValid() || LastPlaybackUpdateAbsPos.GetSequenceIndex() != InAbsolutePosition.GetSequenceIndex())
285   Если (SideloadedHandler.Handler.IsValid())
287     Вызывает SideloadedHandler.Handler->ClearActiveRange()
290 Записывает в LastPlaybackUpdateAbsPos значение InAbsolutePosition
300 Вызывает AccessLock.Lock()
301 Цикл — for(int32 i=0; i<TimelineHandlers.Num(); ++i)
303   Если (InAbsolutePosition >= TimelineHandlers[i].AbsoluteTimeRange.End)
305     Вызывает TimelineHandlers.RemoveAt(i--)
307   Иначе
307     Если (TimelineHandlers[i].AbsoluteTimeRange.Contains(InAbsolutePosition))
309       Вызывает ActiveTimelineHandlers.Emplace(TimelineHandlers[i])
312 Вызывает AccessLock.Unlock()
314 Если (ActiveTimelineHandlers.Num())
316   Объявляет — const FTimelineHandlers& Active = ActiveTimelineHandlers.Last();
317   Объявляет — Electra::FTimeRange Range;
318   Записывает в Range.Start значение InLocalPosition + Active.MediaLocalPTO
319   Записывает в Range.End значение Range.Start + DurationWindow
320   Если (Active.Handler->UpdateActiveRange(Range))
322     Объявляет — TArray<ElectraTTMLParser::ITTMLSubtitleHandler::FActiveSubtitle> Subtitles;
323     Вызывает Active.Handler->GetActiveSubtitles(Subtitles)
324     Если (Subtitles.Num())
326       Объявляет — FString Text;
327       Объявляет — Electra::FTimeValue FirstActiveTime;
328       Объявляет — Electra::FTimeValue LastActiveTime;
330       Цикл — for(int32 i=0; i<Subtitles.Num(); ++i)
332         Объявляет — ElectraTTMLParser::ITTMLSubtitleHandler::FActiveSubtitle& Subtitle = Subtitles[i];
333         Если (i)
335           Вызывает Text.AppendChar(TCHAR('\n'))
337         Вызывает Text.Append(Subtitle.Text)
338         Если (!LastActiveTime.IsValid() || Subtitle.TimeRange.End < LastActiveTime)
340           Записывает в LastActiveTime значение Subtitle.TimeRange.End
342         Если (!FirstActiveTime.IsValid() || Subtitle.TimeRange.Start < FirstActiveTime)
344           Записывает в FirstActiveTime значение Subtitle.TimeRange.Start
348       Объявляет — Electra::FTimeValue LocalToAbsOffset = InAbsolutePosition - InLocalPosition - Active.MediaLocalPTO;
349       Обновляет FirstActiveTime операцией += с LocalToAbsOffset
350       Обновляет LastActiveTime операцией += с LocalToAbsOffset
351       Если (FirstActiveTime < Active.AbsoluteTimeRange.Start)
353         Записывает в FirstActiveTime значение Active.AbsoluteTimeRange.Start
355       Если (LastActiveTime > Active.AbsoluteTimeRange.End)
357         Записывает в LastActiveTime значение Active.AbsoluteTimeRange.End
359       Вызывает FirstActiveTime.SetSequenceIndex(InAbsolutePosition.GetSequenceIndex())
360       Вызывает LastActiveTime.SetSequenceIndex(InAbsolutePosition.GetSequenceIndex())
362       Объявляет — TSharedPtr<FSubtitleDecoderOutputTTML, ESPMode::ThreadSafe> Out = MakeShared<FSubtitleDecoderOutputTTML, ESPMode::ThreadSafe>();
363       Вызывает Out->SetText(Text)
364       Вызывает Out->SetTimestamp(FirstActiveTime)
365       Объявляет — Electra::FTimeValue Duration = LastActiveTime - FirstActiveTime;
366       Если (LastActiveTime < Electra::FTimeValue::GetZero())
368         Вызывает Duration.SetToZero()
370       Вызывает Out->SetDuration(Duration)
371       Вызывает ParsedSubtitleDelegate.Broadcast(Out)
375       Если (DocumentType == EDocumentType::STPP && bSendEmptySubtitleDuringGaps && Active.AbsoluteTimeRange.End > LastActiveTime)
377         Записывает в Out значение MakeShared<FSubtitleDecoderOutputTTML, ESPMode::ThreadSafe>()
378         Вызывает Out->SetTimestamp(LastActiveTime)
379         Записывает в Duration значение Active.AbsoluteTimeRange.End - LastActiveTime
380         Если (Duration > DurationOfEmptySubtitle)
382           Записывает в Duration значение DurationOfEmptySubtitle
384         Вызывает Out->SetDuration(Duration)
385         Вызывает ParsedSubtitleDelegate.Broadcast(Out)
```

<a id="sym-448788"></a>

## FElectraSubtitleDecoderTTML::ClearLastError

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.cpp, строка 394 · function

```
void FElectraSubtitleDecoderTTML::ClearLastError()
```

Передаёт управление LastErrorMsg.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает LastErrorMsg.Empty()
```

<a id="sym-448789"></a>

## FElectraSubtitleDecoderTTML::RegisterCodecs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 19 · prototype

```
void FElectraSubtitleDecoderTTML::RegisterCodecs(IElectraSubtitleDecoderFactoryRegistry & InRegistry)
```

[Разбор связанной реализации](symbols-0449.md#sym-448763)

<a id="sym-448790"></a>

## FElectraSubtitleDecoderTTML::FElectraSubtitleDecoderTTML

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 21 · prototype

```
FElectraSubtitleDecoderTTML::FElectraSubtitleDecoderTTML(const FString & CodecOrMimetype)
```

[Разбор связанной реализации](symbols-0449.md#sym-448776)

<a id="sym-448791"></a>

## FElectraSubtitleDecoderTTML::~FElectraSubtitleDecoderTTML

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 23 · prototype

```
FElectraSubtitleDecoderTTML::~FElectraSubtitleDecoderTTML()
```

[Разбор связанной реализации](symbols-0449.md#sym-448777)

<a id="sym-448792"></a>

## FElectraSubtitleDecoderTTML::InitializeStreamWithCSD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 28 · prototype

```
bool FElectraSubtitleDecoderTTML::InitializeStreamWithCSD(const TArray<uint8> & InCSD,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0449.md#sym-448778)

Комментарий исходника

```
-------------------------------------------------------------------------
Methods from IElectraSubtitleDecoder
```

<a id="sym-448793"></a>

## FElectraSubtitleDecoderTTML::GetParsedSubtitleReceiveDelegate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 29 · prototype

```
IElectraSubtitleDecoder::FOnSubtitleReceivedDelegate & FElectraSubtitleDecoderTTML::GetParsedSubtitleReceiveDelegate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448779)

<a id="sym-448794"></a>

## FElectraSubtitleDecoderTTML::GetStreamedDeliveryTimeOffset

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 30 · prototype

```
Electra::FTimeValue FElectraSubtitleDecoderTTML::GetStreamedDeliveryTimeOffset()
```

[Разбор связанной реализации](symbols-0449.md#sym-448780)

<a id="sym-448795"></a>

## FElectraSubtitleDecoderTTML::AddStreamedSubtitleData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 31 · prototype

```
void FElectraSubtitleDecoderTTML::AddStreamedSubtitleData(const TArray<uint8> & InData,Electra::FTimeValue InAbsoluteTimestamp,Electra::FTimeValue InDuration,const Electra::FParamDict & InAdditionalInfo)
```

[Разбор связанной реализации](symbols-0449.md#sym-448781)

<a id="sym-448796"></a>

## FElectraSubtitleDecoderTTML::SignalStreamedSubtitleEOD

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 32 · prototype

```
void FElectraSubtitleDecoderTTML::SignalStreamedSubtitleEOD()
```

[Разбор связанной реализации](symbols-0449.md#sym-448783)

<a id="sym-448797"></a>

## FElectraSubtitleDecoderTTML::Flush

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 33 · prototype

```
void FElectraSubtitleDecoderTTML::Flush()
```

[Разбор связанной реализации](symbols-0449.md#sym-448784)

<a id="sym-448798"></a>

## FElectraSubtitleDecoderTTML::Start

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 34 · prototype

```
void FElectraSubtitleDecoderTTML::Start()
```

[Разбор связанной реализации](symbols-0449.md#sym-448785)

<a id="sym-448799"></a>

## FElectraSubtitleDecoderTTML::Stop

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 35 · prototype

```
void FElectraSubtitleDecoderTTML::Stop()
```

[Разбор связанной реализации](symbols-0449.md#sym-448786)

<a id="sym-448800"></a>

## FElectraSubtitleDecoderTTML::UpdatePlaybackPosition

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 36 · prototype

```
void FElectraSubtitleDecoderTTML::UpdatePlaybackPosition(Electra::FTimeValue InAbsolutePosition,Electra::FTimeValue InLocalPosition)
```

[Разбор связанной реализации](symbols-0449.md#sym-448787)

<a id="sym-448801"></a>

## FElectraSubtitleDecoderTTML::ClearLastError

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/ElectraSubtitleDecoder_TTML.h, строка 59 · prototype

```
void FElectraSubtitleDecoderTTML::ClearLastError()
```

[Разбор связанной реализации](symbols-0449.md#sym-448788)

<a id="sym-448802"></a>

## ElectraTTMLParser::ExpatMemHandler::MallocFn

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 19 · function

```
void * ElectraTTMLParser::ExpatMemHandler::MallocFn(size_t InSize)
```

Возвращает результат FMemory::Malloc с аргументами InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMemory::Malloc(InSize)
```

<a id="sym-448803"></a>

## ElectraTTMLParser::ExpatMemHandler::ReallocFn

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 23 · function

```
void * ElectraTTMLParser::ExpatMemHandler::ReallocFn(void * InPtr,size_t InSize)
```

Возвращает результат FMemory::Realloc с аргументами InPtr, InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FMemory::Realloc(InPtr, InSize)
```

<a id="sym-448804"></a>

## ElectraTTMLParser::ExpatMemHandler::FreeFn

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 27 · function

```
void ElectraTTMLParser::ExpatMemHandler::FreeFn(void * InPtr)
```

Передаёт управление FMemory::Free с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FMemory::Free(InPtr)
```

<a id="sym-448805"></a>

## ElectraTTMLParser::ExpatUtils::Init

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 42 · function

```
void ElectraTTMLParser::ExpatUtils::Init()
```

AST · строки 42–62

```
44 Записывает в CharSize значение 0
45 Записывает в LCharSize значение 0
46 Цикл — for(const XML_Feature* ExpatFeature = XML_GetFeatureList(); ExpatFeature; ++ExpatFeature)
48   Если (ExpatFeature->feature == XML_FEATURE_END)
50     Выходит из ближайшего цикла или switch — break;
52   Иначе
52     Если (ExpatFeature->feature == XML_FEATURE_SIZEOF_XML_CHAR)
54       Записывает в CharSize значение (int32) ExpatFeature->value
56     Иначе
56       Если (ExpatFeature->feature == XML_FEATURE_SIZEOF_XML_LCHAR)
58         Записывает в LCharSize значение (int32) ExpatFeature->value
61 Вызывает check(IsValid())
```

<a id="sym-448806"></a>

## ElectraTTMLParser::ExpatUtils::IsValid

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 63 · function

```
bool ElectraTTMLParser::ExpatUtils::IsValid()
```

AST · строки 63–66

```
65 Возвращает CharSize == 1 && LCharSize == 1
```

<a id="sym-448807"></a>

## ElectraTTMLParser::ExpatUtils::Get

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 67 · function

```
ExpatUtils & ElectraTTMLParser::ExpatUtils::Get()
```

Границы Ctags · строки 67–72

```
69 Объявляет — static ExpatUtils Utils;
70 Вызывает Utils.Init()
71 Возвращает Utils
```

<a id="sym-448808"></a>

## ElectraTTMLParser::ExpatUtils::ToFStringL

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 74 · function

```
FString ElectraTTMLParser::ExpatUtils::ToFStringL(const XML_LChar * In)
```

AST · строки 74–78

```
76 Объявляет — FUTF8ToTCHAR Converted((const ANSICHAR*)In);
77 Возвращает FString::ConstructFromPtrSize((TCHAR*)Converted.Get(), Converted.Length())
```

<a id="sym-448809"></a>

## ElectraTTMLParser::ExpatUtils::ToFString

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 80 · function

```
FString ElectraTTMLParser::ExpatUtils::ToFString(const XML_Char * In)
```

AST · строки 80–84

```
82 Объявляет — FUTF8ToTCHAR Converted((const ANSICHAR*)In);
83 Возвращает FString::ConstructFromPtrSize((TCHAR*)Converted.Get(), Converted.Length())
```

<a id="sym-448810"></a>

## ElectraTTMLParser::ExpatUtils::ToFString

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 86 · function

```
FString ElectraTTMLParser::ExpatUtils::ToFString(const XML_Char * In,int32 Len)
```

AST · строки 86–90

```
88 Объявляет — FUTF8ToTCHAR Converted((const ANSICHAR*)In, Len);
89 Возвращает FString::ConstructFromPtrSize((TCHAR*)Converted.Get(), Converted.Length())
```

<a id="sym-448811"></a>

## ElectraTTMLParser::ExpatUtils::ToAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 92 · function

```
TArray<FXmlAttribute> ElectraTTMLParser::ExpatUtils::ToAttributes(const XML_Char ** InAtts)
```

AST · строки 92–111

```
94 Объявляет — TArray<FXmlAttribute> Attrs;
95 Цикл с условием — while(InAtts && *InAtts)
97   Объявляет — FXmlAttribute& Attr = Attrs.AddDefaulted_GetRef();
98   Объявляет — FString Name = ToFString(InAtts[0]);
99   Объявляет — int32 NSPos = INDEX_NONE;
100   Если (Name.FindLastChar(TCHAR(XML_NAMESPACE_SEPARATOR_CHAR), NSPos))
102     Записывает в Attr.Namespace значение Name.Left(NSPos)
103     Вызывает Name.RightChopInline(NSPos + 1)
106   Записывает в Attr.Name значение Name
107   Записывает в Attr.Value значение ToFString(InAtts[1])
108   Обновляет InAtts операцией += с 2
110 Возвращает Attrs
```

<a id="sym-448812"></a>

## ElectraTTMLParser::FTTMLParser::FTTMLParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 122 · prototype

```
ElectraTTMLParser::FTTMLParser::FTTMLParser()
```

[Разбор связанной реализации](symbols-0449.md#sym-448841)

<a id="sym-448813"></a>

## ElectraTTMLParser::FTTMLParser::~FTTMLParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 123 · prototype

```
ElectraTTMLParser::FTTMLParser::~FTTMLParser()
```

[Разбор связанной реализации](symbols-0449.md#sym-448842)

<a id="sym-448814"></a>

## ElectraTTMLParser::FTTMLParser::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 125 · function

```
const FString & ElectraTTMLParser::FTTMLParser::GetLastErrorMessage() const
```

Границы Ctags · строки 125–126

```
126 Возвращает LastErrorMsg
```

<a id="sym-448815"></a>

## ElectraTTMLParser::FTTMLParser::ParseXMLDocument

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 127 · prototype

```
bool ElectraTTMLParser::FTTMLParser::ParseXMLDocument(const TArray<uint8> & InXMLDocumentData,const Electra::FParamDict & Options)
```

[Разбор связанной реализации](symbols-0449.md#sym-448853)

<a id="sym-448816"></a>

## ElectraTTMLParser::FTTMLParser::BuildSubtitleList

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 128 · prototype

```
bool ElectraTTMLParser::FTTMLParser::BuildSubtitleList(const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0449.md#sym-448854)

<a id="sym-448817"></a>

## ElectraTTMLParser::FTTMLParser::GetSubtitleHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 129 · prototype

```
TSharedPtr<ITTMLSubtitleHandler,ESPMode::ThreadSafe> ElectraTTMLParser::FTTMLParser::GetSubtitleHandler()
```

[Разбор связанной реализации](symbols-0449.md#sym-448855)

<a id="sym-448818"></a>

## ElectraTTMLParser::FTTMLParser::SetTimeBase

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 133 · prototype

```
bool ElectraTTMLParser::FTTMLParser::SetTimeBase(const FString & InTimeBase)
```

[Разбор связанной реализации](symbols-0449.md#sym-448843)

Комментарий исходника

```
Time related methods. To be called from the nodes during parsing only, not from the user.
```

<a id="sym-448819"></a>

## ElectraTTMLParser::FTTMLParser::SetFrameRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 134 · prototype

```
void ElectraTTMLParser::FTTMLParser::SetFrameRate(int32 InFrameRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448844)

<a id="sym-448820"></a>

## ElectraTTMLParser::FTTMLParser::SetSubFrameRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 135 · prototype

```
void ElectraTTMLParser::FTTMLParser::SetSubFrameRate(int32 InSubFrameRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448845)

<a id="sym-448821"></a>

## ElectraTTMLParser::FTTMLParser::SetFrameRateMultiplier

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 136 · prototype

```
void ElectraTTMLParser::FTTMLParser::SetFrameRateMultiplier(int32 InNumerator,int32 InDenominator)
```

[Разбор связанной реализации](symbols-0449.md#sym-448848)

<a id="sym-448822"></a>

## ElectraTTMLParser::FTTMLParser::SetTickRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 137 · prototype

```
void ElectraTTMLParser::FTTMLParser::SetTickRate(uint32 InTickRate)
```

[Разбор связанной реализации](symbols-0449.md#sym-448846)

<a id="sym-448823"></a>

## ElectraTTMLParser::FTTMLParser::CalculateTickRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 138 · prototype

```
void ElectraTTMLParser::FTTMLParser::CalculateTickRate()
```

[Разбор связанной реализации](symbols-0449.md#sym-448847)

<a id="sym-448824"></a>

## ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 139 · prototype

```
bool ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute(Electra::FTimeValue & OutTime,ITTMLXMLElement * Element,const FXmlAttribute & InAttr)
```

[Разбор связанной реализации](symbols-0449.md#sym-448849)

<a id="sym-448825"></a>

## ElectraTTMLParser::FTTMLParser::LexToUnsignedIntegerNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 140 · prototype

```
bool ElectraTTMLParser::FTTMLParser::LexToUnsignedIntegerNumber(int64 & Out,const FString & In,int32 NumDigits=0)
```

[Разбор связанной реализации](symbols-0449.md#sym-448851)

<a id="sym-448826"></a>

## ElectraTTMLParser::FTTMLParser::LexToUnsignedFractional

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 141 · prototype

```
bool ElectraTTMLParser::FTTMLParser::LexToUnsignedFractional(Electra::FTimeFraction & OutTime,const FString & In)
```

[Разбор связанной реализации](symbols-0449.md#sym-448852)

<a id="sym-448827"></a>

## ElectraTTMLParser::FTTMLParser::FParseStackElement::FParseStackElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 146 · function

```
ElectraTTMLParser::FTTMLParser::FParseStackElement::FParseStackElement(const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & InElement)
```

AST · строки 146–148

```
147 Инициализирует — : Element(InElement)
148 Пустое тело функции.
```

<a id="sym-448828"></a>

## ElectraTTMLParser::FTTMLParser::PushNewElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 161 · prototype

```
void ElectraTTMLParser::FTTMLParser::PushNewElement(const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & NewElement)
```

[Разбор связанной реализации](symbols-0449.md#sym-448856)

<a id="sym-448829"></a>

## ElectraTTMLParser::FTTMLParser::PopLastElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 162 · prototype

```
void ElectraTTMLParser::FTTMLParser::PopLastElement(const FString & ElementName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448857)

<a id="sym-448830"></a>

## ElectraTTMLParser::FTTMLParser::ExpatStartElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 164 · prototype

```
void ElectraTTMLParser::FTTMLParser::ExpatStartElementHandler(const XML_Char * InName,const XML_Char ** InAtts)
```

[Разбор связанной реализации](symbols-0449.md#sym-448858)

<a id="sym-448831"></a>

## ElectraTTMLParser::FTTMLParser::ExpatEndElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 165 · prototype

```
void ElectraTTMLParser::FTTMLParser::ExpatEndElementHandler(const XML_Char * InName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448859)

<a id="sym-448832"></a>

## ElectraTTMLParser::FTTMLParser::ExpatCharacterDataHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 166 · prototype

```
void ElectraTTMLParser::FTTMLParser::ExpatCharacterDataHandler(const XML_Char * InS,int InLen)
```

[Разбор связанной реализации](symbols-0449.md#sym-448860)

<a id="sym-448833"></a>

## ElectraTTMLParser::FTTMLParser::ExpatStartNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 167 · prototype

```
void ElectraTTMLParser::FTTMLParser::ExpatStartNamespaceDeclHandler(const XML_Char * InPrefix,const XML_Char * InUri)
```

[Разбор связанной реализации](symbols-0449.md#sym-448861)

<a id="sym-448834"></a>

## ElectraTTMLParser::FTTMLParser::ExpatEndNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 168 · prototype

```
void ElectraTTMLParser::FTTMLParser::ExpatEndNamespaceDeclHandler(const XML_Char * InPrefix)
```

[Разбор связанной реализации](symbols-0449.md#sym-448862)

<a id="sym-448835"></a>

## ElectraTTMLParser::FTTMLParser::_ExpatStartElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 170 · function

```
void ElectraTTMLParser::FTTMLParser::_ExpatStartElementHandler(void * InUserData,const XML_Char * InName,const XML_Char ** InAtts)
```

AST · строки 170–171

```
171 Вызывает reinterpret_cast<FTTMLParser*>(InUserData)->ExpatStartElementHandler(InName, InAtts)
```

<a id="sym-448836"></a>

## ElectraTTMLParser::FTTMLParser::_ExpatEndElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 172 · function

```
void ElectraTTMLParser::FTTMLParser::_ExpatEndElementHandler(void * InUserData,const XML_Char * InName)
```

AST · строки 172–173

```
173 Вызывает reinterpret_cast<FTTMLParser*>(InUserData)->ExpatEndElementHandler(InName)
```

<a id="sym-448837"></a>

## ElectraTTMLParser::FTTMLParser::_ExpatCharacterDataHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 174 · function

```
void ElectraTTMLParser::FTTMLParser::_ExpatCharacterDataHandler(void * InUserData,const XML_Char * InS,int InLen)
```

AST · строки 174–175

```
175 Вызывает reinterpret_cast<FTTMLParser*>(InUserData)->ExpatCharacterDataHandler(InS, InLen)
```

<a id="sym-448838"></a>

## ElectraTTMLParser::FTTMLParser::_ExpatStartNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 176 · function

```
void ElectraTTMLParser::FTTMLParser::_ExpatStartNamespaceDeclHandler(void * InUserData,const XML_Char * InPrefix,const XML_Char * InUri)
```

AST · строки 176–177

```
177 Вызывает reinterpret_cast<FTTMLParser*>(InUserData)->ExpatStartNamespaceDeclHandler(InPrefix, InUri)
```

<a id="sym-448839"></a>

## ElectraTTMLParser::FTTMLParser::_ExpatEndNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 178 · function

```
void ElectraTTMLParser::FTTMLParser::_ExpatEndNamespaceDeclHandler(void * InUserData,const XML_Char * InPrefix)
```

AST · строки 178–179

```
179 Вызывает reinterpret_cast<FTTMLParser*>(InUserData)->ExpatEndNamespaceDeclHandler(InPrefix)
```

<a id="sym-448840"></a>

## ElectraTTMLParser::ITTMLParser::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 198 · function

```
TSharedPtr<ITTMLParser,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLParser::Create()
```

AST · строки 198–201

```
200 Возвращает MakeShared<FTTMLParser, ESPMode::ThreadSafe>()
```

<a id="sym-448841"></a>

## ElectraTTMLParser::FTTMLParser::FTTMLParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 203 · function

```
ElectraTTMLParser::FTTMLParser::FTTMLParser()
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-448842"></a>

## ElectraTTMLParser::FTTMLParser::~FTTMLParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 207 · function

```
ElectraTTMLParser::FTTMLParser::~FTTMLParser()
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-448843"></a>

## ElectraTTMLParser::FTTMLParser::SetTimeBase

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 211 · function

```
bool ElectraTTMLParser::FTTMLParser::SetTimeBase(const FString & InTimeBase)
```

AST · строки 211–231

```
213 Если (ElectraSubtitleUtils::StringEquals(*InTimeBase, TEXT("media")))
215   Записывает в TimeBase значение ETimeBase::Media
217 Иначе
217   Если (ElectraSubtitleUtils::StringEquals(*InTimeBase, TEXT("smpte")))
219     Записывает в TimeBase значение ETimeBase::Smpte
221   Иначе
221     Если (ElectraSubtitleUtils::StringEquals(*InTimeBase, TEXT("clock")))
223       Записывает в TimeBase значение ETimeBase::Clock
225     Иначе
227       Записывает в TimeBase значение ETimeBase::Invalid
228       Возвращает false
230 Возвращает true
```

<a id="sym-448844"></a>

## ElectraTTMLParser::FTTMLParser::SetFrameRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 233 · function

```
void ElectraTTMLParser::FTTMLParser::SetFrameRate(int32 InFrameRate)
```

AST · строки 233–237

```
235 Вызывает check(InFrameRate)
236 Записывает в TimeFrameRate значение InFrameRate
```

<a id="sym-448845"></a>

## ElectraTTMLParser::FTTMLParser::SetSubFrameRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 239 · function

```
void ElectraTTMLParser::FTTMLParser::SetSubFrameRate(int32 InSubFrameRate)
```

AST · строки 239–243

```
241 Вызывает check(InSubFrameRate)
242 Записывает в TimeSubFrameRate значение InSubFrameRate
```

<a id="sym-448846"></a>

## ElectraTTMLParser::FTTMLParser::SetTickRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 245 · function

```
void ElectraTTMLParser::FTTMLParser::SetTickRate(uint32 InTickRate)
```

AST · строки 245–249

```
247 Вызывает check(InTickRate)
248 Записывает в TimeTickRate значение InTickRate
```

<a id="sym-448847"></a>

## ElectraTTMLParser::FTTMLParser::CalculateTickRate

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 251 · function

```
void ElectraTTMLParser::FTTMLParser::CalculateTickRate()
```

AST · строки 251–257

```
253 Если (TimeTickRate == 0)
255   Записывает в TimeTickRate значение TimeFrameRate * TimeSubFrameRate
```

<a id="sym-448848"></a>

## ElectraTTMLParser::FTTMLParser::SetFrameRateMultiplier

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 259 · function

```
void ElectraTTMLParser::FTTMLParser::SetFrameRateMultiplier(int32 InNumerator,int32 InDenominator)
```

AST · строки 259–263

```
261 Вызывает check(InNumerator && InDenominator)
262 Вызывает TimeFrameRateMultiplier.SetFromND(InNumerator, (uint32)InDenominator)
```

<a id="sym-448849"></a>

## ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 265 · function

```
bool ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute(Electra::FTimeValue & OutTime,ITTMLXMLElement * Element,const FXmlAttribute & Attr)
```

AST · строки 265–399

```
270 Если (ElectraSubtitleUtils::StringStartsWith(*Attr.GetValue(), TEXT("wallclock"), 9))
272   Записывает в LastErrorMsg значение FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is not supported."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber())
273   Возвращает false
276 Операция — enum class EMetric { h, m, s, ms, f, t, Invalid }
277 Объявляет — auto GetOffsetMetric = [](FString& v) -> EMetric { check(v.Len() > 0); switch(GetData(v)[v.Len()-1]) { case TCHAR('s'): if (v.EndsWith(TEXT("ms"), ESearchCase::CaseSensitive)) { v.LeftChopInline(2); return EMetric::ms; } v.LeftChopInline(1); return EMetric::s; case TCHAR('m'): v.LeftChopInline(1); return EMetric::m; case TCHAR('h'): v.LeftChopInline(1); return EMetric::h; case TCHAR('f'): v.LeftChopInline(1); return EMetric::f; case TCHAR('t'): v.LeftChopInline(1); return EMetric::t; default: return EMetric::Invalid; } };
298 Объявляет — FString Value(Attr.GetValue());
299 Объявляет — EMetric OffsetMetric = GetOffsetMetric(Value);
301 Если (OffsetMetric != EMetric::Invalid)
303   Объявляет — Electra::FTimeFraction fr;
304   Если (LexToUnsignedFractional(fr, Value))
306     Объявляет — int64 n = fr.GetNumerator();
307     Объявляет — uint32 d = fr.GetDenominator();
309     Выбор ветви — switch(OffsetMetric)
311       Ветка EMetric::h
312         Обновляет n операцией *= с 3600
313         Выходит из ближайшего цикла или switch — break;
314       Ветка EMetric::m
315         Обновляет n операцией *= с 60
316         Выходит из ближайшего цикла или switch — break;
317       Ветка EMetric::s
318         Выходит из ближайшего цикла или switch — break;
319       Ветка EMetric::ms
320         Обновляет d операцией *= с 1000
321         Выходит из ближайшего цикла или switch — break;
322       Ветка EMetric::f
323         Вызывает OutTime.SetFromSeconds(fr.GetAsDouble() * TimeFrameRateMultiplier.GetDenominator() / ((double)TimeFrameRate * TimeFrameRateMultiplier.GetNumerator()))
324         Возвращает true
325       Ветка EMetric::t
326         Вызывает OutTime.SetFromSeconds(fr.GetAsDouble() / TimeTickRate)
327         Возвращает true
329     Вызывает OutTime.SetFromND(n, d)
330     Возвращает true
334 Иначе
336   Объявляет — const TCHAR * const Delims[] = { TEXT(":") };
337   Объявляет — TArray<FString> hmsf;
338   Объявляет — int64 h=0, m=0;
340   Вызывает Value.ParseIntoArray(hmsf, Delims, 1, true)
341   Если (hmsf.Num() == 3 && hmsf[0].Len() >= 2 && hmsf[1].Len() == 2 && hmsf[2].Len() >= 2)
343     Объявляет — Electra::FTimeFraction s;
344     Если (LexToUnsignedIntegerNumber(h, hmsf[0]) && LexToUnsignedIntegerNumber(m, hmsf[1]) && LexToUnsignedFractional(s, hmsf[2]))
346       Вызывает OutTime.SetFromSeconds(h * 3600 + m * 60)
347       Обновляет OutTime операцией += с Electra::FTimeValue().SetFromTimeFraction(s)
348       Возвращает true
351   Иначе
351     Если (hmsf.Num() == 4 && hmsf[0].Len() >= 2 && hmsf[1].Len() == 2 && hmsf[2].Len() == 2)
353       Объявляет — int64 s=0;
354       Если (LexToUnsignedIntegerNumber(h, hmsf[0]) && LexToUnsignedIntegerNumber(m, hmsf[1]) && LexToUnsignedIntegerNumber(s, hmsf[2]))
357         Объявляет — int32 SubFramePos = INDEX_NONE;
358         Объявляет — int64 SubFrames=-1;
359         Если (hmsf[3].FindChar(TCHAR('.'), SubFramePos))
361           Если (!LexToUnsignedIntegerNumber(SubFrames, hmsf[3].Mid(SubFramePos+1)))
363             Записывает в LastErrorMsg значение FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d could not be parsed."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber())
364             Возвращает false
366           Если (SubFrames >= TimeSubFrameRate)
368             Записывает в LastErrorMsg значение FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d has larger subframe number than specified subframe rate of %d allows for."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber(), TimeSubFrameRate)
369             Возвращает false
371           Вызывает hmsf[3].LeftInline(SubFramePos)
373         Объявляет — int64 frm=0;
374         Если (LexToUnsignedIntegerNumber(frm, hmsf[3]))
377           Если (frm >= TimeFrameRate)
379             Записывает в LastErrorMsg значение FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d has larger frame number than specified frame rate of %d allows for."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber(), TimeFrameRate)
380             Возвращает false
383           Объявляет — int64 TotalSeconds = h * 3600 + m * 60 + s;
384           Объявляет — const double EffectiveFrameRate = TimeFrameRateMultiplier.GetAsDouble() * TimeFrameRate;
385           Объявляет — double FrameSeconds = frm / EffectiveFrameRate;
386           Если (SubFrames > 0)
388             Обновляет FrameSeconds операцией += с SubFrames / (EffectiveFrameRate * TimeSubFrameRate)
391           Вызывает OutTime.SetFromSeconds(TotalSeconds + FrameSeconds)
392           Возвращает true
397 Записывает в LastErrorMsg значение FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d could not be parsed."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber())
398 Возвращает false
```

<a id="sym-448850"></a>

## ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute::__anon17311cfa0102

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 278 · function

```
EMetric ElectraTTMLParser::FTTMLParser::GetTimeFromAttribute::__anon17311cfa0102(FString& v)
```

Лямбда AST · строки 278–296

```
277 Захват лямбды — []
279 Вызывает check(v.Len() > 0)
280 Выбор ветви — switch(GetData(v)[v.Len()-1])
282   Ветка TCHAR('s')
283     Если (v.EndsWith(TEXT("ms"), ESearchCase::CaseSensitive))
285       Вызывает v.LeftChopInline(2)
286       Возвращает EMetric::ms
288     Вызывает v.LeftChopInline(1)
289     Возвращает EMetric::s
290   Ветка TCHAR('m')
290     Вызывает v.LeftChopInline(1)
290     Возвращает EMetric::m
291   Ветка TCHAR('h')
291     Вызывает v.LeftChopInline(1)
291     Возвращает EMetric::h
292   Ветка TCHAR('f')
292     Вызывает v.LeftChopInline(1)
292     Возвращает EMetric::f
293   Ветка TCHAR('t')
293     Вызывает v.LeftChopInline(1)
293     Возвращает EMetric::t
294   Ветка default
294     Возвращает EMetric::Invalid
```

<a id="sym-448851"></a>

## ElectraTTMLParser::FTTMLParser::LexToUnsignedIntegerNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 401 · function

```
bool ElectraTTMLParser::FTTMLParser::LexToUnsignedIntegerNumber(int64 & Out,const FString & In,int32 NumDigits)
```

AST · строки 401–436

```
403 Объявляет — bool bIsNegative = false;
404 Объявляет — int64 v = 0;
405 Если (In.Len() > 0)
407   Объявляет — int32 Start = 0;
422   Цикл — for(int32 i=Start, LastDigitPos = NumDigits ? (Start + NumDigits > In.Len() ? In.Len() : Start + NumDigits) : In.Len(); i<LastDigitPos; ++i)
424     Записывает в v значение v * 10
425     Объявляет — int32 d = (int32)In[i] - (int32)TCHAR('0');
426     Если (d < 0 || d > 9)
428       Возвращает false
430     Обновляет v операцией += с d
432   Записывает в Out значение bIsNegative ? -v : v
433   Возвращает true
435 Возвращает false
```

<a id="sym-448852"></a>

## ElectraTTMLParser::FTTMLParser::LexToUnsignedFractional

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 438 · function

```
bool ElectraTTMLParser::FTTMLParser::LexToUnsignedFractional(Electra::FTimeFraction & OutTime,const FString & In)
```

AST · строки 438–482

```
440 Объявляет — int64 n=0;
441 Объявляет — uint32 d=1;
444 Объявляет — int32 DotPos = INDEX_NONE;
445 Если (!In.FindChar(TCHAR('.'), DotPos))
447   Если (LexToUnsignedIntegerNumber(n, In))
449     Вызывает OutTime.SetFromND(n, d)
450     Возвращает true
454 Иначе
454   Если (DotPos > 0 && DotPos < In.Len()-1)
456     Объявляет — const int64 kMaxValue = TNumericLimits<int64>::Max() / 10;
457     Если (LexToUnsignedIntegerNumber(n, In, DotPos))
460       Объявляет — int32 LastDigitPos = In.Len() - 1;
461       Цикл с условием — while(DotPos < LastDigitPos && In[LastDigitPos] == TCHAR('0'))
463         Операция — --LastDigitPos
466       Записывает в LastDigitPos значение LastDigitPos > DotPos+7 ? DotPos+7 : LastDigitPos
467       Цикл — for(int32 i=DotPos+1; i<=LastDigitPos; ++i)
470         Если (n > kMaxValue)
472           Возвращает false
474         Записывает в n значение n * 10 + (In[i] - TCHAR('0'))
475         Обновляет d операцией *= с 10
477       Вызывает OutTime.SetFromND(n, n ? d : 1)
478       Возвращает true
481 Возвращает false
```

<a id="sym-448853"></a>

## ElectraTTMLParser::FTTMLParser::ParseXMLDocument

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 484 · function

```
bool ElectraTTMLParser::FTTMLParser::ParseXMLDocument(const TArray<uint8> & InXMLDocumentData,const Electra::FParamDict & Options)
```

AST · строки 484–521

```
486 Если (!ExpatUtils::Get().IsValid())
488   Записывает в LastErrorMsg значение TEXT("XML parser is not valid")
489   Возвращает false
493 Объявляет — TSharedPtr<FTTMLXML_RootElement, ESPMode::ThreadSafe> Root = MakeShared<FTTMLXML_RootElement, ESPMode::ThreadSafe>(TEXT("<root>"));
493 Операция — ;
494 Записывает в RootElement значение Root
496 Записывает в Parser значение XML_ParserCreate_MM(nullptr, &ExpatMemHandler::MemHooks, nullptr)
497 Вызывает XML_SetUserData(Parser, this)
498 Вызывает XML_SetElementHandler(Parser, _ExpatStartElementHandler, _ExpatEndElementHandler)
499 Вызывает XML_SetCharacterDataHandler(Parser, _ExpatCharacterDataHandler)
501 Объявляет — XML_Status xs = XML_Parse(Parser, reinterpret_cast<const char*>(InXMLDocumentData.GetData()), InXMLDocumentData.Num(), 1);
502 Объявляет — XML_Error xerr = XML_GetErrorCode(Parser);
503 Объявляет — int32 ErrorLine = XML_GetCurrentLineNumber(Parser);
504 Вызывает XML_ParserFree(Parser)
505 Записывает в Parser значение nullptr
507 Если (xerr)
509   Если (LastErrorMsg.IsEmpty())
511     Объявляет — FString ErrorMsg = ExpatUtils::ToFStringL(XML_ErrorString(xerr));
512     Записывает в LastErrorMsg значение FString::Printf(TEXT("Parsing of TTML document failed with '%s' on line %d"), *ErrorMsg, ErrorLine)
514   Вызывает RootElement.Reset()
515   Возвращает false
519 Записывает в RootElement значение Root->GetTT()
520 Возвращает true
```

<a id="sym-448854"></a>

## ElectraTTMLParser::FTTMLParser::BuildSubtitleList

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 523 · function

```
bool ElectraTTMLParser::FTTMLParser::BuildSubtitleList(const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

AST · строки 523–544

```
525 Вызывает LastErrorMsg.Empty()
526 Если (RootElement.IsValid())
528   Объявляет — TSharedPtr<ITTMLSubtitleList, ESPMode::ThreadSafe> NewSubtitleList = ITTMLSubtitleList::Create();
529   Если (NewSubtitleList->CreateFrom(MoveTemp(RootElement), InDocumentStartTime, InDocumentDuration, InOptions))
531     Записывает в SubtitleList значение MoveTemp(NewSubtitleList)
532     Возвращает true
534   Иначе
536     Записывает в LastErrorMsg значение NewSubtitleList->GetLastErrorMessage()
539 Иначе
541   Записывает в LastErrorMsg значение TEXT("No valid parsed document")
543 Возвращает false
```

<a id="sym-448855"></a>

## ElectraTTMLParser::FTTMLParser::GetSubtitleHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 546 · function

```
TSharedPtr<ITTMLSubtitleHandler,ESPMode::ThreadSafe> ElectraTTMLParser::FTTMLParser::GetSubtitleHandler()
```

AST · строки 546–549

```
548 Возвращает StaticCastSharedPtr<ITTMLSubtitleHandler>(SubtitleList)
```

<a id="sym-448856"></a>

## ElectraTTMLParser::FTTMLParser::PushNewElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 551 · function

```
void ElectraTTMLParser::FTTMLParser::PushNewElement(const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & NewElement)
```

AST · строки 551–559

```
553 Объявляет — FParseStackElement e(NewElement);
554 Если (ParseStack.Num())
556   Вызывает NewElement->SetParentElement(ParseStack.Last().Element)
558 Вызывает ParseStack.Emplace(MoveTemp(e))
```

<a id="sym-448857"></a>

## ElectraTTMLParser::FTTMLParser::PopLastElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 561 · function

```
void ElectraTTMLParser::FTTMLParser::PopLastElement(const FString & ElementName)
```

AST · строки 561–566

```
563 Вызывает check(ParseStack.Num())
564 Вызывает check(ElectraSubtitleUtils::StringEquals(*ElementName, *ParseStack.Last().Element->GetName()))
565 Вызывает ParseStack.Pop(EAllowShrinking::No)
```

<a id="sym-448858"></a>

## ElectraTTMLParser::FTTMLParser::ExpatStartElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 568 · function

```
void ElectraTTMLParser::FTTMLParser::ExpatStartElementHandler(const XML_Char * InName,const XML_Char ** InAtts)
```

AST · строки 568–577

```
570 Объявляет — FString ElementName(ExpatUtils::ToFString(InName));
572 Объявляет — TSharedPtr<ITTMLXMLElement, ESPMode::ThreadSafe> Element = ParseStack.Num() ? ParseStack.Last().Element : RootElement;
573 Если (!Element->ProcessElement(this, ElementName, ExpatUtils::ToAttributes(InAtts), (int32)XML_GetCurrentLineNumber(Parser)))
575   Вызывает XML_StopParser(Parser, XML_FALSE)
```

<a id="sym-448859"></a>

## ElectraTTMLParser::FTTMLParser::ExpatEndElementHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 579 · function

```
void ElectraTTMLParser::FTTMLParser::ExpatEndElementHandler(const XML_Char * InName)
```

AST · строки 579–597

```
581 Объявляет — FString ElementName(ExpatUtils::ToFString(InName));
582 Если (ParseStack.Num() == 0)
584   Записывает в LastErrorMsg значение FString::Printf(TEXT("Internal parser stack got mangled processing element <%s>"), *ElementName)
585   Вызывает XML_StopParser(Parser, XML_FALSE)
586   Завершает вызов без значения
588 Иначе
591   Если (!ParseStack.Last().Element->ProcessClose(this, ElementName))
593     Вызывает XML_StopParser(Parser, XML_FALSE)
595   Вызывает PopLastElement(ElementName)
```

<a id="sym-448860"></a>

## ElectraTTMLParser::FTTMLParser::ExpatCharacterDataHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 599 · function

```
void ElectraTTMLParser::FTTMLParser::ExpatCharacterDataHandler(const XML_Char * InS,int InLen)
```

AST · строки 599–606

```
601 Если (ParseStack.Num())
603   Объявляет — FString Data(ExpatUtils::ToFString(InS, InLen));
604   Вызывает ParseStack.Last().Element->AppendData(MoveTemp(Data))
```

<a id="sym-448861"></a>

## ElectraTTMLParser::FTTMLParser::ExpatStartNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 608 · function

```
void ElectraTTMLParser::FTTMLParser::ExpatStartNamespaceDeclHandler(const XML_Char * InPrefix,const XML_Char * InUri)
```

AST · строки 608–611

```
609 Пустое тело функции.
```

<a id="sym-448862"></a>

## ElectraTTMLParser::FTTMLParser::ExpatEndNamespaceDeclHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 613 · function

```
void ElectraTTMLParser::FTTMLParser::ExpatEndNamespaceDeclHandler(const XML_Char * InPrefix)
```

AST · строки 613–616

```
614 Пустое тело функции.
```

<a id="sym-448863"></a>

## ElectraTTMLParser::FTTMLTimeContainer::ProcessTimeAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 620 · function

```
bool ElectraTTMLParser::FTTMLTimeContainer::ProcessTimeAttributes(TArray<FXmlAttribute> & OutAttributes,ITTMLXMLElement * Element,FTTMLParser * Parser,const TArray<FXmlAttribute> & InAttributes)
```

AST · строки 620–662

```
622 Перебор — for(auto& Attr : InAttributes)
625   Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("begin")))
627     Если (!Parser->GetTimeFromAttribute(Range.Start, Element, Attr))
629       Возвращает false
633   Иначе
633     Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("dur")))
635       Если (!Parser->GetTimeFromAttribute(Duration, Element, Attr))
637         Возвращает false
641     Иначе
641       Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("end")))
643         Если (!Parser->GetTimeFromAttribute(Range.End, Element, Attr))
645           Возвращает false
649       Иначе
649         Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("timeContainer")))
651           Если (!SetTimeContainerType(Parser, Attr.GetValue()))
653             Возвращает Element->SetError(Parser, FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is bad."), *Attr.GetValue(), *Attr.GetFullName(), *Element->GetName(), Element->GetLineNumber()))
656         Иначе
658           Вызывает OutAttributes.Emplace(Attr)
661 Возвращает true
```

<a id="sym-448864"></a>

## ElectraTTMLParser::FTTMLTimeContainer::SetTimeContainerType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 664 · function

```
bool ElectraTTMLParser::FTTMLTimeContainer::SetTimeContainerType(FTTMLParser * Parser,const FString & InTimeContainerType)
```

AST · строки 664–677

```
666 Если (ElectraSubtitleUtils::StringEquals(*InTimeContainerType, TEXT("seq")))
668   Записывает в TimeType значение ETimeType::Seq
669   Возвращает true
671 Иначе
671   Если (ElectraSubtitleUtils::StringEquals(*InTimeContainerType, TEXT("par")))
673     Записывает в TimeType значение ETimeType::Par
674     Возвращает true
676 Возвращает false
```

<a id="sym-448865"></a>

## ElectraTTMLParser::FTTMLTimeContainer::RecalculateTimesFromParent

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 679 · function

```
void ElectraTTMLParser::FTTMLTimeContainer::RecalculateTimesFromParent(FTTMLTimeContainer * InParent)
```

AST · строки 679–742

```
685 Вызывает check(TimeType == ETimeType::Par)
686 Если (InParent)
688   Вызывает check(InParent->GetRange().IsValid())
689   Вызывает check(InParent->GetDuration().IsValid())
692   Если (Range.Start.IsValid())
695     Обновляет Range.Start операцией += с InParent->GetBegin()
697   Иначе
701     Записывает в Range.Start значение InParent->GetBegin()
705   Если (Range.End.IsValid())
708     Обновляет Range.End операцией += с InParent->GetBegin()
710   Иначе
710     Если (Duration.IsValid())
712       Записывает в Range.End значение Range.Start + Duration
714     Иначе
716       Записывает в Range.End значение InParent->GetEnd()
720   Если (Duration.IsValid())
722     Если (Duration < (Range.End - Range.Start))
724       Записывает в Range.End значение Range.Start + Duration
729   Если (Range.End > InParent->GetEnd())
731     Записывает в Range.End значение InParent->GetEnd()
734   Если (Range.End < Range.Start)
736     Записывает в Range.End значение Range.Start
740   Записывает в Duration значение Range.End - Range.Start
```

<a id="sym-448866"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 746 · function

```
ITTMLXMLElement::EType ElectraTTMLParser::ITTMLXMLElement::GetType() const
```

AST · строки 746–749

```
748 Возвращает Type
```

<a id="sym-448867"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetParentElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 751 · function

```
void ElectraTTMLParser::ITTMLXMLElement::SetParentElement(const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & InParentElement)
```

AST · строки 751–759

```
753 Записывает в ParentElement значение InParentElement
755 Если (InParentElement.IsValid())
757   Вызывает SetPreserveSpace(InParentElement->GetPreserveSpace())
```

<a id="sym-448868"></a>

## ElectraTTMLParser::ITTMLXMLElement::PushAndProcessNewElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 761 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::PushAndProcessNewElement(FTTMLParser * Parser,const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & Element,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 761–766

```
763 Вызывает Element->SetLineNumber(InLineNumber)
764 Вызывает Parser->PushNewElement(Element)
765 Возвращает Element->ProcessAttributes(Parser, Attributes)
```

<a id="sym-448869"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetError

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 768 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::SetError(FTTMLParser * Parser,FString ErrorMsg)
```

AST · строки 768–772

```
770 Записывает в Parser->LastErrorMsg значение MoveTemp(ErrorMsg)
771 Возвращает false
```

<a id="sym-448870"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetName

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 774 · function

```
const FString & ElectraTTMLParser::ITTMLXMLElement::GetName() const
```

Границы Ctags · строки 774–777

```
776 Возвращает Name
```

<a id="sym-448871"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 779 · function

```
void ElectraTTMLParser::ITTMLXMLElement::SetData(const FString & InData)
```

Выполняет присваивание Data из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 779–782

```
781 Записывает в Data значение InData
```

<a id="sym-448872"></a>

## ElectraTTMLParser::ITTMLXMLElement::AppendData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 784 · function

```
void ElectraTTMLParser::ITTMLXMLElement::AppendData(const FString & InData)
```

Передаёт управление Data.Append с аргументами InData. Сам вызов записан как отдельная инструкция.

AST · строки 784–787

```
786 Вызывает Data.Append(InData)
```

<a id="sym-448873"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 789 · function

```
const FString & ElectraTTMLParser::ITTMLXMLElement::GetData() const
```

Границы Ctags · строки 789–792

```
791 Возвращает Data
```

<a id="sym-448874"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetLineNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 794 · function

```
void ElectraTTMLParser::ITTMLXMLElement::SetLineNumber(int32 InLineNumber)
```

Выполняет присваивание LineNumber из InLineNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 794–797

```
796 Записывает в LineNumber значение InLineNumber
```

<a id="sym-448875"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetLineNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 799 · function

```
int32 ElectraTTMLParser::ITTMLXMLElement::GetLineNumber() const
```

AST · строки 799–802

```
801 Возвращает LineNumber
```

<a id="sym-448876"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 804 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 804–808

```
806 Вызывает OtherChildren.Emplace(MakeShared<FTTMLXML_OtherElement, ESPMode::ThreadSafe>(ElementName))
807 Возвращает PushAndProcessNewElement(Parser, OtherChildren.Last(), Attributes, InLineNumber)
```

<a id="sym-448877"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 810 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

AST · строки 810–824

```
812 Перебор — for(auto& Attr : Attributes)
814   Если (ElectraSubtitleUtils::StringEquals(*Attr.GetNamespace(), TEXT("xml")) && ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("space")))
816     Записывает в bPreserveSpace значение ElectraSubtitleUtils::StringEquals(*Attr.GetValue(), TEXT("preserve"))
818   Иначе
820     Вызывает OtherAttributes.Emplace(Attr)
823 Возвращает true
```

<a id="sym-448878"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessClose

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 826 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessClose(FTTMLParser * Parser,const FString & ElementName)
```

AST · строки 826–833

```
831 Вызывает Data.Empty()
832 Возвращает true
```

<a id="sym-448879"></a>

## ElectraTTMLParser::ITTMLXMLElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 835 · function

```
void ElectraTTMLParser::ITTMLXMLElement::RecalculateTimes(bool bRecursively)
```

AST · строки 835–845

```
837 Если (GetTimeContainer())
839   Объявляет — TSharedPtr<ITTMLXMLElement, ESPMode::ThreadSafe> Parent = GetParentElement();
840   Если (Parent.IsValid() && Parent->GetTimeContainer())
842     Вызывает GetTimeContainer()->RecalculateTimesFromParent(Parent->GetTimeContainer())
```

<a id="sym-448880"></a>

## ElectraTTMLParser::FTTMLXML_RootElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 849 · function

```
bool ElectraTTMLParser::FTTMLXML_RootElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 849–857

```
851 Если (!ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("tt")))
853   Возвращает SetError(Parser, FString::Printf(TEXT("TTML document's root element is not <tt> but <%s> in line %d"), *ElementName, InLineNumber))
855 Записывает в TT значение MakeShared<FTTMLXML_TTElement, ESPMode::ThreadSafe>(ElementName)
856 Возвращает PushAndProcessNewElement(Parser, TT, Attributes, InLineNumber)
```

<a id="sym-448881"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 861 · function

```
bool ElectraTTMLParser::FTTMLXML_TTElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 861–880

```
864 Вызывает Parser->CalculateTickRate()
866 Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("head")))
868   Записывает в Head значение MakeShared<FTTMLXML_HeadElement, ESPMode::ThreadSafe>(ElementName)
869   Возвращает PushAndProcessNewElement(Parser, Head, Attributes, InLineNumber)
871 Иначе
871   Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("body")))
873     Записывает в Body значение MakeShared<FTTMLXML_BodyElement, ESPMode::ThreadSafe>(ElementName)
874     Возвращает PushAndProcessNewElement(Parser, Body, Attributes, InLineNumber)
876   Иначе
878     Возвращает Super::ProcessElement(Parser, ElementName, Attributes, InLineNumber)
```

<a id="sym-448882"></a>

## ElectraTTMLParser::FTTMLXML_TTElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 882 · function

```
bool ElectraTTMLParser::FTTMLXML_TTElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & AllAttributes)
```

AST · строки 882–978

```
884 Объявляет — TArray<FXmlAttribute> Attributes;
885 Цикл — for(int32 i=0; i<AllAttributes.Num(); ++i)
887   Объявляет — const FXmlAttribute& Attr = AllAttributes[i];
890   Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("timeBase")))
892     Если (!Parser->SetTimeBase(Attr.GetValue()))
894       Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute %s with value %s on element %s in line %d is not supported"), *Attr.GetFullName(), *Attr.GetValue(), *GetName(), GetLineNumber()))
898   Иначе
898     Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("frameRate")))
900       Объявляет — int64 v=0;
901       Если (Parser->LexToUnsignedIntegerNumber(v, Attr.GetValueNoWS()))
904         Если (v > 0)
906           Вызывает Parser->SetFrameRate((int32) v)
907           Переходит к следующей итерации — continue;
910       Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is bad."), *Attr.GetValue(), *Attr.GetFullName(), *GetName(), GetLineNumber()))
913     Иначе
913       Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("frameRateMultiplier")))
916         Объявляет — TArray<FString> nd;
917         Вызывает Attr.GetValue().ParseIntoArrayWS(nd, nullptr, true)
918         Если (nd.Num() == 2)
920           Объявляет — int64 n=0, d=0;
921           Если (Parser->LexToUnsignedIntegerNumber(n, nd[0]) && Parser->LexToUnsignedIntegerNumber(d, nd[1]))
923             Если (n > 0 && d > 0)
925               Вызывает Parser->SetFrameRateMultiplier((int32)n, (int32)d)
926               Переходит к следующей итерации — continue;
930         Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is bad."), *Attr.GetValue(), *Attr.GetFullName(), *GetName(), GetLineNumber()))
933       Иначе
933         Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("clockMode")))
935           Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute %s on element %s in line %d is not supported"), *Attr.GetFullName(), *GetName(), GetLineNumber()))
938         Иначе
938           Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("subFrameRate")))
940             Объявляет — int64 v=0;
941             Если (Parser->LexToUnsignedIntegerNumber(v, Attr.GetValueNoWS()))
944               Если (v > 0)
946                 Вызывает Parser->SetSubFrameRate((int32) v)
947                 Переходит к следующей итерации — continue;
950             Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is bad."), *Attr.GetValue(), *Attr.GetFullName(), *GetName(), GetLineNumber()))
953           Иначе
953             Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("dropMode")))
955               Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute %s on element %s in line %d is not supported"), *Attr.GetFullName(), *GetName(), GetLineNumber()))
958             Иначе
958               Если (ElectraSubtitleUtils::StringEquals(*Attr.GetName(), TEXT("tickRate")))
960                 Объявляет — int64 v=0;
961                 Если (Parser->LexToUnsignedIntegerNumber(v, Attr.GetValueNoWS()))
964                   Если (v > 0)
966                     Вызывает Parser->SetTickRate((uint32) v)
967                     Переходит к следующей итерации — continue;
970                 Возвращает SetError(Parser, FString::Printf(TEXT("TTML attribute value %s of attribute %s on element %s in line %d is bad."), *Attr.GetValue(), *Attr.GetFullName(), *GetName(), GetLineNumber()))
972               Иначе
974                 Вызывает Attributes.Add(Attr)
977 Возвращает Super::ProcessAttributes(Parser, Attributes)
```

<a id="sym-448883"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 982 · function

```
bool ElectraTTMLParser::FTTMLXML_BodyElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 982–993

```
984 Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("div")))
986   Вызывает Divs.Emplace(MakeShared<FTTMLXML_DivElement, ESPMode::ThreadSafe>(ElementName))
987   Возвращает PushAndProcessNewElement(Parser, Divs.Last(), Attributes, InLineNumber)
989 Иначе
991   Возвращает Super::ProcessElement(Parser, ElementName, Attributes, InLineNumber)
```

<a id="sym-448884"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 995 · function

```
bool ElectraTTMLParser::FTTMLXML_BodyElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & AllAttributes)
```

AST · строки 995–1003

```
997 Объявляет — TArray<FXmlAttribute> Attributes;
998 Если (!ProcessTimeAttributes(Attributes, this, Parser, AllAttributes))
1000   Возвращает false
1002 Возвращает Super::ProcessAttributes(Parser, Attributes)
```

<a id="sym-448885"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1005 · function

```
void ElectraTTMLParser::FTTMLXML_BodyElement::RecalculateTimes(bool bRecursively)
```

AST · строки 1005–1016

```
1008 Вызывает Super::RecalculateTimes(false)
1009 Если (bRecursively)
1011   Перебор — for(auto &Div : Divs)
1013     Вызывает Div->RecalculateTimes(bRecursively)
```

<a id="sym-448886"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::CollectContentElementRoots

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1018 · function

```
void ElectraTTMLParser::FTTMLXML_BodyElement::CollectContentElementRoots(TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & OutContentElements,bool bWithPositiveDurationOnly)
```

AST · строки 1018–1028

```
1020 Перебор — for(auto &Div : Divs)
1022   Если (bWithPositiveDurationOnly && Div->GetDuration() <= Electra::FTimeValue::GetZero())
1024     Переходит к следующей итерации — continue;
1026   Вызывает Div->CollectContentElementRoots(OutContentElements, bWithPositiveDurationOnly)
```

<a id="sym-448887"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1032 · function

```
bool ElectraTTMLParser::FTTMLXML_DivElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 1032–1048

```
1034 Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("p")))
1036   Вызывает ContentElements.Emplace(MakeShared<FTTMLXML_P_Element, ESPMode::ThreadSafe>(ElementName))
1037   Возвращает PushAndProcessNewElement(Parser, ContentElements.Last(), Attributes, InLineNumber)
1039 Иначе
1039   Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("span")))
1041     Вызывает ContentElements.Emplace(MakeShared<FTTMLXML_Span_Element, ESPMode::ThreadSafe>(ElementName))
1042     Возвращает PushAndProcessNewElement(Parser, ContentElements.Last(), Attributes, InLineNumber)
1044   Иначе
1046     Возвращает Super::ProcessElement(Parser, ElementName, Attributes, InLineNumber)
```

<a id="sym-448888"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1050 · function

```
bool ElectraTTMLParser::FTTMLXML_DivElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & AllAttributes)
```

AST · строки 1050–1059

```
1053 Объявляет — TArray<FXmlAttribute> Attributes;
1054 Если (!ProcessTimeAttributes(Attributes, this, Parser, AllAttributes))
1056   Возвращает false
1058 Возвращает Super::ProcessAttributes(Parser, Attributes)
```

<a id="sym-448889"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1061 · function

```
void ElectraTTMLParser::FTTMLXML_DivElement::RecalculateTimes(bool bRecursively)
```

AST · строки 1061–1072

```
1064 Вызывает Super::RecalculateTimes(false)
1065 Если (bRecursively)
1067   Перебор — for(auto &Content : ContentElements)
1069     Вызывает Content->RecalculateTimes(bRecursively)
```

<a id="sym-448890"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::CollectContentElementRoots

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1074 · function

```
void ElectraTTMLParser::FTTMLXML_DivElement::CollectContentElementRoots(TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & OutContentElements,bool bWithPositiveDurationOnly)
```

AST · строки 1074–1090

```
1076 Если (bWithPositiveDurationOnly)
1078   Перебор — for(auto& Content : ContentElements)
1080     Если (Content->GetDuration() > Electra::FTimeValue::GetZero())
1082       Вызывает OutContentElements.Emplace(Content)
1086 Иначе
1088   Вызывает OutContentElements.Append(ContentElements)
```

<a id="sym-448891"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1094 · function

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

AST · строки 1094–1120

```
1099 Если (Data.Len())
1101   Объявляет — TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe> AnonymousSpan = MakeShared<FTTMLXML_ContentElement, ESPMode::ThreadSafe>(TEXT("anonymous"), EType::AnonymousSpan);
1102   Вызывает AnonymousSpan->SetParentElement(AsShared())
1103   Вызывает AnonymousSpan->SetText(MoveTemp(Data))
1104   Вызывает Children.Emplace(MoveTemp(AnonymousSpan))
1106 Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("br")))
1108   Вызывает Children.Emplace(MakeShared<FTTMLXML_BR_Element, ESPMode::ThreadSafe>(ElementName))
1109   Возвращает PushAndProcessNewElement(Parser, Children.Last(), Attributes, InLineNumber)
1111 Иначе
1111   Если (ElectraSubtitleUtils::StringEquals(*ElementName, TEXT("span")))
1113     Вызывает Children.Emplace(MakeShared<FTTMLXML_Span_Element, ESPMode::ThreadSafe>(ElementName))
1114     Возвращает PushAndProcessNewElement(Parser, Children.Last(), Attributes, InLineNumber)
1116   Иначе
1118     Возвращает Super::ProcessElement(Parser, ElementName, Attributes, InLineNumber)
```

<a id="sym-448892"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1122 · function

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & AllAttributes)
```

AST · строки 1122–1131

```
1125 Объявляет — TArray<FXmlAttribute> Attributes;
1126 Если (!ProcessTimeAttributes(Attributes, this, Parser, AllAttributes))
1128   Возвращает false
1130 Возвращает Super::ProcessAttributes(Parser, Attributes)
```

<a id="sym-448893"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessClose

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1133 · function

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessClose(FTTMLParser * Parser,const FString & ElementName)
```

AST · строки 1133–1151

```
1135 Если (Data.Len())
1137   Если (Children.Num())
1139     Объявляет — TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe> AnonymousSpan = MakeShared<FTTMLXML_ContentElement, ESPMode::ThreadSafe>(TEXT("anonymous"), EType::AnonymousSpan);
1140     Вызывает AnonymousSpan->SetParentElement(AsShared())
1141     Вызывает AnonymousSpan->SetText(MoveTemp(Data))
1142     Вызывает Children.Emplace(MoveTemp(AnonymousSpan))
1143     Вызывает MergeChildren()
1145   Иначе
1147     Вызывает SetText(MoveTemp(Data))
1150 Возвращает Super::ProcessClose(Parser, ElementName)
```

<a id="sym-448894"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::SetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1153 · function

```
void ElectraTTMLParser::FTTMLXML_ContentElement::SetText(FString InText)
```

AST · строки 1153–1182

```
1155 Если (GetPreserveSpace())
1157   Записывает в Text значение MoveTemp(InText)
1159 Иначе
1163   Цикл с условием — while(InText.ReplaceInline(TEXT(" \n"), TEXT("\n"), ESearchCase::CaseSensitive))
1167   Цикл с условием — while(InText.ReplaceInline(TEXT("\n "), TEXT("\n"), ESearchCase::CaseSensitive))
1171   Вызывает InText.ReplaceCharInline(TCHAR('\t'), TCHAR(' '), ESearchCase::CaseSensitive)
1173   Вызывает InText.ReplaceCharInline(TCHAR('\n'), TCHAR(' '), ESearchCase::CaseSensitive)
1175   Цикл с условием — while(InText.ReplaceInline(TEXT("  "), TEXT(" "), ESearchCase::CaseSensitive))
1180   Записывает в Text значение MoveTemp(InText)
```

<a id="sym-448895"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1185 · function

```
void ElectraTTMLParser::FTTMLXML_ContentElement::RecalculateTimes(bool bRecursively)
```

AST · строки 1185–1196

```
1188 Вызывает Super::RecalculateTimes(false)
1189 Если (bRecursively)
1191   Перебор — for(auto &Child : Children)
1193     Вызывает Child->RecalculateTimes(bRecursively)
```

<a id="sym-448896"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::MergeChildren

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.cpp, строка 1198 · function

```
void ElectraTTMLParser::FTTMLXML_ContentElement::MergeChildren()
```

AST · строки 1198–1217

```
1202 Цикл — for(int32 i=1; i<Children.Num(); ++i)
1204   Если (Children[i]->GetType() == EType::AnonymousSpan && Children[i-1]->GetType() == EType::AnonymousSpan)
1206     Вызывает Children[i-1]->Text.Append(Children[i]->Text)
1207     Вызывает Children.RemoveAt(i)
1208     Операция — --i
1212 Если (Children.Num() == 1 && Children[0]->GetType() == EType::AnonymousSpan)
1214   Вызывает Text.Append(Children[0]->Text)
1215   Вызывает Children.Empty()
```

<a id="sym-448897"></a>

## ElectraTTMLParser::ITTMLParser::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 17 · prototype

```
TSharedPtr<ITTMLParser,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLParser::Create()
```

[Разбор связанной реализации](symbols-0449.md#sym-448840)

<a id="sym-448898"></a>

## ElectraTTMLParser::ITTMLParser::~ITTMLParser

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 19 · prototype

```
ElectraTTMLParser::ITTMLParser::~ITTMLParser()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448899"></a>

## ElectraTTMLParser::ITTMLParser::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 24 · prototype

```
const FString & ElectraTTMLParser::ITTMLParser::GetLastErrorMessage() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448900"></a>

## ElectraTTMLParser::ITTMLParser::ParseXMLDocument

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 31 · prototype

```
bool ElectraTTMLParser::ITTMLParser::ParseXMLDocument(const TArray<uint8> & InXMLDocumentData,const Electra::FParamDict & InOptions)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448901"></a>

## ElectraTTMLParser::ITTMLParser::BuildSubtitleList

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 48 · prototype

```
bool ElectraTTMLParser::ITTMLParser::BuildSubtitleList(const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448902"></a>

## ElectraTTMLParser::ITTMLParser::GetSubtitleHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLParser.h, строка 56 · prototype

```
TSharedPtr<ITTMLSubtitleHandler,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLParser::GetSubtitleHandler()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448903"></a>

## ElectraTTMLParser::ITTMLSubtitleHandler::~ITTMLSubtitleHandler

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleHandler.h, строка 16 · prototype

```
ElectraTTMLParser::ITTMLSubtitleHandler::~ITTMLSubtitleHandler()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448904"></a>

## ElectraTTMLParser::ITTMLSubtitleHandler::ClearActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleHandler.h, строка 27 · prototype

```
void ElectraTTMLParser::ITTMLSubtitleHandler::ClearActiveRange()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448905"></a>

## ElectraTTMLParser::ITTMLSubtitleHandler::UpdateActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleHandler.h, строка 30 · prototype

```
bool ElectraTTMLParser::ITTMLSubtitleHandler::UpdateActiveRange(const Electra::FTimeRange & InRange)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448906"></a>

## ElectraTTMLParser::ITTMLSubtitleHandler::GetActiveSubtitles

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleHandler.h, строка 33 · prototype

```
void ElectraTTMLParser::ITTMLSubtitleHandler::GetActiveSubtitles(TArray<FActiveSubtitle> & OutSubtitles) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448907"></a>

## ElectraTTMLParser::FTTMLSubtitleList::~FTTMLSubtitleList

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 21 · prototype

```
ElectraTTMLParser::FTTMLSubtitleList::~FTTMLSubtitleList()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448908"></a>

## ElectraTTMLParser::FTTMLSubtitleList::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 26 · function

```
const FString & ElectraTTMLParser::FTTMLSubtitleList::GetLastErrorMessage() const
```

Границы Ctags · строки 26–27

```
27 Возвращает LastErrorMessage
```

<a id="sym-448909"></a>

## ElectraTTMLParser::FTTMLSubtitleList::CreateFrom

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 28 · prototype

```
bool ElectraTTMLParser::FTTMLSubtitleList::CreateFrom(TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> InTTMLTT,const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0449.md#sym-448915)

<a id="sym-448910"></a>

## ElectraTTMLParser::FTTMLSubtitleList::ClearActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 34 · prototype

```
void ElectraTTMLParser::FTTMLSubtitleList::ClearActiveRange()
```

[Разбор связанной реализации](symbols-0449.md#sym-448918)

Комментарий исходника

```
--------------------------------------
Methods from ITTMLSubtitleHandler
```

<a id="sym-448911"></a>

## ElectraTTMLParser::FTTMLSubtitleList::UpdateActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 35 · prototype

```
bool ElectraTTMLParser::FTTMLSubtitleList::UpdateActiveRange(const Electra::FTimeRange & InRange)
```

[Разбор связанной реализации](symbols-0449.md#sym-448919)

<a id="sym-448912"></a>

## ElectraTTMLParser::FTTMLSubtitleList::GetActiveSubtitles

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 36 · prototype

```
void ElectraTTMLParser::FTTMLSubtitleList::GetActiveSubtitles(TArray<FActiveSubtitle> & OutSubtitles) const
```

[Разбор связанной реализации](symbols-0449.md#sym-448920)

<a id="sym-448913"></a>

## ElectraTTMLParser::FTTMLSubtitleList::BuildActiveSubtitleFrom

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 46 · prototype

```
void ElectraTTMLParser::FTTMLSubtitleList::BuildActiveSubtitleFrom(TArray<FPartialSubtitle> & OutPartial,Electra::FTimeValue & OutValidUntil,const TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe> & Element,const Electra::FTimeValue & AtTime)
```

[Разбор связанной реализации](symbols-0449.md#sym-448917)

<a id="sym-448914"></a>

## ElectraTTMLParser::ITTMLSubtitleList::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 66 · function

```
TSharedPtr<ITTMLSubtitleList,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLSubtitleList::Create()
```

AST · строки 66–69

```
68 Возвращает MakeShared<FTTMLSubtitleList, ESPMode::ThreadSafe>()
```

<a id="sym-448915"></a>

## ElectraTTMLParser::FTTMLSubtitleList::CreateFrom

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 73 · function

```
bool ElectraTTMLParser::FTTMLSubtitleList::CreateFrom(TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> InTTMLTT,const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

AST · строки 73–114

```
75 Вызывает ClearActiveRange()
77 Если (!InTTMLTT.IsValid() || InTTMLTT->GetType() != ITTMLXMLElement::EType::TT)
79   Записывает в LastErrorMessage значение TEXT("No valid document or not a TT element")
80   Возвращает false
83 Объявляет — FTTMLXML_TTElement* TTMLTT = static_cast<FTTMLXML_TTElement*>(InTTMLTT.Get());
84 Если (!TTMLTT->GetBody().IsValid())
86   Записывает в LastErrorMessage значение TEXT("Document has no <body> element")
87   Возвращает false
90 Записывает в bSendEmptySubtitleDuringGaps значение InOptions.GetValue(OptionKeys::SendEmptySubtitleDuringGaps).SafeGetBool()
93 Вызывает TTMLTT->SetBegin(InDocumentStartTime)
94 Вызывает TTMLTT->SetDuration(InDocumentDuration)
95 Вызывает TTMLTT->SetEnd(InDocumentStartTime + InDocumentDuration)
97 Вызывает TTMLTT->GetBody()->RecalculateTimes(true)
102 Объявляет — TArray<TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>> ContentElements;
103 Вызывает TTMLTT->GetBody()->CollectContentElementRoots(ContentElements, true)
106 Вызывает ContentElements.StableSort([](const TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>& e1, const TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>& e2) { return e1->GetBegin() < e2->GetBegin(); })
112 Записывает в Elements значение MoveTemp(ContentElements)
113 Возвращает true
```

<a id="sym-448916"></a>

## ElectraTTMLParser::FTTMLSubtitleList::CreateFrom::__anon77097bf50102

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 107 · function

```
ElectraTTMLParser::FTTMLSubtitleList::CreateFrom::__anon77097bf50102(const TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>& e1, const TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>& e2)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает e1->GetBegin() < e2->GetBegin()
```

<a id="sym-448917"></a>

## ElectraTTMLParser::FTTMLSubtitleList::BuildActiveSubtitleFrom

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 119 · function

```
void ElectraTTMLParser::FTTMLSubtitleList::BuildActiveSubtitleFrom(TArray<FPartialSubtitle> & OutPartial,Electra::FTimeValue & OutValidUntil,const TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe> & Element,const Electra::FTimeValue & AtTime)
```

AST · строки 119–149

```
122 Если (Element->GetText().Len())
124   Объявляет — FPartialSubtitle Subtitle;
125   Записывает в Subtitle.Text значение Element->GetText()
126   Записывает в Subtitle.bPreserveSpace значение Element->GetPreserveSpace()
127   Записывает в Subtitle.TimeRange значение Element->GetRange()
128   Вызывает OutPartial.Emplace(MoveTemp(Subtitle))
131 Если (!OutValidUntil.IsValid() || OutValidUntil > Element->GetRange().End)
133   Записывает в OutValidUntil значение Element->GetRange().End
136 Объявляет — const TArray<TSharedPtr<FTTMLXML_ContentElement, ESPMode::ThreadSafe>>& Children = Element->GetChildren();
137 Перебор — for(auto& Child : Children)
139   Если (Child->GetRange().Contains(AtTime))
141     Вызывает BuildActiveSubtitleFrom(OutPartial, OutValidUntil, Child, AtTime)
144   Иначе
144     Если (Child->GetRange().Start > AtTime & Child->GetRange().Start < OutValidUntil)
146       Записывает в OutValidUntil значение Child->GetRange().Start
```

<a id="sym-448918"></a>

## ElectraTTMLParser::FTTMLSubtitleList::ClearActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 152 · function

```
void ElectraTTMLParser::FTTMLSubtitleList::ClearActiveRange()
```

AST · строки 152–162

```
154 Вызывает ActiveElements.Empty()
155 Вызывает MostRecentActivatedStartTime.SetToInvalid()
156 Вызывает NextElementStartTime.SetToInvalid()
158 Вызывает ActiveSubtitles.Empty()
159 Вызывает ActiveSubtitlesValidUntil.SetToInvalid()
160 Записывает в ActiveSubtitleFirstElementIndex значение 0
161 Записывает в bSentActiveSubtitle значение false
```

<a id="sym-448919"></a>

## ElectraTTMLParser::FTTMLSubtitleList::UpdateActiveRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 164 · function

```
bool ElectraTTMLParser::FTTMLSubtitleList::UpdateActiveRange(const Electra::FTimeRange & InRange)
```

AST · строки 164–338

```
167 Если (Elements.Num() == 0)
169   Возвращает false
172 Объявляет — bool bIsDirty = false;
175 Цикл — for(int32 i=0; i<ActiveElements.Num(); ++i)
177   Если (!ActiveElements[i]->GetRange().Overlaps(InRange))
179     Записывает в bIsDirty значение true
180     Вызывает ActiveElements.RemoveAt(i)
181     Если (--i>=0 && ActiveElements[i]->GetBegin() > MostRecentActivatedStartTime)
183       Записывает в MostRecentActivatedStartTime значение ActiveElements[i]->GetBegin()
188 Объявляет — int32 NextActiveIndex;
189 Объявляет — bool bIsFirstNew = true;
190 Цикл — for(NextActiveIndex=ActiveSubtitleFirstElementIndex; NextActiveIndex<Elements.Num(); ++NextActiveIndex)
192   Если (Elements[NextActiveIndex]->GetRange().Overlaps(InRange))
194     Если (bIsFirstNew)
196       Записывает в bIsFirstNew значение false
197       Записывает в MostRecentActivatedStartTime значение Elements[NextActiveIndex]->GetBegin()
199     Если (!ActiveElements.Contains(Elements[NextActiveIndex]))
201       Вызывает ActiveElements.Emplace(Elements[NextActiveIndex])
202       Записывает в bIsDirty значение true
205   Иначе
205     Если (Elements[NextActiveIndex]->GetBegin() > InRange.End)
207       Записывает в NextElementStartTime значение Elements[NextActiveIndex]->GetBegin()
208       Выходит из ближайшего цикла или switch — break;
211 Записывает в ActiveSubtitleFirstElementIndex значение NextActiveIndex
212 Если (NextActiveIndex == Elements.Num())
214   Вызывает NextElementStartTime.SetToInvalid()
220 Если (!bIsDirty && ActiveSubtitlesValidUntil.IsValid() && InRange.End <= ActiveSubtitlesValidUntil)
222   Возвращает false
226 Если (ActiveElements.Num())
228   Объявляет — TArray<FActiveSubtitle> NewActiveSubtitles;
229   Объявляет — Electra::FTimeValue SmallestValidUntil;
230   Перебор — for(auto& Active : ActiveElements)
232     Объявляет — Electra::FTimeValue ValidUntil;
233     Объявляет — TArray<FPartialSubtitle> Partials;
234     Вызывает BuildActiveSubtitleFrom(Partials, ValidUntil, Active, InRange.End)
235     Если (Partials.Num())
237       Объявляет — FActiveSubtitle Subtitle;
238       Записывает в Subtitle.TimeRange.Start значение MostRecentActivatedStartTime
239       Записывает в Subtitle.TimeRange.End значение ValidUntil
240       Если (NextElementStartTime.IsValid() && NextElementStartTime < ValidUntil)
242         Записывает в Subtitle.TimeRange.End значение NextElementStartTime
246       Цикл — for(int32 i=0; i<Partials.Num(); ++i)
248         Если (i == 0)
250           Вызывает Subtitle.Text.Append(Partials[i].Text)
252         Иначе
255           Если (Partials[i].bPreserveSpace && Partials[i-1].bPreserveSpace)
257             Вызывает Subtitle.Text.Append(Partials[i].Text)
260           Иначе
260             Если (Partials[i].bPreserveSpace && !Partials[i-1].bPreserveSpace)
263               Если (Partials[i].Text.Len() && Partials[i].Text[0] == TCHAR(' ') && Subtitle.Text.Len() && Subtitle.Text[Subtitle.Text.Len() - 1] == TCHAR(' '))
266                 Вызывает Subtitle.Text.TrimEndInline()
268               Вызывает Subtitle.Text.Append(Partials[i].Text)
271             Иначе
271               Если (!Partials[i].bPreserveSpace && Partials[i-1].bPreserveSpace)
273                 Вызывает Subtitle.Text.Append(Partials[i].Text.TrimStart())
276               Иначе
278                 Объявляет — bool bHasSpace = (Partials[i].Text.Len() && Partials[i].Text[0] == TCHAR(' ')) || (Subtitle.Text.Len() && Subtitle.Text[Subtitle.Text.Len() - 1] == TCHAR(' '));
279                 Вызывает Subtitle.Text.TrimEndInline()
280                 Если (bHasSpace)
282                   Вызывает Subtitle.Text.AppendChar(TCHAR(' '))
284                 Вызывает Subtitle.Text.Append(Partials[i].Text.TrimStart())
288       Если (!Partials[0].bPreserveSpace)
290         Вызывает Subtitle.Text.TrimStartInline()
292       Если (!Partials.Last().bPreserveSpace)
294         Вызывает Subtitle.Text.TrimEndInline()
297       Вызывает NewActiveSubtitles.Emplace(MoveTemp(Subtitle))
300     Если (!SmallestValidUntil.IsValid() || ValidUntil < SmallestValidUntil)
302       Записывает в SmallestValidUntil значение ValidUntil
305   Записывает в ActiveSubtitlesValidUntil значение SmallestValidUntil
306   Записывает в ActiveSubtitles значение MoveTemp(NewActiveSubtitles)
307   Записывает в bSentActiveSubtitle значение true
308   Возвращает true
310 Иначе
312   Если (bSendEmptySubtitleDuringGaps && bSentActiveSubtitle)
314     Записывает в bSentActiveSubtitle значение false
316     Объявляет — FActiveSubtitle EmptySubtitle;
317     Записывает в EmptySubtitle.bIsEmptyGap значение true
318     Записывает в EmptySubtitle.TimeRange.Start значение ActiveSubtitlesValidUntil.IsValid() ? ActiveSubtitlesValidUntil : InRange.Start
319     Записывает в EmptySubtitle.TimeRange.End значение NextElementStartTime.IsValid() ? NextElementStartTime : EmptySubtitle.TimeRange.Start + Electra::FTimeValue(0.1)
321     Объявляет — Electra::FTimeValue Dur = EmptySubtitle.TimeRange.End - EmptySubtitle.TimeRange.Start;
322     Если (Dur.GetAsSeconds() > 1.0 || Dur < Electra::FTimeValue::GetZero())
324       Записывает в EmptySubtitle.TimeRange.End значение EmptySubtitle.TimeRange.Start + Electra::FTimeValue(1.0)
326     Вызывает ActiveSubtitles.Empty()
327     Вызывает ActiveSubtitles.Emplace(MoveTemp(EmptySubtitle))
328     Вызывает ActiveSubtitlesValidUntil.SetToInvalid()
329     Возвращает true
331   Иначе
333     Вызывает ActiveSubtitles.Empty()
334     Вызывает ActiveSubtitlesValidUntil.SetToInvalid()
335     Возвращает false
```

<a id="sym-448920"></a>

## ElectraTTMLParser::FTTMLSubtitleList::GetActiveSubtitles

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.cpp, строка 340 · function

```
void ElectraTTMLParser::FTTMLSubtitleList::GetActiveSubtitles(TArray<FActiveSubtitle> & OutSubtitles) const
```

Выполняет присваивание OutSubtitles из ActiveSubtitles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в OutSubtitles значение ActiveSubtitles
```

<a id="sym-448921"></a>

## ElectraTTMLParser::ITTMLSubtitleList::Create

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.h, строка 18 · prototype

```
TSharedPtr<ITTMLSubtitleList,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLSubtitleList::Create()
```

[Разбор связанной реализации](symbols-0449.md#sym-448914)

<a id="sym-448922"></a>

## ElectraTTMLParser::ITTMLSubtitleList::~ITTMLSubtitleList

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.h, строка 20 · prototype

```
ElectraTTMLParser::ITTMLSubtitleList::~ITTMLSubtitleList()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448923"></a>

## ElectraTTMLParser::ITTMLSubtitleList::GetLastErrorMessage

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.h, строка 21 · prototype

```
const FString & ElectraTTMLParser::ITTMLSubtitleList::GetLastErrorMessage() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448924"></a>

## ElectraTTMLParser::ITTMLSubtitleList::CreateFrom

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLSubtitleList.h, строка 23 · prototype

```
bool ElectraTTMLParser::ITTMLSubtitleList::CreateFrom(TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> InTTMLTT,const Electra::FTimeValue & InDocumentStartTime,const Electra::FTimeValue & InDocumentDuration,const Electra::FParamDict & InOptions)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-448925"></a>

## ElectraTTMLParser::FXmlAttribute::GetName

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 16 · function

```
const FString & ElectraTTMLParser::FXmlAttribute::GetName() const
```

Границы Ctags · строки 16–16

```
16 Возвращает Name
```

<a id="sym-448926"></a>

## ElectraTTMLParser::FXmlAttribute::GetValue

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 17 · function

```
const FString & ElectraTTMLParser::FXmlAttribute::GetValue() const
```

Границы Ctags · строки 17–17

```
17 Возвращает Value
```

<a id="sym-448927"></a>

## ElectraTTMLParser::FXmlAttribute::GetNamespace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 18 · function

```
const FString & ElectraTTMLParser::FXmlAttribute::GetNamespace() const
```

Границы Ctags · строки 18–18

```
18 Возвращает Namespace
```

<a id="sym-448928"></a>

## ElectraTTMLParser::FXmlAttribute::GetFullName

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 20 · function

```
FString ElectraTTMLParser::FXmlAttribute::GetFullName() const
```

AST · строки 20–27

```
22 Если (Namespace.Len())
24   Возвращает FString::Printf(TEXT("%s:%s"), *Namespace, *Name)
26 Возвращает Name
```

<a id="sym-448929"></a>

## ElectraTTMLParser::FXmlAttribute::GetValueNoWS

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 29 · function

```
FString ElectraTTMLParser::FXmlAttribute::GetValueNoWS() const
```

Возвращает результат Value.TrimStartAndEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Value.TrimStartAndEnd()
```

<a id="sym-448930"></a>

## ElectraTTMLParser::FTTMLTimeContainer::GetTimeType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 50 · function

```
ETimeType ElectraTTMLParser::FTTMLTimeContainer::GetTimeType() const
```

AST · строки 50–51

```
51 Возвращает TimeType
```

<a id="sym-448931"></a>

## ElectraTTMLParser::FTTMLTimeContainer::GetRange

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 53 · function

```
Electra::FTimeRange ElectraTTMLParser::FTTMLTimeContainer::GetRange() const
```

AST · строки 53–54

```
54 Возвращает Range
```

<a id="sym-448932"></a>

## ElectraTTMLParser::FTTMLTimeContainer::GetBegin

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 56 · function

```
Electra::FTimeValue ElectraTTMLParser::FTTMLTimeContainer::GetBegin() const
```

AST · строки 56–57

```
57 Возвращает Range.Start
```

<a id="sym-448933"></a>

## ElectraTTMLParser::FTTMLTimeContainer::SetBegin

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 58 · function

```
void ElectraTTMLParser::FTTMLTimeContainer::SetBegin(const Electra::FTimeValue & InBegin)
```

Выполняет присваивание Range.Start из InBegin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–59

```
59 Записывает в Range.Start значение InBegin
```

<a id="sym-448934"></a>

## ElectraTTMLParser::FTTMLTimeContainer::GetEnd

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 61 · function

```
Electra::FTimeValue ElectraTTMLParser::FTTMLTimeContainer::GetEnd() const
```

AST · строки 61–62

```
62 Возвращает Range.End
```

<a id="sym-448935"></a>

## ElectraTTMLParser::FTTMLTimeContainer::SetEnd

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 63 · function

```
void ElectraTTMLParser::FTTMLTimeContainer::SetEnd(const Electra::FTimeValue & InEnd)
```

Выполняет присваивание Range.End из InEnd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–64

```
64 Записывает в Range.End значение InEnd
```

<a id="sym-448936"></a>

## ElectraTTMLParser::FTTMLTimeContainer::GetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 66 · function

```
Electra::FTimeValue ElectraTTMLParser::FTTMLTimeContainer::GetDuration() const
```

AST · строки 66–67

```
67 Возвращает Duration
```

<a id="sym-448937"></a>

## ElectraTTMLParser::FTTMLTimeContainer::SetDuration

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 68 · function

```
void ElectraTTMLParser::FTTMLTimeContainer::SetDuration(const Electra::FTimeValue & InDuration)
```

Выполняет присваивание Duration из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–69

```
69 Записывает в Duration значение InDuration
```

<a id="sym-448938"></a>

## ElectraTTMLParser::FTTMLTimeContainer::ProcessTimeAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 71 · prototype

```
bool ElectraTTMLParser::FTTMLTimeContainer::ProcessTimeAttributes(TArray<FXmlAttribute> & OutAttributes,ITTMLXMLElement * Element,FTTMLParser * Parser,const TArray<FXmlAttribute> & InAttributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448863)

<a id="sym-448939"></a>

## ElectraTTMLParser::FTTMLTimeContainer::RecalculateTimesFromParent

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 73 · prototype

```
void ElectraTTMLParser::FTTMLTimeContainer::RecalculateTimesFromParent(FTTMLTimeContainer * InParent)
```

[Разбор связанной реализации](symbols-0449.md#sym-448865)

<a id="sym-448940"></a>

## ElectraTTMLParser::FTTMLTimeContainer::SetTimeContainerType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 76 · prototype

```
bool ElectraTTMLParser::FTTMLTimeContainer::SetTimeContainerType(FTTMLParser * Parser,const FString & InTimeContainerType)
```

[Разбор связанной реализации](symbols-0449.md#sym-448864)

<a id="sym-448941"></a>

## ElectraTTMLParser::ITTMLXMLElement::ITTMLXMLElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 103 · function

```
ElectraTTMLParser::ITTMLXMLElement::ITTMLXMLElement(const FString & InName,EType InType)
```

AST · строки 103–105

```
104 Инициализирует — : Name(InName), Type(InType)
105 Пустое тело функции.
```

<a id="sym-448942"></a>

## ElectraTTMLParser::ITTMLXMLElement::~ITTMLXMLElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 106 · prototype

```
ElectraTTMLParser::ITTMLXMLElement::~ITTMLXMLElement()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448943"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetType

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 108 · prototype

```
EType ElectraTTMLParser::ITTMLXMLElement::GetType() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448866)

<a id="sym-448944"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetParentElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 109 · prototype

```
void ElectraTTMLParser::ITTMLXMLElement::SetParentElement(const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & InParentElement)
```

[Разбор связанной реализации](symbols-0449.md#sym-448867)

<a id="sym-448945"></a>

## ElectraTTMLParser::ITTMLXMLElement::PushAndProcessNewElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 110 · prototype

```
bool ElectraTTMLParser::ITTMLXMLElement::PushAndProcessNewElement(FTTMLParser * Parser,const TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> & Element,const TArray<FXmlAttribute> & Attributes,int32 InLineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448868)

<a id="sym-448946"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetError

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 111 · prototype

```
bool ElectraTTMLParser::ITTMLXMLElement::SetError(FTTMLParser * Parser,FString ErrorMsg)
```

[Разбор связанной реализации](symbols-0449.md#sym-448869)

<a id="sym-448947"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetName

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 112 · prototype

```
const FString & ElectraTTMLParser::ITTMLXMLElement::GetName() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448870)

<a id="sym-448948"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 113 · prototype

```
void ElectraTTMLParser::ITTMLXMLElement::SetData(const FString & InData)
```

[Разбор связанной реализации](symbols-0449.md#sym-448871)

<a id="sym-448949"></a>

## ElectraTTMLParser::ITTMLXMLElement::AppendData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 114 · prototype

```
void ElectraTTMLParser::ITTMLXMLElement::AppendData(const FString & InData)
```

[Разбор связанной реализации](symbols-0449.md#sym-448872)

<a id="sym-448950"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetData

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 115 · prototype

```
const FString & ElectraTTMLParser::ITTMLXMLElement::GetData() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448873)

<a id="sym-448951"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetLineNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 116 · prototype

```
void ElectraTTMLParser::ITTMLXMLElement::SetLineNumber(int32 InLineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448874)

<a id="sym-448952"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetLineNumber

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 117 · prototype

```
int32 ElectraTTMLParser::ITTMLXMLElement::GetLineNumber() const
```

[Разбор связанной реализации](symbols-0449.md#sym-448875)

<a id="sym-448953"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetParentElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 118 · function

```
TSharedPtr<ITTMLXMLElement,ESPMode::ThreadSafe> ElectraTTMLParser::ITTMLXMLElement::GetParentElement() const
```

Возвращает результат ParentElement.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–119

```
119 Возвращает ParentElement.Pin()
```

<a id="sym-448954"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetPreserveSpace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 120 · function

```
bool ElectraTTMLParser::ITTMLXMLElement::GetPreserveSpace() const
```

AST · строки 120–121

```
121 Возвращает bPreserveSpace
```

<a id="sym-448955"></a>

## ElectraTTMLParser::ITTMLXMLElement::SetPreserveSpace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 122 · function

```
void ElectraTTMLParser::ITTMLXMLElement::SetPreserveSpace(bool bInPreserveSpace)
```

Выполняет присваивание bPreserveSpace из bInPreserveSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–123

```
123 Записывает в bPreserveSpace значение bInPreserveSpace
```

<a id="sym-448956"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 125 · prototype

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448876)

<a id="sym-448957"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 126 · prototype

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448877)

<a id="sym-448958"></a>

## ElectraTTMLParser::ITTMLXMLElement::ProcessClose

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 127 · prototype

```
bool ElectraTTMLParser::ITTMLXMLElement::ProcessClose(FTTMLParser * Parser,const FString & ElementName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448878)

<a id="sym-448959"></a>

## ElectraTTMLParser::ITTMLXMLElement::GetTimeContainer

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 129 · function

```
FTTMLTimeContainer * ElectraTTMLParser::ITTMLXMLElement::GetTimeContainer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 129–130

```
130 Возвращает nullptr
```

<a id="sym-448960"></a>

## ElectraTTMLParser::ITTMLXMLElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 131 · prototype

```
void ElectraTTMLParser::ITTMLXMLElement::RecalculateTimes(bool bRecursively)
```

[Разбор связанной реализации](symbols-0449.md#sym-448879)

<a id="sym-448961"></a>

## ElectraTTMLParser::FTTMLXML_OtherElement::FTTMLXML_OtherElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 150 · function

```
ElectraTTMLParser::FTTMLXML_OtherElement::FTTMLXML_OtherElement(const FString & InName,EType InType=EType::Other)
```

AST · строки 150–150

```
150 Инициализирует — : Super(InName, InType)
150 Пустое тело функции.
```

<a id="sym-448962"></a>

## ElectraTTMLParser::FTTMLXML_OtherElement::~FTTMLXML_OtherElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 151 · prototype

```
ElectraTTMLParser::FTTMLXML_OtherElement::~FTTMLXML_OtherElement()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448963"></a>

## ElectraTTMLParser::FTTMLXML_HeadElement::FTTMLXML_HeadElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 159 · function

```
ElectraTTMLParser::FTTMLXML_HeadElement::FTTMLXML_HeadElement(const FString & InName,EType InType=EType::Head)
```

AST · строки 159–159

```
159 Инициализирует — : Super(InName, InType)
159 Пустое тело функции.
```

<a id="sym-448964"></a>

## ElectraTTMLParser::FTTMLXML_HeadElement::~FTTMLXML_HeadElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 160 · prototype

```
ElectraTTMLParser::FTTMLXML_HeadElement::~FTTMLXML_HeadElement()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448965"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::FTTMLXML_ContentElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 170 · function

```
ElectraTTMLParser::FTTMLXML_ContentElement::FTTMLXML_ContentElement(const FString & InName,EType InType=EType::Other)
```

AST · строки 170–170

```
170 Инициализирует — : Super(InName, InType)
170 Пустое тело функции.
```

<a id="sym-448966"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::~FTTMLXML_ContentElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 171 · prototype

```
ElectraTTMLParser::FTTMLXML_ContentElement::~FTTMLXML_ContentElement()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448967"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 172 · prototype

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448891)

<a id="sym-448968"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 173 · prototype

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448892)

<a id="sym-448969"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::ProcessClose

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 174 · prototype

```
bool ElectraTTMLParser::FTTMLXML_ContentElement::ProcessClose(FTTMLParser * Parser,const FString & ElementName)
```

[Разбор связанной реализации](symbols-0449.md#sym-448893)

<a id="sym-448970"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::GetTimeContainer

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 176 · function

```
FTTMLTimeContainer * ElectraTTMLParser::FTTMLXML_ContentElement::GetTimeContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 176–177

```
177 Возвращает this
```

<a id="sym-448971"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 178 · prototype

```
void ElectraTTMLParser::FTTMLXML_ContentElement::RecalculateTimes(bool bRecursively)
```

[Разбор связанной реализации](symbols-0449.md#sym-448895)

<a id="sym-448972"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::SetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 180 · prototype

```
void ElectraTTMLParser::FTTMLXML_ContentElement::SetText(FString InText)
```

[Разбор связанной реализации](symbols-0449.md#sym-448894)

<a id="sym-448973"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::GetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 181 · function

```
const FString & ElectraTTMLParser::FTTMLXML_ContentElement::GetText() const
```

Границы Ctags · строки 181–182

```
182 Возвращает Text
```

<a id="sym-448974"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::GetChildren

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 184 · function

```
const TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & ElectraTTMLParser::FTTMLXML_ContentElement::GetChildren() const
```

Границы Ctags · строки 184–185

```
185 Возвращает Children
```

<a id="sym-448975"></a>

## ElectraTTMLParser::FTTMLXML_ContentElement::MergeChildren

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 188 · prototype

```
void ElectraTTMLParser::FTTMLXML_ContentElement::MergeChildren()
```

[Разбор связанной реализации](symbols-0449.md#sym-448896)

<a id="sym-448976"></a>

## ElectraTTMLParser::FTTMLXML_BR_Element::FTTMLXML_BR_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 198 · function

```
ElectraTTMLParser::FTTMLXML_BR_Element::FTTMLXML_BR_Element(const FString & InName,EType InType=EType::Br)
```

AST · строки 198–198

```
198 Инициализирует — : Super(InName, InType)
198 Пустое тело функции.
```

<a id="sym-448977"></a>

## ElectraTTMLParser::FTTMLXML_BR_Element::~FTTMLXML_BR_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 199 · prototype

```
ElectraTTMLParser::FTTMLXML_BR_Element::~FTTMLXML_BR_Element()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448978"></a>

## ElectraTTMLParser::FTTMLXML_BR_Element::GetText

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 200 · function

```
const FString & ElectraTTMLParser::FTTMLXML_BR_Element::GetText() const
```

Границы Ctags · строки 200–201

```
201 Объявляет — static FString LineFeed(TEXT("\n"));
201 Возвращает LineFeed
```

<a id="sym-448979"></a>

## ElectraTTMLParser::FTTMLXML_BR_Element::GetPreserveSpace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 202 · function

```
bool ElectraTTMLParser::FTTMLXML_BR_Element::GetPreserveSpace() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–203

```
203 Возвращает true
```

<a id="sym-448980"></a>

## ElectraTTMLParser::FTTMLXML_BR_Element::SetPreserveSpace

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 204 · function

```
void ElectraTTMLParser::FTTMLXML_BR_Element::SetPreserveSpace(bool bInPreserveSpace)
```

AST · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-448981"></a>

## ElectraTTMLParser::FTTMLXML_Span_Element::FTTMLXML_Span_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 213 · function

```
ElectraTTMLParser::FTTMLXML_Span_Element::FTTMLXML_Span_Element(const FString & InName,EType InType=EType::Span)
```

AST · строки 213–213

```
213 Инициализирует — : Super(InName, InType)
213 Пустое тело функции.
```

<a id="sym-448982"></a>

## ElectraTTMLParser::FTTMLXML_Span_Element::~FTTMLXML_Span_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 214 · prototype

```
ElectraTTMLParser::FTTMLXML_Span_Element::~FTTMLXML_Span_Element()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448983"></a>

## ElectraTTMLParser::FTTMLXML_P_Element::FTTMLXML_P_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 222 · function

```
ElectraTTMLParser::FTTMLXML_P_Element::FTTMLXML_P_Element(const FString & InName,EType InType=EType::P)
```

AST · строки 222–222

```
222 Инициализирует — : Super(InName, InType)
222 Пустое тело функции.
```

<a id="sym-448984"></a>

## ElectraTTMLParser::FTTMLXML_P_Element::~FTTMLXML_P_Element

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 223 · prototype

```
ElectraTTMLParser::FTTMLXML_P_Element::~FTTMLXML_P_Element()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448985"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::FTTMLXML_DivElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 231 · function

```
ElectraTTMLParser::FTTMLXML_DivElement::FTTMLXML_DivElement(const FString & InName,EType InType=EType::Div)
```

AST · строки 231–231

```
231 Инициализирует — : Super(InName, InType)
231 Пустое тело функции.
```

<a id="sym-448986"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::~FTTMLXML_DivElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 232 · prototype

```
ElectraTTMLParser::FTTMLXML_DivElement::~FTTMLXML_DivElement()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448987"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 233 · prototype

```
bool ElectraTTMLParser::FTTMLXML_DivElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448887)

<a id="sym-448988"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 234 · prototype

```
bool ElectraTTMLParser::FTTMLXML_DivElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448888)

<a id="sym-448989"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::GetTimeContainer

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 236 · function

```
FTTMLTimeContainer * ElectraTTMLParser::FTTMLXML_DivElement::GetTimeContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 236–237

```
237 Возвращает this
```

<a id="sym-448990"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 238 · prototype

```
void ElectraTTMLParser::FTTMLXML_DivElement::RecalculateTimes(bool bRecursively)
```

[Разбор связанной реализации](symbols-0449.md#sym-448889)

<a id="sym-448991"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::GetContentElements

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 240 · function

```
const TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & ElectraTTMLParser::FTTMLXML_DivElement::GetContentElements() const
```

Границы Ctags · строки 240–241

```
241 Возвращает ContentElements
```

<a id="sym-448992"></a>

## ElectraTTMLParser::FTTMLXML_DivElement::CollectContentElementRoots

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 243 · prototype

```
void ElectraTTMLParser::FTTMLXML_DivElement::CollectContentElementRoots(TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & OutContentElements,bool bWithPositiveDurationOnly)
```

[Разбор связанной реализации](symbols-0449.md#sym-448890)

<a id="sym-448993"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::FTTMLXML_BodyElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 254 · function

```
ElectraTTMLParser::FTTMLXML_BodyElement::FTTMLXML_BodyElement(const FString & InName,EType InType=EType::Body)
```

AST · строки 254–254

```
254 Инициализирует — : Super(InName, InType)
254 Пустое тело функции.
```

<a id="sym-448994"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::~FTTMLXML_BodyElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 255 · prototype

```
ElectraTTMLParser::FTTMLXML_BodyElement::~FTTMLXML_BodyElement()
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448995"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::ProcessElement

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 256 · prototype

```
bool ElectraTTMLParser::FTTMLXML_BodyElement::ProcessElement(FTTMLParser * Parser,const FString & ElementName,const TArray<FXmlAttribute> & Attributes,int32 LineNumber)
```

[Разбор связанной реализации](symbols-0449.md#sym-448883)

<a id="sym-448996"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::ProcessAttributes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 257 · prototype

```
bool ElectraTTMLParser::FTTMLXML_BodyElement::ProcessAttributes(FTTMLParser * Parser,const TArray<FXmlAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0449.md#sym-448884)

<a id="sym-448997"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::GetTimeContainer

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 259 · function

```
FTTMLTimeContainer * ElectraTTMLParser::FTTMLXML_BodyElement::GetTimeContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 259–260

```
260 Возвращает this
```

<a id="sym-448998"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::RecalculateTimes

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 261 · prototype

```
void ElectraTTMLParser::FTTMLXML_BodyElement::RecalculateTimes(bool bRecursively)
```

[Разбор связанной реализации](symbols-0449.md#sym-448885)

<a id="sym-448999"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::GetDivs

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 263 · function

```
const TArray<TSharedPtr<FTTMLXML_DivElement,ESPMode::ThreadSafe>> & ElectraTTMLParser::FTTMLXML_BodyElement::GetDivs() const
```

Границы Ctags · строки 263–264

```
264 Возвращает Divs
```

<a id="sym-449000"></a>

## ElectraTTMLParser::FTTMLXML_BodyElement::CollectContentElementRoots

Plugins/Media/ElectraSubtitles/Source/ElectraSubtitles/Private/ttml/TTMLXMLElements.h, строка 267 · prototype

```
void ElectraTTMLParser::FTTMLXML_BodyElement::CollectContentElementRoots(TArray<TSharedPtr<FTTMLXML_ContentElement,ESPMode::ThreadSafe>> & OutContentElements,bool bWithPositiveDurationOnly)
```

[Разбор связанной реализации](symbols-0449.md#sym-448886)

