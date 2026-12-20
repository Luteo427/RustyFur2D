# Записи 822001–823000

[По модулям](README.md) · [Предыдущий том](symbols-0822.md) · [Следующий том](symbols-0824.md)

<a id="sym-822001"></a>

## Device::GetType

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 232 · function

```
DeviceType Device::GetType() const
```

AST · строки 232–232

```
232 Возвращает Type
```

<a id="sym-822002"></a>

## Device::GetMemUsed

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 233 · function

```
uint64 Device::GetMemUsed() const
```

AST · строки 233–233

```
233 Возвращает MemUsed
```

<a id="sym-822003"></a>

## Device::GetNumDeviceBuffersUsed

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 234 · function

```
uint64 Device::GetNumDeviceBuffersUsed() const
```

AST · строки 234–234

```
234 Возвращает Cache.GetCache().Num()
```

<a id="sym-822004"></a>

## Device::GetNumDeviceBuffersMax

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 235 · function

```
uint64 Device::GetNumDeviceBuffersMax() const
```

AST · строки 235–235

```
235 Возвращает Cache.GetCache().Max()
```

<a id="sym-822005"></a>

## Device::GetObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 237 · function

```
DeviceObserverSourcePtr Device::GetObserverSource() const
```

AST · строки 237–237

```
237 Возвращает ObserverSource
```

<a id="sym-822006"></a>

## Device::GetPreExecThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 238 · function

```
size_t Device::GetPreExecThreadId() const
```

AST · строки 238–238

```
238 Возвращает PreExecThreadId
```

<a id="sym-822007"></a>

## Device::GetExecThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 239 · function

```
size_t Device::GetExecThreadId() const
```

AST · строки 239–239

```
239 Возвращает ExecThreadId
```

<a id="sym-822008"></a>

## Device::GetPostExecThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 240 · function

```
size_t Device::GetPostExecThreadId() const
```

AST · строки 240–240

```
240 Возвращает PostExecThreadId
```

<a id="sym-822009"></a>

## Device::SplitToTiles_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 245 · prototype

```
UE_API AsyncDeviceBufferRef Device::SplitToTiles_Generic(const CombineSplitArgs & splitArgs)
```

[Разбор связанной реализации](symbols-0822.md#sym-821926)

Комментарий исходника

```

Static functions
```

<a id="sym-822010"></a>

## Device::E_ResourceUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Device.h, строка 250 · function

```
Event_ResourceUpdate & Device::E_ResourceUpdate()
```

Границы Ctags · строки 250–250

```
250 Возвращает ResourceUpdateEvent
```

<a id="sym-822011"></a>

## DeviceBuffer::DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 18 · function

```
DeviceBuffer::DeviceBuffer(Device * Dev,BufferDescriptor NewDesc,CHashPtr NewHash)
```

AST · строки 18–24

```
19 Инициализирует — : OwnerDevice(Dev) , Desc(NewDesc) , HashValue(NewHash)
23 Вызывает SetDeviceTransferChain(DefaultTransferChain)
```

<a id="sym-822012"></a>

## DeviceBuffer::DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 26 · function

```
DeviceBuffer::DeviceBuffer(Device * Dev,RawBufferPtr RawObj)
```

AST · строки 26–33

```
27 Инициализирует — : OwnerDevice(Dev) , Desc(RawObj->GetDescriptor()) , HashValue(RawObj->Hash()) , RawData(RawObj)
32 Вызывает SetDeviceTransferChain(DefaultTransferChain)
```

<a id="sym-822013"></a>

## DeviceBuffer::~DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 35 · function

```
DeviceBuffer::~DeviceBuffer()
```

AST · строки 35–39

```
37 Вызывает check(OwnerDevice != nullptr)
38 Записывает в RawData значение nullptr
```

<a id="sym-822014"></a>

## DeviceBuffer::CopyFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 41 · function

```
DeviceBuffer * DeviceBuffer::CopyFrom(DeviceBuffer * RHS)
```

AST · строки 41–46

```
44 Записывает в *this значение *RHS
45 Возвращает this
```

<a id="sym-822015"></a>

## DeviceBuffer::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 48 · function

```
bool DeviceBuffer::IsTransient() const
```

AST · строки 48–51

```
50 Возвращает Desc.bIsTransient
```

<a id="sym-822016"></a>

## DeviceBuffer::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 53 · function

```
DeviceBuffer * DeviceBuffer::Clone()
```

AST · строки 53–65

```
55 Объявляет — DeviceBuffer* Clone = nullptr;
56 Если (RawData)
57   Записывает в Clone значение CreateFromRaw(RawData)
58 Иначе
59   Записывает в Clone значение CreateFromDesc(Desc, HashValue)
61 Вызывает check(Clone)
62 Записывает в *Clone значение *this
64 Возвращает Clone
```

<a id="sym-822017"></a>

## DeviceBuffer::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 67 · function

```
void DeviceBuffer::Touch(uint64 BatchId)
```

AST · строки 67–73

```
69 Вызывает check(IsInGameThread())
71 Вызывает UpdateAccessInfo(BatchId)
72 Вызывает OwnerDevice->Touch(HashValue->Value())
```

<a id="sym-822018"></a>

## DeviceBuffer::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 75 · function

```
bool DeviceBuffer::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-822019"></a>

## DeviceBuffer::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 80 · function

```
bool DeviceBuffer::IsNull() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-822020"></a>

## DeviceBuffer::ReleaseNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 85 · function

```
void DeviceBuffer::ReleaseNative()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-822021"></a>

## DeviceBuffer::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 89 · function

```
AsyncBufferResultPtr DeviceBuffer::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 89–93

```
92 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822022"></a>

## DeviceBuffer::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 95 · function

```
AsyncRawBufferPtr DeviceBuffer::Raw()
```

AST · строки 95–130

```
97 Вызывает check(IsInGameThread())
99 Если (RawData)
100   Возвращает cti::make_ready_continuable(RawData)
102 Вызывает check(!IsNull())
103 Записывает в FetchingRaw значение true
105 Возвращает GetOwnerDevice()->Use() .then([this](int32) mutable { RawBufferPtr RawObj = Raw_Now(); check(RawObj); CHashPtr NewHash = RawObj->Hash(); /// Add to blobber NewHash = TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(NewHash); FetchingRaw = false; return PromiseUtil::OnGameThread(); }) .then([this]() { CHashPtr NewHash = Raw_Now()->Hash(); /// Update the NewHash check(NewHash && NewHash->IsFinal()); SetHash(NewHash); return RawData; })
```

<a id="sym-822023"></a>

## DeviceBuffer::Raw::__anon7696038a0102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 107 · function

```
DeviceBuffer::Raw::__anon7696038a0102(int32)
```

Лямбда AST · строки 107–119

```
106 Захват лямбды — [this]
108 Объявляет — RawBufferPtr RawObj = Raw_Now();
109 Вызывает check(RawObj)
111 Объявляет — CHashPtr NewHash = RawObj->Hash();
114 Записывает в NewHash значение TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(NewHash)
115 Записывает в FetchingRaw значение false
117 Возвращает PromiseUtil::OnGameThread()
```

<a id="sym-822024"></a>

## DeviceBuffer::Raw::__anon7696038a0202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 121 · function

```
DeviceBuffer::Raw::__anon7696038a0202()
```

Лямбда AST · строки 121–129

```
120 Захват лямбды — [this]
122 Объявляет — CHashPtr NewHash = Raw_Now()->Hash();
125 Вызывает check(NewHash && NewHash->IsFinal())
126 Вызывает SetHash(NewHash)
128 Возвращает RawData
```

<a id="sym-822025"></a>

## DeviceBuffer::GetRawOrMaketIt

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 132 · function

```
AsyncRawBufferPtr DeviceBuffer::GetRawOrMaketIt()
```

AST · строки 132–149

```
134 Вызывает check(IsInGameThread())
135 Если (!IsFetchingRaw())
137   Возвращает Raw()
139 Иначе
141   Возвращает GetOwnerDevice()->Use().then([this](int32) mutable { RawBufferPtr RawObj = Raw_Now(); // Return to game thread with the payload return PromiseUtil::OnGameThread(std::move(RawObj)); })
```

<a id="sym-822026"></a>

## DeviceBuffer::GetRawOrMaketIt::__anon7696038a0302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 142 · function

```
DeviceBuffer::GetRawOrMaketIt::__anon7696038a0302(int32)
```

Лямбда AST · строки 142–147

```
141 Захват лямбды — [this]
143 Объявляет — RawBufferPtr RawObj = Raw_Now();
146 Возвращает PromiseUtil::OnGameThread(std::move(RawObj))
```

<a id="sym-822027"></a>

## DeviceBuffer::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 151 · function

```
CHashPtr DeviceBuffer::CalcHash()
```

AST · строки 151–167

```
154 Если (HashValue)
155   Возвращает HashValue
158 Объявляет — RawBufferPtr RawObj = Raw_Now();
161 Если (!RawObj)
162   Возвращает nullptr
164 Записывает в HashValue значение CHash::UpdateHash(RawObj->Hash(), HashValue)
166 Возвращает HashValue
```

<a id="sym-822028"></a>

## DeviceBuffer::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 169 · function

```
AsyncBufferResultPtr DeviceBuffer::Flush(const ResourceBindInfo & BindInfo)
```

AST · строки 169–173

```
172 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822029"></a>

## DeviceBuffer::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 175 · function

```
bool DeviceBuffer::IsCompatible(Device * Dev) const
```

Результат определяет оператор == для левого операнда Dev и правого операнда OwnerDevice.

AST · строки 175–179

```
178 Возвращает Dev == OwnerDevice
```

<a id="sym-822030"></a>

## DeviceBuffer::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 181 · function

```
CHashPtr DeviceBuffer::Hash(bool Calculate)
```

AST · строки 181–189

```
184 Если (HashValue || !Calculate)
185   Возвращает HashValue
188 Возвращает CalcHash()
```

<a id="sym-822031"></a>

## DeviceBuffer::GetDowngradeDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 191 · function

```
Device * DeviceBuffer::GetDowngradeDevice() const
```

AST · строки 191–203

```
193 Объявляет — int32 CurrentChainIndex = (int32)OwnerDevice->GetType();
194 Объявляет — int32 MaxChainIndex = (int32)DeviceType::Count;
196 Цикл — for (int32 ChainIndex = CurrentChainIndex + 1; ChainIndex < MaxChainIndex; ChainIndex++)
198   Если (Chain[ChainIndex])
199     Возвращает TextureGraphEngine::GetDeviceManager()->GetDevice((DeviceType)ChainIndex)
202 Возвращает nullptr
```

<a id="sym-822032"></a>

## DeviceBuffer::GetUpgradeDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 205 · function

```
Device * DeviceBuffer::GetUpgradeDevice() const
```

AST · строки 205–219

```
207 Объявляет — int32 ChainIndex = (int32)OwnerDevice->GetType();
209 Цикл — for (int32 ci = ChainIndex - 1; ci >= 0; ci--)
211   Если (Chain[ci])
212     Возвращает TextureGraphEngine::GetDeviceManager()->GetDevice((DeviceType)ci)
216 Вызывает check(false)
218 Возвращает nullptr
```

<a id="sym-822033"></a>

## DeviceBuffer::GetDeviceTransferChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 221 · function

```
DeviceTransferChain DeviceBuffer::GetDeviceTransferChain(bool * Persistent) const
```

AST · строки 221–234

```
223 Если (Persistent)
224   Записывает в *Persistent значение bIsPersistent
226 Объявляет — DeviceTransferChain TransferChain;
227 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < (int32)DeviceType::Count; DeviceIndex++)
229   Если (Chain[DeviceIndex])
230     Вызывает TransferChain.push_back((DeviceType)DeviceIndex)
233 Возвращает TransferChain
```

<a id="sym-822034"></a>

## DeviceBuffer::SetDeviceTransferChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 236 · function

```
void DeviceBuffer::SetDeviceTransferChain(const DeviceTransferChain & TransferChain,bool bPersistent)
```

AST · строки 236–249

```
238 Перебор — for (auto c : TransferChain)
239   Записывает в Chain[(int32)c] значение true
242 Если (Chain[(int)DeviceType::Null])
244   Записывает в bPersistent значение true
245   Записывает в Chain[(int)DeviceType::Null] значение false
248 Записывает в bIsPersistent значение bPersistent
```

<a id="sym-822035"></a>

## DeviceBuffer::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 251 · function

```
AsyncPrepareResult DeviceBuffer::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–255

```
254 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822036"></a>

## DeviceBuffer::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 257 · function

```
void DeviceBuffer::SetHash(CHashPtr NewHash)
```

AST · строки 257–275

```
259 Вызывает check(NewHash)
261 Вызывает check(NewHash->IsFinal() || NewHash->IsTemp())
263 Объявляет — CHashPtr PrevHash = HashValue;
265 Если (NewHash->Value() == HashValue->Value() || !HashValue->IsValid())
267   Записывает в HashValue значение NewHash
268   Завершает вызов без значения
272 Вызывает check(IsInGameThread())
274 Записывает в HashValue значение CHash::UpdateHash(NewHash, PrevHash)
```

<a id="sym-822037"></a>

## DeviceBuffer::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 277 · function

```
AsyncBufferResultPtr DeviceBuffer::UpdateRaw(RawBufferPtr RawObj)
```

AST · строки 277–285

```
280 Записывает в Desc значение RawObj->GetDescriptor()
281 Записывает в HashValue значение CHash::UpdateHash(RawObj->Hash(), HashValue)
283 Вызывает check(HashValue && HashValue->IsValid() && HashValue->IsFinal())
284 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822038"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 288 · function

```
DeviceBufferPtr::DeviceBufferPtr(DeviceBuffer * buffer)
```

AST · строки 288–290

```
288 Инициализирует — : std::shared_ptr<DeviceBuffer>(buffer, Device::CollectBuffer)
289 Пустое тело функции.
```

<a id="sym-822039"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 292 · function

```
DeviceBufferPtr::DeviceBufferPtr(const DeviceBufferPtr & RHS)
```

AST · строки 292–294

```
292 Инициализирует — : std::shared_ptr<DeviceBuffer>(RHS)
293 Пустое тело функции.
```

<a id="sym-822040"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 296 · function

```
DeviceBufferPtr::DeviceBufferPtr(const std::shared_ptr<DeviceBuffer> & RHS)
```

AST · строки 296–298

```
296 Инициализирует — : std::shared_ptr<DeviceBuffer>(RHS)
297 Пустое тело функции.
```

<a id="sym-822041"></a>

## DeviceBufferPtr::~DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 300 · function

```
DeviceBufferPtr::~DeviceBufferPtr()
```

AST · строки 300–302

```
301 Пустое тело функции.
```

<a id="sym-822042"></a>

## DeviceBufferRef::~DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 306 · function

```
DeviceBufferRef::~DeviceBufferRef()
```

AST · строки 306–308

```
307 Пустое тело функции.
```

<a id="sym-822043"></a>

## DeviceBufferRef::DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 310 · function

```
DeviceBufferRef::DeviceBufferRef(DeviceBufferPtr RHS)
```

AST · строки 310–329

```
310 Инициализирует — : Buffer(RHS)
313 Если (Buffer)
315   Объявляет — CHashPtr NewHash = Buffer->Hash(false);
316   Если (NewHash && NewHash->IsFinal())
318     Объявляет — BlobRef BlobRef = TextureGraphEngine::GetBlobber()->FindSingle(NewHash->Value());
319     Объявляет — BlobPtr BlobObj = BlobRef.get();
321     Вызывает check( !BlobObj || BlobObj->GetBufferRef().get() != Buffer.get() || BlobObj->GetBufferRef()->GetOwnerDevice() != Buffer->GetOwnerDevice() || BlobObj->GetBufferRef().GetPtr().use_count() == Buffer.use_count() )
```

<a id="sym-822044"></a>

## DeviceBufferRef::DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 331 · function

```
DeviceBufferRef::DeviceBufferRef(DeviceBuffer *)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 331–335

```
334 Вызывает check(false)
```

<a id="sym-822045"></a>

## DeviceBufferRef::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 337 · function

```
void DeviceBufferRef::Clear()
```

Выполняет присваивание Buffer из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в Buffer значение nullptr
```

<a id="sym-822046"></a>

## DeviceBufferRef::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 342 · function

```
DeviceBufferRef & DeviceBufferRef::operator =(const DeviceBufferRef & RHS)
```

Границы Ctags · строки 342–346

```
344 Записывает в Buffer значение RHS.Buffer
345 Возвращает *this
```

<a id="sym-822047"></a>

## DeviceBufferRef::GetDeviceType

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.cpp, строка 348 · function

```
DeviceType DeviceBufferRef::GetDeviceType() const
```

AST · строки 348–354

```
350 Если (IsValid())
351   Возвращает Buffer->GetOwnerDevice()->GetType()
352 Иначе
353   Возвращает DeviceType::Null
```

<a id="sym-822048"></a>

## DeviceBuffer::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 64 · prototype

```
UE_API CHashPtr DeviceBuffer::CalcHash()
```

[Разбор связанной реализации](symbols-0823.md#sym-822027)

<a id="sym-822049"></a>

## DeviceBuffer::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 67 · prototype

```
DeviceBuffer * DeviceBuffer::CreateFromRaw(RawBufferPtr RawObj)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822050"></a>

## DeviceBuffer::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 68 · prototype

```
DeviceBuffer * DeviceBuffer::CreateFromDesc(BufferDescriptor Desc,CHashPtr HashValue)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822051"></a>

## DeviceBuffer::CopyFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 69 · prototype

```
UE_API DeviceBuffer * DeviceBuffer::CopyFrom(DeviceBuffer * RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822014)

<a id="sym-822052"></a>

## DeviceBuffer::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 70 · prototype

```
UE_API DeviceBuffer * DeviceBuffer::Clone()
```

[Разбор связанной реализации](symbols-0823.md#sym-822016)

<a id="sym-822053"></a>

## DeviceBuffer::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 74 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer::UpdateRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822037)

Комментарий исходника

```
DO NOT MAKE THIS METHOD PUBLIC!
Its not meant to be accessible outside
```

<a id="sym-822054"></a>

## DeviceBuffer::ReleaseNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 77 · prototype

```
UE_API void DeviceBuffer::ReleaseNative()
```

[Разбор связанной реализации](symbols-0823.md#sym-822020)

Комментарий исходника

```
To be called from the Device owner only!
```

<a id="sym-822055"></a>

## DeviceBuffer::Touch

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 79 · prototype

```
UE_API void DeviceBuffer::Touch(uint64 BatchId)
```

[Разбор связанной реализации](symbols-0823.md#sym-822017)

<a id="sym-822056"></a>

## DeviceBuffer::MarkForCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 81 · function

```
void DeviceBuffer::MarkForCollection()
```

Выполняет присваивание bMarkedForCollection из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в bMarkedForCollection значение true
```

<a id="sym-822057"></a>

## DeviceBuffer::DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 84 · prototype

```
UE_API DeviceBuffer::DeviceBuffer(Device * Dev,BufferDescriptor NewDesc,CHashPtr NewHash)
```

[Разбор связанной реализации](symbols-0823.md#sym-822011)

<a id="sym-822058"></a>

## DeviceBuffer::DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 85 · prototype

```
UE_API DeviceBuffer::DeviceBuffer(Device * Dev,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822012)

<a id="sym-822059"></a>

## DeviceBuffer::DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 86 · prototype

```
DeviceBuffer::DeviceBuffer(const DeviceBuffer & RHS)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-822060"></a>

## DeviceBuffer::~DeviceBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 87 · prototype

```
UE_API DeviceBuffer::~DeviceBuffer()
```

[Разбор связанной реализации](symbols-0823.md#sym-822013)

<a id="sym-822061"></a>

## DeviceBuffer::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 99 · prototype

```
RawBufferPtr DeviceBuffer::Raw_Now()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822062"></a>

## DeviceBuffer::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 100 · prototype

```
UE_API AsyncRawBufferPtr DeviceBuffer::Raw()
```

[Разбор связанной реализации](symbols-0823.md#sym-822022)

<a id="sym-822063"></a>

## DeviceBuffer::GetRawOrMaketIt

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 102 · prototype

```
UE_API AsyncRawBufferPtr DeviceBuffer::GetRawOrMaketIt()
```

[Разбор связанной реализации](symbols-0823.md#sym-822025)

<a id="sym-822064"></a>

## DeviceBuffer::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 105 · prototype

```
AsyncBufferResultPtr DeviceBuffer::TransferFrom(DeviceBufferRef & Source)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822065"></a>

## DeviceBuffer::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 110 · prototype

```
size_t DeviceBuffer::MemSize() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822066"></a>

## DeviceBuffer::DeviceNative_MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 111 · function

```
size_t DeviceBuffer::DeviceNative_MemSize() const
```

AST · строки 111–111

```
111 Возвращает 0
```

<a id="sym-822067"></a>

## DeviceBuffer::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 113 · prototype

```
AsyncBufferResultPtr DeviceBuffer::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822068"></a>

## DeviceBuffer::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 114 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822021)

<a id="sym-822069"></a>

## DeviceBuffer::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 116 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer::Flush(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822028)

<a id="sym-822070"></a>

## DeviceBuffer::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 117 · prototype

```
UE_API bool DeviceBuffer::IsValid() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822018)

<a id="sym-822071"></a>

## DeviceBuffer::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 118 · prototype

```
UE_API bool DeviceBuffer::IsNull() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822019)

<a id="sym-822072"></a>

## DeviceBuffer::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 121 · prototype

```
UE_API CHashPtr DeviceBuffer::Hash(bool Calculate=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822030)

Комментарий исходника

```
With base implementations
```

<a id="sym-822073"></a>

## DeviceBuffer::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 122 · prototype

```
UE_API bool DeviceBuffer::IsCompatible(Device * Dev) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822029)

<a id="sym-822074"></a>

## DeviceBuffer::Min

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 124 · function

```
RawBufferPtr DeviceBuffer::Min()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 124–124

```
124 Возвращает nullptr
```

<a id="sym-822075"></a>

## DeviceBuffer::Max

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 125 · function

```
RawBufferPtr DeviceBuffer::Max()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 125–125

```
125 Возвращает nullptr
```

<a id="sym-822076"></a>

## DeviceBuffer::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 127 · prototype

```
UE_API void DeviceBuffer::SetHash(CHashPtr NewHash)
```

[Разбор связанной реализации](symbols-0823.md#sym-822036)

<a id="sym-822077"></a>

## DeviceBuffer::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 128 · prototype

```
UE_API AsyncPrepareResult DeviceBuffer::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822035)

<a id="sym-822078"></a>

## DeviceBuffer::SetDeviceTransferChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 130 · prototype

```
UE_API void DeviceBuffer::SetDeviceTransferChain(const DeviceTransferChain & Chain,bool bPersistent=false)
```

[Разбор связанной реализации](symbols-0823.md#sym-822034)

<a id="sym-822079"></a>

## DeviceBuffer::GetDeviceTransferChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 131 · prototype

```
UE_API DeviceTransferChain DeviceBuffer::GetDeviceTransferChain(bool * Persistent=nullptr) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822033)

<a id="sym-822080"></a>

## DeviceBuffer::GetDowngradeDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 132 · prototype

```
UE_API Device * DeviceBuffer::GetDowngradeDevice() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822031)

<a id="sym-822081"></a>

## DeviceBuffer::GetUpgradeDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 133 · prototype

```
UE_API Device * DeviceBuffer::GetUpgradeDevice() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822032)

<a id="sym-822082"></a>

## DeviceBuffer::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 134 · prototype

```
UE_API bool DeviceBuffer::IsTransient() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822015)

<a id="sym-822083"></a>

## DeviceBuffer::GetOwnerDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 139 · function

```
Device * DeviceBuffer::GetOwnerDevice() const
```

AST · строки 139–139

```
139 Возвращает OwnerDevice
```

<a id="sym-822084"></a>

## DeviceBuffer::Descriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 141 · function

```
const BufferDescriptor & DeviceBuffer::Descriptor() const
```

Границы Ctags · строки 141–141

```
141 Возвращает Desc
```

<a id="sym-822085"></a>

## DeviceBuffer::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 142 · function

```
FString & DeviceBuffer::GetName()
```

Границы Ctags · строки 142–142

```
142 Возвращает Desc.Name
```

<a id="sym-822086"></a>

## DeviceBuffer::HasRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 143 · function

```
bool DeviceBuffer::HasRaw() const
```

Результат определяет оператор != для левого операнда RawData и правого операнда nullptr.

AST · строки 143–143

```
143 Возвращает RawData != nullptr
```

<a id="sym-822087"></a>

## DeviceBuffer::TransferChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 145 · function

```
const bool * DeviceBuffer::TransferChain() const
```

AST · строки 145–145

```
145 Возвращает Chain
```

<a id="sym-822088"></a>

## DeviceBuffer::IsPersistent

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 146 · function

```
bool DeviceBuffer::IsPersistent() const
```

AST · строки 146–146

```
146 Возвращает bIsPersistent
```

<a id="sym-822089"></a>

## DeviceBuffer::IsFetchingRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 147 · function

```
bool DeviceBuffer::IsFetchingRaw() const
```

AST · строки 147–147

```
147 Возвращает FetchingRaw
```

<a id="sym-822090"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 155 · function

```
DeviceBufferPtr::DeviceBufferPtr()
```

AST · строки 155–155

```
155 Инициализирует — : std::shared_ptr<DeviceBuffer>()
155 Пустое тело функции.
```

<a id="sym-822091"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 156 · prototype

```
UE_API DeviceBufferPtr::DeviceBufferPtr(DeviceBuffer * buffer)
```

[Разбор связанной реализации](symbols-0823.md#sym-822038)

<a id="sym-822092"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 157 · prototype

```
UE_API DeviceBufferPtr::DeviceBufferPtr(const DeviceBufferPtr & RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822039)

<a id="sym-822093"></a>

## DeviceBufferPtr::DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 158 · prototype

```
UE_API DeviceBufferPtr::DeviceBufferPtr(const std::shared_ptr<DeviceBuffer> & RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822040)

<a id="sym-822094"></a>

## DeviceBufferPtr::~DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 159 · prototype

```
UE_API DeviceBufferPtr::~DeviceBufferPtr()
```

[Разбор связанной реализации](symbols-0823.md#sym-822041)

<a id="sym-822095"></a>

## DeviceBufferRef::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 183 · prototype

```
UE_API void DeviceBufferRef::Clear()
```

[Разбор связанной реализации](symbols-0823.md#sym-822045)

<a id="sym-822096"></a>

## DeviceBufferRef::DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 185 · function

```
DeviceBufferRef::DeviceBufferRef()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-822097"></a>

## DeviceBufferRef::DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 186 · prototype

```
UE_API DeviceBufferRef::DeviceBufferRef(DeviceBufferPtr RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822043)

<a id="sym-822098"></a>

## DeviceBufferRef::DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 187 · prototype

```
UE_API DeviceBufferRef::DeviceBufferRef(DeviceBuffer * RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822044)

<a id="sym-822099"></a>

## DeviceBufferRef::~DeviceBufferRef

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 189 · prototype

```
UE_API DeviceBufferRef::~DeviceBufferRef()
```

[Разбор связанной реализации](symbols-0823.md#sym-822042)

<a id="sym-822100"></a>

## DeviceBufferRef::operator =

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 191 · prototype

```
UE_API DeviceBufferRef & DeviceBufferRef::operator =(const DeviceBufferRef & RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822046)

<a id="sym-822101"></a>

## DeviceBufferRef::GetDeviceType

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 193 · prototype

```
UE_API DeviceType DeviceBufferRef::GetDeviceType() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822047)

<a id="sym-822102"></a>

## DeviceBufferRef::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 199 · function

```
bool DeviceBufferRef::operator ==(const DeviceBufferRef & RHS) const
```

Результат определяет оператор == для левого операнда Buffer и правого операнда RHS.Buffer.

AST · строки 199–199

```
199 Возвращает Buffer == RHS.Buffer
```

<a id="sym-822103"></a>

## DeviceBufferRef::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 200 · function

```
bool DeviceBufferRef::operator ==(const DeviceBuffer * RHS) const
```

AST · строки 200–200

```
200 Возвращает Buffer.get() == RHS
```

<a id="sym-822104"></a>

## DeviceBufferRef::operator !=

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 201 · function

```
bool DeviceBufferRef::operator !=(const DeviceBufferRef & RHS) const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда RHS.Buffer.

AST · строки 201–201

```
201 Возвращает Buffer != RHS.Buffer
```

<a id="sym-822105"></a>

## DeviceBufferRef::operator bool

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 202 · function

```
DeviceBufferRef::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202–202

```
202 Возвращает IsValid()
```

<a id="sym-822106"></a>

## DeviceBufferRef::operator DeviceBufferPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 203 · function

```
DeviceBufferRef::operator DeviceBufferPtr() const
```

Границы Ctags · строки 203–203

```
203 Возвращает Buffer
```

<a id="sym-822107"></a>

## DeviceBufferRef::operator ->

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 204 · function

```
DeviceBuffer * DeviceBufferRef::operator ->() const
```

Возвращает результат Buffer.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает Buffer.get()
```

<a id="sym-822108"></a>

## DeviceBufferRef::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 205 · function

```
bool DeviceBufferRef::IsValid() const
```

AST · строки 205–205

```
205 Возвращает Buffer != nullptr && Buffer->IsValid() ? true : false
```

<a id="sym-822109"></a>

## DeviceBufferRef::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 206 · function

```
DeviceBuffer * DeviceBufferRef::Get() const
```

Возвращает результат Buffer.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает Buffer.get()
```

<a id="sym-822110"></a>

## DeviceBufferRef::GetPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 207 · function

```
DeviceBufferPtr DeviceBufferRef::GetPtr() const
```

AST · строки 207–207

```
207 Возвращает Buffer
```

<a id="sym-822111"></a>

## DeviceBufferRef::get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 210 · function

```
DeviceBuffer * DeviceBufferRef::get() const
```

Возвращает результат Buffer.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает Buffer.get()
```

<a id="sym-822112"></a>

## DeviceBufferRef::reset

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceBuffer.h, строка 211 · function

```
void DeviceBufferRef::reset()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает Clear()
```

<a id="sym-822113"></a>

## DeviceManager::DeviceManager

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 13 · function

```
DeviceManager::DeviceManager()
```

Передаёт управление InitDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает InitDevices()
```

<a id="sym-822114"></a>

## DeviceManager::~DeviceManager

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 18 · function

```
DeviceManager::~DeviceManager()
```

Передаёт управление ReleaseDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ReleaseDevices()
```

<a id="sym-822115"></a>

## DeviceManager::InitDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 23 · function

```
void DeviceManager::InitDevices()
```

AST · строки 23–30

```
25 Записывает в Devices[(int32)DeviceType::Null] значение new Device_Null()
26 Записывает в Devices[(int32)DeviceType::FX] значение new Device_FX()
27 Записывает в Devices[(int32)DeviceType::Mem] значение new Device_Mem()
28 Записывает в Devices[(int32)DeviceType::MemCompressed] значение new Device_MemCM()
29 Записывает в Devices[(int32)DeviceType::Disk] значение new Device_Disk()
```

<a id="sym-822116"></a>

## DeviceManager::ReleaseDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 32 · function

```
void DeviceManager::ReleaseDevices()
```

AST · строки 32–43

```
34 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < GetNumDevices(); DeviceIndex++)
36   Если (Devices[DeviceIndex])
38     Вызывает Devices[DeviceIndex]->Free()
39     Операция — delete Devices[DeviceIndex]
40     Записывает в Devices[DeviceIndex] значение nullptr
```

<a id="sym-822117"></a>

## DeviceManager::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 45 · function

```
void DeviceManager::Update(float Delta)
```

AST · строки 45–53

```
47 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeviceManager_Update)
48 Цикл — for (int32 dvi = 0; dvi < (int32)DeviceType::Count; dvi++)
50   Если (Devices[dvi])
51     Вызывает Devices[dvi]->Update(Delta)
```

<a id="sym-822118"></a>

## DeviceManager::WaitForQueuedTasks

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 55 · function

```
AsyncBool DeviceManager::WaitForQueuedTasks(ENamedThreads::Type ReturnThread)
```

AST · строки 55–68

```
57 Объявляет — std::vector<AsyncBool> Promises;
58 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < (int32)DeviceType::Count; DeviceIndex++)
60   Если (Devices[DeviceIndex])
61     Вызывает Promises.push_back(Devices[DeviceIndex]->WaitForQueuedTasks(ReturnThread))
64 Возвращает cti::when_all(Promises.begin(), Promises.end()).then([=](std::vector<bool>) mutable { return true; })
```

<a id="sym-822119"></a>

## DeviceManager::WaitForQueuedTasks::__anon3a6bec4b0102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 65 · function

```
DeviceManager::WaitForQueuedTasks::__anon3a6bec4b0102(std::vector<bool>)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [=]
66 Возвращает true
```

<a id="sym-822120"></a>

## DeviceManager::GetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 70 · function

```
Device * DeviceManager::GetDevice(DeviceType Type) const
```

AST · строки 70–73

```
72 Возвращает GetDevice((size_t)Type)
```

<a id="sym-822121"></a>

## DeviceManager::GetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.cpp, строка 75 · function

```
Device * DeviceManager::GetDevice(size_t Index) const
```

AST · строки 75–80

```
77 Вызывает check(Index < (size_t)DeviceType::Count)
78 Объявляет — Device* Dev = Devices[(int32)Index];
79 Возвращает Dev
```

<a id="sym-822122"></a>

## DeviceManager::InitDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 23 · prototype

```
UE_API void DeviceManager::InitDevices()
```

[Разбор связанной реализации](symbols-0823.md#sym-822115)

<a id="sym-822123"></a>

## DeviceManager::ReleaseDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 24 · prototype

```
UE_API void DeviceManager::ReleaseDevices()
```

[Разбор связанной реализации](symbols-0823.md#sym-822116)

<a id="sym-822124"></a>

## DeviceManager::DeviceManager

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 27 · prototype

```
UE_API DeviceManager::DeviceManager()
```

[Разбор связанной реализации](symbols-0823.md#sym-822113)

<a id="sym-822125"></a>

## DeviceManager::~DeviceManager

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 28 · prototype

```
UE_API DeviceManager::~DeviceManager()
```

[Разбор связанной реализации](symbols-0823.md#sym-822114)

<a id="sym-822126"></a>

## DeviceManager::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 30 · prototype

```
UE_API void DeviceManager::Update(float dt)
```

[Разбор связанной реализации](symbols-0823.md#sym-822117)

<a id="sym-822127"></a>

## DeviceManager::WaitForQueuedTasks

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 31 · prototype

```
UE_API AsyncBool DeviceManager::WaitForQueuedTasks(ENamedThreads::Type returnThread=ENamedThreads::UnusedAnchor)
```

[Разбор связанной реализации](symbols-0823.md#sym-822118)

<a id="sym-822128"></a>

## DeviceManager::GetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 32 · prototype

```
UE_API Device * DeviceManager::GetDevice(DeviceType type) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822120)

<a id="sym-822129"></a>

## DeviceManager::GetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 33 · prototype

```
UE_API Device * DeviceManager::GetDevice(size_t Index) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822121)

<a id="sym-822130"></a>

## DeviceManager::GetNumDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 38 · function

```
size_t DeviceManager::GetNumDevices() const
```

AST · строки 38–38

```
38 Возвращает (size_t)DeviceType::Count
```

<a id="sym-822131"></a>

## DeviceManager::GetDefaultDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceManager.h, строка 39 · function

```
Device_Mem * DeviceManager::GetDefaultDevice() const
```

AST · строки 39–39

```
39 Возвращает DefaultDevice
```

<a id="sym-822132"></a>

## DeviceNativeTask::GetNewTaskId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 12 · function

```
int64_t DeviceNativeTask::GetNewTaskId()
```

AST · строки 12–15

```
14 Возвращает GTaskId++
```

<a id="sym-822133"></a>

## DeviceNativeTask::DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 17 · function

```
DeviceNativeTask::DeviceNativeTask(int32 TaskPriority,FString TaskName)
```

AST · строки 17–23

```
18 Инициализирует — : TaskId(GetNewTaskId()) , Priority(TaskPriority) , Name(TaskName)
22 Записывает в Future значение Promise.get_future()
```

<a id="sym-822134"></a>

## DeviceNativeTask::DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 25 · function

```
DeviceNativeTask::DeviceNativeTask(DeviceNativeTaskPtrVec & PrevTasks,int32 TaskPriority,FString TaskName)
```

AST · строки 25–29

```
26 Инициализирует — : DeviceNativeTask(TaskPriority, TaskName)
28 Записывает в Prev значение PrevTasks
```

<a id="sym-822135"></a>

## DeviceNativeTask::~DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 31 · function

```
DeviceNativeTask::~DeviceNativeTask()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-822136"></a>

## DeviceNativeTask::GenericExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 35 · function

```
cti::continuable<int32> DeviceNativeTask::GenericExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

AST · строки 35–72

```
37 Возвращает cti::make_continuable<int32>([this, CallingThread, ReturnThread](auto&& ThisPromise) { AsyncTask(CallingThread, [this, CallingThread, ReturnThread, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]() mutable { std::exception_ptr Ex = nullptr; int32 RetVal = -1; try { RetVal = Exec(); } catch (const std::exception& exc) { ThisPromise.set_exception(std::make_exception_ptr(std::exception(exc))); } if (CallingThread == ReturnThread || (ReturnThread & ENamedThreads::AnyThread)) { if (!Ex) ThisPromise.set_value(RetVal); else ThisPromise.set_exception(Ex); } /// Otherwise, get on the thread /// TODO: There's a better way of doing this in the continuable library. Do that later on AsyncTask(ReturnThread, [this, ReturnThread, RetVal, Ex, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]() mutable { if (!Ex) ThisPromise.set_value(RetVal); else ThisPromise.set_exception(Ex); }); }); })
```

<a id="sym-822137"></a>

## DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 38 · function

```
DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102(auto&& ThisPromise)
```

Лямбда AST · строки 38–71

```
37 Захват лямбды — [this, CallingThread, ReturnThread]
39 Вызывает AsyncTask(CallingThread, [this, CallingThread, ReturnThread, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]() mutable { std::exception_ptr Ex = nullptr; int32 RetVal = -1; try { RetVal = Exec(); } catch (const std::exception& exc) { ThisPromise.set_exception(std::make_exception_ptr(std::exception(exc))); } if (CallingThread == ReturnThread || (ReturnThread & ENamedThreads::AnyThread)) { if (!Ex) ThisPromise.set_value(RetVal); else ThisPromise.set_exception(Ex); } /// Otherwise, get on the thread /// TODO: There's a better way of doing this in the continuable library. Do that later on AsyncTask(ReturnThread, [this, ReturnThread, RetVal, Ex, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]() mutable { if (!Ex) ThisPromise.set_value(RetVal); else ThisPromise.set_exception(Ex); }); })
```

<a id="sym-822138"></a>

## DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102::__anonbb8edbea0202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 40 · function

```
DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102::__anonbb8edbea0202()
```

Лямбда AST · строки 40–70

```
39 Захват лямбды — [this, CallingThread, ReturnThread, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]
41 Объявляет — std::exception_ptr Ex = nullptr;
42 Объявляет — int32 RetVal = -1;
44 Защищённый блок — try
46   Записывает в RetVal значение Exec()
48   Обработчик исключения — catch (const std::exception& exc)
50     Вызывает ThisPromise.set_exception(std::make_exception_ptr(std::exception(exc)))
53 Если (CallingThread == ReturnThread || (ReturnThread & ENamedThreads::AnyThread))
55   Если (!Ex)
56     Вызывает ThisPromise.set_value(RetVal)
57   Иначе
58     Вызывает ThisPromise.set_exception(Ex)
63 Вызывает AsyncTask(ReturnThread, [this, ReturnThread, RetVal, Ex, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]() mutable { if (!Ex) ThisPromise.set_value(RetVal); else ThisPromise.set_exception(Ex); })
```

<a id="sym-822139"></a>

## DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102::__anonbb8edbea0202::__anonbb8edbea0302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 64 · function

```
DeviceNativeTask::GenericExecAsync::__anonbb8edbea0102::__anonbb8edbea0202::__anonbb8edbea0302()
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [this, ReturnThread, RetVal, Ex, ThisPromise = std::forward<decltype(ThisPromise)>(ThisPromise)]
65 Если (!Ex)
66   Вызывает ThisPromise.set_value(RetVal)
67 Иначе
68   Вызывает ThisPromise.set_exception(Ex)
```

<a id="sym-822140"></a>

## DeviceNativeTask::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 74 · function

```
cti::continuable<int32> DeviceNativeTask::PreExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

AST · строки 74–85

```
76 Вызывает check(IsInGameThread())
78 Если (CallingThread == ENamedThreads::GameThread)
80   Вызывает PreExec()
81   Возвращает cti::make_ready_continuable<int32>(0)
84 Возвращает GenericExecAsync(CallingThread, ReturnThread)
```

<a id="sym-822141"></a>

## DeviceNativeTask::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 87 · function

```
cti::continuable<int32> DeviceNativeTask::ExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

AST · строки 87–91

```
89 Записывает в ThreadId значение std::hash<std::thread::id>{}(std::this_thread::get_id())
90 Возвращает GenericExecAsync(CallingThread, ReturnThread)
```

<a id="sym-822142"></a>

## DeviceNativeTask::GetExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 93 · function

```
ENamedThreads::Type DeviceNativeTask::GetExecutionThread() const
```

AST · строки 93–96

```
95 Возвращает ENamedThreads::AnyThread
```

<a id="sym-822143"></a>

## DeviceNativeTask::GetDebugName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 98 · function

```
FString DeviceNativeTask::GetDebugName() const
```

AST с фрагментами · строки 98–101

```
100 Возвращает FString::Printf(TEXT("%s [%" INT64_FMT ", %d]"), *GetName(), GetTaskId(), GetPriority())
```

<a id="sym-822144"></a>

## DeviceNativeTask::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 103 · function

```
FString DeviceNativeTask::GetName() const
```

AST · строки 103–106

```
105 Возвращает Name
```

<a id="sym-822145"></a>

## DeviceNativeTask::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 108 · function

```
void DeviceNativeTask::Terminate()
```

AST · строки 108–124

```
111 Перебор — for (DeviceNativeTaskPtr& PrevTasks : Prev)
113   Если (PrevTasks->GetFuture().wait_for(std::chrono::seconds(0)) != std::future_status::ready)
115     Вызывает PrevTasks->Terminate()
116     Записывает в bTerminate значение true
117     Завершает вызов без значения
123 Записывает в bTerminate значение true
```

<a id="sym-822146"></a>

## DeviceNativeTask::IsHigherPriorityThan

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 126 · function

```
bool DeviceNativeTask::IsHigherPriorityThan(const DeviceNativeTask & RHS) const
```

AST · строки 126–136

```
128 Если (BatchId == RHS.BatchId)
130   Если (Priority != RHS.Priority)
131     Возвращает Priority > RHS.Priority
132   Возвращает TaskId < RHS.TaskId
135 Возвращает BatchId < RHS.BatchId
```

<a id="sym-822147"></a>

## DeviceNativeTask::SetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 138 · function

```
void DeviceNativeTask::SetPriority(DeviceNativeTask * Ref)
```

AST · строки 138–144

```
140 Объявляет — int32 existingPriority = Priority;
141 Записывает в Priority значение Ref->Priority + 1
143 Вызывает AdjustPrevPriority(Ref, this)
```

<a id="sym-822148"></a>

## DeviceNativeTask::SetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 146 · function

```
void DeviceNativeTask::SetPriority(int32 TaskPriority,bool AdjustPrev)
```

AST · строки 146–156

```
148 Объявляет — int32 existingPriority = Priority;
149 Записывает в Priority значение TaskPriority
154 Если (AdjustPrev || existingPriority > Priority)
155   Вызывает AdjustPrevPriority(nullptr, this)
```

<a id="sym-822149"></a>

## DeviceNativeTask::CheckQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 160 · function

```
void DeviceNativeTask::CheckQueued(DeviceNativeTask * Ref)
```

AST · строки 160–179

```
162 Если (Ref && Ref != this)
164   Вызывает check(this->IsHigherPriorityThan(*Ref))
167 Перебор — for (DeviceNativeTaskPtr PrevTasks : Prev)
169   Вызывает PrevTasks->CheckQueued(Ref)
170   Вызывает check(_batchId == PrevTasks->_batchId && PrevTasks->IsHigherPriorityThan(*this))
172   Если (Ref)
174     Вызывает check(PrevTasks->_batchId == Ref->_batchId && PrevTasks->IsHigherPriorityThan(*Ref))
177   Вызывает check(!PrevTasks->IsCulled())
```

<a id="sym-822150"></a>

## DeviceNativeTask::DebugVerifyDepsQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 181 · function

```
void DeviceNativeTask::DebugVerifyDepsQueued(const std::vector<DeviceNativeTaskPtr> & Queue,const DeviceNativeTaskPtrVec & AllItems)
```

AST · строки 181–199

```
183 Перебор — for (auto PrevTasks : Prev)
185   Если (!PrevTasks->IsDone())
187     Объявляет — auto Iter = std::find(Queue.begin(), Queue.end(), PrevTasks);
189     Если (Iter == Queue.end())
191       Объявляет — auto Iter2 = std::find(AllItems.begin(), AllItems.end(), PrevTasks);
192       Вызывает check(Iter2 != AllItems.end())
193       Объявляет — size_t Index = std::distance(AllItems.begin(), Iter2);
194       Вызывает check(false)
196     Вызывает PrevTasks->DebugVerifyDepsQueued(Queue, AllItems)
```

<a id="sym-822151"></a>

## DeviceNativeTask::Reset

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 202 · function

```
void DeviceNativeTask::Reset()
```

AST · строки 202–209

```
205 Записывает в Promise значение std::promise<int32>()
206 Записывает в Future значение Promise.get_future()
208 Записывает в bIsDone значение false
```

<a id="sym-822152"></a>

## DeviceNativeTask::WaitSelf

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 211 · function

```
void DeviceNativeTask::WaitSelf()
```

Передаёт управление Future.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает Future.wait()
```

<a id="sym-822153"></a>

## DeviceNativeTask::Wait

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 216 · function

```
void DeviceNativeTask::Wait()
```

AST · строки 216–231

```
218 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
219   Вызывает CheckQueued(this)
222 Цикл с условием — while (!WaitFor(1))
224   Если (bTerminate.load(std::memory_order_acquire))
227     Завершает вызов без значения
229   Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(1))
```

<a id="sym-822154"></a>

## DeviceNativeTask::WaitSelfFor

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 233 · function

```
bool DeviceNativeTask::WaitSelfFor(int32 Seconds)
```

AST · строки 233–240

```
235 Объявляет — std::future_status Status = Future.wait_for(std::chrono::seconds(Seconds));
237 Если (Status == std::future_status::timeout)
238   Возвращает false
239 Возвращает true
```

<a id="sym-822155"></a>

## DeviceNativeTask::CheckCyclicalDependency

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 242 · function

```
void DeviceNativeTask::CheckCyclicalDependency(std::unordered_set<DeviceNativeTask * > & TransferChain)
```

AST · строки 242–260

```
244 Перебор — for (DeviceNativeTaskPtr PrevTasks : Prev)
246   Объявляет — DeviceNativeTask* PrevTask = PrevTasks.get();
247   Вызывает check(TransferChain.find(PrevTask) == TransferChain.end())
249   Цикл — for (auto Iter = TransferChain.begin(); Iter != TransferChain.end(); Iter++)
251     Объявляет — DeviceNativeTask* pp = *Iter;
252     Вызывает check(IsHigherPriorityThan(*pp))
255   Объявляет — auto myChain = TransferChain;
256   Вызывает myChain.insert(PrevTask)
258   Вызывает PrevTask->CheckCyclicalDependency(TransferChain)
```

<a id="sym-822156"></a>

## DeviceNativeTask::DebugWaitChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 262 · function

```
FString DeviceNativeTask::DebugWaitChain()
```

AST · строки 262–277

```
264 Объявляет — FString debugWaitChain = GetDebugName();
266 Перебор — for (DeviceNativeTaskPtr& PrevTasks : Prev)
268   Объявляет — std::future_status Status = PrevTasks->GetFuture().wait_for(std::chrono::seconds(0));
270   Если (Status == std::future_status::timeout)
272     Обновляет debugWaitChain операцией += с FString::Printf(TEXT(" -> %s"), *PrevTasks->DebugWaitChain())
276 Возвращает debugWaitChain
```

<a id="sym-822157"></a>

## DeviceNativeTask::WaitFor

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 279 · function

```
bool DeviceNativeTask::WaitFor(int32 Seconds)
```

AST · строки 279–308

```
281 Вызывает check(!IsInGameThread())
283 Перебор — for (auto& PrevTask : Prev)
286   Если (!PrevTask->IsCulled())
288     Вызывает check(!PrevTask->IsCulled())
291     Вызывает check(PrevTask->IsHigherPriorityThan(*this))
293     Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%llu] Begin Wait::%ls", PrevTask->GetTaskId(), *PrevTask->GetName())
294     Объявляет — std::future_status Status = PrevTask->GetFuture().wait_for(std::chrono::seconds(Seconds));
296     Если (Status == std::future_status::timeout)
298       Объявляет — FString WaitChain = DebugWaitChain();
299       Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%llu] Timed out wait for task::%ls. Chain: %ls", PrevTask->GetTaskId(), *PrevTask->GetName(), *WaitChain)
300       Возвращает false
303     Вызывает UE_LOGF(LogDevice, VeryVerbose, "[%llu] End Wait::%ls", PrevTask->GetTaskId(), *PrevTask->GetName())
307 Возвращает true
```

<a id="sym-822158"></a>

## DeviceNativeTask::DebugCompleteCheck

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 310 · function

```
bool DeviceNativeTask::DebugCompleteCheck()
```

AST · строки 310–315

```
312 Объявляет — std::future_status Status = Future.wait_for(std::chrono::seconds(0));
313 Вызывает check(Status == std::future_status::ready)
314 Возвращает true
```

<a id="sym-822159"></a>

## DeviceNativeTask::FixPriorities

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 317 · function

```
void DeviceNativeTask::FixPriorities()
```

AST · строки 317–324

```
319 Вызывает AdjustPrevPriority(this, this)
321 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
322   Вызывает CheckQueued(this)
```

<a id="sym-822160"></a>

## DeviceNativeTask::AdjustPrevPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 326 · function

```
void DeviceNativeTask::AdjustPrevPriority(DeviceNativeTask * Ref,DeviceNativeTask * Parent,DeviceNativeTask * PrevTasks)
```

AST · строки 326–338

```
328 Если (Ref->BatchId == PrevTasks->BatchId && Ref->IsHigherPriorityThan(*PrevTasks))
329   Вызывает PrevTasks->SetPriority(Ref)
331 Если (Parent && Parent != Ref && Parent->BatchId == PrevTasks->BatchId && Parent->IsHigherPriorityThan(*PrevTasks))
332   Вызывает PrevTasks->SetPriority(Parent)
334 Перебор — for (auto p : Prev)
336   Вызывает p->AdjustPrevPriority(Ref, this)
```

<a id="sym-822161"></a>

## DeviceNativeTask::AdjustPrevPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 340 · function

```
void DeviceNativeTask::AdjustPrevPriority(DeviceNativeTask * Ref,DeviceNativeTask * Parent)
```

AST · строки 340–357

```
342 Если (Ref == nullptr)
343   Записывает в Ref значение this
347 Если (BatchId == Ref->BatchId && Ref->IsHigherPriorityThan(*this))
348   Вызывает this->SetPriority(Ref)
350 Если (Parent && Parent != Ref && BatchId == Parent->BatchId && Parent->IsHigherPriorityThan(*this))
351   Вызывает this->SetPriority(Parent)
353 Перебор — for (auto PrevTasks : Prev)
355   Вызывает PrevTasks->AdjustPrevPriority(Ref, this)
```

<a id="sym-822162"></a>

## DeviceNativeTask::SetPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 359 · function

```
void DeviceNativeTask::SetPrev(const DeviceNativeTaskPtrVec & PrevTasks)
```

AST · строки 359–374

```
361 Вызывает check(Prev.empty())
362 Записывает в Prev значение PrevTasks
364 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
365   Объявляет — std::unordered_set<DeviceNativeTask*> TransferChain;
366   Вызывает CheckCyclicalDependency(TransferChain)
369 Вызывает AdjustPrevPriority(this, this)
371 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
372   Вызывает CheckQueued(this)
```

<a id="sym-822163"></a>

## DeviceNativeTask::AddPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 376 · function

```
void DeviceNativeTask::AddPrev(DeviceNativeTaskPtr PrevTasks)
```

AST · строки 376–400

```
378 Если (PrevTasks->IsCulled())
379   Завершает вызов без значения
381 Вызывает PrevTasks->AdjustPrevPriority(this, this)
383 Вызывает Prev.push_back(PrevTasks)
385 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
386   Вызывает CheckQueued(this)
389 Вызывает PrevTasks->AdjustPrevPriority(this, this)
391 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
392   Вызывает CheckQueued(this)
396 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
397   Объявляет — std::unordered_set<DeviceNativeTask*> TransferChain;
398   Вызывает CheckCyclicalDependency(TransferChain)
```

<a id="sym-822164"></a>

## DeviceNativeTask::AddPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 402 · function

```
void DeviceNativeTask::AddPrev(const DeviceNativeTaskPtrVec & Tasks)
```

AST · строки 402–429

```
404 Если (Tasks.empty())
405   Завершает вызов без значения
407 Объявляет — DeviceNativeTaskPtrVec nonCulledTasks;
408 Вызывает nonCulledTasks.reserve(Tasks.size())
410 Перебор — for (auto t : Tasks)
412   Если (!t->IsDone())
414     Вызывает t->AdjustPrevPriority(this, this)
416     Вызывает nonCulledTasks.push_back(t)
420 Если (!nonCulledTasks.empty())
421   Вызывает Prev.insert(Prev.end(), nonCulledTasks.begin(), nonCulledTasks.end())
423 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
424   Вызывает CheckQueued(this)
426   Объявляет — std::unordered_set<DeviceNativeTask*> TransferChain;
427   Вызывает CheckCyclicalDependency(TransferChain)
```

<a id="sym-822165"></a>

## DeviceNativeTask::PreExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 431 · function

```
void DeviceNativeTask::PreExec()
```

AST · строки 431–476

```
435 Если (IsInGameThread())
436   Завершает вызов без значения
439 Если (Prev.empty())
440   Завершает вызов без значения
442 Объявляет — Device* thisDevice = GetTargetDevice();
443 Объявляет — ENamedThreads::Type thisThreadId = GetExecutionThread();
445 Объявляет — bool wait = false;
448 Цикл — for (size_t i = 0; i < Prev.size() && !wait; i++)
450   Если (Prev[i])
452     Если (Prev[i]->GetTargetDevice() != thisDevice)
453       Записывает в wait значение true
454     Иначе
459       Объявляет — ENamedThreads::Type prevThreadId = Prev[i]->GetExecutionThread();
460       Если (prevThreadId == thisThreadId && !(prevThreadId & ENamedThreads::AnyThread) && !(thisThreadId & ENamedThreads::AnyThread))
464         Объявляет — FString errorStr = FString::Printf(TEXT("Error where previous device task and this device task are on different devices and yet have the same thread id. This will cause them to block. ThreadId: %d"), thisThreadId);
465         Вызывает UE_LOGF(LogDevice, Error, "%ls", *errorStr)
466         Выбрасывает исключение — throw std::runtime_error(TCHAR_TO_UTF8(*errorStr));
468       Иначе
469         Записывает в wait значение true
474 Если (wait)
475   Вызывает Wait()
```

<a id="sym-822166"></a>

## DeviceNativeTask::SetPromise

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 478 · function

```
void DeviceNativeTask::SetPromise(int32 Value)
```

AST · строки 478–483

```
480 Записывает в ErrorCode значение Value
481 Записывает в bIsDone значение true
482 Вызывает Promise.set_value(Value)
```

<a id="sym-822167"></a>

## DeviceNativeTask::PostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 485 · function

```
void DeviceNativeTask::PostExec()
```

Передаёт управление SetPromise с аргументами ErrorCode. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает SetPromise(ErrorCode)
```

<a id="sym-822168"></a>

## DeviceNativeTask::WaitAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 490 · function

```
cti::continuable<int32> DeviceNativeTask::WaitAsync(ENamedThreads::Type ReturnThread)
```

AST с фрагментами · строки 490–516

```
492 Ветка препроцессора — #if (DEVICE_NATIVE_TASKS_CHECK_CYCLES == 1)
493   Вызывает CheckQueued(this)
496 Возвращает cti::make_continuable<int32>([this, ReturnThread](auto&& ThisPromise) mutable { Util::OnBackgroundThread([this, ReturnThread, FWD_PROMISE(ThisPromise)]() mutable { Wait(); /// If no thread is specified, then just return whatever if (ReturnThread == ENamedThreads::UnusedAnchor) { ThisPromise.set_value(0); return; } /// Otherwise, we resolve the promise from the correct thread Util::OnThread(ReturnThread, [=, FWD_PROMISE(ThisPromise)]() mutable { ThisPromise.set_value(0); }); }); })
```

<a id="sym-822169"></a>

## DeviceNativeTask::WaitAsync::__anonbb8edbea0402

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 497 · function

```
DeviceNativeTask::WaitAsync::__anonbb8edbea0402(auto&& ThisPromise)
```

Лямбда AST с фрагментами · строки 497–515

```
496 Захват лямбды — [this, ReturnThread]
498 Вложенное определение — Util::OnBackgroundThread([this, ReturnThread, FWD_PROMISE(ThisPromise)]() mutable
514 Фрагмент с неоднозначным синтаксисом — )
514 Операция — ;
```

<a id="sym-822170"></a>

## DeviceNativeTask::WaitAsync::__anonbb8edbea0402::__anonbb8edbea0502

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 499 · function

```
DeviceNativeTask::WaitAsync::__anonbb8edbea0402::__anonbb8edbea0502()
```

Тело лямбды с фрагментами · строки 499–514

```
500 Вызывает Wait()
503 Если (ReturnThread == ENamedThreads::UnusedAnchor)
505   Вызывает ThisPromise.set_value(0)
506   Завершает вызов без значения
510 Вызывает Util::OnThread(ReturnThread, [=, FWD_PROMISE(ThisPromise)]() mutable { ThisPromise.set_value(0); })
```

<a id="sym-822171"></a>

## DeviceNativeTask::WaitAsync::__anonbb8edbea0402::__anonbb8edbea0502::__anonbb8edbea0602

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 511 · function

```
DeviceNativeTask::WaitAsync::__anonbb8edbea0402::__anonbb8edbea0502::__anonbb8edbea0602()
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [=, FWD_PROMISE
512 Вызывает ThisPromise.set_value(0)
```

<a id="sym-822172"></a>

## DeviceNativeTask_Generic::DeviceNativeTask_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 519 · function

```
DeviceNativeTask_Generic::DeviceNativeTask_Generic(Device * TargetDevice,FString TaskName,ENamedThreads::Type TaskThreadId,bool IsTaskAsync,int32 TaskPriority)
```

AST · строки 519–526

```
521 Инициализирует — : DeviceNativeTask(TaskPriority, TaskName) , Dev(TargetDevice) , ThreadId(TaskThreadId)
525 Записывает в DeviceNativeTask::bIsAsync значение IsTaskAsync
```

<a id="sym-822173"></a>

## DeviceNativeTask_Generic::DeviceNativeTask_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 528 · function

```
DeviceNativeTask_Generic::DeviceNativeTask_Generic(DeviceNativeTaskPtrVec & PrevTasks,Device * TargetDevice,FString TaskName,ENamedThreads::Type TaskThreadId,bool IsTaskAsync,int32 TaskPriority)
```

AST · строки 528–535

```
530 Инициализирует — : DeviceNativeTask(PrevTasks, TaskPriority, TaskName) , Dev(TargetDevice) , ThreadId(TaskThreadId)
534 Записывает в DeviceNativeTask::bIsAsync значение IsTaskAsync
```

<a id="sym-822174"></a>

## DeviceNativeTask_Lambda::DeviceNativeTask_Lambda

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 538 · function

```
DeviceNativeTask_Lambda::DeviceNativeTask_Lambda(DeviceNativeTask_Lambda_Func LambdaCallback,Device * Dev,FString TaskName,ENamedThreads::Type TaskThreadId,bool IsTaskAsync,int32 TaskPriority)
```

AST · строки 538–544

```
540 Инициализирует — : DeviceNativeTask_Generic(Dev, TaskName, TaskThreadId, IsTaskAsync, TaskPriority) , Callback(LambdaCallback)
543 Записывает в DeviceNativeTask::bExecOnly значение true
```

<a id="sym-822175"></a>

## DeviceNativeTask_Lambda::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 546 · function

```
int32 DeviceNativeTask_Lambda::Exec()
```

AST · строки 546–552

```
548 Вызывает check(Callback)
549 Записывает в ErrorCode значение Callback()
550 Вызывает SetPromise(ErrorCode)
551 Возвращает ErrorCode
```

<a id="sym-822176"></a>

## DeviceNativeTask_Lambda::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 554 · function

```
std::shared_ptr<DeviceNativeTask> DeviceNativeTask_Lambda::Create(Device * device,int32 TaskPriority,FString TaskName,DeviceNativeTask_Lambda_Func callback)
```

Возвращает результат Create с аргументами device, ENamedThreads::AnyThread, false, TaskPriority, TaskName, callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает Create(device, ENamedThreads::AnyThread, false, TaskPriority, TaskName, callback)
```

<a id="sym-822177"></a>

## DeviceNativeTask_Lambda::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.cpp, строка 559 · function

```
std::shared_ptr<DeviceNativeTask> DeviceNativeTask_Lambda::Create(Device * device,ENamedThreads::Type threadId,bool isAsync,int32 TaskPriority,FString TaskName,DeviceNativeTask_Lambda_Func callback)
```

AST · строки 559–565

```
562 Объявляет — auto task = std::make_shared<DeviceNativeTask_Lambda>(callback, device, TaskName, threadId, isAsync, TaskPriority);
563 Вызывает device->AddNativeTask(task)
564 Возвращает std::static_pointer_cast<DeviceNativeTask>(task)
```

<a id="sym-822178"></a>

## DeviceNativeTask::GetNewTaskId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 30 · prototype

```
UE_API int64_t DeviceNativeTask::GetNewTaskId()
```

[Разбор связанной реализации](symbols-0823.md#sym-822132)

<a id="sym-822179"></a>

## DeviceNativeTask::Reset

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 53 · prototype

```
UE_API void DeviceNativeTask::Reset()
```

[Разбор связанной реализации](symbols-0823.md#sym-822151)

<a id="sym-822180"></a>

## DeviceNativeTask::WaitSelf

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 54 · prototype

```
UE_API void DeviceNativeTask::WaitSelf()
```

[Разбор связанной реализации](symbols-0823.md#sym-822152)

<a id="sym-822181"></a>

## DeviceNativeTask::WaitSelfFor

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 55 · prototype

```
UE_API bool DeviceNativeTask::WaitSelfFor(int32 Seconds)
```

[Разбор связанной реализации](symbols-0823.md#sym-822154)

<a id="sym-822182"></a>

## DeviceNativeTask::SetPromise

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 57 · prototype

```
UE_API void DeviceNativeTask::SetPromise(int32 Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822166)

<a id="sym-822183"></a>

## DeviceNativeTask::DebugWaitChain

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 58 · prototype

```
UE_API FString DeviceNativeTask::DebugWaitChain()
```

[Разбор связанной реализации](symbols-0823.md#sym-822156)

<a id="sym-822184"></a>

## DeviceNativeTask::GenericExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 60 · prototype

```
UE_API cti::continuable<int32> DeviceNativeTask::GenericExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0823.md#sym-822136)

<a id="sym-822185"></a>

## DeviceNativeTask::AdjustPrevPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 62 · prototype

```
UE_API void DeviceNativeTask::AdjustPrevPriority(DeviceNativeTask * Ref,DeviceNativeTask * Parent)
```

[Разбор связанной реализации](symbols-0823.md#sym-822161)

<a id="sym-822186"></a>

## DeviceNativeTask::AdjustPrevPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 63 · prototype

```
UE_API void DeviceNativeTask::AdjustPrevPriority(DeviceNativeTask * Ref,DeviceNativeTask * Parent,DeviceNativeTask * PrevDeps)
```

[Разбор связанной реализации](symbols-0823.md#sym-822160)

<a id="sym-822187"></a>

## DeviceNativeTask::SetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 64 · prototype

```
UE_API void DeviceNativeTask::SetPriority(DeviceNativeTask * Ref)
```

[Разбор связанной реализации](symbols-0823.md#sym-822147)

<a id="sym-822188"></a>

## DeviceNativeTask::DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 67 · prototype

```
UE_API DeviceNativeTask::DeviceNativeTask(int32 TaskPriority,FString TaskName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822133)

<a id="sym-822189"></a>

## DeviceNativeTask::DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 68 · prototype

```
UE_API DeviceNativeTask::DeviceNativeTask(DeviceNativeTaskPtrVec & PrevTasks,int32 TaskPriority,FString TaskName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822134)

<a id="sym-822190"></a>

## DeviceNativeTask::~DeviceNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 69 · prototype

```
UE_API DeviceNativeTask::~DeviceNativeTask()
```

[Разбор связанной реализации](symbols-0823.md#sym-822135)

<a id="sym-822191"></a>

## DeviceNativeTask::WaitFor

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 71 · prototype

```
UE_API bool DeviceNativeTask::WaitFor(int32 Seconds)
```

[Разбор связанной реализации](symbols-0823.md#sym-822157)

<a id="sym-822192"></a>

## DeviceNativeTask::Wait

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 72 · prototype

```
UE_API void DeviceNativeTask::Wait()
```

[Разбор связанной реализации](symbols-0823.md#sym-822153)

<a id="sym-822193"></a>

## DeviceNativeTask::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 73 · prototype

```
UE_API cti::continuable<int32> DeviceNativeTask::PreExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0823.md#sym-822140)

<a id="sym-822194"></a>

## DeviceNativeTask::PreExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 74 · prototype

```
UE_API void DeviceNativeTask::PreExec()
```

[Разбор связанной реализации](symbols-0823.md#sym-822165)

<a id="sym-822195"></a>

## DeviceNativeTask::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 75 · prototype

```
int32 DeviceNativeTask::Exec()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822196"></a>

## DeviceNativeTask::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 76 · prototype

```
UE_API cti::continuable<int32> DeviceNativeTask::ExecAsync(ENamedThreads::Type CallingThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0823.md#sym-822141)

<a id="sym-822197"></a>

## DeviceNativeTask::PostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 77 · prototype

```
UE_API void DeviceNativeTask::PostExec()
```

[Разбор связанной реализации](symbols-0823.md#sym-822167)

<a id="sym-822198"></a>

## DeviceNativeTask::WaitAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 78 · prototype

```
UE_API cti::continuable<int32> DeviceNativeTask::WaitAsync(ENamedThreads::Type ReturnThread=ENamedThreads::UnusedAnchor)
```

[Разбор связанной реализации](symbols-0823.md#sym-822168)

<a id="sym-822199"></a>

## DeviceNativeTask::GetTargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 80 · prototype

```
Device * DeviceNativeTask::GetTargetDevice() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822200"></a>

## DeviceNativeTask::CheckQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 83 · prototype

```
UE_API void DeviceNativeTask::CheckQueued(DeviceNativeTask * Ref)
```

[Разбор связанной реализации](symbols-0823.md#sym-822149)

<a id="sym-822201"></a>

## DeviceNativeTask::DebugVerifyDepsQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 84 · prototype

```
UE_API void DeviceNativeTask::DebugVerifyDepsQueued(const DeviceNativeTaskPtrVec & Queue,const DeviceNativeTaskPtrVec & AllItems)
```

Реализация для этой записи пока не установлена.

<a id="sym-822202"></a>

## DeviceNativeTask::FixPriorities

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 87 · prototype

```
UE_API void DeviceNativeTask::FixPriorities()
```

[Разбор связанной реализации](symbols-0823.md#sym-822159)

<a id="sym-822203"></a>

## DeviceNativeTask::GetExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 91 · prototype

```
UE_API ENamedThreads::Type DeviceNativeTask::GetExecutionThread() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822142)

Комментарий исходника

```
Waits for the _prev Task to finish before executing. Its the responsibility of the system
to ensure that both the _prev
```

<a id="sym-822204"></a>

## DeviceNativeTask::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 92 · prototype

```
UE_API FString DeviceNativeTask::GetName() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822144)

<a id="sym-822205"></a>

## DeviceNativeTask::GetDebugName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 93 · prototype

```
UE_API FString DeviceNativeTask::GetDebugName() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822143)

<a id="sym-822206"></a>

## DeviceNativeTask::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 94 · prototype

```
UE_API void DeviceNativeTask::Terminate()
```

[Разбор связанной реализации](symbols-0823.md#sym-822145)

<a id="sym-822207"></a>

## DeviceNativeTask::AddPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 96 · prototype

```
UE_API void DeviceNativeTask::AddPrev(DeviceNativeTaskPtr PrevTasks)
```

[Разбор связанной реализации](symbols-0823.md#sym-822163)

<a id="sym-822208"></a>

## DeviceNativeTask::AddPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 97 · prototype

```
UE_API void DeviceNativeTask::AddPrev(const DeviceNativeTaskPtrVec & Tasks)
```

[Разбор связанной реализации](symbols-0823.md#sym-822164)

<a id="sym-822209"></a>

## DeviceNativeTask::SetPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 98 · prototype

```
UE_API void DeviceNativeTask::SetPrev(const DeviceNativeTaskPtrVec & PrevTasks)
```

[Разбор связанной реализации](symbols-0823.md#sym-822162)

<a id="sym-822210"></a>

## DeviceNativeTask::SetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 99 · prototype

```
UE_API void DeviceNativeTask::SetPriority(int32 TaskPriority,bool AdjustPrev)
```

[Разбор связанной реализации](symbols-0823.md#sym-822148)

<a id="sym-822211"></a>

## DeviceNativeTask::IsHigherPriorityThan

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 100 · prototype

```
UE_API bool DeviceNativeTask::IsHigherPriorityThan(const DeviceNativeTask & RHS) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822146)

<a id="sym-822212"></a>

## DeviceNativeTask::CheckCyclicalDependency

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 102 · prototype

```
UE_API void DeviceNativeTask::CheckCyclicalDependency(std::unordered_set<DeviceNativeTask * > & TransferChain)
```

[Разбор связанной реализации](symbols-0823.md#sym-822155)

<a id="sym-822213"></a>

## DeviceNativeTask::DebugCompleteCheck

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 103 · prototype

```
UE_API bool DeviceNativeTask::DebugCompleteCheck()
```

[Разбор связанной реализации](symbols-0823.md#sym-822158)

<a id="sym-822214"></a>

## DeviceNativeTask::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 104 · function

```
bool DeviceNativeTask::IsAsync() const
```

AST · строки 104–104

```
104 Возвращает bIsAsync
```

<a id="sym-822215"></a>

## DeviceNativeTask::GetFuture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 109 · function

```
std::shared_future<int32> DeviceNativeTask::GetFuture()
```

Границы Ctags · строки 109–109

```
109 Возвращает Future
```

<a id="sym-822216"></a>

## DeviceNativeTask::GetActualThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 110 · function

```
size_t DeviceNativeTask::GetActualThreadId() const
```

AST · строки 110–110

```
110 Возвращает ThreadId
```

<a id="sym-822217"></a>

## DeviceNativeTask::GetTaskId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 111 · function

```
int64_t DeviceNativeTask::GetTaskId() const
```

AST · строки 111–111

```
111 Возвращает TaskId
```

<a id="sym-822218"></a>

## DeviceNativeTask::GetBatchId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 112 · function

```
int64_t DeviceNativeTask::GetBatchId() const
```

AST · строки 112–112

```
112 Возвращает BatchId
```

<a id="sym-822219"></a>

## DeviceNativeTask::SetBatchId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 113 · function

```
void DeviceNativeTask::SetBatchId(int64_t NewBatchId)
```

Выполняет присваивание BatchId из NewBatchId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в BatchId значение NewBatchId
```

<a id="sym-822220"></a>

## DeviceNativeTask::GetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 114 · function

```
int32 DeviceNativeTask::GetPriority() const
```

AST · строки 114–114

```
114 Возвращает Priority
```

<a id="sym-822221"></a>

## DeviceNativeTask::operator <

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 115 · function

```
bool DeviceNativeTask::operator <(const DeviceNativeTask & RHS) const
```

Результат определяет оператор < для левого операнда Priority и правого операнда RHS.Priority.

AST · строки 115–115

```
115 Возвращает Priority < RHS.Priority
```

<a id="sym-822222"></a>

## DeviceNativeTask::IsExecOnly

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 116 · function

```
bool DeviceNativeTask::IsExecOnly() const
```

AST · строки 116–116

```
116 Возвращает bExecOnly
```

<a id="sym-822223"></a>

## DeviceNativeTask::IsCulled

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 117 · function

```
bool DeviceNativeTask::IsCulled() const
```

AST · строки 117–117

```
117 Возвращает bIsCulled
```

<a id="sym-822224"></a>

## DeviceNativeTask::IsDone

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 118 · function

```
bool DeviceNativeTask::IsDone() const
```

AST · строки 118–118

```
118 Возвращает bIsDone || IsCulled()
```

<a id="sym-822225"></a>

## DeviceNativeTask::SetIsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 119 · function

```
void DeviceNativeTask::SetIsAsync(bool bIsAsyncIn)
```

Выполняет присваивание bIsAsync из bIsAsyncIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в bIsAsync значение bIsAsyncIn
```

<a id="sym-822226"></a>

## DeviceNativeTask::GetPrev

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 120 · function

```
const DeviceNativeTaskPtrVec & DeviceNativeTask::GetPrev() const
```

Границы Ctags · строки 120–120

```
120 Возвращает Prev
```

<a id="sym-822227"></a>

## DeviceNativeTask::IsTerminated

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 121 · function

```
bool DeviceNativeTask::IsTerminated() const
```

Возвращает результат bTerminate.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает bTerminate.load(std::memory_order_acquire)
```

<a id="sym-822228"></a>

## DeviceNativeTask_Generic::DeviceNativeTask_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 140 · prototype

```
UE_API DeviceNativeTask_Generic::DeviceNativeTask_Generic(Device * TargetDevice,FString TaskName,ENamedThreads::Type TaskThreadId=ENamedThreads::AnyThread,bool IsTaskAsync=false,int32 TaskPriority=(int32)E_Priority::kNormal)
```

[Разбор связанной реализации](symbols-0823.md#sym-822172)

<a id="sym-822229"></a>

## DeviceNativeTask_Generic::DeviceNativeTask_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 142 · prototype

```
UE_API DeviceNativeTask_Generic::DeviceNativeTask_Generic(DeviceNativeTaskPtrVec & PrevDeps,Device * TargetDevice,FString TaskName,ENamedThreads::Type TaskThreadId=ENamedThreads::AnyThread,bool IsTAskAsync=false,int32 TaskPriority=(int32)E_Priority::kNormal)
```

[Разбор связанной реализации](symbols-0823.md#sym-822173)

<a id="sym-822230"></a>

## DeviceNativeTask_Generic::GetTargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 145 · function

```
Device * DeviceNativeTask_Generic::GetTargetDevice() const
```

AST · строки 145–145

```
145 Возвращает Dev
```

<a id="sym-822231"></a>

## DeviceNativeTask_Generic::GetExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 149 · function

```
ENamedThreads::Type DeviceNativeTask_Generic::GetExecutionThread() const
```

AST · строки 149–149

```
149 Возвращает ThreadId
```

<a id="sym-822232"></a>

## DeviceNativeTask_Generic::GetThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 154 · function

```
ENamedThreads::Type & DeviceNativeTask_Generic::GetThreadId()
```

Границы Ctags · строки 154–154

```
154 Возвращает ThreadId
```

<a id="sym-822233"></a>

## DeviceNativeTask_Lambda::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 164 · prototype

```
UE_API int32 DeviceNativeTask_Lambda::Exec()
```

[Разбор связанной реализации](symbols-0823.md#sym-822175)

<a id="sym-822234"></a>

## DeviceNativeTask_Lambda::DeviceNativeTask_Lambda

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 167 · prototype

```
UE_API DeviceNativeTask_Lambda::DeviceNativeTask_Lambda(DeviceNativeTask_Lambda_Func LambdaCallback,Device * Dev,FString TaskName,ENamedThreads::Type TaskThreadId=ENamedThreads::AnyThread,bool IsTaskAsync=false,int32 TaskPriority=(int32)E_Priority::kNormal)
```

[Разбор связанной реализации](symbols-0823.md#sym-822174)

<a id="sym-822235"></a>

## DeviceNativeTask_Lambda::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 173 · prototype

```
UE_API std::shared_ptr<DeviceNativeTask> DeviceNativeTask_Lambda::Create(Device * device,int32 TaskPriority,FString TaskName,DeviceNativeTask_Lambda_Func callback)
```

[Разбор связанной реализации](symbols-0823.md#sym-822176)

Комментарий исходника

```

Static functions
```

<a id="sym-822236"></a>

## DeviceNativeTask_Lambda::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceNativeTask.h, строка 174 · prototype

```
UE_API std::shared_ptr<DeviceNativeTask> DeviceNativeTask_Lambda::Create(Device * device,ENamedThreads::Type threadId,bool isAsync,int32 TaskPriority,FString TaskName,DeviceNativeTask_Lambda_Func callback)
```

[Разбор связанной реализации](symbols-0823.md#sym-822177)

<a id="sym-822237"></a>

## DeviceObserverSource::AddBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 34 · prototype

```
UE_API void DeviceObserverSource::AddBuffer(const DeviceBuffer * Buffer,HashType Hash,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0822.md#sym-821948)

<a id="sym-822238"></a>

## DeviceObserverSource::RemoveBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 35 · prototype

```
UE_API void DeviceObserverSource::RemoveBuffer(const DeviceBuffer * buffer,HashType hash,HashType prevHash)
```

[Разбор связанной реализации](symbols-0822.md#sym-821949)

<a id="sym-822239"></a>

## DeviceObserverSource::Broadcast

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 49 · prototype

```
UE_API void DeviceObserverSource::Broadcast()
```

[Разбор связанной реализации](symbols-0822.md#sym-821950)

Комментарий исходника

```
Trigger the broadcast of the changes, this call is issued from the Device::Update function
```

<a id="sym-822240"></a>

## DeviceObserverSource::DeviceBuffersUpdated

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 52 · function

```
void DeviceObserverSource::DeviceBuffersUpdated(HashNDescArray && AddedBuffers,HashArray && RemovedBuffers)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-822241"></a>

## DeviceObserverSource::DeviceObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 55 · prototype

```
DeviceObserverSource::DeviceObserverSource()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-822242"></a>

## DeviceObserverSource::~DeviceObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 56 · prototype

```
DeviceObserverSource::~DeviceObserverSource()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-822243"></a>

## DeviceObserverSource::GetVersion

Plugins/TextureGraph/Source/TextureGraphEngine/Device/DeviceObserverSource.h, строка 58 · function

```
uint32 DeviceObserverSource::GetVersion() const
```

AST · строки 58–58

```
58 Возвращает Version
```

<a id="sym-822244"></a>

## DeviceBuffer_Disk::DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 7 · function

```
DeviceBuffer_Disk::DeviceBuffer_Disk(Device_Disk * Dev,RawBufferPtr NewRawObj)
```

AST · строки 7–11

```
8 Инициализирует — : DeviceBuffer(Dev, NewRawObj) , RawObj(NewRawObj)
10 Пустое тело функции.
```

<a id="sym-822245"></a>

## DeviceBuffer_Disk::DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 13 · function

```
DeviceBuffer_Disk::DeviceBuffer_Disk(Device_Disk * Dev,BufferDescriptor Desc,CHashPtr HashValue)
```

AST · строки 13–16

```
14 Инициализирует — : DeviceBuffer(Dev, Desc, HashValue)
15 Пустое тело функции.
```

<a id="sym-822246"></a>

## DeviceBuffer_Disk::~DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 18 · function

```
DeviceBuffer_Disk::~DeviceBuffer_Disk()
```

Выполняет присваивание RawObj из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в RawObj значение nullptr
```

<a id="sym-822247"></a>

## DeviceBuffer_Disk::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 23 · function

```
bool DeviceBuffer_Disk::IsCompatible(Device * Dev) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–27

```
26 Возвращает true
```

<a id="sym-822248"></a>

## DeviceBuffer_Disk::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 29 · function

```
AsyncBufferResultPtr DeviceBuffer_Disk::TransferFrom(DeviceBufferRef & Source)
```

AST · строки 29–42

```
31 Возвращает Source->Raw() .then([this, Source](RawBufferPtr NewRawObj) { RawObj = NewRawObj; FString filename = Device_Disk::Get()->GetCacheFilename(RawObj->Hash()->Value()); return RawObj->WriteToFile(filename); }) .then([this](RawBuffer*) { return std::make_shared<BufferResult>(); })
```

<a id="sym-822249"></a>

## DeviceBuffer_Disk::TransferFrom::__anon70782e8e0102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 33 · function

```
DeviceBuffer_Disk::TransferFrom::__anon70782e8e0102(RawBufferPtr NewRawObj)
```

Лямбда AST · строки 33–37

```
32 Захват лямбды — [this, Source]
34 Записывает в RawObj значение NewRawObj
35 Объявляет — FString filename = Device_Disk::Get()->GetCacheFilename(RawObj->Hash()->Value());
36 Возвращает RawObj->WriteToFile(filename)
```

<a id="sym-822250"></a>

## DeviceBuffer_Disk::TransferFrom::__anon70782e8e0202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 39 · function

```
DeviceBuffer_Disk::TransferFrom::__anon70782e8e0202(RawBuffer*)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-822251"></a>

## DeviceBuffer_Disk::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 44 · function

```
RawBufferPtr DeviceBuffer_Disk::Raw_Now()
```

AST · строки 44–47

```
46 Возвращает RawObj
```

<a id="sym-822252"></a>

## DeviceBuffer_Disk::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 49 · function

```
size_t DeviceBuffer_Disk::MemSize() const
```

AST · строки 49–55

```
51 Если (!RawObj)
52   Возвращает 0
54 Возвращает RawObj->GetLength()
```

<a id="sym-822253"></a>

## DeviceBuffer_Disk::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 57 · function

```
AsyncBufferResultPtr DeviceBuffer_Disk::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 57–62

```
60 Вызывает check(false)
61 Выбрасывает исключение — throw std::runtime_error("DeviceBuffer_Disk is unbindable");
```

<a id="sym-822254"></a>

## DeviceBuffer_Disk::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 64 · function

```
DeviceBuffer * DeviceBuffer_Disk::CreateFromRaw(RawBufferPtr NewRawObj)
```

AST · строки 64–67

```
66 Возвращает new DeviceBuffer_Disk(static_cast<Device_Disk*>(OwnerDevice), NewRawObj)
```

<a id="sym-822255"></a>

## DeviceBuffer_Disk::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.cpp, строка 69 · function

```
DeviceBuffer * DeviceBuffer_Disk::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

AST · строки 69–72

```
71 Возвращает new DeviceBuffer_Disk(static_cast<Device_Disk*>(OwnerDevice), NewDesc, NewHashValue)
```

<a id="sym-822256"></a>

## DeviceBuffer_Disk::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 22 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Disk::CreateFromRaw(RawBufferPtr NewRawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822254)

<a id="sym-822257"></a>

## DeviceBuffer_Disk::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 23 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Disk::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822255)

<a id="sym-822258"></a>

## DeviceBuffer_Disk::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 25 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Disk::TransferFrom(DeviceBufferRef & Source)
```

[Разбор связанной реализации](symbols-0823.md#sym-822248)

<a id="sym-822259"></a>

## DeviceBuffer_Disk::DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 28 · prototype

```
UE_API DeviceBuffer_Disk::DeviceBuffer_Disk(Device_Disk * Dev,BufferDescriptor Desc,CHashPtr HashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822245)

<a id="sym-822260"></a>

## DeviceBuffer_Disk::DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 29 · prototype

```
UE_API DeviceBuffer_Disk::DeviceBuffer_Disk(Device_Disk * Dev,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822244)

<a id="sym-822261"></a>

## DeviceBuffer_Disk::~DeviceBuffer_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 30 · prototype

```
UE_API DeviceBuffer_Disk::~DeviceBuffer_Disk()
```

[Разбор связанной реализации](symbols-0823.md#sym-822246)

<a id="sym-822262"></a>

## DeviceBuffer_Disk::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 35 · prototype

```
UE_API RawBufferPtr DeviceBuffer_Disk::Raw_Now()
```

[Разбор связанной реализации](symbols-0823.md#sym-822251)

Комментарий исходника

```

DeviceBuffer implementation
```

<a id="sym-822263"></a>

## DeviceBuffer_Disk::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 36 · prototype

```
UE_API size_t DeviceBuffer_Disk::MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822252)

<a id="sym-822264"></a>

## DeviceBuffer_Disk::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 37 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Disk::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822253)

<a id="sym-822265"></a>

## DeviceBuffer_Disk::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/DeviceBuffer_Disk.h, строка 41 · prototype

```
UE_API bool DeviceBuffer_Disk::IsCompatible(Device * Dev) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822247)

Комментарий исходника

```
With base implementations
virtual void					Release() override;
```

<a id="sym-822266"></a>

## Device_Disk::Device_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 8 · function

```
Device_Disk::Device_Disk()
```

AST · строки 8–20

```
8 Инициализирует — : Device_Mem(DeviceType::Disk, new DeviceBuffer_Disk(this, BufferDescriptor(), std::make_shared<CHash>(0xDeadBeef, true)))
10 Записывает в ShouldPrintStats значение false
11 Записывает в MaxThreads значение FTaskGraphInterface::Get().GetNumWorkerThreads()
14 Записывает в MaxMemory значение 1 * 1024 * 1024 * 1024
16 Записывает в MinLastUsageDuration значение DefaultMinLastUsageDuration * 100
19 Записывает в BaseDir значение FPlatformProcess::UserTempDir()
```

<a id="sym-822267"></a>

## Device_Disk::~Device_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 22 · function

```
Device_Disk::~Device_Disk()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-822268"></a>

## Device_Disk::SetBaseDirectory

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 26 · function

```
FString Device_Disk::SetBaseDirectory(const FString & InBaseDir,bool MigrateExisting)
```

AST · строки 26–36

```
28 Объявляет — FString PrevBaseDir = BaseDir;
29 Записывает в BaseDir значение InBaseDir
31 Вызывает check(FPaths::ValidatePath(BaseDir))
35 Возвращает PrevBaseDir
```

<a id="sym-822269"></a>

## Device_Disk::GetCacheFilename

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 38 · function

```
FString Device_Disk::GetCacheFilename(HashType HashValue) const
```

AST · строки 38–42

```
40 Объявляет — FString CacheFilename = FPaths::Combine(BaseDir, FString::Printf(TEXT("%llu"), HashValue));
41 Возвращает CacheFilename
```

<a id="sym-822270"></a>

## Device_Disk::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 44 · function

```
void Device_Disk::Update(float Delta)
```

AST · строки 44–48

```
46 Вызывает check(IsInGameThread())
47 Вызывает Device::Update(Delta)
```

<a id="sym-822271"></a>

## Device_Disk::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.cpp, строка 50 · function

```
Device_Disk * Device_Disk::Get()
```

AST · строки 50–55

```
52 Объявляет — Device* Dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Disk);
53 Вызывает check(Dev)
54 Возвращает static_cast<Device_Disk*>(Dev)
```

<a id="sym-822272"></a>

## Device_Disk::Device_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 15 · prototype

```
UE_API Device_Disk::Device_Disk()
```

[Разбор связанной реализации](symbols-0823.md#sym-822266)

<a id="sym-822273"></a>

## Device_Disk::~Device_Disk

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 16 · prototype

```
UE_API Device_Disk::~Device_Disk()
```

[Разбор связанной реализации](symbols-0823.md#sym-822267)

<a id="sym-822274"></a>

## Device_Disk::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 18 · function

```
FString Device_Disk::Name() const
```

AST · строки 18–18

```
18 Возвращает "Device_Disk"
```

<a id="sym-822275"></a>

## Device_Disk::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 19 · prototype

```
UE_API void Device_Disk::Update(float Delta)
```

[Разбор связанной реализации](symbols-0823.md#sym-822270)

<a id="sym-822276"></a>

## Device_Disk::SetBaseDirectory

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 20 · prototype

```
UE_API FString Device_Disk::SetBaseDirectory(const FString & InBaseDir,bool MigrateExisting=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822268)

<a id="sym-822277"></a>

## Device_Disk::GetCacheFilename

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 21 · prototype

```
UE_API FString Device_Disk::GetCacheFilename(HashType HashValue) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822269)

<a id="sym-822278"></a>

## Device_Disk::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 26 · prototype

```
UE_API Device_Disk * Device_Disk::Get()
```

[Разбор связанной реализации](symbols-0823.md#sym-822271)

Комментарий исходника

```

Static functions
```

<a id="sym-822279"></a>

## Device_Disk::GetBaseDirectory

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Disk/Device_Disk.h, строка 31 · function

```
const FString & Device_Disk::GetBaseDirectory() const
```

Границы Ctags · строки 31–31

```
31 Возвращает BaseDir
```

<a id="sym-822280"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 13 · function

```
DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,BufferDescriptor Desc,CHashPtr NewHashValue)
```

AST · строки 13–16

```
14 Инициализирует — : DeviceBuffer(Dev, Desc, NewHashValue)
15 Пустое тело функции.
```

<a id="sym-822281"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 18 · function

```
DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,TexPtr TextureObj,RawBufferPtr RawObj)
```

AST · строки 18–22

```
19 Инициализирует — : DeviceBuffer(Dev, RawObj) , Texture(TextureObj)
21 Пустое тело функции.
```

<a id="sym-822282"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 24 · function

```
DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,TexPtr TextureObj,BufferDescriptor Desc,CHashPtr NewHashValue)
```

AST · строки 24–28

```
25 Инициализирует — : DeviceBuffer(Dev, Desc, NewHashValue) , Texture(TextureObj)
27 Пустое тело функции.
```

<a id="sym-822283"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 30 · function

```
DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,RawBufferPtr RawObj)
```

AST · строки 30–33

```
31 Инициализирует — : DeviceBuffer(Dev, RawObj)
32 Пустое тело функции.
```

<a id="sym-822284"></a>

## DeviceBuffer_FX::~DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 35 · function

```
DeviceBuffer_FX::~DeviceBuffer_FX()
```

AST · строки 35–39

```
37 Вызывает UE_LOGF(LogDevice, VeryVerbose, "DeviceBuffer_FX Destructor: %ls [NewHashValue: %llu, this: 0x%p]", *Desc.Name, HashValue->Value(), this)
38 Вызывает check(!Texture || Texture.use_count() > 0)
```

<a id="sym-822285"></a>

## DeviceBuffer_FX::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 41 · function

```
RawBufferPtr DeviceBuffer_FX::Raw_Now()
```

AST · строки 41–54

```
43 Если (RawData)
44   Возвращает RawData
46 Вызывает check(!TextureGraphEngine::IsDestroying())
47 Вызывает check(IsInRenderingThread())
48 Вызывает check(Desc.IsValid())
50 Записывает в RawData значение Texture->Raw(&Desc)
51 Вызывает check(RawData)
53 Возвращает RawData
```

<a id="sym-822286"></a>

## DeviceBuffer_FX::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 56 · function

```
size_t DeviceBuffer_FX::MemSize() const
```

AST · строки 56–59

```
58 Возвращает RawData ? RawData->GetLength() : 0
```

<a id="sym-822287"></a>

## DeviceBuffer_FX::DeviceNative_MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 61 · function

```
size_t DeviceBuffer_FX::DeviceNative_MemSize() const
```

AST · строки 61–66

```
63 Если (Texture)
64   Возвращает Texture->GetMemSize()
65 Возвращает 0
```

<a id="sym-822288"></a>

## DeviceBuffer_FX::ReleaseNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 68 · function

```
void DeviceBuffer_FX::ReleaseNative()
```

AST · строки 68–84

```
70 Вызывает UE_LOGF(LogDevice, VeryVerbose, "DeviceBuffer_FX ReleaseNative: %ls [Mem: %llu, N-Mem: %llu, Dim: %dx%d]", *Desc.Name, MemSize(), DeviceNative_MemSize(), Desc.Width, Desc.Height)
73 Если (Texture && bMarkedForCollection)
79   Если (!TextureGraphEngine::IsDestroying())
80     Вызывает (static_cast<Device_FX*>(OwnerDevice))->MarkForCollection(Texture)
83 Записывает в Texture значение nullptr
```

<a id="sym-822289"></a>

## DeviceBuffer_FX::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 86 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::UpdateRaw(RawBufferPtr RawObj)
```

AST с фрагментами · строки 86–123

```
89 Вызывает check(!RawData)
91 Если (Texture)
93   Если (Texture->IsRenderTarget())
95     Вызывает Device_FX::Get()->MarkForCollection(Texture)
96     Записывает в Texture значение nullptr
100 Записывает в RawData значение RawObj
102 Возвращает cti::make_continuable<BufferResultPtr>([this, RawObj](auto&& UpdatePromise) { DeviceBuffer::UpdateRaw(RawObj).then([this, FWD_PROMISE(UpdatePromise)](BufferResultPtr Result) mutable { if (Texture) { Util::OnGameThread([this, Result, FWD_PROMISE(UpdatePromise)]() mutable { Texture->UpdateRaw(RawData); UpdatePromise.set_value(Result); }); return; } AllocateTexture().then([this, FWD_PROMISE(UpdatePromise)](BufferResultPtr Result) mutable { UpdatePromise.set_value(Result); }); }); })
```

<a id="sym-822290"></a>

## DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 103 · function

```
DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102(auto&& UpdatePromise)
```

Лямбда AST с фрагментами · строки 103–122

```
102 Захват лямбды — [this, RawObj]
104 Вызывает DeviceBuffer::UpdateRaw(RawObj).then([this, FWD_PROMISE(UpdatePromise)](BufferResultPtr Result) mutable { if (Texture) { Util::OnGameThread([this, Result, FWD_PROMISE(UpdatePromise)]() mutable { Texture->UpdateRaw(RawData); UpdatePromise.set_value(Result); }); return; } AllocateTexture().then([this, FWD_PROMISE(UpdatePromise)](BufferResultPtr Result) mutable { UpdatePromise.set_value(Result); }); })
```

<a id="sym-822291"></a>

## DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 105 · function

```
DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202(BufferResultPtr Result)
```

Лямбда AST с фрагментами · строки 105–121

```
104 Захват лямбды — [this, FWD_PROMISE
106 Если (Texture)
108   Вложенное определение — Util::OnGameThread([this, Result, FWD_PROMISE(UpdatePromise)]() mutable
112   Фрагмент с неоднозначным синтаксисом — )
112   Операция — ;
114   Завершает вызов без значения
117 Вызывает AllocateTexture().then([this, FWD_PROMISE(UpdatePromise)](BufferResultPtr Result) mutable { UpdatePromise.set_value(Result); })
```

<a id="sym-822292"></a>

## DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202::__anon2eb40eb40302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 109 · function

```
DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202::__anon2eb40eb40302()
```

Тело лямбды · строки 109–112

```
110 Вызывает Texture->UpdateRaw(RawData)
111 Вызывает UpdatePromise.set_value(Result)
```

<a id="sym-822293"></a>

## DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202::__anon2eb40eb40402

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 118 · function

```
DeviceBuffer_FX::UpdateRaw::__anon2eb40eb40102::__anon2eb40eb40202::__anon2eb40eb40402(BufferResultPtr Result)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this, FWD_PROMISE
119 Вызывает UpdatePromise.set_value(Result)
```

<a id="sym-822294"></a>

## DeviceBuffer_FX::AllocateTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 125 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::AllocateTexture()
```

AST · строки 125–145

```
127 Если (Texture)
129   Вызывает UE_LOGF(LogDevice, VeryVerbose, "Already cached texture: %ls", *Desc.Name)
130   Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
133 Вызывает check(RawData)
134 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Read BIND: %ls", *Desc.Name)
136 Вызывает check(IsInGameThread())
138 Объявляет — TexDescriptor TextureDesc(RawData->GetDescriptor());
139 Записывает в Texture значение std::make_shared<Tex>(TextureDesc)
140 Возвращает Texture->LoadRaw(RawData).then([this]() mutable { check(Texture && Texture->GetTexture()); return std::make_shared<BufferResult>(); })
```

<a id="sym-822295"></a>

## DeviceBuffer_FX::AllocateTexture::__anon2eb40eb40502

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 141 · function

```
DeviceBuffer_FX::AllocateTexture::__anon2eb40eb40502()
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this]
142 Вызывает check(Texture && Texture->GetTexture())
143 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-822296"></a>

## DeviceBuffer_FX::AllocateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 147 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::AllocateRenderTarget()
```

AST · строки 147–162

```
150 Если (Texture && Texture->IsRenderTarget())
151   Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
153 Вызывает check(!RawData)
154 Вызывает check(Desc.Width > 0 && Desc.Height > 0)
156 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Write BIND: %ls", *Desc.Name)
158 Объявляет — auto TextureObj = Device_FX::Get()->AllocateRenderTarget(Desc);
159 Вызывает UpdateRenderTarget(TextureObj)
161 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822297"></a>

## DeviceBuffer_FX::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 164 · function

```
AsyncPrepareResult DeviceBuffer_FX::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

AST · строки 164–196

```
166 Вызывает check(IsInGameThread())
168 Если (BindInfo.bIsCombined)
170   Если (!Texture || !Texture->IsArray())
172     Записывает в Texture значение Device_FX::Get()->AllocateRenderTargetArray(Desc, BindInfo.NumTilesX, BindInfo.NumTilesY)
173     Возвращает cti::make_ready_continuable(0)
178 Если (Texture && Texture->GetTexture())
179   Возвращает cti::make_ready_continuable(0)
181 Вызывает check(BindInfo.bWriteTarget)
183 Если (!BindInfo.bStaticBuffer)
185   Записывает в Texture значение Device_FX::Get()->AllocateRenderTarget(Desc)
186   Возвращает cti::make_ready_continuable(0)
189 Объявляет — TexDescriptor TextureDesc(Desc);
190 Записывает в Texture значение std::make_shared<Tex>(TextureDesc)
192 Возвращает Texture->LoadRaw(nullptr).then([=](ActionResultPtr Result) { return 0; })
```

<a id="sym-822298"></a>

## DeviceBuffer_FX::PrepareForWrite::__anon2eb40eb40602

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 193 · function

```
DeviceBuffer_FX::PrepareForWrite::__anon2eb40eb40602(ActionResultPtr Result)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [=]
194 Возвращает 0
```

<a id="sym-822299"></a>

## DeviceBuffer_FX::UpdateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 198 · function

```
void DeviceBuffer_FX::UpdateRenderTarget(TexPtr TextureObj)
```

AST · строки 198–225

```
200 Вызывает check(IsInGameThread())
202 Записывает в Texture значение TextureObj
208 Ветка препроцессора — #if 0 /// To be deprecated at some point
209   Вызывает check(_tex->RenderTarget()->Resource)
210   Вызывает DeviceNativeTask_Lambda::Create(_ownerDevice, [this]() -> int32 { UTextureRenderTarget2D* rt = _tex->RenderTarget(); rt->Resource->InitResource(); FTextureRenderTarget2DResource* rtRes = (FTextureRenderTarget2DResource*)rt->GetRenderTargetResource(); check(rtRes); FTextureRHIRef rhiTexture = rtRes->GetTextureRHI(); check(rhiTexture); rt->UpdateResourceImmediate(); return 0; })
```

<a id="sym-822300"></a>

## DeviceBuffer_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 227 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST с фрагментами · строки 227–260

```
229 Вызывает check(IsInGameThread())
230 Вызывает check(Transform || BindInfo.bWriteTarget)
232 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Try Bind: %ls", *Desc.Name)
234 Вызывает Touch(BindInfo.BatchId)
237 Возвращает (!BindInfo.bWriteTarget ? AllocateTexture() : AllocateRenderTarget()) .then([this, Transform, BindInfo](BufferResultPtr Result) { check(Texture); check(IsInGameThread()) if (!BindInfo.bWriteTarget) { const RenderMaterial* mat = static_cast<const RenderMaterial*>(Transform); check(mat); check(!BindInfo.Target.IsEmpty()); mat->SetTexture(*BindInfo.Target, Texture); } else { /// Make sure it has a render target and a resource attached with it check(Texture->IsRenderTarget() && Texture->GetRenderTarget()->GetResource()); } return Result; })
```

<a id="sym-822301"></a>

## DeviceBuffer_FX::Bind::__anon2eb40eb40702

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 239 · function

```
DeviceBuffer_FX::Bind::__anon2eb40eb40702(BufferResultPtr Result)
```

Лямбда AST с фрагментами · строки 239–259

```
238 Захват лямбды — [this, Transform, BindInfo]
240 Вызывает check(Texture)
241 Объявляет — check(IsInGameThread())
243 Если (!BindInfo.bWriteTarget)
245   Объявляет — const RenderMaterial* mat = static_cast<const RenderMaterial*>(Transform);
247   Вызывает check(mat)
248   Вызывает check(!BindInfo.Target.IsEmpty())
250   Вызывает mat->SetTexture(*BindInfo.Target, Texture)
252 Иначе
255   Вызывает check(Texture->IsRenderTarget() && Texture->GetRenderTarget()->GetResource())
258 Возвращает Result
```

<a id="sym-822302"></a>

## DeviceBuffer_FX::CopyFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 262 · function

```
DeviceBuffer * DeviceBuffer_FX::CopyFrom(DeviceBuffer * RHS)
```

AST · строки 262–267

```
265 Записывает в *this значение *(static_cast<DeviceBuffer_FX*>(RHS))
266 Возвращает this
```

<a id="sym-822303"></a>

## DeviceBuffer_FX::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 269 · function

```
DeviceBuffer * DeviceBuffer_FX::CreateFromRaw(RawBufferPtr RawObj)
```

AST · строки 269–272

```
271 Возвращает new DeviceBuffer_FX(static_cast<Device_FX*>(OwnerDevice), RawObj)
```

<a id="sym-822304"></a>

## DeviceBuffer_FX::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 274 · function

```
DeviceBuffer * DeviceBuffer_FX::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

AST · строки 274–277

```
276 Возвращает new DeviceBuffer_FX(static_cast<Device_FX*>(OwnerDevice), NewDesc, NewHashValue)
```

<a id="sym-822305"></a>

## DeviceBuffer_FX::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 279 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::TransferFrom(DeviceBufferRef & Source)
```

AST · строки 279–295

```
281 Вызывает check(IsInGameThread())
283 Возвращает Source->Raw() .then([this](RawBufferPtr RawObj) mutable { RawData = RawObj; return RawData->LoadRawBuffer(true); }) .then([this, Source](RawBuffer*) { /// Now that we have a RawObj buffer we can create a texture out of it check(IsInGameThread()); return AllocateTexture(); })
```

<a id="sym-822306"></a>

## DeviceBuffer_FX::TransferFrom::__anon2eb40eb40802

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 285 · function

```
DeviceBuffer_FX::TransferFrom::__anon2eb40eb40802(RawBufferPtr RawObj)
```

Лямбда AST · строки 285–288

```
284 Захват лямбды — [this]
286 Записывает в RawData значение RawObj
287 Возвращает RawData->LoadRawBuffer(true)
```

<a id="sym-822307"></a>

## DeviceBuffer_FX::TransferFrom::__anon2eb40eb40902

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 290 · function

```
DeviceBuffer_FX::TransferFrom::__anon2eb40eb40902(RawBuffer*)
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [this, Source]
292 Вызывает check(IsInGameThread())
293 Возвращает AllocateTexture()
```

<a id="sym-822308"></a>

## DeviceBuffer_FX::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 297 · function

```
CHashPtr DeviceBuffer_FX::CalcHash()
```

AST · строки 297–324

```
299 Если (HashValue && HashValue->IsFinal())
300   Возвращает HashValue
302 Если (!RawData)
305   Если (HashValue)
309     Если (!Texture || (Texture && Texture->IsRenderTarget()))
310       Возвращает HashValue
314   Если (!IsInRenderingThread())
315     Возвращает HashValue
318   Записывает в RawData значение Texture->Raw()
321 Записывает в HashValue значение RawData->Hash()
323 Возвращает HashValue
```

<a id="sym-822309"></a>

## DeviceBuffer_FX::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 326 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 326–339

```
328 Вызывает check(IsInGameThread())
330 Если (BindInfo.bWriteTarget)
332   Вызывает UE_LOGF(LogDevice, Log, "Write UN-BIND: %ls", *Desc.Name)
334   Если (Texture->GetDescriptor().bMipMaps)
335     Вызывает Texture->GenerateMips()
338 Возвращает DeviceBuffer::Unbind(Transform, BindInfo)
```

<a id="sym-822310"></a>

## DeviceBuffer_FX::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 341 · function

```
bool DeviceBuffer_FX::IsNull() const
```

AST · строки 341–344

```
343 Возвращает DeviceBuffer::IsNull() || !Texture || Texture->IsNull()
```

<a id="sym-822311"></a>

## DeviceBuffer_FX::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.cpp, строка 346 · function

```
AsyncBufferResultPtr DeviceBuffer_FX::Flush(const ResourceBindInfo & BindInfo)
```

AST · строки 346–385

```
348 Вызывает check(IsInRenderingThread())
349 Вызывает check(!RawData)
350 Вызывает check(Texture && Texture->IsRenderTarget())
352 Вызывает UE_LOGF(LogDevice, Warning, "Flushing buffer: %ls [this = %p][RT = 0x%p]", *Desc.Name, this, Texture->GetRenderTarget())
355 Записывает в RawData значение Texture->Raw()
356 Записывает в HashValue значение RawData->Hash()
384 Возвращает DeviceBuffer::Flush(BindInfo)
```

<a id="sym-822312"></a>

## DeviceBuffer_FX::AllocateTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 21 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::AllocateTexture()
```

[Разбор связанной реализации](symbols-0823.md#sym-822294)

<a id="sym-822313"></a>

## DeviceBuffer_FX::AllocateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 22 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::AllocateRenderTarget()
```

[Разбор связанной реализации](symbols-0823.md#sym-822296)

<a id="sym-822314"></a>

## DeviceBuffer_FX::UpdateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 23 · prototype

```
UE_API void DeviceBuffer_FX::UpdateRenderTarget(TexPtr TextureObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822299)

<a id="sym-822315"></a>

## DeviceBuffer_FX::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 25 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_FX::CreateFromRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822303)

<a id="sym-822316"></a>

## DeviceBuffer_FX::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 26 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_FX::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822304)

<a id="sym-822317"></a>

## DeviceBuffer_FX::CopyFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 27 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_FX::CopyFrom(DeviceBuffer * RHS)
```

[Разбор связанной реализации](symbols-0823.md#sym-822302)

<a id="sym-822318"></a>

## DeviceBuffer_FX::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 28 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::UpdateRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822289)

<a id="sym-822319"></a>

## DeviceBuffer_FX::CalcHash

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 30 · prototype

```
UE_API CHashPtr DeviceBuffer_FX::CalcHash()
```

[Разбор связанной реализации](symbols-0823.md#sym-822308)

<a id="sym-822320"></a>

## DeviceBuffer_FX::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 32 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::TransferFrom(DeviceBufferRef & Source)
```

[Разбор связанной реализации](symbols-0823.md#sym-822305)

<a id="sym-822321"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 35 · prototype

```
UE_API DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,BufferDescriptor Desc,CHashPtr NewHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822280)

<a id="sym-822322"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 36 · prototype

```
UE_API DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,TexPtr TextureObj,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822281)

<a id="sym-822323"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 37 · prototype

```
UE_API DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,TexPtr TextureObj,BufferDescriptor Desc,CHashPtr NewHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822282)

<a id="sym-822324"></a>

## DeviceBuffer_FX::DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 38 · prototype

```
UE_API DeviceBuffer_FX::DeviceBuffer_FX(Device_FX * Dev,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822283)

<a id="sym-822325"></a>

## DeviceBuffer_FX::~DeviceBuffer_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 39 · prototype

```
UE_API DeviceBuffer_FX::~DeviceBuffer_FX()
```

[Разбор связанной реализации](symbols-0823.md#sym-822284)

<a id="sym-822326"></a>

## DeviceBuffer_FX::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 44 · prototype

```
UE_API RawBufferPtr DeviceBuffer_FX::Raw_Now()
```

[Разбор связанной реализации](symbols-0823.md#sym-822285)

Комментарий исходника

```

DeviceBuffer Implementation
```

<a id="sym-822327"></a>

## DeviceBuffer_FX::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 45 · prototype

```
UE_API size_t DeviceBuffer_FX::MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822286)

<a id="sym-822328"></a>

## DeviceBuffer_FX::DeviceNative_MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 46 · prototype

```
UE_API size_t DeviceBuffer_FX::DeviceNative_MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822287)

<a id="sym-822329"></a>

## DeviceBuffer_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 47 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822300)

<a id="sym-822330"></a>

## DeviceBuffer_FX::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 48 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::Unbind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822309)

<a id="sym-822331"></a>

## DeviceBuffer_FX::Flush

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 49 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_FX::Flush(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822311)

<a id="sym-822332"></a>

## DeviceBuffer_FX::PrepareForWrite

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 50 · prototype

```
UE_API AsyncPrepareResult DeviceBuffer_FX::PrepareForWrite(const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822297)

<a id="sym-822333"></a>

## DeviceBuffer_FX::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 51 · prototype

```
UE_API bool DeviceBuffer_FX::IsNull() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822310)

<a id="sym-822334"></a>

## DeviceBuffer_FX::ReleaseNative

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 53 · prototype

```
UE_API void DeviceBuffer_FX::ReleaseNative()
```

[Разбор связанной реализации](symbols-0823.md#sym-822288)

<a id="sym-822335"></a>

## DeviceBuffer_FX::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/DeviceBuffer_FX.h, строка 58 · function

```
TexPtr DeviceBuffer_FX::GetTexture()
```

AST · строки 58–58

```
58 Возвращает Texture
```

<a id="sym-822336"></a>

## Device_FX::Device_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 34 · function

```
Device_FX::Device_FX()
```

AST · строки 34–39

```
34 Инициализирует — : Device(DeviceType::FX, new DeviceBuffer_FX(this, BufferDescriptor(), std::make_shared<CHash>(0xDeadBeef, true)))
36 Записывает в ShouldPrintStats значение false
37 Записывает в ExecThreadType значение ENamedThreads::ActualRenderingThread
38 Записывает в RendererModule значение FModuleManager::GetModulePtr<IRendererModule>("Renderer")
```

<a id="sym-822337"></a>

## Device_FX::~Device_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 41 · function

```
Device_FX::~Device_FX()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-822338"></a>

## Device_FX::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 45 · function

```
void Device_FX::Free()
```

AST · строки 45–55

```
48 Вызывает FreeCacheInternal(RTCache)
49 Вызывает FreeCacheInternal(RTArrayCache)
51 Вызывает FreeRTList(RTUsed)
52 Вызывает GCTextures()
54 Вызывает Device::Free()
```

<a id="sym-822339"></a>

## Device_FX::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 57 · function

```
void Device_FX::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 57–87

```
59 Перебор — for (auto Iter : RTCache)
61   Объявляет — RTList* List = Iter.second;
62   Если (List)
64     Перебор — for (auto& RT : *List)
66       Вызывает Collector.AddReferencedObject(RT)
71 Перебор — for (auto Iter : RTArrayCache)
73   Объявляет — RTList* List = Iter.second;
74   Если (List)
76     Перебор — for (auto& RT : *List)
78       Вызывает Collector.AddReferencedObject(RT)
83 Перебор — for (auto& RT : RTUsed)
85   Вызывает Collector.AddReferencedObject(RT)
```

<a id="sym-822340"></a>

## Device_FX::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 89 · function

```
FString Device_FX::GetReferencerName() const
```

Возвращает результат Name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Name()
```

<a id="sym-822341"></a>

## Device_FX::FreeCacheInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 94 · function

```
void Device_FX::FreeCacheInternal(RenderTargetCache & TargetRTCache)
```

AST · строки 94–113

```
96 Перебор — for (auto Iter : TargetRTCache)
98   Объявляет — RTList* List = Iter.second;
99   Если (List)
101     Перебор — for (UTextureRenderTarget2D* RT : *List)
103       Вызывает check(RT)
106     Вызывает List->clear()
108     Операция — delete List
112 Вызывает TargetRTCache.clear()
```

<a id="sym-822342"></a>

## Device_FX::FreeRTList

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 115 · function

```
void Device_FX::FreeRTList(RTList & RTList)
```

Передаёт управление RTList.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–123

```
122 Вызывает RTList.clear()
```

<a id="sym-822343"></a>

## Device_FX::Use

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 125 · function

```
cti::continuable<int32> Device_FX::Use() const
```

AST · строки 125–141

```
127 Если (IsInRenderingThread())
129   Вызывает const_cast<Device_FX*>(this)->CallDeviceUpdate()
130   Возвращает cti::make_ready_continuable(0)
133 Возвращает cti::make_continuable<int32>([this](auto&& Promise) mutable { ENQUEUE_RENDER_COMMAND(SceneDrawCompletion)([this, Promise = std::forward<decltype(Promise)>(Promise)](FRHICommandListImmediate& DevRHI) mutable { const_cast<Device_FX*>(this)->CallDeviceUpdate(); // OK as long as the type object isn't const Promise.set_value(0); }); })
```

<a id="sym-822344"></a>

## Device_FX::Use::__anonb57e687a0102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 134 · function

```
Device_FX::Use::__anonb57e687a0102(auto&& Promise)
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [this]
135 Вызывает ENQUEUE_RENDER_COMMAND(SceneDrawCompletion)([this, Promise = std::forward<decltype(Promise)>(Promise)](FRHICommandListImmediate& DevRHI) mutable { const_cast<Device_FX*>(this)->CallDeviceUpdate(); // OK as long as the type object isn't const Promise.set_value(0); })
```

<a id="sym-822345"></a>

## Device_FX::Use::__anonb57e687a0102::__anonb57e687a0202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 136 · function

```
Device_FX::Use::__anonb57e687a0102::__anonb57e687a0202(FRHICommandListImmediate& DevRHI)
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [this, Promise = std::forward<decltype(Promise)>(Promise)]
137 Вызывает const_cast<Device_FX*>(this)->CallDeviceUpdate()
138 Вызывает Promise.set_value(0)
```

<a id="sym-822346"></a>

## Device_FX::GetStatArray

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 143 · function

```
void Device_FX::GetStatArray(TArray<FString> & ResourceArrayTiled,TArray<FString> & ResourceArrayUnTiled,TArray<FString> & TooltipListTiled,TArray<FString> & TooltipListUnTiled,FString & TotalStats)
```

AST · строки 143–195

```
149 Объявляет — size_t RTMemUnused = 0;
150 Объявляет — size_t RTCountUnused = 0;
151 Объявляет — size_t RTMemUsed = 0;
153 Цикл — for (auto Iter = RTCache.begin(); Iter != RTCache.end(); Iter++)
155   Объявляет — RTList* RenderTargets = Iter->second;
156   Если (RenderTargets)
158     Перебор — for (UTextureRenderTarget2D* RT : *RenderTargets)
160       Объявляет — auto RTFormat = RT->RenderTargetFormat;
161       Объявляет — auto PixelFormat = TextureHelper::GetPixelFormatFromRenderTargetFormat(RTFormat);
163       Объявляет — size_t Size = RT->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal);
165       Объявляет — FString Info(FString::Printf(TEXT("[Unused] Name : %s "), *RT->GetName()));
166       Объявляет — FString Tooltip(FString::Printf(TEXT("Ptr : %llx , Hash : %llu, Memory Size : %0.2fKB"), RT, Iter->first, (float)Size / (1024.0f)));
168       Вызывает ResourceArrayUnTiled.Add(Info)
169       Вызывает TooltipListUnTiled.Add(Tooltip)
171       Обновляет RTMemUnused операцией += с Size
172       Операция — RTCountUnused++
177 Перебор — for (auto& RT : RTUsed)
179   Объявляет — auto RTFormat = RT->RenderTargetFormat;
180   Объявляет — auto PixelFormat = TextureHelper::GetPixelFormatFromRenderTargetFormat(RTFormat);
181   Объявляет — size_t Size = RT->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal);
182   Объявляет — FString Info(FString::Printf(TEXT("[Used] Name : %s"), *RT->GetName()));
183   Объявляет — FString Tooltip(FString::Printf(TEXT("Ptr : %llx , Memory Size : %0.2fKB"), RT.Get(), (float)Size / (1024.0f)));
185   Вызывает ResourceArrayUnTiled.Add(Info)
186   Вызывает TooltipListUnTiled.Add(Tooltip)
188   Обновляет RTMemUsed операцией += с Size
191 Объявляет — float usedRTMemory = (float)RTMemUsed / (1024.0f * 1024.0f);
192 Объявляет — float unusedRTMemory = (float)RTMemUnused / (1024.0f * 1024.0f);
194 Записывает в TotalStats значение FString::Printf(TEXT("Total Resources [UNUSED] : %llu, Total Memory [UNUSED] : %0.2fMB, Total Resources [USED] : %llu, Total Memory [USED] : %0.2f MB"), RTCountUnused, unusedRTMemory, RTUsed.size(), usedRTMemory)
```

<a id="sym-822347"></a>

## Device_FX::CombineFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 197 · function

```
AsyncDeviceBufferRef Device_FX::CombineFromTiles(const CombineSplitArgs & CombineArgs)
```

AST · строки 197–237

```
199 Вызывает check(IsInGameThread())
201 Вызывает SCOPE_CYCLE_COUNTER(STAT_Device_FX_CombineFromTiles)
203 Объявляет — const T_Tiles<DeviceBufferRef>& Tiles = CombineArgs.Tiles;
204 Объявляет — auto Buffer = CombineArgs.Buffer;
205 Объявляет — auto IsArray = CombineArgs.IsArray;
206 Объявляет — CHashPtr BufferHash = CombineArgs.BufferHash;
208 Вызывает check(Tiles.Rows() > 1 && Tiles.Cols() > 1)
209 Объявляет — bool bIsCompatible = true;
210 Объявляет — BufferDescriptor Desc = Tiles[0][0]->Descriptor();
212 Записывает в Desc.Width значение Desc.Width * Tiles.Cols()
213 Записывает в Desc.Height значение Desc.Height * Tiles.Rows()
216 Если (!bIsCompatible)
217   Возвращает Device::CombineFromTiles(CombineArgs)
219 Если (!Buffer)
220   Записывает в Buffer значение Create(Desc, BufferHash)
222 Объявляет — DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get());
224 Объявляет — AsyncBufferResultPtr Promise = cti::make_ready_continuable(std::make_shared<BufferResult>());
226 Если (!IsArray)
227   Записывает в Promise значение FXBuffer->AllocateRenderTarget()
229 Возвращает (std::move(Promise)).then([this, Tiles, Buffer, IsArray]() { check(IsInGameThread()); if (IsArray) return FillTextureArray_Deferred(Buffer, Tiles); return DrawTilesToBuffer_Deferred(Buffer, Tiles); })
```

<a id="sym-822348"></a>

## Device_FX::CombineFromTiles::__anonb57e687a0302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 230 · function

```
Device_FX::CombineFromTiles::__anonb57e687a0302()
```

Лямбда AST · строки 230–236

```
229 Захват лямбды — [this, Tiles, Buffer, IsArray]
231 Вызывает check(IsInGameThread())
232 Если (IsArray)
233   Возвращает FillTextureArray_Deferred(Buffer, Tiles)
235 Возвращает DrawTilesToBuffer_Deferred(Buffer, Tiles)
```

<a id="sym-822349"></a>

## Device_FX::FillTextureArray_Deferred

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 239 · function

```
AsyncDeviceBufferRef Device_FX::FillTextureArray_Deferred(DeviceBufferRef Buffer,const T_Tiles<DeviceBufferRef> & Tiles)
```

AST · строки 239–285

```
241 Объявляет — DeviceNativeTaskPtr Task = DeviceNativeTask_Lambda::Create(this, (int32)E_Priority::kSystem, TEXT("FillTextureArray"), [this, Buffer, Tiles]() mutable -> int32 { SCOPE_CYCLE_COUNTER(STAT_Device_FX_FillTextureArray); check(IsInRenderingThread()); DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get()); /// This texture must have been created beforehand AND it must be a render target TexPtr DstTex = FXBuffer->GetTexture(); check(DstTex); UTextureRenderTarget2D* RTDest = (UTextureRenderTarget2D*)DstTex->GetTexture(); FTextureRHIRef RTResDest = ((FTextureRenderTarget2DResource*)RTDest->GetResource())->GetTextureRHI(); FRHICommandListImmediate& DevRHI = RHI(); int32 Index = 0; for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++) { for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++, Index++) { DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles[RowId][ColId].get()); TexPtr TileTex = TileBuffer->GetTexture(); check(TileTex); int32 TileWidth = TileTex->GetWidth(); int32 TileHeight = TileTex->GetHeight(); UTextureRenderTarget2D* TileRT = TileTex->GetRenderTarget(); FRHITexture* TileResource = TileTex->GetRHITexture(); FRHICopyTextureInfo CopyInfo; CopyInfo.Size = TileResource->GetSizeXYZ(); CopyInfo.DestSliceIndex = Index; DevRHI.CopyTexture(TileResource, RTResDest, CopyInfo); } } return 0; });
284 Возвращает cti::make_ready_continuable(Buffer)
```

<a id="sym-822350"></a>

## Device_FX::FillTextureArray_Deferred::__anonb57e687a0402

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 242 · function

```
Device_FX::FillTextureArray_Deferred::__anonb57e687a0402()
```

Лямбда AST · строки 242–282

```
241 Захват лямбды — [this, Buffer, Tiles]
243 Вызывает SCOPE_CYCLE_COUNTER(STAT_Device_FX_FillTextureArray)
244 Вызывает check(IsInRenderingThread())
246 Объявляет — DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get());
249 Объявляет — TexPtr DstTex = FXBuffer->GetTexture();
250 Вызывает check(DstTex)
252 Объявляет — UTextureRenderTarget2D* RTDest = (UTextureRenderTarget2D*)DstTex->GetTexture();
253 Объявляет — FTextureRHIRef RTResDest = ((FTextureRenderTarget2DResource*)RTDest->GetResource())->GetTextureRHI();
255 Объявляет — FRHICommandListImmediate& DevRHI = RHI();
257 Объявляет — int32 Index = 0;
258 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
260   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++, Index++)
262     Объявляет — DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles[RowId][ColId].get());
263     Объявляет — TexPtr TileTex = TileBuffer->GetTexture();
265     Вызывает check(TileTex)
267     Объявляет — int32 TileWidth = TileTex->GetWidth();
268     Объявляет — int32 TileHeight = TileTex->GetHeight();
270     Объявляет — UTextureRenderTarget2D* TileRT = TileTex->GetRenderTarget();
271     Объявляет — FRHITexture* TileResource = TileTex->GetRHITexture();
273     Объявляет — FRHICopyTextureInfo CopyInfo;
274     Записывает в CopyInfo.Size значение TileResource->GetSizeXYZ()
275     Записывает в CopyInfo.DestSliceIndex значение Index
277     Вызывает DevRHI.CopyTexture(TileResource, RTResDest, CopyInfo)
281 Возвращает 0
```

<a id="sym-822351"></a>

## Device_FX::DrawTilesToBuffer_Deferred

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 287 · function

```
AsyncDeviceBufferRef Device_FX::DrawTilesToBuffer_Deferred(DeviceBufferRef Buffer,const T_Tiles<DeviceBufferRef> & Tiles,const DrawTilesSettings * DrawSettings,FLinearColor * ClearColor)
```

AST · строки 287–421

```
289 Объявляет — TOptional<DrawTilesSettings> DrawSettingsCopy;
290 Если (DrawSettings != nullptr)
292   Записывает в DrawSettingsCopy значение *DrawSettings
295 Объявляет — TOptional<FLinearColor> ClearColorCopy;
296 Если (ClearColor != nullptr)
298   Записывает в ClearColorCopy значение *ClearColor
301 Объявляет — DeviceNativeTaskPtr Task = DeviceNativeTask_Lambda::Create(this, (int32)E_Priority::kSystem, TEXT("DrawTilesToBuffer"), [this, Buffer, Tiles, DrawSettingsCopy, ClearColorCopy]() mutable -> int32 { SCOPE_CYCLE_COUNTER(STAT_Device_FX_DrawTilesToBuffer); check(IsInRenderingThread()); DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get()); /// This texture must have been created beforehand AND it must be a render target TexPtr DstTex = FXBuffer->GetTexture(); check(DstTex); UTextureRenderTarget2D* RTDest = DstTex->GetRenderTarget(); FTextureRHIRef RTResDest = ((FTextureRenderTarget2DResource*)RTDest->GetResource())->GetTextureRHI(); FRHICommandListImmediate& DevRHI = RHI(); const uint32 ViewportWidth = DstTex->GetWidth(); const uint32 ViewportHeight = DstTex->GetHeight(); const FIntPoint TargetSize(ViewportWidth, ViewportHeight); //Render target is about to be renderered into, transition to RTV DevRHI.Transition(FRHITransitionInfo(RTResDest, ERHIAccess::Unknown, ERHIAccess::RTV)); FRHIRenderPassInfo RenderPassInfo(RTResDest, ERenderTargetActions::Load_Store); DevRHI.BeginRenderPass(RenderPassInfo, TEXT("CopyTexture")); if (ClearColorCopy.IsSet()) DrawClearQuad(DevRHI, *ClearColorCopy); { FGraphicsPipelineStateInitializer GraphicsPSOInit; DevRHI.ApplyCachedRenderTargets(GraphicsPSOInit); const auto FeatureLevel = GMaxRHIFeatureLevel; auto ShaderMap = GetGlobalShaderMap(FeatureLevel); TShaderMapRef<FScreenVS> VertexShader(ShaderMap); TShaderMapRef<FScreenPS> PixelShader(ShaderMap); FxMaterial::InitPSO_Default(GraphicsPSOInit, VertexShader.GetVertexShader(), PixelShader.GetPixelShader()); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; FRHISamplerState* PixelSampler = TStaticSamplerState<SF_Bilinear>::GetRHI(); bool bUseInputPositions = DrawSettingsCopy.IsSet(); /// Verify that there are either no DrawSettings or they are setup correctly to match the input array dimensions check(!DrawSettingsCopy.IsSet() || (DrawSettingsCopy->Position.Rows() == Tiles.Rows() && DrawSettingsCopy->Position.Cols() == Tiles.Cols())); check(!DrawSettingsCopy.IsSet() || (DrawSettingsCopy->Size.Rows() == Tiles.Rows() && DrawSettingsCopy->Size.Cols() == Tiles.Cols())); SetGraphicsPipelineState(DevRHI, GraphicsPSOInit, 0); for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++) { uint32 XOffset = 0; for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++) { DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles(RowId, ColId).get()); TexPtr TileTex = TileBuffer->GetTexture(); UE_LOGF(LogDevice, Verbose, "Combine tiles: %ls [%d, %d] => %llu [%ls]", *FXBuffer->GetName(), RowId, ColId, TileBuffer->Hash(false)->Value(), *TileBuffer->GetName()); check(TileTex); UTextureRenderTarget2D* TileRT = TileTex->GetRenderTarget(); FRHITexture* TileResource = TileTex->GetRHITexture(); float SrcTextureWidth = TileTex->GetWidth(); float SrcTextureHeight = TileTex->GetHeight(); uint32 X1 = XOffset; ///ColId * SrcTextureWidth; uint32 Y1 = 0; ///RowId * SrcTextureHeight; if (!bUseInputPositions) { for (int32 TAIndex = 0; TAIndex < RowId; TAIndex++) { DeviceBuffer_FX* TileAbove = static_cast<DeviceBuffer_FX*>(Tiles(TAIndex, ColId).get()); Y1 += TileAbove->Descriptor().Height; } } else { const FIntPoint& TilePos = DrawSettingsCopy->Position(RowId, ColId); X1 = (uint32)TilePos.X; Y1 = (uint32)TilePos.Y; const FIntPoint& TileSize = DrawSettingsCopy->Size(RowId, ColId); SrcTextureWidth = TileSize.X; SrcTextureHeight = TileSize.Y; } DevRHI.SetViewport(X1, Y1, 0, X1 + ViewportWidth, Y1 + ViewportHeight, 0); SetShaderParametersLegacyPS(DevRHI, PixelShader, PixelSampler, TileResource); RendererModule->DrawRectangle( DevRHI, 0, 0, SrcTextureWidth, SrcTextureHeight, 0.0f, 0.0f, 1, 1, TargetSize, FIntPoint(1, 1), VertexShader, EDRF_Default); XOffset += SrcTextureWidth; } } } DevRHI.EndRenderPass(); //Render target is done rendering transition to Read DevRHI.Transition(FRHITransitionInfo(RTResDest, ERHIAccess::RTV, ERHIAccess::SRVMask)); return 0; });
420 Возвращает cti::make_ready_continuable(Buffer)
```

<a id="sym-822352"></a>

## Device_FX::DrawTilesToBuffer_Deferred::__anonb57e687a0502

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 302 · function

```
Device_FX::DrawTilesToBuffer_Deferred::__anonb57e687a0502()
```

Лямбда AST · строки 302–418

```
301 Захват лямбды — [this, Buffer, Tiles, DrawSettingsCopy, ClearColorCopy]
303 Вызывает SCOPE_CYCLE_COUNTER(STAT_Device_FX_DrawTilesToBuffer)
304 Вызывает check(IsInRenderingThread())
306 Объявляет — DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get());
309 Объявляет — TexPtr DstTex = FXBuffer->GetTexture();
310 Вызывает check(DstTex)
312 Объявляет — UTextureRenderTarget2D* RTDest = DstTex->GetRenderTarget();
313 Объявляет — FTextureRHIRef RTResDest = ((FTextureRenderTarget2DResource*)RTDest->GetResource())->GetTextureRHI();
315 Объявляет — FRHICommandListImmediate& DevRHI = RHI();
317 Объявляет — const uint32 ViewportWidth = DstTex->GetWidth();
318 Объявляет — const uint32 ViewportHeight = DstTex->GetHeight();
319 Объявляет — const FIntPoint TargetSize(ViewportWidth, ViewportHeight);
322 Вызывает DevRHI.Transition(FRHITransitionInfo(RTResDest, ERHIAccess::Unknown, ERHIAccess::RTV))
324 Объявляет — FRHIRenderPassInfo RenderPassInfo(RTResDest, ERenderTargetActions::Load_Store);
325 Вызывает DevRHI.BeginRenderPass(RenderPassInfo, TEXT("CopyTexture"))
327 Если (ClearColorCopy.IsSet())
328   Вызывает DrawClearQuad(DevRHI, *ClearColorCopy)
331 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
332 Вызывает DevRHI.ApplyCachedRenderTargets(GraphicsPSOInit)
334 Объявляет — const auto FeatureLevel = GMaxRHIFeatureLevel;
335 Объявляет — auto ShaderMap = GetGlobalShaderMap(FeatureLevel);
336 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
337 Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
338 Вызывает FxMaterial::InitPSO_Default(GraphicsPSOInit, VertexShader.GetVertexShader(), PixelShader.GetPixelShader())
340 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
341 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
343 Объявляет — FRHISamplerState* PixelSampler = TStaticSamplerState<SF_Bilinear>::GetRHI();
344 Объявляет — bool bUseInputPositions = DrawSettingsCopy.IsSet();
347 Вызывает check(!DrawSettingsCopy.IsSet() || (DrawSettingsCopy->Position.Rows() == Tiles.Rows() && DrawSettingsCopy->Position.Cols() == Tiles.Cols()))
348 Вызывает check(!DrawSettingsCopy.IsSet() || (DrawSettingsCopy->Size.Rows() == Tiles.Rows() && DrawSettingsCopy->Size.Cols() == Tiles.Cols()))
350 Вызывает SetGraphicsPipelineState(DevRHI, GraphicsPSOInit, 0)
352 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
354   Объявляет — uint32 XOffset = 0;
356   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
358     Объявляет — DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles(RowId, ColId).get());
359     Объявляет — TexPtr TileTex = TileBuffer->GetTexture();
361     Вызывает UE_LOGF(LogDevice, Verbose, "Combine tiles: %ls [%d, %d] => %llu [%ls]", *FXBuffer->GetName(), RowId, ColId, TileBuffer->Hash(false)->Value(), *TileBuffer->GetName())
363     Вызывает check(TileTex)
365     Объявляет — UTextureRenderTarget2D* TileRT = TileTex->GetRenderTarget();
366     Объявляет — FRHITexture* TileResource = TileTex->GetRHITexture();
368     Объявляет — float SrcTextureWidth = TileTex->GetWidth();
369     Объявляет — float SrcTextureHeight = TileTex->GetHeight();
371     Объявляет — uint32 X1 = XOffset;
372     Объявляет — uint32 Y1 = 0;
374     Если (!bUseInputPositions)
376       Цикл — for (int32 TAIndex = 0; TAIndex < RowId; TAIndex++)
378         Объявляет — DeviceBuffer_FX* TileAbove = static_cast<DeviceBuffer_FX*>(Tiles(TAIndex, ColId).get());
379         Обновляет Y1 операцией += с TileAbove->Descriptor().Height
382     Иначе
384       Объявляет — const FIntPoint& TilePos = DrawSettingsCopy->Position(RowId, ColId);
385       Записывает в X1 значение (uint32)TilePos.X
386       Записывает в Y1 значение (uint32)TilePos.Y
388       Объявляет — const FIntPoint& TileSize = DrawSettingsCopy->Size(RowId, ColId);
389       Записывает в SrcTextureWidth значение TileSize.X
390       Записывает в SrcTextureHeight значение TileSize.Y
393     Вызывает DevRHI.SetViewport(X1, Y1, 0, X1 + ViewportWidth, Y1 + ViewportHeight, 0)
395     Вызывает SetShaderParametersLegacyPS(DevRHI, PixelShader, PixelSampler, TileResource)
397     Вызывает RendererModule->DrawRectangle( DevRHI, 0, 0, SrcTextureWidth, SrcTextureHeight, 0.0f, 0.0f, 1, 1, TargetSize, FIntPoint(1, 1), VertexShader, EDRF_Default)
408     Обновляет XOffset операцией += с SrcTextureWidth
412 Вызывает DevRHI.EndRenderPass()
415 Вызывает DevRHI.Transition(FRHITransitionInfo(RTResDest, ERHIAccess::RTV, ERHIAccess::SRVMask))
417 Возвращает 0
```

<a id="sym-822353"></a>

## Device_FX::SplitToTiles_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 423 · function

```
AsyncDeviceBufferRef Device_FX::SplitToTiles_Internal(const CombineSplitArgs & SplitArgs)
```

AST · строки 423–463

```
425 Объявляет — const T_Tiles<DeviceBufferRef>& Tiles = SplitArgs.Tiles;
426 Объявляет — auto Buffer = SplitArgs.Buffer;
427 Объявляет — auto IsArray = SplitArgs.IsArray;
429 Вызывает DeviceNativeTask_Lambda::Create(this, (int32)E_Priority::kSystem, TEXT("SplitToTiles_Internal"), [this, Buffer, Tiles, IsArray]() -> int32 { DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get()); /// This texture must have been created beforehand AND it must be a render target TexPtr SrcTex = FXBuffer->GetTexture(); FTextureRHIRef SourceRes = ((UTextureRenderTarget2D*)SrcTex->GetTexture())->GetRenderTargetResource()->GetRenderTargetTexture(); for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++) { for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++) { /// Using RHI to split Tiles to Buffer DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles[RowId][ColId].get()); TexPtr TileTex = TileBuffer->GetTexture(); check(TileTex); check(TileTex->GetRenderTarget()); FTextureRHIRef Texture2DRes = ((FTextureRenderTarget2DResource*)TileTex->GetRenderTarget()->GetResource())->GetTextureRHI(); FRHICopyTextureInfo CopyInfo; CopyInfo.SourcePosition = FIntVector(RowId * TileTex->GetHeight(), ColId * TileTex->GetWidth(), 0); CopyInfo.DestPosition = FIntVector(0, 0, 0); CopyInfo.Size = FIntVector(TileTex->GetWidth(), TileTex->GetHeight(), 0); FRHICommandListImmediate& DevRHI = GRHICommandList.GetImmediateCommandList(); DevRHI.CopyTexture(SourceRes, Texture2DRes, CopyInfo); } } return 0; })
462 Возвращает cti::make_ready_continuable(Buffer)
```

<a id="sym-822354"></a>

## Device_FX::SplitToTiles_Internal::__anonb57e687a0602

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 430 · function

```
int32 Device_FX::SplitToTiles_Internal::__anonb57e687a0602()
```

Лямбда AST · строки 430–460

```
429 Захват лямбды — [this, Buffer, Tiles, IsArray]
431 Объявляет — DeviceBuffer_FX* FXBuffer = static_cast<DeviceBuffer_FX*>(Buffer.get());
434 Объявляет — TexPtr SrcTex = FXBuffer->GetTexture();
435 Объявляет — FTextureRHIRef SourceRes = ((UTextureRenderTarget2D*)SrcTex->GetTexture())->GetRenderTargetResource()->GetRenderTargetTexture();
437 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
439   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
442     Объявляет — DeviceBuffer_FX* TileBuffer = static_cast<DeviceBuffer_FX*>(Tiles[RowId][ColId].get());
443     Объявляет — TexPtr TileTex = TileBuffer->GetTexture();
444     Вызывает check(TileTex)
445     Вызывает check(TileTex->GetRenderTarget())
447     Объявляет — FTextureRHIRef Texture2DRes = ((FTextureRenderTarget2DResource*)TileTex->GetRenderTarget()->GetResource())->GetTextureRHI();
449     Объявляет — FRHICopyTextureInfo CopyInfo;
450     Записывает в CopyInfo.SourcePosition значение FIntVector(RowId * TileTex->GetHeight(), ColId * TileTex->GetWidth(), 0)
451     Записывает в CopyInfo.DestPosition значение FIntVector(0, 0, 0)
452     Записывает в CopyInfo.Size значение FIntVector(TileTex->GetWidth(), TileTex->GetHeight(), 0)
454     Объявляет — FRHICommandListImmediate& DevRHI = GRHICommandList.GetImmediateCommandList();
455     Вызывает DevRHI.CopyTexture(SourceRes, Texture2DRes, CopyInfo)
459 Возвращает 0
```

<a id="sym-822355"></a>

## Device_FX::SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 465 · function

```
AsyncDeviceBufferRef Device_FX::SplitToTiles(const CombineSplitArgs & SplitArgs)
```

AST с фрагментами · строки 465–534

```
467 Вызывает SCOPE_CYCLE_COUNTER(STAT_Device_FX_SplitToTiles)
470 Операция — #define NATIVE_SPLIT_TILES
471 Объявляет — const T_Tiles<DeviceBufferRef>& Tiles = SplitArgs.Tiles;
472 Объявляет — auto Buffer = SplitArgs.Buffer;
473 Объявляет — auto IsArray = SplitArgs.IsArray;
475 Объявляет — const BufferDescriptor& Desc = Buffer->Descriptor();
476 Объявляет — BufferDescriptor TileDesc = Desc;
477 Записывает в TileDesc.Width значение Desc.Width / Tiles.Rows()
478 Записывает в TileDesc.Height значение Desc.Height / Tiles.Cols()
480 Объявляет — std::vector<AsyncBufferResultPtr> promises;
484 Цикл — for (int32 RowId = 0; RowId < Tiles.Rows(); RowId++)
486   Цикл — for (int32 ColId = 0; ColId < Tiles.Cols(); ColId++)
488     Если (!Tiles[RowId][ColId])
490       Объявляет — DeviceBufferRef Tile = Tiles[RowId][ColId];
491       Записывает в TileDesc.Name значение FString::Format(TEXT("{0}-{1}.{2}"), { Buffer->Descriptor().Name, RowId, ColId })
492       Объявляет — DeviceBuffer_FX* FXBuffer = new DeviceBuffer_FX(this, TileDesc, nullptr);
493       Объявляет — DeviceBufferRef FXBufferRef = AddNewRef_Internal(FXBuffer);
495       Ветка препроцессора — #ifdef NATIVE_SPLIT_TILES
496         Объявляет — AsyncBufferResultPtr Promise = FXBuffer->AllocateRenderTarget();
497         Вызывает promises.push_back(std::move(Promise))
500       Записывает в Tile значение FXBufferRef
505 Ветка препроцессора — #ifdef NATIVE_SPLIT_TILES
507   Если (!promises.size())
508     Возвращает SplitToTiles_Internal(SplitArgs)
511   Возвращает cti::when_all(promises.begin(), promises.end()).then([this, SplitArgs]() { return cti::make_continuable<DeviceBufferRef>([this, SplitArgs](auto&& Promise) { //Util::OnRenderingThread([this, Buffer, &Tiles, Promise = std::forward<decltype(Promise)>(Promise)](FRHICommandListImmediate& DevRHI) mutable //{ /// And then, once we're ready, we split SplitToTiles_Internal(SplitArgs).then([this, Promise = std::forward<decltype(Promise)>(Promise)](DeviceBufferRef Result) mutable { Promise.set_value(Result); }); //}); }); })
525   Ветка препроцессора — #else
526     Возвращает cti::make_continuable<DeviceBufferRef>([this, Buffer, &Tiles](auto&& Promise) { Device::SplitToTiles_Generic(Buffer, Tiles).then([this, Promise = std::forward<decltype(Promise)>(Promise)](DeviceBufferRef Result) mutable { Promise.set_value(Result); }); })
```

<a id="sym-822356"></a>

## Device_FX::SplitToTiles::__anonb57e687a0702

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 512 · function

```
Device_FX::SplitToTiles::__anonb57e687a0702()
```

Лямбда AST · строки 512–524

```
511 Захват лямбды — [this, SplitArgs]
513 Возвращает cti::make_continuable<DeviceBufferRef>([this, SplitArgs](auto&& Promise) { //Util::OnRenderingThread([this, Buffer, &Tiles, Promise = std::forward<decltype(Promise)>(Promise)](FRHICommandListImmediate& DevRHI) mutable //{ /// And then, once we're ready, we split SplitToTiles_Internal(SplitArgs).then([this, Promise = std::forward<decltype(Promise)>(Promise)](DeviceBufferRef Result) mutable { Promise.set_value(Result); }); //}); })
```

<a id="sym-822357"></a>

## Device_FX::SplitToTiles::__anonb57e687a0702::__anonb57e687a0802

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 514 · function

```
Device_FX::SplitToTiles::__anonb57e687a0702::__anonb57e687a0802(auto&& Promise)
```

Лямбда AST · строки 514–523

```
513 Захват лямбды — [this, SplitArgs]
518 Вызывает SplitToTiles_Internal(SplitArgs).then([this, Promise = std::forward<decltype(Promise)>(Promise)](DeviceBufferRef Result) mutable { Promise.set_value(Result); })
```

<a id="sym-822358"></a>

## Device_FX::SplitToTiles::__anonb57e687a0702::__anonb57e687a0802::__anonb57e687a0902

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 519 · function

```
Device_FX::SplitToTiles::__anonb57e687a0702::__anonb57e687a0802::__anonb57e687a0902(DeviceBufferRef Result)
```

Лямбда AST · строки 519–521

```
518 Захват лямбды — [this, Promise = std::forward<decltype(Promise)>(Promise)]
520 Вызывает Promise.set_value(Result)
```

<a id="sym-822359"></a>

## Device_FX::SplitToTiles::__anonb57e687a0a02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 527 · function

```
Device_FX::SplitToTiles::__anonb57e687a0a02(auto&& Promise)
```

Лямбда AST · строки 527–532

```
526 Захват лямбды — [this, Buffer, &Tiles]
528 Вызывает Device::SplitToTiles_Generic(Buffer, Tiles).then([this, Promise = std::forward<decltype(Promise)>(Promise)](DeviceBufferRef Result) mutable { Promise.set_value(Result); })
```

<a id="sym-822360"></a>

## Device_FX::SplitToTiles::__anonb57e687a0a02::__anonb57e687a0b02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 529 · function

```
Device_FX::SplitToTiles::__anonb57e687a0a02::__anonb57e687a0b02(DeviceBufferRef Result)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [this, Promise = std::forward<decltype(Promise)>(Promise)]
530 Вызывает Promise.set_value(Result)
```

<a id="sym-822361"></a>

## Device_FX::CreateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 536 · function

```
UTextureRenderTarget2D * Device_FX::CreateRenderTarget(const BufferDescriptor & Desc)
```

AST · строки 536–562

```
538 Вызывает check(Desc.Width && Desc.Height)
540 Объявляет — FName Name = *FString::Printf(TEXT("%s [RT]"), *Desc.Name);
541 Объявляет — auto Package = Util::GetRenderTargetPackage();
542 Объявляет — UTextureRenderTarget2D* RT = NewObject<UTextureRenderTarget2D>(Package, Name, Tex::Flags);
543 Вызывает check(RT)
545 Записывает в RT->ClearColor значение FLinearColor::Black
547 Записывает в RT->bForceLinearGamma значение true
548 Записывает в RT->RenderTargetFormat значение TextureHelper::GetRenderTargetFormatFromPixelFormat(Desc.PixelFormat())
549 Записывает в RT->SizeX значение Desc.Width
550 Записывает в RT->SizeY значение Desc.Height
553 Записывает в RT->LODBias значение 0
559 Вызывает RT->UpdateResource()
561 Возвращает RT
```

<a id="sym-822362"></a>

## Device_FX::FreeRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 564 · function

```
void Device_FX::FreeRenderTarget(HashType HashValue,UTextureRenderTarget2D * RT)
```

AST · строки 564–584

```
566 Объявляет — FScopeLock lock(&GC_RTCache);
567 Вызывает RTUsed.remove(RT)
568 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Reclaimed RT: Name : %ls : %llu [Ptr: 0x%llu, Size: %dx%d]", *RT->GetName(), HashValue, RT, RT->SizeX, RT->SizeY)
571 Объявляет — auto Iter = RTCache.find(HashValue);
573 Если (Iter == RTCache.end())
578   Вызывает RT->ReleaseResource()
579   Завершает вызов без значения
582 Объявляет — RTList* List = Iter->second;
583 Вызывает List->push_back(RT)
```

<a id="sym-822363"></a>

## Device_FX::AllocateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 586 · function

```
TexPtr Device_FX::AllocateRenderTarget(const BufferDescriptor & Desc)
```

AST с фрагментами · строки 586–655

```
588 Объявляет — const uint16 Depth = 1;
589 Объявляет — const uint16 ArraySize = 1;
590 Объявляет — uint8 NumMips = 1;
591 Объявляет — uint8 NumSamples = 1;
592 Объявляет — uint32 ExtData = 0;
594 Объявляет — FRHITextureCreateInfo rhiDesc = FRHITextureDesc(ETextureDimension::Texture2D, ETextureCreateFlags::RenderTargetable, Desc.PixelFormat(), FClearValueBinding(Desc.DefaultValue), FIntPoint(Desc.Width, Desc.Height), Depth, ArraySize, NumMips, NumSamples, ExtData);
597 Вызывает check(IsInGameThread())
599 Операция — SCOPE_CYCLE_COUNTER(STAT_Device_FX_AllocateRendertarget) RTList* List = nullptr
602 Объявляет — HashType Hash = Desc.FormatHashValue();
605 Объявляет — FScopeLock lock(&GC_RTCache);
606 Объявляет — auto Iter = RTCache.find(Hash);
608 Если (Iter == RTCache.end())
610   Записывает в List значение new RTList()
611   Записывает в RTCache[Hash] значение List
613 Иначе
614   Записывает в List значение Iter->second
617 Если (!List->empty())
620   Объявляет — UTextureRenderTarget2D* RT = List->back();
622   Вызывает List->pop_back()
624   Объявляет — FString existingName = RT->GetName();
629   Если (RT->GetResource())
631     Вызывает check(IsInGameThread())
632     Если (TextureGraphEngine::GetBlobber()->IsCacheEnabled())
633       Вызывает RTUsed.push_back(RT)
635     Объявляет — TexPtr TextureObj = std::make_shared<Tex>(RT);
636     Возвращает TextureObj
640 Вызывает check(IsInGameThread())
642 Объявляет — TexDescriptor TextureDesc(Desc);
643 Объявляет — TexPtr TextureObj = std::make_shared<Tex>(TextureDesc);
644 Вызывает TextureObj->InitRT()
646 Вызывает check(TextureObj->GetRenderTarget())
648 Если (TextureGraphEngine::GetBlobber()->IsCacheEnabled())
649   Вызывает RTUsed.push_back(TextureObj->GetRenderTarget())
651 Объявляет — DeviceNativeTask_Lambda_Func allocateFunction = [this, TextureObj]() { return AllocateRTResource(TextureObj); };
652 Объявляет — auto Task = DeviceNativeTask_Lambda::Create(this, (int32)E_Priority::kSystem, TEXT("AllocateRenderTarget"), allocateFunction);
654 Возвращает TextureObj
```

<a id="sym-822364"></a>

## Device_FX::AllocateRenderTarget::__anonb57e687a0c02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 651 · function

```
Device_FX::AllocateRenderTarget::__anonb57e687a0c02()
```

Лямбда AST · строки 651–651

```
651 Захват лямбды — [this, TextureObj]
651 Возвращает AllocateRTResource(TextureObj)
```

<a id="sym-822365"></a>

## Device_FX::AllocateRenderTargetArray

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 657 · function

```
TexPtr Device_FX::AllocateRenderTargetArray(const BufferDescriptor & Desc,int32 NumTilesX,int32 NumTilesY)
```

AST с фрагментами · строки 657–695

```
659 Вызывает check(IsInGameThread())
661 Операция — SCOPE_CYCLE_COUNTER(STAT_Device_FX_AllocateRendertarget) RTList* List = nullptr
665 Объявляет — HashType Hash = Desc.FormatHashValue();
667 Объявляет — FScopeLock lock(&GC_RTCache);
668 Объявляет — auto Iter = RTArrayCache.find(Hash);
670 Если (Iter == RTArrayCache.end())
672   Записывает в List значение new RTList()
673   Записывает в RTArrayCache[Hash] значение List
675 Иначе
676   Записывает в List значение Iter->second
679 Вызывает check(IsInGameThread())
680 Объявляет — TexDescriptor TextureDesc(Desc);
681 Объявляет — TexArrayPtr TexArrayObj = std::make_shared<TexArray>(TextureDesc, NumTilesX, NumTilesY);
685 Объявляет — UTextureRenderTarget2DArray* RTArray = TexArrayObj->GetRenderTargetArray();
686 Вызывает RTArray->SetResource(RTArray->CreateResource())
689 Объявляет — DeviceNativeTask_Lambda_Func AllocateFunction = [this, TexArrayObj]() { return AllocateRTArrayResource(TexArrayObj); };
690 Объявляет — auto Task = DeviceNativeTask_Lambda::Create(this, (int32)E_Priority::kSystem, TEXT("AllocateRenderTargetArray"), AllocateFunction);
692 Вызывает List->push_back((UTextureRenderTarget2D*)TexArrayObj->GetRenderTargetArray())
694 Возвращает TexArrayObj
```

<a id="sym-822366"></a>

## Device_FX::AllocateRenderTargetArray::__anonb57e687a0d02

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 689 · function

```
Device_FX::AllocateRenderTargetArray::__anonb57e687a0d02()
```

Лямбда AST · строки 689–689

```
689 Захват лямбды — [this, TexArrayObj]
689 Возвращает AllocateRTArrayResource(TexArrayObj)
```

<a id="sym-822367"></a>

## Device_FX::InitRTResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 697 · function

```
int32 Device_FX::InitRTResource(TexPtr TextureObj,UTextureRenderTarget * RT)
```

AST · строки 697–719

```
699 Вызывает check(IsInRenderingThread())
700 Вызывает check(RT->GetResource())
702 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
704 Вызывает RT->GetResource()->InitResource(RHICmdList)
706 Вызывает FDeferredUpdateResource::UpdateResources(RHICmdList)
708 Объявляет — FTextureRenderTargetResource* RTRes = RT->GetRenderTargetResource();
709 Вызывает check(RTRes)
711 Вызывает UE_LOGF(LogDevice, Verbose, "New RT allocation: %ls %llu [Ptr: 0x%p, Size: %ux%u]", *TextureObj->GetDescriptor().Name, TextureObj->GetDescriptor().Format_HashValue(), RT, RTRes->GetSizeX(), RTRes->GetSizeY())
714 Объявляет — FTextureRHIRef RHITexture = RTRes->GetTextureRHI();
715 Вызывает check(RHITexture)
716 Вызывает RHICmdList.BindDebugLabelName(RHITexture, *TextureObj->GetDescriptor().Name)
718 Возвращает 0
```

<a id="sym-822368"></a>

## Device_FX::AllocateRTResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 721 · function

```
int32 Device_FX::AllocateRTResource(TexPtr TextureObj)
```

AST · строки 721–724

```
723 Возвращает InitRTResource(TextureObj, TextureObj->GetRenderTarget())
```

<a id="sym-822369"></a>

## Device_FX::AllocateRTArrayResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 726 · function

```
int32 Device_FX::AllocateRTArrayResource(TexArrayPtr TexArrayObj)
```

AST · строки 726–729

```
728 Возвращает InitRTResource(std::static_pointer_cast<Tex>(TexArrayObj), TexArrayObj->GetRenderTargetArray())
```

<a id="sym-822370"></a>

## Device_FX::MarkForCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 731 · function

```
void Device_FX::MarkForCollection(TexPtr TextureObj)
```

AST · строки 731–750

```
733 Объявляет — FScopeLock lock(&GCLock);
735 Ветка препроцессора — #if 0
736   Если (TextureObj->IsRenderTarget())
738     Объявляет — UTextureRenderTarget2D* RT = TextureObj->RenderTarget();
741     Объявляет — HashType Hash = TextureObj->Descriptor().ToBufferDescriptor().Format_HashValue();
742     Вызывает FreeRenderTarget(Hash, RT)
743     Вызывает TextureObj->ReleaseRT()
747 Вызывает UE_LOGF(LogDevice, VeryVerbose, "[Device_FX] Marking Tex for collection: %ls", *TextureObj->GetDescriptor().Name)
749 Вызывает GCTargetTextures.push_back(TextureObj)
```

<a id="sym-822371"></a>

## Device_FX::CreateFromTex

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 752 · function

```
DeviceBufferRef Device_FX::CreateFromTex(TexPtr TextureObj,bool bInitRaw)
```

AST · строки 752–770

```
754 Объявляет — BufferDescriptor Desc = TextureObj->GetDescriptor().ToBufferDescriptor();
755 Объявляет — HashType Hash = (HashType)TextureObj->GetTexture();
759 Объявляет — DeviceBuffer_FX* FXBuffer;
761 Если (bInitRaw)
763   Объявляет — RawBufferPtr Raw = TextureObj->Raw();
764   Записывает в FXBuffer значение new DeviceBuffer_FX(this, TextureObj, Raw)
766 Иначе
767   Записывает в FXBuffer значение new DeviceBuffer_FX(this, TextureObj, Desc, nullptr)
769 Возвращает AddNewRef_Internal(FXBuffer)
```

<a id="sym-822372"></a>

## Device_FX::CreateFromTexAndRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 772 · function

```
DeviceBufferRef Device_FX::CreateFromTexAndRaw(TexPtr TextureObj,RawBufferPtr Raw)
```

AST · строки 772–805

```
774 Объявляет — CHashPtr Hash = Raw->Hash();
778 Объявляет — FScopeLock lock(&GCLock);
781 Объявляет — DeviceBufferRef RefBuffer = Find(*Hash, true);
783 Если (RefBuffer && !RefBuffer.IsValid())
786   Вызывает GCTargetTextures.push_back(TextureObj)
788   Вызывает UE_LOGF(LogDevice, VeryVerbose, "[Device_FX] HASH ALREADY FOUND TextureObj: %ls Hash:%llu Previously:%ls", *TextureObj->GetDescriptor().Name, Hash->Value(), *RefBuffer->Descriptor().Name)
790   Возвращает RefBuffer
798 Вызывает UE_LOGF(LogDevice, VeryVerbose, "[Device_FX] TextureObj: %ls Hash:%llu", *TextureObj->GetDescriptor().Name, Hash->Value())
802 Объявляет — DeviceBuffer_FX* FXBuffer = new DeviceBuffer_FX(this, TextureObj, Raw);
804 Возвращает AddNewRef_Internal(FXBuffer)
```

<a id="sym-822373"></a>

## Device_FX::CreateFromTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 807 · function

```
DeviceBufferRef Device_FX::CreateFromTexture(UTexture2D * texture,const BufferDescriptor & Desc)
```

AST · строки 807–814

```
809 Вызывает check(IsInRenderingThread())
812 Объявляет — RawBufferPtr Raw = TextureHelper::RawFromTexture(texture, Desc);
813 Возвращает CreateFromTexAndRaw(std::make_shared<Tex>(texture), Raw)
```

<a id="sym-822374"></a>

## Device_FX::CreateFromRT

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 816 · function

```
DeviceBufferRef Device_FX::CreateFromRT(UTextureRenderTarget2D * RT,const BufferDescriptor & Desc)
```

AST · строки 816–823

```
818 Вызывает check(IsInRenderingThread())
821 Объявляет — RawBufferPtr Raw = TextureHelper::RawFromRT(RT, Desc);
822 Возвращает CreateFromTexAndRaw(std::make_shared<Tex>(RT), Raw)
```

<a id="sym-822375"></a>

## Device_FX::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 825 · function

```
void Device_FX::ClearCache()
```

AST · строки 825–829

```
827 Вызывает Device::ClearCache()
828 Вызывает GCTextures()
```

<a id="sym-822376"></a>

## Device_FX::GCTextures

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 831 · function

```
void Device_FX::GCTextures()
```

AST · строки 831–846

```
833 Вызывает check(IsInGameThread())
835 Объявляет — TextureNodeList Tmp;
837 Объявляет — FScopeLock lock(&GCLock);
838 Записывает в Tmp значение GCTargetTextures
839 Вызывает GCTargetTextures.clear()
842 Перебор — for (TexPtr t : Tmp)
843   Вызывает check(t.use_count())
845 Вызывает Tmp.clear()
```

<a id="sym-822377"></a>

## Device_FX::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 848 · function

```
void Device_FX::AddNativeTask(DeviceNativeTaskPtr Task)
```

Передаёт управление Device::AddNativeTask с аргументами Task. Сам вызов записан как отдельная инструкция.

AST · строки 848–855

```
854 Вызывает Device::AddNativeTask(Task)
```

<a id="sym-822378"></a>

## Device_FX::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 857 · function

```
void Device_FX::Update(float Delta)
```

AST · строки 857–864

```
859 Вызывает check(IsInGameThread())
861 Вызывает GCTextures()
863 Вызывает Device::Update(Delta)
```

<a id="sym-822379"></a>

## Device_FX::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 866 · function

```
void Device_FX::PrintStats()
```

AST · строки 866–907

```
868 Объявляет — size_t RTMemUnused = 0;
869 Объявляет — size_t RTCountUnused = 0;
871 Цикл — for (auto Iter = RTCache.begin(); Iter != RTCache.end(); Iter++)
873   Объявляет — RTList* RenderTargets = Iter->second;
874   Если (RenderTargets != nullptr)
876     Перебор — for (UTextureRenderTarget2D* RT : *RenderTargets)
878       Объявляет — auto RTFormat = RT->RenderTargetFormat;
879       Объявляет — auto PixelFormat = TextureHelper::GetPixelFormatFromRenderTargetFormat(RTFormat);
880       Объявляет — size_t Size = RT->SizeX * RT->SizeY * TextureHelper::GetBppFromPixelFormat(PixelFormat) / 8;
881       Обновляет RTMemUnused операцией += с Size
882       Операция — RTCountUnused++
887 Объявляет — size_t RTMemUsed = 0;
888 Перебор — for (auto RT : RTUsed)
890   Объявляет — auto RTFormat = RT->RenderTargetFormat;
891   Объявляет — auto PixelFormat = TextureHelper::GetPixelFormatFromRenderTargetFormat(RTFormat);
892   Объявляет — size_t Size = RT->SizeX * RT->SizeY * TextureHelper::GetBppFromPixelFormat(PixelFormat) / 8;
893   Обновляет RTMemUsed операцией += с Size
896 Вызывает UE_LOGF(LogDevice, Log, "===== BEGIN Device: FX STATS (Native) =====")
898 Вызывает UE_LOGF(LogDevice, Log, "[USED] RT Count   : %llu", RTUsed.size())
899 Вызывает UE_LOGF(LogDevice, Log, "[USED] RT Mem     : %0.2f MB", (float)RTMemUsed / (1024.0f * 1024.0f))
901 Вызывает UE_LOGF(LogDevice, Log, "[Unused] RT Count : %llu", RTCountUnused)
902 Вызывает UE_LOGF(LogDevice, Log, "[Unused] RT Mem   : %0.2f MB", (float)RTMemUnused / (1024.0f * 1024.0f))
904 Вызывает UE_LOGF(LogDevice, Log, "===== END Device  : FX STATS (Native) =====")
906 Вызывает Device::PrintStats()
```

<a id="sym-822380"></a>

## Device_FX::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 910 · function

```
Device_FX * Device_FX::Get()
```

AST · строки 910–918

```
912 Если (TextureGraphEngine::IsDestroying())
913   Выбрасывает исключение — throw std::runtime_error("Engine is shutting down!");
915 Объявляет — Device* Dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::FX);
916 Вызывает check(Dev)
917 Возвращает static_cast<Device_FX*>(Dev)
```

<a id="sym-822381"></a>

## Device_FX::InitTiles_Texture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 920 · function

```
void Device_FX::InitTiles_Texture(T_Tiles<BlobPtr> * Tiles,const BufferDescriptor & InTileDesc,bool bInitRaw)
```

AST · строки 920–944

```
922 Объявляет — size_t NumRows = Tiles->Rows();
923 Объявляет — size_t NumCols = Tiles->Cols();
925 Объявляет — BufferDescriptor TileDesc = InTileDesc;
926 Записывает в TileDesc.Format значение TextureHelper::FindOptimalSupportedFormat(InTileDesc.Format)
928 Цикл — for (int32 RowId = 0; RowId < NumRows; RowId++)
930   Цикл — for (int32 ColId = 0; ColId < NumCols; ColId++)
932     Записывает в TileDesc.Name значение TextureHelper::CreateTileName(InTileDesc.Name, RowId, ColId)
934     Объявляет — TexDescriptor TextureTileDesc(TileDesc);
935     Объявляет — TexPtr TileTex = std::make_shared<Tex>(TextureTileDesc);
936     Вызывает TileTex->InitTexture(nullptr, 0)
940     Объявляет — BlobPtr TileBlob = std::make_shared<Blob>(Device_FX::Get()->CreateFromTex(TileTex, bInitRaw));
941     Записывает в (*Tiles)[RowId][ColId] значение TileBlob
```

<a id="sym-822382"></a>

## Device_FX::InitTiles_RenderTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.cpp, строка 946 · function

```
void Device_FX::InitTiles_RenderTargets(BlobUPtr * Tiles,size_t NumRows,size_t NumCols,const BufferDescriptor & InTileDesc,bool bInitRaw)
```

AST · строки 946–964

```
948 Цикл — for (int32 RowId = 0; RowId < NumRows; RowId++)
950   Цикл — for (int32 ColId = 0; ColId < NumCols; ColId++)
952     Объявляет — TexDescriptor TileDesc(InTileDesc);
953     Записывает в TileDesc.Name значение TextureHelper::CreateTileName(InTileDesc.Name, RowId, ColId)
955     Объявляет — TexPtr TileTex = std::make_shared<Tex>(TileDesc);
956     Вызывает TileTex->InitRT()
960     Объявляет — BlobUPtr TileBlob = std::make_unique<Blob>(Device_FX::Get()->CreateFromTex(TileTex, bInitRaw));
961     Записывает в Tiles[RowId * NumCols + ColId] значение std::move(TileBlob)
```

<a id="sym-822383"></a>

## Device_FX::GCTextures

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 51 · prototype

```
UE_API void Device_FX::GCTextures()
```

[Разбор связанной реализации](symbols-0823.md#sym-822376)

<a id="sym-822384"></a>

## Device_FX::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 52 · prototype

```
UE_API void Device_FX::Free()
```

[Разбор связанной реализации](symbols-0823.md#sym-822338)

<a id="sym-822385"></a>

## Device_FX::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 53 · prototype

```
UE_API void Device_FX::ClearCache()
```

[Разбор связанной реализации](symbols-0823.md#sym-822375)

<a id="sym-822386"></a>

## Device_FX::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 58 · prototype

```
UE_API void Device_FX::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0823.md#sym-822339)

Комментарий исходника

```

FGCObject
```

<a id="sym-822387"></a>

## Device_FX::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 59 · prototype

```
UE_API FString Device_FX::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822340)

<a id="sym-822388"></a>

## Device_FX::FreeCacheInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 61 · prototype

```
UE_API void Device_FX::FreeCacheInternal(RenderTargetCache & TargetRTCache)
```

[Разбор связанной реализации](symbols-0823.md#sym-822341)

<a id="sym-822389"></a>

## Device_FX::FreeRTList

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 62 · prototype

```
UE_API void Device_FX::FreeRTList(RTList & RTList)
```

[Разбор связанной реализации](symbols-0823.md#sym-822342)

<a id="sym-822390"></a>

## Device_FX::FreeRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 63 · prototype

```
UE_API void Device_FX::FreeRenderTarget(HashType HashValue,UTextureRenderTarget2D * RT)
```

[Разбор связанной реализации](symbols-0823.md#sym-822362)

<a id="sym-822391"></a>

## Device_FX::CreateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 65 · prototype

```
UE_API UTextureRenderTarget2D * Device_FX::CreateRenderTarget(const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0823.md#sym-822361)

<a id="sym-822392"></a>

## Device_FX::SplitToTiles_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 66 · prototype

```
UE_API AsyncDeviceBufferRef Device_FX::SplitToTiles_Internal(const CombineSplitArgs & SplitArgs)
```

[Разбор связанной реализации](symbols-0823.md#sym-822353)

<a id="sym-822393"></a>

## Device_FX::AllocateRTArrayResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 68 · prototype

```
UE_API int32 Device_FX::AllocateRTArrayResource(TexArrayPtr TexArrayObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822369)

<a id="sym-822394"></a>

## Device_FX::AllocateRTResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 69 · prototype

```
UE_API int32 Device_FX::AllocateRTResource(TexPtr TextureObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822368)

<a id="sym-822395"></a>

## Device_FX::InitRTResource

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 70 · prototype

```
UE_API int32 Device_FX::InitRTResource(TexPtr TextureObj,UTextureRenderTarget * RT)
```

[Разбор связанной реализации](symbols-0823.md#sym-822367)

<a id="sym-822396"></a>

## Device_FX::PrintStats

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 73 · prototype

```
UE_API void Device_FX::PrintStats()
```

[Разбор связанной реализации](symbols-0823.md#sym-822379)

<a id="sym-822397"></a>

## Device_FX::Device_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 76 · prototype

```
UE_API Device_FX::Device_FX()
```

[Разбор связанной реализации](symbols-0823.md#sym-822336)

<a id="sym-822398"></a>

## Device_FX::~Device_FX

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 77 · prototype

```
UE_API Device_FX::~Device_FX()
```

[Разбор связанной реализации](symbols-0823.md#sym-822337)

<a id="sym-822399"></a>

## Device_FX::Use

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 79 · prototype

```
UE_API cti::continuable<int32> Device_FX::Use() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822343)

<a id="sym-822400"></a>

## Device_FX::GetStatArray

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 80 · prototype

```
UE_API void Device_FX::GetStatArray(TArray<FString> & ResourceArrayTiled,TArray<FString> & ResourceArrayUnTiled,TArray<FString> & TooltipListTiled,TArray<FString> & TooltipListUnTiled,FString & TotalStats)
```

[Разбор связанной реализации](symbols-0823.md#sym-822346)

<a id="sym-822401"></a>

## Device_FX::CreateFromRT

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 82 · prototype

```
UE_API DeviceBufferRef Device_FX::CreateFromRT(UTextureRenderTarget2D * RT,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0823.md#sym-822374)

Комментарий исходника

```
Must be called from the rendering thread
```

<a id="sym-822402"></a>

## Device_FX::CreateFromTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 83 · prototype

```
UE_API DeviceBufferRef Device_FX::CreateFromTexture(UTexture2D * TextureObj,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0823.md#sym-822373)

<a id="sym-822403"></a>

## Device_FX::CreateFromTex

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 84 · prototype

```
UE_API DeviceBufferRef Device_FX::CreateFromTex(TexPtr TextureObj,bool bInitRaw)
```

[Разбор связанной реализации](symbols-0823.md#sym-822371)

<a id="sym-822404"></a>

## Device_FX::CreateFromTexAndRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 85 · prototype

```
UE_API DeviceBufferRef Device_FX::CreateFromTexAndRaw(TexPtr TextureObj,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822372)

<a id="sym-822405"></a>

## Device_FX::CombineFromTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 87 · prototype

```
UE_API AsyncDeviceBufferRef Device_FX::CombineFromTiles(const CombineSplitArgs & CombineArgs)
```

[Разбор связанной реализации](symbols-0823.md#sym-822347)

<a id="sym-822406"></a>

## Device_FX::DrawTilesToBuffer_Deferred

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 89 · prototype

```
UE_API AsyncDeviceBufferRef Device_FX::DrawTilesToBuffer_Deferred(DeviceBufferRef buffer,const T_Tiles<DeviceBufferRef> & Tiles,const DrawTilesSettings * DrawSettings=nullptr,FLinearColor * ClearColor=nullptr)
```

[Разбор связанной реализации](symbols-0823.md#sym-822351)

<a id="sym-822407"></a>

## Device_FX::FillTextureArray_Deferred

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 90 · prototype

```
UE_API AsyncDeviceBufferRef Device_FX::FillTextureArray_Deferred(DeviceBufferRef buffer,const T_Tiles<DeviceBufferRef> & Tiles)
```

[Разбор связанной реализации](symbols-0823.md#sym-822349)

<a id="sym-822408"></a>

## Device_FX::SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 92 · prototype

```
UE_API AsyncDeviceBufferRef Device_FX::SplitToTiles(const CombineSplitArgs & splitArgs)
```

[Разбор связанной реализации](symbols-0823.md#sym-822355)

<a id="sym-822409"></a>

## Device_FX::AllocateRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 94 · prototype

```
UE_API TexPtr Device_FX::AllocateRenderTarget(const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0823.md#sym-822363)

<a id="sym-822410"></a>

## Device_FX::AllocateRenderTargetArray

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 95 · prototype

```
UE_API TexPtr Device_FX::AllocateRenderTargetArray(const BufferDescriptor & Desc,int32 NumTilesX,int32 NumTilesY)
```

[Разбор связанной реализации](symbols-0823.md#sym-822365)

<a id="sym-822411"></a>

## Device_FX::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 99 · prototype

```
UE_API void Device_FX::Update(float Delta)
```

[Разбор связанной реализации](symbols-0823.md#sym-822378)

<a id="sym-822412"></a>

## Device_FX::MarkForCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 100 · prototype

```
UE_API void Device_FX::MarkForCollection(TexPtr TextureObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822370)

<a id="sym-822413"></a>

## Device_FX::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 101 · function

```
FString Device_FX::Name() const
```

AST · строки 101–101

```
101 Возвращает "Device_FX"
```

<a id="sym-822414"></a>

## Device_FX::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 102 · prototype

```
UE_API void Device_FX::AddNativeTask(DeviceNativeTaskPtr task)
```

[Разбор связанной реализации](symbols-0823.md#sym-822377)

<a id="sym-822415"></a>

## Device_FX::RHI

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 107 · function

```
FRHICommandListImmediate & Device_FX::RHI() const
```

Возвращает результат FRHICommandListImmediate::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–110

```
109 Возвращает FRHICommandListImmediate::Get()
```

<a id="sym-822416"></a>

## Device_FX::InitTiles_Texture

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 115 · prototype

```
UE_API void Device_FX::InitTiles_Texture(T_Tiles<BlobPtr> * Tiles,const BufferDescriptor & InTileDesc,bool bInitRaw)
```

[Разбор связанной реализации](symbols-0823.md#sym-822381)

Комментарий исходника

```

Static functions
```

<a id="sym-822417"></a>

## Device_FX::InitTiles_RenderTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 116 · prototype

```
UE_API void Device_FX::InitTiles_RenderTargets(BlobUPtr * Tiles,size_t NumRows,size_t NumCols,const BufferDescriptor & InTileDesc,bool bInitRaw)
```

[Разбор связанной реализации](symbols-0823.md#sym-822382)

<a id="sym-822418"></a>

## Device_FX::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/FX/Device_FX.h, строка 118 · prototype

```
UE_API Device_FX * Device_FX::Get()
```

[Разбор связанной реализации](symbols-0823.md#sym-822380)

<a id="sym-822419"></a>

## DeviceBuffer_Mem::DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 8 · function

```
DeviceBuffer_Mem::DeviceBuffer_Mem(Device_Mem * Device,RawBufferPtr RawObj)
```

AST · строки 8–11

```
9 Инициализирует — : DeviceBuffer(Device, RawObj)
10 Пустое тело функции.
```

<a id="sym-822420"></a>

## DeviceBuffer_Mem::DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 13 · function

```
DeviceBuffer_Mem::DeviceBuffer_Mem(Device_Mem * Device,BufferDescriptor Desc,CHashPtr HashValue)
```

AST · строки 13–16

```
14 Инициализирует — : DeviceBuffer(Device, Desc, HashValue)
15 Пустое тело функции.
```

<a id="sym-822421"></a>

## DeviceBuffer_Mem::~DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 18 · function

```
DeviceBuffer_Mem::~DeviceBuffer_Mem()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-822422"></a>

## DeviceBuffer_Mem::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 22 · function

```
bool DeviceBuffer_Mem::IsCompatible(Device * Dev) const
```

Возвращает результат DeviceBuffer::IsCompatible с аргументами Dev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает DeviceBuffer::IsCompatible(Dev)
```

<a id="sym-822423"></a>

## DeviceBuffer_Mem::Allocate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 27 · function

```
void DeviceBuffer_Mem::Allocate()
```

AST · строки 27–38

```
29 Если (RawData)
30   Завершает вызов без значения
32 Объявляет — size_t Length = Desc.Size();
33 Вызывает check(Length > 0)
35 Объявляет — uint8* Data = new uint8 [Length];
36 Записывает в RawData значение std::make_shared<RawBuffer>(Data, Length, Desc, nullptr)
37 Записывает в HashValue значение RawData->Hash()
```

<a id="sym-822424"></a>

## DeviceBuffer_Mem::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 40 · function

```
AsyncBufferResultPtr DeviceBuffer_Mem::TransferFrom(DeviceBufferRef & Source)
```

AST · строки 40–52

```
42 Возвращает Source->Raw() .then([this](RawBufferPtr RawObj) mutable { RawData = RawObj; return RawData->LoadRawBuffer(true); }) .then([this](RawBuffer*) { return std::make_shared<BufferResult>(); })
```

<a id="sym-822425"></a>

## DeviceBuffer_Mem::TransferFrom::__anon651dab960102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 44 · function

```
DeviceBuffer_Mem::TransferFrom::__anon651dab960102(RawBufferPtr RawObj)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Записывает в RawData значение RawObj
46 Возвращает RawData->LoadRawBuffer(true)
```

<a id="sym-822426"></a>

## DeviceBuffer_Mem::TransferFrom::__anon651dab960202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 49 · function

```
DeviceBuffer_Mem::TransferFrom::__anon651dab960202(RawBuffer*)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-822427"></a>

## DeviceBuffer_Mem::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 54 · function

```
RawBufferPtr DeviceBuffer_Mem::Raw_Now()
```

AST · строки 54–60

```
56 Если (!RawData)
57   Вызывает Allocate()
59 Возвращает RawData
```

<a id="sym-822428"></a>

## DeviceBuffer_Mem::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 62 · function

```
size_t DeviceBuffer_Mem::MemSize() const
```

AST · строки 62–68

```
64 Если (!RawData)
65   Возвращает 0
67 Возвращает RawData->GetLength()
```

<a id="sym-822429"></a>

## DeviceBuffer_Mem::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 70 · function

```
AsyncBufferResultPtr DeviceBuffer_Mem::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 70–79

```
72 Вызывает check(OwnerDevice == Device_Mem::Get())
73 Вызывает check(BindInfo.Dev == OwnerDevice)
75 Если (!RawData)
76   Вызывает Allocate()
78 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822430"></a>

## DeviceBuffer_Mem::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 81 · function

```
DeviceBuffer * DeviceBuffer_Mem::CreateFromRaw(RawBufferPtr RawObj)
```

AST · строки 81–84

```
83 Возвращает new DeviceBuffer_Mem(static_cast<Device_Mem*>(OwnerDevice), RawObj)
```

<a id="sym-822431"></a>

## DeviceBuffer_Mem::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.cpp, строка 86 · function

```
DeviceBuffer * DeviceBuffer_Mem::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

AST · строки 86–89

```
88 Возвращает new DeviceBuffer_Mem(static_cast<Device_Mem*>(OwnerDevice), NewDesc, NewHashValue)
```

<a id="sym-822432"></a>

## DeviceBuffer_Mem::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 20 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Mem::CreateFromRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822430)

<a id="sym-822433"></a>

## DeviceBuffer_Mem::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 21 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Mem::CreateFromDesc(BufferDescriptor NewDesc,CHashPtr NewHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822431)

<a id="sym-822434"></a>

## DeviceBuffer_Mem::Allocate

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 23 · prototype

```
UE_API void DeviceBuffer_Mem::Allocate()
```

[Разбор связанной реализации](symbols-0823.md#sym-822423)

<a id="sym-822435"></a>

## DeviceBuffer_Mem::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 24 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Mem::TransferFrom(DeviceBufferRef & Source)
```

[Разбор связанной реализации](symbols-0823.md#sym-822424)

<a id="sym-822436"></a>

## DeviceBuffer_Mem::DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 27 · prototype

```
UE_API DeviceBuffer_Mem::DeviceBuffer_Mem(Device_Mem * Device,BufferDescriptor Desc,CHashPtr HashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822420)

<a id="sym-822437"></a>

## DeviceBuffer_Mem::DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 28 · prototype

```
UE_API DeviceBuffer_Mem::DeviceBuffer_Mem(Device_Mem * Device,RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822419)

<a id="sym-822438"></a>

## DeviceBuffer_Mem::~DeviceBuffer_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 29 · prototype

```
UE_API DeviceBuffer_Mem::~DeviceBuffer_Mem()
```

[Разбор связанной реализации](symbols-0823.md#sym-822421)

<a id="sym-822439"></a>

## DeviceBuffer_Mem::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 34 · prototype

```
UE_API RawBufferPtr DeviceBuffer_Mem::Raw_Now()
```

[Разбор связанной реализации](symbols-0823.md#sym-822427)

Комментарий исходника

```

DeviceBuffer implementation
```

<a id="sym-822440"></a>

## DeviceBuffer_Mem::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 35 · prototype

```
UE_API size_t DeviceBuffer_Mem::MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822428)

<a id="sym-822441"></a>

## DeviceBuffer_Mem::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 36 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Mem::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822429)

<a id="sym-822442"></a>

## DeviceBuffer_Mem::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/DeviceBuffer_Mem.h, строка 40 · prototype

```
UE_API bool DeviceBuffer_Mem::IsCompatible(Device * Dev) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822422)

Комментарий исходника

```
With base implementations
virtual void					Release() override;
```

<a id="sym-822443"></a>

## Device_Mem::Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 8 · function

```
Device_Mem::Device_Mem(DeviceType Type,DeviceBuffer * BufferFactory)
```

AST · строки 8–10

```
8 Инициализирует — : Device(Type, BufferFactory)
9 Пустое тело функции.
```

<a id="sym-822444"></a>

## Device_Mem::Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 12 · function

```
Device_Mem::Device_Mem()
```

AST · строки 12–19

```
12 Инициализирует — : Device_Mem(DeviceType::Mem, new DeviceBuffer_Mem(this, BufferDescriptor(), std::make_shared<CHash>(0xDeadBeef, true)))
14 Записывает в ShouldPrintStats значение false
15 Записывает в MaxThreads значение FTaskGraphInterface::Get().GetNumWorkerThreads()
17 Объявляет — auto MemConstants = FPlatformMemory::GetConstants();
18 Записывает в MaxMemory значение (size_t)((float)MemConstants.TotalPhysical * 0.5f)
```

<a id="sym-822445"></a>

## Device_Mem::~Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 21 · function

```
Device_Mem::~Device_Mem()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-822446"></a>

## Device_Mem::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 25 · function

```
void Device_Mem::Update(float Delta)
```

AST · строки 25–36

```
27 Вызывает check(IsInGameThread())
35 Вызывает Device::Update(Delta)
```

<a id="sym-822447"></a>

## Device_Mem::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 38 · function

```
void Device_Mem::AddNativeTask(DeviceNativeTaskPtr Task)
```

AST · строки 38–48

```
45 Вызывает check(Task->GetExecutionThread() != ENamedThreads::GameThread)
47 Вызывает Device::AddNativeTask(Task)
```

<a id="sym-822448"></a>

## Device_Mem::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.cpp, строка 50 · function

```
Device_Mem * Device_Mem::Get()
```

AST · строки 50–55

```
52 Объявляет — Device* Dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Mem);
53 Вызывает check(Dev)
54 Возвращает static_cast<Device_Mem*>(Dev)
```

<a id="sym-822449"></a>

## Device_Mem::Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 12 · prototype

```
UE_API Device_Mem::Device_Mem(DeviceType Type,DeviceBuffer * BufferFactory)
```

[Разбор связанной реализации](symbols-0823.md#sym-822443)

<a id="sym-822450"></a>

## Device_Mem::Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 15 · prototype

```
UE_API Device_Mem::Device_Mem()
```

[Разбор связанной реализации](symbols-0823.md#sym-822444)

<a id="sym-822451"></a>

## Device_Mem::~Device_Mem

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 16 · prototype

```
UE_API Device_Mem::~Device_Mem()
```

[Разбор связанной реализации](symbols-0823.md#sym-822445)

<a id="sym-822452"></a>

## Device_Mem::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 18 · function

```
FString Device_Mem::Name() const
```

AST · строки 18–18

```
18 Возвращает "Device_Mem"
```

<a id="sym-822453"></a>

## Device_Mem::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 19 · prototype

```
UE_API void Device_Mem::Update(float Delta)
```

[Разбор связанной реализации](symbols-0823.md#sym-822446)

<a id="sym-822454"></a>

## Device_Mem::AddNativeTask

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 20 · prototype

```
UE_API void Device_Mem::AddNativeTask(DeviceNativeTaskPtr Task)
```

[Разбор связанной реализации](symbols-0823.md#sym-822447)

<a id="sym-822455"></a>

## Device_Mem::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Mem/Device_Mem.h, строка 25 · prototype

```
UE_API Device_Mem * Device_Mem::Get()
```

[Разбор связанной реализации](symbols-0823.md#sym-822448)

Комментарий исходника

```

Static functions
```

<a id="sym-822456"></a>

## DeviceBuffer_MemCM::DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 7 · function

```
DeviceBuffer_MemCM::DeviceBuffer_MemCM(Device_MemCM * Dev,RawBufferPtr InRawObj)
```

AST · строки 7–12

```
8 Инициализирует — : DeviceBuffer_Mem(Dev, InRawObj)
11 Вызывает check(RawData->IsCompressed())
```

<a id="sym-822457"></a>

## DeviceBuffer_MemCM::DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 14 · function

```
DeviceBuffer_MemCM::DeviceBuffer_MemCM(Device_MemCM * Dev,BufferDescriptor InDesc,CHashPtr InHashValue)
```

AST · строки 14–17

```
15 Инициализирует — : DeviceBuffer_Mem(Dev, InDesc, InHashValue)
16 Пустое тело функции.
```

<a id="sym-822458"></a>

## DeviceBuffer_MemCM::~DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 19 · function

```
DeviceBuffer_MemCM::~DeviceBuffer_MemCM()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-822459"></a>

## DeviceBuffer_MemCM::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 23 · function

```
bool DeviceBuffer_MemCM::IsCompatible(Device * Dev) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–27

```
26 Возвращает true
```

<a id="sym-822460"></a>

## DeviceBuffer_MemCM::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 29 · function

```
AsyncBufferResultPtr DeviceBuffer_MemCM::TransferFrom(DeviceBufferRef & Source)
```

AST · строки 29–45

```
31 Возвращает Source->Raw() .then([this](RawBufferPtr RawObj) mutable { RawData = RawObj; return RawData->LoadRawBuffer(false); }) .then([this, Source](RawBuffer*) { return RawData->Compress(); }) .then([this](RawBuffer*) { return std::make_shared<BufferResult>(); })
```

<a id="sym-822461"></a>

## DeviceBuffer_MemCM::TransferFrom::__anon8678d0360102

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 33 · function

```
DeviceBuffer_MemCM::TransferFrom::__anon8678d0360102(RawBufferPtr RawObj)
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [this]
34 Записывает в RawData значение RawObj
35 Возвращает RawData->LoadRawBuffer(false)
```

<a id="sym-822462"></a>

## DeviceBuffer_MemCM::TransferFrom::__anon8678d0360202

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 38 · function

```
DeviceBuffer_MemCM::TransferFrom::__anon8678d0360202(RawBuffer*)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this, Source]
39 Возвращает RawData->Compress()
```

<a id="sym-822463"></a>

## DeviceBuffer_MemCM::TransferFrom::__anon8678d0360302

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 42 · function

```
DeviceBuffer_MemCM::TransferFrom::__anon8678d0360302(RawBuffer*)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Возвращает std::make_shared<BufferResult>()
```

<a id="sym-822464"></a>

## DeviceBuffer_MemCM::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 47 · function

```
RawBufferPtr DeviceBuffer_MemCM::Raw_Now()
```

Возвращает результат DeviceBuffer_Mem::Raw_Now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает DeviceBuffer_Mem::Raw_Now()
```

<a id="sym-822465"></a>

## DeviceBuffer_MemCM::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 52 · function

```
size_t DeviceBuffer_MemCM::MemSize() const
```

AST · строки 52–58

```
54 Если (!RawData)
55   Возвращает 0
57 Возвращает RawData->GetLength()
```

<a id="sym-822466"></a>

## DeviceBuffer_MemCM::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 60 · function

```
AsyncBufferResultPtr DeviceBuffer_MemCM::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

AST · строки 60–65

```
63 Вызывает check(false)
64 Выбрасывает исключение — throw std::runtime_error("DeviceBuffer_MemCM is unbindable");
```

<a id="sym-822467"></a>

## DeviceBuffer_MemCM::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 67 · function

```
DeviceBuffer * DeviceBuffer_MemCM::CreateFromRaw(RawBufferPtr raw)
```

AST · строки 67–70

```
69 Возвращает new DeviceBuffer_MemCM(static_cast<Device_MemCM*>(OwnerDevice), raw)
```

<a id="sym-822468"></a>

## DeviceBuffer_MemCM::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.cpp, строка 72 · function

```
DeviceBuffer * DeviceBuffer_MemCM::CreateFromDesc(BufferDescriptor InDesc,CHashPtr InHashValue)
```

AST · строки 72–75

```
74 Возвращает new DeviceBuffer_MemCM(static_cast<Device_MemCM*>(OwnerDevice), InDesc, InHashValue)
```

<a id="sym-822469"></a>

## DeviceBuffer_MemCM::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 20 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_MemCM::CreateFromRaw(RawBufferPtr InRawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822467)

<a id="sym-822470"></a>

## DeviceBuffer_MemCM::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 21 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_MemCM::CreateFromDesc(BufferDescriptor InDesc,CHashPtr InHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822468)

<a id="sym-822471"></a>

## DeviceBuffer_MemCM::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 23 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_MemCM::TransferFrom(DeviceBufferRef & Source)
```

[Разбор связанной реализации](symbols-0823.md#sym-822460)

<a id="sym-822472"></a>

## DeviceBuffer_MemCM::DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 25 · prototype

```
UE_API DeviceBuffer_MemCM::DeviceBuffer_MemCM(Device_MemCM * Dev,BufferDescriptor InDesc,CHashPtr InHashValue)
```

[Разбор связанной реализации](symbols-0823.md#sym-822457)

<a id="sym-822473"></a>

## DeviceBuffer_MemCM::DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 26 · prototype

```
UE_API DeviceBuffer_MemCM::DeviceBuffer_MemCM(Device_MemCM * Dev,RawBufferPtr InRawObj)
```

[Разбор связанной реализации](symbols-0823.md#sym-822456)

<a id="sym-822474"></a>

## DeviceBuffer_MemCM::~DeviceBuffer_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 27 · prototype

```
UE_API DeviceBuffer_MemCM::~DeviceBuffer_MemCM()
```

[Разбор связанной реализации](symbols-0823.md#sym-822458)

<a id="sym-822475"></a>

## DeviceBuffer_MemCM::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 32 · prototype

```
UE_API RawBufferPtr DeviceBuffer_MemCM::Raw_Now()
```

[Разбор связанной реализации](symbols-0823.md#sym-822464)

Комментарий исходника

```

DeviceBuffer implementation
```

<a id="sym-822476"></a>

## DeviceBuffer_MemCM::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 33 · prototype

```
UE_API size_t DeviceBuffer_MemCM::MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822465)

<a id="sym-822477"></a>

## DeviceBuffer_MemCM::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 34 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_MemCM::Bind(const BlobTransform * Transform,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822466)

<a id="sym-822478"></a>

## DeviceBuffer_MemCM::IsCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/DeviceBuffer_MemCM.h, строка 38 · prototype

```
UE_API bool DeviceBuffer_MemCM::IsCompatible(Device * Dev) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822459)

Комментарий исходника

```
With base implementations
virtual void					Release() override;
```

<a id="sym-822479"></a>

## Device_MemCM::Device_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.cpp, строка 7 · function

```
Device_MemCM::Device_MemCM()
```

AST · строки 7–16

```
7 Инициализирует — : Device_Mem(DeviceType::MemCompressed, new DeviceBuffer_MemCM(this, BufferDescriptor(), std::make_shared<CHash>(0xDeadBeef, true)))
9 Записывает в ShouldPrintStats значение false
10 Записывает в MaxThreads значение FTaskGraphInterface::Get().GetNumWorkerThreads()
12 Объявляет — auto memConstants = FPlatformMemory::GetConstants();
13 Записывает в MaxMemory значение (size_t)((float)memConstants.TotalPhysical * 0.5f)
15 Записывает в MinLastUsageDuration значение DefaultMinLastUsageDuration * 10
```

<a id="sym-822480"></a>

## Device_MemCM::~Device_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.cpp, строка 18 · function

```
Device_MemCM::~Device_MemCM()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-822481"></a>

## Device_MemCM::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.cpp, строка 22 · function

```
void Device_MemCM::Update(float Delta)
```

AST · строки 22–32

```
24 Вызывает check(IsInGameThread())
31 Вызывает Device::Update(Delta)
```

<a id="sym-822482"></a>

## Device_MemCM::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.cpp, строка 34 · function

```
Device_MemCM * Device_MemCM::Get()
```

AST · строки 34–39

```
36 Объявляет — Device* dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::MemCompressed);
37 Вызывает check(dev)
38 Возвращает static_cast<Device_MemCM*>(dev)
```

<a id="sym-822483"></a>

## Device_MemCM::Device_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.h, строка 12 · prototype

```
UE_API Device_MemCM::Device_MemCM()
```

[Разбор связанной реализации](symbols-0823.md#sym-822479)

<a id="sym-822484"></a>

## Device_MemCM::~Device_MemCM

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.h, строка 13 · prototype

```
UE_API Device_MemCM::~Device_MemCM()
```

[Разбор связанной реализации](symbols-0823.md#sym-822480)

<a id="sym-822485"></a>

## Device_MemCM::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.h, строка 15 · function

```
FString Device_MemCM::Name() const
```

AST · строки 15–15

```
15 Возвращает "Device_MemCM"
```

<a id="sym-822486"></a>

## Device_MemCM::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.h, строка 16 · prototype

```
UE_API void Device_MemCM::Update(float Delta)
```

[Разбор связанной реализации](symbols-0823.md#sym-822481)

<a id="sym-822487"></a>

## Device_MemCM::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/MemCM/Device_MemCM.h, строка 21 · prototype

```
UE_API Device_MemCM * Device_MemCM::Get()
```

[Разбор связанной реализации](symbols-0823.md#sym-822482)

Комментарий исходника

```

Static functions
```

<a id="sym-822488"></a>

## DeviceBuffer_Null::DeviceBuffer_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 5 · function

```
DeviceBuffer_Null::DeviceBuffer_Null(Device_Null * device,BufferDescriptor desc,CHashPtr hash)
```

AST · строки 5–8

```
6 Инициализирует — : DeviceBuffer(device, desc, hash)
7 Пустое тело функции.
```

<a id="sym-822489"></a>

## DeviceBuffer_Null::~DeviceBuffer_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 10 · function

```
DeviceBuffer_Null::~DeviceBuffer_Null()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-822490"></a>

## DeviceBuffer_Null::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 14 · function

```
DeviceBuffer * DeviceBuffer_Null::CreateFromRaw(RawBufferPtr rawBuffer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 14–18

```
17 Возвращает nullptr
```

<a id="sym-822491"></a>

## DeviceBuffer_Null::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 20 · function

```
AsyncBufferResultPtr DeviceBuffer_Null::TransferFrom(DeviceBufferRef & source)
```

AST · строки 20–24

```
23 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822492"></a>

## DeviceBuffer_Null::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 26 · function

```
DeviceBuffer * DeviceBuffer_Null::CreateFromDesc(BufferDescriptor desc,CHashPtr hash)
```

AST · строки 26–29

```
28 Возвращает new DeviceBuffer_Null(static_cast<Device_Null*>(OwnerDevice), desc, hash)
```

<a id="sym-822493"></a>

## DeviceBuffer_Null::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 31 · function

```
RawBufferPtr DeviceBuffer_Null::Raw_Now()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–34

```
33 Возвращает nullptr
```

<a id="sym-822494"></a>

## DeviceBuffer_Null::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 36 · function

```
size_t DeviceBuffer_Null::MemSize() const
```

AST · строки 36–39

```
38 Возвращает 0
```

<a id="sym-822495"></a>

## DeviceBuffer_Null::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 41 · function

```
AsyncBufferResultPtr DeviceBuffer_Null::Bind(const BlobTransform * transform,const ResourceBindInfo & bindInfo)
```

AST · строки 41–44

```
43 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-822496"></a>

## DeviceBuffer_Null::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 46 · function

```
bool DeviceBuffer_Null::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-822497"></a>

## DeviceBuffer_Null::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 51 · function

```
bool DeviceBuffer_Null::IsNull() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-822498"></a>

## DeviceBuffer_Null::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.cpp, строка 56 · function

```
bool DeviceBuffer_Null::IsTransient() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-822499"></a>

## DeviceBuffer_Null::CreateFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 14 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Null::CreateFromRaw(RawBufferPtr rawBuffer)
```

[Разбор связанной реализации](symbols-0823.md#sym-822490)

<a id="sym-822500"></a>

## DeviceBuffer_Null::CreateFromDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 15 · prototype

```
UE_API DeviceBuffer * DeviceBuffer_Null::CreateFromDesc(BufferDescriptor desc,CHashPtr hash)
```

[Разбор связанной реализации](symbols-0823.md#sym-822492)

<a id="sym-822501"></a>

## DeviceBuffer_Null::TransferFrom

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 17 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Null::TransferFrom(DeviceBufferRef & source)
```

[Разбор связанной реализации](symbols-0823.md#sym-822491)

<a id="sym-822502"></a>

## DeviceBuffer_Null::DeviceBuffer_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 20 · prototype

```
UE_API DeviceBuffer_Null::DeviceBuffer_Null(Device_Null * device,BufferDescriptor desc,CHashPtr hash)
```

[Разбор связанной реализации](symbols-0823.md#sym-822488)

<a id="sym-822503"></a>

## DeviceBuffer_Null::~DeviceBuffer_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 21 · prototype

```
UE_API DeviceBuffer_Null::~DeviceBuffer_Null()
```

[Разбор связанной реализации](symbols-0823.md#sym-822489)

<a id="sym-822504"></a>

## DeviceBuffer_Null::Raw_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 23 · prototype

```
UE_API RawBufferPtr DeviceBuffer_Null::Raw_Now()
```

[Разбор связанной реализации](symbols-0823.md#sym-822493)

<a id="sym-822505"></a>

## DeviceBuffer_Null::MemSize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 24 · prototype

```
UE_API size_t DeviceBuffer_Null::MemSize() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822494)

<a id="sym-822506"></a>

## DeviceBuffer_Null::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 25 · prototype

```
UE_API AsyncBufferResultPtr DeviceBuffer_Null::Bind(const BlobTransform * transform,const ResourceBindInfo & bindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822495)

<a id="sym-822507"></a>

## DeviceBuffer_Null::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 26 · prototype

```
UE_API bool DeviceBuffer_Null::IsValid() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822496)

<a id="sym-822508"></a>

## DeviceBuffer_Null::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 27 · prototype

```
UE_API bool DeviceBuffer_Null::IsNull() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822497)

<a id="sym-822509"></a>

## DeviceBuffer_Null::IsTransient

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/DeviceBuffer_Null.h, строка 28 · prototype

```
UE_API bool DeviceBuffer_Null::IsTransient() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822498)

<a id="sym-822510"></a>

## Device_Null::Device_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.cpp, строка 7 · function

```
Device_Null::Device_Null()
```

AST · строки 7–10

```
7 Инициализирует — : Device(DeviceType::Null, new DeviceBuffer_Null(this, BufferDescriptor(), std::make_shared<CHash>(0xDeadBeef, true)))
9 Записывает в ShouldPrintStats значение false
```

<a id="sym-822511"></a>

## Device_Null::~Device_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.cpp, строка 12 · function

```
Device_Null::~Device_Null()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-822512"></a>

## Device_Null::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.cpp, строка 16 · function

```
Device_Null * Device_Null::Get()
```

AST · строки 16–21

```
18 Объявляет — Device* Dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Null);
19 Вызывает check(Dev)
20 Возвращает static_cast<Device_Null*>(Dev)
```

<a id="sym-822513"></a>

## Device_Null::Collect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.cpp, строка 23 · function

```
void Device_Null::Collect(DeviceBuffer * Buffer)
```

AST · строки 23–26

```
25 Операция — delete Buffer
```

<a id="sym-822514"></a>

## Device_Null::Collect

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.h, строка 13 · prototype

```
UE_API void Device_Null::Collect(DeviceBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0823.md#sym-822513)

<a id="sym-822515"></a>

## Device_Null::Device_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.h, строка 16 · prototype

```
UE_API Device_Null::Device_Null()
```

[Разбор связанной реализации](symbols-0823.md#sym-822510)

<a id="sym-822516"></a>

## Device_Null::~Device_Null

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.h, строка 17 · prototype

```
UE_API Device_Null::~Device_Null()
```

[Разбор связанной реализации](symbols-0823.md#sym-822511)

<a id="sym-822517"></a>

## Device_Null::Name

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.h, строка 19 · function

```
FString Device_Null::Name() const
```

AST · строки 19–19

```
19 Возвращает "Device_Null"
```

<a id="sym-822518"></a>

## Device_Null::Get

Plugins/TextureGraph/Source/TextureGraphEngine/Device/Null/Device_Null.h, строка 24 · prototype

```
UE_API Device_Null * Device_Null::Get()
```

[Разбор связанной реализации](symbols-0823.md#sym-822512)

Комментарий исходника

```

Static functions
```

<a id="sym-822519"></a>

## DeviceNativeTask_CompareStrong::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 19 · prototype

```
bool DeviceNativeTask_CompareStrong::operator ()(const std::shared_ptr<DeviceNativeTask> & LHS,const std::shared_ptr<DeviceNativeTask> & RHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821886)

<a id="sym-822520"></a>

## DeviceNativeTask_CompareWeak::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 25 · prototype

```
bool DeviceNativeTask_CompareWeak::operator ()(const std::weak_ptr<DeviceNativeTask> & InLHS,const std::weak_ptr<DeviceNativeTask> & InRHS)
```

[Разбор связанной реализации](symbols-0822.md#sym-821887)

<a id="sym-822521"></a>

## GenericTaskPriorityQueue::remove

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 43 · function

```
bool GenericTaskPriorityQueue::remove(PtrType value)
```

AST · строки 43–56

```
45 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
47 Объявляет — auto it = std::find(this->c.begin(), this->c.end(), value);
49 Если (it != PriorityQueue::c.end())
51   Вызывает PriorityQueue::c.erase(it)
52   Возвращает true
54 Иначе
55   Возвращает false
```

<a id="sym-822522"></a>

## GenericTaskPriorityQueue::add

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 58 · function

```
void GenericTaskPriorityQueue::add(PtrType p)
```

AST · строки 58–63

```
60 Объявляет — std::lock_guard<std::mutex> lock(Mutex);
61 Вызывает PriorityQueue::push(p)
62 Вызывает CondVar.notify_one()
```

<a id="sym-822523"></a>

## GenericTaskPriorityQueue::lock

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 65 · function

```
void GenericTaskPriorityQueue::lock()
```

Передаёт управление Mutex.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Mutex.lock()
```

<a id="sym-822524"></a>

## GenericTaskPriorityQueue::unlock

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 70 · function

```
void GenericTaskPriorityQueue::unlock()
```

Передаёт управление Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Mutex.unlock()
```

<a id="sym-822525"></a>

## GenericTaskPriorityQueue::reserve

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 75 · function

```
void GenericTaskPriorityQueue::reserve(size_t size)
```

AST · строки 75–79

```
77 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
78 Вызывает PriorityQueue::c.reserve(size)
```

<a id="sym-822526"></a>

## GenericTaskPriorityQueue::resize

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 81 · function

```
void GenericTaskPriorityQueue::resize(size_t size)
```

AST · строки 81–85

```
83 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
84 Вызывает PriorityQueue::c.resize(size)
```

<a id="sym-822527"></a>

## GenericTaskPriorityQueue::size

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 87 · function

```
size_t GenericTaskPriorityQueue::size() const
```

AST · строки 87–91

```
89 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
90 Возвращает PriorityQueue::size()
```

<a id="sym-822528"></a>

## GenericTaskPriorityQueue::accessInnerVector_Unsafe

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 93 · function

```
const std::vector<PtrType> & GenericTaskPriorityQueue::accessInnerVector_Unsafe() const
```

Границы Ctags · строки 93–96

```
95 Возвращает PriorityQueue::c
```

<a id="sym-822529"></a>

## GenericTaskPriorityQueue::waitNext

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 98 · function

```
PtrType GenericTaskPriorityQueue::waitNext()
```

AST · строки 98–110

```
100 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
103 Если (!PriorityQueue::size())
104   Вызывает CondVar.wait(lock)
106 Объявляет — auto next = PriorityQueue::top();
107 Вызывает PriorityQueue::pop()
109 Возвращает next
```

<a id="sym-822530"></a>

## GenericTaskPriorityQueue::wait

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 112 · function

```
void GenericTaskPriorityQueue::wait()
```

AST · строки 112–119

```
114 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
117 Если (!PriorityQueue::size())
118   Вызывает CondVar.wait(lock)
```

<a id="sym-822531"></a>

## GenericTaskPriorityQueue::to_vector

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 121 · function

```
std::vector<PtrType> GenericTaskPriorityQueue::to_vector() const
```

AST · строки 121–137

```
123 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
124 Объявляет — PriorityQueue copy = *this;
126 Объявляет — std::vector<PtrType> vec(copy.size());
129 Объявляет — size_t index = 0;
130 Цикл с условием — while (!copy.empty())
132   Записывает в vec[index++] значение copy.top()
133   Вызывает copy.pop()
136 Возвращает vec
```

<a id="sym-822532"></a>

## GenericTaskPriorityQueue::addBeginAndEnd

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 139 · function

```
void GenericTaskPriorityQueue::addBeginAndEnd(PtrType begin,PtrType end)
```

AST · строки 139–145

```
141 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
143 Вызывает PriorityQueue::c.insert(PriorityQueue::c.begin(), begin)
144 Вызывает PriorityQueue::c.push_back(end)
```

<a id="sym-822533"></a>

## GenericTaskPriorityQueue::clear

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 147 · function

```
void GenericTaskPriorityQueue::clear()
```

AST · строки 147–151

```
149 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
150 Вызывает PriorityQueue::c.clear()
```

<a id="sym-822534"></a>

## GenericTaskPriorityQueue::to_vector_and_clear

Plugins/TextureGraph/Source/TextureGraphEngine/Device/TaskPriorityQueue.h, строка 153 · function

```
std::vector<PtrType> GenericTaskPriorityQueue::to_vector_and_clear()
```

AST · строки 153–167

```
155 Объявляет — std::unique_lock<std::mutex> lock(Mutex);
157 Объявляет — size_t index = 0;
158 Объявляет — std::vector<PtrType> vec(PriorityQueue::size());
160 Цикл с условием — while (!PriorityQueue::empty())
162   Записывает в vec[index++] значение PriorityQueue::top()
163   Вызывает PriorityQueue::pop()
166 Возвращает vec
```

<a id="sym-822535"></a>

## GetJobName

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 25 · function

```
FString GetJobName(FString name)
```

AST · строки 25–28

```
27 Возвращает FString::Printf(TEXT("T_ExportAsUAsset_%s"), *name)
```

<a id="sym-822536"></a>

## Job_ExportAsUAsset::Job_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 30 · function

```
Job_ExportAsUAsset::Job_ExportAsUAsset(UMixInterface * Mix,int32 TargetId,FExportMapSettings InSetting,FString OutputFolder,UObject * InErrorOwner,uint16 Priority,uint64 id)
```

AST · строки 30–36

```
31 Инициализирует — : Job(Mix,TargetId, std::make_shared<Null_Transform>(Device_Mem::Get(), TEXT("T_ExportAsUAsset"), true, false), InErrorOwner, Priority) , Setting(InSetting) , OutFolder(OutputFolder)
35 Записывает в DeviceNativeTask::Name значение GetJobName(InSetting.Name.ToString())
```

<a id="sym-822537"></a>

## Job_ExportAsUAsset::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 38 · function

```
cti::continuable<int32> Job_ExportAsUAsset::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 38–54

```
40 Объявляет — auto hash = Job::Hash();
41 Объявляет — BlobPtr cachedResult = TextureGraphEngine::GetBlobber()->Find(hash->Value());
44 Если (cachedResult)
46   Записывает в bIsCulled значение true
47   Записывает в bIsDone значение true
48   Вызывает MarkJobDone()
50   Возвращает cti::make_ready_continuable(0)
53 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822538"></a>

## Job_ExportAsUAsset::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 56 · function

```
cti::continuable<int32> Job_ExportAsUAsset::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 56–118

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Если (TextureGraphEngine::BlockCommandlets())
60     Возвращает cti::make_ready_continuable(0)
62   Вызывает UE_LOGF(LogData, Log, "Exporting As UAsset: %ls [Width: %d Height: %d]", *(Setting.Name.ToString()), Setting.Width, Setting.Height)
64   Если (IsDone())
66     Вызывает MarkJobDone()
67     Возвращает cti::make_ready_continuable(0)
70   Объявляет — RawBufferPtr rawPtr;
72   Возвращает Job::BeginNative(RunInfo) .then([]() { return PromiseUtil::OnGameThread(); }) .then([this](int32) { return Setting.Map->CombineTiles(false,false); }) .then([this](BufferResultPtr bufferPtr) { UE_LOGF(LogData, Log, "[Export As UAsset - %ls] Calling Export ...", *Setting.Name.ToString()); DeviceBufferRef Buffer = Setting.Map->GetBufferRef(); return Buffer->Raw(); }) .then([this](RawBufferPtr RawObj) { FName fileName = Setting.Name; check(RawObj->GetData()); UE_LOGF(LogData, Display, "   - Writing RawObj Buffer to filename: %ls", *fileName.ToString()); return TextureExporter::ExportRawAsUAsset(RawObj, Setting, OutFolder, fileName); }) .then([this](int32) mutable { Setting.OnDone.ExecuteIfBound(Setting); //promise.set_value(0); UE_LOGF(LogData, Display, "Exporting finished"); return EndNative(); }) .then([this](JobResultPtr) { SetPromise(0); return 0; }) .fail([this](std::exception_ptr e) mutable { UE_LOGF(LogData, Log, "[Exporting As UAsset - %ls] Promise failure!", *Setting.Name.ToString()); Setting.OnDone.ExecuteIfBound(Setting); EndNative(); return -1; })
115   Ветка препроцессора — #else
116     Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822539"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700102

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 74 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает PromiseUtil::OnGameThread()
```

<a id="sym-822540"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700202

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 78 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700202(int32)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Возвращает Setting.Map->CombineTiles(false,false)
```

<a id="sym-822541"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700302

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 82 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700302(BufferResultPtr bufferPtr)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this]
83 Вызывает UE_LOGF(LogData, Log, "[Export As UAsset - %ls] Calling Export ...", *Setting.Name.ToString())
84 Объявляет — DeviceBufferRef Buffer = Setting.Map->GetBufferRef();
85 Возвращает Buffer->Raw()
```

<a id="sym-822542"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700402

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 88 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700402(RawBufferPtr RawObj)
```

Лямбда AST · строки 88–95

```
87 Захват лямбды — [this]
89 Объявляет — FName fileName = Setting.Name;
91 Вызывает check(RawObj->GetData())
93 Вызывает UE_LOGF(LogData, Display, "   - Writing RawObj Buffer to filename: %ls", *fileName.ToString())
94 Возвращает TextureExporter::ExportRawAsUAsset(RawObj, Setting, OutFolder, fileName)
```

<a id="sym-822543"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700502

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 97 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700502(int32)
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [this]
98 Вызывает Setting.OnDone.ExecuteIfBound(Setting)
100 Вызывает UE_LOGF(LogData, Display, "Exporting finished")
101 Возвращает EndNative()
```

<a id="sym-822544"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700602

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 104 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700602(JobResultPtr)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [this]
105 Вызывает SetPromise(0)
106 Возвращает 0
```

<a id="sym-822545"></a>

## Job_ExportAsUAsset::ExecAsync::__anone5008f700702

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 109 · function

```
Job_ExportAsUAsset::ExecAsync::__anone5008f700702(std::exception_ptr e)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [this]
110 Вызывает UE_LOGF(LogData, Log, "[Exporting As UAsset - %ls] Promise failure!", *Setting.Name.ToString())
111 Вызывает Setting.OnDone.ExecuteIfBound(Setting)
112 Вызывает EndNative()
113 Возвращает -1
```

<a id="sym-822546"></a>

## T_ExportAsUAsset::T_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 120 · function

```
T_ExportAsUAsset::T_ExportAsUAsset()
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-822547"></a>

## T_ExportAsUAsset::~T_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 124 · function

```
T_ExportAsUAsset::~T_ExportAsUAsset()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-822548"></a>

## T_ExportAsUAsset::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.cpp, строка 128 · function

```
void T_ExportAsUAsset::ExportAsUAsset(MixUpdateCyclePtr cycle,int32 targetId,FExportMapSettings exportMapSetting,FString outFolder)
```

AST · строки 128–138

```
130 Объявляет — std::unique_ptr<Job_ExportAsUAsset> job = std::make_unique<Job_ExportAsUAsset>(cycle->GetMix(),0, exportMapSetting, outFolder);
132 Вызывает job->AddArg(ARG_STRING(outFolder, "OutputFolder"))
133 Вызывает job->AddArg(ARG_STRING(exportMapSetting.Name.ToString(), "Name"))
134 Вызывает job->AddArg(ARG_INT(exportMapSetting.Width, "Width"))
135 Вызывает job->AddArg(ARG_INT(exportMapSetting.Height, "Height"))
137 Вызывает cycle->AddJob(targetId, std::move(job))
```

<a id="sym-822549"></a>

## Job_ExportAsUAsset::Job_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 18 · prototype

```
UE_API Job_ExportAsUAsset::Job_ExportAsUAsset(UMixInterface * Mix,int32 TargetId,FExportMapSettings InSetting,FString OutputFolder,UObject * InErrorOwner=nullptr,uint16 Priority=(uint16)E_Priority::kHigh,uint64 id=0)
```

[Разбор связанной реализации](symbols-0823.md#sym-822536)

<a id="sym-822550"></a>

## Job_ExportAsUAsset::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 21 · function

```
void Job_ExportAsUAsset::GetDependencies(JobPtrVec & prior,JobPtrVec & after,JobRunInfo runInfo)
```

AST · строки 21–21

```
21 Записывает в RunInfo значение runInfo
21 Вызывает Prev.clear()
```

<a id="sym-822551"></a>

## Job_ExportAsUAsset::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 22 · function

```
AsyncPrepareResult Job_ExportAsUAsset::PrepareTargets(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822552"></a>

## Job_ExportAsUAsset::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 23 · function

```
AsyncPrepareResult Job_ExportAsUAsset::PrepareResources(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822553"></a>

## Job_ExportAsUAsset::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 25 · function

```
int32 Job_ExportAsUAsset::Exec()
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-822554"></a>

## Job_ExportAsUAsset::BindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 26 · function

```
cti::continuable<int32> Job_ExportAsUAsset::BindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822555"></a>

## Job_ExportAsUAsset::UnbindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 27 · function

```
cti::continuable<int32> Job_ExportAsUAsset::UnbindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822556"></a>

## Job_ExportAsUAsset::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 28 · function

```
bool Job_ExportAsUAsset::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-822557"></a>

## Job_ExportAsUAsset::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 30 · prototype

```
UE_API cti::continuable<int32> Job_ExportAsUAsset::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0823.md#sym-822537)

<a id="sym-822558"></a>

## Job_ExportAsUAsset::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 31 · prototype

```
UE_API cti::continuable<int32> Job_ExportAsUAsset::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0823.md#sym-822538)

<a id="sym-822559"></a>

## T_ExportAsUAsset::T_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 37 · prototype

```
UE_API T_ExportAsUAsset::T_ExportAsUAsset()
```

[Разбор связанной реализации](symbols-0823.md#sym-822546)

<a id="sym-822560"></a>

## T_ExportAsUAsset::~T_ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 38 · prototype

```
UE_API T_ExportAsUAsset::~T_ExportAsUAsset()
```

[Разбор связанной реализации](symbols-0823.md#sym-822547)

<a id="sym-822561"></a>

## T_ExportAsUAsset::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/T_ExportAsUAsset.h, строка 43 · prototype

```
UE_API void T_ExportAsUAsset::ExportAsUAsset(MixUpdateCyclePtr cycle,int32 targetId,FExportMapSettings exportMap,FString outFolder)
```

[Разбор связанной реализации](symbols-0823.md#sym-822548)

Комментарий исходника

```

Static functions
```

<a id="sym-822562"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(ExportLogs)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-822563"></a>

## TextureExporter::IsPackageNameValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 29 · function

```
bool TextureExporter::IsPackageNameValid(FString Path,FString AssetName)
```

Возвращает результат FPackageName::TryConvertLongPackageNameToFilename с аргументами Path, AssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FPackageName::TryConvertLongPackageNameToFilename(Path, AssetName)
```

<a id="sym-822564"></a>

## TextureExporter::IsFileNameValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 34 · function

```
bool TextureExporter::IsFileNameValid(FName FileName,FText & Reason)
```

AST · строки 34–40

```
36 Вызывает FileName.IsValidObjectName(Reason)
37 Вызывает FFileHelper::IsFilenameValidForSaving(FileName.ToString(), Reason)
39 Возвращает Reason.IsEmpty()
```

<a id="sym-822565"></a>

## TextureExporter::IsFolderPathValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 42 · function

```
bool TextureExporter::IsFolderPathValid(FString FolderPath,FText & Reason)
```

AST с фрагментами · строки 42–53

```
44 Фрагмент с неоднозначным синтаксисом — FName::IsValidXName(FolderPath, INVALID_OBJECTPATH_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &Reason)
44 Операция — ;
46 Если (!Reason.IsEmpty())
48   Записывает в Reason значение FText::FromString(Reason.ToString().Replace(TEXT("Name"), TEXT("Path")))
51 Вызывает FPaths::ValidatePath(FolderPath, &Reason)
52 Возвращает Reason.IsEmpty()
```

<a id="sym-822566"></a>

## TextureExporter::IsFilePathValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 55 · function

```
bool TextureExporter::IsFilePathValid(const FName InFileName,const FName InFolderPath,FString & OutErrors)
```

AST · строки 55–88

```
57 Объявляет — FText FileNameError;
58 Вызывает IsFileNameValid(InFileName, FileNameError)
60 Если (!FileNameError.IsEmpty())
62   Объявляет — FString Message = "Invalid file name. " + FileNameError.ToString();
63   Обновляет OutErrors операцией += с Message
66 Объявляет — FText FullPathError;
67 Объявляет — const FString AssetName = FString::Printf(TEXT("/%s.%s"), *InFileName.ToString(), *InFileName.ToString());
68 Объявляет — const FString FullPath = FPaths::Combine(InFolderPath.ToString(), AssetName);
70 Ветка препроцессора — #if WITH_EDITOR
71   Если (!AssetViewUtils::IsValidObjectPathForCreate(FullPath, FullPathError, true))
73     Объявляет — FString Message = "Invalid file path. " + FullPathError.ToString();
74     Обновляет OutErrors операцией += с Message
78 Объявляет — FText PathValidError;
79 Вызывает IsFolderPathValid(InFolderPath.ToString(), PathValidError)
81 Если (!PathValidError.IsEmpty())
83   Объявляет — FString Message = "Invalid folder path Error: " + PathValidError.ToString();
84   Обновляет OutErrors операцией += с Message
87 Возвращает OutErrors.IsEmpty()
```

<a id="sym-822567"></a>

## TextureExporter::ExportAllMapsAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 89 · function

```
AsyncInt TextureExporter::ExportAllMapsAsUAsset(UMixInterface * MixObj,const FString & OutputFolder,TSharedRef<FExportSettings> SettingsRef)
```

AST с фрагментами · строки 89–115

```
91 Объявляет — FInvalidationDetails Details;
92 Записывает в Details.Mix значение MixObj
93 Вызывает Details.All()
94 Объявляет — JobBatchPtr Batch = JobBatch::Create(Details);
95 Объявляет — MixUpdateCyclePtr Cycle = Batch->GetCycle();
96 Объявляет — const ExportMaps Maps = SettingsRef->ExportPreset;
97 Перебор — for (const auto& ExportMap : Maps)
99   Объявляет — auto& MapSettings = ExportMap.second;
100   Объявляет — FString Path = MapSettings.Path;
101   Если (ExportMap.second.UseOverridePath)
103     Записывает в Path значение OutputFolder
105   Вызывает T_ExportAsUAsset::ExportAsUAsset(Cycle, 0, ExportMap.second, Path)
107 Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
108 Возвращает cti::make_continuable<int32>([Batch, SettingsRef](auto&& Promise) mutable { Batch->OnDone([SettingsRef, FWD_PROMISE(Promise)](JobBatch*) mutable { Promise.set_value(SettingsRef->MapsExported); }); })
```

<a id="sym-822568"></a>

## TextureExporter::ExportAllMapsAsUAsset::__anon4787559c0102

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 109 · function

```
TextureExporter::ExportAllMapsAsUAsset::__anon4787559c0102(auto&& Promise)
```

Лямбда AST с фрагментами · строки 109–114

```
108 Захват лямбды — [Batch, SettingsRef]
110 Вызывает Batch->OnDone([SettingsRef, FWD_PROMISE(Promise)](JobBatch*) mutable { Promise.set_value(SettingsRef->MapsExported); })
```

<a id="sym-822569"></a>

## TextureExporter::ExportAllMapsAsUAsset::__anon4787559c0102::__anon4787559c0202

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 111 · function

```
TextureExporter::ExportAllMapsAsUAsset::__anon4787559c0102::__anon4787559c0202(JobBatch*)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [SettingsRef, FWD_PROMISE
112 Вызывает Promise.set_value(SettingsRef->MapsExported)
```

<a id="sym-822570"></a>

## TextureExporter::ExportRawAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 116 · function

```
AsyncInt TextureExporter::ExportRawAsUAsset(RawBufferPtr RawObj,const FExportMapSettings & Setting,const FString & CompletePath,const FName & TextureName)
```

AST · строки 116–280

```
118 Объявляет — FText PathError;
119 Вызывает FPaths::ValidatePath(CompletePath, &PathError)
120 Если (CompletePath.IsEmpty())
122   Вызывает UE_LOGF(LogTexture, Warning, "Provide path is empty!")
123   Возвращает cti::make_ready_continuable(-1)
125 Иначе
125   Если (!PathError.IsEmpty())
127     Вызывает UE_LOGF(LogTexture, Warning, "Invalid file path provided: %ls", *(PathError.ToString()))
128     Возвращает cti::make_ready_continuable(-1)
131 Если (!RawObj || RawObj->GetData() == nullptr)
133   Вызывает UE_LOGF(LogTexture, Warning, "Can't export with invalid RawBuffer: %ls", (RawObj != nullptr) ? *RawObj->GetName() : TEXT("nullptr"))
134   Возвращает cti::make_ready_continuable(-1)
137 Возвращает cti::make_continuable<int32>([RawObj,Setting, CompletePath, TextureName](auto Promise) mutable { const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint); const ETextureSourceFormat SourceFormat = TextureHelper::GetTextureSourceFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint); FString PackageName = FPaths::Combine(CompletePath, TextureName.ToString()); FString SuggestedName = TextureName.ToString(); FPackagePath PackagePath; #if WITH_EDITOR bool bCanOverriteTexture = true; // Get the Asset Registry Module FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"); // Get all asset data in the Content Browser TArray<FAssetData> AssetData; AssetRegistryModule.Get().GetAssetsByPackageName(FName(*PackageName), AssetData); if (AssetData.Num() > 0) { bool bIsTextureAsset = false; FString AssetType = ""; // Iterate through the asset data for (const FAssetData& Asset : AssetData) { if (Asset.IsInstanceOf(UTexture::StaticClass())) { bIsTextureAsset = true; break; } } // It is an error if we are trying to replace an object of a different class if (!bIsTextureAsset) { bCanOverriteTexture = false; UE_LOGF(LogTexture, Warning, "Creating a Unique name for the output texture as another asset of different type %ls exists with same name %ls", *AssetType, *PackageName); } } //Using override paths when exporting from blueprints if (!Setting.OverwriteTextures || !bCanOverriteTexture) { //Helps creating a unique Name if a file with same name exists FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, SuggestedName); } const uint8* RawBufferData = RawObj->GetData(); size_t RawBufferSize = RawObj->GetUnpaddedSize(); UPackage* Package = CreatePackage( *PackageName); Package->FullyLoad(); UTexture2D* NewTexture = nullptr; int32 WidthToUse = Setting.Width == 0 ? RawObj->Width() : Setting.Width; int32 HeightToUse = Setting.Height == 0 ? RawObj->Height() : Setting.Height; const int32 NumBlocksX = WidthToUse / GPixelFormats[PixelFormat].BlockSizeX; const int32 NumBlocksY = HeightToUse / GPixelFormats[PixelFormat].BlockSizeY; uint32 BufferSizeRequired = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes * NumBlocksY; if (BufferSizeRequired > RawBufferSize) { UE_LOGF(LogTexture, Warning, "Export dimensions are invalid and require buffer size larger than is available. Expected to be less than: %zu [Asked: %d, %dx%d]. Clamping ...", RawBufferSize, BufferSizeRequired, WidthToUse, HeightToUse); WidthToUse = RawObj->Width(); HeightToUse = RawObj->Height(); } if ((WidthToUse % GPixelFormats[PixelFormat].BlockSizeX) == 0 && (HeightToUse % GPixelFormats[PixelFormat].BlockSizeY) == 0) { NewTexture = NewObject<UTexture2D>(Package, FName(SuggestedName), RF_Public | RF_Standalone | RF_MarkAsRootSet); // if there is padding, we need to remove that if (RawObj->IsPadded()) { FTexturePlatformData* PlatformData = NewTexture->GetPlatformData(); if (!PlatformData) { PlatformData = new FTexturePlatformData(); NewTexture->SetPlatformData(PlatformData); } PlatformData->SizeX = WidthToUse; PlatformData->SizeY = HeightToUse; PlatformData->SetNumSlices(1); PlatformData->PixelFormat = PixelFormat; // Get First MipMap // FTexture2DMipMap* Mip; if (PlatformData->Mips.IsEmpty()) { Mip = new FTexture2DMipMap(0, 0); PlatformData->Mips.Add(Mip); } else { Mip = &PlatformData->Mips[0]; } Mip->SizeX = WidthToUse; Mip->SizeY = HeightToUse; Mip->SizeZ = 1; const size_t DestSize = RawObj->GetUnpaddedSize(); Mip->BulkData.Lock(LOCK_READ_WRITE); uint8* TextureData = Mip->BulkData.Realloc(DestSize); RawObj->CopyUnpaddedBytes(TextureData); Mip->BulkData.Unlock(); RawBufferData = TextureData; } } else { UE_LOGF(LogTexture, Warning, "Cannot Export specified Pixel Format %d as UTexture2D", PixelFormat); Promise.set_value(-1); return; } NewTexture->SRGB = Setting.IsSRGB; NewTexture->LODGroup = Setting.LODGroup; NewTexture->CompressionSettings = Setting.Compression; NewTexture->Source.Init(WidthToUse, HeightToUse, 1,1, SourceFormat, RawBufferData); NewTexture->UpdateResource(); FAssetRegistryModule::AssetCreated(NewTexture); Package->FullyLoad(); FTextureCompilingManager::Get().FinishCompilation({NewTexture}); bool Success = true; if (Setting.bSave) { Success = UEditorLoadingAndSavingUtils::SavePackages({ Package }, false); } else { Package->SetDirtyFlag(true); } Promise.set_value(Success); #else Promise.set_value(-1); #endif })
```

<a id="sym-822571"></a>

## TextureExporter::ExportRawAsUAsset::__anon4787559c0302

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 138 · function

```
TextureExporter::ExportRawAsUAsset::__anon4787559c0302(auto Promise)
```

Лямбда AST · строки 138–279

```
137 Захват лямбды — [RawObj,Setting, CompletePath, TextureName]
140 Объявляет — const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint);
141 Объявляет — const ETextureSourceFormat SourceFormat = TextureHelper::GetTextureSourceFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint);
142 Объявляет — FString PackageName = FPaths::Combine(CompletePath, TextureName.ToString());
143 Объявляет — FString SuggestedName = TextureName.ToString();
144 Объявляет — FPackagePath PackagePath;
145 Ветка препроцессора — #if WITH_EDITOR
146   Объявляет — bool bCanOverriteTexture = true;
149   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
151   Объявляет — TArray<FAssetData> AssetData;
152   Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(FName(*PackageName), AssetData)
154   Если (AssetData.Num() > 0)
156     Объявляет — bool bIsTextureAsset = false;
157     Объявляет — FString AssetType = "";
159     Перебор — for (const FAssetData& Asset : AssetData)
161       Если (Asset.IsInstanceOf(UTexture::StaticClass()))
163         Записывает в bIsTextureAsset значение true
164         Выходит из ближайшего цикла или switch — break;
168     Если (!bIsTextureAsset)
170       Записывает в bCanOverriteTexture значение false
171       Вызывает UE_LOGF(LogTexture, Warning, "Creating a Unique name for the output texture as another asset of different type %ls exists with same name %ls", *AssetType, *PackageName)
175   Если (!Setting.OverwriteTextures || !bCanOverriteTexture)
178     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
179     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, SuggestedName)
182   Объявляет — const uint8* RawBufferData = RawObj->GetData();
183   Объявляет — size_t RawBufferSize = RawObj->GetUnpaddedSize();
184   Объявляет — UPackage* Package = CreatePackage( *PackageName);
185   Вызывает Package->FullyLoad()
186   Объявляет — UTexture2D* NewTexture = nullptr;
187   Объявляет — int32 WidthToUse = Setting.Width == 0 ? RawObj->Width() : Setting.Width;
188   Объявляет — int32 HeightToUse = Setting.Height == 0 ? RawObj->Height() : Setting.Height;
190   Объявляет — const int32 NumBlocksX = WidthToUse / GPixelFormats[PixelFormat].BlockSizeX;
191   Объявляет — const int32 NumBlocksY = HeightToUse / GPixelFormats[PixelFormat].BlockSizeY;
192   Объявляет — uint32 BufferSizeRequired = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes * NumBlocksY;
194   Если (BufferSizeRequired > RawBufferSize)
196     Вызывает UE_LOGF(LogTexture, Warning, "Export dimensions are invalid and require buffer size larger than is available. Expected to be less than: %zu [Asked: %d, %dx%d]. Clamping ...", RawBufferSize, BufferSizeRequired, WidthToUse, HeightToUse)
198     Записывает в WidthToUse значение RawObj->Width()
199     Записывает в HeightToUse значение RawObj->Height()
202   Если ((WidthToUse % GPixelFormats[PixelFormat].BlockSizeX) == 0 && (HeightToUse % GPixelFormats[PixelFormat].BlockSizeY) == 0)
205     Записывает в NewTexture значение NewObject<UTexture2D>(Package, FName(SuggestedName), RF_Public | RF_Standalone | RF_MarkAsRootSet)
208     Если (RawObj->IsPadded())
210       Объявляет — FTexturePlatformData* PlatformData = NewTexture->GetPlatformData();
211       Если (!PlatformData)
213         Записывает в PlatformData значение new FTexturePlatformData()
214         Вызывает NewTexture->SetPlatformData(PlatformData)
216       Записывает в PlatformData->SizeX значение WidthToUse
217       Записывает в PlatformData->SizeY значение HeightToUse
218       Вызывает PlatformData->SetNumSlices(1)
219       Записывает в PlatformData->PixelFormat значение PixelFormat
223       Объявляет — FTexture2DMipMap* Mip;
224       Если (PlatformData->Mips.IsEmpty())
226         Записывает в Mip значение new FTexture2DMipMap(0, 0)
227         Вызывает PlatformData->Mips.Add(Mip)
229       Иначе
231         Записывает в Mip значение &PlatformData->Mips[0]
234       Записывает в Mip->SizeX значение WidthToUse
235       Записывает в Mip->SizeY значение HeightToUse
236       Записывает в Mip->SizeZ значение 1
238       Объявляет — const size_t DestSize = RawObj->GetUnpaddedSize();
240       Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
241       Объявляет — uint8* TextureData = Mip->BulkData.Realloc(DestSize);
242       Вызывает RawObj->CopyUnpaddedBytes(TextureData)
243       Вызывает Mip->BulkData.Unlock()
245       Записывает в RawBufferData значение TextureData
248   Иначе
250     Вызывает UE_LOGF(LogTexture, Warning, "Cannot Export specified Pixel Format %d as UTexture2D", PixelFormat)
251     Вызывает Promise.set_value(-1)
252     Завершает вызов без значения
255   Записывает в NewTexture->SRGB значение Setting.IsSRGB
256   Записывает в NewTexture->LODGroup значение Setting.LODGroup
257   Записывает в NewTexture->CompressionSettings значение Setting.Compression
259   Вызывает NewTexture->Source.Init(WidthToUse, HeightToUse, 1,1, SourceFormat, RawBufferData)
260   Вызывает NewTexture->UpdateResource()
261   Вызывает FAssetRegistryModule::AssetCreated(NewTexture)
262   Вызывает Package->FullyLoad()
263   Вызывает FTextureCompilingManager::Get().FinishCompilation({NewTexture})
265   Объявляет — bool Success = true;
266   Если (Setting.bSave)
268     Записывает в Success значение UEditorLoadingAndSavingUtils::SavePackages({ Package }, false)
270   Иначе
272     Вызывает Package->SetDirtyFlag(true)
275   Вызывает Promise.set_value(Success)
276   Ветка препроцессора — #else
277     Вызывает Promise.set_value(-1)
```

<a id="sym-822572"></a>

## TextureExporter::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 281 · function

```
AsyncInt TextureExporter::ExportAsUAsset(UMixInterface * MixObj,TSharedRef<FExportSettings> ExportSettings,FString CurrentPath)
```

Возвращает результат ExportAllMapsAsUAsset с аргументами MixObj, CurrentPath, ExportSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает ExportAllMapsAsUAsset(MixObj, CurrentPath, ExportSettings)
```

<a id="sym-822573"></a>

## TextureExporter::GetExportSettingsForTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 285 · function

```
FExportMapSettings TextureExporter::GetExportSettingsForTarget(FExportSettings & ExportSettings,TiledBlobPtr BlobObj,FName Name)
```

AST · строки 285–300

```
287 Если (TextureGraphEngine::BlockCommandlets())
288   Возвращает FExportMapSettings()
289 Записывает в ExportSettings.PresetName значение "ExportAsUAssetPreset"
291 Объявляет — FExportMapSettings TargetMap;
292 Записывает в TargetMap.Name значение Name
293 Записывает в TargetMap.IsSRGB значение BlobObj->GetDescriptor().bIsSRGB
294 Записывает в TargetMap.Map значение BlobObj
295 Записывает в TargetMap.Width значение TargetMap.Map->GetWidth()
296 Записывает в TargetMap.Height значение TargetMap.Map->GetHeight()
297 Записывает в TargetMap.Compression значение TextureCompressionSettings::TC_Default
298 Вызывает TargetMap.OnDone.BindRaw(&ExportSettings, &FExportSettings::OnMapExportDone)
299 Возвращает TargetMap
```

<a id="sym-822574"></a>

## TextureExporter::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.cpp, строка 301 · function

```
void TextureExporter::ExportAsUAsset(UMixInterface * MixObj,FName AssetName,FString CurrentPath,TSharedRef<FExportSettings> Setting)
```

Передаёт управление ExportAllMapsAsUAsset с аргументами MixObj, CurrentPath, Setting. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает ExportAllMapsAsUAsset(MixObj, CurrentPath, Setting)
```

<a id="sym-822575"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 19 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(ExportLogs,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-822576"></a>

## FExportMapSettings::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 37 · prototype

```
FExportMapSettings::DECLARE_DELEGATE_OneParam(OnExportMapDone,FExportMapSettings MapSettings)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (OnExportMapDone,FExportMapSettings MapSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-822577"></a>

## FExportSettings::DECLARE_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 49 · prototype

```
FExportSettings::DECLARE_DELEGATE(OnExportDone)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (OnExportDone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-822578"></a>

## FExportSettings::GetMapCount

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 54 · function

```
int FExportSettings::GetMapCount()
```

AST · строки 54–71

```
56 Объявляет — int MapCount = 0;
59 Если (ExportPreset.size() > 0)
61   Перебор — for (const auto& Map : ExportPreset)
63     Если (Map.second.bIsEnabled)
65       Операция — MapCount++
70 Возвращает MapCount
```

<a id="sym-822579"></a>

## FExportSettings::Reset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 73 · function

```
void FExportSettings::Reset()
```

AST · строки 73–77

```
75 Записывает в MapsExported значение 0
76 Вызывает ExportPreset.clear()
```

<a id="sym-822580"></a>

## FExportSettings::OnMapExportDone

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 79 · function

```
void FExportSettings::OnMapExportDone(FExportMapSettings MapSetting)
```

AST · строки 79–92

```
81 Если (TextureGraphEngine::BlockCommandlets())
82   Завершает вызов без значения
84 Операция — MapsExported++
85 Если (GetMapCount() == MapsExported)
87   Вызывает OnDone.ExecuteIfBound()
90 Если (MapSetting.OnDone.IsBound())
91   Вызывает MapSetting.OnDone.Unbind()
```

<a id="sym-822581"></a>

## TextureExporter::GetExportSettingsForTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 97 · prototype

```
FExportMapSettings TextureExporter::GetExportSettingsForTarget(FExportSettings & ExportSettings,TiledBlobPtr BlobObj,FName Name)
```

[Разбор связанной реализации](symbols-0823.md#sym-822573)

<a id="sym-822582"></a>

## TextureExporter::ExportAllMapsAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 98 · prototype

```
AsyncInt TextureExporter::ExportAllMapsAsUAsset(UMixInterface * MixObj,const FString & OutputFolder,TSharedRef<FExportSettings> SettingsRef)
```

[Разбор связанной реализации](symbols-0823.md#sym-822567)

<a id="sym-822583"></a>

## TextureExporter::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 99 · prototype

```
AsyncInt TextureExporter::ExportAsUAsset(UMixInterface * MixObj,TSharedRef<FExportSettings> SettingsRef,FString C)
```

[Разбор связанной реализации](symbols-0823.md#sym-822572)

<a id="sym-822584"></a>

## TextureExporter::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 100 · prototype

```
void TextureExporter::ExportAsUAsset(UMixInterface * MixObj,FName AssetName,FString CurrentPath,TSharedRef<FExportSettings> SettingsRef)
```

[Разбор связанной реализации](symbols-0823.md#sym-822574)

<a id="sym-822585"></a>

## TextureExporter::ExportRawAsUAsset

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 101 · prototype

```
AsyncInt TextureExporter::ExportRawAsUAsset(RawBufferPtr RawObj,const FExportMapSettings & Setting,const FString & CompletePath,const FName & TextureName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822570)

<a id="sym-822586"></a>

## TextureExporter::IsPackageNameValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 102 · prototype

```
bool TextureExporter::IsPackageNameValid(FString Path,FString AssetName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822563)

<a id="sym-822587"></a>

## TextureExporter::IsFileNameValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 103 · prototype

```
bool TextureExporter::IsFileNameValid(FName FileName,FText & Reason)
```

[Разбор связанной реализации](symbols-0823.md#sym-822564)

<a id="sym-822588"></a>

## TextureExporter::IsFolderPathValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 104 · prototype

```
bool TextureExporter::IsFolderPathValid(FString FolderPath,FText & Reason)
```

[Разбор связанной реализации](symbols-0823.md#sym-822565)

<a id="sym-822589"></a>

## TextureExporter::IsFilePathValid

Plugins/TextureGraph/Source/TextureGraphEngine/Export/TextureExporter.h, строка 105 · prototype

```
bool TextureExporter::IsFilePathValid(const FName InFileName,const FName InFolderPath,FString & OutErrors)
```

[Разбор связанной реализации](symbols-0823.md#sym-822566)

<a id="sym-822590"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 21 · function

```
FxMaterial::FxMaterial(TShaderRef<VSH_Base> VSH,TShaderRef<FSH_Base> FSH)
```

AST · строки 21–30

```
23 Объявляет — FString VSHHashStr = VSH->GetHash().ToString();
24 Объявляет — FString FSHHashStr = FSH->GetHash().ToString();
26 Объявляет — CHashPtr VSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&VSHHashStr.GetCharArray(), VSHHashStr.Len() * sizeof(TCHAR)), true);
27 Объявляет — CHashPtr FSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&FSHHashStr.GetCharArray(), FSHHashStr.Len() * sizeof(TCHAR)), true);
28 Объявляет — CHashPtrVec Hashes = { VSHHash, FSHHash };
29 Записывает в HashValue значение CHash::ConstructFromSources(Hashes)
```

<a id="sym-822591"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 32 · function

```
FxMaterial::FxMaterial(TShaderRef<VSH_Base> VSH)
```

AST · строки 32–39

```
34 Объявляет — FString VSHHashStr = VSH->GetHash().ToString();
36 Объявляет — CHashPtr VSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&VSHHashStr.GetCharArray(), VSHHashStr.Len() * sizeof(TCHAR)), true);
37 Объявляет — CHashPtrVec Hashes = { VSHHash };
38 Записывает в HashValue значение CHash::ConstructFromSources(Hashes)
```

<a id="sym-822592"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 41 · function

```
FxMaterial::FxMaterial(FString VSHHashStr,FString FSHHashStr)
```

AST · строки 41–47

```
43 Объявляет — CHashPtr VSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&VSHHashStr.GetCharArray(), VSHHashStr.Len() * sizeof(TCHAR)), true);
44 Объявляет — CHashPtr FSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&FSHHashStr.GetCharArray(), FSHHashStr.Len() * sizeof(TCHAR)), true);
45 Объявляет — CHashPtrVec Hashes = { VSHHash, FSHHash };
46 Записывает в HashValue значение CHash::ConstructFromSources(Hashes)
```

<a id="sym-822593"></a>

## FxMaterial::GetParamsLUT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 50 · function

```
std::unique_ptr<FxMaterial::MemberLUT> & FxMaterial::GetParamsLUT()
```

Границы Ctags · строки 50–75

```
52 Если (ParamsLUT)
53   Возвращает ParamsLUT
55 Записывает в ParamsLUT значение std::make_unique<MemberLUT>()
57 Объявляет — FxMetadataSet MetadataSet = GetMetadata();
59 Перебор — for (FxMetadata& MetaInfo : MetadataSet)
61   Объявляет — const TArray<FShaderParametersMetadata::FMember>& members = MetaInfo.Metadata->GetMembers();
62   Объявляет — char* base = MetaInfo.StartAddress;
64   Цикл — for (size_t MemberIndex = 0; MemberIndex < members.Num(); MemberIndex++)
66     Объявляет — const FShaderParametersMetadata::FMember& Member = members[MemberIndex];
67     Объявляет — FName memberName = Member.GetName();
69     Объявляет — MemberInfo MemInfo = { Member, base + Member.GetOffset() };
70     Вызывает ParamsLUT->Add(memberName, MemInfo)
74 Возвращает ParamsLUT
```

<a id="sym-822594"></a>

## FxMaterial::GetMember

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 77 · function

```
FxMaterial::MemberInfo FxMaterial::GetMember(FName MemberName)
```

AST · строки 77–86

```
79 Объявляет — auto& paramsLUT = GetParamsLUT();
82 Объявляет — MemberInfo* MemInfo = paramsLUT->Find(MemberName);
83 Вызывает check(MemInfo != nullptr)
85 Возвращает *MemInfo
```

<a id="sym-822595"></a>

## FxMaterial::SetArrayTextureParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 88 · function

```
void FxMaterial::SetArrayTextureParameterValue(FName Name,const ArrayTexture & Value)
```

AST · строки 88–101

```
90 Объявляет — auto MemInfo = GetMember(Name);
91 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
93 Объявляет — char* Arg = MemInfo.RawPtr;
94 Вызывает check(Arg)
96 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Bind Array Texture: %ls", *Name.ToString())
100 Вызывает Textures.push_back({ Name, Arg, nullptr, Value })
```

<a id="sym-822596"></a>

## FxMaterial::SetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 103 · function

```
void FxMaterial::SetTextureParameterValue(FName Name,const UTexture * Value)
```

AST · строки 103–116

```
105 Объявляет — auto MemInfo = GetMember(Name);
106 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
108 Объявляет — char* Arg = MemInfo.RawPtr;
109 Вызывает check(Arg)
111 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Bind Texture: %ls", *Name.ToString())
115 Вызывает Textures.push_back({ Name, Arg, Value })
```

<a id="sym-822597"></a>

## FxMaterial::BindTexturesForBlitting

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 118 · function

```
void FxMaterial::BindTexturesForBlitting()
```

AST · строки 118–151

```
120 Перебор — for (auto& BoundTex : Textures)
122   Если (BoundTex.Texture)
124     Вызывает check(BoundTex.Texture->GetResource())
126     Объявляет — FRHITexture* tex = BoundTex.Texture->GetResource()->TextureRHI;
127     Вызывает check(tex)
129     Объявляет — FRHITexture* texture2DArray = tex->GetTexture2DArray();
131     Если (!texture2DArray)
133       Вызывает memcpy(BoundTex.Arg, (const char*)&tex, sizeof(FRHITexture**))
135     Иначе
137       Вызывает memcpy(BoundTex.Arg, (const char*)&texture2DArray, sizeof(FRHITexture**))
140   Иначе
140     Если (BoundTex.tiles.size())
142       Объявляет — auto DestArg = BoundTex.Arg;
143       Перебор — for (const auto& ti : BoundTex.tiles)
145         Объявляет — FRHITexture* TextureRHI = ti->GetResource()->TextureRHI;
146         Вызывает memcpy(DestArg, (const char*)&TextureRHI, sizeof(FRHITexture**))
147         Обновляет DestArg операцией += с sizeof(FRHITexture**)
```

<a id="sym-822598"></a>

## FxMaterial::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 153 · function

```
void FxMaterial::SetScalarParameterValue(FName Name,float Value)
```

AST · строки 153–163

```
155 Объявляет — auto MemInfo = GetMember(Name);
156 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
158 Вызывает check(Member.GetNumColumns() == 1 && Member.GetNumRows() == 1 && Member.GetBaseType() == EUniformBufferBaseType::UBMT_FLOAT32)
159 Объявляет — float* Arg = reinterpret_cast<float*>(MemInfo.RawPtr);
161 Вызывает check(Arg)
162 Записывает в *Arg значение Value
```

<a id="sym-822599"></a>

## FxMaterial::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 165 · function

```
void FxMaterial::SetScalarParameterValue(FName Name,int32 Value)
```

AST · строки 165–175

```
167 Объявляет — auto MemInfo = GetMember(Name);
168 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
170 Вызывает check(Member.GetNumColumns() == 1 && Member.GetNumRows() == 1 && Member.GetBaseType() == EUniformBufferBaseType::UBMT_INT32)
171 Объявляет — int* Arg = reinterpret_cast<int*>(MemInfo.RawPtr);
173 Вызывает check(Arg)
174 Записывает в *Arg значение Value
```

<a id="sym-822600"></a>

## FxMaterial::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 177 · function

```
void FxMaterial::SetVectorParameterValue(FName Name,const FLinearColor & Value)
```

AST · строки 177–190

```
179 Объявляет — auto MemInfo = GetMember(Name);
180 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
185 Вызывает check(Member.GetNumColumns() <= 4 && Member.GetBaseType() == EUniformBufferBaseType::UBMT_FLOAT32)
186 Объявляет — FLinearColor* Arg = reinterpret_cast<FLinearColor*>(MemInfo.RawPtr);
188 Вызывает check(MemInfo.RawPtr)
189 Вызывает memcpy(MemInfo.RawPtr, (const void*)&Value, sizeof(float) * Member.GetNumColumns())
```

<a id="sym-822601"></a>

## FxMaterial::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 192 · function

```
void FxMaterial::SetVectorParameterValue(FName Name,const FIntVector4 & Value)
```

AST · строки 192–205

```
194 Объявляет — auto MemInfo = GetMember(Name);
195 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
200 Вызывает check(Member.GetNumColumns() <= 4 && Member.GetBaseType() == EUniformBufferBaseType::UBMT_INT32)
201 Объявляет — FIntVector4* Arg = reinterpret_cast<FIntVector4*>(MemInfo.RawPtr);
203 Вызывает check(MemInfo.RawPtr)
204 Вызывает memcpy(MemInfo.RawPtr, (const void*)&Value, sizeof(float) * Member.GetNumColumns())
```

<a id="sym-822602"></a>

## FxMaterial::SetStructParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 207 · function

```
void FxMaterial::SetStructParameterValue(FName Name,const char * Value,size_t StructSize)
```

AST с фрагментами · строки 207–215

```
209 Объявляет — size_t memberPosition = 0;
210 Объявляет — auto MemInfo = GetMember(Name);
211 Объявляет — char* Arg = reinterpret_cast<char*>(MemInfo.RawPtr);
212 Объявляет — auto InputSize = MemInfo.Member.GetStructMetadata()->GetSize() ;
213 Вызывает check(StructSize == InputSize)
214 Вызывает memcpy(Arg, Value, InputSize)
```

<a id="sym-822603"></a>

## FxMaterial::SetArrayParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 217 · function

```
void FxMaterial::SetArrayParameterValue(FName Name,const char * startAddress,size_t TypeSize,size_t ArraySize)
```

AST с фрагментами · строки 217–240

```
219 Объявляет — auto MemInfo = GetMember(Name);
220 Объявляет — auto Member = MemInfo.Member;
222 Объявляет — char* Arg = MemInfo.RawPtr;
223 Вызывает check(Arg)
224 Объявляет — uint32 MemberSize = Member.GetMemberSize();
225 Объявляет — uint32 ElementSize = TypeSize;
226 Объявляет — uint32 ExpandingRange = MemberSize / ElementSize;
227 Объявляет — uint32 Skip = ExpandingRange > 0 ? ArraySize/ExpandingRange : 0;
229 Объявляет — int ValueIndex = 0;
230 Цикл — for (uint32 i = 0; i < ExpandingRange;i += Skip)
232   Вызывает check(ValueIndex < ArraySize)
234   Если (ValueIndex < ArraySize)
236     Вызывает memcpy(Arg + (i * ElementSize), startAddress + (ValueIndex * ElementSize), ElementSize)
237     Операция — ValueIndex++
```

<a id="sym-822604"></a>

## FxMaterial::SetMatrixParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 242 · function

```
void FxMaterial::SetMatrixParameterValue(FName Name,const FMatrix & Value)
```

AST · строки 242–253

```
244 Объявляет — auto MemInfo = GetMember(Name);
245 Объявляет — const FShaderParametersMetadata::FMember& Member = MemInfo.Member;
248 Вызывает check(Member.GetNumColumns() == 4 && Member.GetNumRows() == 4 && Member.GetBaseType() == EUniformBufferBaseType::UBMT_FLOAT32)
249 Объявляет — FMatrix* Arg = reinterpret_cast<FMatrix*>(MemInfo.RawPtr);
251 Вызывает check(Arg)
252 Записывает в *Arg значение Value
```

<a id="sym-822605"></a>

## FxMaterial::DoesMemberExist

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 255 · function

```
bool FxMaterial::DoesMemberExist(FName MemberName)
```

AST · строки 255–262

```
257 Объявляет — auto& ParamsLUTObj = GetParamsLUT();
260 Объявляет — auto* MemInfo = ParamsLUTObj->Find(MemberName);
261 Возвращает (MemInfo != nullptr)
```

<a id="sym-822606"></a>

## QuadScreenBuffer::InitRHI

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 265 · function

```
void QuadScreenBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 265–282

```
273 Объявляет — const FFilterVertex Vertices[] = { FFilterVertex { FVector4f(-1, 1, 0, 1), FVector2f(0, 0) }, FFilterVertex { FVector4f( 1, 1, 0, 1), FVector2f(1, 0) }, FFilterVertex { FVector4f(-1,-1, 0, 1), FVector2f(0, 1) }, FFilterVertex { FVector4f( 1,-1, 0, 1), FVector2f(1, 1) }, };
281 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FxMaterial_VB"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices))
```

<a id="sym-822607"></a>

## FxMaterial::InitPSO_Default

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 287 · function

```
void FxMaterial::InitPSO_Default(FGraphicsPipelineStateInitializer & PSO)
```

AST · строки 287–294

```
289 Записывает в PSO.BlendState значение TStaticBlendState<>::GetRHI()
290 Записывает в PSO.RasterizerState значение TStaticRasterizerState<>::GetRHI()
291 Записывает в PSO.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
292 Записывает в PSO.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
293 Записывает в PSO.PrimitiveType значение PT_TriangleStrip
```

<a id="sym-822608"></a>

## FxMaterial::InitPSO_Default

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.cpp, строка 296 · function

```
void FxMaterial::InitPSO_Default(FGraphicsPipelineStateInitializer & PSO,FRHIVertexShader * VSH,FRHIPixelShader * FSH)
```

AST · строки 296–301

```
298 Вызывает InitPSO_Default(PSO)
299 Записывает в PSO.BoundShaderState.VertexShaderRHI значение VSH
300 Записывает в PSO.BoundShaderState.PixelShaderRHI значение FSH
```

<a id="sym-822609"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 34 · function

```
void SetupDefaultParameters(SH_TypeParams & params)
```

AST · строки 34–35

```
34 Пустое тело функции.
```

<a id="sym-822610"></a>

## VSH_Base::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 42 · function

```
bool VSH_Base::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-822611"></a>

## VSH_Base::VSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 47 · function

```
VSH_Base::VSH_Base()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-822612"></a>

## VSH_Base::VSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 48 · function

```
VSH_Base::VSH_Base(const ShaderMetaType::CompiledShaderInitializerType & initType)
```

AST · строки 48–48

```
48 Инициализирует — : FGlobalShader(initType)
48 Пустое тело функции.
```

<a id="sym-822613"></a>

## FSH_Base::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 56 · function

```
bool FSH_Base::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-822614"></a>

## FSH_Base::FSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 61 · function

```
FSH_Base::FSH_Base()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-822615"></a>

## FSH_Base::FSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 62 · function

```
FSH_Base::FSH_Base(const ShaderMetaType::CompiledShaderInitializerType & initType)
```

AST · строки 62–62

```
62 Инициализирует — : FGlobalShader(initType)
62 Пустое тело функции.
```

<a id="sym-822616"></a>

## CmpSH_Base::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 71 · function

```
bool CmpSH_Base::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-822617"></a>

## CmpSH_Base::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 76 · function

```
void CmpSH_Base::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 76–83

```
78 Вызывает FGlobalShader::ModifyCompilationEnvironment(params, env)
80 Вызывает env.SetDefine(TEXT("THREADGROUPSIZE_X"), ThreadGroupSize_X)
81 Вызывает env.SetDefine(TEXT("THREADGROUPSIZE_Y"), ThreadGroupSize_Y)
82 Вызывает env.SetDefine(TEXT("THREADGROUPSIZE_Z"), ThreadGroupSize_Z)
```

<a id="sym-822618"></a>

## CmpSH_Base::CmpSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 85 · function

```
CmpSH_Base::CmpSH_Base()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-822619"></a>

## CmpSH_Base::CmpSH_Base

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 86 · function

```
CmpSH_Base::CmpSH_Base(const ShaderMetaType::CompiledShaderInitializerType & initType)
```

AST · строки 86–86

```
86 Инициализирует — : FGlobalShader(initType)
86 Пустое тело функции.
```

<a id="sym-822620"></a>

## CmpSH_Base::ThreadGroupSize

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 88 · function

```
FIntVector CmpSH_Base::ThreadGroupSize() const
```

Возвращает результат FIntVector с аргументами ThreadGroupSize_X, ThreadGroupSize_Y, ThreadGroupSize_Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FIntVector(ThreadGroupSize_X, ThreadGroupSize_Y, ThreadGroupSize_Z)
```

<a id="sym-822621"></a>

## VSH_Simple::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 95 · prototype

```
VSH_Simple::DECLARE_EXPORTED_GLOBAL_SHADER(VSH_Simple,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-822622"></a>

## VSH_Simple::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 96 · prototype

```
VSH_Simple::SHADER_USE_PARAMETER_STRUCT(VSH_Simple,VSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-822623"></a>

## VSH_Simple::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 102 · function

```
bool VSH_Simple::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-822624"></a>

## FSH_Simple::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 112 · prototype

```
FSH_Simple::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Simple,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-822625"></a>

## FSH_Simple::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 113 · prototype

```
FSH_Simple::SHADER_USE_PARAMETER_STRUCT(FSH_Simple,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-822626"></a>

## FSH_Simple::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 121 · function

```
bool FSH_Simple::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-822627"></a>

## FSH_Simple::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 126 · function

```
void FSH_Simple::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-822628"></a>

## FSH_SimpleVT::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 135 · prototype

```
FSH_SimpleVT::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_SimpleVT,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-822629"></a>

## FSH_SimpleVT::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 136 · prototype

```
FSH_SimpleVT::SHADER_USE_PARAMETER_STRUCT(FSH_SimpleVT,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-822630"></a>

## FSH_SimpleVT::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 150 · function

```
bool FSH_SimpleVT::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & params)
```

AST · строки 150–163

```
152 Если (!IsFeatureLevelSupported(params.Platform, ERHIFeatureLevel::SM5))
154   Возвращает false
157 Если (IsConsolePlatform(params.Platform))
159   Возвращает false
162 Возвращает true
```

<a id="sym-822631"></a>

## FSH_SimpleVT::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 165 · function

```
void FSH_SimpleVT::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-822632"></a>

## QuadScreenBuffer::InitRHI

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 173 · prototype

```
UE_API void QuadScreenBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0823.md#sym-822606)

<a id="sym-822633"></a>

## FxMaterial::GetParamsLUT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 214 · prototype

```
UE_API std::unique_ptr<MemberLUT> & FxMaterial::GetParamsLUT()
```

Реализация для этой записи пока не установлена.

<a id="sym-822634"></a>

## FxMaterial::GetMember

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 215 · prototype

```
UE_API MemberInfo FxMaterial::GetMember(FName MemberName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822594)

<a id="sym-822635"></a>

## FxMaterial::BindTexturesForBlitting

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 217 · prototype

```
UE_API void FxMaterial::BindTexturesForBlitting()
```

[Разбор связанной реализации](symbols-0823.md#sym-822597)

<a id="sym-822636"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 220 · prototype

```
FxMaterial::FxMaterial()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-822637"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 224 · prototype

```
UE_API FxMaterial::FxMaterial(TShaderRef<VSH_Base> VSH,TShaderRef<FSH_Base> FSH)
```

[Разбор связанной реализации](symbols-0823.md#sym-822590)

<a id="sym-822638"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 225 · prototype

```
UE_API FxMaterial::FxMaterial(TShaderRef<VSH_Base> VSH)
```

[Разбор связанной реализации](symbols-0823.md#sym-822591)

<a id="sym-822639"></a>

## FxMaterial::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 226 · prototype

```
UE_API FxMaterial::FxMaterial(FString VSHHashStr,FString FSHHashStr)
```

[Разбор связанной реализации](symbols-0823.md#sym-822592)

<a id="sym-822640"></a>

## FxMaterial::InitPSO_Default

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 232 · prototype

```
UE_API void FxMaterial::InitPSO_Default(FGraphicsPipelineStateInitializer & PSO)
```

[Разбор связанной реализации](symbols-0823.md#sym-822607)

<a id="sym-822641"></a>

## FxMaterial::InitPSO_Default

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 233 · prototype

```
UE_API void FxMaterial::InitPSO_Default(FGraphicsPipelineStateInitializer & PSO,FRHIVertexShader * VSH,FRHIPixelShader * FSH)
```

[Разбор связанной реализации](symbols-0823.md#sym-822608)

<a id="sym-822642"></a>

## FxMaterial::~FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 238 · prototype

```
FxMaterial::~FxMaterial()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-822643"></a>

## FxMaterial::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 241 · prototype

```
std::shared_ptr<FxMaterial> FxMaterial::Clone()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822644"></a>

## FxMaterial::GetMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 242 · prototype

```
FxMetadataSet FxMaterial::GetMetadata() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822645"></a>

## FxMaterial::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 243 · prototype

```
void FxMaterial::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * PSO=nullptr)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822646"></a>

## FxMaterial::SetArrayTextureParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 248 · prototype

```
UE_API void FxMaterial::SetArrayTextureParameterValue(FName Name,const ArrayTexture & Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822595)

Комментарий исходника

```

Mimicing UMaterialInstanceDynamic
```

<a id="sym-822647"></a>

## FxMaterial::SetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 249 · prototype

```
UE_API void FxMaterial::SetTextureParameterValue(FName Name,const UTexture * Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822596)

<a id="sym-822648"></a>

## FxMaterial::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 250 · prototype

```
UE_API void FxMaterial::SetScalarParameterValue(FName Name,float Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822598)

<a id="sym-822649"></a>

## FxMaterial::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 251 · prototype

```
UE_API void FxMaterial::SetScalarParameterValue(FName Name,int32 Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822599)

<a id="sym-822650"></a>

## FxMaterial::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 252 · prototype

```
UE_API void FxMaterial::SetVectorParameterValue(FName Name,const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822600)

<a id="sym-822651"></a>

## FxMaterial::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 253 · prototype

```
UE_API void FxMaterial::SetVectorParameterValue(FName Name,const FIntVector4 & Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822601)

<a id="sym-822652"></a>

## FxMaterial::SetStructParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 254 · prototype

```
UE_API void FxMaterial::SetStructParameterValue(FName Name,const char * Value,size_t StructSize)
```

[Разбор связанной реализации](symbols-0823.md#sym-822602)

<a id="sym-822653"></a>

## FxMaterial::SetArrayParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 255 · prototype

```
UE_API void FxMaterial::SetArrayParameterValue(FName Name,const char * startAddress,size_t TypeSize,size_t ArraySize)
```

[Разбор связанной реализации](symbols-0823.md#sym-822603)

<a id="sym-822654"></a>

## FxMaterial::SetMatrixParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 256 · prototype

```
UE_API void FxMaterial::SetMatrixParameterValue(FName Name,const FMatrix & Value)
```

[Разбор связанной реализации](symbols-0823.md#sym-822604)

<a id="sym-822655"></a>

## FxMaterial::DoesMemberExist

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 257 · prototype

```
UE_API bool FxMaterial::DoesMemberExist(FName MemberName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822605)

<a id="sym-822656"></a>

## FxMaterial::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 262 · function

```
CHashPtr FxMaterial::Hash() const
```

AST · строки 262–262

```
262 Возвращает HashValue
```

<a id="sym-822657"></a>

## FxMaterial_Compute::FxMaterial_Compute

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 288 · function

```
FxMaterial_Compute::FxMaterial_Compute(FString InOutputId,const CmpSHPermutationDomain * InPermDomain=nullptr,int InNumThreadsX=GDefaultNumThreadsXY,int InNumThreadsY=GDefaultNumThreadsXY,int InNumThreadsZ=1,FUnorderedAccessViewRHIRef InUnorderedAccessView=nullptr)
```

AST · строки 288–305

```
291 Инициализирует — : FxMaterial() , OutputId(InOutputId) , NumThreadsX(InNumThreadsX) , NumThreadsY(InNumThreadsY) , NumThreadsZ(InNumThreadsZ) , UnorderedAccessView(InUnorderedAccessView)
298 Если (InPermDomain)
299   Записывает в PermutationDomain значение *InPermDomain
301 Объявляет — TShaderRef<CmpSH_Type> CSH = TShaderMapRef<CmpSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationDomain);
302 Объявляет — FString CSHHashStr = CSH->GetHash().ToString();
303 Объявляет — CHashPtr CSHHash = std::make_shared<CHash>(DataUtil::Hash((uint8*)&CSHHashStr.GetCharArray(), CSHHashStr.Len() * sizeof(TCHAR)), true);
304 Записывает в HashValue значение CSHHash
```

<a id="sym-822658"></a>

## FxMaterial_Compute::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 307 · function

```
std::shared_ptr<FxMaterial> FxMaterial_Compute::Clone()
```

AST · строки 307–311

```
309 Возвращает std::static_pointer_cast<FxMaterial>(std::make_shared<FxMaterial_Compute<CmpSH_Type>>(OutputId, &PermutationDomain, NumThreadsX, NumThreadsY, NumThreadsZ, UnorderedAccessView))
```

<a id="sym-822659"></a>

## FxMaterial_Compute::GetParams

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 313 · function

```
CmpSH_Type::FParameters & FxMaterial_Compute::GetParams()
```

Границы Ctags · строки 313–313

```
313 Возвращает Params
```

<a id="sym-822660"></a>

## FxMaterial_Compute::GetMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 315 · function

```
FxMetadataSet FxMaterial_Compute::GetMetadata() const
```

AST · строки 315–318

```
317 Возвращает { { CmpSH_Type::FParameters::FTypeInfo::GetStructMetadata(), (char*)&Params } }
```

<a id="sym-822661"></a>

## FxMaterial_Compute::SetUAVParameterValue

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 320 · function

```
void FxMaterial_Compute::SetUAVParameterValue(FName Name,FUnorderedAccessViewRHIRef UAV)
```

AST · строки 320–330

```
322 Объявляет — auto MemInfo = GetMember(Name);
324 Объявляет — char* Arg = MemInfo.RawPtr;
325 Вызывает check(Arg)
327 Объявляет — FUnorderedAccessViewRHIRef* UAVRef = (FUnorderedAccessViewRHIRef*)Arg;
328 Записывает в *UAVRef значение UAV
329 Записывает в Params.Result значение UAV
```

<a id="sym-822662"></a>

## FxMaterial_Compute::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 332 · function

```
void FxMaterial_Compute::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * PSO=nullptr)
```

AST · строки 332–373

```
334 Вызывает BindTexturesForBlitting()
336 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ShaderPlugin_ComputeShader)
337 Вызывает SCOPED_DRAW_EVENT(RHI, ShaderPlugin_Compute)
341 Если (!OutputId.IsEmpty())
343   Объявляет — FUnorderedAccessViewRHIRef RenderTargetUAV = UnorderedAccessView;
345   Если (!RenderTargetUAV)
347     Записывает в RenderTargetUAV значение RHI.CreateUnorderedAccessView(Target, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Target))
351     Объявляет — ERHIAccess AccessFlags = ERHIAccess::UAVMask;
353     Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::Unknown, AccessFlags))
357   Вызывает SetUAVParameterValue(FName(*OutputId), RenderTargetUAV)
360 Объявляет — TShaderMapRef<CmpSH_Type> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationDomain);
361 Объявляет — FIntVector GroupSize = ComputeShader->ThreadGroupSize();
363 Вызывает FComputeShaderUtils::Dispatch(RHI, ComputeShader, Params, FIntVector( FMath::DivideAndRoundUp(NumThreadsX, GroupSize.X), FMath::DivideAndRoundUp(NumThreadsY, GroupSize.Y), FMath::DivideAndRoundUp(NumThreadsZ, GroupSize.Z) ) )
372 Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::UAVMask, ERHIAccess::SRVMask))
```

<a id="sym-822663"></a>

## FxMaterial_Normal::FxMaterial_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 394 · function

```
FxMaterial_Normal::FxMaterial_Normal()
```

AST · строки 394–398

```
395 Инициализирует — : FxMaterial( TShaderMapRef<VSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), VSHPermutationDomain()), TShaderMapRef<FSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), FSHPermutationDomain()))
397 Пустое тело функции.
```

<a id="sym-822664"></a>

## FxMaterial_Normal::FxMaterial_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 400 · function

```
FxMaterial_Normal::FxMaterial_Normal(const VSHPermutationDomain & InVSHPermutationDomain,const FSHPermutationDomain & InFSHPermutationDomain)
```

AST · строки 400–406

```
401 Инициализирует — : FxMaterial( TShaderMapRef<VSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), InVSHPermutationDomain), TShaderMapRef<FSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), InFSHPermutationDomain)), VSHPermDomain(InVSHPermutationDomain), FSHPermDomain(InFSHPermutationDomain)
405 Пустое тело функции.
```

<a id="sym-822665"></a>

## FxMaterial_Normal::FxMaterial_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 408 · function

```
FxMaterial_Normal::FxMaterial_Normal(const typename FSH_Type::FParameters InFSHParams)
```

AST · строки 408–413

```
409 Инициализирует — : FxMaterial(TShaderMapRef<VSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), VSHPermutationDomain()), TShaderMapRef<FSH_Type>(GetGlobalShaderMap(GMaxRHIFeatureLevel), FSHPermutationDomain())), FSHParams(InFSHParams)
412 Пустое тело функции.
```

<a id="sym-822666"></a>

## FxMaterial_Normal::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 415 · function

```
std::shared_ptr<FxMaterial> FxMaterial_Normal::Clone()
```

AST · строки 415–418

```
417 Возвращает std::static_pointer_cast<FxMaterial>(std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(VSHPermDomain, FSHPermDomain))
```

<a id="sym-822667"></a>

## FxMaterial_Normal::VSH_Params

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 420 · function

```
VSH_Type::FParameters & FxMaterial_Normal::VSH_Params()
```

Границы Ctags · строки 420–420

```
420 Возвращает VSHParams
```

<a id="sym-822668"></a>

## FxMaterial_Normal::FSH_Params

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 421 · function

```
FSH_Type::FParameters & FxMaterial_Normal::FSH_Params()
```

Границы Ctags · строки 421–421

```
421 Возвращает FSHParams
```

<a id="sym-822669"></a>

## FxMaterial_Normal::GetMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 423 · function

```
FxMetadataSet FxMaterial_Normal::GetMetadata() const
```

AST · строки 423–429

```
425 Возвращает { { VSH_Type::FParameters::FTypeInfo::GetStructMetadata(), (char*)&VSHParams }, { FSH_Type::FParameters::FTypeInfo::GetStructMetadata(), (char*)&FSHParams } }
```

<a id="sym-822670"></a>

## FxMaterial_Normal::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial.h, строка 431 · function

```
void FxMaterial_Normal::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 InTargetId,FGraphicsPipelineStateInitializer * InPSO=nullptr)
```

AST · строки 431–489

```
433 Вызывает BindTexturesForBlitting()
436 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ShaderPlugin_PixelShader)
437 Вызывает SCOPED_DRAW_EVENT(RHI, ShaderPlugin_Pixel)
442 Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::Unknown, ERHIAccess::RTV))
444 Объявляет — FRHIRenderPassInfo passInfo(Target, ERenderTargetActions::Clear_Store);
445 Вызывает RHI.BeginRenderPass(passInfo, TEXT("FxMaterial_Render"))
449 Объявляет — auto shaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
450 Объявляет — TShaderMapRef<VSH_Type> VSH(shaderMap, VSHPermDomain);
451 Объявляет — TShaderMapRef<FSH_Type> FSH(shaderMap, FSHPermDomain);
454 Объявляет — FGraphicsPipelineStateInitializer PSO;
456 Если (!InPSO)
457   Вызывает InitPSO_Default(PSO, VSH.GetVertexShader(), FSH.GetPixelShader())
458 Иначе
459   Записывает в PSO значение *InPSO
461 Если (MeshObj)
463   Вызывает MeshObj->Init_PSO(PSO)
469 Вызывает RHI.ApplyCachedRenderTargets(PSO)
470 Вызывает SetGraphicsPipelineState(RHI, PSO, 0)
471 Вызывает SetupDefaultParameters<typename FSH_Type::FParameters>(FSHParams)
472 Вызывает SetShaderParameters(RHI, VSH, VSH.GetVertexShader(), VSHParams)
473 Вызывает SetShaderParameters(RHI, FSH, FSH.GetPixelShader(), FSHParams)
475 Если (!MeshObj)
477   Вызывает RHI.SetStreamSource(0, GQuadBuffer.VertexBufferRHI, 0)
478   Вызывает RHI.DrawPrimitive(0, 2, 1)
480 Иначе
482   Вызывает MeshObj->Render_Now(RHI, InTargetId)
485 Вызывает RHI.EndRenderPass()
488 Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-822671"></a>

## FxMaterial_DrawMaterialBase::CreateSceneView

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 29 · function

```
FSceneView * FxMaterial_DrawMaterialBase::CreateSceneView(FSceneViewFamilyContext & ViewFamily,UTextureRenderTarget2D * RenderTarget,const FIntPoint & TargetSizeXY,int32 RenderIndex)
```

AST · строки 29–90

```
31 Объявляет — FIntRect ViewRect(FIntPoint(0, 0), TargetSizeXY);
33 Объявляет — FSceneViewInitOptions ViewInitOptions;
34 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
35 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
36 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
37 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
40 Объявляет — constexpr float AspectRatio = 1.0f;
41 Объявляет — constexpr float OrthoWidth = 2.0f;
42 Объявляет — constexpr float OrthoHeight = OrthoWidth * AspectRatio;
43 Объявляет — const float NearPlane = GNearClippingPlane;
44 Объявляет — const float FarPlane = GNearClippingPlane * 10000.0f;
45 Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix(OrthoWidth, OrthoHeight, NearPlane, FarPlane)
47 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
48 Записывает в ViewInitOptions.OverlayColor значение FLinearColor::White
50 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
51 Вызывает ViewFamily.Views.Add(View)
55 Объявляет — FViewUniformShaderParameters ViewUniformShaderParameters;
56 Записывает в ViewUniformShaderParameters.VTFeedbackBuffer значение GEmptyStructuredBufferWithUAV->UnorderedAccessViewRHI
58 Вызывает View->SetupCommonViewUniformBufferParameters( ViewUniformShaderParameters, TargetSizeXY, 1, ViewRect, View->ViewMatrices, FViewMatrices() )
68 Записывает в ViewUniformShaderParameters.RelativeWorldViewOriginTO значение (FVector3f)View->ViewMatrices.GetViewOrigin()
71 Записывает в ViewUniformShaderParameters.BufferToSceneTextureScale значение FVector2f(1.0f, 1.0f)
73 Объявляет — ERHIFeatureLevel::Type RHIFeatureLevel = View->GetFeatureLevel();
75 Записывает в ViewUniformShaderParameters.MobilePreviewMode значение 0.0f
79 Объявляет — VirtualTexture::FFeedbackShaderParams VirtualTextureFeedbackShaderParams;
80 Вызывает VirtualTexture::GetFeedbackShaderParams(RenderIndex, GVirtualTextureFeedbackFactor, VirtualTextureFeedbackShaderParams)
81 Вызывает VirtualTexture::UpdateViewUniformShaderParameters(VirtualTextureFeedbackShaderParams, ViewUniformShaderParameters)
84 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Slate_CreateViewUniformBufferImmediate)
85 Записывает в View->ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(ViewUniformShaderParameters, UniformBuffer_SingleFrame)
89 Возвращает View
```

<a id="sym-822672"></a>

## FxMaterial_DrawMaterialBase::HasVirtualTextureFeedback

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 92 · function

```
bool FxMaterial_DrawMaterialBase::HasVirtualTextureFeedback(FMaterial const & RenderMaterial,EShaderPlatform ShaderPlatform) const
```

AST · строки 92–97

```
96 Возвращает UseVirtualTexturing(ShaderPlatform) && !RenderMaterial.GetUniformVirtualTextureExpressions().IsEmpty()
```

<a id="sym-822673"></a>

## FxMaterial_DrawMaterialBase::GetDefaultVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 99 · function

```
int32 FxMaterial_DrawMaterialBase::GetDefaultVirtualTextureWarmupFrames() const
```

Возвращает результат FMath::Max с аргументами GTG_VirtualTextureNumWarmupFrames, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FMath::Max(GTG_VirtualTextureNumWarmupFrames, 1)
```

<a id="sym-822674"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackBegin

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 104 · function

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackBegin(FRDGBuilder & GraphBuilder,FIntPoint TargetSize,ERHIFeatureLevel::Type FeatureLevel) const
```

Передаёт управление VirtualTexture::BeginFeedback с аргументами GraphBuilder, TargetSize, GVirtualTextureFeedbackFactor, /*bInExtendFeedbackForDebug*/false, FeatureLevel. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает VirtualTexture::BeginFeedback(GraphBuilder, TargetSize, GVirtualTextureFeedbackFactor, /*bInExtendFeedbackForDebug*/false, FeatureLevel)
```

<a id="sym-822675"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackEnd

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 109 · function

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackEnd(FRDGBuilder & GraphBuilder) const
```

Передаёт управление VirtualTexture::EndFeedback с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает VirtualTexture::EndFeedback(GraphBuilder)
```

<a id="sym-822676"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackSync

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 114 · function

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackSync(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 114–121

```
117 Вызывает GetRendererModule().SyncVirtualTextureUpdates(RHICmdList, FeatureLevel)
120 Вызывает IStreamingManager::Get().GetVirtualTextureStreamingManager().UpdateResourceStreaming(0.f)
```

<a id="sym-822677"></a>

## FxMaterial_DrawMaterialBase::EndFrame

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 123 · function

```
void FxMaterial_DrawMaterialBase::EndFrame(FRHICommandListImmediate & RHICmdList)
```

AST · строки 123–132

```
126 Операция — GFrameNumberRenderThread++
128 Вызывает FRDGBuilder::TickPoolElements()
130 Вызывает RHICmdList.EndFrame()
131 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-822678"></a>

## FxMaterial_DrawMaterialBase::ValidateMaterialShaderMap

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.cpp, строка 134 · function

```
bool FxMaterial_DrawMaterialBase::ValidateMaterialShaderMap(UMaterial * InMaterial,FShaderType * InPixelShaderType)
```

AST · строки 134–198

```
137 Объявляет — const FMaterialRenderProxy* MaterialProxy = InMaterial->GetRenderProxy();
139 Вызывает MaterialProxy->UpdateUniformExpressionCacheIfNeeded(GMaxRHIFeatureLevel)
140 Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
142 Объявляет — const FMaterial& RenderMaterial = MaterialProxy->GetMaterialWithFallback(GMaxRHIFeatureLevel, MaterialProxy);
143 Объявляет — FMaterialShaderMap* MaterialShaderMap = RenderMaterial.GetRenderingThreadShaderMap();
144 Объявляет — const FMaterialShaderMapContent* MaterialShaderMapContent = MaterialShaderMap->GetContent();
145 Объявляет — bool NeedSceneTextures = MaterialShaderMap->NeedsSceneTextures();
148 Объявляет — auto PixelShader = (MaterialShaderMap->GetShader(InPixelShaderType));
149 Объявляет — FRHIPixelShader* RHIPixelShader = PixelShader.GetPixelShader();
151 Объявляет — bool IsSupported = true;
153 Если (NeedSceneTextures)
155   Вызывает UE_LOGF(LogTexture, Warning, "Material [%ls]: Require the <SceneTexturesStructs> which is not supported by the TextureGraph pipeline", *InMaterial->GetName())
156   Записывает в IsSupported значение false
158 Если (MaterialShaderMap->NeedsGBuffer())
160   Вызывает UE_LOGF(LogTexture, Warning, "Material [%ls]: Require the <GBuffer> which is not supported by the TextureGraph pipeline", *InMaterial->GetName())
161   Записывает в IsSupported значение false
165 Ветка препроцессора — #if defined(ONLY_IN_DEBUG_CHECK_SHADER_DATA)
170   Объявляет — const FShaderMapBase* ShaderMap = PixelShader.GetShaderMap();
174   Объявляет — int i = 0;
181   Записывает в i значение 0
182   Объявляет — bool RequireSceneTexturesStruct = false;
183   Перебор — for (auto& Name : RHIPixelShader->Debug.UniformBufferNames)
187     Если (Name == TEXT("SceneTexturesStruct"))
189       Записывает в IsSupported значение false
190       Вызывает UE_LOGF(LogTexture, Warning, "Pixel Shader [%d]: Require the <SceneTexturesStructs> which is not supported by the TextureGraph pipeline", i, *Name.ToString())
192     Операция — ++i
196 Возвращает IsSupported
```

<a id="sym-822679"></a>

## FTextureGraphMaterialShaderVS::DECLARE_SHADER_TYPE

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 30 · prototype

```
FTextureGraphMaterialShaderVS::DECLARE_SHADER_TYPE(FTextureGraphMaterialShaderVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-822680"></a>

## FTextureGraphMaterialShaderVS::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 37 · function

```
bool FTextureGraphMaterialShaderVS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 37–40

```
39 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-822681"></a>

## FTextureGraphMaterialShaderVS::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 42 · function

```
void FTextureGraphMaterialShaderVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FMaterialShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-822682"></a>

## FTextureGraphMaterialShaderVS::ShouldCache

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 47 · function

```
bool FTextureGraphMaterialShaderVS::ShouldCache(EShaderPlatform Platform)
```

Возвращает результат IsFeatureLevelSupported с аргументами Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-822683"></a>

## FTextureGraphMaterialShaderVS::SetParameters

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 53 · function

```
void FTextureGraphMaterialShaderVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 53–57

```
55 Вызывает UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, this, View)
56 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
```

<a id="sym-822684"></a>

## FTextureGraphMaterialShaderPS::DECLARE_SHADER_TYPE

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 63 · prototype

```
FTextureGraphMaterialShaderPS::DECLARE_SHADER_TYPE(FTextureGraphMaterialShaderPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-822685"></a>

## FTextureGraphMaterialShaderPS::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 74 · function

```
bool FTextureGraphMaterialShaderPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 74–77

```
76 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-822686"></a>

## FTextureGraphMaterialShaderPS::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 79 · function

```
void FTextureGraphMaterialShaderPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FMaterialShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-822687"></a>

## FTextureGraphMaterialShaderPS::ShouldCache

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 84 · function

```
bool FTextureGraphMaterialShaderPS::ShouldCache(EShaderPlatform Platform)
```

Возвращает результат IsFeatureLevelSupported с аргументами Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–88

```
87 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-822688"></a>

## FTextureGraphMaterialShaderPS::SetParameters

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 90 · function

```
void FTextureGraphMaterialShaderPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy,const FMaterial & Material)
```

AST · строки 90–96

```
92 Объявляет — auto& PrimitivePS = GetUniformBufferParameter<FPrimitiveUniformShaderParameters>();
93 Вызывает SetUniformBufferParameter(BatchedParameters, PrimitivePS, GIdentityPrimitiveUniformBuffer)
94 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
95 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-822689"></a>

## FxMaterial_DrawMaterialBase::FxMaterial_DrawMaterialBase

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 102 · function

```
FxMaterial_DrawMaterialBase::FxMaterial_DrawMaterialBase()
```

AST · строки 102–105

```
103 Инициализирует — : FxMaterial(TEXT("VSH_TypeVSH_TypeVSH_TypeVSH_Type"), TEXT("FSH_TypeFSH_TypeFSH_TypeFSH_Type"))
104 Пустое тело функции.
```

<a id="sym-822690"></a>

## FxMaterial_DrawMaterialBase::CreateSceneView

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 107 · prototype

```
FSceneView * FxMaterial_DrawMaterialBase::CreateSceneView(FSceneViewFamilyContext & ViewFamily,UTextureRenderTarget2D * RenderTarget,const FIntPoint & TargetSizeXY,int32 RenderIndex)
```

[Разбор связанной реализации](symbols-0823.md#sym-822671)

<a id="sym-822691"></a>

## FxMaterial_DrawMaterialBase::HasVirtualTextureFeedback

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 109 · prototype

```
bool FxMaterial_DrawMaterialBase::HasVirtualTextureFeedback(FMaterial const & RenderMaterial,EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822672)

<a id="sym-822692"></a>

## FxMaterial_DrawMaterialBase::GetDefaultVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 110 · prototype

```
int32 FxMaterial_DrawMaterialBase::GetDefaultVirtualTextureWarmupFrames() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822673)

<a id="sym-822693"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackBegin

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 111 · prototype

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackBegin(FRDGBuilder & GraphBuilder,FIntPoint TargetSize,ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822674)

<a id="sym-822694"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackEnd

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 112 · prototype

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackEnd(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822675)

<a id="sym-822695"></a>

## FxMaterial_DrawMaterialBase::VirtualTextureFeedbackSync

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 113 · prototype

```
void FxMaterial_DrawMaterialBase::VirtualTextureFeedbackSync(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822676)

<a id="sym-822696"></a>

## FxMaterial_DrawMaterialBase::EndFrame

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 114 · prototype

```
void FxMaterial_DrawMaterialBase::EndFrame(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0823.md#sym-822677)

<a id="sym-822697"></a>

## FxMaterial_DrawMaterialBase::ValidateMaterialShaderMap

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 116 · prototype

```
bool FxMaterial_DrawMaterialBase::ValidateMaterialShaderMap(UMaterial * InMaterial,FShaderType * InPixelShaderType)
```

[Разбор связанной реализации](symbols-0823.md#sym-822678)

<a id="sym-822698"></a>

## FxMaterial_DrawMaterial::FxMaterial_DrawMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 150 · function

```
FxMaterial_DrawMaterial::FxMaterial_DrawMaterial()
```

AST · строки 150–153

```
151 Инициализирует — : FxMaterial_DrawMaterialBase()
152 Пустое тело функции.
```

<a id="sym-822699"></a>

## FxMaterial_DrawMaterial::FxMaterial_DrawMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 155 · function

```
FxMaterial_DrawMaterial::FxMaterial_DrawMaterial(UMaterialInterface * InMaterial,const VSHPermutationDomain & InVSHPermutationDomain,const FSHPermutationDomain & InFSHPermutationDomain,int32 InVirtualTextureNumWarmupFrames)
```

AST · строки 155–162

```
156 Инициализирует — : FxMaterial_DrawMaterialBase(), Material(InMaterial), VSHPermDomain(InVSHPermutationDomain), FSHPermDomain(InFSHPermutationDomain), VirtualTextureNumWarmupFrames(InVirtualTextureNumWarmupFrames)
161 Пустое тело функции.
```

<a id="sym-822700"></a>

## FxMaterial_DrawMaterial::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 164 · function

```
std::shared_ptr<FxMaterial> FxMaterial_DrawMaterial::Clone()
```

AST · строки 164–167

```
166 Возвращает std::static_pointer_cast<FxMaterial>(std::make_shared<FxMaterial_DrawMaterial<VSH_Type, FSH_Type>>(Material, VSHPermDomain, FSHPermDomain, VirtualTextureNumWarmupFrames))
```

<a id="sym-822701"></a>

## FxMaterial_DrawMaterial::GetVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 169 · function

```
int32 FxMaterial_DrawMaterial::GetVirtualTextureWarmupFrames() const
```

AST · строки 169–180

```
172 Если (VirtualTextureNumWarmupFrames < 1)
174   Возвращает GetDefaultVirtualTextureWarmupFrames()
176 Иначе
178   Возвращает VirtualTextureNumWarmupFrames
```

<a id="sym-822702"></a>

## FxMaterial_DrawMaterial::GetMetadata

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 182 · function

```
FxMetadataSet FxMaterial_DrawMaterial::GetMetadata() const
```

AST · строки 182–188

```
184 Возвращает { { VSH_Type::FParameters::FTypeInfo::GetStructMetadata(), (char*)&VSHParams }, { FSH_Type::FParameters::FTypeInfo::GetStructMetadata(), (char*)&FSHParams } }
```

<a id="sym-822703"></a>

## FxMaterial_DrawMaterial::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 190 · function

```
void FxMaterial_DrawMaterial::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * InPSO=nullptr)
```

AST · строки 190–193

```
191 Пустое тело функции.
```

<a id="sym-822704"></a>

## FxMaterial_DrawMaterial::MyBlit

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 195 · function

```
void FxMaterial_DrawMaterial::MyBlit(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * RenderTarget,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * InPSO=nullptr)
```

AST · строки 195–272

```
197 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
199 Вызывает BindTexturesForBlitting()
202 Объявляет — const FMaterialRenderProxy* MaterialProxy = Material->GetRenderProxy();
203 Вызывает MaterialProxy->UpdateUniformExpressionCacheIfNeeded(FeatureLevel)
204 Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
206 Объявляет — const FMaterial& RenderMaterial = MaterialProxy->GetMaterialWithFallback(FeatureLevel, MaterialProxy);
207 Объявляет — const FMaterialShaderMap* const MaterialShaderMap = RenderMaterial.GetRenderingThreadShaderMap();
209 Объявляет — TShaderRef<VSH_Type> VertexShader = MaterialShaderMap->GetShader<VSH_Type>();
210 Объявляет — TShaderRef<FSH_Type> PixelShader = MaterialShaderMap->GetShader<FSH_Type>();
212 Объявляет — const bool bUseVirtualTexturing = HasVirtualTextureFeedback(RenderMaterial, GMaxRHIShaderPlatform);
213 Объявляет — const int32 RenderCount = bUseVirtualTexturing ? GetVirtualTextureWarmupFrames() : 1;
215 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ShaderPlugin_PixelShader)
216 Вызывает SCOPED_DRAW_EVENT(RHI, ShaderPlugin_Pixel)
218 Цикл — for (int32 RenderIndex = 0; RenderIndex < RenderCount; ++RenderIndex)
220   Объявляет — FRDGBuilder GraphBuilder(RHI);
221   Объявляет — FRDGTextureRef TargetRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Target, TEXT("FxMaterial_Target")));
224   Если (bUseVirtualTexturing)
226     Вызывает VirtualTextureFeedbackBegin(GraphBuilder, Target->GetSizeXY(), FeatureLevel)
229   Объявляет — FSceneViewFamilyContext SceneViewFamilyContext( FSceneViewFamily::ConstructionValues(RenderTarget->GetRenderTargetResource(), nullptr, ESFIM_Game) .SetTime(FGameTime()) .SetRealtimeUpdate(true));
233   Объявляет — FSceneView* SceneView = CreateSceneView(SceneViewFamilyContext, RenderTarget, Target->GetSizeXY(), RenderIndex);
235   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FParameters>();
236   Записывает в PassParameters->VS значение VSHParams
237   Записывает в PassParameters->PS значение FSHParams
238   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(TargetRDG, ERenderTargetLoadAction::EClear)
240   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("FxMaterial (TargetId: %d, RenderIndex: %d)", TargetId, RenderIndex), PassParameters, ERDGPassFlags::Raster, [&](FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer PSO; InitPSO_Default(PSO, VertexShader.GetVertexShader(), PixelShader.GetPixelShader()); RHICmdList.ApplyCachedRenderTargets(PSO); SetGraphicsPipelineState(RHICmdList, PSO, 0); SetShaderParametersMixedVS(RHICmdList, VertexShader, PassParameters->VS, *SceneView); SetShaderParametersMixedPS(RHICmdList, PixelShader, PassParameters->PS, *SceneView, MaterialProxy, RenderMaterial); RHICmdList.SetStreamSource(0, GQuadBuffer.VertexBufferRHI, 0); RHICmdList.DrawPrimitive(0, 2, 1); })
258   Если (bUseVirtualTexturing)
260     Вызывает VirtualTextureFeedbackEnd(GraphBuilder)
263   Вызывает GraphBuilder.Execute()
265   Если (bUseVirtualTexturing)
267     Вызывает VirtualTextureFeedbackSync(RHI, FeatureLevel)
270   Вызывает EndFrame(RHI)
```

<a id="sym-822705"></a>

## FxMaterial_DrawMaterial::MyBlit::__anon8b2836fe0102

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 245 · function

```
FxMaterial_DrawMaterial::MyBlit::__anon8b2836fe0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 245–256

```
244 Захват лямбды — [&]
246 Объявляет — FGraphicsPipelineStateInitializer PSO;
247 Вызывает InitPSO_Default(PSO, VertexShader.GetVertexShader(), PixelShader.GetPixelShader())
248 Вызывает RHICmdList.ApplyCachedRenderTargets(PSO)
249 Вызывает SetGraphicsPipelineState(RHICmdList, PSO, 0)
251 Вызывает SetShaderParametersMixedVS(RHICmdList, VertexShader, PassParameters->VS, *SceneView)
252 Вызывает SetShaderParametersMixedPS(RHICmdList, PixelShader, PassParameters->PS, *SceneView, MaterialProxy, RenderMaterial)
254 Вызывает RHICmdList.SetStreamSource(0, GQuadBuffer.VertexBufferRHI, 0)
255 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-822706"></a>

## FxMaterial_DrawMaterial::ValidateMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/FxMaterial_DrawMaterial.h, строка 274 · function

```
bool FxMaterial_DrawMaterial::ValidateMaterial(UMaterialInterface * InMaterial)
```

AST · строки 274–281

```
276 Вызывает check(IsInRenderingThread())
278 Объявляет — UMaterial* Material = InMaterial->GetMaterial();
280 Возвращает ValidateMaterialShaderMap(Material, &FSH_Type::GetStaticType())
```

<a id="sym-822707"></a>

## UMaterialManager::UMaterialManager

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 10 · function

```
UMaterialManager::UMaterialManager()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-822708"></a>

## UMaterialManager::~UMaterialManager

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 14 · function

```
UMaterialManager::~UMaterialManager()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-822709"></a>

## UMaterialManager::InitEssentialMaterials

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 18 · function

```
void UMaterialManager::InitEssentialMaterials()
```

AST · строки 18–21

```
20 Вызывает LoadMaterial(TEXT("Util/CopyTexture"))
```

<a id="sym-822710"></a>

## UMaterialManager::LoadMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 23 · function

```
UMaterial * UMaterialManager::LoadMaterial(const FString & Path)
```

AST · строки 23–42

```
25 Объявляет — TObjectPtr<UMaterial>* ExistingMat = Materials.Find(Path);
27 Если (ExistingMat)
28   Возвращает ExistingMat->Get()
30 Вызывает check(IsInGameThread())
32 Объявляет — FString FullPath = TEXT("Materials/") + Path;
33 Объявляет — UMaterial* Mat = Cast<UMaterial>(LoadObjectFromPath(FullPath));
35 Если (Mat)
37   Вызывает Materials.Add(FullPath, Mat)
38   Вызывает Materials.Add(Path, Mat)
41 Возвращает Mat
```

<a id="sym-822711"></a>

## UMaterialManager::CreateMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 44 · function

```
RenderMaterial_BPPtr UMaterialManager::CreateMaterial_BP(FString Name,const FString & Path,int32 InNumWarmupFrames)
```

AST · строки 44–48

```
46 Объявляет — UMaterial* Mat = LoadMaterial(Path);
47 Возвращает CreateMaterial_BP(Name, Mat, InNumWarmupFrames)
```

<a id="sym-822712"></a>

## UMaterialManager::CreateMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 50 · function

```
RenderMaterial_BPPtr UMaterialManager::CreateMaterial_BP(FString InName,UMaterial * InMaterial,int32 InNumWarmupFrames)
```

AST · строки 50–53

```
52 Возвращает std::make_shared<RenderMaterial_BP>(InName, InMaterial, InNumWarmupFrames)
```

<a id="sym-822713"></a>

## UMaterialManager::CreateMaterial_BP_NoTile

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 55 · function

```
RenderMaterial_BP_NoTilePtr UMaterialManager::CreateMaterial_BP_NoTile(FString Name,const FString & Path,int32 InNumWarmupFrames)
```

AST · строки 55–59

```
57 Объявляет — UMaterial* Mat = LoadMaterial(Path);
58 Возвращает std::make_shared<RenderMaterial_BP_NoTile>(Name, Mat, InNumWarmupFrames)
```

<a id="sym-822714"></a>

## UMaterialManager::CreateMaterial_Thumbnail

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 61 · function

```
RenderMaterial_ThumbPtr UMaterialManager::CreateMaterial_Thumbnail(FString Name,const FString & Path)
```

AST · строки 61–65

```
63 Объявляет — UMaterial* Mat = LoadMaterial(Path);
64 Возвращает std::make_shared<RenderMaterial_Thumbnail>(Name, Mat)
```

<a id="sym-822715"></a>

## UMaterialManager::CreateMaterialOfType_BP_TileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.cpp, строка 67 · function

```
RenderMaterial_BP_TileArgsPtr UMaterialManager::CreateMaterialOfType_BP_TileArgs(FString Name,const FString & Path,int32 InNumWarmupFrames)
```

AST · строки 67–71

```
69 Объявляет — UMaterial* Mat = LoadMaterial(Path);
70 Возвращает std::make_shared<RenderMaterial_BP_TileArgs>(Name, Mat, InNumWarmupFrames)
```

<a id="sym-822716"></a>

## UMaterialManager::InitEssentialMaterials

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 25 · prototype

```
UE_API void UMaterialManager::InitEssentialMaterials()
```

[Разбор связанной реализации](symbols-0823.md#sym-822709)

<a id="sym-822717"></a>

## UMaterialManager::UMaterialManager

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 29 · prototype

```
UE_API UMaterialManager::UMaterialManager()
```

[Разбор связанной реализации](symbols-0823.md#sym-822707)

<a id="sym-822718"></a>

## UMaterialManager::~UMaterialManager

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 30 · prototype

```
UE_API UMaterialManager::~UMaterialManager()
```

[Разбор связанной реализации](symbols-0823.md#sym-822708)

<a id="sym-822719"></a>

## UMaterialManager::LoadMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 32 · prototype

```
UE_API class UMaterial * UMaterialManager::LoadMaterial(const FString & Path)
```

[Разбор связанной реализации](symbols-0823.md#sym-822710)

<a id="sym-822720"></a>

## UMaterialManager::CreateMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 34 · prototype

```
UE_API RenderMaterial_BPPtr UMaterialManager::CreateMaterial_BP(FString Name,const FString & Path,int32 InNumWarmupFrames=0)
```

[Разбор связанной реализации](symbols-0823.md#sym-822711)

<a id="sym-822721"></a>

## UMaterialManager::CreateMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 35 · prototype

```
UE_API RenderMaterial_BPPtr UMaterialManager::CreateMaterial_BP(FString InName,UMaterial * InMaterial,int32 InNumWarmupFrames=0)
```

[Разбор связанной реализации](symbols-0823.md#sym-822712)

<a id="sym-822722"></a>

## UMaterialManager::CreateMaterial_BP_NoTile

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 36 · prototype

```
UE_API RenderMaterial_BP_NoTilePtr UMaterialManager::CreateMaterial_BP_NoTile(FString Name,const FString & Path,int32 InNumWarmupFrames=0)
```

[Разбор связанной реализации](symbols-0823.md#sym-822713)

<a id="sym-822723"></a>

## UMaterialManager::CreateMaterial_Thumbnail

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 37 · prototype

```
UE_API RenderMaterial_ThumbPtr UMaterialManager::CreateMaterial_Thumbnail(FString Name,const FString & Path)
```

[Разбор связанной реализации](symbols-0823.md#sym-822714)

<a id="sym-822724"></a>

## UMaterialManager::CreateMaterialOfType_BP_TileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 38 · prototype

```
UE_API RenderMaterial_BP_TileArgsPtr UMaterialManager::CreateMaterialOfType_BP_TileArgs(FString Name,const FString & Path,int32 InNumWarmupFrames=0)
```

[Разбор связанной реализации](symbols-0823.md#sym-822715)

<a id="sym-822725"></a>

## UMaterialManager::CreateMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 43 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterial_FX(FString Name)
```

AST · строки 43–47

```
45 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>();
46 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822726"></a>

## UMaterialManager::CreateMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 50 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterial_FX(FString Name,const typename VSH_Type::FPermutationDomain & InVSHPermutationDomain,const typename FSH_Type::FPermutationDomain & InFSHPermutationDomain)
```

AST · строки 50–54

```
52 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(InVSHPermutationDomain, InFSHPermutationDomain);
53 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822727"></a>

## UMaterialManager::CreateMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 57 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterial_FX(FString Name,const typename FSH_Type::FPermutationDomain & InFSHPermutationDomain)
```

AST с фрагментами · строки 57–61

```
59 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(typename VSH_Type::FPermutationDomain(), InFSHPermutationDomain);
60 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822728"></a>

## UMaterialManager::CreateMaterial_CmpFX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 64 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterial_CmpFX(FString Name,FString OutputId,int NumThreadsX,int NumThreadsY,int NumThreadsZ=1)
```

AST · строки 64–68

```
66 Объявляет — std::shared_ptr<FxMaterial_Compute<CmpSH_Type>> Mat = std::make_shared<FxMaterial_Compute<CmpSH_Type>>(OutputId, nullptr, NumThreadsX, NumThreadsY, NumThreadsZ);
67 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822729"></a>

## UMaterialManager::CreateMaterial_CmpFX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 71 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterial_CmpFX(FString Name,FString OutputId,const typename CmpSH_Type::FPermutationDomain & cmpshPermutationDomain,int NumThreadsX,int NumThreadsY,int NumThreadsZ=1)
```

AST · строки 71–76

```
74 Объявляет — std::shared_ptr<FxMaterial_Compute<CmpSH_Type>> Mat = std::make_shared<FxMaterial_Compute<CmpSH_Type>>(OutputId, &cmpshPermutationDomain, NumThreadsX, NumThreadsY, NumThreadsZ);
75 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822730"></a>

## UMaterialManager::CreateMaterialOfType_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 79 · function

```
RenderMaterial_FXPtr UMaterialManager::CreateMaterialOfType_FX(FString Name)
```

AST · строки 79–83

```
81 Объявляет — std::shared_ptr<FxMatType> Mat = std::make_shared<FxMatType>();
82 Возвращает std::make_shared<RenderMaterial_FX>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822731"></a>

## UMaterialManager::CreateMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 86 · function

```
RenderMaterial_FX_CombinedPtr UMaterialManager::CreateMaterial_FX_Combined(FString Name)
```

AST · строки 86–90

```
88 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>();
89 Возвращает std::make_shared<RenderMaterial_FX_Combined>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822732"></a>

## UMaterialManager::CreateMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 93 · function

```
RenderMaterial_FX_CombinedPtr UMaterialManager::CreateMaterial_FX_Combined(FString Name,const typename VSH_Type::FPermutationDomain & InVSHPermutationDomain,const typename FSH_Type::FPermutationDomain & InFSHPermutationDomain)
```

AST · строки 93–97

```
95 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(InVSHPermutationDomain, InFSHPermutationDomain);
96 Возвращает std::make_shared<RenderMaterial_FX_Combined>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822733"></a>

## UMaterialManager::CreateMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/MaterialManager.h, строка 100 · function

```
RenderMaterial_FX_CombinedPtr UMaterialManager::CreateMaterial_FX_Combined(FString Name,const typename FSH_Type::FPermutationDomain & InFSHPermutationDomain)
```

AST с фрагментами · строки 100–104

```
102 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Mat = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(typename VSH_Type::FPermutationDomain(), InFSHPermutationDomain);
103 Возвращает std::make_shared<RenderMaterial_FX_Combined>(Name, std::static_pointer_cast<FxMaterial>(Mat))
```

<a id="sym-822734"></a>

## RenderMaterial::RenderMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 13 · function

```
RenderMaterial::RenderMaterial(FString Name)
```

AST · строки 13–15

```
13 Инициализирует — : BlobTransform(Name)
14 Пустое тело функции.
```

<a id="sym-822735"></a>

## RenderMaterial::~RenderMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 17 · function

```
RenderMaterial::~RenderMaterial()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-822736"></a>

## RenderMaterial::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 21 · function

```
Device * RenderMaterial::TargetDevice(size_t Index) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Device_FX::Get()
```

<a id="sym-822737"></a>

## RenderMaterial::ExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 26 · function

```
ENamedThreads::Type RenderMaterial::ExecutionThread() const
```

AST · строки 26–29

```
28 Возвращает ENamedThreads::ActualRenderingThread
```

<a id="sym-822738"></a>

## RenderMaterial::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 31 · function

```
bool RenderMaterial::CanHandleTiles() const
```

AST · строки 31–34

```
33 Возвращает bCanHandleTiles
```

<a id="sym-822739"></a>

## RenderMaterial::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 36 · function

```
AsyncTransformResultPtr RenderMaterial::Exec(const TransformArgs & Args)
```

AST · строки 36–68

```
38 Вызывает check(IsInRenderingThread())
40 Объявляет — ResourceBindInfo BindInfo;
42 Записывает в BindInfo.Dev значение Args.Dev
43 Записывает в BindInfo.bWriteTarget значение true
45 Объявляет — BlobPtr TargetBlob = Args.Target.lock();
46 Вызывает check(TargetBlob)
48 Вызывает check(TargetBlob->GetBufferRef().GetDeviceType() == DeviceType::FX)
49 Объявляет — DeviceBuffer_FX* TargetBuffer = static_cast<DeviceBuffer_FX*>(TargetBlob->GetBufferRef().get());
51 Объявляет — Tex* TexObj = TargetBuffer->GetTexture().get();
52 Вызывает check(TexObj)
54 Вызывает UE_LOGF(LogDevice, VeryVerbose, "Rendering material: %ls [Target: %ls, Blob: 0x%p, RT: 0x%p]", *Name, *TargetBlob->Name(), TargetBlob.get(), TexObj->GetRenderTarget())
56 Объявляет — FTextureRenderTarget2DResource* RTRes = (FTextureRenderTarget2DResource*)TexObj->GetRenderTarget()->GetRenderTargetResource();
57 Вызывает check(RTRes != nullptr)
59 Объявляет — auto& RHI = Device_FX::Get()->RHI();
60 Вызывает BlitTo(RHI, TexObj, Args.Mesh, Args.TargetId)
64 Объявляет — TransformResultPtr Result = std::make_shared<TransformResult>();
65 Записывает в Result->Target значение TargetBlob
67 Возвращает cti::make_ready_continuable(Result)
```

<a id="sym-822740"></a>

## RenderMaterial::SetSourceTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 70 · function

```
void RenderMaterial::SetSourceTexture(const Tex * Texture) const
```

AST · строки 70–73

```
72 Вызывает SetTexture(FName("SourceTexture"), Texture->GetTexture())
```

<a id="sym-822741"></a>

## RenderMaterial::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 75 · function

```
void RenderMaterial::SetTexture(FName InName,std::shared_ptr<Tex> TexObj) const
```

AST · строки 75–78

```
77 Вызывает SetTexture(InName, TexObj->GetTexture())
```

<a id="sym-822742"></a>

## RenderMaterial::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 80 · function

```
void RenderMaterial::SetArrayTexture(FName InName,const std::vector<std::shared_ptr<Tex>> & TexObj) const
```

AST · строки 80–88

```
82 Объявляет — std::vector<const UTexture*> Textures;
83 Перебор — for (const auto& t : TexObj)
85   Вызывает Textures.emplace_back(t->GetTexture())
87 Вызывает SetArrayTexture(InName, Textures)
```

<a id="sym-822743"></a>

## RenderMaterial::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 90 · function

```
void RenderMaterial::BlitTo(FRHICommandListImmediate & RHI,Tex * Dst,const RenderMesh * MeshObj,int32 TargetId) const
```

AST · строки 90–93

```
92 Вызывает BlitTo(RHI, Dst->GetRenderTarget(), MeshObj, TargetId)
```

<a id="sym-822744"></a>

## RenderMaterial::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.cpp, строка 95 · function

```
void RenderMaterial::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * Dst) const
```

Возвращает результат BlitTo с аргументами RHI, Dst, nullptr, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает BlitTo(RHI, Dst, nullptr, -1)
```

<a id="sym-822745"></a>

## RenderMaterial::RenderMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 24 · prototype

```
UE_API RenderMaterial::RenderMaterial(FString Name)
```

[Разбор связанной реализации](symbols-0823.md#sym-822734)

<a id="sym-822746"></a>

## RenderMaterial::~RenderMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 25 · prototype

```
UE_API RenderMaterial::~RenderMaterial()
```

[Разбор связанной реализации](symbols-0823.md#sym-822735)

<a id="sym-822747"></a>

## RenderMaterial::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 27 · prototype

```
void RenderMaterial::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * Dst,const RenderMesh * MeshObj,int32 TargetId) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822748"></a>

## RenderMaterial::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 28 · prototype

```
UE_API void RenderMaterial::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * Dst) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822744)

<a id="sym-822749"></a>

## RenderMaterial::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 33 · prototype

```
UE_API Device * RenderMaterial::TargetDevice(size_t Index) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822736)

Комментарий исходника

```

BlobTransform overrides
```

<a id="sym-822750"></a>

## RenderMaterial::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 34 · prototype

```
UE_API AsyncTransformResultPtr RenderMaterial::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822739)

<a id="sym-822751"></a>

## RenderMaterial::ExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 35 · prototype

```
UE_API ENamedThreads::Type RenderMaterial::ExecutionThread() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822737)

<a id="sym-822752"></a>

## RenderMaterial::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 36 · prototype

```
UE_API bool RenderMaterial::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822738)

<a id="sym-822753"></a>

## RenderMaterial::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 38 · prototype

```
void RenderMaterial::SetTexture(FName Name,const UTexture * Texture) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822754"></a>

## RenderMaterial::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 39 · prototype

```
void RenderMaterial::SetArrayTexture(FName Name,const std::vector<const UTexture * > & Textures) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822755"></a>

## RenderMaterial::SetInt

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 40 · prototype

```
void RenderMaterial::SetInt(FName Name,int32 Value) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822756"></a>

## RenderMaterial::SetFloat

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 41 · prototype

```
void RenderMaterial::SetFloat(FName Name,float Value) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822757"></a>

## RenderMaterial::SetColor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 42 · prototype

```
void RenderMaterial::SetColor(FName Name,const FLinearColor & Value) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822758"></a>

## RenderMaterial::SetIntVector4

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 43 · prototype

```
void RenderMaterial::SetIntVector4(FName Name,const FIntVector4 & Value) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822759"></a>

## RenderMaterial::SetMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 44 · prototype

```
void RenderMaterial::SetMatrix(FName Name,const FMatrix & Value) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-822760"></a>

## RenderMaterial::SetSourceTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 45 · prototype

```
UE_API void RenderMaterial::SetSourceTexture(const Tex * Texture) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822740)

<a id="sym-822761"></a>

## RenderMaterial::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 46 · prototype

```
UE_API void RenderMaterial::SetTexture(FName InName,std::shared_ptr<Tex> TexObj) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822741)

<a id="sym-822762"></a>

## RenderMaterial::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 47 · prototype

```
UE_API void RenderMaterial::SetArrayTexture(FName InName,const std::vector<std::shared_ptr<Tex>> & TexObj) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822742)

<a id="sym-822763"></a>

## RenderMaterial::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 48 · prototype

```
UE_API void RenderMaterial::BlitTo(FRHICommandListImmediate & RHI,Tex * Dst,const RenderMesh * MeshObj=nullptr,int32 TargetId=-1) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822743)

<a id="sym-822764"></a>

## RenderMaterial::SetSourceTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 52 · function

```
void RenderMaterial::SetSourceTexture(const UTexture * Texture) const
```

AST · строки 52–52

```
52 Вызывает SetTexture(FName("SourceTexture"), Texture)
```

<a id="sym-822765"></a>

## RenderMaterial::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial.h, строка 53 · function

```
bool & RenderMaterial::CanHandleTiles()
```

Границы Ctags · строки 53–53

```
53 Возвращает bCanHandleTiles
```

<a id="sym-822766"></a>

## FMaterialInstanceStaticSwitchPermutationMap::Create

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 20 · function

```
FMaterialInstanceStaticSwitchPermutationMap FMaterialInstanceStaticSwitchPermutationMap::Create(UMaterialInterface * InMaterial)
```

AST · строки 20–42

```
22 Объявляет — FMaterialInstanceStaticSwitchPermutationMap MISSPMap;
23 Если (InMaterial)
25   Объявляет — UMaterialInstanceConstant* MIC = NewObject<UMaterialInstanceConstant>();
26   Ветка препроцессора — #if WITH_EDITOR
27     Если (GIsEditor || IsRunningCommandlet())
29       Вызывает InMaterial->GetStaticParameterValues(MISSPMap.DefaultStaticParameterSet)
30       Записывает в MISSPMap.DefaultKey значение MISSPMap.KeyFromStaticSwitchParameters(MISSPMap.DefaultStaticParameterSet.StaticSwitchParameters)
32       Вызывает MIC->SetParentEditorOnly(InMaterial)
33       Вызывает MIC->ClearParameterValuesEditorOnly()
34       Вызывает MIC->SetFlags(RF_Transient)
35       Вызывает MIC->PreEditChange(NULL)
36       Вызывает MIC->PostEditChange()
39   Вызывает MISSPMap.PermutationsMap.Add(MISSPMap.DefaultKey, MIC)
41 Возвращает MISSPMap
```

<a id="sym-822767"></a>

## FMaterialInstanceStaticSwitchPermutationMap::GetRootMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 44 · function

```
UMaterialInterface * FMaterialInstanceStaticSwitchPermutationMap::GetRootMaterial()
```

AST · строки 44–54

```
46 Объявляет — TObjectPtr<UMaterialInstanceConstant>* MICP = PermutationsMap.Find(DefaultKey);
47 Если (MICP)
51   Возвращает *MICP
53 Возвращает nullptr
```

<a id="sym-822768"></a>

## FMaterialInstanceStaticSwitchPermutationMap::KeyFromStaticSwitchParameters

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 56 · function

```
int32 FMaterialInstanceStaticSwitchPermutationMap::KeyFromStaticSwitchParameters(const TArray<FStaticSwitchParameter> & Parameters)
```

AST · строки 56–66

```
58 Объявляет — int32 Key = 0;
59 Цикл — for (int32 Index = 0; Index < Parameters.Num(); ++Index)
61   Объявляет — int32 ParamBitfield = ((int32)(Parameters[Index].Value) << Index);
62   Обновляет Key операцией |= с ParamBitfield
65 Возвращает Key
```

<a id="sym-822769"></a>

## FMaterialInstanceStaticSwitchPermutationMap::GetMaterialInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 68 · function

```
UMaterialInstanceConstant * FMaterialInstanceStaticSwitchPermutationMap::GetMaterialInstance(const TArray<FStaticSwitchParameter> & Parameters)
```

AST · строки 68–100

```
70 Вызывает check(DefaultStaticParameterSet.StaticSwitchParameters.Num() == Parameters.Num())
72 Объявляет — int32 Key = KeyFromStaticSwitchParameters(Parameters);
74 Объявляет — TObjectPtr<UMaterialInstanceConstant>* MICP = PermutationsMap.Find(Key);
75 Если (!MICP)
77   Объявляет — UMaterialInstanceConstant* MIC = NewObject<UMaterialInstanceConstant>();
78   Ветка препроцессора — #if WITH_EDITOR
79     Если (GIsEditor || IsRunningCommandlet())
81       Вызывает MIC->SetParentEditorOnly(GetRootMaterial())
82       Вызывает MIC->ClearParameterValuesEditorOnly()
83       Вызывает MIC->SetFlags(RF_Transient)
85       Объявляет — FStaticParameterSet InstanceStaticParameterSet = DefaultStaticParameterSet;
86       Записывает в InstanceStaticParameterSet.StaticSwitchParameters значение Parameters
87       Вызывает MIC->UpdateStaticPermutation(InstanceStaticParameterSet)
88       Вызывает MIC->PreEditChange(NULL)
89       Вызывает MIC->PostEditChange()
92   Вызывает PermutationsMap.Add(Key, MIC)
94   Возвращает MIC
96 Иначе
98   Возвращает *MICP
```

<a id="sym-822770"></a>

## FMaterialInstanceStaticSwitchPermutationMap::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 102 · function

```
bool FMaterialInstanceStaticSwitchPermutationMap::IsValid() const
```

AST · строки 102–107

```
106 Возвращает !PermutationsMap.IsEmpty()
```

<a id="sym-822771"></a>

## RenderMaterial_BP::ValidateMaterialCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 109 · function

```
bool RenderMaterial_BP::ValidateMaterialCompatible(UMaterialInterface * InMaterial)
```

Возвращает результат FxMaterial_QuadDrawMaterial::ValidateMaterial с аргументами InMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FxMaterial_QuadDrawMaterial::ValidateMaterial(InMaterial)
```

<a id="sym-822772"></a>

## RenderMaterial_BP::RenderMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 114 · function

```
RenderMaterial_BP::RenderMaterial_BP(FString Name,UMaterialInterface * InMaterial,int32 InNumWarmupFrames)
```

AST · строки 114–151

```
115 Инициализирует — : RenderMaterial(!Name.IsEmpty() ? Name : InMaterial->GetName()) , Material(InMaterial) , FXMaterialObj(std::make_shared<FxMaterial_QuadDrawMaterial>()) , VirtualTextureNumWarmupFrames(InNumWarmupFrames)
121 Если (Material && Material->IsA< UMaterialInstanceConstant>())
123   Записывает в MaterialInstance значение TStrongObjectPtr<UMaterialInstanceConstant>(Cast<UMaterialInstanceConstant>(Material))
125 Иначе
125   Если (Material && !MaterialInstance)
128     Записывает в MaterialInstance значение TStrongObjectPtr<UMaterialInstanceConstant>(NewObject<UMaterialInstanceConstant>())
129     Ветка препроцессора — #if WITH_EDITOR
130       Вызывает MaterialInstance->SetParentEditorOnly(Material)
131       Вызывает MaterialInstance->ClearParameterValuesEditorOnly()
132       Вызывает MaterialInstance->SetFlags(RF_Transient)
133       Вызывает MaterialInstance->PreEditChange(NULL)
134       Вызывает MaterialInstance->PostEditChange()
138 Вызывает check(Material && MaterialInstance)
141 Объявляет — UWorld* world = Util::GetGameWorld();
142 Записывает в Canvas значение world ? world->GetCanvasForDrawMaterialToRenderTarget() : NewObject<UCanvas>(GetTransientPackage(), NAME_None)
147 Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash((uint8*)Material, sizeof(UMaterial*)), true)
149 Записывает в std::static_pointer_cast<FxMaterial_QuadDrawMaterial>(FXMaterialObj)->Material значение MaterialInstance.Get()
150 Записывает в std::static_pointer_cast<FxMaterial_QuadDrawMaterial>(FXMaterialObj)->VirtualTextureNumWarmupFrames значение VirtualTextureNumWarmupFrames
```

<a id="sym-822773"></a>

## RenderMaterial_BP::~RenderMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 153 · function

```
RenderMaterial_BP::~RenderMaterial_BP()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-822774"></a>

## RenderMaterial_BP::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 157 · function

```
CHashPtr RenderMaterial_BP::Hash() const
```

AST · строки 157–160

```
159 Возвращает HashValue
```

<a id="sym-822775"></a>

## RenderMaterial_BP::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 162 · function

```
void RenderMaterial_BP::SetTexture(FName InName,const UTexture * Texture) const
```

AST · строки 162–168

```
164 Вызывает check(Material && MaterialInstance)
165 Ветка препроцессора — #if WITH_EDITOR
166   Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(InName, const_cast<UTexture*>(Texture))
```

<a id="sym-822776"></a>

## RenderMaterial_BP::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 170 · function

```
void RenderMaterial_BP::SetArrayTexture(FName InName,const std::vector<const UTexture * > & Textures) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает check(false)
```

<a id="sym-822777"></a>

## RenderMaterial_BP::SetInt

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 175 · function

```
void RenderMaterial_BP::SetInt(FName InName,int32 Value) const
```

Передаёт управление SetFloat с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 175–179

```
178 Вызывает SetFloat(InName, Value)
```

<a id="sym-822778"></a>

## RenderMaterial_BP::SetFloat

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 181 · function

```
void RenderMaterial_BP::SetFloat(FName InName,float Value) const
```

AST · строки 181–187

```
183 Вызывает check(Material && MaterialInstance)
184 Ветка препроцессора — #if WITH_EDITOR
185   Вызывает MaterialInstance->SetScalarParameterValueEditorOnly(InName, Value)
```

<a id="sym-822779"></a>

## RenderMaterial_BP::SetColor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 189 · function

```
void RenderMaterial_BP::SetColor(FName InName,const FLinearColor & Value) const
```

AST · строки 189–195

```
191 Вызывает check(Material && MaterialInstance)
192 Ветка препроцессора — #if WITH_EDITOR
193   Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(InName, Value)
```

<a id="sym-822780"></a>

## RenderMaterial_BP::SetIntVector4

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 197 · function

```
void RenderMaterial_BP::SetIntVector4(FName InName,const FIntVector4 & Value) const
```

AST · строки 197–203

```
199 Вызывает check(Material && MaterialInstance)
200 Ветка препроцессора — #if WITH_EDITOR
201   Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(InName, FLinearColor(Value.X, Value.Y, Value.Z, Value.W))
```

<a id="sym-822781"></a>

## RenderMaterial_BP::SetMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 205 · function

```
void RenderMaterial_BP::SetMatrix(FName InName,const FMatrix & Value) const
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-822782"></a>

## RenderMaterial_BP::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 210 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_BP::DuplicateInstance(FString InName)
```

AST · строки 210–221

```
212 Если (InName.IsEmpty())
213   Записывает в InName значение Name
215 Объявляет — RenderMaterial_BPPtr MaterialBP = std::make_shared<RenderMaterial_BP>(InName, MaterialInstance.Get(), GetVirtualTextureNumWarmupFrames());
217 Записывает в MaterialBP->MaterialInstanceValidated значение MaterialInstanceValidated
218 Объявляет — std::shared_ptr<BlobTransform> Result = std::static_pointer_cast<RenderMaterial>(MaterialBP);
220 Возвращает Result
```

<a id="sym-822783"></a>

## RenderMaterial_BP::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 223 · function

```
AsyncPrepareResult RenderMaterial_BP::PrepareResources(const TransformArgs & Args)
```

AST с фрагментами · строки 223–260

```
225 Если (RequestMaterialValidation)
227   Объявляет — UObject* ErrorOwner = Args.JobObj->GetErrorOwner();
228   Объявляет — UMixInterface* Mix = Args.Cycle->GetMix();
229   Объявляет — RenderMaterial_BP* Self = this;
230   Возвращает cti::make_continuable<int32>([Self, Mix, ErrorOwner](auto&& Promise) mutable { Util::OnRenderingThread([FWD_PROMISE(Promise), Self, Mix, ErrorOwner](FRHICommandListImmediate& RHI) mutable { bool ValidationResult = ValidateMaterialCompatible(Self->MaterialInstance.Get()); if (ValidationResult) { Self->MaterialInstanceValidated = true; } else { Self->MaterialInstanceValidated = false; const FString ErrorMsg = FString::Format(TEXT("Material '{0}' is not supported in TextureGraph."), { Self->GetName() }); TextureGraphEngine::GetErrorReporter(Mix)->ReportError(static_cast<int32>(ETextureGraphErrorType::UNSUPPORTED_MATERIAL), ErrorMsg, ErrorOwner); } Util::OnGameThread([FWD_PROMISE(Promise)]() mutable { Promise.set_value(0); }); }); })
256 Иначе
258   Возвращает cti::make_ready_continuable<int32>(0)
```

<a id="sym-822784"></a>

## RenderMaterial_BP::PrepareResources::__anona069d1500102

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 231 · function

```
RenderMaterial_BP::PrepareResources::__anona069d1500102(auto&& Promise)
```

Лямбда AST с фрагментами · строки 231–254

```
230 Захват лямбды — [Self, Mix, ErrorOwner]
234 Вложенное определение — Util::OnRenderingThread([FWD_PROMISE(Promise), Self, Mix, ErrorOwner](FRHICommandListImmediate& RHI) mutable
252 Фрагмент с неоднозначным синтаксисом — )
252 Операция — ;
```

<a id="sym-822785"></a>

## RenderMaterial_BP::PrepareResources::__anona069d1500102::__anona069d1500202

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 235 · function

```
RenderMaterial_BP::PrepareResources::__anona069d1500102::__anona069d1500202(FRHICommandListImmediate& RHI)
```

Тело лямбды с фрагментами · строки 235–252

```
236 Объявляет — bool ValidationResult = ValidateMaterialCompatible(Self->MaterialInstance.Get());
237 Если (ValidationResult)
239   Записывает в Self->MaterialInstanceValidated значение true
241 Иначе
243   Записывает в Self->MaterialInstanceValidated значение false
244   Объявляет — const FString ErrorMsg = FString::Format(TEXT("Material '{0}' is not supported in TextureGraph."), { Self->GetName() });
245   Вызывает TextureGraphEngine::GetErrorReporter(Mix)->ReportError(static_cast<int32>(ETextureGraphErrorType::UNSUPPORTED_MATERIAL), ErrorMsg, ErrorOwner)
248 Вложенное определение — Util::OnGameThread([FWD_PROMISE(Promise)]() mutable
251 Фрагмент с неоднозначным синтаксисом — )
251 Операция — ;
```

<a id="sym-822786"></a>

## RenderMaterial_BP::PrepareResources::__anona069d1500102::__anona069d1500202::__anona069d1500302

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 249 · function

```
RenderMaterial_BP::PrepareResources::__anona069d1500102::__anona069d1500202::__anona069d1500302()
```

Передаёт управление Promise.set_value с аргументами 0. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 249–251

```
250 Вызывает Promise.set_value(0)
```

<a id="sym-822787"></a>

## RenderMaterial_BP::DrawMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 262 · function

```
void RenderMaterial_BP::DrawMaterial(UMaterialInterface * RenderMaterial,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize,float Rotation,FVector2D PivotPoint) const
```

AST · строки 262–277

```
265 Если (RenderMaterial && ScreenSize.X > 0.0f && ScreenSize.Y > 0.0f // Canvas can be NULL if the user tried to draw after EndDrawCanvasToRenderTarget && Canvas->Canvas)
271   Объявляет — FCanvasTileItem TileItem(ScreenPosition, RenderMaterial->GetRenderProxy(), ScreenSize, CoordinatePosition, CoordinatePosition + CoordinateSize);
272   Записывает в TileItem.Rotation значение FRotator(0, Rotation, 0)
273   Записывает в TileItem.PivotPoint значение PivotPoint
274   Вызывает TileItem.SetColor(Canvas->DrawColor)
275   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-822788"></a>

## RenderMaterial_BP::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 279 · function

```
void RenderMaterial_BP::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * RT,const RenderMesh * MeshObj,int32 TargetId) const
```

AST · строки 279–313

```
281 Если (!MaterialInstanceValidated)
282   Завершает вызов без значения
284 Если (!MeshObj && RT)
286   Объявляет — FTextureRenderTargetResource* RTRes = RT->GetRenderTargetResource();
287   Вызывает check(RTRes)
289   Объявляет — FTextureRHIRef TextureRHI = RTRes->GetTextureRHI();
290   Вызывает check(TextureRHI)
292   Вызывает TextureRHI->SetName(FName(*RT->GetName()))
294   Вызывает std::static_pointer_cast<FxMaterial_QuadDrawMaterial>(FXMaterialObj)->MyBlit(RHI, RT, TextureRHI, MeshObj, TargetId)
296 Иначе
```

<a id="sym-822789"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 315 · function

```
void RenderMaterial_BP::Bind(int32 Value,const ResourceBindInfo & BindInfo)
```

Передаёт управление SetInt с аргументами *BindInfo.Target, Value. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает SetInt(*BindInfo.Target, Value)
```

<a id="sym-822790"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 320 · function

```
void RenderMaterial_BP::Bind(float Value,const ResourceBindInfo & BindInfo)
```

Передаёт управление SetFloat с аргументами *BindInfo.Target, Value. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает SetFloat(*BindInfo.Target, Value)
```

<a id="sym-822791"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 325 · function

```
void RenderMaterial_BP::Bind(const FLinearColor & Value,const ResourceBindInfo & BindInfo)
```

AST · строки 325–332

```
327 Вызывает SetColor(*BindInfo.Target, Value)
329 Объявляет — FName BindName(BindInfo.Target);
330 Если (BindName == FTextureGraphMaterialShaderPS::PSCONTROL_ARG)
331   Вызывает std::static_pointer_cast<FxMaterial_QuadDrawMaterial>(FXMaterialObj)->SetVectorParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822792"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 334 · function

```
void RenderMaterial_BP::Bind(const FIntVector4 & Value,const ResourceBindInfo & BindInfo)
```

Передаёт управление SetIntVector4 с аргументами *BindInfo.Target, Value. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает SetIntVector4(*BindInfo.Target, Value)
```

<a id="sym-822793"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 339 · function

```
void RenderMaterial_BP::Bind(const FMatrix & Value,const ResourceBindInfo & BindInfo)
```

Передаёт управление SetMatrix с аргументами *BindInfo.Target, Value. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает SetMatrix(*BindInfo.Target, Value)
```

<a id="sym-822794"></a>

## RenderMaterial_BP::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.cpp, строка 344 · function

```
void RenderMaterial_BP::BindStruct(const char * ValueAddress,size_t StructSize,const ResourceBindInfo & BindInfo)
```

AST · строки 344–347

```
346 Вызывает std::static_pointer_cast<FxMaterial_QuadDrawMaterial>(FXMaterialObj)->SetStructParameterValue(*BindInfo.Target, ValueAddress, StructSize)
```

<a id="sym-822795"></a>

## FMaterialInstanceStaticSwitchPermutationMap::Create

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 32 · prototype

```
UE_API FMaterialInstanceStaticSwitchPermutationMap FMaterialInstanceStaticSwitchPermutationMap::Create(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822766)

<a id="sym-822796"></a>

## FMaterialInstanceStaticSwitchPermutationMap::GetRootMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 33 · prototype

```
UE_API UMaterialInterface * FMaterialInstanceStaticSwitchPermutationMap::GetRootMaterial()
```

[Разбор связанной реализации](symbols-0823.md#sym-822767)

<a id="sym-822797"></a>

## FMaterialInstanceStaticSwitchPermutationMap::KeyFromStaticSwitchParameters

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 34 · prototype

```
UE_API int32 FMaterialInstanceStaticSwitchPermutationMap::KeyFromStaticSwitchParameters(const TArray<FStaticSwitchParameter> & Parameters)
```

[Разбор связанной реализации](symbols-0823.md#sym-822768)

<a id="sym-822798"></a>

## FMaterialInstanceStaticSwitchPermutationMap::GetMaterialInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 35 · prototype

```
UE_API UMaterialInstanceConstant * FMaterialInstanceStaticSwitchPermutationMap::GetMaterialInstance(const TArray<FStaticSwitchParameter> & Parameters)
```

[Разбор связанной реализации](symbols-0823.md#sym-822769)

<a id="sym-822799"></a>

## FMaterialInstanceStaticSwitchPermutationMap::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 36 · prototype

```
UE_API bool FMaterialInstanceStaticSwitchPermutationMap::IsValid() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822770)

<a id="sym-822800"></a>

## RenderMaterial_BP::GetDefaultVirtualTextureNumWarmupFrames

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 44 · prototype

```
UE_API int32 RenderMaterial_BP::GetDefaultVirtualTextureNumWarmupFrames()
```

Комментарий исходника

```
When a Material contains a VirtualTexture, the default num of warmup frames run to stream the appropriate resolution
This can be fine tuned by instance of RenderMaterial_BP from the constructor
```

<a id="sym-822801"></a>

## RenderMaterial_BP::DrawMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 61 · prototype

```
UE_API void RenderMaterial_BP::DrawMaterial(UMaterialInterface * RenderMaterial,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize=FVector2D::UnitVector,float Rotation=0.f,FVector2D PivotPoint=FVector2D (0.5f,0.5f)) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822787)

<a id="sym-822802"></a>

## RenderMaterial_BP::RenderMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 65 · prototype

```
UE_API RenderMaterial_BP::RenderMaterial_BP(FString Name,UMaterialInterface * InMaterial,int32 InNumWarmupFrames)
```

[Разбор связанной реализации](symbols-0823.md#sym-822772)

<a id="sym-822803"></a>

## RenderMaterial_BP::~RenderMaterial_BP

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 67 · prototype

```
UE_API RenderMaterial_BP::~RenderMaterial_BP()
```

[Разбор связанной реализации](symbols-0823.md#sym-822773)

<a id="sym-822804"></a>

## RenderMaterial_BP::ValidateMaterialCompatible

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 69 · prototype

```
UE_API bool RenderMaterial_BP::ValidateMaterialCompatible(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822771)

<a id="sym-822805"></a>

## RenderMaterial_BP::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 72 · prototype

```
UE_API AsyncPrepareResult RenderMaterial_BP::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822783)

<a id="sym-822806"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 77 · prototype

```
UE_API void RenderMaterial_BP::Bind(int32 Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822789)

Комментарий исходника

```

BlobTransform Implementation
```

<a id="sym-822807"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 78 · prototype

```
UE_API void RenderMaterial_BP::Bind(float Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822790)

<a id="sym-822808"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 79 · prototype

```
UE_API void RenderMaterial_BP::Bind(const FLinearColor & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822791)

<a id="sym-822809"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 80 · prototype

```
UE_API void RenderMaterial_BP::Bind(const FIntVector4 & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822792)

<a id="sym-822810"></a>

## RenderMaterial_BP::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 81 · prototype

```
UE_API void RenderMaterial_BP::Bind(const FMatrix & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822793)

<a id="sym-822811"></a>

## RenderMaterial_BP::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 82 · prototype

```
UE_API void RenderMaterial_BP::BindStruct(const char * ValueAddress,size_t StructSize,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822794)

<a id="sym-822812"></a>

## RenderMaterial_BP::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 83 · prototype

```
UE_API CHashPtr RenderMaterial_BP::Hash() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822774)

<a id="sym-822813"></a>

## RenderMaterial_BP::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 84 · prototype

```
UE_API std::shared_ptr<BlobTransform> RenderMaterial_BP::DuplicateInstance(FString InName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822782)

<a id="sym-822814"></a>

## RenderMaterial_BP::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 89 · prototype

```
UE_API void RenderMaterial_BP::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * DstRT,const RenderMesh * MeshObj,int32 TargetId) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822788)

Комментарий исходника

```

RenderMaterial Implementation
```

<a id="sym-822815"></a>

## RenderMaterial_BP::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 90 · prototype

```
UE_API void RenderMaterial_BP::SetTexture(FName InName,const UTexture * Texture) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822775)

<a id="sym-822816"></a>

## RenderMaterial_BP::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 91 · prototype

```
UE_API void RenderMaterial_BP::SetArrayTexture(FName InName,const std::vector<const UTexture * > & Textures) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822776)

<a id="sym-822817"></a>

## RenderMaterial_BP::SetInt

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 92 · prototype

```
UE_API void RenderMaterial_BP::SetInt(FName InName,int32 Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822777)

<a id="sym-822818"></a>

## RenderMaterial_BP::SetFloat

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 93 · prototype

```
UE_API void RenderMaterial_BP::SetFloat(FName InName,float Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822778)

<a id="sym-822819"></a>

## RenderMaterial_BP::SetColor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 94 · prototype

```
UE_API void RenderMaterial_BP::SetColor(FName InName,const FLinearColor & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822779)

<a id="sym-822820"></a>

## RenderMaterial_BP::SetIntVector4

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 95 · prototype

```
UE_API void RenderMaterial_BP::SetIntVector4(FName InName,const FIntVector4 & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822780)

<a id="sym-822821"></a>

## RenderMaterial_BP::SetMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 96 · prototype

```
UE_API void RenderMaterial_BP::SetMatrix(FName InName,const FMatrix & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822781)

<a id="sym-822822"></a>

## RenderMaterial_BP::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 101 · function

```
UMaterialInterface * RenderMaterial_BP::GetMaterial()
```

Границы Ctags · строки 101–101

```
101 Возвращает Material
```

<a id="sym-822823"></a>

## RenderMaterial_BP::Instance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 102 · function

```
UMaterialInstanceConstant * RenderMaterial_BP::Instance()
```

Возвращает результат MaterialInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–102

```
102 Возвращает MaterialInstance.Get()
```

<a id="sym-822824"></a>

## RenderMaterial_BP::Instance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 103 · function

```
const UMaterialInstanceConstant * RenderMaterial_BP::Instance() const
```

Возвращает результат MaterialInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает MaterialInstance.Get()
```

<a id="sym-822825"></a>

## RenderMaterial_BP::GetVirtualTextureNumWarmupFrames

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP.h, строка 104 · function

```
int32 RenderMaterial_BP::GetVirtualTextureNumWarmupFrames() const
```

AST · строки 104–104

```
104 Возвращает VirtualTextureNumWarmupFrames
```

<a id="sym-822826"></a>

## RenderMaterial_BP_TileArgs::AddTileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.cpp, строка 6 · function

```
void RenderMaterial_BP_TileArgs::AddTileArgs(TransformArgs & Args)
```

AST · строки 6–11

```
8 Объявляет — FTileInfo TileInfo;
9 Объявляет — auto TileArg = ARG_TILEINFO(TileInfo, "TileInfo");
10 Вызывает const_cast<Job*>(Args.JobObj)->AddArg(TileArg)
```

<a id="sym-822827"></a>

## RenderMaterial_BP_TileArgs::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.cpp, строка 13 · function

```
AsyncPrepareResult RenderMaterial_BP_TileArgs::PrepareResources(const TransformArgs & Args)
```

AST · строки 13–17

```
15 Вызывает AddTileArgs(const_cast<TransformArgs&>(Args))
16 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822828"></a>

## RenderMaterial_BP_TileArgs::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.cpp, строка 19 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_BP_TileArgs::DuplicateInstance(FString NewName)
```

AST · строки 19–28

```
21 Если (NewName.IsEmpty())
22   Записывает в NewName значение Name
24 Объявляет — RenderMaterial_BP_TileArgsPtr MaterialBP = std::make_shared<RenderMaterial_BP_TileArgs>(NewName, Instance(), GetVirtualTextureNumWarmupFrames());
25 Объявляет — std::shared_ptr<BlobTransform> Result = std::static_pointer_cast<RenderMaterial_BP_TileArgs>(MaterialBP);
27 Возвращает Result
```

<a id="sym-822829"></a>

## RenderMaterial_BP_NoTile::RenderMaterial_BP_NoTile

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 16 · function

```
RenderMaterial_BP_NoTile::RenderMaterial_BP_NoTile(FString InName,UMaterialInterface * InMaterial,int32 InVTNumWarmUpFrames)
```

AST · строки 16–16

```
16 Инициализирует — : RenderMaterial_BP(InName, InMaterial, InVTNumWarmUpFrames)
16 Пустое тело функции.
```

<a id="sym-822830"></a>

## RenderMaterial_BP_NoTile::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 17 · function

```
bool RenderMaterial_BP_NoTile::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-822831"></a>

## RenderMaterial_BP_TileArgs::RenderMaterial_BP_TileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 28 · function

```
RenderMaterial_BP_TileArgs::RenderMaterial_BP_TileArgs(FString InName,UMaterialInterface * InMaterial,int32 InVTNumWarmUpFrames)
```

AST · строки 28–28

```
28 Инициализирует — : RenderMaterial_BP(InName, InMaterial, InVTNumWarmUpFrames)
28 Пустое тело функции.
```

<a id="sym-822832"></a>

## RenderMaterial_BP_TileArgs::AddTileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 29 · prototype

```
UE_API void RenderMaterial_BP_TileArgs::AddTileArgs(TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822826)

<a id="sym-822833"></a>

## RenderMaterial_BP_TileArgs::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 30 · prototype

```
UE_API AsyncPrepareResult RenderMaterial_BP_TileArgs::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822827)

<a id="sym-822834"></a>

## RenderMaterial_BP_TileArgs::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 31 · function

```
bool RenderMaterial_BP_TileArgs::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-822835"></a>

## RenderMaterial_BP_TileArgs::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_BP_NoTile.h, строка 32 · prototype

```
UE_API std::shared_ptr<BlobTransform> RenderMaterial_BP_TileArgs::DuplicateInstance(FString NewName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822828)

<a id="sym-822836"></a>

## RenderMaterial_FX::RenderMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 12 · function

```
RenderMaterial_FX::RenderMaterial_FX(FString InName,FxMaterialPtr InFXMaterial)
```

AST · строки 12–20

```
13 Инициализирует — : RenderMaterial(InName) , FXMaterial(InFXMaterial)
16 Объявляет — static constexpr int32 MaxName = 256;
17 Объявляет — char FullName[MaxName] = {0};
18 Вызывает FMemory::Memcpy((char*)FullName, (const char*)TCHAR_TO_ANSI(*InName), (size_t)std::min((int32)InName.Len(), MaxName - 1))
19 Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash((const uint8*)FullName, sizeof(FullName)), true)
```

<a id="sym-822837"></a>

## RenderMaterial_FX::~RenderMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 22 · function

```
RenderMaterial_FX::~RenderMaterial_FX()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-822838"></a>

## RenderMaterial_FX::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 27 · function

```
CHashPtr RenderMaterial_FX::Hash() const
```

AST · строки 27–30

```
29 Возвращает HashValue
```

<a id="sym-822839"></a>

## RenderMaterial_FX::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 32 · function

```
void RenderMaterial_FX::SetTexture(FName InName,const UTexture * Texture) const
```

Передаёт управление FXMaterial->SetTextureParameterValue с аргументами InName, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FXMaterial->SetTextureParameterValue(InName, Texture)
```

<a id="sym-822840"></a>

## RenderMaterial_FX::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 37 · function

```
void RenderMaterial_FX::SetArrayTexture(FName InName,const std::vector<const UTexture * > & Textures) const
```

Передаёт управление FXMaterial->SetArrayTextureParameterValue с аргументами InName, Textures. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FXMaterial->SetArrayTextureParameterValue(InName, Textures)
```

<a id="sym-822841"></a>

## RenderMaterial_FX::SetInt

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 42 · function

```
void RenderMaterial_FX::SetInt(FName InName,int32 Value) const
```

Передаёт управление FXMaterial->SetScalarParameterValue с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FXMaterial->SetScalarParameterValue(InName, Value)
```

<a id="sym-822842"></a>

## RenderMaterial_FX::SetFloat

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 47 · function

```
void RenderMaterial_FX::SetFloat(FName InName,float Value) const
```

Передаёт управление FXMaterial->SetScalarParameterValue с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FXMaterial->SetScalarParameterValue(InName, Value)
```

<a id="sym-822843"></a>

## RenderMaterial_FX::SetColor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 52 · function

```
void RenderMaterial_FX::SetColor(FName InName,const FLinearColor & Value) const
```

Передаёт управление FXMaterial->SetVectorParameterValue с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FXMaterial->SetVectorParameterValue(InName, Value)
```

<a id="sym-822844"></a>

## RenderMaterial_FX::SetIntVector4

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 57 · function

```
void RenderMaterial_FX::SetIntVector4(FName InName,const FIntVector4 & Value) const
```

Передаёт управление FXMaterial->SetVectorParameterValue с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FXMaterial->SetVectorParameterValue(InName, Value)
```

<a id="sym-822845"></a>

## RenderMaterial_FX::SetMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 62 · function

```
void RenderMaterial_FX::SetMatrix(FName InName,const FMatrix & Value) const
```

Передаёт управление FXMaterial->SetMatrixParameterValue с аргументами InName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает FXMaterial->SetMatrixParameterValue(InName, Value)
```

<a id="sym-822846"></a>

## RenderMaterial_FX::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 67 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_FX::DuplicateInstance(FString NewName)
```

AST · строки 67–77

```
69 Если (NewName.IsEmpty())
70   Записывает в NewName значение Name
72 Вызывает check(FXMaterial)
73 Объявляет — FxMaterialPtr Clone = FXMaterial->Clone();
74 Вызывает check(Clone)
76 Возвращает std::static_pointer_cast<BlobTransform>(std::make_shared<RenderMaterial_FX>(NewName, Clone))
```

<a id="sym-822847"></a>

## RenderMaterial_FX::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 79 · function

```
void RenderMaterial_FX::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * RenderTarget,const RenderMesh * MeshObj,int32 TargetId) const
```

AST · строки 79–91

```
81 Вызывает check(RenderTarget)
83 Объявляет — FTextureRenderTargetResource* RTRes = RenderTarget->GetRenderTargetResource();
84 Вызывает check(RTRes)
86 Объявляет — FTextureRHIRef TextureRHI = RTRes->GetTextureRHI();
87 Вызывает check(TextureRHI)
89 Вызывает TextureRHI->SetName(FName(*RenderTarget->GetName()))
90 Вызывает FXMaterial->Blit(RHI, TextureRHI, MeshObj, TargetId)
```

<a id="sym-822848"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 94 · function

```
void RenderMaterial_FX::Bind(int32 Value,const ResourceBindInfo & BindInfo)
```

AST · строки 94–98

```
96 Вызывает check(FXMaterial)
97 Вызывает FXMaterial->SetScalarParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822849"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 100 · function

```
void RenderMaterial_FX::Bind(float Value,const ResourceBindInfo & BindInfo)
```

AST · строки 100–104

```
102 Вызывает check(FXMaterial)
103 Вызывает FXMaterial->SetScalarParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822850"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 106 · function

```
void RenderMaterial_FX::Bind(const FLinearColor & Value,const ResourceBindInfo & BindInfo)
```

AST · строки 106–110

```
108 Вызывает check(FXMaterial)
109 Вызывает FXMaterial->SetVectorParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822851"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 112 · function

```
void RenderMaterial_FX::Bind(const FIntVector4 & Value,const ResourceBindInfo & BindInfo)
```

AST · строки 112–116

```
114 Вызывает check(FXMaterial)
115 Вызывает FXMaterial->SetVectorParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822852"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 118 · function

```
void RenderMaterial_FX::Bind(const FMatrix & Value,const ResourceBindInfo & BindInfo)
```

AST · строки 118–122

```
120 Вызывает check(FXMaterial)
121 Вызывает FXMaterial->SetMatrixParameterValue(*BindInfo.Target, Value)
```

<a id="sym-822853"></a>

## RenderMaterial_FX::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 124 · function

```
void RenderMaterial_FX::BindStruct(const char * ValueAddress,size_t StructSize,const ResourceBindInfo & BindInfo)
```

Передаёт управление FXMaterial->SetStructParameterValue с аргументами *BindInfo.Target, ValueAddress, StructSize. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает FXMaterial->SetStructParameterValue(*BindInfo.Target, ValueAddress, StructSize)
```

<a id="sym-822854"></a>

## RenderMaterial_FX::BindScalarArray

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.cpp, строка 129 · function

```
void RenderMaterial_FX::BindScalarArray(const char * StartingAddress,size_t TypeSize,size_t ArraySize,const ResourceBindInfo & BindInfo)
```

Передаёт управление FXMaterial->SetArrayParameterValue с аргументами *BindInfo.Target, StartingAddress, TypeSize, ArraySize. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает FXMaterial->SetArrayParameterValue(*BindInfo.Target, StartingAddress, TypeSize, ArraySize)
```

<a id="sym-822855"></a>

## RenderMaterial_FX::RenderMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 20 · prototype

```
UE_API RenderMaterial_FX::RenderMaterial_FX(FString InName,FxMaterialPtr InFXMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822836)

<a id="sym-822856"></a>

## RenderMaterial_FX::~RenderMaterial_FX

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 21 · prototype

```
UE_API RenderMaterial_FX::~RenderMaterial_FX()
```

[Разбор связанной реализации](symbols-0823.md#sym-822837)

<a id="sym-822857"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 26 · prototype

```
UE_API void RenderMaterial_FX::Bind(int32 Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822848)

Комментарий исходника

```

BlobTransform implementation
```

<a id="sym-822858"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 27 · prototype

```
UE_API void RenderMaterial_FX::Bind(float Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822849)

<a id="sym-822859"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 28 · prototype

```
UE_API void RenderMaterial_FX::Bind(const FLinearColor & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822850)

<a id="sym-822860"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 29 · prototype

```
UE_API void RenderMaterial_FX::Bind(const FIntVector4 & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822851)

<a id="sym-822861"></a>

## RenderMaterial_FX::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 30 · prototype

```
UE_API void RenderMaterial_FX::Bind(const FMatrix & Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822852)

<a id="sym-822862"></a>

## RenderMaterial_FX::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 31 · prototype

```
UE_API void RenderMaterial_FX::BindStruct(const char * ValueAddress,size_t StructSize,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822853)

<a id="sym-822863"></a>

## RenderMaterial_FX::BindScalarArray

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 32 · prototype

```
UE_API void RenderMaterial_FX::BindScalarArray(const char * StartingAddress,size_t TypeSize,size_t ArraySize,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0823.md#sym-822854)

<a id="sym-822864"></a>

## RenderMaterial_FX::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 34 · prototype

```
UE_API CHashPtr RenderMaterial_FX::Hash() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822838)

<a id="sym-822865"></a>

## RenderMaterial_FX::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 35 · prototype

```
UE_API std::shared_ptr<BlobTransform> RenderMaterial_FX::DuplicateInstance(FString NewName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822846)

<a id="sym-822866"></a>

## RenderMaterial_FX::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 40 · prototype

```
UE_API void RenderMaterial_FX::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * RenderTarget,const RenderMesh * MeshObj,int32 TargetId) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822847)

Комментарий исходника

```

RenderMaterial Implementation
```

<a id="sym-822867"></a>

## RenderMaterial_FX::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 41 · prototype

```
UE_API void RenderMaterial_FX::SetTexture(FName InName,const UTexture * Texture) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822839)

<a id="sym-822868"></a>

## RenderMaterial_FX::SetArrayTexture

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 42 · prototype

```
UE_API void RenderMaterial_FX::SetArrayTexture(FName InName,const std::vector<const UTexture * > & Textures) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822840)

<a id="sym-822869"></a>

## RenderMaterial_FX::SetInt

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 43 · prototype

```
UE_API void RenderMaterial_FX::SetInt(FName InName,int32 Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822841)

<a id="sym-822870"></a>

## RenderMaterial_FX::SetFloat

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 44 · prototype

```
UE_API void RenderMaterial_FX::SetFloat(FName InName,float Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822842)

<a id="sym-822871"></a>

## RenderMaterial_FX::SetColor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 45 · prototype

```
UE_API void RenderMaterial_FX::SetColor(FName InName,const FLinearColor & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822843)

<a id="sym-822872"></a>

## RenderMaterial_FX::SetIntVector4

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 46 · prototype

```
UE_API void RenderMaterial_FX::SetIntVector4(FName InName,const FIntVector4 & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822844)

<a id="sym-822873"></a>

## RenderMaterial_FX::SetMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 47 · prototype

```
UE_API void RenderMaterial_FX::SetMatrix(FName InName,const FMatrix & Value) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822845)

<a id="sym-822874"></a>

## RenderMaterial_FX::FxMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX.h, строка 52 · function

```
FxMaterialPtr RenderMaterial_FX::FxMaterial() const
```

AST · строки 52–52

```
52 Возвращает FXMaterial
```

<a id="sym-822875"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogRenderMaterial_FX_NoTile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-822876"></a>

## RenderMaterial_FX_Combined::RenderMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 16 · function

```
RenderMaterial_FX_Combined::RenderMaterial_FX_Combined(FString InName,FxMaterialPtr InFXMaterial)
```

AST · строки 16–19

```
16 Инициализирует — : RenderMaterial_FX(InName, InFXMaterial)
18 Вызывает verifyf(InFXMaterial->DoesMemberExist(MemberName), TEXT("Please add member %s to parameter of shader and modify shader enviornment"), *MemberName.ToString())
```

<a id="sym-822877"></a>

## RenderMaterial_FX_Combined::~RenderMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 21 · function

```
RenderMaterial_FX_Combined::~RenderMaterial_FX_Combined()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-822878"></a>

## RenderMaterial_FX_Combined::AddTileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 25 · function

```
void RenderMaterial_FX_Combined::AddTileArgs(TransformArgs & Args)
```

AST · строки 25–30

```
27 Объявляет — FTileInfo TileInfo;
28 Объявляет — auto TileArgs = ARG_TILEINFO(TileInfo, TCHAR_TO_ANSI(*(MemberName.ToString())));
29 Вызывает const_cast<Job*>(Args.JobObj)->AddArg(TileArgs)
```

<a id="sym-822879"></a>

## RenderMaterial_FX_Combined::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 32 · function

```
AsyncPrepareResult RenderMaterial_FX_Combined::PrepareResources(const TransformArgs & Args)
```

AST с фрагментами · строки 32–66

```
34 Вызывает AddTileArgs(const_cast<TransformArgs&>(Args))
36 Объявляет — std::vector<std::decay_t<AsyncPrepareResult>, std::allocator<std::decay_t<AsyncPrepareResult>>> Promises;
38 Перебор — for (auto BlobToCombine : ToBeCombined)
40   Объявляет — int rows = BlobToCombine->Rows();
41   Объявляет — int cols = BlobToCombine->Cols();
43   Объявляет — ResourceBindInfo BindInfo;
44   Записывает в BindInfo.bIsCombined значение true
45   Записывает в BindInfo.NumTilesX значение rows
46   Записывает в BindInfo.NumTilesY значение cols
47   Записывает в BindInfo.Dev значение Device_FX::Get()
49   Вызывает Promises.push_back(BlobToCombine->PrepareForWrite(BindInfo))
52 Если (Promises.empty())
53   Возвращает cti::make_ready_continuable(0)
55 Возвращает cti::make_continuable<int32>([Promises = std::move(Promises)](auto&& Promise) mutable { cti::when_all(Promises.begin(), Promises.end()).then([FWD_PROMISE(Promise)]() mutable { /// Resolve the Promise on game thread Util::OnGameThread([FWD_PROMISE(Promise)]() mutable { Promise.set_value(0); }); }); })
```

<a id="sym-822880"></a>

## RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 56 · function

```
RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102(auto&& Promise)
```

Лямбда AST с фрагментами · строки 56–65

```
55 Захват лямбды — [Promises = std::move(Promises)]
57 Вызывает cti::when_all(Promises.begin(), Promises.end()).then([FWD_PROMISE(Promise)]() mutable { /// Resolve the Promise on game thread Util::OnGameThread([FWD_PROMISE(Promise)]() mutable { Promise.set_value(0); }); })
```

<a id="sym-822881"></a>

## RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102::__anon77a9c13c0202

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 58 · function

```
RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102::__anon77a9c13c0202()
```

Лямбда AST с фрагментами · строки 58–64

```
57 Захват лямбды — [FWD_PROMISE
60 Вложенное определение — Util::OnGameThread([FWD_PROMISE(Promise)]() mutable
63 Фрагмент с неоднозначным синтаксисом — )
63 Операция — ;
```

<a id="sym-822882"></a>

## RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102::__anon77a9c13c0202::__anon77a9c13c0302

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 61 · function

```
RenderMaterial_FX_Combined::PrepareResources::__anon77a9c13c0102::__anon77a9c13c0202::__anon77a9c13c0302()
```

Передаёт управление Promise.set_value с аргументами 0. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 61–63

```
62 Вызывает Promise.set_value(0)
```

<a id="sym-822883"></a>

## RenderMaterial_FX_Combined::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 68 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_FX_Combined::DuplicateInstance(FString NewName)
```

AST · строки 68–78

```
70 Если (NewName.IsEmpty())
71   Записывает в NewName значение Name
73 Вызывает check(FXMaterial)
74 Объявляет — FxMaterialPtr Clone = FXMaterial->Clone();
75 Вызывает check(Clone)
76 Объявляет — RenderMaterial_FX_CombinedPtr noTileMat = std::make_shared<RenderMaterial_FX_Combined>(NewName, Clone);
77 Возвращает std::static_pointer_cast<BlobTransform>(noTileMat)
```

<a id="sym-822884"></a>

## RenderMaterial_FX_Combined::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 80 · function

```
AsyncTransformResultPtr RenderMaterial_FX_Combined::Exec(const TransformArgs & Args)
```

Возвращает результат RenderMaterial::Exec с аргументами Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает RenderMaterial::Exec(Args)
```

<a id="sym-822885"></a>

## RenderMaterial_FX_Combined::AddBlobToCombine

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 85 · function

```
TiledBlobPtr RenderMaterial_FX_Combined::AddBlobToCombine(TiledBlobPtr BlobToCombine)
```

AST · строки 85–89

```
87 Вызывает ToBeCombined.Add(BlobToCombine)
88 Возвращает BlobToCombine
```

<a id="sym-822886"></a>

## RenderMaterial_FX_Combined::FreeCombinedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.cpp, строка 91 · function

```
void RenderMaterial_FX_Combined::FreeCombinedBlob()
```

AST · строки 91–104

```
93 Перебор — for (auto BlobToCombine : ToBeCombined)
95   Объявляет — DeviceBufferRef SourceBuffer = BlobToCombine->GetBufferRef();
96   Объявляет — DeviceBuffer_FX* SourceFXBuffer = static_cast<DeviceBuffer_FX*>(SourceBuffer.get());
97   Объявляет — TexArrayPtr SourceTexArray = std::static_pointer_cast<TexArray>(SourceFXBuffer->GetTexture());
99   Если (SourceTexArray->GetRenderTargetArray()->GetResource())
100     Вызывает SourceTexArray->GetRenderTargetArray()->ReleaseResource()
103 Вызывает ToBeCombined.Empty()
```

<a id="sym-822887"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRenderMaterial_FX_NoTile,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-822888"></a>

## RenderMaterial_FX_Combined::RenderMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 22 · prototype

```
UE_API RenderMaterial_FX_Combined::RenderMaterial_FX_Combined(FString InName,FxMaterialPtr InFXMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822876)

<a id="sym-822889"></a>

## RenderMaterial_FX_Combined::~RenderMaterial_FX_Combined

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 23 · prototype

```
UE_API RenderMaterial_FX_Combined::~RenderMaterial_FX_Combined()
```

[Разбор связанной реализации](symbols-0823.md#sym-822877)

<a id="sym-822890"></a>

## RenderMaterial_FX_Combined::AddTileArgs

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 25 · prototype

```
UE_API void RenderMaterial_FX_Combined::AddTileArgs(TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822878)

<a id="sym-822891"></a>

## RenderMaterial_FX_Combined::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 26 · prototype

```
UE_API AsyncPrepareResult RenderMaterial_FX_Combined::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822879)

<a id="sym-822892"></a>

## RenderMaterial_FX_Combined::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 27 · function

```
bool RenderMaterial_FX_Combined::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-822893"></a>

## RenderMaterial_FX_Combined::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 28 · prototype

```
UE_API std::shared_ptr<BlobTransform> RenderMaterial_FX_Combined::DuplicateInstance(FString NewName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822883)

<a id="sym-822894"></a>

## RenderMaterial_FX_Combined::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 29 · prototype

```
UE_API AsyncTransformResultPtr RenderMaterial_FX_Combined::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822884)

<a id="sym-822895"></a>

## RenderMaterial_FX_Combined::AddBlobToCombine

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 30 · prototype

```
UE_API TiledBlobPtr RenderMaterial_FX_Combined::AddBlobToCombine(TiledBlobPtr BlobToCombine)
```

[Разбор связанной реализации](symbols-0823.md#sym-822885)

<a id="sym-822896"></a>

## RenderMaterial_FX_Combined::FreeCombinedBlob

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_Combined.h, строка 31 · prototype

```
UE_API void RenderMaterial_FX_Combined::FreeCombinedBlob()
```

[Разбор связанной реализации](symbols-0823.md#sym-822886)

<a id="sym-822897"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogRenderMaterial_FX_MinMax)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-822898"></a>

## RenderMaterial_FX_MinMax::RenderMaterial_FX_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.cpp, строка 14 · function

```
RenderMaterial_FX_MinMax::RenderMaterial_FX_MinMax(FString InName,FxMaterialPtr InMaterial,FxMaterialPtr InSecondPassMaterial)
```

AST · строки 14–17

```
14 Инициализирует — : RenderMaterial_FX(InName, InMaterial)
16 Записывает в SecondPassMaterial значение InSecondPassMaterial
```

<a id="sym-822899"></a>

## RenderMaterial_FX_MinMax::~RenderMaterial_FX_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.cpp, строка 19 · function

```
RenderMaterial_FX_MinMax::~RenderMaterial_FX_MinMax()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-822900"></a>

## RenderMaterial_FX_MinMax::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.cpp, строка 24 · function

```
AsyncPrepareResult RenderMaterial_FX_MinMax::PrepareResources(const TransformArgs & Args)
```

AST · строки 24–49

```
26 Объявляет — int Width = SourceDesc.Width;
27 Объявляет — int Height = SourceDesc.Height;
28 Объявляет — std::vector<std::decay_t<AsyncTexPtr>, std::allocator<std::decay_t<AsyncTexPtr>>> Promises;
30 Цикл с условием — while (Width > 1 && Height > 1)
32   Записывает в Width значение FMath::Max(Width >> 1, 1)
33   Записывает в Height значение FMath::Max(Height >> 1, 1)
35   Если (Width > 1 && Height > 1)
37     Объявляет — BufferDescriptor Desc;
38     Записывает в Desc.Width значение Width
39     Записывает в Desc.Height значение Height
40     Записывает в Desc.Format значение SourceDesc.Format
41     Записывает в Desc.ItemsPerPoint значение SourceDesc.ItemsPerPoint
42     Записывает в Desc.bIsSRGB значение SourceDesc.bIsSRGB
44     Вызывает DownsampledResultTargets.Add(Device_FX::Get()->AllocateRenderTarget(Desc))
48 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-822901"></a>

## RenderMaterial_FX_MinMax::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.cpp, строка 51 · function

```
AsyncTransformResultPtr RenderMaterial_FX_MinMax::Exec(const TransformArgs & Args)
```

AST · строки 51–110

```
53 Вызывает check(IsInRenderingThread())
55 Объявляет — TexPtr Source;
56 Объявляет — TexPtr Target;
58 Объявляет — int Width = SourceDesc.Width;
59 Объявляет — int Height = SourceDesc.Height;
61 Цикл — for (int PassIndex = 0; PassIndex < DownsampledResultTargets.Num() + 1; PassIndex++)
63   Записывает в Width значение FMath::Max(Width >> 1, 1)
64   Записывает в Height значение FMath::Max(Height >> 1, 1)
66   Если (Width == 1 && Height == 1)
68     Объявляет — BlobPtr TargetBlob = Args.Target.lock();
70     Вызывает check(TargetBlob)
72     Вызывает check(TargetBlob->GetBufferRef().GetDeviceType() == DeviceType::FX)
73     Объявляет — DeviceBuffer_FX* TargetBuffer = static_cast<DeviceBuffer_FX*>(TargetBlob->GetBufferRef().get());
75     Записывает в Target значение TargetBuffer->GetTexture()
76     Вызывает check(Target.get())
78   Иначе
80     Записывает в Target значение DownsampledResultTargets[PassIndex]
83   Объявляет — FTextureRenderTarget2DResource* RTRes = (FTextureRenderTarget2DResource*)Target->GetRenderTarget()->GetRenderTargetResource();
84   Вызывает check(RTRes != nullptr)
86   Если (PassIndex > 0)
88     Записывает в FXMaterial значение SecondPassMaterial
90     Вызывает SetSourceTexture(*Source.get())
91     Вызывает SetFloat("DX", 1 / (float)Source->GetWidth())
92     Вызывает SetFloat("DY", 1 / (float)Source->GetHeight())
95   Объявляет — auto& RHI = Device_FX::Get()->RHI();
97   Объявляет — FTextureRHIRef TextureRHI = RTRes->GetTextureRHI();
98   Вызывает check(TextureRHI)
99   Вызывает TextureRHI->SetName(FName(Target->GetRenderTarget()->GetName()))
101   Вызывает FXMaterial->Blit(RHI, TextureRHI, Args.Mesh, Args.TargetId)
103   Записывает в Source значение Target
106 Объявляет — TransformResultPtr Result = std::make_shared<TransformResult>();
107 Записывает в Result->Target значение Args.JobObj->GetResultRef()
109 Возвращает cti::make_ready_continuable(Result)
```

<a id="sym-822902"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRenderMaterial_FX_MinMax,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-822903"></a>

## RenderMaterial_FX_MinMax::RenderMaterial_FX_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 24 · prototype

```
UE_API RenderMaterial_FX_MinMax::RenderMaterial_FX_MinMax(FString InName,FxMaterialPtr InMaterial,FxMaterialPtr InSecondPassMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822898)

<a id="sym-822904"></a>

## RenderMaterial_FX_MinMax::~RenderMaterial_FX_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 25 · prototype

```
UE_API RenderMaterial_FX_MinMax::~RenderMaterial_FX_MinMax()
```

[Разбор связанной реализации](symbols-0823.md#sym-822899)

<a id="sym-822905"></a>

## RenderMaterial_FX_MinMax::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 27 · prototype

```
UE_API AsyncPrepareResult RenderMaterial_FX_MinMax::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822900)

<a id="sym-822906"></a>

## RenderMaterial_FX_MinMax::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 28 · prototype

```
UE_API AsyncTransformResultPtr RenderMaterial_FX_MinMax::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822901)

<a id="sym-822907"></a>

## RenderMaterial_FX_MinMax::SetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_FX_MinMax.h, строка 30 · function

```
void RenderMaterial_FX_MinMax::SetDescriptor(const BufferDescriptor & InDesc)
```

Выполняет присваивание SourceDesc из InDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в SourceDesc значение InDesc
```

<a id="sym-822908"></a>

## RenderMaterial_Thumbnail::RenderMaterial_Thumbnail

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.cpp, строка 17 · function

```
RenderMaterial_Thumbnail::RenderMaterial_Thumbnail(FString InName,UMaterialInterface * InMaterial)
```

AST · строки 17–19

```
17 Инициализирует — : RenderMaterial_BP(InName, InMaterial, 0)
18 Пустое тело функции.
```

<a id="sym-822909"></a>

## IsPixelFormatResizeable

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.cpp, строка 21 · function

```
bool IsPixelFormatResizeable(EPixelFormat pixelFormat)
```

AST · строки 21–29

```
23 Возвращает pixelFormat == PF_A8R8G8B8 || pixelFormat == PF_R8G8B8A8 || pixelFormat == PF_B8G8R8A8 || pixelFormat == PF_R8G8B8A8_SNORM || pixelFormat == PF_R8G8B8A8_UINT
```

<a id="sym-822910"></a>

## RenderMaterial_Thumbnail::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.cpp, строка 31 · function

```
AsyncPrepareResult RenderMaterial_Thumbnail::PrepareResources(const TransformArgs & Args)
```

AST · строки 31–35

```
33 Записывает в FeatureLevel значение GWorld->Scene->GetFeatureLevel()
34 Возвращает RenderMaterial::PrepareResources(Args)
```

<a id="sym-822911"></a>

## RenderMaterial_Thumbnail::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.cpp, строка 37 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_Thumbnail::DuplicateInstance(FString InName)
```

AST · строки 37–49

```
39 Если (InName.IsEmpty())
40   Записывает в InName значение Name
42 Объявляет — std::shared_ptr<RenderMaterial_Thumbnail> MaterialThm = std::make_shared<RenderMaterial_Thumbnail>(InName, Instance());
44 Записывает в MaterialThm->FeatureLevel значение FeatureLevel
45 Записывает в MaterialThm->MaterialInstanceValidated значение MaterialInstanceValidated
46 Объявляет — std::shared_ptr<BlobTransform> Result = std::static_pointer_cast<RenderMaterial>(MaterialThm);
48 Возвращает Result
```

<a id="sym-822912"></a>

## RenderMaterial_Thumbnail::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.cpp, строка 51 · function

```
void RenderMaterial_Thumbnail::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * DstRT,const RenderMesh * MeshObj,int32 TargetId) const
```

AST · строки 51–75

```
53 Вызывает check(IsInRenderingThread())
54 Объявляет — int32 TargetWidth = DstRT->SizeX;
55 Объявляет — int32 TargetHeight = DstRT->SizeY;
57 Объявляет — UTextureRenderTarget2D* RenderTargetTexture = DstRT;
59 Объявляет — FTextureRenderTargetResource* RTRes = RenderTargetTexture->GetRenderTargetResource();
61 Вызывает check(RTRes)
63 Объявляет — TSharedPtr<FCanvas> RenderCanvas = MakeShared<FCanvas>(RTRes, nullptr, FGameTime::GetTimeSinceAppStart(), FeatureLevel);
65 Вызывает Canvas->Init(TargetWidth, TargetHeight, nullptr, RenderCanvas.Get())
67 Вызывает Canvas->Update()
69 Вызывает RTRes->FlushDeferredResourceUpdate(RHI)
71 Вызывает DrawMaterial(MaterialInstance.Get(), FVector2D(0, 0), FVector2D(TargetWidth, TargetHeight), FVector2D(0, 0))
73 Вызывает RenderCanvas->Flush_RenderThread(RHI)
74 Записывает в Canvas->Canvas значение nullptr
```

<a id="sym-822913"></a>

## RenderMaterial_Thumbnail::RenderMaterial_Thumbnail

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.h, строка 22 · prototype

```
UE_API RenderMaterial_Thumbnail::RenderMaterial_Thumbnail(FString InName,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0823.md#sym-822908)

<a id="sym-822914"></a>

## RenderMaterial_Thumbnail::BlitTo

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.h, строка 24 · prototype

```
UE_API void RenderMaterial_Thumbnail::BlitTo(FRHICommandListImmediate & RHI,UTextureRenderTarget2D * DstRT,const RenderMesh * MeshObj,int32 TargetId) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822912)

<a id="sym-822915"></a>

## RenderMaterial_Thumbnail::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.h, строка 25 · function

```
bool RenderMaterial_Thumbnail::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-822916"></a>

## RenderMaterial_Thumbnail::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.h, строка 26 · prototype

```
UE_API std::shared_ptr<BlobTransform> RenderMaterial_Thumbnail::DuplicateInstance(FString InName)
```

[Разбор связанной реализации](symbols-0823.md#sym-822911)

<a id="sym-822917"></a>

## RenderMaterial_Thumbnail::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/RenderMaterial_Thumbnail.h, строка 27 · prototype

```
UE_API AsyncPrepareResult RenderMaterial_Thumbnail::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0823.md#sym-822910)

<a id="sym-822918"></a>

## END_SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/FxMat/SamplerStates_FX.h, строка 23 · function

```
END_SHADER_PARAMETER_STRUCT()
```

Границы Ctags · строки 23–26

```
26 Пустое тело функции.
```

<a id="sym-822919"></a>

## ColorUtil::DefaultColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 5 · function

```
const FLinearColor ColorUtil::DefaultColor(TextureType Type)
```

AST · строки 5–34

```
7 Выбор ветви — switch (Type)
9   Ветка TextureType::Diffuse
10     Возвращает DefaultDiffuse()
11   Ветка TextureType::Specular
12     Возвращает DefaultSpecular()
13   Ветка TextureType::Albedo
14     Возвращает DefaultAlbedo()
15   Ветка TextureType::Metalness
16     Возвращает DefaultMetalness()
17   Ветка TextureType::Normal
18     Возвращает DefaultNormal()
19   Ветка TextureType::Displacement
20     Возвращает DefaultDisplacement()
21   Ветка TextureType::Opacity
22     Возвращает DefaultOpacity()
23   Ветка TextureType::Roughness
24     Возвращает DefaultRoughness()
25   Ветка TextureType::AO
26     Возвращает DefaultAO()
27   Ветка TextureType::Curvature
28     Возвращает DefaultCurvature()
29   Ветка TextureType::Preview
30     Возвращает DefaultPreview()
31   Ветка default
32     Возвращает FLinearColor::Black
```

<a id="sym-822920"></a>

## ColorUtil::DefaultDiffuse

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 36 · function

```
const FLinearColor ColorUtil::DefaultDiffuse()
```

AST · строки 36–39

```
38 Возвращает FLinearColor::FromSRGBColor(FColor(127, 127, 127, 255))
```

<a id="sym-822921"></a>

## ColorUtil::DefaultSpecular

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 41 · function

```
const FLinearColor ColorUtil::DefaultSpecular()
```

AST · строки 41–44

```
43 Возвращает FLinearColor::Black
```

<a id="sym-822922"></a>

## ColorUtil::DefaultAlbedo

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 46 · function

```
const FLinearColor ColorUtil::DefaultAlbedo()
```

AST · строки 46–49

```
48 Возвращает FLinearColor::FromSRGBColor(FColor(127, 127, 127, 255))
```

<a id="sym-822923"></a>

## ColorUtil::DefaultMetalness

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 51 · function

```
const FLinearColor ColorUtil::DefaultMetalness()
```

AST · строки 51–54

```
53 Возвращает FLinearColor::Black
```

<a id="sym-822924"></a>

## ColorUtil::DefaultNormal

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 56 · function

```
const FLinearColor ColorUtil::DefaultNormal()
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.5f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FLinearColor(0.5f, 0.5f, 1.0f, 1.0f)
```

<a id="sym-822925"></a>

## ColorUtil::DefaultDisplacement

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 61 · function

```
const FLinearColor ColorUtil::DefaultDisplacement()
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.5f, 0.5f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
```

<a id="sym-822926"></a>

## ColorUtil::DefaultOpacity

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 66 · function

```
const FLinearColor ColorUtil::DefaultOpacity()
```

AST · строки 66–69

```
68 Возвращает FLinearColor::White
```

<a id="sym-822927"></a>

## ColorUtil::DefaultRoughness

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 71 · function

```
const FLinearColor ColorUtil::DefaultRoughness()
```

Возвращает результат FLinearColor с аргументами 0.9f, 0.9f, 0.9f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FLinearColor(0.9f, 0.9f, 0.9f, 1)
```

<a id="sym-822928"></a>

## ColorUtil::DefaultAO

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 76 · function

```
const FLinearColor ColorUtil::DefaultAO()
```

AST · строки 76–79

```
78 Возвращает FLinearColor::White
```

<a id="sym-822929"></a>

## ColorUtil::DefaultCurvature

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 81 · function

```
const FLinearColor ColorUtil::DefaultCurvature()
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.5f, 0.5f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FLinearColor(0.5f, 0.5f, 0.5f, 1)
```

<a id="sym-822930"></a>

## ColorUtil::DefaultPreview

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 85 · function

```
const FLinearColor ColorUtil::DefaultPreview()
```

AST · строки 85–88

```
87 Возвращает FLinearColor::Black
```

<a id="sym-822931"></a>

## ColorUtil::GetHue

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 90 · function

```
float ColorUtil::GetHue(const FColor & Color)
```

AST · строки 90–123

```
92 Объявляет — float R = Color.R / 255.0f;
93 Объявляет — float G = Color.G / 255.0f;
94 Объявляет — float B = Color.B / 255.0f;
96 Объявляет — float Max = FMath::Max3(R, G, B);
97 Объявляет — float Min = FMath::Min3(R, G, B);
99 Если (Max == Min)
101   Возвращает 0
103 Иначе
105   Объявляет — float Hue = 0;
106   Объявляет — float Delta = Max - Min;
108   Если (Max == R)
110     Записывает в Hue значение (G - B) / Delta + (G < B ? 6 : 0)
112   Иначе
112     Если (Max == G)
114       Записывает в Hue значение (B - R) / Delta + 2
116     Иначе
116       Если (Max == B)
118         Записывает в Hue значение (R - G) / Delta + 4
121   Возвращает Hue /= 6.0f
```

<a id="sym-822932"></a>

## ColorUtil::GetSquaredDistance

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 125 · function

```
float ColorUtil::GetSquaredDistance(FLinearColor Current,FLinearColor Match)
```

AST · строки 125–132

```
127 Объявляет — const float RedDifference = Current.R - Match.R;
128 Объявляет — const float GreenDifference = Current.G - Match.G;
129 Объявляет — const float BlueDifference = Current.B - Match.B;
131 Возвращает (RedDifference * RedDifference + GreenDifference * GreenDifference + BlueDifference * BlueDifference)
```

<a id="sym-822933"></a>

## ColorUtil::IsColorBlack

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 134 · function

```
bool ColorUtil::IsColorBlack(const FLinearColor & C,bool IgnoreAlpha)
```

AST · строки 134–145

```
136 Объявляет — static constexpr float Epsilon = std::numeric_limits<float>::epsilon();
138 Если (std::abs(C.R) <= Epsilon && std::abs(C.G) <= Epsilon && std::abs(C.B) <= Epsilon && (IgnoreAlpha || (!IgnoreAlpha && std::abs(C.A) <= Epsilon)))
142   Возвращает true
144 Возвращает false
```

<a id="sym-822934"></a>

## ColorUtil::IsColorNear

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 147 · function

```
bool ColorUtil::IsColorNear(const FLinearColor & Color,const FLinearColor & Ref,bool IgnoreAlpha)
```

AST · строки 147–151

```
149 Объявляет — FLinearColor Diff = Color - Ref;
150 Возвращает IsColorBlack(Diff, IgnoreAlpha)
```

<a id="sym-822935"></a>

## ColorUtil::HSV2RGB

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 153 · function

```
FLinearColor ColorUtil::HSV2RGB(FLinearColor C)
```

AST · строки 153–170

```
155 Объявляет — FVector4f K = FVector4f(1.0f, 2.0f / 3.0f, 1.0f / 3.0f, 3.0f);
156 Объявляет — FVector3f Kx(K.X, K.X, K.X);
157 Объявляет — FVector3f P;
158 Записывает в P.X значение FMath::Abs(FMath::Frac(C.R + K.X) * 6.0 - K.W)
159 Записывает в P.Y значение FMath::Abs(FMath::Frac(C.R + K.Y) * 6.0 - K.W)
160 Записывает в P.Z значение FMath::Abs(FMath::Frac(C.R + K.Z) * 6.0 - K.W)
162 Объявляет — FVector3f D = P - Kx;
163 Записывает в D.X значение FMath::Clamp(D.X, 0.0f, 1.0f)
164 Записывает в D.Y значение FMath::Clamp(D.Y, 0.0f, 1.0f)
165 Записывает в D.Z значение FMath::Clamp(D.Z, 0.0f, 1.0f)
167 Объявляет — FVector3f RGB = C.B * FMath::Lerp(Kx, D, C.G);
169 Возвращает FLinearColor(RGB.X, RGB.Y, RGB.Z, 1.0f)
```

<a id="sym-822936"></a>

## ColorUtil::RGB2HSV

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 172 · function

```
FLinearColor ColorUtil::RGB2HSV(FLinearColor C)
```

AST · строки 172–182

```
174 Объявляет — FVector4f K = FVector4f(0.0f, -1.0f / 3.0f, 2.0f / 3.0f, -1.0f);
175 Объявляет — FLinearColor P = FMath::Lerp(FLinearColor(C.B, C.G, K.W, K.Z), FLinearColor(C.G, C.B, K.X, K.Y), MathUtils::Step(C.B, C.G));
176 Объявляет — FLinearColor Q = FMath::Lerp(FLinearColor(P.R, P.G, P.B, C.R), FLinearColor(C.R, P.G, P.B, P.R), MathUtils::Step(P.R, C.R));
177 Объявляет — float D = Q.R - FMath::Min(Q.A, Q.G);
178 Объявляет — float E = 1.0e-10f;
179 Объявляет — FVector3f HSV(FMath::Abs(Q.B + (Q.A - Q.G) / (6.0 * D + E)), D / (Q.R + E), Q.R);
181 Возвращает FLinearColor(HSV.X, HSV.Y, HSV.Z, 1.0f)
```

<a id="sym-822937"></a>

## ColorUtil::HSVTweak

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 184 · function

```
FLinearColor ColorUtil::HSVTweak(FLinearColor C,float H,float S,float V)
```

AST · строки 184–192

```
186 Объявляет — FLinearColor ClrHSV = RGB2HSV(C);
187 Обновляет ClrHSV операцией *= с FLinearColor(H, S, V, 1.0f)
188 Объявляет — FLinearColor Result = HSV2RGB(ClrHSV);
189 Записывает в Result.A значение C.A
191 Возвращает Result
```

<a id="sym-822938"></a>

## ColorUtil::IsColorWhite

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 194 · function

```
bool ColorUtil::IsColorWhite(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::White, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает IsColorNear(Color, FLinearColor::White, IgnoreAlpha)
```

<a id="sym-822939"></a>

## ColorUtil::IsColorGray

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 195 · function

```
bool ColorUtil::IsColorGray(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::Gray, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает IsColorNear(Color, FLinearColor::Gray, IgnoreAlpha)
```

<a id="sym-822940"></a>

## ColorUtil::IsColorRed

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 196 · function

```
bool ColorUtil::IsColorRed(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::Red, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает IsColorNear(Color, FLinearColor::Red, IgnoreAlpha)
```

<a id="sym-822941"></a>

## ColorUtil::IsColorGreen

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 197 · function

```
bool ColorUtil::IsColorGreen(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::Green, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает IsColorNear(Color, FLinearColor::Green, IgnoreAlpha)
```

<a id="sym-822942"></a>

## ColorUtil::IsColorBlue

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 198 · function

```
bool ColorUtil::IsColorBlue(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::Blue, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает IsColorNear(Color, FLinearColor::Blue, IgnoreAlpha)
```

<a id="sym-822943"></a>

## ColorUtil::IsColorYellow

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 199 · function

```
bool ColorUtil::IsColorYellow(const FLinearColor & Color,bool IgnoreAlpha)
```

Возвращает результат IsColorNear с аргументами Color, FLinearColor::Yellow, IgnoreAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает IsColorNear(Color, FLinearColor::Yellow, IgnoreAlpha)
```

<a id="sym-822944"></a>

## ColorUtil::IsColorMagenta

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 200 · function

```
bool ColorUtil::IsColorMagenta(const FLinearColor & Color,bool IgnoreAlpha)
```

AST · строки 200–200

```
200 Возвращает IsColorNear(Color, FLinearColor(1, 0, 1, 1), IgnoreAlpha)
```

<a id="sym-822945"></a>

## ColorUtil::GetColorName

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.cpp, строка 202 · function

```
FString ColorUtil::GetColorName(FLinearColor Color)
```

AST · строки 202–254

```
204 Объявляет — auto HSV = Color.LinearRGBToHSV();
206 Объявляет — FString prefix = "";
207 Объявляет — float h = HSV.R;
208 Объявляет — float s = HSV.G * 100;
209 Объявляет — float v = HSV.B * 100;
211 Если (v < 1)
211   Возвращает "Pitch Black"
212 Если (v < 6)
212   Возвращает "Black"
214 Если (s < 15)
216   Если (v < 30)
216     Возвращает "Dark Gray"
217   Если (v < 54)
217     Возвращает "Gray"
218   Если (v < 80)
218     Возвращает "Bright Gray"
219   Возвращает "White"
222 Если (s < 60)
224   Если (v > 50)
226     Записывает в prefix значение "Pastel "
228   Иначе
228     Если (v < 27)
228       Записывает в prefix значение "Murky "
229     Иначе
229       Записывает в prefix значение "Faded "
233 Иначе
233   Если (v > 80)
233     Записывает в prefix значение "Bright "
234   Иначе
234     Если (v < 40)
234       Записывает в prefix значение "Dark "
236 Если (h < 10)
238   Возвращает prefix + "Red"
240 Если (h < 39)
242   Если (prefix == "Pastel ")
242     Возвращает "Beige"
243   Иначе
243     Если (v < 60 || prefix == "Dark " || prefix == "Murky " || prefix == "Faded ")
243       Возвращает prefix + "Brown"
244     Иначе
244       Возвращает prefix + "Orange"
246 Если (h < 62)
246   Возвращает prefix + "Yellow"
247 Если (h < 160)
247   Возвращает prefix + "Green"
248 Если (h < 217)
248   Возвращает prefix + "Cyan"
249 Если (h < 259)
249   Возвращает prefix + "Blue"
250 Если (h < 284)
250   Возвращает prefix + "Purple"
251 Если (h < 306)
251   Возвращает prefix + "Magenta"
252 Если (h < 333)
252   Возвращает prefix + "Pink"
253 Возвращает prefix + "Red"
```

<a id="sym-822946"></a>

## ColorUtil::DefaultColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 13 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultColor(TextureType Type)
```

[Разбор связанной реализации](symbols-0823.md#sym-822919)

Комментарий исходника

```
Converting from Array to Functions to avoid static fiasco problem with CPP
```

<a id="sym-822947"></a>

## ColorUtil::DefaultDiffuse

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 14 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultDiffuse()
```

[Разбор связанной реализации](symbols-0823.md#sym-822920)

<a id="sym-822948"></a>

## ColorUtil::DefaultSpecular

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 15 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultSpecular()
```

[Разбор связанной реализации](symbols-0823.md#sym-822921)

<a id="sym-822949"></a>

## ColorUtil::DefaultAlbedo

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 16 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultAlbedo()
```

[Разбор связанной реализации](symbols-0823.md#sym-822922)

<a id="sym-822950"></a>

## ColorUtil::DefaultMetalness

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 17 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultMetalness()
```

[Разбор связанной реализации](symbols-0823.md#sym-822923)

<a id="sym-822951"></a>

## ColorUtil::DefaultNormal

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 18 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultNormal()
```

[Разбор связанной реализации](symbols-0823.md#sym-822924)

<a id="sym-822952"></a>

## ColorUtil::DefaultDisplacement

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 19 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultDisplacement()
```

[Разбор связанной реализации](symbols-0823.md#sym-822925)

<a id="sym-822953"></a>

## ColorUtil::DefaultOpacity

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 20 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultOpacity()
```

[Разбор связанной реализации](symbols-0823.md#sym-822926)

<a id="sym-822954"></a>

## ColorUtil::DefaultRoughness

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 21 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultRoughness()
```

[Разбор связанной реализации](symbols-0823.md#sym-822927)

<a id="sym-822955"></a>

## ColorUtil::DefaultAO

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 22 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultAO()
```

[Разбор связанной реализации](symbols-0823.md#sym-822928)

<a id="sym-822956"></a>

## ColorUtil::DefaultCurvature

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 23 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultCurvature()
```

[Разбор связанной реализации](symbols-0823.md#sym-822929)

<a id="sym-822957"></a>

## ColorUtil::DefaultPreview

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 24 · prototype

```
UE_API const FLinearColor ColorUtil::DefaultPreview()
```

[Разбор связанной реализации](symbols-0823.md#sym-822930)

<a id="sym-822958"></a>

## ColorUtil::GetHue

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 26 · prototype

```
UE_API float ColorUtil::GetHue(const FColor & Color)
```

[Разбор связанной реализации](symbols-0823.md#sym-822931)

<a id="sym-822959"></a>

## ColorUtil::GetSquaredDistance

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 27 · prototype

```
UE_API float ColorUtil::GetSquaredDistance(FLinearColor Current,FLinearColor Match)
```

[Разбор связанной реализации](symbols-0823.md#sym-822932)

<a id="sym-822960"></a>

## ColorUtil::GetColorName

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 28 · prototype

```
UE_API FString ColorUtil::GetColorName(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0823.md#sym-822945)

<a id="sym-822961"></a>

## ColorUtil::HSV2RGB

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 30 · prototype

```
UE_API FLinearColor ColorUtil::HSV2RGB(FLinearColor C)
```

[Разбор связанной реализации](symbols-0823.md#sym-822935)

<a id="sym-822962"></a>

## ColorUtil::RGB2HSV

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 31 · prototype

```
UE_API FLinearColor ColorUtil::RGB2HSV(FLinearColor C)
```

[Разбор связанной реализации](symbols-0823.md#sym-822936)

<a id="sym-822963"></a>

## ColorUtil::HSVTweak

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 32 · prototype

```
UE_API FLinearColor ColorUtil::HSVTweak(FLinearColor C,float H,float S,float V)
```

[Разбор связанной реализации](symbols-0823.md#sym-822937)

<a id="sym-822964"></a>

## ColorUtil::IsColorBlack

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 34 · prototype

```
UE_API bool ColorUtil::IsColorBlack(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822933)

<a id="sym-822965"></a>

## ColorUtil::IsColorWhite

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 35 · prototype

```
UE_API bool ColorUtil::IsColorWhite(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822938)

<a id="sym-822966"></a>

## ColorUtil::IsColorGray

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 36 · prototype

```
UE_API bool ColorUtil::IsColorGray(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822939)

<a id="sym-822967"></a>

## ColorUtil::IsColorRed

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 37 · prototype

```
UE_API bool ColorUtil::IsColorRed(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822940)

<a id="sym-822968"></a>

## ColorUtil::IsColorGreen

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 38 · prototype

```
UE_API bool ColorUtil::IsColorGreen(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822941)

<a id="sym-822969"></a>

## ColorUtil::IsColorBlue

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 39 · prototype

```
UE_API bool ColorUtil::IsColorBlue(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822942)

<a id="sym-822970"></a>

## ColorUtil::IsColorYellow

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 40 · prototype

```
UE_API bool ColorUtil::IsColorYellow(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822943)

<a id="sym-822971"></a>

## ColorUtil::IsColorMagenta

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 41 · prototype

```
UE_API bool ColorUtil::IsColorMagenta(const FLinearColor & Color,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822944)

<a id="sym-822972"></a>

## ColorUtil::IsColorNear

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/ColorUtil.h, строка 42 · prototype

```
UE_API bool ColorUtil::IsColorNear(const FLinearColor & Color,const FLinearColor & Ref,bool IgnoreAlpha=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822934)

<a id="sym-822973"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-822974"></a>

## DataUtil::Hash_One

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 15 · function

```
HashType DataUtil::Hash_One(const uint8 * Data,size_t Length,HashType InitialValue,HashType Prime)
```

AST · строки 15–42

```
18 Если (Length > sizeof(HashType))
20   Вызывает check(Length >= sizeof(HashType))
23   Объявляет — size_t IterLength = ((size_t)(Length / sizeof(HashType))) * sizeof(HashType);
25   Объявляет — HashType HashValue = InitialValue;
26   Цикл — for (size_t i = 0; i < IterLength; i += sizeof(HashType))
27     Записывает в HashValue значение MX_HASH_VAL(HashValue, Prime, *((HashType*)(Data + i)))
30   Цикл — for (size_t i = IterLength; i < Length; i++)
31     Записывает в HashValue значение MX_HASH_VAL(HashValue, Prime, (HashType)(*(Data + i)))
33   Возвращает HashValue
35 Иначе
37   Вызывает check(Length <= sizeof(HashType))
38   Объявляет — HashType H = 0;
39   Вызывает memcpy(&H, Data, Length)
40   Возвращает MX_HASH_VAL(InitialValue, Prime, H)
```

<a id="sym-822975"></a>

## DataUtil::Hash_GenericString_Name

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 44 · function

```
HashType DataUtil::Hash_GenericString_Name(const FString & Name,HashType InitialHash,HashType Prime)
```

AST · строки 44–50

```
49 Возвращает ((HashType) FCrc::StrCrc32<TCHAR>(*Name, InitialHash)) << 32
```

<a id="sym-822976"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 52 · function

```
HashType DataUtil::Hash(const uint8 * Data,size_t Length,HashType InitialHash,HashType Prime)
```

AST · строки 52–64

```
54 Объявляет — HashType HashValue;
58 Если (Length <= GMaxChunk * 2 || Length % GMaxChunk != 0)
59   Записывает в HashValue значение Hash_One(Data, Length, InitialHash, Prime)
60 Иначе
61   Записывает в HashValue значение Hash_Chunked(Data, Length, InitialHash, Prime)
63 Возвращает HashValue
```

<a id="sym-822977"></a>

## DataUtil::Hash_Chunked

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 66 · function

```
HashType DataUtil::Hash_Chunked(const uint8 * Data,size_t Length,HashType InitialValue,HashType Prime)
```

AST · строки 66–82

```
69 Объявляет — size_t MaxChunks = Length / DataUtil::GMaxChunk;
70 Вызывает check(MaxChunks > 1)
72 Объявляет — std::vector<HashType> results(MaxChunks);
74 Вызывает ParallelFor(MaxChunks, [&](int32 Index) { HashType HashValue = Hash_One(Data + Index * GMaxChunk, GMaxChunk, InitialValue, Prime); results[Index] = HashValue; })
81 Возвращает Hash_One((const uint8*)&results[0], MaxChunks * sizeof(HashType), InitialValue, Prime)
```

<a id="sym-822978"></a>

## DataUtil::Hash_Chunked::__anond32287880102

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 75 · function

```
DataUtil::Hash_Chunked::__anond32287880102(int32 Index)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [&]
76 Объявляет — HashType HashValue = Hash_One(Data + Index * GMaxChunk, GMaxChunk, InitialValue, Prime);
77 Записывает в results[Index] значение HashValue
```

<a id="sym-822979"></a>

## DataUtil::GetOptimalHashingSize

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 84 · function

```
size_t DataUtil::GetOptimalHashingSize(size_t Size)
```

AST · строки 84–108

```
86 Объявляет — size_t RoundedDataLength = Size;
88 Объявляет — size_t Remainder = RoundedDataLength % sizeof(HashType);
91 Если (Remainder != 0)
93   Записывает в RoundedDataLength значение Size + sizeof(HashType) - Remainder
97 Если (RoundedDataLength > DataUtil::GMaxChunk)
99   Объявляет — size_t ChunkRemainder = RoundedDataLength % DataUtil::GMaxChunk;
101   Если (ChunkRemainder != 0)
103     Записывает в RoundedDataLength значение RoundedDataLength + DataUtil::GMaxChunk - ChunkRemainder
107 Возвращает RoundedDataLength
```

<a id="sym-822980"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 110 · function

```
HashType DataUtil::Hash(const HashTypeVec & SubHashes,HashType InitialValue,HashType Prime)
```

AST · строки 110–120

```
112 Вызывает check(SubHashes.size())
114 Если (SubHashes.size() == 1)
115   Возвращает SubHashes[0]
117 Объявляет — const uint8* Data = (const uint8*)&SubHashes[0];
118 Объявляет — size_t Length = SubHashes.size() * sizeof(HashType);
119 Возвращает Hash_One(Data, Length, InitialValue, Prime)
```

<a id="sym-822981"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 122 · function

```
HashType DataUtil::Hash(const CHashPtrVec & InSubHashes,HashType InitialValue,HashType Prime)
```

AST · строки 122–130

```
124 Объявляет — HashTypeVec SubHashes(InSubHashes.size());
126 Цикл — for (size_t HashIndex = 0; HashIndex < InSubHashes.size(); HashIndex++)
127   Записывает в SubHashes[HashIndex] значение InSubHashes[HashIndex]->Value()
129 Возвращает Hash(SubHashes, InitialValue, Prime)
```

<a id="sym-822982"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 133 · function

```
CHash::CHash(HashType Value,bool bInIsFinal)
```

AST · строки 133–139

```
133 Инициализирует — : bIsFinal(bInIsFinal), Timestamp(FDateTime::Now())
135 Если (!bIsFinal)
136   Записывает в TempHashValue значение std::make_shared<CHash>(Value, true)
137 Иначе
138   Записывает в HashValue значение Value
```

<a id="sym-822983"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 141 · function

```
CHash::CHash(const CHashPtrVec & Sources)
```

AST · строки 141–172

```
141 Инициализирует — : Timestamp(FDateTime::Now())
143 Вызывает check(Sources.size() > 0)
144 Записывает в bIsFinal значение true
146 Объявляет — HashTypeVec HashValues(Sources.size());
148 Цикл — for (size_t si = 0; si < Sources.size(); si++)
150   Записывает в HashValues[si] значение Sources[si]->Value()
151   Обновляет bIsFinal операцией &= с Sources[si]->IsFinal()
154 Объявляет — HashType FinalHash = DataUtil::Hash(HashValues);
156 Если (!bIsFinal)
163   Записывает в TempHashValue значение std::make_shared<CHash>(FinalHash, true)
164   Записывает в TempHashValue->HashSources значение Sources
165   Записывает в TempHashValue->bIsFinal значение false
167 Иначе
169   Записывает в HashSources значение Sources
170   Записывает в HashValue значение FinalHash
```

<a id="sym-822984"></a>

## CHash::ConstructFromSources

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 174 · function

```
CHashPtr CHash::ConstructFromSources(const CHashPtrVec & Sources)
```

AST · строки 174–185

```
176 Объявляет — CHashPtr HashValue = CHashPtr(new CHash(Sources));
178 Если (HashValue->TempHashValue)
180   Перебор — for (CHashPtr source : HashValue->TempHashValue->HashSources)
181     Вызывает source->AddLink(HashValue)
184 Возвращает HashValue
```

<a id="sym-822985"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 187 · function

```
CHash::CHash(CHashPtr Temp)
```

AST · строки 187–193

```
188 Инициализирует — : bIsFinal(false) , TempHashValue(!Temp->IsTemp() ? Temp : Temp->TempHashValue) , Timestamp(Util::Time())
192 Вызывает check(TempHashValue->HashValue != DataUtil::GNullHash)
```

<a id="sym-822986"></a>

## CHash::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 195 · function

```
bool CHash::operator ==(const CHash & RHS) const
```

AST · строки 195–198

```
197 Возвращает Value() == RHS.Value()
```

<a id="sym-822987"></a>

## CHash::CheckLinkCycles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 200 · function

```
void CHash::CheckLinkCycles(std::unordered_set<CHashPtr> & Chain)
```

AST · строки 200–213

```
202 Перебор — for (CHashPtrW link_ : Linked)
204   Объявляет — CHashPtr Link = link_.lock();
206   Если (Link)
208     Вызывает check(Chain.find(Link) == Chain.end())
209     Вызывает Chain.insert(Link)
210     Вызывает Link->CheckLinkCycles(Chain)
```

<a id="sym-822988"></a>

## CHash::AddLink

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 215 · function

```
void CHash::AddLink(CHashPtrW Link)
```

AST · строки 215–229

```
219 Если (IsFinal())
220   Завершает вызов без значения
222 Перебор — for (auto Iter : Linked)
224   Если (Iter.lock() == Link.lock())
225     Завершает вызов без значения
228 Вызывает Linked.push_back(Link)
```

<a id="sym-822989"></a>

## CHash::TryFinalise

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 231 · function

```
bool CHash::TryFinalise(HashType FinalHash,bool UpdateBlobber)
```

AST · строки 231–342

```
233 Если (TextureGraphEngine::IsDestroying())
234   Возвращает false
236 Вызывает check(IsInGameThread())
238 Если (TempHashValue != nullptr)
241   Вызывает check(HashValue == DataUtil::GNullHash)
244   Объявляет — HashType OldHash = TempHashValue->HashValue;
245   Записывает в IntermediateHashes значение TempHashValue->GetIntermediateHashes()
247   Объявляет — bool bDidUpdate = TempHashValue->TryFinalise(FinalHash, false);
249   Если (bDidUpdate)
251     Если (TempHashValue->IsFinal())
253       Записывает в bIsFinal значение true
254       Записывает в HashValue значение TempHashValue->HashValue
256       Вызывает UpdateLinks()
259     Если (HashValue != DataUtil::GNullHash && OldHash != HashValue && UpdateBlobber)
261       Объявляет — CHashPtr ThisHash = shared_from_this();
263       Вызывает IntermediateHashes.push_back(OldHash)
266       Перебор — for (HashType IntermediateHash : IntermediateHashes)
267         Вызывает TextureGraphEngine::GetBlobber()->UpdateHash(IntermediateHash, ThisHash)
270     Возвращает true
273   Возвращает bDidUpdate
277 Объявляет — bool bShouldUpdate = false;
278 Объявляет — bool bDidUpdate = false;
279 Объявляет — HashType CurrentHash = HashValue;
280 Объявляет — bool bIsTemp = IsTemp();
282 Если (!HashSources.empty())
284   Объявляет — HashTypeVec Sources(HashSources.size());
285   Объявляет — bool bIsFinalHash = true;
287   Цикл — for (size_t HashIndex = 0; HashIndex < HashSources.size(); HashIndex++)
290     Обновляет bIsFinalHash операцией &= с HashSources[HashIndex]->IsFinal()
291     Записывает в Sources[HashIndex] значение HashSources[HashIndex]->Value()
293     Если (HashSources[HashIndex]->GetTimestamp() > Timestamp)
294       Записывает в bShouldUpdate значение true
297   Если (bShouldUpdate || (bIsFinalHash != bIsFinal))
300     Объявляет — HashType OldHash = HashValue;
302     Если (FinalHash != 0)
303       Записывает в HashValue значение FinalHash
304     Иначе
305       Записывает в HashValue значение DataUtil::Hash(Sources)
307     Если (OldHash != HashValue && UpdateBlobber)
310       Вызывает TextureGraphEngine::GetBlobber()->UpdateHash(OldHash, shared_from_this())
313     Записывает в bDidUpdate значение true
314     Записывает в Timestamp значение FDateTime::Now()
316     Если (bIsFinalHash)
318       Записывает в bIsFinal значение true
319       Записывает в TempHashValue значение nullptr
323 Иначе
325   Записывает в bIsFinal значение true
326   Записывает в TempHashValue значение nullptr
330   Записывает в bShouldUpdate значение true
333 Если (bDidUpdate)
335   Если (!bIsTemp && CurrentHash != HashValue)
336     Вызывает IntermediateHashes.push_back(CurrentHash)
338   Вызывает UpdateLinks()
341 Возвращает bDidUpdate
```

<a id="sym-822990"></a>

## CHash::UpdateLinks

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 344 · function

```
void CHash::UpdateLinks()
```

AST · строки 344–371

```
346 Если (TextureGraphEngine::IsDestroying())
347   Завершает вызов без значения
349 Если (Linked.empty())
350   Завершает вызов без значения
352 Вызывает check(IsInGameThread())
354 Объявляет — auto ThisHash = shared_from_this();
356 Перебор — for (CHashPtrW& Iter : Linked)
358   Объявляет — CHashPtr Link = Iter.lock();
360   Если (Link)
363     Вызывает Link->HandleLinkUpdated(ThisHash)
369 Если (IsFinal())
370   Вызывает Linked.clear()
```

<a id="sym-822991"></a>

## CHash::GetIntermediateHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 373 · function

```
HashTypeVec CHash::GetIntermediateHashes() const
```

AST · строки 373–382

```
375 Если (!TempHashValue)
376   Возвращает IntermediateHashes
378 Объявляет — HashTypeVec CombinedIntermediateHashes = IntermediateHashes;
379 Вызывает CombinedIntermediateHashes.insert(CombinedIntermediateHashes.end(), TempHashValue->IntermediateHashes.begin(), TempHashValue->IntermediateHashes.end())
381 Возвращает CombinedIntermediateHashes
```

<a id="sym-822992"></a>

## CHash::UpdateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 384 · function

```
CHashPtr CHash::UpdateHash(CHashPtr NewHash,CHashPtr PrevHash)
```

AST · строки 384–419

```
386 Если (PrevHash)
388   Вызывает check(NewHash != PrevHash)
390   Объявляет — HashType PrevHashValue = PrevHash->Value();
391   Записывает в NewHash->IntermediateHashes значение PrevHash->GetIntermediateHashes()
392   Вызывает NewHash->IntermediateHashes.push_back(PrevHashValue)
395   Записывает в NewHash->Linked значение PrevHash->Linked
396   Если (PrevHash->TempHashValue && !PrevHash->TempHashValue->Linked.empty())
397     Вызывает NewHash->Linked.insert(NewHash->Linked.end(), PrevHash->TempHashValue->Linked.begin(), PrevHash->TempHashValue->Linked.end())
399   Записывает в NewHash->HashSources значение PrevHash->Sources()
404   Записывает в PrevHash->TempHashValue значение nullptr
405   Записывает в PrevHash->bIsFinal значение true
406   Записывает в PrevHash->HashValue значение NewHash->HashValue
407   Записывает в PrevHash->Timestamp значение NewHash->Timestamp
409   Если (PrevHashValue != PrevHash->Value() && !TextureGraphEngine::IsDestroying() && TextureGraphEngine::GetBlobber())
411     Перебор — for (HashType IntermediateHash : NewHash->IntermediateHashes)
412       Вызывает TextureGraphEngine::GetBlobber()->UpdateHash(IntermediateHash, NewHash)
414     Вызывает NewHash->UpdateLinks()
418 Возвращает NewHash
```

<a id="sym-822993"></a>

## CHash::HandleLinkUpdated

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.cpp, строка 421 · function

```
void CHash::HandleLinkUpdated(CHashPtr LinkUpdated)
```

AST · строки 421–431

```
425 Если (IsFinal())
426   Завершает вызов без значения
430 Вызывает TryFinalise()
```

<a id="sym-822994"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
struct HashType
{
uint64							HashValue;			/// The actual HashValue Value
};
```

<a id="sym-822995"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 42 · prototype

```
HashType DataUtil::Hash(const uint8 * data,size_t Length,HashType InitialHash=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822976)

Комментарий исходника

```
Calculate HashValue for one chunk of data
```

<a id="sym-822996"></a>

## DataUtil::Hash_GenericString_Name

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 43 · prototype

```
HashType DataUtil::Hash_GenericString_Name(const FString & Name,HashType InitialHash=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822975)

<a id="sym-822997"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 44 · prototype

```
HashType DataUtil::Hash(const HashTypeVec & SubHashes,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822980)

<a id="sym-822998"></a>

## DataUtil::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 45 · prototype

```
HashType DataUtil::Hash(const CHashPtrVec & InSubHashes,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822981)

<a id="sym-822999"></a>

## DataUtil::Hash_One

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 48 · prototype

```
HashType DataUtil::Hash_One(const uint8 * Data,size_t Length,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822974)

Комментарий исходника

```
Automatically decide whether to chunk the HashValue or not
```

<a id="sym-823000"></a>

## DataUtil::Hash_Chunked

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 49 · prototype

```
HashType DataUtil::Hash_Chunked(const uint8 * data,size_t Length,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

[Разбор связанной реализации](symbols-0823.md#sym-822977)

