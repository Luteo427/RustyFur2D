# Записи 580001–581000

[По модулям](README.md) · [Предыдущий том](symbols-0580.md) · [Следующий том](symbols-0582.md)

<a id="sym-580001"></a>

## PCG::FPCGAccessorBuffer::SetupAndAllocate

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 61 · prototype

```
void PCG::FPCGAccessorBuffer::SetupAndAllocate(int32 Count,const FPCGMetadataAttributeDesc & InType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570104)

<a id="sym-580002"></a>

## PCG::FPCGAccessorBuffer::Reset

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 62 · prototype

```
void PCG::FPCGAccessorBuffer::Reset(int32 Slack=0)
```

[Разбор связанной реализации](symbols-0571.md#sym-570093)

<a id="sym-580003"></a>

## PCG::FPCGAccessorBuffer::GetOwnedMemoryPtr

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 64 · prototype

```
void * PCG::FPCGAccessorBuffer::GetOwnedMemoryPtr()
```

[Разбор связанной реализации](symbols-0571.md#sym-570094)

<a id="sym-580004"></a>

## PCG::FPCGAccessorBuffer::Num

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 65 · prototype

```
int32 PCG::FPCGAccessorBuffer::Num() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570095)

<a id="sym-580005"></a>

## PCG::FPCGAccessorBuffer::IsOwningMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 66 · prototype

```
bool PCG::FPCGAccessorBuffer::IsOwningMemory() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570096)

<a id="sym-580006"></a>

## PCG::FPCGAccessorBuffer::GetUnderlyingDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 67 · prototype

```
const FPCGMetadataAttributeDesc & PCG::FPCGAccessorBuffer::GetUnderlyingDesc() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570097)

<a id="sym-580007"></a>

## PCG::FPCGAccessorBuffer::CopyFromPointers

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 70 · prototype

```
bool PCG::FPCGAccessorBuffer::CopyFromPointers(TConstArrayView<const void * > InValuesPtr,const FPCGMetadataAttributeDesc & InType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570098)

Комментарий исходника

```
Copy the values passed as pointer, interpreted as the underlying type. InValuesPtr must be of the type passed as parameter. Buffer will be allocated if needed.
```

<a id="sym-580008"></a>

## PCG::FPCGAccessorBuffer::MoveMemoryTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 73 · prototype

```
void PCG::FPCGAccessorBuffer::MoveMemoryTo(FScriptArray & Other,const FPCGMetadataAttributeDesc & InType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570099)

Комментарий исходника

```
Will move our own memory to the Other array helper of a given type. Only works if the type matches perfectly.
```

<a id="sym-580009"></a>

## PCG::FPCGAccessorBuffer::SetupFromKnownType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 76 · function

```
void PCG::FPCGAccessorBuffer::SetupFromKnownType()
```

AST · строки 76–95

```
78 Вызывает ResetInternals()
80 Записывает в Internals.UnderlyingDesc значение PCG::Private::GetDefaultAttributeDesc<T>()
81 Записывает в Internals.ElementSize значение sizeof(T)
82 Записывает в Internals.AlignmentSize значение alignof(T)
83 Если (!std::is_trivially_constructible_v<T>)
85   Записывает в Internals.ConstructFunc значение &ConstructRange<T>
87 Если (!std::is_trivially_destructible_v<T>)
89   Записывает в Internals.DestructFunc значение &DestructRange<T>
91 Если (!std::is_trivially_copyable_v<T>)
93   Записывает в Internals.CopyFunc значение &CopyRange<T>
```

<a id="sym-580010"></a>

## PCG::FPCGAccessorBuffer::MoveMemoryTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 103 · prototype

```
void PCG::FPCGAccessorBuffer::MoveMemoryTo(FScriptArray & Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570100)

Комментарий исходника

```
Will move our own memory to the Other array.
```

<a id="sym-580011"></a>

## PCG::FPCGAccessorBuffer::CopyMemoryTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 106 · prototype

```
void PCG::FPCGAccessorBuffer::CopyMemoryTo(FScriptArray & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570101)

Комментарий исходника

```
Will copy our own memory to the Other array.
```

<a id="sym-580012"></a>

## PCG::FPCGAccessorBuffer::Allocate

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 108 · prototype

```
void PCG::FPCGAccessorBuffer::Allocate(int32 Count)
```

[Разбор связанной реализации](symbols-0571.md#sym-570102)

<a id="sym-580013"></a>

## PCG::FPCGAccessorBuffer::ResetInternals

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 110 · prototype

```
void PCG::FPCGAccessorBuffer::ResetInternals()
```

[Разбор связанной реализации](symbols-0571.md#sym-570103)

<a id="sym-580014"></a>

## PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 149 · function

```
PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper()
```

AST · строки 149–152

```
151 Вызывает OwnMemory.SetupFromKnownType<T>()
```

<a id="sym-580015"></a>

## PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 154 · function

```
PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper(const TPCGArrayAccessorWrapper & Other)
```

AST · строки 154–165

```
156 Если (Other.IsOwningMemory())
158   Записывает в OwnMemory значение Other.OwnMemory
159   Вызывает SetupViewOnMemory()
161 Иначе
163   Записывает в View значение Other.View
```

<a id="sym-580016"></a>

## PCG::TPCGArrayAccessorWrapper::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 167 · function

```
TPCGArrayAccessorWrapper & PCG::TPCGArrayAccessorWrapper::operator =(const TPCGArrayAccessorWrapper & Other)
```

Границы Ctags · строки 167–187

```
169 Если (this == &Other)
172   Возвращает *this
175 Если (Other.IsOwningMemory())
177   Записывает в OwnMemory значение Other.OwnMemory
178   Вызывает SetupViewOnMemory()
180 Иначе
182   Вызывает OwnMemory.Reset()
183   Записывает в View значение Other.View
186 Возвращает *this
```

<a id="sym-580017"></a>

## PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 189 · function

```
PCG::TPCGArrayAccessorWrapper::TPCGArrayAccessorWrapper(TPCGArrayAccessorWrapper && Other)
```

AST · строки 189–203

```
191 Если (Other.IsOwningMemory())
193   Записывает в OwnMemory значение MoveTemp(Other.OwnMemory)
194   Вызывает SetupViewOnMemory()
196 Иначе
198   Записывает в View значение Other.View
201 Вызывает Other.OwnMemory.Reset()
202 Записывает в Other.View значение TConstArrayView<T>{}
```

<a id="sym-580018"></a>

## PCG::TPCGArrayAccessorWrapper::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 205 · function

```
TPCGArrayAccessorWrapper & PCG::TPCGArrayAccessorWrapper::operator =(TPCGArrayAccessorWrapper && Other)
```

Границы Ctags · строки 205–228

```
207 Если (this == &Other)
210   Возвращает *this
213 Если (Other.IsOwningMemory())
215   Записывает в OwnMemory значение MoveTemp(Other.OwnMemory)
216   Вызывает SetupViewOnMemory()
218 Иначе
220   Вызывает OwnMemory.Reset()
221   Записывает в View значение Other.View
224 Вызывает Other.OwnMemory.Reset()
225 Записывает в Other.View значение TConstArrayView<T>{}
227 Возвращает *this
```

<a id="sym-580019"></a>

## PCG::TPCGArrayAccessorWrapper::AllocateOwnMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 230 · function

```
TArrayView<T> PCG::TPCGArrayAccessorWrapper::AllocateOwnMemory(int32 Num)
```

AST · строки 230–244

```
232 Если (Num == 0)
234   Вызывает OwnMemory.Reset()
235   Записывает в View значение TConstArrayView<T>{}
236   Возвращает TArrayView<T>{}
238 Иначе
240   Вызывает OwnMemory.Allocate(Num)
241   Вызывает SetupViewOnMemory()
242   Возвращает MakeArrayView(static_cast<T*>(OwnMemory.GetOwnedMemoryPtr()), OwnMemory.Num())
```

<a id="sym-580020"></a>

## PCG::TPCGArrayAccessorWrapper::IsOwningMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 246 · function

```
bool PCG::TPCGArrayAccessorWrapper::IsOwningMemory() const
```

Возвращает результат OwnMemory.IsOwningMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает OwnMemory.IsOwningMemory()
```

<a id="sym-580021"></a>

## PCG::TPCGArrayAccessorWrapper::StealMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 251 · function

```
TArray<T> PCG::TPCGArrayAccessorWrapper::StealMemory()
```

AST · строки 251–257

```
253 Записывает в View значение TConstArrayView<T>{}
254 Объявляет — TArray<T> Result;
255 Вызывает OwnMemory.MoveMemoryTo(reinterpret_cast<FScriptArray&>(Result))
256 Возвращает Result
```

<a id="sym-580022"></a>

## PCG::TPCGArrayAccessorWrapper::GetView

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 260 · function

```
TConstArrayView<T> PCG::TPCGArrayAccessorWrapper::GetView() const
```

AST · строки 260–260

```
260 Возвращает View
```

<a id="sym-580023"></a>

## PCG::TPCGArrayAccessorWrapper::SetupView

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 263 · function

```
void PCG::TPCGArrayAccessorWrapper::SetupView(TConstArrayView<T> InView)
```

AST · строки 263–267

```
265 Записывает в View значение InView
266 Вызывает OwnMemory.Reset()
```

<a id="sym-580024"></a>

## PCG::TPCGArrayAccessorWrapper::SetupViewOnMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 270 · function

```
void PCG::TPCGArrayAccessorWrapper::SetupViewOnMemory()
```

AST · строки 270–273

```
272 Записывает в View значение MakeConstArrayView(static_cast<const T*>(OwnMemory.GetOwnedMemoryPtr()), OwnMemory.Num())
```

<a id="sym-580025"></a>

## PCG::TScriptSetWrapper::TScriptSetWrapper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 295 · function

```
PCG::TScriptSetWrapper::TScriptSetWrapper()
```

AST · строки 295–297

```
296 Инициализирует — : Helper(&Dummy, nullptr, FScriptSet::GetScriptLayout(0, 1))
297 Пустое тело функции.
```

<a id="sym-580026"></a>

## PCG::TScriptSetWrapper::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 299 · function

```
bool PCG::TScriptSetWrapper::IsValid() const
```

Результат определяет оператор != для левого операнда Helper.Set и правого операнда nullptr.

AST · строки 299–299

```
299 Возвращает Helper.Set != nullptr
```

<a id="sym-580027"></a>

## PCG::TScriptSetWrapper::GetHelper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 301 · function

```
const FScriptSetHelper * PCG::TScriptSetWrapper::GetHelper() const
```

AST · строки 301–301

```
301 Возвращает IsValid() ? &Helper : nullptr
```

<a id="sym-580028"></a>

## PCG::TScriptSetWrapper::Contains

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 303 · function

```
bool PCG::TScriptSetWrapper::Contains(const T & Value) const
```

AST · строки 303–306

```
305 Возвращает IsValid() && Helper.FindElementIndexFromHash(&Value) != INDEX_NONE
```

<a id="sym-580029"></a>

## PCG::TScriptSetWrapper::Num

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 308 · function

```
int32 PCG::TScriptSetWrapper::Num() const
```

AST · строки 308–308

```
308 Возвращает IsValid() ? Helper.Num() : 0
```

<a id="sym-580030"></a>

## PCG::TScriptSetWrapper::Intersection

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 310 · function

```
TSet<T> PCG::TScriptSetWrapper::Intersection(const TSet<T> & Other) const
```

AST · строки 310–327

```
312 Если (!IsValid())
314   Возвращает {}
317 Объявляет — TSet<T> Result;
318 Перебор — for (const T& Value : Other)
320   Если (Helper.FindElementIndexFromHash(&Value) != INDEX_NONE)
322     Вызывает Result.Add(Value)
326 Возвращает Result
```

<a id="sym-580031"></a>

## PCG::TScriptSetWrapper::Union

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 329 · function

```
TSet<T> PCG::TScriptSetWrapper::Union(const TSet<T> & Other) const
```

AST · строки 329–341

```
331 Если (!IsValid())
333   Возвращает Other
336 Объявляет — TSet<T> Result = Other;
337 Вызывает Result.Reserve(Other.Num() + Num())
338 Вызывает ForEach([&Result](const T& Value) { Result.Add(Value); })
340 Возвращает Result
```

<a id="sym-580032"></a>

## PCG::TScriptSetWrapper::Union::__anon25be812f0102

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 338 · function

```
PCG::TScriptSetWrapper::Union::__anon25be812f0102(const T& Value)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [&Result]
338 Вызывает Result.Add(Value)
```

<a id="sym-580033"></a>

## PCG::TScriptSetWrapper::operator TSet<T>

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 343 · function

```
PCG::TScriptSetWrapper::operator TSet<T>() const
```

Возвращает результат Union с аргументами TSet<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 343–346

```
345 Возвращает Union(TSet<T>{})
```

<a id="sym-580034"></a>

## PCG::TScriptSetWrapper::ForEach

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 349 · function

```
void PCG::TScriptSetWrapper::ForEach(FuncType && Func) const
```

AST · строки 349–360

```
351 Если (!IsValid())
353   Завершает вызов без значения
356 Цикл — for (FScriptSetHelper::FIterator It = Helper.CreateIterator(); It; ++It)
358   Вызывает Func(*reinterpret_cast<const T*>(Helper.GetElementPtr(It)))
```

<a id="sym-580035"></a>

## PCG::TScriptMapWrapper::TScriptMapWrapper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 384 · function

```
PCG::TScriptMapWrapper::TScriptMapWrapper()
```

AST · строки 384–386

```
385 Инициализирует — : Helper(&Dummy, &Dummy, nullptr, FScriptMap::GetScriptLayout(0, 1, 0, 1), EMapPropertyFlags::None)
386 Пустое тело функции.
```

<a id="sym-580036"></a>

## PCG::TScriptMapWrapper::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 388 · function

```
bool PCG::TScriptMapWrapper::IsValid() const
```

Результат определяет оператор != для левого операнда Helper.HeapMap и правого операнда nullptr.

AST · строки 388–388

```
388 Возвращает Helper.HeapMap != nullptr
```

<a id="sym-580037"></a>

## PCG::TScriptMapWrapper::GetHelper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 390 · function

```
const FScriptSetHelper * PCG::TScriptMapWrapper::GetHelper() const
```

AST · строки 390–390

```
390 Возвращает IsValid() ? &Helper : nullptr
```

<a id="sym-580038"></a>

## PCG::TScriptMapWrapper::Contains

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 392 · function

```
bool PCG::TScriptMapWrapper::Contains(const KeyType & Key) const
```

AST · строки 392–395

```
394 Возвращает IsValid() && Helper.FindMapIndexWithKey(&Key) != INDEX_NONE
```

<a id="sym-580039"></a>

## PCG::TScriptMapWrapper::Find

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 397 · function

```
const ValueType * PCG::TScriptMapWrapper::Find(const KeyType & Key) const
```

AST · строки 397–411

```
399 Если (!IsValid())
401   Возвращает nullptr
404 Объявляет — const int32 Index = Helper.FindMapIndexWithKey(&Key);
405 Если (Index == INDEX_NONE)
407   Возвращает nullptr
410 Возвращает reinterpret_cast<const ValueType*>(const_cast<FScriptMapHelper&>(Helper).GetValuePtr(Index))
```

<a id="sym-580040"></a>

## PCG::TScriptMapWrapper::operator []

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 413 · function

```
const ValueType & PCG::TScriptMapWrapper::operator [](const KeyType & Key) const
```

Границы Ctags · строки 413–418

```
415 Объявляет — const ValueType* ValuePtr = Find(Key);
416 Вызывает check(ValuePtr)
417 Возвращает *ValuePtr
```

<a id="sym-580041"></a>

## PCG::TScriptMapWrapper::Num

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 420 · function

```
int32 PCG::TScriptMapWrapper::Num() const
```

AST · строки 420–420

```
420 Возвращает IsValid() ? Helper.Num() : 0
```

<a id="sym-580042"></a>

## PCG::TScriptMapWrapper::operator TMap<KeyType,ValueType>

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 422 · function

```
PCG::TScriptMapWrapper::operator TMap<KeyType,ValueType>() const
```

Границы Ctags · строки 422–434

```
424 Если (!IsValid())
426   Возвращает {}
429 Объявляет — TMap<KeyType, ValueType> Result;
430 Вызывает Result.Reserve(Helper.Num())
431 Вызывает ForEach([&Result](const KeyType& Key, const ValueType& Value) { Result.Emplace(Key, Value); })
433 Возвращает Result
```

<a id="sym-580043"></a>

## PCG::TScriptMapWrapper::operator TMap<KeyType,ValueType>::__anon25be812f0202

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 431 · function

```
PCG::TScriptMapWrapper::operator TMap<KeyType,ValueType>::__anon25be812f0202(const KeyType& Key, const ValueType& Value)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [&Result]
431 Вызывает Result.Emplace(Key, Value)
```

<a id="sym-580044"></a>

## PCG::TScriptMapWrapper::ForEach

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 437 · function

```
void PCG::TScriptMapWrapper::ForEach(FuncType && Func) const
```

AST · строки 437–448

```
439 Если (!IsValid())
441   Завершает вызов без значения
444 Цикл — for (FScriptMapHelper::FIterator It = Helper.CreateIterator(); It; ++It)
446   Вызывает Func(*reinterpret_cast<const KeyType*>(Helper.GetKeyPtr(It)), *reinterpret_cast<const ValueType*>(Helper.GetValuePtr(It)))
```

<a id="sym-580045"></a>

## FPCGMetadataDomainInitializeParams::FPCGMetadataDomainInitializeParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 20 · function

```
FPCGMetadataDomainInitializeParams::FPCGMetadataDomainInitializeParams(const FPCGMetadataDomain * InParent,const TSet<FName> * InFilteredAttributes=nullptr)
```

AST · строки 20–27

```
21 Инициализирует — : Parent(InParent)
23 Если (InFilteredAttributes)
25   Записывает в FilteredAttributes значение *InFilteredAttributes
```

<a id="sym-580046"></a>

## FPCGMetadataDomain::FPCGMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 50 · prototype

```
UE_API FPCGMetadataDomain::FPCGMetadataDomain(UPCGMetadata * InTopMetadata,FPCGMetadataDomainID InMetadataDomainID)
```

[Разбор связанной реализации](symbols-0571.md#sym-570120)

<a id="sym-580047"></a>

## FPCGMetadataDomain::~FPCGMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 51 · prototype

```
UE_API FPCGMetadataDomain::~FPCGMetadataDomain()
```

[Разбор связанной реализации](symbols-0571.md#sym-570121)

<a id="sym-580048"></a>

## FPCGMetadataDomain::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 53 · prototype

```
UE_API void FPCGMetadataDomain::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0571.md#sym-570115)

<a id="sym-580049"></a>

## FPCGMetadataDomain::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 54 · prototype

```
UE_API void FPCGMetadataDomain::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570116)

<a id="sym-580050"></a>

## FPCGMetadataDomain::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 57 · prototype

```
UE_API void FPCGMetadataDomain::Initialize(const FPCGMetadataDomain * InParent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570122)

Комментарий исходника

```
Initializes the sub metadata from a parent sub metadata, if any (can be null). Copies attributes and values.
```

<a id="sym-580051"></a>

## FPCGMetadataDomain::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 60 · prototype

```
UE_API void FPCGMetadataDomain::Initialize(const FPCGMetadataDomainInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570123)

Комментарий исходника

```
Initializes the sub metadata from a parent sub metadata. Copies attributes and values.
```

<a id="sym-580052"></a>

## FPCGMetadataDomain::InitializeAsCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 63 · prototype

```
UE_API void FPCGMetadataDomain::InitializeAsCopy(const FPCGMetadataDomain * InMetadataToCopy)
```

[Разбор связанной реализации](symbols-0571.md#sym-570124)

Комментарий исходника

```
Initializes the sub metadata from a parent sub metadata by copying all attributes to it.
```

<a id="sym-580053"></a>

## FPCGMetadataDomain::InitializeAsCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 66 · prototype

```
UE_API void FPCGMetadataDomain::InitializeAsCopy(const FPCGMetadataDomainInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570125)

Комментарий исходника

```
Initializes the metadata from a parent metadata by copy filtered attributes only to it
```

<a id="sym-580054"></a>

## FPCGMetadataDomain::AddAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 69 · prototype

```
UE_API bool FPCGMetadataDomain::AddAttributes(const FPCGMetadataDomain * InOther)
```

[Разбор связанной реализации](symbols-0571.md#sym-570126)

Комментарий исходника

```
Creates missing attributes from another metadata if they are not currently present - note that this does not copy values
```

<a id="sym-580055"></a>

## FPCGMetadataDomain::AddAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 72 · prototype

```
UE_API bool FPCGMetadataDomain::AddAttributes(const FPCGMetadataDomainInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570127)

Комментарий исходника

```
Creates missing attributes from another metadata if they are not currently present - note that this does not copy values.
```

<a id="sym-580056"></a>

## FPCGMetadataDomain::AddAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 75 · prototype

```
UE_API bool FPCGMetadataDomain::AddAttribute(const FPCGMetadataDomain * InOther,FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570128)

Комментарий исходника

```
Creates missing attribute from another metadata if it is not currently present - note that this does not copy values
```

<a id="sym-580057"></a>

## FPCGMetadataDomain::CopyAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 78 · prototype

```
UE_API void FPCGMetadataDomain::CopyAttributes(const FPCGMetadataDomain * InOther)
```

[Разбор связанной реализации](symbols-0571.md#sym-570129)

Комментарий исходника

```
Copies attributes from another metadata, including entries & values. Warning: this is intended when dealing with the same data set
```

<a id="sym-580058"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 81 · prototype

```
UE_API void FPCGMetadataDomain::CopyAttribute(const FPCGMetadataDomain * InOther,FName AttributeToCopy,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570130)

Комментарий исходника

```
Copies an attribute from another metadata, including entries & values. Warning: this is intended when dealing with the same data set
```

<a id="sym-580059"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 84 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::CopyAttribute(const FPCGMetadataAttributeBase * OriginalAttribute,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

[Разбор связанной реализации](symbols-0571.md#sym-570156)

Комментарий исходника

```
Copies another attribute, with options to keep its parent and copy entries/values
```

<a id="sym-580060"></a>

## FPCGMetadataDomain::GetParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 87 · function

```
const FPCGMetadataDomain * FPCGMetadataDomain::GetParent() const
```

AST · строки 87–87

```
87 Возвращает Parent
```

<a id="sym-580061"></a>

## FPCGMetadataDomain::GetRoot

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 88 · prototype

```
UE_API const FPCGMetadataDomain * FPCGMetadataDomain::GetRoot() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570131)

<a id="sym-580062"></a>

## FPCGMetadataDomain::GetTopMetadata

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 89 · function

```
const UPCGMetadata * FPCGMetadataDomain::GetTopMetadata() const
```

AST · строки 89–89

```
89 Возвращает TopMetadata
```

<a id="sym-580063"></a>

## FPCGMetadataDomain::HasParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 90 · prototype

```
UE_API bool FPCGMetadataDomain::HasParent(const FPCGMetadataDomain * InTentativeParent) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570132)

<a id="sym-580064"></a>

## FPCGMetadataDomain::FlattenImpl

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 93 · prototype

```
UE_API void FPCGMetadataDomain::FlattenImpl()
```

[Разбор связанной реализации](symbols-0571.md#sym-570133)

Комментарий исходника

```
Unparents current metadata by flattening the attributes (values, entries, etc.)
```

<a id="sym-580065"></a>

## FPCGMetadataDomain::FlattenAndCompress

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 96 · prototype

```
UE_API bool FPCGMetadataDomain::FlattenAndCompress(const TArrayView<const PCGMetadataEntryKey> & InEntryKeysToKeep)
```

[Разбор связанной реализации](symbols-0571.md#sym-570134)

Комментарий исходника

```
Unparents current metadata, flatten attribute and only keep the entries specified. Return true if something has changed and keys needs be updated.
```

<a id="sym-580066"></a>

## FPCGMetadataDomain::CreateAttributeFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 104 · prototype

```
UE_API bool FPCGMetadataDomain::CreateAttributeFromProperty(FName AttributeName,const UObject * Object,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0571.md#sym-570150)

Комментарий исходника

```
Creates an attribute given a property.
@param AttributeName: Target attribute to create
@param Object: Object to get the property value from
@param Property: The property to set from
@returns true if the attribute creation succeeded
```

<a id="sym-580067"></a>

## FPCGMetadataDomain::CreateAttributeFromDataProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 112 · prototype

```
UE_API bool FPCGMetadataDomain::CreateAttributeFromDataProperty(FName AttributeName,const void * Data,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0571.md#sym-570151)

Комментарий исходника

```
Creates an attribute given a property.
@param AttributeName: Target attribute to create
@param Data: Data pointer to get the property value from
@param Property: The property to set from
@returns true if the attribute creation succeeded
```

<a id="sym-580068"></a>

## FPCGMetadataDomain::SetAttributeFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 122 · prototype

```
UE_API bool FPCGMetadataDomain::SetAttributeFromProperty(FName AttributeName,PCGMetadataEntryKey & EntryKey,const UObject * Object,const FProperty * Property,bool bCreate)
```

[Разбор связанной реализации](symbols-0571.md#sym-570152)

Комментарий исходника

```
Set an attribute given a property and its value.
@param AttributeName: Target attribute to set the property's value to
@param EntryKey: Metadata entry key to set the value to
@param Object: Object to get the property value from
@param Property: The property to set from
@param bCreate: If true and the attribute doesn't exists, it will create an attribute based on the property type
@returns true if the attribute creation (if required) and the value set succeeded
```

<a id="sym-580069"></a>

## FPCGMetadataDomain::SetAttributeFromDataProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 132 · prototype

```
UE_API bool FPCGMetadataDomain::SetAttributeFromDataProperty(FName AttributeName,PCGMetadataEntryKey & EntryKey,const void * Data,const FProperty * Property,bool bCreate)
```

[Разбор связанной реализации](symbols-0571.md#sym-570153)

Комментарий исходника

```
Set an attribute given a property and its value.
@param AttributeName: Target attribute to set the property's value to
@param EntryKey: Metadata entry key to set the value to
@param Data: Data pointer to get the property value from
@param Property: The property to set from
@param bCreate: If true and the attribute doesn't exists, it will create an attribute based on the property type
@returns true if the attribute creation (if required) and the value set succeeded
```

<a id="sym-580070"></a>

## FPCGMetadataDomain::GetMutableAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 135 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::GetMutableAttribute(FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570139)

Комментарий исходника

```
Get attributes
```

<a id="sym-580071"></a>

## FPCGMetadataDomain::GetConstAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 136 · prototype

```
UE_API const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570141)

<a id="sym-580072"></a>

## FPCGMetadataDomain::GetConstAttributeById

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 137 · prototype

```
UE_API const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttributeById(int32 AttributeId) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570143)

<a id="sym-580073"></a>

## FPCGMetadataDomain::HasAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 139 · prototype

```
UE_API bool FPCGMetadataDomain::HasAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570144)

<a id="sym-580074"></a>

## FPCGMetadataDomain::HasCommonAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 140 · prototype

```
UE_API bool FPCGMetadataDomain::HasCommonAttributes(const FPCGMetadataDomain * InMetadata) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570145)

<a id="sym-580075"></a>

## FPCGMetadataDomain::GetAttributeCount

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 143 · prototype

```
UE_API int32 FPCGMetadataDomain::GetAttributeCount() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570146)

Комментарий исходника

```
Return the number of attributes in this metadata.
```

<a id="sym-580076"></a>

## FPCGMetadataDomain::GetMutableTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 146 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetMutableTypedAttribute(FName AttributeName)
```

[Разбор связанной реализации](symbols-0581.md#sym-580134)

<a id="sym-580077"></a>

## FPCGMetadataDomain::GetMutableTypedAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 150 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetMutableTypedAttribute_Unsafe(FName AttributeName)
```

[Разбор связанной реализации](symbols-0581.md#sym-580133)

<a id="sym-580078"></a>

## FPCGMetadataDomain::GetConstTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 153 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)const FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetConstTypedAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0581.md#sym-580135)

<a id="sym-580079"></a>

## FPCGMetadataDomain::GetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 155 · prototype

```
UE_API void FPCGMetadataDomain::GetAttributes(TArray<FName> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570147)

<a id="sym-580080"></a>

## FPCGMetadataDomain::GetLatestAttributeNameOrNone

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 158 · prototype

```
UE_API FName FPCGMetadataDomain::GetLatestAttributeNameOrNone() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570148)

Комментарий исходника

```
Returns name of the most recently created attribute, or none if no attributes are present.
```

<a id="sym-580081"></a>

## FPCGMetadataDomain::DeleteAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 162 · prototype

```
UE_API void FPCGMetadataDomain::DeleteAttribute(FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570159)

Комментарий исходника

```
Due to stream inheriting, we might want to consider "hiding" parent stream and deleting local streams only
```

<a id="sym-580082"></a>

## FPCGMetadataDomain::CopyExistingAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 165 · prototype

```
UE_API bool FPCGMetadataDomain::CopyExistingAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570154)

Комментарий исходника

```
Copy attribute
```

<a id="sym-580083"></a>

## FPCGMetadataDomain::RenameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 168 · prototype

```
UE_API bool FPCGMetadataDomain::RenameAttribute(FName AttributeToRename,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570157)

Комментарий исходника

```
Rename attribute
```

<a id="sym-580084"></a>

## FPCGMetadataDomain::ClearAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 171 · prototype

```
UE_API void FPCGMetadataDomain::ClearAttribute(FName AttributeToClear)
```

[Разбор связанной реализации](symbols-0571.md#sym-570158)

Комментарий исходника

```
Clear/Reinit attribute
```

<a id="sym-580085"></a>

## FPCGMetadataDomain::ChangeAttributeType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 174 · prototype

```
UE_API bool FPCGMetadataDomain::ChangeAttributeType(FName AttributeName,const FPCGMetadataAttributeDesc & AttributeNewDesc)
```

[Разбор связанной реализации](symbols-0571.md#sym-570161)

Комментарий исходника

```
Change type of an attribute
```

<a id="sym-580086"></a>

## FPCGMetadataDomain::ChangeAttributeType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 177 · prototype

```
UE_API bool FPCGMetadataDomain::ChangeAttributeType(FName AttributeName,int16 AttributeNewType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570160)

<a id="sym-580087"></a>

## FPCGMetadataDomain::AddEntry

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 180 · prototype

```
UE_API int64 FPCGMetadataDomain::AddEntry(int64 ParentEntryKey=-1)
```

[Разбор связанной реализации](symbols-0571.md#sym-570164)

Комментарий исходника

```
Adds a unique entry key to the metadata
```

<a id="sym-580088"></a>

## FPCGMetadataDomain::AddEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 183 · prototype

```
UE_API TArray<int64> FPCGMetadataDomain::AddEntries(TArrayView<const int64> ParentEntryKeys)
```

[Разбор связанной реализации](symbols-0571.md#sym-570165)

Комментарий исходника

```
Adds a unique entry key to the metadata for all the parent entry keys.
```

<a id="sym-580089"></a>

## FPCGMetadataDomain::AddEntriesInPlace

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 186 · prototype

```
UE_API void FPCGMetadataDomain::AddEntriesInPlace(TArrayView<int64 * > ParentEntryKeys)
```

[Разбор связанной реализации](symbols-0571.md#sym-570166)

Комментарий исходника

```
Adds a unique entry key to the metadata for all the parent entry keys, in place.
```

<a id="sym-580090"></a>

## FPCGMetadataDomain::AddEntryPlaceholder

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 193 · prototype

```
UE_API int64 FPCGMetadataDomain::AddEntryPlaceholder()
```

[Разбор связанной реализации](symbols-0571.md#sym-570167)

Комментарий исходника

```
Advanced method.
  In a MT context, we might not want to add the entry directly (because of write lock). Call this to generate an unique index in the MT context
  And call AddDelayedEntries at the end when you want to add all the entries.
  Make sure to not call AddEntry in a different thread or even in the same thread if you use this function, or it will change all the indexes.
```

<a id="sym-580091"></a>

## FPCGMetadataDomain::AddDelayedEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 200 · prototype

```
UE_API void FPCGMetadataDomain::AddDelayedEntries(const TArray<TTuple<int64,int64>> & AllEntries)
```

[Разбор связанной реализации](symbols-0571.md#sym-570168)

Комментарий исходника

```
Advanced method.
  If you used AddEntryPlaceholder, call this function at the end of your MT processing to add all the entries in one shot.
  Make sure to call this one at the end!!
  @param AllEntries Array of pairs. First item is the EntryIndex generated by AddEntryPlaceholder, the second the ParentEntryKey (cf AddEntry)
```

<a id="sym-580092"></a>

## FPCGMetadataDomain::InitializeOnSet

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 203 · prototype

```
UE_API bool FPCGMetadataDomain::InitializeOnSet(PCGMetadataEntryKey & InOutKey,PCGMetadataEntryKey InParentKeyA=PCGInvalidEntryKey,const FPCGMetadataDomain * InParentMetadataA=nullptr,PCGMetadataEntryKey InParentKeyB=PCGInvalidEntryKey,const FPCGMetadataDomain * InParentMetadataB=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570169)

Комментарий исходника

```
Initializes the metadata entry key. Returns true if key set from either parent
```

<a id="sym-580093"></a>

## FPCGMetadataDomain::GetParentKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 206 · prototype

```
UE_API PCGMetadataEntryKey FPCGMetadataDomain::GetParentKey(PCGMetadataEntryKey LocalItemKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570170)

Комментарий исходника

```
Metadata chaining mechanism
```

<a id="sym-580094"></a>

## FPCGMetadataDomain::GetParentKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 209 · prototype

```
UE_API void FPCGMetadataDomain::GetParentKeys(TArrayView<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask=nullptr) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570171)

Комментарий исходника

```
Metadata chaining mechanism for bulk version. Can provide a mask to update only a subset of the passed keys.
```

<a id="sym-580095"></a>

## FPCGMetadataDomain::GetParentKeysWithRange

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 212 · prototype

```
UE_API void FPCGMetadataDomain::GetParentKeysWithRange(TPCGValueRange<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask=nullptr) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570172)

Комментарий исходника

```
Metadata chaining mechanism for bulk version. Can provide a mask to update only a subset of the passed keys.
```

<a id="sym-580096"></a>

## FPCGMetadataDomain::MergeAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 215 · prototype

```
UE_API void FPCGMetadataDomain::MergeAttributes(PCGMetadataEntryKey InKeyA,const FPCGMetadataDomain * InMetadataA,PCGMetadataEntryKey InKeyB,const FPCGMetadataDomain * InMetadataB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0571.md#sym-570174)

Комментарий исходника

```
Attributes operations
```

<a id="sym-580097"></a>

## FPCGMetadataDomain::MergeAttributesSubset

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 216 · prototype

```
UE_API void FPCGMetadataDomain::MergeAttributesSubset(PCGMetadataEntryKey InKeyA,const FPCGMetadataDomain * InMetadataA,const FPCGMetadataDomain * InMetadataSubetA,PCGMetadataEntryKey InKeyB,const FPCGMetadataDomain * InMetadataB,const FPCGMetadataDomain * InMetadataSubsetb,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0571.md#sym-570175)

<a id="sym-580098"></a>

## FPCGMetadataDomain::ResetWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 218 · prototype

```
UE_API void FPCGMetadataDomain::ResetWeightedAttributes(PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570176)

<a id="sym-580099"></a>

## FPCGMetadataDomain::AccumulateWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 219 · prototype

```
UE_API void FPCGMetadataDomain::AccumulateWeightedAttributes(PCGMetadataEntryKey InKey,const FPCGMetadataDomain * InMetadata,float Weight,bool bSetNonInterpolableAttributes,PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570177)

<a id="sym-580100"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 221 · prototype

```
UE_API void FPCGMetadataDomain::SetAttributes(PCGMetadataEntryKey InKey,const FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570180)

<a id="sym-580101"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 222 · prototype

```
UE_API void FPCGMetadataDomain::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InOriginalKeys,const FPCGMetadataDomain * InMetadata,const TArrayView<PCGMetadataEntryKey> * InOutOptionalKeys=nullptr,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570181)

<a id="sym-580102"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 223 · prototype

```
UE_API void FPCGMetadataDomain::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InKeys,const FPCGMetadataDomain * InMetadata,const TArrayView<PCGMetadataEntryKey> & OutKeys,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570183)

<a id="sym-580103"></a>

## FPCGMetadataDomain::ComputeWeightedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 225 · prototype

```
UE_API void FPCGMetadataDomain::ComputeWeightedAttribute(PCGMetadataEntryKey & OutKey,const TArrayView<TPair<PCGMetadataEntryKey,float>> & InWeightedKeys,const FPCGMetadataDomain * InMetadata)
```

[Разбор связанной реализации](symbols-0571.md#sym-570178)

<a id="sym-580104"></a>

## FPCGMetadataDomain::GetItemKeyCountForParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 227 · prototype

```
UE_API int64 FPCGMetadataDomain::GetItemKeyCountForParent() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570179)

<a id="sym-580105"></a>

## FPCGMetadataDomain::GetLocalItemCount

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 228 · prototype

```
UE_API int64 FPCGMetadataDomain::GetLocalItemCount() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570163)

<a id="sym-580106"></a>

## FPCGMetadataDomain::GetItemCountForChild

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 231 · prototype

```
UE_API int64 FPCGMetadataDomain::GetItemCountForChild() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570162)

Комментарий исходника

```
Return the number of entries in metadata including the parent entries.
```

<a id="sym-580107"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 239 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::CreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation=true,bool bOverrideParent=true)
```

[Разбор связанной реализации](symbols-0581.md#sym-580125)

Комментарий исходника

```
Create a new attribute. If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
Return a typed attribute pointer, of the requested type T.
```

<a id="sym-580108"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 248 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation=true,bool bOverrideParent=true)
```

[Разбор связанной реализации](symbols-0581.md#sym-580127)

Комментарий исходника

```
Create a new attribute, that will be generic and not typed. This should never be static cast to a FPCGMetadataAttribute<T>* as this would
be undefined behavior.
If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
```

<a id="sym-580109"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 255 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttribute(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation=true,bool bOverrideParent=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570184)

Комментарий исходника

```
Create a new attribute, that will be either generic or typed, depending the type given by the desc. The default value will not be set.
If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
```

<a id="sym-580110"></a>

## FPCGMetadataDomain::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 264 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::FindOrCreateAttribute(FName AttributeName,const T & DefaultValue=T{},bool bAllowsInterpolation=true,bool bOverrideParent=true,bool bOverwriteIfTypeMismatch=true)
```

[Разбор связанной реализации](symbols-0581.md#sym-580129)

Комментарий исходника

```
Find or create an attribute. Follows CreateAttribute signature.
Extra boolean bOverwriteIfTypeMismatch allows to overwrite an existing attribute if the type mismatch.
Same as CreateAttribute, it will return nullptr if the attribute name is invalid.
Return a typed attribute pointer, of the requested type T.
```

<a id="sym-580111"></a>

## FPCGMetadataDomain::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 273 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * FPCGMetadataDomain::FindOrCreateAttribute(FName AttributeName,const T & DefaultValue=T{},bool bAllowsInterpolation=true,bool bOverrideParent=true,bool bOverwriteIfTypeMismatch=true)
```

[Разбор связанной реализации](symbols-0581.md#sym-580131)

Комментарий исходника

```
Find or create an attribute. Follows CreateAttribute signature.
Extra boolean bOverwriteIfTypeMismatch allows to overwrite an existing attribute if the type mismatch.
Same as CreateAttribute, it will return nullptr if the attribute name is invalid.
Return a generic attribute pointer.
```

<a id="sym-580112"></a>

## FPCGMetadataDomain::AddToCrc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 276 · prototype

```
UE_API void FPCGMetadataDomain::AddToCrc(FArchiveCrc32 & Ar,const UPCGData * Data,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570117)

Комментарий исходника

```
Computes Crc from all attributes & keys from outer's data.
```

<a id="sym-580113"></a>

## FPCGMetadataDomain::GetDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 278 · function

```
FPCGMetadataDomainID FPCGMetadataDomain::GetDomainID() const
```

AST · строки 278–278

```
278 Возвращает DomainID
```

<a id="sym-580114"></a>

## FPCGMetadataDomain::SupportsMultiEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 280 · function

```
bool FPCGMetadataDomain::SupportsMultiEntries() const
```

AST · строки 280–280

```
280 Возвращает bSupportMultiEntries
```

<a id="sym-580115"></a>

## FPCGMetadataDomain::CreateAttributeInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 283 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttributeInternal(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent,TFunctionRef<void (FPCGMetadataAttributeBase *)> SetupDefaultValue,bool bAlreadyLocked=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570186)

<a id="sym-580116"></a>

## FPCGMetadataDomain::FindOrCreateAttributeInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 284 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::FindOrCreateAttributeInternal(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch,TFunctionRef<void (FPCGMetadataAttributeBase *)> SetupDefaultValue)
```

[Разбор связанной реализации](symbols-0571.md#sym-570187)

<a id="sym-580117"></a>

## FPCGMetadataDomain::GetMutableAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 286 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::GetMutableAttribute_Unsafe(FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570140)

<a id="sym-580118"></a>

## FPCGMetadataDomain::GetConstAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 287 · prototype

```
UE_API const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttribute_Unsafe(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570142)

<a id="sym-580119"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 290 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::CopyAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

[Разбор связанной реализации](symbols-0571.md#sym-570155)

<a id="sym-580120"></a>

## FPCGMetadataDomain::ParentHasAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 292 · prototype

```
UE_API bool FPCGMetadataDomain::ParentHasAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570149)

<a id="sym-580121"></a>

## FPCGMetadataDomain::AddAttributeInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 294 · prototype

```
UE_API void FPCGMetadataDomain::AddAttributeInternal(FName AttributeName,FPCGMetadataAttributeBase * Attribute)
```

[Разбор связанной реализации](symbols-0571.md#sym-570135)

<a id="sym-580122"></a>

## FPCGMetadataDomain::RemoveAttributeInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 295 · prototype

```
UE_API void FPCGMetadataDomain::RemoveAttributeInternal(FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570136)

<a id="sym-580123"></a>

## FPCGMetadataDomain::SetLastCachedSelectorOnOwner

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 297 · prototype

```
UE_API void FPCGMetadataDomain::SetLastCachedSelectorOnOwner(FName AttributeName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570137)

<a id="sym-580124"></a>

## FPCGMetadataDomain::AllocateAttributeFromDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 299 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataDomain::AllocateAttributeFromDesc(const FPCGMetadataAttributeDesc & InDesc,const FPCGMetadataAttributeBase * InAttributeParent=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570138)

<a id="sym-580125"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 322 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::CreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 322–329

```
324 Объявляет — FPCGMetadataAttributeBase* Attribute = CreateAttributeInternal(PCG::Private::MakeAttributeDesc<T>(AttributeName), bAllowsInterpolation, bOverrideParent, [&DefaultValue](FPCGMetadataAttributeBase* Attribute) { Attribute->SetDefaultValue(DefaultValue); });
328 Возвращает static_cast<FPCGMetadataAttribute<T>*>(Attribute)
```

<a id="sym-580126"></a>

## FPCGMetadataDomain::CreateAttribute::__anon0725a00f0102

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 325 · function

```
FPCGMetadataDomain::CreateAttribute::__anon0725a00f0102(FPCGMetadataAttributeBase* Attribute)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&DefaultValue]
326 Вызывает Attribute->SetDefaultValue(DefaultValue)
```

<a id="sym-580127"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 332 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 332–338

```
334 Возвращает CreateAttributeInternal(PCG::Private::MakeAttributeDesc<T>(AttributeName), bAllowsInterpolation, bOverrideParent, [&DefaultValue](FPCGMetadataAttributeBase* Attribute) { Attribute->SetDefaultValue(DefaultValue); })
```

<a id="sym-580128"></a>

## FPCGMetadataDomain::CreateAttribute::__anon0725a00f0202

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 335 · function

```
FPCGMetadataDomain::CreateAttribute::__anon0725a00f0202(FPCGMetadataAttributeBase* Attribute)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [&DefaultValue]
336 Вызывает Attribute->SetDefaultValue(DefaultValue)
```

<a id="sym-580129"></a>

## FPCGMetadataDomain::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 341 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::FindOrCreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch)
```

AST · строки 341–349

```
343 Объявляет — FPCGMetadataAttributeBase* Attribute = FindOrCreateAttributeInternal(PCG::Private::MakeAttributeDesc<T>(AttributeName), bAllowsInterpolation, bOverrideParent, bOverwriteIfTypeMismatch, [&DefaultValue](FPCGMetadataAttributeBase* Attribute) { Attribute->SetDefaultValue(DefaultValue); });
348 Возвращает static_cast<FPCGMetadataAttribute<T>*>(Attribute)
```

<a id="sym-580130"></a>

## FPCGMetadataDomain::FindOrCreateAttribute::__anon0725a00f0302

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 344 · function

```
FPCGMetadataDomain::FindOrCreateAttribute::__anon0725a00f0302(FPCGMetadataAttributeBase* Attribute)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [&DefaultValue]
345 Вызывает Attribute->SetDefaultValue(DefaultValue)
```

<a id="sym-580131"></a>

## FPCGMetadataDomain::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 352 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * FPCGMetadataDomain::FindOrCreateAttribute(FName AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch)
```

AST · строки 352–358

```
354 Возвращает FindOrCreateAttributeInternal(PCG::Private::MakeAttributeDesc<T>(AttributeName), bAllowsInterpolation, bOverrideParent, bOverwriteIfTypeMismatch, [&DefaultValue](FPCGMetadataAttributeBase* Attribute) { Attribute->SetDefaultValue(DefaultValue); })
```

<a id="sym-580132"></a>

## FPCGMetadataDomain::FindOrCreateAttribute::__anon0725a00f0402

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 355 · function

```
FPCGMetadataDomain::FindOrCreateAttribute::__anon0725a00f0402(FPCGMetadataAttributeBase* Attribute)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [&DefaultValue]
356 Вызывает Attribute->SetDefaultValue(DefaultValue)
```

<a id="sym-580133"></a>

## FPCGMetadataDomain::GetMutableTypedAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 361 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetMutableTypedAttribute_Unsafe(FName AttributeName)
```

AST · строки 361–367

```
363 Объявляет — FPCGMetadataAttributeBase* BaseAttribute = GetMutableAttribute_Unsafe(AttributeName);
364 Возвращает (BaseAttribute && (BaseAttribute->GetAttributeDesc().IsSameType(PCG::Private::GetDefaultAttributeDesc<T>()))) ? static_cast<FPCGMetadataAttribute<T>*>(BaseAttribute) : nullptr
```

<a id="sym-580134"></a>

## FPCGMetadataDomain::GetMutableTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 370 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetMutableTypedAttribute(FName AttributeName)
```

AST · строки 370–376

```
372 Объявляет — FPCGMetadataAttributeBase* BaseAttribute = GetMutableAttribute(AttributeName);
373 Возвращает (BaseAttribute && (BaseAttribute->GetAttributeDesc().IsSameType(PCG::Private::GetDefaultAttributeDesc<T>()))) ? static_cast<FPCGMetadataAttribute<T>*>(BaseAttribute) : nullptr
```

<a id="sym-580135"></a>

## FPCGMetadataDomain::GetConstTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 379 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)const FPCGMetadataAttribute<T> * FPCGMetadataDomain::GetConstTypedAttribute(FName AttributeName) const
```

AST · строки 379–385

```
381 Объявляет — const FPCGMetadataAttributeBase* BaseAttribute = GetConstAttribute(AttributeName);
382 Возвращает (BaseAttribute && (BaseAttribute->GetAttributeDesc().IsSameType(PCG::Private::GetDefaultAttributeDesc<T>()))) ? static_cast<const FPCGMetadataAttribute<T>*>(BaseAttribute) : nullptr
```

<a id="sym-580136"></a>

## FPCGMetadataDomainHandle::GetConstDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 395 · prototype

```
const FPCGMetadataDomain * FPCGMetadataDomainHandle::GetConstDomain() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570188)

<a id="sym-580137"></a>

## FPCGMetadataDomainHandle::GetMutableDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 396 · prototype

```
FPCGMetadataDomain * FPCGMetadataDomainHandle::GetMutableDomain()
```

[Разбор связанной реализации](symbols-0571.md#sym-570189)

<a id="sym-580138"></a>

## UPCGMetadataDomainLibrary::CreateAttributeFromValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 419 · prototype

```
bool UPCGMetadataDomainLibrary::CreateAttributeFromValue(const FPCGMetadataDomainHandle & Domain,const FName AttributeName,const int32 & DefaultValue,bool bAllowsInterpolation=true)
```

Комментарий исходника

```
Create an attribute of the type given by the DefaultValue.
@param Domain Handle on the Metadata domain to create the attribute on
@param AttributeName Name of the attribute
@param DefaultValue Default value of the attribute, also driving the underlying type
@param bAllowsInterpolation If the attribute can be interpolated
@return true if the creation succeeded.
```

<a id="sym-580139"></a>

## UPCGMetadataDomainLibrary::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataDomain.h, строка 420 · prototype

```
UPCGMetadataDomainLibrary::DECLARE_FUNCTION(execCreateAttributeFromValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-580140"></a>

## PCGMetadataPartitionCommon::AttributePartition

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 23 · prototype

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributePartition(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570209)

Комментарий исходника

```
Partition the incoming data on the given attribute.
Will return an array of data. Each data will contain the entries (in stable order) for a given partition.
@param InData - Data to partition.
@param InSelector - Selector on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Array of data.
```

<a id="sym-580141"></a>

## PCGMetadataPartitionCommon::AttributePartition

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 34 · prototype

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributePartition(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570210)

Комментарий исходника

```
Partition the incoming data on the given attribute.
Will return an array of data. Each data will contain the entries (in stable order) for a given partition.
@param InData - Data to partition.
@param InSelectorArrayView - ArrayView of selectors on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Array of data.
```

<a id="sym-580142"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 45 · prototype

```
TArray<TArray<int32>> PCGMetadataPartitionCommon::AttributeGenericPartition(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570201)

Комментарий исходника

```
Generic partition for the incoming data on the given attribute.
Will return an array of bucket indices. Each bucket will contain the indices (in stable order) for a given partition.
@param InData - Data to partition, need to support attributes (spatial data or attribute set).
@param InSelector - Selector on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Array of bucket indices.
```

<a id="sym-580143"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 56 · prototype

```
TArray<TArray<int32>> PCGMetadataPartitionCommon::AttributeGenericPartition(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570204)

Комментарий исходника

```
Generic partition for the incoming data on the given array of attributes.
Will return an array of bucket indices. Each bucket will contain the indices (in stable order) for a given partition.
@param InData - Data to partition, need to support attributes (spatial data or attribute set).
@param InSelectorArrayView - ArrayView of selectors on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Array of bucket indices.
```

<a id="sym-580144"></a>

## PCGMetadataPartitionCommon::RemoveDuplicates

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 67 · prototype

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicates(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570211)

Комментарий исходника

```
Remove duplicates for the incoming data on the given attribute.
Will return a single data, containing the first occurrence of every unique value
@param InData - Data to partition, need to support attributes and multi entries (point data or attribute set).
@param InSelector - Selector on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Resulting data, stripped of duplicates
```

<a id="sym-580145"></a>

## PCGMetadataPartitionCommon::RemoveDuplicates

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataPartitionCommon.h, строка 78 · prototype

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicates(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext=nullptr,bool bSilenceMissingAttributeErrors=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570212)

Комментарий исходника

```
Remove duplicates for the incoming data on the given array of attributes.
Will return a single data, containing the first occurrence of every unique tuple of values.
@param InData - Data to partition, need to support attributes and multi entries (point data or attribute set).
@param InSelectorArrayView - ArrayView of selectors on the attribute to partition.
@param InOptionalContext - Optional context for logging.
@param bSilenceMissingAttributeErrors - Do not log errors to the context or log.
@returns Resulting data, stripped of duplicates
```

<a id="sym-580146"></a>

## FPCGMetadataTypesConstantStruct::Dispatcher

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataTypesConstantStruct.h, строка 34 · prototype

```
decltype(auto) FPCGMetadataTypesConstantStruct::Dispatcher(Func Callback) const
```

[Разбор связанной реализации](symbols-0581.md#sym-580150)

<a id="sym-580147"></a>

## FPCGMetadataTypesConstantStruct::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataTypesConstantStruct.h, строка 36 · prototype

```
UE_API FString FPCGMetadataTypesConstantStruct::ToString() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570213)

<a id="sym-580148"></a>

## FPCGMetadataTypesConstantStruct::TypeToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataTypesConstantStruct.h, строка 37 · prototype

```
UE_API FString FPCGMetadataTypesConstantStruct::TypeToString() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570214)

<a id="sym-580149"></a>

## FPCGMetadataTypesConstantStruct::OnPostLoad

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataTypesConstantStruct.h, строка 41 · prototype

```
UE_API void FPCGMetadataTypesConstantStruct::OnPostLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570215)

Комментарий исходника

```
This is not called by the engine because this is a USTRUCT, but it can be called from usages to perform deprecation.
```

<a id="sym-580150"></a>

## FPCGMetadataTypesConstantStruct::Dispatcher

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataTypesConstantStruct.h, строка 101 · function

```
decltype(auto) FPCGMetadataTypesConstantStruct::Dispatcher(Func Callback) const
```

AST · строки 101–150

```
103 Операция — using ReturnType = decltype(Callback(double{}));
105 Выбор ветви — switch (Type)
107   Ветка EPCGMetadataTypes::Integer64
108     Возвращает Callback(IntValue)
109   Ветка EPCGMetadataTypes::Integer32
110     Возвращает Callback(Int32Value)
111   Ветка EPCGMetadataTypes::Float
112     Возвращает Callback(FloatValue)
113   Ветка EPCGMetadataTypes::Double
114     Возвращает Callback(DoubleValue)
115   Ветка EPCGMetadataTypes::Vector2
116     Возвращает Callback(Vector2Value)
117   Ветка EPCGMetadataTypes::Vector
118     Возвращает Callback(VectorValue)
119   Ветка EPCGMetadataTypes::Vector4
120     Возвращает Callback(Vector4Value)
121   Ветка EPCGMetadataTypes::Quaternion
122     Возвращает Callback(QuatValue)
123   Ветка EPCGMetadataTypes::Transform
124     Возвращает Callback(TransformValue)
125   Ветка EPCGMetadataTypes::String
126     Возвращает Callback(StringValue)
127   Ветка EPCGMetadataTypes::Boolean
128     Возвращает Callback(BoolValue)
129   Ветка EPCGMetadataTypes::Rotator
130     Возвращает Callback(RotatorValue)
131   Ветка EPCGMetadataTypes::Name
132     Возвращает Callback(NameValue)
133   Ветка EPCGMetadataTypes::SoftObjectPath
134     Возвращает Callback(SoftObjectPathValue)
135   Ветка EPCGMetadataTypes::SoftClassPath
136     Возвращает Callback(SoftClassPathValue)
137   Ветка default
138     Выходит из ближайшего цикла или switch — break;
142 Если (std::is_same_v<ReturnType, void>)
144   Завершает вызов без значения
146 Иначе
148   Возвращает ReturnType{}
```

<a id="sym-580151"></a>

## FPCGObjectPropertyOverrideDescription::FPCGObjectPropertyOverrideDescription

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 29 · prototype

```
FPCGObjectPropertyOverrideDescription::FPCGObjectPropertyOverrideDescription()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580152"></a>

## FPCGObjectPropertyOverrideDescription::FPCGObjectPropertyOverrideDescription

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 31 · function

```
FPCGObjectPropertyOverrideDescription::FPCGObjectPropertyOverrideDescription(const FPCGAttributePropertyInputSelector & InInputSource,const FString & InPropertyTarget)
```

AST · строки 31–34

```
32 Инициализирует — : InputSource(InInputSource) , PropertyTarget(InPropertyTarget)
34 Пустое тело функции.
```

<a id="sym-580153"></a>

## PCGObjectPropertyOverrideHelpers::CreateObjectPropertiesOverridePin

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 54 · prototype

```
FPCGPinProperties PCGObjectPropertyOverrideHelpers::CreateObjectPropertiesOverridePin(FName Label,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-0571.md#sym-570216)

Комментарий исходника

```
Create an advanced ParamData pin for capturing property overrides.
```

<a id="sym-580154"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverridesFromParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 57 · prototype

```
void PCGObjectPropertyOverrideHelpers::ApplyOverridesFromParams(const TArray<FPCGObjectPropertyOverrideDescription> & InObjectPropertyOverrideDescriptions,UObject * TargetObject,FName OverridesPinLabel,FPCGContext * Context,bool bPropagateEditChangeEvent=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570219)

Комментарий исходника

```
Apply property overrides to the TargetObject directly from the ObjectPropertiesOverride pin. Use CreateObjectPropertiesOverridePin().
```

<a id="sym-580155"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverrides

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 69 · prototype

```
void PCGObjectPropertyOverrideHelpers::ApplyOverrides(const FApplyOverrideParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570218)

<a id="sym-580156"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverrides

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 73 · prototype

```
void PCGObjectPropertyOverrideHelpers::ApplyOverrides(const TArray<FPCGObjectPropertyOverrideDescription> & InObjectPropertyOverrideDescriptions,const TArray<TPair<UObject *,int32>> & TargetObjectToOverrideIndices,FName OverridesPinLabel,int32 InputDataIndex,FPCGContext * Context,bool bPropagateEditChangeEvent=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570217)

Комментарий исходника

```
@todo_pcg in another pass
UE_DEPRECATED(5.8, "Use the Params version")
```

<a id="sym-580157"></a>

## FPCGObjectSingleOverride::FPCGObjectSingleOverride

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 85 · prototype

```
FPCGObjectSingleOverride::FPCGObjectSingleOverride()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580158"></a>

## FPCGObjectSingleOverride::FPCGObjectSingleOverride

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 86 · prototype

```
FPCGObjectSingleOverride::FPCGObjectSingleOverride(const FPCGObjectSingleOverride &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-580159"></a>

## FPCGObjectSingleOverride::FPCGObjectSingleOverride

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 87 · prototype

```
FPCGObjectSingleOverride::FPCGObjectSingleOverride(FPCGObjectSingleOverride &&)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580160"></a>

## FPCGObjectSingleOverride::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 88 · prototype

```
FPCGObjectSingleOverride & FPCGObjectSingleOverride::operator =(const FPCGObjectSingleOverride &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-580161"></a>

## FPCGObjectSingleOverride::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 89 · prototype

```
FPCGObjectSingleOverride & FPCGObjectSingleOverride::operator =(FPCGObjectSingleOverride &&)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580162"></a>

## FPCGObjectSingleOverride::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 103 · prototype

```
void FPCGObjectSingleOverride::Initialize(const FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570221)

Комментарий исходника

```
Initialize the single object override. Call before using Apply(InputKeyIndex, OutputKey). Can also compute the edit property chain if it is needed to propagate the change (Editor only)
```

<a id="sym-580163"></a>

## FPCGObjectSingleOverride::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 107 · prototype

```
void FPCGObjectSingleOverride::Initialize(const FPCGAttributePropertySelector & InputSelector,const FString & OutputProperty,const UStruct * TemplateClass,const UPCGData * SourceData,FPCGContext * Context,bool bComputePropertyEditChain=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570220)

Комментарий исходника

```
@todo_pcg in another pass
UE_DEPRECATED(5.8, "Use Params version")
```

<a id="sym-580164"></a>

## FPCGObjectSingleOverride::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 110 · prototype

```
bool FPCGObjectSingleOverride::IsValid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570222)

Комментарий исходника

```
Returns true if initialization succeeded in creating the accessors and accessor keys.
```

<a id="sym-580165"></a>

## FPCGObjectSingleOverride::PreApply

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 113 · prototype

```
void FPCGObjectSingleOverride::PreApply(UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0571.md#sym-570223)

Комментарий исходника

```
To be called before the Apply, if it is needed to propagate the change to the target object.
```

<a id="sym-580166"></a>

## FPCGObjectSingleOverride::Apply

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 116 · prototype

```
bool FPCGObjectSingleOverride::Apply(int32 InputKeyIndex,IPCGAttributeAccessorKeys & OutputKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570225)

Комментарий исходника

```
Applies a single property override to the object by reading from the InputAccessor at the given KeyIndex, and writing to the OutputKey which represents the object property.
```

<a id="sym-580167"></a>

## FPCGObjectSingleOverride::PostApply

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 119 · prototype

```
void FPCGObjectSingleOverride::PostApply(UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0571.md#sym-570224)

Комментарий исходника

```
To be called after the Apply, if it is needed to propagate the change to the target object.
```

<a id="sym-580168"></a>

## FPCGObjectSingleOverride::GatherAllOverridesToLoad

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 122 · prototype

```
void FPCGObjectSingleOverride::GatherAllOverridesToLoad(TArray<FSoftObjectPath> & OutObjectsToLoad) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570226)

Комментарий исходника

```
Gathers overrides into an array, if they need loading.
```

<a id="sym-580169"></a>

## FPCGObjectSingleOverride::GetInputSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 124 · function

```
const FPCGAttributePropertySelector & FPCGObjectSingleOverride::GetInputSelector() const
```

Границы Ctags · строки 124–124

```
124 Возвращает ObjectOverrideInputSelector
```

<a id="sym-580170"></a>

## FPCGObjectOverrides::FPCGObjectOverrides

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 148 · function

```
FPCGObjectOverrides::FPCGObjectOverrides(T * TemplateObject)
```

AST · строки 148–149

```
148 Инициализирует — : OutputKey(TemplateObject)
149 Пустое тело функции.
```

<a id="sym-580171"></a>

## FPCGObjectOverrides::FPCGObjectOverrides

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 152 · prototype

```
FPCGObjectOverrides::FPCGObjectOverrides(const FPCGObjectOverrides &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-580172"></a>

## FPCGObjectOverrides::FPCGObjectOverrides

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 153 · prototype

```
FPCGObjectOverrides::FPCGObjectOverrides(FPCGObjectOverrides &&)
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580173"></a>

## FPCGObjectOverrides::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 154 · prototype

```
FPCGObjectOverrides & FPCGObjectOverrides::operator =(const FPCGObjectOverrides &)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-580174"></a>

## FPCGObjectOverrides::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 155 · prototype

```
FPCGObjectOverrides & FPCGObjectOverrides::operator =(FPCGObjectOverrides &&)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580175"></a>

## FPCGObjectOverrides::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 169 · function

```
void FPCGObjectOverrides::Initialize(const TArray<FPCGObjectPropertyOverrideDescription> & OverrideDescriptions,T * TemplateObject,const UPCGData * SourceData,FPCGContext * Context,bool bInPropagateEditChangeEvent=false)
```

AST · строки 169–181

```
171 Объявляет — FInitializeParams Params = { .OverrideDescriptions = OverrideDescriptions, .TemplateObject = TemplateObject, .SourceData = SourceData, .OptionalContext = Context, .bInPropagateEditChangeEvent = bInPropagateEditChangeEvent };
180 Вызывает Initialize(Params)
```

<a id="sym-580176"></a>

## FPCGObjectOverrides::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 184 · function

```
void FPCGObjectOverrides::Initialize(const FInitializeParams & InParams)
```

AST · строки 184–242

```
186 Записывает в bInitialized значение false
188 Если (!InParams.TemplateObject)
190   Вызывает PCGLog::LogErrorOnGraph(NSLOCTEXT("PCGObjectPropertyOverride", "InitializeOverrideFailedNoObject", "Failed to initialize property overrides. No template object was provided."), InParams.OptionalContext)
191   Завершает вызов без значения
194 Записывает в CachedOutputObject значение nullptr
195 Записывает в OutputKey значение FPCGAttributeAccessorKeysSingleObjectPtr<T>(InParams.TemplateObject)
196 Записывает в bPropagateEditChangeEvent значение InParams.bInPropagateEditChangeEvent
198 Объявляет — const UStruct* ClassObject = nullptr;
199 Если (TIsDerivedFrom<T, UObject>::Value)
201   Записывает в ClassObject значение InParams.TemplateObject->GetClass()
202   Записывает в CachedOutputObject значение bPropagateEditChangeEvent ? InParams.TemplateObject : nullptr
204 Иначе
206   Записывает в ClassObject значение InParams.TemplateObject->StaticStruct()
209 Вызывает ObjectSingleOverrides.Empty(InParams.OverrideDescriptions.Num())
211 Цикл — for (int32 i = 0; i < InParams.OverrideDescriptions.Num(); ++i)
213   Объявляет — const FPCGAttributePropertyInputSelector InputSelector = InParams.OverrideDescriptions[i].InputSource.CopyAndFixLast(InParams.SourceData);
214   Объявляет — const FString& OutputProperty = InParams.OverrideDescriptions[i].PropertyTarget;
216   Объявляет — FPCGObjectSingleOverride Override{};
218   Объявляет — FPCGObjectSingleOverride::FInitializeParams Params = { .InputSelector = &InputSelector, .OutputProperty = OutputProperty, .TemplateClass = ClassObject, .SourceData = InParams.SourceData, .OptionalContext = InParams.OptionalContext, .bComputePropertyEditChain = bPropagateEditChangeEvent, .bAllowedToUseAllSourceDataForContainers = InParams.bAllowedToUseAllSourceDataForContainers };
229   Вызывает Override.Initialize(Params)
231   Если (Override.IsValid())
233     Вызывает ObjectSingleOverrides.Emplace(MoveTemp(Override))
235   Иначе
237     Вызывает PCGLog::LogErrorOnGraph(FText::Format(NSLOCTEXT("PCGObjectPropertyOverride", "InitializeOverrideFailed", "Failed to initialize override '{0}' for property {1} on object '{2}'."), InputSelector.GetDisplayText(), FText::FromString(OutputProperty), FText::FromName(ClassObject->GetFName())), InParams.OptionalContext)
241 Записывает в bInitialized значение true
```

<a id="sym-580177"></a>

## FPCGObjectOverrides::Apply

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 248 · function

```
bool FPCGObjectOverrides::Apply(int32 InputKeyIndex)
```

AST · строки 248–272

```
250 Объявляет — bool bAllSucceeded = true;
252 Перебор — for (FPCGObjectSingleOverride& ObjectSingleOverride : ObjectSingleOverrides)
254   Ветка препроцессора — #if WITH_EDITOR
255     Если (bPropagateEditChangeEvent && CachedOutputObject)
257       Вызывает ObjectSingleOverride.PreApply(CachedOutputObject)
261   Обновляет bAllSucceeded операцией &= с ObjectSingleOverride.Apply(InputKeyIndex, OutputKey)
263   Ветка препроцессора — #if WITH_EDITOR
264     Если (bPropagateEditChangeEvent && CachedOutputObject)
266       Вызывает ObjectSingleOverride.PostApply(CachedOutputObject)
271 Возвращает bAllSucceeded
```

<a id="sym-580178"></a>

## FPCGObjectOverrides::UpdateTemplateObject

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 275 · function

```
void FPCGObjectOverrides::UpdateTemplateObject(T * InTemplateObject)
```

AST · строки 275–285

```
277 Если (IsValid())
279   Записывает в OutputKey значение FPCGAttributeAccessorKeysSingleObjectPtr<T>(InTemplateObject)
280   Если (TIsDerivedFrom<T, UObject>::Value)
282     Записывает в CachedOutputObject значение bPropagateEditChangeEvent ? InTemplateObject : nullptr
```

<a id="sym-580179"></a>

## FPCGObjectOverrides::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 288 · function

```
bool FPCGObjectOverrides::IsValid() const
```

AST · строки 288–288

```
288 Возвращает bInitialized && !ObjectSingleOverrides.IsEmpty()
```

<a id="sym-580180"></a>

## FPCGObjectOverrides::GatherAllOverridesToLoad

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 291 · function

```
void FPCGObjectOverrides::GatherAllOverridesToLoad(TArray<FSoftObjectPath> & OutObjectsToLoad) const
```

AST · строки 291–297

```
293 Перебор — for (const FPCGObjectSingleOverride& SingleOverride : ObjectSingleOverrides)
295   Вызывает SingleOverride.GatherAllOverridesToLoad(OutObjectsToLoad)
```

<a id="sym-580181"></a>

## FPCGObjectOverrides::GetAllInputSelectors

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 300 · function

```
TArray<FPCGAttributePropertySelector> FPCGObjectOverrides::GetAllInputSelectors() const
```

AST · строки 300–306

```
302 Объявляет — TArray<FPCGAttributePropertySelector> Selectors;
303 Вызывает Selectors.Reserve(ObjectSingleOverrides.Num())
304 Вызывает Algo::Transform(ObjectSingleOverrides, Selectors, [](const FPCGObjectSingleOverride& SingleOverride) { return SingleOverride.GetInputSelector(); })
305 Возвращает Selectors
```

<a id="sym-580182"></a>

## FPCGObjectOverrides::GetAllInputSelectors::__anon023bf6b20102

Plugins/PCG/Source/PCG/Public/Metadata/PCGObjectPropertyOverride.h, строка 304 · function

```
FPCGObjectOverrides::GetAllInputSelectors::__anon023bf6b20102(const FPCGObjectSingleOverride& SingleOverride)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает SingleOverride.GetInputSelector()
```

<a id="sym-580183"></a>

## UPCGAssetExporter::GetAssetType

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 44 · prototype

```
UE_API TSubclassOf<UPCGDataAsset> UPCGAssetExporter::GetAssetType() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570229)

Комментарий исходника

```
Drives the asset creation for the data parsed from the level, will return UPCGDataAsset by default.
```

<a id="sym-580184"></a>

## UPCGAssetExporter::Export

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 47 · prototype

```
UE_API bool UPCGAssetExporter::Export(const FString & PackageName,UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570233)

Комментарий исходника

```
Exports data to an asset based on the exporter's metadata
```

<a id="sym-580185"></a>

## UPCGAssetExporter::Update

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 50 · prototype

```
UE_API UPackage * UPCGAssetExporter::Update(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570231)

Комментарий исходника

```
Updates the asset from its source data, when possible
```

<a id="sym-580186"></a>

## UPCGAssetExporter::BP_GetAssetType

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 55 · prototype

```
UE_API TSubclassOf<UPCGDataAsset> UPCGAssetExporter::BP_GetAssetType() const
```

Явное объявление · строки 55–55

```
55 Событие UPCGAssetExporter::BP_GetAssetType допускает переопределение в Blueprint. Нативная точка реализации — BP_GetAssetType_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0571.md#sym-570228)

<a id="sym-580187"></a>

## UPCGAssetExporter::BP_ExportToAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 58 · prototype

```
UE_API bool UPCGAssetExporter::BP_ExportToAsset(UPCGDataAsset * Asset)
```

Явное объявление · строки 58–58

```
58 Событие UPCGAssetExporter::BP_ExportToAsset допускает переопределение в Blueprint. Нативная точка реализации — BP_ExportToAsset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0571.md#sym-570230)

<a id="sym-580188"></a>

## UPCGAssetExporter::SerializeMetadataFromAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 61 · prototype

```
UE_API void UPCGAssetExporter::SerializeMetadataFromAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570235)

Комментарий исходника

```
Loads exporter metadata from the asset
```

<a id="sym-580189"></a>

## UPCGAssetExporter::SerializeMetadataToAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 64 · prototype

```
UE_API void UPCGAssetExporter::SerializeMetadataToAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570236)

Комментарий исходника

```
Saves exporter metadata to the asset
```

<a id="sym-580190"></a>

## UPCGAssetExporter::ExportAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 67 · prototype

```
UE_API bool UPCGAssetExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570234)

Комментарий исходника

```
Exports data to an asset based on the exporter's metadata
```

<a id="sym-580191"></a>

## UPCGAssetExporter::UpdateAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 70 · prototype

```
UE_API UPackage * UPCGAssetExporter::UpdateAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570232)

Комментарий исходника

```
Updates the asset from its source data, when possible
```

<a id="sym-580192"></a>

## UPCGAssetExporter::SerializeMetadata

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 73 · function

```
void UPCGAssetExporter::SerializeMetadata(FArchive & Ar)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-580193"></a>

## UPCGAssetExporter::DuplicateAndReOuterData

Plugins/PCG/Source/PCG/Public/PCGAssetExporter.h, строка 76 · prototype

```
UE_API void UPCGAssetExporter::DuplicateAndReOuterData(UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570237)

Комментарий исходника

```
Duplicates data that is outered to the transient package so it is properly saved
```

<a id="sym-580194"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 26 · prototype

```
UE_API UPackage * UPCGAssetExporterUtils::CreateAsset(UPCGAssetExporter * Exporter,FPCGAssetExporterParameters Parameters=FPCGAssetExporterParameters ())
```

[Разбор связанной реализации](symbols-0571.md#sym-570239)

Комментарий исходника

```
Exports an asset from the given exporter. When calling this function, the exporter should be able to create its own data and as such needs prior information (world, etc.) before calling this method.
```

<a id="sym-580195"></a>

## UPCGAssetExporterUtils::UpdateAssets

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 30 · prototype

```
UE_API void UPCGAssetExporterUtils::UpdateAssets(const TArray<FAssetData> & PCGAssets,FPCGAssetExporterParameters Parameters=FPCGAssetExporterParameters ())
```

[Разбор связанной реализации](symbols-0571.md#sym-570243)

Комментарий исходника

```
Updates assets based on their embedded exporter & metadata.
```

<a id="sym-580196"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 33 · prototype

```
UE_API UPackage * UPCGAssetExporterUtils::CreateAsset(UPCGAssetExporter * Exporter,const FPCGAssetExporterParameters & Parameters,FPCGContext * InOptionalContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570240)

Комментарий исходника

```
Native API equivalent
```

<a id="sym-580197"></a>

## UPCGAssetExporterUtils::UpdateAssets

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 34 · prototype

```
UE_API void UPCGAssetExporterUtils::UpdateAssets(const TArray<FAssetData> & PCGAssets,const FPCGAssetExporterParameters & Parameters,FPCGContext * InOptionalContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570244)

<a id="sym-580198"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 37 · prototype

```
UE_API UPackage * UPCGAssetExporterUtils::CreateAsset(const UClass * AssetClass,const FPCGAssetExporterParameters & Parameters,TFunctionRef<bool (const FString & PackagePath,UObject * Asset)> ExportFunc,FPCGContext * InOptionalContext)
```

Комментарий исходника

```
Generic equivalent
```

<a id="sym-580199"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Public/PCGAssetExporterUtils.h, строка 40 · function

```
UPackage * UPCGAssetExporterUtils::CreateAsset(const FPCGAssetExporterParameters & Parameters,TFunctionRef<bool (const FString & PackagePath,UObject * Asset)> ExportFunc,FPCGContext * InOptionalContext)
```

AST · строки 40–44

```
42 Операция — static_assert(std::is_base_of_v<UObject, T>, "T needs to be a UObject");
43 Возвращает CreateAsset(T::StaticClass(), Parameters, std::move(ExportFunc), InOptionalContext)
```

<a id="sym-580200"></a>

## PCG::TScopeLock::UE_NONCOPYABLE

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 47 · prototype

```
PCG::TScopeLock::UE_NONCOPYABLE(TScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-580201"></a>

## PCG::TScopeLock::TScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 49 · function

```
UE_NODISCARD_CTOR PCG::TScopeLock::TScopeLock(LockType * InLock,bool bTryLock=false,bool bInShouldLock=true)
```

Границы Ctags · строки 49–66

```
54 Если (InLock && bShouldLock)
56   Если (bTryLock)
58     Записывает в bLocked значение InLock->TryLock()
60   Иначе
62     Вызывает InLock->Lock()
63     Записывает в bLocked значение true
```

<a id="sym-580202"></a>

## PCG::TScopeLock::TScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 69 · function

```
UE_NODISCARD_CTOR PCG::TScopeLock::TScopeLock(LockType & InLock,bool bTryLock=false,bool bInShouldLock=true)
```

Границы Ctags · строки 69–72

```
71 Пустое тело функции.
```

<a id="sym-580203"></a>

## PCG::TScopeLock::~TScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 74 · function

```
PCG::TScopeLock::~TScopeLock()
```

AST · строки 74–81

```
76 Если (bLocked && Lock)
78   Вызывает Lock->Unlock()
79   Записывает в Lock значение nullptr
```

<a id="sym-580204"></a>

## PCG::TScopeLock::IsLocked

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 83 · function

```
bool PCG::TScopeLock::IsLocked() const
```

AST · строки 83–86

```
85 Возвращает bLocked
```

<a id="sym-580205"></a>

## PCG::TSharedScopeLock::UE_NONCOPYABLE

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 98 · prototype

```
PCG::TSharedScopeLock::UE_NONCOPYABLE(TSharedScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-580206"></a>

## PCG::TSharedScopeLock::TSharedScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 100 · function

```
UE_NODISCARD_CTOR PCG::TSharedScopeLock::TSharedScopeLock(SharedLockType & InSharedLock,bool bInShouldLock=true)
```

Границы Ctags · строки 100–108

```
104 Если (bShouldLock)
106   Вызывает SharedLock.Lock()
```

<a id="sym-580207"></a>

## PCG::TSharedScopeLock::~TSharedScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 110 · function

```
PCG::TSharedScopeLock::~TSharedScopeLock()
```

AST · строки 110–116

```
112 Если (bShouldLock)
114   Вызывает SharedLock.Unlock()
```

<a id="sym-580208"></a>

## PCG::TUniqueScopeLock::UE_NONCOPYABLE

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 127 · prototype

```
PCG::TUniqueScopeLock::UE_NONCOPYABLE(TUniqueScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-580209"></a>

## PCG::TUniqueScopeLock::TUniqueScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 129 · function

```
UE_NODISCARD_CTOR PCG::TUniqueScopeLock::TUniqueScopeLock(SharedLockType & InSharedLock,bool bInShouldLock=true)
```

Границы Ctags · строки 129–137

```
133 Если (bShouldLock)
135   Вызывает SharedLock.Lock()
```

<a id="sym-580210"></a>

## PCG::TUniqueScopeLock::~TUniqueScopeLock

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 139 · function

```
PCG::TUniqueScopeLock::~TUniqueScopeLock()
```

AST · строки 139–145

```
141 Если (bShouldLock)
143   Вызывает SharedLock.Unlock()
```

<a id="sym-580211"></a>

## PCGLog::GetExecutionSourceName

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 156 · prototype

```
FString PCGLog::GetExecutionSourceName(const IPCGGraphExecutionSource * InExecutionSource,bool bUseLabel=false,FString InDefaultName=TEXT ("MISSINGOWNER"))
```

[Разбор связанной реализации](symbols-0571.md#sym-570246)

Комментарий исходника

```
Returns the component's owner name. In the case of commandlets, owner full object path will be returned.
```

<a id="sym-580212"></a>

## PCGPinIdHelpers::NodeIdAndPinIndexToPinId

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 168 · prototype

```
FPCGPinId PCGPinIdHelpers::NodeIdAndPinIndexToPinId(FPCGTaskId NodeId,uint64 PinIndex)
```

[Разбор связанной реализации](symbols-0571.md#sym-570268)

Комментарий исходника

```
Convert node ID and pin index to a unique pin ID.
```

<a id="sym-580213"></a>

## PCGPinIdHelpers::NodeIdToPinId

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 171 · prototype

```
FPCGPinId PCGPinIdHelpers::NodeIdToPinId(FPCGTaskId NodeId)
```

[Разбор связанной реализации](symbols-0571.md#sym-570269)

Комментарий исходника

```
Create a pin ID from a node ID alone. Used for task inputs that don't have associated pins.
```

<a id="sym-580214"></a>

## PCGPinIdHelpers::OffsetNodeIdInPinId

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 174 · prototype

```
FPCGPinId PCGPinIdHelpers::OffsetNodeIdInPinId(FPCGPinId PinId,uint64 NodeIDOffset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570270)

Комментарий исходника

```
Adjust the pin ID to incorporate the given node ID offset.
```

<a id="sym-580215"></a>

## PCGPinIdHelpers::GetNodeIdFromPinId

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 177 · prototype

```
FPCGTaskId PCGPinIdHelpers::GetNodeIdFromPinId(FPCGPinId PinId)
```

[Разбор связанной реализации](symbols-0571.md#sym-570271)

Комментарий исходника

```
Extract node ID from the given pin ID.
```

<a id="sym-580216"></a>

## PCGPinIdHelpers::GetPinIndexFromPinId

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 180 · prototype

```
uint64 PCGPinIdHelpers::GetPinIndexFromPinId(FPCGPinId PinId)
```

[Разбор связанной реализации](symbols-0571.md#sym-570272)

Комментарий исходника

```
Extract pin index from unique pin ID.
```

<a id="sym-580217"></a>

## PCGPointCustomPropertyNames::IsCustomPropertyName

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 185 · prototype

```
bool PCGPointCustomPropertyNames::IsCustomPropertyName(FName Name)
```

[Разбор связанной реализации](symbols-0571.md#sym-570273)

<a id="sym-580218"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 215 · prototype

```
ENUM_CLASS_FLAGS(EPCGChangeType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580219"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 227 · prototype

```
ENUM_CLASS_FLAGS(ERuntimeGenRefreshReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580220"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 291 · prototype

```
ENUM_CLASS_FLAGS(EPCGDataType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580221"></a>

## PCGFeatureSwitches::Helpers::GetAvailableMemoryForSamplers

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 474 · prototype

```
uint64 PCGFeatureSwitches::Helpers::GetAvailableMemoryForSamplers()
```

[Разбор связанной реализации](symbols-0571.md#sym-570248)

Комментарий исходника

```
Checks the cvar for allowed physical and virtual memory ratio to be used with samplers.
```

<a id="sym-580222"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 553 · prototype

```
ENUM_CLASS_FLAGS(EPCGHiGenGrid)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580223"></a>

## PCGHiGenGrid::IsValidGridSize

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 563 · prototype

```
bool PCGHiGenGrid::IsValidGridSize(uint32 InGridSize)
```

[Разбор связанной реализации](symbols-0571.md#sym-570249)

<a id="sym-580224"></a>

## PCGHiGenGrid::IsValidGrid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 564 · prototype

```
bool PCGHiGenGrid::IsValidGrid(EPCGHiGenGrid InGrid)
```

[Разбор связанной реализации](symbols-0571.md#sym-570250)

<a id="sym-580225"></a>

## PCGHiGenGrid::IsValidGridOrUninitialized

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 565 · prototype

```
bool PCGHiGenGrid::IsValidGridOrUninitialized(EPCGHiGenGrid InGrid)
```

[Разбор связанной реализации](symbols-0571.md#sym-570251)

<a id="sym-580226"></a>

## PCGHiGenGrid::IsValidGridOrUninitialized

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 566 · prototype

```
bool PCGHiGenGrid::IsValidGridOrUninitialized(uint32 InGridSize)
```

[Разбор связанной реализации](symbols-0571.md#sym-570252)

<a id="sym-580227"></a>

## PCGHiGenGrid::GridToGridSize

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 567 · prototype

```
uint32 PCGHiGenGrid::GridToGridSize(EPCGHiGenGrid InGrid)
```

[Разбор связанной реализации](symbols-0571.md#sym-570253)

<a id="sym-580228"></a>

## PCGHiGenGrid::GridSizeToGrid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 569 · prototype

```
EPCGHiGenGrid PCGHiGenGrid::GridSizeToGrid(uint32 InGridSize)
```

[Разбор связанной реализации](symbols-0571.md#sym-570254)

Комментарий исходника

```
Rounds up to the nearest power of 2 grid, clamping between GridMin and GridMax (excepting the unbounded grid, which may exceed GridMax).
```

<a id="sym-580229"></a>

## PCGHiGenGrid::ScaledGridSizeToGrid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 570 · prototype

```
EPCGHiGenGrid PCGHiGenGrid::ScaledGridSizeToGrid(uint32 InScaledGridSize,double InGridScale)
```

[Разбор связанной реализации](symbols-0571.md#sym-570255)

<a id="sym-580230"></a>

## PCGHiGenGrid::UninitializedGridSize

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 572 · prototype

```
uint32 PCGHiGenGrid::UninitializedGridSize()
```

[Разбор связанной реализации](symbols-0571.md#sym-570256)

<a id="sym-580231"></a>

## PCGHiGenGrid::UnboundedGridSize

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 573 · prototype

```
uint32 PCGHiGenGrid::UnboundedGridSize()
```

[Разбор связанной реализации](symbols-0571.md#sym-570257)

<a id="sym-580232"></a>

## PCGHiGenGrid::SanitizeGridSizeMultiplier

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 574 · prototype

```
double PCGHiGenGrid::SanitizeGridSizeMultiplier(double GridSizeMultiplier)
```

[Разбор связанной реализации](symbols-0571.md#sym-570258)

<a id="sym-580233"></a>

## FPCGRuntimeGenerationRadii::PostSerialize

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 601 · prototype

```
UE_API void FPCGRuntimeGenerationRadii::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0571.md#sym-570259)

<a id="sym-580234"></a>

## FPCGRuntimeGenerationRadii::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 604 · prototype

```
UE_API double FPCGRuntimeGenerationRadii::GetGenerationRadiusFromGrid(EPCGHiGenGrid Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570260)

Комментарий исходника

```
Get the runtime generation radius for the given grid size.
```

<a id="sym-580235"></a>

## FPCGRuntimeGenerationRadii::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 607 · prototype

```
UE_API double FPCGRuntimeGenerationRadii::GetCleanupRadiusFromGrid(EPCGHiGenGrid Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570261)

Комментарий исходника

```
Compute the runtime cleanup radius for the given grid size.
```

<a id="sym-580236"></a>

## FPCGRuntimeGenerationRadii::operator ==

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 609 · prototype

```
UE_API bool FPCGRuntimeGenerationRadii::operator ==(const FPCGRuntimeGenerationRadii & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570262)

<a id="sym-580237"></a>

## FPCGRuntimeGenerationRadii::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 612 · prototype

```
UE_API void FPCGRuntimeGenerationRadii::ApplyDeprecation()
```

[Разбор связанной реализации](symbols-0571.md#sym-570264)

<a id="sym-580238"></a>

## FPCGRuntimeGenerationRadii::ComputeHash

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 616 · prototype

```
UE_API void FPCGRuntimeGenerationRadii::ComputeHash()
```

[Разбор связанной реализации](symbols-0571.md#sym-570265)

Комментарий исходника

```
Recompute the cached hash value. Call this anytime the values are changed.
```

<a id="sym-580239"></a>

## PCGDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 719 · prototype

```
PCGDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnInstanceLayoutChanged,const FInstancedPropertyBag &)
```

Явное объявление · строки 719–719

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstanceLayoutChanged,const FInstancedPropertyBag &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580240"></a>

## PCGQualityHelpers::GetQualityPinLabel

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 753 · prototype

```
FName PCGQualityHelpers::GetQualityPinLabel()
```

[Разбор связанной реализации](symbols-0571.md#sym-570274)

Комментарий исходника

```
Get the pin label associated with the current 'pcg.Quality' value. If the quality level is invalid, it will return the default pin label.
```

<a id="sym-580241"></a>

## FPCGPartitionActorRecord::operator ==

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 773 · prototype

```
bool FPCGPartitionActorRecord::operator ==(const FPCGPartitionActorRecord & InOther) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571608)

<a id="sym-580242"></a>

## FPCGScheduleGraphParams::FPCGScheduleGraphParams

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 809 · function

```
FPCGScheduleGraphParams::FPCGScheduleGraphParams(UPCGGraph * InGraph,IPCGGraphExecutionSource * InExecutionSource,FPCGElementPtr InPreGraphElement,FPCGElementPtr InInputElement,TArray<FPCGTaskId> InExternalDependencies,const FPCGStack * InFromStack,bool bInAllowHierarchicalGeneration)
```

AST · строки 809–825

```
817 Инициализирует — : Graph(InGraph) , ExecutionSource(InExecutionSource) , PreGraphElement(InPreGraphElement) , InputElement(InInputElement) , ExternalDependencies(MoveTemp(InExternalDependencies)) , FromStack(InFromStack) , bAllowHierarchicalGeneration(bInAllowHierarchicalGeneration)
824 Пустое тело функции.
```

<a id="sym-580243"></a>

## FPCGScheduleGenericParams::FPCGScheduleGenericParams

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 851 · function

```
FPCGScheduleGenericParams::FPCGScheduleGenericParams(TFunction<bool (FPCGContext *)> InOperation,IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 851–854

```
852 Инициализирует — : Operation(MoveTemp(InOperation)), ExecutionSource(InExecutionSource)
853 Пустое тело функции.
```

<a id="sym-580244"></a>

## FPCGScheduleGenericParams::FPCGScheduleGenericParams

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 856 · function

```
FPCGScheduleGenericParams::FPCGScheduleGenericParams(TFunction<bool (FPCGContext *)> InOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & InExecutionDependencies,const TArray<FPCGTaskId> & InDataDependencies,bool bInSupportBasePointDataInput)
```

AST · строки 856–868

```
862 Инициализирует — : Operation(MoveTemp(InOperation)) , ExecutionSource(InExecutionSource) , ExecutionDependencies(InExecutionDependencies) , DataDependencies(InDataDependencies) , bSupportBasePointDataInput(bInSupportBasePointDataInput)
867 Пустое тело функции.
```

<a id="sym-580245"></a>

## FPCGScheduleGenericParams::FPCGScheduleGenericParams

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 870 · function

```
FPCGScheduleGenericParams::FPCGScheduleGenericParams(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & InExecutionDependencies,const TArray<FPCGTaskId> & InDataDependencies={},bool bInSupportBasePointDataInput=false)
```

AST · строки 870–884

```
877 Инициализирует — : Operation(MoveTemp(InOperation)) , ExecutionSource(InExecutionSource) , AbortOperation(MoveTemp(InAbortOperation)) , ExecutionDependencies(InExecutionDependencies) , DataDependencies(InDataDependencies) , bSupportBasePointDataInput(bInSupportBasePointDataInput)
883 Пустое тело функции.
```

<a id="sym-580246"></a>

## FPCGStackHandle::FPCGStackHandle

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 911 · prototype

```
FPCGStackHandle::FPCGStackHandle()
```

Явное объявление · строки 911–911

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580247"></a>

## FPCGStackHandle::FPCGStackHandle

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 912 · prototype

```
UE_API FPCGStackHandle::FPCGStackHandle(TSharedPtr<const FPCGStackContext> InStackContext,int32 InStackIndex)
```

[Разбор связанной реализации](symbols-0571.md#sym-570275)

<a id="sym-580248"></a>

## FPCGStackHandle::IsValid

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 914 · prototype

```
UE_API bool FPCGStackHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570276)

<a id="sym-580249"></a>

## FPCGStackHandle::GetStack

Plugins/PCG/Source/PCG/Public/PCGCommon.h, строка 916 · prototype

```
UE_API const FPCGStack * FPCGStackHandle::GetStack() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570277)

<a id="sym-580250"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGGraphStartGenerating,UPCGComponent *)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphStartGenerating,UPCGComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580251"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 56 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGGraphCancelled,UPCGComponent *)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphCancelled,UPCGComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580252"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 57 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGGraphGenerated,UPCGComponent *)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphGenerated,UPCGComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580253"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGGraphCleaned,UPCGComponent *)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphCleaned,UPCGComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580254"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 60 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCGGraphStartGeneratingExternal,UPCGComponent *,PCGComponent)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphStartGeneratingExternal,UPCGComponent *,PCGComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-580255"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 61 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCGGraphCancelledExternal,UPCGComponent *,PCGComponent)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphCancelledExternal,UPCGComponent *,PCGComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-580256"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 62 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCGGraphGeneratedExternal,UPCGComponent *,PCGComponent)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphGeneratedExternal,UPCGComponent *,PCGComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-580257"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 63 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCGGraphCleanedExternal,UPCGComponent *,PCGComponent)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphCleanedExternal,UPCGComponent *,PCGComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-580258"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 64 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPCGLinkClearedExternal,UPCGComponent *,PCGComponent,UObject *,NewOwner)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGLinkClearedExternal,UPCGComponent *,PCGComponent,UObject *,NewOwner). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-580259"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 94 · prototype

```
ENUM_CLASS_FLAGS(EPCGComponentDirtyFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580260"></a>

## UPCGComponent::UPCGComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 114 · prototype

```
UE_API UPCGComponent::UPCGComponent(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0571.md#sym-570281)

<a id="sym-580261"></a>

## UPCGComponent::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 128 · function

```
IPCGGraphExecutionState & UPCGComponent::GetExecutionState()
```

Границы Ctags · строки 128–128

```
128 Возвращает ExecutionState
```

<a id="sym-580262"></a>

## UPCGComponent::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 129 · function

```
const IPCGGraphExecutionState & UPCGComponent::GetExecutionState() const
```

Границы Ctags · строки 129–129

```
129 Возвращает ExecutionState
```

<a id="sym-580263"></a>

## UPCGComponent::Serialize

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 133 · prototype

```
UE_API void UPCGComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0571.md#sym-570362)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-580264"></a>

## UPCGComponent::PostLoad

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 134 · prototype

```
UE_API void UPCGComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570363)

<a id="sym-580265"></a>

## UPCGComponent::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 135 · prototype

```
UE_API void UPCGComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0571.md#sym-570369)

<a id="sym-580266"></a>

## UPCGComponent::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 136 · prototype

```
UE_API void UPCGComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570366)

<a id="sym-580267"></a>

## UPCGComponent::IsEditorOnly

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 137 · prototype

```
UE_API bool UPCGComponent::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570367)

<a id="sym-580268"></a>

## UPCGComponent::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 138 · prototype

```
UE_API bool UPCGComponent::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570368)

<a id="sym-580269"></a>

## UPCGComponent::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 141 · prototype

```
UE_API bool UPCGComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570365)

<a id="sym-580270"></a>

## UPCGComponent::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 142 · prototype

```
UE_API void UPCGComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0571.md#sym-570378)

<a id="sym-580271"></a>

## UPCGComponent::PreSave

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 143 · prototype

```
UE_API void UPCGComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570379)

<a id="sym-580272"></a>

## UPCGComponent::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 145 · prototype

```
UE_API void UPCGComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570361)

<a id="sym-580273"></a>

## UPCGComponent::BeginPlay

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 150 · prototype

```
UE_API void UPCGComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0571.md#sym-570356)

Комментарий исходника

```
~Begin UActorComponent Interface
```

<a id="sym-580274"></a>

## UPCGComponent::EndPlay

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 151 · prototype

```
UE_API void UPCGComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0571.md#sym-570357)

<a id="sym-580275"></a>

## UPCGComponent::OnComponentDestroyed

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 152 · prototype

```
UE_API void UPCGComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0571.md#sym-570360)

<a id="sym-580276"></a>

## UPCGComponent::OnRegister

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 153 · prototype

```
UE_API void UPCGComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0571.md#sym-570370)

<a id="sym-580277"></a>

## UPCGComponent::OnUnregister

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 154 · prototype

```
UE_API void UPCGComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0571.md#sym-570358)

<a id="sym-580278"></a>

## UPCGComponent::GetComponentInstanceData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 160 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> UPCGComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570371)

<a id="sym-580279"></a>

## UPCGComponent::GetPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 164 · prototype

```
UE_API UPCGData * UPCGComponent::GetPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570410)

<a id="sym-580280"></a>

## UPCGComponent::GetInputPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 165 · prototype

```
UE_API UPCGData * UPCGComponent::GetInputPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570412)

<a id="sym-580281"></a>

## UPCGComponent::GetActorPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 166 · prototype

```
UE_API UPCGData * UPCGComponent::GetActorPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570414)

<a id="sym-580282"></a>

## UPCGComponent::GetLandscapePCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 167 · prototype

```
UE_API UPCGData * UPCGComponent::GetLandscapePCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570416)

<a id="sym-580283"></a>

## UPCGComponent::GetLandscapeHeightPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 168 · prototype

```
UE_API UPCGData * UPCGComponent::GetLandscapeHeightPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570418)

<a id="sym-580284"></a>

## UPCGComponent::GetOriginalActorPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 169 · prototype

```
UE_API UPCGData * UPCGComponent::GetOriginalActorPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570420)

<a id="sym-580285"></a>

## UPCGComponent::GetOriginalComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 172 · prototype

```
UE_API UPCGComponent * UPCGComponent::GetOriginalComponent() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570422)

Комментарий исходника

```
If this is a local component returns the original component, otherwise returns self.
```

<a id="sym-580286"></a>

## UPCGComponent::GetConstOriginalComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 173 · prototype

```
UE_API const UPCGComponent * UPCGComponent::GetConstOriginalComponent() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570423)

<a id="sym-580287"></a>

## UPCGComponent::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 175 · function

```
UPCGSchedulingPolicyBase * UPCGComponent::GetRuntimeGenSchedulingPolicy() const
```

AST · строки 175–175

```
175 Возвращает SchedulingPolicy
```

<a id="sym-580288"></a>

## UPCGComponent::DoesGridDependOnWorldStreaming

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 177 · prototype

```
UE_API bool UPCGComponent::DoesGridDependOnWorldStreaming(uint32 InGridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570424)

<a id="sym-580289"></a>

## UPCGComponent::CanPartition

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 179 · prototype

```
UE_API bool UPCGComponent::CanPartition() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570282)

<a id="sym-580290"></a>

## UPCGComponent::GetGraph

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 187 · prototype

```
UE_API UPCGGraph * UPCGComponent::GetGraph() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570289)

Комментарий исходника

```
Returns the underlying PCG Graph for this component.
Note that this is not the Graph Instance on the PCG Component, but the PCG Graph asset at the top of the instance hierarchy.
If it is needed to set Graph Parameters on the component, use the GraphInstance.
```

<a id="sym-580291"></a>

## UPCGComponent::GetGraphInstance

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 189 · function

```
UPCGGraphInstance * UPCGComponent::GetGraphInstance() const
```

AST · строки 189–189

```
189 Возвращает GraphInstance
```

<a id="sym-580292"></a>

## UPCGComponent::SetGraphLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 191 · prototype

```
UE_API void UPCGComponent::SetGraphLocal(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0571.md#sym-570290)

<a id="sym-580293"></a>

## UPCGComponent::SetGraph

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 194 · prototype

```
UE_API void UPCGComponent::SetGraph(UPCGGraphInterface * InGraph)
```

Явное объявление · строки 194–194

```
194 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется SetGraph_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0571.md#sym-570288)

<a id="sym-580294"></a>

## UPCGComponent::AddToManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 198 · prototype

```
UE_API void UPCGComponent::AddToManagedResources(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0571.md#sym-570292)

Комментарий исходника

```
Registers some managed resource to the current component
```

<a id="sym-580295"></a>

## UPCGComponent::AddComponentsToManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 202 · prototype

```
UE_API void UPCGComponent::AddComponentsToManagedResources(const TArray<UActorComponent * > & InComponents)
```

[Разбор связанной реализации](symbols-0571.md#sym-570294)

Комментарий исходника

```
Creates a managed component resource and adds it to the current component. Note: in native code, consider using the explicit creation especially if there are special resource objects involved.
```

<a id="sym-580296"></a>

## UPCGComponent::AddActorsToManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 206 · prototype

```
UE_API void UPCGComponent::AddActorsToManagedResources(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0571.md#sym-570296)

Комментарий исходника

```
Creates a managed actors resource and adds it to the current component. Note: in native code, consider using the explicit creation especially if there are special resource objects involved.
```

<a id="sym-580297"></a>

## UPCGComponent::AreManagedResourcesAccessible

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 209 · prototype

```
UE_API bool UPCGComponent::AreManagedResourcesAccessible() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570297)

<a id="sym-580298"></a>

## UPCGComponent::ForEachManagedResource

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 210 · prototype

```
UE_API void UPCGComponent::ForEachManagedResource(TFunctionRef<void (UPCGManagedResource *)> InFunction)
```

[Разбор связанной реализации](symbols-0571.md#sym-570298)

<a id="sym-580299"></a>

## UPCGComponent::ForEachConstManagedResource

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 211 · prototype

```
UE_API void UPCGComponent::ForEachConstManagedResource(TFunctionRef<void (const UPCGManagedResource *)> InFunction) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570299)

<a id="sym-580300"></a>

## UPCGComponent::IsAnyObjectManagedByResource

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 214 · prototype

```
UE_API bool UPCGComponent::IsAnyObjectManagedByResource(const TArrayView<const UObject * > InObjects) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570300)

Комментарий исходника

```
Will scan the managed resources to check if any resource manage one of the objects.
```

<a id="sym-580301"></a>

## UPCGComponent::Generate

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 216 · prototype

```
UE_API void UPCGComponent::Generate()
```

[Разбор связанной реализации](symbols-0571.md#sym-570303)

<a id="sym-580302"></a>

## UPCGComponent::Cleanup

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 217 · prototype

```
UE_API void UPCGComponent::Cleanup()
```

[Разбор связанной реализации](symbols-0571.md#sym-570323)

<a id="sym-580303"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 221 · prototype

```
UE_API void UPCGComponent::GenerateLocal(bool bForce)
```

[Разбор связанной реализации](symbols-0571.md#sym-570305)

Комментарий исходника

```
Starts generation from a local (vs. remote) standpoint. Will not be replicated. Will be delayed.
```

<a id="sym-580304"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 224 · prototype

```
UE_API void UPCGComponent::GenerateLocal(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid=PCGHiGenGrid::UninitializedGridSize (),const TArray<FPCGTaskId> & Dependencies={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570306)

Комментарий исходника

```
Requests the component to generate only on the specified grid level (all grid levels if EPCGHiGenGrid::Uninitialized).
```

<a id="sym-580305"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 226 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(bool bForce)
```

[Разбор связанной реализации](symbols-0571.md#sym-570308)

<a id="sym-580306"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 227 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid=PCGHiGenGrid::UninitializedGridSize ())
```

[Разбор связанной реализации](symbols-0571.md#sym-570309)

<a id="sym-580307"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 228 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570310)

<a id="sym-580308"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 232 · prototype

```
UE_API void UPCGComponent::CleanupLocal(bool bRemoveComponents)
```

[Разбор связанной реализации](symbols-0571.md#sym-570331)

Комментарий исходника

```
Cleans up the generation from a local (vs. remote) standpoint. Will not be replicated. Will be delayed.
```

<a id="sym-580309"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 234 · prototype

```
UE_API FPCGTaskId UPCGComponent::CleanupLocal(bool bRemoveComponents,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570332)

<a id="sym-580310"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 237 · function

```
void UPCGComponent::CleanupLocal(bool bRemoveComponents,bool bSave)
```

Передаёт управление CleanupLocal с аргументами bRemoveComponents. Сам вызов записан как отдельная инструкция.

AST · строки 237–237

```
237 Вызывает CleanupLocal(bRemoveComponents)
```

<a id="sym-580311"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 240 · function

```
void UPCGComponent::CleanupLocal(bool bRemoveComponents,bool bSave,const TArray<FPCGTaskId> & Dependencies)
```

Передаёт управление CleanupLocal с аргументами bRemoveComponents, Dependencies. Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает CleanupLocal(bRemoveComponents, Dependencies)
```

<a id="sym-580312"></a>

## UPCGComponent::CleanupLocalDeleteAllGeneratedObjects

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 243 · prototype

```
UE_API void UPCGComponent::CleanupLocalDeleteAllGeneratedObjects(const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570328)

Комментарий исходника

```
Cleanup the generation while purging Actors and Components tagged as generated by PCG but are no longer managed by this or any other actor
```

<a id="sym-580313"></a>

## UPCGComponent::CleanupLocalImmediate

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 249 · prototype

```
UE_API void UPCGComponent::CleanupLocalImmediate(bool bRemoveComponents,bool bCleanupLocalComponents=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570348)

Комментарий исходника

```
Same as CleanupLocal, but without any delayed tasks. All is done immediately. If 'bCleanupLocalComponents' is true and the
component is partitioned, we will forward the calls to its registered local components.
```

<a id="sym-580314"></a>

## UPCGComponent::Generate

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 253 · prototype

```
UE_API void UPCGComponent::Generate(bool bForce)
```

Явное объявление · строки 253–253

```
253 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется Generate_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0571.md#sym-570304)

<a id="sym-580315"></a>

## UPCGComponent::Cleanup

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 257 · prototype

```
UE_API void UPCGComponent::Cleanup(bool bRemoveComponents)
```

Явное объявление · строки 257–257

```
257 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется Cleanup_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0571.md#sym-570324)

<a id="sym-580316"></a>

## UPCGComponent::CancelGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 260 · prototype

```
UE_API void UPCGComponent::CancelGeneration()
```

[Разбор связанной реализации](symbols-0571.md#sym-570333)

Комментарий исходника

```
Cancels in-progress generation
```

<a id="sym-580317"></a>

## UPCGComponent::NotifyPropertiesChangedFromBlueprint

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 264 · prototype

```
UE_API void UPCGComponent::NotifyPropertiesChangedFromBlueprint()
```

[Разбор связанной реализации](symbols-0571.md#sym-570334)

Комментарий исходника

```
Notify properties changed, used in runtime cases, will dirty & trigger a regeneration if needed
```

<a id="sym-580318"></a>

## UPCGComponent::GetGeneratedGraphOutput

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 268 · function

```
const FPCGDataCollection & UPCGComponent::GetGeneratedGraphOutput() const
```

Границы Ctags · строки 268–268

```
268 Возвращает GeneratedGraphOutput
```

<a id="sym-580319"></a>

## UPCGComponent::ClearPCGLink

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 272 · prototype

```
UE_API AActor * UPCGComponent::ClearPCGLink(UClass * TemplateActor=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570335)

Комментарий исходника

```
Move all generated resources under a new actor, following a template, clearing all link to this PCG component. Returns the newly created actor.
```

<a id="sym-580320"></a>

## UPCGComponent::ClearPCGLink

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 275 · prototype

```
UE_API AActor * UPCGComponent::ClearPCGLink(const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0571.md#sym-570336)

Комментарий исходника

```
Move all generated resources that meet the params requirements, following a template and clearing all link to this PCG component. Returns the newly created actor.
```

<a id="sym-580321"></a>

## UPCGComponent::GetGenerationGridSize

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 277 · function

```
uint32 UPCGComponent::GetGenerationGridSize() const
```

AST · строки 277–277

```
277 Возвращает GenerationGridSize
```

<a id="sym-580322"></a>

## UPCGComponent::SetGenerationGridSize

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 278 · function

```
void UPCGComponent::SetGenerationGridSize(uint32 InGenerationGridSize)
```

Выполняет присваивание GenerationGridSize из InGenerationGridSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в GenerationGridSize значение InGenerationGridSize
```

<a id="sym-580323"></a>

## UPCGComponent::GetUnscaledGenerationGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 281 · prototype

```
EPCGHiGenGrid UPCGComponent::GetUnscaledGenerationGrid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570337)

Комментарий исходника

```
Get the grid that this component is executing on without grid scaling applied.
```

<a id="sym-580324"></a>

## UPCGComponent::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 284 · prototype

```
UE_API void UPCGComponent::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData)
```

[Разбор связанной реализации](symbols-0571.md#sym-570338)

Комментарий исходника

```
Store data with a resource key that identifies the pin.
```

<a id="sym-580325"></a>

## UPCGComponent::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 287 · prototype

```
UE_API const FPCGDataCollection * UPCGComponent::RetrieveOutputDataForPin(const FString & InResourceKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570340)

Комментарий исходника

```
Lookup data using a resource key that identifies the pin.
```

<a id="sym-580326"></a>

## UPCGComponent::ClearPerPinGeneratedOutput

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 290 · prototype

```
UE_API void UPCGComponent::ClearPerPinGeneratedOutput()
```

[Разбор связанной реализации](symbols-0571.md#sym-570341)

Комментарий исходника

```
Clear any data stored for any pins.
```

<a id="sym-580327"></a>

## UPCGComponent::SetSchedulingPolicyClass

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 293 · prototype

```
UE_API void UPCGComponent::SetSchedulingPolicyClass(TSubclassOf<UPCGSchedulingPolicyBase> InSchedulingPolicyClass)
```

[Разбор связанной реализации](symbols-0571.md#sym-570342)

Комментарий исходника

```
Set the runtime generation scheduling policy type.
```

<a id="sym-580328"></a>

## UPCGComponent::GetGenerationRadii

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 296 · prototype

```
UE_API const FPCGRuntimeGenerationRadii & UPCGComponent::GetGenerationRadii() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570343)

Комментарий исходника

```
Get the generation radii that are currently active for this component.
```

<a id="sym-580329"></a>

## UPCGComponent::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 299 · prototype

```
UE_API double UPCGComponent::GetGenerationRadiusFromGrid(uint32 Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570344)

Комментарий исходника

```
Get the runtime generation radius for the given (scaled) grid size.
```

<a id="sym-580330"></a>

## UPCGComponent::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 302 · prototype

```
UE_API double UPCGComponent::GetCleanupRadiusFromGrid(uint32 Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570345)

Комментарий исходника

```
Compute the runtime cleanup radius for the given (scaled) grid size.
```

<a id="sym-580331"></a>

## UPCGComponent::UseActorComponentlessGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 305 · prototype

```
UE_API bool UPCGComponent::UseActorComponentlessGeneration() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570346)

Комментарий исходника

```
Allows executing runtime PCG graphs without partition actors and local PCG components.
```

<a id="sym-580332"></a>

## UPCGComponent::NotifyProceduralInstancesInUse

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 308 · function

```
void UPCGComponent::NotifyProceduralInstancesInUse()
```

Выполняет присваивание bProceduralInstancesInUse из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–308

```
308 Записывает в bProceduralInstancesInUse значение true
```

<a id="sym-580333"></a>

## UPCGComponent::AreProceduralInstancesInUse

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 311 · function

```
bool UPCGComponent::AreProceduralInstancesInUse() const
```

AST · строки 311–311

```
311 Возвращает bProceduralInstancesInUse
```

<a id="sym-580334"></a>

## UPCGComponent::IsGenerating

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 416 · function

```
bool UPCGComponent::IsGenerating() const
```

Результат определяет оператор != для левого операнда CurrentGenerationTask и правого операнда InvalidPCGTaskId.

AST · строки 416–416

```
416 Возвращает CurrentGenerationTask != InvalidPCGTaskId
```

<a id="sym-580335"></a>

## UPCGComponent::IsCleaningUp

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 417 · function

```
bool UPCGComponent::IsCleaningUp() const
```

Результат определяет оператор != для левого операнда CurrentCleanupTask и правого операнда InvalidPCGTaskId.

AST · строки 417–417

```
417 Возвращает CurrentCleanupTask != InvalidPCGTaskId
```

<a id="sym-580336"></a>

## UPCGComponent::IsGeneratedOffline

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 420 · function

```
bool UPCGComponent::IsGeneratedOffline() const
```

AST · строки 420–420

```
420 Возвращает bGeneratedOffline
```

<a id="sym-580337"></a>

## UPCGComponent::GetGenerationTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 423 · function

```
FPCGTaskId UPCGComponent::GetGenerationTaskId() const
```

AST · строки 423–423

```
423 Возвращает CurrentGenerationTask
```

<a id="sym-580338"></a>

## UPCGComponent::GetCleanupTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 424 · function

```
FPCGTaskId UPCGComponent::GetCleanupTaskId() const
```

AST · строки 424–424

```
424 Возвращает CurrentCleanupTask
```

<a id="sym-580339"></a>

## UPCGComponent::Refresh

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 428 · prototype

```
UE_API void UPCGComponent::Refresh(EPCGChangeType ChangeType=EPCGChangeType::None,bool bCancelExistingRefresh=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570402)

Комментарий исходника

```
Schedules refresh of the component. If bCancelExistingRefresh is true, any existing refresh is cancelled and a new one is scheduled.
```

<a id="sym-580340"></a>

## UPCGComponent::OnRefresh

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 430 · prototype

```
UE_API void UPCGComponent::OnRefresh(bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0571.md#sym-570409)

<a id="sym-580341"></a>

## UPCGComponent::StartGenerationInProgress

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 432 · prototype

```
UE_API void UPCGComponent::StartGenerationInProgress()
```

[Разбор связанной реализации](symbols-0571.md#sym-570403)

<a id="sym-580342"></a>

## UPCGComponent::StopGenerationInProgress

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 433 · prototype

```
UE_API void UPCGComponent::StopGenerationInProgress()
```

[Разбор связанной реализации](symbols-0571.md#sym-570404)

<a id="sym-580343"></a>

## UPCGComponent::IsGenerationInProgress

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 434 · prototype

```
UE_API bool UPCGComponent::IsGenerationInProgress()
```

[Разбор связанной реализации](symbols-0571.md#sym-570405)

<a id="sym-580344"></a>

## UPCGComponent::IsRefreshInProgress

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 437 · function

```
bool UPCGComponent::IsRefreshInProgress() const
```

Результат определяет оператор != для левого операнда CurrentRefreshTask и правого операнда InvalidPCGTaskId.

AST · строки 437–437

```
437 Возвращает CurrentRefreshTask != InvalidPCGTaskId
```

<a id="sym-580345"></a>

## UPCGComponent::DirtyGenerated

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 442 · prototype

```
UE_API void UPCGComponent::DirtyGenerated(EPCGComponentDirtyFlag DataToDirtyFlag=EPCGComponentDirtyFlag::None,const bool bDispatchToLocalComponents=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570387)

Комментарий исходника

```
Dirty generated data depending on the flag. By default the call is forwarded to the local components.
We don't forward if the local component has callbacks that would dirty them too.
For example: When a tracked actor move, we only want to dirty the impacted local components.
```

<a id="sym-580346"></a>

## UPCGComponent::ResetLastGeneratedBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 445 · prototype

```
UE_API void UPCGComponent::ResetLastGeneratedBounds()
```

[Разбор связанной реализации](symbols-0571.md#sym-570388)

Комментарий исходника

```
Reset last generated bounds to force PCGPartitionActor creation on next refresh
```

<a id="sym-580347"></a>

## UPCGComponent::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 448 · function

```
bool UPCGComponent::WasGeneratedThisSession() const
```

AST · строки 448–448

```
448 Возвращает bWasGeneratedThisSession
```

<a id="sym-580348"></a>

## UPCGComponent::GetNodeInactivePinMask

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 451 · prototype

```
UE_API uint64 UPCGComponent::GetNodeInactivePinMask(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570395)

Комментарий исходника

```
Retrieve the inactive pin bitmask for the given node and stack in the last execution.
```

<a id="sym-580349"></a>

## UPCGComponent::NotifyNodeDynamicInactivePins

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 454 · prototype

```
UE_API void UPCGComponent::NotifyNodeDynamicInactivePins(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactivePinBitmask) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570396)

Комментарий исходника

```
Whether the given node was culled by a dynamic branch in the given stack.
```

<a id="sym-580350"></a>

## UPCGComponent::HasNodeProducedData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 457 · prototype

```
UE_API bool UPCGComponent::HasNodeProducedData(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570401)

Комментарий исходника

```
Did the given node produce one or more data items in the given stack during the last execution.
```

<a id="sym-580351"></a>

## UPCGComponent::IsObjectTracked

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 460 · prototype

```
UE_API bool UPCGComponent::IsObjectTracked(const UObject * InObject,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570407)

<a id="sym-580352"></a>

## UPCGComponent::ShouldGenerateBPPCGAddedToWorld

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 463 · prototype

```
UE_API bool UPCGComponent::ShouldGenerateBPPCGAddedToWorld() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570406)

Комментарий исходника

```
Know if we need to force a generation, in case of BP added to the world in editor
```

<a id="sym-580353"></a>

## UPCGComponent::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 466 · prototype

```
UE_API void UPCGComponent::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570469)

Комментарий исходника

```
Changes the transient state (preview, normal, load on preview) - public only because it needs to be accessed by APCGPartitionActor
```

<a id="sym-580354"></a>

## UPCGComponent::GetStackContext

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 469 · prototype

```
UE_API bool UPCGComponent::GetStackContext(FPCGStackContext & OutStackContext) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570471)

Комментарий исходника

```
Get execution stack information.
```

<a id="sym-580355"></a>

## UPCGComponent::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 472 · prototype

```
UE_API void UPCGComponent::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

[Разбор связанной реализации](symbols-0571.md#sym-570452)

Комментарий исходника

```
To be called by an element to notify the component that this settings have a dynamic dependency.
```

<a id="sym-580356"></a>

## UPCGComponent::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 475 · prototype

```
UE_API void UPCGComponent::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570453)

Комментарий исходника

```
To be called to notify the component that this list of keys have a dynamic dependency.
```

<a id="sym-580357"></a>

## UPCGComponent::StartIgnoringChangeOriginDuringGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 478 · prototype

```
UE_API void UPCGComponent::StartIgnoringChangeOriginDuringGeneration(const UObject * InChangeOriginToIgnore)
```

[Разбор связанной реализации](symbols-0571.md#sym-570455)

Комментарий исходника

```
For duration of the current/next generation, any change triggers from this change origin will be discarded.
```

<a id="sym-580358"></a>

## UPCGComponent::StartIgnoringChangeOriginsDuringGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 479 · prototype

```
UE_API void UPCGComponent::StartIgnoringChangeOriginsDuringGeneration(const TArrayView<const UObject * > InChangeOriginsToIgnore)
```

[Разбор связанной реализации](symbols-0571.md#sym-570456)

<a id="sym-580359"></a>

## UPCGComponent::StopIgnoringChangeOriginDuringGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 481 · prototype

```
UE_API void UPCGComponent::StopIgnoringChangeOriginDuringGeneration(const UObject * InChangeOriginToIgnore)
```

[Разбор связанной реализации](symbols-0571.md#sym-570457)

<a id="sym-580360"></a>

## UPCGComponent::StopIgnoringChangeOriginsDuringGeneration

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 482 · prototype

```
UE_API void UPCGComponent::StopIgnoringChangeOriginsDuringGeneration(const TArrayView<const UObject * > InChangeOriginsToIgnore)
```

[Разбор связанной реализации](symbols-0571.md#sym-570458)

<a id="sym-580361"></a>

## UPCGComponent::IsIgnoringChangeOrigin

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 484 · prototype

```
UE_API bool UPCGComponent::IsIgnoringChangeOrigin(const UObject * InChangeOrigin) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570459)

<a id="sym-580362"></a>

## UPCGComponent::IsIgnoringAnyChangeOrigins

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 485 · prototype

```
UE_API bool UPCGComponent::IsIgnoringAnyChangeOrigins(const TArrayView<const UObject * > InChangeOrigins,const UObject * & OutFirstObjectFound) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570460)

<a id="sym-580363"></a>

## UPCGComponent::IsIgnoringAnyChangeOrigins

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 486 · prototype

```
UE_API bool UPCGComponent::IsIgnoringAnyChangeOrigins(const TArrayView<const UObject * > InChangeOrigins,const UObject * & OutFirstObjectFound,EPCGIgnoreChangeOriginReason & OutReason) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570461)

<a id="sym-580364"></a>

## UPCGComponent::ResetIgnoredChangeOrigins

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 487 · prototype

```
UE_API void UPCGComponent::ResetIgnoredChangeOrigins(bool bLogIfAnyPresent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570463)

<a id="sym-580365"></a>

## UPCGComponent::IgnoreChangeOriginsDuringGenerationWithScope

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 493 · function

```
void UPCGComponent::IgnoreChangeOriginsDuringGenerationWithScope(const TArrayView<const UObject * > InChangeOriginsToIgnore,Func InFunc)
```

AST с фрагментами · строки 493–508

```
495 Ветка препроцессора — #if WITH_EDITOR
496   Объявляет — UPCGComponent* OriginalComponent = GetOriginalComponent();
497   Вызывает check(OriginalComponent)
499   Вызывает OriginalComponent->StartIgnoringChangeOriginsDuringGeneration(InChangeOriginsToIgnore)
501   Операция — ON_SCOPE_EXIT { OriginalComponent->StopIgnoringChangeOriginsDuringGeneration(InChangeOriginsToIgnore); }
507 Вызывает InFunc()
```

<a id="sym-580366"></a>

## UPCGComponent::IgnoreChangeOriginDuringGenerationWithScope

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 511 · function

```
void UPCGComponent::IgnoreChangeOriginDuringGenerationWithScope(const UObject * InChangeOriginToIgnore,Func InFunc)
```

AST · строки 511–514

```
513 Вызывает IgnoreChangeOriginsDuringGenerationWithScope(TArrayView<const UObject*>(&InChangeOriginToIgnore, 1), std::move(InFunc))
```

<a id="sym-580367"></a>

## UPCGComponent::SetIsPartitioned

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 520 · prototype

```
UE_API void UPCGComponent::SetIsPartitioned(bool bIsNowPartitioned)
```

[Разбор связанной реализации](symbols-0571.md#sym-570284)

Комментарий исходника

```
Utility function (mostly for tests) to properly set the value of bIsComponentPartitioned.
  Will do an immediate cleanup first and then register/unregister the component to the subsystem.
  It's your responsibility after to regenerate the graph if you want to.
```

<a id="sym-580368"></a>

## UPCGComponent::IsPartitioned

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 522 · prototype

```
UE_API bool UPCGComponent::IsPartitioned() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570283)

<a id="sym-580369"></a>

## UPCGComponent::IsLocalComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 523 · function

```
bool UPCGComponent::IsLocalComponent() const
```

AST · строки 523–523

```
523 Возвращает bIsComponentLocal
```

<a id="sym-580370"></a>

## UPCGComponent::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 526 · function

```
bool UPCGComponent::IsManagedByRuntimeGenSystem() const
```

Результат определяет оператор == для левого операнда GenerationTrigger и правого операнда EPCGComponentGenerationTrigger::GenerateAtRuntime.

AST · строки 526–526

```
526 Возвращает GenerationTrigger == EPCGComponentGenerationTrigger::GenerateAtRuntime
```

<a id="sym-580371"></a>

## UPCGComponent::Use2DGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 529 · prototype

```
UE_API bool UPCGComponent::Use2DGrid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570285)

Комментарий исходника

```
Returns true if component should output on a 2D Grid
```

<a id="sym-580372"></a>

## UPCGComponent::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 532 · prototype

```
UE_API FPCGGridDescriptor UPCGComponent::GetGridDescriptor(uint32 GridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570286)

Комментарий исходника

```
Returns a GridDescriptor based on this component for the specified grid size
```

<a id="sym-580373"></a>

## UPCGComponent::MarkAsLocalComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 535 · function

```
void UPCGComponent::MarkAsLocalComponent()
```

Выполняет присваивание bIsComponentLocal из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 535–535

```
535 Записывает в bIsComponentLocal значение true
```

<a id="sym-580374"></a>

## UPCGComponent::SetPropertiesFromOriginal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 538 · prototype

```
UE_API void UPCGComponent::SetPropertiesFromOriginal(const UPCGComponent * Original)
```

[Разбор связанной реализации](symbols-0571.md#sym-570302)

Комментарий исходника

```
Updates internal properties from other component, dirties as required but does not trigger Refresh
```

<a id="sym-580375"></a>

## UPCGComponent::IsInPreviewMode

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 541 · function

```
bool UPCGComponent::IsInPreviewMode() const
```

Результат определяет оператор == для левого операнда CurrentEditingMode и правого операнда EPCGEditorDirtyMode::Preview.

AST · строки 541–541

```
541 Возвращает CurrentEditingMode == EPCGEditorDirtyMode::Preview
```

<a id="sym-580376"></a>

## UPCGComponent::SetEditingMode

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 544 · prototype

```
UE_API void UPCGComponent::SetEditingMode(EPCGEditorDirtyMode InEditingMode,EPCGEditorDirtyMode InSerializedEditingMode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570466)

<a id="sym-580377"></a>

## UPCGComponent::GetEditingMode

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 548 · function

```
EPCGEditorDirtyMode UPCGComponent::GetEditingMode() const
```

AST · строки 548–548

```
548 Возвращает CurrentEditingMode
```

<a id="sym-580378"></a>

## UPCGComponent::GetSerializedEditingMode

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 551 · function

```
EPCGEditorDirtyMode UPCGComponent::GetSerializedEditingMode() const
```

AST · строки 551–551

```
551 Возвращает SerializedEditingMode
```

<a id="sym-580379"></a>

## UPCGComponent::GetSubsystem

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 553 · prototype

```
UE_API UPCGSubsystem * UPCGComponent::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570446)

<a id="sym-580380"></a>

## UPCGComponent::GetGridBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 555 · prototype

```
UE_API FBox UPCGComponent::GetGridBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570435)

<a id="sym-580381"></a>

## UPCGComponent::GetOriginalGridBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 556 · prototype

```
UE_API FBox UPCGComponent::GetOriginalGridBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570437)

<a id="sym-580382"></a>

## UPCGComponent::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 557 · prototype

```
UE_API FBox UPCGComponent::GetLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570439)

<a id="sym-580383"></a>

## UPCGComponent::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 558 · prototype

```
UE_API FBox UPCGComponent::GetOriginalLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570441)

<a id="sym-580384"></a>

## UPCGComponent::GetTotalBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 559 · prototype

```
UE_API FBox UPCGComponent::GetTotalBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570443)

<a id="sym-580385"></a>

## UPCGComponent::GetLastGeneratedBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 561 · function

```
FBox UPCGComponent::GetLastGeneratedBounds() const
```

AST · строки 561–561

```
561 Возвращает LastGeneratedBounds
```

<a id="sym-580386"></a>

## UPCGComponent::CreateActorPCGDataCollection

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 564 · prototype

```
UE_API FPCGDataCollection UPCGComponent::CreateActorPCGDataCollection(AActor * Actor,const UPCGComponent * Component,EPCGDataType InDataFilter,bool bParseActor=true,bool * bOutOptionalSanitizedTagAttributeName=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570428)

Комментарий исходника

```
Builds the PCG data from a given actor and its PCG component, and places it in a data collection with appropriate tags
```

<a id="sym-580387"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 567 · prototype

```
UE_API UPCGData * UPCGComponent::CreateActorPCGData(AActor * Actor,const UPCGComponent * Component,bool bParseActor=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570427)

Комментарий исходника

```
Builds the canonical PCG data from a given actor and its PCG component if any.
```

<a id="sym-580388"></a>

## UPCGComponent::ShouldTrackLandscape

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 572 · prototype

```
UE_API bool UPCGComponent::ShouldTrackLandscape() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570450)

<a id="sym-580389"></a>

## UPCGComponent::IsInspecting

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 575 · prototype

```
UE_API bool UPCGComponent::IsInspecting() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570389)

<a id="sym-580390"></a>

## UPCGComponent::EnableInspection

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 578 · prototype

```
UE_API void UPCGComponent::EnableInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570390)

<a id="sym-580391"></a>

## UPCGComponent::DisableInspection

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 581 · prototype

```
UE_API void UPCGComponent::DisableInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570391)

<a id="sym-580392"></a>

## UPCGComponent::StoreInspectionData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 584 · prototype

```
UE_API void UPCGComponent::StoreInspectionData(const FPCGStack * InStack,const UPCGNode * InNode,const PCGUtils::FCallTime * InTimer,const FPCGDataCollection & InInputData,const FPCGDataCollection & InOutputData,bool bUsedCache)
```

[Разбор связанной реализации](symbols-0571.md#sym-570398)

<a id="sym-580393"></a>

## UPCGComponent::GetInspectionData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 587 · prototype

```
UE_API const FPCGDataCollection * UPCGComponent::GetInspectionData(const FPCGStack & InStack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570399)

<a id="sym-580394"></a>

## UPCGComponent::ClearInspectionData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 590 · prototype

```
UE_API void UPCGComponent::ClearInspectionData(bool bClearPerNodeExecutionData=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570400)

<a id="sym-580395"></a>

## UPCGComponent::WasNodeExecuted

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 593 · prototype

```
UE_API bool UPCGComponent::WasNodeExecuted(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570397)

<a id="sym-580396"></a>

## UPCGComponent::NotifyNodeExecuted

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 596 · prototype

```
UE_API void UPCGComponent::NotifyNodeExecuted(const UPCGNode * InNode,const FPCGStack * InStack,const PCGUtils::FCallTime * InTimer,bool bNodeUsedCache)
```

[Разбор связанной реализации](symbols-0571.md#sym-570392)

<a id="sym-580397"></a>

## UPCGComponent::NodeExecutedNotificationData::NodeExecutedNotificationData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 600 · function

```
UPCGComponent::NodeExecutedNotificationData::NodeExecutedNotificationData(const FPCGStack & InStack,const PCGUtils::FCallTime & InTimer)
```

AST · строки 600–600

```
600 Инициализирует — : Stack(InStack), Timer(InTimer)
600 Пустое тело функции.
```

<a id="sym-580398"></a>

## UPCGComponent::GetTypeHash

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 602 · function

```
uint32 UPCGComponent::GetTypeHash(const NodeExecutedNotificationData & NotifData)
```

Возвращает результат GetTypeHash с аргументами NotifData.Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает GetTypeHash(NotifData.Stack)
```

<a id="sym-580399"></a>

## UPCGComponent::NodeExecutedNotificationData::operator ==

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 603 · function

```
bool UPCGComponent::NodeExecutedNotificationData::operator ==(const NodeExecutedNotificationData & OtherNotifData) const
```

Результат определяет оператор == для левого операнда Stack и правого операнда OtherNotifData.Stack.

AST · строки 603–603

```
603 Возвращает Stack == OtherNotifData.Stack
```

<a id="sym-580400"></a>

## UPCGComponent::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 611 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TMap<TObjectKey<const UPCGNode>,TSet<NodeExecutedNotificationData>> UPCGComponent::GetExecutedNodeStacks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-580401"></a>

## UPCGComponent::GetGridDescriptorInternal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 617 · prototype

```
FPCGGridDescriptor UPCGComponent::GetGridDescriptorInternal(uint32 GridSize,bool bRuntimeHashUpdate) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570287)

<a id="sym-580402"></a>

## UPCGComponent::RefreshSchedulingPolicy

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 619 · prototype

```
UE_API void UPCGComponent::RefreshSchedulingPolicy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570429)

<a id="sym-580403"></a>

## UPCGComponent::PurgeUnlinkedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 622 · prototype

```
UE_API void UPCGComponent::PurgeUnlinkedResources(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0571.md#sym-570325)

Комментарий исходника

```
Purges Actors and Components generated by PCG but are no longer managed by any PCG Component
```

<a id="sym-580404"></a>

## UPCGComponent::ExecutePreGraph

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 668 · prototype

```
void UPCGComponent::ExecutePreGraph(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570430)

<a id="sym-580405"></a>

## UPCGComponent::CreatePCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 670 · prototype

```
UE_API UPCGData * UPCGComponent::CreatePCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570431)

<a id="sym-580406"></a>

## UPCGComponent::CreateInputPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 671 · prototype

```
UE_API UPCGData * UPCGComponent::CreateInputPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570433)

<a id="sym-580407"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 672 · prototype

```
UE_API UPCGData * UPCGComponent::CreateActorPCGData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570425)

<a id="sym-580408"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 673 · prototype

```
UE_API UPCGData * UPCGComponent::CreateActorPCGData(AActor * Actor,bool bParseActor=true) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570426)

<a id="sym-580409"></a>

## UPCGComponent::CreateLandscapePCGData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 674 · prototype

```
UE_API UPCGData * UPCGComponent::CreateLandscapePCGData(bool bHeightOnly) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570432)

<a id="sym-580410"></a>

## UPCGComponent::IsLandscapeCachedDataDirty

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 675 · prototype

```
UE_API bool UPCGComponent::IsLandscapeCachedDataDirty(const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570434)

<a id="sym-580411"></a>

## UPCGComponent::ShouldGenerate

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 677 · prototype

```
UE_API bool UPCGComponent::ShouldGenerate(bool bForce,EPCGComponentGenerationTrigger RequestedGenerationTrigger) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570301)

<a id="sym-580412"></a>

## UPCGComponent::GenerateInternal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 680 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateInternal(bool bForce,uint32 Grid,EPCGComponentGenerationTrigger RequestedGenerationTrigger,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570313)

Комментарий исходника

```
Internal call that allows to delay a Generate/Cleanup call, chain with dependencies and keep track of the task id created. This task id is also returned.
```

<a id="sym-580413"></a>

## UPCGComponent::CreateGenerateTask

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 683 · prototype

```
UE_API FPCGTaskId UPCGComponent::CreateGenerateTask(bool bForce,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570314)

Комментарий исходника

```
Internal call to create tasks to generate the component. If there is nothing to do, an invalid task id will be returned. Should only be used by the subsystem.
```

<a id="sym-580414"></a>

## UPCGComponent::CreateCleanupTask

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 686 · prototype

```
UE_API FPCGTaskId UPCGComponent::CreateCleanupTask(bool bRemoveComponents,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570349)

Комментарий исходника

```
Internal call to create tasks to cleanup the component. If there is nothing to do, an invalid task id will be returned. Should only be used by the subsystem.
```

<a id="sym-580415"></a>

## UPCGComponent::PostProcessGraph

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 688 · prototype

```
UE_API void UPCGComponent::PostProcessGraph(const FBox & InNewBounds,bool bInGenerated,FPCGContext * Context)
```

[Разбор связанной реализации](symbols-0571.md#sym-570315)

<a id="sym-580416"></a>

## UPCGComponent::CallPostGenerateFunctions

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 689 · prototype

```
UE_API void UPCGComponent::CallPostGenerateFunctions(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570320)

<a id="sym-580417"></a>

## UPCGComponent::PostCleanupGraph

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 690 · prototype

```
UE_API void UPCGComponent::PostCleanupGraph(bool bRemoveComponents)
```

[Разбор связанной реализации](symbols-0571.md#sym-570321)

<a id="sym-580418"></a>

## UPCGComponent::OnProcessGraphAborted

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 691 · prototype

```
UE_API void UPCGComponent::OnProcessGraphAborted(bool bQuiet=false,bool bCleanupUnusedResources=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570322)

<a id="sym-580419"></a>

## UPCGComponent::CleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 692 · prototype

```
UE_API void UPCGComponent::CleanupUnusedManagedResources()
```

[Разбор связанной реализации](symbols-0571.md#sym-570352)

<a id="sym-580420"></a>

## UPCGComponent::ClearGraphGeneratedOutput

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 693 · prototype

```
UE_API void UPCGComponent::ClearGraphGeneratedOutput(bool bClearLoadedPreviewData=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570353)

<a id="sym-580421"></a>

## UPCGComponent::MoveResourcesToNewActor

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 694 · prototype

```
UE_API bool UPCGComponent::MoveResourcesToNewActor(const FPCGMoveResourceParams & Params,bool bCreateChild)
```

[Разбор связанной реализации](symbols-0571.md#sym-570347)

<a id="sym-580422"></a>

## UPCGComponent::GetManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 697 · prototype

```
UE_API void UPCGComponent::GetManagedResources(TArray<TObjectPtr<UPCGManagedResource>> & Resources) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570465)

Комментарий исходника

```
Called as part of the RerunConstructionScript, just takes resources as-is, assumes current state is empty + the resources have been retargeted if needed
```

<a id="sym-580423"></a>

## UPCGComponent::SetManagedResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 698 · prototype

```
UE_API void UPCGComponent::SetManagedResources(const TArray<TObjectPtr<UPCGManagedResource>> & Resources)
```

[Разбор связанной реализации](symbols-0571.md#sym-570464)

<a id="sym-580424"></a>

## UPCGComponent::RefreshAfterGraphChanged

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 700 · prototype

```
UE_API void UPCGComponent::RefreshAfterGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570373)

<a id="sym-580425"></a>

## UPCGComponent::OnGraphChanged

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 701 · prototype

```
UE_API void UPCGComponent::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570372)

<a id="sym-580426"></a>

## UPCGComponent::OnManagedResourceAdded

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 703 · prototype

```
UE_API void UPCGComponent::OnManagedResourceAdded(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0571.md#sym-570293)

<a id="sym-580427"></a>

## UPCGComponent::Modify

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 708 · prototype

```
UE_API bool UPCGComponent::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570381)

<a id="sym-580428"></a>

## UPCGComponent::PreEditChange

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 711 · prototype

```
UE_API void UPCGComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0571.md#sym-570374)

<a id="sym-580429"></a>

## UPCGComponent::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 712 · prototype

```
UE_API void UPCGComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570375)

<a id="sym-580430"></a>

## UPCGComponent::PreEditUndo

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 713 · prototype

```
UE_API void UPCGComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0571.md#sym-570384)

<a id="sym-580431"></a>

## UPCGComponent::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 714 · prototype

```
UE_API void UPCGComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0571.md#sym-570385)

<a id="sym-580432"></a>

## UPCGComponent::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 715 · prototype

```
UE_API void UPCGComponent::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-0571.md#sym-570383)

<a id="sym-580433"></a>

## UPCGComponent::FactoryTransactionAnnotation

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 718 · prototype

```
UE_API TSharedPtr<ITransactionObjectAnnotation> UPCGComponent::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570382)

<a id="sym-580434"></a>

## UPCGComponent::SetupCallbacksOnCreation

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 722 · prototype

```
UE_API void UPCGComponent::SetupCallbacksOnCreation()
```

[Разбор связанной реализации](symbols-0571.md#sym-570364)

Комментарий исходника

```
Sets up actor, tracking, landscape and graph callbacks
```

<a id="sym-580435"></a>

## UPCGComponent::UpdateTrackingCache

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 725 · prototype

```
UE_API bool UPCGComponent::UpdateTrackingCache(TArray<FPCGSelectionKey> * OptionalChangedKeys=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570386)

Комментарий исходника

```
Returns true if something changed in the tracking.
```

<a id="sym-580436"></a>

## UPCGComponent::ApplyToEachSettings

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 728 · prototype

```
UE_API void UPCGComponent::ApplyToEachSettings(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570447)

Комментарий исходника

```
Apply a function to all settings that track a given key.
```

<a id="sym-580437"></a>

## UPCGComponent::GatherTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 731 · prototype

```
UE_API TArray<FPCGSelectionKey> UPCGComponent::GatherTrackingKeys() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570448)

Комментарий исходника

```
Return all the keys tracked by the component (statically and dynamically).
```

<a id="sym-580438"></a>

## UPCGComponent::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 734 · prototype

```
UE_API bool UPCGComponent::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570449)

Комментарий исходника

```
Return true if the key is tracked, and if so, bOutIsCulled will contains if the key is culled or not.
```

<a id="sym-580439"></a>

## UPCGComponent::UpdateDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 737 · prototype

```
UE_API void UPCGComponent::UpdateDynamicTracking()
```

[Разбор связанной реализации](symbols-0571.md#sym-570454)

Комментарий исходника

```
Compare the temp map to the stored map for dynamic tracking and register/unregister accordingly. If it is a local component, it will push the info to the original.
```

<a id="sym-580440"></a>

## UPCGComponent::MarkResourcesAsTransientOnLoad

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 739 · prototype

```
UE_API void UPCGComponent::MarkResourcesAsTransientOnLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570468)

<a id="sym-580441"></a>

## UPCGComponent::DeletePreviewResources

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 740 · prototype

```
UE_API bool UPCGComponent::DeletePreviewResources()
```

[Разбор связанной реализации](symbols-0571.md#sym-570467)

<a id="sym-580442"></a>

## UPCGComponent::GetManagedActorPaths

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 742 · prototype

```
UE_API TArray<TSoftObjectPtr<AActor>> UPCGComponent::GetManagedActorPaths(AActor * InActor)
```

[Разбор связанной реализации](symbols-0571.md#sym-570472)

<a id="sym-580443"></a>

## UPCGComponent::UpdateRuntimeGridDescriptorHash

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 744 · prototype

```
UE_API void UPCGComponent::UpdateRuntimeGridDescriptorHash()
```

[Разбор связанной реализации](symbols-0571.md#sym-570380)

<a id="sym-580444"></a>

## UPCGComponent::GetGridBounds

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 747 · prototype

```
UE_API FBox UPCGComponent::GetGridBounds(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570445)

<a id="sym-580445"></a>

## UPCGComponent::SetGraphInterfaceLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 856 · prototype

```
UE_API void UPCGComponent::SetGraphInterfaceLocal(UPCGGraphInterface * InGraphInterface)
```

[Разбор связанной реализации](symbols-0571.md#sym-570291)

Комментарий исходника

```
Will set the given graph interface into our owned graph instance. Must not be used on local components.
```

<a id="sym-580446"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 873 · prototype

```
UE_API void UPCGComponent::GenerateLocal(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid=EPCGHiGenGrid::Uninitialized,const TArray<FPCGTaskId> & Dependencies={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570307)

<a id="sym-580447"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 875 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid)
```

[Разбор связанной реализации](symbols-0571.md#sym-570311)

<a id="sym-580448"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 877 · prototype

```
UE_API FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0571.md#sym-570312)

<a id="sym-580449"></a>

## UPCGComponent::GetGenerationGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 879 · function

```
EPCGHiGenGrid UPCGComponent::GetGenerationGrid() const
```

AST · строки 879–879

```
879 Возвращает PCGHiGenGrid::GridSizeToGrid(GetGenerationGridSize())
```

<a id="sym-580450"></a>

## UPCGComponent::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 881 · function

```
double UPCGComponent::GetGenerationRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 881–881

```
881 Возвращает GetGenerationRadiusFromGrid(PCGHiGenGrid::GridToGridSize(Grid))
```

<a id="sym-580451"></a>

## UPCGComponent::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 883 · function

```
double UPCGComponent::GetCleanupRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 883–883

```
883 Возвращает GetCleanupRadiusFromGrid(PCGHiGenGrid::GridToGridSize(Grid))
```

<a id="sym-580452"></a>

## FPCGComponentInstanceData::FPCGComponentInstanceData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 922 · prototype

```
FPCGComponentInstanceData::FPCGComponentInstanceData()
```

Явное объявление · строки 922–922

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580453"></a>

## FPCGComponentInstanceData::FPCGComponentInstanceData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 923 · prototype

```
FPCGComponentInstanceData::FPCGComponentInstanceData(const UPCGComponent * InSourceComponent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570474)

<a id="sym-580454"></a>

## FPCGComponentInstanceData::ContainsData

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 926 · prototype

```
bool FPCGComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570476)

<a id="sym-580455"></a>

## FPCGComponentInstanceData::ApplyToComponent

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 927 · prototype

```
void FPCGComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0571.md#sym-570477)

<a id="sym-580456"></a>

## FPCGComponentInstanceData::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGComponent.h, строка 928 · prototype

```
void FPCGComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570479)

<a id="sym-580457"></a>

## FPCGComponentExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 14 · prototype

```
UPCGData * FPCGComponentExecutionState::GetSelfData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570480)

<a id="sym-580458"></a>

## FPCGComponentExecutionState::GetSeed

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 15 · prototype

```
int32 FPCGComponentExecutionState::GetSeed() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570481)

<a id="sym-580459"></a>

## FPCGComponentExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 16 · prototype

```
FString FPCGComponentExecutionState::GetDebugName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570482)

<a id="sym-580460"></a>

## FPCGComponentExecutionState::GetTransform

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 17 · prototype

```
FTransform FPCGComponentExecutionState::GetTransform() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570483)

<a id="sym-580461"></a>

## FPCGComponentExecutionState::GetOriginalTransform

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 18 · prototype

```
FTransform FPCGComponentExecutionState::GetOriginalTransform() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570484)

<a id="sym-580462"></a>

## FPCGComponentExecutionState::GetWorld

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 19 · prototype

```
UWorld * FPCGComponentExecutionState::GetWorld() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570485)

<a id="sym-580463"></a>

## FPCGComponentExecutionState::GetTarget

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 20 · prototype

```
UObject * FPCGComponentExecutionState::GetTarget() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570486)

<a id="sym-580464"></a>

## FPCGComponentExecutionState::IsActive

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 21 · prototype

```
bool FPCGComponentExecutionState::IsActive() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570487)

<a id="sym-580465"></a>

## FPCGComponentExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 22 · prototype

```
bool FPCGComponentExecutionState::HasAuthority() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570488)

<a id="sym-580466"></a>

## FPCGComponentExecutionState::GetBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 23 · prototype

```
FBox FPCGComponentExecutionState::GetBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570489)

<a id="sym-580467"></a>

## FPCGComponentExecutionState::GetOriginalBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 24 · prototype

```
FBox FPCGComponentExecutionState::GetOriginalBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570490)

<a id="sym-580468"></a>

## FPCGComponentExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 25 · prototype

```
FBox FPCGComponentExecutionState::GetLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570491)

<a id="sym-580469"></a>

## FPCGComponentExecutionState::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 26 · prototype

```
FBox FPCGComponentExecutionState::GetOriginalLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570492)

<a id="sym-580470"></a>

## FPCGComponentExecutionState::GetTotalBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 27 · prototype

```
FBox FPCGComponentExecutionState::GetTotalBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570493)

<a id="sym-580471"></a>

## FPCGComponentExecutionState::Use2DGrid

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 28 · prototype

```
bool FPCGComponentExecutionState::Use2DGrid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570494)

<a id="sym-580472"></a>

## FPCGComponentExecutionState::GetGraph

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 29 · prototype

```
UPCGGraph * FPCGComponentExecutionState::GetGraph() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570495)

<a id="sym-580473"></a>

## FPCGComponentExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 30 · prototype

```
UPCGGraphInstance * FPCGComponentExecutionState::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570496)

<a id="sym-580474"></a>

## FPCGComponentExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 31 · prototype

```
void FPCGComponentExecutionState::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

[Разбор связанной реализации](symbols-0571.md#sym-570497)

<a id="sym-580475"></a>

## FPCGComponentExecutionState::Cancel

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 32 · prototype

```
void FPCGComponentExecutionState::Cancel()
```

[Разбор связанной реализации](symbols-0571.md#sym-570498)

<a id="sym-580476"></a>

## FPCGComponentExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 33 · prototype

```
bool FPCGComponentExecutionState::IsGenerating() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570499)

<a id="sym-580477"></a>

## FPCGComponentExecutionState::IsGenerated

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 34 · prototype

```
bool FPCGComponentExecutionState::IsGenerated() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570500)

<a id="sym-580478"></a>

## FPCGComponentExecutionState::GetGeneratedBounds

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 35 · prototype

```
FBox FPCGComponentExecutionState::GetGeneratedBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570501)

<a id="sym-580479"></a>

## FPCGComponentExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 36 · prototype

```
void FPCGComponentExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570502)

<a id="sym-580480"></a>

## FPCGComponentExecutionState::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 37 · prototype

```
bool FPCGComponentExecutionState::IsManagedByRuntimeGenSystem() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570503)

<a id="sym-580481"></a>

## FPCGComponentExecutionState::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 38 · prototype

```
const UPCGSchedulingPolicyBase * FPCGComponentExecutionState::GetRuntimeGenSchedulingPolicy() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570504)

<a id="sym-580482"></a>

## FPCGComponentExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 39 · prototype

```
const FPCGRuntimeGenerationRadii & FPCGComponentExecutionState::GetGenerationRadii() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570505)

<a id="sym-580483"></a>

## FPCGComponentExecutionState::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 40 · prototype

```
double FPCGComponentExecutionState::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570506)

<a id="sym-580484"></a>

## FPCGComponentExecutionState::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 41 · prototype

```
double FPCGComponentExecutionState::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570507)

<a id="sym-580485"></a>

## FPCGComponentExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 42 · prototype

```
IPCGGraphExecutionSource * FPCGComponentExecutionState::GetOriginalSource() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570508)

<a id="sym-580486"></a>

## FPCGComponentExecutionState::GetLocalSource

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 43 · prototype

```
IPCGGraphExecutionSource * FPCGComponentExecutionState::GetLocalSource(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570509)

<a id="sym-580487"></a>

## FPCGComponentExecutionState::IsPartitioned

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 44 · prototype

```
bool FPCGComponentExecutionState::IsPartitioned() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570510)

<a id="sym-580488"></a>

## FPCGComponentExecutionState::IsLocalSource

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 45 · prototype

```
bool FPCGComponentExecutionState::IsLocalSource() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570511)

<a id="sym-580489"></a>

## FPCGComponentExecutionState::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 46 · prototype

```
FPCGGridDescriptor FPCGComponentExecutionState::GetGridDescriptor(uint32 InGridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570512)

<a id="sym-580490"></a>

## FPCGComponentExecutionState::GetGenerationGridSize

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 47 · prototype

```
uint32 FPCGComponentExecutionState::GetGenerationGridSize() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570513)

<a id="sym-580491"></a>

## FPCGComponentExecutionState::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 48 · prototype

```
FIntVector FPCGComponentExecutionState::GetGenerationGridCoords() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570514)

<a id="sym-580492"></a>

## FPCGComponentExecutionState::IsInPreviewMode

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 49 · prototype

```
bool FPCGComponentExecutionState::IsInPreviewMode() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570515)

<a id="sym-580493"></a>

## FPCGComponentExecutionState::GetGenerationTaskId

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 50 · prototype

```
FPCGTaskId FPCGComponentExecutionState::GetGenerationTaskId() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570516)

<a id="sym-580494"></a>

## FPCGComponentExecutionState::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 51 · prototype

```
void FPCGComponentExecutionState::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570517)

<a id="sym-580495"></a>

## FPCGComponentExecutionState::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 52 · prototype

```
const FPCGDataCollection * FPCGComponentExecutionState::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570518)

<a id="sym-580496"></a>

## FPCGComponentExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 53 · prototype

```
FPCGManagedResourceContainer * FPCGComponentExecutionState::GetManagedResourceContainer()
```

[Разбор связанной реализации](symbols-0571.md#sym-570520)

<a id="sym-580497"></a>

## FPCGComponentExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 54 · prototype

```
FTransactionallySafeCriticalSection * FPCGComponentExecutionState::GetManagedResourceContainerLock()
```

[Разбор связанной реализации](symbols-0571.md#sym-570521)

<a id="sym-580498"></a>

## FPCGComponentExecutionState::OnManagedResourceAdded

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 55 · prototype

```
void FPCGComponentExecutionState::OnManagedResourceAdded(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0571.md#sym-570519)

<a id="sym-580499"></a>

## FPCGComponentExecutionState::Generate

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 56 · prototype

```
FPCGTaskId FPCGComponentExecutionState::Generate(const FGenerateParams & InGenerateParams={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570522)

<a id="sym-580500"></a>

## FPCGComponentExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 57 · prototype

```
FPCGSourceDataContainer * FPCGComponentExecutionState::GetSourceDataContainer()
```

[Разбор связанной реализации](symbols-0571.md#sym-570523)

<a id="sym-580501"></a>

## FPCGComponentExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 58 · prototype

```
const FPCGSourceDataContainer * FPCGComponentExecutionState::GetSourceDataContainer() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570524)

<a id="sym-580502"></a>

## FPCGComponentExecutionState::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 61 · prototype

```
FPCGTaskId FPCGComponentExecutionState::GenerateLocalGetTaskId(EPCGHiGenGrid Grid=EPCGHiGenGrid::Uninitialized)
```

[Разбор связанной реализации](symbols-0571.md#sym-570525)

<a id="sym-580503"></a>

## FPCGComponentExecutionState::Cleanup

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 63 · prototype

```
FPCGTaskId FPCGComponentExecutionState::Cleanup(const FCleanupParams & InCleanupParams={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570526)

<a id="sym-580504"></a>

## FPCGComponentExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 66 · prototype

```
const PCGUtils::FExtraCapture & FPCGComponentExecutionState::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570527)

<a id="sym-580505"></a>

## FPCGComponentExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 67 · prototype

```
PCGUtils::FExtraCapture & FPCGComponentExecutionState::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0571.md#sym-570528)

<a id="sym-580506"></a>

## FPCGComponentExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 69 · prototype

```
const FPCGGraphExecutionInspection & FPCGComponentExecutionState::GetInspection() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570529)

<a id="sym-580507"></a>

## FPCGComponentExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 70 · prototype

```
FPCGGraphExecutionInspection & FPCGComponentExecutionState::GetInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570530)

<a id="sym-580508"></a>

## FPCGComponentExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 74 · prototype

```
void FPCGComponentExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

[Разбор связанной реализации](symbols-0571.md#sym-570531)

<a id="sym-580509"></a>

## FPCGComponentExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 75 · prototype

```
void FPCGComponentExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570532)

<a id="sym-580510"></a>

## FPCGComponentExecutionState::GatherTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 76 · prototype

```
TArray<FPCGSelectionKey> FPCGComponentExecutionState::GatherTrackingKeys() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570533)

<a id="sym-580511"></a>

## FPCGComponentExecutionState::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 77 · prototype

```
bool FPCGComponentExecutionState::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570534)

<a id="sym-580512"></a>

## FPCGComponentExecutionState::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 78 · prototype

```
void FPCGComponentExecutionState::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570535)

<a id="sym-580513"></a>

## FPCGComponentExecutionState::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 79 · prototype

```
void FPCGComponentExecutionState::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

[Разбор связанной реализации](symbols-0571.md#sym-570536)

<a id="sym-580514"></a>

## FPCGComponentExecutionState::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 80 · prototype

```
void FPCGComponentExecutionState::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570537)

<a id="sym-580515"></a>

## FPCGComponentExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 82 · prototype

```
bool FPCGComponentExecutionState::IsRefreshInProgress() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570538)

<a id="sym-580516"></a>

## FPCGComponentExecutionState::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 83 · prototype

```
bool FPCGComponentExecutionState::WasGeneratedThisSession() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570539)

<a id="sym-580517"></a>

## FPCGComponentExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Public/PCGComponentExecutionState.h, строка 84 · prototype

```
FPCGDynamicTrackingPriority FPCGComponentExecutionState::GetDynamicTrackingPriority() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570540)

<a id="sym-580518"></a>

## PCGContextHelpers::GetInputSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 39 · function

```
const SettingsType * PCGContextHelpers::GetInputSettings(const UPCGNode * Node,const FPCGDataCollection & InputData)
```

AST · строки 39–49

```
41 Если (Node && Node->GetSettings())
43   Возвращает Cast<SettingsType>(InputData.GetSettings(Node->GetSettings()))
45 Иначе
47   Возвращает InputData.GetSettings<SettingsType>()
```

<a id="sym-580519"></a>

## FPCGContextHandle::FPCGContextHandle

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 67 · function

```
FPCGContextHandle::FPCGContextHandle(FPCGContext * InContext)
```

AST · строки 67–70

```
68 Инициализирует — : Context(InContext)
69 Пустое тело функции.
```

<a id="sym-580520"></a>

## FPCGContextHandle::~FPCGContextHandle

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 72 · prototype

```
UE_API FPCGContextHandle::~FPCGContextHandle()
```

[Разбор связанной реализации](symbols-0571.md#sym-570542)

<a id="sym-580521"></a>

## FPCGContextHandle::GetContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 74 · function

```
FPCGContext * FPCGContextHandle::GetContext()
```

AST · строки 74–74

```
74 Возвращает Context
```

<a id="sym-580522"></a>

## FPCGContext::FPCGContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 106 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGContext::FPCGContext()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580523"></a>

## FPCGContext::FPCGContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 107 · prototype

```
FPCGContext::FPCGContext(const FPCGContext &)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580524"></a>

## FPCGContext::FPCGContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 108 · prototype

```
FPCGContext::FPCGContext(FPCGContext &&)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580525"></a>

## FPCGContext::operator =

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 109 · prototype

```
FPCGContext & FPCGContext::operator =(const FPCGContext &)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580526"></a>

## FPCGContext::operator =

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 110 · prototype

```
FPCGContext & FPCGContext::operator =(FPCGContext &&)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580527"></a>

## FPCGContext::~FPCGContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 113 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API FPCGContext::~FPCGContext()
```

[Разбор связанной реализации](symbols-0571.md#sym-570541)

<a id="sym-580528"></a>

## FPCGContext::InitFromParams

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 115 · prototype

```
UE_API void FPCGContext::InitFromParams(const FPCGInitializeElementParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570543)

<a id="sym-580529"></a>

## FPCGContext::GetStack

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 145 · function

```
const FPCGStack * FPCGContext::GetStack() const
```

Возвращает результат StackHandle.GetStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает StackHandle.GetStack()
```

<a id="sym-580530"></a>

## FPCGContext::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 150 · function

```
bool FPCGContext::CanExecuteOnlyOnMainThread() const
```

AST · строки 150–150

```
150 Возвращает bMustRunOnMainThread
```

<a id="sym-580531"></a>

## FPCGContext::RequestToRunOnMainThread

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 151 · function

```
void FPCGContext::RequestToRunOnMainThread()
```

Выполняет присваивание bMustRunOnMainThread из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в bMustRunOnMainThread значение true
```

<a id="sym-580532"></a>

## FPCGContext::GetInputSettingsInterface

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 153 · prototype

```
UE_API const UPCGSettingsInterface * FPCGContext::GetInputSettingsInterface() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570553)

<a id="sym-580533"></a>

## FPCGContext::InitializeSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 157 · prototype

```
UE_API void FPCGContext::InitializeSettings(bool bSkipPostLoad=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570555)

Комментарий исходника

```
After initializing the context, we can call this method to prepare for parameter override
It will create a copy of the original settings if there is indeed a possible override.
```

<a id="sym-580534"></a>

## FPCGContext::IsInitializingSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 159 · prototype

```
UE_API bool FPCGContext::IsInitializingSettings()
```

[Разбор связанной реализации](symbols-0571.md#sym-570554)

<a id="sym-580535"></a>

## FPCGContext::OverrideSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 163 · prototype

```
UE_API void FPCGContext::OverrideSettings()
```

[Разбор связанной реализации](symbols-0571.md#sym-570556)

Комментарий исходника

```
If we any any parameter override, it will read from the params and override matching values
in the settings copy.
```

<a id="sym-580536"></a>

## FPCGContext::IsValueOverriden

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 166 · prototype

```
UE_API bool FPCGContext::IsValueOverriden(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570559)

Комментарий исходника

```
Returns true if the given property has been overriden
```

<a id="sym-580537"></a>

## FPCGContext::IsValueOverriden

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 167 · prototype

```
UE_API bool FPCGContext::IsValueOverriden(const TArrayView<const FName> & PropertyNameChain) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570557)

<a id="sym-580538"></a>

## FPCGContext::GetSeed

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 170 · prototype

```
UE_API int FPCGContext::GetSeed() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570548)

Комментарий исходника

```
Return the seed, possibly overriden by params, and combined with the source component (if any).
```

<a id="sym-580539"></a>

## FPCGContext::NewObject_AnyThread

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 174 · function

```
T * FPCGContext::NewObject_AnyThread(FPCGContext * Context,Args &&...InArgs)
```

AST · строки 174–178

```
176 Вызывает ensure(Context != nullptr || IsInGameThread())
177 Возвращает Context ? Context->NewObject_AnyThread_Impl<T>(std::forward<Args>(InArgs)...) : ::NewObject<T>(std::forward<Args>(InArgs)...)
```

<a id="sym-580540"></a>

## FPCGContext::NewPointData_AnyThread

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 181 · prototype

```
UE_API UPCGBasePointData * FPCGContext::NewPointData_AnyThread(FPCGContext * Context)
```

[Разбор связанной реализации](symbols-0571.md#sym-570544)

Комментарий исходника

```
Temporary so that we can toggle between UPCGPointData and UPCGPointArrayData with a CVar
```

<a id="sym-580541"></a>

## FPCGContext::GetDefaultPointDataClass

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 183 · prototype

```
UE_API TSubclassOf<UPCGBasePointData> FPCGContext::GetDefaultPointDataClass()
```

[Разбор связанной реализации](symbols-0571.md#sym-570545)

Комментарий исходника

```
Like NewPointData_AnyThread, gets the class used for point data depending on the same CVar
```

<a id="sym-580542"></a>

## FPCGContext::ContainsAsyncObject

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 185 · function

```
bool FPCGContext::ContainsAsyncObject(const UObject * InAsyncObject)
```

Возвращает результат AsyncObjects.Contains с аргументами InAsyncObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает AsyncObjects.Contains(InAsyncObject)
```

<a id="sym-580543"></a>

## FPCGContext::GetInputSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 190 · function

```
const SettingsType * FPCGContext::GetInputSettings() const
```

AST · строки 190–193

```
192 Возвращает SettingsWithOverride ? Cast<SettingsType>(SettingsWithOverride) : GetOriginalSettings<SettingsType>()
```

<a id="sym-580544"></a>

## FPCGContext::GetMutableInputSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 198 · function

```
SettingsType * FPCGContext::GetMutableInputSettings()
```

AST · строки 198–201

```
200 Возвращает SettingsWithOverride ? Cast<SettingsType>(SettingsWithOverride) : nullptr
```

<a id="sym-580545"></a>

## FPCGContext::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 203 · prototype

```
UE_API FPCGTaskId FPCGContext::GetGraphExecutionTaskId() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570546)

<a id="sym-580546"></a>

## FPCGContext::GetTaskName

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 205 · prototype

```
UE_API FString FPCGContext::GetTaskName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570547)

<a id="sym-580547"></a>

## FPCGContext::GetComponentName

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 208 · prototype

```
UE_API FString FPCGContext::GetComponentName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570549)

<a id="sym-580548"></a>

## FPCGContext::GetExecutionSourceName

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 210 · prototype

```
UE_API FString FPCGContext::GetExecutionSourceName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570550)

<a id="sym-580549"></a>

## FPCGContext::ShouldStop

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 212 · function

```
bool FPCGContext::ShouldStop() const
```

Возвращает результат AsyncState.ShouldStop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает AsyncState.ShouldStop()
```

<a id="sym-580550"></a>

## FPCGContext::GetTargetActor

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 215 · prototype

```
UE_API AActor * FPCGContext::GetTargetActor(const UPCGSpatialData * InSpatialData) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570551)

Комментарий исходника

```
Will eventually be deprecated in favor of GetExecutionTarget/GetTypedExecutionTarget
```

<a id="sym-580551"></a>

## FPCGContext::GetExecutionTarget

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 217 · prototype

```
UE_API UObject * FPCGContext::GetExecutionTarget() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570552)

<a id="sym-580552"></a>

## FPCGContext::GetTypedExecutionTarget

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 220 · function

```
TargetType * FPCGContext::GetTypedExecutionTarget() const
```

AST · строки 220–223

```
222 Возвращает Cast<TargetType>(GetExecutionTarget())
```

<a id="sym-580553"></a>

## FPCGContext::TimeSliceIsEnabled

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 226 · function

```
bool FPCGContext::TimeSliceIsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–226

```
226 Возвращает false
```

<a id="sym-580554"></a>

## FPCGContext::IsComputeContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 229 · function

```
bool FPCGContext::IsComputeContext() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–229

```
229 Возвращает false
```

<a id="sym-580555"></a>

## FPCGContext::LogVisual

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 233 · prototype

```
UE_API void FPCGContext::LogVisual(ELogVerbosity::Type InVerbosity,const FText & InMessage) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570561)

Комментарий исходника

```
Log warnings and errors to be displayed on node in graph editor.
```

<a id="sym-580556"></a>

## FPCGContext::HasVisualLogs

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 236 · prototype

```
UE_API bool FPCGContext::HasVisualLogs() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570562)

Комментарий исходника

```
True if any issues were logged during last execution.
```

<a id="sym-580557"></a>

## FPCGContext::IsExecutingGraphInspected

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 239 · prototype

```
UE_API bool FPCGContext::IsExecutingGraphInspected() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570563)

Комментарий исходника

```
Whether the graph for the current frame in the execution stack is selected for debugging in the graph editor.
```

<a id="sym-580558"></a>

## FPCGContext::GetDebugDisplayActor

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 242 · prototype

```
UE_API AActor * FPCGContext::GetDebugDisplayActor() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570564)

Комментарий исходника

```
Returns the proper actor to do debug visualization.
```

<a id="sym-580559"></a>

## FPCGContext::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 248 · prototype

```
UE_API void FPCGContext::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570565)

Комментарий исходника

```
Implementation note: this is NOT the same as a struct using WithAddStructReferencedObjects since we are not holding contexts
in properties in any case. This will be called from the graph executor when needed and is implemented to look like normal reference traversal.
```

<a id="sym-580560"></a>

## FPCGContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 250 · function

```
void FPCGContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-580561"></a>

## FPCGContext::GetOriginalSettings

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 254 · function

```
const SettingsType * FPCGContext::GetOriginalSettings() const
```

AST · строки 254–257

```
256 Возвращает PCGContextHelpers::GetInputSettings<SettingsType>(Node, InputData)
```

<a id="sym-580562"></a>

## FPCGContext::GetOrCreateHandle

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 260 · function

```
TWeakPtr<FPCGContextHandle> FPCGContext::GetOrCreateHandle()
```

AST · строки 260–268

```
262 Если (!Handle)
264   Записывает в Handle значение MakeShared<FPCGContextHandle>(this)
267 Возвращает Handle.ToWeakPtr()
```

<a id="sym-580563"></a>

## FPCGContext::Release

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 270 · prototype

```
UE_API void FPCGContext::Release(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570566)

<a id="sym-580564"></a>

## FPCGContext::GetContextFromHandle

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 274 · function

```
ContextType * FPCGContext::GetContextFromHandle(TWeakPtr<FPCGContextHandle> WeakHandle)
```

AST · строки 274–282

```
276 Если (TSharedPtr<FPCGContextHandle> SharedHandle = WeakHandle.Pin())
278   Возвращает (ContextType*)SharedHandle->GetContext()
281 Возвращает nullptr
```

<a id="sym-580565"></a>

## FPCGContext::FSharedContext::FSharedContext

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 288 · function

```
FPCGContext::FSharedContext::FSharedContext(TWeakPtr<FPCGContextHandle> WeakHandle)
```

AST · строки 288–291

```
290 Записывает в SharedHandle значение WeakHandle.Pin()
```

<a id="sym-580566"></a>

## FPCGContext::FSharedContext::Get

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 292 · function

```
ContextType * FPCGContext::FSharedContext::Get() const
```

AST · строки 292–292

```
292 Возвращает SharedHandle.IsValid() ? (ContextType*)SharedHandle->GetContext() : nullptr
```

<a id="sym-580567"></a>

## FPCGContext::ScheduleGraph

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 298 · prototype

```
UE_API FPCGTaskId FPCGContext::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570567)

<a id="sym-580568"></a>

## FPCGContext::ScheduleGeneric

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 299 · prototype

```
UE_API FPCGTaskId FPCGContext::ScheduleGeneric(const FPCGScheduleGenericParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570568)

<a id="sym-580569"></a>

## FPCGContext::GetOutputData

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 301 · prototype

```
UE_API bool FPCGContext::GetOutputData(FPCGTaskId InTaskId,FPCGDataCollection & OutData)
```

[Разбор связанной реализации](symbols-0571.md#sym-570569)

<a id="sym-580570"></a>

## FPCGContext::ClearOutputData

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 302 · prototype

```
UE_API void FPCGContext::ClearOutputData(FPCGTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0571.md#sym-570570)

<a id="sym-580571"></a>

## FPCGContext::IsCacheEnabled

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 304 · prototype

```
UE_API bool FPCGContext::IsCacheEnabled()
```

[Разбор связанной реализации](symbols-0571.md#sym-570572)

<a id="sym-580572"></a>

## FPCGContext::StoreInCache

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 305 · prototype

```
UE_API void FPCGContext::StoreInCache(const FPCGStoreInCacheParams & Params,const FPCGDataCollection & InOutput)
```

[Разбор связанной реализации](symbols-0571.md#sym-570573)

<a id="sym-580573"></a>

## FPCGContext::GetFromCache

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 306 · prototype

```
UE_API bool FPCGContext::GetFromCache(const FPCGGetFromCacheParams & Params,FPCGDataCollection & OutOutput) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570574)

<a id="sym-580574"></a>

## FPCGContext::GetContextForThread

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 312 · prototype

```
UE_API FPCGContext * FPCGContext::GetContextForThread()
```

[Разбор связанной реализации](symbols-0571.md#sym-570575)

Комментарий исходника

```
Get the context setup for this thread, can be null. It is set within an element execution, but it is the responsibility of the
implementer to set this context (with FPCGContextScope) when starting new async tasks.
```

<a id="sym-580575"></a>

## FPCGContext::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 314 · prototype

```
UE_API FPCGSourceDataContainer * FPCGContext::GetSourceDataContainer()
```

[Разбор связанной реализации](symbols-0571.md#sym-570576)

<a id="sym-580576"></a>

## FPCGContext::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 315 · prototype

```
UE_API const FPCGSourceDataContainer * FPCGContext::GetSourceDataContainer() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570577)

<a id="sym-580577"></a>

## FPCGContext::GetExternalContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 318 · function

```
UObject * FPCGContext::GetExternalContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 318–318

```
318 Возвращает nullptr
```

<a id="sym-580578"></a>

## FPCGContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 319 · function

```
FStructView FPCGContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

AST · строки 319–319

```
319 Возвращает {}
```

<a id="sym-580579"></a>

## FPCGContext::GetUnsafeExternalContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 322 · function

```
void * FPCGContext::GetUnsafeExternalContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 322–322

```
322 Возвращает nullptr
```

<a id="sym-580580"></a>

## FPCGContext::InitializeGraphExecutor

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 324 · prototype

```
UE_API void FPCGContext::InitializeGraphExecutor(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570571)

<a id="sym-580581"></a>

## FPCGContext::GetGraphExecutor

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 326 · function

```
TWeakPtr<FPCGGraphExecutor> FPCGContext::GetGraphExecutor()
```

AST · строки 326–326

```
326 Возвращает GraphExecutor
```

<a id="sym-580582"></a>

## FPCGContext::NewObject_AnyThread_Impl

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 330 · function

```
T * FPCGContext::NewObject_AnyThread_Impl(Args &&...InArgs)
```

AST · строки 330–346

```
332 Если (!IsInGameThread())
334   Вызывает ensure(!AsyncState.bIsRunningOnMainThread)
335   Объявляет — T* Object = nullptr;
337   Объявляет — FGCScopeGuard Scope;
338   Записывает в Object значение ::NewObject<T>(std::forward<Args>(InArgs)...)
340   Вызывает check(Object)
341   Вызывает AsyncObjects.Add(Object)
342   Возвращает Object
345 Возвращает ::NewObject<T>(std::forward<Args>(InArgs)...)
```

<a id="sym-580583"></a>

## FPCGContextScope::FPCGContextScope

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 383 · prototype

```
FPCGContextScope::FPCGContextScope(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570578)

<a id="sym-580584"></a>

## FPCGContextScope::~FPCGContextScope

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 384 · prototype

```
FPCGContextScope::~FPCGContextScope()
```

[Разбор связанной реализации](symbols-0571.md#sym-570579)

<a id="sym-580585"></a>

## FPCGContextScope::FPCGContextScope

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 387 · prototype

```
FPCGContextScope::FPCGContextScope(const FPCGContextScope &)
```

Явное объявление · строки 387–387

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-580586"></a>

## FPCGContextScope::FPCGContextScope

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 388 · prototype

```
FPCGContextScope::FPCGContextScope(FPCGContextScope &&)
```

Явное объявление · строки 388–388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-580587"></a>

## FPCGContextScope::operator =

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 389 · prototype

```
FPCGContextScope & FPCGContextScope::operator =(const FPCGContextScope &)
```

Явное объявление · строки 389–389

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-580588"></a>

## FPCGContextScope::operator =

Plugins/PCG/Source/PCG/Public/PCGContext.h, строка 390 · prototype

```
FPCGContextScope & FPCGContextScope::operator =(FPCGContextScope &&)
```

Явное объявление · строки 390–390

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-580589"></a>

## FPCGCrc::FPCGCrc

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 18 · prototype

```
FPCGCrc::FPCGCrc()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580590"></a>

## FPCGCrc::FPCGCrc

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 21 · function

```
FPCGCrc::FPCGCrc(uint32 InValue)
```

AST · строки 21–25

```
22 Инициализирует — : Value(InValue) , bValid(true)
24 Пустое тело функции.
```

<a id="sym-580591"></a>

## FPCGCrc::IsValid

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 27 · function

```
bool FPCGCrc::IsValid() const
```

AST · строки 27–27

```
27 Возвращает bValid
```

<a id="sym-580592"></a>

## FPCGCrc::GetValue

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 29 · function

```
uint32 FPCGCrc::GetValue() const
```

AST · строки 29–29

```
29 Возвращает Value
```

<a id="sym-580593"></a>

## FPCGCrc::Combine

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 32 · function

```
void FPCGCrc::Combine(const FPCGCrc & InOtherCrc)
```

AST · строки 32–39

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает ensure(IsValid() && InOtherCrc.IsValid())
38 Записывает в Value значение HashCombineFast(Value, InOtherCrc.Value)
```

<a id="sym-580594"></a>

## FPCGCrc::Combine

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 42 · function

```
void FPCGCrc::Combine(uint32 InOtherCrcValue)
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает ensure(IsValid())
48 Записывает в Value значение HashCombineFast(Value, InOtherCrcValue)
```

<a id="sym-580595"></a>

## FPCGCrc::operator ==

Plugins/PCG/Source/PCG/Public/PCGCrc.h, строка 52 · function

```
bool FPCGCrc::operator ==(const FPCGCrc & InOtherCrc) const
```

AST · строки 52–55

```
54 Возвращает IsValid() && InOtherCrc.IsValid() && Value == InOtherCrc.Value
```

<a id="sym-580596"></a>

## FPCGCustomVersion::FPCGCustomVersion

Plugins/PCG/Source/PCG/Public/PCGCustomVersion.h, строка 104 · function

```
FPCGCustomVersion::FPCGCustomVersion()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-580597"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(EPCGDataUsage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-580598"></a>

## UPCGData::UPCGData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 56 · prototype

```
UE_API UPCGData::UPCGData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0571.md#sym-570580)

<a id="sym-580599"></a>

## UPCGData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 59 · prototype

```
UE_API void UPCGData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0571.md#sym-570581)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-580600"></a>

## UPCGData::GetDataType

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 64 · function

```
EPCGDataType UPCGData::GetDataType() const
```

AST · строки 64–64

```
64 Возвращает EPCGDataType::Any
```

<a id="sym-580601"></a>

## UPCGData::GetDataTypeId

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 67 · function

```
const FPCGDataTypeBaseId & UPCGData::GetDataTypeId() const
```

Возвращает результат FPCGDataTypeInfo::AsId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает FPCGDataTypeInfo::AsId()
```

<a id="sym-580602"></a>

## UPCGData::GetOrComputeCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 70 · prototype

```
UE_API FPCGCrc UPCGData::GetOrComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570582)

Комментарий исходника

```
Returns a Crc for this and any connected data.
```

<a id="sym-580603"></a>

## UPCGData::VisitDataNetwork

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 73 · prototype

```
UE_API void UPCGData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570597)

Комментарий исходника

```
Executes a lambda over all connected data objects.
```

<a id="sym-580604"></a>

## UPCGData::CanBeSerialized

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 76 · function

```
bool UPCGData::CanBeSerialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-580605"></a>

## UPCGData::IsCacheable

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 79 · function

```
bool UPCGData::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-580606"></a>

## UPCGData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 81 · function

```
void UPCGData::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-580607"></a>

## UPCGData::GetUnderlyingDataType

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 86 · function

```
EPCGDataType UPCGData::GetUnderlyingDataType() const
```

AST · строки 86–89

```
88 Возвращает GetUnderlyingDataTypeId().AsLegacyType()
```

<a id="sym-580608"></a>

## UPCGData::GetUnderlyingDataTypeId

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 91 · function

```
FPCGDataTypeBaseId UPCGData::GetUnderlyingDataTypeId() const
```

Возвращает результат GetDataTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GetDataTypeId()
```

<a id="sym-580609"></a>

## UPCGData::HasCachedLastSelector

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 101 · function

```
bool UPCGData::HasCachedLastSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-580610"></a>

## UPCGData::GetCachedLastSelector

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 104 · function

```
FPCGAttributePropertyInputSelector UPCGData::GetCachedLastSelector() const
```

AST · строки 104–104

```
104 Возвращает FPCGAttributePropertyInputSelector{}
```

<a id="sym-580611"></a>

## UPCGData::SetLastSelector

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 107 · function

```
void UPCGData::SetLastSelector(const FPCGAttributePropertySelector & InSelector)
```

Границы Ctags · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-580612"></a>

## UPCGData::DuplicateData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 110 · prototype

```
UE_API UPCGData * UPCGData::DuplicateData(bool bInitializeMetadata=true) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570602)

<a id="sym-580613"></a>

## UPCGData::DuplicateData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 113 · prototype

```
UE_API UPCGData * UPCGData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata=true) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570603)

Комментарий исходника

```
Return a copy of the data, with Metadata inheritence for spatial data.
```

<a id="sym-580614"></a>

## UPCGData::PostDuplicate

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 116 · function

```
void UPCGData::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление InitUID без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает InitUID()
```

<a id="sym-580615"></a>

## UPCGData::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 117 · prototype

```
UE_API void UPCGData::PostEditImport()
```

[Разбор связанной реализации](symbols-0571.md#sym-570600)

<a id="sym-580616"></a>

## UPCGData::ConstMetadata

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 122 · function

```
const UPCGMetadata * UPCGData::ConstMetadata() const
```

AST · строки 122–122

```
122 Возвращает Metadata
```

<a id="sym-580617"></a>

## UPCGData::MutableMetadata

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 125 · function

```
UPCGMetadata * UPCGData::MutableMetadata()
```

AST · строки 125–125

```
125 Возвращает Metadata
```

<a id="sym-580618"></a>

## UPCGData::Flatten

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 127 · prototype

```
UE_API void UPCGData::Flatten()
```

[Разбор связанной реализации](symbols-0571.md#sym-570601)

<a id="sym-580619"></a>

## UPCGData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 132 · function

```
FPCGMetadataDomainID UPCGData::GetDefaultMetadataDomainID() const
```

AST · строки 132–132

```
132 Возвращает PCGMetadataDomainID::Data
```

<a id="sym-580620"></a>

## UPCGData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 135 · function

```
TArray<FPCGMetadataDomainID> UPCGData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 135–135

```
135 Возвращает {PCGMetadataDomainID::Data}
```

<a id="sym-580621"></a>

## UPCGData::IsSupportedMetadataDomainID

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 138 · prototype

```
UE_API bool UPCGData::IsSupportedMetadataDomainID(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570590)

Комментарий исходника

```
Returns true if the domain is supported by this data's metadata.
```

<a id="sym-580622"></a>

## UPCGData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 141 · prototype

```
UE_API FPCGMetadataDomainID UPCGData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570591)

Комментарий исходника

```
Return the associated domain ID for a given domain name in the selector. Must return "Invalid" if it is not supported. Each data is responsible to override this for every supported domain.
```

<a id="sym-580623"></a>

## UPCGData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 144 · prototype

```
UE_API bool UPCGData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570592)

Комментарий исходника

```
Write the domain name into the selector associated with this domain ID. Each data is responsible to override this for every supported domain.
```

<a id="sym-580624"></a>

## UPCGData::MetadataDomainSupportsMultiEntries

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 147 · prototype

```
UE_API bool UPCGData::MetadataDomainSupportsMultiEntries(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570593)

Комментарий исходника

```
Check if the domain supports multi entries. If not, an add entry won't work.
```

<a id="sym-580625"></a>

## UPCGData::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 150 · prototype

```
UE_API bool UPCGData::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570594)

Комментарий исходника

```
Check if parenting is possible for this domain, if not, any initialization will result to a copy.
```

<a id="sym-580626"></a>

## UPCGData::MarkUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 156 · prototype

```
UE_API void UPCGData::MarkUsage(EPCGDataUsage InUsage) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570583)

<a id="sym-580627"></a>

## UPCGData::ClearUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 157 · prototype

```
UE_API void UPCGData::ClearUsage(EPCGDataUsage InUsage) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570584)

<a id="sym-580628"></a>

## UPCGData::HasUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 158 · prototype

```
UE_API bool UPCGData::HasUsage(EPCGDataUsage InUsage) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570586)

<a id="sym-580629"></a>

## UPCGData::IncCollectionRefCount

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 159 · prototype

```
UE_API void UPCGData::IncCollectionRefCount() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570587)

<a id="sym-580630"></a>

## UPCGData::DecCollectionRefCount

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 160 · prototype

```
UE_API void UPCGData::DecCollectionRefCount() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570588)

<a id="sym-580631"></a>

## UPCGData::GetCollectionRefCount

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 161 · function

```
int32 UPCGData::GetCollectionRefCount() const
```

AST · строки 161–161

```
161 Возвращает CollectionRefCount
```

<a id="sym-580632"></a>

## UPCGData::ComputeCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 165 · prototype

```
UE_API FPCGCrc UPCGData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570595)

Комментарий исходника

```
Computes Crc for this and any connected data.
```

<a id="sym-580633"></a>

## UPCGData::AddToCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 168 · prototype

```
UE_API void UPCGData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570596)

Комментарий исходника

```
Adds this data to Crc. Derived classes should override this and add all required data to CRC, or fall back to adding the unique object instance UID.
```

<a id="sym-580634"></a>

## UPCGData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 171 · function

```
bool UPCGData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-580635"></a>

## UPCGData::AddUIDToCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 173 · prototype

```
UE_API void UPCGData::AddUIDToCrc(FArchiveCrc32 & Ar) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570598)

<a id="sym-580636"></a>

## UPCGData::InitUID

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 176 · prototype

```
UE_API void UPCGData::InitUID()
```

[Разбор связанной реализации](symbols-0571.md#sym-570599)

<a id="sym-580637"></a>

## UPCGData::HoldsTransientResources

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 191 · function

```
bool UPCGData::HoldsTransientResources() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–191

```
191 Возвращает false
```

<a id="sym-580638"></a>

## FPCGTaggedData::operator ==

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 229 · prototype

```
UE_API bool FPCGTaggedData::operator ==(const FPCGTaggedData & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570604)

<a id="sym-580639"></a>

## FPCGTaggedData::operator !=

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 230 · prototype

```
UE_API bool FPCGTaggedData::operator !=(const FPCGTaggedData & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570605)

<a id="sym-580640"></a>

## FPCGTaggedData::ComputeCrc

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 232 · prototype

```
UE_API FPCGCrc FPCGTaggedData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570606)

<a id="sym-580641"></a>

## FPCGDataCollection::GetInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 242 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetInputs() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570607)

Комментарий исходника

```
Returns all spatial data in the collection
```

<a id="sym-580642"></a>

## FPCGDataCollection::GetAllSpatialInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 245 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetAllSpatialInputs() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570608)

Комментарий исходника

```
Returns all spatial data in the collection.
```

<a id="sym-580643"></a>

## FPCGDataCollection::GetAllInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 248 · function

```
const TArray<FPCGTaggedData> & FPCGDataCollection::GetAllInputs() const
```

Границы Ctags · строки 248–248

```
248 Возвращает TaggedData
```

<a id="sym-580644"></a>

## FPCGDataCollection::GetInputsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 251 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetInputsByPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570610)

Комментарий исходника

```
Returns all data on a given pin.
```

<a id="sym-580645"></a>

## FPCGDataCollection::GetSpatialInputsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 253 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetSpatialInputsByPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570612)

Комментарий исходника

```
Returns all spatial data on a given pin
```

<a id="sym-580646"></a>

## FPCGDataCollection::GetInputsAndCrcsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 257 · function

```
void FPCGDataCollection::GetInputsAndCrcsByPin(const FName & InPinLabel,TArray<FPCGTaggedData,AllocatorType1> & OutData,TArray<FPCGCrc,AllocatorType2> & OutDataCrcs) const
```

AST · строки 257–277

```
259 Если (!DataCrcs.IsEmpty() && !ensure(TaggedData.Num() == DataCrcs.Num()))
262   Вызывает const_cast<TArray<FPCGCrc>&>(DataCrcs).SetNumZeroed(TaggedData.Num())
265 Цикл — for (int I = 0; I < TaggedData.Num(); ++I)
267   Если (ensure(TaggedData[I].Data) && TaggedData[I].Pin == InPinLabel)
269     Вызывает OutData.Add(TaggedData[I])
271     Если (!DataCrcs.IsEmpty())
273       Вызывает OutDataCrcs.Add(DataCrcs[I])
```

<a id="sym-580647"></a>

## FPCGDataCollection::GetInputCountByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 280 · prototype

```
UE_API int32 FPCGDataCollection::GetInputCountByPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570614)

Комментарий исходника

```
Gets number of data items on a given pin
```

<a id="sym-580648"></a>

## FPCGDataCollection::GetSpatialInputCountByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 282 · prototype

```
UE_API int32 FPCGDataCollection::GetSpatialInputCountByPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570615)

Комментарий исходника

```
Gets number of spatial data items on a given pin
```

<a id="sym-580649"></a>

## FPCGDataCollection::GetSpatialUnionOfInputsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 284 · prototype

```
UE_API const UPCGSpatialData * FPCGDataCollection::GetSpatialUnionOfInputsByPin(FPCGContext * InContext,const FName & InPinLabel,bool & bOutUnionDataCreated) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570617)

Комментарий исходника

```
Returns spatial union of all data on a given pin, returns null if no such data exists. bOutUnionDataCreated indicates if new data created that may need rooting.
```

<a id="sym-580650"></a>

## FPCGDataCollection::GetSpatialUnionOfInputsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 287 · prototype

```
UE_API const UPCGSpatialData * FPCGDataCollection::GetSpatialUnionOfInputsByPin(const FName & InPinLabel,bool & bOutUnionDataCreated) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570616)

<a id="sym-580651"></a>

## FPCGDataCollection::GetTaggedInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 290 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedInputs(const FString & InTag) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570619)

Комментарий исходника

```
Returns all spatial data in the collection with the given tag
```

<a id="sym-580652"></a>

## FPCGDataCollection::GetAllSettings

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 292 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetAllSettings() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570620)

Комментарий исходника

```
Returns all settings in the collection
```

<a id="sym-580653"></a>

## FPCGDataCollection::GetAllParams

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 294 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetAllParams() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570622)

Комментарий исходника

```
Returns all params in the collection
```

<a id="sym-580654"></a>

## FPCGDataCollection::GetTaggedParams

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 296 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedParams(const FString & InTag) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570626)

Комментарий исходника

```
Returns all params in the collection with a given tag
```

<a id="sym-580655"></a>

## FPCGDataCollection::GetParamsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 298 · prototype

```
UE_API TArray<FPCGTaggedData> FPCGDataCollection::GetParamsByPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570624)

Комментарий исходника

```
Returns all params on a given pin
```

<a id="sym-580656"></a>

## FPCGDataCollection::GetTaggedTypedInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 302 · prototype

```
TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedTypedInputs(const FString & InTag) const
```

[Разбор связанной реализации](symbols-0581.md#sym-580679)

Комментарий исходника

```
Returns all data in the collection with the given tag and given type
```

<a id="sym-580657"></a>

## FPCGDataCollection::GetParamsWithDeprecation

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 307 · prototype

```
UE_API UPCGParamData * FPCGDataCollection::GetParamsWithDeprecation(const UPCGNode * Node) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570628)

Комментарий исходника

```
Only used as a temporary solution for old graph with nodes that didn't have params pins.
Should NOT be used with new nodes.
```

<a id="sym-580658"></a>

## FPCGDataCollection::GetFirstParamsOnParamsPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 310 · prototype

```
UE_API UPCGParamData * FPCGDataCollection::GetFirstParamsOnParamsPin() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570629)

Комментарий исходника

```
Returns the first/only param found on the default params pin
```

<a id="sym-580659"></a>

## FPCGDataCollection::GetSettingsInterface

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 312 · prototype

```
UE_API const UPCGSettingsInterface * FPCGDataCollection::GetSettingsInterface() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570634)

<a id="sym-580660"></a>

## FPCGDataCollection::GetSettingsInterface

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 313 · prototype

```
UE_API const UPCGSettingsInterface * FPCGDataCollection::GetSettingsInterface(const UPCGSettingsInterface * InDefaultSettingsInterface) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570635)

<a id="sym-580661"></a>

## FPCGDataCollection::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 316 · prototype

```
UE_API void FPCGDataCollection::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570630)

Комментарий исходника

```
Memory size calculation. Forward call to the data objects in the collection.
```

<a id="sym-580662"></a>

## FPCGDataCollection::GetSettings

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 319 · prototype

```
const SettingsType * FPCGDataCollection::GetSettings() const
```

[Разбор связанной реализации](symbols-0581.md#sym-580677)

<a id="sym-580663"></a>

## FPCGDataCollection::GetSettings

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 321 · prototype

```
UE_API const UPCGSettings * FPCGDataCollection::GetSettings(const UPCGSettings * InDefaultSettings) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570632)

<a id="sym-580664"></a>

## FPCGDataCollection::operator ==

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 323 · prototype

```
UE_API bool FPCGDataCollection::operator ==(const FPCGDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570637)

<a id="sym-580665"></a>

## FPCGDataCollection::operator !=

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 324 · prototype

```
UE_API bool FPCGDataCollection::operator !=(const FPCGDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570638)

<a id="sym-580666"></a>

## FPCGDataCollection::operator +=

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 325 · prototype

```
UE_API FPCGDataCollection & FPCGDataCollection::operator +=(const FPCGDataCollection & Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570639)

<a id="sym-580667"></a>

## FPCGDataCollection::AddReferences

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 326 · prototype

```
UE_API void FPCGDataCollection::AddReferences(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570640)

<a id="sym-580668"></a>

## FPCGDataCollection::ComputeCrcs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 329 · prototype

```
UE_API void FPCGDataCollection::ComputeCrcs(bool bFullDataCrc)
```

[Разбор связанной реализации](symbols-0571.md#sym-570641)

Комментарий исходника

```
Computes CRCs for all data items.
```

<a id="sym-580669"></a>

## FPCGDataCollection::AddData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 332 · prototype

```
UE_API void FPCGDataCollection::AddData(const FPCGTaggedData & InData,const FPCGCrc & InDataCrc)
```

[Разбор связанной реализации](symbols-0571.md#sym-570642)

Комментарий исходника

```
Add data and CRC to collection.
```

<a id="sym-580670"></a>

## FPCGDataCollection::AddData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 334 · prototype

```
UE_API void FPCGDataCollection::AddData(const TConstArrayView<FPCGTaggedData> & InData,const TConstArrayView<FPCGCrc> & InDataCrcs)
```

[Разбор связанной реализации](symbols-0571.md#sym-570643)

Комментарий исходника

```
Add data and CRCs to collection.
```

<a id="sym-580671"></a>

## FPCGDataCollection::AddDataForPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 336 · prototype

```
UE_API void FPCGDataCollection::AddDataForPin(const TConstArrayView<FPCGTaggedData> & InData,const TConstArrayView<FPCGCrc> & InDataCrcs,uint32 InputPinLabelCrc)
```

[Разбор связанной реализации](symbols-0571.md#sym-570644)

Комментарий исходника

```
Add data and CRCs to collection with pin label combined into the CRC.
```

<a id="sym-580672"></a>

## FPCGDataCollection::Reset

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 339 · prototype

```
UE_API void FPCGDataCollection::Reset()
```

[Разбор связанной реализации](symbols-0571.md#sym-570645)

Комментарий исходника

```
Cleans up the collection, but does not unroot any previously rooted data.
```

<a id="sym-580673"></a>

## FPCGDataCollection::StripEmptyPointData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 342 · prototype

```
UE_API int32 FPCGDataCollection::StripEmptyPointData()
```

[Разбор связанной реализации](symbols-0571.md#sym-570646)

Комментарий исходника

```
Strips all empty point data from the collection.
```

<a id="sym-580674"></a>

## FPCGDataCollection::MarkUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 344 · function

```
void FPCGDataCollection::MarkUsage(EPCGDataUsage InUsage) const
```

AST · строки 344–353

```
346 Перебор — for (const FPCGTaggedData& Data : TaggedData)
348   Если (Data.Data)
350     Вызывает Data.Data->MarkUsage(InUsage)
```

<a id="sym-580675"></a>

## FPCGDataCollection::ClearUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 355 · function

```
void FPCGDataCollection::ClearUsage(EPCGDataUsage InUsage) const
```

AST · строки 355–364

```
357 Перебор — for (const FPCGTaggedData& Data : TaggedData)
359   Если (Data.Data)
361     Вызывает Data.Data->ClearUsage(InUsage)
```

<a id="sym-580676"></a>

## FPCGDataCollection::HasUsage

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 366 · function

```
bool FPCGDataCollection::HasUsage(EPCGDataUsage InUsage) const
```

AST · строки 366–377

```
368 Перебор — for (const FPCGTaggedData& Data : TaggedData)
370   Если (Data.Data && Data.Data->HasUsage(InUsage))
372     Возвращает true
376 Возвращает false
```

<a id="sym-580677"></a>

## FPCGDataCollection::GetSettings

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 397 · function

```
const SettingsType * FPCGDataCollection::GetSettings() const
```

AST · строки 397–404

```
399 Объявляет — const FPCGTaggedData* MatchingData = TaggedData.FindByPredicate([](const FPCGTaggedData& Data) { return Cast<const SettingsType>(Data.Data) != nullptr; });
403 Возвращает MatchingData ? Cast<const SettingsType>(MatchingData->Data) : nullptr
```

<a id="sym-580678"></a>

## FPCGDataCollection::GetSettings::__anon1dcf50a00102

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 399 · function

```
FPCGDataCollection::GetSettings::__anon1dcf50a00102(const FPCGTaggedData& Data)
```

Лямбда AST · строки 399–401

```
399 Захват лямбды — []
400 Возвращает Cast<const SettingsType>(Data.Data) != nullptr
```

<a id="sym-580679"></a>

## FPCGDataCollection::GetTaggedTypedInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 407 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedTypedInputs(const FString & InTag) const
```

AST · строки 407–412

```
409 Возвращает TaggedData.FilterByPredicate([&InTag](const FPCGTaggedData& Data) { return Data.Tags.Contains(InTag) && Cast<PCGDataType>(Data.Data); })
```

<a id="sym-580680"></a>

## FPCGDataCollection::GetTaggedTypedInputs::__anon1dcf50a00202

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 409 · function

```
FPCGDataCollection::GetTaggedTypedInputs::__anon1dcf50a00202(const FPCGTaggedData& Data)
```

Лямбда AST · строки 409–411

```
409 Захват лямбды — [&InTag]
410 Возвращает Data.Tags.Contains(InTag) && Cast<PCGDataType>(Data.Data)
```

<a id="sym-580681"></a>

## UPCGDataFunctionLibrary::GetTypedInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 422 · prototype

```
UE_API TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputs(const FPCGDataCollection & InCollection,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570649)

Комментарий исходника

```
Gets all inputs of the given class type, returning matching tagged data in the OutTaggedData value too
```

<a id="sym-580682"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByPin

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 426 · prototype

```
UE_API TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByPin(const FPCGDataCollection & InCollection,const FPCGPinProperties & InPin,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570651)

Комментарий исходника

```
Gets all inputs of the given class type and on the given pin, returning matching tagged data in the OutTaggedData value too
```

<a id="sym-580683"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByPinLabel

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 430 · prototype

```
UE_API TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByPinLabel(const FPCGDataCollection & InCollection,FName InPinLabel,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570652)

Комментарий исходника

```
Gets all inputs of the given class type and on the given pin label, returning matching tagged data in the OutTaggedData value too
```

<a id="sym-580684"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByTag

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 434 · prototype

```
UE_API TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByTag(const FPCGDataCollection & InCollection,const FString & InTag,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass={})
```

[Разбор связанной реализации](symbols-0571.md#sym-570654)

Комментарий исходника

```
Gets all inputs of the given class type and having the provided tag, returning matching tagged data in the OutTaggedData value too
```

<a id="sym-580685"></a>

## UPCGDataFunctionLibrary::AddToCollection

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 438 · prototype

```
UE_API void UPCGDataFunctionLibrary::AddToCollection(FPCGDataCollection & InCollection,const UPCGData * InData,FName InPinLabel,TArray<FString> InTags)
```

[Разбор связанной реализации](symbols-0571.md#sym-570656)

Комментарий исходника

```
Adds a data object to a given collection, simpler usage than making a PCGTaggedData object. InTags can be empty.
```

<a id="sym-580686"></a>

## UPCGDataFunctionLibrary::GetInputs

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 442 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputs(const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0571.md#sym-570657)

Комментарий исходника

```
Blueprint methods to support interaction with FPCGDataCollection
```

<a id="sym-580687"></a>

## UPCGDataFunctionLibrary::GetInputsByPinLabel

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 445 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputsByPinLabel(const FPCGDataCollection & InCollection,const FName InPinLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570658)

<a id="sym-580688"></a>

## UPCGDataFunctionLibrary::GetInputsByTag

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 448 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputsByTag(const FPCGDataCollection & InCollection,const FString & InTag)
```

[Разбор связанной реализации](symbols-0571.md#sym-570659)

<a id="sym-580689"></a>

## UPCGDataFunctionLibrary::GetParams

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 451 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParams(const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0571.md#sym-570660)

<a id="sym-580690"></a>

## UPCGDataFunctionLibrary::GetParamsByPinLabel

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 454 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParamsByPinLabel(const FPCGDataCollection & InCollection,const FName InPinLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570661)

<a id="sym-580691"></a>

## UPCGDataFunctionLibrary::GetParamsByTag

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 457 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParamsByTag(const FPCGDataCollection & InCollection,const FString & InTag)
```

[Разбор связанной реализации](symbols-0571.md#sym-570662)

<a id="sym-580692"></a>

## UPCGDataFunctionLibrary::GetAllSettings

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 460 · prototype

```
UE_API TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetAllSettings(const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0571.md#sym-570663)

<a id="sym-580693"></a>

## UPCGDataFunctionLibrary::BreakTaggedData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 463 · function

```
void UPCGDataFunctionLibrary::BreakTaggedData(const FPCGTaggedData & TaggedData,UPCGData * & Data,TSet<FString> & Tags,FName & Pin,bool & bIsUsedMultipleTimes)
```

AST · строки 463–469

```
465 Записывает в Data значение const_cast<UPCGData*>(TaggedData.Data.Get())
466 Записывает в Tags значение TaggedData.Tags
467 Записывает в Pin значение TaggedData.Pin
468 Записывает в bIsUsedMultipleTimes значение TaggedData.bIsUsedMultipleTimes
```

<a id="sym-580694"></a>

## UPCGDataFunctionLibrary::MakeTaggedData

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 472 · function

```
FPCGTaggedData UPCGDataFunctionLibrary::MakeTaggedData(UPCGData * Data,const TSet<FString> & Tags,FName Pin)
```

AST · строки 472–480

```
474 Объявляет — FPCGTaggedData TaggedData;
475 Записывает в TaggedData.Data значение Data
476 Записывает в TaggedData.Tags значение Tags
477 Записывает в TaggedData.Pin значение Pin
479 Возвращает TaggedData
```

<a id="sym-580695"></a>

## UPCGDataFunctionLibrary::GetInputsByPredicate

Plugins/PCG/Source/PCG/Public/PCGData.h, строка 483 · prototype

```
UE_API TArray<UPCGData * > UPCGDataFunctionLibrary::GetInputsByPredicate(const FPCGDataCollection & InCollection,TArray<FPCGTaggedData> & OutTaggedData,TFunctionRef<bool (const FPCGTaggedData &)> InPredicate)
```

[Разбор связанной реализации](symbols-0571.md#sym-570648)

<a id="sym-580696"></a>

## UPCGDataAsset::PreSave

Plugins/PCG/Source/PCG/Public/PCGDataAsset.h, строка 55 · prototype

```
void UPCGDataAsset::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570664)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-580697"></a>

## UPCGDataAsset::GetPins

Plugins/PCG/Source/PCG/Public/PCGDataAsset.h, строка 58 · prototype

```
TArray<FPCGPinProperties> UPCGDataAsset::GetPins() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570665)

<a id="sym-580698"></a>

## UPCGDataAsset::GetAssetRegistryData

Plugins/PCG/Source/PCG/Public/PCGDataAsset.h, строка 60 · prototype

```
PCGDataAsset::FGetAssetDataOutput UPCGDataAsset::GetAssetRegistryData(const TSoftObjectPtr<UPCGDataAsset> & InSoftAsset,const bool bShouldLoadAsset)
```

[Разбор связанной реализации](symbols-0571.md#sym-570667)

<a id="sym-580699"></a>

## UPCGDataAsset::GetAssetRegistryData

Plugins/PCG/Source/PCG/Public/PCGDataAsset.h, строка 62 · prototype

```
PCGDataAsset::FGetAssetDataOutput UPCGDataAsset::GetAssetRegistryData(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0571.md#sym-570668)

<a id="sym-580700"></a>

## FPCGTableVisualizerInfo::FPCGTableVisualizerInfo

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 86 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGTableVisualizerInfo::FPCGTableVisualizerInfo()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580701"></a>

## FPCGTableVisualizerInfo::~FPCGTableVisualizerInfo

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 87 · prototype

```
FPCGTableVisualizerInfo::~FPCGTableVisualizerInfo()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580702"></a>

## FPCGTableVisualizerInfo::FPCGTableVisualizerInfo

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 88 · prototype

```
FPCGTableVisualizerInfo::FPCGTableVisualizerInfo(const FPCGTableVisualizerInfo &)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580703"></a>

## FPCGTableVisualizerInfo::FPCGTableVisualizerInfo

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 89 · prototype

```
FPCGTableVisualizerInfo::FPCGTableVisualizerInfo(FPCGTableVisualizerInfo &&)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580704"></a>

## FPCGTableVisualizerInfo::operator =

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 90 · prototype

```
FPCGTableVisualizerInfo & FPCGTableVisualizerInfo::operator =(const FPCGTableVisualizerInfo &)
```

Явное объявление · строки 90–90

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580705"></a>

## FPCGTableVisualizerInfo::operator =

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 91 · prototype

```
FPCGTableVisualizerInfo & FPCGTableVisualizerInfo::operator =(FPCGTableVisualizerInfo &&)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580706"></a>

## IPCGDataVisualization::~IPCGDataVisualization

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 108 · prototype

```
IPCGDataVisualization::~IPCGDataVisualization()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580707"></a>

## IPCGDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 109 · prototype

```
void IPCGDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580708"></a>

## IPCGDataVisualization::GetTableVisualizerInfo

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 112 · function

```
FPCGTableVisualizerInfo IPCGDataVisualization::GetTableVisualizerInfo(const UPCGData * Data) const
```

AST · строки 112–116

```
114 Вызывает ensureMsgf(false, TEXT("Should never be called, child class need to override GetTableVisualizerInfoWithDomain"))
115 Возвращает {}
```

<a id="sym-580709"></a>

## IPCGDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 119 · function

```
FPCGTableVisualizerInfo IPCGDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST с фрагментами · строки 119–124

```
121 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetTableVisualizerInfo(Data);
123 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-580710"></a>

## IPCGDataVisualization::GetDefaultDomainForInspection

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 126 · function

```
FPCGMetadataDomainID IPCGDataVisualization::GetDefaultDomainForInspection(const UPCGData * Data) const
```

AST · строки 126–126

```
126 Возвращает Data ? Data->GetDefaultMetadataDomainID() : PCGMetadataDomainID::Invalid
```

<a id="sym-580711"></a>

## IPCGDataVisualization::GetAllSupportedDomainsForInspection

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 127 · function

```
TArray<FPCGMetadataDomainID> IPCGDataVisualization::GetAllSupportedDomainsForInspection(const UPCGData * Data) const
```

AST · строки 127–127

```
127 Возвращает Data ? Data->GetAllSupportedMetadataDomainIDs() : TArray<FPCGMetadataDomainID>()
```

<a id="sym-580712"></a>

## IPCGDataVisualization::GetDomainDisplayNameForInspection

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 128 · function

```
FString IPCGDataVisualization::GetDomainDisplayNameForInspection(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 128–138

```
130 Если (!Data)
132   Возвращает {}
135 Объявляет — FPCGAttributePropertySelector Selector;
136 Вызывает Data->SetDomainFromDomainID(DomainID, Selector)
137 Возвращает Selector.GetDomainName().ToString()
```

<a id="sym-580713"></a>

## IPCGDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 141 · function

```
TArray<TSharedPtr<FStreamableHandle>> IPCGDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

AST · строки 141–141

```
141 Возвращает {}
```

<a id="sym-580714"></a>

## IPCGDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 144 · function

```
FPCGSetupSceneFunc IPCGDataVisualization::GetViewportSetupFunc(const UPCGData * Data) const
```

Возвращает результат FPCGSetupSceneFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FPCGSetupSceneFunc()
```

<a id="sym-580715"></a>

## IPCGDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCG/Public/PCGDataVisualization.h, строка 147 · function

```
FPCGSetupSceneFunc IPCGDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST с фрагментами · строки 147–153

```
149 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // For deprecation, call the old virtual by default. return GetViewportSetupFunc(Data);
152 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-580716"></a>

## FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 13 · prototype

```
FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580717"></a>

## FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 14 · prototype

```
FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry(const FPCGDataVisualizationRegistry &)
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-580718"></a>

## FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 15 · prototype

```
FPCGDataVisualizationRegistry::FPCGDataVisualizationRegistry(FPCGDataVisualizationRegistry &&)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580719"></a>

## FPCGDataVisualizationRegistry::operator =

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 16 · prototype

```
FPCGDataVisualizationRegistry & FPCGDataVisualizationRegistry::operator =(const FPCGDataVisualizationRegistry &)
```

Явное объявление · строки 16–16

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-580720"></a>

## FPCGDataVisualizationRegistry::operator =

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 17 · prototype

```
FPCGDataVisualizationRegistry & FPCGDataVisualizationRegistry::operator =(FPCGDataVisualizationRegistry &&)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-580721"></a>

## FPCGDataVisualizationRegistry::~FPCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 18 · prototype

```
FPCGDataVisualizationRegistry::~FPCGDataVisualizationRegistry()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580722"></a>

## FPCGDataVisualizationRegistry::RegisterPCGDataVisualization

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 21 · prototype

```
void FPCGDataVisualizationRegistry::RegisterPCGDataVisualization(const TSubclassOf<UPCGData> DataClass,TUniquePtr<const IPCGDataVisualization> Visualization)
```

[Разбор связанной реализации](symbols-0571.md#sym-570669)

Комментарий исходника

```
Register an external PCGData visualization.
```

<a id="sym-580723"></a>

## FPCGDataVisualizationRegistry::UnregisterPCGDataVisualization

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 24 · prototype

```
void FPCGDataVisualizationRegistry::UnregisterPCGDataVisualization(const TSubclassOf<UPCGData> DataClass)
```

[Разбор связанной реализации](symbols-0571.md#sym-570670)

Комментарий исходника

```
Unregister an external PCGData visualization.
```

<a id="sym-580724"></a>

## FPCGDataVisualizationRegistry::GetDataVisualization

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 27 · function

```
const IPCGDataVisualization * FPCGDataVisualizationRegistry::GetDataVisualization() const
```

AST · строки 27–27

```
27 Возвращает GetDataVisualization(PCGDataType::StaticClass())
```

<a id="sym-580725"></a>

## FPCGDataVisualizationRegistry::GetDataVisualization

Plugins/PCG/Source/PCG/Public/PCGDataVisualizationRegistry.h, строка 28 · prototype

```
const IPCGDataVisualization * FPCGDataVisualizationRegistry::GetDataVisualization(const TSubclassOf<UPCGData> PCGDataTypeClass) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570671)

<a id="sym-580726"></a>

## FPCGDebugVisualizationSettings::FPCGDebugVisualizationSettings

Plugins/PCG/Source/PCG/Public/PCGDebug.h, строка 27 · prototype

```
UE_API FPCGDebugVisualizationSettings::FPCGDebugVisualizationSettings()
```

[Разбор связанной реализации](symbols-0571.md#sym-570672)

<a id="sym-580727"></a>

## FPCGDebugVisualizationSettings::GetMaterial

Plugins/PCG/Source/PCG/Public/PCGDebug.h, строка 41 · prototype

```
UE_API TSoftObjectPtr<UMaterialInterface> FPCGDebugVisualizationSettings::GetMaterial() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570673)

<a id="sym-580728"></a>

## UPCGManagedDebugDrawComponent::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 23 · function

```
void UPCGManagedDebugDrawComponent::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-580729"></a>

## UPCGDebugDrawComponent::AddDebugString

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 37 · prototype

```
void UPCGDebugDrawComponent::AddDebugString(const FDebugRenderSceneProxy::FText3d & TextIn3D)
```

[Разбор связанной реализации](symbols-0571.md#sym-570674)

<a id="sym-580730"></a>

## UPCGDebugDrawComponent::AddDebugString

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 38 · prototype

```
void UPCGDebugDrawComponent::AddDebugString(const FString & InString,const FVector & InLocation,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0571.md#sym-570675)

<a id="sym-580731"></a>

## UPCGDebugDrawComponent::AddDebugStrings

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 39 · prototype

```
void UPCGDebugDrawComponent::AddDebugStrings(const TArrayView<FDebugRenderSceneProxy::FText3d> TextIn3DArray)
```

[Разбор связанной реализации](symbols-0571.md#sym-570676)

<a id="sym-580732"></a>

## UPCGDebugDrawComponent::StartTimer

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 41 · prototype

```
void UPCGDebugDrawComponent::StartTimer(float DurationInMilliseconds)
```

[Разбор связанной реализации](symbols-0571.md#sym-570677)

<a id="sym-580733"></a>

## UPCGDebugDrawComponent::CreateDebugSceneProxy

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 45 · prototype

```
FDebugRenderSceneProxy * UPCGDebugDrawComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570679)

Комментарий исходника

```
~Begin UDebugDrawComponent interface
```

<a id="sym-580734"></a>

## UPCGDebugDrawComponent::OnUnregister

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 49 · prototype

```
void UPCGDebugDrawComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0571.md#sym-570680)

Комментарий исходника

```
~Begin UPrimitiveComponent interface
```

<a id="sym-580735"></a>

## UPCGDebugDrawComponent::OnTimerElapsed

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 52 · prototype

```
void UPCGDebugDrawComponent::OnTimerElapsed()
```

[Разбор связанной реализации](symbols-0571.md#sym-570681)

<a id="sym-580736"></a>

## UPCGDebugDrawComponent::ClearTimer

Plugins/PCG/Source/PCG/Public/PCGDebugDrawComponent.h, строка 58 · prototype

```
void UPCGDebugDrawComponent::ClearTimer()
```

[Разбор связанной реализации](symbols-0571.md#sym-570678)

<a id="sym-580737"></a>

## UPCGDefaultActorExecutionSource::UPCGDefaultActorExecutionSource

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 27 · prototype

```
UPCGDefaultActorExecutionSource::UPCGDefaultActorExecutionSource()
```

[Разбор связанной реализации](symbols-0571.md#sym-570697)

<a id="sym-580738"></a>

## UPCGDefaultActorExecutionSource::Initialize

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 28 · prototype

```
void UPCGDefaultActorExecutionSource::Initialize(const ParamsType & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570698)

<a id="sym-580739"></a>

## UPCGDefaultActorExecutionSource::GetActor

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 29 · prototype

```
AActor * UPCGDefaultActorExecutionSource::GetActor()
```

[Разбор связанной реализации](symbols-0571.md#sym-570700)

<a id="sym-580740"></a>

## UPCGDefaultActorExecutionSource::SetActor

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 30 · prototype

```
void UPCGDefaultActorExecutionSource::SetActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0571.md#sym-570699)

<a id="sym-580741"></a>

## FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 36 · prototype

```
FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580742"></a>

## FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 37 · prototype

```
FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState(UPCGDefaultActorExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0571.md#sym-570682)

<a id="sym-580743"></a>

## FPCGDefaultActorExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 39 · prototype

```
FString FPCGDefaultActorExecutionState::GetDebugName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570683)

<a id="sym-580744"></a>

## FPCGDefaultActorExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 40 · prototype

```
UPCGData * FPCGDefaultActorExecutionState::GetSelfData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570685)

<a id="sym-580745"></a>

## FPCGDefaultActorExecutionState::GetTransform

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 41 · prototype

```
FTransform FPCGDefaultActorExecutionState::GetTransform() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570688)

<a id="sym-580746"></a>

## FPCGDefaultActorExecutionState::GetTarget

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 42 · prototype

```
UObject * FPCGDefaultActorExecutionState::GetTarget() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570689)

<a id="sym-580747"></a>

## FPCGDefaultActorExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 43 · prototype

```
bool FPCGDefaultActorExecutionState::HasAuthority() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570690)

<a id="sym-580748"></a>

## FPCGDefaultActorExecutionState::GetBounds

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 44 · prototype

```
FBox FPCGDefaultActorExecutionState::GetBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570692)

<a id="sym-580749"></a>

## FPCGDefaultActorExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 45 · prototype

```
FBox FPCGDefaultActorExecutionState::GetLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570695)

<a id="sym-580750"></a>

## FPCGDefaultActorExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 47 · prototype

```
void FPCGDefaultActorExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570687)

<a id="sym-580751"></a>

## FPCGDefaultActorExecutionState::GetTypedSource

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 50 · function

```
UPCGDefaultActorExecutionSource * FPCGDefaultActorExecutionState::GetTypedSource() const
```

AST · строки 50–50

```
50 Возвращает CastChecked<UPCGDefaultActorExecutionSource>(GetSource())
```

<a id="sym-580752"></a>

## FPCGDefaultActorExecutionState::GetSelfDataInternal

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 53 · prototype

```
UPCGData * FPCGDefaultActorExecutionState::GetSelfDataInternal() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570684)

<a id="sym-580753"></a>

## FPCGDefaultActorExecutionState::GetBoundsInternal

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 54 · prototype

```
FBox FPCGDefaultActorExecutionState::GetBoundsInternal() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570691)

<a id="sym-580754"></a>

## FPCGDefaultActorExecutionState::GetLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 55 · prototype

```
FBox FPCGDefaultActorExecutionState::GetLocalSpaceBoundsInternal() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570694)

<a id="sym-580755"></a>

## FPCGDefaultActorExecutionState::GetActor

Plugins/PCG/Source/PCG/Public/PCGDefaultActorExecutionSource.h, строка 57 · function

```
AActor * FPCGDefaultActorExecutionState::GetActor() const
```

AST · строки 57–57

```
57 Возвращает GetTypedSource()->GetActor()
```

<a id="sym-580756"></a>

## DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FPCGGenerationPostProcessCallback,const FPCGDataCollection &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGGenerationPostProcessCallback,const FPCGDataCollection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580757"></a>

## FPCGDefaultExecutionState::FPCGDefaultExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 22 · prototype

```
FPCGDefaultExecutionState::FPCGDefaultExecutionState()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580758"></a>

## FPCGDefaultExecutionState::FPCGDefaultExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 23 · function

```
FPCGDefaultExecutionState::FPCGDefaultExecutionState(UPCGDefaultExecutionSource * InSource)
```

AST · строки 23–23

```
23 Инициализирует — : Source(InSource)
23 Пустое тело функции.
```

<a id="sym-580759"></a>

## FPCGDefaultExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 25 · prototype

```
UPCGData * FPCGDefaultExecutionState::GetSelfData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570701)

<a id="sym-580760"></a>

## FPCGDefaultExecutionState::GetSeed

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 26 · prototype

```
int32 FPCGDefaultExecutionState::GetSeed() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570702)

<a id="sym-580761"></a>

## FPCGDefaultExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 27 · prototype

```
FString FPCGDefaultExecutionState::GetDebugName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570703)

<a id="sym-580762"></a>

## FPCGDefaultExecutionState::GetTransform

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 28 · prototype

```
FTransform FPCGDefaultExecutionState::GetTransform() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570704)

<a id="sym-580763"></a>

## FPCGDefaultExecutionState::GetWorld

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 29 · prototype

```
UWorld * FPCGDefaultExecutionState::GetWorld() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570705)

<a id="sym-580764"></a>

## FPCGDefaultExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 30 · prototype

```
bool FPCGDefaultExecutionState::HasAuthority() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570706)

<a id="sym-580765"></a>

## FPCGDefaultExecutionState::GetBounds

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 31 · prototype

```
FBox FPCGDefaultExecutionState::GetBounds() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570707)

<a id="sym-580766"></a>

## FPCGDefaultExecutionState::GetGraph

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 32 · prototype

```
UPCGGraph * FPCGDefaultExecutionState::GetGraph() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570708)

<a id="sym-580767"></a>

## FPCGDefaultExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 33 · prototype

```
UPCGGraphInstance * FPCGDefaultExecutionState::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570709)

<a id="sym-580768"></a>

## FPCGDefaultExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 34 · prototype

```
void FPCGDefaultExecutionState::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

[Разбор связанной реализации](symbols-0571.md#sym-570710)

<a id="sym-580769"></a>

## FPCGDefaultExecutionState::Cancel

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 35 · prototype

```
void FPCGDefaultExecutionState::Cancel()
```

[Разбор связанной реализации](symbols-0571.md#sym-570711)

<a id="sym-580770"></a>

## FPCGDefaultExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 36 · prototype

```
bool FPCGDefaultExecutionState::IsGenerating() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570712)

<a id="sym-580771"></a>

## FPCGDefaultExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 37 · prototype

```
IPCGGraphExecutionSource * FPCGDefaultExecutionState::GetOriginalSource() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570713)

<a id="sym-580772"></a>

## FPCGDefaultExecutionState::SetPostProcessCallback

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 39 · function

```
void FPCGDefaultExecutionState::SetPostProcessCallback(FPCGGenerationPostProcessCallback InCallback)
```

AST · строки 39–39

```
39 Записывает в PostProcessCallback значение MoveTemp(InCallback)
```

<a id="sym-580773"></a>

## FPCGDefaultExecutionState::OnPostProcess

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 40 · prototype

```
void FPCGDefaultExecutionState::OnPostProcess(const FPCGDataCollection & InDataCollection)
```

[Разбор связанной реализации](symbols-0571.md#sym-570718)

<a id="sym-580774"></a>

## FPCGDefaultExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 43 · prototype

```
const PCGUtils::FExtraCapture & FPCGDefaultExecutionState::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570714)

<a id="sym-580775"></a>

## FPCGDefaultExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 44 · prototype

```
PCGUtils::FExtraCapture & FPCGDefaultExecutionState::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0571.md#sym-570715)

<a id="sym-580776"></a>

## FPCGDefaultExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 46 · prototype

```
const FPCGGraphExecutionInspection & FPCGDefaultExecutionState::GetInspection() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570716)

<a id="sym-580777"></a>

## FPCGDefaultExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 47 · prototype

```
FPCGGraphExecutionInspection & FPCGDefaultExecutionState::GetInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570717)

<a id="sym-580778"></a>

## FPCGDefaultExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 52 · function

```
void FPCGDefaultExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-580779"></a>

## FPCGDefaultExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 53 · function

```
void FPCGDefaultExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

Границы Ctags · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-580780"></a>

## FPCGDefaultExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 55 · function

```
bool FPCGDefaultExecutionState::IsRefreshInProgress() const
```

Возвращает результат IsGenerating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает IsGenerating()
```

<a id="sym-580781"></a>

## FPCGDefaultExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 57 · function

```
FPCGDynamicTrackingPriority FPCGDefaultExecutionState::GetDynamicTrackingPriority() const
```

Возвращает результат FPCGDynamicTrackingPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FPCGDynamicTrackingPriority()
```

<a id="sym-580782"></a>

## FPCGDefaultExecutionState::GetSource

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 61 · function

```
UPCGDefaultExecutionSource * FPCGDefaultExecutionState::GetSource() const
```

AST · строки 61–61

```
61 Возвращает Source
```

<a id="sym-580783"></a>

## UPCGDefaultExecutionSource::UPCGDefaultExecutionSource

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 90 · prototype

```
UPCGDefaultExecutionSource::UPCGDefaultExecutionSource()
```

[Разбор связанной реализации](symbols-0571.md#sym-570728)

<a id="sym-580784"></a>

## UPCGDefaultExecutionSource::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 91 · prototype

```
void UPCGDefaultExecutionSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570729)

<a id="sym-580785"></a>

## UPCGDefaultExecutionSource::Initialize

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 93 · prototype

```
void UPCGDefaultExecutionSource::Initialize(const ParamsType & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570730)

<a id="sym-580786"></a>

## UPCGDefaultExecutionSource::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 95 · prototype

```
void UPCGDefaultExecutionSource::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570732)

<a id="sym-580787"></a>

## UPCGDefaultExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 97 · function

```
IPCGGraphExecutionState & UPCGDefaultExecutionSource::GetExecutionState()
```

Границы Ctags · строки 97–97

```
97 Возвращает *State
```

<a id="sym-580788"></a>

## UPCGDefaultExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 98 · function

```
const IPCGGraphExecutionState & UPCGDefaultExecutionSource::GetExecutionState() const
```

Границы Ctags · строки 98–98

```
98 Возвращает *State
```

<a id="sym-580789"></a>

## UPCGDefaultExecutionSource::SetGraphInterface

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 100 · prototype

```
void UPCGDefaultExecutionSource::SetGraphInterface(UPCGGraphInterface * InGraphInterface)
```

[Разбор связанной реализации](symbols-0571.md#sym-570719)

<a id="sym-580790"></a>

## UPCGDefaultExecutionSource::GetGraphInterface

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 102 · function

```
UPCGGraphInterface * UPCGDefaultExecutionSource::GetGraphInterface()
```

Возвращает результат GraphInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает GraphInterface.Get()
```

<a id="sym-580791"></a>

## UPCGDefaultExecutionSource::GetGraphInstance

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 103 · prototype

```
UPCGGraphInstance * UPCGDefaultExecutionSource::GetGraphInstance()
```

[Разбор связанной реализации](symbols-0571.md#sym-570720)

<a id="sym-580792"></a>

## UPCGDefaultExecutionSource::GetGraph

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 104 · prototype

```
UPCGGraph * UPCGDefaultExecutionSource::GetGraph()
```

[Разбор связанной реализации](symbols-0571.md#sym-570721)

<a id="sym-580793"></a>

## UPCGDefaultExecutionSource::SetSeed

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 106 · prototype

```
void UPCGDefaultExecutionSource::SetSeed(int32 InSeed)
```

[Разбор связанной реализации](symbols-0571.md#sym-570731)

<a id="sym-580794"></a>

## UPCGDefaultExecutionSource::OnGraphChanged

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 109 · prototype

```
void UPCGDefaultExecutionSource::OnGraphChanged(UPCGGraphInterface * GraphInterface,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570722)

<a id="sym-580795"></a>

## UPCGDefaultExecutionSource::Generate

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 112 · prototype

```
void UPCGDefaultExecutionSource::Generate()
```

[Разбор связанной реализации](symbols-0571.md#sym-570723)

<a id="sym-580796"></a>

## UPCGDefaultExecutionSource::Sunset

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 114 · prototype

```
void UPCGDefaultExecutionSource::Sunset()
```

[Разбор связанной реализации](symbols-0571.md#sym-570727)

<a id="sym-580797"></a>

## UPCGDefaultExecutionSource::GetCurrentGenerationTask

Plugins/PCG/Source/PCG/Public/PCGDefaultExecutionSource.h, строка 116 · function

```
FPCGTaskId UPCGDefaultExecutionSource::GetCurrentGenerationTask() const
```

AST · строки 116–116

```
116 Возвращает CurrentGenerationTask
```

<a id="sym-580798"></a>

## UPCGDefaultWorldObjectExecutionSource::UPCGDefaultWorldObjectExecutionSource

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 27 · prototype

```
UPCGDefaultWorldObjectExecutionSource::UPCGDefaultWorldObjectExecutionSource()
```

[Разбор связанной реализации](symbols-0571.md#sym-570738)

<a id="sym-580799"></a>

## UPCGDefaultWorldObjectExecutionSource::Initialize

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 28 · prototype

```
void UPCGDefaultWorldObjectExecutionSource::Initialize(const FPCGDefaultWorldObjectExecutionSourceParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570739)

<a id="sym-580800"></a>

## UPCGDefaultWorldObjectExecutionSource::GetWorldObject

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 29 · function

```
UObject * UPCGDefaultWorldObjectExecutionSource::GetWorldObject()
```

Возвращает результат WorldObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает WorldObject.Get()
```

<a id="sym-580801"></a>

## UPCGDefaultWorldObjectExecutionSource::SetWorldObject

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 30 · function

```
void UPCGDefaultWorldObjectExecutionSource::SetWorldObject(UObject * InWorldObject)
```

Выполняет присваивание WorldObject из InWorldObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в WorldObject значение InWorldObject
```

<a id="sym-580802"></a>

## FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 44 · prototype

```
FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState()
```

[Разбор связанной реализации](symbols-0571.md#sym-570733)

<a id="sym-580803"></a>

## FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 45 · prototype

```
FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState(UPCGDefaultWorldObjectExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0571.md#sym-570734)

<a id="sym-580804"></a>

## FPCGDefaultWorldObjectExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 47 · prototype

```
FString FPCGDefaultWorldObjectExecutionState::GetDebugName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570735)

<a id="sym-580805"></a>

## FPCGDefaultWorldObjectExecutionState::GetWorld

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 48 · prototype

```
UWorld * FPCGDefaultWorldObjectExecutionState::GetWorld() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570737)

<a id="sym-580806"></a>

## FPCGDefaultWorldObjectExecutionState::GetTarget

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 49 · prototype

```
UObject * FPCGDefaultWorldObjectExecutionState::GetTarget() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570736)

<a id="sym-580807"></a>

## FPCGDefaultWorldObjectExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 50 · function

```
FPCGManagedResourceContainer * FPCGDefaultWorldObjectExecutionState::GetManagedResourceContainer()
```

AST · строки 50–50

```
50 Возвращает GetTypedSource() ? &GetTypedSource()->ManagedResourceContainer : nullptr
```

<a id="sym-580808"></a>

## FPCGDefaultWorldObjectExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 51 · function

```
FTransactionallySafeCriticalSection * FPCGDefaultWorldObjectExecutionState::GetManagedResourceContainerLock()
```

AST · строки 51–51

```
51 Возвращает GetTypedSource() ? &GetTypedSource()->ManagedResourcesLock : nullptr
```

<a id="sym-580809"></a>

## FPCGDefaultWorldObjectExecutionState::IsCacheEnabled

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 53 · function

```
bool FPCGDefaultWorldObjectExecutionState::IsCacheEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-580810"></a>

## FPCGDefaultWorldObjectExecutionState::UseTransactions

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 56 · function

```
bool FPCGDefaultWorldObjectExecutionState::UseTransactions() const
```

AST · строки 56–56

```
56 Возвращает bUseTransactions
```

<a id="sym-580811"></a>

## FPCGDefaultWorldObjectExecutionState::GetTypedSource

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 60 · function

```
UPCGDefaultWorldObjectExecutionSource * FPCGDefaultWorldObjectExecutionState::GetTypedSource() const
```

AST · строки 60–60

```
60 Возвращает CastChecked<UPCGDefaultWorldObjectExecutionSource>(GetSource())
```

<a id="sym-580812"></a>

## FPCGDefaultWorldObjectExecutionState::GetWorldObject

Plugins/PCG/Source/PCG/Public/PCGDefaultWorldObjectExecutionSource.h, строка 61 · function

```
UObject * FPCGDefaultWorldObjectExecutionState::GetWorldObject() const
```

AST · строки 61–61

```
61 Возвращает GetTypedSource()->GetWorldObject()
```

<a id="sym-580813"></a>

## FPCGDynamicPinContainer::Num

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 29 · function

```
int32 FPCGDynamicPinContainer::Num() const
```

Возвращает результат PinProperties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает PinProperties.Num()
```

<a id="sym-580814"></a>

## FPCGDynamicPinContainer::GetPinLabels

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 32 · prototype

```
TArray<FName> FPCGDynamicPinContainer::GetPinLabels() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570740)

Комментарий исходника

```
Returns the labels of all dynamic pins.
```

<a id="sym-580815"></a>

## FPCGDynamicPinContainer::FindPinIndex

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 35 · function

```
int32 FPCGDynamicPinContainer::FindPinIndex(const FName Label) const
```

AST · строки 35–38

```
37 Возвращает PinProperties.IndexOfByPredicate([Label](const FPCGPinProperties& Props) { return Props.Label == Label; })
```

<a id="sym-580816"></a>

## FPCGDynamicPinContainer::FindPinIndex::__anon6f2d01650102

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 37 · function

```
FPCGDynamicPinContainer::FindPinIndex::__anon6f2d01650102(const FPCGPinProperties& Props)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [Label]
37 Возвращает Props.Label == Label
```

<a id="sym-580817"></a>

## FPCGDynamicPinContainer::ContainsPin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 41 · function

```
bool FPCGDynamicPinContainer::ContainsPin(const FName Label) const
```

AST · строки 41–41

```
41 Возвращает FindPinIndex(Label) != INDEX_NONE
```

<a id="sym-580818"></a>

## FPCGDynamicPinContainer::AddPin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 45 · prototype

```
void FPCGDynamicPinContainer::AddPin(FPCGPinProperties && Properties)
```

[Разбор связанной реализации](symbols-0571.md#sym-570741)

Комментарий исходника

```
Appends a new dynamic pin. The label will be made unique if it collides	with existing dynamic pin labels.
```

<a id="sym-580819"></a>

## FPCGDynamicPinContainer::CanRemovePin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 48 · function

```
bool FPCGDynamicPinContainer::CanRemovePin(const int32 Index) const
```

AST · строки 48–48

```
48 Возвращает Index >= 0 && Index < PinProperties.Num()
```

<a id="sym-580820"></a>

## FPCGDynamicPinContainer::RemovePin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 55 · prototype

```
EPCGChangeType FPCGDynamicPinContainer::RemovePin(int32 Index,UPCGNode * Node,EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0571.md#sym-570742)

Комментарий исходника

```
Removes the dynamic pin at the given index. Breaks edges on the corresponding node pin and renames it to a placeholder
to avoid label conflicts during UpdatePins.
Returns the change type flags for the caller to broadcast.
```

<a id="sym-580821"></a>

## FPCGDynamicPinContainer::RenamePin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 62 · prototype

```
EPCGChangeType FPCGDynamicPinContainer::RenamePin(int32 Index,FName NewLabel,UPCGNode * Node,EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0571.md#sym-570743)

Комментарий исходника

```
Renames the dynamic pin at the given index. Updates both the stored properties and the live node pin. The new label
will be made unique if it collides.
Returns the change type flags for the caller to broadcast.
```

<a id="sym-580822"></a>

## FPCGDynamicPinContainer::MakeUniqueLabel

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 66 · prototype

```
FName FPCGDynamicPinContainer::MakeUniqueLabel(FName BaseName,int32 ExcludeIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570744)

Комментарий исходника

```
Returns the unique label, with potentially an appended numeric suffix.
```

<a id="sym-580823"></a>

## IPCGDynamicPinsProvider::GetDynamicPinContainer

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 89 · prototype

```
const FPCGDynamicPinContainer * IPCGDynamicPinsProvider::GetDynamicPinContainer(EPCGPinDirection Direction) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580824"></a>

## IPCGDynamicPinsProvider::GetMutableDynamicPinContainer

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 92 · prototype

```
FPCGDynamicPinContainer * IPCGDynamicPinsProvider::GetMutableDynamicPinContainer(EPCGPinDirection Direction)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580825"></a>

## IPCGDynamicPinsProvider::GetStaticPinProperties

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 95 · prototype

```
TArray<FPCGPinProperties> IPCGDynamicPinsProvider::GetStaticPinProperties(EPCGPinDirection Direction) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580826"></a>

## IPCGDynamicPinsProvider::GetCombinedPinProperties

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 98 · prototype

```
TArray<FPCGPinProperties> IPCGDynamicPinsProvider::GetCombinedPinProperties(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570746)

Комментарий исходника

```
Returns static + dynamic pin properties concatenated. Suitable for use in InputPinProperties()/OutputPinProperties() overrides.
```

<a id="sym-580827"></a>

## IPCGDynamicPinsProvider::GetAllDynamicPinLabels

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 101 · prototype

```
TArray<FName> IPCGDynamicPinsProvider::GetAllDynamicPinLabels(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570747)

Комментарий исходника

```
Returns the labels of all dynamic pins for the given direction.
```

<a id="sym-580828"></a>

## IPCGDynamicPinsProvider::CreateDefaultDynamicPin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 105 · prototype

```
FPCGPinProperties IPCGDynamicPinsProvider::CreateDefaultDynamicPin(EPCGPinDirection Direction) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580829"></a>

## IPCGDynamicPinsProvider::CanUserAddDynamicPins

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 108 · function

```
bool IPCGDynamicPinsProvider::CanUserAddDynamicPins(const EPCGPinDirection Direction) const
```

AST · строки 108–108

```
108 Возвращает GetDynamicPinContainer(Direction) != nullptr
```

<a id="sym-580830"></a>

## IPCGDynamicPinsProvider::CanUserRemoveDynamicPins

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 111 · function

```
bool IPCGDynamicPinsProvider::CanUserRemoveDynamicPins(const EPCGPinDirection Direction) const
```

AST · строки 111–111

```
111 Возвращает GetDynamicPinContainer(Direction) != nullptr
```

<a id="sym-580831"></a>

## IPCGDynamicPinsProvider::CanUserRenameDynamicPin

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 114 · function

```
bool IPCGDynamicPinsProvider::CanUserRenameDynamicPin(EPCGPinDirection Direction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-580832"></a>

## IPCGDynamicPinsProvider::OnPinRenamed

Plugins/PCG/Source/PCG/Public/PCGDynamicPins.h, строка 117 · function

```
void IPCGDynamicPinsProvider::OnPinRenamed(FName OldLabel,FName NewLabel,EPCGPinDirection Direction)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-580833"></a>

## UPCGEdge::UPCGEdge

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 18 · prototype

```
UE_API UPCGEdge::UPCGEdge(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0571.md#sym-570748)

<a id="sym-580834"></a>

## UPCGEdge::PostLoad

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 21 · prototype

```
UE_API void UPCGEdge::PostLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570749)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-580835"></a>

## UPCGEdge::IsValid

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 44 · prototype

```
UE_API bool UPCGEdge::IsValid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570750)

<a id="sym-580836"></a>

## UPCGEdge::GetOtherPin

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 45 · prototype

```
UE_API UPCGPin * UPCGEdge::GetOtherPin(const UPCGPin * Pin)
```

[Разбор связанной реализации](symbols-0571.md#sym-570751)

<a id="sym-580837"></a>

## UPCGEdge::GetOtherPin

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 46 · prototype

```
UE_API const UPCGPin * UPCGEdge::GetOtherPin(const UPCGPin * Pin) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570752)

<a id="sym-580838"></a>

## UPCGEdge::GetInputNode

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 49 · prototype

```
UE_API const UPCGNode * UPCGEdge::GetInputNode() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570753)

<a id="sym-580839"></a>

## UPCGEdge::GetOutputNode

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 52 · prototype

```
UE_API const UPCGNode * UPCGEdge::GetOutputNode() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570754)

<a id="sym-580840"></a>

## UPCGEdge::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 55 · prototype

```
UE_API FName UPCGEdge::GetInputPinLabel() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570755)

<a id="sym-580841"></a>

## UPCGEdge::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/PCGEdge.h, строка 58 · prototype

```
UE_API FName UPCGEdge::GetOutputPinLabel() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570756)

<a id="sym-580842"></a>

## PCGElementHelpers::SplitDataPerPrimaryPin

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 100 · prototype

```
bool PCGElementHelpers::SplitDataPerPrimaryPin(const UPCGSettings * Settings,const FPCGDataCollection & InCollection,EPCGElementExecutionLoopMode Mode,TArray<FPCGDataCollection> & OutPrimaryCollections,FPCGDataCollection & OutCommonCollection)
```

[Разбор связанной реализации](symbols-0571.md#sym-570757)

Комментарий исходника

```
Breaks down the input data collection (InCollection) in a set of primary inputs (OutPrimaryCollections) and a set of fixed data per-itereation (OutCommonCollection), based on the provided mode. 
This is needed to perform per-data caching in nodes that support it, either in single-primary-pin-loops or in matching-pins loops.
Note that this uses the settings to drive the selection of the "primary" pins by testing if they are required.
```

<a id="sym-580843"></a>

## FPCGInitializeElementParams::FPCGInitializeElementParams

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 108 · function

```
FPCGInitializeElementParams::FPCGInitializeElementParams(const FPCGDataCollection * InInputData,TWeakInterfacePtr<IPCGGraphExecutionSource> InExecutionSource,const UPCGNode * InNode)
```

AST · строки 108–114

```
109 Инициализирует — : InputData(InInputData) , ExecutionSource(InExecutionSource) , Node(InNode)
113 Вызывает check(InputData)
```

<a id="sym-580844"></a>

## FPCGGetDependenciesCrcParams::FPCGGetDependenciesCrcParams

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 123 · function

```
FPCGGetDependenciesCrcParams::FPCGGetDependenciesCrcParams(const FPCGDataCollection * InInputData,const UPCGSettings * InSettings,IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 123–129

```
124 Инициализирует — : InputData(InInputData) , Settings(InSettings) , ExecutionSource(InExecutionSource)
128 Вызывает check(InputData)
```

<a id="sym-580845"></a>

## IPCGElement::~IPCGElement

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 142 · prototype

```
IPCGElement::~IPCGElement()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580846"></a>

## IPCGElement::Initialize

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 145 · prototype

```
UE_API FPCGContext * IPCGElement::Initialize(const FPCGInitializeElementParams & InParams)
```

[Разбор связанной реализации](symbols-0571.md#sym-570787)

Комментарий исходника

```
Creates a custom context object paired to this element
```

<a id="sym-580847"></a>

## IPCGElement::Initialize

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 148 · prototype

```
UE_API FPCGContext * IPCGElement::Initialize(const FPCGDataCollection & InputData,TWeakObjectPtr<UPCGComponent> SourceComponent,const UPCGNode * Node)
```

[Разбор связанной реализации](symbols-0571.md#sym-570786)

<a id="sym-580848"></a>

## IPCGElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 151 · function

```
bool IPCGElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-580849"></a>

## IPCGElement::IsCacheableInstance

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 154 · prototype

```
UE_API bool IPCGElement::IsCacheableInstance(const UPCGSettingsInterface * InSettingsInterface) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570789)

Комментарий исходника

```
Returns true if the node can be cached - also checks for instance flags, if any.
```

<a id="sym-580850"></a>

## IPCGElement::IsCacheable

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 157 · prototype

```
UE_API bool IPCGElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570788)

Комментарий исходника

```
Returns true if the node can be cached (e.g. does not create artifacts & does not depend on untracked data
```

<a id="sym-580851"></a>

## IPCGElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 160 · prototype

```
UE_API bool IPCGElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570790)

Комментарий исходника

```
Returns true if the node outputs requires to update the output tagged data to detect if the data is used multiple times.
```

<a id="sym-580852"></a>

## IPCGElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 163 · function

```
bool IPCGElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-580853"></a>

## IPCGElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 170 · prototype

```
UE_API void IPCGElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570792)

Комментарий исходника

```
Calculate a Crc that provides a receipt for the input data that can be paired with output data from the cache. If any dependency (setting, node input or
external data) changes then this value should change. For some elements it is inefficient or not possible to output a Crc here. These can return an invalid
Crc and the Crc can either be computed during execution, or afterwards based on output data.
```

<a id="sym-580854"></a>

## IPCGElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 173 · prototype

```
UE_API void IPCGElement::GetDependenciesCrc(const FPCGDataCollection & InInput,const UPCGSettings * InSettings,UPCGComponent * InComponent,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570791)

<a id="sym-580855"></a>

## IPCGElement::BuildCacheParams

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 176 · prototype

```
UE_API bool IPCGElement::BuildCacheParams(IPCGGraphCache * Cache,const UPCGNode * Node,const FPCGDataCollection & Input,IPCGGraphExecutionSource * ExecutionSource,FPCGGetFromCacheParams & OutCacheParams) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570793)

Комментарий исходника

```
Build a query structure to call RetrieveResultsFromCache
```

<a id="sym-580856"></a>

## IPCGElement::RetrieveResultsFromCache

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 179 · prototype

```
UE_API EPCGCachingStatus IPCGElement::RetrieveResultsFromCache(IPCGGraphCache * Cache,const FPCGGetFromCacheParams & InCacheParams,FPCGDataCollection & Output) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570794)

Комментарий исходника

```
Gather input data (pre-context creation) and tries to retrieve matching data from the cache if the element is cacheable.
```

<a id="sym-580857"></a>

## IPCGElement::RetrieveResultsFromCache

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 182 · prototype

```
UE_API EPCGCachingStatus IPCGElement::RetrieveResultsFromCache(IPCGGraphCache * Cache,const UPCGNode * Node,const FPCGDataCollection & Input,IPCGGraphExecutionSource * ExecutionSource,FPCGDataCollection & Output,FPCGCrc * OutCrc=nullptr) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570795)

<a id="sym-580858"></a>

## IPCGElement::Execute

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 187 · prototype

```
UE_API bool IPCGElement::Execute(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570760)

Комментарий исходника

```
Public function that executes the element on the appropriately created context.
The caller should call the Execute function until it returns true.
```

<a id="sym-580859"></a>

## IPCGElement::Abort

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 190 · prototype

```
UE_API void IPCGElement::Abort(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570776)

Комментарий исходника

```
Public function called when an element is cancelled, passing its current context if any.
```

<a id="sym-580860"></a>

## IPCGElement::IsGridLinkage

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 193 · function

```
bool IPCGElement::IsGridLinkage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–193

```
193 Возвращает false
```

<a id="sym-580861"></a>

## IPCGElement::IsComputeGraphElement

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 197 · function

```
bool IPCGElement::IsComputeGraphElement() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–197

```
197 Возвращает false
```

<a id="sym-580862"></a>

## IPCGElement::DebugDisplay

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 200 · prototype

```
UE_API bool IPCGElement::DebugDisplay(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570780)

Комментарий исходника

```
Performs debug display. Returns true when complete. Note: must be called from the main thread.
```

<a id="sym-580863"></a>

## IPCGElement::ConvertInputsIfNeeded

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 204 · prototype

```
UE_API bool IPCGElement::ConvertInputsIfNeeded(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570766)

Комментарий исходника

```
Performs some input conversions if element doesn't support it. Called in PrepareData but available for proxy nodes
```

<a id="sym-580864"></a>

## IPCGElement::GetDataOverridePhase

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 207 · function

```
UE_API EPCGDataOverridePhase IPCGElement::GetDataOverridePhase() const
```

AST · строки 207–207

```
207 Возвращает EPCGDataOverridePhase::PostExecute
```

<a id="sym-580865"></a>

## IPCGElement::PreExecute

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 211 · prototype

```
UE_API bool IPCGElement::PreExecute(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570761)

Комментарий исходника

```
This function is called at the beginning of an execution. Will be called until it returns true.
```

<a id="sym-580866"></a>

## IPCGElement::PrepareData

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 213 · prototype

```
UE_API bool IPCGElement::PrepareData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570765)

Комментарий исходника

```
The prepare data phase is one where it is more likely to be able to multithread
```

<a id="sym-580867"></a>

## IPCGElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 214 · prototype

```
UE_API bool IPCGElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570769)

<a id="sym-580868"></a>

## IPCGElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 216 · prototype

```
bool IPCGElement::ExecuteInternal(FPCGContext * Context) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-580869"></a>

## IPCGElement::PostExecute

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 218 · prototype

```
UE_API void IPCGElement::PostExecute(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570770)

Комментарий исходника

```
This function will be called once and once only, at the end of an execution
```

<a id="sym-580870"></a>

## IPCGElement::PostExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 220 · function

```
void IPCGElement::PostExecuteInternal(FPCGContext * Context) const
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-580871"></a>

## IPCGElement::AbortInternal

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 222 · function

```
void IPCGElement::AbortInternal(FPCGContext * Context) const
```

Границы Ctags · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-580872"></a>

## IPCGElement::IsCancellable

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 225 · function

```
bool IPCGElement::IsCancellable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–225

```
225 Возвращает true
```

<a id="sym-580873"></a>

## IPCGElement::IsPassthrough

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 227 · function

```
bool IPCGElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-580874"></a>

## IPCGElement::DisabledPassThroughData

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 230 · prototype

```
UE_API void IPCGElement::DisabledPassThroughData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570777)

Комментарий исходника

```
Passes through data when the element is Disabled. Can be implemented to override what gets passed through.
```

<a id="sym-580875"></a>

## IPCGElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 233 · function

```
EPCGElementExecutionLoopMode IPCGElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 233–233

```
233 Возвращает EPCGElementExecutionLoopMode::NotALoop
```

<a id="sym-580876"></a>

## IPCGElement::PreExecutePrimaryLoopElement

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 236 · prototype

```
UE_API void IPCGElement::PreExecutePrimaryLoopElement(FPCGContext * Context,const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570762)

Комментарий исходника

```
Implements input breakdown for caching purposes, if the ExecutionLoopMode is set to something else than not a loop.
```

<a id="sym-580877"></a>

## IPCGElement::PostExecutePrimaryLoopElement

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 239 · prototype

```
UE_API void IPCGElement::PostExecutePrimaryLoopElement(FPCGContext * Context,const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570771)

Комментарий исходника

```
Implements output breakdown for caching purposes, if the ExecutionLoopMode is set to something else than not a loop.
```

<a id="sym-580878"></a>

## IPCGElement::CreateContext

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 242 · prototype

```
UE_API FPCGContext * IPCGElement::CreateContext()
```

[Разбор связанной реализации](symbols-0571.md#sym-570779)

Комментарий исходника

```
Let each element optionally act as a concrete factory for its own context
```

<a id="sym-580879"></a>

## IPCGElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 245 · function

```
bool IPCGElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-580880"></a>

## IPCGElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 248 · function

```
bool IPCGElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-580881"></a>

## IPCGElement::ShouldLog

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 251 · function

```
bool IPCGElement::ShouldLog() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–251

```
251 Возвращает true
```

<a id="sym-580882"></a>

## IPCGElement::CleanupAndValidateOutput

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 255 · prototype

```
UE_API void IPCGElement::CleanupAndValidateOutput(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570783)

<a id="sym-580883"></a>

## IPCGElement::ReadbackGPUDataForOverrides

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 258 · prototype

```
bool IPCGElement::ReadbackGPUDataForOverrides(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570796)

Комментарий исходника

```
Poll GPU overridden attributes for readback. Replaces the GPU data with a CPU param data upon successful readback. Returns false until readback is complete.
```

<a id="sym-580884"></a>

## IPCGElementWithCustomContext::CreateContext

Plugins/PCG/Source/PCG/Public/PCGElement.h, строка 268 · function

```
FPCGContext * IPCGElementWithCustomContext::CreateContext()
```

AST · строки 268–268

```
268 Возвращает new ContextType()
```

<a id="sym-580885"></a>

## UPCGEngineSettings::GetCategoryName

Plugins/PCG/Source/PCG/Public/PCGEngineSettings.h, строка 52 · prototype

```
UE_API FName UPCGEngineSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570799)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-580886"></a>

## UPCGEngineSettings::GetSectionText

Plugins/PCG/Source/PCG/Public/PCGEngineSettings.h, строка 54 · prototype

```
UE_API FText UPCGEngineSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570800)

<a id="sym-580887"></a>

## UPCGEngineSettings::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGEngineSettings.h, строка 59 · prototype

```
UE_API void UPCGEngineSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0571.md#sym-570801)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-580888"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 59 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPCGGraphChanged,UPCGGraphInterface *,EPCGChangeType)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphChanged,UPCGGraphInterface *,EPCGChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-580889"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 60 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGGraphStructureChanged,UPCGGraphInterface *)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphStructureChanged,UPCGGraphInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-580890"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 61 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPCGGraphParametersChanged,UPCGGraphInterface *,EPCGGraphParameterEvent,FName)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGGraphParametersChanged,UPCGGraphInterface *,EPCGGraphParameterEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-580891"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 62 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPCGNodeSourceCompiled,const UPCGNode *,const FPCGCompilerDiagnostics &)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGNodeSourceCompiled,const UPCGNode *,const FPCGCompilerDiagnostics &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-580892"></a>

## FPCGOverrideInstancedPropertyBag::UpdatePropertyOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 88 · prototype

```
UE_API bool FPCGOverrideInstancedPropertyBag::UpdatePropertyOverride(const FProperty * InProperty,bool bMarkAsOverridden,const FInstancedPropertyBag * ParentUserParameters)
```

[Разбор связанной реализации](symbols-0571.md#sym-570979)

Комментарий исходника

```
Add/Remove given property from overrides, and reset its value if it is removed. Returns true if the value was changed.
```

<a id="sym-580893"></a>

## FPCGOverrideInstancedPropertyBag::ResetPropertyToDefault

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 91 · prototype

```
UE_API bool FPCGOverrideInstancedPropertyBag::ResetPropertyToDefault(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters)
```

[Разбор связанной реализации](symbols-0571.md#sym-570980)

Комментарий исходника

```
Reset overridden property to its parent value. Return true if the value was different.
```

<a id="sym-580894"></a>

## FPCGOverrideInstancedPropertyBag::GetDefaultPropertyValueForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 95 · prototype

```
UE_API FString FPCGOverrideInstancedPropertyBag::GetDefaultPropertyValueForEditor(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters,bool & bIsDifferent) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570981)

Комментарий исходника

```
Get parent value of overridden property for re-importing. Will set bIsDifferent true if the value for the property in this struct is different from the one in the parent struct.
```

<a id="sym-580895"></a>

## FPCGOverrideInstancedPropertyBag::IsPropertyOverridden

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 99 · prototype

```
UE_API bool FPCGOverrideInstancedPropertyBag::IsPropertyOverridden(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570982)

Комментарий исходника

```
Return if the property is currently marked overridden.
```

<a id="sym-580896"></a>

## FPCGOverrideInstancedPropertyBag::IsPropertyOverriddenAndNotDefault

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 102 · prototype

```
UE_API bool FPCGOverrideInstancedPropertyBag::IsPropertyOverriddenAndNotDefault(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570983)

Комментарий исходника

```
Return if the property is currently marked overridden and has a different value than its default value.
```

<a id="sym-580897"></a>

## FPCGOverrideInstancedPropertyBag::Reset

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 105 · prototype

```
UE_API void FPCGOverrideInstancedPropertyBag::Reset()
```

[Разбор связанной реализации](symbols-0571.md#sym-570984)

Комментарий исходника

```
Reset the struct.
```

<a id="sym-580898"></a>

## FPCGOverrideInstancedPropertyBag::IsValid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 108 · function

```
bool FPCGOverrideInstancedPropertyBag::IsValid()
```

Возвращает результат Parameters.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Parameters.IsValid()
```

<a id="sym-580899"></a>

## FPCGOverrideInstancedPropertyBag::MigrateToNewBagInstance

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 111 · prototype

```
UE_API void FPCGOverrideInstancedPropertyBag::MigrateToNewBagInstance(const FInstancedPropertyBag & NewBagInstance)
```

[Разбор связанной реализации](symbols-0571.md#sym-570985)

Комментарий исходника

```
Will migrate to a new property bag instanced, and will remove porperties that doesn't exists anymore or have changed types.
```

<a id="sym-580900"></a>

## FPCGOverrideInstancedPropertyBag::RefreshParameters

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 114 · prototype

```
UE_API bool FPCGOverrideInstancedPropertyBag::RefreshParameters(const FInstancedPropertyBag * ParentUserParameters,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570978)

Комментарий исходника

```
Handle the sync between the parent parameters and the overrides. Will return true if something changed.
```

<a id="sym-580901"></a>

## FPCGGraphDocumentInfo::FPCGGraphDocumentInfo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 143 · prototype

```
FPCGGraphDocumentInfo::FPCGGraphDocumentInfo()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-580902"></a>

## FPCGGraphDocumentInfo::FPCGGraphDocumentInfo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 145 · function

```
FPCGGraphDocumentInfo::FPCGGraphDocumentInfo(UObject * InEditedObject,const FVector2f & InSavedViewOffset,float InSavedZoomAmount)
```

AST · строки 145–150

```
146 Инициализирует — : EditedObjectPath(InEditedObject) , SavedViewOffset(InSavedViewOffset) , SavedZoomAmount(InSavedZoomAmount)
149 Пустое тело функции.
```

<a id="sym-580903"></a>

## operator ==

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 152 · function

```
bool operator ==(const FPCGGraphDocumentInfo & LHS,const FPCGGraphDocumentInfo & RHS)
```

AST · строки 152–155

```
154 Возвращает LHS.EditedObjectPath == RHS.EditedObjectPath && LHS.SavedViewOffset == RHS.SavedViewOffset && LHS.SavedZoomAmount == RHS.SavedZoomAmount
```

<a id="sym-580904"></a>

## UPCGGraphInterface::GetMutablePCGGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 166 · function

```
UPCGGraph * UPCGGraphInterface::GetMutablePCGGraph()
```

Возвращает результат GetGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает GetGraph()
```

<a id="sym-580905"></a>

## UPCGGraphInterface::GetConstPCGGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 170 · function

```
const UPCGGraph * UPCGGraphInterface::GetConstPCGGraph() const
```

Возвращает результат GetGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает GetGraph()
```

<a id="sym-580906"></a>

## UPCGGraphInterface::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 172 · function

```
UPCGGraph * UPCGGraphInterface::GetGraph()
```

Границы Ctags · строки 172–179

```
179 Возвращает const_cast<FInstancedPropertyBag*>(GetUserParametersStruct())
```

<a id="sym-580907"></a>

## UPCGGraphInterface::IsInstance

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 181 · prototype

```
UE_API bool UPCGGraphInterface::IsInstance() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570817)

<a id="sym-580908"></a>

## UPCGGraphInterface::IsEquivalent

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 184 · prototype

```
UE_API bool UPCGGraphInterface::IsEquivalent(const UPCGGraphInterface * Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570818)

Комментарий исходника

```
A graph interface is equivalent to another graph interface if they are the same (same ptr), or if they have the same graph. Will be overridden when graph instance supports overrides.
```

<a id="sym-580909"></a>

## UPCGGraphInterface::ConstructUserParametersData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 187 · prototype

```
UE_API UPCGUserParametersData * UPCGGraphInterface::ConstructUserParametersData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570819)

Комментарий исходника

```
Construct a data that will contain a copy of the UserParameters, in order to freeze them while executing a graph.
```

<a id="sym-580910"></a>

## UPCGGraphInterface::GetDisplayName

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 189 · prototype

```
UE_API FText UPCGGraphInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570807)

<a id="sym-580911"></a>

## UPCGGraphInterface::GetTitleOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 196 · function

```
TOptional<FText> UPCGGraphInterface::GetTitleOverride() const
```

AST · строки 196–196

```
196 Возвращает bOverrideTitle ? Title : TOptional<FText>()
```

<a id="sym-580912"></a>

## UPCGGraphInterface::GetColorOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 197 · function

```
TOptional<FLinearColor> UPCGGraphInterface::GetColorOverride() const
```

AST · строки 197–197

```
197 Возвращает bOverrideColor ? Color : TOptional<FLinearColor>()
```

<a id="sym-580913"></a>

## UPCGGraphInterface::GetGraphToolData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 198 · function

```
TOptional<FPCGGraphToolData> UPCGGraphInterface::GetGraphToolData() const
```

AST · строки 198–198

```
198 Возвращает {}
```

<a id="sym-580914"></a>

## UPCGGraphInterface::IsStandaloneGraphAsset

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 200 · prototype

```
UE_API bool UPCGGraphInterface::IsStandaloneGraphAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0571.md#sym-570811)

<a id="sym-580915"></a>

## UPCGGraphInterface::GetGraphUsage

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 201 · prototype

```
UE_API EPCGGraphUsage UPCGGraphInterface::GetGraphUsage(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0571.md#sym-570812)

<a id="sym-580916"></a>

## UPCGGraphInterface::IsStandaloneGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 204 · prototype

```
UE_API bool UPCGGraphInterface::IsStandaloneGraph() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570808)

<a id="sym-580917"></a>

## UPCGGraphInterface::GetGraphUsage

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 206 · prototype

```
UE_API EPCGGraphUsage UPCGGraphInterface::GetGraphUsage() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570809)

<a id="sym-580918"></a>

## UPCGGraphInterface::GetUserParameterHierarchyRoot

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 209 · prototype

```
UE_API UObject * UPCGGraphInterface::GetUserParameterHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570810)

<a id="sym-580919"></a>

## UPCGGraphInterface::IsExportToLibraryEnabled

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 213 · function

```
bool UPCGGraphInterface::IsExportToLibraryEnabled() const
```

Возвращает результат IsAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает IsAsset()
```

<a id="sym-580920"></a>

## UPCGGraphInterface::AreOverridesEnabled

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 216 · function

```
bool UPCGGraphInterface::AreOverridesEnabled() const
```

AST · строки 216–216

```
216 Возвращает IsExportToLibraryEnabled() && bExposeToLibrary
```

<a id="sym-580921"></a>

## UPCGGraphInterface::IsTemplatePropertyEnabled

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 219 · function

```
bool UPCGGraphInterface::IsTemplatePropertyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-580922"></a>

## UPCGGraphInterface::VerifyAndUpdateIfGraphParameterValueChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 221 · prototype

```
UE_API bool UPCGGraphInterface::VerifyAndUpdateIfGraphParameterValueChanged(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570820)

<a id="sym-580923"></a>

## UPCGGraphInterface::VerifyIfGraphCustomizationChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 222 · prototype

```
UE_API bool UPCGGraphInterface::VerifyIfGraphCustomizationChanged(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570821)

<a id="sym-580924"></a>

## UPCGGraphInterface::GetGraphParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 258 · function

```
TValueOrError<T,EPropertyBagResult> UPCGGraphInterface::GetGraphParameter(const FName PropertyName) const
```

AST · строки 258–271

```
260 Объявляет — const FInstancedPropertyBag* UserParameters = GetUserParametersStruct();
261 Вызывает check(UserParameters)
263 Если (UE::CUEnum<T>)
265   Возвращает FPCGGraphParameterExtension::GetGraphParameter<T>(*UserParameters, PropertyName, StaticEnum<T>())
267 Иначе
269   Возвращает FPCGGraphParameterExtension::GetGraphParameter<T>(*UserParameters, PropertyName)
```

<a id="sym-580925"></a>

## UPCGGraphInterface::IsGraphParameterOverridden

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 273 · function

```
bool UPCGGraphInterface::IsGraphParameterOverridden(const FName PropertyName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-580926"></a>

## UPCGGraphInterface::SetGraphParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 276 · function

```
EPropertyBagResult UPCGGraphInterface::SetGraphParameter(const FName PropertyName,const T & Value)
```

AST · строки 276–297

```
278 Объявляет — FInstancedPropertyBag* UserParameters = GetMutableUserParametersStruct();
279 Вызывает check(UserParameters)
281 Объявляет — EPropertyBagResult Result;
282 Если (UE::CUEnum<T>)
284   Записывает в Result значение FPCGGraphParameterExtension::SetGraphParameter(*UserParameters, PropertyName, Value, StaticEnum<T>())
286 Иначе
288   Записывает в Result значение FPCGGraphParameterExtension::SetGraphParameter<T>(*UserParameters, PropertyName, Value)
291 Если (Result == EPropertyBagResult::Success)
293   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, PropertyName)
296 Возвращает Result
```

<a id="sym-580927"></a>

## UPCGGraphInterface::SetGraphParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 299 · prototype

```
UE_API EPropertyBagResult UPCGGraphInterface::SetGraphParameter(const FName PropertyName,const uint64 Value,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0571.md#sym-570813)

<a id="sym-580928"></a>

## UPCGGraphInterface::RenameUserParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 303 · prototype

```
UE_API EPropertyBagAlterationResult UPCGGraphInterface::RenameUserParameter(FName CurrentName,FName NewName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570814)

Комментарий исходника

```
Attempts a rename of a user parameter.
```

<a id="sym-580929"></a>

## UPCGGraphInterface::UpdateArrayGraphParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 312 · prototype

```
UE_API bool UPCGGraphInterface::UpdateArrayGraphParameter(const FName PropertyName,TFunctionRef<bool (FPropertyBagArrayRef & PropertyBagArrayRef)> Callback)
```

[Разбор связанной реализации](symbols-0571.md#sym-570815)

Комментарий исходника

```
Allows to manipulate directly FPropertyBagArrayRef, while propagating changes to child instances. 
@param PropertyName Name of the property to access. Must be an Array.
@param Callback Callback to call with the FPropertyBagArrayRef. Returns a bool telling if there was a change.
@returns True if the change succeeded.
```

<a id="sym-580930"></a>

## UPCGGraphInterface::UpdateSetGraphParameter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 320 · prototype

```
UE_API bool UPCGGraphInterface::UpdateSetGraphParameter(const FName PropertyName,TFunctionRef<bool (FPropertyBagSetRef & PropertyBagSetRef)> Callback)
```

[Разбор связанной реализации](symbols-0571.md#sym-570816)

Комментарий исходника

```
Allows to manipulate directly FPropertyBagSetRef, while propagating changes to child instances. 
@param PropertyName Name of the property to access. Must be a Set.
@param Callback Callback to call with the FPropertyBagSetRef. Returns a bool telling if there was a change.
@returns True if the change succeeded.
```

<a id="sym-580931"></a>

## UPCGGraphInterface::GetMutableUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 325 · prototype

```
FInstancedPropertyBag * UPCGGraphInterface::GetMutableUserParametersStruct()
```

Явное объявление · строки 325–325

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-580932"></a>

## UPCGGraph::UPCGGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 345 · prototype

```
UE_API UPCGGraph::UPCGGraph(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0571.md#sym-570823)

<a id="sym-580933"></a>

## UPCGGraph::PostLoad

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 347 · prototype

```
UE_API void UPCGGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570825)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-580934"></a>

## UPCGGraph::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 348 · prototype

```
UE_API void UPCGGraph::PostInitProperties()
```

[Разбор связанной реализации](symbols-0571.md#sym-570830)

<a id="sym-580935"></a>

## UPCGGraph::PostDuplicate

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 349 · prototype

```
UE_API void UPCGGraph::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0571.md#sym-570831)

<a id="sym-580936"></a>

## UPCGGraph::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 350 · prototype

```
UE_API void UPCGGraph::PostEditImport()
```

[Разбор связанной реализации](symbols-0571.md#sym-570832)

<a id="sym-580937"></a>

## UPCGGraph::IsEditorOnly

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 351 · prototype

```
UE_API bool UPCGGraph::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570833)

<a id="sym-580938"></a>

## UPCGGraph::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 352 · prototype

```
UE_API bool UPCGGraph::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570837)

<a id="sym-580939"></a>

## UPCGGraph::Serialize

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 353 · prototype

```
UE_API void UPCGGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0571.md#sym-570835)

<a id="sym-580940"></a>

## UPCGGraph::SetupEditorData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 356 · prototype

```
UE_API void UPCGGraph::SetupEditorData()
```

[Разбор связанной реализации](symbols-0571.md#sym-570847)

<a id="sym-580941"></a>

## UPCGGraph::PreSave

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 358 · prototype

```
UE_API void UPCGGraph::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0571.md#sym-570849)

<a id="sym-580942"></a>

## UPCGGraph::DeclareConstructClasses

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 359 · prototype

```
UE_API void UPCGGraph::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0571.md#sym-570850)

<a id="sym-580943"></a>

## UPCGGraph::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 362 · prototype

```
UE_API void UPCGGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570851)

<a id="sym-580944"></a>

## UPCGGraph::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 363 · prototype

```
UE_API void UPCGGraph::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570852)

<a id="sym-580945"></a>

## UPCGGraph::PreEditChange

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 366 · prototype

```
UE_API void UPCGGraph::PreEditChange(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0571.md#sym-570925)

<a id="sym-580946"></a>

## UPCGGraph::PostEditChangeChainProperty

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 367 · prototype

```
UE_API void UPCGGraph::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570926)

<a id="sym-580947"></a>

## UPCGGraph::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 368 · prototype

```
UE_API void UPCGGraph::PostEditUndo()
```

[Разбор связанной реализации](symbols-0571.md#sym-570927)

<a id="sym-580948"></a>

## UPCGGraph::GetGraphToolData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 370 · function

```
TOptional<FPCGGraphToolData> UPCGGraph::GetGraphToolData() const
```

AST · строки 370–370

```
370 Возвращает ToolData
```

<a id="sym-580949"></a>

## UPCGGraph::GetEmbeddedSubgraphClass

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 372 · function

```
TSubclassOf<UPCGGraph> UPCGGraph::GetEmbeddedSubgraphClass() const
```

Возвращает результат UPCGGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает UPCGGraph::StaticClass()
```

<a id="sym-580950"></a>

## UPCGGraph::AddNewEmbeddedSubgraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 374 · prototype

```
UE_API UPCGGraph * UPCGGraph::AddNewEmbeddedSubgraph()
```

[Разбор связанной реализации](symbols-0571.md#sym-570928)

<a id="sym-580951"></a>

## UPCGGraph::DeleteEmbeddedSubgraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 375 · prototype

```
UE_API void UPCGGraph::DeleteEmbeddedSubgraph(UPCGGraph * InEmbeddedSubgraph)
```

[Разбор связанной реализации](symbols-0571.md#sym-570929)

<a id="sym-580952"></a>

## UPCGGraph::ContainsEmbeddedSubgraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 377 · prototype

```
UE_API bool UPCGGraph::ContainsEmbeddedSubgraph(UPCGGraph * InEmbeddedSubgraph) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570853)

<a id="sym-580953"></a>

## UPCGGraph::DuplicateEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 378 · prototype

```
UE_API void UPCGGraph::DuplicateEmbeddedSubgraphs(const TArray<UPCGGraph * > & InEmbeddedSubgraphs,TMap<UPCGGraph *,UPCGGraph * > & OutDuplicatedGraphs)
```

[Разбор связанной реализации](symbols-0571.md#sym-570854)

<a id="sym-580954"></a>

## UPCGGraph::SupportsEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 380 · function

```
bool UPCGGraph::SupportsEmbeddedSubgraphs() const
```

AST · строки 380–380

```
380 Возвращает !IsEmbeddedSubgraph()
```

<a id="sym-580955"></a>

## UPCGGraph::GetEmbeddedParentGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 381 · function

```
UPCGGraph * UPCGGraph::GetEmbeddedParentGraph() const
```

AST · строки 381–381

```
381 Возвращает GetTypedOuter<UPCGGraph>()
```

<a id="sym-580956"></a>

## UPCGGraph::IsEmbeddedSubgraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 384 · function

```
bool UPCGGraph::IsEmbeddedSubgraph() const
```

AST · строки 384–384

```
384 Возвращает !!GetEmbeddedParentGraph()
```

<a id="sym-580957"></a>

## UPCGGraph::GetEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 386 · function

```
const TArray<TObjectPtr<UPCGGraph>> UPCGGraph::GetEmbeddedSubgraphs()
```

AST · строки 386–386

```
386 Возвращает EmbeddedSubgraphs
```

<a id="sym-580958"></a>

## UPCGGraph::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 391 · function

```
UPCGGraph * UPCGGraph::GetGraph()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 391–391

```
391 Возвращает this
```

<a id="sym-580959"></a>

## UPCGGraph::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 392 · function

```
const UPCGGraph * UPCGGraph::GetGraph() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 392–392

```
392 Возвращает this
```

<a id="sym-580960"></a>

## UPCGGraph::GetUserParameterHierarchyRoot

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 394 · function

```
UObject * UPCGGraph::GetUserParameterHierarchyRoot() const
```

AST · строки 394–394

```
394 Возвращает UserParameterHierarchyRoot
```

<a id="sym-580961"></a>

## UPCGGraph::GetDefaultGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 399 · prototype

```
UE_API EPCGHiGenGrid UPCGGraph::GetDefaultGrid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570856)

Комментарий исходника

```
Default grid for generation. For hierarchical generation, nodes outside of grid size graph ranges will generate on this grid.
```

<a id="sym-580962"></a>

## UPCGGraph::GetDefaultGridSize

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 402 · prototype

```
UE_API uint32 UPCGGraph::GetDefaultGridSize() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570857)

Комментарий исходника

```
Default grid size for generation. For hierarchical generation, nodes outside of grid size graph ranges will generate on this grid.
```

<a id="sym-580963"></a>

## UPCGGraph::IsHierarchicalGenerationEnabled

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 404 · prototype

```
UE_API bool UPCGGraph::IsHierarchicalGenerationEnabled() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570858)

<a id="sym-580964"></a>

## UPCGGraph::Use2DGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 405 · prototype

```
UE_API bool UPCGGraph::Use2DGrid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570859)

<a id="sym-580965"></a>

## UPCGGraph::HasDefaultConstructedInputs

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 407 · function

```
bool UPCGGraph::HasDefaultConstructedInputs() const
```

AST · строки 407–407

```
407 Возвращает bHasDefaultConstructedInputs
```

<a id="sym-580966"></a>

## UPCGGraph::RetrieveComputeGraphInstanceFromPool

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 413 · prototype

```
UE_API TSharedPtr<FComputeGraphInstance> UPCGGraph::RetrieveComputeGraphInstanceFromPool(const FComputeGraphInstanceKey & InKey,bool & bOutNewInstance) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570860)

Комментарий исходника

```
Attempt to retrieve a pooled compute graph instance for the given key. Creates a new instance if one could not be found.
```

<a id="sym-580967"></a>

## UPCGGraph::ReturnComputeGraphInstanceToPool

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 416 · prototype

```
UE_API void UPCGGraph::ReturnComputeGraphInstanceToPool(const FComputeGraphInstanceKey & InKey,TSharedPtr<FComputeGraphInstance> InInstance) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570861)

Комментарий исходника

```
Places given compute graph instance into pool. No-ops if pooling is disabled.
```

<a id="sym-580968"></a>

## UPCGGraph::AddNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 450 · prototype

```
UE_API UPCGNode * UPCGGraph::AddNode(UPCGSettingsInterface * InSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570863)

Комментарий исходника

```
Creates a node using the given settings interface. Does not manage ownership - done outside of this method.
```

<a id="sym-580969"></a>

## UPCGGraph::AddNodeOfType

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 454 · prototype

```
UE_API UPCGNode * UPCGGraph::AddNodeOfType(TSubclassOf<class UPCGSettings> InSettingsClass,UPCGSettings * & DefaultNodeSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570862)

Комментарий исходника

```
Creates a default node based on the settings class wanted. Returns the newly created node.
```

<a id="sym-580970"></a>

## UPCGGraph::AddNodeOfType

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 457 · prototype

```
UPCGNode * UPCGGraph::AddNodeOfType(T * & DefaultNodeSettings)
```

[Разбор связанной реализации](symbols-0582.md#sym-581115)

<a id="sym-580971"></a>

## UPCGGraph::AddNodeInstance

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 461 · prototype

```
UE_API UPCGNode * UPCGGraph::AddNodeInstance(UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570864)

Комментарий исходника

```
Creates a node containing an instance to the given settings. Returns the created node.
```

<a id="sym-580972"></a>

## UPCGGraph::AddNodeCopy

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 465 · prototype

```
UE_API UPCGNode * UPCGGraph::AddNodeCopy(const UPCGSettings * InSettings,UPCGSettings * & DefaultNodeSettings)
```

[Разбор связанной реализации](symbols-0571.md#sym-570865)

Комментарий исходника

```
Creates a node and copies the input settings. Returns the created node.
```

<a id="sym-580973"></a>

## UPCGGraph::RemoveNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 469 · prototype

```
UE_API void UPCGGraph::RemoveNode(UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570881)

Комментарий исходника

```
Removes a node from the graph.
```

<a id="sym-580974"></a>

## UPCGGraph::RemoveNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 473 · prototype

```
UE_API void UPCGGraph::RemoveNodes(TArray<UPCGNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0571.md#sym-570882)

Комментарий исходника

```
Bulk removal of nodes, to avoid notifying the world everytime.
```

<a id="sym-580975"></a>

## UPCGGraph::AddEdge

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 477 · prototype

```
UE_API UPCGNode * UPCGGraph::AddEdge(UPCGNode * From,const FName & FromPinLabel,UPCGNode * To,const FName & ToPinLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570870)

Комментарий исходника

```
Adds a directed edge in the graph. Returns the "To" node for easy chaining
```

<a id="sym-580976"></a>

## UPCGGraph::RemoveEdge

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 481 · prototype

```
UE_API bool UPCGGraph::RemoveEdge(UPCGNode * From,const FName & FromLabel,UPCGNode * To,const FName & ToLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570884)

Комментарий исходника

```
Removes an edge in the graph. Returns true if an edge was removed.
```

<a id="sym-580977"></a>

## UPCGGraph::GetInputNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 485 · function

```
UPCGNode * UPCGGraph::GetInputNode() const
```

AST · строки 485–485

```
485 Возвращает InputNode
```

<a id="sym-580978"></a>

## UPCGGraph::GetOutputNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 489 · function

```
UPCGNode * UPCGGraph::GetOutputNode() const
```

AST · строки 489–489

```
489 Возвращает OutputNode
```

<a id="sym-580979"></a>

## UPCGGraph::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 492 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGGraph::DefaultInputPinProperties() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570872)

Комментарий исходника

```
Returns the default graph input pins (from the input node), which exclude the parameter pins, execution dependency pin, etc.
```

<a id="sym-580980"></a>

## UPCGGraph::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 495 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGGraph::DefaultOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570873)

Комментарий исходника

```
Returns the default graph output pins (from the input node), which exclude the parameter pins, execution dependency pin, etc.
```

<a id="sym-580981"></a>

## UPCGGraph::GetAllEdges

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 499 · prototype

```
UE_API TArray<UPCGEdge * > UPCGGraph::GetAllEdges() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570874)

Комментарий исходника

```
Returns all the edges of the graph
```

<a id="sym-580982"></a>

## UPCGGraph::ReconstructNewNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 502 · prototype

```
UE_API TObjectPtr<UPCGNode> UPCGGraph::ReconstructNewNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570876)

Комментарий исходника

```
Duplicate a given node by creating a new node with the same settings and properties, but without any edges and add it to the graph
```

<a id="sym-580983"></a>

## UPCGGraph::AddLabeledEdge

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 505 · prototype

```
UE_API bool UPCGGraph::AddLabeledEdge(UPCGNode * From,const FName & InboundLabel,UPCGNode * To,const FName & OutboundLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570871)

Комментарий исходника

```
Creates an edge between two nodes/pins based on the labels. Returns true if the To node has removed other edges (happens with single pins)
```

<a id="sym-580984"></a>

## UPCGGraph::Contains

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 508 · prototype

```
UE_API bool UPCGGraph::Contains(UPCGNode * Node) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570877)

Комментарий исходника

```
Returns true if the current graph contains directly the specified node. This does not query recursively (through subgraphs).
```

<a id="sym-580985"></a>

## UPCGGraph::Contains

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 511 · prototype

```
UE_API bool UPCGGraph::Contains(const UPCGGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570839)

Комментарий исходника

```
Returns true if the current graph contains a subgraph node using statically the specified graph, recursively.
```

<a id="sym-580986"></a>

## UPCGGraph::FindNodeWithSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 514 · prototype

```
UE_API UPCGNode * UPCGGraph::FindNodeWithSettings(const UPCGSettingsInterface * InSettings,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570841)

Комментарий исходника

```
Returns the node with the given settings in the graph, if any
```

<a id="sym-580987"></a>

## UPCGGraph::FindNodesWithSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 516 · prototype

```
UE_API TArray<UPCGNode * > UPCGGraph::FindNodesWithSettings(const TSubclassOf<UPCGSettingsInterface> InSettingsClass,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570843)

<a id="sym-580988"></a>

## UPCGGraph::FindNodeByTitleName

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 519 · prototype

```
UE_API UPCGNode * UPCGGraph::FindNodeByTitleName(FName NodeTitle,bool bRecursive=false,TSubclassOf<const UPCGSettings> OptionalClass={}) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570845)

Комментарий исходника

```
Returns the first node that matches the given name in the graph, if any.
```

<a id="sym-580989"></a>

## UPCGGraph::GetNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 521 · function

```
const TArray<UPCGNode * > & UPCGGraph::GetNodes() const
```

Границы Ctags · строки 521–521

```
521 Возвращает Nodes
```

<a id="sym-580990"></a>

## UPCGGraph::AddNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 522 · prototype

```
UE_API void UPCGGraph::AddNode(UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570878)

<a id="sym-580991"></a>

## UPCGGraph::AddNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 523 · prototype

```
UE_API void UPCGGraph::AddNodes(TArray<UPCGNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0571.md#sym-570879)

<a id="sym-580992"></a>

## UPCGGraph::ForEachNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 526 · prototype

```
UE_API bool UPCGGraph::ForEachNode(TFunctionRef<bool (UPCGNode *)> Action) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570885)

Комментарий исходника

```
Calls the lambda on every node in the graph or until the Action call returns false
```

<a id="sym-580993"></a>

## UPCGGraph::ForEachNodeRecursively

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 529 · prototype

```
UE_API bool UPCGGraph::ForEachNodeRecursively(TFunctionRef<bool (UPCGNode *)> Action) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570886)

Комментарий исходника

```
Calls the lambda on every node (going through subgraphs too) or until the Action call returns false
```

<a id="sym-580994"></a>

## UPCGGraph::RemoveInboundEdges

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 531 · prototype

```
UE_API bool UPCGGraph::RemoveInboundEdges(UPCGNode * InNode,const FName & InboundLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570889)

<a id="sym-580995"></a>

## UPCGGraph::RemoveOutboundEdges

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 532 · prototype

```
UE_API bool UPCGGraph::RemoveOutboundEdges(UPCGNode * InNode,const FName & OutboundLabel)
```

[Разбор связанной реализации](symbols-0571.md#sym-570890)

<a id="sym-580996"></a>

## UPCGGraph::GetGridSizes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 535 · prototype

```
UE_API void UPCGGraph::GetGridSizes(PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570894)

Комментарий исходника

```
Determine the relevant grid sizes by inspecting all HiGenGridSize nodes.
```

<a id="sym-580997"></a>

## UPCGGraph::GetParentGridSizes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 538 · prototype

```
UE_API void UPCGGraph::GetParentGridSizes(const uint32 InChildGridSize,PCGHiGenGrid::FSizeArray & OutParentGridSizes) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570897)

Комментарий исходника

```
Returns all parent grid sizes for the given child grid size, calculated by inspecting nodes.
```

<a id="sym-580998"></a>

## UPCGGraph::GetGridSizeMultiplier

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 541 · function

```
double UPCGGraph::GetGridSizeMultiplier() const
```

Возвращает результат PCGHiGenGrid::SanitizeGridSizeMultiplier с аргументами HiGenGridSizeMultiplier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает PCGHiGenGrid::SanitizeGridSizeMultiplier(HiGenGridSizeMultiplier)
```

<a id="sym-580999"></a>

## UPCGGraph::GetGridGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 544 · prototype

```
UE_API double UPCGGraph::GetGridGenerationRadiusFromGrid(uint32 Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570899)

Комментарий исходника

```
Gets generation radius from grid, considering grid size multiplier.
```

<a id="sym-581000"></a>

## UPCGGraph::GetGridCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 547 · prototype

```
UE_API double UPCGGraph::GetGridCleanupRadiusFromGrid(uint32 Grid) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570900)

Комментарий исходника

```
Gets cleanup radius from grid, considering grid size multiplier.
```

